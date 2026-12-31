//! Assignment lowering to LLVM IR: global stores, plain/indexed/field assignment,
//! and the scalar-or-typed-pointer finish path. Statement dispatch, `let` bindings,
//! `region:` blocks, and transparent SoA stay in `stmt.rs`.
use std::fmt::Write as _;

use crate::ast::*;
use crate::diag::{Diagnostic, Result, Span};

use super::analysis::*;
use super::soa_escape::*;
use super::*;

impl Codegen {
    /// Adds the value to an `init_globals` body derived from this function's own statements.
    /// Values are cloned into slots owned by the module, so the local temporary is released (or
    /// dropped) exactly as usual and the slot gets its own copy.
    pub(super) fn gen_global_store(
        &mut self,
        name: &str,
        op: Option<BinOp>,
        value: &Expr,
        span: Span,
        out: &mut String,
    ) -> Result<()> {
        let Some((slot_ty, sym)) = self.global_slots.get(name).cloned() else {
            return Err(Diagnostic::new(
                format!("internal error: `{name}` has no module slot"),
                span,
            ));
        };
        // Augmented assignment (AX-026): load the slot, apply the operator, store it back —
        // the same cases as the local-variable path, except an `int` slot cannot promote to
        // `float` (the module slot's type is fixed), which is a clear diagnostic.
        if let Some(bin_op) = op {
            match &slot_ty {
                Type::Int | Type::Float | Type::Str | Type::Any => {}
                other => {
                    return Err(Diagnostic::new(
                        format!(
                            "operator `{}=` requires an `int` or `float` target, found `{}`",
                            bin_op.symbol(),
                            other.name()
                        ),
                        span,
                    ))
                }
            }
            if slot_ty == Type::Any {
                // Evaluate the right-hand side exactly once, as `%ArchxAny`.
                let code = match bin_op {
                    BinOp::Add => 0,
                    BinOp::Sub => 1,
                    BinOp::Mul => 2,
                    BinOp::Div => 3,
                    BinOp::FloorDiv => 4,
                    BinOp::Mod => 5,
                    BinOp::Pow => 6,
                    _ => {
                        return Err(Diagnostic::new(
                            format!("unsupported compound assignment `{}=`", bin_op.symbol()),
                            span,
                        ))
                    }
                };
                let old_val = self.next_tmp();
                let _ = writeln!(out, "  {old_val} = load %ArchxAny, ptr {sym}, align 8");
                let ra = self.eval_expr_as_any(value, out)?;
                let nv = self.gen_any_aug_binop(bin_op, code, &old_val, &ra, span, out);
                self.emit_drop_value(&Type::Any, &old_val, out);
                let _ = writeln!(out, "  store %ArchxAny {nv}, ptr {sym}, align 8");
                self.flush_stmt_temps(out);
                return Ok(());
            }
            let old_val = self.next_tmp();
            let _ = writeln!(
                out,
                "  {old_val} = load {}, ptr {sym}, align {}",
                ir_type(&slot_ty),
                ir_align(&slot_ty)
            );
            let (rhs_ty, raw_rhs) = self.eval_expr(value, out)?;
            let new_val = match (&slot_ty, bin_op) {
                (Type::Str, BinOp::Add) => {
                    if rhs_ty != Type::Str {
                        return Err(Diagnostic::new(
                            format!(
                                "operator `+=` on `string` requires a `string` right-hand side, found `{}`",
                                rhs_ty.name()
                            ),
                            value.span,
                        ));
                    }
                    let nv = self.emit_str_concat_call(&old_val, &raw_rhs, out);
                    self.emit_drop_value(&Type::Str, &old_val, out);
                    nv
                }
                (Type::Str, _) => {
                    return Err(Diagnostic::new(
                        format!("unsupported compound assignment `{}=` on `string`", bin_op.symbol()),
                        span,
                    ))
                }
                (Type::Float, _) => {
                    if rhs_ty != Type::Float {
                        return Err(Diagnostic::new(
                            format!(
                                "operator `{}=` requires a `float` right-hand side, found `{}`",
                                bin_op.symbol(),
                                rhs_ty.name()
                            ),
                            value.span,
                        ));
                    }
                    self.emit_float_arith(bin_op, &old_val, &raw_rhs, out)
                }
                (Type::Int, _) => {
                    if rhs_ty == Type::Float {
                        return Err(Diagnostic::new(
                            format!(
                                "operator `{}=` on module-level `int` `{name}` cannot promote it to `float`; assign a `float` binding at module level first",
                                bin_op.symbol()
                            ),
                            span,
                        ));
                    }
                    let rhs_val = if rhs_ty == Type::Int {
                        raw_rhs.clone()
                    } else if rhs_ty == Type::Any {
                        self.emit_unbox_any(&Type::Int, &raw_rhs, value.span, out)?
                    } else {
                        return Err(Diagnostic::new(
                            format!(
                                "operator `{}=` requires an `int` right-hand side, found `{}`",
                                bin_op.symbol(),
                                rhs_ty.name()
                            ),
                            value.span,
                        ));
                    };
                    self.emit_int_arith(bin_op, &old_val, &rhs_val, out)
                }
                _ => unreachable!(),
            };
            let _ = writeln!(
                out,
                "  store {} {new_val}, ptr {sym}, align {}",
                ir_type(&slot_ty),
                ir_align(&slot_ty)
            );
            self.flush_stmt_temps(out);
            return Ok(());
        }
        if slot_ty == Type::Any {
            // Dynamic module slot: box plain values into `%ArchxAny` as well as for augmented
            // assignments, so a compat module global may hold any value.
            let owned = self.eval_owned_for_slot(&Type::Any, value, out)?;
            let old_val = self.next_tmp();
            let _ = writeln!(out, "  {old_val} = load %ArchxAny, ptr {sym}, align 8");
            self.emit_drop_value(&Type::Any, &old_val, out);
            let _ = writeln!(out, "  store %ArchxAny {owned}, ptr {sym}, align 8");
            self.flush_stmt_temps(out);
            return Ok(());
        }
        let (vty, val) = self.eval_expr(value, out)?;
        if vty != slot_ty {
            return Err(Diagnostic::new(
                format!(
                    "module-level `{name}` is `{}` but this assignment stores `{}`",
                    slot_ty.name(),
                    vty.name()
                ),
                span,
            ));
        }
        let owned = if self.type_needs_drop(&slot_ty) {
            if self.claim_stmt_temp(&val) {
                val
            } else {
                self.emit_clone_value(&slot_ty, &val, out)
            }
        } else {
            val
        };
        if self.type_needs_drop(&slot_ty) {
            // Replacing the module binding must release the previous value before overwriting it.
            let old_val = self.next_tmp();
            let _ = writeln!(
                out,
                "  {old_val} = load {}, ptr {sym}, align {}",
                ir_type(&slot_ty),
                ir_align(&slot_ty)
            );
            self.emit_drop_value(&slot_ty, &old_val, out);
        }
        let _ = writeln!(
            out,
            "  store {} {owned}, ptr {sym}, align {}",
            ir_type(&slot_ty),
            ir_align(&slot_ty)
        );
        self.flush_stmt_temps(out);
        Ok(())
    }

