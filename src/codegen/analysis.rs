//! Pure AST static analyses: SoA escape detection, monotonic `while` stride verification,
//! Pythonic first-binding vs mutation/return variable collection, adaptive dual-mode type
//! specialization (`Tier 1` static native vs `Tier 2` `%ArchxAny`), and integer constant folding.

use std::collections::{HashMap, HashSet};

use crate::ast::*;

use super::*;
use super::soa_escape::*;

#[derive(Default, Clone)]
pub(super) struct AdaptiveHints {
    /// Variables reassigned to incompatible types across their lifetime (`name = "a"; name = 18`)
    /// or initialized to `None` -> automatically lowered to `%ArchxAny`.
    pub(super) dynamic_vars: HashSet<String>,
    /// Unannotated empty containers (`xs = []`, `d = {}`, `s = set()`) specialized to Tier-1
    /// unboxed native containers whenever all observed operations are type-consistent.
    pub(super) specialized_containers: HashMap<String, Type>,
}

pub(super) fn check_only_monotone_step(
    stmts: &[Stmt],
    idx: &str,
    full_body: &[Stmt],
    stride_out: &mut Option<StrideVal>,
    cg: &Codegen,
) -> bool {
    for s in stmts {
        match &s.kind {
            StmtKind::Assign {
                target: AssignTarget::Var(name),
                op,
                value,
            } if name == idx => {
                let add_rhs = match op {
                    Some(BinOp::Add) => Some(value),
                    None => match &value.kind {
                        ExprKind::Binary {
                            op: BinOp::Add,
                            lhs,
                            rhs,
                        } => {
                            if matches!(&lhs.kind, ExprKind::Var(v) if v == idx) {
                                Some(rhs.as_ref())
                            } else if matches!(&rhs.kind, ExprKind::Var(v) if v == idx) {
                                Some(lhs.as_ref())
                            } else {
                                None
                            }
                        }
                        _ => None,
                    },
                    _ => None,
                };
                let Some(step_expr) = add_rhs else {
                    return false;
                };
                let this_stride = if let Some(c) = eval_const_int(step_expr) {
                    if c <= 0 || c > MAX_ARRAY_LEN {
                        return false;
                    }
                    StrideVal::Const
                } else if let ExprKind::Var(sname) = &step_expr.kind {
                    if sname == idx || stmts_assign_var(full_body, sname) {
                        return false;
                    }
                    let Some(s_entry) = cg.lookup_var(sname) else {
                        return false;
                    };
                    if s_entry.ty != Type::Int {
                        return false;
                    }
                    StrideVal::Var(sname.clone())
                } else {
                    return false;
                };

                match stride_out {
                    None => *stride_out = Some(this_stride),
                    Some(prev) => match (&prev, &this_stride) {
                        (StrideVal::Const, StrideVal::Const) => {}
                        (StrideVal::Var(a), StrideVal::Var(b)) if a == b => {}
                        _ => return false,
                    },
                }
            }
            StmtKind::Assign { .. } => {}
            StmtKind::If {
                then_body,
                else_body,
                ..
            } => {
                if !check_only_monotone_step(then_body, idx, full_body, stride_out, cg) {
                    return false;
                }
                if let Some(eb) = else_body {
                    if !check_only_monotone_step(eb, idx, full_body, stride_out, cg) {
                        return false;
                    }
                }
            }
            StmtKind::Region { body } => {
                if !check_only_monotone_step(body, idx, full_body, stride_out, cg) {
                    return false;
                }
            }
            StmtKind::TupleAssign { targets, .. } if targets.iter().any(|t| t == idx) => {
                return false;
            }
            StmtKind::Match { cases, .. } => {
                for c in cases {
                    if !check_only_monotone_step(&c.body, idx, full_body, stride_out, cg) {
                        return false;
                    }
                }
            }
            // Exceptions can branch out of the loop body at any point; never use a proven
            // monotone stride across them without a dedicated proof.
            StmtKind::Try { .. } | StmtKind::Raise { .. } => {
                return false;
            }
            StmtKind::While { .. }
            | StmtKind::For { .. }
            | StmtKind::ForEach { .. }
            | StmtKind::ForEnumerate { .. }
            | StmtKind::ForDictItems { .. } => {
                return false;
            }
            _ => {}
        }
    }
    true
}

