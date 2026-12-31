//! Lightweight flow-insensitive type inference used by the adaptive dual-mode
//! specialization analysis: binds comprehension clause variables into a scope and
//! infers the element type of a comprehension body. `eval_const_int` (in `analysis`)
//! answers the constant-int subqueries.
use std::collections::HashMap;

use crate::ast::*;

use super::analysis::eval_const_int;
use super::state::FuncSig;

pub(super) fn bind_comp_vars(
    clauses: &[CompClause],
    scope: &mut HashMap<String, Type>,
    outer: &HashMap<String, Type>,
    structs: &HashMap<String, Vec<Param>>,
    sigs: &HashMap<String, FuncSig>,
) {
    for clause in clauses {
        let elem_ty = match quick_infer(&clause.iter, scope, structs, sigs) {
            Some(Type::Array(inner)) | Some(Type::Set(inner)) => *inner,
            Some(Type::Dict(k, _)) => *k,
            Some(Type::Str) => Type::Str,
            _ => match quick_infer(&clause.iter, outer, structs, sigs) {
                Some(Type::Array(inner)) | Some(Type::Set(inner)) => *inner,
                Some(Type::Str) => Type::Str,
                _ => Type::Any,
            },
        };
        if clause.vars.len() == 1 {
            scope.insert(clause.vars[0].clone(), elem_ty);
        } else {
            let parts: Vec<Type> = match &elem_ty {
                Type::Tuple(ts) if ts.len() == clause.vars.len() => ts.clone(),
                _ => vec![Type::Any; clause.vars.len()],
            };
            for (v, t) in clause.vars.iter().zip(parts) {
                scope.insert(v.clone(), t);
            }
        }
    }
}

pub(super) fn quick_infer_comp_elt(
    elt: &Expr,
    clauses: &[CompClause],
    env: &HashMap<String, Type>,
    structs: &HashMap<String, Vec<Param>>,
    sigs: &HashMap<String, FuncSig>,
) -> Option<Type> {
    let mut scope = env.clone();
    bind_comp_vars(clauses, &mut scope, env, structs, sigs);
    Some(quick_infer(elt, &scope, structs, sigs).unwrap_or(Type::Any))
}

pub(super) fn unify_types(tys: &[Type]) -> Type {
    let Some(first) = tys.first() else {
        return Type::Any;
    };
    if *first == Type::Any || *first == Type::Void {
        return Type::Any;
    }
    for t in &tys[1..] {
        if t != first {
            return Type::Any;
        }
    }
    first.clone()
}

