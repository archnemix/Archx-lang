//! AX-019: `archx migrate --to=native` — an AST-based source rewriter.
//!
//! The parser is dialect-neutral (`def`/`func` share `TokenKind::Func`, `class`/`struct` share
//! `TokenKind::Struct`, and `for i in range(n)` / `for i in 0..n` produce the same `StmtKind::For`
//! node), so migration is: parse the source under the compat contract, then *emit* the tree as
//! native source. Because the emitter walks the typed AST, every construct the parser understood
//! is re-emitted faithfully; anything that has no native meaning is rewritten (`list(range(n))`
//! -> `[i for i in range(n)]`) or called out in the migration report.
//!
//! The transforms:
//!   * the module gains the `# archx: dialect=native, version=1` directive;
//!   * `def` -> `fn`, `class` -> `struct` (with `__init__` folded into the field list when it
//!     is pure `self.x = x` boilerplate);
//!   * the first binding of a name in a scope becomes `let name = ...` (`let name: T = ...` when
//!     the source carried an annotation); later assignments stay bare;
//!   * type spellings become native: `list[T]` -> `[T]`, `tuple[A, B]` -> `(A, B)`,
//!     `dict[K, V]` / `set[T]` / `T | None` unchanged;
//!   * `for i in range(a, b)` -> `for i in a..b` (the AST already normalized both forms);
//!   * the parser's script-main wrapper is unwrapped back to top-level statements, with the
//!     `__name__ == "__main__"` guard restored.
//!
//! The report (stderr) lists semantics that *change* under the native contract rather than
//! refuse outright: bool repr (`True` -> `true`), byte-based string indexing, big-int trapping,
//! and type-changing rebinds (which native boxes as `any`). Constructs with no native meaning at
//! all (`try`/`except`/`finally`, `raise`, dynamic namespace/introspection builtins such as
//! `eval`) are collected as *refusals*: the CLI prints them and exits nonzero without writing a
//! broken translation.

use std::collections::{HashMap, HashSet};

mod infer;

use crate::ast::{
    AssignTarget, BinOp, CompClause, EnumDef, Expr, ExprKind, FStrConv, FStrPart, FStrSpecPart,
    Func, MatchCase, Param, ParamKind, Pattern, Program, Stmt, StmtKind, StructDef, Type, UnOp,
};
use crate::diag::Diagnostic;

/// One line of the migration report: a source location plus what the reader should know.
#[derive(Debug, Clone)]
pub struct MigrationNote {
    pub line: usize,
    pub col: usize,
    pub message: String,
}

/// The migrated source plus the human-readable report of semantics that change under native.
#[derive(Debug)]
pub struct Migration {
    pub source: String,
    pub notes: Vec<MigrationNote>,
    /// Constructs that have no native translation at all. A non-empty list means the caller must
    /// refuse the migration (nonzero exit, do not write the partial translation).
    pub refusals: Vec<MigrationNote>,
}

/// Python builtin calls that the native dialect does not provide. A local/user definition with
/// the same name shadows the builtin and is not refused.
const UNTRANSLATABLE_CALLS: &[&str] = &[
    "eval",
    "exec",
    "compile",
    "globals",
    "locals",
    "vars",
    "getattr",
    "setattr",
    "delattr",
    "hasattr",
    "__import__",
    "breakpoint",
    "dir",
    "callable",
    "iter",
    "next",
    "open",
    "format",
    "id",
    "hash",
    "repr",
    "ascii",
    "reversed",
];

/// Parse `source` as the compat dialect and re-emit it as a native-dialect module.
pub fn migrate_to_native(source: &str) -> Result<Migration, Diagnostic> {
    let tokens = crate::lexer::Lexer::new(source).tokenize()?;
    let mut parser = crate::parser::Parser::new(tokens, crate::dialect::Dialect::Compat);
    let program = parser.parse_program()?;
    let signatures = infer::infer_program(&program);
    let mut migrator = Migrator {
        notes: Vec::new(),
        refusals: Vec::new(),
        scopes: Vec::new(),
        user_defs: program
            .funcs
            .iter()
            .filter(|f| f.name != "__archx_user_main")
            .map(|f| f.name.clone())
            .collect(),
        signatures,
        current_locals: HashMap::new(),
    };
    let source = migrator.emit_program(&program);
    Ok(Migration {
        source,
        notes: migrator.notes,
        refusals: migrator.refusals,
    })
}

/// The coarse literal shape of a right-hand side, for detecting type-changing rebinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LitKind {
    Int,
    Float,
    Str,
    Bool,
    NoneT,
    List,
    Dict,
    Set,
    Tuple,
    Unknown,
}

impl LitKind {
    fn of(expr: &Expr) -> LitKind {
        match &expr.kind {
            ExprKind::Int(_) | ExprKind::BigInt(_) => LitKind::Int,
            ExprKind::Float(_) => LitKind::Float,
            ExprKind::Str(_) | ExprKind::FString(_) => LitKind::Str,
            ExprKind::Bool(_) => LitKind::Bool,
            ExprKind::NoneLit => LitKind::NoneT,
            ExprKind::ArrayLit(_) | ExprKind::ArrayRepeat { .. } | ExprKind::ListComp { .. } => {
                LitKind::List
            }
            ExprKind::DictLit(_) | ExprKind::DictComp { .. } => LitKind::Dict,
            ExprKind::SetLit(_) | ExprKind::SetComp { .. } => LitKind::Set,
            ExprKind::TupleLit(_) => LitKind::Tuple,
            _ => LitKind::Unknown,
        }
    }

    fn name(self) -> &'static str {
        match self {
            LitKind::Int => "int",
            LitKind::Float => "float",
            LitKind::Str => "str",
            LitKind::Bool => "bool",
            LitKind::NoneT => "None",
            LitKind::List => "list",
            LitKind::Dict => "dict",
            LitKind::Set => "set",
            LitKind::Tuple => "tuple",
            LitKind::Unknown => "unknown",
        }
    }
}

