//! Bounded-depth recursive-descent parser turning token streams into the Archx AST.
//! Supports 1:1 Python syntax (`def`, `class`, `range`, `enumerate`, `f"..."`, `with region:`,
//! type-optional assignments, `//`, `**`, `in`, ternary `a if c else b`, top-level scripts)
//! alongside classic Archx syntax (`func`, `struct`, `let`, `a..b step k`, `[val; n]`).

use crate::ast::*;
use crate::diag::{Diagnostic, Result, Span};
use crate::token::{FStrTokenPart, Token, TokenKind};

const MAX_NESTING: usize = 128;

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    depth: usize,
    /// The contract every parsed node is tagged with (AX-013). The directive is read before parsing,
    /// so the parser never has to guess.
    dialect: crate::dialect::Dialect,
    /// AX-067: the static value of `__name__` for this module. `"__main__"` for a program's root
    /// entry module, the canonical dotted module name for an imported module, and the module's own
    /// name when a source file is built as a library crate (there is no program entry then).
    module_name: String,
    /// AX-067: true only for the root module of a `bin` build. A non-entry module's
    /// `if __name__ == "__main__":` guard is statically false, so it is pruned at parse time: the
    /// module's script body then contains only its real top-level initialization (and a
    /// guard-only module synthesizes no init function at all).
    is_program_entry: bool,
    /// AX-067: spans of expressions that were spelled `__name__` in source. Guard folding uses
    /// this to distinguish `__name__ == "__main__"` from an unrelated comparison of two literals.
    name_refs: std::collections::HashSet<(usize, usize)>,
}

mod expr;
mod item;
mod stmt;
mod typ;

impl Parser {
    pub fn new(tokens: Vec<Token>, dialect: crate::dialect::Dialect) -> Self {
        Self {
            tokens,
            pos: 0,
            dialect,
            depth: 0,
            module_name: "__main__".to_string(),
            is_program_entry: true,
            name_refs: std::collections::HashSet::new(),
        }
    }

    /// AX-067: parse a module whose `__name__` is known statically. Imported modules pass their
    /// canonical dotted name and `is_program_entry = false`; a `bin` root passes `"__main__"`
    /// and `true`; a library crate root passes its own module name and `false`.
    pub fn for_module(
        tokens: Vec<Token>,
        dialect: crate::dialect::Dialect,
        module_name: impl Into<String>,
        is_program_entry: bool,
    ) -> Self {
        Self {
            module_name: module_name.into(),
            is_program_entry,
            ..Self::new(tokens, dialect)
        }
    }

