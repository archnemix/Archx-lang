//! Statement, `region:` block, transparent AoS-to-SoA declaration, and assignment lowering to LLVM IR.

use std::fmt::Write as _;

use crate::ast::*;
use crate::diag::{Diagnostic, Result, Span};

use super::soa_escape::*;
use super::*;

impl Codegen {
    pub(super) fn gen_block(&mut self, stmts: &[Stmt], out: &mut String) -> Result<()> {
        for (idx, stmt) in stmts.iter().enumerate() {
            self.gen_stmt(stmt, &stmts[idx + 1..], out)?;
        }
        Ok(())
    }

    pub(super) fn gen_stmt(&mut self, stmt: &Stmt, rest_in_block: &[Stmt], out: &mut String) -> Result<()> {
        self.enter_depth(stmt.span)?;
        let saved_line = self.current_line;
        self.current_line = stmt.span.line;
        let res = self.gen_stmt_inner(stmt, rest_in_block, out);
        self.current_line = saved_line;
        self.depth -= 1;
        res
    }

    pub(super) fn gen_stmt_inner(
        &mut self,
        stmt: &Stmt,
        rest_in_block: &[Stmt],
        out: &mut String,
    ) -> Result<()> {
        if self.terminated {
            let dead = self.fresh_label("dead");
            self.start_block(&dead, out);
        }

        match &stmt.kind {
            StmtKind::DelIndex { target, index } => {
                self.gen_del_index(target, index, stmt.span, out)?;
                self.flush_stmt_temps(out);
                Ok(())
            }
            StmtKind::Pass => Ok(()),
            StmtKind::LocalFunc(func) => Err(Diagnostic::new(
                format!(
                    "internal error: nested function `{}` was not lifted before codegen",
                    func.name
                ),
                stmt.span,
            )),

            StmtKind::Try {
                body,
                handlers,
                else_body,
                finally_body,
            } => self.gen_try(
                body,
                handlers,
                else_body.as_ref(),
                finally_body.as_ref(),
                stmt.span,
                out,
            ),
            StmtKind::Raise { exc } => {
                self.gen_raise(exc, stmt.span, out)?;
                Ok(())
            }

            // `global NAME` is resolved at variable lookup (see `Codegen::gen_func`); the
            // statement itself emits nothing.
            StmtKind::Global { .. } => Ok(()),

            // `del x` drops the value now and forgets the binding. A later `x = ...` introduces a
            // fresh variable (Python removes the name from the scope) and a read before that
            // reports `undefined variable`, mirroring `UnboundLocalError`. Names that are ever
            // deleted never get a typed slot (see `collect_deleted_vars`), so the drop happens on
            // the immediate and scope exit has nothing left to free.
            StmtKind::Del { name } => {
                let Some(entry) = self.lookup_var(name).cloned() else {
                    return Err(Diagnostic::new(
                        format!("cannot delete undefined variable `{name}`"),
                        stmt.span,
                    ));
                };
                // A returned value is owned by the caller, so it must not be freed here.
                if self.type_needs_drop(&entry.ty) && !self.returned_vars.contains(name) {
                    if let VarStorage::Imm(val) = &entry.storage {
                        let val = val.clone();
                        self.emit_drop_value(&entry.ty, &val, out);
                    }
                }
                for scope in self.scopes.iter_mut().rev() {
                    if scope.vars.remove(name).is_some() {
                        break;
                    }
                }
                self.flush_stmt_temps(out);
                Ok(())
            }

            StmtKind::Assert { cond, msg } => {
                let cond_val = self.eval_cond_bool(cond, "assert", out)?;
                let ok_lbl = self.fresh_label("assert.ok");
                let fail_lbl = self.fresh_label("assert.fail");
                self.emit_cond_br(&cond_val, &ok_lbl, &fail_lbl, out);

                self.start_block(&fail_lbl, out);
                let assert_saved_temps = self.stmt_temps.clone();
                let mut assert_msg: Option<String> = None;
                if let Some(mexpr) = msg {
                    let (mty, mval) = self.eval_expr(mexpr, out)?;
                    if mty != Type::Str {
                        return Err(Diagnostic::new(
                            format!("`assert` message must be `str`, found `{}`", mty.name()),
                            mexpr.span,
                        ));
                    }
                    assert_msg = Some(mval);
                }
                if self.is_compat() {
                    let mval = match &assert_msg {
                        Some(m) => m.clone(),
                        None => self.emit_exc_literal_str("", out),
                    };
                    let e = self.emit_exc_new_val(
                        crate::exceptions::ASSERTION_ERROR,
                        &mval,
                        out,
                    );
                    self.emit_exc_raise_ptr(&e, stmt.span.line, true, out);
                } else {
                    self.used_assert_fail = true;
                    match &assert_msg {
                        Some(mval) => {
                            let _ = writeln!(
                                out,
                                "  call void @archx_assert_fail(%ArchxStr {mval}, i1 true, i64 {})",
                                stmt.span.line
                            );
                        }
                        None => {
                            let _ = writeln!(
                                out,
                                "  call void @archx_assert_fail(%ArchxStr zeroinitializer, i1 false, i64 {})",
                                stmt.span.line
                            );
                        }
                    }
                    let _ = writeln!(out, "  unreachable");
                    self.terminated = true;
                }
                self.stmt_temps = assert_saved_temps;

                self.start_block(&ok_lbl, out);
                self.flush_stmt_temps(out);
                Ok(())
            }

            StmtKind::Let {
                name,
                ty: declared_ty,
                value,
            } => {
                // AX-026: module-level bindings whose name is also written through `global` share
                // the module slot. In the synthesized script main a `Let` must initialize that
                // slot instead of creating a local that shadows every later global read/write.
                if self.global_slots.contains_key(name)
                    && !self.cell_vars.contains_key(name)
                    && (self.is_script_main || self.declared_globals.contains(name))
                {
                    return self.gen_global_store(name, None, value, stmt.span, out);
                }
                if self.lookup_var(name).is_some() && !self.cell_vars.contains_key(name) {
                    return Err(Diagnostic::new(
                        format!("variable `{name}` is already defined in this scope"),
                        stmt.span,
                    ));
                }
                self.gen_let_binding(name, declared_ty.as_ref(), value, rest_in_block, stmt.span, out)
            }

            StmtKind::Return(value) => {
                if let Some(expr) = value {
                    let expected_hint = self.current_ret.clone();
                    if let ExprKind::Var(vname) = &expr.kind {
                        if !self.is_narrowed_optional(vname) {
                            if let Some(entry) = self.lookup_var(vname).cloned() {
                                if !entry.is_param
                                    && self.type_needs_drop(&entry.ty)
                                    && matches!(entry.storage, VarStorage::Slot(_))
                                    && !self.cell_vars.contains_key(vname)
                                {
                                    if let Some(expected) = &expected_hint {
                                        if *expected != entry.ty
                                            && *expected != Type::Any
                                            && *expected != Type::Optional(Box::new(entry.ty.clone()))
                                        {
                                            return Err(Diagnostic::new(
                                                format!(
                                                    "`return` type mismatch: expected `{}`, found `{}`",
                                                    expected.name(),
                                                    entry.ty.name()
                                                ),
                                                stmt.span,
                                            ));
                                        }
                                    } else if !self.is_main {
                                        return Err(Diagnostic::new(
                                            "this function does not return a value",
                                            stmt.span,
                                        ));
                                    }
                                    if expected_hint.as_ref() == Some(&entry.ty)
                                        && !self.compat_return_has_finally()
                                    {
                                        let VarStorage::Slot(slot_ptr) = entry.storage else {
                                            unreachable!()
                                        };
                                        let ty_ir = ir_type(&entry.ty);
                                        let align = ir_align(&entry.ty);
                                        let loaded = self.next_tmp();
                                        let _ = writeln!(
                                            out,
                                            "  {loaded} = load {ty_ir}, ptr {slot_ptr}, align {align}"
                                        );
                                        let final_val = self.emit_promote_return_value(
                                            &entry.ty,
                                            &loaded,
                                            Some(stmt.span),
                                            out,
                                        );
                                                        self.flush_stmt_temps(out);
                                        self.emit_func_exit_cleanup(Some(&slot_ptr), out);
                                        let _ = writeln!(out, "  ret {ty_ir} {final_val}");
                                        self.terminated = true;
                                        return Ok(());
                                    }
                                }
                            }
                        }
                    }

                    if expected_hint == Some(Type::Any) && matches!(&expr.kind, ExprKind::NoneLit) {
                        self.mark_runtime_type(&Type::Any);
                        self.used_any_rt = true;
                        self.emit_return_exit(
                            Some(("%ArchxAny", "zeroinitializer", None)),
                            out,
                        );
                        return Ok(());
                    }

                    let (ty, raw_val) = self.eval_expr_typed(expr, expected_hint.as_ref(), out)?;

                    if self.is_main && self.requires_main {
                        let main_i = if ty == Type::Any {
                            self.emit_unbox_any(&Type::Int, &raw_val, expr.span, out)?
                        } else if ty == Type::Int {
                            raw_val
                        } else {
                            return Err(Diagnostic::new(
                                "`main` must return an `int`",
                                stmt.span,
                            ));
                        };
                        let truncated = self.next_tmp();
                        let _ = writeln!(out, "  {truncated} = trunc i64 {main_i} to i32");
                        self.emit_return_exit(Some(("i32", &truncated, None)), out);
                        return Ok(());
                    }

                    match self.current_ret.clone() {
                        Some(expected) if expected == ty => {
                            let owned_val = if self.type_needs_drop(&ty) {
                                let v = if self.claim_stmt_temp(&raw_val) {
                                    raw_val
                                } else {
                                    self.emit_clone_value(&ty, &raw_val, out)
                                };
                                self.emit_promote_return_value(&ty, &v, Some(stmt.span), out)
                            } else {
                                raw_val
                            };
                            let ret_ir = ir_type(&ty);
                            let drop_ty = if self.type_needs_drop(&ty) {
                                Some(ty.clone())
                            } else {
                                None
                            };
                            self.emit_return_exit(Some((&ret_ir, &owned_val, drop_ty)), out);
                        }
                        Some(Type::Any) => {
                            let boxed = self.emit_box_any_owned(&ty, &raw_val, expr.span, out)?;
                            let final_v = self.emit_promote_return_value(
                                &Type::Any,
                                &boxed,
                                Some(expr.span),
                                out,
                            );
                            self.emit_return_exit(
                                Some(("%ArchxAny", &final_v, Some(Type::Any))),
                                out,
                            );
                        }
                        Some(expected) if ty == Type::Any => {
                            let unboxed = self.emit_unbox_any(&expected, &raw_val, expr.span, out)?;
                            let owned_val = if self.type_needs_drop(&expected) {
                                let v = if self.claim_stmt_temp(&unboxed) {
                                    unboxed
                                } else {
                                    self.emit_clone_value(&expected, &unboxed, out)
                                };
                                self.emit_promote_return_value(
                                    &expected,
                                    &v,
                                    Some(stmt.span),
                                    out,
                                )
                            } else {
                                unboxed
                            };
                            let ret_ir = ir_type(&expected);
                            let drop_ty = if self.type_needs_drop(&expected) {
                                Some(expected.clone())
                            } else {
                                None
                            };
                            self.emit_return_exit(Some((&ret_ir, &owned_val, drop_ty)), out);
                        }
                        Some(Type::Int) if ty == Type::BigInt => {
                            // AX-027 narrowing boundary: returning a big int from an `int`
                            // function traps OverflowError-style when it does not fit.
                            let narrowed = self.emit_bigint_narrow(&raw_val, out);
                            self.emit_return_exit(Some(("i64", &narrowed, None)), out);
                        }
                        Some(Type::Float) if ty == Type::BigInt => {
                            let d = self
                                .emit_numeric_as_double(&ty, &raw_val, expr.span, out)
                                .expect("bigint to double");
                            self.emit_return_exit(Some(("double", &d, None)), out);
                        }
                        Some(expected) => {
                            return Err(Diagnostic::new(
                                format!(
                                    "`return` type mismatch: expected `{}`, found `{}`",
                                    expected.name(),
                                    ty.name()
                                ),
                                stmt.span,
                            ));
                        }
                        None => {
                            return Err(Diagnostic::new(
                                "this function does not return a value",
                                stmt.span,
                            ));
                        }
                    }
                } else if self.is_main && self.requires_main {
                    self.emit_return_exit(Some(("i32", "0", None)), out);
                } else {
                    match &self.current_ret.clone() {
                        Some(Type::Any) => {
                            self.mark_runtime_type(&Type::Any);
                            self.emit_return_exit(
                                Some(("%ArchxAny", "zeroinitializer", None)),
                                out,
                            );
                        }
                        Some(Type::Optional(inner)) => {
                            let opt_ir = ir_type(&Type::Optional(inner.clone()));
                            self.emit_return_exit(Some((&opt_ir, "zeroinitializer", None)), out);
                        }
                        Some(_) => {
                            return Err(Diagnostic::new(
                                "this function must return a value",
                                stmt.span,
                            ));
                        }
                        None => {
                            self.emit_return_exit(None, out);
                        }
                    }
                }

                self.terminated = true;
                Ok(())
            }

            StmtKind::Expr(expr) => {
                self.eval_expr(expr, out)?;
                self.flush_stmt_temps(out);
                Ok(())
            }

            StmtKind::Assign { target, op, value } => {
                if op.is_none() {
                    if let AssignTarget::Var(name) = target {
                        if self.lookup_var(name).is_none() && !self.global_slots.contains_key(name) {
                            // A name deleted earlier keeps `del` semantics: rebinding it exposes
                            // the new value and leaves nothing for scope exit to free.
                            if !self.deleted_vars.contains(name) {
                                self.deleted_vars.insert(name.clone());
                            }
                            return self.gen_let_binding(
                                name,
                                None,
                                value,
                                rest_in_block,
                                stmt.span,
                                out,
                            );
                        }
                    }
                }
                self.gen_assign(target, *op, value, stmt.span, out)?;
                self.flush_stmt_temps(out);
                Ok(())
            }

            StmtKind::TupleAssign { targets, value } => {
                self.gen_tuple_assign(targets, value, stmt.span, out)
            }

            StmtKind::Match { subject, cases } => self.gen_match(subject, cases, stmt.span, out),

            StmtKind::While {
                cond,
                body,
                else_body,
            } => match else_body {
                Some(eb) => self.gen_while_else(cond, body, eb, out),
                None => self.gen_while(cond, body, out),
            },

            StmtKind::For {
                var,
                start,
                end,
                step,
                body,
                else_body,
            } => match else_body {
                Some(eb) => {
                    self.gen_for_else(var, start, end, step.as_ref(), body, eb, out)
                }
                None => self.gen_for(var, start, end, step.as_ref(), body, out),
            },

            StmtKind::ForEach {
                var,
                iter,
                body,
                else_body,
            } => {
                let _ = rest_in_block;
                match else_body {
                    Some(eb) => self.gen_foreach_else(var, iter, body, eb, out),
                    None => self.gen_foreach(var, iter, body, out),
                }
            }

            StmtKind::ForEnumerate {
                idx_var,
                elem_var,
                iter,
                start,
                body,
                else_body,
            } => match else_body {
                Some(eb) => self.gen_fused_loop_else(body, eb, out, |cg, out| {
                    cg.gen_for_enumerate(
                        idx_var,
                        elem_var,
                        iter,
                        start.as_ref(),
                        body,
                        stmt.span,
                        out,
                    )
                }),
                None => self.gen_for_enumerate(
                    idx_var,
                    elem_var,
                    iter,
                    start.as_ref(),
                    body,
                    stmt.span,
                    out,
                ),
            },

            StmtKind::ForDictItems {
                key_var,
                val_var,
                dict,
                body,
                else_body,
            } => match else_body {
                Some(eb) => self.gen_fused_loop_else(body, eb, out, |cg, out| {
                    cg.gen_for_dict_items(key_var, val_var, dict, body, stmt.span, out)
                }),
                None => self.gen_for_dict_items(key_var, val_var, dict, body, stmt.span, out),
            },

            StmtKind::ForZip {
                vars,
                iters,
                body,
                else_body,
            } => match else_body {
                Some(eb) => self.gen_fused_loop_else(body, eb, out, |cg, out| {
                    cg.gen_for_zip(vars, iters, body, stmt.span, out)
                }),
                None => self.gen_for_zip(vars, iters, body, stmt.span, out),
            },

            StmtKind::ForTupleUnpack {
                vars,
                iter,
                body,
                else_body,
            } => match else_body {
                Some(eb) => self.gen_fused_loop_else(body, eb, out, |cg, out| {
                    cg.gen_for_tuple_unpack(vars, iter, body, stmt.span, out)
                }),
                None => self.gen_for_tuple_unpack(vars, iter, body, stmt.span, out),
            },

            StmtKind::Region { body } => self.gen_region(body, out),

            StmtKind::Break => {
                if self.loop_stack.is_empty() {
                    return Err(Diagnostic::new(
                        "`break` is only allowed inside a loop",
                        stmt.span,
                    ));
                }
                if self.compat_loop_needs_finally() {
                    self.emit_compat_loop_transfer(true, out);
                    return Ok(());
                }
                let (label, sdepth, rdepth, flag) = self
                    .loop_stack
                    .last()
                    .map(|l| {
                        (
                            l.break_label.clone(),
                            l.scope_depth,
                            l.region_depth,
                            l.break_flag.clone(),
                        )
                    })
                    .ok_or_else(|| {
                        Diagnostic::new("`break` is only allowed inside a loop", stmt.span)
                    })?;
                if let Some(flag) = &flag {
                    let _ = writeln!(out, "  store i1 false, ptr {flag}, align 8");
                }
                self.emit_drops_down_to(sdepth, None, out);
                self.emit_region_exits_down_to(rdepth, out);
                self.break_count += 1;
                self.emit_br(&label, out);
                Ok(())
            }

            StmtKind::Continue => {
                if self.loop_stack.is_empty() {
                    return Err(Diagnostic::new(
                        "`continue` is only allowed inside a loop",
                        stmt.span,
                    ));
                }
                if self.compat_loop_needs_finally() {
                    self.emit_compat_loop_transfer(false, out);
                    return Ok(());
                }
                let (label, sdepth, rdepth) = self
                    .loop_stack
                    .last()
                    .map(|l| (l.continue_label.clone(), l.scope_depth, l.region_depth))
                    .ok_or_else(|| {
                        Diagnostic::new("`continue` is only allowed inside a loop", stmt.span)
                    })?;
                self.emit_drops_down_to(sdepth, None, out);
                self.emit_region_exits_down_to(rdepth, out);
                self.emit_br(&label, out);
                Ok(())
            }

            StmtKind::If {
                cond,
                then_body,
                else_body,
            } => {
                let narrowing = self.detect_optional_narrowing(cond);
                let cond_val = self.eval_cond_bool(cond, "if", out)?;
                self.flush_stmt_temps(out);

                let then_label = self.fresh_label("if.then");
                let else_label = self.fresh_label("if.else");
                let merge_label = self.fresh_label("if.merge");

                self.emit_cond_br(&cond_val, &then_label, &else_label, out);

                self.start_block(&then_label, out);
                self.push_scope();
                if let Some((ref nvar, NarrowingKind::SomeInThen)) = narrowing {
                    self.scopes
                        .last_mut()
                        .unwrap()
                        .narrowed_optionals
                        .insert(nvar.clone());
                }
                self.gen_block(then_body, out)?;
                self.pop_scope_with_drops(out);
                let then_terminated = self.terminated;
                if !then_terminated {
                    self.emit_br(&merge_label, out);
                }

                self.start_block(&else_label, out);
                if let Some(body) = else_body {
                    self.push_scope();
                    if let Some((ref nvar, NarrowingKind::NoneInThen)) = narrowing {
                        self.scopes
                            .last_mut()
                            .unwrap()
                            .narrowed_optionals
                            .insert(nvar.clone());
                    }
                    self.gen_block(body, out)?;
                    self.pop_scope_with_drops(out);
                }
                let else_terminated = self.terminated;
                if !else_terminated {
                    self.emit_br(&merge_label, out);
                }

                self.start_block(&merge_label, out);
                if then_terminated && else_terminated {
                    let _ = writeln!(out, "  unreachable");
                    self.terminated = true;
                } else if then_terminated && !else_terminated {
                    if let Some((nvar, NarrowingKind::NoneInThen)) = narrowing {
                        self.scopes
                            .last_mut()
                            .unwrap()
                            .narrowed_optionals
                            .insert(nvar);
                    }
                } else if else_terminated && !then_terminated {
                    if let Some((nvar, NarrowingKind::SomeInThen)) = narrowing {
                        self.scopes
                            .last_mut()
                            .unwrap()
                            .narrowed_optionals
                            .insert(nvar);
                    }
                }
                Ok(())
            }
        }
    }

