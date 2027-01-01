//! AST walkers used by the graft planner: dependency discovery, name rewriting, and
//! local-binding / layout utilities.
//!
//! Split out of `graft.rs` (AX-034) to keep each module under the size budget. These are the
//! mechanical traversals and pure AST queries the planner composes: the fused `walk_*`
//! rewriter/deps pass with namespace bookkeeping (`NsMode`, `ns_member_of`, ...), the
//! generic-instantiation scanner, `collect_locals*` binding discovery, and structural
//! type/layout comparison.

use std::collections::{BTreeMap, BTreeSet};

use crate::ast::{
    AssignTarget, CompClause, EnumDef, Expr, ExprKind, FStrPart, FStrSpecPart, Func, MatchCase,
    Param, Pattern, Stmt, StmtKind, StructDef, Type,
};
use crate::diag::Span;
use crate::resolve::ResolvedModule;

// ---------------------------------------------------------------------------
// The fused walker: rewrites aliased references in place and collects the
// top-level names a grafted body still depends on.
// ---------------------------------------------------------------------------

pub(super) type Alias = BTreeMap<String, String>;

/// How the walker treats a whole-module namespace name (`import util` binds `util`).
pub(super) enum NsMode<'m> {
    /// Grafting a body out of its defining module: a use of that module's own namespace is
    /// recorded in `blocked` (namespaces are not re-exported — the planner errors with E0511).
    Detect {
        bindings: &'m BTreeSet<String>,
        blocked: &'m mut BTreeSet<String>,
    },
    /// Rewriting the importer's own program: `util.answer(...)` becomes a call of the bound
    /// name `util__answer`, recorded in `members` so the planner can bind it.
    Rewrite {
        bindings: &'m BTreeMap<String, (usize, Span, Vec<String>)>,
        members: &'m mut BTreeMap<(String, String), Span>,
    },
}

/// `target` names a namespace member access base when it is a non-local name/path bound by a
/// whole-module import. Single-segment (`util`) and dotted chains (`pkg.util`) are both accepted;
/// the full dotted path is the binding key for unaliased dotted imports.
pub(super) fn ns_member_of(
    target: &Expr,
    locals: &BTreeSet<String>,
    bindings: &BTreeMap<String, (usize, Span, Vec<String>)>,
) -> Option<String> {
    fn path_of(expr: &Expr, locals: &BTreeSet<String>) -> Option<String> {
        match &expr.kind {
            ExprKind::Var(name) if !locals.contains(name.as_str()) => Some(name.clone()),
            ExprKind::Field { target, field } => {
                let base = path_of(target, locals)?;
                Some(format!("{base}.{field}"))
            }
            _ => None,
        }
    }
    let path = path_of(target, locals)?;
    bindings.contains_key(&path).then_some(path)
}

/// The synthetic local binding created for member `member` of namespace `ns`. Dots in a
/// dotted-module namespace become `__` so the result stays a valid identifier.
pub(super) fn ns_member_alias(ns: &str, member: &str) -> String {
    format!("{}__{member}", ns.replace('.', "__"))
}

/// The names a module binds as whole-module namespaces (for Detect mode while grafting).
pub(super) fn ns_binding_names(module: &ResolvedModule) -> BTreeSet<String> {
    module
        .program
        .imports
        .iter()
        .filter(|decl| decl.names.is_none())
        .map(|decl| match &decl.alias {
            Some(alias) => alias.clone(),
            None => decl.path.join("."),
        })
        .collect()
}

pub(super) fn walk_func(f: &mut Func, alias: &Alias, deps: &mut BTreeSet<String>, ns: &mut NsMode) {
    let locals = collect_locals(f);
    for param in &mut f.params {
        walk_type(&mut param.ty, alias, deps);
        if let Some(d) = &mut param.default {
            walk_expr(d, alias, deps, &locals, ns);
        }
    }
    if let Some(ret) = &mut f.ret {
        walk_type(ret, alias, deps);
    }
    for name in &mut f.globals {
        if let Some(new) = alias.get(name) {
            *name = new.clone();
        }
        deps.insert(name.clone());
    }
    walk_stmts(&mut f.body, alias, deps, &locals, ns);
}

pub(super) fn walk_stmts(
    stmts: &mut [Stmt],
    alias: &Alias,
    deps: &mut BTreeSet<String>,
    locals: &BTreeSet<String>,
    ns: &mut NsMode,
) {
    for stmt in stmts {
        walk_stmt(stmt, alias, deps, locals, ns);
    }
}

