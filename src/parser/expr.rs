//! Expression parsing: the precedence chain from `or` down to primaries, lambdas,
//! comprehensions, and explicit type arguments. Methods on `Parser`.
use super::*;

type ParsedCallArgs = (Vec<Expr>, Vec<(String, Expr, Span)>);

impl Parser {
    /// Parses a call argument list (the opening `(` has already been consumed). Returns the
    /// positional arguments (with `*expr` wrapped as `ExprKind::Starred`) and keyword entries
    /// (with `**expr` encoded as the synthetic keyword name `"**"`). Consumes the closing `)`.
    pub(super) fn parse_call_args(&mut self, allow_comp: bool) -> Result<ParsedCallArgs> {
        let mut pos_args = Vec::new();
        let mut kw_args = Vec::new();
        if !self.check(&TokenKind::RParen) {
            loop {
                if self.check(&TokenKind::RParen) {
                    break;
                }
                if self.check(&TokenKind::StarStar) {
                    let kw_span = self.peek().span;
                    self.bump(); // `**`
                    let val = self.parse_expr()?;
                    kw_args.push(("**".to_string(), val, kw_span));
                } else if self.check(&TokenKind::Star) {
                    let star_span = self.peek().span;
                    self.bump(); // `*`
                    let inner = self.parse_expr()?;
                    pos_args.push(Expr {
                        kind: ExprKind::Starred(Box::new(inner)),
                        origin: self.tag(star_span),
                    });
                } else if matches!(&self.peek().kind, TokenKind::Ident(_))
                    && self.peek_at(1).kind == TokenKind::Eq
                {
                    let kw_span = self.peek().span;
                    let kw = self.expect_ident("keyword argument name")?;
                    self.bump(); // `=`
                    let val = self.parse_expr()?;
                    kw_args.push((kw, val, kw_span));
                } else {
                    if !kw_args.is_empty() {
                        return Err(Diagnostic::new(
                            "positional argument cannot follow keyword argument",
                            self.peek().span,
                        ));
                    }
                    let first_arg = self.parse_expr()?;
                    if allow_comp
                        && pos_args.is_empty()
                        && kw_args.is_empty()
                        && self.check(&TokenKind::For)
                    {
                        let arg_span = first_arg.span;
                        let clauses = self.parse_comp_clauses()?;
                        pos_args.push(Expr {
                            kind: ExprKind::GenExpr {
                                elt: Box::new(first_arg),
                                clauses,
                            },
                            origin: self.tag(arg_span),
                        });
                        break;
                    }
                    pos_args.push(first_arg);
                }
                if self.check(&TokenKind::Comma) {
                    self.bump();
                } else {
                    break;
                }
            }
        }
        self.expect(TokenKind::RParen, "`)`")?;
        Ok((pos_args, kw_args))
    }

    /// Tokenizes and parses one expression embedded in an f-string (field or nested format spec).
    fn parse_fstr_subexpr(&self, text: &str, span: Span) -> Result<Expr> {
        let sub_tokens = crate::lexer::Lexer::new(text)
            .tokenize()
            .map_err(|d| Diagnostic::new(format!("in f-string: {}", d.message), span))?;
        let mut sub = Parser::new(sub_tokens, self.dialect);
        sub.module_name = self.module_name.clone();
        sub.is_program_entry = self.is_program_entry;
        sub.depth = self.depth;
        let expr = sub
            .parse_expr()
            .map_err(|d| Diagnostic::new(format!("in f-string: {}", d.message), span))?;
        sub.skip_newlines();
        if !sub.check(&TokenKind::Eof) {
            return Err(Diagnostic::new(
                format!(
                    "unexpected token {} inside f-string expression",
                    sub.peek().kind.describe()
                ),
                span,
            ));
        }
        Ok(expr)
    }

    pub(super) fn parse_expr(&mut self) -> Result<Expr> {
        self.enter_depth()?;
        let res = if self.check(&TokenKind::Yield) {
            self.parse_yield_expr()
        } else {
            self.parse_if_expr()
        };
        self.depth -= 1;
        res
    }

