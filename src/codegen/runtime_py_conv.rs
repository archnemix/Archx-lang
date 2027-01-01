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
  %pref_sh = shl nuw i64 %pref64, 32 ; archx.proof kind=range value=%pref_sh site=runtime detail=archx_str_from_slice: zero-extended small prefix/byte shifted left 32 fits u64/i64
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
  ; AX-069: CPython `repr(float)` contract. Special values are spelled exactly as Python does
  ; (`nan`, `inf`, `-inf`; never the CRT's `-nan(ind)`), finite values use the shortest of
  ; %.1g .. %.17g that round-trips through strtod (minimal significant digits, so 5e-324 is
  ; not printed as 4.94065645841247e-324), and notation is normalized to Python's rule:
  ; scientific when the decimal exponent is < -4 or >= 16, fixed otherwise, with `.0` appended
  ; to integral fixed values. No fast-math flags are involved anywhere.
  %bits = bitcast double %x to i64
  %ab = and i64 %bits, 9223372036854775807
  %isnan = icmp ugt i64 %ab, 9218868437227405312
  br i1 %isnan, label %isnan_case, label %chk_inf
isnan_case:
  %fn0 = getelementptr inbounds i8, ptr %buf, i64 0
  store i8 110, ptr %fn0, align 1
  %fn1 = getelementptr inbounds i8, ptr %buf, i64 1
  store i8 97, ptr %fn1, align 1
  %fn2 = getelementptr inbounds i8, ptr %buf, i64 2
  store i8 110, ptr %fn2, align 1
  %fn3 = getelementptr inbounds i8, ptr %buf, i64 3
  store i8 0, ptr %fn3, align 1
  ret i64 3
chk_inf:
  %isinf = icmp eq i64 %ab, 9218868437227405312
  br i1 %isinf, label %inf_case, label %fmt
inf_case:
  %neg = icmp slt i64 %bits, 0
  br i1 %neg, label %neg_inf, label %pos_inf
pos_inf:
  %fp0 = getelementptr inbounds i8, ptr %buf, i64 0
  store i8 105, ptr %fp0, align 1
  %fp1 = getelementptr inbounds i8, ptr %buf, i64 1
  store i8 110, ptr %fp1, align 1
  %fp2 = getelementptr inbounds i8, ptr %buf, i64 2
  store i8 102, ptr %fp2, align 1
  %fp3 = getelementptr inbounds i8, ptr %buf, i64 3
  store i8 0, ptr %fp3, align 1
  ret i64 3
neg_inf:
  %fi0 = getelementptr inbounds i8, ptr %buf, i64 0
  store i8 45, ptr %fi0, align 1
  %fi1 = getelementptr inbounds i8, ptr %buf, i64 1
  store i8 105, ptr %fi1, align 1
  %fi2 = getelementptr inbounds i8, ptr %buf, i64 2
  store i8 110, ptr %fi2, align 1
  %fi3 = getelementptr inbounds i8, ptr %buf, i64 3
  store i8 102, ptr %fi3, align 1
  %fi4 = getelementptr inbounds i8, ptr %buf, i64 4
  store i8 0, ptr %fi4, align 1
  ret i64 4
fmt:
  %tmp = alloca [64 x i8], align 8
  %digs = alloca [32 x i8], align 8
  %i = alloca i64, align 8
  %fe = alloca i1, align 1
  %eidx = alloca i64, align 8
  %expv = alloca i64, align 8
  %dcount = alloca i64, align 8
  %outi = alloca i64, align 8
  %j = alloca i64, align 8
  %ghigh = alloca i64, align 8
  ; AX-069: binary-search the minimal significant-digit precision in 1..17 whose
  ; printf("%.*g") output parses back to the same double. Round-trip success is monotone in
  ; precision, so this needs ~5 conversions instead of up to 17, while still finding short
  ; spellings such as `5e-324` (which %.15g would render with 15 digits).
  store i64 1, ptr %i, align 8
  store i64 17, ptr %ghigh, align 8
  br label %gloop
gloop:
  %glo = load i64, ptr %i, align 8
  %ghi = load i64, ptr %ghigh, align 8
  %gless = icmp slt i64 %glo, %ghi
  br i1 %gless, label %gbody, label %gdone
gbody:
  %gsum = add i64 %glo, %ghi
  %gmid = lshr i64 %gsum, 1
  %gp32 = trunc i64 %gmid to i32
  %gn = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull %buf, ptr @.fmt.gprec, i32 %gp32, double %x)
  %gb = call double @strtod(ptr nonnull %buf, ptr null)
  %geq = fcmp oeq double %gb, %x
  br i1 %geq, label %gok, label %gbad
gok:
  store i64 %gmid, ptr %ghigh, align 8
  br label %gloop
gbad:
  %gmid1 = add i64 %gmid, 1
  store i64 %gmid1, ptr %i, align 8
  br label %gloop
gdone:
  %gp = load i64, ptr %i, align 8
  %gp32f = trunc i64 %gp to i32
  %gnf = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull %buf, ptr @.fmt.gprec, i32 %gp32f, double %x)
  %n = sext i32 %gnf to i64
  ; Scan for an exponent marker (e/E), remembering its position.
  store i64 0, ptr %i, align 8
  store i1 false, ptr %fe, align 1
  store i64 0, ptr %eidx, align 8
  br label %scan_e
scan_e:
  %iv = load i64, ptr %i, align 8
  %more = icmp slt i64 %iv, %n
  br i1 %more, label %scan_e_body, label %chk_dot
scan_e_body:
  %cp = getelementptr inbounds i8, ptr %buf, i64 %iv
  %ch = load i8, ptr %cp, align 1
  %is_e = icmp eq i8 %ch, 101
  %is_E = icmp eq i8 %ch, 69
  %is_either = or i1 %is_e, %is_E
  %old = load i1, ptr %fe, align 1
  %oldnot = xor i1 %old, true
  %first = and i1 %oldnot, %is_either
  %oldidx = load i64, ptr %eidx, align 8
  %newidx = select i1 %first, i64 %iv, i64 %oldidx
  store i64 %newidx, ptr %eidx, align 8
  %new = or i1 %old, %is_either
  store i1 %new, ptr %fe, align 1
  %iv1 = add nuw nsw i64 %iv, 1 ; archx.proof kind=range value=%iv1 site=runtime detail=float-format scratch counters are bounded by the fixed 80-byte buffer and digit counts; increments fit i64
  store i64 %iv1, ptr %i, align 8
  br label %scan_e
chk_dot:
  %has_e = load i1, ptr %fe, align 1
  br i1 %has_e, label %sci_parse, label %dot_scan_init
dot_scan_init:
  store i64 0, ptr %i, align 8
  store i1 false, ptr %fe, align 1
  br label %scan_dot
scan_dot:
  %dv = load i64, ptr %i, align 8
  %dmore = icmp slt i64 %dv, %n
  br i1 %dmore, label %scan_dot_body, label %dot_done
