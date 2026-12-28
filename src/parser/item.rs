//! Item parsing: imports, `struct`/`class` + methods, `enum`, `fn`/`def`/`func` with
//! decorators and type parameters. Methods on `Parser`; the type grammar is in `typ`,
//! statements in `stmt`, expressions in `expr`.
use super::*;

impl Parser {
    /// `import a.b` / `from a.b import ...` at the top level? Both keywords are ordinary
    /// identifiers in the lexer (so `import = 3` stays a legal assignment), which is why the
    /// second token must be an identifier or `*` before this commits to an import declaration.
    pub(super) fn is_import_decl(&self) -> bool {
        match &self.peek().kind {
            TokenKind::Ident(k) if k == "import" || k == "from" => matches!(
                &self.peek_at(1).kind,
                TokenKind::Ident(_) | TokenKind::Star
            ),
            _ => false,
        }
    }

    /// Parses one top-level import declaration (AX-030): `import a.b`, `import a.b as x`,
    /// `from a.b import f`, `from a.b import f as g, h`. Star imports are rejected: every binding
    /// a module introduces must be nameable in the source, so `from m import *` is never allowed.
    pub(super) fn parse_import(&mut self) -> Result<crate::ast::ImportDecl> {
        let span = self.peek().span;
        let is_from = matches!(&self.peek().kind, TokenKind::Ident(k) if k == "from");
        self.bump(); // `import` or `from`
        let path = self.parse_dotted_path()?;
        if !is_from {
            let alias = if matches!(&self.peek().kind, TokenKind::Ident(k) if k == "as") {
                self.bump();
                Some(self.parse_import_ident("a name after `as`")?)
            } else {
                None
            };
            self.expect(TokenKind::Newline, "a newline after the import")?;
            return Ok(crate::ast::ImportDecl {
                path,
                alias,
                names: None,
                span,
            });
        }
        // `from a.b import ...`
        match &self.peek().kind {
            TokenKind::Ident(k) if k == "import" => {
                self.bump();
            }
            _ => {
                return Err(self.error(
                    "E0301: expected `import` after the `from` module path",
                ))
            }
        }
        let mut names = Vec::new();
        loop {
            if self.check(&TokenKind::Star) {
                return Err(self.error(
                    "E0301: `from m import *` is not supported — name each import explicitly so every binding is visible in the source",
                ));
            }
            let name_span = self.peek().span;
            let name = self.parse_import_ident("a name in the import list")?;
            let alias = if matches!(&self.peek().kind, TokenKind::Ident(k) if k == "as") {
                self.bump();
                Some(self.parse_import_ident("a name after `as`")?)
            } else {
                None
            };
            names.push(crate::ast::ImportName {
                name,
                alias,
                span: name_span,
            });
            if self.check(&TokenKind::Comma) {
                self.bump();
                continue;
            }
            break;
        }
        self.expect(TokenKind::Newline, "a newline after the import list")?;
        Ok(crate::ast::ImportDecl {
            path,
            alias: None,
            names: Some(names),
            span,
        })
    }

    /// `a` or `a.b.c` — one or more identifiers joined by dots.
    pub(super) fn parse_dotted_path(&mut self) -> Result<Vec<String>> {
        let mut path = vec![self.parse_import_ident("a module name")?];
        while self.check(&TokenKind::Dot) {
            self.bump();
            path.push(self.parse_import_ident("a module name after `.`")?);
        }
        Ok(path)
    }

    /// An identifier inside an import declaration, with an E0301 that says what was expected
    /// (the shared `expect_ident` message shape has no classify rule, which would render E0901).
    pub(super) fn parse_import_ident(&mut self, what: &str) -> Result<String> {
        let token = self.peek().clone();
        match token.kind {
            TokenKind::Ident(name) => {
                self.bump();
                Ok(name)
            }
            _ => Err(self.error(format!(
                "E0301: expected {what}, found {}",
                token.kind.describe()
            ))),
        }
    }