pub(super) fn stmts_use_region(stmts: &[Stmt]) -> bool {
    stmts.iter().any(|s| match &s.kind {
        StmtKind::Region { .. } => true,
        StmtKind::If {
            then_body,
            else_body,
            ..
        } => {
            stmts_use_region(then_body)
                || else_body.as_ref().is_some_and(|b| stmts_use_region(b))
        }
        StmtKind::While { body, .. }
        | StmtKind::For { body, .. }
        | StmtKind::ForEach { body, .. }
        | StmtKind::ForEnumerate { body, .. }
        | StmtKind::ForDictItems { body, .. } => stmts_use_region(body),
        StmtKind::Match { cases, .. } => cases.iter().any(|c| stmts_use_region(&c.body)),
        StmtKind::Try {
            body,
            handlers,
            else_body,
            finally_body,
        } => {
            stmts_use_region(body)
                || handlers.iter().any(|h| stmts_use_region(&h.body))
                || else_body.as_ref().is_some_and(|b| stmts_use_region(b))
                || finally_body.as_ref().is_some_and(|b| stmts_use_region(b))
        }
        _ => false,
    })
}

pub(super) fn stmts_contain_loop(stmts: &[Stmt]) -> bool {
    stmts.iter().any(|s| match &s.kind {
        StmtKind::While { .. }
        | StmtKind::For { .. }
        | StmtKind::ForEach { .. }
        | StmtKind::ForEnumerate { .. }
        | StmtKind::ForDictItems { .. } => true,
        StmtKind::If {
            then_body,
            else_body,
            ..
        } => {
            stmts_contain_loop(then_body)
                || else_body.as_ref().is_some_and(|b| stmts_contain_loop(b))
        }
        StmtKind::Match { cases, .. } => cases.iter().any(|c| stmts_contain_loop(&c.body)),
        StmtKind::Region { body } => stmts_contain_loop(body),
        StmtKind::Try {
            body,
            handlers,
            else_body,
            finally_body,
        } => {
            stmts_contain_loop(body)
                || handlers.iter().any(|h| stmts_contain_loop(&h.body))
                || else_body.as_ref().is_some_and(|b| stmts_contain_loop(b))
                || finally_body.as_ref().is_some_and(|b| stmts_contain_loop(b))
        }
        _ => false,
    })
}

pub(super) fn method_mutates_self(params: &[Param], stmts: &[Stmt]) -> bool {
    let base: HashSet<String> =
        ["append", "pop", "clear", "sort", "reverse", "extend", "insert", "remove", "add", "discard"]
            .into_iter()
            .map(String::from)
            .collect();
    collect_mutated_vars(params, stmts, &base).contains("self")
}

/// Scans for writes that mutate the *contents* of a container without rebinding the variable
/// (`xs[i] = v`, `self.items[i] = v`, `xs[i].field = v`). `walk_mutations` deliberately leaves
/// indexed writes out so loop-length checks can tell resizing from element updates, but function
/// parameters and `self` still need cloning whenever their contents can be modified (value
/// semantics: a callee mutating `xs[0]` must not change the caller's list).
/// Returns `Some(array_name)` when `expr` is exactly `len(<array_name>)`.
fn len_of_array(expr: &Expr) -> Option<&str> {
    if let ExprKind::Call { name, args } = &expr.kind {
        if name == "len" && args.len() == 1 {
            if let ExprKind::Var(arr) = &args[0].kind {
                return Some(arr);
            }
        }
    }
    None
}

