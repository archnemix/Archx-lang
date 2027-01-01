//! Python list-method emitters: `.clear()`, `.reverse()`, `.extend()`, `.insert()`,
//! `.remove()`, and the index-scan shared by `.index()`/`.count()`. Method dispatch
//! stays in `methods.rs`.
use std::fmt::Write as _;

use crate::ast::*;
use crate::diag::{Diagnostic, Result, Span};

use super::*;

impl Codegen {
    pub(super) fn emit_list_clear_var(
        &mut self,
        arr_name: &str,
        entry: &VarEntry,
        elem_ty: &Type,
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if entry.is_param {
            return Err(Diagnostic::new(
                format!("cannot `clear` borrowed parameter `{arr_name}`"),
                span,
            ));
        }
        let VarStorage::Slot(slot_ptr) = &entry.storage else {
            return Err(Diagnostic::new(
                format!("internal error: cleared list `{arr_name}` lacked a slot"),
                span,
            ));
        };
        let vec = self.next_tmp();
        let _ = writeln!(out, "  {vec} = load %ArchxVec, ptr {slot_ptr}, align 8");
        if self.type_needs_drop(elem_ty) {
            let len_v = self.next_tmp();
            let _ = writeln!(out, "  {len_v} = extractvalue %ArchxVec {vec}, 0");
            let data_p = self.next_tmp();
            let _ = writeln!(out, "  {data_p} = extractvalue %ArchxVec {vec}, 2");
            let islot = self.next_slot("clear.idx");
            let _ = writeln!(self.allocas, "  {islot} = alloca i64, align 8");
            let _ = writeln!(out, "  store i64 0, ptr {islot}, align 8");
            let cl = self.fresh_label("clear.cond");
            let bl = self.fresh_label("clear.body");
            let el = self.fresh_label("clear.end");
            self.emit_br(&cl, out);
            self.start_block(&cl, out);
            let ci = self.next_tmp();
            let _ = writeln!(out, "  {ci} = load i64, ptr {islot}, align 8");
            let mc = self.next_tmp();
            let _ = writeln!(out, "  {mc} = icmp slt i64 {ci}, {len_v}");
            self.emit_cond_br(&mc, &bl, &el, out);
            self.start_block(&bl, out);
            let mem_ty = elem_mem_ir_type(elem_ty);
            let ep = self.next_tmp();
            let _ = writeln!(
                out,
                "  {ep} = getelementptr inbounds {mem_ty}, ptr {data_p}, i64 {ci}"
            );
            let old_e = self.emit_elem_load(elem_ty, &ep, out);
            self.emit_drop_value(elem_ty, &old_e, out);
            let ni = self.next_tmp();
            self.emit_proven_arith(
                out, &ni, "add", "nuw nsw", &ci, "1",
                Proof::loop_bound("clear.index", "len <= MAX_ARRAY_LEN"),
                "list clear loop index is guarded by ci < len and live list lengths are <= MAX_ARRAY_LEN (2^47); ci + 1 fits i64",
            );
            let _ = writeln!(out, "  store i64 {ni}, ptr {islot}, align 8");
            self.emit_br(&cl, out);
            self.start_block(&el, out);
        }
        let vec0 = self.next_tmp();
        let _ = writeln!(out, "  {vec0} = insertvalue %ArchxVec {vec}, i64 0, 0");
        let _ = writeln!(out, "  store %ArchxVec {vec0}, ptr {slot_ptr}, align 8");
        Ok((Type::Void, String::new()))
    }

