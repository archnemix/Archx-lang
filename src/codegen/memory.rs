//! Checked heap/slice allocation helpers (`2^47` invariant, `align 16`), element load/store/fill loops,
//! and induction/array bounds-check elision analyses.

use std::fmt::Write as _;

use crate::ast::*;
use crate::diag::{Diagnostic, Result};

use super::analysis::*;
use super::*;

/// Ranges (inclusive `[lo, hi]`) justifying a `prove_int_arith_no_overflow` decision.
pub(super) struct NoOverflowProof {
    pub(super) lhs: (i64, i64),
    pub(super) rhs: (i64, i64),
    pub(super) result: (i64, i64),
}

impl Codegen {
    // ---------------- Array & Memory Helpers ---------------------------------

    pub(super) fn build_vec_val(&mut self, len: &str, cap: &str, data: &str, out: &mut String) -> String {
        let v0 = self.next_tmp();
        let _ = writeln!(out, "  {v0} = insertvalue %ArchxVec poison, i64 {len}, 0");
        let v1 = self.next_tmp();
        let _ = writeln!(out, "  {v1} = insertvalue %ArchxVec {v0}, i64 {cap}, 1");
        let v2 = self.next_tmp();
        let _ = writeln!(out, "  {v2} = insertvalue %ArchxVec {v1}, ptr {data}, 2");
        v2
    }