    pub(super) fn gen_assign(
        &mut self,
        target: &AssignTarget,
        op: Option<BinOp>,
        value: &Expr,
        span: Span,
        out: &mut String,
    ) -> Result<()> {
        self.gen_assign_with_writeback(target, op, value, span, out)
    }

    pub(super) fn gen_assign_direct(
        &mut self,
        target: &AssignTarget,
        op: Option<BinOp>,
        value: &Expr,
        span: Span,
        out: &mut String,
    ) -> Result<()> {
        match target {
            AssignTarget::Var(name) => {
                // `global NAME` (or a name that is only a module-level binding) assigns the module
                // slot; no local variable is introduced.
                if self.global_slots.contains_key(name)
                    && (self.lookup_var(name).is_none() || self.declared_globals.contains(name)) {
                        return self.gen_global_store(name, op, value, span, out);
                    }
                let entry = self.lookup_var(name).cloned().ok_or_else(|| {
                    Diagnostic::new(format!("undefined variable `{name}`"), span)
                })?;
                self.check_region_escape_target(name, &entry.ty, span)?;

                if op.is_none() && matches!(&value.kind, ExprKind::Var(v) if v == name) {
                    return Ok(());
                }

                let ptr = match &entry.storage {
                    VarStorage::Slot(p) => p.clone(),
                    _ => {
                        return Err(Diagnostic::new(
                            format!("internal error: mutated variable `{name}` lacked a slot"),
                            span,
                        ));
                    }
                };

                if let Some(bin_op) = op {
                    if entry.ty == Type::Any {
                        let code = match bin_op {
                            BinOp::Add => 0,
                            BinOp::Sub => 1,
                            BinOp::Mul => 2,
                            BinOp::Div => 3,
                            BinOp::FloorDiv => 4,
                            BinOp::Mod => 5,
                            BinOp::Pow => 6,
                            _ => {
                                return Err(Diagnostic::new(
                                    format!("unsupported compound assignment `{}=`", bin_op.symbol()),
                                    span,
                                ))
                            }
                        };
                        let old_val = self.next_tmp();
                        let _ = writeln!(out, "  {old_val} = load %ArchxAny, ptr {ptr}, align 8");
                        let ra = self.eval_expr_as_any(value, out)?;
                        let nv = self.gen_any_aug_binop(bin_op, code, &old_val, &ra, span, out);
                        self.emit_drop_value(&Type::Any, &old_val, out);
                        let _ = writeln!(out, "  store %ArchxAny {nv}, ptr {ptr}, align 8");
                        return Ok(());
                    }
                    if entry.ty == Type::Str && bin_op == BinOp::Add {
                        let old_val = self.next_tmp();
                        let _ = writeln!(out, "  {old_val} = load %ArchxStr, ptr {ptr}, align 8");
                        let (rhs_ty, rhs_val) = self.eval_expr(value, out)?;
                        if rhs_ty != Type::Str {
                            return Err(Diagnostic::new(
                                format!(
                                    "operator `+=` on `string` requires a `string` right-hand side, found `{}`",
                                    rhs_ty.name()
                                ),
                                value.span,
                            ));
                        }
                        let new_val = self.emit_str_concat_call(&old_val, &rhs_val, out);
                        let _ = self.claim_stmt_temp(&new_val);
                        self.emit_drop_value(&Type::Str, &old_val, out);
                        let _ = writeln!(out, "  store %ArchxStr {new_val}, ptr {ptr}, align 8");
                        return Ok(());
                    }
                    if entry.ty == Type::Float {
                        let old_val = self.next_tmp();
                        let _ = writeln!(out, "  {old_val} = load double, ptr {ptr}, align 8");
                        let (rhs_ty, rhs_val) = self.eval_expr(value, out)?;
                        if rhs_ty != Type::Float {
                            return Err(Diagnostic::new(
                                format!(
                                    "operator `{}=` requires a `float` right-hand side, found `{}`",
                                    bin_op.symbol(),
                                    rhs_ty.name()
                                ),
                                value.span,
                            ));
                        }
                        let new_val = self.emit_float_arith(bin_op, &old_val, &rhs_val, out);
                        let _ = writeln!(out, "  store double {new_val}, ptr {ptr}, align 8");
                        return Ok(());
                    }
                    if entry.ty != Type::Int {
                        return Err(Diagnostic::new(
                            format!(
                                "operator `{}=` requires an `int` or `float` target, found `{}`",
                                bin_op.symbol(),
                                entry.ty.name()
                            ),
                            span,
                        ));
                    }
                    let old_val = self.next_tmp();
                    let _ = writeln!(out, "  {old_val} = load i64, ptr {ptr}, align 8");
                    let (rhs_ty, raw_rhs) = self.eval_expr(value, out)?;
                    // Python: `x += 0.25` on an int variable rebinds `x` to a float. Rewriting it
                    // as `x = x + 0.25` reuses the (now promoting) binary-operator path instead of
                    // rejecting the mix.
                    if rhs_ty == Type::Float {
                        // Same matrix row as binary arithmetic (integrator audit #2):
                        // native rejects the int/float mix instead of promoting the
                        // binding; compat keeps Python's rebind-to-float promotion.
                        if crate::dialect_rules::value(
                            crate::dialect_rules::Rule::MixedNumericArithmetic,
                            self.dialect,
                        ) == crate::dialect_rules::RuleValue::RequireMatching
                        {
                            return Err(Diagnostic::new(
                                format!(
                                    "operator `{}=` requires matching `int` or `float` operands, found `int` and `float`",
                                    bin_op.symbol()
                                ),
                                span,
                            ));
                        }
                        let widened = self.next_tmp();
                        let _ = writeln!(out, "  {widened} = sitofp i64 {old_val} to double");
                        let promoted = self.emit_float_arith(bin_op, &widened, &raw_rhs, out);
                        let slot = self.next_slot(&format!("promote.{name}"));
                        let _ = writeln!(self.allocas, "  {slot} = alloca double, align 8");
                        let _ = writeln!(out, "  store double {promoted}, ptr {slot}, align 8");
                        self.clear_narrowed_optional(name);
                        let replaced = VarEntry {
                            ty: Type::Float,
                            storage: VarStorage::Slot(slot),
                            is_param: false,
                            region_depth: self.region_stack.len(),
                        };
                        // Promote in the scope that *defines* the variable, not the innermost
                        // (branch body) scope: otherwise the widened slot is popped with the
                        // body and later code reads the stale `int` slot — a silent wrong
                        // answer (`s = 0; if …: s += 1.5; print(s)` printed `0`).
                        //
                        // Inside a loop body the promotion cannot be represented at all: the
                        // body is emitted once, so every iteration would re-read the old int
                        // slot and re-promote `0 + x` — printing the LAST element, not the
                        // sum. That used to be a silent wrong answer (`0`, then `2.5`); it is
                        // now a compile error naming the explicit fix.
                        if !self.loop_stack.is_empty() {
                            let defined_in_innermost = self
                                .scopes
                                .last()
                                .map(|scope| scope.vars.contains_key(name))
                                .unwrap_or(false);
                            if !defined_in_innermost {
                                return Err(Diagnostic::new(
                                    format!(
                                        "E0402: `+=` with a `float` right-hand side would promote `{name}` from `int` to `float` inside a loop, but `{name}` was bound before the loop; bind it as `float` instead (`{name} = 0.0`)"
                                    ),
                                    value.span,
                                ));
                            }
                        }
                        for scope in self.scopes.iter_mut().rev() {
                            if scope.vars.contains_key(name) {
                                scope.vars.insert(name.clone(), replaced);
                                break;
                            }
                        }
                        return Ok(());
                    }
                    let rhs_val = if rhs_ty == Type::Int {
                        raw_rhs
                    } else if rhs_ty == Type::Any {
                        self.emit_unbox_any(&Type::Int, &raw_rhs, value.span, out)?
                    } else {
                        return Err(Diagnostic::new(
                            format!(
                                "operator `{}=` requires an `int` right-hand side, found `{}`",
                                bin_op.symbol(),
                                rhs_ty.name()
                            ),
                            value.span,
                        ));
                    };
                    let new_val = self.emit_int_arith(bin_op, &old_val, &rhs_val, out);
                    let _ = writeln!(out, "  store i64 {new_val}, ptr {ptr}, align 8");
                } else {
                    let needs_drop = self.type_needs_drop(&entry.ty);
                    let new_val = if entry.ty != Type::Any
                        && needs_drop
                        && matches!(&value.kind, ExprKind::Str(_))
                    {
                        let (_, raw_val) = self.eval_expr(value, out)?;
                        raw_val
                    } else {
                        self.eval_owned_for_slot(&entry.ty, value, out)?
                    };
                    self.clear_narrowed_optional(name);
                    if needs_drop {
                        let old_val = self.next_tmp();
                        let _ = writeln!(
                            out,
                            "  {old_val} = load {}, ptr {ptr}, align {}",
                            ir_type(&entry.ty),
                            ir_align(&entry.ty)
                        );
                        self.emit_drop_value(&entry.ty, &old_val, out);
                    }
                    let _ = writeln!(
                        out,
                        "  store {} {new_val}, ptr {ptr}, align {}",
                        ir_type(&entry.ty),
                        ir_align(&entry.ty)
                    );
                }
                Ok(())
            }

            AssignTarget::Field {
                target: base_expr,
                field,
            } => self.gen_field_assign(base_expr, field, op, value, span, out),

            AssignTarget::Slice {
                target,
                start,
                stop,
                step,
            } => {
                self.gen_slice_assign(target, start, stop, step, op, value, span, out)
            }
            AssignTarget::Index {
                target: arr_expr,
                index: idx_expr,
            } => {
                if let Some(root) = root_var_of_expr(arr_expr) {
                    if let Some(entry) = self.lookup_var(root).cloned() {
                        if let Type::Array(elem_t) = &entry.ty {
                            self.check_region_escape_target(root, elem_t, span)?;
                        } else if let Type::Dict(_, v_t) = &entry.ty {
                            self.check_region_escape_target(root, v_t, span)?;
                        }
                        if let VarStorage::Soa {
                            struct_name,
                            len_val,
                            planes,
                        } = entry.storage
                        {
                            if op.is_some() {
                                return Err(Diagnostic::new(
                                    "compound assignment is not supported on whole structs",
                                    span,
                                ));
                            }
                            let (idx_ty, idx_val) = self.eval_expr(idx_expr, out)?;
                            if idx_ty != Type::Int {
                                return Err(Diagnostic::new(
                                    format!("array index must be `int`, found `{}`", idx_ty.name()),
                                    idx_expr.span,
                                ));
                            }
                            self.emit_raw_len_bounds_check(
                                arr_expr, idx_expr, &len_val, &idx_val, out,
                            )?;
                            let expected = Type::Struct(struct_name.clone());
                            let (rhs_ty, rhs_val) =
                                self.eval_expr_typed(value, Some(&expected), out)?;
                            if rhs_ty != expected {
                                return Err(Diagnostic::new(
                                    format!(
                                        "cannot assign `{}` to element of `[{struct_name}]`",
                                        rhs_ty.name()
                                    ),
                                    value.span,
                                ));
                            }
                            for (k, (fty, p_ptr)) in planes.iter().enumerate() {
                                let fv = self.next_tmp();
                                let _ = writeln!(
                                    out,
                                    "  {fv} = extractvalue %ArchxStruct_{struct_name} {rhs_val}, {k}"
                                );
                                let mem_ty = elem_mem_ir_type(fty);
                                let ep = self.next_tmp();
                                let _ = writeln!(
                                    out,
                                    "  {ep} = getelementptr inbounds {mem_ty}, ptr {p_ptr}, i64 {idx_val}"
                                );
                                self.emit_elem_store(fty, &fv, &ep, out);
                            }
                            return Ok(());
                        }
                    }
                }

                let (arr_ty, vec_val) = self.eval_expr(arr_expr, out)?;
                if let Type::Dict(k_ty, v_ty) = arr_ty {
                    return self.gen_dict_index_assign(
                        &k_ty, &v_ty, &vec_val, idx_expr, op, value, span, out,
                    );
                }
                if arr_ty == Type::Any {
                    self.mark_runtime_type(&Type::Any);
                    self.used_any_rt = true;
                    let idx_any = self.eval_expr_as_any(idx_expr, out)?;
                    if let Some(bin_op) = op {
                        let code = match bin_op {
                            BinOp::Add => 0,
                            BinOp::Sub => 1,
                            BinOp::Mul => 2,
                            BinOp::Div => 3,
                            BinOp::FloorDiv => 4,
                            BinOp::Mod => 5,
                            BinOp::Pow => 6,
                            _ => {
                                return Err(Diagnostic::new(
                                    format!("unsupported compound assignment `{}=`", bin_op.symbol()),
                                    span,
                                ))
                            }
                        };
                        self.emit_any_loc(span, out);
                        let cur = self.next_tmp();
                        let _ = writeln!(
                            out,
                            "  {cur} = call fastcc %ArchxAny @archx_any_get_idx(%ArchxAny {vec_val}, %ArchxAny {idx_any})"
                        );
                        self.emit_exc_check(span.line, out);
                        self.stmt_temps.push(TempDrop {
                            val: cur.clone(),
                            ty: Type::Any,
                        });
                        let ra = self.eval_expr_as_any(value, out)?;
                        let nv = self.gen_any_aug_binop(bin_op, code, &cur, &ra, span, out);
                        self.stmt_temps.push(TempDrop {
                            val: nv.clone(),
                            ty: Type::Any,
                        });
                        self.emit_any_loc(span, out);
                        let _ = writeln!(
                            out,
                            "  call fastcc void @archx_any_set_idx(%ArchxAny {vec_val}, %ArchxAny {idx_any}, %ArchxAny {nv})"
                        );
                        self.emit_exc_check(span.line, out);
                    } else {
                        let va = self.eval_expr_as_any(value, out)?;
                        self.emit_any_loc(span, out);
                        let _ = writeln!(
                            out,
                            "  call fastcc void @archx_any_set_idx(%ArchxAny {vec_val}, %ArchxAny {idx_any}, %ArchxAny {va})"
                        );
                        self.emit_exc_check(span.line, out);
                    }
                    return Ok(());
                }
                let Type::Array(elem_ty) = arr_ty else {
                    return Err(Diagnostic::new(
                        format!("cannot index into value of type `{}`", arr_ty.name()),
                        arr_expr.span,
                    ));
                };
                let (idx_ty, raw_idx) = self.eval_expr(idx_expr, out)?;
                let idx_val = if idx_ty == Type::Any {
                    self.emit_unbox_any(&Type::Int, &raw_idx, idx_expr.span, out)?
                } else if idx_ty == Type::Int {
                    raw_idx
                } else {
                    return Err(Diagnostic::new(
                        format!("array index must be `int`, found `{}`", idx_ty.name()),
                        idx_expr.span,
                    ));
                };

                // AX-022: `negative_index(False)` drops the wraparound, `boundscheck(False)`
                // drops the compare+branch — same contract as the read path in expr.rs.
                let eff_idx = if *elem_ty == Type::Any {
                    self.used_bounds_fail = true;
                    let len = self.next_tmp();
                    let _ = writeln!(out, "  {len} = extractvalue %ArchxVec {vec_val}, 0");
                    let eff = if self.cur_safety.negative_index_off.is_some() {
                        idx_val.clone()
                    } else {
                        let neg = self.next_tmp();
                        let _ = writeln!(out, "  {neg} = icmp slt i64 {idx_val}, 0");
                        let adj = self.next_tmp();
                        let _ = writeln!(out, "  {adj} = add i64 {idx_val}, {len}");
                        let eff = self.next_tmp();
                        let _ = writeln!(out, "  {eff} = select i1 {neg}, i64 {adj}, i64 {idx_val}");
                        eff
                    };
                    if self.cur_safety.boundscheck_off.is_none() {
                        let oob = self.next_tmp();
                        let _ = writeln!(out, "  {oob} = icmp uge i64 {eff}, {len}");
                        let oob_lbl = self.fresh_label("asgn.oob");
                        let ok_lbl = self.fresh_label("asgn.ok");
                        self.emit_cond_br(&oob, &oob_lbl, &ok_lbl, out);
                        self.start_block(&oob_lbl, out);
                        if self.is_compat() {
                            self.emit_raise_builtin(crate::exceptions::INDEX_ERROR, "list index out of range", out);
                        } else {
                            let _ = writeln!(out, "  call void @archx_bounds_fail(i64 {idx_val}, i64 {len})");
                            let _ = writeln!(out, "  unreachable");
                        }
                        self.start_block(&ok_lbl, out);
                    } else {
                        self.emit_safety_opt_out_comment(out, "boundscheck", "assign-any-index");
                    }
                    eff
                } else {
                    let const_neg = eval_const_int(idx_expr).is_some_and(|c| c < 0);
                    if const_neg && self.cur_safety.negative_index_off.is_none() {
                        self.used_bounds_fail = true;
                        let len = self.next_tmp();
                        let _ = writeln!(out, "  {len} = extractvalue %ArchxVec {vec_val}, 0");
                        let eff = self.next_tmp();
                        let _ = writeln!(out, "  {eff} = add i64 {len}, {idx_val}");
                        let oob = self.next_tmp();
                        let _ = writeln!(out, "  {oob} = icmp uge i64 {eff}, {len}");
                        let oob_lbl = self.fresh_label("nasgn.oob");
                        let ok_lbl = self.fresh_label("nasgn.ok");
                        self.emit_cond_br(&oob, &oob_lbl, &ok_lbl, out);
                        self.start_block(&oob_lbl, out);
                        if self.is_compat() {
                            self.emit_raise_builtin(crate::exceptions::INDEX_ERROR, "list index out of range", out);
                        } else {
                            let _ = writeln!(out, "  call void @archx_bounds_fail(i64 {idx_val}, i64 {len})");
                            let _ = writeln!(out, "  unreachable");
                        }
                        self.start_block(&ok_lbl, out);
                        eff
                    } else if const_neg {
                        self.emit_bounds_check_if_needed(arr_expr, idx_expr, &vec_val, &idx_val, out)?;
                        idx_val
                    } else if eval_const_int(idx_expr).is_some()
                        || self.bounds_elision_proof(arr_expr, idx_expr).is_some()
                    {
                        // Statically-known non-negative indices keep compile-time bound
                        // errors/proofs; a proven loop index needs no wraparound select either.
                        if self.cur_safety.negative_index_off.is_some() {
                            self.emit_safety_opt_out_comment(out, "negative_index", "assign-index");
                        }
                        self.emit_bounds_check_if_needed(arr_expr, idx_expr, &vec_val, &idx_val, out)?;
                        idx_val
                    } else if self.cur_safety.negative_index_off.is_some() {
                        self.emit_safety_opt_out_comment(out, "negative_index", "assign-index");
                        self.emit_bounds_check_if_needed(arr_expr, idx_expr, &vec_val, &idx_val, out)?;
                        idx_val
                    } else {
                        // Python semantics for a dynamic typed-list assignment index: wrap a
                        // negative index once by adding the length before bounds checking.
                        let len = self.next_tmp();
                        let _ = writeln!(out, "  {len} = extractvalue %ArchxVec {vec_val}, 0");
                        let neg = self.next_tmp();
                        let _ = writeln!(out, "  {neg} = icmp slt i64 {idx_val}, 0");
                        let adj = self.next_tmp();
                        let _ = writeln!(out, "  {adj} = add i64 {idx_val}, {len}");
                        let eff = self.next_tmp();
                        let _ = writeln!(out, "  {eff} = select i1 {neg}, i64 {adj}, i64 {idx_val}");
                        if self.cur_safety.boundscheck_off.is_none() {
                            self.used_bounds_fail = true;
                            let oob = self.next_tmp();
                            let _ = writeln!(out, "  {oob} = icmp uge i64 {eff}, {len}");
                            let oob_lbl = self.fresh_label("nasgn.oob");
                            let ok_lbl = self.fresh_label("nasgn.ok");
                            self.emit_cond_br(&oob, &oob_lbl, &ok_lbl, out);
                            self.start_block(&oob_lbl, out);
                            if self.is_compat() {
                                self.emit_raise_builtin(crate::exceptions::INDEX_ERROR, "list index out of range", out);
                            } else {
                                let _ = writeln!(out, "  call void @archx_bounds_fail(i64 {idx_val}, i64 {len})");
                                let _ = writeln!(out, "  unreachable");
                            }
                            self.start_block(&ok_lbl, out);
                        } else {
                            self.emit_safety_opt_out_comment(out, "boundscheck", "assign-typed-index");
                        }
                        eff
                    }
                };

                let data_ptr = self.next_tmp();
                let _ = writeln!(out, "  {data_ptr} = extractvalue %ArchxVec {vec_val}, 2");
                let elem_ptr = self.next_tmp();
                let mem_ty = elem_mem_ir_type(&elem_ty);
                let _ = writeln!(
                    out,
                    "  {elem_ptr} = getelementptr inbounds {mem_ty}, ptr {data_ptr}, i64 {eff_idx}"
                );

                if let Some(bin_op) = op {
                    if *elem_ty == Type::Any {
                        let code = match bin_op {
                            BinOp::Add => 0,
                            BinOp::Sub => 1,
                            BinOp::Mul => 2,
                            BinOp::Div => 3,
                            BinOp::FloorDiv => 4,
                            BinOp::Mod => 5,
                            BinOp::Pow => 6,
                            _ => {
                                return Err(Diagnostic::new(
                                    format!("unsupported compound assignment `{}=`", bin_op.symbol()),
                                    span,
                                ))
                            }
                        };
                        let old_val = self.next_tmp();
                        let _ = writeln!(out, "  {old_val} = load %ArchxAny, ptr {elem_ptr}, align 8");
                        let ra = self.eval_expr_as_any(value, out)?;
                        let nv = self.gen_any_aug_binop(bin_op, code, &old_val, &ra, span, out);
                        self.emit_drop_value(&Type::Any, &old_val, out);
                        let _ = writeln!(out, "  store %ArchxAny {nv}, ptr {elem_ptr}, align 8");
                        return Ok(());
                    }
                    if *elem_ty == Type::Float {
                        let old_val = self.next_tmp();
                        let _ = writeln!(out, "  {old_val} = load double, ptr {elem_ptr}, align 8");
                        let (rhs_ty, rhs_val) = self.eval_expr(value, out)?;
                        if rhs_ty != Type::Float {
                            return Err(Diagnostic::new(
                                format!(
                                    "operator `{}=` requires a `float` right-hand side, found `{}`",
                                    bin_op.symbol(),
                                    rhs_ty.name()
                                ),
                                value.span,
                            ));
                        }
                        let new_val = self.emit_float_arith(bin_op, &old_val, &rhs_val, out);
                        let _ = writeln!(out, "  store double {new_val}, ptr {elem_ptr}, align 8");
                        return Ok(());
                    }
                    if *elem_ty != Type::Int {
                        return Err(Diagnostic::new(
                            format!(
                                "operator `{}=` requires `int` or `float` elements, found `{}`",
                                bin_op.symbol(),
                                elem_ty.name()
                            ),
                            span,
                        ));
                    }
                    let old_val = self.next_tmp();
                    let _ = writeln!(out, "  {old_val} = load i64, ptr {elem_ptr}, align 8");
                    let (rhs_ty, rhs_val) = self.eval_expr(value, out)?;
                    if rhs_ty != Type::Int {
                        return Err(Diagnostic::new(
                            format!(
                                "operator `{}=` requires an `int` right-hand side, found `{}`",
                                bin_op.symbol(),
                                rhs_ty.name()
                            ),
                            value.span,
                        ));
                    }
                    let new_val = self.emit_int_arith(bin_op, &old_val, &rhs_val, out);
                    let _ = writeln!(out, "  store i64 {new_val}, ptr {elem_ptr}, align 8");
                } else {
                    let rhs_val = self.eval_owned_for_slot(&elem_ty, value, out)?;
                    if self.type_needs_drop(&elem_ty) {
                        let old_elem = self.emit_elem_load(&elem_ty, &elem_ptr, out);
                        self.emit_drop_value(&elem_ty, &old_elem, out);
                    }
                    self.emit_elem_store(&elem_ty, &rhs_val, &elem_ptr, out);
                }

                Ok(())
            }
        }
    }