    pub(super) fn gen_let_binding(
        &mut self,
        name: &str,
        declared_ty: Option<&Type>,
        value: &Expr,
        rest_in_block: &[Stmt],
        span: Span,
        out: &mut String,
    ) -> Result<()> {
        if let Some(t) = declared_ty {
            if *t == Type::Void {
                return Err(Diagnostic::new(
                    "cannot declare a variable of type `void`",
                    span,
                ));
            }
            validate_type(t, &self.structs, &self.enums, span)?;
            self.mark_runtime_type(t);
        }

        // AX-050 compat: a mutable captured local lives in a preallocated shared cell. Binding it
        // (re)writes the cell's value field and drops the previous value; the cell itself and its
        // reference are owned by the function entry scope.
        if let Some(cell) = self.cell_slots.get(name).cloned() {
            if let Some(decl) = declared_ty {
                if *decl != cell.ty {
                    return Err(Diagnostic::new(
                        format!(
                            "variable `{name}` is captured mutably as `{}`, but declared `{}`",
                            cell.ty.name(),
                            decl.name()
                        ),
                        span,
                    ));
                }
            }
            self.mark_runtime_type(&cell.ty);
            let new_val = self.eval_owned_for_slot(&cell.ty, value, out)?;
            let old_val = self.next_tmp();
            let _ = writeln!(
                out,
                "  {old_val} = load {}, ptr {}, align {}",
                ir_type(&cell.ty),
                cell.field,
                ir_align(&cell.ty)
            );
            self.emit_drop_value(&cell.ty, &old_val, out);
            let _ = writeln!(
                out,
                "  store {} {new_val}, ptr {}, align {}",
                ir_type(&cell.ty),
                cell.field,
                ir_align(&cell.ty)
            );
            self.flush_stmt_temps(out);
            return Ok(());
        }

        // Adaptive Dual-Mode Type Engine:
        // 1. If `name` is rebound to incompatible types later (`name = "a"; name = 18`) or `None`,
        //    promote `name` to `%ArchxAny`.
        // 2. If `name` is an unannotated empty container (`[]`, `{}`, `set()`), specialize it to
        //    Tier-1 native `[T]`/`dict[K, V]`/`set[T]` when usage is homogeneous!
        let adaptive_ty: Option<Type> = if let Some(t) = declared_ty {
            Some(t.clone())
        } else if self.adaptive_hints.dynamic_vars.contains(name)
            || matches!(&value.kind, ExprKind::NoneLit)
        {
            Some(Type::Any)
        } else {
            self.adaptive_hints.specialized_containers.get(name).cloned()
        };

        let is_mutated = self.mutated_vars.contains(name);
        // AX-094: ask the escape analysis whether this binding's backing storage can live on
        // the stack or in the implicit frame region. Dynamic/any bindings stay on the existing
        // heap/boxing paths.
        let promo = if !is_mutated
            && adaptive_ty.as_ref() != Some(&Type::Any)
            && !self.adaptive_hints.dynamic_vars.contains(name)
            && !matches!(&value.kind, ExprKind::NoneLit)
        {
            self.escape_plan
                .lookup(name, span)
                .cloned()
                .unwrap_or_default()
        } else {
            super::escape::BindingPromo::default()
        };
        let promo_alloc_before = self.promo_region_alloc_count;

        if !is_mutated && self.region_stack.is_empty() && adaptive_ty.as_ref() != Some(&Type::Any) {
            let saved_promo_region = self.promo_region_active;
            let saved_stack_req = self.stack_list_request;
            if promo.region_ok {
                self.promo_region_active = true;
            }
            let soa_res =
                self.try_emit_transparent_soa(name, adaptive_ty.as_ref(), value, rest_in_block, out);
            self.promo_region_active = saved_promo_region;
            self.stack_list_request = saved_stack_req;
            if let Some(soa_storage) = soa_res? {
                self.flush_stmt_temps(out);
                let sname = match &soa_storage {
                    VarStorage::Soa { struct_name, .. } => struct_name.clone(),
                    _ => unreachable!(),
                };
                let soa_ty = Type::Array(Box::new(Type::Struct(sname.clone())));
                if promo.region_ok {
                    let proof_val = format!("binding:{}:{}:{}", name, span.line, span.col);
                    self.emit_binding_region_proof(
                        name,
                        &soa_ty,
                        &proof_val,
                        span,
                        promo_alloc_before,
                        out,
                    );
                }
                self.scopes.last_mut().unwrap().vars.insert(
                    name.to_string(),
                    VarEntry {
                        ty: soa_ty,
                        storage: soa_storage,
                        is_param: false,
                        region_depth: self.region_stack.len(),
                    },
                );
                return Ok(());
            }
        }

        let (ty, val) = if let Some(expected) = &adaptive_ty {
            self.mark_runtime_type(expected);
            let saved_promo_region = self.promo_region_active;
            let saved_stack_req = self.stack_list_request;
            if promo.region_ok {
                self.promo_region_active = true;
            }
            if promo.stack_ok && promo.list_candidate {
                self.stack_list_request = true;
            }
            let eval_res = self.eval_owned_for_slot(expected, value, out);
            self.promo_region_active = saved_promo_region;
            self.stack_list_request = saved_stack_req;
            let owned = eval_res?;
            (expected.clone(), owned)
        } else {
            let saved_promo_region = self.promo_region_active;
            let saved_stack_req = self.stack_list_request;
            if promo.region_ok {
                self.promo_region_active = true;
            }
            if promo.stack_ok && promo.list_candidate {
                self.stack_list_request = true;
            }
            let eval_res = self.eval_expr(value, out);
            self.promo_region_active = saved_promo_region;
            self.stack_list_request = saved_stack_req;
            let (inferred_ty, raw_val) = eval_res?;
            if inferred_ty == Type::Void {
                return Err(Diagnostic::new(
                    "cannot store a `void` / `None` value in a variable",
                    span,
                ));
            }
            self.mark_runtime_type(&inferred_ty);
            let needs_drop = self.type_needs_drop(&inferred_ty);
            let v = if needs_drop && !matches!(&value.kind, ExprKind::Str(_)) {
                if self.claim_stmt_temp(&raw_val) {
                    raw_val
                } else {
                    self.emit_clone_value(&inferred_ty, &raw_val, out)
                }
            } else {
                raw_val
            };
            (inferred_ty, v)
        };
        let is_promoted_vec = self.promoted_vector_data.contains(&val);
        if promo.region_ok {
            self.emit_binding_region_proof(name, &ty, &val, span, promo_alloc_before, out);
        }

        if !is_mutated && ty.is_array() {
            if let Some(known) = self.infer_known_array_len(value) {
                self.scopes
                    .last_mut()
                    .unwrap()
                    .known_lens
                    .insert(name.to_string(), known);
            }
        }

        let needs_drop = self.type_needs_drop(&ty);
        self.flush_stmt_temps(out);

        let is_returned = self.returned_vars.contains(name);
        let is_1d_pod_array = matches!(
            &ty,
            Type::Array(elem) if matches!(elem.as_ref(), Type::Int | Type::Float | Type::Bool)
        );
        let is_const_safe_str = ty == Type::Str && matches!(&value.kind, ExprKind::Str(_));
        let is_region_pod_vec = !self.region_stack.is_empty()
            && is_1d_pod_array
            && matches!(
                &value.kind,
                ExprKind::ArrayLit(_) | ExprKind::ArrayRepeat { .. }
            );

        let storage =
            if !is_mutated && (!needs_drop || is_const_safe_str || (is_region_pod_vec && !is_returned))
            {
                VarStorage::Imm(val)
            } else if !is_mutated
                && is_1d_pod_array
                && !is_returned
                && self.region_stack.is_empty()
            {
                let is_empty_lit = matches!(&value.kind, ExprKind::ArrayLit(es) if es.is_empty());
                if !is_empty_lit && !is_promoted_vec {
                    let data_ptr = self.next_tmp();
                    let _ = writeln!(out, "  {data_ptr} = extractvalue %ArchxVec {val}, 2");
                    if self.is_compat() {
                        let slot = self.next_slot("var.arrdata");
                        let _ = writeln!(self.allocas, "  {slot} = alloca ptr, align 8");
                        let _ = writeln!(self.allocas, "  store ptr null, ptr {slot}, align 8");
                        let _ = writeln!(out, "  store ptr {data_ptr}, ptr {slot}, align 8");
                        self.scopes
                            .last_mut()
                            .unwrap()
                            .owned_buffers
                            .push(DropTarget::DataPtrSlot { ptr_slot: slot });
                    } else {
                        self.scopes
                            .last_mut()
                            .unwrap()
                            .owned_buffers
                            .push(DropTarget::DataPtr(data_ptr));
                    }
                }
                VarStorage::Imm(val)
            } else {
                let ptr = self.next_slot(&format!("var.{name}"));
                let ty_ir = ir_type(&ty);
                let align = ir_align(&ty);
                let _ = writeln!(self.allocas, "  {ptr} = alloca {ty_ir}, align {align}");
                if self.is_compat() {
                    // Keep drop-owning slots safe on exception edges that can reach scope
                    // cleanup before the first store in a later loop iteration.
                    let _ = writeln!(
                        self.allocas,
                        "  store {ty_ir} zeroinitializer, ptr {ptr}, align {align}"
                    );
                }
                let _ = writeln!(out, "  store {ty_ir} {val}, ptr {ptr}, align {align}");

                if needs_drop && !is_region_pod_vec {
                    self.scopes
                        .last_mut()
                        .unwrap()
                        .owned_buffers
                        .push(DropTarget::TypedSlot {
                            ptr: ptr.clone(),
                            ty: ty.clone(),
                        });
                }
                VarStorage::Slot(ptr)
            };

        self.scopes.last_mut().unwrap().vars.insert(
            name.to_string(),
            VarEntry {
                ty,
                storage,
                is_param: false,
                region_depth: self.region_stack.len(),
            },
        );
        Ok(())
    }