scan_dot_body:
  %dcp = getelementptr inbounds i8, ptr %buf, i64 %dv
  %dch = load i8, ptr %dcp, align 1
  %isdot = icmp eq i8 %dch, 46
  %dold = load i1, ptr %fe, align 1
  %dnew = or i1 %dold, %isdot
  store i1 %dnew, ptr %fe, align 1
  %dv1 = add nuw nsw i64 %dv, 1 ; archx.proof kind=range value=%dv1 site=runtime detail=float-format scratch counters are bounded by the fixed 80-byte buffer and digit counts; increments fit i64
  store i64 %dv1, ptr %i, align 8
  br label %scan_dot
dot_done:
  %has_dot = load i1, ptr %fe, align 1
  br i1 %has_dot, label %ret_orig, label %maybe_sci
maybe_sci:
  ; Fixed notation from %g; Python only differs when the decimal exponent is >= 16, which
  ; with <=17 significant digits means a pure 17+ digit integer string.
  %ch0 = load i8, ptr %buf, align 1
  %is_neg_char = icmp eq i8 %ch0, 45
  %sign_len = select i1 %is_neg_char, i64 1, i64 0
  %digits = sub i64 %n, %sign_len
  %sci_needed = icmp sge i64 %digits, 17
  br i1 %sci_needed, label %sci, label %append_dot0
sci:
  %hassign = icmp ne i64 %sign_len, 0
  br i1 %hassign, label %sci_sign, label %sci_first
sci_sign:
  store i8 45, ptr %tmp, align 1
  br label %sci_first
sci_first:
  %fsrc = getelementptr inbounds i8, ptr %buf, i64 %sign_len
  %fch = load i8, ptr %fsrc, align 1
  %fdst = getelementptr inbounds i8, ptr %tmp, i64 %sign_len
  store i8 %fch, ptr %fdst, align 1
  %dot_idx = add i64 %sign_len, 1
  %dot_p = getelementptr inbounds i8, ptr %tmp, i64 %dot_idx
  store i8 46, ptr %dot_p, align 1
  store i64 0, ptr %i, align 8
  br label %sci_loop
sci_loop:
  %kv = load i64, ptr %i, align 8
  %rem_digits = sub i64 %digits, 1
  %kmore = icmp slt i64 %kv, %rem_digits
  br i1 %kmore, label %sci_body, label %sci_tail
sci_body:
  %src_idx0 = add i64 %sign_len, %kv
  %src_idx = add i64 %src_idx0, 1
  %sp = getelementptr inbounds i8, ptr %buf, i64 %src_idx
  %sd = load i8, ptr %sp, align 1
  %dst_idx0 = add i64 %sign_len, %kv
  %dst_idx = add i64 %dst_idx0, 2
  %dp = getelementptr inbounds i8, ptr %tmp, i64 %dst_idx
  store i8 %sd, ptr %dp, align 1
  %kv1 = add nuw nsw i64 %kv, 1 ; archx.proof kind=range value=%kv1 site=runtime detail=float-format scratch counters are bounded by the fixed 80-byte buffer and digit counts; increments fit i64
  store i64 %kv1, ptr %i, align 8
  br label %sci_loop
sci_tail:
  %exp = sub i64 %digits, 1
  %tens = udiv i64 %exp, 10
  %ones = urem i64 %exp, 10
  %tens8 = add i64 %tens, 48
  %tens_t = trunc i64 %tens8 to i8
  %ones8 = add i64 %ones, 48
  %ones_t = trunc i64 %ones8 to i8
  %ebase0 = add i64 %sign_len, %digits
  %ebase = add i64 %ebase0, 1
  %ep = getelementptr inbounds i8, ptr %tmp, i64 %ebase
  store i8 101, ptr %ep, align 1
  %pp = getelementptr inbounds i8, ptr %tmp, i64 %ebase
  %pp2 = getelementptr inbounds i8, ptr %pp, i64 1
  store i8 43, ptr %pp2, align 1
  %tp = getelementptr inbounds i8, ptr %tmp, i64 %ebase
  %tp2 = getelementptr inbounds i8, ptr %tp, i64 2
  store i8 %tens_t, ptr %tp2, align 1
  %op = getelementptr inbounds i8, ptr %tmp, i64 %ebase
  %op2 = getelementptr inbounds i8, ptr %op, i64 3
  store i8 %ones_t, ptr %op2, align 1
  %np = getelementptr inbounds i8, ptr %tmp, i64 %ebase
  %np2 = getelementptr inbounds i8, ptr %np, i64 4
  store i8 0, ptr %np2, align 1
  %out_len0 = add i64 %sign_len, %digits
  %out_len = add i64 %out_len0, 5
  %copy_len = add i64 %out_len, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %buf, ptr nonnull align 1 %tmp, i64 %copy_len, i1 false)
  ret i64 %out_len
sci_parse:
  ; Scientific notation from %g. Python keeps scientific for exponent < -4 or >= 16; for the
  ; -4..15 gap (e.g. `%.1g` of 1e15 -> `1e+15`) convert back to fixed digits.
  %ei = load i64, ptr %eidx, align 8
  %ei1 = add i64 %ei, 1
  store i64 %ei1, ptr %i, align 8
  store i64 0, ptr %expv, align 8
  ; exponent sign is at buf[ei1]
  %pchp = getelementptr inbounds i8, ptr %buf, i64 %ei1
  %epch = load i8, ptr %pchp, align 1
  %expnegch = icmp eq i8 %epch, 45
  %expposch = icmp eq i8 %epch, 43
  %anysign = or i1 %expnegch, %expposch
  br i1 %anysign, label %expsign, label %exploop
expsign:
  %ei2 = add i64 %ei1, 1
  store i64 %ei2, ptr %i, align 8
  br label %exploop
exploop:
  %jv = load i64, ptr %i, align 8
  %jmore = icmp slt i64 %jv, %n
  br i1 %jmore, label %expbody, label %expdone
expbody:
  %jchp = getelementptr inbounds i8, ptr %buf, i64 %jv
  %jch = load i8, ptr %jchp, align 1
  %ge48 = icmp uge i8 %jch, 48
  %le57 = icmp ule i8 %jch, 57
  %isdig = and i1 %ge48, %le57
  br i1 %isdig, label %expdig, label %expdone
expdig:
  %dv64 = zext i8 %jch to i64
  %dval = sub i64 %dv64, 48
  %ev = load i64, ptr %expv, align 8
  %ev10 = mul i64 %ev, 10
  %evn = add i64 %ev10, %dval
  store i64 %evn, ptr %expv, align 8
  %jv1 = add i64 %jv, 1
  store i64 %jv1, ptr %i, align 8
  br label %exploop
expdone:
  %evf = load i64, ptr %expv, align 8
  %evnegnum = sub i64 0, %evf
  ; %expnegch dominates this block from sci_parse's entry block
  %evres = select i1 %expnegch, i64 %evnegnum, i64 %evf
  %lt_min = icmp slt i64 %evres, -4
  br i1 %lt_min, label %ret_orig, label %chk_emax
chk_emax:
  %gt_max = icmp sgt i64 %evres, 15
  br i1 %gt_max, label %ret_orig, label %sci_to_fixed
