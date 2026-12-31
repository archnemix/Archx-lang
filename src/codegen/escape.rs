//! AX-094: Escape analysis for non-escaping local bindings.
//!
//! This is a pure AST analysis (no type checking) that classifies each local binding of a
//! function body as a candidate for stack or frame-region promotion. A binding is promotable only
//! when the value it owns never escapes its defining frame:
//!
//! * never returned directly or stored in a returned composite,
//! * never stored into a struct/container/global/outer slot,
//! * never passed to a user call / mutating method / closure capture,
//! * never captured by a lambda/closure,
//! * never mutated through a growing list operation or slice assignment.
//!
//! Read-only uses (`len`, `print`, indexing, iteration, arithmetic, comparisons, f-strings,
//! pure string methods, element assignment on a non-growing list, etc.) are allowed: those
//! operations either read the storage or copy it into fresh heap/SSO storage before the value
//! could outlive the frame. Codegen still tags promoted storage with the existing region-marker
//! conventions (negative capacity, region string tag 2), so a missed escape cannot be mistaken
//! for heap ownership by drop/clone/promotion helpers.

use std::collections::{HashMap, HashSet};

use crate::ast::*;
use crate::diag::Span;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(super) struct BindingKey {
    pub(super) name: String,
    pub(super) line: usize,
    pub(super) col: usize,
}

