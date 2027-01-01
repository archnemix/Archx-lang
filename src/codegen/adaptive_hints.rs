//! Adaptive dual-mode type specialization (`Tier 1` static native vs `Tier 2`
//! `%ArchxAny`): walks every assignment in a function and marks variables whose type
//! stays compatible so codegen can keep them native. Uses the quick inferencer in
//! `infer.rs`.
use std::collections::{HashMap, HashSet};

use crate::ast::*;

use super::analysis::AdaptiveHints;
use super::infer::*;
use super::*;

pub(super) fn compute_adaptive_hints(
    params: &[Param],
    stmts: &[Stmt],
    structs: &HashMap<String, Vec<Param>>,
    enums: &HashMap<String, EnumInfo>,
    sigs: &HashMap<String, FuncSig>,
) -> AdaptiveHints {
    let mut env: HashMap<String, Type> = enums
        .keys()
        .map(|ename| (ename.clone(), Type::Enum(ename.clone())))
        .collect();
    for p in params {
        env.insert(p.name.clone(), p.ty.clone());
    }
    // AX-049: top-level functions are first-class values; knowing their Fn[...] signature lets
    // the adaptive engine keep a homogeneous function variable static or promote a variable
    // reassigned across incompatible function signatures to `any`.
    for (name, sig) in sigs {
        env.insert(
            name.clone(),
            Type::Fn {
                params: sig.params.clone(),
                ret: Box::new(sig.ret.clone().unwrap_or(Type::Void)),
            },
        );
    }
    let mut explicitly_typed: HashSet<String> = params.iter().map(|p| p.name.clone()).collect();
    let mut dynamic_vars: HashSet<String> = HashSet::new();

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum EmptyKind {
        List,
        Dict,
        Set,
    }
    let mut empty_inits: HashMap<String, EmptyKind> = HashMap::new();
    let mut list_elems: HashMap<String, Vec<Type>> = HashMap::new();
    let mut dict_keys: HashMap<String, Vec<Type>> = HashMap::new();
    let mut dict_vals: HashMap<String, Vec<Type>> = HashMap::new();
    let mut set_elems: HashMap<String, Vec<Type>> = HashMap::new();

/// Type inference for a value stored into an initially empty container. `**` and `<<` can widen
/// a compat `int` to `BigInt` at runtime even when both operands are typed `int`; keeping the
/// container dynamic avoids specializing it to `int` and then failing to store the big value.
fn infer_container_type(
    expr: &Expr,
    env: &HashMap<String, Type>,
    structs: &HashMap<String, Vec<Param>>,
    sigs: &HashMap<String, FuncSig>,
) -> Type {
    let inferred = quick_infer(expr, env, structs, sigs);
    if matches!(&expr.kind, ExprKind::Binary { op: BinOp::Pow | BinOp::Shl, .. })
        && matches!(inferred, Some(Type::Int) | Some(Type::BigInt))
    {
        return Type::Any;
    }
    inferred.unwrap_or(Type::Any)
}

    #[allow(clippy::too_many_arguments)]
    fn walk(
        stmts: &[Stmt],
        env: &mut HashMap<String, Type>,
        explicitly_typed: &mut HashSet<String>,
        dynamic_vars: &mut HashSet<String>,
        empty_inits: &mut HashMap<String, EmptyKind>,
        list_elems: &mut HashMap<String, Vec<Type>>,
        dict_keys: &mut HashMap<String, Vec<Type>>,
        dict_vals: &mut HashMap<String, Vec<Type>>,
        set_elems: &mut HashMap<String, Vec<Type>>,
        structs: &HashMap<String, Vec<Param>>,
        sigs: &HashMap<String, FuncSig>,
    ) {
        for s in stmts {
            match &s.kind {
                StmtKind::Let { name, ty, value } => {
                    walk_expr_hints(value, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                    if let Some(decl_t) = ty {
                        explicitly_typed.insert(name.clone());
                        env.insert(name.clone(), decl_t.clone());
                    } else {
                        record_var_assign(name, value, env, explicitly_typed, dynamic_vars, empty_inits, structs, sigs);
                    }
                }
                StmtKind::Assign { target, op, value } => {
                    walk_expr_hints(value, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                    match target {
                        AssignTarget::Var(name) => {
                            if op.is_none() {
                                record_var_assign(
                                    name,
                                    value,
                                    env,
                                    explicitly_typed,
                                    dynamic_vars,
                                    empty_inits,
                                    structs,
                                    sigs,
                                );
                            }
                        }
                        AssignTarget::Index { target: t, index } => {
                            walk_expr_hints(t, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                            walk_expr_hints(index, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                            if let ExprKind::Var(cname) = &t.kind {
                                if empty_inits.get(cname) == Some(&EmptyKind::Dict) {
                                    let kt = infer_container_type(index, env, structs, sigs);
                                    let vt = infer_container_type(value, env, structs, sigs);
                                    dict_keys.entry(cname.clone()).or_default().push(kt);
                                    dict_vals.entry(cname.clone()).or_default().push(vt);
                                }
                            }
                        }
                        AssignTarget::Field { target: t, .. } => {
                            walk_expr_hints(t, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                        }
                        AssignTarget::Slice {
                            target: t,
                            start,
                            stop,
                            step,
                        } => {
                            walk_expr_hints(t, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                            for b in [start, stop, step].into_iter().flatten() {
                                walk_expr_hints(b, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                            }
                        }
                    }
                }
                StmtKind::Expr(e) | StmtKind::Return(Some(e)) => {
                    walk_expr_hints(e, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                }
                StmtKind::Assert { cond, msg } => {
                    walk_expr_hints(cond, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                    if let Some(m) = msg {
                        walk_expr_hints(m, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                    }
                }
                StmtKind::LocalFunc(func) => {
                    let fn_ty = Type::Fn {
                        params: func.params.iter().map(|p| p.ty.clone()).collect(),
                        ret: Box::new(func.ret.clone().unwrap_or(Type::Void)),
                    };
                    env.insert(func.name.clone(), fn_ty);
                }
                StmtKind::Del { name } => {
                    env.remove(name);
                    list_elems.remove(name);
                    dict_keys.remove(name);
                    dict_vals.remove(name);
                    set_elems.remove(name);
                }
                StmtKind::DelIndex { target, index } => {
                    walk_expr_hints(target, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                    walk_expr_hints(index, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                }
                // `global` names bind to module constants that carry their own literal type.
                StmtKind::Global { names } => {
                    for name in names {
                        env.remove(name);
                        list_elems.remove(name);
                        dict_keys.remove(name);
                        dict_vals.remove(name);
                        set_elems.remove(name);
                    }
                }
                StmtKind::If {
                    cond,
                    then_body,
                    else_body,
                } => {
                    walk_expr_hints(cond, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                    walk(then_body, env, explicitly_typed, dynamic_vars, empty_inits, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                    if let Some(eb) = else_body {
                        walk(eb, env, explicitly_typed, dynamic_vars, empty_inits, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                    }
                }
                StmtKind::While {
                    cond,
                    body,
                    else_body,
                } => {
                    walk_expr_hints(cond, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                    walk(body, env, explicitly_typed, dynamic_vars, empty_inits, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                    if let Some(eb) = else_body {
                        walk(eb, env, explicitly_typed, dynamic_vars, empty_inits, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                    }
                }
                StmtKind::For {
                    var,
                    start,
                    end,
                    step,
                    body,
                    ..
                } => {
                    walk_expr_hints(start, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                    walk_expr_hints(end, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                    if let Some(se) = step {
                        walk_expr_hints(se, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                    }
                    env.insert(var.clone(), Type::Int);
                    walk(body, env, explicitly_typed, dynamic_vars, empty_inits, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                }
                StmtKind::ForEach { var, iter, body, .. } => {
                    walk_expr_hints(iter, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                    let et = match quick_infer(iter, env, structs, sigs) {
                        Some(Type::Array(inner)) | Some(Type::Set(inner)) => *inner,
                        Some(Type::Dict(k, _)) => *k,
                        Some(Type::Str) => Type::Str,
                        _ => Type::Any,
                    };
                    env.insert(var.clone(), et);
                    walk(body, env, explicitly_typed, dynamic_vars, empty_inits, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                }
                StmtKind::ForEnumerate {
                    idx_var,
                    elem_var,
                    iter,
                    start,
                    body,
                    else_body,
                } => {
                    walk_expr_hints(iter, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                    if let Some(st) = start {
                        walk_expr_hints(st, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                    }
                    let et = match quick_infer(iter, env, structs, sigs) {
                        Some(Type::Array(inner)) => *inner,
                        Some(Type::Str) => Type::Str,
                        _ => Type::Any,
                    };
                    env.insert(idx_var.clone(), Type::Int);
                    env.insert(elem_var.clone(), et);
                    walk(body, env, explicitly_typed, dynamic_vars, empty_inits, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                    if let Some(eb) = else_body {
                        walk(eb, env, explicitly_typed, dynamic_vars, empty_inits, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                    }
                }
                StmtKind::ForDictItems {
                    key_var,
                    val_var,
                    dict,
                    body,
                    else_body,
                } => {
                    walk_expr_hints(dict, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                    let (kt, vt) = match quick_infer(dict, env, structs, sigs) {
                        Some(Type::Dict(k, v)) => (*k, *v),
                        Some(Type::Array(inner)) => match *inner {
                            Type::Tuple(mut ts) if ts.len() == 2 => {
                                let b = ts.pop().unwrap();
                                let a = ts.pop().unwrap();
                                (a, b)
                            }
                            _ => (Type::Any, Type::Any),
                        },
                        _ => (Type::Any, Type::Any),
                    };
                    env.insert(key_var.clone(), kt);
                    env.insert(val_var.clone(), vt);
                    walk(body, env, explicitly_typed, dynamic_vars, empty_inits, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                    if let Some(eb) = else_body {
                        walk(eb, env, explicitly_typed, dynamic_vars, empty_inits, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                    }
                }
                StmtKind::TupleAssign { targets, value } => {
                    walk_expr_hints(value, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                    let elem_tys: Vec<Type> = match quick_infer(value, env, structs, sigs) {
                        Some(Type::Tuple(ts)) if ts.len() == targets.len() => ts,
                        _ => vec![Type::Any; targets.len()],
                    };
                    for (tname, et) in targets.iter().zip(elem_tys) {
                        if explicitly_typed.contains(tname) {
                            continue;
                        }
                        if et == Type::Any {
                            dynamic_vars.insert(tname.clone());
                            env.insert(tname.clone(), Type::Any);
                        } else if let Some(prev) = env.get(tname).cloned() {
                            if prev != et && !compatible_assign(&prev, &et) {
                                dynamic_vars.insert(tname.clone());
                                env.insert(tname.clone(), Type::Any);
                            }
                        } else {
                            env.insert(tname.clone(), et);
                        }
                    }
                }
                StmtKind::Match { subject, cases } => {
                    walk_expr_hints(subject, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                    for c in cases {
                        if let Some(g) = &c.guard {
                            walk_expr_hints(g, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                        }
                        walk(&c.body, env, explicitly_typed, dynamic_vars, empty_inits, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                    }
                }
                StmtKind::ForZip {
                    vars,
                    iters,
                    body,
                    else_body,
                } => {
                    for it in iters {
                        walk_expr_hints(it, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                    }
                    let elem_ty = |it: &Expr, env: &HashMap<String, Type>| match quick_infer(it, env, structs, sigs) {
                        Some(Type::Array(inner)) | Some(Type::Set(inner)) => *inner,
                        Some(Type::Str) => Type::Str,
                        _ => Type::Any,
                    };
                    for (v, it) in vars.iter().zip(iters.iter()) {
                        let et = elem_ty(it, env);
                        env.insert(v.clone(), et);
                    }
                    walk(body, env, explicitly_typed, dynamic_vars, empty_inits, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                    if let Some(eb) = else_body {
                        walk(eb, env, explicitly_typed, dynamic_vars, empty_inits, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                    }
                }
                StmtKind::ForTupleUnpack {
                    vars,
                    iter,
                    body,
                    else_body,
                } => {
                    walk_expr_hints(iter, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                    let elem_tys: Vec<Type> = match quick_infer(iter, env, structs, sigs) {
                        Some(Type::Array(inner)) => match *inner {
                            Type::Tuple(ts) if ts.len() == vars.len() => ts,
                            other => vec![other; vars.len()],
                        },
                        Some(Type::Str) => vec![Type::Str; vars.len()],
                        _ => vec![Type::Any; vars.len()],
                    };
                    for (v, et) in vars.iter().zip(elem_tys) {
                        if !explicitly_typed.contains(v) && et != Type::Any {
                            env.insert(v.clone(), et);
                        } else {
                            env.insert(v.clone(), Type::Any);
                        }
                    }
                    walk(body, env, explicitly_typed, dynamic_vars, empty_inits, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                    if let Some(eb) = else_body {
                        walk(eb, env, explicitly_typed, dynamic_vars, empty_inits, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                    }
                }
                StmtKind::Region { body } => {
                    walk(body, env, explicitly_typed, dynamic_vars, empty_inits, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                }
                StmtKind::Raise { exc } => {
                    if let Some(e) = exc {
                        walk_expr_hints(e, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                    }
                }
                StmtKind::Try {
                    body,
                    handlers,
                    else_body,
                    finally_body,
                } => {
                    walk(body, env, explicitly_typed, dynamic_vars, empty_inits, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                    for h in handlers {
                        let saved = h
                            .name
                            .as_ref()
                            .and_then(|n| env.insert(n.clone(), Type::Any));
                        walk(&h.body, env, explicitly_typed, dynamic_vars, empty_inits, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                        if let Some(n) = &h.name {
                            match saved {
                                Some(prev) => {
                                    env.insert(n.clone(), prev);
                                }
                                None => {
                                    env.remove(n);
                                }
                            }
                        }
                    }
                    if let Some(eb) = else_body {
                        walk(eb, env, explicitly_typed, dynamic_vars, empty_inits, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                    }
                    if let Some(fb) = finally_body {
                        walk(fb, env, explicitly_typed, dynamic_vars, empty_inits, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                    }
                }
                StmtKind::Return(None) | StmtKind::Pass | StmtKind::Break | StmtKind::Continue => {}
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn record_var_assign(
        name: &str,
        value: &Expr,
        env: &mut HashMap<String, Type>,
        explicitly_typed: &HashSet<String>,
        dynamic_vars: &mut HashSet<String>,
        empty_inits: &mut HashMap<String, EmptyKind>,
        structs: &HashMap<String, Vec<Param>>,
        sigs: &HashMap<String, FuncSig>,
    ) {
        if explicitly_typed.contains(name) {
            return;
        }
        if matches!(&value.kind, ExprKind::NoneLit) {
            if matches!(env.get(name), Some(Type::Optional(_))) {
                return;
            }
            dynamic_vars.insert(name.to_string());
            env.insert(name.to_string(), Type::Any);
            empty_inits.remove(name);
            return;
        }
        if !env.contains_key(name) {
            match &value.kind {
                ExprKind::ArrayLit(es) if es.is_empty() => {
                    empty_inits.insert(name.to_string(), EmptyKind::List);
                }
                ExprKind::DictLit(ps) if ps.is_empty() => {
                    empty_inits.insert(name.to_string(), EmptyKind::Dict);
                }
                ExprKind::Call { name: fn_name, args } if args.is_empty() => match fn_name.as_str()
                {
                    "list" => {
                        empty_inits.insert(name.to_string(), EmptyKind::List);
                    }
                    "dict" => {
                        empty_inits.insert(name.to_string(), EmptyKind::Dict);
                    }
                    "set" => {
                        empty_inits.insert(name.to_string(), EmptyKind::Set);
                    }
                    _ => {}
                },
                _ => {}
            }
        } else {
            empty_inits.remove(name);
        }

        if let Some(new_t) = quick_infer(value, env, structs, sigs) {
            if new_t == Type::Any {
                dynamic_vars.insert(name.to_string());
                env.insert(name.to_string(), Type::Any);
                return;
            }
            if let Some(prev_t) = env.get(name).cloned() {
                if prev_t != new_t && !compatible_assign(&prev_t, &new_t) {
                    dynamic_vars.insert(name.to_string());
                    env.insert(name.to_string(), Type::Any);
                }
            } else {
                env.insert(name.to_string(), new_t);
            }
        }
    }

    fn compatible_assign(prev: &Type, next: &Type) -> bool {
        matches!(
            (prev, next),
            (Type::Array(x), Type::Array(_)) if **x == Type::Any
        ) || matches!(
            (prev, next),
            (Type::Dict(k, v), Type::Dict(_, _)) if **k == Type::Any && **v == Type::Any
        ) || matches!(
            (prev, next),
            (Type::Optional(inner), rhs) if **inner == *rhs
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn walk_expr_hints(
        expr: &Expr,
        env: &HashMap<String, Type>,
        list_elems: &mut HashMap<String, Vec<Type>>,
        dict_keys: &mut HashMap<String, Vec<Type>>,
        dict_vals: &mut HashMap<String, Vec<Type>>,
        set_elems: &mut HashMap<String, Vec<Type>>,
        structs: &HashMap<String, Vec<Param>>,
        sigs: &HashMap<String, FuncSig>,
    ) {
        match &expr.kind {
            ExprKind::Call { name, args } => {
                if name == "push" && args.len() == 2 {
                    if let ExprKind::Var(vname) = &args[0].kind {
                        let et = quick_infer(&args[1], env, structs, sigs).unwrap_or(Type::Any);
                        list_elems.entry(vname.clone()).or_default().push(et);
                    }
                }
                for a in args {
                    walk_expr_hints(a, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                }
            }
            ExprKind::CallKw { pos_args, kw_args, .. } => {
                for a in pos_args {
                    walk_expr_hints(a, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                }
                for (_, v, _) in kw_args {
                    walk_expr_hints(v, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                }
            }
            ExprKind::MethodCall { target, method, args } => {
                if let ExprKind::Var(vname) = &target.kind {
                    match (method.as_str(), args.len()) {
                        ("append", 1) => {
                            let et = quick_infer(&args[0], env, structs, sigs).unwrap_or(Type::Any);
                            list_elems.entry(vname.clone()).or_default().push(et);
                        }
                        ("add", 1) | ("discard", 1) | ("remove", 1) => {
                            let et = infer_container_type(&args[0], env, structs, sigs);
                            set_elems.entry(vname.clone()).or_default().push(et);
                        }
                        ("get", 1) => {
                            let kt = infer_container_type(&args[0], env, structs, sigs);
                            dict_keys.entry(vname.clone()).or_default().push(kt);
                        }
                        ("get", 2) => {
                            let kt = infer_container_type(&args[0], env, structs, sigs);
                            let vt = infer_container_type(&args[1], env, structs, sigs);
                            dict_keys.entry(vname.clone()).or_default().push(kt);
                            dict_vals.entry(vname.clone()).or_default().push(vt);
                        }
                        _ => {}
                    }
                }
                walk_expr_hints(target, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                for a in args {
                    walk_expr_hints(a, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                }
            }
            ExprKind::Index { target, index } => {
                if let ExprKind::Var(vname) = &target.kind {
                    let kt = quick_infer(index, env, structs, sigs).unwrap_or(Type::Any);
                    dict_keys.entry(vname.clone()).or_default().push(kt);
                }
                walk_expr_hints(target, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                walk_expr_hints(index, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
            }
            ExprKind::Slice { target, start, stop, step } => {
                walk_expr_hints(target, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                if let Some(s) = start {
                    walk_expr_hints(s, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                }
                if let Some(e) = stop {
                    walk_expr_hints(e, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                }
                if let Some(st) = step {
                    walk_expr_hints(st, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                }
            }
            ExprKind::Binary { op, lhs, rhs } => {
                if matches!(op, BinOp::In | BinOp::NotIn) {
                    if let ExprKind::Var(vname) = &rhs.kind {
                        let kt = quick_infer(lhs, env, structs, sigs).unwrap_or(Type::Any);
                        dict_keys.entry(vname.clone()).or_default().push(kt.clone());
                        set_elems.entry(vname.clone()).or_default().push(kt);
                    }
                }
                walk_expr_hints(lhs, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                walk_expr_hints(rhs, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
            }
            ExprKind::Unary { expr: inner, .. } | ExprKind::Field { target: inner, .. } => {
                walk_expr_hints(inner, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
            }
            ExprKind::IfExpr { then_expr, cond, else_expr } => {
                walk_expr_hints(then_expr, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                walk_expr_hints(cond, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                walk_expr_hints(else_expr, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
            }
            ExprKind::FString(parts) => {
                for p in parts {
                    if let FStrPart::Expr(e) | FStrPart::Formatted { expr: e, .. } = p {
                        walk_expr_hints(e, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                        if let FStrPart::Formatted { spec: Some(parts), .. } = p {
                            for sp in parts {
                                if let FStrSpecPart::Expr(e) = sp {
                                    walk_expr_hints(e, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                                }
                            }
                        }
                    }
                }
            }
            ExprKind::ArrayLit(es) | ExprKind::SetLit(es) | ExprKind::TupleLit(es) => {
                for e in es {
                    walk_expr_hints(e, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                }
            }
            ExprKind::DictLit(ps) => {
                for (k, v) in ps {
                    walk_expr_hints(k, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                    walk_expr_hints(v, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                }
            }
            ExprKind::ArrayRepeat { value, count, .. } => {
                walk_expr_hints(value, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                walk_expr_hints(count, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
            }
            ExprKind::MethodCallKw { target, method, pos_args, kw_args } => {
                let all_args: Vec<&Expr> = pos_args.iter().collect();
                if let ExprKind::Var(vname) = &target.kind {
                    match (method.as_str(), all_args.len()) {
                        ("extend", 1) => {
                            if let Some(Type::Array(inner)) = quick_infer(all_args[0], env, structs, sigs) {
                                list_elems.entry(vname.clone()).or_default().push(*inner);
                            }
                        }
                        ("append", 1) | ("insert", 2) => {
                            let e = if method == "append" { all_args[0] } else { all_args[1] };
                            let et = quick_infer(e, env, structs, sigs).unwrap_or(Type::Any);
                            list_elems.entry(vname.clone()).or_default().push(et);
                        }
                        _ => {}
                    }
                }
                walk_expr_hints(target, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                for a in pos_args {
                    walk_expr_hints(a, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                }
                for (_, v, _) in kw_args {
                    walk_expr_hints(v, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                }
            }
            ExprKind::CallGeneric { pos_args, kw_args, .. } => {
                for a in pos_args {
                    walk_expr_hints(a, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                }
                for (_, v, _) in kw_args {
                    walk_expr_hints(v, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                }
            }
            ExprKind::CallExpr { callee, args } => {
                walk_expr_hints(callee, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                for a in args {
                    walk_expr_hints(a, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                }
            }
            ExprKind::ListComp { elt, clauses }
            | ExprKind::SetComp { elt, clauses }
            | ExprKind::GenExpr { elt, clauses } => {
                walk_comp_clause_hints(clauses, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                walk_expr_hints(elt, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
            }
            ExprKind::DictComp { key, val, clauses } => {
                walk_comp_clause_hints(clauses, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                walk_expr_hints(key, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
                walk_expr_hints(val, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
            }
            ExprKind::Lambda { body, .. } => {
                walk_expr_hints(body, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
            }
            _ => {}
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn walk_comp_clause_hints(
        clauses: &[CompClause],
        env: &HashMap<String, Type>,
        list_elems: &mut HashMap<String, Vec<Type>>,
        dict_keys: &mut HashMap<String, Vec<Type>>,
        dict_vals: &mut HashMap<String, Vec<Type>>,
        set_elems: &mut HashMap<String, Vec<Type>>,
        structs: &HashMap<String, Vec<Param>>,
        sigs: &HashMap<String, FuncSig>,
    ) {
        for c in clauses {
            walk_expr_hints(&c.iter, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
            for cond in &c.conds {
                walk_expr_hints(cond, env, list_elems, dict_keys, dict_vals, set_elems, structs, sigs);
            }
        }
    }

    walk(
        stmts,
        &mut env,
        &mut explicitly_typed,
        &mut dynamic_vars,
        &mut empty_inits,
        &mut list_elems,
        &mut dict_keys,
        &mut dict_vals,
        &mut set_elems,
        structs,
        sigs,
    );

    let mut specialized_containers = HashMap::new();
    for (name, kind) in empty_inits {
        if dynamic_vars.contains(&name) {
            continue;
        }
        match kind {
            EmptyKind::List => {
                let elem = unify_types(list_elems.get(&name).map_or(&[], Vec::as_slice));
                specialized_containers.insert(name, Type::Array(Box::new(elem)));
            }
            EmptyKind::Dict => {
                let mut k = unify_types(dict_keys.get(&name).map_or(&[], Vec::as_slice));
                if !k.is_hashable_key() {
                    k = Type::Any;
                }
                let v = unify_types(dict_vals.get(&name).map_or(&[], Vec::as_slice));
                specialized_containers.insert(name, Type::Dict(Box::new(k), Box::new(v)));
            }
            EmptyKind::Set => {
                let mut e = unify_types(set_elems.get(&name).map_or(&[], Vec::as_slice));
                if !e.is_hashable_key() {
                    e = Type::Any;
                }
                specialized_containers.insert(name, Type::Set(Box::new(e)));
            }
        }
    }

    AdaptiveHints {
        dynamic_vars,
        specialized_containers,
    }
}

/// A8: variables bound as `int` before a loop and augmented with a `float` right-hand side
/// inside the loop cannot use a fixed `i64` slot — the binding must widen per iteration.
/// Returning these names lets adaptive typing give them a `%ArchxAny` slot from the start, so
/// `s = 0; for x in [1.5, 2.5]: s += x` accumulates in `float` exactly like CPython.
pub(super) fn loop_float_promote_vars(stmts: &[Stmt]) -> HashSet<String> {
    fn simple_ty(e: &Expr) -> Option<Type> {
        match &e.kind {
            ExprKind::Int(_) => Some(Type::Int),
            ExprKind::Float(_) => Some(Type::Float),
            ExprKind::Bool(_) => Some(Type::Bool),
            ExprKind::Str(_) => Some(Type::Str),
            _ => None,
        }
    }
    fn rhs_is_float(e: &Expr, env: &HashMap<String, Type>) -> bool {
        match &e.kind {
            ExprKind::Float(_) => true,
            ExprKind::Var(n) => env.get(n) == Some(&Type::Float),
            _ => false,
        }
    }
    fn walk(
        stmts: &[Stmt],
        env: &mut HashMap<String, Type>,
        in_loop: bool,
        int_bound: &mut HashSet<String>,
        promoted: &mut HashSet<String>,
    ) {
        for s in stmts {
            match &s.kind {
                StmtKind::Let { name, ty, value } => {
                    if !in_loop
                        && ty.as_ref().map_or(true, |t| *t == Type::Int)
                        && matches!(value.kind, ExprKind::Int(_))
                    {
                        int_bound.insert(name.clone());
                    }
                    let t = ty.clone().or_else(|| simple_ty(value)).unwrap_or(Type::Any);
                    env.insert(name.clone(), t);
                }
                StmtKind::Assign { target, op, value } => {
                    if let AssignTarget::Var(name) = target {
                        if in_loop && op.is_some() && rhs_is_float(value, env) {
                            promoted.insert(name.clone());
                        }
                        if !in_loop && op.is_none() {
                            if let Some(t) = simple_ty(value) {
                                if t == Type::Int {
                                    int_bound.insert(name.clone());
                                }
                                env.insert(name.clone(), t);
                            }
                        }
                    }
                }
                StmtKind::If { then_body, else_body, .. } => {
                    walk(then_body, env, in_loop, int_bound, promoted);
                    if let Some(eb) = else_body {
                        walk(eb, env, in_loop, int_bound, promoted);
                    }
                }
                StmtKind::While { body, else_body, .. } => {
                    walk(body, env, true, int_bound, promoted);
                    if let Some(eb) = else_body {
                        walk(eb, env, in_loop, int_bound, promoted);
                    }
                }
                StmtKind::For { var, body, else_body, .. } => {
                    let mut inner = env.clone();
                    inner.insert(var.clone(), Type::Int);
                    walk(body, &mut inner, true, int_bound, promoted);
                    if let Some(eb) = else_body {
                        walk(eb, env, in_loop, int_bound, promoted);
                    }
                }
                StmtKind::ForEach { var, iter, body, else_body } => {
                    let ety = match &iter.kind {
                        ExprKind::ArrayLit(es) => es.first().and_then(simple_ty),
                        _ => None,
                    };
                    let mut inner = env.clone();
                    inner.insert(var.clone(), ety.unwrap_or(Type::Any));
                    walk(body, &mut inner, true, int_bound, promoted);
                    if let Some(eb) = else_body {
                        walk(eb, env, in_loop, int_bound, promoted);
                    }
                }
                StmtKind::ForEnumerate { idx_var, elem_var, iter, body, else_body, .. } => {
                    let ety = match &iter.kind {
                        ExprKind::ArrayLit(es) => es.first().and_then(simple_ty),
                        _ => None,
                    };
                    let mut inner = env.clone();
                    inner.insert(idx_var.clone(), Type::Int);
                    inner.insert(elem_var.clone(), ety.unwrap_or(Type::Any));
                    walk(body, &mut inner, true, int_bound, promoted);
                    if let Some(eb) = else_body {
                        walk(eb, env, in_loop, int_bound, promoted);
                    }
                }
                StmtKind::ForDictItems { key_var, val_var, body, else_body, .. } => {
                    let mut inner = env.clone();
                    inner.insert(key_var.clone(), Type::Any);
                    inner.insert(val_var.clone(), Type::Any);
                    walk(body, &mut inner, true, int_bound, promoted);
                    if let Some(eb) = else_body {
                        walk(eb, env, in_loop, int_bound, promoted);
                    }
                }
                StmtKind::ForZip { vars, body, else_body, .. }
                | StmtKind::ForTupleUnpack { vars, body, else_body, .. } => {
                    let mut inner = env.clone();
                    for v in vars {
                        inner.insert(v.clone(), Type::Any);
                    }
                    walk(body, &mut inner, true, int_bound, promoted);
                    if let Some(eb) = else_body {
                        walk(eb, env, in_loop, int_bound, promoted);
                    }
                }
                StmtKind::Region { body } => walk(body, env, in_loop, int_bound, promoted),
                _ => {}
            }
        }
    }
    let mut int_bound = HashSet::new();
    let mut promoted = HashSet::new();
    walk(stmts, &mut HashMap::new(), false, &mut int_bound, &mut promoted);
    int_bound.intersection(&promoted).cloned().collect()
}
