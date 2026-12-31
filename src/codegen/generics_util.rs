//! Pure helpers for the monomorphizer: type substitution, free-variable analysis, and
//! closure-parameter inference. The `Monomorphizer` pass itself lives in `generics.rs`.
use std::collections::{HashMap, HashSet};

use crate::ast::*;

pub(super) fn restore_env(env: &mut HashMap<String, Type>, name: &str, prev: Option<Type>) {
    match prev {
        Some(t) => {
            env.insert(name.to_string(), t);
        }
        None => {
            env.remove(name);
        }
    }
}

/// Clones a `Func`, applying `subst` to its signature and renaming it.
pub(super) fn subst_func(f: &Func, new_name: &str, subst: &HashMap<String, Type>) -> Func {
    Func {
        name: new_name.to_string(),
        type_params: Vec::new(),
        params: f
            .params
            .iter()
            .map(|p| Param {
                name: p.name.clone(),
                ty: subst_ty(&p.ty, subst),
                default: None,
                kind: p.kind,
            })
            .collect(),
        ret: f.ret.as_ref().map(|t| subst_ty(t, subst)),
        body: f.body.clone(),
        globals: f.globals.clone(),
        abi: f.abi,
        is_pub: f.is_pub,
        is_script_main: f.is_script_main,
        safety: f.safety.clone(),
        span: f.span,
    }
}

/// Deep type substitution for PEP 695 type parameters.
pub(super) fn subst_ty(ty: &Type, subst: &HashMap<String, Type>) -> Type {
    match ty {
        // A bare identifier naming a type parameter parses as `Struct`, so both cases are
        // substituted here.
        Type::Struct(name) => match subst.get(name) {
            Some(t) => t.clone(),
            None => ty.clone(),
        },
        Type::Array(inner) => Type::Array(Box::new(subst_ty(inner, subst))),
        Type::Optional(inner) => Type::Optional(Box::new(subst_ty(inner, subst))),
        Type::Result { ok, err } => Type::Result {
            ok: Box::new(subst_ty(ok, subst)),
            err: Box::new(subst_ty(err, subst)),
        },
        Type::Tuple(items) => Type::Tuple(items.iter().map(|t| subst_ty(t, subst)).collect()),
        Type::Dict(k, v) => Type::Dict(Box::new(subst_ty(k, subst)), Box::new(subst_ty(v, subst))),
        Type::Set(inner) => Type::Set(Box::new(subst_ty(inner, subst))),
        Type::Fn { params, ret } => Type::Fn {
            params: params.iter().map(|t| subst_ty(t, subst)).collect(),
            ret: Box::new(subst_ty(ret, subst)),
        },
        Type::GenericInst { name, args } => {
            if let Some(t) = subst.get(name) {
                return t.clone();
            }
            Type::GenericInst {
                name: name.clone(),
                args: args.iter().map(|a| subst_ty(a, subst)).collect(),
            }
        }
        other => other.clone(),
    }
}

// ---------------------------------------------------------------------------
// Small local inference helpers
// ---------------------------------------------------------------------------

pub(super) fn free_vars_of(expr: &Expr) -> Vec<String> {
    let mut out = Vec::new();
    collect_free(expr, &mut out);
    out
}

pub(super) fn collect_free(expr: &Expr, out: &mut Vec<String>) {
    match &expr.kind {
        ExprKind::CompareChain(operands) => {
            for (e, _) in operands {
                collect_free(e, out);
            }
        }
        ExprKind::PercentFormat { args, .. } => collect_free(args, out),
        ExprKind::Try { expr } => collect_free(expr, out),
        ExprKind::Var(n) => {
            if !out.contains(n) {
                out.push(n.clone());
            }
        }
        ExprKind::FString(ps) => {
            for p in ps {
                if let FStrPart::Expr(e) | FStrPart::Formatted { expr: e, .. } = p {
                    collect_free(e, out);
                    if let FStrPart::Formatted { spec: Some(parts), .. } = p {
                        for sp in parts {
                            if let FStrSpecPart::Expr(e) = sp {
                                collect_free(e, out);
                            }
                        }
                    }
                }
            }
        }
        ExprKind::ArrayLit(es) | ExprKind::SetLit(es) | ExprKind::TupleLit(es) => {
            for e in es {
                collect_free(e, out);
            }
        }
        ExprKind::DictLit(ps) => {
            for (k, v) in ps {
                collect_free(k, out);
                collect_free(v, out);
            }
        }
        ExprKind::ArrayRepeat { value, count, .. } => {
            collect_free(value, out);
            collect_free(count, out);
        }
        ExprKind::ListComp { elt, clauses }
        | ExprKind::SetComp { elt, clauses }
        | ExprKind::GenExpr { elt, clauses } => {
            collect_comp_free(elt, clauses, out);
        }
        ExprKind::DictComp { key, val, clauses } => {
            collect_comp_free(key, clauses, out);
            collect_comp_free(val, clauses, out);
        }
        ExprKind::Lambda { params, body } => {
            let mut inner = Vec::new();
            collect_free(body, &mut inner);
            for v in inner {
                if !params.iter().any(|p| p.name == v) && !out.contains(&v) {
                    out.push(v);
                }
            }
        }
        ExprKind::Closure { captures, .. } => {
            for c in captures {
                collect_free(c, out);
            }
        }
        ExprKind::Index { target, index } => {
            collect_free(target, out);
            collect_free(index, out);
        }
        ExprKind::Slice {
            target,
            start,
            stop,
            step,
        } => {
            collect_free(target, out);
            for e in [start, stop, step].into_iter().flatten() {
                collect_free(e, out);
            }
        }
        ExprKind::Field { target, .. } => collect_free(target, out),
        ExprKind::MethodCall { target, args, .. } => {
            collect_free(target, out);
            for a in args {
                collect_free(a, out);
            }
        }
        ExprKind::MethodCallKw {
            target,
            pos_args,
            kw_args,
            ..
        } => {
            collect_free(target, out);
            for a in pos_args {
                collect_free(a, out);
            }
            for (_, v, _) in kw_args {
                collect_free(v, out);
            }
        }
        ExprKind::Call { name, args } => {
            // The callee is spelled as a bare name: if it is a local function value rather than
            // a top-level function/builtin, the enclosing lambda must capture it too. The
            // Monomorphizer filters out non-local callable names in `lift_lambda`.
            if !out.contains(name) {
                out.push(name.clone());
            }
            for a in args {
                collect_free(a, out);
            }
        }
        ExprKind::CallKw {
            name,
            pos_args,
            kw_args,
        } => {
            if !out.contains(name) {
                out.push(name.clone());
            }
            for a in pos_args {
                collect_free(a, out);
            }
            for (_, v, _) in kw_args {
                collect_free(v, out);
            }
        }
        ExprKind::CallGeneric {
            name,
            pos_args,
            kw_args,
            ..
        } => {
            if !out.contains(name) {
                out.push(name.clone());
            }
            for a in pos_args {
                collect_free(a, out);
            }
            for (_, v, _) in kw_args {
                collect_free(v, out);
            }
        }
        ExprKind::CallExpr { callee, args } => {
            collect_free(callee, out);
            for a in args {
                collect_free(a, out);
            }
        }
        ExprKind::IfExpr {
            then_expr,
            cond,
            else_expr,
        } => {
            collect_free(then_expr, out);
            collect_free(cond, out);
            collect_free(else_expr, out);
        }
        ExprKind::Binary { lhs, rhs, .. } => {
            collect_free(lhs, out);
            collect_free(rhs, out);
        }
        ExprKind::Unary { expr, .. } => collect_free(expr, out),
        ExprKind::Starred(inner) => collect_free(inner, out),
        ExprKind::Int(_)
        | ExprKind::BigInt(_)
        | ExprKind::Float(_)
        | ExprKind::Bool(_)
        | ExprKind::NoneLit
        | ExprKind::Str(_) => {}
    }
}