impl BindingKey {
    pub(super) fn new(name: &str, span: Span) -> Self {
        Self {
            name: name.to_string(),
            line: span.line,
            col: span.col,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub(super) struct BindingPromo {
    /// The initializer is a list literal/repeat. Codegen decides stack vs heap/region from the
    /// concrete element type and constant capacity.
    pub(super) list_candidate: bool,
    /// The value does not escape the function and is not bound inside a loop body (so a
    /// function-scoped region cannot accumulate one allocation per iteration).
    pub(super) region_ok: bool,
    /// The value does not escape the function; stack promotion (fixed-size list) is legal.
    pub(super) stack_ok: bool,
}

#[derive(Clone, Debug, Default)]
pub(super) struct EscapePlan {
    bindings: HashMap<BindingKey, BindingPromo>,
}

impl EscapePlan {
    pub(super) fn lookup(&self, name: &str, span: Span) -> Option<&BindingPromo> {
        self.bindings.get(&BindingKey::new(name, span))
    }
}

struct BindingState {
    key: BindingKey,
    list_candidate: bool,
    in_loop: bool,
    escaped: bool,
}

/// Methods that mutate a list/set/dict in place. The codegen's own mutating-method set is passed
/// too, so custom class methods that mutate `self` are treated conservatively.
const LIST_GROWTH_METHODS: &[&str] = &[
    "append",
    "extend",
    "insert",
    "remove",
    "clear",
    "pop",
    "sort",
    "reverse",
    "add",
    "discard",
    "update",
];

/// Builtins whose arguments are only read (formatted, measured, hashed, iterated) or copied into
/// fresh heap/SSO storage by the callee. Anything not listed is treated as an escaping call.
const READ_ONLY_BUILTINS: &[&str] = &[
    "len",
    "print",
    "str",
    "repr",
    "type",
    "isinstance",
    "abs",
    "min",
    "max",
    "sum",
    "enumerate",
    "zip",
    "range",
    "divmod",
    "round",
    "hex",
    "oct",
    "bin",
    "chr",
    "ord",
    "sqrt",
];

struct Analyzer<'a> {
    scopes: Vec<HashMap<String, Option<usize>>>,
    bindings: Vec<BindingState>,
    loop_depth: usize,
    mutating_methods: &'a HashSet<String>,
}

impl<'a> Analyzer<'a> {
    fn new(mutating_methods: &'a HashSet<String>) -> Self {
        Self {
            scopes: vec![HashMap::new()],
            bindings: Vec::new(),
            loop_depth: 0,
            mutating_methods,
        }
    }

    fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    fn bind_non_candidate(&mut self, name: &str) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name.to_string(), None);
        }
    }

    fn resolve(&self, name: &str) -> Option<usize> {
        for scope in self.scopes.iter().rev() {
            if let Some(entry) = scope.get(name) {
                return *entry;
            }
        }
        None
    }

    fn mark_name_escaped(&mut self, name: &str) {
        if let Some(idx) = self.resolve(name) {
            self.bindings[idx].escaped = true;
        }
    }

    fn add_binding(&mut self, key: BindingKey, list_candidate: bool) {
        let idx = self.bindings.len();
        self.bindings.push(BindingState {
            key: key.clone(),
            list_candidate,
            in_loop: self.loop_depth > 0,
            escaped: false,
        });
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(key.name.clone(), Some(idx));
        }
    }

    /// Marks every candidate variable referenced anywhere inside `expr` as escaped. Used for
    /// closure captures and callees where a shallow analysis cannot prove ownership stays local.
    fn mark_refs_escaped(&mut self, expr: &Expr) {
        match &expr.kind {
            ExprKind::Var(name) => self.mark_name_escaped(name),
            ExprKind::Int(_)
            | ExprKind::BigInt(_)
            | ExprKind::Float(_)
            | ExprKind::Bool(_)
            | ExprKind::NoneLit
            | ExprKind::Str(_) => {}
            ExprKind::FString(parts) => {
                for p in parts {
                    match p {
                        FStrPart::Lit(_) => {}
                        FStrPart::Expr(e) => self.mark_refs_escaped(e),
                        FStrPart::Formatted { expr: e, spec, .. } => {
                            self.mark_refs_escaped(e);
                            if let Some(parts) = spec {
                                for sp in parts {
                                    if let FStrSpecPart::Expr(e) = sp {
                                        self.mark_refs_escaped(e);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            ExprKind::Try { expr } => self.mark_refs_escaped(expr),
            ExprKind::CompareChain(operands) => {
                for (e, _) in operands {
                    self.mark_refs_escaped(e);
                }
            }
            ExprKind::PercentFormat { args, .. } => self.mark_refs_escaped(args),
            ExprKind::Index { target, index } => {
                self.mark_refs_escaped(target);
                self.mark_refs_escaped(index);
            }
            ExprKind::Slice {
                target,
                start,
                stop,
                step,
            } => {
                self.mark_refs_escaped(target);
                for b in [start, stop, step].into_iter().flatten() {
                    self.mark_refs_escaped(b);
                }
            }
            ExprKind::Field { target, .. } => self.mark_refs_escaped(target),
            ExprKind::MethodCall { target, args, .. } => {
                self.mark_refs_escaped(target);
                for a in args {
                    self.mark_refs_escaped(a);
                }
            }
            ExprKind::MethodCallKw {
                target,
                pos_args,
                kw_args,
                ..
            } => {
                self.mark_refs_escaped(target);
                for a in pos_args {
                    self.mark_refs_escaped(a);
                }
                for (_, v, _) in kw_args {
                    self.mark_refs_escaped(v);
                }
            }
            ExprKind::Call { args, .. } => {
                for a in args {
                    self.mark_refs_escaped(a);
                }
            }
            ExprKind::CallKw {
                pos_args, kw_args, ..
            }
            | ExprKind::CallGeneric {
                pos_args, kw_args, ..
            } => {
                for a in pos_args {
                    self.mark_refs_escaped(a);
                }
                for (_, v, _) in kw_args {
                    self.mark_refs_escaped(v);
                }
            }
            ExprKind::CallExpr { callee, args } => {
                self.mark_refs_escaped(callee);
                for a in args {
                    self.mark_refs_escaped(a);
                }
            }
            ExprKind::Starred(inner) => self.mark_refs_escaped(inner),
            ExprKind::IfExpr {
                then_expr,
                cond,
                else_expr,
            } => {
                self.mark_refs_escaped(then_expr);
                self.mark_refs_escaped(cond);
                self.mark_refs_escaped(else_expr);
            }
            ExprKind::Binary { lhs, rhs, .. } => {
                self.mark_refs_escaped(lhs);
                self.mark_refs_escaped(rhs);
            }
            ExprKind::Unary { expr, .. } => self.mark_refs_escaped(expr),
            ExprKind::ArrayLit(es) | ExprKind::SetLit(es) | ExprKind::TupleLit(es) => {
                for e in es {
                    self.mark_refs_escaped(e);
                }
            }
            ExprKind::DictLit(pairs) => {
                for (k, v) in pairs {
                    self.mark_refs_escaped(k);
                    self.mark_refs_escaped(v);
                }
            }
            ExprKind::ArrayRepeat { value, count, .. } => {
                self.mark_refs_escaped(value);
                self.mark_refs_escaped(count);
            }
            ExprKind::ListComp { elt, clauses }
            | ExprKind::SetComp { elt, clauses }
            | ExprKind::GenExpr { elt, clauses } => {
                self.mark_refs_escaped(elt);
                for c in clauses {
                    self.mark_refs_escaped(&c.iter);
                    for cond in &c.conds {
                        self.mark_refs_escaped(cond);
                    }
                }
            }
            ExprKind::DictComp { key, val, clauses } => {
                self.mark_refs_escaped(key);
                self.mark_refs_escaped(val);
                for c in clauses {
                    self.mark_refs_escaped(&c.iter);
                    for cond in &c.conds {
                        self.mark_refs_escaped(cond);
                    }
                }
            }
            ExprKind::Lambda { .. } => self.escape_all_visible(),
            ExprKind::Closure { captures, .. } => {
                self.escape_all_visible();
                for c in captures {
                    self.mark_refs_escaped(c);
                }
            }
        }
    }

    fn escape_all_visible(&mut self) {
        let mut seen = HashSet::new();
        for scope in self.scopes.iter().rev() {
            for (name, slot) in scope {
                if slot.is_some() && seen.insert(name.clone()) {
                    if let Some(idx) = *slot {
                        self.bindings[idx].escaped = true;
                    }
                }
            }
        }
    }

    /// Root variable of an expression used as an assignment/target path.
    fn simple_root_var<'e>(&self, expr: &'e Expr) -> Option<&'e str> {
        match &expr.kind {
            ExprKind::Var(name) => Some(name),
            ExprKind::Index { target, .. }
            | ExprKind::Field { target, .. }
            | ExprKind::Slice { target, .. } => self.simple_root_var(target),
            ExprKind::IfExpr {
                then_expr,
                else_expr,
                ..
            } => self
                .simple_root_var(then_expr)
                .or_else(|| self.simple_root_var(else_expr)),
            _ => None,
        }
    }

    /// Marks candidates that are themselves the stored value (a bare variable or an if-expression
    /// choosing one). Index/field/slice reads are copies handled by the ordinary clone path and
    /// do not make the source container escape.
    fn mark_direct_value_escape(&mut self, expr: &Expr) {
        match &expr.kind {
            ExprKind::Var(name) => self.mark_name_escaped(name),
            ExprKind::IfExpr {
                then_expr,
                else_expr,
                cond,
            } => {
                self.mark_direct_value_escape(then_expr);
                self.mark_direct_value_escape(else_expr);
                self.walk_expr(cond);
            }
            _ => {}
        }
    }

    /// Marks candidate roots whose value is being stored/copied as a whole (RHS of an assignment,
    /// initializer value, container element, or call argument). Arithmetic/method results are fresh
    /// values and do not leak their operands.
    fn mark_value_escaped(&mut self, expr: &Expr) {
        match &expr.kind {
            ExprKind::Var(name) => self.mark_name_escaped(name),
            ExprKind::IfExpr {
                then_expr,
                else_expr,
                cond,
            } => {
                self.mark_value_escaped(then_expr);
                self.mark_value_escaped(else_expr);
                self.walk_expr(cond);
            }
            ExprKind::Try { expr } => self.mark_value_escaped(expr),
            ExprKind::ArrayLit(es) | ExprKind::SetLit(es) | ExprKind::TupleLit(es) => {
                for e in es {
                    self.mark_direct_value_escape(e);
                    self.walk_expr(e);
                }
            }
            ExprKind::DictLit(pairs) => {
                for (k, v) in pairs {
                    for e in [k, v] {
                        self.mark_direct_value_escape(e);
                        self.walk_expr(e);
                    }
                }
            }
            ExprKind::ArrayRepeat { value, count, .. } => {
                self.mark_direct_value_escape(value);
                self.walk_expr(value);
                self.walk_expr(count);
            }
            _ => self.walk_expr(expr),
        }
    }

    /// Read-only expression walk: traverses operands and marks bindings escaped only when an
    /// operation may retain the value (user calls, mutating methods, closures, ...).
    fn walk_expr(&mut self, expr: &Expr) {
        match &expr.kind {
            ExprKind::Int(_)
            | ExprKind::BigInt(_)
            | ExprKind::Float(_)
            | ExprKind::Bool(_)
            | ExprKind::NoneLit
            | ExprKind::Str(_)
            | ExprKind::Var(_) => {}
            ExprKind::FString(parts) => {
                for p in parts {
                    match p {
                        FStrPart::Lit(_) => {}
                        FStrPart::Expr(e) => self.walk_expr(e),
                        FStrPart::Formatted { expr: e, spec, .. } => {
                            self.walk_expr(e);
                            if let Some(parts) = spec {
                                for sp in parts {
                                    if let FStrSpecPart::Expr(e) = sp {
                                        self.walk_expr(e);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            ExprKind::Try { expr } => self.walk_expr(expr),
            ExprKind::CompareChain(operands) => {
                for (e, _) in operands {
                    self.walk_expr(e);
                }
            }
            ExprKind::PercentFormat { args, .. } => self.walk_expr(args),
            ExprKind::Index { target, index } => {
                self.walk_expr(target);
                self.walk_expr(index);
            }
            ExprKind::Slice {
                target,
                start,
                stop,
                step,
            } => {
                self.walk_expr(target);
                for b in [start, stop, step].into_iter().flatten() {
                    self.walk_expr(b);
                }
            }
            ExprKind::Field { target, .. } => self.walk_expr(target),
            ExprKind::MethodCall {
                target,
                method,
                args,
            } => {
                if self.is_mutating_method(method) {
                    self.mark_refs_escaped(target);
                } else {
                    self.walk_expr(target);
                }
                for a in args {
                    // Direct candidates supplied as arguments conservatively escape, while fresh
                    // computed results (e.g. `s + "x"`) do not leak their operands.
                    self.mark_value_escaped(a);
                }
            }
            ExprKind::MethodCallKw {
                target,
                method,
                pos_args,
                kw_args,
            } => {
                if self.is_mutating_method(method) {
                    self.mark_refs_escaped(target);
                } else {
                    self.walk_expr(target);
                }
                for a in pos_args {
                    self.mark_value_escaped(a);
                }
                for (_, v, _) in kw_args {
                    self.mark_value_escaped(v);
                }
            }
            ExprKind::Call { name, args } => {
                if READ_ONLY_BUILTINS.contains(&name.as_str()) {
                    for a in args {
                        self.walk_expr(a);
                    }
                } else {
                    for a in args {
                        self.mark_value_escaped(a);
                    }
                }
            }
            ExprKind::CallKw {
                name,
                pos_args,
                kw_args,
            } => {
                if READ_ONLY_BUILTINS.contains(&name.as_str()) {
                    for a in pos_args {
                        self.walk_expr(a);
                    }
                    for (_, v, _) in kw_args {
                        self.walk_expr(v);
                    }
                } else {
                    for a in pos_args {
                        self.mark_value_escaped(a);
                    }
                    for (_, v, _) in kw_args {
                        self.mark_value_escaped(v);
                    }
                }
            }
            ExprKind::CallGeneric {
                name,
                pos_args,
                kw_args,
                ..
            } => {
                if READ_ONLY_BUILTINS.contains(&name.as_str()) {
                    for a in pos_args {
                        self.walk_expr(a);
                    }
                    for (_, v, _) in kw_args {
                        self.walk_expr(v);
                    }
                } else {
                    for a in pos_args {
                        self.mark_value_escaped(a);
                    }
                    for (_, v, _) in kw_args {
                        self.mark_value_escaped(v);
                    }
                }
            }
            ExprKind::CallExpr { callee, args } => {
                self.mark_refs_escaped(callee);
                for a in args {
                    self.mark_value_escaped(a);
                }
            }
            ExprKind::Starred(inner) => self.mark_value_escaped(inner),
            ExprKind::IfExpr {
                then_expr,
                cond,
                else_expr,
            } => {
                self.walk_expr(then_expr);
                self.walk_expr(cond);
                self.walk_expr(else_expr);
            }
            ExprKind::Binary { lhs, rhs, .. } => {
                self.walk_expr(lhs);
                self.walk_expr(rhs);
            }
            ExprKind::Unary { expr, .. } => self.walk_expr(expr),
            ExprKind::ArrayLit(es) | ExprKind::SetLit(es) | ExprKind::TupleLit(es) => {
                for e in es {
                    self.walk_expr(e);
                }
            }
            ExprKind::DictLit(pairs) => {
                for (k, v) in pairs {
                    self.walk_expr(k);
                    self.walk_expr(v);
                }
            }
            ExprKind::ArrayRepeat { value, count, .. } => {
                self.walk_expr(value);
                self.walk_expr(count);
            }
            ExprKind::ListComp { elt, clauses }
            | ExprKind::SetComp { elt, clauses }
            | ExprKind::GenExpr { elt, clauses } => {
                self.mark_value_escaped(elt);
                for c in clauses {
                    self.walk_expr(&c.iter);
                    for cond in &c.conds {
                        self.walk_expr(cond);
                    }
                }
            }
            ExprKind::DictComp { key, val, clauses } => {
                self.mark_value_escaped(key);
                self.mark_value_escaped(val);
                for c in clauses {
                    self.walk_expr(&c.iter);
                    for cond in &c.conds {
                        self.walk_expr(cond);
                    }
                }
            }
            ExprKind::Lambda { .. } => self.escape_all_visible(),
            ExprKind::Closure { captures, .. } => {
                self.escape_all_visible();
                for c in captures {
                    self.mark_refs_escaped(c);
                }
            }
        }
    }

    fn is_mutating_method(&self, method: &str) -> bool {
        LIST_GROWTH_METHODS.contains(&method) || self.mutating_methods.contains(method)
    }

    fn walk_stmt(&mut self, stmt: &Stmt) {
        match &stmt.kind {
            StmtKind::Let { name, value, .. } => {
                self.mark_value_escaped(value);
                let list_candidate = matches!(
                    value.kind,
                    ExprKind::ArrayLit(_) | ExprKind::ArrayRepeat { .. }
                );
                self.add_binding(BindingKey::new(name, stmt.span), list_candidate);
            }
            StmtKind::LocalFunc(_) => self.escape_all_visible(),
            StmtKind::Assign { target, op, value } => match target {
                AssignTarget::Var(name) => {
                    if op.is_none() && self.resolve(name).is_none() {
                        self.mark_value_escaped(value);
                        let list_candidate = matches!(
                            value.kind,
                            ExprKind::ArrayLit(_) | ExprKind::ArrayRepeat { .. }
                        );
                        self.add_binding(BindingKey::new(name, stmt.span), list_candidate);
                    } else {
                        self.mark_name_escaped(name);
                        self.mark_value_escaped(value);
                    }
                }
                AssignTarget::Index { target, index } => {
                    // Element write on a local list does not escape its backing storage; the list
                    // stays non-growing as long as the variable itself is not rebound.
                    self.walk_expr(target);
                    self.walk_expr(index);
                    self.mark_value_escaped(value);
                    if let Some(root) = self.simple_root_var(target) {
                        if !matches!(&target.kind, ExprKind::Var(_)) {
                            // Nested write through a loaded element (`m[i][j] = v`) may alias
                            // storage we did not copy; keep that root out of the promoted set.
                            self.mark_name_escaped(root);
                        }
                    }
                }
                AssignTarget::Field { target, .. } => {
                    self.walk_expr(target);
                    self.mark_value_escaped(value);
                }
                AssignTarget::Slice {
                    target,
                    start,
                    stop,
                    step,
                } => {
                    if let Some(root) = self.simple_root_var(target) {
                        self.mark_name_escaped(root);
                    }
                    self.walk_expr(target);
                    for b in [start, stop, step].into_iter().flatten() {
                        self.walk_expr(b);
                    }
                    self.mark_value_escaped(value);
                }
            },
            StmtKind::Return(Some(expr)) => self.mark_value_escaped(expr),
            StmtKind::Return(None) | StmtKind::Pass | StmtKind::Break | StmtKind::Continue => {}
            StmtKind::Expr(expr) => self.walk_expr(expr),
            StmtKind::If {
                cond,
                then_body,
                else_body,
            } => {
                self.walk_expr(cond);
                self.push_scope();
                for s in then_body {
                    self.walk_stmt(s);
                }
                self.pop_scope();
                if let Some(eb) = else_body {
                    self.push_scope();
                    for s in eb {
                        self.walk_stmt(s);
                    }
                    self.pop_scope();
                }
            }
            StmtKind::While {
                cond,
                body,
                else_body,
            } => {
                self.walk_expr(cond);
                self.loop_depth += 1;
                self.push_scope();
                for s in body {
                    self.walk_stmt(s);
                }
                self.pop_scope();
                if let Some(eb) = else_body {
                    self.push_scope();
                    for s in eb {
                        self.walk_stmt(s);
                    }
                    self.pop_scope();
                }
                self.loop_depth -= 1;
            }
            StmtKind::For {
                var,
                start,
                end,
                step,
                body,
                else_body,
            } => {
                self.walk_expr(start);
                self.walk_expr(end);
                if let Some(st) = step {
                    self.walk_expr(st);
                }
                self.loop_depth += 1;
                self.push_scope();
                self.bind_non_candidate(var);
                for s in body {
                    self.walk_stmt(s);
                }
                if let Some(eb) = else_body {
                    for s in eb {
                        self.walk_stmt(s);
                    }
                }
                self.pop_scope();
                self.loop_depth -= 1;
            }
            StmtKind::ForEach {
                var,
                iter,
                body,
                else_body,
            } => {
                self.walk_expr(iter);
                self.loop_depth += 1;
                self.push_scope();
                self.bind_non_candidate(var);
                for s in body {
                    self.walk_stmt(s);
                }
                if let Some(eb) = else_body {
                    for s in eb {
                        self.walk_stmt(s);
                    }
                }
                self.pop_scope();
                self.loop_depth -= 1;
            }
            StmtKind::ForEnumerate {
                idx_var,
                elem_var,
                iter,
                start,
                body,
                else_body,
            } => {
                self.walk_expr(iter);
                if let Some(st) = start {
                    self.walk_expr(st);
                }
                self.loop_depth += 1;
                self.push_scope();
                self.bind_non_candidate(idx_var);
                self.bind_non_candidate(elem_var);
                for s in body {
                    self.walk_stmt(s);
                }
                if let Some(eb) = else_body {
                    for s in eb {
                        self.walk_stmt(s);
                    }
                }
                self.pop_scope();
                self.loop_depth -= 1;
            }
            StmtKind::ForDictItems {
                key_var,
                val_var,
                dict,
                body,
                else_body,
            } => {
                self.walk_expr(dict);
                self.loop_depth += 1;
                self.push_scope();
                self.bind_non_candidate(key_var);
                self.bind_non_candidate(val_var);
                for s in body {
                    self.walk_stmt(s);
                }
                if let Some(eb) = else_body {
                    for s in eb {
                        self.walk_stmt(s);
                    }
                }
                self.pop_scope();
                self.loop_depth -= 1;
            }
            StmtKind::ForZip {
                vars,
                iters,
                body,
                else_body,
            } => {
                for it in iters {
                    self.walk_expr(it);
                }
                self.loop_depth += 1;
                self.push_scope();
                for v in vars {
                    self.bind_non_candidate(v);
                }
                for s in body {
                    self.walk_stmt(s);
                }
                if let Some(eb) = else_body {
                    for s in eb {
                        self.walk_stmt(s);
                    }
                }
                self.pop_scope();
                self.loop_depth -= 1;
            }
            StmtKind::ForTupleUnpack {
                vars,
                iter,
                body,
                else_body,
            } => {
                self.walk_expr(iter);
                self.loop_depth += 1;
                self.push_scope();
                for v in vars {
                    self.bind_non_candidate(v);
                }
                for s in body {
                    self.walk_stmt(s);
                }
                if let Some(eb) = else_body {
                    for s in eb {
                        self.walk_stmt(s);
                    }
                }
                self.pop_scope();
                self.loop_depth -= 1;
            }
            StmtKind::TupleAssign { targets, value } => {
                for t in targets {
                    self.mark_name_escaped(t);
                }
                self.mark_value_escaped(value);
            }
            StmtKind::Match { subject, cases } => {
                self.walk_expr(subject);
                for c in cases {
                    if let Some(g) = &c.guard {
                        self.walk_expr(g);
                    }
                    self.push_scope();
                    let mut binds = Vec::new();
                    collect_pattern_binds(&c.pattern, &mut binds);
                    for b in binds {
                        self.bind_non_candidate(&b);
                    }
                    for s in &c.body {
                        self.walk_stmt(s);
                    }
                    self.pop_scope();
                }
            }
            StmtKind::Region { body } => {
                self.push_scope();
                for s in body {
                    self.walk_stmt(s);
                }
                self.pop_scope();
            }
            StmtKind::Assert { cond, msg } => {
                self.walk_expr(cond);
                if let Some(m) = msg {
                    self.walk_expr(m);
                }
            }
            StmtKind::Del { name } => {
                self.mark_name_escaped(name);
                for scope in self.scopes.iter_mut().rev() {
                    if scope.remove(name).is_some() {
                        break;
                    }
                }
            }
            StmtKind::DelIndex { target, index } => {
                if let Some(root) = self.simple_root_var(target) {
                    self.mark_name_escaped(root);
                }
                self.walk_expr(target);
                self.walk_expr(index);
            }
            StmtKind::Global { .. } => {}
            StmtKind::Try {
                body,
                handlers,
                else_body,
                finally_body,
            } => {
                self.push_scope();
                for s in body {
                    self.walk_stmt(s);
                }
                self.pop_scope();
                for h in handlers {
                    self.push_scope();
                    if let Some(name) = &h.name {
                        self.bind_non_candidate(name);
                    }
                    for s in &h.body {
                        self.walk_stmt(s);
                    }
                    self.pop_scope();
                }
                if let Some(eb) = else_body {
                    self.push_scope();
                    for s in eb {
                        self.walk_stmt(s);
                    }
                    self.pop_scope();
                }
                if let Some(fb) = finally_body {
                    self.push_scope();
                    for s in fb {
                        self.walk_stmt(s);
                    }
                    self.pop_scope();
                }
            }
            StmtKind::Raise { exc } => {
                if let Some(e) = exc {
                    self.mark_value_escaped(e);
                }
            }
        }
    }
}

fn collect_pattern_binds(pat: &Pattern, out: &mut Vec<String>) {
    match pat {
        Pattern::Bind(name, _) => out.push(name.clone()),
        Pattern::Tuple(ps, _) | Pattern::Or(ps, _) | Pattern::EnumVariant { args: ps, .. } => {
            for p in ps {
                collect_pattern_binds(p, out);
            }
        }
        _ => {}
    }
}

/// Computes the per-binding promotion plan for a function body. Parameter names are entered as
/// non-candidates so references to them never resolve to a same-named local.
pub(super) fn analyze_escape(
    params: &[Param],
    body: &[Stmt],
    mutating_methods: &HashSet<String>,
) -> EscapePlan {
    let mut a = Analyzer::new(mutating_methods);
    for p in params {
        a.bind_non_candidate(&p.name);
    }
    for s in body {
        a.walk_stmt(s);
    }
    let mut plan = EscapePlan::default();
    for b in a.bindings {
        let promo = BindingPromo {
            list_candidate: b.list_candidate,
            region_ok: !b.escaped && !b.in_loop,
            stack_ok: b.list_candidate && !b.escaped,
        };
        plan.bindings.insert(b.key, promo);
    }
    plan
}
