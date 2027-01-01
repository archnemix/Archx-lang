//! AX-050 compat: shared mutable-capture cells.
//!
//! When a compat function creates a closure (nested `def` or `lambda`) that captures a local the
//! enclosing function can later reassign, CPython stores that local in a shared cell so the
//! closure observes later bindings. We lower such a variable to a heap object
//!
//! ```llvm
//! %cell = { i64 rc, T value }
//! ```
//!
//! allocated once at function entry. The enclosing frame owns one reference (dropped by its
//! scope cleanup) and each closure environment that captures it owns another (incremented at
//! closure creation, released by the environment destructor). The SSA pointer to `value` doubles
//! as the variable's ordinary `VarStorage::Slot`, so loads, assignments, and in-place container
//! mutations keep working through the existing paths, while closure thunks load the current value
//! out of the cell on every call. When the last reference drops, the cell drops its value and
//! frees itself — deterministic RAII with no cycles (the cell never owns the closure).

use std::collections::HashMap;
use std::fmt::Write as _;

use crate::ast::*;

use super::*;

pub(super) fn cell_struct_ir(ty: &Type) -> String {
    format!("{{ i64, {} }}", ir_type(ty))
}

/// Recursively collects `name -> value type` for every variable captured through a cell by any
/// closure expression in a function body.
pub(super) fn scan_cell_captures(stmts: &[Stmt], out: &mut HashMap<String, Type>) {
    fn expr(node: &Expr, out: &mut HashMap<String, Type>) {
        match &node.kind {
            ExprKind::Closure {
                captures,
                capture_types,
                capture_cells,
                ..
            } => {
                for (i, capture) in captures.iter().enumerate() {
                    if capture_cells.get(i).copied().unwrap_or(false) {
                        if let ExprKind::Var(name) = &capture.kind {
                            if let Some(ty) = capture_types.get(i) {
                                out.entry(name.clone()).or_insert_with(|| ty.clone());
                            }
                        }
                    }
                    expr(&captures[i], out);
                }
            }
            ExprKind::Lambda { body, .. } => expr(body, out),
            ExprKind::Starred(inner) => expr(inner, out),
            ExprKind::CompareChain(ops) => {
                for (e, _) in ops {
                    expr(e, out);
                }
            }
            ExprKind::PercentFormat { args, .. } => expr(args, out),
            ExprKind::Try { expr: inner } => expr(inner, out),
            ExprKind::FString(parts) => {
                for p in parts {
                    match p {
                        FStrPart::Expr(e) | FStrPart::Formatted { expr: e, .. } => {
                            expr(e, out);
                            if let FStrPart::Formatted {
                                spec: Some(spec_parts),
                                ..
                            } = p
                            {
                                for sp in spec_parts {
                                    if let FStrSpecPart::Expr(e) = sp {
                                        expr(e, out);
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
                    expr(e, out);
                }
            }
            ExprKind::DictLit(ps) => {
                for (k, v) in ps {
                    expr(k, out);
                    expr(v, out);
                }
            }
            ExprKind::ArrayRepeat { value, count, .. } => {
                expr(value, out);
                expr(count, out);
            }
            ExprKind::ListComp { elt, clauses }
            | ExprKind::SetComp { elt, clauses }
            | ExprKind::GenExpr { elt, clauses } => {
                expr(elt, out);
                for c in clauses {
                    expr(&c.iter, out);
                    for cond in &c.conds {
                        expr(cond, out);
                    }
                }
            }
            ExprKind::DictComp { key, val, clauses } => {
                expr(key, out);
                expr(val, out);
                for c in clauses {
                    expr(&c.iter, out);
                    for cond in &c.conds {
                        expr(cond, out);
                    }
                }
            }
            ExprKind::Index { target, index } => {
                expr(target, out);
                expr(index, out);
            }
            ExprKind::Slice {
                target,
                start,
                stop,
                step,
            } => {
                expr(target, out);
                for e in [start, stop, step].into_iter().flatten() {
                    expr(e, out);
                }
            }
            ExprKind::Field { target, .. } => expr(target, out),
            ExprKind::MethodCall { target, args, .. } => {
                expr(target, out);
                for a in args {
                    expr(a, out);
                }
            }
            ExprKind::MethodCallKw {
                target,
                pos_args,
                kw_args,
                ..
            } => {
                expr(target, out);
                for a in pos_args {
                    expr(a, out);
                }
                for (_, v, _) in kw_args {
                    expr(v, out);
                }
            }
            ExprKind::Call { args, .. } => {
                for a in args {
                    expr(a, out);
                }
            }
            ExprKind::CallKw {
                pos_args, kw_args, ..
            } => {
                for a in pos_args {
                    expr(a, out);
                }
                for (_, v, _) in kw_args {
                    expr(v, out);
                }
            }
            ExprKind::CallGeneric {
                pos_args, kw_args, ..
            } => {
                for a in pos_args {
                    expr(a, out);
                }
                for (_, v, _) in kw_args {
                    expr(v, out);
                }
            }
            ExprKind::CallExpr { callee, args } => {
                expr(callee, out);
                for a in args {
                    expr(a, out);
                }
            }
            ExprKind::IfExpr {
                then_expr,
                cond,
                else_expr,
            } => {
                expr(then_expr, out);
                expr(cond, out);
                expr(else_expr, out);
            }
            ExprKind::Binary { lhs, rhs, .. } => {
                expr(lhs, out);
                expr(rhs, out);
            }
            ExprKind::Unary { expr: inner, .. } => expr(inner, out),
            ExprKind::Int(_)
            | ExprKind::BigInt(_)
            | ExprKind::Float(_)
            | ExprKind::Bool(_)
            | ExprKind::NoneLit
            | ExprKind::Str(_)
            | ExprKind::Var(_) => {}
        }
    }

    fn stmts_walk(stmts: &[Stmt], out: &mut HashMap<String, Type>) {
        for s in stmts {
            match &s.kind {
                StmtKind::Let { value, .. } => expr(value, out),
                StmtKind::LocalFunc(f) => stmts_walk(&f.body, out),
                StmtKind::Assign { target, value, .. } => {
                    match target {
                        AssignTarget::Var(_) => {}
                        AssignTarget::Index { target, index } => {
                            expr(target, out);
                            expr(index, out);
                        }
                        AssignTarget::Field { target, .. } => expr(target, out),
                        AssignTarget::Slice {
                            target,
                            start,
                            stop,
                            step,
                        } => {
                            expr(target, out);
                            for e in [start, stop, step].into_iter().flatten() {
                                expr(e, out);
                            }
                        }
                    }
                    expr(value, out);
                }
                StmtKind::Return(Some(e)) | StmtKind::Expr(e) => expr(e, out),
                StmtKind::Return(None) | StmtKind::Pass | StmtKind::Break | StmtKind::Continue => {}
                StmtKind::If {
                    cond,
                    then_body,
                    else_body,
                } => {
                    expr(cond, out);
                    stmts_walk(then_body, out);
                    if let Some(eb) = else_body {
                        stmts_walk(eb, out);
                    }
                }
                StmtKind::While {
                    cond,
                    body,
                    else_body,
                } => {
                    expr(cond, out);
                    stmts_walk(body, out);
                    if let Some(eb) = else_body {
                        stmts_walk(eb, out);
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
                    expr(start, out);
                    expr(end, out);
                    if let Some(se) = step {
                        expr(se, out);
                    }
                    stmts_walk(body, out);
                    if let Some(eb) = else_body {
                        stmts_walk(eb, out);
                    }
                }
                StmtKind::ForEach {
                    iter,
                    body,
                    else_body,
                    ..
                } => {
                    expr(iter, out);
                    stmts_walk(body, out);
                    if let Some(eb) = else_body {
                        stmts_walk(eb, out);
                    }
                }
                StmtKind::ForEnumerate {
                    iter, start, body, ..
                } => {
                    expr(iter, out);
                    if let Some(st) = start {
                        expr(st, out);
                    }
                    stmts_walk(body, out);
                }
                StmtKind::ForDictItems { dict, body, .. } => {
                    expr(dict, out);
                    stmts_walk(body, out);
                }
                StmtKind::ForZip { iters, body, .. } => {
                    for it in iters {
                        expr(it, out);
                    }
                    stmts_walk(body, out);
                }
                StmtKind::ForTupleUnpack { iter, body, .. } => {
                    expr(iter, out);
                    stmts_walk(body, out);
                }
                StmtKind::TupleAssign { value, .. } => expr(value, out),
                StmtKind::Match { subject, cases } => {
                    expr(subject, out);
                    for c in cases {
                        if let Some(g) = &c.guard {
                            expr(g, out);
                        }
                        stmts_walk(&c.body, out);
                    }
                }
                StmtKind::Region { body } => stmts_walk(body, out),
                StmtKind::Raise { exc } => {
                    if let Some(e) = exc {
                        expr(e, out);
                    }
                }
                StmtKind::Assert { cond, msg } => {
                    expr(cond, out);
                    if let Some(m) = msg {
                        expr(m, out);
                    }
                }
                StmtKind::DelIndex { target, index } => {
                    expr(target, out);
                    expr(index, out);
                }
                StmtKind::Try {
                    body,
                    handlers,
                    else_body,
                    finally_body,
                } => {
                    stmts_walk(body, out);
                    for h in handlers {
                        stmts_walk(&h.body, out);
                    }
                    if let Some(eb) = else_body {
                        stmts_walk(eb, out);
                    }
                    if let Some(fb) = finally_body {
                        stmts_walk(fb, out);
                    }
                }
                StmtKind::Del { .. } | StmtKind::Global { .. } => {}
            }
        }
    }

    stmts_walk(stmts, out);
}

impl Codegen {
    /// AX-050 compat: allocates one shared cell per mutable captured local at function entry and
    /// predeclares its `VarStorage::Slot` (the cell's value field pointer) in the function scope.
    /// `params` supplies the initial value for cell-backed parameters; other cell variables start
    /// zero-initialized and are filled by their first `let`/assignment.
    pub(super) fn setup_cell_vars(
        &mut self,
        params: &[Param],
        body: &[Stmt],
        out: &mut String,
    ) -> Result<()> {
        self.cell_vars.clear();
        self.cell_slots.clear();
        let mut captured = HashMap::new();
        scan_cell_captures(body, &mut captured);
        let mut names: Vec<String> = captured.keys().cloned().collect();
        names.sort();
        for name in names {
            if name == "self" {
                continue;
            }
            let mut ty = captured.remove(&name).unwrap();
            let param = params.iter().find(|p| p.name == name).cloned();
            if let Some(p) = &param {
                ty = p.ty.clone();
            }
            if ty == Type::Void {
                continue;
            }
            self.mark_runtime_type(&ty);
            let init = if let Some(p) = &param {
                let arg = format!("%arg.{}", p.name);
                if self.type_needs_drop(&ty) {
                    self.emit_clone_value(&ty, &arg, out)
                } else {
                    arg
                }
            } else {
                "zeroinitializer".to_string()
            };
            let (cell, field) = self.emit_cell_alloc(&ty, &init, out);
            self.cell_vars.insert(name.clone(), ty.clone());
            self.cell_slots.insert(
                name.clone(),
                CellSlot {
                    cell: cell.clone(),
                    field: field.clone(),
                    ty: ty.clone(),
                },
            );
            self.scopes[0].owned_buffers.push(DropTarget::CellRef {
                cell,
                ty: ty.clone(),
            });
            self.scopes[0].vars.insert(
                name,
                VarEntry {
                    ty,
                    storage: VarStorage::Slot(field),
                    is_param: false,
                    region_depth: 0,
                },
            );
        }
        Ok(())
    }

    /// Allocates a heap cell `{ i64 rc=1, T init }` and returns `(cell_ptr, value_field_ptr)`.
    pub(super) fn emit_cell_alloc(
        &mut self,
        ty: &Type,
        init: &str,
        out: &mut String,
    ) -> (String, String) {
        let cell_ty = cell_struct_ir(ty);
        let size_gep = self.next_tmp();
        let _ = writeln!(
            out,
            "  {size_gep} = getelementptr inbounds {cell_ty}, ptr null, i32 1"
        );
        let size = self.next_tmp();
        let _ = writeln!(out, "  {size} = ptrtoint ptr {size_gep} to i64");
        let cell = self.emit_checked_malloc(&size, out);
        let rcp = self.next_tmp();
        let _ = writeln!(
            out,
            "  {rcp} = getelementptr inbounds {cell_ty}, ptr {cell}, i32 0, i32 0"
        );
        let _ = writeln!(out, "  store i64 1, ptr {rcp}, align 8");
        let field = self.next_tmp();
        let _ = writeln!(
            out,
            "  {field} = getelementptr inbounds {cell_ty}, ptr {cell}, i32 0, i32 1"
        );
        let _ = writeln!(
            out,
            "  store {} {init}, ptr {field}, align {}",
            ir_type(ty),
            ir_align(ty)
        );
        (cell, field)
    }

    /// Loads the current `T` value out of a cell's value field (borrowed).
    pub(super) fn emit_cell_load_value(
        &mut self,
        ty: &Type,
        cell: &str,
        out: &mut String,
    ) -> String {
        let cell_ty = cell_struct_ir(ty);
        let fp = self.next_tmp();
        let _ = writeln!(
            out,
            "  {fp} = getelementptr inbounds {cell_ty}, ptr {cell}, i32 0, i32 1"
        );
        let val = self.next_tmp();
        let _ = writeln!(
            out,
            "  {val} = load {}, ptr {fp}, align {}",
            ir_type(ty),
            ir_align(ty)
        );
        val
    }

    /// Adds one owned reference to a cell (for a closure environment capture).
    pub(super) fn emit_cell_addref(&mut self, ty: &Type, cell: &str, out: &mut String) {
        let cell_ty = cell_struct_ir(ty);
        let rcp = self.next_tmp();
        let _ = writeln!(
            out,
            "  {rcp} = getelementptr inbounds {cell_ty}, ptr {cell}, i32 0, i32 0"
        );
        let rc = self.next_tmp();
        let _ = writeln!(out, "  {rc} = load i64, ptr {rcp}, align 8");
        let inc = self.next_tmp();
        let _ = writeln!(out, "  {inc} = add i64 {rc}, 1");
        let _ = writeln!(out, "  store i64 {inc}, ptr {rcp}, align 8");
    }

    /// Releases one reference to a cell, dropping its value and freeing it at zero.
    pub(super) fn emit_cell_release(&mut self, ty: &Type, cell: &str, out: &mut String) {
        let helper = self.ensure_cell_drop_helper(ty);
        let _ = writeln!(out, "  call fastcc void {helper}(ptr {cell})");
    }

    /// Emits (once per value type) the reference-counted cell destructor.
    pub(super) fn ensure_cell_drop_helper(&mut self, ty: &Type) -> String {
        let key = type_mangle_key(ty);
        let sym = format!("@archx_cell_drop_{key}");
        if self.emitted_cell_drops.contains(&key) {
            return sym;
        }
        self.emitted_cell_drops.insert(key);
        self.used_free = true;

        // Save the enclosing function emission state (same discipline as closure helper emission).
        let saved_tmp = self.next_tmp;
        let saved_lbl = self.next_label;
        let saved_term = self.terminated;
        let saved_allocas = std::mem::take(&mut self.allocas);
        let saved_temps = std::mem::take(&mut self.stmt_temps);
        let saved_regions = std::mem::take(&mut self.region_stack);
        let saved_region_slot = self.func_region_slot.take();
        let saved_scopes = std::mem::take(&mut self.scopes);
        let saved_promo_slot = self.promo_region_slot.take();
        let saved_promo_active = std::mem::replace(&mut self.promo_region_active, false);
        let saved_stack_req = std::mem::replace(&mut self.stack_list_request, false);
        let saved_promo_count = std::mem::replace(&mut self.promo_region_alloc_count, 0);
        self.next_tmp = 0;
        self.next_label = 0;
        self.terminated = false;

        let cell_ty = cell_struct_ir(ty);
        let mut body = String::new();
        let rcp = self.next_tmp();
        let _ = writeln!(
            body,
            "  {rcp} = getelementptr inbounds {cell_ty}, ptr %cell, i32 0, i32 0"
        );
        let rc = self.next_tmp();
        let _ = writeln!(body, "  {rc} = load i64, ptr {rcp}, align 8");
        let rc1 = self.next_tmp();
        let _ = writeln!(body, "  {rc1} = sub i64 {rc}, 1");
        let _ = writeln!(body, "  store i64 {rc1}, ptr {rcp}, align 8");
        let zero = self.next_tmp();
        let _ = writeln!(body, "  {zero} = icmp eq i64 {rc1}, 0");
        let drop_lbl = self.fresh_label("cell.drop");
        let done_lbl = self.fresh_label("cell.done");
        self.emit_cond_br(&zero, &drop_lbl, &done_lbl, &mut body);
        self.start_block(&drop_lbl, &mut body);
        let vp = self.next_tmp();
        let _ = writeln!(
            body,
            "  {vp} = getelementptr inbounds {cell_ty}, ptr %cell, i32 0, i32 1"
        );
        let val = self.next_tmp();
        let _ = writeln!(
            body,
            "  {val} = load {}, ptr {vp}, align {}",
            ir_type(ty),
            ir_align(ty)
        );
        self.emit_drop_value(ty, &val, &mut body);
        if !self.terminated {
            let _ = writeln!(body, "  call void @free(ptr %cell)");
            self.emit_br(&done_lbl, &mut body);
        }
        self.start_block(&done_lbl, &mut body);
        let _ = writeln!(body, "  ret void");
        let helper_allocas = std::mem::take(&mut self.allocas);

        let mut f = String::new();
        let _ = writeln!(
            f,
            "define private fastcc void {sym}(ptr %cell) {{"
        );
        let _ = writeln!(f, "entry:");
        f.push_str(&helper_allocas);
        f.push_str(&body);
        let _ = writeln!(f, "}}\n");
        self.extra_helpers.push_str(&f);

        self.next_tmp = saved_tmp;
        self.next_label = saved_lbl;
        self.terminated = saved_term;
        self.allocas = saved_allocas;
        self.stmt_temps = saved_temps;
        self.region_stack = saved_regions;
        self.func_region_slot = saved_region_slot;
        self.scopes = saved_scopes;
        self.promo_region_slot = saved_promo_slot;
        self.promo_region_active = saved_promo_active;
        self.stack_list_request = saved_stack_req;
        self.promo_region_alloc_count = saved_promo_count;
        sym
    }
}