    /// `xs.reverse()` — in-place, element-width agnostic (records are moved, not copied).
    pub(super) fn emit_list_reverse_var(
        &mut self,
        arr_name: &str,
        entry: &VarEntry,
        elem_ty: &Type,
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if entry.is_param {
            return Err(Diagnostic::new(
                format!("cannot `reverse` borrowed parameter `{arr_name}`"),
                span,
            ));
        }
        let VarStorage::Slot(slot_ptr) = &entry.storage else {
            return Err(Diagnostic::new(
                format!("internal error: reversed list `{arr_name}` lacked a slot"),
                span,
            ));
        };
        let vec = self.next_tmp();
        let _ = writeln!(out, "  {vec} = load %ArchxVec, ptr {slot_ptr}, align 8");
        let len = self.next_tmp();
        let _ = writeln!(out, "  {len} = extractvalue %ArchxVec {vec}, 0");
        let data = self.next_tmp();
        let _ = writeln!(out, "  {data} = extractvalue %ArchxVec {vec}, 2");
        let sz = self.emit_elem_sizeof(elem_ty, out);
        let tmp = {
            let t = self.next_slot("rev.tmp");
            let _ = writeln!(self.allocas, "  {t} = alloca [16 x i8], align 8");
            t
        };
        let i_slot = self.next_slot("rev.i");
        let _ = writeln!(self.allocas, "  {i_slot} = alloca i64, align 8");
        let _ = writeln!(out, "  store i64 0, ptr {i_slot}, align 8");
        let cond = self.fresh_label("rev.cond");
        let body = self.fresh_label("rev.body");
        let done = self.fresh_label("rev.done");
        self.emit_br(&cond, out);
        self.start_block(&cond, out);
        let i = self.next_tmp();
        let _ = writeln!(out, "  {i} = load i64, ptr {i_slot}, align 8");
        let half = self.next_tmp();
        let _ = writeln!(out, "  {half} = lshr i64 {len}, 1");
        let more = self.next_tmp();
        let _ = writeln!(out, "  {more} = icmp slt i64 {i}, {half}");
        self.emit_cond_br(&more, &body, &done, out);
        self.start_block(&body, out);
        let j = self.next_tmp();
        self.emit_proven_arith(
            out, &j, "sub", "nsw", &len, "1",
            Proof::range(1, MAX_ARRAY_LEN),
            "reverse loop body runs only when i < len/2, so len >= 1; len - 1 fits i64",
        );
        let j2 = self.next_tmp();
        self.emit_proven_arith(
            out, &j2, "sub", "nsw", &j, &i,
            Proof::range(0, MAX_ARRAY_LEN),
            "reverse partner j - i with i < len/2 and j = len - 1 is in [0, len) <= MAX_ARRAY_LEN; subtraction fits i64",
        );
        let bi = self.next_tmp();
        self.emit_proven_arith(
            out, &bi, "mul", "nuw nsw", &i, &sz,
            Proof::NoOverflow,
            "reverse index i < len and the live array allocation holds len*elem_size <= i64::MAX; byte offset fits i64",
        );
        let bj = self.next_tmp();
        self.emit_proven_arith(
            out, &bj, "mul", "nuw nsw", &j2, &sz,
            Proof::NoOverflow,
            "reverse partner index j2 < len and the live array allocation holds len*elem_size <= i64::MAX; byte offset fits i64",
        );
        let pi = self.next_tmp();
        let _ = writeln!(out, "  {pi} = getelementptr inbounds i8, ptr {data}, i64 {bi}");
        let pj = self.next_tmp();
        let _ = writeln!(out, "  {pj} = getelementptr inbounds i8, ptr {data}, i64 {bj}");
        self.used_memcpy = true;
        let _ = writeln!(out, "  call void @llvm.memcpy.p0.p0.i64(ptr align 8 {tmp}, ptr align 8 {pi}, i64 {sz}, i1 false)");
        let _ = writeln!(out, "  call void @llvm.memcpy.p0.p0.i64(ptr align 8 {pi}, ptr align 8 {pj}, i64 {sz}, i1 false)");
        let _ = writeln!(out, "  call void @llvm.memcpy.p0.p0.i64(ptr align 8 {pj}, ptr align 8 {tmp}, i64 {sz}, i1 false)");
        let ni = self.next_tmp();
        self.emit_proven_arith(
            out, &ni, "add", "nuw nsw", &i, "1",
            Proof::loop_bound("list.index", "len <= MAX_ARRAY_LEN"),
            "list traversal loop index is guarded by i < len and live list lengths are <= MAX_ARRAY_LEN (2^47); i + 1 fits i64",
        );
        let _ = writeln!(out, "  store i64 {ni}, ptr {i_slot}, align 8");
        self.emit_br(&cond, out);
        self.start_block(&done, out);
        Ok((Type::Void, String::new()))
    }

