//! On-demand LLVM IR runtime helper emission (`@archx_region_*`, `@archx_str_*`, panic handlers)
//! and external `libc` / LLVM intrinsic declarations.

use super::*;

impl Codegen {
    // ---------------- Runtime Helpers & Externs ------------------------------

    /// Flag mutations for the CPython `repr(str)` runtime (AX-024): allocates an escaped copy via
    /// `@archx_str_repr`, which calls `@archx_str_from_slice`, `@malloc`/`@free`, and OOM fail.
    pub(super) fn mark_str_repr_needed(&mut self) {
        self.used_str_repr = true;
        self.used_str_type = true;
        self.used_str_from_slice = true;
        self.used_malloc = true;
        self.used_free = true;
        self.used_memcpy = true;
        self.used_oom_fail = true;
        self.used_str_drop = true;
    }

    pub(super) fn emit_runtime_helpers(&self, out: &mut String) {
        let needs_abort_io = self.used_exception_rt
            || self.used_bounds_fail
            || self.used_neg_len_fail
            || self.used_pop_empty_fail
            || self.used_oom_fail
            || self.used_div_zero_fail
            || self.used_int_overflow_fail
            || self.used_neg_exp_fail
            || self.used_zero_step_fail
            || self.used_parse_fail
            || self.used_assert_fail
            || self.used_key_fail
            || self.used_type_fail
            || self.used_region
            || self.used_str_concat
            || self.used_str_promote
            || self.used_str_clone
            || self.used_bigint_narrow_fail;

        if self.used_region {
            out.push_str(
                r#"define private fastcc void @archx_region_release_from(ptr %first) nounwind {
entry:
  %empty = icmp eq ptr %first, null
  br i1 %empty, label %done, label %loop
loop:
  %cur = phi ptr [ %first, %entry ], [ %next, %loop ]
  %next = load ptr, ptr %cur, align 8
  call void @free(ptr %cur)
  %more = icmp ne ptr %next, null
  br i1 %more, label %loop, label %done
done:
  ret void
}

define private fastcc noalias nonnull align 16 ptr @archx_region_alloc_slow(ptr %reg, i64 %aligned) noinline {
entry:
  %min_body = icmp slt i64 %aligned, 65536
  %body_sz = select i1 %min_body, i64 65536, i64 %aligned
  %ovf_chk = icmp sgt i64 %body_sz, 9223372036854775791
  br i1 %ovf_chk, label %oom, label %do_malloc
do_malloc:
  %tot = add nuw nsw i64 %body_sz, 16 ; archx.proof kind=range value=%tot site=runtime detail=region allocator overflow guard (body_sz <= i64::MAX - 16) dominates body_sz + 16
  %blk = call noalias align 16 ptr @malloc(i64 %tot)
  %isnull = icmp eq ptr %blk, null
  br i1 %isnull, label %oom, label %ok
oom:
  call void @archx_oom_fail()
  unreachable
ok:
  store ptr null, ptr %blk, align 8
  %cap_ptr = getelementptr inbounds i8, ptr %blk, i64 8
  store i64 %body_sz, ptr %cap_ptr, align 8
  %head_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i32 0, i32 2
  %tail_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i32 0, i32 3
  %old_tail = load ptr, ptr %tail_slot, align 8
  %has_tail = icmp ne ptr %old_tail, null
  br i1 %has_tail, label %link_tail, label %link_head
link_tail:
  store ptr %blk, ptr %old_tail, align 8
  br label %finish
link_head:
  store ptr %blk, ptr %head_slot, align 8
  br label %finish
finish:
  store ptr %blk, ptr %tail_slot, align 8
  %data = getelementptr inbounds i8, ptr %blk, i64 16
  %new_cur = getelementptr inbounds i8, ptr %data, i64 %aligned
  %new_end = getelementptr inbounds i8, ptr %data, i64 %body_sz
  %cur_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i32 0, i32 0
  %end_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i32 0, i32 1
  store ptr %new_cur, ptr %cur_slot, align 8
  store ptr %new_end, ptr %end_slot, align 8
  ret ptr %data
}

define private fastcc void @archx_region_rewind_root(ptr %reg) alwaysinline nounwind {
entry:
  %head_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i32 0, i32 2
  %head = load ptr, ptr %head_slot, align 8
  %empty = icmp eq ptr %head, null
  br i1 %empty, label %done, label %rewind
rewind:
  %cap_ptr = getelementptr inbounds i8, ptr %head, i64 8
  %cap = load i64, ptr %cap_ptr, align 8
  %data = getelementptr inbounds i8, ptr %head, i64 16
  %end = getelementptr inbounds i8, ptr %data, i64 %cap
  %end_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i32 0, i32 1
  %tail_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i32 0, i32 3
  store ptr %data, ptr %reg, align 8
  store ptr %end, ptr %end_slot, align 8
  store ptr %head, ptr %tail_slot, align 8
  br label %done
done:
  ret void
}

define private fastcc noalias nonnull align 16 ptr @archx_region_alloc_fallback(ptr %reg, i64 %aligned) noinline {
entry:
  %cur_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i32 0, i32 0
  %end_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i32 0, i32 1
  %tail_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i32 0, i32 3
  %tail = load ptr, ptr %tail_slot, align 8
  %has_tail = icmp ne ptr %tail, null
  br i1 %has_tail, label %try_next_blk, label %try_head_blk
try_head_blk:
  %head_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i32 0, i32 2
  %head = load ptr, ptr %head_slot, align 8
  br label %inspect_cand
try_next_blk:
  %tnext = load ptr, ptr %tail, align 8
  br label %inspect_cand
inspect_cand:
  %cand = phi ptr [ %head, %try_head_blk ], [ %tnext, %try_next_blk ]
  %has_cand = icmp ne ptr %cand, null
  br i1 %has_cand, label %check_cand_cap, label %slow
check_cand_cap:
  %ccap_ptr = getelementptr inbounds i8, ptr %cand, i64 8
  %ccap = load i64, ptr %ccap_ptr, align 8
  %cfits = icmp sge i64 %ccap, %aligned
  br i1 %cfits, label %reuse_cand, label %drop_stale_chain
reuse_cand:
  store ptr %cand, ptr %tail_slot, align 8
  %cdata = getelementptr inbounds i8, ptr %cand, i64 16
  %ccur = getelementptr inbounds i8, ptr %cdata, i64 %aligned
  %cend = getelementptr inbounds i8, ptr %cdata, i64 %ccap
  store ptr %ccur, ptr %cur_slot, align 8
  store ptr %cend, ptr %end_slot, align 8
  ret ptr %cdata
drop_stale_chain:
  br i1 %has_tail, label %unlink_from_tail, label %unlink_from_head
unlink_from_tail:
  store ptr null, ptr %tail, align 8
  br label %free_cand
unlink_from_head:
  %hs2 = getelementptr inbounds %ArchxRegion, ptr %reg, i32 0, i32 2
  store ptr null, ptr %hs2, align 8
  br label %free_cand
free_cand:
  call fastcc void @archx_region_release_from(ptr %cand)
  br label %slow
slow:
  %res = call fastcc nonnull align 16 ptr @archx_region_alloc_slow(ptr %reg, i64 %aligned)
  ret ptr %res
}

define private fastcc noalias nonnull align 16 ptr @archx_region_alloc(ptr %reg, i64 %size) alwaysinline {
entry:
  %z = icmp sle i64 %size, 0
  %sz = select i1 %z, i64 16, i64 %size
  %too_big = icmp sgt i64 %sz, 9223372036854775776
  br i1 %too_big, label %oom, label %align_ok
oom:
  call void @archx_oom_fail()
  unreachable
align_ok:
  %a1 = add nuw nsw i64 %sz, 15 ; archx.proof kind=range value=%a1 site=runtime detail=region allocator overflow guard (sz <= i64::MAX - 15) dominates sz + 15
  %aligned = and i64 %a1, -16
  %cur_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i32 0, i32 0
  %end_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i32 0, i32 1
  %cur = load ptr, ptr %cur_slot, align 8
  %end = load ptr, ptr %end_slot, align 8
  %cur_i = ptrtoint ptr %cur to i64
  %end_i = ptrtoint ptr %end to i64
  %rem = sub i64 %end_i, %cur_i
  %fits = icmp sge i64 %rem, %aligned
  br i1 %fits, label %fast, label %fallback
fast:
  %next = getelementptr inbounds i8, ptr %cur, i64 %aligned
  store ptr %next, ptr %cur_slot, align 8
  ret ptr %cur
fallback:
  %res = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr %reg, i64 %aligned)
  ret ptr %res
}

"#,
            );
        }

        if self.used_str_drop {
            out.push_str(
                r#"define private fastcc void @archx_str_drop(%ArchxStr %s) alwaysinline nounwind {
entry:
  %w0 = extractvalue %ArchxStr %s, 0
  %len = and i64 %w0, 4294967295
  %long = icmp ugt i64 %len, 12
  br i1 %long, label %chk_tag, label %done
chk_tag:
  %w1 = extractvalue %ArchxStr %s, 1
  %tag = and i64 %w1, 1
  %owned = icmp ne i64 %tag, 0
  br i1 %owned, label %do_free, label %done
do_free:
  %raw = and i64 %w1, -2
  %ptr = inttoptr i64 %raw to ptr
  call void @free(ptr %ptr)
  br label %done
done:
  ret void
}

"#,
            );
        }

        if self.used_str_clone || self.used_str_promote {
            out.push_str(
                r#"define private fastcc %ArchxStr @archx_str_clone(%ArchxStr %s) {
entry:
  %w0 = extractvalue %ArchxStr %s, 0
  %len = and i64 %w0, 4294967295
  %long = icmp ugt i64 %len, 12
  br i1 %long, label %chk_tag, label %ret_same
chk_tag:
  %w1 = extractvalue %ArchxStr %s, 1
  %tag = and i64 %w1, 3
  %owned = icmp ne i64 %tag, 0
  br i1 %owned, label %dup_heap, label %ret_same
dup_heap:
  %src_i = and i64 %w1, -4
  %src = inttoptr i64 %src_i to ptr
  %dst = call noalias align 16 ptr @malloc(i64 %len)
  %isnull = icmp eq ptr %dst, null
  br i1 %isnull, label %oom, label %copy
oom:
  call void @archx_oom_fail()
  unreachable
copy:
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst, ptr nonnull align 1 %src, i64 %len, i1 false)
  %dst_i = ptrtoint ptr %dst to i64
  %tagged = or i64 %dst_i, 1
  %out = insertvalue %ArchxStr %s, i64 %tagged, 1
  ret %ArchxStr %out
ret_same:
  ret %ArchxStr %s
}

