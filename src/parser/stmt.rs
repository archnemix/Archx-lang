//! Statement parsing: assignments, control flow (`if`/`while`/`for`/`match`), patterns,
//! blocks, and loop-`else`. Methods on `Parser`; the expression grammar is in `expr`.
use super::*;

impl Parser {
    pub(super) fn parse_stmt(&mut self) -> Result<Stmt> {
        let span = self.peek().span;

        // Imports are declarations, not statements: they bind module names at the top level and
        // are resolved before codegen (AX-030). Inside a function body they are rejected with a
        // pointer to the top level rather than misparsed as a name expression. (`import`/`from`
        // are ordinary identifiers in the lexer, so this only triggers on the unambiguous shape
        // `import <name>…` / `from <name>…`.)
        if matches!(&self.peek().kind, TokenKind::Ident(k) if k == "import" || k == "from")
            && matches!(&self.peek_at(1).kind, TokenKind::Ident(_) | TokenKind::Star)
        {
            return Err(self.error(
                "E0304: `import` is only allowed at the top level of a module (move it above the function definition)",
            ));
        }

        // A bare string expression is a Python docstring / no-op statement: parse it, then drop
        // it. (`"..."` on its own line has no runtime effect in Python.)
        if matches!(self.peek().kind, TokenKind::Str(_)) {
            let expr = self.parse_expr()?;
            self.expect(TokenKind::Newline, "a newline after the string literal")?;
            // Only a bare string literal is a docstring/no-op. `"ab"[5]` or `"x".split("")`
            // start with the same token but have runtime effects (and can raise), so keep them
            // as expression statements.
            if matches!(expr.kind, ExprKind::Str(_)) {
                return Ok(Stmt {
                    kind: StmtKind::Pass,
                    origin: self.tag(expr.span),
                });
            }
            return Ok(Stmt {
                kind: StmtKind::Expr(expr),
                origin: self.tag(span),
            });
        }

        // AX-050: nested `def`/`fn` declarations are statements inside a function body. The
        // parser records them verbatim; the monomorphizer/lambda pass lifts each into a closure
        // body with leading capture parameters and lowers the statement to a local binding.
        if self.check(&TokenKind::Func) || self.check(&TokenKind::NativeFn) {
            let func = self.parse_func_after_decorators(crate::ast::SafetyOptOuts::default())?;
            if func.params.iter().any(|p| p.kind != ParamKind::Normal) {
                return Err(Diagnostic::new(
                    "nested functions do not support variadic or keyword-only parameters yet (define the function at module scope)",
                    func.span,
                ));
            }
            if func.type_params.is_empty() {
                if crate::ast::stmts_contain_yield(&func.body) {
                    return Err(Diagnostic::new(
                        "nested generator functions are not supported yet; define the generator at module scope",
                        func.span,
                    ));
                }
                return Ok(Stmt {
                    kind: StmtKind::LocalFunc(Box::new(func)),
                    origin: self.tag(span),
                });
            }
            return Err(Diagnostic::new(
                "nested functions cannot declare type parameters (define the generic at module scope)",
                func.span,
            ));
        }
        if self.check(&TokenKind::At) {
            return Err(Diagnostic::new(
                "decorators on nested functions are not supported; define the function at module scope",
                span,
            ));
        }
        if matches!(&self.peek().kind, TokenKind::Ident(k) if k == "nonlocal")
            && matches!(&self.peek_at(1).kind, TokenKind::Ident(_))
        {
            return Err(Diagnostic::new(
                "`nonlocal` rebinding is not supported yet (captured variables are read-only snapshots in this version)",
                span,
            ));
        }

        if self.check(&TokenKind::Pass) {
            self.bump();
            self.expect(TokenKind::Newline, "a newline after `pass`")?;
            return Ok(Stmt {
                kind: StmtKind::Pass,
                origin: self.tag(span),
            });
        }

        if self.check(&TokenKind::Assert) {
            self.bump();
            let cond = self.parse_expr()?;
            let msg = if self.check(&TokenKind::Comma) {
                self.bump();
                Some(self.parse_expr()?)
            } else {
                None
            };
            self.expect(TokenKind::Newline, "a newline after `assert`")?;
            return Ok(Stmt {
                kind: StmtKind::Assert { cond, msg },
                origin: self.tag(span),
            });
        }

        if self.check(&TokenKind::Raise) {
            if matches!(self.dialect, crate::dialect::Dialect::Native) {
                return Err(Diagnostic::new(
                    "`raise` is a compat-dialect feature: native code reports failures by trapping with exit code 101; use `Result[T, E]` or switch the module to `dialect=compat` (see `archx explain E0801`)",
                    span,
                ));
            }
            self.bump();
            let exc = if self.check(&TokenKind::Newline)
                || self.check(&TokenKind::Semicolon)
                || self.check(&TokenKind::Eof)
            {
                None
            } else {
                Some(self.parse_expr()?)
            };
            if matches!(&self.peek().kind, TokenKind::Ident(k) if k == "from") {
                return Err(Diagnostic::new(
                    "E0301: `raise ... from ...` exception chaining is not supported yet",
                    self.peek().span,
                ));
            }
            self.expect(TokenKind::Newline, "a newline after `raise`")?;
            return Ok(Stmt {
                kind: StmtKind::Raise { exc },
                origin: self.tag(span),
            });
        }

        if self.check(&TokenKind::Try) {
            if matches!(self.dialect, crate::dialect::Dialect::Native) {
                return Err(Diagnostic::new(
                    "`try`/`except`/`finally` is a compat-dialect feature: native code reports failures by trapping with exit code 101; use `Result[T, E]` or switch the module to `dialect=compat` (see `archx explain E0801`)",
                    span,
                ));
            }
            return self.parse_try_stmt(span);
        }

        if self.check(&TokenKind::Global) {
            self.bump();
            let mut names = vec![self.expect_ident("a variable name")?];
            while self.check(&TokenKind::Comma) {
                self.bump();
                names.push(self.expect_ident("a variable name")?);
            }
            self.expect(TokenKind::Newline, "a newline after `global`")?;
            return Ok(Stmt {
                kind: StmtKind::Global { names },
                origin: self.tag(span),
            });
        }

        if self.check(&TokenKind::Del) {
            self.bump();
            let name = self.expect_ident("a variable name")?;
            // `del xs[i]` / `del d[k]` removes one element/entry (AX-026).
            if self.check(&TokenKind::LBracket) {
                self.bump();
                let index = self.parse_expr()?;
                self.expect(TokenKind::RBracket, "`]` after the `del` index")?;
                self.expect(TokenKind::Newline, "a newline after `del`")?;
                let ispan = self.tag(span);
                return Ok(Stmt {
                    kind: StmtKind::DelIndex {
                        target: Box::new(Expr {
                            kind: ExprKind::Var(name),
                            origin: ispan,
                        }),
                        index: Box::new(index),
                    },
                    origin: ispan,
                });
            }
            self.expect(TokenKind::Newline, "a newline after `del`")?;
            return Ok(Stmt {
                kind: StmtKind::Del { name },
                origin: self.tag(span),
            });
        }

        if self.check(&TokenKind::Let) {
            self.bump();
            if self.check(&TokenKind::LParen) {
                self.bump();
                let mut targets = vec![self.expect_ident("a variable name")?];
                self.expect(TokenKind::Comma, "`,` in tuple `let` destructuring")?;
                while !self.check(&TokenKind::RParen) {
                    targets.push(self.expect_ident("a variable name")?);
                    if !self.check(&TokenKind::Comma) {
                        break;
                    }
                    self.bump();
                }
                self.expect(TokenKind::RParen, "`)`")?;
                self.expect(TokenKind::Eq, "`=`")?;
                let value = self.parse_tuple_or_expr()?;
                self.expect(TokenKind::Newline, "a newline after the statement")?;
                return Ok(Stmt {
                    kind: StmtKind::TupleAssign { targets, value },
                    origin: self.tag(span),
                });
            }
            let name = self.expect_ident("a variable name")?;
            if self.check(&TokenKind::Comma) {
                let mut targets = vec![name];
                while self.check(&TokenKind::Comma) {
                    self.bump();
                    if self.check(&TokenKind::Eq) {
                        break;
                    }
                    targets.push(self.expect_ident("a variable name")?);
                }
                self.expect(TokenKind::Eq, "`=`")?;
                let value = self.parse_tuple_or_expr()?;
                self.expect(TokenKind::Newline, "a newline after the statement")?;
                return Ok(Stmt {
                    kind: StmtKind::TupleAssign { targets, value },
                    origin: self.tag(span),
                });
            }
            let ty = if self.check(&TokenKind::Colon) {
                self.bump();
                Some(self.parse_type()?)
            } else {
                None
            };
            self.expect(TokenKind::Eq, "`=`")?;
            let value = self.parse_tuple_or_expr()?;
            self.expect(TokenKind::Newline, "a newline after the statement")?;
            return Ok(Stmt {
                kind: StmtKind::Let { name, ty, value },
                origin: self.tag(span),
            });
        }

        // Python PEP 526 annotated variable declaration: `x: int = 0` / `xs: list[int] = []`
        if matches!(&self.peek().kind, TokenKind::Ident(_)) && self.peek_at(1).kind == TokenKind::Colon {
            let name = self.expect_ident("a variable name")?;
            self.bump(); // `:`
            let ty = self.parse_type()?;
            self.expect(TokenKind::Eq, "`=` after type annotation")?;
            let value = self.parse_tuple_or_expr()?;
            self.expect(TokenKind::Newline, "a newline after the statement")?;
            return Ok(Stmt {
                kind: StmtKind::Let {
                    name,
                    ty: Some(ty),
                    value,
                },
                origin: self.tag(span),
            });
        }

        if self.check(&TokenKind::Return) {
            self.bump();
            let value = if self.check(&TokenKind::Newline) {
                None
            } else if self.check(&TokenKind::NoneLit) && self.peek_at(1).kind == TokenKind::Newline {
                self.bump();
                None
            } else {
                Some(self.parse_tuple_or_expr()?)
            };
            self.expect(TokenKind::Newline, "a newline after the statement")?;
            return Ok(Stmt {
                kind: StmtKind::Return(value),
                origin: self.tag(span),
            });
        }

        // Python 3.10+ soft keyword `match <subject>:`
        if matches!(&self.peek().kind, TokenKind::Ident(k) if k == "match") {
            let saved = self.pos;
            self.bump();
            let is_match_header = if let Ok(subj) = self.parse_tuple_or_expr() {
                if self.check(&TokenKind::Colon) && self.peek_at(1).kind == TokenKind::Newline {
                    Some(subj)
                } else {
                    None
                }
            } else {
                None
            };
            if let Some(subject) = is_match_header {
                return self.parse_match_tail(span, subject);
            }
            self.pos = saved;
        }

        if self.check(&TokenKind::If) {
            self.bump();
            return self.parse_if_tail(span, "if");
        }

        if self.check(&TokenKind::While) {
            self.bump();
            let cond = self.parse_expr()?;
            self.expect(TokenKind::Colon, "`:`")?;
            self.expect(
                TokenKind::Newline,
                "a newline after the `while` condition",
            )?;
            self.expect(TokenKind::Indent, "an indented `while` body")?;
            let body = self.parse_block_body()?;
            self.expect(TokenKind::Dedent, "the end of the `while` body")?;
            if body.is_empty() {
                return Err(Diagnostic::new("`while` body cannot be empty", span));
            }
            let loop_stmt = Stmt {
                kind: StmtKind::While {
                    cond,
                    body,
                    else_body: None,
                },
                origin: self.tag(span),
            };
            // `while ... else:` attaches exactly like `for ... else:` (AX-026).
            return self.maybe_parse_loop_else(loop_stmt);
        }

        if self.check(&TokenKind::For) {
            self.bump();
            let mut loop_vars = Vec::new();
            if self.check(&TokenKind::LParen) {
                self.bump();
                loop_vars.push(self.expect_ident("a loop variable name")?);
                while self.check(&TokenKind::Comma) {
                    self.bump();
                    if self.check(&TokenKind::RParen) {
                        break;
                    }
                    loop_vars.push(self.expect_ident("a loop variable name")?);
                }
                self.expect(TokenKind::RParen, "`)`")?;
            } else {
                loop_vars.push(self.expect_ident("a loop variable name")?);
                while self.check(&TokenKind::Comma) {
                    self.bump();
                    if self.check(&TokenKind::In) {
                        break;
                    }
                    loop_vars.push(self.expect_ident("a loop variable name")?);
                }
            }

            if loop_vars.len() >= 2 {
                self.expect(TokenKind::In, "`in`")?;
                let iter_expr = self.parse_expr()?;
                self.expect(TokenKind::Colon, "`:`")?;
                self.expect(TokenKind::Newline, "a newline after the `for` header")?;
                self.expect(TokenKind::Indent, "an indented `for` body")?;
                let body = self.parse_block_body()?;
                self.expect(TokenKind::Dedent, "the end of the `for` body")?;
                if body.is_empty() {
                    return Err(Diagnostic::new("`for` body cannot be empty", span));
                }
                if let ExprKind::Call { ref name, ref args } = iter_expr.kind {
                    if name == "zip" {
                        if args.len() != loop_vars.len() {
                            return Err(Diagnostic::new(
                                format!(
                                    "`zip(...)` supplies {} iterables, but `for` unpacks {} variables",
                                    args.len(),
                                    loop_vars.len()
                                ),
                                iter_expr.span,
                            ));
                        }
                        let ExprKind::Call { args, .. } = iter_expr.kind else {
                            unreachable!()
                        };
                        return self.maybe_parse_loop_else(Stmt {
                            kind: StmtKind::ForZip {
                                vars: loop_vars,
                                iters: args,
                                body,
                                else_body: None,
                            },
                            origin: self.tag(span),
                        });
                    }
                }
                if loop_vars.len() == 2 {
                    let elem_var = loop_vars.pop().unwrap();
                    let var = loop_vars.pop().unwrap();
                    let loop_stmt = match iter_expr.kind {
                        ExprKind::Call { name, mut args } if name == "enumerate" => {
                            if args.is_empty() || args.len() > 2 {
                                return Err(Diagnostic::new(
                                    "`enumerate()` expects 1 or 2 arguments (`enumerate(seq[, start])`)",
                                    iter_expr.origin.span,
                                ));
                            }
                            let start = if args.len() == 2 {
                                Some(args.remove(1))
                            } else {
                                None
                            };
                            let iter = args.remove(0);
                            Stmt {
                                kind: StmtKind::ForEnumerate {
                                    idx_var: var,
                                    elem_var,
                                    iter,
                                    start,
                                    body,
                                    else_body: None,
                                },
                                origin: self.tag(span),
                            }
                        }
                        ExprKind::MethodCall {
                            target,
                            method,
                            args,
                        } if method == "items" && args.is_empty() => Stmt {
                            kind: StmtKind::ForDictItems {
                                key_var: var,
                                val_var: elem_var,
                                dict: *target,
                                body,
                                else_body: None,
                            },
                            origin: self.tag(span),
                        },
                        other => Stmt {
                            kind: StmtKind::ForDictItems {
                                key_var: var,
                                val_var: elem_var,
                                dict: Expr {
                                    kind: other,
                                    origin: self.tag(iter_expr.origin.span),
                                },
                                body,
                                else_body: None,
                            },
                            origin: self.tag(span),
                        },
                    };
                    return self.maybe_parse_loop_else(loop_stmt);
                }
                return self.maybe_parse_loop_else(Stmt {
                    kind: StmtKind::ForTupleUnpack {
                        vars: loop_vars,
                        iter: iter_expr,
                        body,
                        else_body: None,
                    },
                    origin: self.tag(span),
                });
            }

            let var = loop_vars.pop().unwrap();

            self.expect(TokenKind::In, "`in`")?;
            let first = self.parse_expr()?;
            if self.check(&TokenKind::DotDot) {
                self.bump();
                let end = self.parse_expr()?;
                let step = if matches!(&self.peek().kind, TokenKind::Ident(k) if k == "step") {
                    self.bump();
                    Some(self.parse_expr()?)
                } else {
                    None
                };
                self.expect(TokenKind::Colon, "`:`")?;
                self.expect(TokenKind::Newline, "a newline after the `for` header")?;
                self.expect(TokenKind::Indent, "an indented `for` body")?;
                let body = self.parse_block_body()?;
                self.expect(TokenKind::Dedent, "the end of the `for` body")?;
                if body.is_empty() {
                    return Err(Diagnostic::new("`for` body cannot be empty", span));
                }
                return self.maybe_parse_loop_else(Stmt {
                    kind: StmtKind::For {
                        var,
                        start: first,
                        end,
                        step,
                        body,
                        else_body: None,
                    },
                    origin: self.tag(span),
                });
            }

            if matches!(&first.kind, ExprKind::Call { name, .. } if name == "range") {
                let rspan = first.span;
                let args = match first.kind {
                    ExprKind::Call { args, .. } => args,
                    _ => unreachable!(),
                };
                let (start, end, step) = match args.len() {
                    1 => {
                        let mut it = args.into_iter();
                        (
                            Expr {
                                kind: ExprKind::Int(0),
                                origin: self.tag(rspan),
                            },
                            it.next().unwrap(),
                            None,
                        )
                    }
                    2 => {
                        let mut it = args.into_iter();
                        (it.next().unwrap(), it.next().unwrap(), None)
                    }
                    3 => {
                        let mut it = args.into_iter();
                        (
                            it.next().unwrap(),
                            it.next().unwrap(),
                            Some(it.next().unwrap()),
                        )
                    }
                    _ => {
                        return Err(Diagnostic::new(
                            "`range()` expects 1, 2, or 3 arguments",
                            rspan,
                        ));
                    }
                };
                self.expect(TokenKind::Colon, "`:`")?;
                self.expect(TokenKind::Newline, "a newline after the `for` header")?;
                self.expect(TokenKind::Indent, "an indented `for` body")?;
                let body = self.parse_block_body()?;
                self.expect(TokenKind::Dedent, "the end of the `for` body")?;
                if body.is_empty() {
                    return Err(Diagnostic::new("`for` body cannot be empty", span));
                }
                return self.maybe_parse_loop_else(Stmt {
                    kind: StmtKind::For {
                        var,
                        start,
                        end,
                        step,
                        body,
                        else_body: None,
                    },
                    origin: self.tag(span),
                });
            }

            self.expect(TokenKind::Colon, "`:`")?;
            self.expect(TokenKind::Newline, "a newline after the `for` header")?;
            self.expect(TokenKind::Indent, "an indented `for` body")?;
            let body = self.parse_block_body()?;
            self.expect(TokenKind::Dedent, "the end of the `for` body")?;
            if body.is_empty() {
                return Err(Diagnostic::new("`for` body cannot be empty", span));
            }
            return self.maybe_parse_loop_else(Stmt {
                kind: StmtKind::ForEach {
                    var,
                    iter: first,
                    body,
                    else_body: None,
                },
                origin: self.tag(span),
            });
        }

        if self.check(&TokenKind::With) {
            self.bump();
            self.expect(TokenKind::Region, "`region` after `with`")?;
            self.expect(TokenKind::Colon, "`:`")?;
            self.expect(TokenKind::Newline, "a newline after `with region:`")?;
            self.expect(TokenKind::Indent, "an indented `with region` body")?;
            let body = self.parse_block_body()?;
            self.expect(TokenKind::Dedent, "the end of the `with region` body")?;
            if body.is_empty() {
                return Err(Diagnostic::new("`with region` body cannot be empty", span));
            }
            return Ok(Stmt {
                kind: StmtKind::Region { body },
                origin: self.tag(span),
            });
        }

        if self.check(&TokenKind::Region) {
            self.bump();
            self.expect(TokenKind::Colon, "`:`")?;
            self.expect(TokenKind::Newline, "a newline after `region:`")?;
            self.expect(TokenKind::Indent, "an indented `region` body")?;
            let body = self.parse_block_body()?;
            self.expect(TokenKind::Dedent, "the end of the `region` body")?;
            if body.is_empty() {
                return Err(Diagnostic::new("`region` body cannot be empty", span));
            }
            return Ok(Stmt {
                kind: StmtKind::Region { body },
                origin: self.tag(span),
            });
        }

        if self.check(&TokenKind::Break) {
            self.bump();
            self.expect(TokenKind::Newline, "a newline after `break`")?;
            return Ok(Stmt {
                kind: StmtKind::Break,
                origin: self.tag(span),
            });
        }

        if self.check(&TokenKind::Continue) {
            self.bump();
            self.expect(TokenKind::Newline, "a newline after `continue`")?;
            return Ok(Stmt {
                kind: StmtKind::Continue,
                origin: self.tag(span),
            });
        }

        let lhs = self.parse_expr()?;

        // Bare comma-separated tuple unpacking: `a, b = expr` / `x, y = y, x`
        if self.check(&TokenKind::Comma) {
            let ExprKind::Var(first_var) = lhs.kind else {
                return Err(Diagnostic::new(
                    "tuple unpacking targets must be variable names",
                    lhs.span,
                ));
            };
            let mut targets = vec![first_var];
            while self.check(&TokenKind::Comma) {
                self.bump();
                targets.push(self.expect_ident("a variable name in tuple unpacking")?);
            }
            self.expect(TokenKind::Eq, "`=` after tuple unpacking targets")?;
            let value = self.parse_tuple_or_expr()?;
            self.expect(TokenKind::Newline, "a newline after tuple assignment")?;
            return Ok(Stmt {
                kind: StmtKind::TupleAssign { targets, value },
                origin: self.tag(span),
            });
        }

        let assign_op = match &self.peek().kind {
            TokenKind::Eq => Some(None),
            TokenKind::PlusEq => Some(Some(BinOp::Add)),
            TokenKind::MinusEq => Some(Some(BinOp::Sub)),
            TokenKind::StarEq => Some(Some(BinOp::Mul)),
            TokenKind::StarStarEq => Some(Some(BinOp::Pow)),
            TokenKind::SlashEq => Some(Some(BinOp::Div)),
            TokenKind::SlashSlashEq => Some(Some(BinOp::FloorDiv)),
            TokenKind::PercentEq => Some(Some(BinOp::Mod)),
            _ => None,
        };

        if let Some(op) = assign_op {
            let eq_span = self.peek().span;
            self.bump();
            if op.is_none() {
                if let ExprKind::TupleLit(items) = &lhs.kind {
                    if !items.is_empty() {
                        let mut targets = Vec::with_capacity(items.len());
                        for item in items {
                            if let ExprKind::Var(v) = &item.kind {
                                targets.push(v.clone());
                            } else {
                                return Err(Diagnostic::new(
                                    "tuple unpacking targets must be variable names",
                                    item.span,
                                ));
                            }
                        }
                        let value = self.parse_tuple_or_expr()?;
                        self.expect(TokenKind::Newline, "a newline after tuple assignment")?;
                        return Ok(Stmt {
                            kind: StmtKind::TupleAssign { targets, value },
                            origin: self.tag(span),
                        });
                    }
                }
            }
            let target = match lhs.kind {
                ExprKind::Var(name) => AssignTarget::Var(name),
                ExprKind::Index { target, index } => AssignTarget::Index { target, index },
                ExprKind::Field { target, field } => AssignTarget::Field { target, field },
                // `xs[a:b] = ys` (AX-026)
                ExprKind::Slice {
                    target,
                    start,
                    stop,
                    step,
                } => AssignTarget::Slice {
                    target,
                    start,
                    stop,
                    step,
                },
                _ => {
                    return Err(Diagnostic::new(
                        "left-hand side of assignment must be a variable, field, or array element",
                        eq_span,
                    ));
                }
            };
            let value = if op.is_none() {
                self.parse_tuple_or_expr()?
            } else {
                self.parse_expr()?
            };
            self.expect(TokenKind::Newline, "a newline after the assignment")?;
            return Ok(Stmt {
                kind: StmtKind::Assign { target, op, value },
                origin: self.tag(span),
            });
        }

        self.expect(TokenKind::Newline, "a newline after the statement")?;
        Ok(Stmt {
            kind: StmtKind::Expr(lhs),
            origin: self.tag(span),
        })
    }