    /// AX-051: `yield [expr]` / `yield from expr`. Lowered to a synthetic call node that codegen
    /// intercepts inside generator functions.
    fn parse_yield_expr(&mut self) -> Result<Expr> {
        let span = self.peek().span;
        self.bump(); // `yield`
        if matches!(&self.peek().kind, TokenKind::Ident(k) if k == "from") {
            self.bump(); // `from`
            let inner = self.parse_expr()?;
            return Ok(Expr {
                kind: ExprKind::Call {
                    name: crate::ast::YIELD_FROM_CALL.to_string(),
                    args: vec![inner],
                },
                origin: self.tag(span),
            });
        }
        let bare = matches!(
            self.peek().kind,
            TokenKind::Newline
                | TokenKind::Semicolon
                | TokenKind::RParen
                | TokenKind::RBracket
                | TokenKind::RBrace
                | TokenKind::Comma
                | TokenKind::Colon
                | TokenKind::Eof
                | TokenKind::Dedent
        );
        let args = if bare {
            Vec::new()
        } else {
            vec![self.parse_expr()?]
        };
        Ok(Expr {
            kind: ExprKind::Call {
                name: crate::ast::YIELD_CALL.to_string(),
                args,
            },
            origin: self.tag(span),
        })
    }

    // Python inline conditional (`then_expr if cond else else_expr`) and `lambda`
    pub(super) fn parse_if_expr(&mut self) -> Result<Expr> {
        if self.check(&TokenKind::Lambda) {
            return self.parse_lambda();
        }
        let then_expr = self.parse_or()?;
        if self.check(&TokenKind::If) {
            let span = self.peek().span;
            self.bump();
            let cond = self.parse_or()?;
            self.expect(TokenKind::Else, "`else` in conditional expression")?;
            let else_expr = self.parse_expr()?;
            return Ok(Expr {
                kind: ExprKind::IfExpr {
                    then_expr: Box::new(then_expr),
                    cond: Box::new(cond),
                    else_expr: Box::new(else_expr),
                },
                origin: self.tag(span),
            });
        }
        Ok(then_expr)
    }

    pub(super) fn parse_lambda(&mut self) -> Result<Expr> {
        let span = self.peek().span;
        self.expect(TokenKind::Lambda, "`lambda`")?;
        let mut params = Vec::new();
        // Archx Speed optional typed params: `lambda (x: int, y: int): x + y`
        if self.check(&TokenKind::LParen) {
            self.bump();
            while !self.check(&TokenKind::RParen) {
                let pname = self.expect_ident("lambda parameter name")?;
                let ty = if self.check(&TokenKind::Colon) {
                    self.bump();
                    self.parse_type()?
                } else {
                    Type::Any
                };
                params.push(Param {
                    name: pname,
                    ty,
                    default: None,
                    kind: ParamKind::Normal,
                });
                if self.check(&TokenKind::Comma) {
                    self.bump();
                } else {
                    break;
                }
            }
            self.expect(TokenKind::RParen, "`)`")?;
            if self.check(&TokenKind::Arrow) {
                self.bump();
                let _ = self.parse_type()?;
            }
        } else if !self.check(&TokenKind::Colon) {
            // Standard 1:1 Python lambda: `lambda x, y: x + y`
            loop {
                if self.check(&TokenKind::Colon) {
                    break;
                }
                let pname = self.expect_ident("lambda parameter name")?;
                params.push(Param {
                    name: pname,
                    ty: Type::Any,
                    default: None,
                    kind: ParamKind::Normal,
                });
                if self.check(&TokenKind::Comma) {
                    self.bump();
                } else {
                    break;
                }
            }
        }
        self.expect(TokenKind::Colon, "`:` after lambda parameters")?;
        let body = self.parse_expr()?;
        Ok(Expr {
            kind: ExprKind::Lambda {
                params,
                body: Box::new(body),
            },
            origin: self.tag(span),
        })
    }

    pub(super) fn parse_comp_clauses(&mut self) -> Result<Vec<CompClause>> {
        let mut clauses = Vec::new();
        while self.check(&TokenKind::For) {
            let span = self.peek().span;
            self.bump(); // `for`
            let mut vars = Vec::new();
            if self.check(&TokenKind::LParen) {
                self.bump();
                vars.push(self.expect_ident("comprehension target variable")?);
                while self.check(&TokenKind::Comma) {
                    self.bump();
                    if self.check(&TokenKind::RParen) {
                        break;
                    }
                    vars.push(self.expect_ident("comprehension target variable")?);
                }
                self.expect(TokenKind::RParen, "`)`")?;
            } else {
                vars.push(self.expect_ident("comprehension target variable")?);
                while self.check(&TokenKind::Comma) {
                    self.bump();
                    if self.check(&TokenKind::In) {
                        break;
                    }
                    vars.push(self.expect_ident("comprehension target variable")?);
                }
            }
            self.expect(TokenKind::In, "`in` in comprehension")?;
            // PEP 709 grammar: iterable and filter condition are `disjunction` (`parse_or`),
            // NOT `parse_expr`, so `if cond` is parsed as the comprehension filter clause!
            let iter = self.parse_or()?;
            let mut conds = Vec::new();
            while self.check(&TokenKind::If) {
                self.bump();
                conds.push(self.parse_or()?);
            }
            clauses.push(CompClause {
                vars,
                iter,
                conds,
                span,
            });
        }
        Ok(clauses)
    }