"#,
            );
        }

        if self.used_str_promote {
            out.push_str(
                r#"define private fastcc %ArchxStr @archx_str_promote(%ArchxStr %s) {
entry:
  %w0 = extractvalue %ArchxStr %s, 0
  %len = and i64 %w0, 4294967295
  %long = icmp ugt i64 %len, 12
  br i1 %long, label %chk_reg, label %ret_same
chk_reg:
  %w1 = extractvalue %ArchxStr %s, 1
  %tag = and i64 %w1, 3
  %is_reg = icmp eq i64 %tag, 2
  br i1 %is_reg, label %dup_heap, label %ret_same
dup_heap:
  %src_i = and i64 %w1, -4
  %src = inttoptr i64 %src_i to ptr
  %dst = call noalias align 16 ptr @malloc(i64 %len)
  %isnull = icmp eq ptr %dst, null
  br i1 %isnull, label %oom, label %copy
oom:
  call void @archx_oom_fail()
  unreachable
copy:
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst, ptr nonnull align 1 %src, i64 %len, i1 false)
  %dst_i = ptrtoint ptr %dst to i64
  %tagged = or i64 %dst_i, 1
  %out = insertvalue %ArchxStr %s, i64 %tagged, 1
  ret %ArchxStr %out
ret_same:
  ret %ArchxStr %s
}