    pub(super) fn parse_tuple_or_expr(&mut self) -> Result<Expr> {
        let first = self.parse_expr()?;
        if !self.check(&TokenKind::Comma) {
            return Ok(first);
        }
        let span = first.span;
        let mut elems = vec![first];
        while self.check(&TokenKind::Comma) {
            self.bump();
            if self.check(&TokenKind::Newline)
                || self.check(&TokenKind::Colon)
                || self.check(&TokenKind::Eof)
            {
                break;
            }
            elems.push(self.parse_expr()?);
        }
        Ok(Expr {
            kind: ExprKind::TupleLit(elems),
            origin: self.tag(span),
        })
    }

    pub(super) fn parse_match_tail(&mut self, span: Span, subject: Expr) -> Result<Stmt> {
        self.enter_depth()?;
        let res = self.parse_match_tail_inner(span, subject);
        self.depth -= 1;
        res
    }

    pub(super) fn parse_match_tail_inner(&mut self, span: Span, subject: Expr) -> Result<Stmt> {
        self.expect(TokenKind::Colon, "`:` after `match` subject")?;
        self.expect(TokenKind::Newline, "a newline after `match` header")?;
        self.expect(TokenKind::Indent, "an indented `match` body")?;

        let mut cases = Vec::new();
        loop {
            self.skip_newlines();
            if self.check(&TokenKind::Dedent) || self.check(&TokenKind::Eof) {
                break;
            }
            let cspan = self.peek().span;
            if !matches!(&self.peek().kind, TokenKind::Ident(k) if k == "case") {
                return Err(Diagnostic::new(
                    format!("expected `case` arm inside `match`, found {}", self.peek().kind.describe()),
                    cspan,
                ));
            }
            self.bump(); // `case`
            let pattern = self.parse_pattern()?;
            let guard = if self.check(&TokenKind::If) {
                self.bump();
                Some(self.parse_expr()?)
            } else {
                None
            };
            self.expect(TokenKind::Colon, "`:` after `case` pattern")?;
            self.expect(TokenKind::Newline, "a newline after `case` header")?;
            self.expect(TokenKind::Indent, "an indented `case` body")?;
            let body = self.parse_block_body()?;
            self.expect(TokenKind::Dedent, "the end of the `case` body")?;
            if body.is_empty() {
                return Err(Diagnostic::new("`case` body cannot be empty", cspan));
            }
            cases.push(MatchCase {
                pattern,
                guard,
                body,
                span: cspan,
            });
        }

        self.expect(TokenKind::Dedent, "the end of the `match` body")?;
        if cases.is_empty() {
            return Err(Diagnostic::new("`match` must have at least one `case` arm", span));
        }
        Ok(Stmt {
            kind: StmtKind::Match { subject, cases },
            origin: self.tag(span),
        })
    }