    pub(super) fn parse_enum(&mut self, is_pub: bool) -> Result<EnumDef> {
        let span = self.peek().span;
        self.bump(); // `enum`
        let name = self.expect_ident("an enum name")?;
        self.expect(TokenKind::Colon, "`:`")?;
        self.expect(TokenKind::Newline, "a newline after enum header")?;
        self.expect(TokenKind::Indent, "an indented enum body")?;

        let mut variants = Vec::new();
        loop {
            self.skip_newlines();
            if self.check(&TokenKind::Dedent) || self.check(&TokenKind::Eof) {
                break;
            }
            if self.check(&TokenKind::Pass) {
                self.bump();
                self.expect(TokenKind::Newline, "a newline after `pass`")?;
                continue;
            }
            let vspan = self.peek().span;
            let vname = self.expect_ident("an enum variant name")?;
            let mut fields = Vec::new();
            if self.check(&TokenKind::LParen) {
                self.bump();
                while !self.check(&TokenKind::RParen) {
                    let fty = if matches!(&self.peek().kind, TokenKind::Ident(_))
                        && self.peek_at(1).kind == TokenKind::Colon
                    {
                        self.bump(); // field label
                        self.bump(); // `:`
                        self.parse_type()?
                    } else {
                        self.parse_type()?
                    };
                    if fty == Type::Void {
                        return Err(Diagnostic::new(
                            "enum variant payload field cannot have type `None` / `void`",
                            vspan,
                        ));
                    }
                    fields.push(fty);
                    if self.check(&TokenKind::Comma) {
                        self.bump();
                    } else {
                        break;
                    }
                }
                self.expect(TokenKind::RParen, "`)`")?;
            }
            self.expect(TokenKind::Newline, "a newline after enum variant")?;
            variants.push(EnumVariant {
                name: vname,
                fields,
                span: vspan,
            });
        }

        self.expect(TokenKind::Dedent, "the end of the enum body")?;
        if variants.is_empty() {
            return Err(Diagnostic::new("enum must have at least one variant", span));
        }
        Ok(EnumDef {
            name,
            variants,
            is_pub,
            span,
        })
    }

    pub(super) fn parse_type_params(&mut self) -> Result<Vec<String>> {
        if !self.check(&TokenKind::LBracket) {
            return Ok(Vec::new());
        }
        let span = self.peek().span;
        self.bump(); // `[`
        let mut params = Vec::new();
        while !self.check(&TokenKind::RBracket) {
            let tp = self.expect_ident("a type parameter name")?;
            if params.contains(&tp) {
                return Err(Diagnostic::new(
                    format!("duplicate type parameter `{tp}`"),
                    span,
                ));
            }
            // Optional PEP 695 bound: `def f[T: int](...)` or `def f[T: (int, float)](...)`
            if self.check(&TokenKind::Colon) {
                self.bump();
                if self.check(&TokenKind::LParen) {
                    self.bump();
                    while !self.check(&TokenKind::RParen) {
                        let _ = self.parse_type()?;
                        if self.check(&TokenKind::Comma) {
                            self.bump();
                        } else {
                            break;
                        }
                    }
                    self.expect(TokenKind::RParen, "`)`")?;
                } else {
                    let _ = self.parse_type()?;
                }
            }
            params.push(tp);
            if self.check(&TokenKind::Comma) {
                self.bump();
            } else {
                break;
            }
        }
        self.expect(TokenKind::RBracket, "`]` after type parameters")?;
        if params.is_empty() {
            return Err(Diagnostic::new(
                "type parameter list `[...]` cannot be empty",
                span,
            ));
        }
        Ok(params)
    }

    pub(super) fn parse_struct(&mut self, is_pub: bool) -> Result<StructDef> {
        let span = self.peek().span;
        let is_class = self.check(&TokenKind::Class);
        if !is_class && !self.check(&TokenKind::Struct) {
            return Err(self.error("expected `class` or `struct`"));
        }
        self.bump(); // `class` or `struct`
        let name = self.expect_ident("a class/struct name")?;
        let type_params = self.parse_type_params()?;
        // AX-052: optional base list `class B(A):` / `class C(A, Trait):`.
        let mut bases = Vec::new();
        if self.check(&TokenKind::LParen) {
            self.bump();
            while !self.check(&TokenKind::RParen) {
                let bspan = self.peek().span;
                let base = self.expect_ident("a base class or trait name")?;
                if bases.contains(&base) {
                    return Err(Diagnostic::new(
                        format!("duplicate base `{base}` in `{name}`"),
                        bspan,
                    ));
                }
                bases.push(base);
                if self.check(&TokenKind::Comma) {
                    self.bump();
                } else {
                    break;
                }
            }
            self.expect(TokenKind::RParen, "`)` after the base list")?;
        }
        self.expect(TokenKind::Colon, "`:`")?;
        self.expect(TokenKind::Newline, "a newline after class/struct header")?;
        self.expect(TokenKind::Indent, "an indented class/struct body")?;

        let mut fields = Vec::new();
        let mut methods = Vec::new();
        loop {
            self.skip_newlines();
            if self.check(&TokenKind::Dedent) || self.check(&TokenKind::Eof) {
                break;
            }
            if self.check(&TokenKind::Pass) {
                self.bump();
                self.expect(TokenKind::Newline, "a newline after `pass`")?;
                continue;
            }
            if self.check(&TokenKind::Func)
                || self.check(&TokenKind::NativeFn)
                || self.check(&TokenKind::At)
            {
                methods.push(self.parse_method(&name)?);
                continue;
            }
            let field_name = self.expect_ident("a field name or `def` method")?;
            self.expect(TokenKind::Colon, "`:`")?;
            let ty = self.parse_type()?;
            self.expect(TokenKind::Newline, "a newline after field declaration")?;
            fields.push(Param {
                name: field_name,
                ty,
                default: None,
                kind: ParamKind::Normal,
            });
        }

        self.expect(TokenKind::Dedent, "the end of the class/struct body")?;
        if fields.is_empty() {
            if let Some(init_m) = methods.iter().find(|m| m.name == "__init__") {
                fields = infer_fields_from_init(init_m);
            }
        }
        if fields.is_empty() && bases.is_empty() && methods.is_empty() {
            return Err(Diagnostic::new(
                "class/struct must have at least one field",
                span,
            ));
        }

        Ok(StructDef {
            name,
            type_params,
            fields,
            methods,
            bases,
            is_class,
            is_pub,
            span,
        })
    }

