//! Bounded-depth recursive-descent parser turning token streams into the Archx AST.
//! Supports 1:1 Python syntax (`def`, `class`, `range`, `enumerate`, `f"..."`, `with region:`,
//! type-optional assignments, `//`, `**`, `in`, ternary `a if c else b`, top-level scripts)
//! alongside classic Archx syntax (`func`, `struct`, `let`, `a..b step k`, `[val; n]`).

use crate::ast::*;
use crate::diag::{Diagnostic, Result, Span};
use crate::token::{Token, TokenKind};

const MAX_NESTING: usize = 128;

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    depth: usize,
    /// The contract every parsed node is tagged with (AX-013). The directive is read before parsing,
    /// so the parser never has to guess.
    dialect: crate::dialect::Dialect,
}

impl Parser {
    pub fn new(tokens: Vec<Token>, dialect: crate::dialect::Dialect) -> Self {
        Self {
            tokens,
            pos: 0,
            dialect,
            depth: 0,
        }
    }

    pub fn parse_program(&mut self) -> Result<Program> {
        let mut structs = Vec::new();
        let mut enums = Vec::new();
        let mut funcs = Vec::new();
        let mut top_stmts = Vec::new();
        let mut consts: Vec<GlobalConst> = Vec::new();
        let mut module_entries: Vec<ModuleEntry> = Vec::new();
        let mut imports: Vec<crate::ast::ImportDecl> = Vec::new();
        self.skip_newlines();

        while !self.check(&TokenKind::Eof) {
            // AX-031: `pub` marks a top-level definition for export to other modules. The
            // modifier attaches to exactly four declaration heads — `fn`, `class`/`struct`,
            // `enum`, and a module constant — and everywhere else `pub` stays an ordinary
            // identifier, so each guard looks one token past it before committing.
            let pub_struct = matches!(&self.peek().kind, TokenKind::Ident(k) if k == "pub")
                && self.peek_at(1).kind == TokenKind::Struct;
            let pub_enum = matches!(&self.peek().kind, TokenKind::Ident(k) if k == "pub")
                && matches!(&self.peek_at(1).kind, TokenKind::Ident(k) if k == "enum")
                && matches!(&self.peek_at(2).kind, TokenKind::Ident(_))
                && self.peek_at(3).kind == TokenKind::Colon;
            let pub_const = matches!(&self.peek().kind, TokenKind::Ident(k) if k == "pub")
                && matches!(&self.peek_at(1).kind, TokenKind::Ident(_))
                && matches!(
                    self.peek_at(2).kind,
                    TokenKind::Eq | TokenKind::Colon
                );
            let pub_def = matches!(&self.peek().kind, TokenKind::Ident(k) if k == "pub")
                && self.peek_at(1).kind == TokenKind::Func;
            if pub_def {
                // Compat's function keyword is `def`, but the export modifier only pairs with
                // `fn`: the dialect — never the keyword — decides the ABI, so there is one
                // exported spelling in both dialects.
                return Err(Diagnostic::new(
                    "E0301: `pub def` is not a declaration — write `pub fn` (the module's dialect, not the keyword, decides the ABI)",
                    self.peek().span,
                ));
            } else if pub_struct {
                self.bump(); // `pub`
                structs.push(self.parse_struct(true)?);
            } else if pub_enum {
                self.bump(); // `pub`
                enums.push(self.parse_enum(true)?);
            } else if pub_const {
                let pub_span = self.peek().span;
                self.bump(); // `pub`
                let stmt = self.parse_stmt()?;
                match script_binding_kind(&stmt) {
                    Some((name, ty, value, span)) => {
                        module_entries.push(ModuleEntry::Const(GlobalConst {
                            name,
                            ty,
                            value,
                            is_pub: true,
                            span,
                        }));
                    }
                    None => {
                        // `pub x = f()` would be a runtime binding with no stable layout to
                        // promise other modules, so only compile-time constants may export.
                        return Err(Diagnostic::new(
                            "E0301: a `pub` module binding must be a compile-time constant literal (its value is part of the module's interface)",
                            pub_span,
                        ));
                    }
                }
            } else if self.check(&TokenKind::Struct) {
                structs.push(self.parse_struct(false)?);
            } else if matches!(&self.peek().kind, TokenKind::Ident(k) if k == "enum")
                && matches!(&self.peek_at(1).kind, TokenKind::Ident(_))
                && self.peek_at(2).kind == TokenKind::Colon
            {
                enums.push(self.parse_enum(false)?);
            } else if self.is_import_decl() {
                imports.push(self.parse_import()?);
            } else if self.is_pub_fn()
                || self.check(&TokenKind::Func)
                || self.check(&TokenKind::NativeFn)
                || self.check(&TokenKind::At)
            {
                funcs.push(self.parse_func()?);
            } else {
                let mut stmt = self.parse_stmt()?;
                // Strip `global` declarations now that they are collected per function.
                if let StmtKind::Global { .. } = stmt.kind {
                    stmt.kind = StmtKind::Pass;
                }
                let binding = script_binding_kind(&stmt);
                match binding {
                    Some((name, ty, value, span)) => {
                        module_entries.push(ModuleEntry::Const(GlobalConst {
                            name,
                            ty,
                            value,
                            is_pub: false,
                            span,
                        }));
                    }
                    None => module_entries.push(ModuleEntry::Stmt(stmt)),
                }
            }
            self.skip_newlines();
        }

        // A module-level literal becomes a compile-time constant when it can be evaluated in
        // place: it appears before the first script statement, nothing later rebinds the name, and
        // it has no second literal declaration. Everything else keeps its in-order runtime value
        // as part of the script `main` (module statements and their bindings share source order).
        for (idx, entry) in module_entries.iter().enumerate() {
            let ModuleEntry::Const(c) = entry else { continue };
            let before_first_stmt = module_entries[..idx]
                .iter()
                .all(|e| matches!(e, ModuleEntry::Const(_)));
            let rebound_later = module_entries[idx + 1..].iter().any(|e| match e {
                ModuleEntry::Const(o) => o.name == c.name,
                ModuleEntry::Stmt(st) => stmt_binds_name(st, &c.name),
            });
            // A constant lambda initializer is a first-class value, not a literal the module can
            // fold, so it stays part of the script and its captures resolve as before.
            let is_lambda = matches!(c.value.kind, ExprKind::Lambda { .. });
            if before_first_stmt && !rebound_later && !is_lambda {
                consts.push(c.clone());
            } else if c.is_pub {
                // `pub` is a promise other modules compile against; a binding that keeps a
                // runtime value cannot keep that promise, so this is a hard error, not a
                // silent demotion to a private script variable.
                let reason = if rebound_later {
                    "it is rebound later in the module"
                } else if is_lambda {
                    "a lambda is a runtime value, not a compile-time constant"
                } else {
                    "it must be declared before the module's first statement"
                };
                return Err(Diagnostic::new(
                    format!("E0301: `pub` constant `{}` cannot be exported: {reason}", c.name),
                    c.span,
                ));
            }
        }

        // Script statements keep their source order. A folded constant is removed; a binding that
        // had to keep its in-order runtime value is re-materialized as a statement, and only the
        // *first* binding of a name introduces it (later ones are plain assignments).
        let mut bound = std::collections::HashSet::new();
        for e in module_entries {
            match e {
                ModuleEntry::Stmt(st) => {
                    if let StmtKind::Let { name, .. }
                    | StmtKind::Assign {
                        target: AssignTarget::Var(name),
                        ..
                    } = &st.kind
                    {
                        bound.insert(name.clone());
                    }
                    top_stmts.push(st);
                }
                ModuleEntry::Const(c) => {
                    if consts.iter().any(|f| f.name == c.name) {
                        continue;
                    }
                    let span = c.span;
                    let kind = if bound.insert(c.name.clone()) {
                        StmtKind::Let {
                            name: c.name,
                            ty: c.ty,
                            value: c.value,
                        }
                    } else {
                        StmtKind::Assign {
                            target: AssignTarget::Var(c.name),
                            op: None,
                            value: c.value,
                        }
                    };
                    top_stmts.push(Stmt { kind, origin: self.tag(span) });
                }
            }
        }

        if !top_stmts.is_empty() {
            let script_span = top_stmts[0].span;
            if funcs.iter().any(|f| f.name == "main") {
                for f in &mut funcs {
                    if f.name == "main" {
                        f.name = "__archx_user_main".to_string();
                    }
                    rewrite_main_calls_in_stmts(&mut f.body);
                }
                for s in &mut structs {
                    for m in &mut s.methods {
                        rewrite_main_calls_in_stmts(&mut m.body);
                    }
                }
                rewrite_main_calls_in_stmts(&mut top_stmts);
            }
            funcs.push(Func {
                name: "main".to_string(),
                type_params: Vec::new(),
                params: Vec::new(),
                ret: None,
                body: top_stmts,
                globals: Vec::new(),
                abi: match self.dialect {
                    crate::dialect::Dialect::Compat => crate::ast::FuncAbi::Compat,
                    crate::dialect::Dialect::Native => crate::ast::FuncAbi::Native,
                },
                // The synthesized script `main` is the C entry point, never an exported symbol.
                is_pub: false,
                is_script_main: true,
                safety: crate::ast::SafetyOptOuts::default(),
                span: script_span,
            });
        }

        Ok(Program {
            // The driver fills this in after parsing (it owns the CLI override and the file name);
            // the parser has no view of either.
            dialect: crate::dialect::DialectSpec {
                dialect: crate::dialect::Dialect::Native,
                version: crate::dialect::DIRECTIVE_VERSION,
                source: crate::dialect::DialectSource::Directive,
            },
            imports,
            structs,
            enums,
            funcs,
            consts,
        })
    }

