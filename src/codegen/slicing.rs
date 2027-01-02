//! Pythonic slicing lowering: `xs[start:stop:step]` / `s[start:stop:step]` reads and slice
//! assignment, including the negative/stepped forms and dynamic `any` slicing.
use std::fmt::Write as _;

use crate::ast::*;
use crate::diag::{Diagnostic, Result, Span};

use super::soa_escape::*;
use super::*;

impl Codegen {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn gen_slice_assign(
        &mut self,
        target: &Expr,
        start: &Option<Box<Expr>>,
        stop: &Option<Box<Expr>>,
        step: &Option<Box<Expr>>,
        op: Option<BinOp>,
        value: &Expr,
        span: Span,
        out: &mut String,
    ) -> Result<()> {
        if op.is_some() {
            return Err(Diagnostic::new(
                "compound assignment on a slice is not supported",
                span,
            ));
        }
        if let Some(se) = step {
            if eval_const_int(se) != Some(1) {
                return Err(Diagnostic::new(
                    "extended slice assignment (step other than 1) is not supported",
                    se.span,
                ));
            }
        }
        if !matches!(&target.kind, ExprKind::Var(_)) {
            return Err(Diagnostic::new(
                "slice assignment on a nested target is not supported; bind it to a variable first",
                span,
            ));
        }
        let Some(root) = root_var_of_expr(target) else {
            return Err(Diagnostic::new(
                "slice assignment target must be a list variable",
                span,
            ));
        };
        let Some(entry) = self.lookup_var(root).cloned() else {
            return Err(Diagnostic::new(
                format!("undefined variable `{root}`"),
                target.span,
            ));
        };
        let Type::Array(elem_ty) = entry.ty.clone() else {
            return Err(Diagnostic::new(
                format!("slice assignment requires a `list`, found `{}`", entry.ty.name()),
                target.span,
            ));
        };
        self.check_region_escape_target(root, &elem_ty, span)?;
        let VarStorage::Slot(slot_ptr) = entry.storage.clone() else {
            return Err(Diagnostic::new(
                format!("internal error: slice-assigned list `{root}` lacked a slot"),
                span,
            ));
        };

        // Bounds from the same normalizer the read path uses (AX-026: one rule for both).
        let vec = self.next_tmp();
        let _ = writeln!(out, "  {vec} = load %ArchxVec, ptr {slot_ptr}, align 8");
        let len = self.next_tmp();
        let _ = writeln!(out, "  {len} = extractvalue %ArchxVec {vec}, 0");
        let cap = self.next_tmp();
        let _ = writeln!(out, "  {cap} = extractvalue %ArchxVec {vec}, 1");
        let data0 = self.next_tmp();
        let _ = writeln!(out, "  {data0} = extractvalue %ArchxVec {vec}, 2");
        let (start_val, has_start) = match start {
            Some(se) => (self.eval_range_int_arg(se, out)?, "true"),
            None => ("0".to_string(), "false"),
        };
        let (stop_val, has_stop) = match stop {
            Some(se) => (self.eval_range_int_arg(se, out)?, "true"),
            None => ("0".to_string(), "false"),
        };
        self.used_slice_rt = true;
        let bnds = self.next_tmp();
        let _ = writeln!(
            out,
            "  {bnds} = call fastcc {{ i64, i64 }} @archx_slice_bounds(i64 {len}, i64 {start_val}, i1 {has_start}, i64 {stop_val}, i1 {has_stop}, i64 1)"
        );
        let s_idx = self.next_tmp();
        let _ = writeln!(out, "  {s_idx} = extractvalue {{ i64, i64 }} {bnds}, 0");
        let cnt = self.next_tmp();
        let _ = writeln!(out, "  {cnt} = extractvalue {{ i64, i64 }} {bnds}, 1");
        let e_idx = self.next_tmp();
        let _ = writeln!(out, "  {e_idx} = add i64 {s_idx}, {cnt}");

        // Source list; an aliased source (`xs[:1] = xs`) is cloned first so the grow below can
        // never free the buffer being copied from.
        let (src_ty, src_val0) = self.eval_expr(value, out)?;
        let Type::Array(src_elem) = src_ty.clone() else {
            return Err(Diagnostic::new(
                format!("slice assignment source must be a `list`, found `{}`", src_ty.name()),
                value.span,
            ));
        };
        // An empty literal has no elements to store, so its (uninferred) element type is
        // irrelevant — `xs[1:] = []` clears the span regardless of how `[]` was inferred.
        let empty_src = matches!(&value.kind, ExprKind::ArrayLit(es) if es.is_empty());
        if src_elem != elem_ty && !empty_src {
            return Err(Diagnostic::new(
                format!(
                    "slice assignment source is `list[{}]` but `{root}` is `list[{}]`",
                    src_elem.name(),
                    elem_ty.name()
                ),
                value.span,
            ));
        }
        let aliased = matches!(root_var_of_expr(value), Some(rv) if rv == root);
        let (src_val, src_owned) = if aliased {
            (self.emit_clone_value(&src_ty, &src_val0, out), true)
        } else {
            let owned = self.claim_stmt_temp(&src_val0);
            (src_val0, owned)
        };
        let src_len = self.next_tmp();
        let _ = writeln!(out, "  {src_len} = extractvalue %ArchxVec {src_val}, 0");
        let src_data = self.next_tmp();
        let _ = writeln!(out, "  {src_data} = extractvalue %ArchxVec {src_val}, 2");

        let rem = self.next_tmp();
        let _ = writeln!(out, "  {rem} = sub i64 {e_idx}, {s_idx}");
        let shrunk = self.next_tmp();
        let _ = writeln!(out, "  {shrunk} = sub i64 {len}, {rem}");
        let nl2 = self.next_tmp();
        let _ = writeln!(out, "  {nl2} = add i64 {shrunk}, {src_len}");
        let tail = self.next_tmp();
        let _ = writeln!(out, "  {tail} = sub i64 {len}, {e_idx}");

        // Grow only when the source is longer than the replaced span. Region-backed lists
        // (negative capacity) cannot reallocate: a growing splice traps OOM. The merge reloads
        // the vector from the slot, so no phi is needed.
        let esz = self.emit_elem_sizeof(&elem_ty, out);
        let need_grow = self.next_tmp();
        let _ = writeln!(out, "  {need_grow} = icmp sgt i64 {src_len}, {rem}");
        let grow_lbl = self.fresh_label("slc.grow");
        let merge_lbl = self.fresh_label("slc.merge");
        self.emit_cond_br(&need_grow, &grow_lbl, &merge_lbl, out);

        self.start_block(&grow_lbl, out);
        let is_reg = self.next_tmp();
        let _ = writeln!(out, "  {is_reg} = icmp slt i64 {cap}, 0");
        let reg_lbl = self.fresh_label("slc.grow.region");
        let heap_lbl = self.fresh_label("slc.grow.heap");
        self.emit_cond_br(&is_reg, &reg_lbl, &heap_lbl, out);

        self.start_block(&reg_lbl, out);
        self.used_oom_fail = true;
        let _ = writeln!(out, "  call void @archx_oom_fail()");
        let _ = writeln!(out, "  unreachable");
        self.terminated = true;

        self.start_block(&heap_lbl, out);
        let bytes = self.emit_elem_bytes_val_mul(&nl2, &esz, out);
        let grown = self.emit_checked_realloc(&data0, &bytes, out);
        let gvec = self.build_vec_val(&len, &nl2, &grown, out);
        let _ = writeln!(out, "  store %ArchxVec {gvec}, ptr {slot_ptr}, align 8");
        self.emit_br(&merge_lbl, out);

        self.start_block(&merge_lbl, out);
        let vec_c = self.next_tmp();
        let _ = writeln!(out, "  {vec_c} = load %ArchxVec, ptr {slot_ptr}, align 8");
        let data_c = self.next_tmp();
        let _ = writeln!(out, "  {data_c} = extractvalue %ArchxVec {vec_c}, 2");

        // Free the removed elements before the tail overwrites their slots.
        let mem_ty = elem_mem_ir_type(&elem_ty);
        if self.type_needs_drop(&elem_ty) {
            let dslot = self.next_slot("slc.didx");
            let _ = writeln!(self.allocas, "  {dslot} = alloca i64, align 8");
            let _ = writeln!(out, "  store i64 {s_idx}, ptr {dslot}, align 8");
            let dc = self.fresh_label("slc.drop.cond");
            let db = self.fresh_label("slc.drop.body");
            let dd = self.fresh_label("slc.drop.done");
            self.emit_br(&dc, out);
            self.start_block(&dc, out);
            let di = self.next_tmp();
            let _ = writeln!(out, "  {di} = load i64, ptr {dslot}, align 8");
            let dmore = self.next_tmp();
            let _ = writeln!(out, "  {dmore} = icmp slt i64 {di}, {e_idx}");
            self.emit_cond_br(&dmore, &db, &dd, out);
            self.start_block(&db, out);
            let dep = self.next_tmp();
            let _ = writeln!(out, "  {dep} = getelementptr inbounds {mem_ty}, ptr {data_c}, i64 {di}");
            let dv = self.emit_elem_load(&elem_ty, &dep, out);
            self.emit_drop_value(&elem_ty, &dv, out);
            let dn = self.next_tmp();
            let _ = writeln!(out, "  {dn} = add i64 {di}, 1");
            let _ = writeln!(out, "  store i64 {dn}, ptr {dslot}, align 8");
            self.emit_br(&dc, out);
            self.start_block(&dd, out);
        }

        // Move the tail [e, len) to its new home [s+ins, ...). memmove: the ranges can overlap.
        self.used_memmove = true;
        let dst_off = self.next_tmp();
        let _ = writeln!(out, "  {dst_off} = add i64 {s_idx}, {src_len}");
        let dst_b = self.next_tmp();
        let _ = writeln!(out, "  {dst_b} = mul i64 {dst_off}, {esz}");
        let src_b = self.next_tmp();
        let _ = writeln!(out, "  {src_b} = mul i64 {e_idx}, {esz}");
        let tail_b = self.next_tmp();
        let _ = writeln!(out, "  {tail_b} = mul i64 {tail}, {esz}");
        let dst_p = self.next_tmp();
        let _ = writeln!(out, "  {dst_p} = getelementptr inbounds i8, ptr {data_c}, i64 {dst_b}");
        let src_p = self.next_tmp();
        let _ = writeln!(out, "  {src_p} = getelementptr inbounds i8, ptr {data_c}, i64 {src_b}");
        let _ = writeln!(
            out,
            "  call void @llvm.memmove.p0.p0.i64(ptr {dst_p}, ptr {src_p}, i64 {tail_b}, i1 false)"
        );

        // Copy the source elements in (cloning heap values: the list owns them afterwards).
        let cslot = self.next_slot("slc.cidx");
        let _ = writeln!(self.allocas, "  {cslot} = alloca i64, align 8");
        let _ = writeln!(out, "  store i64 0, ptr {cslot}, align 8");
        let cc = self.fresh_label("slc.copy.cond");
        let cb = self.fresh_label("slc.copy.body");
        let cd = self.fresh_label("slc.copy.done");
        self.emit_br(&cc, out);
        self.start_block(&cc, out);
        let ci = self.next_tmp();
        let _ = writeln!(out, "  {ci} = load i64, ptr {cslot}, align 8");
        let cmore = self.next_tmp();
        let _ = writeln!(out, "  {cmore} = icmp slt i64 {ci}, {src_len}");
        self.emit_cond_br(&cmore, &cb, &cd, out);
        self.start_block(&cb, out);
        let sep = self.next_tmp();
        let _ = writeln!(out, "  {sep} = getelementptr inbounds {mem_ty}, ptr {src_data}, i64 {ci}");
        let cv0 = self.emit_elem_load(&elem_ty, &sep, out);
        let cv = if self.type_needs_drop(&elem_ty) {
            self.emit_clone_value(&elem_ty, &cv0, out)
        } else {
            cv0
        };
        let doff = self.next_tmp();
        let _ = writeln!(out, "  {doff} = add i64 {s_idx}, {ci}");
        let dep2 = self.next_tmp();
        let _ = writeln!(out, "  {dep2} = getelementptr inbounds {mem_ty}, ptr {data_c}, i64 {doff}");
        self.emit_elem_store(&elem_ty, &cv, &dep2, out);
        let cn = self.next_tmp();
        let _ = writeln!(out, "  {cn} = add i64 {ci}, 1");
        let _ = writeln!(out, "  store i64 {cn}, ptr {cslot}, align 8");
        self.emit_br(&cc, out);
        self.start_block(&cd, out);

        let vec_f = self.next_tmp();
        let _ = writeln!(out, "  {vec_f} = insertvalue %ArchxVec {vec_c}, i64 {nl2}, 0");
        let _ = writeln!(out, "  store %ArchxVec {vec_f}, ptr {slot_ptr}, align 8");
        if src_owned {
            self.emit_drop_value(&src_ty, &src_val, out);
        }
        Ok(())
    }

