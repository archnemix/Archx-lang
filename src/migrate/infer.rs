//! AX-019 type inference for `archx migrate --to=native`.
//!
//! The compat parser accepts unannotated Python (`def add(a, b): return a + b`), which it types as
//! `any`. Native code pays a tier-2 boxed representation for every `any`, so migration infers
//! concrete signatures and local types where the evidence in the module is unambiguous. The
//! analysis is deliberately conservative: anything unknown, conflicting, or type-changing stays
//! unannotated (the native adaptive-typing pass boxes it as `any`, preserving semantics). Only
//! annotations that are provably stable are emitted.

use std::collections::{HashMap, HashSet};

use crate::ast::*;
use crate::diag::Span;

/// One function's inferred signature and stable local types. `params[i] == None` means unknown,
/// `Some(Type::Any)` means conflicting evidence and is sticky; `ret` is `None` when no single
/// concrete return type could be proven.
#[derive(Clone, Default)]
struct InferredFunc {
    param_names: Vec<String>,
    params: Vec<Option<Type>>,
    /// Explicit non-`any` source return annotation; never overridden by body inference.
    source_ret: Option<Type>,
    ret: Option<Type>,
    locals: HashMap<String, Type>,
}

/// Inferred signatures for every module function and struct method.
pub(crate) struct Signatures {
    funcs: HashMap<String, InferredFunc>,
}

impl Signatures {
    pub(crate) fn param(&self, key: &str, index: usize) -> Option<&Type> {
        let t = self.funcs.get(key)?.params.get(index)?.as_ref()?;
        annotatable(t).then_some(t)
    }

    pub(crate) fn ret(&self, key: &str) -> Option<&Type> {
        let t = self.funcs.get(key)?.ret.as_ref()?;
        annotatable(t).then_some(t)
    }

    pub(crate) fn locals(&self, key: &str) -> Option<&HashMap<String, Type>> {
        self.funcs.get(key).map(|f| &f.locals)
    }
}

pub(crate) fn func_key(struct_name: Option<&str>, name: &str) -> String {
    match struct_name {
        Some(s) => format!("{s}.{name}"),
        None => name.to_string(),
    }
}

/// Whether `t` can be written as a native annotation without losing information or introducing a
/// `None`/empty-container mismatch. Containers must have concrete elements recursively; tuples need
/// at least two elements (a one-tuple's `(T)` spelling would parse as grouping).
pub(crate) fn annotatable(t: &Type) -> bool {
    match t {
        Type::Int | Type::Float | Type::Bool | Type::Str | Type::Struct(_) | Type::Enum(_) => true,
        Type::BigInt => false,
        Type::Array(e) => annotatable(e),
        Type::Dict(k, v) => annotatable(k) && annotatable(v),
        Type::Set(e) => annotatable(e),
        Type::Optional(inner) => annotatable(inner),
        Type::Tuple(es) => es.len() >= 2 && es.iter().all(annotatable),
        _ => false,
    }
}

fn merge_opt(a: Option<Type>, b: Option<Type>) -> Option<Type> {
    match (a, b) {
        (None, x) | (x, None) => x,
        (Some(Type::Any), _) | (_, Some(Type::Any)) => Some(Type::Any),
        (Some(x), Some(y)) if x == y => Some(x),
        (Some(_), Some(_)) => Some(Type::Any),
    }
}

fn usable(t: &Option<Type>) -> Option<Type> {
    match t {
        Some(x) if annotatable(x) => Some(x.clone()),
        _ => None,
    }
}