    /// `xs.extend(ys)` — appends every element of another list of the same element type.
    pub(super) fn emit_list_extend_var(
        &mut self,
        arr_name: &str,
        entry: &VarEntry,
        elem_ty: &Type,
        src: &Expr,
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if entry.is_param {
            return Err(Diagnostic::new(
                format!("cannot `extend` borrowed parameter `{arr_name}`"),
                span,
            ));
        }
        let (sty, svec) = self.eval_expr(src, out)?;
        if sty != entry.ty {
            return Err(Diagnostic::new(
                format!(
                    "`extend()` expects `{}`, found `{}`",
                    entry.ty.name(),
                    sty.name()
                ),
                span,
            ));
        }
        let slen = self.next_tmp();
        let _ = writeln!(out, "  {slen} = extractvalue %ArchxVec {svec}, 0");
        let sdata = self.next_tmp();
        let _ = writeln!(out, "  {sdata} = extractvalue %ArchxVec {svec}, 2");
        let sz = self.emit_elem_sizeof(elem_ty, out);
        let i_slot = self.next_slot("ext.i");
        let _ = writeln!(self.allocas, "  {i_slot} = alloca i64, align 8");
        let _ = writeln!(out, "  store i64 0, ptr {i_slot}, align 8");
        let cond = self.fresh_label("ext.cond");
        let body = self.fresh_label("ext.body");
        let done = self.fresh_label("ext.done");
        self.emit_br(&cond, out);
        self.start_block(&cond, out);
        let i = self.next_tmp();
        let _ = writeln!(out, "  {i} = load i64, ptr {i_slot}, align 8");
        let more = self.next_tmp();
        let _ = writeln!(out, "  {more} = icmp slt i64 {i}, {slen}");
        self.emit_cond_br(&more, &body, &done, out);
        self.start_block(&body, out);
        let off = self.next_tmp();
        self.emit_proven_arith(
            out, &off, "mul", "nuw nsw", &i, &sz,
            Proof::NoOverflow,
            "loop index i < len and the live array allocation established len*elem_size <= i64::MAX; byte offset fits i64",
        );
        let ep = self.next_tmp();
        let _ = writeln!(out, "  {ep} = getelementptr inbounds i8, ptr {sdata}, i64 {off}");
        let loaded = self.emit_elem_load(elem_ty, &ep, out);
        let owned = if self.type_needs_drop(elem_ty) {
            self.emit_clone_value(elem_ty, &loaded, out)
        } else {
            loaded
        };
        let _ = entry;
        let VarStorage::Slot(slot_ptr) = entry.storage.clone() else {
            return Err(Diagnostic::new("internal error: extend slot missing", span));
        };
        self.emit_list_push_raw(&slot_ptr, elem_ty, &owned, out)?;
        let ni = self.next_tmp();
        self.emit_proven_arith(
            out, &ni, "add", "nuw nsw", &i, "1",
            Proof::loop_bound("list.index", "len <= MAX_ARRAY_LEN"),
            "list traversal loop index is guarded by i < len and live list lengths are <= MAX_ARRAY_LEN (2^47); i + 1 fits i64",
        );
        let _ = writeln!(out, "  store i64 {ni}, ptr {i_slot}, align 8");
        self.emit_br(&cond, out);
        self.start_block(&done, out);
        Ok((Type::Void, String::new()))
    }

    /// `xs.insert(i, v)` — Python clamps the index to `[0, len]` and shifts the tail right.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn emit_list_insert_var(
        &mut self,
        arr_name: &str,
        entry: &VarEntry,
        elem_ty: &Type,
        idx: &Expr,
        value: &Expr,
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if entry.is_param {
            return Err(Diagnostic::new(
                format!("cannot `insert` into borrowed parameter `{arr_name}`"),
                span,
            ));
        }
        let (ity, ival) = self.eval_expr(idx, out)?;
        if ity != Type::Int {
            return Err(Diagnostic::new(
                format!("`insert()` index must be `int`, found `{}`", ity.name()),
                span,
            ));
        }
        // Grow first, then shift: `push` is the only grower, so append a copy and move it.
        let VarStorage::Slot(slot_ptr) = entry.storage.clone() else {
            return Err(Diagnostic::new(
                format!("internal error: inserted-into list `{arr_name}` lacked a slot"),
                span,
            ));
        };
        let vec = self.next_tmp();
        let _ = writeln!(out, "  {vec} = load %ArchxVec, ptr {slot_ptr}, align 8");
        let len = self.next_tmp();
        let _ = writeln!(out, "  {len} = extractvalue %ArchxVec {vec}, 0");

