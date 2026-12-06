//! On-demand LLVM IR runtime helper emission (`@archx_region_*`, `@archx_str_*`, panic handlers)
//! and external `libc` / LLVM intrinsic declarations.

use super::*;

impl Codegen {
    // ---------------- Runtime Helpers & Externs ------------------------------

    pub(super) fn emit_runtime_helpers(&self, out: &mut String) {
        let needs_abort_io = self.used_bounds_fail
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
  %tot = add nuw nsw i64 %body_sz, 16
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
  %a1 = add nuw nsw i64 %sz, 15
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
  %rem = sub nuw nsw i64 %len, 4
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
  %q1 = call i32 @putchar(i32 39)
  call fastcc void @archx_str_print(%ArchxStr %s, i1 false)
  %q2 = call i32 @putchar(i32 39)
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
  %bnext = add nuw nsw i64 %bi, 1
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
  %tot = add nuw nsw i64 %alen, %blen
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
  %pref_sh = shl nuw i64 %pref64, 32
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
        if self.used_str_eq || self.used_str_cmp {
            out.push_str("declare i32 @memcmp(ptr nocapture, ptr nocapture, i64) nounwind readonly\n");
        }
        if self.used_str_print {
            out.push_str("declare ptr @memchr(ptr nocapture, i32, i64) nounwind readonly\n");
        }
        if self.used_str_print || self.used_putchar {
            out.push_str("declare i32 @putchar(i32)\n");
        }
        if needs_abort_io {
            out.push_str("declare void @exit(i32) cold noreturn nounwind\n");
        }

        // AX-037 (`std.sys`): libc declares the sys runtime needs, emitted only alongside its
        // definitions so no other module carries dead declarations.
        if self.module == "std.sys" {
            out.push_str("declare i64 @strlen(ptr nocapture) nounwind readonly\n");
            out.push_str("declare ptr @getenv(ptr nocapture) nounwind\n");
            out.push_str("declare i32 @setenv(ptr nocapture, ptr nocapture, i32) nounwind\n");
            out.push_str("declare i32 @unsetenv(ptr nocapture) nounwind\n");
            // The abort/exit paths and env copies use these.
            out.push_str("declare void @exit(i32) cold noreturn nounwind\n");
        }

        // AX-037 (`std.sys`): the process-boundary runtime. Only the module that *is* `std.sys`
        // carries these definitions — the user program reaches them through the extern `pub fn`
        // declarations the graph driver seeds, exactly like any other cross-module call.
        if self.module == "std.sys" {
            self.emit_sys_runtime(out);
        }
    }

    /// AX-037: emits the `__archx_sys_*` intrinsics that back `stdlib/sys.archx.lang`.
    ///
    /// Everything that touches the C process boundary lives here, in raw LLVM IR, so the Archx
    /// module stays a thin, readable wrapper: the C `argc`/`argv` pair captured by the root's
    /// generated `main`, the environment via libc `getenv`/`setenv`/`unsetenv`, and process exit.
    /// Building argv strings and destructuring `ArchxStr` here keeps the packed-string layout in
    /// one place (the compiler) instead of re-deriving it in source.
    fn emit_sys_runtime(&self, out: &mut String) {
        // Process state: the argv vector and its length, captured once at startup.
        out.push_str(
            r#"@__archx_sys_argc = global i64 0
@__archx_sys_argv = global ptr null

"#,
        );

        // Called first from the root's generated `main`, before any module init or user code.
        // `argv` is `char**`; both words are widened to the Archx `int`/`ptr` model.
        out.push_str(
            r#"define fastcc void @__archx_sys_init(i64 %argc, ptr %argv) {
entry:
  store i64 %argc, ptr @__archx_sys_argc, align 8
  store ptr %argv, ptr @__archx_sys_argv, align 8
  ret void
}

define fastcc i64 @__archx_sys_argc() {
entry:
  %n = load i64, ptr @__archx_sys_argc, align 8
  ret i64 %n
}

"#,
        );