    /// Speculatively parse `[T1, T2, ...]` only when immediately followed by `(`.
    pub(super) fn try_parse_explicit_type_args(&mut self) -> Option<Vec<Type>> {
        if !self.check(&TokenKind::LBracket) {
            return None;
        }
        let saved_pos = self.pos;
        let saved_depth = self.depth;
        self.bump(); // `[`
        let mut targs = Vec::new();
        loop {
            if self.check(&TokenKind::RBracket) {
                break;
            }
            match self.parse_type() {
                Ok(t) => targs.push(t),
                Err(_) => {
                    self.pos = saved_pos;
                    self.depth = saved_depth;
                    return None;
                }
            }
            if self.check(&TokenKind::Comma) {
                self.bump();
            } else {
                break;
            }
        }
        if !targs.is_empty() && self.check(&TokenKind::RBracket) {
            self.bump(); // `]`
            if self.check(&TokenKind::LParen) {
                return Some(targs);
            }
        }
        self.pos = saved_pos;
        self.depth = saved_depth;
        None
    }

    pub(super) fn parse_or(&mut self) -> Result<Expr> {
        let mut lhs = self.parse_and()?;

        loop {
            if self.check(&TokenKind::Or) {
                let span = self.peek().span;
                self.bump();
                let rhs = self.parse_and()?;
                lhs = Expr {
                    kind: ExprKind::Binary {
                        op: BinOp::Or,
                        lhs: Box::new(lhs),
                        rhs: Box::new(rhs),
                    },
                    origin: self.tag(span),
                };
            } else {
                break;
            }
        }

        Ok(lhs)
    }

    pub(super) fn parse_and(&mut self) -> Result<Expr> {
        let mut lhs = self.parse_not()?;

        loop {
            if self.check(&TokenKind::And) {
                let span = self.peek().span;
                self.bump();
                let rhs = self.parse_not()?;
                lhs = Expr {
                    kind: ExprKind::Binary {
                        op: BinOp::And,
                        lhs: Box::new(lhs),
                        rhs: Box::new(rhs),
                    },
                    origin: self.tag(span),
                };
            } else {
                break;
            }
        }

        Ok(lhs)
    }

    pub(super) fn parse_not(&mut self) -> Result<Expr> {
        let mut spans = Vec::new();
        while self.check(&TokenKind::Not) && self.peek_at(1).kind != TokenKind::In {
            if self.depth + spans.len() >= MAX_NESTING {
                return Err(self.error(format!("maximum nesting depth ({MAX_NESTING}) exceeded")));
            }
            spans.push(self.peek().span);
            self.bump();
        }
        let mut expr = self.parse_comparison()?;
        for span in spans.into_iter().rev() {
            expr = Expr {
                kind: ExprKind::Unary {
                    op: UnOp::Not,
                    expr: Box::new(expr),
                },
                origin: self.tag(span),
            };
        }
        Ok(expr)
    }

    pub(super) fn parse_comparison(&mut self) -> Result<Expr> {
        let mut lhs = self.parse_bitor()?;

        // Whether `lhs` is already one comparison (and therefore can be extended into a chain).
        let mut first_seen = false;

        loop {
            let span = self.peek().span;
            let op = match &self.peek().kind {
                TokenKind::EqEq => {
                    self.bump();
                    BinOp::Eq
                }
                TokenKind::NotEq => {
                    self.bump();
                    BinOp::Ne
                }
                TokenKind::Lt => {
                    self.bump();
                    BinOp::Lt
                }
                TokenKind::Gt => {
                    self.bump();
                    BinOp::Gt
                }
                TokenKind::Le => {
                    self.bump();
                    BinOp::Le
                }
                TokenKind::Ge => {
                    self.bump();
                    BinOp::Ge
                }
                TokenKind::In => {
                    self.bump();
                    BinOp::In
                }
                TokenKind::Not if self.peek_at(1).kind == TokenKind::In => {
                    self.bump();
                    self.bump();
                    BinOp::NotIn
                }
                TokenKind::Ident(s) if s == "is" && self.peek_at(1).kind == TokenKind::Not => {
                    self.bump();
                    self.bump();
                    BinOp::Ne
                }
                TokenKind::Ident(s) if s == "is" => {
                    self.bump();
                    BinOp::Eq
                }
                _ => break,
            };
            let rhs = self.parse_bitor()?;
            // A *single* comparison stays a plain `Binary` node — `if x is not None:` narrowing
            // and the optional-comparison rules key off that shape. Only a genuine chain
            // (`a < b < c`) becomes a `CompareChain`.
            // Only a *previous comparison* can start a chain; a `Binary` node from an arithmetic
            // operator (`i % 2`) must not be mistaken for one.
            match lhs.kind {
                ExprKind::CompareChain(mut operands) => {
                    // The previous tail's operator was a placeholder; this link supplies it.
                    if let Some(last) = operands.last_mut() {
                        last.1 = op;
                    }
                    operands.push((Box::new(rhs), BinOp::Eq));
                    lhs = Expr {
                        kind: ExprKind::CompareChain(operands),
                        origin: self.tag(lhs.origin.span),
                    };
                }
                ExprKind::Binary {
                    op: first_op,
                    lhs: first_lhs,
                    rhs: first_rhs,
                } if first_seen => {
                    lhs = Expr {
                        kind: ExprKind::CompareChain(vec![
                            (first_lhs, first_op),
                            (first_rhs, op),
                            (Box::new(rhs), BinOp::Eq),
                        ]),
                        origin: self.tag(lhs.origin.span),
                    };
                }
                _ => {
                    lhs = Expr {
                        kind: ExprKind::Binary {
                            op,
                            lhs: Box::new(lhs),
                            rhs: Box::new(rhs),
                        },
                        origin: self.tag(span),
                    };
                    first_seen = true;
                }
            }
        }

        Ok(lhs)
    }

