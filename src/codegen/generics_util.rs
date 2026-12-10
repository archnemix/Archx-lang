//! Pure helpers for the monomorphizer: type substitution, free-variable analysis, and
//! closure-parameter inference. The `Monomorphizer` pass itself lives in `generics.rs`.
use std::collections::HashMap;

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
        Type::Tuple(items) => Type::Tuple(items.iter().map(|t| subst_ty(t, subst)).collect()),
        Type::Dict(k, v) => Type::Dict(Box::new(subst_ty(k, subst)), Box::new(subst_ty(v, subst))),
        Type::Set(inner) => Type::Set(Box::new(subst_ty(inner, subst))),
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
        ExprKind::Var(n) => {
            if !out.contains(n) {
                out.push(n.clone());
            }
        }
        ExprKind::FString(ps) => {
            for p in ps {
                if let FStrPart::Expr(e) = p {
                    collect_free(e, out);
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
        ExprKind::ArrayRepeat { value, count } => {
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
        ExprKind::Call { args, .. } => {
            for a in args {
                collect_free(a, out);
            }
        }
        ExprKind::CallKw {
            pos_args, kw_args, ..
        } => {
            for a in pos_args {
                collect_free(a, out);
            }
            for (_, v, _) in kw_args {
                collect_free(v, out);
            }
        }
        ExprKind::CallGeneric {
            pos_args, kw_args, ..
        } => {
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