pub(super) fn collect_comp_free(elt: &Expr, clauses: &[CompClause], out: &mut Vec<String>) {
    let mut bound = Vec::new();
    for c in clauses {
        collect_free(&c.iter, out);
        for cond in &c.conds {
            collect_free(cond, out);
        }
        bound.extend(c.vars.iter().cloned());
    }
    let mut inner = Vec::new();
    collect_free(elt, &mut inner);
    for v in inner {
        if !bound.contains(&v) && !out.contains(&v) {
            out.push(v);
        }
    }
}

// ---------------------------------------------------------------------------
// AX-050: statement-body local bindings and free variables for nested `def`
// ---------------------------------------------------------------------------

fn push_unique(out: &mut Vec<String>, name: &str) {
    if !out.iter().any(|n| n == name) {
        out.push(name.to_string());
    }
}

/// Every name bound in a nested function body: parameters plus function-scoped assignments,
/// loop variables, pattern bindings, exception names and nested `def` names. Python decides
/// local-vs-free for a whole function body, so this is collected before reads are filtered.
pub(super) fn collect_stmt_bindings(stmts: &[Stmt], out: &mut HashSet<String>) {
    for s in stmts {
        match &s.kind {
            StmtKind::Let { name, .. } => {
                out.insert(name.clone());
            }
            StmtKind::LocalFunc(f) => {
                out.insert(f.name.clone());
            }
            StmtKind::Assign {
                target: AssignTarget::Var(n),
                ..
            } => {
                out.insert(n.clone());
            }
            StmtKind::Assign { .. } => {}
            StmtKind::TupleAssign { targets, .. } => {
                for n in targets {
                    out.insert(n.clone());
                }
            }
            StmtKind::For {
                var,
                body,
                else_body,
                ..
            } => {
                out.insert(var.clone());
                collect_stmt_bindings(body, out);
                if let Some(eb) = else_body {
                    collect_stmt_bindings(eb, out);
                }
            }
            StmtKind::ForEach {
                var,
                body,
                else_body,
                ..
            } => {
                out.insert(var.clone());
                collect_stmt_bindings(body, out);
                if let Some(eb) = else_body {
                    collect_stmt_bindings(eb, out);
                }
            }
            StmtKind::ForEnumerate {
                idx_var,
                elem_var,
                body,
                ..
            } => {
                out.insert(idx_var.clone());
                out.insert(elem_var.clone());
                collect_stmt_bindings(body, out);
            }
            StmtKind::ForDictItems {
                key_var,
                val_var,
                body,
                ..
            } => {
                out.insert(key_var.clone());
                out.insert(val_var.clone());
                collect_stmt_bindings(body, out);
            }
            StmtKind::ForZip { vars, body, .. } => {
                for v in vars {
                    out.insert(v.clone());
                }
                collect_stmt_bindings(body, out);
            }
            StmtKind::ForTupleUnpack { vars, body, .. } => {
                for v in vars {
                    out.insert(v.clone());
                }
                collect_stmt_bindings(body, out);
            }
            StmtKind::Match { cases, .. } => {
                for c in cases {
                    let mut binds = Vec::new();
                    pattern_binds(&c.pattern, &mut binds);
                    out.extend(binds);
                    collect_stmt_bindings(&c.body, out);
                }
            }
            StmtKind::If {
                then_body,
                else_body,
                ..
            } => {
                collect_stmt_bindings(then_body, out);
                if let Some(eb) = else_body {
                    collect_stmt_bindings(eb, out);
                }
            }
            StmtKind::While {
                body, else_body, ..
            } => {
                collect_stmt_bindings(body, out);
                if let Some(eb) = else_body {
                    collect_stmt_bindings(eb, out);
                }
            }
            StmtKind::Region { body } => collect_stmt_bindings(body, out),
            StmtKind::Try {
                body,
                handlers,
                else_body,
                finally_body,
            } => {
                collect_stmt_bindings(body, out);
                for h in handlers {
                    if let Some(n) = &h.name {
                        out.insert(n.clone());
                    }
                    collect_stmt_bindings(&h.body, out);
                }
                if let Some(eb) = else_body {
                    collect_stmt_bindings(eb, out);
                }
                if let Some(fb) = finally_body {
                    collect_stmt_bindings(fb, out);
                }
            }
            _ => {}
        }
    }
}

fn pattern_binds(p: &Pattern, out: &mut Vec<String>) {
    match p {
        Pattern::Bind(name, _) => out.push(name.clone()),
        Pattern::Tuple(ps, _)
        | Pattern::Or(ps, _)
        | Pattern::EnumVariant { args: ps, .. } => {
            for inner in ps {
                pattern_binds(inner, out);
            }
        }
        _ => {}
    }
}

