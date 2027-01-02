//! Pythonic string-method runtime: `strip`, case mapping, `startswith`/`endswith`,
//! `find`, `repeat`, `replace`, and both `split` forms. Blocks are emitted in the
//! original source order; the orchestrator is in `runtime_py.rs`.
use super::*;

impl Codegen {
    pub(super) fn emit_pythonic_str_method_runtime(&self, out: &mut String) {
        if self.used_str_strip {
            out.push_str(
                r#"
define private fastcc %ArchxStr @archx_str_strip(%ArchxStr %s, ptr %reg) {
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
  br i1 %lo_lt, label %trim_l_chk, label %ret_empty
trim_l_chk:
  %lp_c = getelementptr inbounds i8, ptr %data, i64 %lo
  %lc = load i8, ptr %lp_c, align 1
  %ls1 = icmp eq i8 %lc, 32
  %lc_s = sub i8 %lc, 9
  %ls2 = icmp ult i8 %lc_s, 5
  %lws = or i1 %ls1, %ls2
  br i1 %lws, label %trim_l_ws, label %trim_r
trim_l_ws:
  %lo_next = add nuw nsw i64 %lo, 1 ; archx.proof kind=range value=%lo_next site=runtime detail=trim loop bounds keep 0 <= lo <= hi <= string length <= 2^32-1; +/-1 and hi-lo fit i64
  br label %trim_l
trim_r:
  %hi = phi i64 [ %len, %trim_l_chk ], [ %hi_prev, %trim_r_ws ]
  %hi_gt = icmp ugt i64 %hi, %lo
  br i1 %hi_gt, label %trim_r_chk, label %ret_empty
trim_r_chk:
  %hi_prev = sub nuw nsw i64 %hi, 1 ; archx.proof kind=range value=%hi_prev site=runtime detail=trim loop bounds keep 0 <= lo <= hi <= string length <= 2^32-1; +/-1 and hi-lo fit i64
  %rp_c = getelementptr inbounds i8, ptr %data, i64 %hi_prev
  %rc = load i8, ptr %rp_c, align 1
  %rs1 = icmp eq i8 %rc, 32
  %rc_s = sub i8 %rc, 9
  %rs2 = icmp ult i8 %rc_s, 5
  %rws = or i1 %rs1, %rs2
  br i1 %rws, label %trim_r_ws, label %build
trim_r_ws:
  br label %trim_r
build:
  %sp = getelementptr inbounds i8, ptr %data, i64 %lo
  %nlen = sub nuw nsw i64 %hi, %lo ; archx.proof kind=range value=%nlen site=runtime detail=trim loop bounds keep 0 <= lo <= hi <= string length <= 2^32-1; +/-1 and hi-lo fit i64
  %res = call fastcc %ArchxStr @archx_str_from_slice(ptr nonnull %sp, i64 %nlen, ptr %reg)
  ret %ArchxStr %res
ret_empty:
  ret %ArchxStr zeroinitializer
}

"#,
            );
        }

        if self.used_str_strip_chars {
            // `str.strip(chars)` / `lstrip(chars)` / `rstrip(chars)`: remove any code point
            // occurring in `chars` from the selected end(s). UTF-8 is self-synchronising, so
            // comparing the byte sequence of one whole code point at each boundary is equivalent
            // to CPython's code-point membership test. With no `chars` argument (empty string),
            // ASCII whitespace is trimmed, matching the existing `@archx_str_strip` semantics.
            out.push_str(
                r#"
define private fastcc i64 @archx_str_strip_chars_cplen(ptr %p) nounwind {
entry:
  %b = load i8, ptr %p, align 1
  %bu = zext i8 %b to i64
  %is1 = icmp ult i64 %bu, 128
  br i1 %is1, label %r1, label %c2
c2:
  %is2 = icmp ult i64 %bu, 224
  br i1 %is2, label %r2, label %c3
c3:
  %is3 = icmp ult i64 %bu, 240
  br i1 %is3, label %r3, label %r4
r1:
  ret i64 1
r2:
  ret i64 2
r3:
  ret i64 3
r4:
  ret i64 4
}

define private fastcc i1 @archx_str_strip_chars_has(ptr %sp, i64 %si, i64 %slen, ptr %cp, i64 %clen) nounwind {
entry:
  %sp_i = getelementptr inbounds i8, ptr %sp, i64 %si
  %empty_chars = icmp eq i64 %clen, 0
  br i1 %empty_chars, label %ws, label %cps
ws:
  %wc = load i8, ptr %sp_i, align 1
  %ws1 = icmp eq i8 %wc, 32
  %wcs = sub i8 %wc, 9
  %ws2 = icmp ult i8 %wcs, 5
  %wres = or i1 %ws1, %ws2
  ret i1 %wres
cps:
  %snb = call fastcc i64 @archx_str_strip_chars_cplen(ptr %sp_i)
  %avail = sub i64 %slen, %si
  br label %cloop
cloop:
  %j = phi i64 [ 0, %cps ], [ %j_next, %cnext ]
  %more = icmp ult i64 %j, %clen
  br i1 %more, label %ccheck, label %no
ccheck:
  %cp_j = getelementptr inbounds i8, ptr %cp, i64 %j
  %cnb = call fastcc i64 @archx_str_strip_chars_cplen(ptr %cp_j)
  %fits = icmp ule i64 %cnb, %avail
  br i1 %fits, label %lfits, label %cnext
lfits:
  %same = icmp eq i64 %snb, %cnb
  br i1 %same, label %bcmp, label %cnext
bcmp:
  br label %bloop
bloop:
  %k = phi i64 [ 0, %bcmp ], [ %k_next, %bnext ]
  %done = icmp uge i64 %k, %snb
  br i1 %done, label %yes, label %bcheck
bcheck:
  %ap = getelementptr inbounds i8, ptr %sp_i, i64 %k
  %bp = getelementptr inbounds i8, ptr %cp_j, i64 %k
  %av = load i8, ptr %ap, align 1
  %bv = load i8, ptr %bp, align 1
  %eq = icmp eq i8 %av, %bv
  br i1 %eq, label %bnext, label %cnext
bnext:
  %k_next = add i64 %k, 1
  br label %bloop
cnext:
  %j_next = add i64 %j, %cnb
  br label %cloop
yes:
  ret i1 true
no:
  ret i1 false
}

define private fastcc %ArchxStr @archx_str_strip_chars(%ArchxStr %s, %ArchxStr %chars, i64 %mode, ptr %reg) {
entry:
  %stmp = alloca [16 x i8], align 8
  %ctmp = alloca [16 x i8], align 8
  %sw0 = extractvalue %ArchxStr %s, 0
  %sw1 = extractvalue %ArchxStr %s, 1
  %slen = and i64 %sw0, 4294967295
  %sshort = icmp ule i64 %slen, 12
  br i1 %sshort, label %smat, label %slong
smat:
  store i64 %sw0, ptr %stmp, align 8
  %st8 = getelementptr inbounds i8, ptr %stmp, i64 8
  store i64 %sw1, ptr %st8, align 8
  %sb0 = getelementptr inbounds i8, ptr %stmp, i64 4
  br label %smerged
slong:
  %sraw = and i64 %sw1, -4
  %sb1 = inttoptr i64 %sraw to ptr
  br label %smerged
smerged:
  %sp = phi ptr [ %sb0, %smat ], [ %sb1, %slong ]
  %cw0 = extractvalue %ArchxStr %chars, 0
  %cw1 = extractvalue %ArchxStr %chars, 1
  %clen = and i64 %cw0, 4294967295
  %cshort = icmp ule i64 %clen, 12
  br i1 %cshort, label %cmat, label %clong
cmat:
  store i64 %cw0, ptr %ctmp, align 8
  %ct8 = getelementptr inbounds i8, ptr %ctmp, i64 8
  store i64 %cw1, ptr %ct8, align 8
  %cb0 = getelementptr inbounds i8, ptr %ctmp, i64 4
  br label %cmerged
clong:
  %craw = and i64 %cw1, -4
  %cb1 = inttoptr i64 %craw to ptr
  br label %cmerged
cmerged:
  %cp = phi ptr [ %cb0, %cmat ], [ %cb1, %clong ]
  br label %trim_l
trim_l:
  %lo = phi i64 [ 0, %cmerged ], [ %lo_next, %trim_l_ws ]
  %lmore = icmp ult i64 %lo, %slen
  br i1 %lmore, label %lcheck_mode, label %ret_empty
lcheck_mode:
  %do_l = icmp ne i64 %mode, 2
  br i1 %do_l, label %lchk, label %lskip
lchk:
  %lhas = call fastcc i1 @archx_str_strip_chars_has(ptr %sp, i64 %lo, i64 %slen, ptr %cp, i64 %clen)
  br i1 %lhas, label %trim_l_ws, label %lskip
lskip:
  br label %trim_r
trim_l_ws:
  %lptr = getelementptr inbounds i8, ptr %sp, i64 %lo
  %lnb = call fastcc i64 @archx_str_strip_chars_cplen(ptr %lptr)
  %lo_next = add i64 %lo, %lnb
  br label %trim_l
trim_r:
  %hi = phi i64 [ %slen, %lskip ], [ %rstart, %trim_r_ws ]
  %rgt = icmp ugt i64 %hi, %lo
  br i1 %rgt, label %rcheck_mode, label %ret_empty
rcheck_mode:
  %do_r = icmp ne i64 %mode, 1
  br i1 %do_r, label %rfind, label %rskip
rfind:
  %hprev = sub i64 %hi, 1
  %rptr = getelementptr inbounds i8, ptr %sp, i64 %hprev
  %rb = load i8, ptr %rptr, align 1
  %rmask = and i8 %rb, -64
  %rcont = icmp eq i8 %rmask, -128
  %rnb = call fastcc i64 @archx_str_strip_chars_cplen(ptr %rptr)
  %rstart = sub i64 %hi, %rnb
  br i1 %rcont, label %trim_r_ws, label %rchk
rchk:
  %rhas = call fastcc i1 @archx_str_strip_chars_has(ptr %sp, i64 %rstart, i64 %slen, ptr %cp, i64 %clen)
  br i1 %rhas, label %trim_r_ws, label %rskip
trim_r_ws:
  br label %trim_r
rskip:
  br label %build
build:
  %sp2 = getelementptr inbounds i8, ptr %sp, i64 %lo
  %nlen = sub i64 %hi, %lo
  %res = call fastcc %ArchxStr @archx_str_from_slice(ptr nonnull %sp2, i64 %nlen, ptr %reg)
  ret %ArchxStr %res
ret_empty:
  ret %ArchxStr zeroinitializer
}

"#,
            );
        }

        if self.used_str_case {
            out.push_str(
                r#"
define private fastcc %ArchxStr @archx_str_case(%ArchxStr %s, i1 %upper, ptr %reg) {
entry:
  %tmp = alloca [12 x i8], align 4
  %sbuf = alloca [64 x i8], align 8
  %w0 = extractvalue %ArchxStr %s, 0
  %w1 = extractvalue %ArchxStr %s, 1
  %len = and i64 %w0, 4294967295
  %z = icmp eq i64 %len, 0
  br i1 %z, label %ret_empty, label %mat
ret_empty:
  ret %ArchxStr zeroinitializer
mat:
  %short = icmp ule i64 %len, 12
  br i1 %short, label %mat_s, label %mat_l
mat_s:
  %p4 = lshr i64 %w0, 32
  %p4_32 = trunc i64 %p4 to i32
  store i32 %p4_32, ptr %tmp, align 4
  %t4 = getelementptr inbounds i8, ptr %tmp, i64 4
  store i64 %w1, ptr %t4, align 4
  br label %alloc_dst
mat_l:
  %raw = and i64 %w1, -4
  %lp = inttoptr i64 %raw to ptr
  br label %alloc_dst
alloc_dst:
  %src = phi ptr [ %tmp, %mat_s ], [ %lp, %mat_l ]
  %fits = icmp ule i64 %len, 64
  br i1 %fits, label %use_stack, label %use_heap
use_stack:
  br label %loop_pre
use_heap:
  %hp = call noalias ptr @malloc(i64 %len)
  %hn = icmp eq ptr %hp, null
  br i1 %hn, label %oom, label %loop_pre
oom:
  call void @archx_oom_fail()
  unreachable
loop_pre:
  %dst = phi ptr [ %sbuf, %use_stack ], [ %hp, %use_heap ]
  %on_heap = phi i1 [ false, %use_stack ], [ true, %use_heap ]
  br label %loop
loop:
  %i = phi i64 [ 0, %loop_pre ], [ %inext, %loop ]
  %sp = getelementptr inbounds i8, ptr %src, i64 %i
  %c = load i8, ptr %sp, align 1
  %lo_s = sub i8 %c, 97
  %is_lo = icmp ult i8 %lo_s, 26
  %hi_s = sub i8 %c, 65
  %is_hi = icmp ult i8 %hi_s, 26
  %to_up = and i1 %upper, %is_lo
  %not_up = xor i1 %upper, true
  %to_lo = and i1 %not_up, %is_hi
  %up_c = sub i8 %c, 32
  %lo_c = add i8 %c, 32
  %c1 = select i1 %to_up, i8 %up_c, i8 %c
  %c2 = select i1 %to_lo, i8 %lo_c, i8 %c1
  %dp = getelementptr inbounds i8, ptr %dst, i64 %i
  store i8 %c2, ptr %dp, align 1
  %inext = add nuw nsw i64 %i, 1 ; archx.proof kind=loop-bound value=%inext site=runtime detail=case-conversion loop index i < string length <= 2^32-1; i + 1 fits i64
  %more = icmp ult i64 %inext, %len
  br i1 %more, label %loop, label %finish
finish:
  %res = call fastcc %ArchxStr @archx_str_from_slice(ptr nonnull %dst, i64 %len, ptr %reg)
  br i1 %on_heap, label %do_free, label %done
do_free:
  call void @free(ptr %dst)
  br label %done
done:
  ret %ArchxStr %res
}

"#,
            );
        }

        if self.used_str_starts_ends {
            // Per-helper (AX-020): a program calling only `startswith` must not drag in
            // `endswith` (or vice versa) — emit by reference, never the pair wholesale.
            emit_referenced_segments(
                out,
                r#"
define private fastcc i1 @archx_str_startswith(%ArchxStr %s, %ArchxStr %pre) nounwind {
entry:
  %atmp = alloca [12 x i8], align 4
  %btmp = alloca [12 x i8], align 4
  %sw0 = extractvalue %ArchxStr %s, 0
  %pw0 = extractvalue %ArchxStr %pre, 0
  %slen = and i64 %sw0, 4294967295
  %plen = and i64 %pw0, 4294967295
  %pz = icmp eq i64 %plen, 0
  br i1 %pz, label %ret_true, label %chk_len
chk_len:
  %too_long = icmp ugt i64 %plen, %slen
  br i1 %too_long, label %ret_false, label %mat_a
mat_a:
  %sw1 = extractvalue %ArchxStr %s, 1
  %sshort = icmp ule i64 %slen, 12
  br i1 %sshort, label %mat_as, label %mat_al
mat_as:
  %sp4 = lshr i64 %sw0, 32
  %sp32 = trunc i64 %sp4 to i32
  store i32 %sp32, ptr %atmp, align 4
  %at4 = getelementptr inbounds i8, ptr %atmp, i64 4
  store i64 %sw1, ptr %at4, align 4
  br label %mat_b
mat_al:
  %sraw = and i64 %sw1, -4
  %slp = inttoptr i64 %sraw to ptr
  br label %mat_b
mat_b:
  %aptr = phi ptr [ %atmp, %mat_as ], [ %slp, %mat_al ]
  %pw1 = extractvalue %ArchxStr %pre, 1
  %pshort = icmp ule i64 %plen, 12
  br i1 %pshort, label %mat_bs, label %mat_bl
mat_bs:
  %pp4 = lshr i64 %pw0, 32
  %pp32 = trunc i64 %pp4 to i32
  store i32 %pp32, ptr %btmp, align 4
  %bt4 = getelementptr inbounds i8, ptr %btmp, i64 4
  store i64 %pw1, ptr %bt4, align 4
  br label %cmp
mat_bl:
  %praw = and i64 %pw1, -4
  %plp = inttoptr i64 %praw to ptr
  br label %cmp
cmp:
  %bptr = phi ptr [ %btmp, %mat_bs ], [ %plp, %mat_bl ]
  %mc = call i32 @memcmp(ptr nonnull %aptr, ptr nonnull %bptr, i64 %plen)
  %eq = icmp eq i32 %mc, 0
  ret i1 %eq
ret_true:
  ret i1 true
ret_false:
  ret i1 false
}

define private fastcc i1 @archx_str_endswith(%ArchxStr %s, %ArchxStr %suf) nounwind {
entry:
  %atmp = alloca [12 x i8], align 4
  %btmp = alloca [12 x i8], align 4
  %sw0 = extractvalue %ArchxStr %s, 0
  %pw0 = extractvalue %ArchxStr %suf, 0
  %slen = and i64 %sw0, 4294967295
  %plen = and i64 %pw0, 4294967295
  %pz = icmp eq i64 %plen, 0
  br i1 %pz, label %ret_true, label %chk_len
chk_len:
  %too_long = icmp ugt i64 %plen, %slen
  br i1 %too_long, label %ret_false, label %mat_a
mat_a:
  %sw1 = extractvalue %ArchxStr %s, 1
  %sshort = icmp ule i64 %slen, 12
  br i1 %sshort, label %mat_as, label %mat_al
mat_as:
  %sp4 = lshr i64 %sw0, 32
  %sp32 = trunc i64 %sp4 to i32
  store i32 %sp32, ptr %atmp, align 4
  %at4 = getelementptr inbounds i8, ptr %atmp, i64 4
  store i64 %sw1, ptr %at4, align 4
  br label %mat_b
mat_al:
  %sraw = and i64 %sw1, -4
  %slp = inttoptr i64 %sraw to ptr
  br label %mat_b
mat_b:
  %aptr = phi ptr [ %atmp, %mat_as ], [ %slp, %mat_al ]
  %pw1 = extractvalue %ArchxStr %suf, 1
  %pshort = icmp ule i64 %plen, 12
  br i1 %pshort, label %mat_bs, label %mat_bl
mat_bs:
  %pp4 = lshr i64 %pw0, 32
  %pp32 = trunc i64 %pp4 to i32
  store i32 %pp32, ptr %btmp, align 4
  %bt4 = getelementptr inbounds i8, ptr %btmp, i64 4
  store i64 %pw1, ptr %bt4, align 4
  br label %cmp
mat_bl:
  %praw = and i64 %pw1, -4
  %plp = inttoptr i64 %praw to ptr
  br label %cmp
cmp:
  %bptr = phi ptr [ %btmp, %mat_bs ], [ %plp, %mat_bl ]
  %off = sub nuw nsw i64 %slen, %plen ; archx.proof kind=range value=%off site=runtime detail=prefix length check proves plen <= slen <= 2^32-1; slen - plen is non-negative and fits i64
  %atail = getelementptr inbounds i8, ptr %aptr, i64 %off
  %mc = call i32 @memcmp(ptr nonnull %atail, ptr nonnull %bptr, i64 %plen)
  %eq = icmp eq i32 %mc, 0
  ret i1 %eq
ret_true:
  ret i1 true
ret_false:
  ret i1 false
}

"#,
                &self.referenced_helpers,
            );
        }

        if self.used_str_find {
            out.push_str(
                r#"
define private fastcc i64 @archx_str_find(%ArchxStr %hay, %ArchxStr %needle) nounwind {
entry:
  %atmp = alloca [12 x i8], align 4
  %btmp = alloca [12 x i8], align 4
  %hw0 = extractvalue %ArchxStr %hay, 0
  %nw0 = extractvalue %ArchxStr %needle, 0
  %hlen = and i64 %hw0, 4294967295
  %nlen = and i64 %nw0, 4294967295
  %nz = icmp eq i64 %nlen, 0
  br i1 %nz, label %ret_zero, label %chk_len
ret_zero:
  ret i64 0
chk_len:
  %too_long = icmp ugt i64 %nlen, %hlen
  br i1 %too_long, label %ret_neg1, label %mat_a
mat_a:
  %hw1 = extractvalue %ArchxStr %hay, 1
  %hshort = icmp ule i64 %hlen, 12
  br i1 %hshort, label %mat_as, label %mat_al
mat_as:
  %hp4 = lshr i64 %hw0, 32
  %hp32 = trunc i64 %hp4 to i32
  store i32 %hp32, ptr %atmp, align 4
  %at4 = getelementptr inbounds i8, ptr %atmp, i64 4
  store i64 %hw1, ptr %at4, align 4
  br label %mat_b
mat_al:
  %hraw = and i64 %hw1, -4
  %hlp = inttoptr i64 %hraw to ptr
  br label %mat_b
mat_b:
  %hptr = phi ptr [ %atmp, %mat_as ], [ %hlp, %mat_al ]
  %nw1 = extractvalue %ArchxStr %needle, 1
  %nshort = icmp ule i64 %nlen, 12
  br i1 %nshort, label %mat_bs, label %mat_bl
mat_bs:
  %np4 = lshr i64 %nw0, 32
  %np32 = trunc i64 %np4 to i32
  store i32 %np32, ptr %btmp, align 4
  %bt4 = getelementptr inbounds i8, ptr %btmp, i64 4
  store i64 %nw1, ptr %bt4, align 4
  br label %loop_pre
mat_bl:
  %nraw = and i64 %nw1, -4
  %nlp = inttoptr i64 %nraw to ptr
  br label %loop_pre
loop_pre:
  %nptr = phi ptr [ %btmp, %mat_bs ], [ %nlp, %mat_bl ]
  %max_i = sub nuw nsw i64 %hlen, %nlen ; archx.proof kind=loop-bound value=%max_i site=runtime detail=length comparison proves nlen <= hlen <= 2^32-1; loop i <= max_i <= 2^32-1 and i + 1 fits i64
  %first_b = load i8, ptr %nptr, align 1
  br label %loop
loop:
  %i = phi i64 [ 0, %loop_pre ], [ %inext, %step ]
  %hp = getelementptr inbounds i8, ptr %hptr, i64 %i
  %hb = load i8, ptr %hp, align 1
  %b_eq = icmp eq i8 %hb, %first_b
  br i1 %b_eq, label %do_mc, label %step
do_mc:
  %mc = call i32 @memcmp(ptr nonnull %hp, ptr nonnull %nptr, i64 %nlen)
  %hit = icmp eq i32 %mc, 0
  br i1 %hit, label %found, label %step
found:
  ret i64 %i
step:
  %inext = add nuw nsw i64 %i, 1 ; archx.proof kind=loop-bound value=%inext site=runtime detail=length comparison proves nlen <= hlen <= 2^32-1; loop i <= max_i <= 2^32-1 and i + 1 fits i64
  %more = icmp ule i64 %inext, %max_i
  br i1 %more, label %loop, label %ret_neg1
ret_neg1:
  ret i64 -1
}

"#,
            );
        }

        if self.used_str_count {
            // Non-overlapping byte-substring count over valid UTF-8. A needle's lead byte never
            // matches a continuation byte, so byte-level memcmp finds exactly the code-point
            // boundaries CPython counts (without needing a code-point index conversion).
            out.push_str(
                r#"
define private fastcc i64 @archx_str_count(%ArchxStr %hay, %ArchxStr %needle) nounwind {
entry:
  %atmp = alloca [12 x i8], align 4
  %btmp = alloca [12 x i8], align 4
  %hw0 = extractvalue %ArchxStr %hay, 0
  %nw0 = extractvalue %ArchxStr %needle, 0
  %hlen = and i64 %hw0, 4294967295
  %nlen = and i64 %nw0, 4294967295
  %nz = icmp eq i64 %nlen, 0
  br i1 %nz, label %ret_empty_count, label %chk_len
ret_empty_count:
  %ec = add i64 %hlen, 1
  ret i64 %ec
chk_len:
  %too_long = icmp ugt i64 %nlen, %hlen
  br i1 %too_long, label %ret_zero, label %mat_a
ret_zero:
  ret i64 0
mat_a:
  %hw1 = extractvalue %ArchxStr %hay, 1
  %hshort = icmp ule i64 %hlen, 12
  br i1 %hshort, label %mat_as, label %mat_al
mat_as:
  %hp4 = lshr i64 %hw0, 32
  %hp32 = trunc i64 %hp4 to i32
  store i32 %hp32, ptr %atmp, align 4
  %at4 = getelementptr inbounds i8, ptr %atmp, i64 4
  store i64 %hw1, ptr %at4, align 4
  br label %mat_b
mat_al:
  %hraw = and i64 %hw1, -4
  %hlp = inttoptr i64 %hraw to ptr
  br label %mat_b
mat_b:
  %hptr = phi ptr [ %atmp, %mat_as ], [ %hlp, %mat_al ]
  %nw1 = extractvalue %ArchxStr %needle, 1
  %nshort = icmp ule i64 %nlen, 12
  br i1 %nshort, label %mat_bs, label %mat_bl
mat_bs:
  %np4 = lshr i64 %nw0, 32
  %np32 = trunc i64 %np4 to i32
  store i32 %np32, ptr %btmp, align 4
  %bt4 = getelementptr inbounds i8, ptr %btmp, i64 4
  store i64 %nw1, ptr %bt4, align 4
  br label %loop_pre
mat_bl:
  %nraw = and i64 %nw1, -4
  %nlp = inttoptr i64 %nraw to ptr
  br label %loop_pre
loop_pre:
  %nptr = phi ptr [ %btmp, %mat_bs ], [ %nlp, %mat_bl ]
  %max_i = sub nuw nsw i64 %hlen, %nlen ; archx.proof kind=loop-bound value=%max_i site=runtime detail=length comparison proves nlen <= hlen <= 2^32-1; loop i <= max_i <= 2^32-1
  %first_b = load i8, ptr %nptr, align 1
  br label %loop
loop:
  %i = phi i64 [ 0, %loop_pre ], [ %inext, %step ], [ %found_next, %found ]
  %cnt = phi i64 [ 0, %loop_pre ], [ %cnt, %step ], [ %cnt1, %found ]
  %in_range = icmp ule i64 %i, %max_i
  br i1 %in_range, label %body, label %done
body:
  %hp = getelementptr inbounds i8, ptr %hptr, i64 %i
  %hb = load i8, ptr %hp, align 1
  %b_eq = icmp eq i8 %hb, %first_b
  br i1 %b_eq, label %do_mc, label %step
do_mc:
  %mc = call i32 @memcmp(ptr nonnull %hp, ptr nonnull %nptr, i64 %nlen)
  %hit = icmp eq i32 %mc, 0
  br i1 %hit, label %found, label %step
found:
  %cnt1 = add i64 %cnt, 1
  %found_next = add i64 %i, %nlen
  br label %loop
step:
  %inext = add nuw nsw i64 %i, 1 ; archx.proof kind=loop-bound value=%inext site=runtime detail=length comparison proves nlen <= hlen <= 2^32-1; loop i <= max_i <= 2^32-1 and i + 1 fits i64
  br label %loop
done:
  ret i64 %cnt
}

"#,
            );
        }

        if self.used_str_repeat {
            out.push_str(
                r#"
define private fastcc %ArchxStr @archx_str_repeat(%ArchxStr %s, i64 %n, ptr %reg) {
entry:
  %tmp = alloca [12 x i8], align 4
  %sbuf = alloca [64 x i8], align 8
  %nonpos = icmp sle i64 %n, 0
  br i1 %nonpos, label %ret_empty, label %chk_slen
ret_empty:
  ret %ArchxStr zeroinitializer
chk_slen:
  %w0 = extractvalue %ArchxStr %s, 0
  %w1 = extractvalue %ArchxStr %s, 1
  %slen = and i64 %w0, 4294967295
  %sz = icmp eq i64 %slen, 0
  br i1 %sz, label %ret_empty, label %calc_tot
calc_tot:
  %max_n = udiv i64 2147483647, %slen
  %ovf = icmp ugt i64 %n, %max_n
  br i1 %ovf, label %oom, label %mat
oom:
  call void @archx_oom_fail()
  unreachable
mat:
  %tot = mul nuw nsw i64 %slen, %n ; archx.proof kind=no-overflow value=%tot site=runtime detail=length cap check bounds n*slen <= 2^31-1; copy loop k < n <= 2^31 and byte offsets stay within tot
  %short = icmp ule i64 %slen, 12
  br i1 %short, label %mat_s, label %mat_l
mat_s:
  %p4 = lshr i64 %w0, 32
  %p32 = trunc i64 %p4 to i32
  store i32 %p32, ptr %tmp, align 4
  %t4 = getelementptr inbounds i8, ptr %tmp, i64 4
  store i64 %w1, ptr %t4, align 4
  br label %alloc_buf
mat_l:
  %raw = and i64 %w1, -4
  %lp = inttoptr i64 %raw to ptr
  br label %alloc_buf
alloc_buf:
  %src = phi ptr [ %tmp, %mat_s ], [ %lp, %mat_l ]
  %fits = icmp ule i64 %tot, 64
  br i1 %fits, label %use_stack, label %use_heap
use_stack:
  br label %loop_pre
use_heap:
  %hp = call noalias ptr @malloc(i64 %tot)
  %hn = icmp eq ptr %hp, null
  br i1 %hn, label %oom, label %loop_pre
loop_pre:
  %dst = phi ptr [ %sbuf, %use_stack ], [ %hp, %use_heap ]
  %on_heap = phi i1 [ false, %use_stack ], [ true, %use_heap ]
  br label %loop
loop:
  %k = phi i64 [ 0, %loop_pre ], [ %knext, %loop ]
  %off = mul nuw nsw i64 %k, %slen ; archx.proof kind=no-overflow value=%off site=runtime detail=length cap check bounds n*slen <= 2^31-1; copy loop k < n <= 2^31 and byte offsets stay within tot
  %dp = getelementptr inbounds i8, ptr %dst, i64 %off
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dp, ptr nonnull align 1 %src, i64 %slen, i1 false)
  %knext = add nuw nsw i64 %k, 1 ; archx.proof kind=no-overflow value=%knext site=runtime detail=length cap check bounds n*slen <= 2^31-1; copy loop k < n <= 2^31 and byte offsets stay within tot
  %more = icmp slt i64 %knext, %n
  br i1 %more, label %loop, label %finish
finish:
  %res = call fastcc %ArchxStr @archx_str_from_slice(ptr nonnull %dst, i64 %tot, ptr %reg)
  br i1 %on_heap, label %do_free, label %done
do_free:
  call void @free(ptr %dst)
  br label %done
done:
  ret %ArchxStr %res
}

"#,
            );
        }