    pub(super) fn parse_pattern(&mut self) -> Result<Pattern> {
        self.enter_depth()?;
        let res = self.parse_or_pattern();
        self.depth -= 1;
        res
    }

    pub(super) fn parse_or_pattern(&mut self) -> Result<Pattern> {
        let first = self.parse_single_pattern()?;
        if !self.check(&TokenKind::Pipe) {
            return Ok(first);
        }
        let span = self.peek().span;
        let mut alts = vec![first];
        while self.check(&TokenKind::Pipe) {
            self.bump();
            alts.push(self.parse_single_pattern()?);
        }
        Ok(Pattern::Or(alts, span))
    }

    pub(super) fn parse_single_pattern(&mut self) -> Result<Pattern> {
        let tok = self.peek().clone();
        let span = tok.span;
        match tok.kind {
            TokenKind::NoneLit => {
                self.bump();
                Ok(Pattern::NonePat(span))
            }
            TokenKind::Bool(b) => {
                self.bump();
                Ok(Pattern::Bool(b, span))
            }
            TokenKind::Int(n) => {
                self.bump();
                Ok(Pattern::Int(n, span))
            }
            TokenKind::Float(x) => {
                self.bump();
                Ok(Pattern::Float(x, span))
            }
            TokenKind::Minus => {
                self.bump();
                match self.peek().kind {
                    TokenKind::Int(n) => {
                        self.bump();
                        Ok(Pattern::Int(n.wrapping_neg(), span))
                    }
                    TokenKind::Float(x) => {
                        self.bump();
                        Ok(Pattern::Float(-x, span))
                    }
                    _ => Err(Diagnostic::new(
                        "expected numeric literal after `-` in pattern",
                        span,
                    )),
                }
            }
            TokenKind::Str(s) => {
                self.bump();
                Ok(Pattern::Str(s, span))
            }
            TokenKind::LParen | TokenKind::LBracket => {
                let close = if tok.kind == TokenKind::LParen {
                    TokenKind::RParen
                } else {
                    TokenKind::RBracket
                };
                let close_desc = if tok.kind == TokenKind::LParen { "`)`" } else { "`]`" };
                self.bump();
                if self.check(&close) {
                    self.bump();
                    return Ok(Pattern::Tuple(Vec::new(), span));
                }
                let first = self.parse_pattern()?;
                if tok.kind == TokenKind::LParen && !self.check(&TokenKind::Comma) {
                    self.expect(close, close_desc)?;
                    return Ok(first);
                }
                let mut elems = vec![first];
                while self.check(&TokenKind::Comma) {
                    self.bump();
                    if self.check(&close) {
                        break;
                    }
                    elems.push(self.parse_pattern()?);
                }
                self.expect(close, close_desc)?;
                Ok(Pattern::Tuple(elems, span))
            }
            TokenKind::Ident(name) if name == "_" => {
                self.bump();
                Ok(Pattern::Wildcard(span))
            }
            TokenKind::Ident(name) => {
                self.bump();
                if self.check(&TokenKind::Dot) {
                    self.bump();
                    let variant = self.expect_ident("an enum variant name after `.`")?;
                    let mut args = Vec::new();
                    if self.check(&TokenKind::LParen) {
                        self.bump();
                        while !self.check(&TokenKind::RParen) {
                            args.push(self.parse_pattern()?);
                            if self.check(&TokenKind::Comma) {
                                self.bump();
                            } else {
                                break;
                            }
                        }
                        self.expect(TokenKind::RParen, "`)`")?;
                    }
                    Ok(Pattern::EnumVariant {
                        enum_name: name,
                        variant,
                        args,
                        span,
                    })
                } else if (name == "Ok" || name == "Err") && self.check(&TokenKind::LParen) {
                    // AX-048: bare `Ok(x)` / `Err(e)` patterns match `Result` arms.
                    self.bump();
                    let mut args = Vec::new();
                    while !self.check(&TokenKind::RParen) {
                        args.push(self.parse_pattern()?);
                        if self.check(&TokenKind::Comma) {
                            self.bump();
                        } else {
                            break;
                        }
                    }
                    self.expect(TokenKind::RParen, "`)`")?;
                    Ok(Pattern::EnumVariant {
                        enum_name: "Result".to_string(),
                        variant: name,
                        args,
                        span,
                    })
                } else {
                    Ok(Pattern::Bind(name, span))
                }
            }
            _ => Err(Diagnostic::new(
                format!("expected a match pattern, found {}", tok.kind.describe()),
                span,
            )),
        }
    }