    /// AX-052: parses a `trait` / `protocol` / `interface` declaration. Methods have signatures
    /// only: `def area(self) -> float` (optionally followed by `: pass` or `: ...`).
    pub(super) fn parse_trait(&mut self, is_pub: bool) -> Result<TraitDef> {
        let span = self.peek().span;
        self.bump(); // `trait` / `protocol` / `interface`
        let name = self.expect_ident("a trait name")?;
        let mut bases = Vec::new();
        if self.check(&TokenKind::LParen) {
            self.bump();
            while !self.check(&TokenKind::RParen) {
                let bspan = self.peek().span;
                let base = self.expect_ident("a parent trait name")?;
                if bases.contains(&base) {
                    return Err(Diagnostic::new(
                        format!("duplicate parent trait `{base}` in `{name}`"),
                        bspan,
                    ));
                }
                bases.push(base);
                if self.check(&TokenKind::Comma) {
                    self.bump();
                } else {
                    break;
                }
            }
            self.expect(TokenKind::RParen, "`)` after the parent trait list")?;
        }
        self.expect(TokenKind::Colon, "`:`")?;
        self.expect(TokenKind::Newline, "a newline after trait header")?;
        self.expect(TokenKind::Indent, "an indented trait body")?;

        let mut methods = Vec::new();
        loop {
            self.skip_newlines();
            if self.check(&TokenKind::Dedent) || self.check(&TokenKind::Eof) {
                break;
            }
            if self.check(&TokenKind::Pass) {
                self.bump();
                self.expect(TokenKind::Newline, "a newline after `pass`")?;
                continue;
            }
            if !self.check(&TokenKind::Func) && !self.check(&TokenKind::NativeFn) {
                return Err(Diagnostic::new(
                    "a trait body contains only method signatures (or `pass`)",
                    self.peek().span,
                ));
            }
            let mspan = self.peek().span;
            self.bump(); // `def` / `fn`
            let mname = self.expect_ident("a trait method name")?;
            if methods.iter().any(|m: &TraitMethod| m.name == mname) {
                return Err(Diagnostic::new(
                    format!("method `{mname}` is declared more than once in trait `{name}`"),
                    mspan,
                ));
            }
            self.expect(TokenKind::LParen, "`(`")?;
            if self.check(&TokenKind::RParen) {
                return Err(Diagnostic::new(
                    format!("trait method `{name}.{mname}` must take `self` as its first parameter"),
                    mspan,
                ));
            }
            let first = self.expect_ident("`self`")?;
            if first != "self" {
                return Err(Diagnostic::new(
                    format!("trait method `{name}.{mname}` must name its first parameter `self`"),
                    mspan,
                ));
            }
            if self.check(&TokenKind::Colon) {
                self.bump();
                let t = self.parse_type()?;
                if t != Type::Struct(name.clone()) && t != Type::Any {
                    return Err(Diagnostic::new(
                        format!("`self` in `{name}.{mname}` must have type `{name}`"),
                        mspan,
                    ));
                }
            }
            let mut params = Vec::new();
            while self.check(&TokenKind::Comma) {
                self.bump();
                if self.check(&TokenKind::RParen) {
                    break;
                }
                let pname = self.expect_ident("a parameter name")?;
                let pty = if self.check(&TokenKind::Colon) {
                    self.bump();
                    self.parse_type()?
                } else {
                    Type::Any
                };
                params.push(Param {
                    name: pname,
                    ty: pty,
                    default: None,
                    kind: ParamKind::Normal,
                });
            }
            self.expect(TokenKind::RParen, "`)`")?;
            let ret = if self.check(&TokenKind::Arrow) {
                self.bump();
                Some(self.parse_type()?)
            } else if self.dialect == crate::dialect::Dialect::Compat {
                // Pythonic protocol methods without a return annotation return a dynamic value.
                Some(Type::Any)
            } else {
                None
            };
            // Optional stub marker: `: pass`, `: ...` (or a colon then indented `pass`/`...`).
            if self.check(&TokenKind::Colon) {
                self.bump();
                if self.check(&TokenKind::Newline) {
                    self.bump();
                    if self.check(&TokenKind::Indent) {
                        self.bump();
                        while self.check(&TokenKind::Newline) {
                            self.bump();
                        }
                        if self.check(&TokenKind::Pass) {
                            self.bump();
                        } else if self.check(&TokenKind::DotDot) {
                            self.bump();
                            if self.check(&TokenKind::Dot) {
                                self.bump();
                            }
                        } else {
                            return Err(Diagnostic::new(
                                "a trait method has no body; write `pass` or `...` as its stub",
                                self.peek().span,
                            ));
                        }
                        self.skip_newlines();
                        self.expect(TokenKind::Dedent, "the end of the trait method stub")?;
                    }
                } else if self.check(&TokenKind::Pass) {
                    self.bump();
                } else if self.check(&TokenKind::DotDot) {
                    self.bump();
                    if self.check(&TokenKind::Dot) {
                        self.bump();
                    }
                }
            }
            self.expect(TokenKind::Newline, "a newline after the trait method signature")?;
            methods.push(TraitMethod {
                name: mname,
                params,
                ret,
                span: mspan,
            });
        }
        self.expect(TokenKind::Dedent, "the end of the trait body")?;
        Ok(TraitDef {
            name,
            bases,
            methods,
            is_pub,
            span,
        })
    }

