//! Transparent AoS-to-SoA escape analysis: a variable loses its planar layout when a
//! reference escapes into a call, a store, or a mutation the layout transform cannot
//! see through. Pure AST walks over statements and expressions.
use std::collections::HashSet;

use crate::ast::*;

pub(super) fn root_var_of_expr(expr: &Expr) -> Option<&str> {
    match &expr.kind {
        ExprKind::Var(name) => Some(name),
        ExprKind::Index { target, .. } | ExprKind::Field { target, .. } => root_var_of_expr(target),
        _ => None,
    }
}

pub(super) fn var_escapes_soa(
    stmts: &[Stmt],
    var: &str,
    mutating_methods: &HashSet<String>,
) -> bool {
    for s in stmts {
        if stmt_escapes_soa(s, var, mutating_methods) {
            return true;
        }
    }
    false
}

pub(super) fn stmt_escapes_soa(
    stmt: &Stmt,
    var: &str,
    mutating_methods: &HashSet<String>,
) -> bool {
    match &stmt.kind {
        StmtKind::Let { value, .. } => expr_escapes_soa(value, var, mutating_methods),
        StmtKind::Assign { target, value, .. } => {
            match target {
                AssignTarget::Var(n) if n == var => return true,
                AssignTarget::Index { target: t, index } => {
                    if !matches!(&t.kind, ExprKind::Var(n) if n == var)
                        && expr_escapes_soa(t, var, mutating_methods)
                    {
                        return true;
                    }
                    if expr_escapes_soa(index, var, mutating_methods) {
                        return true;
                    }
                }
                AssignTarget::Slice {
                    target: t,
                    start,
                    stop,
                    step,
                } => {
                    if !matches!(&t.kind, ExprKind::Var(n) if n == var)
                        && expr_escapes_soa(t, var, mutating_methods)
                    {
                        return true;
                    }
                    for b in [start, stop, step].into_iter().flatten() {
                        if expr_escapes_soa(b, var, mutating_methods) {
                            return true;
                        }
                    }
                }
                AssignTarget::Field { target: t, .. } => {
                    if let ExprKind::Index {
                        target: arr,
                        index: idx,
                    } = &t.kind
                    {
                        if !matches!(&arr.kind, ExprKind::Var(n) if n == var)
                            && expr_escapes_soa(arr, var, mutating_methods)
                        {
                            return true;
                        }
                        if expr_escapes_soa(idx, var, mutating_methods) {
                            return true;
                        }
                    } else if expr_escapes_soa(t, var, mutating_methods) {
                        return true;
                    }
                }
                _ => {}
            }
            expr_escapes_soa(value, var, mutating_methods)
        }
        StmtKind::Expr(e) | StmtKind::Return(Some(e)) => expr_escapes_soa(e, var, mutating_methods),
        StmtKind::LocalFunc(_) => false,
        StmtKind::Assert { cond, msg } => {
            expr_escapes_soa(cond, var, mutating_methods)
                || msg
                    .as_ref()
                    .is_some_and(|m| expr_escapes_soa(m, var, mutating_methods))
        }
        // `del x` frees the value and `global x` only names a module constant; neither lets SoA
        // planes escape.
        StmtKind::Del { .. } | StmtKind::Global { .. } => false,
        StmtKind::DelIndex { target, index } => {
            expr_escapes_soa(target, var, mutating_methods)
                || expr_escapes_soa(index, var, mutating_methods)
        }
        StmtKind::Return(None) | StmtKind::Pass | StmtKind::Break | StmtKind::Continue => false,
        StmtKind::If {
            cond,
            then_body,
            else_body,
        } => {
            expr_escapes_soa(cond, var, mutating_methods)
                || var_escapes_soa(then_body, var, mutating_methods)
                || else_body
                    .as_ref()
                    .is_some_and(|b| var_escapes_soa(b, var, mutating_methods))
        }
        StmtKind::While {
            cond,
            body,
            else_body,
        } => {
            expr_escapes_soa(cond, var, mutating_methods)
                || var_escapes_soa(body, var, mutating_methods)
                || else_body
                    .as_deref()
                    .is_some_and(|eb| var_escapes_soa(eb, var, mutating_methods))
        }
        StmtKind::For {
            start,
            end,
            step,
            body,
            else_body,
            ..
        } => {
            expr_escapes_soa(start, var, mutating_methods)
                || expr_escapes_soa(end, var, mutating_methods)
                || step
                    .as_ref()
                    .is_some_and(|se| expr_escapes_soa(se, var, mutating_methods))
                || var_escapes_soa(body, var, mutating_methods)
                || else_body
                    .as_ref()
                    .is_some_and(|b| var_escapes_soa(b, var, mutating_methods))
        }
        StmtKind::ForEach {
            iter,
            body,
            else_body,
            ..
        } => {
            let direct = matches!(&iter.kind, ExprKind::Var(n) if n == var);
            (!direct && expr_escapes_soa(iter, var, mutating_methods))
                || var_escapes_soa(body, var, mutating_methods)
                || else_body
                    .as_ref()
                    .is_some_and(|b| var_escapes_soa(b, var, mutating_methods))
        }
        StmtKind::ForEnumerate {
            iter, start, body, ..
        } => {
            let direct = matches!(&iter.kind, ExprKind::Var(n) if n == var);
            (!direct && expr_escapes_soa(iter, var, mutating_methods))
                || start
                    .as_ref()
                    .is_some_and(|st| expr_escapes_soa(st, var, mutating_methods))
                || var_escapes_soa(body, var, mutating_methods)
        }
        StmtKind::ForDictItems { dict, body, .. } => {
            expr_escapes_soa(dict, var, mutating_methods)
                || var_escapes_soa(body, var, mutating_methods)
        }
        StmtKind::TupleAssign { targets, value } => {
            targets.iter().any(|t| t == var) || expr_escapes_soa(value, var, mutating_methods)
        }
        StmtKind::Match { subject, cases } => {
            expr_escapes_soa(subject, var, mutating_methods)
                || cases.iter().any(|c| {
                    c.guard
                        .as_ref()
                        .is_some_and(|g| expr_escapes_soa(g, var, mutating_methods))
                        || var_escapes_soa(&c.body, var, mutating_methods)
                })
        }
        StmtKind::ForZip { iters, body, .. } => {
            iters
                .iter()
                .any(|i| expr_escapes_soa(i, var, mutating_methods))
                || var_escapes_soa(body, var, mutating_methods)
        }
        StmtKind::ForTupleUnpack { iter, body, .. } => {
            let direct = matches!(&iter.kind, ExprKind::Var(n) if n == var);
            (!direct && expr_escapes_soa(iter, var, mutating_methods))
                || var_escapes_soa(body, var, mutating_methods)
        }
        StmtKind::Region { body } => var_escapes_soa(body, var, mutating_methods),
        StmtKind::Try {
            body,
            handlers,
            else_body,
            finally_body,
        } => {
            var_escapes_soa(body, var, mutating_methods)
                || handlers
                    .iter()
                    .any(|h| var_escapes_soa(&h.body, var, mutating_methods))
                || else_body
                    .as_ref()
                    .is_some_and(|b| var_escapes_soa(b, var, mutating_methods))
                || finally_body
                    .as_ref()
                    .is_some_and(|b| var_escapes_soa(b, var, mutating_methods))
        }
        StmtKind::Raise { exc } => exc
            .as_ref()
            .is_some_and(|e| expr_escapes_soa(e, var, mutating_methods)),
    }
}