        // Clamp: negative indexes count from the end, then clamp to [0, len].
        let neg = self.next_tmp();
        let _ = writeln!(out, "  {neg} = icmp slt i64 {ival}, 0");
        let shifted_i = self.next_tmp();
        // `ival` is an arbitrary runtime i64; no compile-time range proves `ival + len` cannot
        // overflow. Use a defined wrapping add (the value is only consumed when `ival < 0`,
        // where adding a non-negative length cannot underflow).
        let _ = writeln!(out, "  {shifted_i} = add i64 {ival}, {len}");
        let from_end = self.next_tmp();
        let _ = writeln!(out, "  {from_end} = select i1 {neg}, i64 {shifted_i}, i64 {ival}");
        let too_low = self.next_tmp();
        let _ = writeln!(out, "  {too_low} = icmp slt i64 {from_end}, 0");
        let lo_ok = self.next_tmp();
        let _ = writeln!(out, "  {lo_ok} = select i1 {too_low}, i64 0, i64 {from_end}");
        let too_high = self.next_tmp();
        let _ = writeln!(out, "  {too_high} = icmp sgt i64 {lo_ok}, {len}");
        let pos = self.next_tmp();
        let _ = writeln!(out, "  {pos} = select i1 {too_high}, i64 {len}, i64 {lo_ok}");

        let (vty, vval) = self.eval_expr_typed(value, Some(elem_ty), out)?;
        let owned = if vty == *elem_ty {
            if self.type_needs_drop(elem_ty) {
                if self.claim_stmt_temp(&vval) {
                    vval
                } else {
                    self.emit_clone_value(elem_ty, &vval, out)
                }
            } else {
                vval
            }
        } else {
            return Err(Diagnostic::new(
                format!(
                    "`insert()` value must be `{}`, found `{}`",
                    elem_ty.name(),
                    vty.name()
                ),
                span,
            ));
        };
        self.emit_list_push_raw(&slot_ptr, elem_ty, &owned, out)?;