    pub(super) fn parse_method(&mut self, struct_name: &str) -> Result<Func> {
        let safety = self.parse_decorators()?;
        let span = self.peek().span;
        if self.check(&TokenKind::NativeFn) || self.check(&TokenKind::Func) {
            self.bump();
        } else {
            return Err(Diagnostic::new(
                "expected `def` or `fn` for a method",
                span,
            ));
        }
        let name = self.expect_ident("a method name")?;
        let type_params = self.parse_type_params()?;
        self.expect(TokenKind::LParen, "`(`")?;

        let mut params = Vec::new();
        if self.check(&TokenKind::RParen) {
            return Err(Diagnostic::new(
                format!("method `{name}` on `{struct_name}` must take `self` as its first parameter"),
                span,
            ));
        }

        let first_name = self.expect_ident("`self`")?;
        if first_name != "self" {
            return Err(Diagnostic::new(
                format!("method `{name}` on `{struct_name}` must name its first parameter `self`"),
                span,
            ));
        }
        let self_ty = if self.check(&TokenKind::Colon) {
            self.bump();
            let t = self.parse_type()?;
            let valid_self = t == Type::Struct(struct_name.to_string())
                || matches!(&t, Type::GenericInst { name: gn, .. } if gn == struct_name);
            if !valid_self {
                return Err(Diagnostic::new(
                    format!("`self` in `{struct_name}.{name}` must have type `{struct_name}`"),
                    span,
                ));
            }
            Type::Struct(struct_name.to_string())
        } else {
            Type::Struct(struct_name.to_string())
        };
        params.push(Param {
            name: "self".to_string(),
            ty: self_ty,
            default: None,
            kind: ParamKind::Normal,
        });

        while self.check(&TokenKind::Comma) {
            self.bump();
            if self.check(&TokenKind::RParen) {
                break;
            }
            let param_name = self.expect_ident("a parameter name")?;
            let ty = if self.check(&TokenKind::Colon) {
                self.bump();
                self.parse_type()?
            } else {
                Type::Any
            };
            // `param: T = default`
            let default = if self.check(&TokenKind::Eq) {
                self.bump();
                Some(self.parse_expr()?)
            } else {
                None
            };
            params.push(Param {
                name: param_name,
                ty,
                default,
                kind: ParamKind::Normal,
            });
        }

        self.expect(TokenKind::RParen, "`)`")?;

        let explicit_arrow = self.check(&TokenKind::Arrow);
        let mut ret = if explicit_arrow {
            self.bump();
            Some(self.parse_type()?)
        } else {
            None
        };

        self.expect(TokenKind::Colon, "`:`")?;
        self.expect(TokenKind::Newline, "a newline after method signature")?;
        self.expect(TokenKind::Indent, "an indented method body")?;
        let body = self.parse_block_body()?;
        self.expect(TokenKind::Dedent, "the end of the method body")?;
        if body.is_empty() {
            return Err(Diagnostic::new("method body cannot be empty", span));
        }
        if crate::ast::stmts_contain_yield(&body) {
            return Err(Diagnostic::new(
                "generator methods are not supported yet; define a top-level generator function",
                span,
            ));
        }
        if !explicit_arrow && stmts_have_value_return(&body) {
            ret = Some(Type::Any);
        }

        let globals = collect_global_decls(&body);
        // A method inherits its module's contract (AX-015): compat modules hold boxed dynamic
        // methods, native modules typed ones.
        let abi = match self.dialect {
            crate::dialect::Dialect::Compat => crate::ast::FuncAbi::Compat,
            crate::dialect::Dialect::Native => crate::ast::FuncAbi::Native,
        };
        Ok(Func {
            name,
            type_params,
            params,
            ret,
            body,
            globals,
            abi,
            // A method's reachability is governed by its enclosing type's `pub`, not its own.
            is_pub: false,
            is_script_main: false,
            safety,
            span,
        })
    }