/// Infers signatures/stable local types across a compat program.
pub(crate) fn infer_program(program: &Program) -> Signatures {
    let struct_fields: HashMap<String, HashMap<String, Type>> = program
        .structs
        .iter()
        .map(|s| {
            let fields = s
                .fields
                .iter()
                .map(|f| (f.name.clone(), f.ty.clone()))
                .collect();
            (s.name.clone(), fields)
        })
        .collect();
    let struct_names: HashSet<String> = program.structs.iter().map(|s| s.name.clone()).collect();
    let enum_names: HashSet<String> = program.enums.iter().map(|e| e.name.clone()).collect();

    let mut funcs: HashMap<String, InferredFunc> = HashMap::new();
    let mut bodies: Vec<(String, &Func)> = Vec::new();

    for f in &program.funcs {
        let key = func_key(None, &f.name);
        let params = f
            .params
            .iter()
            .map(|p| {
                if p.ty == Type::Any {
                    None
                } else {
                    Some(p.ty.clone())
                }
            })
            .collect();
        let source_ret = match &f.ret {
            Some(t) if *t != Type::Any => Some(t.clone()),
            _ => None,
        };
        funcs.insert(
            key.clone(),
            InferredFunc {
                param_names: f.params.iter().map(|p| p.name.clone()).collect(),
                params,
                source_ret: source_ret.clone(),
                ret: source_ret,
                locals: HashMap::new(),
            },
        );
        bodies.push((key, f));
    }
    for s in &program.structs {
        for m in &s.methods {
            let key = func_key(Some(&s.name), &m.name);
            let params = m
                .params
                .iter()
                .enumerate()
                .map(|(i, p)| {
                    if i == 0 && p.name == "self" {
                        Some(Type::Struct(s.name.clone()))
                    } else if p.ty == Type::Any {
                        None
                    } else {
                        Some(p.ty.clone())
                    }
                })
                .collect();
            let source_ret = match &m.ret {
                Some(t) if *t != Type::Any => Some(t.clone()),
                _ => None,
            };
            funcs.insert(
                key.clone(),
                InferredFunc {
                    param_names: m.params.iter().map(|p| p.name.clone()).collect(),
                    params,
                    source_ret: source_ret.clone(),
                    ret: source_ret,
                    locals: HashMap::new(),
                },
            );
            bodies.push((key, m));
        }
    }

    for _ in 0..12 {
        let snapshot = funcs.clone();
        let mut changed = false;
        let mut all_pending: Vec<(String, usize, Type)> = Vec::new();
        let mut body_results: Vec<(String, Option<Type>, HashMap<String, Type>)> = Vec::new();
        for (key, f) in &bodies {
            let mut env: HashMap<String, Option<Type>> = HashMap::new();
            if let Some(sig) = snapshot.get(key) {
                for (i, p) in f.params.iter().enumerate() {
                    env.insert(p.name.clone(), sig.params.get(i).cloned().flatten());
                }
            }
            let mut locals: HashMap<String, Option<Type>> = HashMap::new();
            let mut ret = ReturnAccum::default();
            let mut ctx = InferCtx {
                table: &snapshot,
                struct_fields: &struct_fields,
                struct_names: &struct_names,
                enum_names: &enum_names,
                pending: Vec::new(),
            };
            infer_stmts(&f.body, &mut env, &mut locals, &mut ret, &mut ctx);
            all_pending.extend(ctx.pending);
            let stable_locals = locals
                .into_iter()
                .filter_map(|(name, ty)| {
                    let t = usable(&ty)?;
                    Some((name, t))
                })
                .collect();
            let inferred_ret = ret.result();
            let new_ret = snapshot
                .get(key)
                .and_then(|sig| sig.source_ret.clone())
                .or(inferred_ret);
            body_results.push((key.clone(), new_ret, stable_locals));
        }
        for (target, idx, ty) in all_pending {
            if let Some(func) = funcs.get_mut(&target) {
                if let Some(slot) = func.params.get_mut(idx) {
                    let merged = merge_opt(slot.take(), Some(ty));
                    if *slot != merged {
                        *slot = merged;
                        changed = true;
                    }
                }
            }
        }
        for (key, new_ret, stable_locals) in body_results {
            if let Some(func) = funcs.get_mut(&key) {
                if func.ret != new_ret {
                    func.ret = new_ret;
                    changed = true;
                }
                if func.locals != stable_locals {
                    func.locals = stable_locals;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    Signatures { funcs }
}

struct InferCtx<'a> {
    table: &'a HashMap<String, InferredFunc>,
    struct_fields: &'a HashMap<String, HashMap<String, Type>>,
    struct_names: &'a HashSet<String>,
    enum_names: &'a HashSet<String>,
    pending: Vec<(String, usize, Type)>,
}

#[derive(Default)]
struct ReturnAccum {
    void: bool,
    value: Option<Type>,
    unknown: bool,
}

impl ReturnAccum {
    fn add(&mut self, ty: Option<Type>) {
        match ty {
            Some(Type::Void) => self.void = true,
            Some(Type::Any) | None => self.unknown = true,
            Some(t) => self.value = merge_opt(self.value.take(), Some(t)),
        }
    }

    fn result(&self) -> Option<Type> {
        if self.unknown {
            return None;
        }
        match (&self.value, self.void) {
            (Some(t), false) => Some(t.clone()),
            (None, true) => Some(Type::Void),
            (Some(_), true) => Some(Type::Any),
            (None, false) => None,
        }
    }
}

fn infer_stmts(
    stmts: &[Stmt],
    env: &mut HashMap<String, Option<Type>>,
    locals: &mut HashMap<String, Option<Type>>,
    ret: &mut ReturnAccum,
    ctx: &mut InferCtx<'_>,
) {
    for stmt in stmts {
        match &stmt.kind {
            StmtKind::Let { name, ty, value } => {
                let inferred = infer_expr(value, env, ctx);
                let t = match ty {
                    Some(t) if *t != Type::Any => Some(t.clone()),
                    _ => inferred,
                };
                env.insert(name.clone(), t.clone());
                let merged = merge_opt(locals.get(name).cloned().flatten(), t);
                locals.insert(name.clone(), merged);
            }
            StmtKind::Assign { target, op, value } => {
                let v = infer_expr(value, env, ctx);
                match target {
                    AssignTarget::Var(name) => {
                        let t = match op {
                            Some(op) => {
                                let lhs = env.get(name).cloned().flatten();
                                infer_binop_type(*op, lhs, v)
                            }
                            None => v,
                        };
                        let merged = merge_opt(env.get(name).cloned().flatten(), t);
                        env.insert(name.clone(), merged.clone());
                        let prev = locals.get(name).cloned().flatten();
                        locals.insert(name.clone(), merge_opt(prev, merged));
                    }
                    AssignTarget::Index { target, index } => {
                        let _ = infer_expr(target, env, ctx);
                        let _ = infer_expr(index, env, ctx);
                    }
                    AssignTarget::Field { target, .. } => {
                        let _ = infer_expr(target, env, ctx);
                    }
                    AssignTarget::Slice {
                        target,
                        start,
                        stop,
                        step,
                    } => {
                        let _ = infer_expr(target, env, ctx);
                        for e in [start, stop, step].into_iter().flatten() {
                            let _ = infer_expr(e, env, ctx);
                        }
                    }
                }
            }
            StmtKind::TupleAssign { targets, value } => {
                let v = infer_expr(value, env, ctx);
                let elems = match v {
                    Some(Type::Tuple(ts)) if ts.len() == targets.len() => ts,
                    _ => vec![Type::Any; targets.len()],
                };
                for (name, t) in targets.iter().zip(elems) {
                    let t = (t != Type::Any).then_some(t);
                    let merged = merge_opt(env.get(name).cloned().flatten(), t.clone());
                    env.insert(name.clone(), merged.clone());
                    let prev = locals.get(name).cloned().flatten();
                    locals.insert(name.clone(), merge_opt(prev, merged));
                }
            }
            StmtKind::Return(value) => {
                let t = value.as_ref().and_then(|e| infer_expr(e, env, ctx));
                ret.add(t);
            }
            StmtKind::Expr(e) => {
                let _ = infer_expr(e, env, ctx);
            }
            StmtKind::Assert { cond, msg } => {
                let _ = infer_expr(cond, env, ctx);
                if let Some(m) = msg {
                    let _ = infer_expr(m, env, ctx);
                }
            }
            StmtKind::If {
                cond,
                then_body,
                else_body,
            } => {
                let _ = infer_expr(cond, env, ctx);
                infer_stmts(then_body, env, locals, ret, ctx);
                if let Some(eb) = else_body {
                    infer_stmts(eb, env, locals, ret, ctx);
                }
            }
            StmtKind::While {
                cond,
                body,
                else_body,
            } => {
                let _ = infer_expr(cond, env, ctx);
                infer_stmts(body, env, locals, ret, ctx);
                if let Some(eb) = else_body {
                    infer_stmts(eb, env, locals, ret, ctx);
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
                let _ = infer_expr(start, env, ctx);
                let _ = infer_expr(end, env, ctx);
                if let Some(s) = step {
                    let _ = infer_expr(s, env, ctx);
                }
                env.insert(var.clone(), Some(Type::Int));
                infer_stmts(body, env, locals, ret, ctx);
                if let Some(eb) = else_body {
                    infer_stmts(eb, env, locals, ret, ctx);
                }
            }
            StmtKind::ForEach {
                var,
                iter,
                body,
                else_body,
            } => {
                let it = infer_expr(iter, env, ctx);
                let et = iter_elem_type(&it, false);
                env.insert(var.clone(), et);
                infer_stmts(body, env, locals, ret, ctx);
                if let Some(eb) = else_body {
                    infer_stmts(eb, env, locals, ret, ctx);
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
                let it = infer_expr(iter, env, ctx);
                if let Some(s) = start {
                    let _ = infer_expr(s, env, ctx);
                }
                env.insert(idx_var.clone(), Some(Type::Int));
                env.insert(elem_var.clone(), iter_elem_type(&it, false));
                infer_stmts(body, env, locals, ret, ctx);
                if let Some(eb) = else_body {
                    infer_stmts(eb, env, locals, ret, ctx);
                }
            }
            StmtKind::ForDictItems {
                key_var,
                val_var,
                dict,
                body,
                else_body,
            } => {
                let dt = infer_expr(dict, env, ctx);
                let (kt, vt) = match dt {
                    Some(Type::Dict(k, v)) => (Some(*k), Some(*v)),
                    Some(Type::Array(inner)) => match *inner {
                        Type::Tuple(mut ts) if ts.len() == 2 => {
                            let v = ts.pop().unwrap();
                            let k = ts.pop().unwrap();
                            (Some(k), Some(v))
                        }
                        _ => (None, None),
                    },
                    _ => (None, None),
                };
                env.insert(key_var.clone(), kt);
                env.insert(val_var.clone(), vt);
                infer_stmts(body, env, locals, ret, ctx);
                if let Some(eb) = else_body {
                    infer_stmts(eb, env, locals, ret, ctx);
                }
            }
            StmtKind::ForZip {
                vars,
                iters,
                body,
                else_body,
            } => {
                let tys: Vec<Option<Type>> = iters.iter().map(|it| infer_expr(it, env, ctx)).collect();
                for (v, t) in vars.iter().zip(tys.iter()) {
                    env.insert(v.clone(), iter_elem_type(t, false));
                }
                infer_stmts(body, env, locals, ret, ctx);
                if let Some(eb) = else_body {
                    infer_stmts(eb, env, locals, ret, ctx);
                }
            }
            StmtKind::ForTupleUnpack {
                vars,
                iter,
                body,
                else_body,
            } => {
                let it = infer_expr(iter, env, ctx);
                let elem_tys: Vec<Option<Type>> = match it {
                    Some(Type::Array(inner)) => match *inner {
                        Type::Tuple(ts) if ts.len() == vars.len() => {
                            ts.into_iter().map(Some).collect()
                        }
                        other => vec![Some(other); vars.len()],
                    },
                    Some(Type::Str) => vec![Some(Type::Str); vars.len()],
                    _ => vec![None; vars.len()],
                };
                for (v, t) in vars.iter().zip(elem_tys) {
                    env.insert(v.clone(), t);
                }
                infer_stmts(body, env, locals, ret, ctx);
                if let Some(eb) = else_body {
                    infer_stmts(eb, env, locals, ret, ctx);
                }
            }
            StmtKind::Match { subject, cases } => {
                let _ = infer_expr(subject, env, ctx);
                for case in cases {
                    if let Some(g) = &case.guard {
                        let _ = infer_expr(g, env, ctx);
                    }
                    let mut binds = Vec::new();
                    collect_bindings(&case.pattern, &mut binds);
                    for b in binds {
                        env.insert(b, None);
                    }
                    infer_stmts(&case.body, env, locals, ret, ctx);
                }
            }
            StmtKind::Region { body } => infer_stmts(body, env, locals, ret, ctx),
            StmtKind::Raise { exc } => {
                if let Some(e) = exc {
                    let _ = infer_expr(e, env, ctx);
                }
            }
            StmtKind::Try {
                body,
                handlers,
                else_body,
                finally_body,
            } => {
                infer_stmts(body, env, locals, ret, ctx);
                for h in handlers {
                    if let Some(n) = &h.name {
                        env.insert(n.clone(), None);
                    }
                    infer_stmts(&h.body, env, locals, ret, ctx);
                }
                if let Some(eb) = else_body {
                    infer_stmts(eb, env, locals, ret, ctx);
                }
                if let Some(fb) = finally_body {
                    infer_stmts(fb, env, locals, ret, ctx);
                }
            }
            StmtKind::Del { name } => {
                env.remove(name);
            }
            StmtKind::DelIndex { target, index } => {
                let _ = infer_expr(target, env, ctx);
                let _ = infer_expr(index, env, ctx);
            }
            StmtKind::LocalFunc(func) => {
                env.insert(func.name.clone(), None);
            }
            StmtKind::Global { .. } | StmtKind::Pass | StmtKind::Break | StmtKind::Continue => {}
        }
    }
}

fn collect_bindings(pat: &Pattern, out: &mut Vec<String>) {
    match pat {
        Pattern::Bind(name, _) => out.push(name.clone()),
        Pattern::Tuple(ps, _) | Pattern::Or(ps, _) | Pattern::EnumVariant { args: ps, .. } => {
            for p in ps {
                collect_bindings(p, out);
            }
        }
        _ => {}
    }
}

fn iter_elem_type(t: &Option<Type>, _code_points: bool) -> Option<Type> {
    match t {
        Some(Type::Array(e)) | Some(Type::Set(e)) => Some((**e).clone()),
        Some(Type::Dict(k, _)) => Some((**k).clone()),
        Some(Type::Str) => Some(Type::Str),
        _ => None,
    }
}

fn infer_expr(
    expr: &Expr,
    env: &HashMap<String, Option<Type>>,
    ctx: &mut InferCtx<'_>,
) -> Option<Type> {
    match &expr.kind {
        ExprKind::Int(_) | ExprKind::BigInt(_) => Some(Type::Int),
        ExprKind::Float(_) => Some(Type::Float),
        ExprKind::Bool(_) => Some(Type::Bool),
        ExprKind::NoneLit => Some(Type::Void),
        ExprKind::Str(_) | ExprKind::FString(_) => {
            if let ExprKind::FString(parts) = &expr.kind {
                for part in parts {
                    match part {
                        FStrPart::Expr(e) => {
                            let _ = infer_expr(e, env, ctx);
                        }
                        FStrPart::Formatted { expr, spec, .. } => {
                            let _ = infer_expr(expr, env, ctx);
                            if let Some(parts) = spec {
                                for sp in parts {
                                    if let FStrSpecPart::Expr(e) = sp {
                                        let _ = infer_expr(e, env, ctx);
                                    }
                                }
                            }
                        }
                        FStrPart::Lit(_) => {}
                    }
                }
            }
            Some(Type::Str)
        }
        ExprKind::Var(name) => env.get(name).cloned().flatten(),
        ExprKind::ArrayLit(elems) => {
            if elems.is_empty() {
                return None;
            }
            let mut elem: Option<Type> = None;
            for e in elems {
                let t = usable(&infer_expr(e, env, ctx))?;
                elem = Some(merge_opt(elem.take(), Some(t))?);
            }
            match elem {
                Some(t) if annotatable(&t) => Some(Type::Array(Box::new(t))),
                _ => None,
            }
        }
        ExprKind::ArrayRepeat { value, count, .. } => {
            let _ = infer_expr(count, env, ctx);
            let t = usable(&infer_expr(value, env, ctx))?;
            annotatable(&t).then(|| Type::Array(Box::new(t)))
        }
        ExprKind::DictLit(pairs) => {
            if pairs.is_empty() {
                return None;
            }
            let (mut kt, mut vt): (Option<Type>, Option<Type>) = (None, None);
            for (k, v) in pairs {
                let k = usable(&infer_expr(k, env, ctx))?;
                let v = usable(&infer_expr(v, env, ctx))?;
                kt = Some(merge_opt(kt.take(), Some(k))?);
                vt = Some(merge_opt(vt.take(), Some(v))?);
            }
            let (k, v) = (kt?, vt?);
            (annotatable(&k) && annotatable(&v)).then(|| Type::Dict(Box::new(k), Box::new(v)))
        }
        ExprKind::SetLit(elems) => {
            if elems.is_empty() {
                return None;
            }
            let mut elem: Option<Type> = None;
            for e in elems {
                let t = usable(&infer_expr(e, env, ctx))?;
                elem = Some(merge_opt(elem.take(), Some(t))?);
            }
            let t = elem?;
            annotatable(&t).then(|| Type::Set(Box::new(t)))
        }
        ExprKind::TupleLit(elems) => {
            let mut ts = Vec::with_capacity(elems.len());
            for e in elems {
                ts.push(usable(&infer_expr(e, env, ctx))?);
            }
            let t = Type::Tuple(ts);
            annotatable(&t).then_some(t)
        }
        ExprKind::ListComp { elt, clauses } => {
            let mut local = env.clone();
            infer_clauses(clauses, &mut local, ctx);
            let t = usable(&infer_expr(elt, &local, ctx))?;
            annotatable(&t).then(|| Type::Array(Box::new(t)))
        }
        ExprKind::DictComp { key, val, clauses } => {
            let mut local = env.clone();
            infer_clauses(clauses, &mut local, ctx);
            let k = usable(&infer_expr(key, &local, ctx))?;
            let v = usable(&infer_expr(val, &local, ctx))?;
            (annotatable(&k) && annotatable(&v)).then(|| Type::Dict(Box::new(k), Box::new(v)))
        }
        ExprKind::SetComp { elt, clauses } => {
            let mut local = env.clone();
            infer_clauses(clauses, &mut local, ctx);
            let t = usable(&infer_expr(elt, &local, ctx))?;
            annotatable(&t).then(|| Type::Set(Box::new(t)))
        }
        ExprKind::GenExpr { elt, clauses } => {
            let mut local = env.clone();
            infer_clauses(clauses, &mut local, ctx);
            let _ = infer_expr(elt, &local, ctx);
            None
        }
        ExprKind::Lambda { params, body } => {
            let mut local = env.clone();
            for p in params {
                local.insert(p.name.clone(), None);
            }
            let _ = infer_expr(body, &local, ctx);
            None
        }
        ExprKind::Closure { captures, .. } => {
            for e in captures {
                let _ = infer_expr(e, env, ctx);
            }
            None
        }
        ExprKind::Try { expr: inner } => {
            let t = infer_expr(inner, env, ctx);
            if let Some(Type::Result { ok, .. }) = t {
                Some(*ok)
            } else {
                None
            }
        }
        ExprKind::CompareChain(operands) => {
            for (e, _) in operands {
                let _ = infer_expr(e, env, ctx);
            }
            Some(Type::Bool)
        }
        ExprKind::PercentFormat { args, .. } => {
            let _ = infer_expr(args, env, ctx);
            Some(Type::Str)
        }
        ExprKind::Index { target, index } => {
            let t = infer_expr(target, env, ctx);
            let _ = infer_expr(index, env, ctx);
            match t {
                Some(Type::Array(e)) => Some(*e),
                Some(Type::Str) => Some(Type::Str),
                Some(Type::Dict(_, v)) => Some(*v),
                Some(Type::Tuple(es)) => {
                    if let Some(c) = const_index(index) {
                        if c >= 0 {
                            es.get(c as usize).cloned()
                        } else {
                            let i = es.len() as i64 + c;
                            if i >= 0 {
                                es.get(i as usize).cloned()
                            } else {
                                None
                            }
                        }
                    } else if es.windows(2).all(|w| w[0] == w[1]) {
                        es.first().cloned()
                    } else {
                        None
                    }
                }
                _ => None,
            }
        }
        ExprKind::Slice {
            target,
            start,
            stop,
            step,
        } => {
            let t = infer_expr(target, env, ctx);
            for e in [start, stop, step].into_iter().flatten() {
                let _ = infer_expr(e, env, ctx);
            }
            match t {
                Some(Type::Array(_)) | Some(Type::Str) | Some(Type::Tuple(_)) => t,
                _ => None,
            }
        }
        ExprKind::Field { target, field } => {
            let t = infer_expr(target, env, ctx);
            match t {
                Some(Type::Struct(name)) => ctx
                    .struct_fields
                    .get(&name)
                    .and_then(|fields| fields.get(field).cloned()),
                _ => None,
            }
        }
        ExprKind::MethodCall {
            target,
            method,
            args,
        } => infer_method_call(target, method, args, &[], env, ctx),
        ExprKind::MethodCallKw {
            target,
            method,
            pos_args,
            kw_args,
        } => infer_method_call(target, method, pos_args, kw_args, env, ctx),
        ExprKind::Call { name, args } => infer_call(name, args, &[], env, ctx),
        ExprKind::CallKw {
            name,
            pos_args,
            kw_args,
        } => infer_call(name, pos_args, kw_args, env, ctx),
        ExprKind::CallGeneric {
            name,
            pos_args,
            kw_args,
            ..
        } => infer_call(name, pos_args, kw_args, env, ctx),
        ExprKind::CallExpr { callee, args } => {
            let _ = infer_expr(callee, env, ctx);
            for a in args {
                let _ = infer_expr(a, env, ctx);
            }
            None
        }
        ExprKind::Starred(inner) => {
            let _ = infer_expr(inner, env, ctx);
            None
        }
        ExprKind::IfExpr {
            then_expr,
            cond,
            else_expr,
        } => {
            let _ = infer_expr(cond, env, ctx);
            let a = infer_expr(then_expr, env, ctx);
            let b = infer_expr(else_expr, env, ctx);
            merge_opt(a, b)
        }
        ExprKind::Binary { op, lhs, rhs } => {
            let l = infer_expr(lhs, env, ctx);
            let r = infer_expr(rhs, env, ctx);
            infer_binop_type(*op, l, r)
        }
        ExprKind::Unary { op, expr: inner } => {
            let t = infer_expr(inner, env, ctx);
            match op {
                UnOp::Not => Some(Type::Bool),
                UnOp::Neg => match t {
                    Some(Type::Int) => Some(Type::Int),
                    Some(Type::Float) => Some(Type::Float),
                    Some(Type::Bool) => Some(Type::Int),
                    _ => None,
                },
                UnOp::BitNot => match t {
                    Some(Type::Int) | Some(Type::Bool) => Some(Type::Int),
                    _ => None,
                },
            }
        }
    }
}

fn infer_clauses(
    clauses: &[CompClause],
    env: &mut HashMap<String, Option<Type>>,
    ctx: &mut InferCtx<'_>,
) {
    for clause in clauses {
        let it = infer_expr(&clause.iter, env, ctx);
        if clause.vars.len() == 1 {
            env.insert(clause.vars[0].clone(), iter_elem_type(&it, false));
        } else if let Some(Type::Array(inner)) = &it {
            if let Type::Tuple(ts) = inner.as_ref() {
                for (v, t) in clause.vars.iter().zip(ts.iter()) {
                    env.insert(v.clone(), Some(t.clone()));
                }
            } else {
                for v in &clause.vars {
                    env.insert(v.clone(), Some((**inner).clone()));
                }
            }
        } else {
            for v in &clause.vars {
                env.insert(v.clone(), None);
            }
        }
        for cond in &clause.conds {
            let _ = infer_expr(cond, env, ctx);
        }
    }
}

fn const_index(expr: &Expr) -> Option<i64> {
    match &expr.kind {
        ExprKind::Int(v) => Some(*v),
        ExprKind::Unary {
            op: UnOp::Neg,
            expr: inner,
        } => const_index(inner)?.checked_neg(),
        _ => None,
    }
}

fn infer_call(
    name: &str,
    pos_args: &[Expr],
    kw_args: &[(String, Expr, Span)],
    env: &HashMap<String, Option<Type>>,
    ctx: &mut InferCtx<'_>,
) -> Option<Type> {
    // Visit all arguments first so nested calls still refine their own callees.
    let mut arg_tys: Vec<Option<Type>> = Vec::with_capacity(pos_args.len());
    for a in pos_args {
        arg_tys.push(infer_expr(a, env, ctx));
    }
    for (_, v, _) in kw_args {
        let _ = infer_expr(v, env, ctx);
    }

    if let Some(sig) = ctx.table.get(name) {
        for (i, t) in arg_tys.iter().enumerate() {
            if let Some(t) = usable(t) {
                if i < sig.params.len() {
                    ctx.pending.push((name.to_string(), i, t));
                }
            }
        }
        for (kw, v, _) in kw_args {
            if let Some(idx) = sig.param_names.iter().position(|p| p == kw) {
                let t = infer_expr(v, env, ctx);
                if let Some(t) = usable(&t) {
                    ctx.pending.push((name.to_string(), idx, t));
                }
            }
        }
        return sig.ret.clone().filter(annotatable);
    }
    if ctx.struct_names.contains(name) {
        return Some(Type::Struct(name.to_string()));
    }
    if ctx.enum_names.contains(name) {
        return Some(Type::Enum(name.to_string()));
    }
    let one = |i: usize| -> Option<Type> { arg_tys.get(i).cloned().flatten().filter(annotatable) };
    match name {
        "print" | "push" | "clear" | "assert" => Some(Type::Void),
        "input" => Some(Type::Str),
        "len" | "ord" | "int" | "hex" | "oct" | "bin" | "id" | "hash" => Some(Type::Int),
        "float" | "sqrt" => Some(Type::Float),
        "str" | "string" | "ascii" | "repr" | "format" | "chr" => Some(Type::Str),
        "bool" | "isinstance" | "callable" | "hasattr" | "startswith" | "endswith" => {
            Some(Type::Bool)
        }
        "abs" | "round" => one(0),
        "min" | "max" | "sorted" | "reversed" => {
            if pos_args.len() == 1 {
                one(0)
            } else {
                let mut best: Option<Type> = None;
                for t in arg_tys.iter() {
                    if let Some(t) = usable(t) {
                        best = merge_opt(best.take(), Some(t));
                    }
                }
                best.filter(annotatable)
            }
        }
        "sum" => match arg_tys.first().cloned().flatten() {
            Some(Type::Array(e)) => Some(*e),
            _ => Some(Type::Int),
        },
        "range" => Some(Type::Array(Box::new(Type::Int))),
        "list" => match one(0) {
            Some(Type::Array(_)) | Some(Type::Str) => one(0),
            Some(Type::Set(e)) => Some(Type::Array(e)),
            Some(Type::Dict(k, _)) => Some(Type::Array(k)),
            _ => None,
        },
        "set" => match one(0) {
            Some(Type::Array(e)) | Some(Type::Set(e)) => Some(Type::Set(e)),
            Some(Type::Str) => Some(Type::Set(Box::new(Type::Str))),
            _ => None,
        },
        "dict" => {
            if pos_args.is_empty() {
                None
            } else {
                match one(0) {
                    Some(Type::Dict(k, v)) => Some(Type::Dict(k, v)),
                    Some(Type::Array(inner)) => match *inner {
                        Type::Tuple(mut ts) if ts.len() == 2 => {
                            let v = ts.pop().unwrap();
                            let k = ts.pop().unwrap();
                            Some(Type::Dict(Box::new(k), Box::new(v)))
                        }
                        _ => None,
                    },
                    _ => None,
                }
            }
        }
        "enumerate" => {
            let et = iter_elem_type(&one(0), false)?;
            Some(Type::Array(Box::new(Type::Tuple(vec![Type::Int, et]))))
        }
        "zip" => {
            let mut ts = Vec::new();
            for i in 0..pos_args.len() {
                ts.push(iter_elem_type(&one(i), false)?);
            }
            if ts.len() >= 2 {
                Some(Type::Array(Box::new(Type::Tuple(ts))))
            } else {
                None
            }
        }
        "pop" => one(0).and_then(|t| match t {
            Type::Array(e) => Some(*e),
            _ => None,
        }),
        "divmod" => Some(Type::Tuple(vec![Type::Int, Type::Int])),
        "wrapping_add" | "wrapping_sub" | "wrapping_mul" => Some(Type::Int),
        _ => None,
    }
}

fn infer_method_call(
    target: &Expr,
    method: &str,
    pos_args: &[Expr],
    kw_args: &[(String, Expr, Span)],
    env: &HashMap<String, Option<Type>>,
    ctx: &mut InferCtx<'_>,
) -> Option<Type> {
    let tt = infer_expr(target, env, ctx);
    let mut arg_tys = Vec::with_capacity(pos_args.len());
    for a in pos_args {
        arg_tys.push(infer_expr(a, env, ctx));
    }
    for (_, v, _) in kw_args {
        let _ = infer_expr(v, env, ctx);
    }
    if let Some(Type::Struct(name)) = &tt {
        let key = format!("{name}.{method}");
        if let Some(sig) = ctx.table.get(&key) {
            for (i, t) in arg_tys.iter().enumerate() {
                if let Some(t) = usable(t) {
                    if i + 1 < sig.params.len() {
                        ctx.pending.push((key.clone(), i + 1, t));
                    }
                }
            }
            for (kw, v, _) in kw_args {
                if let Some(idx) = sig.param_names.iter().position(|p| p == kw) {
                    let t = infer_expr(v, env, ctx);
                    if let Some(t) = usable(&t) {
                        ctx.pending.push((key.clone(), idx, t));
                    }
                }
            }
            return sig.ret.clone().filter(annotatable);
        }
    }
    let one = |i: usize| -> Option<Type> { arg_tys.get(i).cloned().flatten().filter(annotatable) };
    match (&tt, method) {
        (Some(Type::Str), "lower" | "upper" | "strip" | "lstrip" | "rstrip" | "title"
        | "capitalize" | "swapcase" | "replace" | "join" | "zfill" | "center" | "ljust"
        | "rjust" | "format" | "encode" | "removeprefix" | "removesuffix" | "expandtabs") => {
            Some(Type::Str)
        }
        (Some(Type::Str), "find" | "rfind" | "index" | "rindex" | "count") => Some(Type::Int),
        (Some(Type::Str), "startswith" | "endswith" | "isalpha" | "isdigit" | "isalnum"
        | "isspace" | "isupper" | "islower" | "isnumeric" | "isdecimal") => Some(Type::Bool),
        (Some(Type::Str), "split" | "rsplit" | "splitlines") => {
            Some(Type::Array(Box::new(Type::Str)))
        }
        (Some(Type::Array(_)), "append" | "extend" | "insert" | "remove" | "reverse" | "sort"
        | "clear") => Some(Type::Void),
        (Some(Type::Array(e)), "pop") => Some((**e).clone()),
        (Some(Type::Array(e)), "copy") => Some(Type::Array(e.clone())),
        (Some(Type::Array(_)), "index" | "count") => Some(Type::Int),
        (Some(Type::Dict(k, _)), "keys") => Some(Type::Array(k.clone())),
        (Some(Type::Dict(_, v)), "values") => Some(Type::Array(v.clone())),
        (Some(Type::Dict(k, v)), "items") => Some(Type::Array(Box::new(Type::Tuple(vec![
            (**k).clone(),
            (**v).clone(),
        ])))),
        (Some(Type::Dict(_, v)), "get" | "pop" | "setdefault") => {
            if pos_args.len() >= 2 || method == "setdefault" {
                Some((**v).clone())
            } else {
                None
            }
        }
        (Some(Type::Dict(_, _)), "update" | "clear") => Some(Type::Void),
        (Some(Type::Set(e)), "add" | "remove" | "discard" | "clear") => {
            let _ = e;
            Some(Type::Void)
        }
        (Some(Type::Set(e)), "copy" | "union" | "intersection" | "difference"
        | "symmetric_difference") => Some(Type::Set(e.clone())),
        (Some(Type::Set(e)), "pop") => Some((**e).clone()),
        _ => {
            let _ = one;
            None
        }
    }
}

fn infer_binop_type(op: BinOp, l: Option<Type>, r: Option<Type>) -> Option<Type> {
    match op {
        BinOp::Eq
        | BinOp::Ne
        | BinOp::Lt
        | BinOp::Gt
        | BinOp::Le
        | BinOp::Ge
        | BinOp::In
        | BinOp::NotIn => return Some(Type::Bool),
        BinOp::And | BinOp::Or => {
            return match (usable(&l), usable(&r)) {
                (Some(a), Some(b)) if a == b => Some(a),
                _ => None,
            };
        }
        _ => {}
    }
    let l = usable(&l)?;
    let r = usable(&r)?;
    let numeric = |t: &Type| matches!(t, Type::Int | Type::Float | Type::Bool);
    match op {
        BinOp::Add => match (&l, &r) {
            (Type::Str, Type::Str) => Some(Type::Str),
            (Type::Array(a), Type::Array(b)) if a == b => Some(Type::Array(a.clone())),
            (Type::Tuple(a), Type::Tuple(b)) => {
                let mut ts = a.clone();
                ts.extend(b.clone());
                Some(Type::Tuple(ts))
            }
            _ if numeric(&l) && numeric(&r) => {
                if l == Type::Float || r == Type::Float {
                    Some(Type::Float)
                } else {
                    Some(Type::Int)
                }
            }
            _ => None,
        },
        BinOp::Sub => {
            if numeric(&l) && numeric(&r) {
                if l == Type::Float || r == Type::Float {
                    Some(Type::Float)
                } else {
                    Some(Type::Int)
                }
            } else {
                None
            }
        }
        BinOp::Mul => match (&l, &r) {
            (Type::Str, Type::Int) | (Type::Int, Type::Str) => Some(Type::Str),
            (Type::Array(e), Type::Int) | (Type::Int, Type::Array(e)) => {
                Some(Type::Array(e.clone()))
            }
            _ if numeric(&l) && numeric(&r) => {
                if l == Type::Float || r == Type::Float {
                    Some(Type::Float)
                } else {
                    Some(Type::Int)
                }
            }
            _ => None,
        },
        BinOp::Div => {
            if numeric(&l) && numeric(&r) {
                Some(Type::Float)
            } else {
                None
            }
        }
        BinOp::FloorDiv | BinOp::Mod | BinOp::Pow => {
            if l == Type::Str && matches!(op, BinOp::Mod) {
                return Some(Type::Str);
            }
            if numeric(&l) && numeric(&r) {
                if l == Type::Float || r == Type::Float {
                    Some(Type::Float)
                } else {
                    Some(Type::Int)
                }
            } else {
                None
            }
        }
        BinOp::BitAnd | BinOp::BitOr | BinOp::BitXor => match (&l, &r) {
            (Type::Bool, Type::Bool) => Some(Type::Bool),
            (Type::Int | Type::Bool, Type::Int | Type::Bool) => Some(Type::Int),
            _ => None,
        },
        BinOp::Shl | BinOp::Shr => match (&l, &r) {
            (Type::Int | Type::Bool, Type::Int | Type::Bool) => Some(Type::Int),
            _ => None,
        },
        _ => None,
    }
}