struct Migrator {
    notes: Vec<MigrationNote>,
    refusals: Vec<MigrationNote>,
    /// Lexical scopes for `let` insertion: each maps a name to the last literal shape we saw it
    /// bound to, so a type-changing rebind can be called out.
    scopes: Vec<HashMap<String, LitKind>>,
    /// User-defined function names, which shadow Python builtins during refusal analysis.
    user_defs: HashSet<String>,
    /// Whole-program conservative type inference for signatures/locals.
    signatures: infer::Signatures,
    /// Stable inferred types of the locals in the function currently being emitted.
    current_locals: HashMap<String, Type>,
}

impl Migrator {
    fn note(&mut self, expr_span: crate::diag::Span, message: impl Into<String>) {
        self.notes.push(MigrationNote {
            line: expr_span.line,
            col: expr_span.col,
            message: message.into(),
        });
    }

    fn refuse(&mut self, span: crate::diag::Span, message: impl Into<String>) {
        self.refusals.push(MigrationNote {
            line: span.line,
            col: span.col,
            message: message.into(),
        });
    }

    /// Record a construct the native dialect cannot express. Deduplicated by (line, col, message)
    /// so a construct reached through a rewrite is reported once.
    fn refuse_call(&mut self, name: &str, span: crate::diag::Span) {
        if !UNTRANSLATABLE_CALLS.contains(&name) || self.user_defs.contains(name) {
            return;
        }
        self.refuse(
            span,
            format!(
                "`{name}(...)` has no native equivalent (E0502); rewrite it before migrating or keep the module compat"
            ),
        );
    }

    fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    fn is_bound(&self, name: &str) -> bool {
        self.scopes.iter().rev().any(|s| s.contains_key(name))
    }