/// Collects parameters whose *content* is mutated (element/field/slice/del writes), so the
/// codegen gives them an owned copy (value semantics) instead of borrowing the caller's buffer.
///
/// A `for i in 0..len(arr): arr[i] = ...` fill loop is the exception: it rewrites `arr` in place
/// through the caller's buffer, which is CPython's reference semantics (the benchmark suites and
/// conformance probes rely on this). Such a self-bounded fill must not force a clone, so the
/// parameter stays borrowed and the writes propagate. A mutation at any other index (including a
/// single dynamic `arr[i] = v` statement) still forces the clone.
fn collect_content_mutations(
    stmts: &[Stmt],
    params: &HashSet<String>,
    out: &mut HashSet<String>,
    // `Some((iv, bound_arr))` while walking the body of `for iv in 0..len(bound_arr): ...`.
    // Borrowed (and thus `Copy`) so it can be threaded through every recursive arm without moves.
    loop_fill: Option<(&str, &str)>,
) {
    for stmt in stmts {
        match &stmt.kind {
            StmtKind::Assign { target, .. } => match target {
                AssignTarget::Index { target: arr_expr, .. }
                | AssignTarget::Field { target: arr_expr, .. }
                | AssignTarget::Slice { target: arr_expr, .. } => {
                    if let Some(root) = root_var_of_expr(arr_expr) {
                        if params.contains(root) {
                            // Fill loop: `arr[iv] = ...` where `iv` is the current loop's
                            // induction variable and the loop is bounded by `len(arr)`.
                            if let AssignTarget::Index { index, .. } = target {
                                if let Some((iv, bound_arr)) = loop_fill {
                                    if bound_arr == root
                                        && matches!(&index.kind, ExprKind::Var(n) if n.as_str() == iv)
                                    {
                                        continue;
                                    }
                                }
                            }
                            out.insert(root.to_string());
                        }
                    }
                }
                AssignTarget::Var(_) => {}
            },
            StmtKind::DelIndex { target, .. } => {
                if let Some(root) = root_var_of_expr(target) {
                    if params.contains(root) {
                        out.insert(root.to_string());
                    }
                }
            }
            StmtKind::If {
                then_body,
                else_body,
                ..
            } => {
                collect_content_mutations(then_body, params, out, loop_fill);
                if let Some(eb) = else_body {
                    collect_content_mutations(eb, params, out, loop_fill);
                }
            }
            StmtKind::While { body, else_body, .. }
            | StmtKind::ForEach { body, else_body, .. }
            | StmtKind::ForEnumerate { body, else_body, .. }
            | StmtKind::ForDictItems { body, else_body, .. }
            | StmtKind::ForZip { body, else_body, .. }
            | StmtKind::ForTupleUnpack { body, else_body, .. } => {
                collect_content_mutations(body, params, out, loop_fill);
                if let Some(eb) = else_body {
                    collect_content_mutations(eb, params, out, loop_fill);
                }
            }
            StmtKind::For {
                var,
                end,
                body,
                else_body,
                ..
            } => {
                // A `for iv in 0..len(arr)` loop whose body fills `arr[iv]` is a self-bounded
                // fill; thread the (iv, arr) pair down so those writes are treated as reference.
                let fill = len_of_array(end).map(|arr| (var.as_str(), arr));
                collect_content_mutations(body, params, out, fill);
                if let Some(eb) = else_body {
                    collect_content_mutations(eb, params, out, fill);
                }
            }
            StmtKind::Match { cases, .. } => {
                for case in cases {
                    collect_content_mutations(&case.body, params, out, loop_fill);
                }
            }
            StmtKind::Try {
                body,
                handlers,
                else_body,
                finally_body,
            } => {
                collect_content_mutations(body, params, out, loop_fill);
                for h in handlers {
                    collect_content_mutations(&h.body, params, out, loop_fill);
                }
                if let Some(eb) = else_body {
                    collect_content_mutations(eb, params, out, loop_fill);
                }
                if let Some(fb) = finally_body {
                    collect_content_mutations(fb, params, out, loop_fill);
                }
            }
            StmtKind::Region { body } => {
                collect_content_mutations(body, params, out, loop_fill)
            }
            StmtKind::LocalFunc(f) => {
                collect_content_mutations(&f.body, params, out, None)
            }
            _ => {}
        }
    }
}

pub(super) fn collect_mutated_vars(
    params: &[Param],
    stmts: &[Stmt],
    mutating_methods: &HashSet<String>,
) -> HashSet<String> {
    let param_names: HashSet<String> = params.iter().map(|p| p.name.clone()).collect();
    let mut bound: HashSet<String> = param_names.clone();
    let mut mutated = HashSet::new();
    walk_mutations(stmts, &mut bound, &mut mutated, mutating_methods);
    collect_content_mutations(stmts, &param_names, &mut mutated, None);
    mutated
}

pub(super) fn collect_returned_vars(stmts: &[Stmt]) -> HashSet<String> {
    let mut set = HashSet::new();
    walk_returns(stmts, &mut set);
    set
}

pub(super) fn walk_returns(stmts: &[Stmt], set: &mut HashSet<String>) {
    for stmt in stmts {
        match &stmt.kind {
            StmtKind::Return(Some(expr)) => {
                if let ExprKind::Var(name) = &expr.kind {
                    set.insert(name.clone());
                }
            }
            StmtKind::If {
                then_body,
                else_body,
                ..
            } => {
                walk_returns(then_body, set);
                if let Some(eb) = else_body {
                    walk_returns(eb, set);
                }
            }
            StmtKind::While { body, .. }
            | StmtKind::For { body, .. }
            | StmtKind::ForEach { body, .. }
            | StmtKind::ForEnumerate { body, .. }
            | StmtKind::ForDictItems { body, .. }
            | StmtKind::Region { body } => walk_returns(body, set),
            StmtKind::Match { cases, .. } => {
                for c in cases {
                    walk_returns(&c.body, set);
                }
            }
            StmtKind::Try {
                body,
                handlers,
                else_body,
                finally_body,
            } => {
                walk_returns(body, set);
                for h in handlers {
                    walk_returns(&h.body, set);
                }
                if let Some(eb) = else_body {
                    walk_returns(eb, set);
                }
                if let Some(fb) = finally_body {
                    walk_returns(fb, set);
                }
            }
            _ => {}
        }
    }
}