        // Now shift [pos, len) one slot right and store the value at `pos`.
        let entry2 = self
            .lookup_var(arr_name)
            .cloned()
            .ok_or_else(|| Diagnostic::new(format!("undefined variable `{arr_name}`"), span))?;
        let VarStorage::Slot(slot2) = entry2.storage else {
            return Err(Diagnostic::new("internal error: insert slot vanished", span));
        };
        let vec2 = self.next_tmp();
        let _ = writeln!(out, "  {vec2} = load %ArchxVec, ptr {slot2}, align 8");
        let data = self.next_tmp();
        let _ = writeln!(out, "  {data} = extractvalue %ArchxVec {vec2}, 2");
        let sz = self.emit_elem_sizeof(elem_ty, out);
        let j_slot = self.next_slot("ins.j");
        let _ = writeln!(self.allocas, "  {j_slot} = alloca i64, align 8");
        let _ = writeln!(out, "  store i64 {len}, ptr {j_slot}, align 8");
        let cond = self.fresh_label("iins.cond");
        let body = self.fresh_label("iins.body");
        let done = self.fresh_label("iins.done");
        self.emit_br(&cond, out);
        self.start_block(&cond, out);
        let j = self.next_tmp();
        let _ = writeln!(out, "  {j} = load i64, ptr {j_slot}, align 8");
        let more = self.next_tmp();
        let _ = writeln!(out, "  {more} = icmp sgt i64 {j}, {pos}");
        self.emit_cond_br(&more, &body, &done, out);
        self.start_block(&body, out);
        let dst_off = self.next_tmp();
        self.emit_proven_arith(
            out, &dst_off, "mul", "nuw nsw", &j, &sz,
            Proof::NoOverflow,
            "insert shift index j is in [pos, len] with len <= MAX_ARRAY_LEN and live allocation len*elem_size <= i64::MAX; byte offset fits i64",
        );
        let src_i = self.next_tmp();
        self.emit_proven_arith(
            out, &src_i, "sub", "nsw", &j, "1",
            Proof::range(1, MAX_ARRAY_LEN),
            "insert shift loop body has j > pos >= 0, so j >= 1; j - 1 fits i64",
        );
        let src_off = self.next_tmp();
        self.emit_proven_arith(
            out, &src_off, "mul", "nuw nsw", &src_i, &sz,
            Proof::NoOverflow,
            "insert source index j-1 is in [0, len) with live allocation len*elem_size <= i64::MAX; byte offset fits i64",
        );
        let dp = self.next_tmp();
        let _ = writeln!(out, "  {dp} = getelementptr inbounds i8, ptr {data}, i64 {dst_off}");
        let sp = self.next_tmp();
        let _ = writeln!(out, "  {sp} = getelementptr inbounds i8, ptr {data}, i64 {src_off}");
        self.used_memcpy = true;
        let _ = writeln!(out, "  call void @llvm.memcpy.p0.p0.i64(ptr align 8 {dp}, ptr align 8 {sp}, i64 {sz}, i1 false)");
        let nj = self.next_tmp();
        self.emit_proven_arith(
            out, &nj, "sub", "nsw", &j, "1",
            Proof::range(1, MAX_ARRAY_LEN),
            "insert shift loop body has j > pos >= 0, so j >= 1; j - 1 fits i64",
        );
        let _ = writeln!(out, "  store i64 {nj}, ptr {j_slot}, align 8");
        self.emit_br(&cond, out);
        self.start_block(&done, out);
        let dst_off2 = self.next_tmp();
        self.emit_proven_arith(
            out, &dst_off2, "mul", "nuw nsw", &pos, &sz,
            Proof::NoOverflow,
            "clamped insert position pos is in [0, len] <= MAX_ARRAY_LEN and live allocation len*elem_size <= i64::MAX; byte offset fits i64",
        );
        let store_p = self.next_tmp();
        let _ = writeln!(out, "  {store_p} = getelementptr inbounds i8, ptr {data}, i64 {dst_off2}");
        self.emit_elem_store(elem_ty, &owned, &store_p, out);
        Ok((Type::Void, String::new()))
    }

    /// `xs.remove(v)` — drops the first equal element and shifts the tail left.
    pub(super) fn emit_list_remove_var(
        &mut self,
        arr_name: &str,
        entry: &VarEntry,
        elem_ty: &Type,
        value: &Expr,
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if entry.is_param {
            return Err(Diagnostic::new(
                format!("cannot `remove` from borrowed parameter `{arr_name}`"),
                span,
            ));
        }
        if !matches!(elem_ty, Type::Int | Type::Float | Type::Bool | Type::Str) {
            return Err(Diagnostic::new(
                format!("`remove()` is only supported for scalar element lists, found `{}`", elem_ty.name()),
                span,
            ));
        }
        let VarStorage::Slot(slot_ptr) = entry.storage.clone() else {
            return Err(Diagnostic::new("internal error: remove slot missing", span));
        };
        let (vty, vval) = self.eval_expr_typed(value, Some(elem_ty), out)?;
        if vty != *elem_ty {
            return Err(Diagnostic::new(
                format!("`remove()` value must be `{}`, found `{}`", elem_ty.name(), vty.name()),
                span,
            ));
        }
        let vec = self.next_tmp();
        let _ = writeln!(out, "  {vec} = load %ArchxVec, ptr {slot_ptr}, align 8");
        let len = self.next_tmp();
        let _ = writeln!(out, "  {len} = extractvalue %ArchxVec {vec}, 0");
        let data = self.next_tmp();
        let _ = writeln!(out, "  {data} = extractvalue %ArchxVec {vec}, 2");
        let sz = self.emit_elem_sizeof(elem_ty, out);

        let i_slot = self.next_slot("rem.i");
        let _ = writeln!(self.allocas, "  {i_slot} = alloca i64, align 8");
        let _ = writeln!(out, "  store i64 0, ptr {i_slot}, align 8");
        let found_slot = self.next_slot("rem.found");
        let _ = writeln!(self.allocas, "  {found_slot} = alloca i64, align 8");
        let _ = writeln!(out, "  store i64 -1, ptr {found_slot}, align 8");

        let cond = self.fresh_label("rem.cond");
        let body = self.fresh_label("rem.body");
        let after = self.fresh_label("rem.after");
        self.emit_br(&cond, out);
        self.start_block(&cond, out);
        let i = self.next_tmp();
        let _ = writeln!(out, "  {i} = load i64, ptr {i_slot}, align 8");
        let more = self.next_tmp();
        let _ = writeln!(out, "  {more} = icmp slt i64 {i}, {len}");
        self.emit_cond_br(&more, &body, &after, out);
        self.start_block(&body, out);
        let off = self.next_tmp();
        self.emit_proven_arith(
            out, &off, "mul", "nuw nsw", &i, &sz,
            Proof::NoOverflow,
            "loop index i < len and the live array allocation established len*elem_size <= i64::MAX; byte offset fits i64",
        );
        let ep = self.next_tmp();
        let _ = writeln!(out, "  {ep} = getelementptr inbounds i8, ptr {data}, i64 {off}");
        let cur = self.emit_elem_load(elem_ty, &ep, out);
        let eq = self.emit_equality(elem_ty, &cur, elem_ty, &vval, span, out)?;
        let ni = self.next_tmp();
        self.emit_proven_arith(
            out, &ni, "add", "nuw nsw", &i, "1",
            Proof::loop_bound("list.index", "len <= MAX_ARRAY_LEN"),
            "list traversal loop index is guarded by i < len and live list lengths are <= MAX_ARRAY_LEN (2^47); i + 1 fits i64",
        );
        let _ = writeln!(out, "  store i64 {ni}, ptr {i_slot}, align 8");
        let hit = self.fresh_label("rem.hit");
        let miss = self.fresh_label("rem.miss");
        self.emit_cond_br(&eq, &hit, &miss, out);
        self.start_block(&hit, out);
        let _ = writeln!(out, "  store i64 {i}, ptr {found_slot}, align 8");
        self.emit_br(&after, out);
        self.start_block(&miss, out);
        self.emit_br(&cond, out);
        self.start_block(&after, out);

        let found = self.next_tmp();
        let _ = writeln!(out, "  {found} = load i64, ptr {found_slot}, align 8");
        let none = self.next_tmp();
        let _ = writeln!(out, "  {none} = icmp slt i64 {found}, 0");
        let fail_lbl = self.fresh_label("rem.fail");
        let ok_lbl = self.fresh_label("rem.ok");
        self.emit_cond_br(&none, &fail_lbl, &ok_lbl, out);
        self.start_block(&fail_lbl, out);
        // `list.remove(x)` on a missing value is a ValueError in Python.
        if self.is_compat() {
            self.emit_raise_builtin(
                crate::exceptions::VALUE_ERROR,
                "list.remove(x): x not in list",
                out,
            );
        } else {
            self.used_value_missing_fail = true;
            let _ = writeln!(out, "  call void @archx_value_missing_fail()");
            let _ = writeln!(out, "  unreachable");
            self.terminated = true;
        }
        self.start_block(&ok_lbl, out);

        // Shift [found + 1, len) left by one slot, then shrink the length.
        let k_slot = self.next_slot("rem.k");
        let _ = writeln!(self.allocas, "  {k_slot} = alloca i64, align 8");
        let k0 = self.next_tmp();
        self.emit_proven_arith(
            out, &k0, "add", "nsw", &found, "1",
            Proof::range(0, MAX_ARRAY_LEN),
            "remove's ok branch proves found is a hit index in [0, len-1] <= MAX_ARRAY_LEN; found + 1 fits i64",
        );
        let _ = writeln!(out, "  store i64 {k0}, ptr {k_slot}, align 8");
        let scond = self.fresh_label("rem.scond");
        let sbody = self.fresh_label("rem.sbody");
        let sdone = self.fresh_label("rem.sdone");
        self.emit_br(&scond, out);
        self.start_block(&scond, out);
        let k = self.next_tmp();
        let _ = writeln!(out, "  {k} = load i64, ptr {k_slot}, align 8");
        let kmore = self.next_tmp();
        let _ = writeln!(out, "  {kmore} = icmp slt i64 {k}, {len}");
        self.emit_cond_br(&kmore, &sbody, &sdone, out);
        self.start_block(&sbody, out);
        // Compact leftwards: `data[k - 1] = data[k]` for k in (found, len).
        let km1 = self.next_tmp();
        self.emit_proven_arith(
            out, &km1, "sub", "nsw", &k, "1",
            Proof::range(1, MAX_ARRAY_LEN),
            "remove compaction loop starts at found+1 >= 1 and k >= 1; k - 1 fits i64",
        );
        let doff = self.next_tmp();
        self.emit_proven_arith(
            out, &doff, "mul", "nuw nsw", &km1, &sz,
            Proof::NoOverflow,
            "remove destination index k-1 < len and live allocation len*elem_size <= i64::MAX; byte offset fits i64",
        );
        let soff = self.next_tmp();
        self.emit_proven_arith(
            out, &soff, "mul", "nuw nsw", &k, &sz,
            Proof::NoOverflow,
            "remove source index k < len and live allocation len*elem_size <= i64::MAX; byte offset fits i64",
        );
        let dp = self.next_tmp();
        let _ = writeln!(out, "  {dp} = getelementptr inbounds i8, ptr {data}, i64 {doff}");
        let sp = self.next_tmp();
        let _ = writeln!(out, "  {sp} = getelementptr inbounds i8, ptr {data}, i64 {soff}");
        self.used_memcpy = true;
        let _ = writeln!(out, "  call void @llvm.memcpy.p0.p0.i64(ptr align 8 {dp}, ptr align 8 {sp}, i64 {sz}, i1 false)");
        let nk = self.next_tmp();
        self.emit_proven_arith(
            out, &nk, "add", "nuw nsw", &k, "1",
            Proof::loop_bound("remove.k", "len <= MAX_ARRAY_LEN"),
            "remove compaction loop index is guarded by k < len and live list lengths are <= MAX_ARRAY_LEN (2^47); k + 1 fits i64",
        );
        let _ = writeln!(out, "  store i64 {nk}, ptr {k_slot}, align 8");
        self.emit_br(&scond, out);
        self.start_block(&sdone, out);

        let nlen = self.next_tmp();
        self.emit_proven_arith(
            out, &nlen, "sub", "nsw", &len, "1",
            Proof::range(1, MAX_ARRAY_LEN),
            "remove's ok branch found an element, so len >= 1 and len <= MAX_ARRAY_LEN; len - 1 fits i64",
        );
        let cap = self.next_tmp();
        let _ = writeln!(out, "  {cap} = extractvalue %ArchxVec {vec}, 1");
        let nvec = self.build_vec_val(&nlen, &cap, &data, out);
        let _ = writeln!(out, "  store %ArchxVec {nvec}, ptr {slot_ptr}, align 8");
        Ok((Type::Void, String::new()))
    }

    /// `xs.index(v)` / `xs.count(v)` — one pass over a scalar element list.
    pub(super) fn emit_list_scan_var(
        &mut self,
        entry: &VarEntry,
        elem_ty: &Type,
        value: &Expr,
        span: Span,
        out: &mut String,
        want_index: bool,
    ) -> Result<String> {
        if !matches!(elem_ty, Type::Int | Type::Float | Type::Bool | Type::Str) {
            return Err(Diagnostic::new(
                format!(
                    "`{}()` is only supported for scalar element lists, found `{}`",
                    if want_index { "index" } else { "count" },
                    elem_ty.name()
                ),
                span,
            ));
        }
        // The scan is read-only, so it never needs to write back through a slot. A list kept as an
        // SSA value (`VarStorage::Imm` — a read-only binding the let-binding optimiser kept out of an
        // alloca, e.g. `xs = [1, 2, 2, 3]`) is scanned straight from that `%ArchxVec` value; a
        // slotted list is loaded from its alloca. Only the SoA layout is a different representation.
        let vec = match &entry.storage {
            VarStorage::Slot(slot_ptr) => {
                let v = self.next_tmp();
                let _ = writeln!(out, "  {v} = load %ArchxVec, ptr {slot_ptr}, align 8");
                v
            }
            VarStorage::Imm(val) => val.clone(),
            VarStorage::Soa { .. } => {
                return Err(Diagnostic::new("internal error: scan slot missing", span));
            }
        };
        let (vty, vval) = self.eval_expr_typed(value, Some(elem_ty), out)?;
        if vty != *elem_ty {
            return Err(Diagnostic::new(
                format!("value must be `{}`, found `{}`", elem_ty.name(), vty.name()),
                span,
            ));
        }
        let len = self.next_tmp();
        let _ = writeln!(out, "  {len} = extractvalue %ArchxVec {vec}, 0");
        let data = self.next_tmp();
        let _ = writeln!(out, "  {data} = extractvalue %ArchxVec {vec}, 2");
        let sz = self.emit_elem_sizeof(elem_ty, out);
        let acc_slot = self.next_slot("scan.acc");
        let _ = writeln!(self.allocas, "  {acc_slot} = alloca i64, align 8");
        let init = if want_index { "-1" } else { "0" };
        let _ = writeln!(out, "  store i64 {init}, ptr {acc_slot}, align 8");
        let i_slot = self.next_slot("scan.i");
        let _ = writeln!(self.allocas, "  {i_slot} = alloca i64, align 8");
        let _ = writeln!(out, "  store i64 0, ptr {i_slot}, align 8");
        let cond = self.fresh_label("scan.cond");
        let body = self.fresh_label("scan.body");
        let done = self.fresh_label("scan.done");
        self.emit_br(&cond, out);
        self.start_block(&cond, out);
        let i = self.next_tmp();
        let _ = writeln!(out, "  {i} = load i64, ptr {i_slot}, align 8");
        let more = self.next_tmp();
        let _ = writeln!(out, "  {more} = icmp slt i64 {i}, {len}");
        self.emit_cond_br(&more, &body, &done, out);
        self.start_block(&body, out);
        let off = self.next_tmp();
        self.emit_proven_arith(
            out, &off, "mul", "nuw nsw", &i, &sz,
            Proof::NoOverflow,
            "loop index i < len and the live array allocation established len*elem_size <= i64::MAX; byte offset fits i64",
        );
        let ep = self.next_tmp();
        let _ = writeln!(out, "  {ep} = getelementptr inbounds i8, ptr {data}, i64 {off}");
        let cur = self.emit_elem_load(elem_ty, &ep, out);
        let eq = self.emit_equality(elem_ty, &cur, elem_ty, &vval, span, out)?;
        let ni = self.next_tmp();
        self.emit_proven_arith(
            out, &ni, "add", "nuw nsw", &i, "1",
            Proof::loop_bound("list.index", "len <= MAX_ARRAY_LEN"),
            "list traversal loop index is guarded by i < len and live list lengths are <= MAX_ARRAY_LEN (2^47); i + 1 fits i64",
        );
        let _ = writeln!(out, "  store i64 {ni}, ptr {i_slot}, align 8");
        let hit = self.fresh_label("scan.hit");
        let miss = self.fresh_label("scan.miss");
        let after = self.fresh_label("scan.after");
        self.emit_cond_br(&eq, &hit, &miss, out);
        self.start_block(&hit, out);
        if want_index {
            let _ = writeln!(out, "  store i64 {i}, ptr {acc_slot}, align 8");
            self.emit_br(&done, out);
        } else {
            let c = self.next_tmp();
            let _ = writeln!(out, "  {c} = load i64, ptr {acc_slot}, align 8");
            let c1 = self.next_tmp();
            self.emit_proven_arith(
                out, &c1, "add", "nuw nsw", &c, "1",
                Proof::loop_bound("count", "len <= MAX_ARRAY_LEN"),
                "count() accumulator counts at most one hit per scanned element, so c <= i < len <= MAX_ARRAY_LEN (2^47); c + 1 fits i64",
            );
            let _ = writeln!(out, "  store i64 {c1}, ptr {acc_slot}, align 8");
            self.emit_br(&after, out);
            self.start_block(&after, out);
            self.emit_br(&cond, out);
        }
        self.start_block(&miss, out);
        self.emit_br(&cond, out);
        self.start_block(&done, out);
        let acc = self.next_tmp();
        let _ = writeln!(out, "  {acc} = load i64, ptr {acc_slot}, align 8");
        Ok(acc)
    }

    // ---------------- Python String Methods ----------------------------------

}