    /// True when the next tokens are `pub fn` (AX-031). `pub` also marks `class`/`struct`,
    /// `enum`, and module constants — those heads are detected in `parse_program` — and
    /// everywhere else `pub` is an ordinary identifier, so no lookahead ambiguity is possible.
    pub(super) fn is_pub_fn(&self) -> bool {
        matches!(&self.peek().kind, TokenKind::Ident(k) if k == "pub")
            && self.peek_at(1).kind == TokenKind::NativeFn
    }

    /// Parses the `@archx.*` decorator lines that may precede a function or method (AX-022).
    ///
    /// Three safety opt-outs exist — `@archx.boundscheck(False)`,
    /// `@archx.negative_index(False)`, `@archx.overflow(assume)` — and every one of them requires
    /// an `@archx.unsafe("reason")` marker on the same function (the proof obligation; `E0803`
    /// when missing). The compat dialect rejects the opt-outs with `E0802`, decided by the
    /// divergence matrix rather than by a local `if`.
    pub(super) fn parse_decorators(&mut self) -> Result<crate::ast::SafetyOptOuts> {
        let mut safety = crate::ast::SafetyOptOuts::default();
        let mut first_span: Option<Span> = None;
        while self.check(&TokenKind::At) {
            let span = self.peek().span;
            first_span.get_or_insert(span);
            self.bump(); // `@`
            let ns = self.expect_ident("a decorator (only `@archx.<name>(...)` decorators exist)")?;
            if ns != "archx" {
                return Err(Diagnostic::new(
                    format!("unknown decorator namespace `@{ns}`: only `@archx.*` decorators exist"),
                    span,
                ));
            }
            self.expect(TokenKind::Dot, "`.` after `@archx`")?;
            let name_span = self.peek().span;
            let name = self.expect_ident("the decorator name after `@archx.`")?;
            self.expect(TokenKind::LParen, "`(` after the decorator name")?;

            // Compat rejection goes through the matrix row, exactly like `wrapping_*` (AX-016).
            let reject_in_compat = |rule: crate::dialect_rules::Rule,
                                    what: &str,
                                    span: Span|
             -> Result<()> {
                if matches!(
                    crate::dialect_rules::value(rule, self.dialect),
                    crate::dialect_rules::RuleValue::Rejected
                ) {
                    return Err(Diagnostic::new(
                        format!(
                            "`@archx.{what}` is native-only: a `compat` module promises CPython \
                             semantics, where this check is not optional. Change the directive to \
                             `dialect=native`, or remove the opt-out"
                        ),
                        span,
                    ));
                }
                Ok(())
            };

            match name.as_str() {
                "unsafe" => {
                    let text = match self.peek().kind.clone() {
                        TokenKind::Str(v) => {
                            self.bump();
                            v
                        }
                        _ => {
                            return Err(Diagnostic::new(
                                "`@archx.unsafe` takes a string: the proof obligation, e.g. \
                                 `@archx.unsafe(\"i < len(xs) from the loop range\")`",
                                name_span,
                            ))
                        }
                    };
                    if text.trim().is_empty() {
                        return Err(Diagnostic::new(
                            "`@archx.unsafe` requires a non-empty proof: say *why* the disabled check cannot fire",
                            name_span,
                        ));
                    }
                    if safety.unsafe_proof.is_some() {
                        return Err(Diagnostic::new("duplicate `@archx.unsafe` marker", name_span));
                    }
                    safety.unsafe_proof = Some((text, span));
                }
                "boundscheck" | "negative_index" => {
                    let (slot, rule): (
                        &mut Option<Span>,
                        crate::dialect_rules::Rule,
                    ) = if name == "boundscheck" {
                        (
                            &mut safety.boundscheck_off,
                            crate::dialect_rules::Rule::BoundsCheckOptOut,
                        )
                    } else {
                        (
                            &mut safety.negative_index_off,
                            crate::dialect_rules::Rule::NegativeIndexOptOut,
                        )
                    };
                    reject_in_compat(rule, &format!("{name}(False)"), span)?;
                    match self.peek().kind {
                        TokenKind::Bool(false) => {
                            self.bump();
                        }
                        _ => {
                            return Err(Diagnostic::new(
                                format!(
                                    "`@archx.{name}` only accepts `False`: the checks are on by \
                                     default, so only disabling them needs a decorator"
                                ),
                                name_span,
                            ))
                        }
                    }
                    if slot.is_some() {
                        return Err(Diagnostic::new(
                            format!("duplicate `@archx.{name}` decorator"),
                            name_span,
                        ));
                    }
                    *slot = Some(span);
                }
                "overflow" => {
                    reject_in_compat(
                        crate::dialect_rules::Rule::OverflowAssumeOptOut,
                        "overflow(assume)",
                        span,
                    )?;
                    let arg = self.expect_ident("`assume` (the only `@archx.overflow` argument)")?;
                    if arg != "assume" {
                        return Err(Diagnostic::new(
                            format!("`@archx.overflow` only accepts `assume`, found `{arg}`"),
                            name_span,
                        ));
                    }
                    if safety.overflow_assume.is_some() {
                        return Err(Diagnostic::new(
                            "duplicate `@archx.overflow` decorator",
                            name_span,
                        ));
                    }
                    safety.overflow_assume = Some(span);
                }
                other => {
                    return Err(Diagnostic::new(
                        format!(
                            "unknown decorator `@archx.{other}`: the decorators are \
                             `@archx.unsafe`, `@archx.boundscheck`, `@archx.negative_index`, \
                             `@archx.overflow`"
                        ),
                        name_span,
                    ));
                }
            }
            self.expect(TokenKind::RParen, "`)` after the decorator argument")?;
            self.expect(TokenKind::Newline, "a newline after the decorator")?;
        }

        if !safety.is_default() && safety.unsafe_proof.is_none() {
            return Err(Diagnostic::new(
                "safety opt-outs require an `@archx.unsafe(\"reason\")` marker on the same \
                 function: the reason is the proof obligation and is recorded in the build \
                 manifest. See `archx explain E0803`",
                first_span.unwrap_or_else(|| self.peek().span),
            ));
        }
        Ok(safety)
    }