    pub(super) fn parse_if_tail(&mut self, span: Span, keyword: &str) -> Result<Stmt> {
        self.enter_depth()?;
        let res = self.parse_if_tail_inner(span, keyword);
        self.depth -= 1;
        res
    }

    pub(super) fn parse_if_tail_inner(&mut self, span: Span, keyword: &str) -> Result<Stmt> {
        // Iterative `elif` chain. The recursive form kept one
        // `parse_if_tail`/`parse_if_tail_inner` frame pair alive per branch, so
        // a 22-branch chain (the AX-060 fuzz shape) already exhausted the ~1MiB
        // Windows main-thread stack in debug builds before later passes ran.
        // Collect the branches on the heap, then fold them into the nested
        // `If`/`else_body` shape every later pass expects. Each extra branch
        // still charges one depth level against `MAX_NESTING` exactly as the
        // recursive form did (see the `enter_depth` call in `parse_if_tail`
        // for the outermost branch), so the documented nesting bound and its
        // error are unchanged.
        let mut branches: Vec<(Span, Expr, Vec<Stmt>)> = Vec::new();
        let mut else_body: Option<Vec<Stmt>> = None;
        let mut cur_span = span;
        let mut cur_keyword = keyword;
        loop {
            if !branches.is_empty() {
                self.depth += 1;
                if self.depth > MAX_NESTING {
                    self.depth -= 1;
                    return Err(
                        self.error(format!("maximum nesting depth ({MAX_NESTING}) exceeded"))
                    );
                }
            }
            let cond = self.parse_expr()?;
            self.expect(TokenKind::Colon, "`:`")?;
            self.expect(
                TokenKind::Newline,
                &format!("a newline after the `{cur_keyword}` condition"),
            )?;
            self.expect(
                TokenKind::Indent,
                &format!("an indented `{cur_keyword}` body"),
            )?;

            let then_body = self.parse_block_body()?;
            self.expect(
                TokenKind::Dedent,
                &format!("the end of the `{cur_keyword}` body"),
            )?;

            if then_body.is_empty() {
                return Err(Diagnostic::new(
                    format!("`{cur_keyword}` body cannot be empty"),
                    cur_span,
                ));
            }
            branches.push((cur_span, cond, then_body));

            if self.check(&TokenKind::Elif) {
                cur_span = self.peek().span;
                self.bump();
                cur_keyword = "elif";
                continue;
            }
            if self.check(&TokenKind::Else) {
                let else_span = self.peek().span;
                self.bump();
                self.expect(TokenKind::Colon, "`:`")?;
                self.expect(TokenKind::Newline, "a newline after `else:`")?;
                self.expect(TokenKind::Indent, "an indented `else` body")?;

                let body = self.parse_block_body()?;
                self.expect(TokenKind::Dedent, "the end of the `else` body")?;

                if body.is_empty() {
                    return Err(Diagnostic::new("`else` body cannot be empty", else_span));
                }
                else_body = Some(body);
            }
            break;
        }
        // Return the depth levels charged above; `parse_if_tail` releases the
        // outermost branch's level.
        self.depth -= branches.len() - 1;

        let mut folded = else_body;
        for (bspan, cond, then_body) in branches.into_iter().rev() {
            folded = Some(vec![Stmt {
                kind: StmtKind::If {
                    cond,
                    then_body,
                    else_body: folded,
                },
                origin: self.tag(bspan),
            }]);
        }
        // `branches` is never empty (the loop parses at least one branch), so
        // the fold always produced the outermost statement.
        let outermost = folded
            .and_then(|mut v| if v.len() == 1 { Some(v.pop().unwrap()) } else { None })
            .expect("if/elif chain fold yields the outermost statement");
        Ok(outermost)
    }