pub(super) fn collect_pattern_binds(pat: &Pattern, out: &mut Vec<String>) {
    match pat {
        Pattern::Bind(name, _) => out.push(name.clone()),
        Pattern::Tuple(ps, _)
        | Pattern::Or(ps, _)
        | Pattern::EnumVariant { args: ps, .. } => {
            for p in ps {
                collect_pattern_binds(p, out);
            }
        }
        _ => {}
    }
}

pub(super) fn walk_mutations(
    stmts: &[Stmt],
    bound: &mut HashSet<String>,
    mutated: &mut HashSet<String>,
    mutating_methods: &HashSet<String>,
) {
    for stmt in stmts {
        match &stmt.kind {
            StmtKind::Let { name, value, .. } => {
                walk_expr_mutations(value, mutated, mutating_methods);
                bound.insert(name.clone());
            }
            StmtKind::Assign { target, op, value } => {
                walk_expr_mutations(value, mutated, mutating_methods);
                match target {
                    AssignTarget::Var(name) => {
                        if op.is_some() || bound.contains(name) {
                            mutated.insert(name.clone());
                        } else {
                            bound.insert(name.clone());
                        }
                    }
                    AssignTarget::Field { target: base, .. } => {
                        let root_base = matches!(
                            base.kind,
                            ExprKind::Var(_) | ExprKind::Field { .. }
                        );
                        if root_base {
                            if let Some(root) = root_var_of_expr(base) {
                                mutated.insert(root.to_string());
                            }
                        }
                        walk_expr_mutations(base, mutated, mutating_methods);
                    }
                    AssignTarget::Index { target: t, index } => {
                        if !matches!(t.kind, ExprKind::Var(_)) {
                            if let Some(root) = root_var_of_expr(t) {
                                mutated.insert(root.to_string());
                            }
                        }
                        walk_expr_mutations(t, mutated, mutating_methods);
                        walk_expr_mutations(index, mutated, mutating_methods);
                    }
                    AssignTarget::Slice {
                        target: t,
                        start,
                        stop,
                        step,
                    } => {
                        // Slice assignment writes a new vector header (length changes), so the
                        // root needs a mutable slot rather than immediate storage (AX-026).
                        if matches!(&t.kind, ExprKind::Var(_)) {
                            if let Some(root) = root_var_of_expr(t) {
                                mutated.insert(root.to_string());
                            }
                        }
                        walk_expr_mutations(t, mutated, mutating_methods);
                        for b in [start, stop, step].into_iter().flatten() {
                            walk_expr_mutations(b, mutated, mutating_methods);
                        }
                    }
                }
            }
            StmtKind::Expr(e) | StmtKind::Return(Some(e)) => {
                walk_expr_mutations(e, mutated, mutating_methods);
            }
            StmtKind::Assert { cond, msg } => {
                walk_expr_mutations(cond, mutated, mutating_methods);
                if let Some(m) = msg {
                    walk_expr_mutations(m, mutated, mutating_methods);
                }
            }
            // Pre-lift forms only: the monomorphizer removes LocalFunc before codegen.
            StmtKind::LocalFunc(func) => {
                for p in &func.params {
                    if let Some(d) = &p.default {
                        walk_expr_mutations(d, mutated, mutating_methods);
                    }
                }
                bound.insert(func.name.clone());
            }
            StmtKind::Del { name } => {
                bound.remove(name);
            }
            StmtKind::DelIndex { target, index } => {
                // `del xs[i]` shortens the vector: the root needs a mutable slot (AX-026).
                if matches!(&target.kind, ExprKind::Var(_)) {
                    if let Some(root) = root_var_of_expr(target) {
                        mutated.insert(root.to_string());
                    }
                }
                walk_expr_mutations(target, mutated, mutating_methods);
                walk_expr_mutations(index, mutated, mutating_methods);
            }
            // A module-level constant is never a local mutation target.
            StmtKind::Global { .. } => {}
            StmtKind::Return(None) | StmtKind::Pass | StmtKind::Break | StmtKind::Continue => {}
            StmtKind::If {
                cond,
                then_body,
                else_body,
            } => {
                walk_expr_mutations(cond, mutated, mutating_methods);
                let mut then_bound = bound.clone();
                walk_mutations(then_body, &mut then_bound, mutated, mutating_methods);
                if let Some(eb) = else_body {
                    let mut else_bound = bound.clone();
                    walk_mutations(eb, &mut else_bound, mutated, mutating_methods);
                }
            }
            StmtKind::While {
                cond,
                body,
                else_body,
            } => {
                walk_expr_mutations(cond, mutated, mutating_methods);
                let mut inner = bound.clone();
                walk_mutations(body, &mut inner, mutated, mutating_methods);
                if let Some(eb) = else_body {
                    let mut inner = bound.clone();
                    walk_mutations(eb, &mut inner, mutated, mutating_methods);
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
                mutated.insert(var.clone());
                walk_expr_mutations(start, mutated, mutating_methods);
                walk_expr_mutations(end, mutated, mutating_methods);
                if let Some(se) = step {
                    walk_expr_mutations(se, mutated, mutating_methods);
                }
                let mut inner = bound.clone();
                inner.insert(var.clone());
                walk_mutations(body, &mut inner, mutated, mutating_methods);
                if let Some(e) = else_body {
                    let mut eb_bound = inner.clone();
                    walk_mutations(e, &mut eb_bound, mutated, mutating_methods);
                }
            }
            StmtKind::ForEach {
                var,
                iter,
                body,
                else_body,
            } => {
                walk_expr_mutations(iter, mutated, mutating_methods);
                let mut inner = bound.clone();
                // Python loop variables leak out of the loop, so keep them bound afterwards.
                if bound.contains(var) {
                    walk_mutations(body, bound, mutated, mutating_methods);
                } else {
                    inner.insert(var.clone());
                    walk_mutations(body, &mut inner, mutated, mutating_methods);
                }
                if let Some(e) = else_body {
                    let mut eb_bound = inner.clone();
                    walk_mutations(e, &mut eb_bound, mutated, mutating_methods);
                }
                bound.insert(var.clone());
            }
            StmtKind::ForEnumerate {
                idx_var,
                elem_var,
                iter,
                start,
                body,
                else_body,
            } => {
                walk_expr_mutations(iter, mutated, mutating_methods);
                if let Some(st) = start {
                    walk_expr_mutations(st, mutated, mutating_methods);
                }
                let mut inner = bound.clone();
                inner.insert(idx_var.clone());
                inner.insert(elem_var.clone());
                walk_mutations(body, &mut inner, mutated, mutating_methods);
                if let Some(e) = else_body {
                    let mut eb_bound = inner.clone();
                    walk_mutations(e, &mut eb_bound, mutated, mutating_methods);
                }
                bound.insert(idx_var.clone());
                bound.insert(elem_var.clone());
            }
            StmtKind::ForDictItems {
                key_var,
                val_var,
                dict,
                body,
                else_body,
            } => {
                walk_expr_mutations(dict, mutated, mutating_methods);
                let mut inner = bound.clone();
                inner.insert(key_var.clone());
                inner.insert(val_var.clone());
                walk_mutations(body, &mut inner, mutated, mutating_methods);
                if let Some(e) = else_body {
                    let mut eb_bound = inner.clone();
                    walk_mutations(e, &mut eb_bound, mutated, mutating_methods);
                }
                bound.insert(key_var.clone());
                bound.insert(val_var.clone());
            }
            StmtKind::TupleAssign { targets, value } => {
                walk_expr_mutations(value, mutated, mutating_methods);
                for name in targets {
                    if bound.contains(name) {
                        mutated.insert(name.clone());
                    } else {
                        bound.insert(name.clone());
                    }
                }
            }
            StmtKind::Match { subject, cases } => {
                walk_expr_mutations(subject, mutated, mutating_methods);
                for c in cases {
                    let mut inner = bound.clone();
                    let mut pbinds = Vec::new();
                    collect_pattern_binds(&c.pattern, &mut pbinds);
                    for pb in pbinds {
                        inner.insert(pb);
                    }
                    if let Some(g) = &c.guard {
                        walk_expr_mutations(g, mutated, mutating_methods);
                    }
                    walk_mutations(&c.body, &mut inner, mutated, mutating_methods);
                }
            }
            StmtKind::ForZip {
                vars,
                iters,
                body,
                else_body,
            } => {
                for it in iters {
                    walk_expr_mutations(it, mutated, mutating_methods);
                }
                let mut inner = bound.clone();
                for v in vars {
                    inner.insert(v.clone());
                }
                walk_mutations(body, &mut inner, mutated, mutating_methods);
                if let Some(e) = else_body {
                    let mut eb_bound = inner.clone();
                    walk_mutations(e, &mut eb_bound, mutated, mutating_methods);
                }
                for v in vars {
                    bound.insert(v.clone());
                }
            }
            StmtKind::ForTupleUnpack {
                vars,
                iter,
                body,
                else_body,
            } => {
                walk_expr_mutations(iter, mutated, mutating_methods);
                let mut inner = bound.clone();
                for v in vars {
                    inner.insert(v.clone());
                }
                walk_mutations(body, &mut inner, mutated, mutating_methods);
                if let Some(e) = else_body {
                    let mut eb_bound = inner.clone();
                    walk_mutations(e, &mut eb_bound, mutated, mutating_methods);
                }
                for v in vars {
                    bound.insert(v.clone());
                }
            }
            StmtKind::Region { body } => {
                let mut inner = bound.clone();
                walk_mutations(body, &mut inner, mutated, mutating_methods);
            }
            StmtKind::Raise { exc } => {
                if let Some(e) = exc {
                    walk_expr_mutations(e, mutated, mutating_methods);
                }
            }
            StmtKind::Try {
                body,
                handlers,
                else_body,
                finally_body,
            } => {
                // Every clause can assign/mutate outer names; a new binding inside any clause is
                // treated like an if-branch binding (conservative for slot/drop planning).
                let mut inner = bound.clone();
                walk_mutations(body, &mut inner, mutated, mutating_methods);
                for h in handlers {
                    let mut hb = bound.clone();
                    if let Some(hn) = &h.name {
                        hb.insert(hn.clone());
                    }
                    walk_mutations(&h.body, &mut hb, mutated, mutating_methods);
                }
                if let Some(eb) = else_body {
                    let mut eb_bound = bound.clone();
                    walk_mutations(eb, &mut eb_bound, mutated, mutating_methods);
                }
                if let Some(fb) = finally_body {
                    let mut fb_bound = bound.clone();
                    walk_mutations(fb, &mut fb_bound, mutated, mutating_methods);
                }
                // Names bound by `try`/`else`/`finally` remain function-scoped afterwards.
                bound.extend(inner.difference(&bound.clone()).cloned());
            }
        }
    }
}

pub(super) fn walk_expr_mutations(
    expr: &Expr,
    set: &mut HashSet<String>,
    mutating_methods: &HashSet<String>,
) {
    match &expr.kind {
        ExprKind::CompareChain(operands) => {
            for (e, _) in operands {
                walk_expr_mutations(e, set, mutating_methods);
            }
        }
        ExprKind::PercentFormat { args, .. } => walk_expr_mutations(args, set, mutating_methods),
        ExprKind::Call { name, args } => {
            if (name == "push" || name == "pop") && !args.is_empty() {
                if let ExprKind::Var(arr_name) = &args[0].kind {
                    set.insert(arr_name.clone());
                }
            }
            for a in args {
                walk_expr_mutations(a, set, mutating_methods);
            }
        }
        ExprKind::CallKw {
            pos_args, kw_args, ..
        } => {
            for a in pos_args {
                walk_expr_mutations(a, set, mutating_methods);
            }
            for (_, v, _) in kw_args {
                walk_expr_mutations(v, set, mutating_methods);
            }
        }
        ExprKind::MethodCall {
            target,
            method,
            args,
        } => {
            if mutating_methods.contains(method) {
                if let Some(root) = root_var_of_expr(target) {
                    set.insert(root.to_string());
                }
            }
            walk_expr_mutations(target, set, mutating_methods);
            for a in args {
                walk_expr_mutations(a, set, mutating_methods);
            }
        }
        ExprKind::FString(parts) => {
            for p in parts {
                match p {
                    FStrPart::Expr(e) | FStrPart::Formatted { expr: e, .. } => {
                        walk_expr_mutations(e, set, mutating_methods);
                        if let FStrPart::Formatted { spec: Some(parts), .. } = p {
                            for sp in parts {
                                if let FStrSpecPart::Expr(e) = sp {
                                    walk_expr_mutations(e, set, mutating_methods);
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
            walk_expr_mutations(then_expr, set, mutating_methods);
            walk_expr_mutations(cond, set, mutating_methods);
            walk_expr_mutations(else_expr, set, mutating_methods);
        }
        ExprKind::Unary { expr: inner, .. } | ExprKind::Field { target: inner, .. } => {
            walk_expr_mutations(inner, set, mutating_methods)
        }
        ExprKind::Binary { lhs, rhs, .. } => {
            walk_expr_mutations(lhs, set, mutating_methods);
            walk_expr_mutations(rhs, set, mutating_methods);
        }
        ExprKind::Index { target, index } => {
            walk_expr_mutations(target, set, mutating_methods);
            walk_expr_mutations(index, set, mutating_methods);
        }
        ExprKind::Slice {
            target,
            start,
            stop,
            step,
        } => {
            walk_expr_mutations(target, set, mutating_methods);
            if let Some(s) = start {
                walk_expr_mutations(s, set, mutating_methods);
            }
            if let Some(e) = stop {
                walk_expr_mutations(e, set, mutating_methods);
            }
            if let Some(st) = step {
                walk_expr_mutations(st, set, mutating_methods);
            }
        }
        ExprKind::ArrayLit(elems) | ExprKind::SetLit(elems) | ExprKind::TupleLit(elems) => {
            for e in elems {
                walk_expr_mutations(e, set, mutating_methods);
            }
        }
        ExprKind::DictLit(pairs) => {
            for (k, v) in pairs {
                walk_expr_mutations(k, set, mutating_methods);
                walk_expr_mutations(v, set, mutating_methods);
            }
        }
        ExprKind::ArrayRepeat { value, count, .. } => {
            walk_expr_mutations(value, set, mutating_methods);
            walk_expr_mutations(count, set, mutating_methods);
        }
        ExprKind::MethodCallKw {
            target,
            method,
            pos_args,
            kw_args,
        } => {
            if mutating_methods.contains(method) {
                if let Some(root) = root_var_of_expr(target) {
                    set.insert(root.to_string());
                }
            }
            walk_expr_mutations(target, set, mutating_methods);
            for a in pos_args {
                walk_expr_mutations(a, set, mutating_methods);
            }
            for (_, v, _) in kw_args {
                walk_expr_mutations(v, set, mutating_methods);
            }
        }
        ExprKind::CallGeneric {
            pos_args, kw_args, ..
        } => {
            for a in pos_args {
                walk_expr_mutations(a, set, mutating_methods);
            }
            for (_, v, _) in kw_args {
                walk_expr_mutations(v, set, mutating_methods);
            }
        }
        ExprKind::CallExpr { callee, args } => {
            walk_expr_mutations(callee, set, mutating_methods);
            for a in args {
                walk_expr_mutations(a, set, mutating_methods);
            }
        }
        ExprKind::ListComp { elt, clauses }
        | ExprKind::SetComp { elt, clauses }
        | ExprKind::GenExpr { elt, clauses } => {
            walk_expr_mutations(elt, set, mutating_methods);
            walk_comp_clause_mutations(clauses, set, mutating_methods);
        }
        ExprKind::DictComp { key, val, clauses } => {
            walk_expr_mutations(key, set, mutating_methods);
            walk_expr_mutations(val, set, mutating_methods);
            walk_comp_clause_mutations(clauses, set, mutating_methods);
        }
        ExprKind::Lambda { body, .. } => walk_expr_mutations(body, set, mutating_methods),
        ExprKind::Closure { captures, .. } => {
            for c in captures {
                walk_expr_mutations(c, set, mutating_methods);
            }
        }
        ExprKind::Try { expr } => walk_expr_mutations(expr, set, mutating_methods),
        ExprKind::Starred(inner) => walk_expr_mutations(inner, set, mutating_methods),
        ExprKind::Int(_)
        | ExprKind::BigInt(_)
        | ExprKind::Float(_)
        | ExprKind::Bool(_)
        | ExprKind::NoneLit
        | ExprKind::Str(_)
        | ExprKind::Var(_) => {}
    }
}

pub(super) fn walk_comp_clause_mutations(
    clauses: &[CompClause],
    set: &mut HashSet<String>,
    mutating_methods: &HashSet<String>,
) {
    for c in clauses {
        walk_expr_mutations(&c.iter, set, mutating_methods);
        for cond in &c.conds {
            walk_expr_mutations(cond, set, mutating_methods);
        }
    }
}

pub(super) fn stmts_assign_var(stmts: &[Stmt], name: &str) -> bool {
    stmts.iter().any(|s| match &s.kind {
        StmtKind::Assign {
            target: AssignTarget::Var(v),
            ..
        } => v == name,
        StmtKind::If {
            then_body,
            else_body,
            ..
        } => {
            stmts_assign_var(then_body, name)
                || else_body.as_ref().is_some_and(|b| stmts_assign_var(b, name))
        }
        StmtKind::While { body, .. }
        | StmtKind::For { body, .. }
        | StmtKind::ForEach { body, .. }
        | StmtKind::ForEnumerate { body, .. }
        | StmtKind::ForDictItems { body, .. }
        | StmtKind::ForZip { body, .. }
        | StmtKind::ForTupleUnpack { body, .. }
        | StmtKind::Region { body } => stmts_assign_var(body, name),
        StmtKind::TupleAssign { targets, .. } => targets.iter().any(|t| t == name),
        StmtKind::Match { cases, .. } => cases.iter().any(|c| stmts_assign_var(&c.body, name)),
        StmtKind::Try {
            body,
            handlers,
            else_body,
            finally_body,
        } => {
            stmts_assign_var(body, name)
                || handlers.iter().any(|h| stmts_assign_var(&h.body, name))
                || else_body.as_ref().is_some_and(|b| stmts_assign_var(b, name))
                || finally_body.as_ref().is_some_and(|b| stmts_assign_var(b, name))
        }
        _ => false,
    })
}

pub(super) fn stmts_mutate_array_len(
    stmts: &[Stmt],
    arr_name: &str,
    mutating_methods: &HashSet<String>,
) -> bool {
    let mut bound = HashSet::new();
    bound.insert(arr_name.to_string());
    let mut mutated = HashSet::new();
    walk_mutations(stmts, &mut bound, &mut mutated, mutating_methods);
    mutated.contains(arr_name)
}

// ---------------- Adaptive Tiered Type Specialization ------------------------

pub(super) fn eval_const_int(expr: &Expr) -> Option<i64> {
    match &expr.kind {
        ExprKind::Int(v) => Some(*v),
        ExprKind::Unary {
            op: UnOp::Neg,
            expr: inner,
        } => eval_const_int(inner)?.checked_neg(),
        ExprKind::Binary { op, lhs, rhs } => {
            let a = eval_const_int(lhs)?;
            let b = eval_const_int(rhs)?;
            match op {
                BinOp::Add => a.checked_add(b),
                BinOp::Sub => a.checked_sub(b),
                BinOp::Mul => a.checked_mul(b),
                BinOp::Div if b != 0 => a.checked_div(b),
                BinOp::FloorDiv if b != 0 => {
                    let q = a.checked_div(b)?;
                    let r = a.checked_rem(b)?;
                    if r != 0 && (a ^ b) < 0 {
                        q.checked_sub(1)
                    } else {
                        Some(q)
                    }
                }
                BinOp::Pow if (0..=62).contains(&b) => a.checked_pow(b as u32),
                BinOp::Mod if b != 0 => a.checked_rem(b),
                _ => None,
            }
        }
        _ => None,
    }
}

/// True when the block contains a `break` that would exit the enclosing loop (nested loops are
/// skipped: their `break`s bind to themselves).
pub(super) fn stmts_contain_break(stmts: &[Stmt]) -> bool {
    stmts.iter().any(|s| match &s.kind {
        StmtKind::Break => true,
        StmtKind::If {
            then_body,
            else_body,
            ..
        } => {
            stmts_contain_break(then_body)
                || else_body.as_ref().is_some_and(|b| stmts_contain_break(b))
        }
        StmtKind::For { body, else_body, .. } | StmtKind::ForEach { body, else_body, .. } => {
            else_body.as_ref().is_some_and(|b| stmts_contain_break(b)) && {
                let _ = body;
                false
            }
        }
        StmtKind::While { body, .. }
        | StmtKind::ForEnumerate { body, .. }
        | StmtKind::ForDictItems { body, .. }
        | StmtKind::ForZip { body, .. }
        | StmtKind::ForTupleUnpack { body, .. } => {
            let _ = body;
            false
        }
        StmtKind::Match { cases, .. } => cases.iter().any(|c| stmts_contain_break(&c.body)),
        StmtKind::Region { body } => stmts_contain_break(body),
        StmtKind::Try {
            body,
            handlers,
            else_body,
            finally_body,
        } => {
            stmts_contain_break(body)
                || handlers.iter().any(|h| stmts_contain_break(&h.body))
                || else_body.as_ref().is_some_and(|b| stmts_contain_break(b))
                || finally_body.as_ref().is_some_and(|b| stmts_contain_break(b))
        }
        _ => false,
    })
}

/// Names that a `del` removes from a function's scope. Codegen never gives a deleted name a slot
/// (or the pointer type would flip between `str` and `list[int]` on rebinding), and `del` is a
/// no-op for them: they exist only to make the name undefined again.
pub(super) fn collect_deleted_vars(stmts: &[Stmt]) -> HashSet<String> {
    let mut out = HashSet::new();
    for s in stmts {
        match &s.kind {
            StmtKind::LocalFunc(_) => {}
            StmtKind::Del { name } => {
                out.insert(name.clone());
            }
            StmtKind::DelIndex { .. } => {}
            StmtKind::If {
                then_body,
                else_body,
                ..
            } => {
                out.extend(collect_deleted_vars(then_body));
                if let Some(eb) = else_body {
                    out.extend(collect_deleted_vars(eb));
                }
            }
            StmtKind::While { body, .. }
            | StmtKind::For { body, .. }
            | StmtKind::ForEach { body, .. }
            | StmtKind::ForEnumerate { body, .. }
            | StmtKind::ForDictItems { body, .. }
            | StmtKind::ForZip { body, .. }
            | StmtKind::ForTupleUnpack { body, .. }
            | StmtKind::Region { body } => out.extend(collect_deleted_vars(body)),
            StmtKind::Match { cases, .. } => {
                for c in cases {
                    out.extend(collect_deleted_vars(&c.body));
                }
            }
            StmtKind::Try {
                body,
                handlers,
                else_body,
                finally_body,
            } => {
                out.extend(collect_deleted_vars(body));
                for h in handlers {
                    out.extend(collect_deleted_vars(&h.body));
                }
                if let Some(eb) = else_body {
                    out.extend(collect_deleted_vars(eb));
                }
                if let Some(fb) = finally_body {
                    out.extend(collect_deleted_vars(fb));
                }
            }
            _ => {}
        }
    }
    out
}