sci_to_fixed:
  %sneg = icmp slt i64 %bits, 0
  %slen = select i1 %sneg, i64 1, i64 0
  store i64 %slen, ptr %i, align 8
  store i64 0, ptr %dcount, align 8
  br label %digloop
digloop:
  %di = load i64, ptr %i, align 8
  %dei = load i64, ptr %eidx, align 8
  %dloopmore = icmp slt i64 %di, %dei
  br i1 %dloopmore, label %digbody, label %digdone
digbody:
  %dchp = getelementptr inbounds i8, ptr %buf, i64 %di
  %ddch = load i8, ptr %dchp, align 1
  %dchdot = icmp eq i8 %ddch, 46
  br i1 %dchdot, label %digskip, label %digstore
digstore:
  %dc = load i64, ptr %dcount, align 8
  %dptr = getelementptr inbounds i8, ptr %digs, i64 %dc
  store i8 %ddch, ptr %dptr, align 1
  %dc1 = add i64 %dc, 1
  store i64 %dc1, ptr %dcount, align 8
  br label %digskip
digskip:
  %di1 = add i64 %di, 1
  store i64 %di1, ptr %i, align 8
  br label %digloop
digdone:
  store i64 0, ptr %outi, align 8
  br i1 %sneg, label %cf_sign, label %cf_after_sign
cf_sign:
  store i8 45, ptr %tmp, align 1
  store i64 1, ptr %outi, align 8
  br label %cf_after_sign
cf_after_sign:
  %expneg = icmp slt i64 %evres, 0
  br i1 %expneg, label %cf_neg, label %cf_pos
cf_pos:
  %intdigits = add i64 %evres, 1
  %dcval = load i64, ptr %dcount, align 8
  %dcle = icmp sle i64 %dcval, %intdigits
  br i1 %dcle, label %cf_pos_short, label %cf_pos_split
cf_pos_short:
  store i64 0, ptr %j, align 8
  br label %cf_copy_all_loop
cf_copy_all_loop:
  %cj = load i64, ptr %j, align 8
  %cmore = icmp slt i64 %cj, %dcval
  br i1 %cmore, label %cf_copy_all_body, label %cf_append_zeros
cf_copy_all_body:
  %cdp = getelementptr inbounds i8, ptr %digs, i64 %cj
  %cch = load i8, ptr %cdp, align 1
  %coi = load i64, ptr %outi, align 8
  %cop = getelementptr inbounds i8, ptr %tmp, i64 %coi
  store i8 %cch, ptr %cop, align 1
  %coi1 = add i64 %coi, 1
  store i64 %coi1, ptr %outi, align 8
  %cj1 = add i64 %cj, 1
  store i64 %cj1, ptr %j, align 8
  br label %cf_copy_all_loop
cf_append_zeros:
  %zeros = sub i64 %intdigits, %dcval
  store i64 0, ptr %j, align 8
  br label %cf_zloop
cf_zloop:
  %zj = load i64, ptr %j, align 8
  %zmore = icmp slt i64 %zj, %zeros
  br i1 %zmore, label %cf_zbody, label %cf_dot0
cf_zbody:
  %zoi = load i64, ptr %outi, align 8
  %zop = getelementptr inbounds i8, ptr %tmp, i64 %zoi
  store i8 48, ptr %zop, align 1
  %zoi1 = add i64 %zoi, 1
  store i64 %zoi1, ptr %outi, align 8
  %zj1 = add i64 %zj, 1
  store i64 %zj1, ptr %j, align 8
  br label %cf_zloop
cf_dot0:
  %doi = load i64, ptr %outi, align 8
  %dop = getelementptr inbounds i8, ptr %tmp, i64 %doi
  store i8 46, ptr %dop, align 1
  %doi1 = add i64 %doi, 1
  %dop2 = getelementptr inbounds i8, ptr %tmp, i64 %doi1
  store i8 48, ptr %dop2, align 1
  %doi2 = add i64 %doi, 2
  store i64 %doi2, ptr %outi, align 8
  br label %cf_finish
cf_pos_split:
  store i64 0, ptr %j, align 8
  br label %cf_split_loop
cf_split_loop:
  %sj = load i64, ptr %j, align 8
  %smore = icmp slt i64 %sj, %dcval
  br i1 %smore, label %cf_split_body, label %cf_finish
cf_split_body:
  %is_split = icmp eq i64 %sj, %intdigits
  br i1 %is_split, label %cf_split_dot, label %cf_split_copy
cf_split_dot:
  %soi = load i64, ptr %outi, align 8
  %sop = getelementptr inbounds i8, ptr %tmp, i64 %soi
  store i8 46, ptr %sop, align 1
  %soi1 = add i64 %soi, 1
  store i64 %soi1, ptr %outi, align 8
  br label %cf_split_copy
cf_split_copy:
  %scp = getelementptr inbounds i8, ptr %digs, i64 %sj
  %sch = load i8, ptr %scp, align 1
  %soi2 = load i64, ptr %outi, align 8
  %sop2 = getelementptr inbounds i8, ptr %tmp, i64 %soi2
  store i8 %sch, ptr %sop2, align 1
  %soi3 = add i64 %soi2, 1
  store i64 %soi3, ptr %outi, align 8
  %sj1 = add i64 %sj, 1
  store i64 %sj1, ptr %j, align 8
  br label %cf_split_loop
cf_neg:
  %dcneg = load i64, ptr %dcount, align 8
  %noi = load i64, ptr %outi, align 8
  %nop = getelementptr inbounds i8, ptr %tmp, i64 %noi
  store i8 48, ptr %nop, align 1
  %noi1 = add i64 %noi, 1
  %nopp = getelementptr inbounds i8, ptr %tmp, i64 %noi1
  store i8 46, ptr %nopp, align 1
  %noi2 = add i64 %noi, 2
  store i64 %noi2, ptr %outi, align 8
  %nneg = sub i64 0, %evres
  %nzeros = sub i64 %nneg, 1
  store i64 0, ptr %j, align 8
  br label %cf_nzloop
cf_nzloop:
  %nzj = load i64, ptr %j, align 8
  %nzmore = icmp slt i64 %nzj, %nzeros
  br i1 %nzmore, label %cf_nzbody, label %cf_ncopy_init
cf_nzbody:
  %nzoi = load i64, ptr %outi, align 8
  %nzop = getelementptr inbounds i8, ptr %tmp, i64 %nzoi
  store i8 48, ptr %nzop, align 1
  %nzoi1 = add i64 %nzoi, 1
  store i64 %nzoi1, ptr %outi, align 8
  %nzj1 = add i64 %nzj, 1
  store i64 %nzj1, ptr %j, align 8
  br label %cf_nzloop
cf_ncopy_init:
  store i64 0, ptr %j, align 8
  br label %cf_ncopy_loop
cf_ncopy_loop:
  %ncj = load i64, ptr %j, align 8
  %ncmore = icmp slt i64 %ncj, %dcneg
  br i1 %ncmore, label %cf_ncopy_body, label %cf_finish