"#,
            );
        }

        if self.used_str_eq {
            out.push_str(
                r#"define private fastcc i1 @archx_str_eq(%ArchxStr %a, %ArchxStr %b) alwaysinline nounwind {
entry:
  %aw0 = extractvalue %ArchxStr %a, 0
  %bw0 = extractvalue %ArchxStr %b, 0
  %w0_eq = icmp eq i64 %aw0, %bw0
  br i1 %w0_eq, label %chk_len, label %ret_false
chk_len:
  %len = and i64 %aw0, 4294967295
  %aw1 = extractvalue %ArchxStr %a, 1
  %bw1 = extractvalue %ArchxStr %b, 1
  %short = icmp ule i64 %len, 12
  br i1 %short, label %cmp_short, label %cmp_long
cmp_short:
  %eq_s = icmp eq i64 %aw1, %bw1
  ret i1 %eq_s
cmp_long:
  %ap_i = and i64 %aw1, -4
  %bp_i = and i64 %bw1, -4
  %same_ptr = icmp eq i64 %ap_i, %bp_i
  br i1 %same_ptr, label %ret_true, label %do_memcmp
do_memcmp:
  %ap = inttoptr i64 %ap_i to ptr
  %bp = inttoptr i64 %bp_i to ptr
  %ap4 = getelementptr inbounds i8, ptr %ap, i64 4
  %bp4 = getelementptr inbounds i8, ptr %bp, i64 4
  %rem = sub nuw nsw i64 %len, 4 ; archx.proof kind=range value=%rem site=runtime detail=long-string branch proves len > 12 and len <= 2^32-1; len - 4 is non-negative and fits i64
  %mc = call i32 @memcmp(ptr nonnull %ap4, ptr nonnull %bp4, i64 %rem)
  %eq_m = icmp eq i32 %mc, 0
  ret i1 %eq_m
ret_true:
  ret i1 true
ret_false:
  ret i1 false
}

"#,
            );
        }

        if self.used_str_cmp {
            // Three-way SSO-aware string compare. Each operand is materialized
            // independently: short strings are unpacked from their inline bytes
            // (`w0[32..]` then `w1`), long strings are indexed from the heap base.
            // The first differing byte decides; a pure prefix compares by length.
            out.push_str(
                r#"
define private fastcc i32 @archx_str_cmp(%ArchxStr %a, %ArchxStr %b) alwaysinline nounwind {
entry:
  %aw0 = extractvalue %ArchxStr %a, 0
  %bw0 = extractvalue %ArchxStr %b, 0
  %alen = and i64 %aw0, 4294967295
  %blen = and i64 %bw0, 4294967295
  %abuf = alloca [16 x i8], align 8
  %bbuf = alloca [16 x i8], align 8
  %ashort = icmp ule i64 %alen, 12
  br i1 %ashort, label %a_sso, label %a_long
a_sso:
  %aw1 = extractvalue %ArchxStr %a, 1
  %ap4 = lshr i64 %aw0, 32
  %ap4_32 = trunc i64 %ap4 to i32
  store i32 %ap4_32, ptr %abuf, align 8
  %abuf4 = getelementptr inbounds i8, ptr %abuf, i64 4
  store i64 %aw1, ptr %abuf4, align 4
  br label %a_done
a_long:
  %aw1l = extractvalue %ArchxStr %a, 1
  %araw = and i64 %aw1l, -4
  %aptr = inttoptr i64 %araw to ptr
  br label %a_done
a_done:
  %ap = phi ptr [ %abuf, %a_sso ], [ %aptr, %a_long ]
  %bshort = icmp ule i64 %blen, 12
  br i1 %bshort, label %b_sso, label %b_long
b_sso:
  %bw1 = extractvalue %ArchxStr %b, 1
  %bp4 = lshr i64 %bw0, 32
  %bp4_32 = trunc i64 %bp4 to i32
  store i32 %bp4_32, ptr %bbuf, align 8
  %bbuf4 = getelementptr inbounds i8, ptr %bbuf, i64 4
  store i64 %bw1, ptr %bbuf4, align 4
  br label %b_done
b_long:
  %bw1l = extractvalue %ArchxStr %b, 1
  %braw = and i64 %bw1l, -4
  %bptr = inttoptr i64 %braw to ptr
  br label %b_done
b_done:
  %bp = phi ptr [ %bbuf, %b_sso ], [ %bptr, %b_long ]
  %alt = icmp ult i64 %alen, %blen
  %n = select i1 %alt, i64 %alen, i64 %blen
  %m = call i32 @memcmp(ptr nonnull %ap, ptr nonnull %bp, i64 %n)
  %nz = icmp ne i32 %m, 0
  br i1 %nz, label %ret_m, label %ret_len
ret_m:
  ret i32 %m
ret_len:
  %gt = icmp ugt i64 %alen, %blen
  %neg = select i1 %alt, i32 -1, i32 0
  %pos = select i1 %gt, i32 1, i32 0
  %res = or i32 %neg, %pos
  ret i32 %res
}

"#,
            );
        }

        if self.used_str_repr || self.used_str_print_repr {
            out.push_str(
                r#"
; AX-024: CPython repr(str) - quote selection (prefer ' unless the text has ' and no "),
; backslash/quote escapes, \n/\r/\t, and \xHH for other ASCII control bytes. Non-ASCII UTF-8
; bytes stay verbatim (printable Unicode round-trips correctly).
define private fastcc %ArchxStr @archx_str_repr(%ArchxStr %s, ptr %reg) {
entry:
  %w0 = extractvalue %ArchxStr %s, 0
  %w1 = extractvalue %ArchxStr %s, 1
  %len = and i64 %w0, 4294967295
  %scratch = alloca [16 x i8], align 8
  %short = icmp ule i64 %len, 12
  br i1 %short, label %rpr.sso, label %rpr.long
rpr.sso:
  store i64 %w0, ptr %scratch, align 8
  %scratch8 = getelementptr inbounds i8, ptr %scratch, i64 8
  store i64 %w1, ptr %scratch8, align 8
  %ssop = getelementptr inbounds i8, ptr %scratch, i64 4
  br label %rpr.src
rpr.long:
  %lraw = and i64 %w1, -4
  %lp = inttoptr i64 %lraw to ptr
  br label %rpr.src
rpr.src:
  %src = phi ptr [ %ssop, %rpr.sso ], [ %lp, %rpr.long ]
  %i_slot = alloca i64, align 8
  store i64 0, ptr %i_slot, align 8
  %has_sq = alloca i8, align 1
  %has_dq = alloca i8, align 1
  store i8 0, ptr %has_sq, align 1
  store i8 0, ptr %has_dq, align 1
  br label %rpr.scan
rpr.scan:
  %si = load i64, ptr %i_slot, align 8
  %smore = icmp slt i64 %si, %len
  br i1 %smore, label %rpr.scan_body, label %rpr.scan_done
rpr.scan_body:
  %sp = getelementptr inbounds i8, ptr %src, i64 %si
  %sv = load i8, ptr %sp, align 1
  %issq = icmp eq i8 %sv, 39
  br i1 %issq, label %rpr.mark_sq, label %rpr.chk_dq
rpr.mark_sq:
  store i8 1, ptr %has_sq, align 1
  br label %rpr.chk_dq
rpr.chk_dq:
  %isdq = icmp eq i8 %sv, 34
  br i1 %isdq, label %rpr.mark_dq, label %rpr.scan_next
rpr.mark_dq:
  store i8 1, ptr %has_dq, align 1
  br label %rpr.scan_next
rpr.scan_next:
  %si_next = add i64 %si, 1
  store i64 %si_next, ptr %i_slot, align 8
  br label %rpr.scan
rpr.scan_done:
  %sqv = load i8, ptr %has_sq, align 1
  %dqv = load i8, ptr %has_dq, align 1
  %sqb = icmp ne i8 %sqv, 0
  %dqb = icmp ne i8 %dqv, 0
  %not_dq = xor i1 %dqb, true
  %use_dq = and i1 %sqb, %not_dq
  %quote = select i1 %use_dq, i8 34, i8 39
  %cap0 = mul i64 %len, 4
  %cap = add i64 %cap0, 2
  %buf = call noalias ptr @malloc(i64 %cap)
  %bufnull = icmp eq ptr %buf, null
  br i1 %bufnull, label %rpr.oom, label %rpr.begin
rpr.oom:
  call void @archx_oom_fail()
  unreachable
rpr.begin:
  store i8 %quote, ptr %buf, align 1
  store i64 0, ptr %i_slot, align 8
  %o_slot = alloca i64, align 8
  store i64 1, ptr %o_slot, align 8
  br label %rpr.loop
rpr.loop:
  %li = load i64, ptr %i_slot, align 8
  %lmore = icmp slt i64 %li, %len
  br i1 %lmore, label %rpr.body, label %rpr.done
rpr.body:
  %lc_p = getelementptr inbounds i8, ptr %src, i64 %li
  %ch = load i8, ptr %lc_p, align 1
  %o = load i64, ptr %o_slot, align 8
  %is_bs = icmp eq i8 %ch, 92
  %is_q = icmp eq i8 %ch, %quote
  %esc_direct = or i1 %is_bs, %is_q
  br i1 %esc_direct, label %rpr.esc_direct, label %rpr.chk_nl
rpr.esc_direct:
  %d0 = getelementptr inbounds i8, ptr %buf, i64 %o
  store i8 92, ptr %d0, align 1
  %o1 = add i64 %o, 1
  %d1 = getelementptr inbounds i8, ptr %buf, i64 %o1
  store i8 %ch, ptr %d1, align 1
  %o2 = add i64 %o1, 1
  store i64 %o2, ptr %o_slot, align 8
  br label %rpr.next
rpr.chk_nl:
  %is_nl = icmp eq i8 %ch, 10
  br i1 %is_nl, label %rpr.esc_n, label %rpr.chk_cr
rpr.esc_n:
  %en0 = getelementptr inbounds i8, ptr %buf, i64 %o
  store i8 92, ptr %en0, align 1
  %en1 = add i64 %o, 1
  %enp = getelementptr inbounds i8, ptr %buf, i64 %en1
  store i8 110, ptr %enp, align 1
  %en2 = add i64 %en1, 1
  store i64 %en2, ptr %o_slot, align 8
  br label %rpr.next
rpr.chk_cr:
  %is_cr = icmp eq i8 %ch, 13
  br i1 %is_cr, label %rpr.esc_r, label %rpr.chk_tab
rpr.esc_r:
  %er0 = getelementptr inbounds i8, ptr %buf, i64 %o
  store i8 92, ptr %er0, align 1
  %er1 = add i64 %o, 1
  %erp = getelementptr inbounds i8, ptr %buf, i64 %er1
  store i8 114, ptr %erp, align 1
  %er2 = add i64 %er1, 1
  store i64 %er2, ptr %o_slot, align 8
  br label %rpr.next
rpr.chk_tab:
  %is_tab = icmp eq i8 %ch, 9
  br i1 %is_tab, label %rpr.esc_t, label %rpr.chk_ctrl
rpr.esc_t:
  %et0 = getelementptr inbounds i8, ptr %buf, i64 %o
  store i8 92, ptr %et0, align 1
  %et1 = add i64 %o, 1
  %etp = getelementptr inbounds i8, ptr %buf, i64 %et1
  store i8 116, ptr %etp, align 1
  %et2 = add i64 %et1, 1
  store i64 %et2, ptr %o_slot, align 8
  br label %rpr.next
rpr.chk_ctrl:
  %ch_u = icmp ult i8 %ch, 32
  %eq_7f = icmp eq i8 %ch, 127
  %is_ctrl = or i1 %ch_u, %eq_7f
  br i1 %is_ctrl, label %rpr.esc_hex, label %rpr.raw
rpr.esc_hex:
  %ch32 = zext i8 %ch to i32
  %hi32 = lshr i32 %ch32, 4
  %lo32 = and i32 %ch32, 15
  %hi_gt = icmp sgt i32 %hi32, 9
  %hi_a0 = add i32 %hi32, 87
  %hi_d0 = add i32 %hi32, 48
  %hi_v = select i1 %hi_gt, i32 %hi_a0, i32 %hi_d0
  %hi8 = trunc i32 %hi_v to i8
  %lo_gt = icmp sgt i32 %lo32, 9
  %lo_a0 = add i32 %lo32, 87
  %lo_d0 = add i32 %lo32, 48
  %lo_v = select i1 %lo_gt, i32 %lo_a0, i32 %lo_d0
  %lo8 = trunc i32 %lo_v to i8
  %hx0 = getelementptr inbounds i8, ptr %buf, i64 %o
  store i8 92, ptr %hx0, align 1
  %hx1 = add i64 %o, 1
  %hx1p = getelementptr inbounds i8, ptr %buf, i64 %hx1
  store i8 120, ptr %hx1p, align 1
  %hx2 = add i64 %hx1, 1
  %hx2p = getelementptr inbounds i8, ptr %buf, i64 %hx2
  store i8 %hi8, ptr %hx2p, align 1
  %hx3 = add i64 %hx2, 1
  %hx3p = getelementptr inbounds i8, ptr %buf, i64 %hx3
  store i8 %lo8, ptr %hx3p, align 1
  %hx4 = add i64 %hx3, 1
  store i64 %hx4, ptr %o_slot, align 8
  br label %rpr.next
rpr.raw:
  %rw = getelementptr inbounds i8, ptr %buf, i64 %o
  store i8 %ch, ptr %rw, align 1
  %o_r = add i64 %o, 1
  store i64 %o_r, ptr %o_slot, align 8
  br label %rpr.next
rpr.next:
  %li_next = add i64 %li, 1
  store i64 %li_next, ptr %i_slot, align 8
  br label %rpr.loop
rpr.done:
  %of = load i64, ptr %o_slot, align 8
  %cq = getelementptr inbounds i8, ptr %buf, i64 %of
  store i8 %quote, ptr %cq, align 1
  %oend = add i64 %of, 1
  %res = call fastcc %ArchxStr @archx_str_from_slice(ptr %buf, i64 %oend, ptr %reg)
  call void @free(ptr %buf)
  ret %ArchxStr %res
}
"#,
            );
        }

        if self.used_str_print {
            emit_cstr_global(out, "@.fmt.pstr.nl", "%.*s\n");
            emit_cstr_global(out, "@.fmt.pstr", "%.*s");
            // Compat `repr()` spelling for an element inside a container (CPython shows quotes around
            // a string) is emitted only when a container print can actually reach it (AX-020).
            if self.used_str_print_repr {
                out.push_str(
                    r#"
define private void @archx_str_print_repr(%ArchxStr %s) nounwind {
entry:
  %r = call fastcc %ArchxStr @archx_str_repr(%ArchxStr %s, ptr null)
  call fastcc void @archx_str_print(%ArchxStr %r, i1 false)
  call fastcc void @archx_str_drop(%ArchxStr %r)
  ret void
}
"#,
                );
            }
            out.push_str(
                r#"
define private fastcc void @archx_str_print(%ArchxStr %s, i1 %newline) {
entry:
  %tmp = alloca [12 x i8], align 4
  %w0 = extractvalue %ArchxStr %s, 0
  %w1 = extractvalue %ArchxStr %s, 1
  %len = and i64 %w0, 4294967295
  %short = icmp ule i64 %len, 12
  br i1 %short, label %prep_short, label %prep_long
prep_short:
  %p4 = lshr i64 %w0, 32
  %p4_32 = trunc i64 %p4 to i32
  store i32 %p4_32, ptr %tmp, align 4
  %tmp4 = getelementptr inbounds i8, ptr %tmp, i64 4
  store i64 %w1, ptr %tmp4, align 4
  br label %emit
prep_long:
  %raw = and i64 %w1, -4
  %lptr = inttoptr i64 %raw to ptr
  br label %emit
emit:
  %data = phi ptr [ %tmp, %prep_short ], [ %lptr, %prep_long ]
  %pos = icmp ugt i64 %len, 0
  br i1 %pos, label %chk_nul, label %chk_nl
chk_nul:
  %nul = call ptr @memchr(ptr nonnull %data, i32 0, i64 %len)
  %has_nul = icmp ne ptr %nul, null
  br i1 %has_nul, label %byte_loop_pre, label %fast_printf
fast_printf:
  %len32 = trunc i64 %len to i32
  %fmt = select i1 %newline, ptr @.fmt.pstr.nl, ptr @.fmt.pstr
  %np = call i32 (ptr, ...) @printf(ptr %fmt, i32 %len32, ptr nonnull %data)
  ret void
byte_loop_pre:
  br label %byte_loop
byte_loop:
  %bi = phi i64 [ 0, %byte_loop_pre ], [ %bnext, %byte_loop ]
  %bp = getelementptr inbounds i8, ptr %data, i64 %bi
  %ch8 = load i8, ptr %bp, align 1
  %ch32 = zext i8 %ch8 to i32
  %pc = call i32 @putchar(i32 %ch32)
  %bnext = add nuw nsw i64 %bi, 1 ; archx.proof kind=loop-bound value=%bnext site=runtime detail=string print loop index bi < 32-bit string length len <= 2^32-1; bi + 1 fits i64
  %bmore = icmp ult i64 %bnext, %len
  br i1 %bmore, label %byte_loop, label %chk_nl
chk_nl:
  br i1 %newline, label %do_nl, label %done
do_nl:
  %nc = call i32 @putchar(i32 10)
  br label %done
done:
  ret void
}

"#,
            );
        }

        if self.used_str_concat {
            out.push_str(
                r#"define private fastcc %ArchxStr @archx_str_concat(%ArchxStr %a, %ArchxStr %b, ptr %reg) alwaysinline {
entry:
  %atmp = alloca [12 x i8], align 4
  %btmp = alloca [12 x i8], align 4
  %out_sso = alloca [16 x i8], align 8
  %aw0 = extractvalue %ArchxStr %a, 0
  %aw1 = extractvalue %ArchxStr %a, 1
  %bw0 = extractvalue %ArchxStr %b, 0
  %bw1 = extractvalue %ArchxStr %b, 1
  %alen = and i64 %aw0, 4294967295
  %blen = and i64 %bw0, 4294967295
  %az = icmp eq i64 %alen, 0
  br i1 %az, label %ret_b, label %chk_bz
ret_b:
  %b_in_reg = icmp ne ptr %reg, null
  br i1 %b_in_reg, label %ret_b_raw, label %ret_b_clone
ret_b_raw:
  %bw1_tag = and i64 %bw1, 1
  %b_owned = icmp ne i64 %bw1_tag, 0
  br i1 %b_owned, label %ret_b_clone, label %ret_b_direct
ret_b_direct:
  ret %ArchxStr %b
ret_b_clone:
  %bc = call fastcc %ArchxStr @archx_str_clone(%ArchxStr %b)
  ret %ArchxStr %bc
chk_bz:
  %bz = icmp eq i64 %blen, 0
  br i1 %bz, label %ret_a, label %calc_tot
ret_a:
  %a_in_reg = icmp ne ptr %reg, null
  br i1 %a_in_reg, label %ret_a_raw, label %ret_a_clone
ret_a_raw:
  %aw1_tag = and i64 %aw1, 1
  %a_owned = icmp ne i64 %aw1_tag, 0
  br i1 %a_owned, label %ret_a_clone, label %ret_a_direct
ret_a_direct:
  ret %ArchxStr %a
ret_a_clone:
  %ac = call fastcc %ArchxStr @archx_str_clone(%ArchxStr %a)
  ret %ArchxStr %ac
calc_tot:
  %tot = add nuw nsw i64 %alen, %blen ; archx.proof kind=no-overflow value=%tot site=runtime detail=32-bit masked string lengths <= 2^32-1; alen + blen <= 2^33-2 fits signed i64
  %too_big = icmp sgt i64 %tot, 2147483647
  br i1 %too_big, label %oom, label %mat_a
oom:
  call void @archx_oom_fail()
  unreachable
mat_a:
  %ashort = icmp ule i64 %alen, 12
  br i1 %ashort, label %mat_a_short, label %mat_a_long
mat_a_short:
  %ap4 = lshr i64 %aw0, 32
  %ap4_32 = trunc i64 %ap4 to i32
  store i32 %ap4_32, ptr %atmp, align 4
  %atmp4 = getelementptr inbounds i8, ptr %atmp, i64 4
  store i64 %aw1, ptr %atmp4, align 4
  br label %mat_b
mat_a_long:
  %araw = and i64 %aw1, -4
  %alptr = inttoptr i64 %araw to ptr
  br label %mat_b
mat_b:
  %aptr = phi ptr [ %atmp, %mat_a_short ], [ %alptr, %mat_a_long ]
  %bshort = icmp ule i64 %blen, 12
  br i1 %bshort, label %mat_b_short, label %mat_b_long
mat_b_short:
  %bp4 = lshr i64 %bw0, 32
  %bp4_32 = trunc i64 %bp4 to i32
  store i32 %bp4_32, ptr %btmp, align 4
  %btmp4 = getelementptr inbounds i8, ptr %btmp, i64 4
  store i64 %bw1, ptr %btmp4, align 4
  br label %build
mat_b_long:
  %braw = and i64 %bw1, -4
  %blptr = inttoptr i64 %braw to ptr
  br label %build
build:
  %bptr = phi ptr [ %btmp, %mat_b_short ], [ %blptr, %mat_b_long ]
  %fits_sso = icmp ule i64 %tot, 12
  br i1 %fits_sso, label %build_sso, label %build_long
build_sso:
  store i64 0, ptr %out_sso, align 8
  %out_sso8 = getelementptr inbounds i8, ptr %out_sso, i64 8
  store i64 0, ptr %out_sso8, align 8
  %tot32 = trunc i64 %tot to i32
  store i32 %tot32, ptr %out_sso, align 8
  %sso_dst_a = getelementptr inbounds i8, ptr %out_sso, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a, ptr nonnull align 1 %aptr, i64 %alen, i1 false)
  %sso_dst_b = getelementptr inbounds i8, ptr %sso_dst_a, i64 %alen
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %sso_dst_b, ptr nonnull align 1 %bptr, i64 %blen, i1 false)
  %rw0 = load i64, ptr %out_sso, align 8
  %rw1 = load i64, ptr %out_sso8, align 8
  %rs0 = insertvalue %ArchxStr poison, i64 %rw0, 0
  %rs1 = insertvalue %ArchxStr %rs0, i64 %rw1, 1
  ret %ArchxStr %rs1
"#,
            );
            if self.used_region {
                out.push_str(
                    r#"build_long:
  %use_reg = icmp ne ptr %reg, null
  br i1 %use_reg, label %alloc_reg, label %alloc_heap
alloc_reg:
  %rp = call fastcc nonnull align 16 ptr @archx_region_alloc(ptr %reg, i64 %tot)
  %rp_i = ptrtoint ptr %rp to i64
  %rp_a = and i64 %rp_i, -4
  %rtagged = or i64 %rp_a, 2
  br label %copy_long
alloc_heap:
  %hp = call noalias align 16 ptr @malloc(i64 %tot)
  %hnull = icmp eq ptr %hp, null
  br i1 %hnull, label %oom, label %tag_heap
tag_heap:
  %hp_i = ptrtoint ptr %hp to i64
  %htagged = or i64 %hp_i, 1
  br label %copy_long
copy_long:
  %dst = phi ptr [ %rp, %alloc_reg ], [ %hp, %tag_heap ]
  %w1_out = phi i64 [ %rtagged, %alloc_reg ], [ %htagged, %tag_heap ]
"#,
                );
            } else {
                out.push_str(
                    r#"build_long:
  %hp = call noalias align 16 ptr @malloc(i64 %tot)
  %hnull = icmp eq ptr %hp, null
  br i1 %hnull, label %oom, label %copy_long
copy_long:
  %dst = phi ptr [ %hp, %build_long ]
  %hp_i = ptrtoint ptr %hp to i64
  %w1_out = or i64 %hp_i, 1
"#,
                );
            }
            out.push_str(
                r#"  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst, ptr nonnull align 1 %aptr, i64 %alen, i1 false)
  %dst_b = getelementptr inbounds i8, ptr %dst, i64 %alen
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst_b, ptr nonnull align 1 %bptr, i64 %blen, i1 false)
  %pref32 = load i32, ptr %dst, align 16
  %pref64 = zext i32 %pref32 to i64
  %pref_sh = shl nuw i64 %pref64, 32 ; archx.proof kind=range value=%pref_sh site=runtime detail=archx_str_concat: zero-extended small prefix/byte shifted left 32 fits u64/i64
  %w0_out = or i64 %tot, %pref_sh
  %ls0 = insertvalue %ArchxStr poison, i64 %w0_out, 0
  %ls1 = insertvalue %ArchxStr %ls0, i64 %w1_out, 1
  ret %ArchxStr %ls1
}