    /// True when the next tokens are `extern "C" fn` (AX-044). `extern` stays an ordinary
    /// identifier everywhere else, so a script variable named `extern` still parses; the string
    /// literal plus `fn` makes the declaration unambiguous.
    pub(super) fn is_extern_decl(&self) -> bool {
        matches!(&self.peek().kind, TokenKind::Ident(k) if k == "extern")
            && matches!(&self.peek_at(1).kind, TokenKind::Str(_))
            && self.peek_at(2).kind == TokenKind::NativeFn
    }

    /// Parses a bodyless `@archx.unsafe("reason") extern "C" fn name(params) -> ret` declaration
    /// (AX-044). The declaration ends at the newline; every parameter is `name: type` with an
    /// optional trailing `@owned`/`@borrowed` ownership annotation (default borrowed). The
    /// construct is native-only (`E0801`), and the `@archx.unsafe` marker is mandatory (`E0803`).
    pub(super) fn parse_extern(
        &mut self,
        safety: crate::ast::SafetyOptOuts,
    ) -> Result<crate::ast::ExternDecl> {
        let span = self.peek().span;
        self.bump(); // `extern`
        let abi = match self.peek().kind.clone() {
            TokenKind::Str(text) => {
                self.bump();
                text
            }
            _ => {
                return Err(Diagnostic::new(
                    "E0301: `extern` must name an ABI string after it: write `extern \"C\"`",
                    span,
                ))
            }
        };
        if abi != "C" {
            return Err(Diagnostic::new(
                format!("E0301: unsupported extern ABI `{abi}`: only `extern \"C\"` is supported"),
                span,
            ));
        }
        if matches!(self.dialect, crate::dialect::Dialect::Compat) {
            return Err(Diagnostic::new(
                "`extern \"C\"` is native-only: a `compat` module promises CPython semantics and \
                 cannot call raw C. Change the directive to `dialect=native`, or remove the \
                 declaration. See `archx explain E0802`",
                span,
            ));
        }
        if safety.unsafe_proof.is_none() {
            return Err(Diagnostic::new(
                "E0803: `extern \"C\"` declarations require an `@archx.unsafe(\"reason\")` marker \
                 on the same declaration: the reason is the proof obligation and is recorded in \
                 the build manifest. See `archx explain E0803`",
                span,
            ));
        }
        self.expect(TokenKind::NativeFn, "`fn` after `extern \"C\"`")?;
        let name = self.expect_ident("a function name")?;
        if self.check(&TokenKind::LBracket) {
            return Err(Diagnostic::new(
                "E0301: an `extern \"C\"` declaration cannot have type parameters",
                self.peek().span,
            ));
        }
        self.expect(TokenKind::LParen, "`(`")?;
        let mut params = Vec::new();
        let mut param_owned = Vec::new();
        if !self.check(&TokenKind::RParen) {
            loop {
                if self.check(&TokenKind::RParen) {
                    break;
                }
                let pname = self.expect_ident("a parameter name")?;
                if !self.check(&TokenKind::Colon) {
                    return Err(Diagnostic::new(
                        "E0301: an `extern \"C\"` parameter must declare its C type (`name: cstr`, `name: int`, ...)",
                        self.peek().span,
                    ));
                }
                self.bump(); // `:`
                let ty = self.parse_type()?;
                let mut owned = false;
                if self.check(&TokenKind::At) {
                    self.bump(); // `@`
                    let ann_span = self.peek().span;
                    let ann = self.expect_ident("an ownership annotation (`owned` or `borrowed`)")?;
                    match ann.as_str() {
                        "owned" => owned = true,
                        "borrowed" => owned = false,
                        other => {
                            return Err(Diagnostic::new(
                                format!(
                                    "E0301: unknown ownership annotation `@{other}`: use `@owned` or `@borrowed`"
                                ),
                                ann_span,
                            ))
                        }
                    }
                    if owned && !matches!(ty, Type::CStr | Type::Ptr) {
                        return Err(Diagnostic::new(
                            "E0301: `@owned` only applies to `cstr` or `ptr` parameters (the C \
                             function cannot take ownership of a scalar)",
                            ann_span,
                        ));
                    }
                }
                if self.check(&TokenKind::Eq) {
                    return Err(Diagnostic::new(
                        "E0301: an `extern \"C\"` parameter cannot have a default value",
                        self.peek().span,
                    ));
                }
                params.push(Param {
                    name: pname,
                    ty,
                    default: None,
                    kind: ParamKind::Normal,
                });
                param_owned.push(owned);
                if self.check(&TokenKind::Comma) {
                    self.bump();
                } else {
                    break;
                }
            }
        }
        self.expect(TokenKind::RParen, "`)`")?;
        let ret = if self.check(&TokenKind::Arrow) {
            self.bump();
            Some(self.parse_type()?)
        } else {
            None
        };
        match &self.peek().kind {
            TokenKind::Newline => {
                self.bump();
            }
            TokenKind::Eof => {}
            TokenKind::Semicolon => {
                self.bump();
            }
            other => {
                return Err(Diagnostic::new(
                    format!(
                        "E0301: an `extern \"C\"` declaration is bodyless and ends at the newline, found {}",
                        other.describe()
                    ),
                    self.peek().span,
                ))
            }
        }
        Ok(crate::ast::ExternDecl {
            name,
            params,
            ret,
            param_owned,
            safety,
            span,
        })
    }