pub(super) fn walk_stmt(
    stmt: &mut Stmt,
    alias: &Alias,
    deps: &mut BTreeSet<String>,
    locals: &BTreeSet<String>,
    ns: &mut NsMode,
) {
    match &mut stmt.kind {
        StmtKind::Let { ty, value, .. } => {
            if let Some(ty) = ty {
                walk_type(ty, alias, deps);
            }
            walk_expr(value, alias, deps, locals, ns);
        }
        StmtKind::LocalFunc(f) => {
            let mut inner_locals = collect_locals(f);
            inner_locals.extend(locals.iter().cloned());
            for param in &mut f.params {
                walk_type(&mut param.ty, alias, deps);
                if let Some(d) = &mut param.default {
                    walk_expr(d, alias, deps, locals, ns);
                }
            }
            if let Some(ret) = &mut f.ret {
                walk_type(ret, alias, deps);
            }
            for name in &mut f.globals {
                if let Some(new) = alias.get(name) {
                    *name = new.clone();
                }
                deps.insert(name.clone());
            }
            walk_stmts(&mut f.body, alias, deps, &inner_locals, ns);
        }
        StmtKind::Assign { target, value, .. } => {
            walk_target(target, alias, deps, locals, ns);
            walk_expr(value, alias, deps, locals, ns);
        }
        StmtKind::Return(value) => {
            if let Some(value) = value {
                walk_expr(value, alias, deps, locals, ns);
            }
        }
        StmtKind::Expr(e) => walk_expr(e, alias, deps, locals, ns),
        StmtKind::If {
            cond,
            then_body,
            else_body,
        } => {
            walk_expr(cond, alias, deps, locals, ns);
            walk_stmts(then_body, alias, deps, locals, ns);
            if let Some(body) = else_body {
                walk_stmts(body, alias, deps, locals, ns);
            }
        }
        StmtKind::While {
            cond,
            body,
            else_body,
        } => {
            walk_expr(cond, alias, deps, locals, ns);
            walk_stmts(body, alias, deps, locals, ns);
            if let Some(body) = else_body {
                walk_stmts(body, alias, deps, locals, ns);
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
            walk_expr(start, alias, deps, locals, ns);
            walk_expr(end, alias, deps, locals, ns);
            if let Some(step) = step {
                walk_expr(step, alias, deps, locals, ns);
            }
            walk_stmts(body, alias, deps, locals, ns);
            if let Some(body) = else_body {
                walk_stmts(body, alias, deps, locals, ns);
            }
        }
        StmtKind::ForEach {
            iter,
            body,
            else_body,
            ..
        } => {
            walk_expr(iter, alias, deps, locals, ns);
            walk_stmts(body, alias, deps, locals, ns);
            if let Some(body) = else_body {
                walk_stmts(body, alias, deps, locals, ns);
            }
        }
        StmtKind::ForEnumerate {
            iter, start, body, ..
        } => {
            walk_expr(iter, alias, deps, locals, ns);
            if let Some(start) = start {
                walk_expr(start, alias, deps, locals, ns);
            }
            walk_stmts(body, alias, deps, locals, ns);
        }
        StmtKind::ForDictItems { dict, body, .. } => {
            walk_expr(dict, alias, deps, locals, ns);
            walk_stmts(body, alias, deps, locals, ns);
        }
        StmtKind::ForZip { iters, body, .. } => {
            for iter in iters {
                walk_expr(iter, alias, deps, locals, ns);
            }
            walk_stmts(body, alias, deps, locals, ns);
        }
        StmtKind::ForTupleUnpack { iter, body, .. } => {
            walk_expr(iter, alias, deps, locals, ns);
            walk_stmts(body, alias, deps, locals, ns);
        }
        StmtKind::TupleAssign { value, .. } => walk_expr(value, alias, deps, locals, ns),
        StmtKind::Match { subject, cases } => {
            walk_expr(subject, alias, deps, locals, ns);
            for MatchCase {
                pattern,
                guard,
                body,
                ..
            } in cases
            {
                walk_pattern(pattern, alias, deps);
                if let Some(guard) = guard {
                    walk_expr(guard, alias, deps, locals, ns);
                }
                walk_stmts(body, alias, deps, locals, ns);
            }
        }
        StmtKind::Region { body } => walk_stmts(body, alias, deps, locals, ns),
        StmtKind::Try {
            body,
            handlers,
            else_body,
            finally_body,
        } => {
            walk_stmts(body, alias, deps, locals, ns);
            for h in handlers {
                walk_stmts(&mut h.body, alias, deps, locals, ns);
            }
            if let Some(body) = else_body {
                walk_stmts(body, alias, deps, locals, ns);
            }
            if let Some(body) = finally_body {
                walk_stmts(body, alias, deps, locals, ns);
            }
        }
        StmtKind::Raise { exc } => {
            if let Some(exc) = exc {
                walk_expr(exc, alias, deps, locals, ns);
            }
        }
        StmtKind::Assert { cond, msg } => {
            walk_expr(cond, alias, deps, locals, ns);
            if let Some(msg) = msg {
                walk_expr(msg, alias, deps, locals, ns);
            }
        }
        StmtKind::Del { .. } => {}
        StmtKind::DelIndex { target, index } => {
            walk_expr(target, alias, deps, locals, ns);
            walk_expr(index, alias, deps, locals, ns);
        }
        // `global NAME` is exactly a module-constant reference: rewrite and record it.
        StmtKind::Global { names } => {
            for name in names {
                if let Some(new) = alias.get(name) {
                    *name = new.clone();
                }
                deps.insert(name.clone());
            }
        }
        StmtKind::Pass | StmtKind::Break | StmtKind::Continue => {}
    }
}

pub(super) fn walk_target(
    target: &mut AssignTarget,
    alias: &Alias,
    deps: &mut BTreeSet<String>,
    locals: &BTreeSet<String>,
    ns: &mut NsMode,
) {
    match target {
        AssignTarget::Var(_) => {}
        AssignTarget::Index { target, index } => {
            walk_expr(target, alias, deps, locals, ns);
            walk_expr(index, alias, deps, locals, ns);
        }
        AssignTarget::Field { target, .. } => walk_expr(target, alias, deps, locals, ns),
        AssignTarget::Slice {
            target,
            start,
            stop,
            step,
        } => {
            walk_expr(target, alias, deps, locals, ns);
            for part in [start, stop, step].into_iter().flatten() {
                walk_expr(part, alias, deps, locals, ns);
            }
        }
    }
}

pub(super) fn walk_pattern(pattern: &mut Pattern, alias: &Alias, deps: &mut BTreeSet<String>) {
    match pattern {
        Pattern::EnumVariant {
            enum_name, args, ..
        } => {
            if let Some(new) = alias.get(enum_name) {
                *enum_name = new.clone();
            }
            deps.insert(enum_name.clone());
            for arg in args {
                walk_pattern(arg, alias, deps);
            }
        }
        Pattern::Tuple(parts, _) | Pattern::Or(parts, _) => {
            for part in parts {
                walk_pattern(part, alias, deps);
            }
        }
        _ => {}
    }
}

/// A `Target.Something` access may name an enum type (construction/match), not a value: when
/// the target is a bare non-local name, rewrite it through the alias map and record it.
pub(super) fn walk_access_target(
    target: &mut Expr,
    alias: &Alias,
    deps: &mut BTreeSet<String>,
    locals: &BTreeSet<String>,
    ns: &mut NsMode,
) {
    if let ExprKind::Var(name) = &mut target.kind {
        if !locals.contains(name.as_str()) {
            if let Some(new) = alias.get(name) {
                *name = new.clone();
            }
            deps.insert(name.clone());
        }
    }
    walk_expr(target, alias, deps, locals, ns);
}

pub(super) fn walk_expr(
    expr: &mut Expr,
    alias: &Alias,
    deps: &mut BTreeSet<String>,
    locals: &BTreeSet<String>,
    ns: &mut NsMode,
) {
    // Whole-module namespace handling, before the structural walk: in Rewrite mode a member
    // access becomes the bound `ns__member` name; in Detect mode any use of the defining
    // module's own namespace is recorded so the planner can reject it precisely (E0511).
    match ns {
        NsMode::Rewrite { bindings, members } => {
            let call_swap = match &expr.kind {
                ExprKind::MethodCall { target, method, .. }
                | ExprKind::MethodCallKw { target, method, .. } => ns_member_of(target, locals, bindings)
                    .map(|ns_name| (ns_name, method.clone(), expr.span)),
                _ => None,
            };
            if let Some((ns_name, member, span)) = call_swap {
                members.insert((ns_name.clone(), member.clone()), span);
                let new_name = ns_member_alias(&ns_name, &member);
                let old = std::mem::replace(&mut expr.kind, ExprKind::NoneLit);
                expr.kind = match old {
                    ExprKind::MethodCall { args, .. } => ExprKind::Call {
                        name: new_name,
                        args,
                    },
                    ExprKind::MethodCallKw {
                        pos_args, kw_args, ..
                    } => ExprKind::CallKw {
                        name: new_name,
                        pos_args,
                        kw_args,
                    },
                    _ => ExprKind::NoneLit, // unreachable: the match above just saw these kinds
                };
            } else if let ExprKind::Field { target, field } = &expr.kind {
                if let Some(ns_name) = ns_member_of(target, locals, bindings) {
                    members.insert((ns_name.clone(), field.clone()), expr.span);
                    expr.kind = ExprKind::Var(ns_member_alias(&ns_name, field));
                }
            }
        }
        NsMode::Detect { bindings, blocked } => {
            let hit = match &expr.kind {
                ExprKind::Var(name) => Some(name.clone()),
                ExprKind::Field { target, .. }
                | ExprKind::MethodCall { target, .. }
                | ExprKind::MethodCallKw { target, .. } => match &target.kind {
                    ExprKind::Var(name) => Some(name.clone()),
                    _ => None,
                },
                _ => None,
            };
            if let Some(name) = hit {
                if !locals.contains(name.as_str()) && bindings.contains(&name) {
                    blocked.insert(name);
                }
            }
        }
    }
    match &mut expr.kind {
        ExprKind::Int(_)
        | ExprKind::BigInt(_)
        | ExprKind::Float(_)
        | ExprKind::Bool(_)
        | ExprKind::NoneLit
        | ExprKind::Str(_) => {}
        ExprKind::FString(parts) => {
            for part in parts {
                match part {
                    FStrPart::Lit(_) => {}
                    FStrPart::Expr(e) => walk_expr(e, alias, deps, locals, ns),
                    FStrPart::Formatted { expr: e, spec, .. } => {
                        walk_expr(e, alias, deps, locals, ns);
                        if let Some(sparts) = spec {
                            for sp in sparts {
                                if let FStrSpecPart::Expr(se) = sp {
                                    walk_expr(se, alias, deps, locals, ns);
                                }
                            }
                        }
                    }
                }
            }
        }
        ExprKind::Var(name) => {
            // A local is none of the definer's business; anything else may be a module constant
            // (or, in a value position, a function reference).
            if !locals.contains(name.as_str()) {
                if let Some(new) = alias.get(name) {
                    *name = new.clone();
                }
                deps.insert(name.clone());
            }
        }
        ExprKind::ArrayLit(items) | ExprKind::SetLit(items) | ExprKind::TupleLit(items) => {
            for item in items {
                walk_expr(item, alias, deps, locals, ns);
            }
        }
        ExprKind::ArrayRepeat { value, count, .. } => {
            walk_expr(value, alias, deps, locals, ns);
            walk_expr(count, alias, deps, locals, ns);
        }
        ExprKind::DictLit(pairs) => {
            for (k, v) in pairs {
                walk_expr(k, alias, deps, locals, ns);
                walk_expr(v, alias, deps, locals, ns);
            }
        }
        ExprKind::ListComp { elt, clauses }
        | ExprKind::SetComp { elt, clauses }
        | ExprKind::GenExpr { elt, clauses } => {
            walk_expr(elt, alias, deps, locals, ns);
            walk_clauses(clauses, alias, deps, locals, ns);
        }
        ExprKind::DictComp { key, val, clauses } => {
            walk_expr(key, alias, deps, locals, ns);
            walk_expr(val, alias, deps, locals, ns);
            walk_clauses(clauses, alias, deps, locals, ns);
        }
        ExprKind::Lambda { params, body } => {
            for param in params {
                walk_type(&mut param.ty, alias, deps);
                if let Some(d) = &mut param.default {
                    walk_expr(d, alias, deps, locals, ns);
                }
            }
            walk_expr(body, alias, deps, locals, ns);
        }
        ExprKind::Closure {
            captures,
            capture_types,
            params,
            ret: closure_ret,
            ..
        } => {
            for c in captures {
                walk_expr(c, alias, deps, locals, ns);
            }
            for t in capture_types.iter_mut().chain(params.iter_mut()) {
                walk_type(t, alias, deps);
            }
            walk_type(closure_ret, alias, deps);
        }
        ExprKind::CompareChain(parts) => {
            for (operand, _) in parts {
                walk_expr(operand, alias, deps, locals, ns);
            }
        }
        ExprKind::PercentFormat { args, .. } => walk_expr(args, alias, deps, locals, ns),
        ExprKind::Try { expr } => walk_expr(expr, alias, deps, locals, ns),
        ExprKind::Index { target, index } => {
            walk_expr(target, alias, deps, locals, ns);
            walk_expr(index, alias, deps, locals, ns);
        }
        ExprKind::Slice {
            target,
            start,
            stop,
            step,
        } => {
            walk_expr(target, alias, deps, locals, ns);
            for part in [start, stop, step].into_iter().flatten() {
                walk_expr(part, alias, deps, locals, ns);
            }
        }
        ExprKind::Field { target, .. } => {
            walk_access_target(target, alias, deps, locals, ns);
        }
        ExprKind::MethodCall { target, args, .. } => {
            walk_access_target(target, alias, deps, locals, ns);
            for arg in args {
                walk_expr(arg, alias, deps, locals, ns);
            }
        }
        ExprKind::MethodCallKw {
            target,
            pos_args,
            kw_args,
            ..
        } => {
            walk_access_target(target, alias, deps, locals, ns);
            for arg in pos_args {
                walk_expr(arg, alias, deps, locals, ns);
            }
            for (_, arg, _) in kw_args {
                walk_expr(arg, alias, deps, locals, ns);
            }
        }
        ExprKind::Call { name, args } => {
            if let Some(new) = alias.get(name) {
                *name = new.clone();
            }
            deps.insert(name.clone());
            for arg in args {
                walk_expr(arg, alias, deps, locals, ns);
            }
        }
        ExprKind::CallKw {
            name,
            pos_args,
            kw_args,
        } => {
            if let Some(new) = alias.get(name) {
                *name = new.clone();
            }
            deps.insert(name.clone());
            for arg in pos_args {
                walk_expr(arg, alias, deps, locals, ns);
            }
            for (_, arg, _) in kw_args {
                walk_expr(arg, alias, deps, locals, ns);
            }
        }
        ExprKind::CallGeneric {
            name,
            type_args,
            pos_args,
            kw_args,
        } => {
            if let Some(new) = alias.get(name) {
                *name = new.clone();
            }
            deps.insert(name.clone());
            for ty in type_args {
                walk_type(ty, alias, deps);
            }
            for arg in pos_args {
                walk_expr(arg, alias, deps, locals, ns);
            }
            for (_, arg, _) in kw_args {
                walk_expr(arg, alias, deps, locals, ns);
            }
        }
        ExprKind::CallExpr { callee, args } => {
            walk_expr(callee, alias, deps, locals, ns);
            for arg in args {
                walk_expr(arg, alias, deps, locals, ns);
            }
        }
        ExprKind::IfExpr {
            then_expr,
            cond,
            else_expr,
        } => {
            walk_expr(then_expr, alias, deps, locals, ns);
            walk_expr(cond, alias, deps, locals, ns);
            walk_expr(else_expr, alias, deps, locals, ns);
        }
        ExprKind::Binary { lhs, rhs, .. } => {
            walk_expr(lhs, alias, deps, locals, ns);
            walk_expr(rhs, alias, deps, locals, ns);
        }
        ExprKind::Unary { expr, .. } => walk_expr(expr, alias, deps, locals, ns),
        ExprKind::Starred(inner) => walk_expr(inner, alias, deps, locals, ns),
    }
}

pub(super) fn walk_clauses(
    clauses: &mut [CompClause],
    alias: &Alias,
    deps: &mut BTreeSet<String>,
    locals: &BTreeSet<String>,
    ns: &mut NsMode,
) {
    for clause in clauses {
        walk_expr(&mut clause.iter, alias, deps, locals, ns);
        for cond in &mut clause.conds {
            walk_expr(cond, alias, deps, locals, ns);
        }
    }
}

/// Rewrites aliased type references and records every named type a grafted definition uses, so
/// the layouts of field/parameter/return types are grafted along.
pub(super) fn walk_type(ty: &mut Type, alias: &Alias, deps: &mut BTreeSet<String>) {
    match ty {
        Type::Struct(name) | Type::Enum(name) => {
            if let Some(new) = alias.get(name) {
                *name = new.clone();
            }
            deps.insert(name.clone());
        }
        Type::GenericInst { name, args } => {
            if let Some(new) = alias.get(name) {
                *name = new.clone();
            }
            deps.insert(name.clone());
            for arg in args {
                walk_type(arg, alias, deps);
            }
        }
        Type::Array(inner) | Type::Set(inner) | Type::Optional(inner) => {
            walk_type(inner, alias, deps)
        }
        Type::Dict(k, v) => {
            walk_type(k, alias, deps);
            walk_type(v, alias, deps);
        }
        Type::Tuple(parts) => {
            for part in parts {
                walk_type(part, alias, deps);
            }
        }
        _ => {}
    }
}

/// Every named type inside `ty` — the layout dependencies of an imported function's signature.
pub(super) fn collect_type_names(ty: &Type, out: &mut BTreeSet<String>) {
    match ty {
        Type::Struct(name) | Type::Enum(name) => {
            out.insert(name.clone());
        }
        Type::GenericInst { name, args } => {
            out.insert(name.clone());
            for arg in args {
                collect_type_names(arg, out);
            }
        }
        Type::Array(inner) | Type::Set(inner) | Type::Optional(inner) => {
            collect_type_names(inner, out)
        }
        Type::Dict(k, v) => {
            collect_type_names(k, out);
            collect_type_names(v, out);
        }
        Type::Tuple(parts) => {
            for part in parts {
                collect_type_names(part, out);
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// Locals: the names a function body binds, so `Var` references can be told
// apart from module-constant references.
// ---------------------------------------------------------------------------

pub(super) fn collect_locals(f: &Func) -> BTreeSet<String> {
    let mut locals: BTreeSet<String> = f.params.iter().map(|p| p.name.clone()).collect();
    collect_locals_stmts(&f.body, &mut locals);
    // `global NAME` reverses the binding: the name denotes the module constant again.
    for name in &f.globals {
        locals.remove(name);
    }
    locals
}

pub(super) fn collect_locals_stmts(stmts: &[Stmt], locals: &mut BTreeSet<String>) {
    for stmt in stmts {
        match &stmt.kind {
            StmtKind::LocalFunc(f) => {
                locals.insert(f.name.clone());
            }
            StmtKind::Let { name, .. } => {
                locals.insert(name.clone());
            }
            StmtKind::Assign {
                target: AssignTarget::Var(name),
                ..
            } => {
                locals.insert(name.clone());
            }
            StmtKind::Assign { .. } => {}
            StmtKind::If {
                then_body,
                else_body,
                ..
            } => {
                collect_locals_stmts(then_body, locals);
                if let Some(body) = else_body {
                    collect_locals_stmts(body, locals);
                }
            }
            StmtKind::While {
                body, else_body, ..
            } => {
                collect_locals_stmts(body, locals);
                if let Some(body) = else_body {
                    collect_locals_stmts(body, locals);
                }
            }
            StmtKind::For {
                var,
                body,
                else_body,
                ..
            } => {
                locals.insert(var.clone());
                collect_locals_stmts(body, locals);
                if let Some(body) = else_body {
                    collect_locals_stmts(body, locals);
                }
            }
            StmtKind::ForEach {
                var,
                body,
                else_body,
                ..
            } => {
                locals.insert(var.clone());
                collect_locals_stmts(body, locals);
                if let Some(body) = else_body {
                    collect_locals_stmts(body, locals);
                }
            }
            StmtKind::ForEnumerate {
                idx_var,
                elem_var,
                body,
                ..
            } => {
                locals.insert(idx_var.clone());
                locals.insert(elem_var.clone());
                collect_locals_stmts(body, locals);
            }
            StmtKind::ForDictItems {
                key_var,
                val_var,
                body,
                ..
            } => {
                locals.insert(key_var.clone());
                locals.insert(val_var.clone());
                collect_locals_stmts(body, locals);
            }
            StmtKind::ForZip { vars, body, .. } | StmtKind::ForTupleUnpack { vars, body, .. } => {
                for var in vars {
                    locals.insert(var.clone());
                }
                collect_locals_stmts(body, locals);
            }
            StmtKind::TupleAssign { targets, .. } => {
                for target in targets {
                    locals.insert(target.clone());
                }
            }
            StmtKind::Match { cases, .. } => {
                for case in cases {
                    collect_pattern_binds(&case.pattern, locals);
                    collect_locals_stmts(&case.body, locals);
                }
            }
            StmtKind::Region { body } => collect_locals_stmts(body, locals),
            StmtKind::Try {
                body,
                handlers,
                else_body,
                finally_body,
            } => {
                collect_locals_stmts(body, locals);
                for h in handlers {
                    if let Some(name) = &h.name {
                        locals.insert(name.clone());
                    }
                    collect_locals_stmts(&h.body, locals);
                }
                if let Some(eb) = else_body {
                    collect_locals_stmts(eb, locals);
                }
                if let Some(fb) = finally_body {
                    collect_locals_stmts(fb, locals);
                }
            }
            _ => {}
        }
        for expr in stmt_exprs(stmt) {
            collect_locals_expr(expr, locals);
        }
    }
}

/// Comprehension variables and lambda parameters also bind; they live inside expressions.
pub(super) fn collect_locals_expr(expr: &Expr, locals: &mut BTreeSet<String>) {
    match &expr.kind {
        ExprKind::Lambda { params, body } => {
            for param in params {
                locals.insert(param.name.clone());
            }
            collect_locals_expr(body, locals);
        }
        ExprKind::ListComp { clauses, .. }
        | ExprKind::SetComp { clauses, .. }
        | ExprKind::GenExpr { clauses, .. }
        | ExprKind::DictComp { clauses, .. } => {
            for clause in clauses {
                for var in &clause.vars {
                    locals.insert(var.clone());
                }
            }
        }
        _ => {}
    }
    for child in child_exprs(expr) {
        collect_locals_expr(child, locals);
    }
}

/// The direct child expressions of `expr`, for the locals walk (the fused dependency walk does
/// its own precise recursion; this only needs to find binding forms).
pub(super) fn child_exprs(expr: &Expr) -> Vec<&Expr> {
    match &expr.kind {
        ExprKind::FString(parts) => {
            let mut out: Vec<&Expr> = Vec::new();
            for p in parts {
                match p {
                    FStrPart::Lit(_) => {}
                    FStrPart::Expr(e) => out.push(e),
                    FStrPart::Formatted { expr, spec, .. } => {
                        out.push(expr);
                        if let Some(sparts) = spec {
                            for sp in sparts {
                                if let FStrSpecPart::Expr(se) = sp {
                                    out.push(se);
                                }
                            }
                        }
                    }
                }
            }
            out
        }
        ExprKind::ArrayLit(items) | ExprKind::SetLit(items) | ExprKind::TupleLit(items) => {
            items.iter().collect()
        }
        ExprKind::ArrayRepeat { value, count, .. } => vec![value, count],
        ExprKind::DictLit(pairs) => pairs.iter().flat_map(|(k, v)| [k, v]).collect(),
        ExprKind::ListComp { elt, clauses }
        | ExprKind::SetComp { elt, clauses }
        | ExprKind::GenExpr { elt, clauses } => {
            let mut out = vec![&**elt];
            for c in clauses {
                out.push(&c.iter);
                out.extend(c.conds.iter());
            }
            out
        }
        ExprKind::DictComp { key, val, clauses } => {
            let mut out = vec![&**key, &**val];
            for c in clauses {
                out.push(&c.iter);
                out.extend(c.conds.iter());
            }
            out
        }
        ExprKind::Lambda { body, .. } => vec![body],
        ExprKind::Closure { captures, .. } => captures.iter().collect(),
        ExprKind::CompareChain(parts) => parts.iter().map(|(e, _)| &**e).collect(),
        ExprKind::PercentFormat { args, .. } => vec![args],
        ExprKind::Index { target, index } => vec![target, index],
        ExprKind::Slice {
            target,
            start,
            stop,
            step,
        } => {
            let mut out = vec![&**target];
            for part in [start, stop, step].into_iter().flatten() {
                out.push(&**part);
            }
            out
        }
        ExprKind::Field { target, .. } => vec![target],
        ExprKind::MethodCall { target, args, .. } => {
            let mut out = vec![&**target];
            out.extend(args.iter());
            out
        }
        ExprKind::MethodCallKw {
            target,
            pos_args,
            kw_args,
            ..
        } => {
            let mut out = vec![&**target];
            out.extend(pos_args.iter());
            out.extend(kw_args.iter().map(|(_, e, _)| e));
            out
        }
        ExprKind::Call { args, .. } => args.iter().collect(),
        ExprKind::CallKw {
            pos_args, kw_args, ..
        } => {
            let mut out: Vec<&Expr> = pos_args.iter().collect();
            out.extend(kw_args.iter().map(|(_, e, _)| e));
            out
        }
        ExprKind::CallGeneric {
            pos_args, kw_args, ..
        } => {
            let mut out: Vec<&Expr> = pos_args.iter().collect();
            out.extend(kw_args.iter().map(|(_, e, _)| e));
            out
        }
        ExprKind::CallExpr { callee, args } => {
            let mut out = vec![&**callee];
            out.extend(args.iter());
            out
        }
        ExprKind::IfExpr {
            then_expr,
            cond,
            else_expr,
        } => vec![then_expr, cond, else_expr],
        ExprKind::Binary { lhs, rhs, .. } => vec![lhs, rhs],
        ExprKind::Unary { expr, .. } => vec![expr],
        _ => Vec::new(),
    }
}

pub(super) fn stmt_exprs(stmt: &Stmt) -> Vec<&Expr> {
    match &stmt.kind {
        StmtKind::Let { value, .. } => vec![value],
        StmtKind::LocalFunc(f) => f
            .params
            .iter()
            .filter_map(|p| p.default.as_ref())
            .collect(),
        StmtKind::Assign { target, value, .. } => {
            let mut out = vec![value];
            match target {
                AssignTarget::Index { target, index } => {
                    out.push(target);
                    out.push(index);
                }
                AssignTarget::Field { target, .. } => out.push(target),
                AssignTarget::Slice {
                    target,
                    start,
                    stop,
                    step,
                } => {
                    out.push(target);
                    for part in [start, stop, step].into_iter().flatten() {
                        out.push(&**part);
                    }
                }
                AssignTarget::Var(_) => {}
            }
            out
        }
        StmtKind::Return(value) => value.iter().collect(),
        StmtKind::Expr(e) => vec![e],
        StmtKind::If {
            cond,
            then_body,
            else_body,
        } => {
            let mut out = vec![cond];
            for s in then_body.iter().chain(else_body.iter().flatten()) {
                out.extend(stmt_exprs(s));
            }
            out
        }
        StmtKind::While {
            cond,
            body,
            else_body,
        } => {
            let mut out = vec![cond];
            for s in body.iter().chain(else_body.iter().flatten()) {
                out.extend(stmt_exprs(s));
            }
            out
        }
        StmtKind::For {
            start,
            end,
            step,
            body,
            else_body,
            ..
        } => {
            let mut out = vec![start, end];
            if let Some(step) = step {
                out.push(step);
            }
            for s in body.iter().chain(else_body.iter().flatten()) {
                out.extend(stmt_exprs(s));
            }
            out
        }
        StmtKind::ForEach {
            iter,
            body,
            else_body,
            ..
        } => {
            let mut out = vec![iter];
            for s in body.iter().chain(else_body.iter().flatten()) {
                out.extend(stmt_exprs(s));
            }
            out
        }
        StmtKind::ForEnumerate {
            iter, start, body, ..
        } => {
            let mut out = vec![iter];
            if let Some(start) = start {
                out.push(start);
            }
            for s in body {
                out.extend(stmt_exprs(s));
            }
            out
        }
        StmtKind::ForDictItems { dict, body, .. } => {
            let mut out = vec![dict];
            for s in body {
                out.extend(stmt_exprs(s));
            }
            out
        }
        StmtKind::ForZip { iters, body, .. } => {
            let mut out: Vec<&Expr> = iters.iter().collect();
            for s in body {
                out.extend(stmt_exprs(s));
            }
            out
        }
        StmtKind::ForTupleUnpack { iter, body, .. } => {
            let mut out = vec![iter];
            for s in body {
                out.extend(stmt_exprs(s));
            }
            out
        }
        StmtKind::TupleAssign { value, .. } => vec![value],
        StmtKind::Match { subject, cases } => {
            let mut out = vec![subject];
            for case in cases {
                if let Some(guard) = &case.guard {
                    out.push(guard);
                }
                for s in &case.body {
                    out.extend(stmt_exprs(s));
                }
            }
            out
        }
        StmtKind::Region { body } => body.iter().flat_map(stmt_exprs).collect(),
        StmtKind::Try {
            body,
            handlers,
            else_body,
            finally_body,
        } => {
            let mut out: Vec<&Expr> = Vec::new();
            for s in body {
                out.extend(stmt_exprs(s));
            }
            for h in handlers {
                for s in &h.body {
                    out.extend(stmt_exprs(s));
                }
            }
            for s in else_body.iter().flatten().chain(finally_body.iter().flatten()) {
                out.extend(stmt_exprs(s));
            }
            out
        }
        StmtKind::Raise { exc } => exc.iter().collect(),
        StmtKind::Assert { cond, msg } => {
            let mut out = vec![cond];
            out.extend(msg.iter());
            out
        }
        StmtKind::DelIndex { target, index } => vec![target, index],
        _ => Vec::new(),
    }
}

pub(super) fn collect_pattern_binds(pattern: &Pattern, locals: &mut BTreeSet<String>) {
    match pattern {
        Pattern::Bind(name, _) => {
            locals.insert(name.clone());
        }
        Pattern::Tuple(parts, _) | Pattern::Or(parts, _) => {
            for part in parts {
                collect_pattern_binds(part, locals);
            }
        }
        Pattern::EnumVariant { args, .. } => {
            for arg in args {
                collect_pattern_binds(arg, locals);
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// Layout equality for the signature-type conflict check. `Type` carries no
// `PartialEq` (float-typed AST siblings make derive awkward), so compare the
// Debug spellings — they are total and deterministic.
// ---------------------------------------------------------------------------

pub(super) fn type_eq(a: &Type, b: &Type) -> bool {
    format!("{a:?}") == format!("{b:?}")
}

pub(super) fn params_layout_eq(a: &[Param], b: &[Param]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b.iter())
            .all(|(x, y)| x.name == y.name && type_eq(&x.ty, &y.ty))
}

/// Same fields in the same order with the same types: the same `%ArchxStruct_*` layout.
pub(super) fn struct_layout_eq(a: &StructDef, b: &StructDef) -> bool {
    a.type_params == b.type_params
        && a.bases == b.bases
        && a.is_class == b.is_class
        && params_layout_eq(&a.fields, &b.fields)
}

pub(super) fn enum_layout_eq(a: &EnumDef, b: &EnumDef) -> bool {
    a.variants.len() == b.variants.len()
        && a.variants
            .iter()
            .zip(b.variants.iter())
            .all(|(x, y)| {
                x.name == y.name
                    && x.fields.len() == y.fields.len()
                    && x.fields.iter().zip(y.fields.iter()).all(|(t, u)| type_eq(t, u))
            })
}