        if self.used_str_replace {
            let block_start = out.len();
            out.push_str(
                r#"
define private fastcc %ArchxStr @archx_str_replace(%ArchxStr %s, %ArchxStr %old, %ArchxStr %rep, ptr %reg) {
entry:
  %stmp = alloca [12 x i8], align 4
  %otmp = alloca [12 x i8], align 4
  %rtmp = alloca [12 x i8], align 4
  %sw0 = extractvalue %ArchxStr %s, 0
  %ow0 = extractvalue %ArchxStr %old, 0
  %rw0 = extractvalue %ArchxStr %rep, 0
  %slen = and i64 %sw0, 4294967295
  %olen = and i64 %ow0, 4294967295
  %rlen = and i64 %rw0, 4294967295
  %oz = icmp eq i64 %olen, 0
  br i1 %oz, label %fail_empty_old, label %mat_s
fail_empty_old:
  call void @archx_parse_fail()
  unreachable
mat_s:
  %sw1 = extractvalue %ArchxStr %s, 1
  %sshort = icmp ule i64 %slen, 12
  br i1 %sshort, label %mat_ss, label %mat_sl
mat_ss:
  %sp4 = lshr i64 %sw0, 32
  %sp32 = trunc i64 %sp4 to i32
  store i32 %sp32, ptr %stmp, align 4
  %st4 = getelementptr inbounds i8, ptr %stmp, i64 4
  store i64 %sw1, ptr %st4, align 4
  br label %mat_o
mat_sl:
  %sraw = and i64 %sw1, -4
  %slp = inttoptr i64 %sraw to ptr
  br label %mat_o
mat_o:
  %sptr = phi ptr [ %stmp, %mat_ss ], [ %slp, %mat_sl ]
  %ow1 = extractvalue %ArchxStr %old, 1
  %oshort = icmp ule i64 %olen, 12
  br i1 %oshort, label %mat_os, label %mat_ol
mat_os:
  %op4 = lshr i64 %ow0, 32
  %op32 = trunc i64 %op4 to i32
  store i32 %op32, ptr %otmp, align 4
  %ot4 = getelementptr inbounds i8, ptr %otmp, i64 4
  store i64 %ow1, ptr %ot4, align 4
  br label %mat_r
mat_ol:
  %oraw = and i64 %ow1, -4
  %olp = inttoptr i64 %oraw to ptr
  br label %mat_r
mat_r:
  %optr = phi ptr [ %otmp, %mat_os ], [ %olp, %mat_ol ]
  %rw1 = extractvalue %ArchxStr %rep, 1
  %rshort = icmp ule i64 %rlen, 12
  br i1 %rshort, label %mat_rs, label %mat_rl
mat_rs:
  %rp4 = lshr i64 %rw0, 32
  %rp32 = trunc i64 %rp4 to i32
  store i32 %rp32, ptr %rtmp, align 4
  %rt4 = getelementptr inbounds i8, ptr %rtmp, i64 4
  store i64 %rw1, ptr %rt4, align 4
  br label %init_buf
mat_rl:
  %rraw = and i64 %rw1, -4
  %rlp = inttoptr i64 %rraw to ptr
  br label %init_buf
init_buf:
  %rptr = phi ptr [ %rtmp, %mat_rs ], [ %rlp, %mat_rl ]
  %icap0 = add nuw nsw i64 %slen, 16 ; archx.proof kind=no-overflow value=%icap0 site=runtime detail=string lengths <= 2^32-1 and output growth is checked against 2147483647; remaining/need sums fit i64
  %ibuf = call noalias ptr @malloc(i64 %icap0)
  %inull = icmp eq ptr %ibuf, null
  br i1 %inull, label %oom, label %loop
oom:
  call void @archx_oom_fail()
  unreachable
loop:
  %i = phi i64 [ 0, %init_buf ], [ %inext, %loop_latch ]
  %buf = phi ptr [ %ibuf, %init_buf ], [ %buf_l, %loop_latch ]
  %cap = phi i64 [ %icap0, %init_buf ], [ %cap_l, %loop_latch ]
  %dlen = phi i64 [ 0, %init_buf ], [ %dlen_l, %loop_latch ]
  %done = icmp uge i64 %i, %slen
  br i1 %done, label %finish, label %chk_rem
chk_rem:
  %rem = sub nuw i64 %slen, %i ; archx.proof kind=no-overflow value=%rem site=runtime detail=string lengths <= 2^32-1 and output growth is checked against 2147483647; remaining/need sums fit i64
  %can_match = icmp uge i64 %rem, %olen
  %sp_i = getelementptr inbounds i8, ptr %sptr, i64 %i
  br i1 %can_match, label %try_mc, label %emit_one
try_mc:
  %mc = call i32 @memcmp(ptr nonnull %sp_i, ptr nonnull %optr, i64 %olen)
  %hit = icmp eq i32 %mc, 0
  br i1 %hit, label %emit_rep, label %emit_one
emit_rep:
  %need_r = add nuw i64 %dlen, %rlen ; archx.proof kind=no-overflow value=%need_r site=runtime detail=string lengths <= 2^32-1 and output growth is checked against 2147483647; remaining/need sums fit i64
  %big_r = icmp sgt i64 %need_r, 2147483647
  br i1 %big_r, label %oom, label %chk_rcap
chk_rcap:
  %grow_r = icmp ugt i64 %need_r, %cap
  br i1 %grow_r, label %do_rgrow, label %copy_rep
do_rgrow:
  %c2 = shl i64 %cap, 1
  %nc_r = select i1 true, i64 %c2, i64 %need_r
  %use_n = icmp ult i64 %nc_r, %need_r
  %fcap_r = select i1 %use_n, i64 %need_r, i64 %nc_r
  %nb_r = call ptr @realloc(ptr %buf, i64 %fcap_r)
  %nn_r = icmp eq ptr %nb_r, null
  br i1 %nn_r, label %oom, label %copy_rep
copy_rep:
  %buf_r = phi ptr [ %buf, %chk_rcap ], [ %nb_r, %do_rgrow ]
  %cap_r = phi i64 [ %cap, %chk_rcap ], [ %fcap_r, %do_rgrow ]
  %has_r = icmp ugt i64 %rlen, 0
  br i1 %has_r, label %do_rcpy, label %after_rep
do_rcpy:
  %dp_r = getelementptr inbounds i8, ptr %buf_r, i64 %dlen
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dp_r, ptr nonnull align 1 %rptr, i64 %rlen, i1 false)
  br label %after_rep
after_rep:
  %i_after_r = add nuw i64 %i, %olen ; archx.proof kind=no-overflow value=%i_after_r site=runtime detail=string lengths <= 2^32-1 and output growth is checked against 2147483647; remaining/need sums fit i64
  br label %loop_latch
emit_one:
  %need_1 = add nuw i64 %dlen, 1 ; archx.proof kind=no-overflow value=%need_1 site=runtime detail=string lengths <= 2^32-1 and output growth is checked against 2147483647; remaining/need sums fit i64
  %grow_1 = icmp ugt i64 %need_1, %cap
  br i1 %grow_1, label %do_1grow, label %copy_one
do_1grow:
  %fcap_1 = shl i64 %cap, 1
  %nb_1 = call ptr @realloc(ptr %buf, i64 %fcap_1)
  %nn_1 = icmp eq ptr %nb_1, null
  br i1 %nn_1, label %oom, label %copy_one
copy_one:
  %buf_1 = phi ptr [ %buf, %emit_one ], [ %nb_1, %do_1grow ]
  %cap_1 = phi i64 [ %cap, %emit_one ], [ %fcap_1, %do_1grow ]
  %ch1 = load i8, ptr %sp_i, align 1
  %dp_1 = getelementptr inbounds i8, ptr %buf_1, i64 %dlen
  store i8 %ch1, ptr %dp_1, align 1
  %i_after_1 = add nuw i64 %i, 1 ; archx.proof kind=no-overflow value=%i_after_1 site=runtime detail=string lengths <= 2^32-1 and output growth is checked against 2147483647; remaining/need sums fit i64
  br label %loop_latch
loop_latch:
  %inext = phi i64 [ %i_after_r, %after_rep ], [ %i_after_1, %copy_one ]
  %buf_l = phi ptr [ %buf_r, %after_rep ], [ %buf_1, %copy_one ]
  %cap_l = phi i64 [ %cap_r, %after_rep ], [ %cap_1, %copy_one ]
  %dlen_l = phi i64 [ %need_r, %after_rep ], [ %need_1, %copy_one ]
  br label %loop
finish:
  %res = call fastcc %ArchxStr @archx_str_from_slice(ptr nonnull %buf, i64 %dlen, ptr %reg)
  call void @free(ptr %buf)
  ret %ArchxStr %res
}

"#,
            );
            if self.is_compat() {
                let old = "fail_empty_old:\n  call void @archx_parse_fail()\n  unreachable";
                let n = "empty separator".len();
                let new = format!(
                    "fail_empty_old:\n  call fastcc void @archx_exc_raise_cstr(i64 9, ptr @.exc.msg.emptysep, i64 {n})\n  ret %ArchxStr zeroinitializer"
                );
                let seg = out[block_start..].replacen(old, &new, 1);
                out.truncate(block_start);
                out.push_str(&seg);
            }
        }

        if self.used_str_split_ws {
            out.push_str(
                r#"
define private fastcc %ArchxVec @archx_str_split_ws(%ArchxStr %s) {
entry:
  %tmp = alloca [12 x i8], align 4
  %w0 = extractvalue %ArchxStr %s, 0
  %w1 = extractvalue %ArchxStr %s, 1
  %slen = and i64 %w0, 4294967295
  %short = icmp ule i64 %slen, 12
  br i1 %short, label %mat_s, label %mat_l
mat_s:
  %p4 = lshr i64 %w0, 32
  %p32 = trunc i64 %p4 to i32
  store i32 %p32, ptr %tmp, align 4
  %t4 = getelementptr inbounds i8, ptr %tmp, i64 4
  store i64 %w1, ptr %t4, align 4
  br label %scan_pre
mat_l:
  %raw = and i64 %w1, -4
  %lp = inttoptr i64 %raw to ptr
  br label %scan_pre
scan_pre:
  %data = phi ptr [ %tmp, %mat_s ], [ %lp, %mat_l ]
  br label %skip_ws
skip_ws:
  %i = phi i64 [ 0, %scan_pre ], [ %i_ws, %ws_adv ], [ %j, %pushed ]
  %vptr = phi ptr [ null, %scan_pre ], [ %vptr, %ws_adv ], [ %vptr_next, %pushed ]
  %vlen = phi i64 [ 0, %scan_pre ], [ %vlen, %ws_adv ], [ %vlen_next, %pushed ]
  %vcap = phi i64 [ 0, %scan_pre ], [ %vcap, %ws_adv ], [ %vcap_next, %pushed ]
  %more = icmp ult i64 %i, %slen
  br i1 %more, label %chk_ws, label %done
chk_ws:
  %cp = getelementptr inbounds i8, ptr %data, i64 %i
  %c = load i8, ptr %cp, align 1
  %s1 = icmp eq i8 %c, 32
  %cs = sub i8 %c, 9
  %s2 = icmp ult i8 %cs, 5
  %is_ws = or i1 %s1, %s2
  br i1 %is_ws, label %ws_adv, label %tok_loop_pre
ws_adv:
  %i_ws = add nuw nsw i64 %i, 1 ; archx.proof kind=range value=%i_ws site=runtime detail=split bounds keep 0 <= i <= j <= string length <= 2^32-1 and result count <= slen+1; increments fit i64
  br label %skip_ws
tok_loop_pre:
  br label %tok_loop
tok_loop:
  %j = phi i64 [ %i, %tok_loop_pre ], [ %jnext, %tok_adv ]
  %jmore = icmp ult i64 %j, %slen
  br i1 %jmore, label %tok_chk, label %emit_tok
tok_chk:
  %jp = getelementptr inbounds i8, ptr %data, i64 %j
  %jc = load i8, ptr %jp, align 1
  %js1 = icmp eq i8 %jc, 32
  %jcs = sub i8 %jc, 9
  %js2 = icmp ult i8 %jcs, 5
  %jws = or i1 %js1, %js2
  br i1 %jws, label %emit_tok, label %tok_adv
tok_adv:
  %jnext = add nuw nsw i64 %j, 1 ; archx.proof kind=range value=%jnext site=runtime detail=split bounds keep 0 <= i <= j <= string length <= 2^32-1 and result count <= slen+1; increments fit i64
  br label %tok_loop
emit_tok:
  %tptr = getelementptr inbounds i8, ptr %data, i64 %i
  %tlen = sub nuw nsw i64 %j, %i ; archx.proof kind=range value=%tlen site=runtime detail=split bounds keep 0 <= i <= j <= string length <= 2^32-1 and result count <= slen+1; increments fit i64
  %elem = call fastcc %ArchxStr @archx_str_from_slice(ptr nonnull %tptr, i64 %tlen, ptr null)
  %full = icmp sge i64 %vlen, %vcap
  br i1 %full, label %grow, label %store_elem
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
  br i1 %mn, label %oom, label %store_elem
grealloc:
  %rp = call align 16 ptr @realloc(ptr %vptr, i64 %bytes)
  %rn = icmp eq ptr %rp, null
  br i1 %rn, label %oom, label %store_elem
oom:
  call void @archx_oom_fail()
  unreachable
store_elem:
  %vptr_next = phi ptr [ %vptr, %emit_tok ], [ %mp, %gmalloc ], [ %rp, %grealloc ]
  %vcap_next = phi i64 [ %vcap, %emit_tok ], [ %ncap, %gmalloc ], [ %ncap, %grealloc ]
  %ep = getelementptr inbounds %ArchxStr, ptr %vptr_next, i64 %vlen
  store %ArchxStr %elem, ptr %ep, align 8
  %vlen_next = add nuw nsw i64 %vlen, 1 ; archx.proof kind=range value=%vlen_next site=runtime detail=split bounds keep 0 <= i <= j <= string length <= 2^32-1 and result count <= slen+1; increments fit i64
  br label %pushed
pushed:
  br label %skip_ws
done:
  %v0 = insertvalue %ArchxVec poison, i64 %vlen, 0
  %v1 = insertvalue %ArchxVec %v0, i64 %vcap, 1
  %v2 = insertvalue %ArchxVec %v1, ptr %vptr, 2
  ret %ArchxVec %v2
}

"#,
            );
        }

        if self.used_str_split_sep {
            let block_start = out.len();
            out.push_str(
                r#"
define private fastcc %ArchxVec @archx_str_split_sep(%ArchxStr %s, %ArchxStr %sep) {
entry:
  %stmp = alloca [12 x i8], align 4
  %dtmp = alloca [12 x i8], align 4
  %sw0 = extractvalue %ArchxStr %s, 0
  %dw0 = extractvalue %ArchxStr %sep, 0
  %slen = and i64 %sw0, 4294967295
  %dlen = and i64 %dw0, 4294967295
  %dz = icmp eq i64 %dlen, 0
  br i1 %dz, label %fail, label %mat_s
fail:
  call void @archx_parse_fail()
  unreachable
mat_s:
  %sw1 = extractvalue %ArchxStr %s, 1
  %sshort = icmp ule i64 %slen, 12
  br i1 %sshort, label %mat_ss, label %mat_sl
mat_ss:
  %sp4 = lshr i64 %sw0, 32
  %sp32 = trunc i64 %sp4 to i32
  store i32 %sp32, ptr %stmp, align 4
  %st4 = getelementptr inbounds i8, ptr %stmp, i64 4
  store i64 %sw1, ptr %st4, align 4
  br label %mat_d
mat_sl:
  %sraw = and i64 %sw1, -4
  %slp = inttoptr i64 %sraw to ptr
  br label %mat_d
mat_d:
  %sptr = phi ptr [ %stmp, %mat_ss ], [ %slp, %mat_sl ]
  %dw1 = extractvalue %ArchxStr %sep, 1
  %dshort = icmp ule i64 %dlen, 12
  br i1 %dshort, label %mat_ds, label %mat_dl
mat_ds:
  %dp4 = lshr i64 %dw0, 32
  %dp32 = trunc i64 %dp4 to i32
  store i32 %dp32, ptr %dtmp, align 4
  %dt4 = getelementptr inbounds i8, ptr %dtmp, i64 4
  store i64 %dw1, ptr %dt4, align 4
  br label %init
mat_dl:
  %draw = and i64 %dw1, -4
  %dlp = inttoptr i64 %draw to ptr
  br label %init
init:
  %dptr = phi ptr [ %dtmp, %mat_ds ], [ %dlp, %mat_dl ]
  %iv = call noalias align 16 ptr @malloc(i64 64)
  %inull = icmp eq ptr %iv, null
  br i1 %inull, label %oom, label %loop
oom:
  call void @archx_oom_fail()
  unreachable
loop:
  %start = phi i64 [ 0, %init ], [ %next_start, %pushed ], [ %start, %no_hit ]
  %cur = phi i64 [ 0, %init ], [ %next_start, %pushed ], [ %cur_inc, %no_hit ]
  %vptr = phi ptr [ %iv, %init ], [ %vptr_p, %pushed ], [ %vptr, %no_hit ]
  %vlen = phi i64 [ 0, %init ], [ %vlen_p, %pushed ], [ %vlen, %no_hit ]
  %vcap = phi i64 [ 4, %init ], [ %vcap_p, %pushed ], [ %vcap, %no_hit ]
  %rem = sub i64 %slen, %cur
  %can = icmp sge i64 %rem, %dlen
  br i1 %can, label %try_mc, label %emit_last
try_mc:
  %cp = getelementptr inbounds i8, ptr %sptr, i64 %cur
  %mc = call i32 @memcmp(ptr nonnull %cp, ptr nonnull %dptr, i64 %dlen)
  %hit = icmp eq i32 %mc, 0
  br i1 %hit, label %emit_seg, label %no_hit
no_hit:
  %cur_inc = add nuw nsw i64 %cur, 1 ; archx.proof kind=range value=%cur_inc site=runtime detail=split bounds keep cur/start <= string length <= 2^32-1 and matched separator stays in bounds; sums fit i64
  br label %loop
emit_seg:
  %seg_p = getelementptr inbounds i8, ptr %sptr, i64 %start
  %seg_l = sub nuw nsw i64 %cur, %start ; archx.proof kind=range value=%seg_l site=runtime detail=split bounds keep cur/start <= string length <= 2^32-1 and matched separator stays in bounds; sums fit i64
  %elem = call fastcc %ArchxStr @archx_str_from_slice(ptr nonnull %seg_p, i64 %seg_l, ptr null)
  %full = icmp sge i64 %vlen, %vcap
  br i1 %full, label %grow, label %store_seg
grow:
  %ncap = shl i64 %vcap, 1
  %bytes = shl i64 %ncap, 4
  %rp = call align 16 ptr @realloc(ptr %vptr, i64 %bytes)
  %rn = icmp eq ptr %rp, null
  br i1 %rn, label %oom, label %store_seg
store_seg:
  %vptr_p = phi ptr [ %vptr, %emit_seg ], [ %rp, %grow ]
  %vcap_p = phi i64 [ %vcap, %emit_seg ], [ %ncap, %grow ]
  %ep = getelementptr inbounds %ArchxStr, ptr %vptr_p, i64 %vlen
  store %ArchxStr %elem, ptr %ep, align 8
  %vlen_p = add nuw nsw i64 %vlen, 1 ; archx.proof kind=range value=%vlen_p site=runtime detail=split bounds keep cur/start <= string length <= 2^32-1 and matched separator stays in bounds; sums fit i64
  %next_start = add nuw nsw i64 %cur, %dlen ; archx.proof kind=loop-bound value=%next_start site=runtime detail=split bounds keep cur/start <= string length <= 2^32-1 and matched separator stays in bounds; sums fit i64
  br label %pushed
pushed:
  br label %loop
emit_last:
  %last_p = getelementptr inbounds i8, ptr %sptr, i64 %start
  %last_l = sub nuw nsw i64 %slen, %start ; archx.proof kind=range value=%last_l site=runtime detail=split bounds keep cur/start <= string length <= 2^32-1 and matched separator stays in bounds; sums fit i64
  %lelem = call fastcc %ArchxStr @archx_str_from_slice(ptr nonnull %last_p, i64 %last_l, ptr null)
  %lfull = icmp sge i64 %vlen, %vcap
  br i1 %lfull, label %lgrow, label %lstore
lgrow:
  %lncap = shl i64 %vcap, 1
  %lbytes = shl i64 %lncap, 4
  %lrp = call align 16 ptr @realloc(ptr %vptr, i64 %lbytes)
  %lrn = icmp eq ptr %lrp, null
  br i1 %lrn, label %oom, label %lstore
lstore:
  %fvptr = phi ptr [ %vptr, %emit_last ], [ %lrp, %lgrow ]
  %fvcap = phi i64 [ %vcap, %emit_last ], [ %lncap, %lgrow ]
  %lep = getelementptr inbounds %ArchxStr, ptr %fvptr, i64 %vlen
  store %ArchxStr %lelem, ptr %lep, align 8
  %fvlen = add nuw nsw i64 %vlen, 1 ; archx.proof kind=range value=%fvlen site=runtime detail=split bounds keep cur/start <= string length <= 2^32-1 and matched separator stays in bounds; sums fit i64
  %v0 = insertvalue %ArchxVec poison, i64 %fvlen, 0
  %v1 = insertvalue %ArchxVec %v0, i64 %fvcap, 1
  %v2 = insertvalue %ArchxVec %v1, ptr %fvptr, 2
  ret %ArchxVec %v2
}

"#,
            );
            if self.is_compat() {
                let old = "fail:\n  call void @archx_parse_fail()\n  unreachable";
                let n = "empty separator".len();
                let new = format!(
                    "fail:\n  call fastcc void @archx_exc_raise_cstr(i64 9, ptr @.exc.msg.emptysep, i64 {n})\n  ret %ArchxVec zeroinitializer"
                );
                let seg = out[block_start..].replacen(old, &new, 1);
                out.truncate(block_start);
                out.push_str(&seg);
            }
        }

    }
}