    pub(super) fn gen_region(&mut self, body: &[Stmt], out: &mut String) -> Result<()> {
        let rslot = self.func_region_slot.clone().expect("func_region_slot set");

        let rsave = if self.region_stack.is_empty() {
            RegionSave::Root
        } else {
            let saved_cur = self.next_tmp();
            let _ = writeln!(out, "  {saved_cur} = load ptr, ptr {rslot}, align 8");
            let end_gep = self.next_tmp();
            let _ = writeln!(
                out,
                "  {end_gep} = getelementptr inbounds %ArchxRegion, ptr {rslot}, i32 0, i32 1"
            );
            let saved_end = self.next_tmp();
            let _ = writeln!(out, "  {saved_end} = load ptr, ptr {end_gep}, align 8");
            let tail_gep = self.next_tmp();
            let _ = writeln!(
                out,
                "  {tail_gep} = getelementptr inbounds %ArchxRegion, ptr {rslot}, i32 0, i32 3"
            );
            let saved_tail = self.next_tmp();
            let _ = writeln!(out, "  {saved_tail} = load ptr, ptr {tail_gep}, align 8");
            RegionSave::Nested {
                saved_cur,
                saved_end,
                saved_tail,
            }
        };

        self.push_scope();
        self.region_stack.push(rsave.clone());

        self.gen_block(body, out)?;

        self.region_stack.pop();
        self.pop_scope_with_drops(out);
        if !self.terminated {
            self.emit_single_region_exit(&rsave, out);
        }
        Ok(())
    }