pub(super) fn quick_infer(
    expr: &Expr,
    env: &HashMap<String, Type>,
    structs: &HashMap<String, Vec<Param>>,
    sigs: &HashMap<String, FuncSig>,
) -> Option<Type> {
    match &expr.kind {
        ExprKind::Int(_) => Some(Type::Int),
        ExprKind::BigInt(_) => Some(Type::BigInt),
        ExprKind::Float(_) => Some(Type::Float),
        ExprKind::Bool(_) => Some(Type::Bool),
        ExprKind::NoneLit => Some(Type::Any),
        ExprKind::Str(_) | ExprKind::FString(_) => Some(Type::Str),
        ExprKind::Var(name) => env.get(name).cloned(),
        ExprKind::Starred(inner) => quick_infer(inner, env, structs, sigs),
        ExprKind::Try { .. } => None,
        ExprKind::CompareChain(_) => Some(Type::Bool),
        ExprKind::PercentFormat { .. } => Some(Type::Str),
        ExprKind::ArrayLit(es) => {
            if es.is_empty() {
                Some(Type::Array(Box::new(Type::Any)))
            } else {
                let mut inferred = Vec::with_capacity(es.len());
                for e in es {
                    inferred.push(quick_infer(e, env, structs, sigs)?);
                }
                Some(Type::Array(Box::new(unify_types(&inferred))))
            }
        }
        ExprKind::SetLit(es) => {
            let mut inferred = Vec::with_capacity(es.len());
            for e in es {
                inferred.push(quick_infer(e, env, structs, sigs)?);
            }
            let mut elem = unify_types(&inferred);
            if !elem.is_hashable_key() {
                elem = Type::Any;
            }
            Some(Type::Set(Box::new(elem)))
        }
        ExprKind::TupleLit(es) => {
            let mut ts = Vec::with_capacity(es.len());
            for e in es {
                ts.push(quick_infer(e, env, structs, sigs)?);
            }
            Some(Type::Tuple(ts))
        }
        ExprKind::DictLit(ps) => {
            if ps.is_empty() {
                Some(Type::Dict(Box::new(Type::Any), Box::new(Type::Any)))
            } else {
                let mut ks = Vec::with_capacity(ps.len());
                let mut vs = Vec::with_capacity(ps.len());
                for (k, v) in ps {
                    ks.push(quick_infer(k, env, structs, sigs)?);
                    vs.push(quick_infer(v, env, structs, sigs)?);
                }
                let mut kt = unify_types(&ks);
                if !kt.is_hashable_key() {
                    kt = Type::Any;
                }
                let vt = unify_types(&vs);
                Some(Type::Dict(Box::new(kt), Box::new(vt)))
            }
        }
        ExprKind::ArrayRepeat { value, .. } => {
            let inner = quick_infer(value, env, structs, sigs)?;
            Some(Type::Array(Box::new(inner)))
        }
        ExprKind::ListComp { elt, clauses } => {
            let inner = quick_infer_comp_elt(elt, clauses, env, structs, sigs)?;
            Some(Type::Array(Box::new(inner)))
        }
        ExprKind::GenExpr { elt, clauses } => {
            let inner = quick_infer_comp_elt(elt, clauses, env, structs, sigs)?;
            Some(Type::Array(Box::new(inner)))
        }
        ExprKind::SetComp { elt, clauses } => {
            let mut inner = quick_infer_comp_elt(elt, clauses, env, structs, sigs)?;
            if !inner.is_hashable_key() {
                inner = Type::Any;
            }
            Some(Type::Set(Box::new(inner)))
        }
        ExprKind::DictComp { key, val, clauses } => {
            let mut env2 = env.clone();
            bind_comp_vars(clauses, &mut env2, env, structs, sigs);
            let mut kt = quick_infer(key, &env2, structs, sigs).unwrap_or(Type::Any);
            if !kt.is_hashable_key() {
                kt = Type::Any;
            }
            let vt = quick_infer(val, &env2, structs, sigs).unwrap_or(Type::Any);
            Some(Type::Dict(Box::new(kt), Box::new(vt)))
        }
        ExprKind::Lambda { .. } => Some(Type::Any),
        ExprKind::Closure { params, ret, .. } => Some(Type::Fn {
            params: params.clone(),
            ret: Box::new(ret.clone()),
        }),
        ExprKind::CallGeneric { name, .. } => {
            if structs.contains_key(name) {
                return Some(Type::Struct(name.clone()));
            }
            sigs.get(name).and_then(|s| s.ret.clone())
        }
        ExprKind::CallExpr { callee, .. } => match quick_infer(callee, env, structs, sigs)? {
            Type::Any => Some(Type::Any),
            _ => None,
        },
        ExprKind::MethodCallKw { target, method, pos_args, kw_args } => {
            let tt = quick_infer(target, env, structs, sigs);
            match method.as_str() {
                "sort" => Some(Type::Void),
                "extend" => tt,
                _ if kw_args.is_empty() => {
                    let _ = pos_args;
                    Some(Type::Any)
                }
                _ => Some(Type::Any),
            }
        }
        ExprKind::Call { name, .. } | ExprKind::CallKw { name, .. } => {
            if let Some(sig) = sigs.get(name) {
                return sig.ret.clone();
            }
            if structs.contains_key(name) {
                return Some(Type::Struct(name.clone()));
            }
            match name.as_str() {
                "int" | "len" | "ord" => Some(Type::Int),
                "float" | "sqrt" => Some(Type::Float),
                "str" | "input" | "chr" | "type" => Some(Type::Str),
                "bool" | "isinstance" => Some(Type::Bool),
                "dict" => Some(Type::Dict(Box::new(Type::Any), Box::new(Type::Any))),
                "set" => Some(Type::Set(Box::new(Type::Any))),
                "list" => Some(Type::Array(Box::new(Type::Any))),
                _ => None,
            }
        }
        ExprKind::Index { target, index } => match quick_infer(target, env, structs, sigs)? {
            Type::Array(inner) => Some(*inner),
            Type::Dict(_, v) => Some(*v),
            Type::Tuple(ts) => {
                let idx = eval_const_int(index)?;
                let adj = if idx < 0 { idx + ts.len() as i64 } else { idx };
                if adj >= 0 && (adj as usize) < ts.len() {
                    Some(ts[adj as usize].clone())
                } else {
                    None
                }
            }
            Type::Str => Some(Type::Str),
            Type::Any => Some(Type::Any),
            _ => None,
        },
        ExprKind::Slice { target, .. } => quick_infer(target, env, structs, sigs),
        ExprKind::Field { target, field } => match quick_infer(target, env, structs, sigs)? {
            Type::Struct(sname) => structs
                .get(&sname)?
                .iter()
                .find(|f| f.name == *field)
                .map(|f| f.ty.clone()),
            Type::Enum(ename) => Some(Type::Enum(ename)),
            _ => None,
        },
        ExprKind::MethodCall { target, method, args } => {
            let tt = quick_infer(target, env, structs, sigs);
            if let Some(Type::Enum(ename)) = tt {
                return Some(Type::Enum(ename));
            }
            match method.as_str() {
                "split" => Some(Type::Array(Box::new(Type::Str))),
                "strip" | "upper" | "lower" | "replace" => Some(Type::Str),
                "startswith" | "endswith" => Some(Type::Bool),
                "find" => Some(Type::Int),
                "get" => match tt {
                    Some(Type::Dict(_, v)) => Some(*v),
                    _ if args.len() == 2 => quick_infer(&args[1], env, structs, sigs),
                    _ => Some(Type::Any),
                },
                "keys" => match tt {
                    Some(Type::Dict(k, _)) => Some(Type::Array(k)),
                    _ => Some(Type::Array(Box::new(Type::Any))),
                },
                "values" => match tt {
                    Some(Type::Dict(_, v)) => Some(Type::Array(v)),
                    _ => Some(Type::Array(Box::new(Type::Any))),
                },
                "pop" => match tt {
                    Some(Type::Array(e)) => Some(*e),
                    Some(Type::Dict(_, v)) => Some(*v),
                    _ => Some(Type::Any),
                },
                _ => None,
            }
        }
        ExprKind::IfExpr {
            then_expr,
            else_expr,
            ..
        } => {
            if matches!(&else_expr.kind, ExprKind::NoneLit)
                && !matches!(&then_expr.kind, ExprKind::NoneLit)
            {
                let t1 = quick_infer(then_expr, env, structs, sigs)?;
                return Some(match t1 {
                    Type::Optional(_) | Type::Any => t1,
                    other => Type::Optional(Box::new(other)),
                });
            }
            if matches!(&then_expr.kind, ExprKind::NoneLit)
                && !matches!(&else_expr.kind, ExprKind::NoneLit)
            {
                let t2 = quick_infer(else_expr, env, structs, sigs)?;
                return Some(match t2 {
                    Type::Optional(_) | Type::Any => t2,
                    other => Type::Optional(Box::new(other)),
                });
            }
            let t1 = quick_infer(then_expr, env, structs, sigs)?;
            let t2 = quick_infer(else_expr, env, structs, sigs)?;
            Some(if t1 == t2 { t1 } else { Type::Any })
        }
        ExprKind::Unary { op, expr: inner } => match op {
            UnOp::Not => Some(Type::Bool),
            UnOp::Neg | UnOp::BitNot => quick_infer(inner, env, structs, sigs),
        },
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
            _ => {
                let lt = quick_infer(lhs, env, structs, sigs)?;
                let rt = quick_infer(rhs, env, structs, sigs)?;
                if lt == Type::Any || rt == Type::Any {
                    Some(Type::Any)
                } else if lt == rt {
                    Some(lt)
                } else if *op == BinOp::Mul && (lt == Type::Str || rt == Type::Str) {
                    Some(Type::Str)
                } else {
                    Some(Type::Any)
                }
            }
        },
    }
}