pub(super) fn expr_escapes_soa(
    expr: &Expr,
    var: &str,
    mutating_methods: &HashSet<String>,
) -> bool {
    match &expr.kind {
        ExprKind::Var(n) => n == var,
        ExprKind::Try { expr } => expr_escapes_soa(expr, var, mutating_methods),
        ExprKind::CompareChain(operands) => operands
            .iter()
            .any(|(e, _)| expr_escapes_soa(e, var, mutating_methods)),
        ExprKind::PercentFormat { args, .. } => expr_escapes_soa(args, var, mutating_methods),
        ExprKind::Index { target, index } => {
            let direct = matches!(&target.kind, ExprKind::Var(n) if n == var);
            (!direct && expr_escapes_soa(target, var, mutating_methods))
                || expr_escapes_soa(index, var, mutating_methods)
        }
        ExprKind::Slice {
            target,
            start,
            stop,
            step,
        } => {
            expr_escapes_soa(target, var, mutating_methods)
                || start
                    .as_ref()
                    .is_some_and(|e| expr_escapes_soa(e, var, mutating_methods))
                || stop
                    .as_ref()
                    .is_some_and(|e| expr_escapes_soa(e, var, mutating_methods))
                || step
                    .as_ref()
                    .is_some_and(|e| expr_escapes_soa(e, var, mutating_methods))
        }
        ExprKind::Field { target, .. } => expr_escapes_soa(target, var, mutating_methods),
        ExprKind::MethodCall {
            target,
            method,
            args,
        } => {
            if matches!(&target.kind, ExprKind::Index { target: arr, .. } if matches!(&arr.kind, ExprKind::Var(n) if n == var))
                && mutating_methods.contains(method)
            {
                return true;
            }
            expr_escapes_soa(target, var, mutating_methods)
                || args
                    .iter()
                    .any(|a| expr_escapes_soa(a, var, mutating_methods))
        }
        ExprKind::Call { name, args } => {
            if name == "len"
                && args.len() == 1
                && matches!(&args[0].kind, ExprKind::Var(n) if n == var)
            {
                return false;
            }
            args.iter()
                .any(|a| expr_escapes_soa(a, var, mutating_methods))
        }
        ExprKind::CallKw {
            pos_args, kw_args, ..
        } => {
            pos_args
                .iter()
                .any(|a| expr_escapes_soa(a, var, mutating_methods))
                || kw_args
                    .iter()
                    .any(|(_, v, _)| expr_escapes_soa(v, var, mutating_methods))
        }
        ExprKind::FString(parts) => parts.iter().any(|p| match p {
            FStrPart::Lit(_) => false,
            FStrPart::Expr(e) => expr_escapes_soa(e, var, mutating_methods),
            FStrPart::Formatted { expr: e, spec, .. } => {
                expr_escapes_soa(e, var, mutating_methods)
                    || spec.as_ref().is_some_and(|parts| {
                        parts.iter().any(|sp| match sp {
                            FStrSpecPart::Lit(_) => false,
                            FStrSpecPart::Expr(se) => expr_escapes_soa(se, var, mutating_methods),
                        })
                    })
            }
        }),
        ExprKind::IfExpr {
            then_expr,
            cond,
            else_expr,
        } => {
            expr_escapes_soa(then_expr, var, mutating_methods)
                || expr_escapes_soa(cond, var, mutating_methods)
                || expr_escapes_soa(else_expr, var, mutating_methods)
        }
        ExprKind::Unary { expr: inner, .. } => expr_escapes_soa(inner, var, mutating_methods),
        ExprKind::Binary { lhs, rhs, .. } => {
            expr_escapes_soa(lhs, var, mutating_methods)
                || expr_escapes_soa(rhs, var, mutating_methods)
        }
        ExprKind::ArrayLit(es) | ExprKind::SetLit(es) | ExprKind::TupleLit(es) => es
            .iter()
            .any(|e| expr_escapes_soa(e, var, mutating_methods)),
        ExprKind::DictLit(pairs) => pairs.iter().any(|(k, v)| {
            expr_escapes_soa(k, var, mutating_methods)
                || expr_escapes_soa(v, var, mutating_methods)
        }),
        ExprKind::ArrayRepeat { value, count, .. } => {
            expr_escapes_soa(value, var, mutating_methods)
                || expr_escapes_soa(count, var, mutating_methods)
        }
        ExprKind::ListComp { elt, clauses } => {
            expr_escapes_soa(elt, var, mutating_methods)
                || clauses
                    .iter()
                    .any(|c| comp_clause_escapes_soa(c, var, mutating_methods))
        }
        ExprKind::SetComp { elt, clauses } | ExprKind::GenExpr { elt, clauses } => {
            expr_escapes_soa(elt, var, mutating_methods)
                || clauses
                    .iter()
                    .any(|c| comp_clause_escapes_soa(c, var, mutating_methods))
        }
        ExprKind::DictComp { key, val, clauses } => {
            expr_escapes_soa(key, var, mutating_methods)
                || expr_escapes_soa(val, var, mutating_methods)
                || clauses
                    .iter()
                    .any(|c| comp_clause_escapes_soa(c, var, mutating_methods))
        }
        ExprKind::Lambda { params, body } => {
            if params.iter().any(|p| p.name == var) {
                return false;
            }
            expr_escapes_soa(body, var, mutating_methods)
        }
        ExprKind::Closure { captures, .. } => captures
            .iter()
            .any(|c| expr_escapes_soa(c, var, mutating_methods)),
        ExprKind::Starred(inner) => expr_escapes_soa(inner, var, mutating_methods),
        ExprKind::MethodCallKw {
            target,
            pos_args,
            kw_args,
            ..
        } => {
            expr_escapes_soa(target, var, mutating_methods)
                || pos_args
                    .iter()
                    .any(|a| expr_escapes_soa(a, var, mutating_methods))
                || kw_args
                    .iter()
                    .any(|(_, v, _)| expr_escapes_soa(v, var, mutating_methods))
        }
        ExprKind::CallGeneric {
            pos_args, kw_args, ..
        } => {
            pos_args
                .iter()
                .any(|a| expr_escapes_soa(a, var, mutating_methods))
                || kw_args
                    .iter()
                    .any(|(_, v, _)| expr_escapes_soa(v, var, mutating_methods))
        }
        ExprKind::CallExpr { callee, args } => {
            expr_escapes_soa(callee, var, mutating_methods)
                || args
                    .iter()
                    .any(|a| expr_escapes_soa(a, var, mutating_methods))
        }
        ExprKind::Int(_)
        | ExprKind::BigInt(_)
        | ExprKind::Float(_)
        | ExprKind::Bool(_)
        | ExprKind::NoneLit
        | ExprKind::Str(_) => false,
    }
}

pub(super) fn comp_clause_escapes_soa(
    clause: &CompClause,
    var: &str,
    mutating_methods: &HashSet<String>,
) -> bool {
    let shadows = clause.vars.iter().any(|v| v == var);
    expr_escapes_soa(&clause.iter, var, mutating_methods)
        || (!shadows
            && clause
                .conds
                .iter()
                .any(|c| expr_escapes_soa(c, var, mutating_methods)))
}