    pub(super) fn emit_single_region_exit(&mut self, rsave: &RegionSave, out: &mut String) {
        let rslot = self.func_region_slot.clone().unwrap();
        match rsave {
            RegionSave::Root => {
                let _ = writeln!(
                    out,
                    "  call fastcc void @archx_region_rewind_root(ptr {rslot})"
                );
            }
            RegionSave::Nested {
                saved_cur,
                saved_end,
                saved_tail,
            } => {
                let _ = writeln!(out, "  store ptr {saved_cur}, ptr {rslot}, align 8");
                let end_gep = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {end_gep} = getelementptr inbounds %ArchxRegion, ptr {rslot}, i32 0, i32 1"
                );
                let _ = writeln!(out, "  store ptr {saved_end}, ptr {end_gep}, align 8");
                let tail_gep = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {tail_gep} = getelementptr inbounds %ArchxRegion, ptr {rslot}, i32 0, i32 3"
                );
                let _ = writeln!(out, "  store ptr {saved_tail}, ptr {tail_gep}, align 8");
            }
        }
    }

    pub(super) fn emit_region_exits_down_to(&mut self, target_depth: usize, out: &mut String) {
        if let Some(outer) = self.region_stack.get(target_depth).cloned() {
            self.emit_single_region_exit(&outer, out);
        }
    }

    // ---------------- Transparent SoA lowering -------------------------------

    pub(super) fn try_emit_transparent_soa(
        &mut self,
        var_name: &str,
        declared_ty: Option<&Type>,
        value: &Expr,
        rest_in_block: &[Stmt],
        out: &mut String,
    ) -> Result<Option<VarStorage>> {
        let ExprKind::ArrayRepeat {
            value: elem_expr,
            count: count_expr,
            python_repetition,
        } = &value.kind
        else {
            return Ok(None);
        };
        let ExprKind::Call {
            name: sname,
            args: field_args,
        } = &elem_expr.kind
        else {
            return Ok(None);
        };
        let Some(fields) = self.structs.get(sname).cloned() else {
            return Ok(None);
        };
        if self.hierarchy.is_boxed(sname) {
            return Ok(None);
        }
        if fields.len() < 2
            || !fields
                .iter()
                .all(|f| matches!(f.ty, Type::Int | Type::Float | Type::Bool))
        {
            return Ok(None);
        }
        if let Some(decl) = declared_ty {
            if *decl != Type::Array(Box::new(Type::Struct(sname.clone()))) {
                return Ok(None);
            }
        }
        if var_escapes_soa(rest_in_block, var_name, &self.mutating_method_names) {
            return Ok(None);
        }

        if field_args.len() != fields.len() {
            return Err(Diagnostic::new(
                format!(
                    "struct `{sname}` expects {} field{}, found {}",
                    fields.len(),
                    if fields.len() == 1 { "" } else { "s" },
                    field_args.len()
                ),
                elem_expr.span,
            ));
        }

        let mut init_vals = Vec::with_capacity(fields.len());
        for (i, arg) in field_args.iter().enumerate() {
            let (fty, fval) = self.eval_expr_typed(arg, Some(&fields[i].ty), out)?;
            if fty != fields[i].ty {
                return Err(Diagnostic::new(
                    format!(
                        "field `{}` of `{sname}` expects `{}`, found `{}`",
                        fields[i].name,
                        fields[i].ty.name(),
                        fty.name()
                    ),
                    arg.span,
                ));
            }
            init_vals.push((fty, fval));
        }

        let (count_ty, count_val) = self.eval_expr(count_expr, out)?;
        if count_ty != Type::Int {
            return Err(Diagnostic::new(
                format!(
                    "array repeat count must be `int`, found `{}`",
                    count_ty.name()
                ),
                count_expr.span,
            ));
        }

        let count_val =
            self.emit_repeat_count_check(count_expr, &count_val, out, *python_repetition)?;

        if let Some(known) = self.infer_known_array_len(value) {
            self.scopes
                .last_mut()
                .unwrap()
                .known_lens
                .insert(var_name.to_string(), known);
        }

        let mut planes: Vec<(Type, String)> = Vec::with_capacity(fields.len());
        let use_region = self.alloc_region_active();
        for (fty, init_val) in init_vals {
            let elem_size = if fty == Type::Bool { 1 } else { 8 };
            let is_zero = (fty == Type::Int && init_val == "0")
                || (fty == Type::Float && init_val == "0x0000000000000000")
                || (fty == Type::Bool && init_val == "false");
            let plane_ptr = if use_region {
                let bytes = self.emit_elem_bytes_mul(&count_val, elem_size, out);
                let p = self.emit_promoted_region_alloc(
                    &bytes,
                    &format!("non-escaping SoA plane `{}`", fty.name()),
                    Some(count_expr.span),
                    out,
                );
                self.emit_scalar_fill_loop(&fty, &init_val, &p, &count_val, out);
                p
            } else if is_zero {
                self.emit_checked_calloc(&count_val, elem_size, out)
            } else {
                let bytes = self.emit_elem_bytes_mul(&count_val, elem_size, out);
                let p = self.emit_checked_malloc(&bytes, out);
                self.emit_scalar_fill_loop(&fty, &init_val, &p, &count_val, out);
                p
            };
            if use_region {
                // AX-094: region-promoted planes live in the frame region and are released by
                // its chain teardown; a per-plane DataPtr free would free a region sub-pointer.
                self.function_has_promotion = true;
            } else if self.is_compat() {
                let slot = self.next_slot("var.plane");
                let _ = writeln!(self.allocas, "  {slot} = alloca ptr, align 8");
                let _ = writeln!(self.allocas, "  store ptr null, ptr {slot}, align 8");
                let _ = writeln!(out, "  store ptr {plane_ptr}, ptr {slot}, align 8");
                self.scopes
                    .last_mut()
                    .unwrap()
                    .owned_buffers
                    .push(DropTarget::DataPtrSlot { ptr_slot: slot });
            } else {
                self.scopes
                    .last_mut()
                    .unwrap()
                    .owned_buffers
                    .push(DropTarget::DataPtr(plane_ptr.clone()));
            }
            if let Some((_, prev_plane)) = planes.last() {
                // AX-068: SoA planes come from distinct live calloc/malloc allocations, so
                // they are disjoint. Record it rather than claiming a bare noalias flag.
                let detail = format!(
                    "SoA plane pointers {prev_plane} and {plane_ptr} are results of separate live allocations and cannot overlap"
                );
                self.emit_proof_comment(
                    out,
                    &plane_ptr,
                    Proof::Disjoint {
                        other: prev_plane.clone(),
                    },
                    "alias",
                    &detail,
                    Some(count_expr.span),
                );
            }
            planes.push((fty, plane_ptr));
        }

        Ok(Some(VarStorage::Soa {
            struct_name: sname.clone(),
            len_val: count_val,
            planes,
        }))
    }

    // ---------------- Loops --------------------------------------------------

    // ---------------- Assignments --------------------------------------------

    pub(super) fn check_region_escape_target(&self, root_var: &str, val_ty: &Type, span: Span) -> Result<()> {
        if !self.region_stack.is_empty() && self.type_needs_drop(val_ty) {
            if let Some(entry) = self.lookup_var(root_var) {
                if entry.region_depth < self.region_stack.len() {
                    return Err(Diagnostic::new(
                        format!(
                            "cannot store heap/region value of type `{}` into outer variable `{root_var}` inside `region:`",
                            val_ty.name()
                        ),
                        span,
                    ));
                }
            }
        }
        Ok(())
    }

}