    pub(super) fn gen_field_assign(
        &mut self,
        base_expr: &Expr,
        field: &str,
        op: Option<BinOp>,
        value: &Expr,
        span: Span,
        out: &mut String,
    ) -> Result<()> {
        if let ExprKind::Index {
            target: arr_expr,
            index: idx_expr,
        } = &base_expr.kind
        {
            if let ExprKind::Var(aname) = &arr_expr.kind {
                if let Some(entry) = self.lookup_var(aname).cloned() {
                    if let VarStorage::Soa {
                        struct_name,
                        len_val,
                        planes,
                    } = entry.storage
                    {
                        let (fidx, fty) = self.lookup_struct_field(&struct_name, field, span)?;
                        let (idx_ty, idx_val) = self.eval_expr(idx_expr, out)?;
                        if idx_ty != Type::Int {
                            return Err(Diagnostic::new(
                                format!("array index must be `int`, found `{}`", idx_ty.name()),
                                idx_expr.span,
                            ));
                        }
                        self.emit_raw_len_bounds_check(
                            arr_expr, idx_expr, &len_val, &idx_val, out,
                        )?;
                        let plane_ptr = &planes[fidx].1;
                        let mem_ty = elem_mem_ir_type(&fty);
                        let ep = self.next_tmp();
                        let _ = writeln!(
                            out,
                            "  {ep} = getelementptr inbounds {mem_ty}, ptr {plane_ptr}, i64 {idx_val}"
                        );
                        return self
                            .finish_scalar_or_typed_ptr_assign(&fty, &ep, true, op, value, span, out);
                    }
                }
            }

            let (arr_ty, vec_val) = self.eval_expr(arr_expr, out)?;
            let Type::Array(elem_ty) = arr_ty else {
                return Err(Diagnostic::new(
                    format!("cannot index into `{}`", arr_ty.name()),
                    arr_expr.span,
                ));
            };
            let Type::Struct(sname) = *elem_ty else {
                return Err(Diagnostic::new(
                    format!("cannot access field `{field}` on `{}`", elem_ty.name()),
                    span,
                ));
            };
            let (fidx, fty) = self.lookup_struct_field(&sname, field, span)?;
            if let Some(root) = root_var_of_expr(arr_expr) {
                self.check_region_escape_target(root, &fty, span)?;
            }
            let (idx_ty, idx_val) = self.eval_expr(idx_expr, out)?;
            if idx_ty != Type::Int {
                return Err(Diagnostic::new(
                    format!("array index must be `int`, found `{}`", idx_ty.name()),
                    idx_expr.span,
                ));
            }
            self.emit_bounds_check_if_needed(arr_expr, idx_expr, &vec_val, &idx_val, out)?;
            let data_ptr = self.next_tmp();
            let _ = writeln!(out, "  {data_ptr} = extractvalue %ArchxVec {vec_val}, 2");
            let fptr = self.next_tmp();
            if self.hierarchy.is_boxed(&sname) {
                let elem_ptr = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {elem_ptr} = getelementptr inbounds %ArchxStruct_{sname}, ptr {data_ptr}, i64 {idx_val}"
                );
                let handle = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {handle} = load %ArchxStruct_{sname}, ptr {elem_ptr}, align 8"
                );
                let obj = self.emit_handle_to_obj(&sname, &handle, out);
                let _ = writeln!(
                    out,
                    "  {fptr} = getelementptr inbounds %ArchxObj_{sname}, ptr {obj}, i32 0, i32 {}",
                    fidx + 2
                );
            } else {
                let _ = writeln!(
                    out,
                    "  {fptr} = getelementptr inbounds %ArchxStruct_{sname}, ptr {data_ptr}, i64 {idx_val}, i32 {fidx}"
                );
            }
            return self
                .finish_scalar_or_typed_ptr_assign(&fty, &fptr, false, op, value, span, out);
        }

        if let ExprKind::Var(vname) = &base_expr.kind {
            let entry = self.lookup_var(vname).cloned().ok_or_else(|| {
                Diagnostic::new(format!("undefined variable `{vname}`"), base_expr.span)
            })?;
            if entry.ty == Type::Any {
                let any_val = match &entry.storage {
                    VarStorage::Imm(val) => val.clone(),
                    VarStorage::Slot(ptr) => {
                        let v = self.next_tmp();
                        let _ = writeln!(
                            out,
                            "  {v} = load %ArchxAny, ptr {ptr}, align 8"
                        );
                        v
                    }
                    VarStorage::Soa { .. } => {
                        return Err(Diagnostic::new(
                            format!("internal error: dynamic value `{vname}` had SoA storage"),
                            span,
                        ))
                    }
                };
                let (fty, fptr) = self.emit_any_field_ptr(&any_val, field, span, out)?;
                return self
                    .finish_scalar_or_typed_ptr_assign(&fty, &fptr, false, op, value, span, out);
            }
            let Type::Struct(sname) = entry.ty else {
                return Err(Diagnostic::new(
                    format!("cannot access field `{field}` on `{}`", entry.ty.name()),
                    span,
                ));
            };
            let (fidx, fty) = self.lookup_struct_field(&sname, field, span)?;
            self.check_region_escape_target(vname, &fty, span)?;
            if self.hierarchy.is_boxed(&sname) {
                let handle = match &entry.storage {
                    VarStorage::Imm(val) => val.clone(),
                    VarStorage::Slot(ptr) => {
                        let h = self.next_tmp();
                        let _ = writeln!(
                            out,
                            "  {h} = load %ArchxStruct_{sname}, ptr {ptr}, align 8"
                        );
                        h
                    }
                    VarStorage::Soa { .. } => {
                        return Err(Diagnostic::new(
                            format!("internal error: boxed object `{vname}` had SoA storage"),
                            span,
                        ))
                    }
                };
                let obj = self.emit_handle_to_obj(&sname, &handle, out);
                let fptr = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {fptr} = getelementptr inbounds %ArchxObj_{sname}, ptr {obj}, i32 0, i32 {}",
                    fidx + 2
                );
                return self
                    .finish_scalar_or_typed_ptr_assign(&fty, &fptr, false, op, value, span, out);
            }
            let VarStorage::Slot(slot_ptr) = entry.storage else {
                return Err(Diagnostic::new(
                    format!("internal error: mutated struct `{vname}` lacked a slot"),
                    span,
                ));
            };
            let fptr = self.next_tmp();
            let _ = writeln!(
                out,
                "  {fptr} = getelementptr inbounds %ArchxStruct_{sname}, ptr {slot_ptr}, i32 0, i32 {fidx}"
            );
            return self
                .finish_scalar_or_typed_ptr_assign(&fty, &fptr, false, op, value, span, out);
        }

        Err(Diagnostic::new(
            "field assignment requires a struct variable or indexed struct element",
            span,
        ))
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn finish_scalar_or_typed_ptr_assign(
        &mut self,
        fty: &Type,
        fptr: &str,
        bool_as_i8: bool,
        op: Option<BinOp>,
        value: &Expr,
        span: Span,
        out: &mut String,
    ) -> Result<()> {
        if let Some(bin_op) = op {
            if *fty == Type::Float {
                let old_val = self.next_tmp();
                let _ = writeln!(out, "  {old_val} = load double, ptr {fptr}, align 8");
                let (rhs_ty, rhs_val) = self.eval_expr(value, out)?;
                if rhs_ty != Type::Float {
                    return Err(Diagnostic::new(
                        format!(
                            "operator `{}=` requires a `float` right-hand side, found `{}`",
                            bin_op.symbol(),
                            rhs_ty.name()
                        ),
                        value.span,
                    ));
                }
                let new_val = self.emit_float_arith(bin_op, &old_val, &rhs_val, out);
                let _ = writeln!(out, "  store double {new_val}, ptr {fptr}, align 8");
                return Ok(());
            }
            if *fty != Type::Int {
                return Err(Diagnostic::new(
                    format!(
                        "operator `{}=` requires an `int` or `float` field, found `{}`",
                        bin_op.symbol(),
                        fty.name()
                    ),
                    span,
                ));
            }
            let old_val = self.next_tmp();
            let _ = writeln!(out, "  {old_val} = load i64, ptr {fptr}, align 8");
            let (rhs_ty, rhs_val) = self.eval_expr(value, out)?;
            if rhs_ty != Type::Int {
                return Err(Diagnostic::new(
                    format!(
                        "operator `{}=` requires an `int` right-hand side, found `{}`",
                        bin_op.symbol(),
                        rhs_ty.name()
                    ),
                    value.span,
                ));
            }
            let new_val = self.emit_int_arith(bin_op, &old_val, &rhs_val, out);
            let _ = writeln!(out, "  store i64 {new_val}, ptr {fptr}, align 8");
            return Ok(());
        }

        if *fty == Type::Any {
            // Pythonic/any fields accept any value and store it boxed.
            let rhs_val = self.eval_owned_for_slot(&Type::Any, value, out)?;
            let old_v = self.next_tmp();
            let _ = writeln!(out, "  {old_v} = load %ArchxAny, ptr {fptr}, align 8");
            self.emit_drop_value(&Type::Any, &old_v, out);
            let _ = writeln!(out, "  store %ArchxAny {rhs_val}, ptr {fptr}, align 8");
            return Ok(());
        }
        let (rhs_ty, raw_rhs) = self.eval_expr_typed(value, Some(fty), out)?;
        if rhs_ty != *fty {
            return Err(Diagnostic::new(
                format!("field expects `{}`, found `{}`", fty.name(), rhs_ty.name()),
                value.span,
            ));
        }

        if bool_as_i8 && *fty == Type::Bool {
            self.emit_elem_store(&Type::Bool, &raw_rhs, fptr, out);
            return Ok(());
        }

        let needs_drop = self.type_needs_drop(fty);
        let rhs_val = if needs_drop {
            if self.claim_stmt_temp(&raw_rhs) {
                raw_rhs
            } else {
                self.emit_clone_value(fty, &raw_rhs, out)
            }
        } else {
            raw_rhs
        };
        let ty_ir = ir_type(fty);
        let align = ir_align(fty);
        if needs_drop {
            let old_v = self.next_tmp();
            let _ = writeln!(out, "  {old_v} = load {ty_ir}, ptr {fptr}, align {align}");
            self.emit_drop_value(fty, &old_v, out);
        }
        let _ = writeln!(out, "  store {ty_ir} {rhs_val}, ptr {fptr}, align {align}");
        Ok(())
    }

    pub(super) fn lookup_struct_field(&self, sname: &str, field: &str, span: Span) -> Result<(usize, Type)> {
        let fields = self
            .structs
            .get(sname)
            .ok_or_else(|| Diagnostic::new(format!("unknown struct `{sname}`"), span))?;
        for (i, f) in fields.iter().enumerate() {
            if f.name == field {
                return Ok((i, f.ty.clone()));
            }
        }
        Err(Diagnostic::new(
            format!("struct `{sname}` has no field `{field}`"),
            span,
        ))
    }

}