/// All names read anywhere in a statement list (including free variables of nested closures).
fn collect_stmt_reads(stmts: &[Stmt], out: &mut Vec<String>) {
    for s in stmts {
        match &s.kind {
            StmtKind::Let { value, .. } => collect_free(value, out),
            StmtKind::LocalFunc(f) => {
                for p in &f.params {
                    if let Some(d) = &p.default {
                        collect_free(d, out);
                    }
                }
                for name in free_vars_of_func(f) {
                    push_unique(out, &name);
                }
            }
            StmtKind::Assign { target, value, .. } => {
                match target {
                    AssignTarget::Var(_) => {}
                    AssignTarget::Index { target, index } => {
                        collect_free(target, out);
                        collect_free(index, out);
                    }
                    AssignTarget::Field { target, .. } => collect_free(target, out),
                    AssignTarget::Slice {
                        target,
                        start,
                        stop,
                        step,
                    } => {
                        collect_free(target, out);
                        for e in [start, stop, step].into_iter().flatten() {
                            collect_free(e, out);
                        }
                    }
                }
                collect_free(value, out);
            }
            StmtKind::Return(Some(e)) | StmtKind::Expr(e) => collect_free(e, out),
            StmtKind::Return(None) | StmtKind::Pass | StmtKind::Break | StmtKind::Continue => {}
            StmtKind::If {
                cond,
                then_body,
                else_body,
            } => {
                collect_free(cond, out);
                collect_stmt_reads(then_body, out);
                if let Some(eb) = else_body {
                    collect_stmt_reads(eb, out);
                }
            }
            StmtKind::While {
                cond,
                body,
                else_body,
            } => {
                collect_free(cond, out);
                collect_stmt_reads(body, out);
                if let Some(eb) = else_body {
                    collect_stmt_reads(eb, out);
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
                collect_free(start, out);
                collect_free(end, out);
                if let Some(se) = step {
                    collect_free(se, out);
                }
                collect_stmt_reads(body, out);
                if let Some(eb) = else_body {
                    collect_stmt_reads(eb, out);
                }
            }
            StmtKind::ForEach {
                iter,
                body,
                else_body,
                ..
            } => {
                collect_free(iter, out);
                collect_stmt_reads(body, out);
                if let Some(eb) = else_body {
                    collect_stmt_reads(eb, out);
                }
            }
            StmtKind::ForEnumerate {
                iter, start, body, ..
            } => {
                collect_free(iter, out);
                if let Some(st) = start {
                    collect_free(st, out);
                }
                collect_stmt_reads(body, out);
            }
            StmtKind::ForDictItems { dict, body, .. } => {
                collect_free(dict, out);
                collect_stmt_reads(body, out);
            }
            StmtKind::ForZip { iters, body, .. } => {
                for it in iters {
                    collect_free(it, out);
                }
                collect_stmt_reads(body, out);
            }
            StmtKind::ForTupleUnpack { iter, body, .. } => {
                collect_free(iter, out);
                collect_stmt_reads(body, out);
            }
            StmtKind::TupleAssign { value, .. } => collect_free(value, out),
            StmtKind::Match { subject, cases } => {
                collect_free(subject, out);
                for c in cases {
                    if let Some(g) = &c.guard {
                        collect_free(g, out);
                    }
                    collect_stmt_reads(&c.body, out);
                }
            }
            StmtKind::Region { body } => collect_stmt_reads(body, out),
            StmtKind::Raise { exc } => {
                if let Some(e) = exc {
                    collect_free(e, out);
                }
            }
            StmtKind::Assert { cond, msg } => {
                collect_free(cond, out);
                if let Some(m) = msg {
                    collect_free(m, out);
                }
            }
            StmtKind::DelIndex { target, index } => {
                collect_free(target, out);
                collect_free(index, out);
            }
            StmtKind::Try {
                body,
                handlers,
                else_body,
                finally_body,
            } => {
                collect_stmt_reads(body, out);
                for h in handlers {
                    collect_stmt_reads(&h.body, out);
                }
                if let Some(eb) = else_body {
                    collect_stmt_reads(eb, out);
                }
                if let Some(fb) = finally_body {
                    collect_stmt_reads(fb, out);
                }
            }
            StmtKind::Del { .. } | StmtKind::Global { .. } => {}
        }
    }
}

/// Free variables of a nested function body: reads that are not parameters, local bindings, or
/// module-level `global` names. A self-reference to the function's own name is included (the
/// lifter uses it to detect self-recursion and turns it into a self parameter or direct call).
pub(super) fn free_vars_of_func(f: &Func) -> Vec<String> {
    let mut locals: HashSet<String> = f.params.iter().map(|p| p.name.clone()).collect();
    collect_stmt_bindings(&f.body, &mut locals);
    for g in &f.globals {
        locals.insert(g.clone());
    }
    let mut reads = Vec::new();
    collect_stmt_reads(&f.body, &mut reads);
    reads
        .into_iter()
        .filter(|n| !locals.contains(n))
        .collect()
}

// ---------------------------------------------------------------------------
// AX-050: direct-call-only nested `def` analysis
// ---------------------------------------------------------------------------

/// True when `name` is used only as the callee of a direct positional call in `stmts`.
/// Any other mention (value use, keyword call, assignment target, capture by a lambda or by
/// another nested function, argument occurrence) marks it as escaping to the closure-env path.
fn scan_direct_usage_expr(
    expr: &Expr,
    name: &str,
    in_nested_fn: bool,
    in_own_body: bool,
    escaped: &mut bool,
) {
    match &expr.kind {
        ExprKind::Call { name: callee, args } => {
            if callee == name
                && in_nested_fn && !in_own_body {
                    *escaped = true;
                }
            for a in args {
                scan_direct_usage_expr(a, name, in_nested_fn, in_own_body, escaped);
            }
        }
        ExprKind::Var(v) => {
            if v == name {
                *escaped = true;
            }
        }
        ExprKind::CallKw {
            name: callee,
            pos_args,
            kw_args,
        } => {
            if callee == name && in_nested_fn && !in_own_body {
                *escaped = true;
            }
            for a in pos_args {
                scan_direct_usage_expr(a, name, in_nested_fn, in_own_body, escaped);
            }
            for (_, v, _) in kw_args {
                scan_direct_usage_expr(v, name, in_nested_fn, in_own_body, escaped);
            }
        }
        ExprKind::CallGeneric {
            name: callee,
            pos_args,
            kw_args,
            ..
        } => {
            if callee == name {
                *escaped = true;
            }
            for a in pos_args {
                scan_direct_usage_expr(a, name, in_nested_fn, in_own_body, escaped);
            }
            for (_, v, _) in kw_args {
                scan_direct_usage_expr(v, name, in_nested_fn, in_own_body, escaped);
            }
        }
        ExprKind::Lambda { body, .. } => {
            scan_direct_usage_expr(body, name, true, false, escaped);
        }
        ExprKind::Starred(inner) => {
            scan_direct_usage_expr(inner, name, in_nested_fn, in_own_body, escaped);
        }
        ExprKind::Closure { captures, .. } => {
            for c in captures {
                scan_direct_usage_expr(c, name, true, false, escaped);
            }
        }
        ExprKind::CompareChain(ops) => {
            for (e, _) in ops {
                scan_direct_usage_expr(e, name, in_nested_fn, in_own_body, escaped);
            }
        }
        ExprKind::PercentFormat { args, .. } => {
            scan_direct_usage_expr(args, name, in_nested_fn, in_own_body, escaped)
        }
        ExprKind::Try { expr } => {
            scan_direct_usage_expr(expr, name, in_nested_fn, in_own_body, escaped)
        }
        ExprKind::FString(parts) => {
            for p in parts {
                match p {
                    FStrPart::Expr(e) | FStrPart::Formatted { expr: e, .. } => {
                        scan_direct_usage_expr(e, name, in_nested_fn, in_own_body, escaped);
                        if let FStrPart::Formatted {
                            spec: Some(spec_parts),
                            ..
                        } = p
                        {
                            for sp in spec_parts {
                                if let FStrSpecPart::Expr(e) = sp {
                                    scan_direct_usage_expr(
                                        e,
                                        name,
                                        in_nested_fn,
                                        in_own_body,
                                        escaped,
                                    );
                                }
                            }
                        }
                    }
                    FStrPart::Lit(_) => {}
                }
            }
        }
        ExprKind::ArrayLit(es) | ExprKind::SetLit(es) | ExprKind::TupleLit(es) => {
            for e in es {
                scan_direct_usage_expr(e, name, in_nested_fn, in_own_body, escaped);
            }
        }
        ExprKind::DictLit(ps) => {
            for (k, v) in ps {
                scan_direct_usage_expr(k, name, in_nested_fn, in_own_body, escaped);
                scan_direct_usage_expr(v, name, in_nested_fn, in_own_body, escaped);
            }
        }
        ExprKind::ArrayRepeat { value, count, .. } => {
            scan_direct_usage_expr(value, name, in_nested_fn, in_own_body, escaped);
            scan_direct_usage_expr(count, name, in_nested_fn, in_own_body, escaped);
        }
        ExprKind::ListComp { elt, clauses }
        | ExprKind::SetComp { elt, clauses }
        | ExprKind::GenExpr { elt, clauses } => {
            scan_direct_usage_expr(elt, name, in_nested_fn, in_own_body, escaped);
            for c in clauses {
                scan_direct_usage_expr(&c.iter, name, in_nested_fn, in_own_body, escaped);
                for cond in &c.conds {
                    scan_direct_usage_expr(cond, name, in_nested_fn, in_own_body, escaped);
                }
            }
        }
        ExprKind::DictComp { key, val, clauses } => {
            scan_direct_usage_expr(key, name, in_nested_fn, in_own_body, escaped);
            scan_direct_usage_expr(val, name, in_nested_fn, in_own_body, escaped);
            for c in clauses {
                scan_direct_usage_expr(&c.iter, name, in_nested_fn, in_own_body, escaped);
                for cond in &c.conds {
                    scan_direct_usage_expr(cond, name, in_nested_fn, in_own_body, escaped);
                }
            }
        }
        ExprKind::Index { target, index } => {
            scan_direct_usage_expr(target, name, in_nested_fn, in_own_body, escaped);
            scan_direct_usage_expr(index, name, in_nested_fn, in_own_body, escaped);
        }
        ExprKind::Slice {
            target,
            start,
            stop,
            step,
        } => {
            scan_direct_usage_expr(target, name, in_nested_fn, in_own_body, escaped);
            for e in [start, stop, step].into_iter().flatten() {
                scan_direct_usage_expr(e, name, in_nested_fn, in_own_body, escaped);
            }
        }
        ExprKind::Field { target, .. } => {
            scan_direct_usage_expr(target, name, in_nested_fn, in_own_body, escaped)
        }
        ExprKind::MethodCall { target, args, .. } => {
            scan_direct_usage_expr(target, name, in_nested_fn, in_own_body, escaped);
            for a in args {
                scan_direct_usage_expr(a, name, in_nested_fn, in_own_body, escaped);
            }
        }
        ExprKind::MethodCallKw {
            target,
            pos_args,
            kw_args,
            ..
        } => {
            scan_direct_usage_expr(target, name, in_nested_fn, in_own_body, escaped);
            for a in pos_args {
                scan_direct_usage_expr(a, name, in_nested_fn, in_own_body, escaped);
            }
            for (_, v, _) in kw_args {
                scan_direct_usage_expr(v, name, in_nested_fn, in_own_body, escaped);
            }
        }
        ExprKind::CallExpr { callee, args } => {
            scan_direct_usage_expr(callee, name, in_nested_fn, in_own_body, escaped);
            for a in args {
                scan_direct_usage_expr(a, name, in_nested_fn, in_own_body, escaped);
            }
        }
        ExprKind::IfExpr {
            then_expr,
            cond,
            else_expr,
        } => {
            scan_direct_usage_expr(then_expr, name, in_nested_fn, in_own_body, escaped);
            scan_direct_usage_expr(cond, name, in_nested_fn, in_own_body, escaped);
            scan_direct_usage_expr(else_expr, name, in_nested_fn, in_own_body, escaped);
        }
        ExprKind::Binary { lhs, rhs, .. } => {
            scan_direct_usage_expr(lhs, name, in_nested_fn, in_own_body, escaped);
            scan_direct_usage_expr(rhs, name, in_nested_fn, in_own_body, escaped);
        }
        ExprKind::Unary { expr, .. } => {
            scan_direct_usage_expr(expr, name, in_nested_fn, in_own_body, escaped)
        }
        ExprKind::Int(_)
        | ExprKind::BigInt(_)
        | ExprKind::Float(_)
        | ExprKind::Bool(_)
        | ExprKind::NoneLit
        | ExprKind::Str(_) => {}
    }
}

fn scan_direct_usage_stmts(
    stmts: &[Stmt],
    name: &str,
    in_nested_fn: bool,
    in_own_body: bool,
    escaped: &mut bool,
) {
    for s in stmts {
        match &s.kind {
            StmtKind::Let { value, .. } => {
                scan_direct_usage_expr(value, name, in_nested_fn, in_own_body, escaped);
            }
            StmtKind::LocalFunc(f) => {
                let own = f.name == name && !in_nested_fn;
                for p in &f.params {
                    if let Some(d) = &p.default {
                        scan_direct_usage_expr(d, name, in_nested_fn, in_own_body, escaped);
                    }
                }
                scan_direct_usage_stmts(&f.body, name, true, own, escaped);
            }
            StmtKind::Assign { target, value, .. } => {
                match target {
                    AssignTarget::Var(n) => {
                        if n == name {
                            *escaped = true;
                        }
                    }
                    AssignTarget::Index { target, index } => {
                        scan_direct_usage_expr(target, name, in_nested_fn, in_own_body, escaped);
                        scan_direct_usage_expr(index, name, in_nested_fn, in_own_body, escaped);
                    }
                    AssignTarget::Field { target, .. } => {
                        scan_direct_usage_expr(target, name, in_nested_fn, in_own_body, escaped);
                    }
                    AssignTarget::Slice {
                        target,
                        start,
                        stop,
                        step,
                    } => {
                        scan_direct_usage_expr(target, name, in_nested_fn, in_own_body, escaped);
                        for e in [start, stop, step].into_iter().flatten() {
                            scan_direct_usage_expr(e, name, in_nested_fn, in_own_body, escaped);
                        }
                    }
                }
                scan_direct_usage_expr(value, name, in_nested_fn, in_own_body, escaped);
            }
            StmtKind::Return(Some(e)) | StmtKind::Expr(e) => {
                scan_direct_usage_expr(e, name, in_nested_fn, in_own_body, escaped);
            }
            StmtKind::Return(None) | StmtKind::Pass | StmtKind::Break | StmtKind::Continue => {}
            StmtKind::If {
                cond,
                then_body,
                else_body,
            } => {
                scan_direct_usage_expr(cond, name, in_nested_fn, in_own_body, escaped);
                scan_direct_usage_stmts(then_body, name, in_nested_fn, in_own_body, escaped);
                if let Some(eb) = else_body {
                    scan_direct_usage_stmts(eb, name, in_nested_fn, in_own_body, escaped);
                }
            }
            StmtKind::While {
                cond,
                body,
                else_body,
            } => {
                scan_direct_usage_expr(cond, name, in_nested_fn, in_own_body, escaped);
                scan_direct_usage_stmts(body, name, in_nested_fn, in_own_body, escaped);
                if let Some(eb) = else_body {
                    scan_direct_usage_stmts(eb, name, in_nested_fn, in_own_body, escaped);
                }
            }
            StmtKind::For {
                start,
                end,
                step,
                body,
                else_body,
                var,
            } => {
                if var == name {
                    *escaped = true;
                }
                scan_direct_usage_expr(start, name, in_nested_fn, in_own_body, escaped);
                scan_direct_usage_expr(end, name, in_nested_fn, in_own_body, escaped);
                if let Some(se) = step {
                    scan_direct_usage_expr(se, name, in_nested_fn, in_own_body, escaped);
                }
                scan_direct_usage_stmts(body, name, in_nested_fn, in_own_body, escaped);
                if let Some(eb) = else_body {
                    scan_direct_usage_stmts(eb, name, in_nested_fn, in_own_body, escaped);
                }
            }
            StmtKind::ForEach {
                var,
                iter,
                body,
                else_body,
            } => {
                if var == name {
                    *escaped = true;
                }
                scan_direct_usage_expr(iter, name, in_nested_fn, in_own_body, escaped);
                scan_direct_usage_stmts(body, name, in_nested_fn, in_own_body, escaped);
                if let Some(eb) = else_body {
                    scan_direct_usage_stmts(eb, name, in_nested_fn, in_own_body, escaped);
                }
            }
            StmtKind::ForEnumerate {
                idx_var,
                elem_var,
                iter,
                start,
                body,
                else_body,
            } => {
                if idx_var == name || elem_var == name {
                    *escaped = true;
                }
                scan_direct_usage_expr(iter, name, in_nested_fn, in_own_body, escaped);
                if let Some(st) = start {
                    scan_direct_usage_expr(st, name, in_nested_fn, in_own_body, escaped);
                }
                scan_direct_usage_stmts(body, name, in_nested_fn, in_own_body, escaped);
                if let Some(eb) = else_body {
                    scan_direct_usage_stmts(eb, name, in_nested_fn, in_own_body, escaped);
                }
            }
            StmtKind::ForDictItems {
                key_var,
                val_var,
                dict,
                body,
                else_body,
            } => {
                if key_var == name || val_var == name {
                    *escaped = true;
                }
                scan_direct_usage_expr(dict, name, in_nested_fn, in_own_body, escaped);
                scan_direct_usage_stmts(body, name, in_nested_fn, in_own_body, escaped);
                if let Some(eb) = else_body {
                    scan_direct_usage_stmts(eb, name, in_nested_fn, in_own_body, escaped);
                }
            }
            StmtKind::ForZip {
                vars,
                iters,
                body,
                else_body,
            } => {
                if vars.iter().any(|v| v == name) {
                    *escaped = true;
                }
                for it in iters {
                    scan_direct_usage_expr(it, name, in_nested_fn, in_own_body, escaped);
                }
                scan_direct_usage_stmts(body, name, in_nested_fn, in_own_body, escaped);
                if let Some(eb) = else_body {
                    scan_direct_usage_stmts(eb, name, in_nested_fn, in_own_body, escaped);
                }
            }
            StmtKind::ForTupleUnpack {
                vars,
                iter,
                body,
                else_body,
            } => {
                if vars.iter().any(|v| v == name) {
                    *escaped = true;
                }
                scan_direct_usage_expr(iter, name, in_nested_fn, in_own_body, escaped);
                scan_direct_usage_stmts(body, name, in_nested_fn, in_own_body, escaped);
                if let Some(eb) = else_body {
                    scan_direct_usage_stmts(eb, name, in_nested_fn, in_own_body, escaped);
                }
            }
            StmtKind::TupleAssign { targets, value } => {
                if targets.iter().any(|t| t == name) {
                    *escaped = true;
                }
                scan_direct_usage_expr(value, name, in_nested_fn, in_own_body, escaped);
            }
            StmtKind::Match { subject, cases } => {
                scan_direct_usage_expr(subject, name, in_nested_fn, in_own_body, escaped);
                for c in cases {
                    let mut binds = Vec::new();
                    pattern_binds(&c.pattern, &mut binds);
                    if binds.iter().any(|b| b == name) {
                        *escaped = true;
                    }
                    if let Some(g) = &c.guard {
                        scan_direct_usage_expr(g, name, in_nested_fn, in_own_body, escaped);
                    }
                    scan_direct_usage_stmts(&c.body, name, in_nested_fn, in_own_body, escaped);
                }
            }
            StmtKind::Region { body } => {
                scan_direct_usage_stmts(body, name, in_nested_fn, in_own_body, escaped);
            }
            StmtKind::Try {
                body,
                handlers,
                else_body,
                finally_body,
            } => {
                scan_direct_usage_stmts(body, name, in_nested_fn, in_own_body, escaped);
                for h in handlers {
                    if h.name.as_deref() == Some(name) {
                        *escaped = true;
                    }
                    scan_direct_usage_stmts(&h.body, name, in_nested_fn, in_own_body, escaped);
                }
                if let Some(eb) = else_body {
                    scan_direct_usage_stmts(eb, name, in_nested_fn, in_own_body, escaped);
                }
                if let Some(fb) = finally_body {
                    scan_direct_usage_stmts(fb, name, in_nested_fn, in_own_body, escaped);
                }
            }
            StmtKind::Raise { exc } => {
                if let Some(e) = exc {
                    scan_direct_usage_expr(e, name, in_nested_fn, in_own_body, escaped);
                }
            }
            StmtKind::Assert { cond, msg } => {
                scan_direct_usage_expr(cond, name, in_nested_fn, in_own_body, escaped);
                if let Some(m) = msg {
                    scan_direct_usage_expr(m, name, in_nested_fn, in_own_body, escaped);
                }
            }
            StmtKind::Del { name: n } => {
                if n == name {
                    *escaped = true;
                }
            }
            StmtKind::DelIndex { target, index } => {
                scan_direct_usage_expr(target, name, in_nested_fn, in_own_body, escaped);
                scan_direct_usage_expr(index, name, in_nested_fn, in_own_body, escaped);
            }
            StmtKind::Global { names } => {
                if names.iter().any(|n| n == name) {
                    *escaped = true;
                }
            }
        }
    }
}

/// AX-050 compat: names in a function body that can change value after a closure is created:
/// rebound local variables (parameters included), loop variables, bindings inside loops, and
/// containers mutated in place. Compat closures capture these through a shared heap cell so
/// CPython late binding is preserved; immutable captures stay by-value snapshots.
pub(super) fn mutable_locals_of(params: &[Param], stmts: &[Stmt]) -> HashSet<String> {
    let mut mutable = HashSet::new();
    let mut binds: HashMap<String, usize> = HashMap::new();
    for p in params {
        *binds.entry(p.name.clone()).or_default() += 1;
    }

    fn root_var(expr: &Expr) -> Option<&str> {
        match &expr.kind {
            ExprKind::Var(n) => Some(n),
            ExprKind::Index { target, .. } | ExprKind::Field { target, .. } => root_var(target),
            _ => None,
        }
    }

    fn mark_bind(
        name: &str,
        in_loop: bool,
        binds: &mut HashMap<String, usize>,
        mutable: &mut HashSet<String>,
    ) {
        let c = binds.entry(name.to_string()).or_default();
        *c += 1;
        if *c > 1 || in_loop {
            mutable.insert(name.to_string());
        }
    }

    fn scan_expr(expr: &Expr, mutable: &mut HashSet<String>) {
        match &expr.kind {
            ExprKind::Starred(inner) => scan_expr(inner, mutable),
            ExprKind::MethodCall { target, method, args } => {
                if matches!(
                    method.as_str(),
                    "append"
                        | "pop"
                        | "clear"
                        | "sort"
                        | "reverse"
                        | "extend"
                        | "insert"
                        | "remove"
                        | "add"
                        | "discard"
                ) {
                    if let Some(root) = root_var(target) {
                        mutable.insert(root.to_string());
                    }
                }
                scan_expr(target, mutable);
                for a in args {
                    scan_expr(a, mutable);
                }
            }
            ExprKind::MethodCallKw {
                target,
                method,
                pos_args,
                kw_args,
            } => {
                if matches!(method.as_str(), "sort" | "reverse" | "clear") {
                    if let Some(root) = root_var(target) {
                        mutable.insert(root.to_string());
                    }
                }
                scan_expr(target, mutable);
                for a in pos_args {
                    scan_expr(a, mutable);
                }
                for (_, v, _) in kw_args {
                    scan_expr(v, mutable);
                }
            }
            ExprKind::Call { name, args } => {
                if (name == "push" || name == "pop") && !args.is_empty() {
                    if let Some(root) = root_var(&args[0]) {
                        mutable.insert(root.to_string());
                    }
                }
                for a in args {
                    scan_expr(a, mutable);
                }
            }
            ExprKind::CallKw { pos_args, kw_args, .. } => {
                for a in pos_args {
                    scan_expr(a, mutable);
                }
                for (_, v, _) in kw_args {
                    scan_expr(v, mutable);
                }
            }
            ExprKind::CallGeneric { pos_args, kw_args, .. } => {
                for a in pos_args {
                    scan_expr(a, mutable);
                }
                for (_, v, _) in kw_args {
                    scan_expr(v, mutable);
                }
            }
            ExprKind::CallExpr { callee, args } => {
                scan_expr(callee, mutable);
                for a in args {
                    scan_expr(a, mutable);
                }
            }
            ExprKind::CompareChain(ops) => {
                for (e, _) in ops {
                    scan_expr(e, mutable);
                }
            }
            ExprKind::PercentFormat { args, .. } => scan_expr(args, mutable),
            ExprKind::Try { expr } => scan_expr(expr, mutable),
            ExprKind::FString(parts) => {
                for p in parts {
                    match p {
                        FStrPart::Expr(e) | FStrPart::Formatted { expr: e, .. } => {
                            scan_expr(e, mutable);
                            if let FStrPart::Formatted {
                                spec: Some(spec_parts),
                                ..
                            } = p
                            {
                                for sp in spec_parts {
                                    if let FStrSpecPart::Expr(e) = sp {
                                        scan_expr(e, mutable);
                                    }
                                }
                            }
                        }
                        FStrPart::Lit(_) => {}
                    }
                }
            }
            ExprKind::ArrayLit(es) | ExprKind::SetLit(es) | ExprKind::TupleLit(es) => {
                for e in es {
                    scan_expr(e, mutable);
                }
            }
            ExprKind::DictLit(ps) => {
                for (k, v) in ps {
                    scan_expr(k, mutable);
                    scan_expr(v, mutable);
                }
            }
            ExprKind::ArrayRepeat { value, count, .. } => {
                scan_expr(value, mutable);
                scan_expr(count, mutable);
            }
            ExprKind::ListComp { elt, clauses }
            | ExprKind::SetComp { elt, clauses }
            | ExprKind::GenExpr { elt, clauses } => {
                scan_expr(elt, mutable);
                for c in clauses {
                    scan_expr(&c.iter, mutable);
                    for cond in &c.conds {
                        scan_expr(cond, mutable);
                    }
                }
            }
            ExprKind::DictComp { key, val, clauses } => {
                scan_expr(key, mutable);
                scan_expr(val, mutable);
                for c in clauses {
                    scan_expr(&c.iter, mutable);
                    for cond in &c.conds {
                        scan_expr(cond, mutable);
                    }
                }
            }
            ExprKind::Index { target, index } => {
                scan_expr(target, mutable);
                scan_expr(index, mutable);
            }
            ExprKind::Slice { target, start, stop, step } => {
                scan_expr(target, mutable);
                for e in [start, stop, step].into_iter().flatten() {
                    scan_expr(e, mutable);
                }
            }
            ExprKind::Field { target, .. } => scan_expr(target, mutable),
            ExprKind::IfExpr { then_expr, cond, else_expr } => {
                scan_expr(then_expr, mutable);
                scan_expr(cond, mutable);
                scan_expr(else_expr, mutable);
            }
            ExprKind::Binary { lhs, rhs, .. } => {
                scan_expr(lhs, mutable);
                scan_expr(rhs, mutable);
            }
            ExprKind::Unary { expr, .. } => scan_expr(expr, mutable),
            // Do not descend into nested lambdas/closures: their bodies run later and mutating
            // an outer variable there is either a local shadow or unsupported nonlocal.
            ExprKind::Lambda { .. } | ExprKind::Closure { .. } => {}
            ExprKind::Int(_)
            | ExprKind::BigInt(_)
            | ExprKind::Float(_)
            | ExprKind::Bool(_)
            | ExprKind::NoneLit
            | ExprKind::Str(_)
            | ExprKind::Var(_) => {}
        }
    }

    fn walk(
        stmts: &[Stmt],
        in_loop: bool,
        binds: &mut HashMap<String, usize>,
        mutable: &mut HashSet<String>,
    ) {
        for s in stmts {
            match &s.kind {
                StmtKind::Let { name, value, .. } => {
                    scan_expr(value, mutable);
                    mark_bind(name, in_loop, binds, mutable);
                }
                StmtKind::Assign { target, op, value } => {
                    scan_expr(value, mutable);
                    match target {
                        AssignTarget::Var(name) => {
                            mark_bind(name, in_loop, binds, mutable);
                            if op.is_some() {
                                mutable.insert(name.clone());
                            }
                        }
                        AssignTarget::Index { target, index } => {
                            if let Some(root) = root_var(target) {
                                mutable.insert(root.to_string());
                            }
                            scan_expr(target, mutable);
                            scan_expr(index, mutable);
                        }
                        AssignTarget::Field { target, .. } => {
                            if let Some(root) = root_var(target) {
                                mutable.insert(root.to_string());
                            }
                            scan_expr(target, mutable);
                        }
                        AssignTarget::Slice {
                            target,
                            start,
                            stop,
                            step,
                        } => {
                            if let Some(root) = root_var(target) {
                                mutable.insert(root.to_string());
                            }
                            scan_expr(target, mutable);
                            for e in [start, stop, step].into_iter().flatten() {
                                scan_expr(e, mutable);
                            }
                        }
                    }
                }
                StmtKind::LocalFunc(_) => {}
                StmtKind::Expr(e) | StmtKind::Return(Some(e)) => scan_expr(e, mutable),
                StmtKind::Return(None) | StmtKind::Pass | StmtKind::Break | StmtKind::Continue => {}
                StmtKind::Assert { cond, msg } => {
                    scan_expr(cond, mutable);
                    if let Some(m) = msg {
                        scan_expr(m, mutable);
                    }
                }
                StmtKind::If { cond, then_body, else_body } => {
                    scan_expr(cond, mutable);
                    walk(then_body, in_loop, binds, mutable);
                    if let Some(eb) = else_body {
                        walk(eb, in_loop, binds, mutable);
                    }
                }
                StmtKind::While { cond, body, else_body } => {
                    scan_expr(cond, mutable);
                    walk(body, true, binds, mutable);
                    if let Some(eb) = else_body {
                        walk(eb, in_loop, binds, mutable);
                    }
                }
                StmtKind::For {
                    var,
                    start,
                    end,
                    step,
                    body,
                    else_body,
                } => {
                    scan_expr(start, mutable);
                    scan_expr(end, mutable);
                    if let Some(se) = step {
                        scan_expr(se, mutable);
                    }
                    mutable.insert(var.clone());
                    mark_bind(var, true, binds, mutable);
                    walk(body, true, binds, mutable);
                    if let Some(eb) = else_body {
                        walk(eb, in_loop, binds, mutable);
                    }
                }
                StmtKind::ForEach { var, iter, body, else_body } => {
                    scan_expr(iter, mutable);
                    mutable.insert(var.clone());
                    mark_bind(var, true, binds, mutable);
                    walk(body, true, binds, mutable);
                    if let Some(eb) = else_body {
                        walk(eb, in_loop, binds, mutable);
                    }
                }
                StmtKind::ForEnumerate {
                    idx_var,
                    elem_var,
                    iter,
                    start,
                    body,
                    else_body,
                } => {
                    scan_expr(iter, mutable);
                    if let Some(st) = start {
                        scan_expr(st, mutable);
                    }
                    for v in [idx_var, elem_var] {
                        mutable.insert(v.clone());
                        mark_bind(v, true, binds, mutable);
                    }
                    walk(body, true, binds, mutable);
                    if let Some(eb) = else_body {
                        walk(eb, in_loop, binds, mutable);
                    }
                }
                StmtKind::ForDictItems {
                    key_var,
                    val_var,
                    dict,
                    body,
                    else_body,
                } => {
                    scan_expr(dict, mutable);
                    for v in [key_var, val_var] {
                        mutable.insert(v.clone());
                        mark_bind(v, true, binds, mutable);
                    }
                    walk(body, true, binds, mutable);
                    if let Some(eb) = else_body {
                        walk(eb, in_loop, binds, mutable);
                    }
                }
                StmtKind::ForZip {
                    vars,
                    iters,
                    body,
                    else_body,
                } => {
                    for it in iters {
                        scan_expr(it, mutable);
                    }
                    for v in vars {
                        mutable.insert(v.clone());
                        mark_bind(v, true, binds, mutable);
                    }
                    walk(body, true, binds, mutable);
                    if let Some(eb) = else_body {
                        walk(eb, in_loop, binds, mutable);
                    }
                }
                StmtKind::ForTupleUnpack {
                    vars,
                    iter,
                    body,
                    else_body,
                } => {
                    scan_expr(iter, mutable);
                    for v in vars {
                        mutable.insert(v.clone());
                        mark_bind(v, true, binds, mutable);
                    }
                    walk(body, true, binds, mutable);
                    if let Some(eb) = else_body {
                        walk(eb, in_loop, binds, mutable);
                    }
                }
                StmtKind::TupleAssign { targets, value } => {
                    scan_expr(value, mutable);
                    for t in targets {
                        mark_bind(t, in_loop, binds, mutable);
                    }
                }
                StmtKind::Match { subject, cases } => {
                    scan_expr(subject, mutable);
                    for c in cases {
                        let mut pbinds = Vec::new();
                        pattern_binds(&c.pattern, &mut pbinds);
                        for b in pbinds {
                            mark_bind(&b, in_loop, binds, mutable);
                        }
                        if let Some(g) = &c.guard {
                            scan_expr(g, mutable);
                        }
                        walk(&c.body, in_loop, binds, mutable);
                    }
                }
                StmtKind::Region { body } => walk(body, in_loop, binds, mutable),
                StmtKind::Raise { exc } => {
                    if let Some(e) = exc {
                        scan_expr(e, mutable);
                    }
                }
                StmtKind::Del { name } => {
                    mutable.insert(name.clone());
                }
                StmtKind::DelIndex { target, index } => {
                    if let Some(root) = root_var(target) {
                        mutable.insert(root.to_string());
                    }
                    scan_expr(target, mutable);
                    scan_expr(index, mutable);
                }
                StmtKind::Try { body, handlers, else_body, finally_body } => {
                    walk(body, in_loop, binds, mutable);
                    for h in handlers {
                        if let Some(n) = &h.name {
                            mark_bind(n, in_loop, binds, mutable);
                        }
                        walk(&h.body, in_loop, binds, mutable);
                    }
                    if let Some(eb) = else_body {
                        walk(eb, in_loop, binds, mutable);
                    }
                    if let Some(fb) = finally_body {
                        walk(fb, in_loop, binds, mutable);
                    }
                }
                StmtKind::Global { .. } => {}
            }
        }
    }

    walk(stmts, false, &mut binds, &mut mutable);
    for (name, count) in binds {
        if count > 1 {
            mutable.insert(name);
        }
    }
    mutable
}

/// Names of every nested `def` declared anywhere in a body (not entering nested def bodies),
/// used for "defined later / mutual recursion" diagnostics.
pub(super) fn all_local_def_names(stmts: &[Stmt]) -> HashSet<String> {
    let mut out = HashSet::new();
    fn walk(stmts: &[Stmt], out: &mut HashSet<String>) {
        for s in stmts {
            match &s.kind {
                StmtKind::LocalFunc(f) => {
                    out.insert(f.name.clone());
                }
                StmtKind::If { then_body, else_body, .. } => {
                    walk(then_body, out);
                    if let Some(eb) = else_body {
                        walk(eb, out);
                    }
                }
                StmtKind::While { body, else_body, .. } => {
                    walk(body, out);
                    if let Some(eb) = else_body {
                        walk(eb, out);
                    }
                }
                StmtKind::For { body, else_body, .. }
                | StmtKind::ForEach { body, else_body, .. } => {
                    walk(body, out);
                    if let Some(eb) = else_body {
                        walk(eb, out);
                    }
                }
                StmtKind::ForEnumerate { body, .. }
                | StmtKind::ForDictItems { body, .. }
                | StmtKind::ForZip { body, .. }
                | StmtKind::ForTupleUnpack { body, .. }
                | StmtKind::Region { body } => walk(body, out),
                StmtKind::Match { cases, .. } => {
                    for c in cases {
                        walk(&c.body, out);
                    }
                }
                StmtKind::Try { body, handlers, else_body, finally_body } => {
                    walk(body, out);
                    for h in handlers {
                        walk(&h.body, out);
                    }
                    if let Some(eb) = else_body {
                        walk(eb, out);
                    }
                    if let Some(fb) = finally_body {
                        walk(fb, out);
                    }
                }
                _ => {}
            }
        }
    }
    walk(stmts, &mut out);
    out
}

/// Names of top-level nested `def` statements in a function body that are only ever used as
/// direct positional calls (including self-recursion). Returns their source span keys so the
/// monomorphizer can lift them to plain `fastcc` direct-call functions without a heap env.
pub(super) fn direct_local_candidates(
    params: &[Param],
    globals: &[String],
    body: &[Stmt],
) -> HashSet<(usize, usize)> {
    let mut all_binds: HashMap<String, usize> = HashMap::new();
    // Count binds per name so a name also assigned/looped/bound elsewhere is not optimized.
    fn count_binds(stmts: &[Stmt], counts: &mut HashMap<String, usize>) {
        for s in stmts {
            match &s.kind {
                StmtKind::Let { name, .. } => *counts.entry(name.clone()).or_default() += 1,
                StmtKind::LocalFunc(f) => *counts.entry(f.name.clone()).or_default() += 1,
                StmtKind::Assign { target: AssignTarget::Var(n), .. } => {
                    *counts.entry(n.clone()).or_default() += 1
                }
                StmtKind::TupleAssign { targets, .. } => {
                    for t in targets {
                        *counts.entry(t.clone()).or_default() += 1;
                    }
                }
                StmtKind::For { var, body, else_body, .. }
                | StmtKind::ForEach { var, body, else_body, .. } => {
                    *counts.entry(var.clone()).or_default() += 1;
                    count_binds(body, counts);
                    if let Some(eb) = else_body {
                        count_binds(eb, counts);
                    }
                }
                StmtKind::ForEnumerate { idx_var, elem_var, body, .. } => {
                    *counts.entry(idx_var.clone()).or_default() += 1;
                    *counts.entry(elem_var.clone()).or_default() += 1;
                    count_binds(body, counts);
                }
                StmtKind::ForDictItems { key_var, val_var, body, .. } => {
                    *counts.entry(key_var.clone()).or_default() += 1;
                    *counts.entry(val_var.clone()).or_default() += 1;
                    count_binds(body, counts);
                }
                StmtKind::ForZip { vars, body, .. } | StmtKind::ForTupleUnpack { vars, body, .. } => {
                    for v in vars {
                        *counts.entry(v.clone()).or_default() += 1;
                    }
                    count_binds(body, counts);
                }
                StmtKind::If { then_body, else_body, .. } => {
                    count_binds(then_body, counts);
                    if let Some(eb) = else_body {
                        count_binds(eb, counts);
                    }
                }
                StmtKind::While { body, else_body, .. } => {
                    count_binds(body, counts);
                    if let Some(eb) = else_body {
                        count_binds(eb, counts);
                    }
                }
                StmtKind::Region { body } => count_binds(body, counts),
                StmtKind::Try { body, handlers, else_body, finally_body } => {
                    count_binds(body, counts);
                    for h in handlers {
                        count_binds(&h.body, counts);
                    }
                    if let Some(eb) = else_body {
                        count_binds(eb, counts);
                    }
                    if let Some(fb) = finally_body {
                        count_binds(fb, counts);
                    }
                }
                StmtKind::Match { cases, .. } => {
                    for c in cases {
                        count_binds(&c.body, counts);
                    }
                }
                _ => {}
            }
        }
    }
    count_binds(body, &mut all_binds);
    let mut out = HashSet::new();
    for s in body {
        let StmtKind::LocalFunc(f) = &s.kind else {
            continue;
        };
        if local_skip(f, params, globals, &all_binds) {
            continue;
        }
        let mut escaped = false;
        // Scan the whole function body for uses of this name. The definition itself is not a
        // use; its body is scanned with `own` set so direct self-calls are allowed.
        scan_direct_usage_stmts(body, &f.name, false, false, &mut escaped);
        if !escaped {
            out.insert((s.span.line, s.span.col));
        }
    }
    out
}

fn local_skip(
    f: &Func,
    params: &[Param],
    globals: &[String],
    all_binds: &HashMap<String, usize>,
) -> bool {
    if params.iter().any(|p| p.name == f.name) || globals.iter().any(|g| g == &f.name) {
        return true;
    }
    if all_binds.get(&f.name).copied().unwrap_or(0) != 1 {
        return true;
    }
    false
}

/// Infers a lambda parameter type from its use inside the body.
pub(super) fn infer_param_ty(name: &str, body: &Expr, env: &HashMap<String, Type>) -> Option<Type> {
    match &body.kind {
        ExprKind::Binary { lhs, rhs, .. } => {
            if matches!(&lhs.kind, ExprKind::Var(v) if v == name) {
                return infer_expr_ty(rhs, env);
            }
            if matches!(&rhs.kind, ExprKind::Var(v) if v == name) {
                return infer_expr_ty(lhs, env);
            }
            None
        }
        ExprKind::MethodCall { target, .. } | ExprKind::Field { target, .. } => {
            if matches!(&target.kind, ExprKind::Var(v) if v == name) {
                return Some(Type::Str);
            }
            None
        }
        ExprKind::Index { target, index } => {
            if matches!(&target.kind, ExprKind::Var(v) if v == name) {
                return infer_expr_ty(index, env).map(|t| Type::Array(Box::new(t)));
            }
            None
        }
        ExprKind::Unary { expr, .. } => infer_param_ty(name, expr, env),
        ExprKind::IfExpr {
            then_expr,
            cond,
            else_expr,
        } => infer_param_ty(name, then_expr, env)
            .or_else(|| infer_param_ty(name, cond, env))
            .or_else(|| infer_param_ty(name, else_expr, env)),
        _ => None,
    }
}

/// Conservative local expression type inference for closure return types.
pub(super) fn infer_expr_ty(expr: &Expr, env: &HashMap<String, Type>) -> Option<Type> {
    match &expr.kind {
        ExprKind::Int(_) => Some(Type::Int),
        ExprKind::BigInt(_) => Some(Type::BigInt),
        ExprKind::Float(_) => Some(Type::Float),
        ExprKind::Bool(_) => Some(Type::Bool),
        ExprKind::Str(_) | ExprKind::FString(_) => Some(Type::Str),
        ExprKind::TupleLit(es) => Some(Type::Tuple(
            es.iter()
                .map(|e| infer_expr_ty(e, env).unwrap_or(Type::Int))
                .collect(),
        )),
        ExprKind::Var(n) => env.get(n).cloned(),
        ExprKind::ArrayLit(es) => {
            // Homogeneous literals pin the element type; mixed ones are the adaptive `any` case.
            let mut elem: Option<Type> = None;
            for e in es {
                let t = infer_expr_ty(e, env)?;
                match &elem {
                    None => elem = Some(t),
                    Some(prev) if *prev == t => {}
                    Some(_) => return None,
                }
            }
            elem.map(|t| Type::Array(Box::new(t)))
        }
        ExprKind::SetLit(es) => {
            let first = es.first()?;
            let t = infer_expr_ty(first, env)?;
            if es.iter().all(|e| infer_expr_ty(e, env).as_ref() == Some(&t)) {
                Some(Type::Set(Box::new(t)))
            } else {
                None
            }
        }
        ExprKind::DictLit(ps) => {
            let (k0, v0) = ps.first()?;
            let kt = infer_expr_ty(k0, env)?;
            let vt = infer_expr_ty(v0, env)?;
            let same = ps.iter().all(|(k, v)| {
                infer_expr_ty(k, env).as_ref() == Some(&kt)
                    && infer_expr_ty(v, env).as_ref() == Some(&vt)
            });
            if same {
                Some(Type::Dict(Box::new(kt), Box::new(vt)))
            } else {
                None
            }
        }
        ExprKind::ArrayRepeat { value, .. } => {
            Some(Type::Array(Box::new(infer_expr_ty(value, env)?)))
        }
        ExprKind::Unary { op, expr } => {
            if *op == UnOp::Not {
                Some(Type::Bool)
            } else {
                infer_expr_ty(expr, env)
            }
        }
        ExprKind::Binary { op, lhs, rhs } => match op {
            BinOp::Eq
            | BinOp::Ne
            | BinOp::Lt
            | BinOp::Gt
            | BinOp::Le
            | BinOp::Ge
            | BinOp::In
            | BinOp::NotIn
            | BinOp::And
            | BinOp::Or => Some(Type::Bool),
            BinOp::Div => Some(Type::Float),
            _ => {
                let l = infer_expr_ty(lhs, env);
                let r = infer_expr_ty(rhs, env);
                match (l, r) {
                    (Some(a), Some(b)) if a == b => Some(a),
                    (Some(Type::Float), _) | (_, Some(Type::Float)) => Some(Type::Float),
                    (Some(Type::Int), Some(Type::Int)) => Some(Type::Int),
                    _ => None,
                }
            }
        },
        ExprKind::IfExpr {
            then_expr,
            else_expr,
            ..
        } => match (infer_expr_ty(then_expr, env), infer_expr_ty(else_expr, env)) {
            (Some(a), Some(b)) if a == b => Some(a),
            (Some(Type::Float), _) | (_, Some(Type::Float)) => Some(Type::Float),
            _ => None,
        },
        ExprKind::Index { target, .. } => match infer_expr_ty(target, env)? {
            Type::Array(inner) | Type::Set(inner) => Some(*inner),
            Type::Dict(_, v) => Some(*v),
            Type::Str => Some(Type::Str),
            Type::Any => Some(Type::Any),
            _ => None,
        },
        ExprKind::Slice { target, .. } => infer_expr_ty(target, env),
        ExprKind::CompareChain(_) => Some(Type::Bool),
        ExprKind::PercentFormat { .. } => Some(Type::Str),
        ExprKind::Closure { params, ret, .. } => Some(Type::Fn {
            params: params.clone(),
            ret: Box::new(ret.clone()),
        }),
        ExprKind::CallExpr { callee, .. } => match infer_expr_ty(callee, env)? {
            Type::Fn { ret, .. } => Some(*ret),
            Type::Any => Some(Type::Any),
            _ => None,
        },
        ExprKind::Call { name, .. } => match name.as_str() {
            "len" | "int" | "ord" => Some(Type::Int),
            "str" | "input" | "chr" => Some(Type::Str),
            "float" | "sqrt" => Some(Type::Float),
            "bool" => Some(Type::Bool),
            _ => None,
        },
        ExprKind::MethodCall { method, .. } => match method.as_str() {
            "upper" | "lower" | "strip" | "replace" | "join" => Some(Type::Str),
            "startswith" | "endswith" | "isdigit" | "isalpha" | "isspace" => Some(Type::Bool),
            "find" | "count" | "index" => Some(Type::Int),
            "split" => Some(Type::Array(Box::new(Type::Str))),
            _ => None,
        },
        _ => None,
    }
}

/// `key=` lambdas are inlined by `sort.rs`, so generics rewriting leaves them alone.
pub(super) fn is_sort_key_lambda(expr: &Expr) -> bool {
    matches!(expr.kind, ExprKind::Lambda { .. })
}

/// Unifies a declared parameter type (`list[T]`, `T`, `dict[str, T]`, ...) against a displayed
/// argument type, recording each type parameter's binding.
pub(super) fn unify_param(
    declared: &Type,
    actual: &Type,
    type_params: &[String],
    found: &mut [Option<Type>],
) {
    let bind = |name: &str, ty: &Type, found: &mut [Option<Type>]| {
        if let Some(slot) = type_params.iter().position(|p| p == name) {
            if found[slot].is_none() {
                found[slot] = Some(ty.clone());
            }
        }
    };
    match (declared, actual) {
        (Type::Struct(n), _) => bind(n, actual, found),
        (Type::GenericInst { name, args }, Type::GenericInst { args: act, .. }) => {
            bind(name, actual, found);
            for (d, a) in args.iter().zip(act.iter()) {
                unify_param(d, a, type_params, found);
            }
        }
        (Type::Array(d), Type::Array(a)) => unify_param(d, a, type_params, found),
        (Type::Set(d), Type::Set(a)) => unify_param(d, a, type_params, found),
        (Type::Optional(d), Type::Optional(a)) => unify_param(d, a, type_params, found),
        (
            Type::Result { ok: dok, err: derr },
            Type::Result { ok: aok, err: aerr },
        ) => {
            unify_param(dok, aok, type_params, found);
            unify_param(derr, aerr, type_params, found);
        }
        (Type::Dict(dk, dv), Type::Dict(ak, av)) => {
            unify_param(dk, ak, type_params, found);
            unify_param(dv, av, type_params, found);
        }
        (Type::Tuple(ds), Type::Tuple(as_)) => {
            for (d, a) in ds.iter().zip(as_.iter()) {
                unify_param(d, a, type_params, found);
            }
        }
        // A bare container annotation `list[T]` may also arrive as `Type::Array` on one side.
        (Type::Array(d), Type::GenericInst { name, args }) if name == "list" && args.len() == 1 => {
            unify_param(d, &args[0], type_params, found)
        }
        _ => {}
    }
}