    /// Record a binding; on a rebind whose literal shape changes, note the boxing.
    fn bind(&mut self, name: &str, value: &Expr, span: crate::diag::Span) -> bool {
        let kind = LitKind::of(value);
        let mut note: Option<String> = None;
        for scope in self.scopes.iter_mut().rev() {
            if let Some(prev) = scope.get_mut(name) {
                if *prev != kind && *prev != LitKind::Unknown && kind != LitKind::Unknown {
                    note = Some(format!(
                        "`{name}` is rebound from `{}` to `{}`; native boxes a type-changing variable as `any`",
                        prev.name(),
                        kind.name()
                    ));
                }
                *prev = kind;
                if let Some(msg) = note {
                    self.note(span, msg);
                }
                return false;
            }
        }
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name.to_string(), kind);
        }
        true
    }

    fn bind_name(&mut self, name: &str) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name.to_string(), LitKind::Unknown);
        }
    }

    // ----- program structure -------------------------------------------------

    fn emit_program(&mut self, program: &Program) -> String {
        let mut out = String::from("# archx: dialect=native, version=1\n");
        self.push_scope(); // module scope

        // A user-defined `main` was renamed `__archx_user_main` when the module also had script
        // statements; the func still named `main` is then the synthesized script wrapper, which
        // we unwrap back into top-level statements.
        let has_user_main = program.funcs.iter().any(|f| f.name == "__archx_user_main");

        let mut first = true;
        let sep = |out: &mut String, first: &mut bool| {
            if !*first {
                out.push('\n');
            }
            *first = false;
        };

        for c in &program.consts {
            sep(&mut out, &mut first);
            let ty = c.ty.as_ref().map(type_native);
            match ty {
                Some(t) => out.push_str(&format!("{}: {} = {}\n", c.name, t, self.expr(&c.value))),
                None => out.push_str(&format!("{} = {}\n", c.name, self.expr(&c.value))),
            }
        }
        for e in &program.enums {
            sep(&mut out, &mut first);
            self.emit_enum(&mut out, e);
        }
        for s in &program.structs {
            sep(&mut out, &mut first);
            self.emit_struct(&mut out, s);
        }
        for f in &program.funcs {
            sep(&mut out, &mut first);
            if f.name == "main" && has_user_main {
                // Script wrapper: emit the body at module level.
                self.push_scope();
                let prev_locals = std::mem::take(&mut self.current_locals);
                self.current_locals = self
                    .signatures
                    .locals("main")
                    .cloned()
                    .unwrap_or_default();
                for stmt in &f.body {
                    self.emit_stmt(&mut out, stmt, 0);
                }
                self.current_locals = prev_locals;
                self.pop_scope();
            } else {
                self.emit_func(&mut out, f, None, true);
            }
        }
        self.pop_scope();
        out
    }

    fn emit_enum(&mut self, out: &mut String, e: &EnumDef) {
        out.push_str(&format!("enum {}:\n", e.name));
        for v in &e.variants {
            if v.fields.is_empty() {
                out.push_str(&format!("    {}\n", v.name));
            } else {
                let fields = v
                    .fields
                    .iter()
                    .map(type_native)
                    .collect::<Vec<_>>()
                    .join(", ");
                out.push_str(&format!("    {}({})\n", v.name, fields));
            }
        }
    }

    fn emit_struct(&mut self, out: &mut String, s: &StructDef) {
        out.push_str(&format!("struct {}:\n", s.name));
        for field in &s.fields {
            out.push_str(&format!("    {}: {}\n", field.name, type_native(&field.ty)));
        }
        for m in &s.methods {
            if m.name == "__init__" && init_is_boilerplate(m) {
                continue; // the field list above already says everything
            }
            out.push('\n');
            self.emit_func(out, m, Some(&s.name), true);
        }
    }

    fn emit_func(
        &mut self,
        out: &mut String,
        f: &Func,
        struct_name: Option<&str>,
        allow_infer: bool,
    ) {
        let key = allow_infer.then(|| infer::func_key(struct_name, &f.name));
        let inferred_params: Vec<Option<Type>> = match &key {
            Some(k) => (0..f.params.len())
                .map(|i| self.signatures.param(k, i).cloned())
                .collect(),
            None => vec![None; f.params.len()],
        };
        let params = f
            .params
            .iter()
            .enumerate()
            .map(|(i, p)| self.param(p, inferred_params.get(i).and_then(|t| t.as_ref())))
            .collect::<Vec<_>>()
            .join(", ");
        let inferred_ret = key.as_ref().and_then(|k| self.signatures.ret(k).cloned());
        let ret_ty: Option<Type> = match &f.ret {
            Some(t) if *t != Type::Any => Some(t.clone()),
            Some(_) => inferred_ret.or(Some(Type::Any)),
            None => inferred_ret,
        };
        let ret = ret_ty
            .as_ref()
            .map(|t| format!(" -> {}", type_native(t)))
            .unwrap_or_default();
        let name = if f.name == "__archx_user_main" {
            "main"
        } else {
            f.name.as_str()
        };
        let header = format!("fn {name}({params}){ret}:");
        if struct_name.is_some() {
            out.push_str(&indent_block(&header, 1));
        } else {
            out.push_str(&header);
        }
        out.push('\n');
        self.push_scope();
        // Parameters are bound in the function scope.
        for p in &f.params {
            self.bind_name(&p.name);
        }
        let prev_locals = std::mem::take(&mut self.current_locals);
        self.current_locals = key
            .as_ref()
            .and_then(|k| self.signatures.locals(k).cloned())
            .unwrap_or_default();
        let level = if struct_name.is_some() { 2 } else { 1 };
        if f.body.is_empty() {
            out.push_str(&indent_block("pass", level));
            out.push('\n');
        }
        for stmt in &f.body {
            self.emit_stmt(out, stmt, level);
        }
        self.current_locals = prev_locals;
        self.pop_scope();
    }

    fn param(&mut self, p: &Param, inferred: Option<&Type>) -> String {
        if p.name == "self" {
            return "self".to_string();
        }
        let prefix = match p.kind {
            ParamKind::VarArgs => "*",
            ParamKind::KwArgs => "**",
            ParamKind::Normal | ParamKind::KwOnly => "",
        };
        let ty = if p.ty == Type::Any {
            inferred.unwrap_or(&p.ty)
        } else {
            &p.ty
        };
        let mut s = format!("{prefix}{}: {}", p.name, type_native(ty));
        if let Some(default) = &p.default {
            s.push_str(&format!(" = {}", self.expr(default)));
        }
        s
    }

    // ----- statements --------------------------------------------------------

    fn emit_stmt(&mut self, out: &mut String, stmt: &Stmt, level: usize) {
        let pad = "    ".repeat(level);
        match &stmt.kind {
            StmtKind::Let { name, ty, value } => {
                self.bind(name, value, stmt.span);
                match ty {
                    Some(t) => out.push_str(&format!(
                        "{pad}let {name}: {} = {}\n",
                        type_native(t),
                        self.expr(value)
                    )),
                    None => {
                        let inferred = self.current_locals.get(name).cloned();
                        let v = self.expr(value);
                        match inferred {
                            Some(t) => out.push_str(&format!(
                                "{pad}let {name}: {} = {v}\n",
                                type_native(&t)
                            )),
                            None => out.push_str(&format!("{pad}let {name} = {v}\n")),
                        }
                    }
                }
            }
            StmtKind::Assign { target, op, value } => {
                let v = self.expr(value);
                match target {
                    AssignTarget::Var(name) => {
                        if let Some(op) = op {
                            out.push_str(&format!("{pad}{name} {}= {v}\n", op.symbol()));
                        } else if self.bind(name, value, stmt.span) {
                            match self.current_locals.get(name).cloned() {
                                Some(t) => out.push_str(&format!(
                                    "{pad}let {name}: {} = {v}\n",
                                    type_native(&t)
                                )),
                                None => out.push_str(&format!("{pad}let {name} = {v}\n")),
                            }
                        } else {
                            out.push_str(&format!("{pad}{name} = {v}\n"));
                        }
                    }
                    AssignTarget::Index { target, index } => {
                        let t = self.expr(target);
                        let i = self.expr(index);
                        match op {
                            Some(op) => {
                                out.push_str(&format!("{pad}{t}[{i}] {}= {v}\n", op.symbol()))
                            }
                            None => out.push_str(&format!("{pad}{t}[{i}] = {v}\n")),
                        }
                    }
                    AssignTarget::Field { target, field } => {
                        let t = self.expr(target);
                        match op {
                            Some(op) => {
                                out.push_str(&format!("{pad}{t}.{field} {}= {v}\n", op.symbol()))
                            }
                            None => out.push_str(&format!("{pad}{t}.{field} = {v}\n")),
                        }
                    }
                    AssignTarget::Slice {
                        target,
                        start,
                        stop,
                        step,
                    } => {
                        let t = self.expr(target);
                        let s = self.slice_tail(start, stop, step);
                        match op {
                            Some(op) => {
                                out.push_str(&format!("{pad}{t}[{s}] {}= {v}\n", op.symbol()))
                            }
                            None => out.push_str(&format!("{pad}{t}[{s}] = {v}\n")),
                        }
                    }
                }
            }
            StmtKind::TupleAssign { targets, value } => {
                let any_new = targets.iter().any(|t| !self.is_bound(t));
                for t in targets {
                    self.bind(t, value, stmt.span);
                }
                let names = targets.join(", ");
                let v = self.expr(value);
                if any_new {
                    out.push_str(&format!("{pad}let {names} = {v}\n"));
                } else {
                    out.push_str(&format!("{pad}{names} = {v}\n"));
                }
            }
            StmtKind::Return(value) => match value {
                Some(v) => out.push_str(&format!("{pad}return {}\n", self.expr(v))),
                None => out.push_str(&format!("{pad}return\n")),
            },
            StmtKind::Expr(e) => {
                out.push_str(&format!("{pad}{}\n", self.expr(e)));
            }
            StmtKind::If {
                cond,
                then_body,
                else_body,
            } => {
                // The parser folds `__name__` to the literal `"__main__"`, so the module-entry
                // guard arrives as the tautology `"__main__" == "__main__"`. Re-emit the idiom.
                if is_main_guard(cond) {
                    out.push_str(&format!("{pad}if __name__ == \"__main__\":\n"));
                } else {
                    out.push_str(&format!("{pad}if {}:\n", self.expr(cond)));
                }
                self.emit_block(out, then_body, level);
                self.emit_else_chain(out, else_body, level);
            }
            StmtKind::While {
                cond,
                body,
                else_body,
            } => {
                out.push_str(&format!("{pad}while {}:\n", self.expr(cond)));
                self.emit_block(out, body, level);
                self.emit_else_chain(out, else_body, level);
            }
            StmtKind::For {
                var,
                start,
                end,
                step,
                body,
                else_body,
            } => {
                let s = self.expr(start);
                let e = self.expr(end);
                match step {
                    Some(st) => out.push_str(&format!(
                        "{pad}for {var} in {s}..{e} step {}:\n",
                        self.expr(st)
                    )),
                    None => out.push_str(&format!("{pad}for {var} in {s}..{e}:\n")),
                }
                self.push_scope();
                self.bind_name(var);
                self.emit_block_scoped(out, body, level);
                self.pop_scope();
                self.emit_else_chain(out, else_body, level);
            }
            StmtKind::ForEach {
                var,
                iter,
                body,
                else_body,
            } => {
                out.push_str(&format!("{pad}for {var} in {}:\n", self.expr(iter)));
                self.push_scope();
                self.bind_name(var);
                self.emit_block_scoped(out, body, level);
                self.pop_scope();
                self.emit_else_chain(out, else_body, level);
            }
            StmtKind::ForEnumerate {
                idx_var,
                elem_var,
                iter,
                start,
                body,
                else_body,
            } => {
                match start {
                    Some(s) => out.push_str(&format!(
                        "{pad}for {idx_var}, {elem_var} in enumerate({}, {}):\n",
                        self.expr(iter),
                        self.expr(s)
                    )),
                    None => out.push_str(&format!(
                        "{pad}for {idx_var}, {elem_var} in enumerate({}):\n",
                        self.expr(iter)
                    )),
                }
                self.push_scope();
                self.bind_name(idx_var);
                self.bind_name(elem_var);
                self.emit_block_scoped(out, body, level);
                self.pop_scope();
                self.emit_else_chain(out, else_body, level);
            }
            StmtKind::ForDictItems {
                key_var,
                val_var,
                dict,
                body,
                else_body,
            } => {
                out.push_str(&format!(
                    "{pad}for {key_var}, {val_var} in {}.items():\n",
                    self.expr(dict)
                ));
                self.push_scope();
                self.bind_name(key_var);
                self.bind_name(val_var);
                self.emit_block_scoped(out, body, level);
                self.pop_scope();
                self.emit_else_chain(out, else_body, level);
            }
            StmtKind::ForZip {
                vars,
                iters,
                body,
                else_body,
            } => {
                let its = iters
                    .iter()
                    .map(|i| self.expr(i))
                    .collect::<Vec<_>>()
                    .join(", ");
                out.push_str(&format!("{pad}for {} in zip({its}):\n", vars.join(", ")));
                self.push_scope();
                for v in vars {
                    self.bind_name(v);
                }
                self.emit_block_scoped(out, body, level);
                self.pop_scope();
                self.emit_else_chain(out, else_body, level);
            }
            StmtKind::ForTupleUnpack {
                vars,
                iter,
                body,
                else_body,
            } => {
                out.push_str(&format!(
                    "{pad}for {} in {}:\n",
                    vars.join(", "),
                    self.expr(iter)
                ));
                self.push_scope();
                for v in vars {
                    self.bind_name(v);
                }
                self.emit_block_scoped(out, body, level);
                self.pop_scope();
                self.emit_else_chain(out, else_body, level);
            }
            StmtKind::Match { subject, cases } => {
                out.push_str(&format!("{pad}match {}:\n", self.expr(subject)));
                for case in cases {
                    self.emit_case(out, case, level);
                }
            }
            StmtKind::Region { body } => {
                out.push_str(&format!("{pad}with region:\n"));
                self.emit_block(out, body, level);
            }
            StmtKind::Raise { exc } => {
                self.refuse(
                    stmt.span,
                    "`raise` is compat-only and has no native translation (E0801); native reports failures with `Result[T, E]` or traps",
                );
                match exc {
                    Some(e) => out.push_str(&format!("{pad}raise {}\n", self.expr(e))),
                    None => out.push_str(&format!("{pad}raise\n")),
                }
            }
            StmtKind::Try {
                body,
                handlers,
                else_body,
                finally_body,
            } => {
                let tuple_handler = handlers.iter().any(|h| h.types.len() > 1);
                let message = if tuple_handler {
                    "`try`/`except (A, B)` uses a tuple exception handler and is compat-only (E0801); native reports failures with `Result[T, E]` or traps"
                } else {
                    "`try`/`except`/`finally` is compat-only and has no native translation (E0801); native reports failures with `Result[T, E]` or traps"
                };
                self.refuse(stmt.span, message);
                out.push_str(&format!("{pad}try:\n"));
                self.emit_block(out, body, level);
                for h in handlers {
                    // Python 3 requires parentheses around a tuple of exception types.
                    let head = match h.types.len() {
                        0 => String::new(),
                        1 => format!(" {}", h.types[0]),
                        _ => format!(" ({})", h.types.join(", ")),
                    };
                    let bind = match &h.name {
                        Some(n) => format!(" as {n}"),
                        None => String::new(),
                    };
                    out.push_str(&format!("{pad}except{head}{bind}:\n"));
                    self.emit_block(out, &h.body, level);
                }
                if let Some(eb) = else_body {
                    out.push_str(&format!("{pad}else:\n"));
                    self.emit_block(out, eb, level);
                }
                if let Some(fb) = finally_body {
                    out.push_str(&format!("{pad}finally:\n"));
                    self.emit_block(out, fb, level);
                }
            }
            StmtKind::Assert { cond, msg } => match msg {
                Some(m) => out.push_str(&format!(
                    "{pad}assert {}, {}\n",
                    self.expr(cond),
                    self.expr(m)
                )),
                None => out.push_str(&format!("{pad}assert {}\n", self.expr(cond))),
            },
            StmtKind::Del { name } => out.push_str(&format!("{pad}del {name}\n")),
            StmtKind::DelIndex { target, index } => out.push_str(&format!(
                "{pad}del {}[{}]\n",
                self.expr(target),
                self.expr(index)
            )),
            StmtKind::Global { .. } | StmtKind::Pass => out.push_str(&format!("{pad}pass\n")),
            StmtKind::Break => out.push_str(&format!("{pad}break\n")),
            StmtKind::Continue => out.push_str(&format!("{pad}continue\n")),
            StmtKind::LocalFunc(func) => {
                self.bind_name(&func.name);
                self.user_defs.insert(func.name.clone());
                let mut rendered = String::new();
                self.emit_func(&mut rendered, func, None, false);
                for line in rendered.lines() {
                    out.push_str(&pad);
                    out.push_str(line);
                    out.push('\n');
                }
            }
        }
    }

    /// Emit a braced-off child block, substituting `pass` for an empty body.
    fn emit_block(&mut self, out: &mut String, body: &[Stmt], level: usize) {
        self.push_scope();
        self.emit_block_scoped(out, body, level);
        self.pop_scope();
    }

    fn emit_block_scoped(&mut self, out: &mut String, body: &[Stmt], level: usize) {
        if body.is_empty() {
            out.push_str(&format!("{}pass\n", "    ".repeat(level + 1)));
            return;
        }
        for stmt in body {
            self.emit_stmt(out, stmt, level + 1);
        }
    }

    /// `if`/`while`/`for` chains: `else_body` is either an `else:` block or a single `if` that
    /// renders as `elif`. The parser keeps the elif chain nested, so a one-statement `else` whose
    /// statement is an `If` is an `elif`.
    fn emit_else_chain(&mut self, out: &mut String, else_body: &Option<Vec<Stmt>>, level: usize) {
        let Some(body) = else_body else { return };
        let pad = "    ".repeat(level);
        if body.len() == 1 {
            if let StmtKind::If {
                cond,
                then_body,
                else_body,
            } = &body[0].kind
            {
                out.push_str(&format!("{pad}elif {}:\n", self.expr(cond)));
                self.emit_block(out, then_body, level);
                self.emit_else_chain(out, else_body, level);
                return;
            }
        }
        out.push_str(&format!("{pad}else:\n"));
        self.emit_block(out, body, level);
    }

    fn emit_case(&mut self, out: &mut String, case: &MatchCase, level: usize) {
        let pad = "    ".repeat(level + 1);
        let pat = pattern_text(&case.pattern);
        match &case.guard {
            Some(g) => out.push_str(&format!("{pad}case {pat} if {}:\n", self.expr(g))),
            None => out.push_str(&format!("{pad}case {pat}:\n")),
        }
        self.push_scope();
        collect_pattern_bindings(&case.pattern, &mut |n| self.bind_name(n));
        self.emit_block_scoped(out, &case.body, level + 1);
        self.pop_scope();
    }

    // ----- expressions -------------------------------------------------------

    fn slice_tail(
        &mut self,
        start: &Option<Box<Expr>>,
        stop: &Option<Box<Expr>>,
        step: &Option<Box<Expr>>,
    ) -> String {
        let s = start.as_deref().map(|e| self.expr(e)).unwrap_or_default();
        let e = stop.as_deref().map(|e| self.expr(e)).unwrap_or_default();
        match step {
            Some(st) => format!("{s}:{e}:{}", self.expr(st)),
            None => format!("{s}:{e}"),
        }
    }

    fn expr(&mut self, expr: &Expr) -> String {
        self.expr_prec(expr, 0)
    }

    /// Precedence-aware emission: `parent_prec` is the precedence of the enclosing operator; a
    /// child with lower precedence is parenthesized to preserve the AST's grouping.
    fn expr_prec(&mut self, expr: &Expr, parent_prec: u8) -> String {
        match &expr.kind {
            ExprKind::Int(v) => v.to_string(),
            ExprKind::BigInt(text) => {
                self.note(
                    expr.span,
                    format!(
                        "integer literal `{text}` does not fit `i64`; native traps on big ints"
                    ),
                );
                text.clone()
            }
            ExprKind::Float(v) => float_text(*v),
            ExprKind::Bool(v) => {
                if *v {
                    "True".to_string()
                } else {
                    "False".to_string()
                }
            }
            ExprKind::NoneLit => "None".to_string(),
            ExprKind::Str(s) => string_literal(s),
            ExprKind::FString(parts) => {
                let mut s = String::from("f\"");
                for part in parts {
                    match part {
                        FStrPart::Lit(text) => s.push_str(&fstring_escape(text)),
                        FStrPart::Expr(e) => {
                            s.push('{');
                            s.push_str(&self.expr(e));
                            s.push('}');
                        }
                        FStrPart::Formatted {
                            expr: e,
                            conversion,
                            spec,
                            debug,
                        } => {
                            s.push('{');
                            s.push_str(&self.expr(e));
                            if debug.is_some() {
                                s.push('=');
                            }
                            if let Some(conv) = conversion {
                                s.push('!');
                                s.push(match conv {
                                    FStrConv::Repr => 'r',
                                    FStrConv::Str => 's',
                                    FStrConv::Ascii => 'a',
                                });
                            }
                            if let Some(sparts) = spec {
                                s.push(':');
                                for sp in sparts {
                                    match sp {
                                        FStrSpecPart::Lit(text) => s.push_str(text),
                                        FStrSpecPart::Expr(e) => {
                                            s.push('{');
                                            s.push_str(&self.expr(e));
                                            s.push('}');
                                        }
                                    }
                                }
                            }
                            s.push('}');
                        }
                    }
                }
                s.push('"');
                s
            }
            ExprKind::Var(name) => {
                if name == "__archx_user_main" {
                    "main".to_string()
                } else {
                    name.clone()
                }
            }
            ExprKind::ArrayLit(elems) => bracketed(
                "[",
                "]",
                &elems.iter().map(|e| self.expr(e)).collect::<Vec<_>>(),
            ),
            ExprKind::ArrayRepeat {
                value,
                count,
                python_repetition,
            } => {
                let value = self.expr(value);
                let count = self.expr(count);
                if *python_repetition {
                    format!("[{value}] * ({count})")
                } else {
                    format!("[{value}; {count}]")
                }
            }
            ExprKind::DictLit(pairs) => {
                let items = pairs
                    .iter()
                    .map(|(k, v)| format!("{}: {}", self.expr(k), self.expr(v)))
                    .collect::<Vec<_>>();
                bracketed("{", "}", &items)
            }
            ExprKind::SetLit(elems) => bracketed(
                "{",
                "}",
                &elems.iter().map(|e| self.expr(e)).collect::<Vec<_>>(),
            ),
            ExprKind::TupleLit(elems) => {
                let items = elems.iter().map(|e| self.expr(e)).collect::<Vec<_>>();
                if items.len() == 1 {
                    format!("({},)", items[0])
                } else {
                    bracketed("(", ")", &items)
                }
            }
            ExprKind::ListComp { elt, clauses } => {
                format!("[{} {}]", self.expr(elt), self.comp_clauses(clauses))
            }
            ExprKind::DictComp { key, val, clauses } => {
                format!(
                    "{{{}: {} {}}}",
                    self.expr(key),
                    self.expr(val),
                    self.comp_clauses(clauses)
                )
            }
            ExprKind::SetComp { elt, clauses } => {
                format!("{{{} {}}}", self.expr(elt), self.comp_clauses(clauses))
            }
            ExprKind::GenExpr { elt, clauses } => {
                format!("{} {}", self.expr(elt), self.comp_clauses(clauses))
            }
            ExprKind::Closure { .. } => {
                // Compiler-synthesized closure values never come from user source.
                "None".to_string()
            }
            ExprKind::Lambda { params, body } => {
                let names = params
                    .iter()
                    .map(|p| p.name.clone())
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("lambda {names}: {}", self.expr(body))
            }
            ExprKind::CompareChain(operands) => {
                let mut s = String::new();
                for (i, (operand, op)) in operands.iter().enumerate() {
                    if i > 0 {
                        s.push_str(&format!(" {} ", op.symbol()));
                    }
                    s.push_str(&self.expr_prec(operand, PREC_CMP));
                }
                s
            }
            ExprKind::PercentFormat { template, args } => {
                format!("{} % {}", string_literal(template), self.expr(args))
            }
            ExprKind::Index { target, index } => {
                self.note_string_units(target, index.span);
                format!("{}[{}]", self.expr_prec(target, PREC_ATOM), self.expr(index))
            }
            ExprKind::Slice {
                target,
                start,
                stop,
                step,
            } => {
                self.note_string_units(target, expr.span);
                format!(
                    "{}[{}]",
                    self.expr_prec(target, PREC_ATOM),
                    self.slice_tail(start, stop, step)
                )
            }
            ExprKind::Field { target, field } => {
                format!("{}.{}", self.expr_prec(target, PREC_ATOM), field)
            }
            ExprKind::MethodCall { target, method, args } => {
                format!(
                    "{}.{}({})",
                    self.expr_prec(target, PREC_ATOM),
                    method,
                    self.args(args)
                )
            }
            ExprKind::MethodCallKw {
                target,
                method,
                pos_args,
                kw_args,
            } => {
                format!(
                    "{}.{}({})",
                    self.expr_prec(target, PREC_ATOM),
                    method,
                    self.kw_args(pos_args, kw_args)
                )
            }
            ExprKind::Call { name, args } => self.call(name, args, expr.span),
            ExprKind::CallKw {
                name,
                pos_args,
                kw_args,
            } => {
                self.refuse_call(name, expr.span);
                format!("{}({})", name, self.kw_args(pos_args, kw_args))
            }
            ExprKind::CallGeneric {
                name,
                type_args,
                pos_args,
                kw_args,
            } => {
                self.refuse_call(name, expr.span);
                let tys = type_args
                    .iter()
                    .map(type_native)
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("{}[{tys}]({})", name, self.kw_args(pos_args, kw_args))
            }
            ExprKind::CallExpr { callee, args } => {
                format!("{}({})", self.expr_prec(callee, PREC_ATOM), self.args(args))
            }
            ExprKind::Try { expr: inner } => {
                format!("{}?", self.expr_prec(inner, PREC_ATOM))
            }
            ExprKind::Starred(inner) => format!("*{}", self.expr(inner)),
            ExprKind::IfExpr {
                then_expr,
                cond,
                else_expr,
            } => {
                format!(
                    "{} if {} else {}",
                    self.expr(then_expr),
                    self.expr(cond),
                    self.expr(else_expr)
                )
            }
            ExprKind::Binary { op, lhs, rhs } => {
                // The parser turned `x is None` / `x is not None` into `==`/`!=`; restore the
                // idiomatic spelling when the right side is None.
                if matches!(op, BinOp::Eq | BinOp::Ne) && matches!(rhs.kind, ExprKind::NoneLit) {
                    let word = if matches!(op, BinOp::Eq) { "is" } else { "is not" };
                    return format!("{} {word} None", self.expr_prec(lhs, PREC_CMP));
                }
                self.note_pow_overflow(op, lhs, rhs, expr.span);
                self.note_bool_operands(op, expr.span);
                let prec = binop_prec(*op);
                let l = self.expr_prec(lhs, prec);
                let r = self.expr_prec(rhs, prec + 1);
                let text = format!("{l} {} {r}", op.symbol());
                if prec < parent_prec {
                    format!("({text})")
                } else {
                    text
                }
            }
            ExprKind::Unary { op, expr: inner } => {
                let operand = self.expr_prec(inner, PREC_UNARY);
                match op {
                    UnOp::Neg => format!("-{operand}"),
                    UnOp::Not => format!("not {operand}"),
                    UnOp::BitNot => format!("~{operand}"),
                }
            }
        }
    }

    fn args(&mut self, args: &[Expr]) -> String {
        args.iter().map(|a| self.expr(a)).collect::<Vec<_>>().join(", ")
    }

    fn kw_args(&mut self, pos: &[Expr], kw: &[(String, Expr, crate::diag::Span)]) -> String {
        let mut parts = pos.iter().map(|a| self.expr(a)).collect::<Vec<_>>();
        for (name, value, _) in kw {
            if name == "**" {
                parts.push(format!("**{}", self.expr(value)));
            } else {
                parts.push(format!("{name}={}", self.expr(value)));
            }
        }
        parts.join(", ")
    }

    /// Function calls needing dialect-aware treatment: `range`/`enumerate`/`zip` in value
    /// position are compat-only (native E0801), and `print` of a bool literal changes repr.
    fn call(&mut self, name: &str, args: &[Expr], span: crate::diag::Span) -> String {
        if name == "__archx_user_main" {
            return format!("main({})", self.args(args));
        }
        self.refuse_call(name, span);
        // `list(range(...))` is the canonical compat materialization; emit the comprehension
        // directly instead of `list([i for i in range(...)])`.
        if name == "list" && args.len() == 1 {
            if let ExprKind::Call {
                name: inner,
                args: inner_args,
            } = &args[0].kind
            {
                if inner == "range" {
                    self.note(
                        span,
                        "`list(range(...))` is compat-only; native materializes with a comprehension",
                    );
                    return format!("[i for i in range({})]", self.args(inner_args));
                }
            }
        }
        if name == "range" {
            self.note(
                span,
                "`range(...)` in value position is compat-only; native materializes with a comprehension",
            );
            // `0..n` is not a valid *comprehension* iterator in native, but `range(...)` is —
            // so the rewrite keeps the builtin inside the comprehension brackets.
            let args_text = self.args(args);
            return format!("[i for i in range({args_text})]");
        }
        if matches!(name, "enumerate" | "zip") {
            // Value position only (loop headers are separate AST nodes and never reach `call`).
            // A zip/enumerate of plain variables can be materialized as a comprehension over the
            // index range; anything richer would double-evaluate the argument, so pass it through
            // with a note and let the native compiler's E0801 hint do the rest.
            let simple: Vec<&str> = args
                .iter()
                .filter_map(|a| match &a.kind {
                    ExprKind::Var(n) => Some(n.as_str()),
                    _ => None,
                })
                .collect();
            if simple.len() == args.len() && !args.is_empty() {
                if name == "enumerate" && args.len() <= 2 {
                    self.note(
                        span,
                        "`enumerate(...)` in value position is compat-only; native materializes with a comprehension",
                    );
                    let seq = simple[0];
                    return match args.len() {
                        1 => format!("[(i, {seq}[i]) for i in range(len({seq}))]"),
                        _ => {
                            let start = self.expr(&args[1]);
                            format!(
                                "[(i, {seq}[i - ({start})]) for i in range(({start}), ({start}) + len({seq}))]"
                            )
                        }
                    };
                }
                if name == "zip" {
                    self.note(
                        span,
                        "`zip(...)` in value position is compat-only; native materializes with a comprehension",
                    );
                    let idx = "i";
                    let tuple = simple
                        .iter()
                        .map(|n| format!("{n}[{idx}]"))
                        .collect::<Vec<_>>()
                        .join(", ");
                    let bound = simple
                        .iter()
                        .map(|n| format!("len({n})"))
                        .collect::<Vec<_>>()
                        .join(", ");
                    let bound = if args.len() == 1 {
                        bound
                    } else {
                        format!("min({bound})")
                    };
                    return format!("[({tuple}) for {idx} in range({bound})]");
                }
            }
            self.note(
                span,
                format!("`{name}(...)` in value position is compat-only in native; materialize it with a comprehension by hand"),
            );
        }
        if name == "print" {
            for arg in args {
                if matches!(arg.kind, ExprKind::Bool(_)) {
                    self.note(
                        arg.span,
                        "native prints `true`/`false`, not `True`/`False` — the output changes",
                    );
                }
            }
        }
        format!("{}({})", name, self.args(args))
    }

    fn comp_clauses(&mut self, clauses: &[CompClause]) -> String {
        let mut s = String::new();
        for clause in clauses {
            s.push_str(&format!(
                "for {} in {}",
                clause.vars.join(", "),
                self.expr(&clause.iter)
            ));
            for cond in &clause.conds {
                s.push_str(&format!(" if {}", self.expr(cond)));
            }
        }
        s
    }

    /// Indexing/slicing a non-ASCII string literal changes units under native (bytes, not code
    /// points). Anything richer than a literal is left for the programmer to review.
    fn note_string_units(&mut self, target: &Expr, span: crate::diag::Span) {
        if let ExprKind::Str(text) = &target.kind {
            if !text.is_ascii() {
                self.note(
                    span,
                    "native indexes and slices strings by byte, not code point — this non-ASCII string changes meaning",
                );
            }
        }
    }

    fn note_pow_overflow(&mut self, op: &BinOp, lhs: &Expr, rhs: &Expr, span: crate::diag::Span) {
        if !matches!(op, BinOp::Pow) {
            return;
        }
        if let (ExprKind::Int(base), ExprKind::Int(exp)) = (&lhs.kind, &rhs.kind) {
            if *exp >= 0 && (*base as i128).checked_pow(*exp as u32).is_none() {
                self.note(
                    span,
                    format!("`{base} ** {exp}` outgrows `i64`; native traps on big ints (compat widens)"),
                );
            }
        }
    }

    /// Comparisons and boolean operators produce a `bool`; if such an expression is printed the
    /// repr changes under native. We only flag the unambiguous literal shape.
    fn note_bool_operands(&mut self, _op: &BinOp, _span: crate::diag::Span) {}
}