    // Python precedence, loosest to tightest:
    //   or < and < not < comparison < | < ^ < & < << >> < + - < * / // % < unary < **
    pub(super) fn parse_bitor(&mut self) -> Result<Expr> {
        self.parse_bit_level(Self::parse_bitxor, &[(TokenKind::Pipe, BinOp::BitOr)])
    }

    pub(super) fn parse_bitxor(&mut self) -> Result<Expr> {
        self.parse_bit_level(Self::parse_bitand, &[(TokenKind::Caret, BinOp::BitXor)])
    }

    pub(super) fn parse_bitand(&mut self) -> Result<Expr> {
        self.parse_bit_level(Self::parse_shift, &[(TokenKind::Amp, BinOp::BitAnd)])
    }

    pub(super) fn parse_shift(&mut self) -> Result<Expr> {
        self.parse_bit_level(
            Self::parse_additive,
            &[(TokenKind::Shl, BinOp::Shl), (TokenKind::Shr, BinOp::Shr)],
        )
    }

    /// One left-associative bitwise precedence level.
    pub(super) fn parse_bit_level(
        &mut self,
        next: fn(&mut Self) -> Result<Expr>,
        ops: &[(TokenKind, BinOp)],
    ) -> Result<Expr> {
        let mut lhs = next(self)?;
        loop {
            let mut matched = None;
            for (tok, op) in ops {
                if self.peek().kind == *tok {
                    matched = Some(*op);
                    break;
                }
            }
            let Some(op) = matched else { break };
            let span = self.peek().span;
            self.bump();
            let rhs = next(self)?;
            lhs = Expr {
                kind: ExprKind::Binary {
                    op,
                    lhs: Box::new(lhs),
                    rhs: Box::new(rhs),
                },
                origin: self.tag(span),
            };
        }
        Ok(lhs)
    }

    pub(super) fn parse_additive(&mut self) -> Result<Expr> {
        let mut lhs = self.parse_multiplicative()?;

        loop {
            let op = match &self.peek().kind {
                TokenKind::Plus => BinOp::Add,
                TokenKind::Minus => BinOp::Sub,
                _ => break,
            };
            let span = self.peek().span;
            self.bump();
            let rhs = self.parse_multiplicative()?;
            lhs = Expr {
                kind: ExprKind::Binary {
                    op,
                    lhs: Box::new(lhs),
                    rhs: Box::new(rhs),
                },
                origin: self.tag(span),
            };
        }

        Ok(lhs)
    }