"#,
            );
        }

        if self.used_bounds_fail {
            emit_cstr_global(
                out,
                "@.err.bounds",
                "archx runtime panic: index %lld out of bounds for length %lld\n",
            );
            out.push_str(
                r#"
define private void @archx_bounds_fail(i64 %idx, i64 %len) cold noreturn nounwind {
entry:
  %c = call i32 (ptr, ...) @printf(ptr @.err.bounds, i64 %idx, i64 %len)
  call void @exit(i32 101)
  unreachable
}

"#,
            );
        }

        if self.used_neg_len_fail {
            emit_cstr_global(
                out,
                "@.err.neglen",
                "archx runtime panic: invalid array/step size (%lld)\n",
            );
            out.push_str(
                r#"
define private void @archx_neg_len_fail(i64 %n) cold noreturn nounwind {
entry:
  %c = call i32 (ptr, ...) @printf(ptr @.err.neglen, i64 %n)
  call void @exit(i32 101)
  unreachable
}

"#,
            );
        }

        if self.used_pop_empty_fail {
            emit_cstr_global(
                out,
                "@.err.pop",
                "archx runtime panic: pop from an empty array\n",
            );
            out.push_str(
                r#"
define private void @archx_pop_empty_fail() cold noreturn nounwind {
entry:
  %c = call i32 (ptr, ...) @printf(ptr @.err.pop)
  call void @exit(i32 101)
  unreachable
}

"#,
            );
        }

        if self.used_int_overflow_fail {
            emit_cstr_global(
                out,
                "@.err.overflow",
                "archx runtime panic: integer overflow\n",
            );
            out.push_str(
                r#"
define private void @archx_int_overflow_fail() cold noreturn nounwind {
entry:
  %c = call i32 (ptr, ...) @printf(ptr @.err.overflow)
  call void @exit(i32 101)
  unreachable
}

"#,
            );
        }

        if self.used_div_zero_fail {
            emit_cstr_global(out, "@.err.divz", "archx runtime panic: division by zero\n");
            out.push_str(
                r#"
define private void @archx_div_zero_fail() cold noreturn nounwind {
entry:
  %c = call i32 (ptr, ...) @printf(ptr @.err.divz)
  call void @exit(i32 101)
  unreachable
}

"#,
            );
        }

        if self.used_oom_fail || self.used_region || self.used_str_concat || self.used_str_clone || self.used_str_promote {
            emit_cstr_global(out, "@.err.oom", "archx runtime panic: out of memory\n");
            out.push_str(
                r#"
define private void @archx_oom_fail() cold noreturn nounwind {
entry:
  %c = call i32 (ptr, ...) @printf(ptr @.err.oom)
  call void @exit(i32 101)
  unreachable
}

"#,
            );
        }

        out.push_str("declare i32 @printf(ptr nocapture readonly, ...)\n");
        if self.used_malloc || self.used_region || self.used_str_clone || self.used_str_promote || self.used_str_concat || self.used_bigint {
            out.push_str("declare noalias ptr @malloc(i64) nounwind allocsize(0)\n");
        }
        if self.used_calloc {
            out.push_str("declare noalias ptr @calloc(i64, i64) nounwind allocsize(0, 1)\n");
        }
        if self.used_realloc {
            out.push_str("declare ptr @realloc(ptr, i64) nounwind allocsize(1)\n");
        }
        if self.used_free || self.used_region || self.used_str_drop || self.used_bigint {
            out.push_str("declare void @free(ptr) nounwind\n");
        }
        if self.used_memset {
            out.push_str(
                "declare void @llvm.memset.p0.i64(ptr nocapture writeonly, i8, i64, i1 immarg)\n",
            );
        }
        if self.used_memcpy || self.used_str_clone || self.used_str_promote || self.used_str_concat || self.used_bigint {
            out.push_str(
                "declare void @llvm.memcpy.p0.p0.i64(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i64, i1 immarg)\n",
            );
        }
        if self.used_memmove {
            out.push_str(
                "declare void @llvm.memmove.p0.p0.i64(ptr nocapture writeonly, ptr nocapture readonly, i64, i1 immarg)\n",
            );
        }
        // `smul` is also used directly for allocation-size math, so declare each intrinsic once and
        // only when the module actually references it.
        if self.used_smul_ovf {
            out.push_str("declare { i64, i1 } @llvm.smul.with.overflow.i64(i64, i64) nounwind readnone speculatable\n");
        }
        if self.used_int_overflow_fail || self.used_bigint {
            for intr in ["sadd", "ssub"] {
                let _ = writeln!(
                    out,
                    "declare {{ i64, i1 }} @llvm.{intr}.with.overflow.i64(i64, i64) nounwind readnone speculatable"
                );
            }
            if !self.used_smul_ovf {
                out.push_str("declare { i64, i1 } @llvm.smul.with.overflow.i64(i64, i64) nounwind readnone speculatable\n");
            }
        }
        // memcmp backs every byte-wise string compare/search helper — gate the declare on all of
        // them (previously `str_find`/`startswith`/`endswith` got it only via a str_eq forcing
        // that also dragged in the str_eq *define*, dead).
        if self.used_str_eq || self.used_str_cmp || self.used_str_find || self.used_str_starts_ends {
            out.push_str("declare i32 @memcmp(ptr nocapture, ptr nocapture, i64) nounwind readonly\n");
        }
        if self.used_str_print {
            out.push_str("declare ptr @memchr(ptr nocapture, i32, i64) nounwind readonly\n");
        }
        if self.used_str_print || self.used_putchar {
            out.push_str("declare i32 @putchar(i32)\n");
        }
        // `@exit` backs the panic/abort paths *and* `std.sys`'s `exit`/`abort` intrinsics. The
        // sys runtime's other libc declares live in `runtime_sys.rs`; this one stays here (shared)
        // so it is declared exactly once — a duplicate `declare` is a hard clang error.
        if needs_abort_io || self.module == "std.sys" || self.used_str_from_cstr {
            out.push_str("declare void @exit(i32) cold noreturn nounwind\n");
        }

        // AX-037 (`std.sys`): the process-boundary runtime (`__archx_sys_*`) is emitted only for
        // the module that *is* `std.sys`; see `runtime_sys.rs`. The user program reaches these
        // through the extern `pub fn` declarations the graph driver seeds.
        if self.module == "std.sys" {
            self.emit_sys_runtime(out);
        }
        // AX-038 (`std.fs`): the file-I/O runtime (`__archx_fs_*`), same module-gated pattern.
        if self.module == "std.fs" {
            self.emit_fs_runtime(out);
        }
        // AX-039 (`std.math`): the libm runtime (`__archx_math_*`), same module-gated pattern.
        if self.module == "std.math" {
            self.emit_math_runtime(out);
        }
        // AX-040 (`std.time`): the clock/sleep/strftime runtime (`__archx_time_*`), same pattern.
        if self.module == "std.time" {
            self.emit_time_runtime(out);
        }
        // AX-041 (`std.io`): the standard-stream runtime (`__archx_io_*`), same module-gated pattern.
        if self.module == "std.io" {
            self.emit_io_runtime(out);
        }
        // AX-041 (`print(file=...)`): every user module that redirects print emits its own private
        // `FILE*` write helper, so redirecting to a `std.fs` handle needs no `std.io` import and no
        // cross-object symbol beyond libc `fwrite`.
        if self.used_file_print {
            self.emit_file_print_helper(out);
        }
    }
}