    /// `for ...: <body> else: <else_body>` — wraps the loop so codegen can run the `else` only
    /// when the loop left through normal completion (Python's `for/else`).
    /// Parses the optional `else:` block of a `for` loop and attaches it to the loop itself,
    /// so the loop stays a loop for every later pass (scope, returns, mutation analysis).
    pub(super) fn maybe_parse_loop_else(&mut self, mut loop_stmt: Stmt) -> Result<Stmt> {
        self.skip_newlines();
        if !matches!(&self.peek().kind, TokenKind::Else) {
            return Ok(loop_stmt);
        }
        let span = self.peek().span;
        self.bump();
        self.expect(TokenKind::Colon, "`:` after `else`")?;
        self.expect(TokenKind::Newline, "a newline after `else:`")?;
        self.expect(TokenKind::Indent, "an indented `else` body")?;
        let else_body = self.parse_block_body()?;
        self.expect(TokenKind::Dedent, "the end of the `else` body")?;
        if else_body.is_empty() {
            return Err(Diagnostic::new("`else` body cannot be empty", span));
        }
        match &mut loop_stmt.kind {
            StmtKind::For { else_body: slot, .. }
            | StmtKind::ForEach { else_body: slot, .. }
            | StmtKind::ForEnumerate { else_body: slot, .. }
            | StmtKind::ForDictItems { else_body: slot, .. }
            | StmtKind::ForZip { else_body: slot, .. }
            | StmtKind::ForTupleUnpack { else_body: slot, .. }
            | StmtKind::While { else_body: slot, .. } => *slot = Some(else_body),
            _ => {
                return Err(Diagnostic::new(
                    "`else` is only supported on `for` and `while` loops",
                    span,
                ))
            }
        }
        Ok(loop_stmt)
    }