    pub(super) fn parse_multiplicative(&mut self) -> Result<Expr> {
        let mut lhs = self.parse_unary()?;

        loop {
            let op = match &self.peek().kind {
                TokenKind::Star => BinOp::Mul,
                TokenKind::Slash => BinOp::Div,
                TokenKind::SlashSlash => BinOp::FloorDiv,
                TokenKind::Percent => BinOp::Mod,
                _ => break,
            };
            let span = self.peek().span;
            self.bump();
            let rhs = self.parse_unary()?;

            // `"..." % values` is printf-style formatting, not a numeric modulus.
            if op == BinOp::Mod {
                if let ExprKind::Str(template) = &lhs.kind {
                    lhs = Expr {
                        kind: ExprKind::PercentFormat {
                            template: template.clone(),
                            args: Box::new(rhs),
                        },
                        origin: self.tag(span),
                    };
                    continue;
                }
            }

            // Python list repetition `[val] * n` or `n * [val]` -> zero-overhead `ArrayRepeat`
            // only for a known nonnegative count. Dynamic and negative counts must use the
            // general list-repeat lowering: unlike the explicit `[val; n]` constructor, Python
            // defines every count <= 0 as an empty list.
            let repeatable_literal_count = |expr: &Expr| {
                matches!(&expr.kind, ExprKind::Int(n) if *n >= 0)
            };
            if op == BinOp::Mul {
                if matches!(&lhs.kind, ExprKind::ArrayLit(es) if es.len() == 1)
                    && repeatable_literal_count(&rhs)
                {
                    let elem = match lhs.kind {
                        ExprKind::ArrayLit(mut es) => es.remove(0),
                        _ => unreachable!(),
                    };
                    lhs = Expr {
                        kind: ExprKind::ArrayRepeat {
                            value: Box::new(elem),
                            count: Box::new(rhs),
                        },
                        origin: self.tag(span),
                    };
                    continue;
                }
                if matches!(&rhs.kind, ExprKind::ArrayLit(es) if es.len() == 1)
                    && repeatable_literal_count(&lhs)
                {
                    let elem = match rhs.kind {
                        ExprKind::ArrayLit(mut es) => es.remove(0),
                        _ => unreachable!(),
                    };
                    lhs = Expr {
                        kind: ExprKind::ArrayRepeat {
                            value: Box::new(elem),
                            count: Box::new(lhs),
                        },
                        origin: self.tag(span),
                    };
                    continue;
                }
            }

            lhs = Expr {
                kind: ExprKind::Binary {
                    op,
                    lhs: Box::new(lhs),
                    rhs: Box::new(rhs),
                },
                origin: self.tag(span),
            };
        }

        Ok(lhs)
    }

    pub(super) fn parse_unary(&mut self) -> Result<Expr> {
        let mut ops = Vec::new();
        while self.check(&TokenKind::Minus) || self.check(&TokenKind::Plus) {
            if self.depth + ops.len() >= MAX_NESTING {
                return Err(self.error(format!("maximum nesting depth ({MAX_NESTING}) exceeded")));
            }
            let is_neg = self.check(&TokenKind::Minus);
            let span = self.peek().span;
            self.bump();
            if is_neg {
                ops.push(span);
            }
        }
        // `~x` (bitwise complement) sits at the same level as unary `-`.
        if self.check(&TokenKind::Tilde) {
            let span = self.peek().span;
            self.bump();
            let inner = self.parse_unary()?;
            return Ok(Expr {
                kind: ExprKind::Unary {
                    op: UnOp::BitNot,
                    expr: Box::new(inner),
                },
                origin: self.tag(span),
            });
        }
        let mut expr = self.parse_power()?;
        for span in ops.into_iter().rev() {
            expr = Expr {
                kind: ExprKind::Unary {
                    op: UnOp::Neg,
                    expr: Box::new(expr),
                },
                origin: self.tag(span),
            };
        }
        Ok(expr)
    }

    // Python `**` binds tighter than unary `-` and is right-associative (`-2 ** 2 == -4`)
    pub(super) fn parse_power(&mut self) -> Result<Expr> {
        let base = self.parse_postfix()?;
        if self.check(&TokenKind::StarStar) {
            let span = self.peek().span;
            self.bump();
            self.enter_depth()?;
            let exp_res = self.parse_unary();
            self.depth -= 1;
            let exp = exp_res?;
            return Ok(Expr {
                kind: ExprKind::Binary {
                    op: BinOp::Pow,
                    lhs: Box::new(base),
                    rhs: Box::new(exp),
                },
                origin: self.tag(span),
            });
        }
        Ok(base)
    }