    // ---------------- Pythonic Slicing (`xs[a:b:step]`, `s[a:b:step]`) -------

    pub(super) fn eval_slice_expr(
        &mut self,
        target: &Expr,
        start: Option<&Expr>,
        stop: Option<&Expr>,
        step: Option<&Expr>,
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        self.used_slice_rt = true;
        let (tty, tval) = self.eval_expr(target, out)?;

        if let Type::Tuple(items) = &tty {
            return self.eval_tuple_slice(items, &tval, start, stop, step, span, out);
        }

        let (start_val, has_start) = if let Some(se) = start {
            let v = self.eval_slice_bound_int(se, out)?;
            (v, "true")
        } else {
            ("0".to_string(), "false")
        };
        let (stop_val, has_stop) = if let Some(ee) = stop {
            let v = self.eval_slice_bound_int(ee, out)?;
            (v, "true")
        } else {
            ("0".to_string(), "false")
        };
        let step_val = if let Some(ste) = step {
            self.eval_slice_bound_int(ste, out)?
        } else {
            "1".to_string()
        };
        if self.is_compat() {
            let is_zero = self.next_tmp();
            let _ = writeln!(out, "  {is_zero} = icmp eq i64 {step_val}, 0");
            let ok_lbl = self.fresh_label("slice.step.ok");
            let bad_lbl = self.fresh_label("slice.step.bad");
            self.emit_cond_br(&is_zero, &bad_lbl, &ok_lbl, out);
            self.start_block(&bad_lbl, out);
            self.emit_raise_builtin(
                crate::exceptions::VALUE_ERROR,
                "slice step cannot be zero",
                out,
            );
            self.start_block(&ok_lbl, out);
        }

        match tty {
            Type::Str => {
                self.used_str_type = true;
                let rarg = self.alloc_region_arg();
                let res = self.next_tmp();
                // AX-028: compat slices count code points; the helper maps them back to bytes.
                if self.dialect.str_code_points() {
                    self.used_str_cp = true;
                    let _ = writeln!(
                        out,
                        "  {res} = call fastcc %ArchxStr @archx_str_cp_slice(%ArchxStr {tval}, i64 {start_val}, i1 {has_start}, i64 {stop_val}, i1 {has_stop}, i64 {step_val}, ptr {rarg})"
                    );
                } else {
                    self.used_str_slice = true;
                    let _ = writeln!(
                        out,
                        "  {res} = call fastcc %ArchxStr @archx_str_slice(%ArchxStr {tval}, i64 {start_val}, i1 {has_start}, i64 {stop_val}, i1 {has_stop}, i64 {step_val}, ptr {rarg})"
                    );
                }
                self.stmt_temps.push(TempDrop {
                    val: res.clone(),
                    ty: Type::Str,
                });
                Ok((Type::Str, res))
            }
            Type::Array(elem_ty) => {
                let res_vec = self.emit_vec_slice(
                    &elem_ty,
                    &tval,
                    &start_val,
                    has_start,
                    &stop_val,
                    has_stop,
                    &step_val,
                    out,
                );
                let res_ty = Type::Array(elem_ty);
                self.stmt_temps.push(TempDrop {
                    val: res_vec.clone(),
                    ty: res_ty.clone(),
                });
                Ok((res_ty, res_vec))
            }
            Type::Any => {
                self.mark_runtime_type(&Type::Any);
                self.used_any_rt = true;
                let tag = self.next_tmp();
                let _ = writeln!(out, "  {tag} = extractvalue %ArchxAny {tval}, 0");
                let w1 = self.next_tmp();
                let _ = writeln!(out, "  {w1} = extractvalue %ArchxAny {tval}, 1");
                let w2 = self.next_tmp();
                let _ = writeln!(out, "  {w2} = extractvalue %ArchxAny {tval}, 2");
                let is_s = self.next_tmp();
                let _ = writeln!(out, "  {is_s} = icmp eq i64 {tag}, 4");
                let is_l = self.next_tmp();
                let _ = writeln!(out, "  {is_l} = icmp eq i64 {tag}, 5");
                let s_lbl = self.fresh_label("aslice.str");
                let s_end = self.fresh_label("aslice.str.end");
                let chk_l = self.fresh_label("aslice.chkl");
                let l_lbl = self.fresh_label("aslice.list");
                let l_end = self.fresh_label("aslice.list.end");
                let bad_lbl = self.fresh_label("aslice.bad");
                let merge_lbl = self.fresh_label("aslice.merge");

                self.emit_cond_br(&is_s, &s_lbl, &chk_l, out);
                self.start_block(&s_lbl, out);
                let ss0 = self.next_tmp();
                let _ = writeln!(out, "  {ss0} = insertvalue %ArchxStr poison, i64 {w1}, 0");
                let ss1 = self.next_tmp();
                let _ = writeln!(out, "  {ss1} = insertvalue %ArchxStr {ss0}, i64 {w2}, 1");
                let rarg = self.alloc_region_arg();
                let sr = self.next_tmp();
                // AX-028: compat slices a boxed str by code points too.
                if self.dialect.str_code_points() {
                    self.used_str_cp = true;
                    let _ = writeln!(
                        out,
                        "  {sr} = call fastcc %ArchxStr @archx_str_cp_slice(%ArchxStr {ss1}, i64 {start_val}, i1 {has_start}, i64 {stop_val}, i1 {has_stop}, i64 {step_val}, ptr {rarg})"
                    );
                } else {
                    self.used_str_slice = true;
                    let _ = writeln!(
                        out,
                        "  {sr} = call fastcc %ArchxStr @archx_str_slice(%ArchxStr {ss1}, i64 {start_val}, i1 {has_start}, i64 {stop_val}, i1 {has_stop}, i64 {step_val}, ptr {rarg})"
                    );
                }
                let sr0 = self.next_tmp();
                let _ = writeln!(out, "  {sr0} = extractvalue %ArchxStr {sr}, 0");
                let sr1 = self.next_tmp();
                let _ = writeln!(out, "  {sr1} = extractvalue %ArchxStr {sr}, 1");
                let as0 = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {as0} = insertvalue %ArchxAny {{ i64 4, i64 0, i64 0 }}, i64 {sr0}, 1"
                );
                let as1 = self.next_tmp();
                let _ = writeln!(out, "  {as1} = insertvalue %ArchxAny {as0}, i64 {sr1}, 2");
                self.emit_br(&s_end, out);
                self.start_block(&s_end, out);
                self.emit_br(&merge_lbl, out);

                self.start_block(&chk_l, out);
                self.emit_cond_br(&is_l, &l_lbl, &bad_lbl, out);
                self.start_block(&bad_lbl, out);
                self.emit_dynamic_type_fail("dynamic value does not support slicing", span, out);

                self.start_block(&l_lbl, out);
                let lraw = self.next_tmp();
                let _ = writeln!(out, "  {lraw} = and i64 {w1}, -4");
                let lp = self.next_tmp();
                let _ = writeln!(out, "  {lp} = inttoptr i64 {lraw} to ptr");
                let lvec = self.next_tmp();
                let _ = writeln!(out, "  {lvec} = load %ArchxVec, ptr {lp}, align 8");
                let sliced_v = self.emit_vec_slice(
                    &Type::Any,
                    &lvec,
                    &start_val,
                    has_start,
                    &stop_val,
                    has_stop,
                    &step_val,
                    out,
                );
                let al = self.emit_wrap_any_vec_cell(&sliced_v, out);
                self.emit_br(&l_end, out);
                self.start_block(&l_end, out);
                self.emit_br(&merge_lbl, out);

                self.start_block(&merge_lbl, out);
                let phi = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {phi} = phi %ArchxAny [ {as1}, %{s_end} ], [ {al}, %{l_end} ]"
                );
                self.stmt_temps.push(TempDrop {
                    val: phi.clone(),
                    ty: Type::Any,
                });
                Ok((Type::Any, phi))
            }
            _ => Err(Diagnostic::new(
                format!("cannot slice value of type `{}`", tty.name()),
                span,
            )),
        }
    }

    /// Tuple slicing: bounds must be compile-time integer constants so the resulting tuple's
    /// static element types are known. CPython's negative-index and stepped-slice normalisation
    /// is applied to the constant bounds, then elements are extracted/repacked as an LLVM struct.
    #[allow(clippy::too_many_arguments)]
    fn eval_tuple_slice(
        &mut self,
        items: &[Type],
        tval: &str,
        start: Option<&Expr>,
        stop: Option<&Expr>,
        step: Option<&Expr>,
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        let const_bound = |e: &Expr| -> Result<i64> {
            eval_const_int(e).ok_or_else(|| {
                Diagnostic::new(
                    "tuple slice bounds must be compile-time integer constants",
                    e.span,
                )
            })
        };
        let n = items.len() as i64;
        let step = match step {
            None => 1,
            Some(e) => const_bound(e)?,
        };
        if step == 0 {
            return Err(Diagnostic::new("slice step cannot be zero", span));
        }
        let clamp = |raw: i64, lo: i64, hi: i64| -> i64 {
            let mut v = if raw < 0 { raw + n } else { raw };
            if v < lo {
                v = lo;
            } else if v > hi {
                v = hi;
            }
            v
        };
        let (s, e) = if step > 0 {
            let start = match start {
                None => 0,
                Some(b) => clamp(const_bound(b)?, 0, n),
            };
            let stop = match stop {
                None => n,
                Some(b) => clamp(const_bound(b)?, 0, n),
            };
            (start, stop)
        } else {
            let start = match start {
                None => n - 1,
                Some(b) => clamp(const_bound(b)?, -1, n - 1),
            };
            let stop = match stop {
                None => -1,
                Some(b) => clamp(const_bound(b)?, -1, n - 1),
            };
            (start, stop)
        };
        let mut indices: Vec<usize> = Vec::new();
        let mut i = s;
        while (if step > 0 { i < e } else { i > e }) && indices.len() <= items.len() {
            indices.push(i as usize);
            i += step;
        }
        let res_items: Vec<Type> = indices.iter().map(|&idx| items[idx].clone()).collect();
        let res_ty = Type::Tuple(res_items);
        if indices.is_empty() {
            return Ok((res_ty, "zeroinitializer".to_string()));
        }
        let tup_ir = ir_type(&Type::Tuple(items.to_vec()));
        let res_ir = ir_type(&res_ty);
        let mut agg = "undef".to_string();
        let owned_source = self.stmt_temps.iter().any(|t| t.val == tval);
        for (out_i, &idx) in indices.iter().enumerate() {
            let v = self.next_tmp();
            let _ = writeln!(out, "  {v} = extractvalue {tup_ir} {tval}, {idx}");
            let v = if self.type_needs_drop(&items[idx]) && owned_source {
                self.emit_clone_value(&items[idx], &v, out)
            } else {
                v
            };
            let na = self.next_tmp();
            let _ = writeln!(
                out,
                "  {na} = insertvalue {res_ir} {agg}, {} {v}, {out_i}",
                ir_type(&items[idx])
            );
            agg = na;
        }
        if self.type_needs_drop(&res_ty) {
            self.stmt_temps.push(TempDrop {
                val: agg.clone(),
                ty: res_ty.clone(),
            });
        }
        Ok((res_ty, agg))
    }

    fn eval_slice_bound_int(&mut self, expr: &Expr, out: &mut String) -> Result<String> {
        let (ty, val) = self.eval_expr(expr, out)?;
        match ty {
            Type::Int => Ok(val),
            Type::Any => self.emit_unbox_any(&Type::Int, &val, expr.span, out),
            _ => Err(Diagnostic::new(
                format!("slice index must be `int`, found `{}`", ty.name()),
                expr.span,
            )),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_vec_slice(
        &mut self,
        elem_ty: &Type,
        vec_val: &str,
        start_val: &str,
        has_start: &str,
        stop_val: &str,
        has_stop: &str,
        step_val: &str,
        out: &mut String,
    ) -> String {
        self.used_vec_type = true;
        let len = self.next_tmp();
        let _ = writeln!(out, "  {len} = extractvalue %ArchxVec {vec_val}, 0");
        let src_data = self.next_tmp();
        let _ = writeln!(out, "  {src_data} = extractvalue %ArchxVec {vec_val}, 2");

        let bnds = self.next_tmp();
        let _ = writeln!(
            out,
            "  {bnds} = call fastcc {{ i64, i64 }} @archx_slice_bounds(i64 {len}, i64 {start_val}, i1 {has_start}, i64 {stop_val}, i1 {has_stop}, i64 {step_val})"
        );
        let s_idx = self.next_tmp();
        let _ = writeln!(out, "  {s_idx} = extractvalue {{ i64, i64 }} {bnds}, 0");
        let cnt = self.next_tmp();
        let _ = writeln!(out, "  {cnt} = extractvalue {{ i64, i64 }} {bnds}, 1");

        let esz = self.emit_elem_sizeof(elem_ty, out);
        let bytes = self.emit_elem_bytes_val_mul(&cnt, &esz, out);
        let (dst_data, cap_val) = if !self.region_stack.is_empty() {
            let rslot = self.func_region_slot.clone().unwrap();
            let p = self.next_tmp();
            let _ = writeln!(
                out,
                "  {p} = call fastcc nonnull align 16 ptr @archx_region_alloc(ptr {rslot}, i64 {bytes})"
            );
            (p, "-1".to_string())
        } else {
            let p = self.emit_checked_malloc(&bytes, out);
            let z = self.next_tmp();
            let _ = writeln!(out, "  {z} = icmp eq i64 {cnt}, 0");
            let c = self.next_tmp();
            let _ = writeln!(out, "  {c} = select i1 {z}, i64 1, i64 {cnt}");
            (p, c)
        };

        let non_empty = self.next_tmp();
        let _ = writeln!(out, "  {non_empty} = icmp sgt i64 {cnt}, 0");
        let copy_lbl = self.fresh_label("vslice.copy");
        let done_lbl = self.fresh_label("vslice.done");
        self.emit_cond_br(&non_empty, &copy_lbl, &done_lbl, out);

        self.start_block(&copy_lbl, out);
        let mem_ty = elem_mem_ir_type(elem_ty);

        // Fast contiguous POD `memcpy` when `step == 1` and `!type_needs_drop`:
        if step_val == "1" && !self.type_needs_drop(elem_ty) {
            self.used_memcpy = true;
            let sp = self.next_tmp();
            let _ = writeln!(
                out,
                "  {sp} = getelementptr inbounds {mem_ty}, ptr {src_data}, i64 {s_idx}"
            );
            let _ = writeln!(
                out,
                "  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 {dst_data}, ptr nonnull align 1 {sp}, i64 {bytes}, i1 false)"
            );
            self.emit_br(&done_lbl, out);
        } else {
            let i_slot = self.next_slot("vslice.i");
            let _ = writeln!(self.allocas, "  {i_slot} = alloca i64, align 8");
            let cur_slot = self.next_slot("vslice.cur");
            let _ = writeln!(self.allocas, "  {cur_slot} = alloca i64, align 8");
            let _ = writeln!(out, "  store i64 0, ptr {i_slot}, align 8");
            let _ = writeln!(out, "  store i64 {s_idx}, ptr {cur_slot}, align 8");
            let cond_lbl = self.fresh_label("vslice.cond");
            let body_lbl = self.fresh_label("vslice.body");
            self.emit_br(&cond_lbl, out);

            self.start_block(&cond_lbl, out);
            let i = self.next_tmp();
            let _ = writeln!(out, "  {i} = load i64, ptr {i_slot}, align 8");
            let more = self.next_tmp();
            let _ = writeln!(out, "  {more} = icmp slt i64 {i}, {cnt}");
            self.emit_cond_br(&more, &body_lbl, &done_lbl, out);

            self.start_block(&body_lbl, out);
            let cur = self.next_tmp();
            let _ = writeln!(out, "  {cur} = load i64, ptr {cur_slot}, align 8");
            let sp = self.next_tmp();
            let _ = writeln!(
                out,
                "  {sp} = getelementptr inbounds {mem_ty}, ptr {src_data}, i64 {cur}"
            );
            let ev = self.emit_elem_load(elem_ty, &sp, out);
            let cloned = if self.type_needs_drop(elem_ty) {
                self.emit_clone_value(elem_ty, &ev, out)
            } else {
                ev
            };
            let dp = self.next_tmp();
            let _ = writeln!(
                out,
                "  {dp} = getelementptr inbounds {mem_ty}, ptr {dst_data}, i64 {i}"
            );
            self.emit_elem_store(elem_ty, &cloned, &dp, out);
            let inext = self.next_tmp();
            self.emit_proven_arith(
                out, &inext, "add", "nuw nsw", &i, "1",
                Proof::loop_bound("slice.index", "cnt <= MAX_ARRAY_LEN"),
                "slice copy loop index is guarded by i < cnt and cnt is derived from a live array length <= MAX_ARRAY_LEN (2^47); i + 1 fits i64",
            );
            let curnext = self.next_tmp();
            let _ = writeln!(out, "  {curnext} = add i64 {cur}, {step_val}");
            let _ = writeln!(out, "  store i64 {inext}, ptr {i_slot}, align 8");
            let _ = writeln!(out, "  store i64 {curnext}, ptr {cur_slot}, align 8");
            self.emit_br(&cond_lbl, out);
        }

        self.start_block(&done_lbl, out);
        self.build_vec_val(&cnt, &cap_val, &dst_data, out)
    }

}