    /// `try: <body> [except ...: <body>]* [else: <body>] [finally: <body>]` (AX-047).
    /// The module dialect was already checked by the caller; only compat reaches here.
    fn parse_try_stmt(&mut self, span: Span) -> Result<Stmt> {
        self.bump(); // `try`
        self.expect(TokenKind::Colon, "`:` after `try`")?;
        self.expect(TokenKind::Newline, "a newline after `try:`")?;
        self.expect(TokenKind::Indent, "an indented `try` body")?;
        let body = self.parse_block_body()?;
        self.expect(TokenKind::Dedent, "the end of the `try` body")?;
        if body.is_empty() {
            return Err(Diagnostic::new("`try` body cannot be empty", span));
        }

        let mut handlers = Vec::new();
        while self.check(&TokenKind::Except) {
            let hspan = self.peek().span;
            self.bump(); // `except`
            let mut types = Vec::new();
            if !self.check(&TokenKind::Colon) {
                if self.check(&TokenKind::LParen) {
                    self.bump();
                    while !self.check(&TokenKind::RParen) {
                        let tname = self.parse_exception_type_name()?;
                        self.validate_exception_type_name(&tname, hspan)?;
                        types.push(tname);
                        if self.check(&TokenKind::Comma) {
                            self.bump();
                            if self.check(&TokenKind::RParen) {
                                break;
                            }
                        } else {
                            break;
                        }
                    }
                    self.expect(TokenKind::RParen, "`)` after the exception type tuple")?;
                    if types.is_empty() {
                        return Err(Diagnostic::new(
                            "E0301: exception type tuple cannot be empty; use bare `except:` to catch everything",
                            hspan,
                        ));
                    }
                } else {
                    let tname = self.parse_exception_type_name()?;
                    self.validate_exception_type_name(&tname, hspan)?;
                    types.push(tname);
                }
            }
            let name = if matches!(&self.peek().kind, TokenKind::Ident(k) if k == "as") {
                self.bump();
                Some(self.parse_exception_type_name_as("a variable name after `as`")?)
            } else {
                None
            };
            self.expect(TokenKind::Colon, "`:` after the `except` clause")?;
            self.expect(TokenKind::Newline, "a newline after the `except` header")?;
            self.expect(TokenKind::Indent, "an indented `except` body")?;
            let hbody = self.parse_block_body()?;
            self.expect(TokenKind::Dedent, "the end of the `except` body")?;
            if hbody.is_empty() {
                return Err(Diagnostic::new("`except` body cannot be empty", hspan));
            }
            if types.is_empty() {
                // Record that a bare handler appeared; any following except is rejected by the
                // check at the top of the next iteration.
                handlers.push(ExceptHandler {
                    types,
                    name,
                    body: hbody,
                    span: hspan,
                });
                if self.check(&TokenKind::Except) {
                    return Err(Diagnostic::new(
                        "E0301: bare `except:` must be the last handler",
                        self.peek().span,
                    ));
                }
            } else {
                handlers.push(ExceptHandler {
                    types,
                    name,
                    body: hbody,
                    span: hspan,
                });
            }
        }

        let else_body = if self.check(&TokenKind::Else) {
            if handlers.is_empty() {
                return Err(Diagnostic::new(
                    "E0301: `else` on `try` requires at least one `except` clause",
                    self.peek().span,
                ));
            }
            let espan = self.peek().span;
            self.bump();
            self.expect(TokenKind::Colon, "`:` after `else`")?;
            self.expect(TokenKind::Newline, "a newline after `else:`")?;
            self.expect(TokenKind::Indent, "an indented `else` body")?;
            let eb = self.parse_block_body()?;
            self.expect(TokenKind::Dedent, "the end of the `else` body")?;
            if eb.is_empty() {
                return Err(Diagnostic::new("`else` body cannot be empty", espan));
            }
            Some(eb)
        } else {
            None
        };

        let finally_body = if self.check(&TokenKind::Finally) {
            let fspan = self.peek().span;
            self.bump();
            self.expect(TokenKind::Colon, "`:` after `finally`")?;
            self.expect(TokenKind::Newline, "a newline after `finally:`")?;
            self.expect(TokenKind::Indent, "an indented `finally` body")?;
            let fb = self.parse_block_body()?;
            self.expect(TokenKind::Dedent, "the end of the `finally` body")?;
            if fb.is_empty() {
                return Err(Diagnostic::new("`finally` body cannot be empty", fspan));
            }
            Some(fb)
        } else {
            None
        };

        if handlers.is_empty() && finally_body.is_none() {
            return Err(Diagnostic::new(
                "E0301: `try` requires at least one `except` or `finally` clause",
                span,
            ));
        }

        Ok(Stmt {
            kind: StmtKind::Try {
                body,
                handlers,
                else_body,
                finally_body,
            },
            origin: self.tag(span),
        })
    }