        // Build an owned ArchxStr from raw argument bytes (SSO for <= 12 bytes, else heap).
        out.push_str(
            r#"define fastcc %ArchxStr @__archx_sys_arg_str(i64 %i) {
entry:
  %base = load ptr, ptr @__archx_sys_argv, align 8
  %slot = getelementptr inbounds ptr, ptr %base, i64 %i
  %raw = load ptr, ptr %slot, align 8
  %len = call i64 @strlen(ptr %raw)
  %s = call fastcc %ArchxStr @archx_str_from_slice(ptr %raw, i64 %len, ptr null)
  ret %ArchxStr %s
}

"#,
        );

        // The whole command line as a fresh `list[str]`, built here so the Archx wrapper is a
        // one-line intrinsic call (and so the packed-string + vector growth idioms stay in the
        // compiler). Element type is ArchxStr (16 bytes), matching the list ABI `{len,cap,ptr}`.
        out.push_str(
            r#"define fastcc %ArchxVec @__archx_sys_argv_list() {
entry:
  %n = load i64, ptr @__archx_sys_argc, align 8
  %base = load ptr, ptr @__archx_sys_argv, align 8
  br label %loop
loop:
  %i = phi i64 [ 0, %entry ], [ %inext, %store ]
  %vptr = phi ptr [ null, %entry ], [ %vptr_next, %store ]
  %vlen = phi i64 [ 0, %entry ], [ %vlen_next, %store ]
  %vcap = phi i64 [ 0, %entry ], [ %vcap_next, %store ]
  %more = icmp ult i64 %i, %n
  br i1 %more, label %emit, label %done
emit:
  %slot = getelementptr inbounds ptr, ptr %base, i64 %i
  %raw = load ptr, ptr %slot, align 8
  %alen = call i64 @strlen(ptr %raw)
  %elem = call fastcc %ArchxStr @archx_str_from_slice(ptr %raw, i64 %alen, ptr null)
  %full = icmp sge i64 %vlen, %vcap
  br i1 %full, label %grow, label %store
grow:
  %zc = icmp eq i64 %vcap, 0
  %dc = shl i64 %vcap, 1
  %ncap = select i1 %zc, i64 4, i64 %dc
  %bytes = shl i64 %ncap, 4
  %was_null = icmp eq ptr %vptr, null
  br i1 %was_null, label %gmalloc, label %grealloc
gmalloc:
  %mp = call noalias align 16 ptr @malloc(i64 %bytes)
  %mn = icmp eq ptr %mp, null
  br i1 %mn, label %oom, label %store
grealloc:
  %rp = call align 16 ptr @realloc(ptr %vptr, i64 %bytes)
  %rn = icmp eq ptr %rp, null
  br i1 %rn, label %oom, label %store
oom:
  call void @archx_oom_fail()
  unreachable
store:
  %vptr_next = phi ptr [ %vptr, %emit ], [ %mp, %gmalloc ], [ %rp, %grealloc ]
  %vcap_next = phi i64 [ %vcap, %emit ], [ %ncap, %gmalloc ], [ %ncap, %grealloc ]
  %ep = getelementptr inbounds %ArchxStr, ptr %vptr_next, i64 %vlen
  store %ArchxStr %elem, ptr %ep, align 8
  %vlen_next = add nuw nsw i64 %vlen, 1
  %inext = add nuw nsw i64 %i, 1
  br label %loop
done:
  %r0 = insertvalue %ArchxVec undef, i64 %vlen, 0
  %r1 = insertvalue %ArchxVec %r0, i64 %vcap, 1
  %r2 = insertvalue %ArchxVec %r1, ptr %vptr, 2
  ret %ArchxVec %r2
}