cf_ncopy_body:
  %ncp = getelementptr inbounds i8, ptr %digs, i64 %ncj
  %nch = load i8, ptr %ncp, align 1
  %ncoi = load i64, ptr %outi, align 8
  %ncop = getelementptr inbounds i8, ptr %tmp, i64 %ncoi
  store i8 %nch, ptr %ncop, align 1
  %ncoi1 = add i64 %ncoi, 1
  store i64 %ncoi1, ptr %outi, align 8
  %ncj1 = add i64 %ncj, 1
  store i64 %ncj1, ptr %j, align 8
  br label %cf_ncopy_loop
cf_finish:
  %foi = load i64, ptr %outi, align 8
  %fnul = getelementptr inbounds i8, ptr %tmp, i64 %foi
  store i8 0, ptr %fnul, align 1
  %fcopy = add i64 %foi, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %buf, ptr nonnull align 1 %tmp, i64 %fcopy, i1 false)
  ret i64 %foi
append_dot0:
  %ap0 = getelementptr inbounds i8, ptr %buf, i64 %n
  store i8 46, ptr %ap0, align 1
  %adn1 = add nuw nsw i64 %n, 1 ; archx.proof kind=range value=%adn1 site=runtime detail=float-format scratch counters are bounded by the fixed 80-byte buffer and digit counts; increments fit i64
  %ap1 = getelementptr inbounds i8, ptr %buf, i64 %adn1
  store i8 48, ptr %ap1, align 1
  %adn2 = add nuw nsw i64 %n, 2 ; archx.proof kind=range value=%adn2 site=runtime detail=float-format scratch counters are bounded by the fixed 80-byte buffer and digit counts; increments fit i64
  %ap2 = getelementptr inbounds i8, ptr %buf, i64 %adn2
  store i8 0, ptr %ap2, align 1
  ret i64 %adn2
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

        if self.used_round_f64 {
            out.push_str(
                r#"
; AX-069: CPython-exact `round(x, ndigits)` for a finite/infinite/nan double. CPython rounds the
; *exact decimal expansion* of the binary double half-to-even; naive `x * 10**n` / `rint()` /
; `/ 10**n` gets ties and large values wrong (`round(2.675, 2) == 2.67`). We delegate the decimal
; conversion to snprintf("%.*f"), whose fixed-point rounding is exact and ties-to-even, and parse
; back with strtod (correctly rounded). For negative ndigits we round `x / 10**k` to an integer
; decimal string, append k zeros, and parse once, so the final value is still the correctly
; rounded double of the exact decimal multiple. No fast-math flags, no extra rounding steps.
define private fastcc double @archx_round_f64_ndigits(double %x, i64 %nd) nounwind {
entry:
  %bits = bitcast double %x to i64
  %ab = and i64 %bits, 9223372036854775807
  %signmask = and i64 %bits, -9223372036854775808
  %nonfinite = icmp uge i64 %ab, 9218868437227405312
  br i1 %nonfinite, label %retx, label %finite
finite:
  %hi = icmp sgt i64 %nd, 323
  br i1 %hi, label %retx, label %chk_lo
chk_lo:
  %lo = icmp slt i64 %nd, -308
  br i1 %lo, label %retzero, label %split
retzero:
  %zbits = bitcast i64 %signmask to double
  ret double %zbits
retx:
  ret double %x
split:
  %isneg_nd = icmp slt i64 %nd, 0
  br i1 %isneg_nd, label %negcase, label %poscase
poscase:
  %buf = alloca [768 x i8], align 16
  %nd32 = trunc i64 %nd to i32
  %n1 = call i32 (ptr, i64, ptr, ...) @snprintf(ptr nonnull %buf, i64 768, ptr nonnull @.fmt.precf, i32 %nd32, double %x)
  %r1 = call double @strtod(ptr nonnull %buf, ptr null)
  ret double %r1
negcase:
  ; AX-069: negative ndigits. CPython rounds the exact decimal expansion to a multiple of
  ; 10^k, ties-to-even. `%.30f` is an exact-enough fixed-point rendering: a double near
  ; the half-way point of a decimal decade differs from it by at least ~ulp/10^k ~= 1e-16,
  ; so 30 fractional digits capture every tie and every side of a tie; values with a
  ; fractional part below 1e-k are far below the half-way point. We then round the integer
  ; decimal digits directly instead of scaling by a (sometimes inexact) 10^k double, which
  ; used to shift the last ulp for large magnitudes.
  %buf2 = alloca [768 x i8], align 16
  %outb = alloca [768 x i8], align 16
  %idx = alloca i64, align 8
  %up = alloca i1, align 1
  %outi = alloca i64, align 8
  %keff = alloca i64, align 8
  %final_len = alloca i64, align 8
  %n2 = call i32 (ptr, i64, ptr, ...) @snprintf(ptr nonnull %buf2, i64 768, ptr nonnull @.fmt.f30, double %x)
  %nlen = sext i32 %n2 to i64
  store i64 0, ptr %idx, align 8
  br label %finddot_loop
finddot_loop:
  %div = load i64, ptr %idx, align 8
  %dmore = icmp slt i64 %div, %nlen
  br i1 %dmore, label %finddot_body, label %finddot_done
finddot_body:
  %dcp = getelementptr inbounds i8, ptr %buf2, i64 %div
  %dch = load i8, ptr %dcp, align 1
  store i64 %div, ptr %idx, align 8
  %isdot = icmp eq i8 %dch, 46
  br i1 %isdot, label %finddot_done, label %finddot_next
finddot_next:
  %div1 = add i64 %div, 1
  store i64 %div1, ptr %idx, align 8
  br label %finddot_loop
finddot_done:
  %dotpos = load i64, ptr %idx, align 8
  %b0 = load i8, ptr %buf2, align 1
  %isneg = icmp eq i8 %b0, 45
  %slen = select i1 %isneg, i64 1, i64 0
  %mlen = sub i64 %dotpos, %slen
  %k = sub i64 0, %nd
  %toobig = icmp sgt i64 %k, %mlen
  br i1 %toobig, label %zero_res, label %have_keep
have_keep:
  %keep = sub i64 %mlen, %k
  %fi = add i64 %slen, %keep
  %fcp = getelementptr inbounds i8, ptr %buf2, i64 %fi
  %fch = load i8, ptr %fcp, align 1
  store i1 false, ptr %up, align 1
  %lt5 = icmp ult i8 %fch, 53
  %gt5 = icmp ugt i8 %fch, 53
  br i1 %lt5, label %decided, label %chk_gt5
chk_gt5:
  br i1 %gt5, label %force_up, label %tie_scan_init
force_up:
  store i1 true, ptr %up, align 1
  br label %decided
tie_scan_init:
  %si = add i64 %fi, 1
  store i64 %si, ptr %idx, align 8
  br label %tie_loop
tie_loop:
  %ti = load i64, ptr %idx, align 8
  %tmore = icmp slt i64 %ti, %nlen
  br i1 %tmore, label %tie_body, label %tie_exact
tie_body:
  %tcp = getelementptr inbounds i8, ptr %buf2, i64 %ti
  %tch = load i8, ptr %tcp, align 1
  %tdot = icmp eq i8 %tch, 46
  %tzer = icmp eq i8 %tch, 48
  %tskip = or i1 %tdot, %tzer
  br i1 %tskip, label %tie_next, label %force_up2
tie_next:
  %ti1 = add i64 %ti, 1
  store i64 %ti1, ptr %idx, align 8
  br label %tie_loop
force_up2:
  store i1 true, ptr %up, align 1
  br label %decided
tie_exact:
  %keepz = icmp sle i64 %keep, 0
  br i1 %keepz, label %decided, label %tie_odd
tie_odd:
  %li0 = add i64 %slen, %keep
  %li = sub i64 %li0, 1
  %lcp = getelementptr inbounds i8, ptr %buf2, i64 %li
  %lch = load i8, ptr %lcp, align 1
  %o1 = icmp eq i8 %lch, 49
  %o3 = icmp eq i8 %lch, 51
  %o5 = icmp eq i8 %lch, 53
  %o7 = icmp eq i8 %lch, 55
  %o9 = icmp eq i8 %lch, 57
  %oa = or i1 %o1, %o3
  %ob = or i1 %oa, %o5
  %oc = or i1 %ob, %o7
  %od = or i1 %oc, %o9
  store i1 %od, ptr %up, align 1
  br label %decided
decided:
  %upi = load i1, ptr %up, align 1
  store i64 0, ptr %outi, align 8
  br i1 %isneg, label %put_sign, label %after_sign
put_sign:
  store i8 45, ptr %outb, align 1
  store i64 1, ptr %outi, align 8
  br label %after_sign
after_sign:
  %keepz2 = icmp eq i64 %keep, 0
  br i1 %keepz2, label %keep_zero, label %keep_pos
keep_zero:
  br i1 %upi, label %kz_up, label %kz_down
kz_down:
  %oi0 = load i64, ptr %outi, align 8
  %kzp0 = getelementptr inbounds i8, ptr %outb, i64 %oi0
  store i8 48, ptr %kzp0, align 1
  %kzlen0 = add i64 %oi0, 1
  store i64 %kzlen0, ptr %final_len, align 8
  br label %finish
kz_up:
  %oi1 = load i64, ptr %outi, align 8
  %kzp1 = getelementptr inbounds i8, ptr %outb, i64 %oi1
  store i8 49, ptr %kzp1, align 1
  %kzbase = add i64 %oi1, 1
  store i64 0, ptr %idx, align 8
  br label %kz_loop
kz_loop:
  %kzi = load i64, ptr %idx, align 8
  %kzm = icmp slt i64 %kzi, %k
  br i1 %kzm, label %kz_body, label %kz_done
kz_body:
  %kzpos = add i64 %kzbase, %kzi
  %kzpp = getelementptr inbounds i8, ptr %outb, i64 %kzpos
  store i8 48, ptr %kzpp, align 1
  %kzi1 = add i64 %kzi, 1
  store i64 %kzi1, ptr %idx, align 8
  br label %kz_loop
kz_done:
  %kzlen = add i64 %kzbase, %k
  store i64 %kzlen, ptr %final_len, align 8
  br label %finish
keep_pos:
  store i64 0, ptr %idx, align 8
  br label %copy_loop
copy_loop:
  %ci = load i64, ptr %idx, align 8
  %cmore = icmp slt i64 %ci, %keep
  br i1 %cmore, label %copy_body, label %copy_done
copy_body:
  %srcidx = add i64 %slen, %ci
  %srcp = getelementptr inbounds i8, ptr %buf2, i64 %srcidx
  %sch = load i8, ptr %srcp, align 1
  %coi = load i64, ptr %outi, align 8
  %dstidx = add i64 %coi, %ci
  %dstp = getelementptr inbounds i8, ptr %outb, i64 %dstidx
  store i8 %sch, ptr %dstp, align 1
  %ci1 = add i64 %ci, 1
  store i64 %ci1, ptr %idx, align 8
  br label %copy_loop
copy_done:
  %oi_base = load i64, ptr %outi, align 8
  store i64 %keep, ptr %keff, align 8
  br i1 %upi, label %inc_start, label %pos_finish_prep
inc_start:
  store i64 0, ptr %idx, align 8
  br label %inc_loop
inc_loop:
  %ij = load i64, ptr %idx, align 8
  %idone = icmp slt i64 %ij, %keep
  br i1 %idone, label %inc_body, label %inc_done
inc_body:
  %pos0 = add i64 %oi_base, %keep
  %pos1 = sub i64 %pos0, 1
  %pos = sub i64 %pos1, %ij
  %ip = getelementptr inbounds i8, ptr %outb, i64 %pos
  %ich = load i8, ptr %ip, align 1
  %is9 = icmp eq i8 %ich, 57
  br i1 %is9, label %inc_nine, label %inc_plus
inc_nine:
  store i8 48, ptr %ip, align 1
  %ij1 = add i64 %ij, 1
  store i64 %ij1, ptr %idx, align 8
  br label %inc_loop
inc_plus:
  %ich1 = add i8 %ich, 1
  store i8 %ich1, ptr %ip, align 1
  br label %pos_finish_prep
inc_done:
  store i64 %keep, ptr %idx, align 8
  br label %shift_loop
shift_loop:
  %st = load i64, ptr %idx, align 8
  %scont = icmp sgt i64 %st, 0
  br i1 %scont, label %shift_body, label %shift_done
shift_body:
  %sfrom = add i64 %oi_base, %st
  %sfrom1 = sub i64 %sfrom, 1
  %sfp = getelementptr inbounds i8, ptr %outb, i64 %sfrom1
  %sv = load i8, ptr %sfp, align 1
  %sto = add i64 %oi_base, %st
  %stp = getelementptr inbounds i8, ptr %outb, i64 %sto
  store i8 %sv, ptr %stp, align 1
  %st1 = sub i64 %st, 1
  store i64 %st1, ptr %idx, align 8
  br label %shift_loop
shift_done:
  %onep = getelementptr inbounds i8, ptr %outb, i64 %oi_base
  store i8 49, ptr %onep, align 1
  %keff1 = add i64 %keep, 1
  store i64 %keff1, ptr %keff, align 8
  br label %pos_finish_prep
pos_finish_prep:
  %kept = load i64, ptr %keff, align 8
  %base_len = add i64 %oi_base, %kept
  store i64 0, ptr %idx, align 8
  br label %pos_zloop
pos_zloop:
  %pzi = load i64, ptr %idx, align 8
  %pzm = icmp slt i64 %pzi, %k
  br i1 %pzm, label %pos_zbody, label %pos_zdone
pos_zbody:
  %pzi_pos = add i64 %base_len, %pzi
  %pzip = getelementptr inbounds i8, ptr %outb, i64 %pzi_pos
  store i8 48, ptr %pzip, align 1
  %pzi1 = add i64 %pzi, 1
  store i64 %pzi1, ptr %idx, align 8
  br label %pos_zloop
pos_zdone:
  %plen = add i64 %base_len, %k
  store i64 %plen, ptr %final_len, align 8
  br label %finish
zero_res:
  %zsign = select i1 %isneg, i64 1, i64 0
  br i1 %isneg, label %zr_neg, label %zr_both
zr_neg:
  store i8 45, ptr %outb, align 1
  br label %zr_both
zr_both:
  %zr0 = getelementptr inbounds i8, ptr %outb, i64 %zsign
  store i8 48, ptr %zr0, align 1
  %zr1 = add i64 %zsign, 1
  %zr1p = getelementptr inbounds i8, ptr %outb, i64 %zr1
  store i8 0, ptr %zr1p, align 1
  %zrval = call double @strtod(ptr nonnull %outb, ptr null)
  ret double %zrval
finish:
  %flen = load i64, ptr %final_len, align 8
  %fnul = getelementptr inbounds i8, ptr %outb, i64 %flen
  store i8 0, ptr %fnul, align 1
  %fval = call double @strtod(ptr nonnull %outb, ptr null)
  ret double %fval
}

"#,
            );
        }

        if self.used_cmp_i64_f64 {
            out.push_str(
                r#"
; AX-069: exact `int` vs `float` ordering (CPython compares the mathematical values, not the
; rounded doubles): returns -1 if n < f, 0 if equal, 1 if n > f, 2 if either is NaN. For
; |f| < 2^63 the double's truncation fits an i64; above that every integral double is larger
; than any i64, and below -2^63 every one is smaller. No UB: fptosi only runs after the range
; check, and the fraction is tested by comparing f against the exact integer cast back.
define private fastcc i64 @archx_cmp_i64_f64(i64 %n, double %f) nounwind {
entry:
  %unord = fcmp uno double %f, %f
  br i1 %unord, label %ret2, label %chk_inf
chk_inf:
  %bits = bitcast double %f to i64
  %absb = and i64 %bits, 9223372036854775807
  %isinf = icmp eq i64 %absb, 9218868437227405312
  br i1 %isinf, label %infcase, label %chk_hi
infcase:
  %neg = icmp slt i64 %bits, 0
  %ri = select i1 %neg, i64 1, i64 -1
  ret i64 %ri
chk_hi:
  %hi = fcmp oge double %f, 0x43E0000000000000
  br i1 %hi, label %retm1, label %chk_lo
chk_lo:
  %lo = fcmp olt double %f, 0xC3E0000000000000
  br i1 %lo, label %ret1, label %norm
norm:
  %it = fptosi double %f to i64
  %lt = icmp slt i64 %n, %it
  br i1 %lt, label %retm1, label %gtc
gtc:
  %gt = icmp sgt i64 %n, %it
  br i1 %gt, label %ret1, label %eqc
eqc:
  %fb = sitofp i64 %it to double
  %fgt = fcmp ogt double %f, %fb
  br i1 %fgt, label %retm1, label %flt
flt:
  %flt2 = fcmp olt double %f, %fb
  br i1 %flt2, label %ret1, label %ret0
ret2:
  ret i64 2
retm1:
  ret i64 -1
ret1:
  ret i64 1
ret0:
  ret i64 0
}

"#,
            );
        }

        if self.used_int_div_exact {
            out.push_str(
                r#"
; AX-069: exact `int / int` -> correctly rounded double for large operands. |a|,|b| <= 2^63
; are treated as unsigned magnitudes; the 53-bit quotient is produced by exact bitwise long
; division (never by rounding operands to double first), and the remainder decides the
; round-to-nearest-even increment. 0 / -b preserves the sign of zero. b is never 0 here.
define private fastcc double @archx_i64_div_to_f64(i64 %a, i64 %b) nounwind {
entry:
  %aneg = icmp slt i64 %a, 0
  %bneg = icmp slt i64 %b, 0
  %sign = xor i1 %aneg, %bneg
  %amag0 = sub i64 0, %a
  %amag = select i1 %aneg, i64 %amag0, i64 %a
  %bmag0 = sub i64 0, %b
  %bmag = select i1 %bneg, i64 %bmag0, i64 %b
  %iszero = icmp eq i64 %amag, 0
  br i1 %iszero, label %retzero, label %nz
retzero:
  %zb = select i1 %sign, i64 -9223372036854775808, i64 0
  %zd = bitcast i64 %zb to double
  ret double %zd
nz:
  %lza = call i64 @llvm.ctlz.i64(i64 %amag, i1 false)
  %la = sub i64 64, %lza
  %lzb = call i64 @llvm.ctlz.i64(i64 %bmag, i1 false)
  %lb = sub i64 64, %lzb
  %e0 = sub i64 %la, %lb
  %e0neg = icmp slt i64 %e0, 0
  br i1 %e0neg, label %cmp_neg, label %cmp_pos
cmp_pos:
  %bsh = shl i64 %bmag, %e0
  %ltp = icmp ult i64 %amag, %bsh
  br i1 %ltp, label %dec_e, label %have_e
cmp_neg:
  %ne = sub i64 0, %e0
  %ash = shl i64 %amag, %ne
  %ltn = icmp ult i64 %ash, %bmag
  br i1 %ltn, label %dec_e, label %have_e
dec_e:
  %e1 = sub i64 %e0, 1
  br label %have_e
have_e:
  %e = phi i64 [ %e0, %cmp_pos ], [ %e0, %cmp_neg ], [ %e1, %dec_e ]
  %s = sub i64 52, %e
  %sneg = icmp slt i64 %s, 0
  br i1 %sneg, label %small_den, label %big_num
small_den:
  %ns = sub i64 0, %s
  %den = shl i64 %bmag, %ns
  %qs = udiv i64 %amag, %den
  %rs = urem i64 %amag, %den
  br label %rounding
big_num:
  %s_ge64 = icmp sge i64 %s, 64
  br i1 %s_ge64, label %num_hi_only, label %num_split
num_split:
  %s_zero = icmp eq i64 %s, 0
  %loA = shl i64 %amag, %s
  br i1 %s_zero, label %num_s0, label %num_snz
num_s0:
  %s0_hi = phi i64 [ 0, %num_split ]
  br label %num_ready
num_snz:
  %inv = sub i64 64, %s
  %hiA = lshr i64 %amag, %inv
  br label %num_ready
num_hi_only:
  %hs = sub i64 %s, 64
  %hiB = shl i64 %amag, %hs
  br label %num_ready
num_ready:
  %nhi = phi i64 [ %s0_hi, %num_s0 ], [ %hiA, %num_snz ], [ %hiB, %num_hi_only ]
  %nlo = phi i64 [ %amag, %num_s0 ], [ %loA, %num_snz ], [ 0, %num_hi_only ]
  %hi_nz = icmp ne i64 %nhi, 0
  br i1 %hi_nz, label %msb_hi, label %msb_lo
msb_hi:
  %hz = call i64 @llvm.ctlz.i64(i64 %nhi, i1 false)
  %mh = sub i64 63, %hz
  %msb_h = add i64 %mh, 64
  br label %div_init
msb_lo:
  %lz = call i64 @llvm.ctlz.i64(i64 %nlo, i1 false)
  %msb_l = sub i64 63, %lz
  br label %div_init
div_init:
  %msb = phi i64 [ %msb_h, %msb_hi ], [ %msb_l, %msb_lo ]
  %qslot = alloca i64, align 8
  %rslot = alloca i64, align 8
  %islot = alloca i64, align 8
  store i64 0, ptr %qslot, align 8
  store i64 0, ptr %rslot, align 8
  store i64 %msb, ptr %islot, align 8
  br label %dloop
dloop:
  %iv = load i64, ptr %islot, align 8
  %ivneg = icmp slt i64 %iv, 0
  br i1 %ivneg, label %ddone, label %dbody
dbody:
  %in_lo = icmp ult i64 %iv, 64
  br i1 %in_lo, label %bit_lo, label %bit_hi
bit_lo:
  %bl = lshr i64 %nlo, %iv
  %bl1 = and i64 %bl, 1
  br label %bit_got
bit_hi:
  %bhv = sub i64 %iv, 64
  %bh = lshr i64 %nhi, %bhv
  %bh1 = and i64 %bh, 1
  br label %bit_got
bit_got:
  %bit = phi i64 [ %bl1, %bit_lo ], [ %bh1, %bit_hi ]
  %rv = load i64, ptr %rslot, align 8
  %rshift = shl i64 %rv, 1
  %rnew = or i64 %rshift, %bit
  %ge = icmp uge i64 %rnew, %bmag
  %rsub = sub i64 %rnew, %bmag
  %rnext = select i1 %ge, i64 %rsub, i64 %rnew
  store i64 %rnext, ptr %rslot, align 8
  %qold = load i64, ptr %qslot, align 8
  %qsh = shl i64 %qold, 1
  %qbit = zext i1 %ge to i64
  %qnew = or i64 %qsh, %qbit
  store i64 %qnew, ptr %qslot, align 8
  %iv1 = sub i64 %iv, 1
  store i64 %iv1, ptr %islot, align 8
  br label %dloop
ddone:
  %qb = load i64, ptr %qslot, align 8
  %rb = load i64, ptr %rslot, align 8
  br label %rounding
rounding:
  %q = phi i64 [ %qs, %small_den ], [ %qb, %ddone ]
  %r = phi i64 [ %rs, %small_den ], [ %rb, %ddone ]
  %denom = phi i64 [ %den, %small_den ], [ %bmag, %ddone ]
  %r2 = shl i64 %r, 1
  %r2gt = icmp ugt i64 %r2, %denom
  %r2eq = icmp eq i64 %r2, %denom
  %qodd0 = and i64 %q, 1
  %qodd = icmp ne i64 %qodd0, 0
  %tieup = and i1 %r2eq, %qodd
  %up = or i1 %r2gt, %tieup
  %up64 = zext i1 %up to i64
  %m = add i64 %q, %up64
  %carry = icmp eq i64 %m, 9007199254740992
  br i1 %carry, label %carry_e, label %no_carry_e
carry_e:
  %e2 = add i64 %e, 1
  br label %assemble_div
no_carry_e:
  br label %assemble_div
assemble_div:
  %ef = phi i64 [ %e2, %carry_e ], [ %e, %no_carry_e ]
  %mf = phi i64 [ 4503599627370496, %carry_e ], [ %m, %no_carry_e ]
  %expf = add i64 %ef, 1023
  %frac = and i64 %mf, 4503599627370495
  %expsh = shl i64 %expf, 52
  %magb = or i64 %expsh, %frac
  %sgnb = select i1 %sign, i64 -9223372036854775808, i64 0
  %bits = or i64 %magb, %sgnb
  %res = bitcast i64 %bits to double
  ret double %res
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
  %room = sub i64 %width, %len
  %fits = icmp sle i64 %room, 0
  br i1 %fits, label %ret_raw, label %build
ret_raw:
  ; Keep the ownership contract uniform for callers: even a no-op pad returns an owned copy,
  ; so codegen can drop every formatted result exactly once without aliasing the input.
  %cloned = call fastcc %ArchxStr @archx_str_clone(%ArchxStr %s)
  ret %ArchxStr %cloned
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
  %tot = add i64 %width, 1
  %buf = call ptr @malloc(i64 %tot)
  %isnull = icmp eq ptr %buf, null
  br i1 %isnull, label %oom, label %fill_left
oom:
  call void @archx_oom_fail()
  unreachable
fill_left:
  ; `align == 0` left-align, `align == 1` right-align, `align == 2` centre (extra on the right).
  %is_left = icmp eq i64 %align, 0
  br i1 %is_left, label %pad_right, label %chk_center
chk_center:
  %is_center = icmp eq i64 %align, 2
  br i1 %is_center, label %pad_center, label %pad_left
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
pad_center:
  %left_pad = lshr i64 %room, 1
  %right_pad = sub i64 %room, %left_pad
  call void @llvm.memset.p0.i64(ptr align 1 %buf, i8 %fill, i64 %left_pad, i1 false)
  %cbase = getelementptr inbounds i8, ptr %buf, i64 %left_pad
  call void @llvm.memcpy.p0.p0.i64(ptr align 1 %cbase, ptr align 1 %sptr, i64 %len, i1 false)
  %crbase = getelementptr inbounds i8, ptr %cbase, i64 %len
  call void @llvm.memset.p0.i64(ptr align 1 %crbase, i8 %fill, i64 %right_pad, i1 false)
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
  %sh = shl nuw i64 %b64, 32 ; archx.proof kind=range value=%sh site=runtime detail=archx_str_byte_at: zero-extended small prefix/byte shifted left 32 fits u64/i64
  %rw0 = or i64 %sh, 1
  %rs0 = insertvalue %ArchxStr poison, i64 %rw0, 0
  %rs1 = insertvalue %ArchxStr %rs0, i64 0, 1
  ret %ArchxStr %rs1
}

"#,
            );
        }

        if self.used_int_from_str {
            let block_start = out.len();
            out.push_str(
                r#"
define private fastcc i64 @archx_int_from_str(%ArchxStr %s, i64 %base) {
entry:
  %tmp = alloca [12 x i8], align 4
  %w0 = extractvalue %ArchxStr %s, 0
  %w1 = extractvalue %ArchxStr %s, 1
  %len = and i64 %w0, 4294967295
  %bvalid1 = icmp uge i64 %base, 2
  %bvalid2 = icmp ule i64 %base, 36
  %bvalid = and i1 %bvalid1, %bvalid2
  br i1 %bvalid, label %bprep, label %fail
bprep:
  %b8 = trunc i64 %base to i8
  %maxdiv = udiv i64 9223372036854775807, %base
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
  %lo_next = add nuw nsw i64 %lo, 1 ; archx.proof kind=range value=%lo_next site=runtime detail=parse loop bounds keep lo <= hi <= string length <= 2^32-1; +/-1 fits and acc*10 is guarded by acc <= 922337203685477580
  br label %trim_l
trim_r:
  %hi = phi i64 [ %len, %trim_l_chk ], [ %hi_prev, %trim_r_ws ]
  %hi_gt = icmp ugt i64 %hi, %lo
  br i1 %hi_gt, label %trim_r_chk, label %fail
trim_r_chk:
  %hi_prev = sub nuw nsw i64 %hi, 1 ; archx.proof kind=range value=%hi_prev site=runtime detail=parse loop bounds keep lo <= hi <= string length <= 2^32-1; +/-1 fits and acc*10 is guarded by acc <= 922337203685477580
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
  %lo_plus1 = add nuw nsw i64 %lo, 1 ; archx.proof kind=range value=%lo_plus1 site=runtime detail=parse loop bounds keep lo <= hi <= string length <= 2^32-1; +/-1 fits and acc*10 is guarded by acc <= 922337203685477580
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
  %idx_p1 = add nuw nsw i64 %idx, 1 ; archx.proof kind=range value=%idx_p1 site=runtime detail=parse loop bounds keep lo <= hi <= string length <= 2^32-1; +/-1 fits and acc*10 is guarded by acc <= 922337203685477580
  %not_end = icmp ult i64 %idx_p1, %hi
  %us_ok = and i1 %has_d, %not_end
  br i1 %us_ok, label %us_adv, label %fail
us_adv:
  br label %loop_next
chk_dig:
  %dsub = sub i8 %dc, 48
  %dec_ok = icmp ult i8 %dsub, 10
  %low = sub i8 %dc, 97
  %low_ok = icmp ult i8 %low, 26
  %lowv = add i8 %low, 10
  %upc = sub i8 %dc, 65
  %upc_ok = icmp ult i8 %upc, 26
  %upcv = add i8 %upc, 10
  %not_dec = xor i1 %dec_ok, true
  %dv1 = select i1 %dec_ok, i8 %dsub, i8 %lowv
  %use_low = and i1 %not_dec, %low_ok
  %dv2 = select i1 %use_low, i8 %lowv, i8 %dv1
  %use_up = and i1 %not_dec, %upc_ok
  %dval = select i1 %use_up, i8 %upcv, i8 %dv2
  %dig_ok = icmp ult i8 %dval, %b8
  br i1 %dig_ok, label %mul_add, label %fail
mul_add:
  %ovf_mul = icmp ugt i64 %acc, %maxdiv
  br i1 %ovf_mul, label %fail, label %do_add
do_add:
  %m = mul nuw i64 %acc, %base ; archx.proof kind=no-overflow value=%m site=runtime detail=guard acc <= floor((2^63-1)/base) dominates acc*base; product <= 2^63-1 fits i64
  %d64 = zext i8 %dval to i64
  %cand = add i64 %m, %d64
  %ovf_add = icmp ult i64 %cand, %m
  %ovf_lim = icmp ugt i64 %cand, %limit
  %bad_add = or i1 %ovf_add, %ovf_lim
  br i1 %bad_add, label %fail, label %dig_ok_blk
dig_ok_blk:
  br label %loop_next
loop_next:
  %acc_next = phi i64 [ %acc, %us_adv ], [ %cand, %dig_ok_blk ]
  %has_d_next = phi i1 [ %has_d, %us_adv ], [ true, %dig_ok_blk ]
  %idx_next = add nuw nsw i64 %idx, 1 ; archx.proof kind=range value=%idx_next site=runtime detail=parse loop bounds keep lo <= hi <= string length <= 2^32-1; +/-1 fits and acc*10 is guarded by acc <= 922337203685477580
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
            if self.is_compat() {
                let old = "fail:\n  call void @archx_parse_fail()\n  unreachable";
                let msg_len = "invalid literal for int() with base 10: ".len();
                let new = format!(
                    "fail:\n  call fastcc void @archx_exc_raise_parse(%ArchxStr %s, ptr @.exc.msg.intprefix, i64 {msg_len})\n  ret i64 0"
                );
                let seg = out[block_start..].replacen(old, &new, 1);
                out.truncate(block_start);
                out.push_str(&seg);
            }
        }

        if self.used_float_from_str {
            let block_start = out.len();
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
  %lo_next = add nuw nsw i64 %lo, 1 ; archx.proof kind=range value=%lo_next site=runtime detail=parse loop bounds keep lo <= hi <= string length <= 2^32-1; differences/sums of bounded lengths fit i64
  br label %trim_l
trim_r:
  %hi = phi i64 [ %len, %trim_l_chk ], [ %hi_prev, %trim_r_ws ]
  %hi_gt = icmp ugt i64 %hi, %lo
  br i1 %hi_gt, label %trim_r_chk, label %fail
trim_r_chk:
  %hi_prev = sub nuw nsw i64 %hi, 1 ; archx.proof kind=range value=%hi_prev site=runtime detail=parse loop bounds keep lo <= hi <= string length <= 2^32-1; differences/sums of bounded lengths fit i64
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
  %tlen = sub nuw nsw i64 %hi, %lo ; archx.proof kind=range value=%tlen site=runtime detail=parse loop bounds keep lo <= hi <= string length <= 2^32-1; differences/sums of bounded lengths fit i64
  %fits_s = icmp ult i64 %tlen, 63
  br i1 %fits_s, label %use_stack, label %use_heap
use_stack:
  br label %copy_clean
use_heap:
  %asz = add nuw nsw i64 %tlen, 1 ; archx.proof kind=range value=%asz site=runtime detail=parse loop bounds keep lo <= hi <= string length <= 2^32-1; differences/sums of bounded lengths fit i64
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
  %di_inc = add nuw nsw i64 %di, 1 ; archx.proof kind=range value=%di_inc site=runtime detail=parse loop bounds keep lo <= hi <= string length <= 2^32-1; differences/sums of bounded lengths fit i64
  br label %cloop_step
cloop_step:
  %di_next = phi i64 [ %di, %skip_us ], [ %di_inc, %write_c ]
  %si_next = add nuw nsw i64 %si, 1 ; archx.proof kind=range value=%si_next site=runtime detail=parse loop bounds keep lo <= hi <= string length <= 2^32-1; differences/sums of bounded lengths fit i64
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
            if self.is_compat() {
                let old = "fail:\n  call void @archx_parse_fail()\n  unreachable";
                let msg_len = "could not convert string to float: ".len();
                let new = format!(
                    "fail:\n  call fastcc void @archx_exc_raise_parse(%ArchxStr %s, ptr @.exc.msg.floatprefix, i64 {msg_len})\n  ret double 0.0"
                );
                let seg = out[block_start..].replacen(old, &new, 1);
                out.truncate(block_start);
                out.push_str(&seg);
            }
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
  %ncap = shl nuw nsw i64 %cap, 1 ; archx.proof kind=range value=%ncap site=runtime detail=capacity guard cap < 2^30 before doubling keeps cap << 1 <= 2^31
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
  %len_next = add nuw nsw i64 %len, 1 ; archx.proof kind=range value=%len_next site=runtime detail=input capacity guard (cap < 2^30 before doubling) and len < cap keep increments/decrements within i64
  br label %read_loop
strip_cr:
  %has_len = icmp sgt i64 %len, 0
  br i1 %has_len, label %chk_cr, label %finish
chk_cr:
  %lm1 = sub nuw nsw i64 %len, 1 ; archx.proof kind=range value=%lm1 site=runtime detail=input capacity guard (cap < 2^30 before doubling) and len < cap keep increments/decrements within i64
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