    fn validate_exception_type_name(&self, name: &str, span: Span) -> Result<()> {
        if !crate::exceptions::is_exception_name(name) {
            return Err(Diagnostic::new(
                format!(
                    "E0503: unknown type `{name}` in `except` clause; built-in exceptions are: {}",
                    crate::exceptions::supported_names()
                ),
                span,
            ));
        }
        Ok(())
    }

    fn parse_exception_type_name(&mut self) -> Result<String> {
        self.parse_exception_type_name_as("an exception type name")
    }

    fn parse_exception_type_name_as(&mut self, what: &str) -> Result<String> {
        let token = self.peek().clone();
        match token.kind {
            TokenKind::Ident(name) => {
                self.bump();
                Ok(name)
            }
            _ => Err(Diagnostic::new(
                format!("E0301: expected {what}, found {}", token.kind.describe()),
                token.span,
            )),
        }
    }

    pub(super) fn parse_block_body(&mut self) -> Result<Vec<Stmt>> {
        self.enter_depth()?;
        let mut body = Vec::new();
        loop {
            self.skip_newlines();
            if self.check(&TokenKind::Dedent) || self.check(&TokenKind::Eof) {
                break;
            }
            match self.parse_stmt() {
                Ok(s) => body.push(s),
                Err(e) => {
                    self.depth -= 1;
                    return Err(e);
                }
            }
        }
        self.depth -= 1;
        Ok(body)
    }

}