// ----- free helpers ----------------------------------------------------------

const PREC_CMP: u8 = 4;
const PREC_UNARY: u8 = 12;
const PREC_ATOM: u8 = 16;

fn binop_prec(op: BinOp) -> u8 {
    match op {
        BinOp::Or => 1,
        BinOp::And => 2,
        BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Gt | BinOp::Le | BinOp::Ge | BinOp::In
        | BinOp::NotIn => PREC_CMP,
        BinOp::BitOr => 5,
        BinOp::BitXor => 6,
        BinOp::BitAnd => 7,
        BinOp::Shl | BinOp::Shr => 8,
        BinOp::Add | BinOp::Sub => 9,
        BinOp::Mul | BinOp::Div | BinOp::FloorDiv | BinOp::Mod => 10,
        BinOp::Pow => 13,
    }
}

/// Native type spelling: `list[T]` -> `[T]`, `tuple[A, B]` -> `(A, B)`; the rest are shared.
fn type_native(ty: &Type) -> String {
    match ty {
        Type::Array(elem) => format!("[{}]", type_native(elem)),
        Type::Tuple(elems) => format!(
            "({})",
            elems.iter().map(type_native).collect::<Vec<_>>().join(", ")
        ),
        Type::Dict(k, v) => format!("dict[{}, {}]", type_native(k), type_native(v)),
        Type::Set(elem) => format!("set[{}]", type_native(elem)),
        Type::Optional(inner) => format!("{} | None", type_native(inner)),
        Type::Result { ok, err } => {
            format!("Result[{}, {}]", type_native(ok), type_native(err))
        }
        Type::Int | Type::BigInt => "int".to_string(),
        Type::Float => "float".to_string(),
        Type::Bool => "bool".to_string(),
        Type::Str => "str".to_string(),
        Type::Ptr => "ptr".to_string(),
        Type::CStr => "cstr".to_string(),
        Type::Exception => "Exception".to_string(),
        Type::Void => "None".to_string(),
        Type::Any => "any".to_string(),
        Type::Struct(name) | Type::Enum(name) => name.clone(),
        Type::GenericInst { name, args } => format!(
            "{name}[{}]",
            args.iter().map(type_native).collect::<Vec<_>>().join(", ")
        ),
        Type::Fn { params, ret } => format!(
            "Fn[[{}], {}]",
            params.iter().map(type_native).collect::<Vec<_>>().join(", "),
            type_native(ret)
        ),
    }
}