    pub(super) fn emit_elem_sizeof(&mut self, elem_ty: &Type, out: &mut String) -> String {
        match elem_ty {
            Type::Bool => "1".to_string(),
            Type::Int
            | Type::Float
            | Type::Dict(_, _)
            | Type::Set(_)
            | Type::Ptr
            | Type::CStr
            | Type::Exception
            | Type::Fn { .. } => "8".to_string(),
            Type::BigInt => "16".to_string(),
            Type::Str => "16".to_string(),
            Type::Array(_) | Type::Any => "24".to_string(),
            Type::Struct(_)
            | Type::Enum(_)
            | Type::GenericInst { .. }
            | Type::Tuple(_)
            | Type::Result { .. }
            | Type::Optional(_) => {
                let mem_ty = elem_mem_ir_type(elem_ty);
                let gp = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {gp} = getelementptr {mem_ty}, ptr null, i64 1"
                );
                let sz = self.next_tmp();
                let _ = writeln!(out, "  {sz} = ptrtoint ptr {gp} to i64");
                sz
            }
            Type::Void => "0".to_string(),
        }
    }

    pub(super) fn static_type_size(&self, ty: &Type) -> Option<i64> {
        self.static_type_layout(ty, 0).map(|(_, size)| size)
    }

    fn static_type_layout(&self, ty: &Type, depth: usize) -> Option<(i64, i64)> {
        if depth > 64 {
            return None;
        }
        let align_up = |value: i64, align: i64| (value + align - 1) / align * align;
        match ty {
            Type::Bool => Some((1, 1)),
            Type::Int
            | Type::Float
            | Type::Dict(_, _)
            | Type::Set(_)
            | Type::Ptr
            | Type::CStr
            | Type::Exception
            | Type::Fn { .. } => Some((8, 8)),
            Type::Str | Type::BigInt => Some((8, 16)),
            Type::Array(_) | Type::Any => Some((8, 24)),
            Type::GenericInst { .. } => None,
            Type::Optional(inner) => {
                let (ia, is) = self.static_type_layout(inner, depth + 1)?;
                let align = ia.max(1);
                let off = align_up(1, align);
                let size = align_up(off + is, align);
                Some((align, size))
            }
            Type::Result { ok, err } => {
                let words = self.type_slot_words(ok).max(self.type_slot_words(err)).max(1) as i64;
                Some((8, 8 + 8 * words))
            }
            Type::Tuple(items) => {
                if items.is_empty() {
                    return Some((1, 1));
                }
                let mut off = 0i64;
                let mut align = 1i64;
                for item in items {
                    let (a, s) = self.static_type_layout(item, depth + 1)?;
                    align = align.max(a);
                    off = align_up(off, a) + s;
                }
                Some((align, align_up(off, align)))
            }
            Type::Struct(sname) => {
                // AX-052: boxed classes/traits are a one-pointer handle (`%ArchxStruct_X = { ptr }`),
                // not the inline field aggregate; their heap object layout lives in `%ArchxObj_X`.
                if self.hierarchy.is_boxed(sname) || self.hierarchy.is_trait(sname) {
                    return Some((8, 8));
                }
                let fields = self.structs.get(sname)?;
                if fields.is_empty() {
                    return Some((1, 1));
                }
                let mut off = 0i64;
                let mut align = 1i64;
                for field in fields {
                    let (a, s) = self.static_type_layout(&field.ty, depth + 1)?;
                    align = align.max(a);
                    off = align_up(off, a) + s;
                }
                Some((align, align_up(off, align)))
            }
            Type::Enum(ename) => {
                let words = self
                    .enums
                    .get(ename)
                    .map(|info| info.payload_words as i64)
                    .unwrap_or(0);
                Some((8, 8 + 8 * words))
            }
            Type::Void => Some((1, 0)),
        }
    }

    pub(super) fn emit_type_bytes_const_mul(&mut self, elem_ty: &Type, count: i64, out: &mut String) -> String {
        if count == 0 {
            return "1".to_string();
        }
        let sz = self.emit_elem_sizeof(elem_ty, out);
        if let Ok(c_sz) = sz.parse::<i64>() {
            return (count * c_sz).to_string();
        }
        self.emit_elem_bytes_val_mul(&count.to_string(), &sz, out)
    }

    pub(super) fn emit_elem_bytes_val_mul(&mut self, count: &str, elem_sz: &str, out: &mut String) -> String {
        if elem_sz == "1" {
            let z = self.next_tmp();
            let _ = writeln!(out, "  {z} = icmp eq i64 {count}, 0");
            let r = self.next_tmp();
            let _ = writeln!(out, "  {r} = select i1 {z}, i64 1, i64 {count}");
            return r;
        }
        self.used_smul_ovf = true;
        self.used_oom_fail = true;
        let pair = self.next_tmp();
        let _ = writeln!(
            out,
            "  {pair} = call {{ i64, i1 }} @llvm.smul.with.overflow.i64(i64 {count}, i64 {elem_sz})"
        );
        let raw = self.next_tmp();
        let _ = writeln!(out, "  {raw} = extractvalue {{ i64, i1 }} {pair}, 0");
        let ovf = self.next_tmp();
        let _ = writeln!(out, "  {ovf} = extractvalue {{ i64, i1 }} {pair}, 1");
        let oom_lbl = self.fresh_label("mul.oom");
        let ok_lbl = self.fresh_label("mul.ok");
        self.emit_cond_br(&ovf, &oom_lbl, &ok_lbl, out);

        self.start_block(&oom_lbl, out);
        let _ = writeln!(out, "  call void @archx_oom_fail()");
        let _ = writeln!(out, "  unreachable");
        self.terminated = true;

        self.start_block(&ok_lbl, out);
        let z = self.next_tmp();
        let _ = writeln!(out, "  {z} = icmp eq i64 {raw}, 0");
        let r = self.next_tmp();
        let _ = writeln!(out, "  {r} = select i1 {z}, i64 1, i64 {raw}");
        r
    }

    pub(super) fn emit_elem_bytes_mul(&mut self, count: &str, elem_size: i64, out: &mut String) -> String {
        let raw = if elem_size == 1 {
            count.to_string()
        } else {
            let r = self.next_tmp();
            let detail = format!(
                "allocation element count is bounded by MAX_ARRAY_LEN (2^47) and constant element size {elem_size} <= 24; product fits i64"
            );
            self.emit_proven_binop(
                out,
                &r,
                "mul",
                "nuw nsw",
                count,
                &elem_size.to_string(),
                Proof::NoOverflow,
                "allocation",
                &detail,
                None,
            );
            r
        };
        let z = self.next_tmp();
        let _ = writeln!(out, "  {z} = icmp eq i64 {raw}, 0");
        let safe = self.next_tmp();
        let _ = writeln!(out, "  {safe} = select i1 {z}, i64 1, i64 {raw}");
        safe
    }

    pub(super) fn emit_checked_malloc(&mut self, bytes: &str, out: &mut String) -> String {
        self.used_malloc = true;
        self.used_oom_fail = true;
        let ptr = self.next_tmp();
        let inst = format!(
            "{ptr} = call noalias align 16 ptr @malloc(i64 {bytes})"
        );
        self.emit_proven_inst(
            out,
            &ptr,
            &inst,
            Proof::Aligned { bytes: 16 },
            "allocation",
            "malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)",
            None,
        );
        let is_null = self.next_tmp();
        let _ = writeln!(out, "  {is_null} = icmp eq ptr {ptr}, null");
        let ok_lbl = self.fresh_label("alloc.ok");
        let oom_lbl = self.fresh_label("alloc.oom");
        self.emit_cond_br(&is_null, &oom_lbl, &ok_lbl, out);

        self.start_block(&oom_lbl, out);
        let _ = writeln!(out, "  call void @archx_oom_fail()");
        let _ = writeln!(out, "  unreachable");
        self.terminated = true;

        self.start_block(&ok_lbl, out);
        self.emit_proof_comment(
            out,
            &ptr,
            Proof::NoAlias { other: String::new() },
            "allocation",
            "the malloc declaration carries noalias: a fresh allocation does not alias any other live object",
            None,
        );
        self.emit_proof_comment(
            out,
            &ptr,
            Proof::NonNull,
            "allocation",
            "the null-check branch (`ptr != null`) dominates this block; ptr is nonnull",
            None,
        );
        ptr
    }

    pub(super) fn emit_checked_calloc(&mut self, count: &str, elem_size: i64, out: &mut String) -> String {
        self.used_calloc = true;
        self.used_oom_fail = true;
        let safe_count = if count == "0" {
            "1".to_string()
        } else {
            let z = self.next_tmp();
            let _ = writeln!(out, "  {z} = icmp eq i64 {count}, 0");
            let s = self.next_tmp();
            let _ = writeln!(out, "  {s} = select i1 {z}, i64 1, i64 {count}");
            s
        };
        let ptr = self.next_tmp();
        let inst = format!(
            "{ptr} = call noalias align 16 ptr @calloc(i64 {safe_count}, i64 {elem_size})"
        );
        self.emit_proven_inst(
            out,
            &ptr,
            &inst,
            Proof::Aligned { bytes: 16 },
            "allocation",
            "calloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)",
            None,
        );
        let is_null = self.next_tmp();
        let _ = writeln!(out, "  {is_null} = icmp eq ptr {ptr}, null");
        let ok_lbl = self.fresh_label("calloc.ok");
        let oom_lbl = self.fresh_label("calloc.oom");
        self.emit_cond_br(&is_null, &oom_lbl, &ok_lbl, out);

        self.start_block(&oom_lbl, out);
        let _ = writeln!(out, "  call void @archx_oom_fail()");
        let _ = writeln!(out, "  unreachable");
        self.terminated = true;

        self.start_block(&ok_lbl, out);
        self.emit_proof_comment(
            out,
            &ptr,
            Proof::NoAlias { other: String::new() },
            "allocation",
            "the calloc declaration carries noalias: a fresh allocation does not alias any other live object",
            None,
        );
        self.emit_proof_comment(
            out,
            &ptr,
            Proof::NonNull,
            "allocation",
            "the null-check branch (`ptr != null`) dominates this block; ptr is nonnull",
            None,
        );
        ptr
    }

    pub(super) fn emit_checked_realloc(&mut self, old_ptr: &str, bytes: &str, out: &mut String) -> String {
        self.used_realloc = true;
        self.used_oom_fail = true;
        let ptr = self.next_tmp();
        let inst = format!(
            "{ptr} = call align 16 ptr @realloc(ptr {old_ptr}, i64 {bytes})"
        );
        self.emit_proven_inst(
            out,
            &ptr,
            &inst,
            Proof::Aligned { bytes: 16 },
            "allocation",
            "realloc preserves the 16-byte Archx allocation alignment (declared align 16)",
            None,
        );
        let is_null = self.next_tmp();
        let _ = writeln!(out, "  {is_null} = icmp eq ptr {ptr}, null");
        let ok_lbl = self.fresh_label("realloc.ok");
        let oom_lbl = self.fresh_label("realloc.oom");
        self.emit_cond_br(&is_null, &oom_lbl, &ok_lbl, out);

        self.start_block(&oom_lbl, out);
        let _ = writeln!(out, "  call void @archx_oom_fail()");
        let _ = writeln!(out, "  unreachable");
        self.terminated = true;

        self.start_block(&ok_lbl, out);
        self.emit_proof_comment(
            out,
            &ptr,
            Proof::NonNull,
            "allocation",
            "the null-check branch (`ptr != null`) dominates this block; ptr is nonnull",
            None,
        );
        ptr
    }

    pub(super) fn emit_scalar_fill_loop(
        &mut self,
        elem_ty: &Type,
        init_val: &str,
        data_ptr: &str,
        count_val: &str,
        out: &mut String,
    ) {
        if *elem_ty == Type::Bool {
            self.used_memset = true;
            let byte_val = self.next_tmp();
            let _ = writeln!(out, "  {byte_val} = zext i1 {init_val} to i8");
            let _ = writeln!(
                out,
                "  call void @llvm.memset.p0.i64(ptr nonnull align 16 {data_ptr}, i8 {byte_val}, i64 {count_val}, i1 false)"
            );
            return;
        }
        if (*elem_ty == Type::Int && init_val == "0")
            || (*elem_ty == Type::Float && init_val == "0x0000000000000000")
        {
            self.used_memset = true;
            let bytes = self.next_tmp();
            let detail = "fill count is validated by emit_repeat_count_check in [0, MAX_ARRAY_LEN] (2^47); count << 3 fits i64".to_string();
            self.emit_proven_binop(
                out,
                &bytes,
                "shl",
                "nuw nsw",
                count_val,
                "3",
                Proof::NoOverflow,
                "allocation",
                &detail,
                None,
            );
            let _ = writeln!(
                out,
                "  call void @llvm.memset.p0.i64(ptr nonnull align 16 {data_ptr}, i8 0, i64 {bytes}, i1 false)"
            );
            return;
        }

        let sc_ir = ir_type(elem_ty);
        let pos = self.next_tmp();
        let _ = writeln!(out, "  {pos} = icmp sgt i64 {count_val}, 0");
        let pre_lbl = self.fresh_label("fill.pre");
        let body_lbl = self.fresh_label("fill.body");
        let end_lbl = self.fresh_label("fill.end");
        self.emit_cond_br(&pos, &pre_lbl, &end_lbl, out);

        self.start_block(&pre_lbl, out);
        self.emit_br(&body_lbl, out);

        self.start_block(&body_lbl, out);
        let fi = self.next_tmp();
        let fnext = self.next_tmp();
        let _ = writeln!(
            out,
            "  {fi} = phi i64 [ 0, %{pre_lbl} ], [ {fnext}, %{body_lbl} ]"
        );
        let ep = self.next_tmp();
        let _ = writeln!(
            out,
            "  {ep} = getelementptr inbounds {sc_ir}, ptr {data_ptr}, i64 {fi}"
        );
        let _ = writeln!(out, "  store {sc_ir} {init_val}, ptr {ep}, align 8");
        let detail = format!(
            "fill loop index fi is in [0, {count_val}) and count <= MAX_ARRAY_LEN (2^47); fi + 1 fits i64"
        );
        self.emit_proven_binop(
            out,
            &fnext,
            "add",
            "nuw nsw",
            &fi,
            "1",
            Proof::loop_bound("fi", format!("{count_val} <= MAX_ARRAY_LEN")),
            "loop-step",
            &detail,
            None,
        );
        let more = self.next_tmp();
        let _ = writeln!(out, "  {more} = icmp slt i64 {fnext}, {count_val}");
        self.emit_cond_br(&more, &body_lbl, &end_lbl, out);

        self.start_block(&end_lbl, out);
    }

    pub(super) fn emit_general_fill_loop(
        &mut self,
        elem_ty: &Type,
        raw_init: &str,
        data_ptr: &str,
        count_val: &str,
        out: &mut String,
    ) {
        if matches!(elem_ty, Type::Int | Type::Float | Type::Bool) {
            self.emit_scalar_fill_loop(elem_ty, raw_init, data_ptr, count_val, out);
            return;
        }

        let needs_drop = self.type_needs_drop(elem_ty);
        let owned_proto = needs_drop && self.claim_stmt_temp(raw_init);

        let pos = self.next_tmp();
        let _ = writeln!(out, "  {pos} = icmp sgt i64 {count_val}, 0");
        let pre_lbl = self.fresh_label("gfill.pre");
        let body_lbl = self.fresh_label("gfill.body");
        let latch_lbl = self.fresh_label("gfill.latch");
        let end_lbl = self.fresh_label("gfill.end");
        self.emit_cond_br(&pos, &pre_lbl, &end_lbl, out);

        self.start_block(&pre_lbl, out);
        self.emit_br(&body_lbl, out);

        self.start_block(&body_lbl, out);
        let fi = self.next_tmp();
        let fnext = self.next_tmp();
        let _ = writeln!(
            out,
            "  {fi} = phi i64 [ 0, %{pre_lbl} ], [ {fnext}, %{latch_lbl} ]"
        );
        let mem_ty = elem_mem_ir_type(elem_ty);
        let ep = self.next_tmp();
        let _ = writeln!(
            out,
            "  {ep} = getelementptr inbounds {mem_ty}, ptr {data_ptr}, i64 {fi}"
        );
        let elem_copy = if needs_drop {
            self.emit_clone_value(elem_ty, raw_init, out)
        } else {
            raw_init.to_string()
        };
        self.emit_elem_store(elem_ty, &elem_copy, &ep, out);
        self.emit_br(&latch_lbl, out);

        self.start_block(&latch_lbl, out);
        let detail = format!(
            "general fill loop index fi is in [0, {count_val}) and count <= MAX_ARRAY_LEN (2^47); fi + 1 fits i64"
        );
        self.emit_proven_binop(
            out,
            &fnext,
            "add",
            "nuw nsw",
            &fi,
            "1",
            Proof::loop_bound("fi", format!("{count_val} <= MAX_ARRAY_LEN")),
            "loop-step",
            &detail,
            None,
        );
        let more = self.next_tmp();
        let _ = writeln!(out, "  {more} = icmp slt i64 {fnext}, {count_val}");
        self.emit_cond_br(&more, &body_lbl, &end_lbl, out);

        self.start_block(&end_lbl, out);
        if owned_proto {
            self.emit_drop_value(elem_ty, raw_init, out);
        }
    }

    pub(super) fn emit_elem_store(&mut self, elem_ty: &Type, val: &str, ptr: &str, out: &mut String) {
        if *elem_ty == Type::Bool {
            let b = self.next_tmp();
            let _ = writeln!(out, "  {b} = zext i1 {val} to i8");
            let _ = writeln!(out, "  store i8 {b}, ptr {ptr}, align 1");
        } else {
            let _ = writeln!(
                out,
                "  store {} {val}, ptr {ptr}, align {}",
                ir_type(elem_ty),
                ir_align(elem_ty)
            );
        }
    }

    pub(super) fn emit_elem_load(&mut self, elem_ty: &Type, ptr: &str, out: &mut String) -> String {
        if *elem_ty == Type::Bool {
            let b = self.next_tmp();
            let _ = writeln!(out, "  {b} = load i8, ptr {ptr}, align 1");
            let r = self.next_tmp();
            let _ = writeln!(out, "  {r} = trunc i8 {b} to i1");
            r
        } else {
            let r = self.next_tmp();
            let _ = writeln!(
                out,
                "  {r} = load {}, ptr {ptr}, align {}",
                ir_type(elem_ty),
                ir_align(elem_ty)
            );
            r
        }
    }

    pub(super) fn emit_repeat_count_check(
        &mut self,
        count_expr: &Expr,
        count_val: &str,
        out: &mut String,
        python_repetition: bool,
    ) -> Result<String> {
        if let Some(c) = eval_const_int(count_expr) {
            if c < 0 {
                if python_repetition {
                    self.emit_proof_comment(
                        out,
                        "repeat_count:python-negative",
                        Proof::range(0, 0),
                        "repeat-check-elided",
                        "Python list repetition clamps a negative count to zero",
                        Some(count_expr.span),
                    );
                    return Ok("0".to_string());
                }
                return Err(Diagnostic::new(
                    format!("array repeat count cannot be negative (`{c}`)"),
                    count_expr.span,
                ));
            }
            if c > MAX_ARRAY_LEN {
                return Err(Diagnostic::new(
                    format!("array repeat count `{c}` exceeds maximum supported size"),
                    count_expr.span,
                ));
            }
            self.emit_proof_comment(
                out,
                &format!("repeat_count:{c}"),
                Proof::range(c, c),
                "repeat-check-elided",
                &format!("constant repeat count {c} lies in [0, MAX_ARRAY_LEN]"),
                Some(count_expr.span),
            );
            return Ok(count_val.to_string());
        }

        if let ExprKind::Call { name, args } = &count_expr.kind {
            if name == "len" && args.len() == 1 {
                self.emit_proof_comment(
                    out,
                    "repeat_count:len",
                    Proof::range(0, MAX_ARRAY_LEN),
                    "repeat-check-elided",
                    "len(...) is a live container size; allocation bounds hold it in [0, MAX_ARRAY_LEN]",
                    Some(count_expr.span),
                );
                return Ok(count_val.to_string());
            }
        }

        // Python's list repetition defines every count <= 0 as an empty list. Keep the
        // explicit [value; n] constructor's checked-negative behavior unchanged.
        let effective_count = if python_repetition {
            let positive = self.next_tmp();
            let _ = writeln!(out, "  {positive} = icmp sgt i64 {count_val}, 0");
            let effective = self.next_tmp();
            let _ = writeln!(
                out,
                "  {effective} = select i1 {positive}, i64 {count_val}, i64 0"
            );
            effective
        } else {
            count_val.to_string()
        };

        self.used_neg_len_fail = true;
        let out_of_range = self.next_tmp();
        let _ = writeln!(
            out,
            "  {out_of_range} = icmp ugt i64 {effective_count}, {MAX_ARRAY_LEN}"
        );
        let ok_lbl = self.fresh_label("repeat.ok");
        let bad_lbl = self.fresh_label("repeat.bad");
        self.emit_cond_br(&out_of_range, &bad_lbl, &ok_lbl, out);

        self.start_block(&bad_lbl, out);
        let _ = writeln!(out, "  call void @archx_neg_len_fail(i64 {effective_count})");
        let _ = writeln!(out, "  unreachable");
        self.terminated = true;

        self.start_block(&ok_lbl, out);
        if let ExprKind::Var(v) = &count_expr.kind {
            if !self.mutated_vars.contains(v) {
                self.scopes.last_mut().unwrap().bounded_vars.insert(v.clone());
            }
        }
        Ok(effective_count)
    }

    pub(super) fn is_bounded_var(&self, name: &str) -> bool {
        self.scopes.iter().rev().any(|s| s.bounded_vars.contains(name))
    }

    pub(super) fn emit_bounds_check_if_needed(
        &mut self,
        arr_expr: &Expr,
        idx_expr: &Expr,
        vec_val: &str,
        idx_val: &str,
        out: &mut String,
    ) -> Result<()> {
        if let Some(c) = eval_const_int(idx_expr) {
            if c < 0 {
                return Err(Diagnostic::new(
                    format!("array index cannot be negative (`{c}`)"),
                    idx_expr.span,
                ));
            }
            if let ExprKind::Var(name) = &arr_expr.kind {
                if let Some(&KnownLen::Const(len_c)) = self.lookup_known_len(name) {
                    if c >= len_c {
                        return Err(Diagnostic::new(
                            format!("array index `{c}` is out of bounds for length `{len_c}`"),
                            idx_expr.span,
                        ));
                    }
                    let detail = format!(
                        "constant index {c} lies in [0, {len_c}) of known-length array `{name}`"
                    );
                    self.emit_proof_comment(
                        out,
                        &format!("bounds:{name}[{c}]"),
                        Proof::range(c, c),
                        "bounds-elided",
                        &detail,
                        Some(idx_expr.span),
                    );
                    return Ok(());
                }
            }
        }

        if let Some((proof, detail)) = self.bounds_elision_proof(arr_expr, idx_expr) {
            if let (ExprKind::Var(a), ExprKind::Var(i)) = (&arr_expr.kind, &idx_expr.kind) {
                self.emit_proof_comment(
                    out,
                    &format!("bounds:{a}[{i}]"),
                    proof,
                    "bounds-elided",
                    &detail,
                    Some(idx_expr.span),
                );
            }
            return Ok(());
        }

        // AX-022: `@archx.boundscheck(False)` removes the runtime compare+branch. The GEP stays
        // non-inbounds on purpose: a violated assumption must not become LLVM poison the
        // optimizer could exploit, it is a plain out-of-allocation access. (Compile-time
        // constant OOB above is a proof, not a check, and still errors.)
        if self.cur_safety.boundscheck_off.is_some() {
            self.emit_safety_opt_out_comment(out, "boundscheck", "emit_bounds_check_if_needed");
            return Ok(());
        }

        self.used_bounds_fail = true;
        let len_val = self.next_tmp();
        let _ = writeln!(out, "  {len_val} = extractvalue %ArchxVec {vec_val}, 0");
        let oob = self.next_tmp();
        let _ = writeln!(out, "  {oob} = icmp uge i64 {idx_val}, {len_val}");
        let ok_lbl = self.fresh_label("idx.ok");
        let fail_lbl = self.fresh_label("idx.oob");
        self.emit_cond_br(&oob, &fail_lbl, &ok_lbl, out);

        self.start_block(&fail_lbl, out);
        if self.is_compat() {
            self.emit_raise_builtin(crate::exceptions::INDEX_ERROR, "list index out of range", out);
        } else {
            let _ = writeln!(
                out,
                "  call void @archx_bounds_fail(i64 {idx_val}, i64 {len_val})"
            );
            let _ = writeln!(out, "  unreachable");
            self.terminated = true;
        }

        self.start_block(&ok_lbl, out);
        Ok(())
    }

    pub(super) fn emit_raw_len_bounds_check(
        &mut self,
        arr_expr: &Expr,
        idx_expr: &Expr,
        len_val: &str,
        idx_val: &str,
        out: &mut String,
    ) -> Result<()> {
        if let Some(c) = eval_const_int(idx_expr) {
            if c < 0 {
                return Err(Diagnostic::new(
                    format!("array index cannot be negative (`{c}`)"),
                    idx_expr.span,
                ));
            }
            if let ExprKind::Var(name) = &arr_expr.kind {
                if let Some(&KnownLen::Const(len_c)) = self.lookup_known_len(name) {
                    if c >= len_c {
                        return Err(Diagnostic::new(
                            format!("array index `{c}` is out of bounds for length `{len_c}`"),
                            idx_expr.span,
                        ));
                    }
                    let detail = format!(
                        "constant index {c} lies in [0, {len_c}) of known-length array `{name}`"
                    );
                    self.emit_proof_comment(
                        out,
                        &format!("bounds:{name}[{c}]"),
                        Proof::range(c, c),
                        "bounds-elided",
                        &detail,
                        Some(idx_expr.span),
                    );
                    return Ok(());
                }
            }
        }
        if let Some((proof, detail)) = self.bounds_elision_proof(arr_expr, idx_expr) {
            if let (ExprKind::Var(a), ExprKind::Var(i)) = (&arr_expr.kind, &idx_expr.kind) {
                self.emit_proof_comment(
                    out,
                    &format!("bounds:{a}[{i}]"),
                    proof,
                    "bounds-elided",
                    &detail,
                    Some(idx_expr.span),
                );
            }
            return Ok(());
        }
        // AX-022: `@archx.boundscheck(False)` — see the note in `emit_bounds_check_if_needed`.
        if self.cur_safety.boundscheck_off.is_some() {
            self.emit_safety_opt_out_comment(out, "boundscheck", "emit_raw_len_bounds_check");
            return Ok(());
        }
        self.used_bounds_fail = true;
        let oob = self.next_tmp();
        let _ = writeln!(out, "  {oob} = icmp uge i64 {idx_val}, {len_val}");
        let ok_lbl = self.fresh_label("idx.ok");
        let fail_lbl = self.fresh_label("idx.oob");
        self.emit_cond_br(&oob, &fail_lbl, &ok_lbl, out);
        self.start_block(&fail_lbl, out);
        if self.is_compat() {
            self.emit_raise_builtin(crate::exceptions::INDEX_ERROR, "list index out of range", out);
        } else {
            let _ = writeln!(
                out,
                "  call void @archx_bounds_fail(i64 {idx_val}, i64 {len_val})"
            );
            let _ = writeln!(out, "  unreachable");
            self.terminated = true;
        }
        self.start_block(&ok_lbl, out);
        Ok(())
    }

    /// Returns the proof that makes `arr_expr[idx_expr]` in bounds, or `None` if no
    /// compile-time proof exists (the caller must keep the runtime check). Every true result
    /// is immediately recorded by the caller as an `archx.proof ... site=bounds-elided`
    /// entry for that array access; `can_elide_bounds_check` is only the read-only predicate
    /// used by loop planning scans.
    pub(super) fn bounds_elision_proof(
        &self,
        arr_expr: &Expr,
        idx_expr: &Expr,
    ) -> Option<(Proof, String)> {
        let ExprKind::Var(arr_name) = &arr_expr.kind else {
            return None;
        };
        let ExprKind::Var(idx_name) = &idx_expr.kind else {
            return None;
        };

        let known_len = self.lookup_known_len(arr_name);

        for bound in self.loop_bounds.iter().rev() {
            if bound.var != *idx_name {
                continue;
            }
            match (&bound.upper, known_len) {
                (UpperBound::LenOf(a), _) if a == arr_name => {
                    let detail = format!(
                        "for-loop induction variable `{idx_name}` is bounded by `len({arr_name})`; the array length does not change in the loop body"
                    );
                    return Some((
                        Proof::loop_bound(idx_name.clone(), format!("len({arr_name})")),
                        detail,
                    ));
                }
                (UpperBound::Const(n), Some(KnownLen::Const(m))) if *n <= *m => {
                    let detail = format!(
                        "for-loop induction variable `{idx_name}` lies in [0, {n}) and the known array length {m} satisfies {n} <= {m}"
                    );
                    return Some((
                        Proof::loop_bound(idx_name.clone(), format!("{n}")),
                        detail,
                    ));
                }
                (UpperBound::Var(v), Some(KnownLen::SameAsVar(w))) if v == w => {
                    let detail = format!(
                        "for-loop induction variable `{idx_name}` lies in [0, {v}) and array `{arr_name}` has length `{v}`"
                    );
                    return Some((
                        Proof::loop_bound(idx_name.clone(), v.to_string()),
                        detail,
                    ));
                }
                (UpperBound::LenOf(a), Some(KnownLen::SameAsArray(b))) if a == b => {
                    let detail = format!(
                        "for-loop induction variable `{idx_name}` is bounded by `len({a})` and array `{arr_name}` has the same length as `{b}`"
                    );
                    return Some((
                        Proof::loop_bound(idx_name.clone(), format!("len({a})")),
                        detail,
                    ));
                }
                _ => {}
            }
        }
        None
    }

    pub(super) fn can_elide_bounds_check(&self, arr_expr: &Expr, idx_expr: &Expr) -> bool {
        self.bounds_elision_proof(arr_expr, idx_expr).is_some()
    }

    /// A *conservative* compile-time range `[lo, hi]` for an integer expression, used only to
    /// prove a `+` / `-` / `*` cannot overflow so the trapping check can be dropped in favour of a
    /// plain `nsw` op. Returns `None` unless the range is provably tight — the safe default is
    /// always to keep the trap.
    ///
    /// Two sources are trusted:
    ///   * a literal/constant-foldable expression, via `eval_const_int` (exact);
    ///   * a `for` induction variable whose upper bound `derive_for_bound` already proved. Such a
    ///     variable ranges over `[start, end)` with `start >= 0` and step 1, so `0 <= i < end`.
    ///     Only a *constant* end yields a usable numeric range here.
    ///
    /// Anything else — a mutated variable, a `Var`/`LenOf` bound whose value is not a compile-time
    /// constant, a call result — returns `None`, and the caller emits the normal checked intrinsic.
    /// This never widens a range; an unknown is `None`, never a guess.
    pub(super) fn proven_int_range(&self, expr: &Expr) -> Option<(i64, i64)> {
        // Exact constant: the range is the point `[v, v]`.
        if let Some(v) = eval_const_int(expr) {
            return Some((v, v));
        }
        // An induction variable with a proven constant upper bound is in `[0, end)`.
        if let ExprKind::Var(name) = &expr.kind {
            for bound in self.loop_bounds.iter().rev() {
                if bound.var != *name {
                    continue;
                }
                if let UpperBound::Const(end) = bound.upper {
                    // `derive_for_bound` guarantees a non-negative start and step 1, so the
                    // variable never reaches `end` and never dips below 0. An empty range
                    // (`end <= 0`) still satisfies `0 <= i < end` vacuously per iteration, but
                    // the loop body only runs when `end > start >= 0`, so clamp to a sane window.
                    if end > 0 {
                        return Some((0, end - 1));
                    }
                    return Some((0, 0));
                }
                // A `Var`/`LenOf` bound is not a compile-time constant — stop at the innermost
                // (most recent) binding for this variable rather than scanning past it.
                return None;
            }
        }
        None
    }

    /// True when `lhs (op) rhs` is *provably* free of signed-`i64` overflow, computed from the
    /// conservative ranges of both operands. Returns the operand and result ranges so the
    /// caller can attach a `no-overflow` proof carrying the exact interval witness to the
    /// emitted `nsw` instruction. Anything without a proven range on both sides is `None`.
    pub(super) fn prove_int_arith_no_overflow(
        &self,
        op: BinOp,
        lhs: &Expr,
        rhs: &Expr,
    ) -> Option<NoOverflowProof> {
        let (llo, lhi) = self.proven_int_range(lhs)?;
        let (rlo, rhi) = self.proven_int_range(rhs)?;
        // Compute the four extreme corner results with checked arithmetic. If any corner itself
        // overflows i64, the range is too wide to prove safety — conservatively keep the trap by
        // returning None. If every corner fits, the true result (which lies between the min and
        // max corner) also fits, so the op cannot overflow.
        let corners: [Option<i64>; 4] = match op {
            BinOp::Add => [
                llo.checked_add(rlo),
                llo.checked_add(rhi),
                lhi.checked_add(rlo),
                lhi.checked_add(rhi),
            ],
            BinOp::Sub => [
                llo.checked_sub(rlo),
                llo.checked_sub(rhi),
                lhi.checked_sub(rlo),
                lhi.checked_sub(rhi),
            ],
            BinOp::Mul => [
                llo.checked_mul(rlo),
                llo.checked_mul(rhi),
                lhi.checked_mul(rlo),
                lhi.checked_mul(rhi),
            ],
            _ => return None,
        };
        let mut min = i64::MAX;
        let mut max = i64::MIN;
        for corner in corners {
            let value = corner?;
            min = min.min(value);
            max = max.max(value);
        }
        Some(NoOverflowProof {
            lhs: (llo, lhi),
            rhs: (rlo, rhi),
            result: (min, max),
        })
    }

    pub(super) fn infer_known_array_len(&self, expr: &Expr) -> Option<KnownLen> {
        match &expr.kind {
            ExprKind::ArrayLit(elems) => Some(KnownLen::Const(elems.len() as i64)),
            ExprKind::ArrayRepeat { count, .. } => {
                if let Some(c) = eval_const_int(count) {
                    if c >= 0 {
                        return Some(KnownLen::Const(c));
                    }
                }
                match &count.kind {
                    ExprKind::Var(v) if !self.mutated_vars.contains(v) => {
                        Some(KnownLen::SameAsVar(v.clone()))
                    }
                    ExprKind::Call { name, args } if name == "len" && args.len() == 1 => {
                        if let ExprKind::Var(arr) = &args[0].kind {
                            if !self.mutated_vars.contains(arr) {
                                return Some(KnownLen::SameAsArray(arr.clone()));
                            }
                        }
                        None
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }

    pub(super) fn derive_for_bound(
        &self,
        iv: &str,
        start: &Expr,
        end: &Expr,
        body: &[Stmt],
    ) -> Option<InductionBound> {
        let start_const = eval_const_int(start)?;
        if start_const < 0 {
            return None;
        }
        if stmts_assign_var(body, iv) {
            return None;
        }

        if let Some(end_const) = eval_const_int(end) {
            return Some(InductionBound {
                var: iv.to_string(),
                upper: UpperBound::Const(end_const),
            });
        }

        match &end.kind {
            ExprKind::Var(v) if !stmts_assign_var(body, v) => Some(InductionBound {
                var: iv.to_string(),
                upper: UpperBound::Var(v.clone()),
            }),
            ExprKind::Call { name, args } if name == "len" && args.len() == 1 => {
                if let ExprKind::Var(arr_name) = &args[0].kind {
                    if !stmts_mutate_array_len(body, arr_name, &self.mutating_method_names) {
                        return Some(InductionBound {
                            var: iv.to_string(),
                            upper: UpperBound::LenOf(arr_name.clone()),
                        });
                    }
                }
                None
            }
            _ => None,
        }
    }

    pub(super) fn collect_unchecked_for_arrays(&self, iv: &str, stmts: &[Stmt]) -> Vec<String> {
        let mut out = Vec::new();
        for s in stmts {
            self.scan_stmt_for_iv_arrays(iv, stmts, s, &mut out);
        }
        out
    }

    pub(super) fn scan_stmt_for_iv_arrays(
        &self,
        iv: &str,
        loop_body: &[Stmt],
        stmt: &Stmt,
        out: &mut Vec<String>,
    ) {
        match &stmt.kind {
            StmtKind::Let { value, .. } => self.scan_expr_for_iv_arrays(iv, loop_body, value, out),
            StmtKind::Assign { target, value, .. } => {
                match target {
                    AssignTarget::Index {
                        target: arr,
                        index: idx,
                    } => {
                        self.consider_iv_array(iv, loop_body, arr, idx, out);
                        self.scan_expr_for_iv_arrays(iv, loop_body, arr, out);
                        self.scan_expr_for_iv_arrays(iv, loop_body, idx, out);
                    }
                    AssignTarget::Field { target: base, .. } => {
                        if let ExprKind::Index {
                            target: arr,
                            index: idx,
                        } = &base.kind
                        {
                            self.consider_iv_array(iv, loop_body, arr, idx, out);
                        }
                        self.scan_expr_for_iv_arrays(iv, loop_body, base, out);
                    }
                    AssignTarget::Slice {
                        target: arr,
                        start,
                        stop,
                        step,
                    } => {
                        self.scan_expr_for_iv_arrays(iv, loop_body, arr, out);
                        for b in [start, stop, step].into_iter().flatten() {
                            self.scan_expr_for_iv_arrays(iv, loop_body, b, out);
                        }
                    }
                    AssignTarget::Var(_) => {}
                }
                self.scan_expr_for_iv_arrays(iv, loop_body, value, out);
            }
            StmtKind::Expr(e) => self.scan_expr_for_iv_arrays(iv, loop_body, e, out),
            StmtKind::Return(Some(e)) => self.scan_expr_for_iv_arrays(iv, loop_body, e, out),
            StmtKind::If {
                cond,
                then_body,
                else_body,
            } => {
                self.scan_expr_for_iv_arrays(iv, loop_body, cond, out);
                for inner in then_body {
                    self.scan_stmt_for_iv_arrays(iv, loop_body, inner, out);
                }
                if let Some(eb) = else_body {
                    for inner in eb {
                        self.scan_stmt_for_iv_arrays(iv, loop_body, inner, out);
                    }
                }
            }
            StmtKind::Region { body } => {
                for inner in body {
                    self.scan_stmt_for_iv_arrays(iv, loop_body, inner, out);
                }
            }
            StmtKind::TupleAssign { value, .. } => {
                self.scan_expr_for_iv_arrays(iv, loop_body, value, out);
            }
            StmtKind::Match { subject, cases } => {
                self.scan_expr_for_iv_arrays(iv, loop_body, subject, out);
                for c in cases {
                    if let Some(g) = &c.guard {
                        self.scan_expr_for_iv_arrays(iv, loop_body, g, out);
                    }
                    for inner in &c.body {
                        self.scan_stmt_for_iv_arrays(iv, loop_body, inner, out);
                    }
                }
            }
            _ => {}
        }
    }

    pub(super) fn scan_expr_for_iv_arrays(
        &self,
        iv: &str,
        loop_body: &[Stmt],
        expr: &Expr,
        out: &mut Vec<String>,
    ) {
        match &expr.kind {
            ExprKind::Index { target, index } => {
                self.consider_iv_array(iv, loop_body, target, index, out);
                self.scan_expr_for_iv_arrays(iv, loop_body, target, out);
                self.scan_expr_for_iv_arrays(iv, loop_body, index, out);
            }
            ExprKind::Try { expr } => {
                self.scan_expr_for_iv_arrays(iv, loop_body, expr, out);
            }
            ExprKind::Starred(inner) => {
                self.scan_expr_for_iv_arrays(iv, loop_body, inner, out);
            }
            ExprKind::Field { target, .. } => {
                self.scan_expr_for_iv_arrays(iv, loop_body, target, out);
            }
            ExprKind::Unary { expr: inner, .. } => {
                self.scan_expr_for_iv_arrays(iv, loop_body, inner, out);
            }
            ExprKind::Binary { lhs, rhs, .. } => {
                self.scan_expr_for_iv_arrays(iv, loop_body, lhs, out);
                self.scan_expr_for_iv_arrays(iv, loop_body, rhs, out);
            }
            ExprKind::CompareChain(operands) => {
                for (e, _) in operands {
                    self.scan_expr_for_iv_arrays(iv, loop_body, e, out);
                }
            }
            ExprKind::PercentFormat { args, .. } => {
                self.scan_expr_for_iv_arrays(iv, loop_body, args, out);
            }
            ExprKind::Call { args, .. }
            | ExprKind::ArrayLit(args)
            | ExprKind::SetLit(args)
            | ExprKind::TupleLit(args) => {
                for a in args {
                    self.scan_expr_for_iv_arrays(iv, loop_body, a, out);
                }
            }
            ExprKind::Closure { captures, .. } => {
                for a in captures {
                    self.scan_expr_for_iv_arrays(iv, loop_body, a, out);
                }
            }
            ExprKind::DictLit(entries) => {
                for (k, v) in entries {
                    self.scan_expr_for_iv_arrays(iv, loop_body, k, out);
                    self.scan_expr_for_iv_arrays(iv, loop_body, v, out);
                }
            }
            ExprKind::Slice {
                target,
                start,
                stop,
                step,
            } => {
                self.scan_expr_for_iv_arrays(iv, loop_body, target, out);
                if let Some(s) = start {
                    self.scan_expr_for_iv_arrays(iv, loop_body, s, out);
                }
                if let Some(e) = stop {
                    self.scan_expr_for_iv_arrays(iv, loop_body, e, out);
                }
                if let Some(st) = step {
                    self.scan_expr_for_iv_arrays(iv, loop_body, st, out);
                }
            }
            ExprKind::CallKw {
                pos_args, kw_args, ..
            } => {
                for a in pos_args {
                    self.scan_expr_for_iv_arrays(iv, loop_body, a, out);
                }
                for (_, v, _) in kw_args {
                    self.scan_expr_for_iv_arrays(iv, loop_body, v, out);
                }
            }
            ExprKind::MethodCall { target, args, .. } => {
                self.scan_expr_for_iv_arrays(iv, loop_body, target, out);
                for a in args {
                    self.scan_expr_for_iv_arrays(iv, loop_body, a, out);
                }
            }
            ExprKind::FString(parts) => {
                for p in parts {
                    if let FStrPart::Expr(e) | FStrPart::Formatted { expr: e, .. } = p {
                        self.scan_expr_for_iv_arrays(iv, loop_body, e, out);
                        if let FStrPart::Formatted { spec: Some(parts), .. } = p {
                            for sp in parts {
                                if let FStrSpecPart::Expr(e) = sp {
                                    self.scan_expr_for_iv_arrays(iv, loop_body, e, out);
                                }
                            }
                        }
                    }
                }
            }
            ExprKind::IfExpr {
                then_expr,
                cond,
                else_expr,
            } => {
                self.scan_expr_for_iv_arrays(iv, loop_body, then_expr, out);
                self.scan_expr_for_iv_arrays(iv, loop_body, cond, out);
                self.scan_expr_for_iv_arrays(iv, loop_body, else_expr, out);
            }
            ExprKind::ArrayRepeat { value, count, .. } => {
                self.scan_expr_for_iv_arrays(iv, loop_body, value, out);
                self.scan_expr_for_iv_arrays(iv, loop_body, count, out);
            }
            ExprKind::MethodCallKw {
                target,
                pos_args,
                kw_args,
                ..
            } => {
                self.scan_expr_for_iv_arrays(iv, loop_body, target, out);
                for a in pos_args {
                    self.scan_expr_for_iv_arrays(iv, loop_body, a, out);
                }
                for (_, v, _) in kw_args {
                    self.scan_expr_for_iv_arrays(iv, loop_body, v, out);
                }
            }
            ExprKind::CallGeneric {
                pos_args, kw_args, ..
            } => {
                for a in pos_args {
                    self.scan_expr_for_iv_arrays(iv, loop_body, a, out);
                }
                for (_, v, _) in kw_args {
                    self.scan_expr_for_iv_arrays(iv, loop_body, v, out);
                }
            }
            ExprKind::CallExpr { callee, args } => {
                self.scan_expr_for_iv_arrays(iv, loop_body, callee, out);
                for a in args {
                    self.scan_expr_for_iv_arrays(iv, loop_body, a, out);
                }
            }
            ExprKind::ListComp { elt, clauses }
            | ExprKind::SetComp { elt, clauses }
            | ExprKind::GenExpr { elt, clauses } => {
                self.scan_expr_for_iv_arrays(iv, loop_body, elt, out);
                for c in clauses {
                    self.scan_expr_for_iv_arrays(iv, loop_body, &c.iter, out);
                    for cond in &c.conds {
                        self.scan_expr_for_iv_arrays(iv, loop_body, cond, out);
                    }
                }
            }
            ExprKind::DictComp { key, val, clauses } => {
                self.scan_expr_for_iv_arrays(iv, loop_body, key, out);
                self.scan_expr_for_iv_arrays(iv, loop_body, val, out);
                for c in clauses {
                    self.scan_expr_for_iv_arrays(iv, loop_body, &c.iter, out);
                    for cond in &c.conds {
                        self.scan_expr_for_iv_arrays(iv, loop_body, cond, out);
                    }
                }
            }
            ExprKind::Lambda { body, .. } => {
                self.scan_expr_for_iv_arrays(iv, loop_body, body, out);
            }
            ExprKind::Int(_)
            | ExprKind::BigInt(_)
            | ExprKind::Float(_)
            | ExprKind::Bool(_)
            | ExprKind::NoneLit
            | ExprKind::Str(_)
            | ExprKind::Var(_) => {}
        }
    }

    pub(super) fn consider_iv_array(
        &self,
        iv: &str,
        loop_body: &[Stmt],
        arr_expr: &Expr,
        idx_expr: &Expr,
        out: &mut Vec<String>,
    ) {
        let ExprKind::Var(idx_name) = &idx_expr.kind else {
            return;
        };
        if idx_name != iv {
            return;
        }
        let ExprKind::Var(arr_name) = &arr_expr.kind else {
            return;
        };
        if self.can_elide_bounds_check(arr_expr, idx_expr) {
            return;
        }
        let Some(entry) = self.lookup_var(arr_name) else {
            return;
        };
        if !entry.ty.is_array()
            || stmts_mutate_array_len(loop_body, arr_name, &self.mutating_method_names)
        {
            return;
        }
        if !out.contains(arr_name) {
            out.push(arr_name.clone());
        }
    }

    pub(super) fn analyze_strided_while(&self, cond: &Expr, body: &[Stmt]) -> Option<StridedWhilePlan> {
        let ExprKind::Binary {
            op: BinOp::Lt,
            lhs,
            rhs,
        } = &cond.kind
        else {
            return None;
        };
        let ExprKind::Var(idx_name) = &lhs.kind else {
            return None;
        };
        if stmts_contain_loop(body) {
            return None;
        }
        let idx_entry = self.lookup_var(idx_name)?;
        if idx_entry.ty != Type::Int {
            return None;
        }
        let VarStorage::Slot(idx_slot) = &idx_entry.storage else {
            return None;
        };

        let (bound_kind, proven_upper) = match &rhs.kind {
            ExprKind::Var(bname) => {
                let b_entry = self.lookup_var(bname)?;
                if b_entry.ty != Type::Int || stmts_assign_var(body, bname) {
                    return None;
                }
                (WhileBoundKind::Var(bname.clone()), UpperBound::Var(bname.clone()))
            }
            ExprKind::Call { name, args } if name == "len" && args.len() == 1 => {
                let ExprKind::Var(aname) = &args[0].kind else {
                    return None;
                };
                let a_entry = self.lookup_var(aname)?;
                if !a_entry.ty.is_array()
                    || stmts_mutate_array_len(body, aname, &self.mutating_method_names)
                {
                    return None;
                }
                (
                    WhileBoundKind::LenOf(aname.clone()),
                    UpperBound::LenOf(aname.clone()),
                )
            }
            _ => return None,
        };

        let mut stride: Option<StrideVal> = None;
        if !check_only_monotone_step(body, idx_name, body, &mut stride, self) {
            return None;
        }
        let stride = stride?;

        Some(StridedWhilePlan {
            idx_slot: idx_slot.clone(),
            bound: bound_kind,
            stride,
            proven_bound: InductionBound {
                var: idx_name.clone(),
                upper: proven_upper,
            },
        })
    }

}