"#,
        );

        // Destructure a packed ArchxStr into (data ptr, len). Short strings are materialised into
        // a 12-byte alloca (the copy escapes only into the immediately-following libc call, whose
        // contract is not to retain the pointer), long strings expose their heap data pointer.
        out.push_str(
            r#"define fastcc { ptr, i64 } @__archx_sys_str_parts(%ArchxStr %s) {
entry:
  %tmp = alloca [12 x i8], align 4
  %w0 = extractvalue %ArchxStr %s, 0
  %w1 = extractvalue %ArchxStr %s, 1
  %len = and i64 %w0, 4294967295
  %short = icmp ule i64 %len, 12
  br i1 %short, label %mat_s, label %mat_l
mat_s:
  %p4 = lshr i64 %w0, 32
  %p32 = trunc i64 %p4 to i32
  store i32 %p32, ptr %tmp, align 4
  %t4 = getelementptr inbounds i8, ptr %tmp, i64 4
  store i64 %w1, ptr %t4, align 4
  br label %done
mat_l:
  %raw = and i64 %w1, -4
  %lp = inttoptr i64 %raw to ptr
  br label %done
done:
  %data = phi ptr [ %tmp, %mat_s ], [ %lp, %mat_l ]
  %r0 = insertvalue { ptr, i64 } undef, ptr %data, 0
  %r1 = insertvalue { ptr, i64 } %r0, i64 %len, 1
  ret { ptr, i64 } %r1
}

"#,
        );

        // Environment. `getenv` wants a NUL-terminated name; Archx strings are not, so copy into
        // a scratch buffer. A name longer than the buffer is rejected (treated as unset) rather
        // than risk a non-terminated or truncated lookup. `env_get` returns an owned ArchxStr
        // (empty when unset); `env_has` reports presence so callers can tell "unset" from "".
        out.push_str(
            r#"define fastcc %ArchxStr @__archx_sys_env_get(%ArchxStr %name) {
entry:
  %buf = alloca [4096 x i8], align 1
  %parts = call fastcc { ptr, i64 } @__archx_sys_str_parts(%ArchxStr %name)
  %np = extractvalue { ptr, i64 } %parts, 0
  %nl = extractvalue { ptr, i64 } %parts, 1
  %fits = icmp ult i64 %nl, 4096
  br i1 %fits, label %copy, label %empty
copy:
  call void @llvm.memcpy.p0.p0.i64(ptr %buf, ptr %np, i64 %nl, i1 false)
  %nul = getelementptr inbounds i8, ptr %buf, i64 %nl
  store i8 0, ptr %nul, align 1
  %v = call ptr @getenv(ptr %buf)
  %isnull = icmp eq ptr %v, null
  br i1 %isnull, label %empty, label %have
have:
  %vlen = call i64 @strlen(ptr %v)
  %s = call fastcc %ArchxStr @archx_str_from_slice(ptr %v, i64 %vlen, ptr null)
  ret %ArchxStr %s
empty:
  %e = call fastcc %ArchxStr @archx_str_from_slice(ptr %buf, i64 0, ptr null)
  ret %ArchxStr %e
}

define fastcc i64 @__archx_sys_env_has(%ArchxStr %name) {
entry:
  %buf = alloca [4096 x i8], align 1
  %parts = call fastcc { ptr, i64 } @__archx_sys_str_parts(%ArchxStr %name)
  %np = extractvalue { ptr, i64 } %parts, 0
  %nl = extractvalue { ptr, i64 } %parts, 1
  %fits = icmp ult i64 %nl, 4096
  br i1 %fits, label %copy, label %no
copy:
  call void @llvm.memcpy.p0.p0.i64(ptr %buf, ptr %np, i64 %nl, i1 false)
  %nul = getelementptr inbounds i8, ptr %buf, i64 %nl
  store i8 0, ptr %nul, align 1
  %v = call ptr @getenv(ptr %buf)
  %isnull = icmp eq ptr %v, null
  %r = select i1 %isnull, i64 0, i64 1
  ret i64 %r
no:
  ret i64 0
}