    pub(super) fn parse_postfix(&mut self) -> Result<Expr> {
        let mut expr = self.parse_primary()?;
        loop {
            if self.check(&TokenKind::LBracket) {
                let span = self.peek().span;
                self.bump();
                if self.check(&TokenKind::Colon) {
                    self.bump();
                    let stop = if !self.check(&TokenKind::Colon) && !self.check(&TokenKind::RBracket)
                    {
                        Some(Box::new(self.parse_expr()?))
                    } else {
                        None
                    };
                    let step = if self.check(&TokenKind::Colon) {
                        self.bump();
                        if !self.check(&TokenKind::RBracket) {
                            Some(Box::new(self.parse_expr()?))
                        } else {
                            None
                        }
                    } else {
                        None
                    };
                    self.expect(TokenKind::RBracket, "`]`")?;
                    expr = Expr {
                        kind: ExprKind::Slice {
                            target: Box::new(expr),
                            start: None,
                            stop,
                            step,
                        },
                        origin: self.tag(span),
                    };
                } else {
                    let first = self.parse_expr()?;
                    if self.check(&TokenKind::Colon) {
                        self.bump();
                        let stop =
                            if !self.check(&TokenKind::Colon) && !self.check(&TokenKind::RBracket) {
                                Some(Box::new(self.parse_expr()?))
                            } else {
                                None
                            };
                        let step = if self.check(&TokenKind::Colon) {
                            self.bump();
                            if !self.check(&TokenKind::RBracket) {
                                Some(Box::new(self.parse_expr()?))
                            } else {
                                None
                            }
                        } else {
                            None
                        };
                        self.expect(TokenKind::RBracket, "`]`")?;
                        expr = Expr {
                            kind: ExprKind::Slice {
                                target: Box::new(expr),
                                start: Some(Box::new(first)),
                                stop,
                                step,
                            },
                            origin: self.tag(span),
                        };
                    } else {
                        self.expect(TokenKind::RBracket, "`]`")?;
                        expr = Expr {
                            kind: ExprKind::Index {
                                target: Box::new(expr),
                                index: Box::new(first),
                            },
                            origin: self.tag(span),
                        };
                    }
                }
            } else if self.check(&TokenKind::Dot) {
                let span = self.peek().span;
                self.bump();
                let member = self.expect_ident("a field or method name after `.`")?;
                if self.check(&TokenKind::LParen) {
                    self.bump();
                    let (pos_args, kw_args) = self.parse_call_args(true)?;
                    expr = if kw_args.is_empty() {
                        Expr {
                            kind: ExprKind::MethodCall {
                                target: Box::new(expr),
                                method: member,
                                args: pos_args,
                            },
                            origin: self.tag(span),
                        }
                    } else {
                        Expr {
                            kind: ExprKind::MethodCallKw {
                                target: Box::new(expr),
                                method: member,
                                pos_args,
                                kw_args,
                            },
                            origin: self.tag(span),
                        }
                    };
                } else {
                    expr = Expr {
                        kind: ExprKind::Field {
                            target: Box::new(expr),
                            field: member,
                        },
                        origin: self.tag(span),
                    };
                }
            } else if self.check(&TokenKind::LParen) {
                let span = self.peek().span;
                self.bump();
                let (args, kw_args) = self.parse_call_args(false)?;
                if !kw_args.is_empty() {
                    return Err(Diagnostic::new(
                        "keyword arguments are not supported when calling a computed callee expression; bind it to a name first",
                        span,
                    ));
                }
                expr = Expr {
                    kind: ExprKind::CallExpr {
                        callee: Box::new(expr),
                        args,
                    },
                    origin: self.tag(span),
                };
            } else if self.check(&TokenKind::Question) {
                let span = self.peek().span;
                self.bump();
                if matches!(self.dialect, crate::dialect::Dialect::Compat) {
                    return Err(Diagnostic::new(
                        "`?` is native-only: compat modules raise Python exceptions; use `try`/`except` \
                         or switch the directive to `dialect=native` (see `archx explain E0802`)",
                        span,
                    ));
                }
                expr = Expr {
                    kind: ExprKind::Try {
                        expr: Box::new(expr),
                    },
                    origin: self.tag(span),
                };
            } else {
                break;
            }
        }
        Ok(expr)
    }

