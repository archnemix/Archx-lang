//! Pythonic conversion runtime: `str` from slices/floats/ints, `int`/`float` from
//! strings, float formatting, padding/`%`-formatting, byte indexing, and `input`.
//! Blocks are emitted in the original source order; the orchestrator is in
//! `runtime_py.rs`.
use super::*;

impl Codegen {
    pub(super) fn emit_pythonic_conv_runtime(&self, out: &mut String) {
        if self.needs_str_from_slice() {
            out.push_str(
                r#"
define private fastcc %ArchxStr @archx_str_from_slice(ptr %src, i64 %len, ptr %reg) {
entry:
  %sso = alloca [16 x i8], align 8
  %z = icmp sle i64 %len, 0
  br i1 %z, label %ret_empty, label %chk_big
ret_empty:
  ret %ArchxStr zeroinitializer
chk_big:
  %big = icmp sgt i64 %len, 2147483647
  br i1 %big, label %oom, label %chk_sso
oom:
  call void @archx_oom_fail()
  unreachable
chk_sso:
  %short = icmp ule i64 %len, 12
  br i1 %short, label %pack_sso, label %build_long
pack_sso:
  store i64 0, ptr %sso, align 8
  %sso8 = getelementptr inbounds i8, ptr %sso, i64 8
  store i64 0, ptr %sso8, align 8
  %len32 = trunc i64 %len to i32
  store i32 %len32, ptr %sso, align 8
  %sso4 = getelementptr inbounds i8, ptr %sso, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso4, ptr nonnull align 1 %src, i64 %len, i1 false)
  %sw0 = load i64, ptr %sso, align 8
  %sw1 = load i64, ptr %sso8, align 8
  %ss0 = insertvalue %ArchxStr poison, i64 %sw0, 0
  %ss1 = insertvalue %ArchxStr %ss0, i64 %sw1, 1
  ret %ArchxStr %ss1
"#,
            );
            if self.used_region {
                out.push_str(
                    r#"build_long:
  %use_reg = icmp ne ptr %reg, null
  br i1 %use_reg, label %alloc_reg, label %alloc_heap
alloc_reg:
  %rp = call fastcc nonnull align 16 ptr @archx_region_alloc(ptr %reg, i64 %len)
  %rp_i = ptrtoint ptr %rp to i64
  %rp_a = and i64 %rp_i, -4
  %rtagged = or i64 %rp_a, 2
  br label %copy_long
alloc_heap:
  %hp = call noalias align 16 ptr @malloc(i64 %len)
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
  %hp = call noalias align 16 ptr @malloc(i64 %len)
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
                r#"  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst, ptr nonnull align 1 %src, i64 %len, i1 false)
  %pref32 = load i32, ptr %dst, align 16
  %pref64 = zext i32 %pref32 to i64
  %pref_sh = shl nuw i64 %pref64, 32
  %w0_out = or i64 %len, %pref_sh
  %ls0 = insertvalue %ArchxStr poison, i64 %w0_out, 0
  %ls1 = insertvalue %ArchxStr %ls0, i64 %w1_out, 1
  ret %ArchxStr %ls1
}

"#,
            );
        }

        if self.used_print_float || self.used_str_from_float {
            out.push_str(
                r#"
define private fastcc i64 @archx_fmt_float_buf(double %x, ptr %buf) nounwind {
entry:
  ; Python prints the shortest decimal that round-trips back to the same double. Start at 15
  ; significant digits and widen to 16 then 17 until `strtod` agrees again.
  %n15 = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull %buf, ptr @.fmt.g15, double %x)
  %back15 = call double @strtod(ptr nonnull %buf, ptr null)
  %eq15 = fcmp oeq double %back15, %x
  br i1 %eq15, label %done, label %try16
try16:
  %n16 = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull %buf, ptr @.fmt.g16, double %x)
  %back16 = call double @strtod(ptr nonnull %buf, ptr null)
  %eq16 = fcmp oeq double %back16, %x
  br i1 %eq16, label %done, label %try17
try17:
  %n17 = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull %buf, ptr @.fmt.g17, double %x)
  br label %done
done:
  %n32 = phi i32 [ %n15, %entry ], [ %n16, %try16 ], [ %n17, %try17 ]
  %n = sext i32 %n32 to i64
  %pos = icmp sgt i64 %n, 0
  br i1 %pos, label %scan, label %ret_orig
scan:
  %i = phi i64 [ 0, %done ], [ %inext, %scan_step ]
  %cp = getelementptr inbounds i8, ptr %buf, i64 %i
  %ch = load i8, ptr %cp, align 1
  %is_dot = icmp eq i8 %ch, 46
  %is_e = icmp eq i8 %ch, 101
  %is_E = icmp eq i8 %ch, 69
  %is_n = icmp eq i8 %ch, 110
  %is_N = icmp eq i8 %ch, 78
  %is_i = icmp eq i8 %ch, 105
  %is_I = icmp eq i8 %ch, 73
  %o1 = or i1 %is_dot, %is_e
  %o2 = or i1 %o1, %is_E
  %o3 = or i1 %o2, %is_n
  %o4 = or i1 %o3, %is_N
  %o5 = or i1 %o4, %is_i
  %special = or i1 %o5, %is_I
  br i1 %special, label %ret_orig, label %scan_step
scan_step:
  %inext = add nuw nsw i64 %i, 1
  %more = icmp slt i64 %inext, %n
  br i1 %more, label %scan, label %append_dot0
append_dot0:
  %p0 = getelementptr inbounds i8, ptr %buf, i64 %n
  store i8 46, ptr %p0, align 1
  %n1 = add nuw nsw i64 %n, 1
  %p1 = getelementptr inbounds i8, ptr %buf, i64 %n1
  store i8 48, ptr %p1, align 1
  %n2 = add nuw nsw i64 %n, 2
  %p2 = getelementptr inbounds i8, ptr %buf, i64 %n2
  store i8 0, ptr %p2, align 1
  ret i64 %n2
ret_orig:
  ret i64 %n
}

"#,
            );
        }

        if self.used_print_float {
            out.push_str(
                r#"
define private fastcc void @archx_print_float(double %x, i1 %nl) {
entry:
  %buf = alloca [64 x i8], align 8
  %len = call fastcc i64 @archx_fmt_float_buf(double %x, ptr %buf)
  %fmt = select i1 %nl, ptr @.fmt.str, ptr @.fmt.str.elem
  %r = call i32 (ptr, ...) @printf(ptr %fmt, ptr nonnull %buf)
  ret void
}

"#,
            );
        }

        if self.used_str_from_float {
            out.push_str(
                r#"
define private fastcc %ArchxStr @archx_str_from_float(double %x, ptr %reg) {
entry:
  %buf = alloca [64 x i8], align 8
  %len = call fastcc i64 @archx_fmt_float_buf(double %x, ptr %buf)
  %s = call fastcc %ArchxStr @archx_str_from_slice(ptr nonnull %buf, i64 %len, ptr %reg)
  ret %ArchxStr %s
}

"#,
            );
        }

        if self.used_str_from_int {
            emit_cstr_global(out, "@.fmt.i64s", "%lld");
            out.push_str(
                r#"
define private fastcc %ArchxStr @archx_str_from_int(i64 %n, ptr %reg) {
entry:
  %buf = alloca [32 x i8], align 8
  %n32 = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull %buf, ptr @.fmt.i64s, i64 %n)
  %len = sext i32 %n32 to i64
  %s = call fastcc %ArchxStr @archx_str_from_slice(ptr nonnull %buf, i64 %len, ptr %reg)
  ret %ArchxStr %s
}

"#,
            );
        }

        if self.used_int_to_base_raw {
            out.push_str(
                r#"
; `hex`/`oct`/`bin` digits only (no `0x` prefix), as Python's format specs require.
define private fastcc %ArchxStr @archx_int_to_base_raw(i64 %n, i32 %base, i1 %upper, ptr %reg) {
entry:
  %buf = alloca [80 x i8], align 8
  %end = getelementptr inbounds i8, ptr %buf, i64 80
  %neg = icmp slt i64 %n, 0
  ; Plain `sub`, never `sub nsw`: the digit loop consumes the magnitude as *unsigned* (`urem`), and
  ; the bits of `0 - i64::MIN` are exactly 2^63, which is the magnitude `hex`/`oct`/`bin` must render
  ; for that one input. With `nsw` this instruction would be poison for exactly that value, and the
  ; optimiser could then treat the sign branch as impossible.
  %mag0 = sub i64 0, %n
  %mag = select i1 %neg, i64 %mag0, i64 %n
  %zerocase = icmp eq i64 %mag, 0
  br i1 %zerocase, label %zero, label %loop
zero:
  %zd = getelementptr inbounds i8, ptr %buf, i64 79
  store i8 48, ptr %zd, align 1
  br label %sign
loop:
  %p = phi ptr [ %end, %entry ], [ %pnext, %step ]
  %v = phi i64 [ %mag, %entry ], [ %vnext, %step ]
  %b64 = sext i32 %base to i64
  %rem = urem i64 %v, %b64
  ; `dec` picks the digit form and `alpha` picks the letter case; both are needed, so the first
  ; select must not be folded into one comparison (the earlier version tested only the base).
  %dec = icmp ult i64 %rem, 10
  %digit0 = add i64 %rem, 48
  %lower_a = add i64 %rem, 87
  %upper_a = add i64 %rem, 55
  %alpha = select i1 %upper, i64 %upper_a, i64 %lower_a
  %dig = select i1 %dec, i64 %digit0, i64 %alpha
  %d8 = trunc i64 %dig to i8
  %pnext = getelementptr inbounds i8, ptr %p, i64 -1
  store i8 %d8, ptr %pnext, align 1
  %vnext = udiv i64 %v, %b64
  %done = icmp eq i64 %vnext, 0
  br i1 %done, label %sign, label %step
step:
  br label %loop
sign:
  %start = phi ptr [ %zd, %zero ], [ %pnext, %loop ]
  %psign = getelementptr inbounds i8, ptr %start, i64 -1
  store i8 45, ptr %psign, align 1
  %pstart = select i1 %neg, ptr %psign, ptr %start
  %lenp = ptrtoint ptr %end to i64
  %leni = ptrtoint ptr %pstart to i64
  %len = sub i64 %lenp, %leni
  %res = call fastcc %ArchxStr @archx_str_from_slice(ptr nonnull %pstart, i64 %len, ptr %reg)
  ret %ArchxStr %res
}

"#,
            );
        }

        if self.used_str_percent_suffix {
            emit_cstr_global(out, "@.fmt.pctsign", "%");
            out.push_str(
                r#"
define private fastcc %ArchxStr @archx_str_percent_suffix(ptr %reg) {
entry:
  %s = call fastcc %ArchxStr @archx_str_from_slice(ptr nonnull @.fmt.pctsign, i64 1, ptr null)
  ret %ArchxStr %s
}

"#,
            );
        }

        if self.used_str_pad {
            out.push_str(
                r#"
; Left- or right-pad `s` to `width` bytes using `fill`.
define private fastcc %ArchxStr @archx_str_pad(%ArchxStr %s, i64 %width, i8 %fill, i64 %align, ptr %reg) {
entry:
  %sbuf = alloca [12 x i8], align 4
  %w0 = extractvalue %ArchxStr %s, 0
  %w1 = extractvalue %ArchxStr %s, 1
  %len = and i64 %w0, 4294967295
  %room = sub nsw i64 %width, %len
  %fits = icmp sle i64 %room, 0
  br i1 %fits, label %ret_raw, label %build
ret_raw:
  ret %ArchxStr %s
build:
  %short = icmp ule i64 %len, 12
  br i1 %short, label %mat_short, label %mat_long
mat_short:
  %p4 = lshr i64 %w0, 32
  %p4_32 = trunc i64 %p4 to i32
  store i32 %p4_32, ptr %sbuf, align 4
  %sbuf4 = getelementptr inbounds i8, ptr %sbuf, i64 4
  store i64 %w1, ptr %sbuf4, align 4
  br label %mat_done
mat_long:
  %raw = and i64 %w1, -4
  %lptr = inttoptr i64 %raw to ptr
  br label %mat_done
mat_done:
  %sptr = phi ptr [ %sbuf, %mat_short ], [ %lptr, %mat_long ]
  ; Allocate the padded buffer, then copy the fill in on the correct side.
  %tot = add nuw nsw i64 %width, 1
  %buf = call ptr @malloc(i64 %tot)
  %isnull = icmp eq ptr %buf, null
  br i1 %isnull, label %oom, label %fill_left
oom:
  call void @archx_oom_fail()
  unreachable
fill_left:
  ; `align == 0` means left-align (content first, fill after).
  %lalign = icmp eq i64 %align, 0
  br i1 %lalign, label %pad_right, label %pad_left
pad_right:
  call void @llvm.memcpy.p0.p0.i64(ptr align 1 %buf, ptr align 1 %sptr, i64 %len, i1 false)
  %rbase = getelementptr inbounds i8, ptr %buf, i64 %len
  call void @llvm.memset.p0.i64(ptr align 1 %rbase, i8 %fill, i64 %room, i1 false)
  br label %done
pad_left:
  call void @llvm.memset.p0.i64(ptr align 1 %buf, i8 %fill, i64 %room, i1 false)
  %lbase = getelementptr inbounds i8, ptr %buf, i64 %room
  call void @llvm.memcpy.p0.p0.i64(ptr align 1 %lbase, ptr align 1 %sptr, i64 %len, i1 false)
  br label %done
done:
  %res = call fastcc %ArchxStr @archx_str_from_slice(ptr nonnull %buf, i64 %width, ptr %reg)
  call void @free(ptr %buf)
  ret %ArchxStr %res
}

"#,
            );
        }

        if self.used_sprintf_fmt {
            for (label, spec) in [
                ("f", "%.*f"),
                ("F", "%.*f"),
                ("e", "%.*e"),
                ("E", "%.*E"),
                ("g", "%.*g"),
                ("G", "%.*G"),
                ("pct", "%.*f"),
            ] {
                emit_cstr_global(out, &format!("@.fmt.spec.{label}"), spec);
            }
            // `printf` needs a variadic declaration for these (not `sprintf`), because the
            // precision is passed as an `int` argument rather than baked into the format.
            out.push_str(
                r#"
define private fastcc %ArchxStr @archx_str_from_float_fmt(double %x, ptr %fmt, i64 %prec, ptr %reg) {
entry:
  %buf = alloca [512 x i8], align 8
  %prec32 = trunc i64 %prec to i32
  %n = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull %buf, ptr nonnull %fmt, i32 %prec32, double %x)
  %len = sext i32 %n to i64
  %s = call fastcc %ArchxStr @archx_str_from_slice(ptr nonnull %buf, i64 %len, ptr %reg)
  ret %ArchxStr %s
}

"#,
            );
        }

        if self.used_str_byte_at {
            out.push_str(
                r#"
define private fastcc %ArchxStr @archx_str_byte_at(%ArchxStr %s, i64 %idx) {
entry:
  %tmp = alloca [12 x i8], align 4
  %w0 = extractvalue %ArchxStr %s, 0
  %len = and i64 %w0, 4294967295
  ; AX-028: a runtime-computed negative index wraps like a constant one (CPython parity);
  ; the compat code-point unit lives in @archx_str_cp_at, this helper stays byte-unit.
  %neg = icmp slt i64 %idx, 0
  %adj = add i64 %idx, %len
  %ei = select i1 %neg, i64 %adj, i64 %idx
  %oob = icmp uge i64 %ei, %len
  br i1 %oob, label %fail, label %ok
fail:
  call void @archx_bounds_fail(i64 %idx, i64 %len)
  unreachable
ok:
  %w1 = extractvalue %ArchxStr %s, 1
  %short = icmp ule i64 %len, 12
  br i1 %short, label %mat_short, label %mat_long
mat_short:
  %p4 = lshr i64 %w0, 32
  %p4_32 = trunc i64 %p4 to i32
  store i32 %p4_32, ptr %tmp, align 4
  %tmp4 = getelementptr inbounds i8, ptr %tmp, i64 4
  store i64 %w1, ptr %tmp4, align 4
  br label %load_b
mat_long:
  %raw = and i64 %w1, -4
  %lptr = inttoptr i64 %raw to ptr
  br label %load_b
load_b:
  %base = phi ptr [ %tmp, %mat_short ], [ %lptr, %mat_long ]
  %bp = getelementptr inbounds i8, ptr %base, i64 %ei
  %b8 = load i8, ptr %bp, align 1
  %b64 = zext i8 %b8 to i64
  %sh = shl nuw i64 %b64, 32
  %rw0 = or i64 %sh, 1
  %rs0 = insertvalue %ArchxStr poison, i64 %rw0, 0
  %rs1 = insertvalue %ArchxStr %rs0, i64 0, 1
  ret %ArchxStr %rs1
}

"#,
            );
        }

        if self.used_int_from_str {
            out.push_str(
                r#"
define private fastcc i64 @archx_int_from_str(%ArchxStr %s) {
entry:
  %tmp = alloca [12 x i8], align 4
  %w0 = extractvalue %ArchxStr %s, 0
  %w1 = extractvalue %ArchxStr %s, 1
  %len = and i64 %w0, 4294967295
  %short = icmp ule i64 %len, 12
  br i1 %short, label %mat_s, label %mat_l
mat_s:
  %p4 = lshr i64 %w0, 32
  %p4_32 = trunc i64 %p4 to i32
  store i32 %p4_32, ptr %tmp, align 4
  %t4 = getelementptr inbounds i8, ptr %tmp, i64 4
  store i64 %w1, ptr %t4, align 4
  br label %trim_l_pre
mat_l:
  %raw = and i64 %w1, -4
  %lp = inttoptr i64 %raw to ptr
  br label %trim_l_pre
trim_l_pre:
  %data = phi ptr [ %tmp, %mat_s ], [ %lp, %mat_l ]
  br label %trim_l
trim_l:
  %lo = phi i64 [ 0, %trim_l_pre ], [ %lo_next, %trim_l_ws ]
  %lo_lt = icmp ult i64 %lo, %len
  br i1 %lo_lt, label %trim_l_chk, label %fail
trim_l_chk:
  %lp_c = getelementptr inbounds i8, ptr %data, i64 %lo
  %lc = load i8, ptr %lp_c, align 1
  %ls1 = icmp eq i8 %lc, 32
  %lc_s = sub i8 %lc, 9
  %ls2 = icmp ult i8 %lc_s, 5
  %lws = or i1 %ls1, %ls2
  br i1 %lws, label %trim_l_ws, label %trim_r
trim_l_ws:
  %lo_next = add nuw nsw i64 %lo, 1
  br label %trim_l
trim_r:
  %hi = phi i64 [ %len, %trim_l_chk ], [ %hi_prev, %trim_r_ws ]
  %hi_gt = icmp ugt i64 %hi, %lo
  br i1 %hi_gt, label %trim_r_chk, label %fail
trim_r_chk:
  %hi_prev = sub nuw nsw i64 %hi, 1
  %rp_c = getelementptr inbounds i8, ptr %data, i64 %hi_prev
  %rc = load i8, ptr %rp_c, align 1
  %rs1 = icmp eq i8 %rc, 32
  %rc_s = sub i8 %rc, 9
  %rs2 = icmp ult i8 %rc_s, 5
  %rws = or i1 %rs1, %rs2
  br i1 %rws, label %trim_r_ws, label %chk_sign
trim_r_ws:
  br label %trim_r
chk_sign:
  %fc_p = getelementptr inbounds i8, ptr %data, i64 %lo
  %fc = load i8, ptr %fc_p, align 1
  %is_neg = icmp eq i8 %fc, 45
  %is_pos = icmp eq i8 %fc, 43
  %has_sign = or i1 %is_neg, %is_pos
  %lo_plus1 = add nuw nsw i64 %lo, 1
  %start = select i1 %has_sign, i64 %lo_plus1, i64 %lo
  %non_empty = icmp ult i64 %start, %hi
  br i1 %non_empty, label %loop_pre, label %fail
loop_pre:
  %limit = select i1 %is_neg, i64 -9223372036854775808, i64 9223372036854775807
  br label %loop
loop:
  %idx = phi i64 [ %start, %loop_pre ], [ %idx_next, %loop_next ]
  %acc = phi i64 [ 0, %loop_pre ], [ %acc_next, %loop_next ]
  %has_d = phi i1 [ false, %loop_pre ], [ %has_d_next, %loop_next ]
  %dp = getelementptr inbounds i8, ptr %data, i64 %idx
  %dc = load i8, ptr %dp, align 1
  %is_us = icmp eq i8 %dc, 95
  br i1 %is_us, label %chk_us, label %chk_dig
chk_us:
  %idx_p1 = add nuw nsw i64 %idx, 1
  %not_end = icmp ult i64 %idx_p1, %hi
  %us_ok = and i1 %has_d, %not_end
  br i1 %us_ok, label %us_adv, label %fail
us_adv:
  br label %loop_next
chk_dig:
  %dsub = sub i8 %dc, 48
  %dig_ok = icmp ult i8 %dsub, 10
  br i1 %dig_ok, label %mul_add, label %fail
mul_add:
  %ovf_mul = icmp ugt i64 %acc, 922337203685477580
  br i1 %ovf_mul, label %fail, label %do_add
do_add:
  %m10 = mul nuw i64 %acc, 10
  %d64 = zext i8 %dsub to i64
  %cand = add i64 %m10, %d64
  %ovf_add = icmp ult i64 %cand, %m10
  %ovf_lim = icmp ugt i64 %cand, %limit
  %bad_add = or i1 %ovf_add, %ovf_lim
  br i1 %bad_add, label %fail, label %dig_ok_blk
dig_ok_blk:
  br label %loop_next
loop_next:
  %acc_next = phi i64 [ %acc, %us_adv ], [ %cand, %dig_ok_blk ]
  %has_d_next = phi i1 [ %has_d, %us_adv ], [ true, %dig_ok_blk ]
  %idx_next = add nuw nsw i64 %idx, 1
  %more = icmp ult i64 %idx_next, %hi
  br i1 %more, label %loop, label %finish
finish:
  br i1 %has_d_next, label %ret_val, label %fail
ret_val:
  %neg_acc = sub i64 0, %acc_next
  %res = select i1 %is_neg, i64 %neg_acc, i64 %acc_next
  ret i64 %res
fail:
  call void @archx_parse_fail()
  unreachable
}

"#,
            );
        }

        if self.used_float_from_str {
            out.push_str(
                r#"
define private fastcc double @archx_float_from_str(%ArchxStr %s) {
entry:
  %tmp = alloca [12 x i8], align 4
  %sbuf = alloca [64 x i8], align 8
  %endp = alloca ptr, align 8
  %w0 = extractvalue %ArchxStr %s, 0
  %w1 = extractvalue %ArchxStr %s, 1
  %len = and i64 %w0, 4294967295
  %short = icmp ule i64 %len, 12
  br i1 %short, label %mat_s, label %mat_l
mat_s:
  %p4 = lshr i64 %w0, 32
  %p4_32 = trunc i64 %p4 to i32
  store i32 %p4_32, ptr %tmp, align 4
  %t4 = getelementptr inbounds i8, ptr %tmp, i64 4
  store i64 %w1, ptr %t4, align 4
  br label %trim_l_pre
mat_l:
  %raw = and i64 %w1, -4
  %lp = inttoptr i64 %raw to ptr
  br label %trim_l_pre
trim_l_pre:
  %data = phi ptr [ %tmp, %mat_s ], [ %lp, %mat_l ]
  br label %trim_l
trim_l:
  %lo = phi i64 [ 0, %trim_l_pre ], [ %lo_next, %trim_l_ws ]
  %lo_lt = icmp ult i64 %lo, %len
  br i1 %lo_lt, label %trim_l_chk, label %fail
trim_l_chk:
  %lp_c = getelementptr inbounds i8, ptr %data, i64 %lo
  %lc = load i8, ptr %lp_c, align 1
  %ls1 = icmp eq i8 %lc, 32
  %lc_s = sub i8 %lc, 9
  %ls2 = icmp ult i8 %lc_s, 5
  %lws = or i1 %ls1, %ls2
  br i1 %lws, label %trim_l_ws, label %trim_r
trim_l_ws:
  %lo_next = add nuw nsw i64 %lo, 1
  br label %trim_l
trim_r:
  %hi = phi i64 [ %len, %trim_l_chk ], [ %hi_prev, %trim_r_ws ]
  %hi_gt = icmp ugt i64 %hi, %lo
  br i1 %hi_gt, label %trim_r_chk, label %fail
trim_r_chk:
  %hi_prev = sub nuw nsw i64 %hi, 1
  %rp_c = getelementptr inbounds i8, ptr %data, i64 %hi_prev
  %rc = load i8, ptr %rp_c, align 1
  %rs1 = icmp eq i8 %rc, 32
  %rc_s = sub i8 %rc, 9
  %rs2 = icmp ult i8 %rc_s, 5
  %rws = or i1 %rs1, %rs2
  br i1 %rws, label %trim_r_ws, label %prep_cstr
trim_r_ws:
  br label %trim_r
prep_cstr:
  %tlen = sub nuw nsw i64 %hi, %lo
  %fits_s = icmp ult i64 %tlen, 63
  br i1 %fits_s, label %use_stack, label %use_heap
use_stack:
  br label %copy_clean
use_heap:
  %asz = add nuw nsw i64 %tlen, 1
  %hp = call noalias ptr @malloc(i64 %asz)
  %hn = icmp eq ptr %hp, null
  br i1 %hn, label %oom, label %copy_clean
oom:
  call void @archx_oom_fail()
  unreachable
copy_clean:
  %cbuf = phi ptr [ %sbuf, %use_stack ], [ %hp, %use_heap ]
  %on_heap = phi i1 [ false, %use_stack ], [ true, %use_heap ]
  br label %cloop
cloop:
  %si = phi i64 [ %lo, %copy_clean ], [ %si_next, %cloop_step ]
  %di = phi i64 [ 0, %copy_clean ], [ %di_next, %cloop_step ]
  %sp = getelementptr inbounds i8, ptr %data, i64 %si
  %sc = load i8, ptr %sp, align 1
  %is_us = icmp eq i8 %sc, 95
  br i1 %is_us, label %skip_us, label %write_c
skip_us:
  br label %cloop_step
write_c:
  %dp = getelementptr inbounds i8, ptr %cbuf, i64 %di
  store i8 %sc, ptr %dp, align 1
  %di_inc = add nuw nsw i64 %di, 1
  br label %cloop_step
cloop_step:
  %di_next = phi i64 [ %di, %skip_us ], [ %di_inc, %write_c ]
  %si_next = add nuw nsw i64 %si, 1
  %cmore = icmp ult i64 %si_next, %hi
  br i1 %cmore, label %cloop, label %parse_d
parse_d:
  %nulp = getelementptr inbounds i8, ptr %cbuf, i64 %di_next
  store i8 0, ptr %nulp, align 1
  %val = call double @strtod(ptr nonnull %cbuf, ptr nonnull %endp)
  %ep = load ptr, ptr %endp, align 8
  %empty_p = icmp eq ptr %ep, %cbuf
  %end_ch = load i8, ptr %ep, align 1
  %not_nul = icmp ne i8 %end_ch, 0
  %bad_p = or i1 %empty_p, %not_nul
  br i1 %on_heap, label %do_free, label %chk_ok
do_free:
  call void @free(ptr %cbuf)
  br label %chk_ok
chk_ok:
  br i1 %bad_p, label %fail, label %done
done:
  ret double %val
fail:
  call void @archx_parse_fail()
  unreachable
}

"#,
            );
        }

        if self.used_input {
            out.push_str(
                r#"
define private fastcc %ArchxStr @archx_input(%ArchxStr %prompt, i1 %has_prompt, ptr %reg) {
entry:
  %sbuf = alloca [64 x i8], align 8
  br i1 %has_prompt, label %do_prompt, label %do_flush
do_prompt:
  call fastcc void @archx_str_print(%ArchxStr %prompt, i1 false)
  br label %do_flush
do_flush:
  %fl = call i32 @fflush(ptr null)
  br label %read_loop
read_loop:
  %buf = phi ptr [ %sbuf, %do_flush ], [ %buf_next, %store_ch ]
  %cap = phi i64 [ 64, %do_flush ], [ %cap_next, %store_ch ]
  %len = phi i64 [ 0, %do_flush ], [ %len_next, %store_ch ]
  %heap = phi i1 [ false, %do_flush ], [ %heap_next, %store_ch ]
  %ch = call i32 @getchar()
  %is_eof = icmp eq i32 %ch, -1
  %is_nl = icmp eq i32 %ch, 10
  %stop = or i1 %is_eof, %is_nl
  br i1 %stop, label %strip_cr, label %chk_cap
chk_cap:
  %full = icmp sge i64 %len, %cap
  br i1 %full, label %grow, label %no_grow
no_grow:
  br label %store_ch
grow:
  %big = icmp sge i64 %cap, 1073741824
  br i1 %big, label %oom, label %do_grow
oom:
  call void @archx_oom_fail()
  unreachable
do_grow:
  %ncap = shl nuw nsw i64 %cap, 1
  br i1 %heap, label %grow_realloc, label %grow_malloc
grow_malloc:
  %mp = call noalias ptr @malloc(i64 %ncap)
  %mn = icmp eq ptr %mp, null
  br i1 %mn, label %oom, label %copy_stack
copy_stack:
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %mp, ptr nonnull align 8 %sbuf, i64 %len, i1 false)
  br label %store_ch
grow_realloc:
  %rp = call ptr @realloc(ptr %buf, i64 %ncap)
  %rn = icmp eq ptr %rp, null
  br i1 %rn, label %oom, label %store_ch
store_ch:
  %buf_next = phi ptr [ %buf, %no_grow ], [ %mp, %copy_stack ], [ %rp, %grow_realloc ]
  %cap_next = phi i64 [ %cap, %no_grow ], [ %ncap, %copy_stack ], [ %ncap, %grow_realloc ]
  %heap_next = phi i1 [ %heap, %no_grow ], [ true, %copy_stack ], [ true, %grow_realloc ]
  %ch8 = trunc i32 %ch to i8
  %wp = getelementptr inbounds i8, ptr %buf_next, i64 %len
  store i8 %ch8, ptr %wp, align 1
  %len_next = add nuw nsw i64 %len, 1
  br label %read_loop
strip_cr:
  %has_len = icmp sgt i64 %len, 0
  br i1 %has_len, label %chk_cr, label %finish
chk_cr:
  %lm1 = sub nuw nsw i64 %len, 1
  %lp = getelementptr inbounds i8, ptr %buf, i64 %lm1
  %last = load i8, ptr %lp, align 1
  %is_cr = icmp eq i8 %last, 13
  %flen = select i1 %is_cr, i64 %lm1, i64 %len
  br label %finish
finish:
  %out_len = phi i64 [ 0, %strip_cr ], [ %flen, %chk_cr ]
  %res = call fastcc %ArchxStr @archx_str_from_slice(ptr nonnull %buf, i64 %out_len, ptr %reg)
  br i1 %heap, label %free_tmp, label %done
free_tmp:
  call void @free(ptr %buf)
  br label %done
done:
  ret %ArchxStr %res
}

"#,
            );
        }

    }
}