/// `__init__` that only assigns parameters to same-named fields is construction boilerplate; the
/// native struct field list subsumes it.
fn init_is_boilerplate(m: &Func) -> bool {
    m.body.iter().all(|stmt| {
        matches!(
            &stmt.kind,
            StmtKind::Assign {
                target: AssignTarget::Field { target, field },
                op: None,
                value,
            } if matches!(&target.kind, ExprKind::Var(n) if n == "self")
                && matches!(&value.kind, ExprKind::Var(v) if v == field)
        )
    })
}

/// The parser folds `__name__` into the literal `"__main__"`, so the entry guard arrives as
/// `"__main__" == "__main__"` — a tautology we recognize to re-emit the idiom.
fn is_main_guard(cond: &Expr) -> bool {
    matches!(
        &cond.kind,
        ExprKind::Binary {
            op: BinOp::Eq,
            lhs,
            rhs,
        } if matches!(&lhs.kind, ExprKind::Str(s) if s == "__main__")
            && matches!(&rhs.kind, ExprKind::Str(s) if s == "__main__")
    )
}

fn pattern_text(pattern: &Pattern) -> String {
    match pattern {
        Pattern::Wildcard(_) => "_".to_string(),
        Pattern::Bind(name, _) => name.clone(),
        Pattern::Int(v, _) => v.to_string(),
        Pattern::Float(v, _) => float_text(*v),
        Pattern::Bool(v, _) => {
            if *v {
                "True".to_string()
            } else {
                "False".to_string()
            }
        }
        Pattern::Str(s, _) => string_literal(s),
        Pattern::NonePat(_) => "None".to_string(),
        Pattern::Tuple(pats, _) => format!(
            "({})",
            pats.iter().map(pattern_text).collect::<Vec<_>>().join(", ")
        ),
        Pattern::Or(pats, _) => pats
            .iter()
            .map(pattern_text)
            .collect::<Vec<_>>()
            .join(" | "),
        Pattern::EnumVariant {
            enum_name,
            variant,
            args,
            ..
        } => {
            if args.is_empty() {
                format!("{enum_name}.{variant}")
            } else {
                format!(
                    "{enum_name}.{variant}({})",
                    args.iter().map(pattern_text).collect::<Vec<_>>().join(", ")
                )
            }
        }
    }
}

fn collect_pattern_bindings<'a>(pattern: &'a Pattern, bind: &mut impl FnMut(&'a str)) {
    match pattern {
        Pattern::Bind(name, _) => bind(name),
        Pattern::Tuple(pats, _) | Pattern::Or(pats, _) => {
            for p in pats {
                collect_pattern_bindings(p, bind);
            }
        }
        Pattern::EnumVariant { args, .. } => {
            for p in args {
                collect_pattern_bindings(p, bind);
            }
        }
        _ => {}
    }
}

fn bracketed(open: &str, close: &str, items: &[String]) -> String {
    format!("{open}{}{close}", items.join(", "))
}

fn indent_block(text: &str, level: usize) -> String {
    format!("{}{text}", "    ".repeat(level))
}

/// Floats must keep a visible point (`1.0`, not `1`) so the emitted literal re-parses as `float`.
fn float_text(v: f64) -> String {
    let s = format!("{v}");
    if s.contains('.') || s.contains('e') || s.contains("inf") || s.contains("nan") {
        s
    } else {
        format!("{s}.0")
    }
}

fn string_literal(s: &str) -> String {
    let mut out = String::from("\"");
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            _ => out.push(ch),
        }
    }
    out.push('"');
    out
}

fn fstring_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}