    pub(super) fn parse_primary(&mut self) -> Result<Expr> {
        let token = self.peek().clone();
        let span = token.span;

        match token.kind {
            TokenKind::Int(n) => {
                self.bump();
                Ok(Expr {
                    kind: ExprKind::Int(n),
                    origin: self.tag(span),
                })
            }
            TokenKind::BigInt(digits) => {
                self.bump();
                if self.dialect == crate::dialect::Dialect::Native {
                    return Err(Diagnostic::new(
                        format!(
                            "integer literal `{digits}` is too large for native `int` (i64); \
                             `# archx: dialect=compat` grows it to arbitrary precision"
                        ),
                        span,
                    ));
                }
                Ok(Expr {
                    kind: ExprKind::BigInt(digits),
                    origin: self.tag(span),
                })
            }
            TokenKind::Float(x) => {
                self.bump();
                Ok(Expr {
                    kind: ExprKind::Float(x),
                    origin: self.tag(span),
                })
            }
            TokenKind::Bool(value) => {
                self.bump();
                Ok(Expr {
                    kind: ExprKind::Bool(value),
                    origin: self.tag(span),
                })
            }
            TokenKind::NoneLit => {
                self.bump();
                Ok(Expr {
                    kind: ExprKind::NoneLit,
                    origin: self.tag(span),
                })
            }
            TokenKind::Str(s) => {
                self.bump();
                Ok(Expr {
                    kind: ExprKind::Str(s),
                    origin: self.tag(span),
                })
            }
            TokenKind::FStr(raw_parts) => {
                self.bump();
                let mut parts = Vec::with_capacity(raw_parts.len());
                for part in raw_parts {
                    let field = match part {
                        FStrTokenPart::Lit(text) => {
                            parts.push(FStrPart::Lit(text));
                            continue;
                        }
                        FStrTokenPart::Field(field) => field,
                    };
                    let expr = self.parse_fstr_subexpr(&field.expr, span)?;
                    let conversion = match field.conv {
                        Some('r') => Some(FStrConv::Repr),
                        Some('s') => Some(FStrConv::Str),
                        Some('a') => Some(FStrConv::Ascii),
                        Some(other) => {
                            return Err(Diagnostic::new(
                                format!("invalid f-string conversion `!{other}`"),
                                span,
                            ))
                        }
                        None => None,
                    };
                    let spec = match field.spec {
                        None => None,
                        Some(raw) => {
                            let raw_parts =
                                crate::lexer::split_format_spec_template(&raw).map_err(|msg| {
                                    Diagnostic::new(
                                        format!("in f-string format spec: {msg}"),
                                        span,
                                    )
                                })?;
                            let mut sparts = Vec::with_capacity(raw_parts.len());
                            for (is_expr, text) in raw_parts {
                                if is_expr {
                                    sparts.push(FStrSpecPart::Expr(
                                        self.parse_fstr_subexpr(&text, span)?,
                                    ));
                                } else {
                                    sparts.push(FStrSpecPart::Lit(text));
                                }
                            }
                            Some(sparts)
                        }
                    };
                    if conversion.is_none() && spec.is_none() && field.debug.is_none() {
                        parts.push(FStrPart::Expr(expr));
                    } else {
                        parts.push(FStrPart::Formatted {
                            expr,
                            conversion,
                            spec,
                            debug: field.debug,
                        });
                    }
                }
                Ok(Expr {
                    kind: ExprKind::FString(parts),
                    origin: self.tag(span),
                })
            }
            TokenKind::Ident(name) => {
                self.bump();
                let explicit_targs = self.try_parse_explicit_type_args();
                if self.check(&TokenKind::LParen) {
                    self.bump();
                    let (pos_args, kw_args) = self.parse_call_args(true)?;
                    if let Some(type_args) = explicit_targs {
                        Ok(Expr {
                            kind: ExprKind::CallGeneric {
                                name,
                                type_args,
                                pos_args,
                                kw_args,
                            },
                            origin: self.tag(span),
                        })
                    } else if kw_args.is_empty() {
                        Ok(Expr {
                            kind: ExprKind::Call {
                                name,
                                args: pos_args,
                            },
                            origin: self.tag(span),
                        })
                    } else {
                        Ok(Expr {
                            kind: ExprKind::CallKw {
                                name,
                                pos_args,
                                kw_args,
                            },
                            origin: self.tag(span),
                        })
                    }
                } else if name == "__name__" {
                    // AX-067: `__name__` is statically known per module. Record the source span
                    // so the top-level entry-guard folder can distinguish this from a literal,
                    // then fold it to the module's name string (no runtime global/compare).
                    self.name_refs.insert((span.line, span.col));
                    Ok(Expr {
                        kind: ExprKind::Str(self.module_name.clone()),
                        origin: self.tag(span),
                    })
                } else {
                    Ok(Expr {
                        kind: ExprKind::Var(name),
                        origin: self.tag(span),
                    })
                }
            }
            TokenKind::LBracket => {
                self.bump();
                if self.check(&TokenKind::RBracket) {
                    self.bump();
                    return Ok(Expr {
                        kind: ExprKind::ArrayLit(Vec::new()),
                        origin: self.tag(span),
                    });
                }
                let first = self.parse_expr()?;
                if self.check(&TokenKind::For) {
                    let clauses = self.parse_comp_clauses()?;
                    self.expect(TokenKind::RBracket, "`]`")?;
                    return Ok(Expr {
                        kind: ExprKind::ListComp {
                            elt: Box::new(first),
                            clauses,
                        },
                        origin: self.tag(span),
                    });
                }
                if self.check(&TokenKind::Semicolon) {
                    self.bump();
                    let count = self.parse_expr()?;
                    self.expect(TokenKind::RBracket, "`]`")?;
                    return Ok(Expr {
                        kind: ExprKind::ArrayRepeat {
                            value: Box::new(first),
                            count: Box::new(count),
                        },
                        origin: self.tag(span),
                    });
                }
                let mut elems = vec![first];
                while self.check(&TokenKind::Comma) {
                    self.bump();
                    if self.check(&TokenKind::RBracket) {
                        break;
                    }
                    elems.push(self.parse_expr()?);
                }
                self.expect(TokenKind::RBracket, "`]`")?;
                Ok(Expr {
                    kind: ExprKind::ArrayLit(elems),
                    origin: self.tag(span),
                })
            }
            TokenKind::LBrace => {
                self.bump();
                if self.check(&TokenKind::RBrace) {
                    self.bump();
                    return Ok(Expr {
                        kind: ExprKind::DictLit(Vec::new()),
                        origin: self.tag(span),
                    });
                }
                let first = self.parse_expr()?;
                if self.check(&TokenKind::Colon) {
                    self.bump();
                    let first_val = self.parse_expr()?;
                    if self.check(&TokenKind::For) {
                        let clauses = self.parse_comp_clauses()?;
                        self.expect(TokenKind::RBrace, "`}`")?;
                        return Ok(Expr {
                            kind: ExprKind::DictComp {
                                key: Box::new(first),
                                val: Box::new(first_val),
                                clauses,
                            },
                            origin: self.tag(span),
                        });
                    }
                    let mut pairs = vec![(first, first_val)];
                    while self.check(&TokenKind::Comma) {
                        self.bump();
                        if self.check(&TokenKind::RBrace) {
                            break;
                        }
                        let k = self.parse_expr()?;
                        if !self.check(&TokenKind::Colon) {
                            return Err(Diagnostic::new(
                                "expected `:` after dictionary key (mixing `k: v` and bare values in `{...}` is invalid)",
                                self.peek().span,
                            ));
                        }
                        self.bump();
                        let v = self.parse_expr()?;
                        pairs.push((k, v));
                    }
                    self.expect(TokenKind::RBrace, "`}`")?;
                    Ok(Expr {
                        kind: ExprKind::DictLit(pairs),
                        origin: self.tag(span),
                    })
                } else {
                    if self.check(&TokenKind::For) {
                        let clauses = self.parse_comp_clauses()?;
                        self.expect(TokenKind::RBrace, "`}`")?;
                        return Ok(Expr {
                            kind: ExprKind::SetComp {
                                elt: Box::new(first),
                                clauses,
                            },
                            origin: self.tag(span),
                        });
                    }
                    let mut elems = vec![first];
                    while self.check(&TokenKind::Comma) {
                        self.bump();
                        if self.check(&TokenKind::RBrace) {
                            break;
                        }
                        let e = self.parse_expr()?;
                        if self.check(&TokenKind::Colon) {
                            return Err(Diagnostic::new(
                                "unexpected `:` inside set literal `{...}`",
                                self.peek().span,
                            ));
                        }
                        elems.push(e);
                    }
                    self.expect(TokenKind::RBrace, "`}`")?;
                    Ok(Expr {
                        kind: ExprKind::SetLit(elems),
                        origin: self.tag(span),
                    })
                }
            }
            TokenKind::LParen => {
                self.bump();
                if self.check(&TokenKind::RParen) {
                    self.bump();
                    return Ok(Expr {
                        kind: ExprKind::TupleLit(Vec::new()),
                        origin: self.tag(span),
                    });
                }
                let first = self.parse_expr()?;
                if self.check(&TokenKind::For) {
                    let clauses = self.parse_comp_clauses()?;
                    self.expect(TokenKind::RParen, "`)`")?;
                    return Ok(Expr {
                        kind: ExprKind::GenExpr {
                            elt: Box::new(first),
                            clauses,
                        },
                        origin: self.tag(span),
                    });
                }
                if self.check(&TokenKind::Comma) {
                    self.bump();
                    let mut elems = vec![first];
                    while !self.check(&TokenKind::RParen) {
                        elems.push(self.parse_expr()?);
                        if self.check(&TokenKind::Comma) {
                            self.bump();
                        } else {
                            break;
                        }
                    }
                    self.expect(TokenKind::RParen, "`)`")?;
                    Ok(Expr {
                        kind: ExprKind::TupleLit(elems),
                        origin: self.tag(span),
                    })
                } else {
                    self.expect(TokenKind::RParen, "`)`")?;
                    Ok(first)
                }
            }
            _ => Err(Diagnostic::new(
                format!("expected an expression, found {}", token.kind.describe()),
                span,
            )),
        }
    }

}