    /// `import a.b` / `from a.b import ...` at the top level? Both keywords are ordinary
    /// identifiers in the lexer (so `import = 3` stays a legal assignment), which is why the
    /// second token must be an identifier or `*` before this commits to an import declaration.
    fn is_import_decl(&self) -> bool {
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
    fn parse_import(&mut self) -> Result<crate::ast::ImportDecl> {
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
    fn parse_dotted_path(&mut self) -> Result<Vec<String>> {
        let mut path = vec![self.parse_import_ident("a module name")?];
        while self.check(&TokenKind::Dot) {
            self.bump();
            path.push(self.parse_import_ident("a module name after `.`")?);
        }
        Ok(path)
    }

    /// An identifier inside an import declaration, with an E0301 that says what was expected
    /// (the shared `expect_ident` message shape has no classify rule, which would render E0901).
    fn parse_import_ident(&mut self, what: &str) -> Result<String> {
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

    fn parse_enum(&mut self, is_pub: bool) -> Result<EnumDef> {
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

    fn parse_type_params(&mut self) -> Result<Vec<String>> {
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

    fn parse_struct(&mut self, is_pub: bool) -> Result<StructDef> {
        let span = self.peek().span;
        self.expect(TokenKind::Struct, "`class` or `struct`")?;
        let name = self.expect_ident("a class/struct name")?;
        let type_params = self.parse_type_params()?;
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
            if self.check(&TokenKind::Func) || self.check(&TokenKind::At) {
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
            });
        }

        self.expect(TokenKind::Dedent, "the end of the class/struct body")?;
        if fields.is_empty() {
            if let Some(init_m) = methods.iter().find(|m| m.name == "__init__") {
                fields = infer_fields_from_init(init_m);
            }
        }
        if fields.is_empty() {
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
            is_pub,
            span,
        })
    }

    fn parse_method(&mut self, struct_name: &str) -> Result<Func> {
        let safety = self.parse_decorators()?;
        let span = self.peek().span;
        self.expect(TokenKind::Func, "`def`")?;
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
    fn is_pub_fn(&self) -> bool {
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
    fn parse_decorators(&mut self) -> Result<crate::ast::SafetyOptOuts> {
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

    fn parse_func(&mut self) -> Result<Func> {
        let safety = self.parse_decorators()?;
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
        if self.check(&TokenKind::NativeFn) {
            self.bump();
        } else if self.check(&TokenKind::Func) {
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
        if !self.check(&TokenKind::RParen) {
            loop {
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
                // `def f(a: int, b: int = 3)` — an optional trailing default.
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
                });

                if self.check(&TokenKind::Comma) {
                    self.bump();
                } else {
                    break;
                }
            }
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
        if !explicit_arrow && name != "main" && stmts_have_value_return(&body) {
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

    fn parse_type(&mut self) -> Result<Type> {
        self.enter_depth()?;
        let res = self.parse_type_union();
        self.depth -= 1;
        res
    }

    fn parse_type_union(&mut self) -> Result<Type> {
        let mut ty = self.parse_type_inner()?;
        while self.check(&TokenKind::Pipe) {
            self.bump();
            let rhs = self.parse_type_inner()?;
            ty = match (ty, rhs) {
                (Type::Void, other) | (other, Type::Void) => match other {
                    Type::Void => Type::Void,
                    Type::Optional(inner) => Type::Optional(inner),
                    Type::Any => Type::Any,
                    concrete => Type::Optional(Box::new(concrete)),
                },
                (a, b) if a == b => a,
                _ => Type::Any,
            };
        }
        Ok(ty)
    }

    fn parse_type_inner(&mut self) -> Result<Type> {
        let token = self.peek().clone();
        match &token.kind {
            TokenKind::LParen => {
                self.bump();
                if self.check(&TokenKind::RParen) {
                    self.bump();
                    return Ok(Type::Tuple(Vec::new()));
                }
                let first = self.parse_type()?;
                if self.check(&TokenKind::Comma) {
                    self.bump();
                    let mut elems = vec![first];
                    while !self.check(&TokenKind::RParen) {
                        elems.push(self.parse_type()?);
                        if self.check(&TokenKind::Comma) {
                            self.bump();
                        } else {
                            break;
                        }
                    }
                    self.expect(TokenKind::RParen, "`)`")?;
                    Ok(Type::Tuple(elems))
                } else {
                    self.expect(TokenKind::RParen, "`)`")?;
                    Ok(first)
                }
            }
            TokenKind::LBracket => {
                self.bump();
                let elem = self.parse_type()?;
                if elem == Type::Void {
                    return Err(Diagnostic::new(
                        "array elements cannot have type `void` / `None`",
                        token.span,
                    ));
                }
                self.expect(TokenKind::RBracket, "`]`")?;
                Ok(Type::Array(Box::new(elem)))
            }
            TokenKind::NoneLit => {
                self.bump();
                Ok(Type::Void)
            }
            TokenKind::Ident(name) if name == "tuple" => {
                self.bump();
                if self.check(&TokenKind::LBracket) {
                    self.bump();
                    let mut elems = Vec::new();
                    if !self.check(&TokenKind::RBracket) {
                        loop {
                            let t = self.parse_type()?;
                            if t == Type::Void {
                                return Err(Diagnostic::new(
                                    "tuple element cannot have type `void` / `None`",
                                    token.span,
                                ));
                            }
                            elems.push(t);
                            if self.check(&TokenKind::Comma) {
                                self.bump();
                                if self.check(&TokenKind::RBracket) {
                                    break;
                                }
                            } else {
                                break;
                            }
                        }
                    }
                    self.expect(TokenKind::RBracket, "`]`")?;
                    Ok(Type::Tuple(elems))
                } else {
                    Ok(Type::Any)
                }
            }
            TokenKind::Ident(name) if name == "Optional" => {
                self.bump();
                self.expect(TokenKind::LBracket, "`[` after `Optional`")?;
                let inner = self.parse_type()?;
                self.expect(TokenKind::RBracket, "`]`")?;
                if inner == Type::Void || inner == Type::Any {
                    Ok(inner)
                } else {
                    Ok(Type::Optional(Box::new(inner)))
                }
            }
            TokenKind::Ident(name) if name == "list" => {
                self.bump();
                if self.check(&TokenKind::LBracket) {
                    self.bump();
                    let elem = self.parse_type()?;
                    if elem == Type::Void {
                        return Err(Diagnostic::new(
                            "list elements cannot have type `void` / `None`",
                            token.span,
                        ));
                    }
                    self.expect(TokenKind::RBracket, "`]`")?;
                    Ok(Type::Array(Box::new(elem)))
                } else {
                    Ok(Type::Array(Box::new(Type::Any)))
                }
            }
            TokenKind::Ident(name) if name == "dict" => {
                self.bump();
                if self.check(&TokenKind::LBracket) {
                    self.bump();
                    let k = self.parse_type()?;
                    self.expect(TokenKind::Comma, "`,` between dict key and value types")?;
                    let v = self.parse_type()?;
                    if k == Type::Void || v == Type::Void {
                        return Err(Diagnostic::new(
                            "dict key/value types cannot be `void` / `None`",
                            token.span,
                        ));
                    }
                    self.expect(TokenKind::RBracket, "`]`")?;
                    Ok(Type::Dict(Box::new(k), Box::new(v)))
                } else {
                    Ok(Type::Dict(Box::new(Type::Any), Box::new(Type::Any)))
                }
            }
            TokenKind::Ident(name) if name == "set" => {
                self.bump();
                if self.check(&TokenKind::LBracket) {
                    self.bump();
                    let elem = self.parse_type()?;
                    if elem == Type::Void {
                        return Err(Diagnostic::new(
                            "set elements cannot have type `void` / `None`",
                            token.span,
                        ));
                    }
                    self.expect(TokenKind::RBracket, "`]`")?;
                    Ok(Type::Set(Box::new(elem)))
                } else {
                    Ok(Type::Set(Box::new(Type::Any)))
                }
            }
            TokenKind::Ident(name) if name == "any" || name == "Any" => {
                self.bump();
                Ok(Type::Any)
            }
            TokenKind::Ident(name) if name == "int" => {
                self.bump();
                Ok(Type::Int)
            }
            TokenKind::Ident(name) if name == "float" => {
                self.bump();
                Ok(Type::Float)
            }
            TokenKind::Ident(name) if name == "bool" => {
                self.bump();
                Ok(Type::Bool)
            }
            TokenKind::Ident(name) if name == "string" || name == "str" => {
                self.bump();
                Ok(Type::Str)
            }
            TokenKind::Ident(name) if name == "void" => {
                self.bump();
                Ok(Type::Void)
            }
            TokenKind::Ident(name) if name == "Callable" => {
                self.bump();
                if self.check(&TokenKind::LBracket) {
                    self.bump();
                    if self.check(&TokenKind::LBracket) {
                        self.bump();
                        while !self.check(&TokenKind::RBracket) {
                            let _ = self.parse_type()?;
                            if self.check(&TokenKind::Comma) {
                                self.bump();
                            } else {
                                break;
                            }
                        }
                        self.expect(TokenKind::RBracket, "`]`")?;
                    } else {
                        let _ = self.parse_type()?;
                    }
                    self.expect(TokenKind::Comma, "`,` in `Callable[[...], Ret]`")?;
                    let _ = self.parse_type()?;
                    self.expect(TokenKind::RBracket, "`]`")?;
                }
                Ok(Type::Any)
            }
            TokenKind::Ident(name) => {
                let sname = name.clone();
                self.bump();
                if self.check(&TokenKind::LBracket) {
                    self.bump();
                    let mut args = Vec::new();
                    while !self.check(&TokenKind::RBracket) {
                        args.push(self.parse_type()?);
                        if self.check(&TokenKind::Comma) {
                            self.bump();
                        } else {
                            break;
                        }
                    }
                    self.expect(TokenKind::RBracket, "`]`")?;
                    if args.is_empty() {
                        return Err(Diagnostic::new(
                            format!("generic type `{sname}[...]` requires at least one type argument"),
                            token.span,
                        ));
                    }
                    Ok(Type::GenericInst { name: sname, args })
                } else {
                    Ok(Type::Struct(sname))
                }
            }
            _ => Err(Diagnostic::new(
                "expected a type (`int`, `float`, `bool`, `str`, `None`, `list[T]`, `[T]`, or class/struct name)",
                token.span,
            )),
        }
    }

    fn parse_stmt(&mut self) -> Result<Stmt> {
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
            return Ok(Stmt {
                kind: StmtKind::Pass,
                origin: self.tag(expr.span),
            });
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
                        return Ok(Stmt {
                            kind: StmtKind::ForZip {
                                vars: loop_vars,
                                iters: args,
                                body,
                            },
                            origin: self.tag(span),
                        });
                    }
                }
                if loop_vars.len() == 2 {
                    let elem_var = loop_vars.pop().unwrap();
                    let var = loop_vars.pop().unwrap();
                    return match iter_expr.kind {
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
                            Ok(Stmt {
                                kind: StmtKind::ForEnumerate {
                                    idx_var: var,
                                    elem_var,
                                    iter,
                                    start,
                                    body,
                                },
                                origin: self.tag(span),
                            })
                        }
                        ExprKind::MethodCall {
                            target,
                            method,
                            args,
                        } if method == "items" && args.is_empty() => Ok(Stmt {
                            kind: StmtKind::ForDictItems {
                                key_var: var,
                                val_var: elem_var,
                                dict: *target,
                                body,
                            },
                            origin: self.tag(span),
                        }),
                        other => Ok(Stmt {
                            kind: StmtKind::ForDictItems {
                                key_var: var,
                                val_var: elem_var,
                                dict: Expr {
                                    kind: other,
                                    origin: self.tag(iter_expr.origin.span),
                                },
                                body,
                            },
                            origin: self.tag(span),
                        }),
                    };
                }
                return Ok(Stmt {
                    kind: StmtKind::ForTupleUnpack {
                        vars: loop_vars,
                        iter: iter_expr,
                        body,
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

    fn parse_tuple_or_expr(&mut self) -> Result<Expr> {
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

    fn parse_match_tail(&mut self, span: Span, subject: Expr) -> Result<Stmt> {
        self.enter_depth()?;
        let res = self.parse_match_tail_inner(span, subject);
        self.depth -= 1;
        res
    }

    fn parse_match_tail_inner(&mut self, span: Span, subject: Expr) -> Result<Stmt> {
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

    fn parse_pattern(&mut self) -> Result<Pattern> {
        self.enter_depth()?;
        let res = self.parse_or_pattern();
        self.depth -= 1;
        res
    }

    fn parse_or_pattern(&mut self) -> Result<Pattern> {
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

    fn parse_single_pattern(&mut self) -> Result<Pattern> {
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

    fn parse_if_tail(&mut self, span: Span, keyword: &str) -> Result<Stmt> {
        self.enter_depth()?;
        let res = self.parse_if_tail_inner(span, keyword);
        self.depth -= 1;
        res
    }

    fn parse_if_tail_inner(&mut self, span: Span, keyword: &str) -> Result<Stmt> {
        let cond = self.parse_expr()?;
        self.expect(TokenKind::Colon, "`:`")?;
        self.expect(
            TokenKind::Newline,
            &format!("a newline after the `{keyword}` condition"),
        )?;
        self.expect(
            TokenKind::Indent,
            &format!("an indented `{keyword}` body"),
        )?;

        let then_body = self.parse_block_body()?;
        self.expect(
            TokenKind::Dedent,
            &format!("the end of the `{keyword}` body"),
        )?;

        if then_body.is_empty() {
            return Err(Diagnostic::new(
                format!("`{keyword}` body cannot be empty"),
                span,
            ));
        }

        let else_body = if self.check(&TokenKind::Elif) {
            let elif_span = self.peek().span;
            self.bump();
            Some(vec![self.parse_if_tail(elif_span, "elif")?])
        } else if self.check(&TokenKind::Else) {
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
            Some(body)
        } else {
            None
        };

        Ok(Stmt {
            kind: StmtKind::If {
                cond,
                then_body,
                else_body,
            },
            origin: self.tag(span),
        })
    }

    /// `for ...: <body> else: <else_body>` — wraps the loop so codegen can run the `else` only
    /// when the loop left through normal completion (Python's `for/else`).
    /// Parses the optional `else:` block of a `for` loop and attaches it to the loop itself,
    /// so the loop stays a loop for every later pass (scope, returns, mutation analysis).
    fn maybe_parse_loop_else(&mut self, mut loop_stmt: Stmt) -> Result<Stmt> {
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

    fn parse_block_body(&mut self) -> Result<Vec<Stmt>> {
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

    fn parse_expr(&mut self) -> Result<Expr> {
        self.enter_depth()?;
        let res = self.parse_if_expr();
        self.depth -= 1;
        res
    }

    // Python inline conditional (`then_expr if cond else else_expr`) and `lambda`
    fn parse_if_expr(&mut self) -> Result<Expr> {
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

    fn parse_lambda(&mut self) -> Result<Expr> {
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

    fn parse_comp_clauses(&mut self) -> Result<Vec<CompClause>> {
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
    fn try_parse_explicit_type_args(&mut self) -> Option<Vec<Type>> {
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

    fn enter_depth(&mut self) -> Result<()> {
        self.depth += 1;
        if self.depth > MAX_NESTING {
            self.depth -= 1;
            return Err(self.error(format!("maximum nesting depth ({MAX_NESTING}) exceeded")));
        }
        Ok(())
    }

    fn parse_or(&mut self) -> Result<Expr> {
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

    fn parse_and(&mut self) -> Result<Expr> {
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

    fn parse_not(&mut self) -> Result<Expr> {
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

    fn parse_comparison(&mut self) -> Result<Expr> {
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
    fn parse_bitor(&mut self) -> Result<Expr> {
        self.parse_bit_level(Self::parse_bitxor, &[(TokenKind::Pipe, BinOp::BitOr)])
    }

    fn parse_bitxor(&mut self) -> Result<Expr> {
        self.parse_bit_level(Self::parse_bitand, &[(TokenKind::Caret, BinOp::BitXor)])
    }

    fn parse_bitand(&mut self) -> Result<Expr> {
        self.parse_bit_level(Self::parse_shift, &[(TokenKind::Amp, BinOp::BitAnd)])
    }

    fn parse_shift(&mut self) -> Result<Expr> {
        self.parse_bit_level(
            Self::parse_additive,
            &[(TokenKind::Shl, BinOp::Shl), (TokenKind::Shr, BinOp::Shr)],
        )
    }

    /// One left-associative bitwise precedence level.
    fn parse_bit_level(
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

    fn parse_additive(&mut self) -> Result<Expr> {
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

    fn parse_multiplicative(&mut self) -> Result<Expr> {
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
            if op == BinOp::Mul {
                if matches!(&lhs.kind, ExprKind::ArrayLit(es) if es.len() == 1) {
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
                if matches!(&rhs.kind, ExprKind::ArrayLit(es) if es.len() == 1) {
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

    fn parse_unary(&mut self) -> Result<Expr> {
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
    fn parse_power(&mut self) -> Result<Expr> {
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

    fn parse_postfix(&mut self) -> Result<Expr> {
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
                    let mut pos_args = Vec::new();
                    let mut kw_args = Vec::new();
                    if !self.check(&TokenKind::RParen) {
                        loop {
                            if self.check(&TokenKind::RParen) {
                                break;
                            }
                            if matches!(&self.peek().kind, TokenKind::Ident(_))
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
                                if pos_args.is_empty()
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
                let mut args = Vec::new();
                if !self.check(&TokenKind::RParen) {
                    loop {
                        if self.check(&TokenKind::RParen) {
                            break;
                        }
                        args.push(self.parse_expr()?);
                        if self.check(&TokenKind::Comma) {
                            self.bump();
                        } else {
                            break;
                        }
                    }
                }
                self.expect(TokenKind::RParen, "`)`")?;
                expr = Expr {
                    kind: ExprKind::CallExpr {
                        callee: Box::new(expr),
                        args,
                    },
                    origin: self.tag(span),
                };
            } else {
                break;
            }
        }
        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expr> {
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
                for (is_expr, text) in raw_parts {
                    if !is_expr {
                        parts.push(FStrPart::Lit(text));
                    } else {
                        let (body, spec) = match text.find('\u{1}') {
                            Some(i) => (text[..i].to_string(), Some(text[i + 1..].to_string())),
                            None => (text.clone(), None),
                        };
                        let text = body;
                        let sub_tokens = crate::lexer::Lexer::new(&text).tokenize().map_err(|d| {
                            Diagnostic::new(format!("in f-string: {}", d.message), span)
                        })?;
                        let mut sub = Parser::new(sub_tokens, self.dialect);
                        sub.depth = self.depth;
                        let expr = sub.parse_expr().map_err(|d| {
                            Diagnostic::new(format!("in f-string: {}", d.message), span)
                        })?;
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
                        match spec {
                            Some(spec) if !spec.is_empty() => {
                                parts.push(FStrPart::Spec { expr, spec })
                            }
                            _ => parts.push(FStrPart::Expr(expr)),
                        }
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
                    let mut pos_args = Vec::new();
                    let mut kw_args = Vec::new();
                    if !self.check(&TokenKind::RParen) {
                        loop {
                            if self.check(&TokenKind::RParen) {
                                break;
                            }
                            if matches!(&self.peek().kind, TokenKind::Ident(_))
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
                                if pos_args.is_empty()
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
                    Ok(Expr {
                        kind: ExprKind::Str("__main__".to_string()),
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

    fn expect(&mut self, kind: TokenKind, what: &str) -> Result<Token> {
        if self.check(&kind) {
            return Ok(self.bump());
        }
        // Python allows `;` as a simple-statement terminator (`a = 1; b = 2`), so a required
        // newline is satisfied by a semicolon followed by one. The following newline is left in
        // place, which collapses the extra blank statement harmlessly.
        if kind == TokenKind::Newline && self.check(&TokenKind::Semicolon) {
            return Ok(self.bump());
        }
        {
            Err(self.error(format!(
                "expected {what}, found {}",
                self.peek().kind.describe()
            )))
        }
    }

    fn expect_ident(&mut self, what: &str) -> Result<String> {
        let token = self.peek().clone();
        match token.kind {
            TokenKind::Ident(name) => {
                self.bump();
                Ok(name)
            }
            _ => Err(self.error(format!(
                "expected {what}, found {}",
                token.kind.describe()
            ))),
        }
    }

    fn check(&self, kind: &TokenKind) -> bool {
        &self.peek().kind == kind
    }

    fn bump(&mut self) -> Token {
        let token = self.tokens[self.pos].clone();
        if self.pos + 1 < self.tokens.len() {
            self.pos += 1;
        }
        token
    }

    /// Tag a freshly parsed node with the module's contract.
    fn tag(&self, span: Span) -> crate::ast::NodeOrigin {
        crate::ast::NodeOrigin::new(self.dialect, span)
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.pos]
    }

    fn peek_at(&self, offset: usize) -> &Token {
        let idx = (self.pos + offset).min(self.tokens.len() - 1);
        &self.tokens[idx]
    }

    fn error(&self, message: impl Into<String>) -> Diagnostic {
        Diagnostic::new(message, self.peek().span)
    }

    fn skip_newlines(&mut self) {
        while self.check(&TokenKind::Newline) {
            self.bump();
        }
    }
}

fn rewrite_main_calls_in_stmts(stmts: &mut [Stmt]) {
    for s in stmts {
        match &mut s.kind {
            StmtKind::Let { value, .. } => rewrite_main_calls_in_expr(value),
            StmtKind::Assign { target, value, .. } => {
                match target {
                    AssignTarget::Var(_) => {}
                    AssignTarget::Index { target, index } => {
                        rewrite_main_calls_in_expr(target);
                        rewrite_main_calls_in_expr(index);
                    }
                    AssignTarget::Field { target, .. } => rewrite_main_calls_in_expr(target),
                    AssignTarget::Slice {
                        target,
                        start,
                        stop,
                        step,
                    } => {
                        rewrite_main_calls_in_expr(target);
                        for b in [start, stop, step].into_iter().flatten() {
                            rewrite_main_calls_in_expr(b);
                        }
                    }
                }
                rewrite_main_calls_in_expr(value);
            }
            StmtKind::Return(Some(e)) | StmtKind::Expr(e) => rewrite_main_calls_in_expr(e),
            StmtKind::DelIndex { target, index } => {
                rewrite_main_calls_in_expr(target);
                rewrite_main_calls_in_expr(index);
            }
            StmtKind::Del { .. } | StmtKind::Global { .. } => {}
            StmtKind::Assert { cond, msg } => {
                rewrite_main_calls_in_expr(cond);
                if let Some(m) = msg {
                    rewrite_main_calls_in_expr(m);
                }
            }
            StmtKind::If {
                cond,
                then_body,
                else_body,
            } => {
                rewrite_main_calls_in_expr(cond);
                rewrite_main_calls_in_stmts(then_body);
                if let Some(eb) = else_body {
                    rewrite_main_calls_in_stmts(eb);
                }
            }
            StmtKind::While {
                cond,
                body,
                else_body,
            } => {
                rewrite_main_calls_in_expr(cond);
                rewrite_main_calls_in_stmts(body);
                if let Some(eb) = else_body {
                    rewrite_main_calls_in_stmts(eb);
                }
            }
            StmtKind::For {
                start,
                end,
                step,
                body,
                else_body,
                ..
            } => {
                rewrite_main_calls_in_expr(start);
                rewrite_main_calls_in_expr(end);
                if let Some(se) = step {
                    rewrite_main_calls_in_expr(se);
                }
                rewrite_main_calls_in_stmts(body);
                if let Some(e) = else_body {
                    rewrite_main_calls_in_stmts(e);
                }
            }
            StmtKind::ForEach {
                iter,
                body,
                else_body,
                ..
            } => {
                rewrite_main_calls_in_expr(iter);
                rewrite_main_calls_in_stmts(body);
                if let Some(e) = else_body {
                    rewrite_main_calls_in_stmts(e);
                }
            }
            StmtKind::ForEnumerate {
                iter, start, body, ..
            } => {
                rewrite_main_calls_in_expr(iter);
                if let Some(st) = start {
                    rewrite_main_calls_in_expr(st);
                }
                rewrite_main_calls_in_stmts(body);
            }
            StmtKind::ForDictItems { dict, body, .. } => {
                rewrite_main_calls_in_expr(dict);
                rewrite_main_calls_in_stmts(body);
            }
            StmtKind::ForZip { iters, body, .. } => {
                for it in iters {
                    rewrite_main_calls_in_expr(it);
                }
                rewrite_main_calls_in_stmts(body);
            }
            StmtKind::ForTupleUnpack { iter, body, .. } => {
                rewrite_main_calls_in_expr(iter);
                rewrite_main_calls_in_stmts(body);
            }
            StmtKind::TupleAssign { value, .. } => rewrite_main_calls_in_expr(value),
            StmtKind::Match { subject, cases } => {
                rewrite_main_calls_in_expr(subject);
                for c in cases {
                    if let Some(g) = &mut c.guard {
                        rewrite_main_calls_in_expr(g);
                    }
                    rewrite_main_calls_in_stmts(&mut c.body);
                }
            }
            StmtKind::Region { body } => rewrite_main_calls_in_stmts(body),
            StmtKind::Return(None) | StmtKind::Pass | StmtKind::Break | StmtKind::Continue => {}
        }
    }
}

fn stmts_have_value_return(stmts: &[Stmt]) -> bool {
    for s in stmts {
        match &s.kind {
            StmtKind::Return(Some(_)) => return true,
            StmtKind::If {
                then_body,
                else_body,
                ..
            } => {
                if stmts_have_value_return(then_body) {
                    return true;
                }
                if let Some(eb) = else_body {
                    if stmts_have_value_return(eb) {
                        return true;
                    }
                }
            }
            StmtKind::Match { cases, .. } => {
                for c in cases {
                    if stmts_have_value_return(&c.body) {
                        return true;
                    }
                }
            }
            StmtKind::While { body, .. }
            | StmtKind::ForEnumerate { body, .. }
            | StmtKind::ForDictItems { body, .. }
            | StmtKind::ForZip { body, .. }
            | StmtKind::ForTupleUnpack { body, .. }
            | StmtKind::Region { body } => {
                if stmts_have_value_return(body) {
                    return true;
                }
            }
            StmtKind::For {
                body, else_body, ..
            }
            | StmtKind::ForEach {
                body, else_body, ..
            } => {
                if stmts_have_value_return(body) {
                    return true;
                }
                if let Some(e) = else_body {
                    if stmts_have_value_return(e) {
                        return true;
                    }
                }
            }
            _ => {}
        }
    }
    false
}

fn rewrite_main_calls_in_expr(expr: &mut Expr) {
    match &mut expr.kind {
        ExprKind::CompareChain(operands) => {
            for (e, _) in operands {
                rewrite_main_calls_in_expr(e);
            }
        }
        ExprKind::PercentFormat { args, .. } => rewrite_main_calls_in_expr(args),
        ExprKind::Call { name, args } => {
            if name == "main" {
                *name = "__archx_user_main".to_string();
            }
            for a in args {
                rewrite_main_calls_in_expr(a);
            }
        }
        ExprKind::CallKw {
            name,
            pos_args,
            kw_args,
        } => {
            if name == "main" {
                *name = "__archx_user_main".to_string();
            }
            for a in pos_args {
                rewrite_main_calls_in_expr(a);
            }
            for (_, v, _) in kw_args {
                rewrite_main_calls_in_expr(v);
            }
        }
        ExprKind::CallGeneric {
            name,
            pos_args,
            kw_args,
            ..
        } => {
            if name == "main" {
                *name = "__archx_user_main".to_string();
            }
            for a in pos_args {
                rewrite_main_calls_in_expr(a);
            }
            for (_, v, _) in kw_args {
                rewrite_main_calls_in_expr(v);
            }
        }
        ExprKind::CallExpr { callee, args } => {
            rewrite_main_calls_in_expr(callee);
            for a in args {
                rewrite_main_calls_in_expr(a);
            }
        }
        ExprKind::MethodCall { target, args, .. } => {
            rewrite_main_calls_in_expr(target);
            for a in args {
                rewrite_main_calls_in_expr(a);
            }
        }
        ExprKind::MethodCallKw {
            target,
            pos_args,
            kw_args,
            ..
        } => {
            rewrite_main_calls_in_expr(target);
            for a in pos_args {
                rewrite_main_calls_in_expr(a);
            }
            for (_, v, _) in kw_args {
                rewrite_main_calls_in_expr(v);
            }
        }
        ExprKind::ListComp { elt, clauses }
        | ExprKind::SetComp { elt, clauses }
        | ExprKind::GenExpr { elt, clauses } => {
            rewrite_main_calls_in_expr(elt);
            for cl in clauses {
                rewrite_main_calls_in_expr(&mut cl.iter);
                for c in &mut cl.conds {
                    rewrite_main_calls_in_expr(c);
                }
            }
        }
        ExprKind::DictComp { key, val, clauses } => {
            rewrite_main_calls_in_expr(key);
            rewrite_main_calls_in_expr(val);
            for cl in clauses {
                rewrite_main_calls_in_expr(&mut cl.iter);
                for c in &mut cl.conds {
                    rewrite_main_calls_in_expr(c);
                }
            }
        }
        ExprKind::Lambda { body, .. } => {
            rewrite_main_calls_in_expr(body);
        }
        ExprKind::FString(parts) => {
            for p in parts {
                if let FStrPart::Expr(e) = p {
                    rewrite_main_calls_in_expr(e);
                }
            }
        }
        ExprKind::IfExpr {
            then_expr,
            cond,
            else_expr,
        } => {
            rewrite_main_calls_in_expr(then_expr);
            rewrite_main_calls_in_expr(cond);
            rewrite_main_calls_in_expr(else_expr);
        }
        ExprKind::ArrayLit(es) | ExprKind::SetLit(es) | ExprKind::TupleLit(es) => {
            for e in es {
                rewrite_main_calls_in_expr(e);
            }
        }
        ExprKind::DictLit(pairs) => {
            for (k, v) in pairs {
                rewrite_main_calls_in_expr(k);
                rewrite_main_calls_in_expr(v);
            }
        }
        ExprKind::ArrayRepeat { value, count } => {
            rewrite_main_calls_in_expr(value);
            rewrite_main_calls_in_expr(count);
        }
        ExprKind::Index { target, index } => {
            rewrite_main_calls_in_expr(target);
            rewrite_main_calls_in_expr(index);
        }
        ExprKind::Slice {
            target,
            start,
            stop,
            step,
        } => {
            rewrite_main_calls_in_expr(target);
            if let Some(s) = start {
                rewrite_main_calls_in_expr(s);
            }
            if let Some(e) = stop {
                rewrite_main_calls_in_expr(e);
            }
            if let Some(st) = step {
                rewrite_main_calls_in_expr(st);
            }
        }
        ExprKind::Field { target, .. } | ExprKind::Unary { expr: target, .. } => {
            rewrite_main_calls_in_expr(target)
        }
        ExprKind::Binary { lhs, rhs, .. } => {
            rewrite_main_calls_in_expr(lhs);
            rewrite_main_calls_in_expr(rhs);
        }
        ExprKind::Int(_)
        | ExprKind::BigInt(_)
        | ExprKind::Float(_)
        | ExprKind::Bool(_)
        | ExprKind::NoneLit
        | ExprKind::Str(_)
        | ExprKind::Var(_) => {}
    }
}

fn infer_fields_from_init(init_fn: &Func) -> Vec<Param> {
    let mut fields: Vec<Param> = Vec::new();
    for stmt in &init_fn.body {
        if let StmtKind::Assign {
            target: AssignTarget::Field { target, field },
            op: None,
            value,
        } = &stmt.kind
        {
            if matches!(&target.kind, ExprKind::Var(v) if v == "self")
                && !fields.iter().any(|f| f.name == *field)
            {
                let ty = match &value.kind {
                    ExprKind::Var(pname) => init_fn
                        .params
                        .iter()
                        .find(|p| p.name == *pname)
                        .map(|p| p.ty.clone())
                        .unwrap_or(Type::Any),
                    ExprKind::Int(_) => Type::Int,
                    ExprKind::Float(_) => Type::Float,
                    ExprKind::Bool(_) => Type::Bool,
                    ExprKind::Str(_) | ExprKind::FString(_) => Type::Str,
                    _ => Type::Any,
                };
                fields.push(Param {
                    name: field.clone(),
                    ty,
                    default: None,
                });
            }
        }
    }
    fields
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;

    fn parse(src: &str) -> Program {
        let tokens = Lexer::new(src).tokenize().unwrap();
        Parser::new(tokens, crate::dialect::Dialect::Native).parse_program().unwrap()
    }

    /// AX-013 snapshot: every node carries its `NodeOrigin` — the dialect it was parsed under and
    /// its span. The golden walk below is deliberately exact (kind, dialect, line:col per node), so
    /// a parser change that drops or mis-tags a node fails loudly instead of drifting silently.
    fn tagged_walk(src: &str, dialect: crate::dialect::Dialect) -> Vec<String> {
        let tokens = Lexer::new(src).tokenize().unwrap();
        let program = Parser::new(tokens, dialect).parse_program().unwrap();
        fn kind_name(kind: &ExprKind) -> &'static str {
            match kind {
                ExprKind::Int(_) => "int",
                ExprKind::Str(_) => "str",
                ExprKind::Var(_) => "var",
                ExprKind::Binary { .. } => "binary",
                ExprKind::Call { .. } => "call",
                _ => "other",
            }
        }
        fn walk_expr(e: &Expr, out: &mut Vec<String>) {
            out.push(format!(
                "{} {} {}:{}",
                kind_name(&e.kind),
                e.origin.dialect.name(),
                e.origin.span.line,
                e.origin.span.col
            ));
            if let ExprKind::Binary { lhs, rhs, .. } = &e.kind {
                walk_expr(lhs, out);
                walk_expr(rhs, out);
            }
            if let ExprKind::Call { args, .. } = &e.kind {
                for a in args {
                    walk_expr(a, out);
                }
            }
        }
        let mut out = Vec::new();
        for func in &program.funcs {
            for stmt in &func.body {
                let kind = match &stmt.kind {
                    StmtKind::Let { value, .. } => {
                        walk_expr(value, &mut out);
                        "let"
                    }
                    StmtKind::Assign { value, .. } => {
                        walk_expr(value, &mut out);
                        "assign"
                    }
                    StmtKind::Return(Some(value)) => {
                        walk_expr(value, &mut out);
                        "return"
                    }
                    _ => "other",
                };
                out.push(format!(
                    "{} {} {}:{}",
                    kind,
                    stmt.origin.dialect.name(),
                    stmt.origin.span.line,
                    stmt.origin.span.col
                ));
            }
        }
        out
    }

    #[test]
    fn ast_nodes_carry_their_origin_tag() {
        let src = "def main() -> int:\n    x = 1 + 2\n    return x\n";
        assert_eq!(
            tagged_walk(src, crate::dialect::Dialect::Native),
            vec![
                "binary native 2:11",
                "int native 2:9",
                "int native 2:13",
                "assign native 2:5",
                "var native 3:12",
                "return native 3:5",
            ]
        );
        // Same source under the other contract: identical spans, different tag. The tag is the only
        // thing that may differ — a tag that silently followed the module would make this assert fail.
        assert_eq!(
            tagged_walk(src, crate::dialect::Dialect::Compat),
            vec![
                "binary compat 2:11",
                "int compat 2:9",
                "int compat 2:13",
                "assign compat 2:5",
                "var compat 3:12",
                "return compat 3:5",
            ]
        );
    }

        #[test]
    fn parses_main_and_print() {
        let program = parse("func main():\n    print(\"hello\")\n");
        assert_eq!(program.funcs.len(), 1);
        assert_eq!(program.funcs[0].name, "main");
        assert_eq!(program.funcs[0].body.len(), 1);
    }

    #[test]
    fn parses_let_and_arithmetic() {
        let program = parse("func main():\n    let x = 1 + 2 * 3\n    print(x)\n");
        assert_eq!(program.funcs[0].body.len(), 2);
    }

    #[test]
    fn parses_functions_with_params() {
        let program = parse("func add(a: int, b: int) -> int:\n    return a + b\n");
        assert_eq!(program.funcs[0].params.len(), 2);
        assert!(program.funcs[0].ret.is_some());
    }

    // ---- AX-015: the `def` / `fn` / `pub fn` keyword surface ---------------------------

    fn parse_in(src: &str, dialect: crate::dialect::Dialect) -> Program {
        let tokens = Lexer::new(src).tokenize().unwrap();
        Parser::new(tokens, dialect).parse_program().unwrap()
    }

    #[test]
    fn fn_keyword_defines_a_function_in_both_dialects() {
        let native = parse_in("fn add(a: int, b: int) -> int:\n    return a + b\n", crate::dialect::Dialect::Native);
        assert_eq!(native.funcs[0].name, "add");
        assert_eq!(native.funcs[0].abi, crate::ast::FuncAbi::Native);
        let compat = parse_in("fn add(a: int, b: int) -> int:\n    return a + b\n", crate::dialect::Dialect::Compat);
        assert_eq!(compat.funcs[0].abi, crate::ast::FuncAbi::Compat);
    }

    #[test]
    fn def_and_fn_are_both_accepted_and_the_dialect_sets_the_abi() {
        // The keyword documents intent; the ABI follows the module dialect either way.
        for kw in ["def", "fn", "func"] {
            let native = parse_in(&format!("{kw} f(a: int) -> int:\n    return a\n"), crate::dialect::Dialect::Native);
            assert_eq!(native.funcs[0].abi, crate::ast::FuncAbi::Native, "{kw} in native");
            let compat = parse_in(&format!("{kw} f(a):\n    return a\n"), crate::dialect::Dialect::Compat);
            assert_eq!(compat.funcs[0].abi, crate::ast::FuncAbi::Compat, "{kw} in compat");
        }
    }

    #[test]
    fn pub_fn_parses_as_a_native_function() {
        let program = parse_in("pub fn add(a: int, b: int) -> int:\n    return a + b\n", crate::dialect::Dialect::Native);
        assert_eq!(program.funcs[0].name, "add");
        assert_eq!(program.funcs[0].params.len(), 2);
        assert_eq!(program.funcs[0].abi, crate::ast::FuncAbi::Native);
    }

    #[test]
    fn pub_without_fn_is_an_identifier_not_a_modifier() {
        // `pub` only modifies a following `fn`; elsewhere it is an ordinary identifier, so a
        // script binding named `pub` keeps working.
        let program = parse_in("let pub = 3\nprint(pub)\n", crate::dialect::Dialect::Native);
        assert_eq!(program.funcs.len(), 1); // synthesized main holds the script
    }

    #[test]
    fn fn_is_a_keyword_and_rejects_expression_position() {
        let tokens = Lexer::new("let f = fn\n").tokenize().unwrap();
        assert!(Parser::new(tokens, crate::dialect::Dialect::Native).parse_program().is_err());
    }

    // ---- AX-022: `@archx.*` safety opt-out decorators ----------------------------------------

    #[test]
    fn parses_safety_opt_out_decorators() {
        let program = parse_in(
            "@archx.unsafe(\"i < len(xs) by the loop\")\n@archx.boundscheck(False)\n@archx.negative_index(False)\n@archx.overflow(assume)\nfn f(xs: list[int]) -> int:\n    return xs[0]\n",
            crate::dialect::Dialect::Native,
        );
        let safety = &program.funcs[0].safety;
        assert!(safety.boundscheck_off.is_some());
        assert!(safety.negative_index_off.is_some());
        assert!(safety.overflow_assume.is_some());
        assert_eq!(safety.unsafe_proof.as_ref().unwrap().0, "i < len(xs) by the loop");
        assert!(!program.funcs[0].safety.is_default());
    }

    #[test]
    fn opt_out_without_unsafe_marker_is_e0803() {
        let tokens = Lexer::new("@archx.boundscheck(False)\nfn f(xs: list[int]) -> int:\n    return xs[0]\n").tokenize().unwrap();
        let err = Parser::new(tokens, crate::dialect::Dialect::Native).parse_program().unwrap_err();
        assert_eq!(err.code, Some(crate::error_codes::Code::UnsafeOptOutWithoutMarker));
    }

    #[test]
    fn empty_proof_is_rejected() {
        let tokens = Lexer::new("@archx.unsafe(\"\")\n@archx.overflow(assume)\nfn f(a: int) -> int:\n    return a * 2\n").tokenize().unwrap();
        let err = Parser::new(tokens, crate::dialect::Dialect::Native).parse_program().unwrap_err();
        assert_eq!(err.code, Some(crate::error_codes::Code::UnsafeOptOutWithoutMarker));
    }

    #[test]
    fn compat_rejects_safety_opt_outs() {
        for dec in ["boundscheck(False)", "negative_index(False)", "overflow(assume)"] {
            let src = format!("@archx.unsafe(\"reason\")\n@archx.{dec}\ndef f(xs):\n    return xs[0]\n");
            let tokens = Lexer::new(&src).tokenize().unwrap();
            let err = Parser::new(tokens, crate::dialect::Dialect::Compat).parse_program().unwrap_err();
            assert_eq!(err.code, Some(crate::error_codes::Code::UnsafeOptOutInDialect), "{dec} in compat");
        }
    }

    #[test]
    fn unknown_and_malformed_decorators_are_syntax_errors() {
        for src in [
            "@archx.magic(False)\nfn f() -> int:\n    return 0\n",
            "@foo.boundscheck(False)\nfn f() -> int:\n    return 0\n",
            "@archx.boundscheck(True)\nfn f() -> int:\n    return 0\n",
            "@archx.overflow(always)\nfn f() -> int:\n    return 0\n",
            "@archx.unsafe(\"r\")\n@archx.boundscheck(False)\n@archx.boundscheck(False)\nfn f() -> int:\n    return 0\n",
        ] {
            let tokens = Lexer::new(src).tokenize().unwrap();
            assert!(
                Parser::new(tokens, crate::dialect::Dialect::Native).parse_program().is_err(),
                "{src:?} must be rejected"
            );
        }
    }

    #[test]
    fn methods_accept_decorators_too() {
        let program = parse_in(
            "class P:\n    x: int\n    @archx.unsafe(\"single-element cache\")\n    @archx.boundscheck(False)\n    def get(self) -> int:\n        return self.x\n",
            crate::dialect::Dialect::Native,
        );
        assert!(program.structs[0].methods[0].safety.boundscheck_off.is_some());
    }

    #[test]
    fn parses_if_else() {
        let program = parse(
            "func main():\n    let x = 1\n    if x > 0:\n        print(\"yes\")\n    else:\n        print(\"no\")\n",
        );
        assert_eq!(program.funcs[0].body.len(), 2);
    }

    #[test]
    fn parses_elif_chain() {
        let program = parse(
            "func main():\n    let x = 2\n    if x == 1:\n        print(1)\n    elif x == 2:\n        print(2)\n    else:\n        print(3)\n",
        );
        assert_eq!(program.funcs[0].body.len(), 2);
    }

    #[test]
    fn parses_booleans_and_comparisons() {
        let program = parse("func main():\n    let b = 1 < 2 and not false\n    print(b)\n");
        assert_eq!(program.funcs[0].body.len(), 2);
    }

    #[test]
    fn parses_while_and_assignment() {
        let program = parse(
            "func main():\n    let n = 0\n    while n < 5:\n        n = n + 1\n    print(n)\n",
        );
        assert_eq!(program.funcs[0].body.len(), 3);
    }

    #[test]
    fn parses_for_and_break_continue() {
        let program = parse(
            "func main():\n    for i in 0..10:\n        if i == 3:\n            continue\n        if i == 7:\n            break\n        print(i)\n",
        );
        assert_eq!(program.funcs[0].body.len(), 1);
    }

    #[test]
    fn parses_arrays_indexing_and_compound_assign() {
        let program = parse(
            "func sum(xs: [int]) -> int:\n    let total = 0\n    for i in 0..len(xs):\n        total += xs[i]\n    return total\n\nfunc main():\n    let empty: [int] = []\n    let buf = [0; 8]\n    buf[0] = 10\n    buf[0] += 5\n    print(sum([1, 2, 3,]))\n",
        );
        assert_eq!(program.funcs.len(), 2);
        assert_eq!(program.funcs[0].params[0].ty, Type::Array(Box::new(Type::Int)));
    }

    #[test]
    fn parses_structs_regions_step_and_foreach() {
        let program = parse(
            "struct Point:\n    x: int\n    y: int\n\nfunc main():\n    region:\n        let pts = [Point(1, 2); 4]\n        pts[0].x += 5\n        for i in 0..4 step 2:\n            print(pts[i].x)\n        for p in pts:\n            print(p.y)\n",
        );
        assert_eq!(program.structs.len(), 1);
        assert_eq!(program.structs[0].fields.len(), 2);
        assert_eq!(program.funcs.len(), 1);
    }

    #[test]
    fn parses_pythonic_def_class_range_enumerate_fstring_and_script() {
        let program = parse(
            "\
class Vec2:
    x: float
    y: float

    def mag_sq(self) -> float:
        return self.x ** 2.0 + self.y ** 2.0

def scale(xs: list[int], k: int) -> None:
    for i, v in enumerate(xs):
        xs[i] = v * k

nums = [1] * 1_000
for i in range(0, len(nums), 2):
    nums[i] = i // 2
print(f\"count={len(nums)}\", end=\"\\n\")
",
        );
        assert_eq!(program.structs.len(), 1);
        assert_eq!(program.structs[0].methods.len(), 1);
        assert_eq!(program.funcs.len(), 2);
        assert_eq!(program.funcs[1].name, "main");
    }

    #[test]
    fn rejects_deeply_nested_unary_without_stack_overflow() {
        let mut src = String::from("func main():\n    let x = ");
        for _ in 0..300 {
            src.push('-');
        }
        src.push_str("1\n");
        let tokens = Lexer::new(&src).tokenize().unwrap();
        assert!(Parser::new(tokens, crate::dialect::Dialect::Native).parse_program().is_err());
    }

    #[test]
    fn rejects_invalid_assignment_target() {
        let tokens = Lexer::new("func main():\n    1 + 2 = 3\n")
            .tokenize()
            .unwrap();
        assert!(Parser::new(tokens, crate::dialect::Dialect::Native).parse_program().is_err());
    }

    #[test]
    fn rejects_missing_colon() {
        let tokens = Lexer::new("func main()\n    print(\"x\")\n").tokenize().unwrap();
        assert!(Parser::new(tokens, crate::dialect::Dialect::Native).parse_program().is_err());
    }

    #[test]
    fn parses_enums_tuples_optionals_match_and_init_class() {
        let program = parse(
            "\
enum Event:
    Add(int, int)
    Reset

class Body:
    def __init__(self, x: float, mass: float):
        self.x = x
        self.mass = mass

def run(ev: Event) -> (int, int) | None:
    match ev:
        case Event.Add(a, b) if a >= 0:
            return a, b
        case Event.Add(_, _) | Event.Reset:
            return None
",
        );
        assert_eq!(program.enums.len(), 1);
        assert_eq!(program.enums[0].variants.len(), 2);
        assert_eq!(program.structs.len(), 1);
        assert_eq!(program.structs[0].fields.len(), 2);
        assert_eq!(program.funcs.len(), 1);
    }
}


/// One module-level entry in source order: a foldable constant or an ordinary script statement.
enum ModuleEntry {
    Const(GlobalConst),
    Stmt(Stmt),
}

/// Collects `global name` declarations so codegen can resolve those names to module-level
/// constants. The declaration itself is a no-op statement (see `StmtKind::Global`).
/// Parses a module-level literal binding (``NAME = 10``) into a constant so it does not run as part
/// of the script `main`. Module statements and their bindings keep their source order, so a name is
/// only constant-folded once nothing later depends on the in-order value.
fn script_binding_kind(stmt: &Stmt) -> Option<(String, Option<Type>, Expr, Span)> {
    fn is_literal(e: &Expr) -> bool {
        matches!(
            e.kind,
            ExprKind::Int(_)
                | ExprKind::Float(_)
                | ExprKind::Bool(_)
                | ExprKind::Str(_)
                | ExprKind::NoneLit
        )
    }
    match &stmt.kind {
        StmtKind::Let { name, ty, value } if is_literal(value) => {
            Some((name.clone(), ty.clone(), value.clone(), stmt.span))
        }
        StmtKind::Assign {
            target: AssignTarget::Var(name),
            op: None,
            value,
        } if is_literal(value) => Some((name.clone(), None, value.clone(), stmt.span)),
        _ => None,
    }
}

/// Conservative "could this statement bind `name`" check used to decide whether a module-level
/// literal can be constant-folded.
fn stmt_binds_name(stmt: &Stmt, name: &str) -> bool {
    match &stmt.kind {
        StmtKind::Let { name: n, .. } | StmtKind::Del { name: n } => n == name,
        StmtKind::Assign { target, .. } => matches!(target, AssignTarget::Var(n) if n == name),
        StmtKind::TupleAssign { targets, .. } => targets.iter().any(|t| t == name),
        StmtKind::Global { names } => names.iter().any(|n| n == name),
        StmtKind::If {
            then_body,
            else_body,
            ..
        } => {
            then_body.iter().any(|s| stmt_binds_name(s, name))
                || else_body
                    .as_ref()
                    .map_or(false, |b| b.iter().any(|s| stmt_binds_name(s, name)))
        }
        StmtKind::While { body, .. }
        | StmtKind::For { body, .. }
        | StmtKind::ForEach { body, .. }
        | StmtKind::ForEnumerate { body, .. }
        | StmtKind::ForDictItems { body, .. }
        | StmtKind::ForZip { body, .. }
        | StmtKind::ForTupleUnpack { body, .. }
        | StmtKind::Region { body } => body.iter().any(|s| stmt_binds_name(s, name)),
        StmtKind::Match { cases, .. } => cases
            .iter()
            .any(|c| c.body.iter().any(|s| stmt_binds_name(s, name))),
        _ => false,
    }
}

fn collect_global_decls(stmts: &[Stmt]) -> Vec<String> {
    let mut out = Vec::new();
    for s in stmts {
        match &s.kind {
            StmtKind::Global { names } => {
                for n in names {
                    if !out.contains(n) {
                        out.push(n.clone());
                    }
                }
            }
            StmtKind::If {
                then_body,
                else_body,
                ..
            } => {
                out.extend(collect_global_decls(then_body));
                if let Some(eb) = else_body {
                    out.extend(collect_global_decls(eb));
                }
            }
            StmtKind::While { body, .. }
            | StmtKind::For { body, .. }
            | StmtKind::ForEach { body, .. }
            | StmtKind::ForEnumerate { body, .. }
            | StmtKind::ForDictItems { body, .. }
            | StmtKind::ForZip { body, .. }
            | StmtKind::ForTupleUnpack { body, .. }
            | StmtKind::Region { body } => out.extend(collect_global_decls(body)),
            _ => {}
        }
    }
    out
}