    pub(super) fn parse_func(&mut self) -> Result<Func> {
        let safety = self.parse_decorators()?;
        self.parse_func_after_decorators(safety)
    }

    pub(super) fn parse_func_after_decorators(
        &mut self,
        safety: crate::ast::SafetyOptOuts,
    ) -> Result<Func> {
        let span = self.peek().span;

        let is_pub = self.is_pub_fn();
        if is_pub {
            self.bump(); // `pub`
        }
        // AX-015: `def` and `fn` both introduce a function; the *module dialect* decides the
        // ABI (the AX-016 divergence matrix holds no function-definition row, so there is no
        // per-keyword behavioral split to enforce). `fn` is the idiomatic native spelling,
        // `def`/`func` the compat one, and `pub fn` additionally exports the symbol to other
        // modules (AX-031): it gets external linkage and a module-qualified ABI name in codegen.
        if self.check(&TokenKind::NativeFn) || self.check(&TokenKind::Func) {
            self.bump();
        } else {
            return Err(Diagnostic::new("`def` or `fn`", span));
        }
        // The recorded ABI follows the module dialect — the keyword expresses intent, the
        // contract comes from the dialect.
        let abi = match self.dialect {
            crate::dialect::Dialect::Compat => crate::ast::FuncAbi::Compat,
            crate::dialect::Dialect::Native => crate::ast::FuncAbi::Native,
        };
        let name = self.expect_ident("a function name")?;
        let type_params = self.parse_type_params()?;
        self.expect(TokenKind::LParen, "`(`")?;

        let mut params = Vec::new();
        // AX-054: Python parameter grammar. Normal positional-or-keyword parameters come first;
        // `*name` (or bare `*`) switches to keyword-only parameters; `**name` must be last.
        let mut kw_only_mode = false;
        let mut seen_varargs = false;
        let mut seen_kwargs = false;
        let mut bare_star = false;
        let mut kwonly_after_bare = false;
        if !self.check(&TokenKind::RParen) {
            loop {
                if self.check(&TokenKind::RParen) {
                    break;
                }
                if seen_kwargs {
                    return Err(Diagnostic::new(
                        "parameter cannot follow `**kwargs`",
                        self.peek().span,
                    ));
                }
                if self.check(&TokenKind::StarStar) {
                    let star_span = self.peek().span;
                    self.bump(); // `**`
                    let param_name = self.expect_ident("a `**kwargs` parameter name")?;
                    let ty = if self.check(&TokenKind::Colon) {
                        self.bump();
                        self.parse_type()?
                    } else {
                        Type::Any
                    };
                    if self.check(&TokenKind::Eq) {
                        return Err(Diagnostic::new(
                            "a `**kwargs` parameter cannot have a default value",
                            star_span,
                        ));
                    }
                    params.push(Param {
                        name: param_name,
                        ty,
                        default: None,
                        kind: ParamKind::KwArgs,
                    });
                    seen_kwargs = true;
                } else if self.check(&TokenKind::Star) {
                    let star_span = self.peek().span;
                    self.bump(); // `*`
                    if self.check(&TokenKind::Comma) || self.check(&TokenKind::RParen) {
                        // Bare `*`: the following parameters are keyword-only.
                        if seen_varargs || kw_only_mode {
                            return Err(Diagnostic::new(
                                "only one `*` separator is allowed in a parameter list",
                                star_span,
                            ));
                        }
                        kw_only_mode = true;
                        bare_star = true;
                    } else {
                        if seen_varargs || kw_only_mode {
                            return Err(Diagnostic::new(
                                "`*args` must appear before keyword-only parameters",
                                star_span,
                            ));
                        }
                        let param_name = self.expect_ident("a `*args` parameter name")?;
                        let ty = if self.check(&TokenKind::Colon) {
                            self.bump();
                            self.parse_type()?
                        } else {
                            Type::Any
                        };
                        if self.check(&TokenKind::Eq) {
                            return Err(Diagnostic::new(
                                "a `*args` parameter cannot have a default value",
                                star_span,
                            ));
                        }
                        params.push(Param {
                            name: param_name,
                            ty,
                            default: None,
                            kind: ParamKind::VarArgs,
                        });
                        seen_varargs = true;
                        kw_only_mode = true;
                    }
                } else {
                    let param_name = self.expect_ident("a parameter name")?;
                    let ty = if self.check(&TokenKind::Colon) {
                        self.bump();
                        self.parse_type()?
                    } else {
                        Type::Any
                    };
                    // `def f(a: int, b: int = 3)` - an optional trailing default.
                    let default = if self.check(&TokenKind::Eq) {
                        self.bump();
                        Some(self.parse_expr()?)
                    } else {
                        None
                    };
                    let kind = if kw_only_mode {
                        if bare_star {
                            kwonly_after_bare = true;
                        }
                        ParamKind::KwOnly
                    } else {
                        ParamKind::Normal
                    };
                    params.push(Param {
                        name: param_name,
                        ty,
                        default,
                        kind,
                    });
                }
                if self.check(&TokenKind::Comma) {
                    self.bump();
                } else {
                    break;
                }
            }
        }
        if bare_star && !kwonly_after_bare {
            return Err(Diagnostic::new(
                "bare `*` must be followed by at least one keyword-only parameter",
                span,
            ));
        }

        self.expect(TokenKind::RParen, "`)`")?;

        let explicit_arrow = self.check(&TokenKind::Arrow);
        let mut ret = if explicit_arrow {
            self.bump();
            Some(self.parse_type()?)
        } else {
            None
        };

        self.expect(TokenKind::Colon, "`:`")?;
        self.expect(
            TokenKind::Newline,
            "a newline after the function signature",
        )?;
        self.expect(TokenKind::Indent, "an indented function body")?;

        let body = self.parse_block_body()?;
        self.expect(TokenKind::Dedent, "the end of the function body")?;

        if body.is_empty() {
            return Err(Diagnostic::new("function body cannot be empty", span));
        }
        let is_generator = crate::ast::stmts_contain_yield(&body);
        if is_generator && explicit_arrow && ret != Some(Type::Any) {
            return Err(Diagnostic::new(
                "a generator function yields values, so it returns a generator object: omit the \
                 return annotation (or annotate `any`) instead of declaring a concrete return type",
                span,
            ));
        }
        if !explicit_arrow && name != "main" && (stmts_have_value_return(&body) || is_generator) {
            ret = Some(Type::Any);
        }

        let globals = collect_global_decls(&body);
        Ok(Func {
            name,
            type_params,
            params,
            ret,
            body,
            globals,
            abi,
            is_pub,
            is_script_main: false,
            safety,
            span,
        })
    }

}