"#,
        );

        // set/unset. Both names and values are copied into NUL-terminated scratch buffers.
        // `%overwrite` is passed straight through to libc `setenv`.
        out.push_str(
            r#"define fastcc i64 @__archx_sys_env_set(%ArchxStr %name, %ArchxStr %value, i1 %overwrite) {
entry:
  %nbuf = alloca [4096 x i8], align 1
  %vbuf = alloca [8192 x i8], align 1
  %nparts = call fastcc { ptr, i64 } @__archx_sys_str_parts(%ArchxStr %name)
  %np = extractvalue { ptr, i64 } %nparts, 0
  %nl = extractvalue { ptr, i64 } %nparts, 1
  %vparts = call fastcc { ptr, i64 } @__archx_sys_str_parts(%ArchxStr %value)
  %vp = extractvalue { ptr, i64 } %vparts, 0
  %vl = extractvalue { ptr, i64 } %vparts, 1
  %nok = icmp ult i64 %nl, 4096
  %vok = icmp ult i64 %vl, 8192
  %ok = and i1 %nok, %vok
  br i1 %ok, label %copy, label %fail
copy:
  call void @llvm.memcpy.p0.p0.i64(ptr %nbuf, ptr %np, i64 %nl, i1 false)
  %nnul = getelementptr inbounds i8, ptr %nbuf, i64 %nl
  store i8 0, ptr %nnul, align 1
  call void @llvm.memcpy.p0.p0.i64(ptr %vbuf, ptr %vp, i64 %vl, i1 false)
  %vnul = getelementptr inbounds i8, ptr %vbuf, i64 %vl
  store i8 0, ptr %vnul, align 1
  %o32 = zext i1 %overwrite to i32
  %rc = call i32 @setenv(ptr %nbuf, ptr %vbuf, i32 %o32)
  %rc64 = sext i32 %rc to i64
  ret i64 %rc64
fail:
  ret i64 -1
}

define fastcc i64 @__archx_sys_env_unset(%ArchxStr %name) {
entry:
  %nbuf = alloca [4096 x i8], align 1
  %nparts = call fastcc { ptr, i64 } @__archx_sys_str_parts(%ArchxStr %name)
  %np = extractvalue { ptr, i64 } %nparts, 0
  %nl = extractvalue { ptr, i64 } %nparts, 1
  %nok = icmp ult i64 %nl, 4096
  br i1 %nok, label %copy, label %fail
copy:
  call void @llvm.memcpy.p0.p0.i64(ptr %nbuf, ptr %np, i64 %nl, i1 false)
  %nnul = getelementptr inbounds i8, ptr %nbuf, i64 %nl
  store i8 0, ptr %nnul, align 1
  %rc = call i32 @unsetenv(ptr %nbuf)
  %rc64 = sext i32 %rc to i64
  ret i64 %rc64
fail:
  ret i64 -1
}

"#,
        );

        // Process exit. `exit` runs atexit handlers and flushes stdio; `abort` does not. The abort
        // code is 134 (128 + SIGABRT) so a shell sees the conventional signal-derived status.
        out.push_str(
            r#"define fastcc void @__archx_sys_exit(i64 %code) {
entry:
  %c32 = trunc i64 %code to i32
  call void @exit(i32 %c32)
  unreachable
}

define fastcc void @__archx_sys_abort() {
entry:
  call void @exit(i32 134)
  unreachable
}

"#,
        );

        // Platform, chosen by the *compiler's* cfg so a cross-compiled module reports its target
        // consistently. Emitted as a global constant the wrapper reads.
        let platform = if cfg!(target_os = "windows") {
            "windows"
        } else if cfg!(target_os = "macos") {
            "macos"
        } else if cfg!(target_os = "linux") {
            "linux"
        } else {
            "unknown"
        };
        let plen = platform.len();
        out.push_str(&format!(
            "@__archx_sys_platform_bytes = private constant [{plen} x i8] c\"{platform}\"\n\n"
        ));
        out.push_str(
            r#"define fastcc %ArchxStr @__archx_sys_platform() {
entry:
  %s = call fastcc %ArchxStr @archx_str_from_slice(ptr @__archx_sys_platform_bytes, i64 "#,
        );
        out.push_str(&format!("{plen}"));
        out.push_str(
            r#", ptr null)
  ret %ArchxStr %s
}

"#,
        );
    }
}