    pub fn parse_program(&mut self) -> Result<Program> {
        let mut structs = Vec::new();
        let mut traits = Vec::new();
        let mut enums = Vec::new();
        let mut funcs = Vec::new();
        let mut externs: Vec<ExternDecl> = Vec::new();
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
                && matches!(self.peek_at(1).kind, TokenKind::Struct | TokenKind::Class);
            // AX-052: `trait Name:` / `protocol Name:` are contextual declaration heads so
            // `trait` remains an ordinary identifier elsewhere.
            let is_trait_head = |p: &Parser, off: usize| {
                matches!(&p.peek_at(off).kind, TokenKind::Ident(k) if k == "trait" || k == "protocol" || k == "interface")
                    && matches!(&p.peek_at(off + 1).kind, TokenKind::Ident(_))
                    && matches!(
                        p.peek_at(off + 2).kind,
                        TokenKind::Colon | TokenKind::LParen
                    )
            };
            let pub_trait = matches!(&self.peek().kind, TokenKind::Ident(k) if k == "pub")
                && is_trait_head(self, 1);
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
            } else if pub_trait {
                self.bump(); // `pub`
                traits.push(self.parse_trait(true)?);
            } else if pub_enum {
                self.bump(); // `pub`
                enums.push(self.parse_enum(true)?);
            } else if pub_const {
                let pub_span = self.peek().span;
                self.bump(); // `pub`
                let stmt = self.parse_stmt()?;
                match script_binding_kind(&stmt) {
                    Some((name, ty, value, span)) => {
                        module_entries.push(ModuleEntry::Const(Box::new(GlobalConst {
                            name,
                            ty,
                            value,
                            is_pub: true,
                            span,
                        })));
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
            } else if self.check(&TokenKind::Struct) || self.check(&TokenKind::Class) {
                structs.push(self.parse_struct(false)?);
            } else if is_trait_head(self, 0) {
                traits.push(self.parse_trait(false)?);
            } else if matches!(&self.peek().kind, TokenKind::Ident(k) if k == "enum")
                && matches!(&self.peek_at(1).kind, TokenKind::Ident(_))
                && self.peek_at(2).kind == TokenKind::Colon
            {
                enums.push(self.parse_enum(false)?);
            } else if self.is_import_decl() {
                imports.push(self.parse_import()?);
            } else if self.is_extern_decl() || self.check(&TokenKind::At) {
                // AX-044: decorators precede either a function/method or an `extern "C"`
                // declaration; parse them once, then branch on what follows.
                let safety = self.parse_decorators()?;
                if self.is_extern_decl() {
                    externs.push(self.parse_extern(safety)?);
                } else {
                    funcs.push(self.parse_func_after_decorators(safety)?);
                }
            } else if self.is_pub_fn()
                || self.check(&TokenKind::Func)
                || self.check(&TokenKind::NativeFn)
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
                        module_entries.push(ModuleEntry::Const(Box::new(GlobalConst {
                            name,
                            ty,
                            value,
                            is_pub: false,
                            span,
                        })));
                    }
                    None => module_entries.push(ModuleEntry::Stmt(Box::new(stmt))),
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
                consts.push((**c).clone());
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
                    top_stmts.push(*st);
                }
                ModuleEntry::Const(c) => {
                    if consts.iter().any(|f| f.name == c.name) {
                        continue;
                    }
                    let c = *c;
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

        // AX-067: an imported module's (or library module's) `if __name__ == "__main__":` guard
        // is statically false. Pruning it here means the module's script body is exactly its real
        // top-level initialization: a dependency with only definitions + a main guard synthesizes
        // no `__archx_init_*` call at all, and its user-written `main` remains an ordinary
        // function instead of being renamed by the script-`main` wrapper. The root `bin` module is
        // left untouched (its guard is true and the parser/migrator keeps the original shape).
        if !self.is_program_entry {
            top_stmts = simplify_entry_guards(top_stmts, &self.name_refs);
        }

        if !top_stmts.is_empty() {
            if crate::ast::stmts_contain_yield(&top_stmts) {
                return Err(Diagnostic::new(
                    "`yield` is only allowed inside a function body",
                    top_stmts[0].span,
                ));
            }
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
            traits,
            enums,
            funcs,
            externs,
            consts,
        })
    }

    fn enter_depth(&mut self) -> Result<()> {
        self.depth += 1;
        if self.depth > MAX_NESTING {
            self.depth -= 1;
            return Err(self.error(format!("maximum nesting depth ({MAX_NESTING}) exceeded")));
        }
        Ok(())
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
/// AX-067: evaluate a statically-known entry guard (`__name__ == "__main__"` / `!=`, either
/// operand order, optionally negated) to its boolean value. Returns `None` for any other
/// condition — those stay ordinary runtime `if` statements.
fn entry_guard_value(
    cond: &Expr,
    name_refs: &std::collections::HashSet<(usize, usize)>,
) -> Option<bool> {
    match &cond.kind {
        ExprKind::Unary {
            op: UnOp::Not,
            expr,
        } => entry_guard_value(expr, name_refs).map(|value| !value),
        ExprKind::Binary {
            op: op @ (BinOp::Eq | BinOp::Ne),
            lhs,
            rhs,
        } => {
            let is_name = |expr: &Expr| {
                name_refs.contains(&(expr.span.line, expr.span.col))
                    && matches!(&expr.kind, ExprKind::Str(_))
            };
            let (name, other) = if is_name(lhs) {
                (lhs, rhs)
            } else if is_name(rhs) {
                (rhs, lhs)
            } else {
                return None;
            };
            let (ExprKind::Str(module_name), ExprKind::Str(literal)) = (&name.kind, &other.kind)
            else {
                return None;
            };
            let equal = module_name == literal;
            Some(if *op == BinOp::Eq { equal } else { !equal })
        }
        _ => None,
    }
}

/// AX-067: replace statically-decided top-level entry guards with the branch that actually runs.
/// Only called for non-entry modules, where a `__name__ == "__main__"` guard is false and its
/// body (the module's demo/entry block) must never execute when the module is imported.
fn simplify_entry_guards(
    stmts: Vec<Stmt>,
    name_refs: &std::collections::HashSet<(usize, usize)>,
) -> Vec<Stmt> {
    let mut out = Vec::with_capacity(stmts.len());
    for stmt in stmts {
        if let StmtKind::If {
            cond,
            then_body,
            else_body,
        } = &stmt.kind
        {
            if let Some(value) = entry_guard_value(cond, name_refs) {
                let branch = if value {
                    then_body.clone()
                } else {
                    else_body.clone().unwrap_or_default()
                };
                out.extend(simplify_entry_guards(branch, name_refs));
                continue;
            }
        }
        out.push(stmt);
    }
    out
}

fn rewrite_main_calls_in_stmts(stmts: &mut [Stmt]) {
    for s in stmts {
        match &mut s.kind {
            StmtKind::Let { value, .. } => rewrite_main_calls_in_expr(value),
            StmtKind::LocalFunc(func) => rewrite_main_calls_in_stmts(&mut func.body),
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
            StmtKind::Try {
                body,
                handlers,
                else_body,
                finally_body,
            } => {
                rewrite_main_calls_in_stmts(body);
                for h in handlers {
                    rewrite_main_calls_in_stmts(&mut h.body);
                }
                if let Some(eb) = else_body {
                    rewrite_main_calls_in_stmts(eb);
                }
                if let Some(fb) = finally_body {
                    rewrite_main_calls_in_stmts(fb);
                }
            }
            StmtKind::Raise { exc } => {
                if let Some(e) = exc {
                    rewrite_main_calls_in_expr(e);
                }
            }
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
            StmtKind::Try {
                body,
                handlers,
                else_body,
                finally_body,
            } => {
                if stmts_have_value_return(body)
                    || handlers.iter().any(|h| stmts_have_value_return(&h.body))
                    || else_body
                        .as_ref()
                        .is_some_and(|b| stmts_have_value_return(b))
                    || finally_body
                        .as_ref()
                        .is_some_and(|b| stmts_have_value_return(b))
                {
                    return true;
                }
            }
            StmtKind::LocalFunc(_) => {}
            StmtKind::Raise { .. } => {}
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
        ExprKind::Try { expr } => rewrite_main_calls_in_expr(expr),
        ExprKind::Starred(inner) => rewrite_main_calls_in_expr(inner),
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
        ExprKind::Closure { captures, .. } => {
            for c in captures {
                rewrite_main_calls_in_expr(c);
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
                match p {
                    FStrPart::Expr(e) | FStrPart::Formatted { expr: e, .. } => {
                        rewrite_main_calls_in_expr(e);
                        if let FStrPart::Formatted { spec: Some(parts), .. } = p {
                            for sp in parts {
                                if let FStrSpecPart::Expr(e) = sp {
                                    rewrite_main_calls_in_expr(e);
                                }
                            }
                        }
                    }
                    FStrPart::Lit(_) => {}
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
        ExprKind::ArrayRepeat { value, count, .. } => {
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
                    kind: ParamKind::Normal,
                });
            }
        }
    }
    fields
}


/// One module-level entry in source order: a foldable constant or an ordinary script statement.
enum ModuleEntry {
    Const(Box<GlobalConst>),
    Stmt(Box<Stmt>),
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
        StmtKind::LocalFunc(func) => func.name == name,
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
                    .is_some_and(|b| b.iter().any(|s| stmt_binds_name(s, name)))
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
        StmtKind::Try {
            body,
            handlers,
            else_body,
            finally_body,
        } => {
            body.iter().any(|s| stmt_binds_name(s, name))
                || handlers.iter().any(|h| {
                    h.name.as_deref() == Some(name)
                        || h.body.iter().any(|s| stmt_binds_name(s, name))
                })
                || else_body
                    .as_ref()
                    .is_some_and(|b| b.iter().any(|s| stmt_binds_name(s, name)))
                || finally_body
                    .as_ref()
                    .is_some_and(|b| b.iter().any(|s| stmt_binds_name(s, name)))
        }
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
            StmtKind::LocalFunc(_) => {}
            StmtKind::While { body, .. }
            | StmtKind::For { body, .. }
            | StmtKind::ForEach { body, .. }
            | StmtKind::ForEnumerate { body, .. }
            | StmtKind::ForDictItems { body, .. }
            | StmtKind::ForZip { body, .. }
            | StmtKind::ForTupleUnpack { body, .. }
            | StmtKind::Region { body } => out.extend(collect_global_decls(body)),
            StmtKind::Try {
                body,
                handlers,
                else_body,
                finally_body,
            } => {
                out.extend(collect_global_decls(body));
                for h in handlers {
                    out.extend(collect_global_decls(&h.body));
                }
                if let Some(eb) = else_body {
                    out.extend(collect_global_decls(eb));
                }
                if let Some(fb) = finally_body {
                    out.extend(collect_global_decls(fb));
                }
            }
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;

    fn parse(src: &str) -> Program {
        let tokens = Lexer::new(src).tokenize().unwrap();
        Parser::new(tokens, crate::dialect::Dialect::Native).parse_program().unwrap()
    }

    #[test]
    fn ax067_imported_module_gets_its_name_and_prunes_the_main_guard() {
        // The dependency's `main` stays an ordinary function (not renamed, not a script init)
        // and the false `__main__` guard is dropped; its `__name__` folds to its dotted name.
        let src = "def main():\n    return __name__\nif __name__ == \"__main__\":\n    print(\"bad\")\n";
        let tokens = Lexer::new(src).tokenize().unwrap();
        let program = Parser::for_module(tokens, crate::dialect::Dialect::Compat, "pkg.util", false)
            .parse_program()
            .unwrap();
        assert_eq!(program.funcs.len(), 1, "guard-only script must not synthesize main");
        assert_eq!(program.funcs[0].name, "main");
        assert!(!program.funcs[0].is_script_main);
        match &program.funcs[0].body[0].kind {
            StmtKind::Return(Some(value)) => {
                assert!(matches!(&value.kind, ExprKind::Str(name) if name == "pkg.util"));
            }
            other => panic!("expected `return __name__`, got {other:?}"),
        }
    }

    #[test]
    fn ax067_root_keeps_its_main_guard_and_script_entry() {
        let src = "def main():\n    print(__name__)\nif __name__ == \"__main__\":\n    main()\n";
        let tokens = Lexer::new(src).tokenize().unwrap();
        let program = Parser::for_module(tokens, crate::dialect::Dialect::Compat, "__main__", true)
            .parse_program()
            .unwrap();
        assert!(program.funcs.iter().any(|f| f.name == "__archx_user_main"));
        let script = program
            .funcs
            .iter()
            .find(|f| f.is_script_main)
            .expect("root script entry");
        assert_eq!(script.name, "main");
        assert!(matches!(script.body[0].kind, StmtKind::If { .. }));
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
    fn elif_chains_are_iterative_and_keep_the_nesting_bound() {
        // The chain is walked iteratively (no per-branch parser frames), but
        // each branch still charges one `MAX_NESTING` level: a long chain
        // inside the bound parses, and one past it is a clean error rather
        // than a stack overflow.
        let chain = |branches: usize| {
            let mut src = String::from("x = 0\nif x == 0:\n    x = 1\n");
            for k in 1..branches {
                src.push_str(&format!("elif x == {k}:\n    x = {k}\n"));
            }
            src.push_str("else:\n    x = -1\n");
            src
        };
        let tokens = Lexer::new(&chain(60)).tokenize().unwrap();
        assert!(Parser::new(tokens, crate::dialect::Dialect::Native)
            .parse_program()
            .is_ok());
        let tokens = Lexer::new(&chain(200)).tokenize().unwrap();
        let err = Parser::new(tokens, crate::dialect::Dialect::Native)
            .parse_program()
            .expect_err("200-branch elif chain exceeds the nesting bound");
        assert!(
            err.message.contains(&format!("maximum nesting depth ({MAX_NESTING})")),
            "unexpected diagnostic: {}",
            err.message
        );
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

    #[test]
    fn parses_result_propagation_and_compat_exceptions() {
        let program = parse(
            "fn f() -> Result[int, str]:\n    let r: Result[int, str] = Ok(1)\n    let v = r?\n    return Err(\"x\")\n",
        );
        assert_eq!(program.funcs.len(), 1);
        let ret = program.funcs[0].ret.as_ref().expect("return type");
        assert!(matches!(ret, Type::Result { .. }), "ret was {:?}", ret);
        let mut saw_try = false;
        for stmt in &program.funcs[0].body {
            if let StmtKind::Let { value, .. } = &stmt.kind {
                if matches!(value.kind, ExprKind::Try { .. }) {
                    saw_try = true;
                }
            }
        }
        assert!(saw_try, "`r?` must parse as ExprKind::Try");

        // Compat exception statements parse only in compat modules.
        let compat_src = "try:\n    pass\nexcept ValueError as e:\n    raise\nelse:\n    pass\nfinally:\n    pass\n";
        let tokens = Lexer::new(compat_src).tokenize().unwrap();
        let compat = Parser::new(tokens, crate::dialect::Dialect::Compat)
            .parse_program()
            .unwrap();
        assert!(matches!(compat.funcs[0].body[0].kind, StmtKind::Try { .. }));

        let tokens = Lexer::new(compat_src).tokenize().unwrap();
        let err = Parser::new(tokens, crate::dialect::Dialect::Native)
            .parse_program()
            .unwrap_err();
        assert!(
            err.message.contains("compat-dialect feature"),
            "native `try` must be rejected as compat-only, got: {}",
            err.message
        );

        // `Result[T, E]` is native-only, and compat rejects the type annotation.
        let tokens = Lexer::new("def f() -> Result[int, str]:\n    return 1\n")
            .tokenize()
            .unwrap();
        let err = Parser::new(tokens, crate::dialect::Dialect::Compat)
            .parse_program()
            .unwrap_err();
        assert!(err.message.contains("native-only"), "got: {}", err.message);
    }
}
