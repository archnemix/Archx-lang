//! The `@archx_bigint_*` helper definitions as one LLVM-IR text constant.
//!
//! Split out of `runtime_bigint.rs`: pure data, consumed by
//! `Codegen::emit_bigint_runtime` via `emit_referenced_segments`.

/// One `define` per bigint helper, emitted per-helper by `emit_bigint_runtime` (split at `define`
/// boundaries by `emit_referenced_segments`). The trailing `declare` lines are LLVM intrinsic
/// prototypes used by whichever segments survive; the emitter re-attaches them at the end.
pub(super) const BIGINT_DEFINES: &str =
    r#"
; ---- bigint (AX-027): %ArchxBig = { i64 small, ptr heap } --------------------

define private ptr @archx_big_alloc(i64 %n) {
entry:
  %bytes = mul i64 %n, 8
  %total = add i64 %bytes, 8
  %p = call noalias ptr @malloc(i64 %total)
  %isnull = icmp eq ptr %p, null
  br i1 %isnull, label %oom, label %ok
oom:
  call void @archx_oom_fail()
  unreachable
ok:
  ret ptr %p
}

; Heap form of a value, borrowing an existing heap pointer or copying a small one.
; The result must not be freed unless it was freshly allocated (i.e. the input was small).
define private fastcc ptr @archx_big_promote(%ArchxBig %a) {
entry:
  %h = extractvalue %ArchxBig %a, 1
  %isnull = icmp eq ptr %h, null
  br i1 %isnull, label %mk, label %ret
mk:
  %v = extractvalue %ArchxBig %a, 0
  %p = call ptr @archx_big_alloc(i64 1)
  %mag = call i64 @llvm.abs.i64(i64 %v, i1 false)
  %lp = getelementptr i64, ptr %p, i64 1
  store i64 %mag, ptr %lp, align 8
  %iszero = icmp eq i64 %v, 0
  %isneg = icmp slt i64 %v, 0
  %n = select i1 %iszero, i64 0, i64 1
  %sn = sub i64 0, %n
  %ln = select i1 %isneg, i64 %sn, i64 %n
  store i64 %ln, ptr %p, align 8
  ret ptr %p
ret:
  ret ptr %h
}

; Free the promote result only when it was freshly made.
define private fastcc void @archx_big_maybe_free(ptr %h, i1 %fresh) {
entry:
  br i1 %fresh, label %go, label %done
go:
  call void @free(ptr %h)
  ret void
done:
  ret void
}

; Effective limb count (strips zero top limbs; reads only).
define private fastcc i64 @archx_big_mag_len(ptr %a, i64 %n) {
entry:
  %i = alloca i64, align 8
  store i64 %n, ptr %i, align 8
  br label %loop
loop:
  %iv = load i64, ptr %i, align 8
  %big = icmp sgt i64 %iv, 1
  br i1 %big, label %chk, label %fin
chk:
  %lp = getelementptr i64, ptr %a, i64 %iv
  %lv = load i64, ptr %lp, align 8
  %isz = icmp eq i64 %lv, 0
  br i1 %isz, label %dec, label %fin
dec:
  %im1 = sub i64 %iv, 1
  store i64 %im1, ptr %i, align 8
  br label %loop
fin:
  %rv = load i64, ptr %i, align 8
  ret i64 %rv
}

; Compare magnitudes: limb counts %an / %bn are absolute. Returns -1, 0 or 1.
define private fastcc i64 @archx_big_mag_cmp(ptr %a, i64 %an, ptr %b, i64 %bn) {
entry:
  %gt = icmp sgt i64 %an, %bn
  br i1 %gt, label %ret1, label %chk_lt
chk_lt:
  %lt = icmp slt i64 %an, %bn
  br i1 %lt, label %retm1, label %init
init:
  %i = alloca i64, align 8
  store i64 %an, ptr %i, align 8
  br label %loop
loop:
  %iv = load i64, ptr %i, align 8
  %cont = icmp sgt i64 %iv, 0
  br i1 %cont, label %body, label %ret0
body:
  %im1 = sub i64 %iv, 1
  store i64 %im1, ptr %i, align 8
  %ap = getelementptr i64, ptr %a, i64 %iv
  %bp = getelementptr i64, ptr %b, i64 %iv
  %av = load i64, ptr %ap, align 8
  %bv = load i64, ptr %bp, align 8
  %agt = icmp ugt i64 %av, %bv
  br i1 %agt, label %ret1, label %chk_lt2
chk_lt2:
  %alt = icmp ult i64 %av, %bv
  br i1 %alt, label %retm1, label %loop
ret1:
  ret i64 1
retm1:
  ret i64 -1
ret0:
  ret i64 0
}

; Normalize a freshly computed magnitude buffer: trims zero top limbs and maps a single zero limb
; to length 0 (canonical zero). Writes the (positive) length word and returns the buffer.
define private fastcc ptr @archx_big_mag_finish(ptr %r, i64 %n) {
entry:
  %eff = call fastcc i64 @archx_big_mag_len(ptr %r, i64 %n)
  %is1 = icmp eq i64 %eff, 1
  br i1 %is1, label %chk0, label %store
chk0:
  %l0p = getelementptr i64, ptr %r, i64 1
  %l0 = load i64, ptr %l0p, align 8
  %isz = icmp eq i64 %l0, 0
  br i1 %isz, label %zero, label %store
zero:
  store i64 0, ptr %r, align 8
  ret ptr %r
store:
  store i64 %eff, ptr %r, align 8
  ret ptr %r
}

; Magnitude add: fresh normalized buffer, positive length word.
define private fastcc ptr @archx_big_mag_add(ptr %a, i64 %an, ptr %b, i64 %bn) {
entry:
  %sw = icmp slt i64 %an, %bn
  %a2 = select i1 %sw, ptr %b, ptr %a
  %b2 = select i1 %sw, ptr %a, ptr %b
  %an2 = select i1 %sw, i64 %bn, i64 %an
  %bn2 = select i1 %sw, i64 %an, i64 %bn
  %rn1 = add i64 %an2, 1
  %r = call ptr @archx_big_alloc(i64 %rn1)
  %i = alloca i64, align 8
  %carry = alloca i64, align 8
  store i64 0, ptr %i, align 8
  store i64 0, ptr %carry, align 8
  br label %loop
loop:
  %iv = load i64, ptr %i, align 8
  %done = icmp sge i64 %iv, %an2
  br i1 %done, label %tail, label %body
body:
  %api = add i64 %iv, 1
  %ap = getelementptr i64, ptr %a2, i64 %api
  %av = load i64, ptr %ap, align 8
  %hasb = icmp slt i64 %iv, %bn2
  br i1 %hasb, label %lb, label %nolb
lb:
  %bpi = add i64 %iv, 1
  %bp = getelementptr i64, ptr %b2, i64 %bpi
  %bv1 = load i64, ptr %bp, align 8
  br label %sum
nolb:
  br label %sum
sum:
  %bv = phi i64 [ %bv1, %lb ], [ 0, %nolb ]
  %s0 = call { i64, i1 } @llvm.uadd.with.overflow.i64(i64 %av, i64 %bv)
  %s1 = extractvalue { i64, i1 } %s0, 0
  %c1 = extractvalue { i64, i1 } %s0, 1
  %c0 = load i64, ptr %carry, align 8
  %s2 = call { i64, i1 } @llvm.uadd.with.overflow.i64(i64 %s1, i64 %c0)
  %s3 = extractvalue { i64, i1 } %s2, 0
  %c2 = extractvalue { i64, i1 } %s2, 1
  %c3 = zext i1 %c1 to i64
  %c4 = zext i1 %c2 to i64
  %c5 = or i64 %c3, %c4
  store i64 %c5, ptr %carry, align 8
  %rpi = add i64 %iv, 1
  %rp = getelementptr i64, ptr %r, i64 %rpi
  store i64 %s3, ptr %rp, align 8
  %inext = add i64 %iv, 1
  store i64 %inext, ptr %i, align 8
  br label %loop
tail:
  %cf = load i64, ptr %carry, align 8
  %tpi = add i64 %an2, 1
  %tp = getelementptr i64, ptr %r, i64 %tpi
  store i64 %cf, ptr %tp, align 8
  %res = call fastcc ptr @archx_big_mag_finish(ptr %r, i64 %rn1)
  ret ptr %res
}

; Magnitude subtract: requires |a| >= |b|. Fresh normalized buffer.
define private fastcc ptr @archx_big_mag_sub(ptr %a, i64 %an, ptr %b, i64 %bn) {
entry:
  %r = call ptr @archx_big_alloc(i64 %an)
  %i = alloca i64, align 8
  %bor = alloca i64, align 8
  store i64 0, ptr %i, align 8
  store i64 0, ptr %bor, align 8
  br label %loop
loop:
  %iv = load i64, ptr %i, align 8
  %done = icmp sge i64 %iv, %an
  br i1 %done, label %tail, label %body
body:
  %api = add i64 %iv, 1
  %ap = getelementptr i64, ptr %a, i64 %api
  %av = load i64, ptr %ap, align 8
  %hasb = icmp slt i64 %iv, %bn
  br i1 %hasb, label %lb, label %nolb
lb:
  %bpi = add i64 %iv, 1
  %bp = getelementptr i64, ptr %b, i64 %bpi
  %bv1 = load i64, ptr %bp, align 8
  br label %sum
nolb:
  br label %sum
sum:
  %bv = phi i64 [ %bv1, %lb ], [ 0, %nolb ]
  %s0 = call { i64, i1 } @llvm.usub.with.overflow.i64(i64 %av, i64 %bv)
  %d0 = extractvalue { i64, i1 } %s0, 0
  %b1o = extractvalue { i64, i1 } %s0, 1
  %bw = load i64, ptr %bor, align 8
  %s2 = call { i64, i1 } @llvm.usub.with.overflow.i64(i64 %d0, i64 %bw)
  %d1 = extractvalue { i64, i1 } %s2, 0
  %b2o = extractvalue { i64, i1 } %s2, 1
  %b3 = zext i1 %b1o to i64
  %b4 = zext i1 %b2o to i64
  %b5 = or i64 %b3, %b4
  store i64 %b5, ptr %bor, align 8
  %rpi = add i64 %iv, 1
  %rp = getelementptr i64, ptr %r, i64 %rpi
  store i64 %d1, ptr %rp, align 8
  %inext = add i64 %iv, 1
  store i64 %inext, ptr %i, align 8
  br label %loop
tail:
  %res = call fastcc ptr @archx_big_mag_finish(ptr %r, i64 %an)
  ret ptr %res
}

; Magnitude multiply (schoolbook, comba limb products split at 2^63): fresh normalized buffer.
define private fastcc ptr @archx_big_mag_mul(ptr %a, i64 %an, ptr %b, i64 %bn) {
entry:
  %rn = add i64 %an, %bn
  %r = call ptr @archx_big_alloc(i64 %rn)
  ; zero the limb area
  %zi = alloca i64, align 8
  store i64 0, ptr %zi, align 8
  br label %zloop
zloop:
  %zv = load i64, ptr %zi, align 8
  %zdone = icmp sge i64 %zv, %rn
  br i1 %zdone, label %outer, label %zbody
zbody:
  %zpi = add i64 %zv, 1
  %zp = getelementptr i64, ptr %r, i64 %zpi
  store i64 0, ptr %zp, align 8
  %znext = add i64 %zv, 1
  store i64 %znext, ptr %zi, align 8
  br label %zloop
outer:
  %i = alloca i64, align 8
  store i64 0, ptr %i, align 8
  br label %oloop
oloop:
  %iv = load i64, ptr %i, align 8
  %odone = icmp sge i64 %iv, %an
  br i1 %odone, label %fin, label %obody
obody:
  %api = add i64 %iv, 1
  %ap = getelementptr i64, ptr %a, i64 %api
  %av = load i64, ptr %ap, align 8
  %j = alloca i64, align 8
  ; Carry is hi:lo (u64 each) — products/sums are split at 2^63 so no i128 or carry flags.
  %cahi = alloca i64, align 8
  %calo = alloca i64, align 8
  store i64 0, ptr %j, align 8
  store i64 0, ptr %cahi, align 8
  store i64 0, ptr %calo, align 8
  br label %iloop
iloop:
  %jv = load i64, ptr %j, align 8
  %jdone = icmp sge i64 %jv, %bn
  br i1 %jdone, label %itail, label %ibody
ibody:
  %bpi = add i64 %jv, 1
  %bp = getelementptr i64, ptr %b, i64 %bpi
  %bv = load i64, ptr %bp, align 8
  %ij = add i64 %iv, %jv
  %rpi = add i64 %ij, 1
  %rp = getelementptr i64, ptr %r, i64 %rpi
  %rv = load i64, ptr %rp, align 8
  ; limb product av*bv via 32-bit halves (comba)
  %alo32 = and i64 %av, 4294967295
  %ahi32 = lshr i64 %av, 32
  %blo32 = and i64 %bv, 4294967295
  %bhi32 = lshr i64 %bv, 32
  %pp0 = mul i64 %alo32, %blo32
  %pp1 = mul i64 %ahi32, %blo32
  %pp2 = mul i64 %alo32, %bhi32
  %pp3 = mul i64 %ahi32, %bhi32
  %m0 = lshr i64 %pp0, 32
  %m1 = and i64 %pp1, 4294967295
  %m2 = add i64 %m0, %m1
  %m3 = and i64 %pp2, 4294967295
  %m4 = add i64 %m2, %m3
  %p_lo0 = shl i64 %m4, 32
  %p_lo1 = and i64 %pp0, 4294967295
  %p_lo = or i64 %p_lo0, %p_lo1
  %c0a = lshr i64 %m4, 32
  %c0b = lshr i64 %pp1, 32
  %c0c = lshr i64 %pp2, 32
  %c0d = add i64 %c0b, %c0c
  %c0e = add i64 %c0d, %c0a
  %p_hi = add i64 %pp3, %c0e
  ; limb = (p_lo + rv + C) mod 2^64, newC = p_hi + overflow + (C >> 64), with the carry C
  ; held as (cahi:calo) = cahi*2^63 + calo. Two wrapped adds detect their own overflow.
  %clov = load i64, ptr %calo, align 8
  %chiv = load i64, ptr %cahi, align 8
  %cbit = and i64 %chiv, 1
  %cbith = shl i64 %cbit, 63
  %cm64 = or i64 %cbith, %clov
  %s0 = add i64 %p_lo, %rv
  %s0c = icmp ult i64 %s0, %p_lo
  %s0ca = zext i1 %s0c to i64
  %s1 = add i64 %s0, %cm64
  %s1c = icmp ult i64 %s1, %s0
  %s1ca = zext i1 %s1c to i64
  %lowcy = add i64 %s0ca, %s1ca
  store i64 %s1, ptr %rp, align 8
  ; newC = p_hi + lowcy + (chiv >> 1), accumulated 63-split so nothing wraps
  %chi64 = lshr i64 %chiv, 1
  %tadd = add i64 %lowcy, %chi64
  %phlo = and i64 %p_hi, 9223372036854775807
  %phhi = lshr i64 %p_hi, 63
  %talo = and i64 %tadd, 9223372036854775807
  %tahi = lshr i64 %tadd, 63
  %sa = add i64 %phlo, %talo
  %sac = lshr i64 %sa, 63
  %nclo = and i64 %sa, 9223372036854775807
  %nchi0 = add i64 %phhi, %tahi
  %nchi = add i64 %nchi0, %sac
  store i64 %nchi, ptr %cahi, align 8
  store i64 %nclo, ptr %calo, align 8
  %jnext = add i64 %jv, 1
  store i64 %jnext, ptr %j, align 8
  br label %iloop
itail:
  %cfh = load i64, ptr %cahi, align 8
  %cfl = load i64, ptr %calo, align 8
  %cfh1 = shl i64 %cfh, 63
  %cfin = or i64 %cfh1, %cfl
  %ib = add i64 %iv, %bn
  %cpi = add i64 %ib, 1
  %cp = getelementptr i64, ptr %r, i64 %cpi
  store i64 %cfin, ptr %cp, align 8
  %inext = add i64 %iv, 1
  store i64 %inext, ptr %i, align 8
  br label %oloop
fin:
  %res = call fastcc ptr @archx_big_mag_finish(ptr %r, i64 %rn)
  ret ptr %res
}

; Magnitude divide by a single nonzero limb: fresh normalized quotient + u64 remainder.
define private fastcc { ptr, i64 } @archx_big_mag_divmod_small(ptr %a, i64 %an, i64 %d) {
entry:
  %q = call ptr @archx_big_alloc(i64 %an)
  %i = alloca i64, align 8
  ; Bit-serial long division: 64 iterations per limb, every intermediate a plain u64.
  ; d is the divisor magnitude as raw bits (callers pass |d|, so i64::MIN reads as 2^63);
  ; the invariant r < d <= 2^63 keeps r*2+1 inside u64.
  %r = alloca i64, align 8
  %bit = alloca i64, align 8
  %qd_acc = alloca i64, align 8
  store i64 %an, ptr %i, align 8
  store i64 0, ptr %r, align 8
  br label %loop
loop:
  %iv = load i64, ptr %i, align 8
  %cont = icmp sgt i64 %iv, 0
  br i1 %cont, label %body, label %fin
body:
  %im1 = sub i64 %iv, 1
  store i64 %im1, ptr %i, align 8
  %ap = getelementptr i64, ptr %a, i64 %iv
  %av = load i64, ptr %ap, align 8
  store i64 64, ptr %bit, align 8
  store i64 0, ptr %qd_acc, align 8
  br label %bitloop
bitloop:
  %bv = load i64, ptr %bit, align 8
  %bcont = icmp sgt i64 %bv, 0
  br i1 %bcont, label %bitbody, label %bitfin
bitbody:
  %bm1 = sub i64 %bv, 1
  store i64 %bm1, ptr %bit, align 8
  %rv = load i64, ptr %r, align 8
  %r2 = shl i64 %rv, 1
  %shf = lshr i64 %av, %bm1
  %b1 = and i64 %shf, 1
  %rn = add i64 %r2, %b1
  %ge = icmp uge i64 %rn, %d
  %rsub = sub i64 %rn, %d
  %rfin = select i1 %ge, i64 %rsub, i64 %rn
  store i64 %rfin, ptr %r, align 8
  %qb = zext i1 %ge to i64
  %qsh = shl i64 %qb, %bm1
  %qa = load i64, ptr %qd_acc, align 8
  %qn2 = or i64 %qa, %qsh
  store i64 %qn2, ptr %qd_acc, align 8
  br label %bitloop
bitfin:
  %qd = load i64, ptr %qd_acc, align 8
  %qp = getelementptr i64, ptr %q, i64 %iv
  store i64 %qd, ptr %qp, align 8
  br label %loop
fin:
  %qn = call fastcc ptr @archx_big_mag_finish(ptr %q, i64 %an)
  %rf = load i64, ptr %r, align 8
  %out0 = insertvalue { ptr, i64 } poison, ptr %qn, 0
  %out1 = insertvalue { ptr, i64 } %out0, i64 %rf, 1
  ret { ptr, i64 } %out1
}

; In-place magnitude subtract (requires r >= b over r's fixed %rn slots).
define private fastcc void @archx_big_mag_sub_ip(ptr %r, i64 %rn, ptr %b, i64 %bn) {
entry:
  %i = alloca i64, align 8
  %bor = alloca i64, align 8
  store i64 0, ptr %i, align 8
  store i64 0, ptr %bor, align 8
  br label %loop
loop:
  %iv = load i64, ptr %i, align 8
  %done = icmp sge i64 %iv, %rn
  br i1 %done, label %fin, label %body
body:
  %api = add i64 %iv, 1
  %rp = getelementptr i64, ptr %r, i64 %api
  %av = load i64, ptr %rp, align 8
  %hasb = icmp slt i64 %iv, %bn
  br i1 %hasb, label %lb, label %nolb
lb:
  %bpi = add i64 %iv, 1
  %bp = getelementptr i64, ptr %b, i64 %bpi
  %bv1 = load i64, ptr %bp, align 8
  br label %sum
nolb:
  br label %sum
sum:
  %bv = phi i64 [ %bv1, %lb ], [ 0, %nolb ]
  %s0 = call { i64, i1 } @llvm.usub.with.overflow.i64(i64 %av, i64 %bv)
  %d0 = extractvalue { i64, i1 } %s0, 0
  %b1o = extractvalue { i64, i1 } %s0, 1
  %bw = load i64, ptr %bor, align 8
  %s2 = call { i64, i1 } @llvm.usub.with.overflow.i64(i64 %d0, i64 %bw)
  %d1 = extractvalue { i64, i1 } %s2, 0
  %b2o = extractvalue { i64, i1 } %s2, 1
  %b3 = zext i1 %b1o to i64
  %b4 = zext i1 %b2o to i64
  %b5 = or i64 %b3, %b4
  store i64 %b5, ptr %bor, align 8
  store i64 %d1, ptr %rp, align 8
  %inext = add i64 %iv, 1
  store i64 %inext, ptr %i, align 8
  br label %loop
fin:
  ret void
}

; General magnitude divmod (bitwise long division): fresh q (up to %an limbs) and r.
define private fastcc { ptr, ptr } @archx_big_mag_divmod(ptr %a, i64 %an, ptr %b, i64 %bn) {
entry:
  %q = call ptr @archx_big_alloc(i64 %an)
  %rn1 = add i64 %an, 1
  %r = call ptr @archx_big_alloc(i64 %rn1)
  ; zero q and r limb areas
  %zi = alloca i64, align 8
  store i64 0, ptr %zi, align 8
  br label %zloop
zloop:
  %zv = load i64, ptr %zi, align 8
  %zdone = icmp sge i64 %zv, %rn1
  br i1 %zdone, label %zq, label %zbody
zbody:
  %zrpi = add i64 %zv, 1
  %zrp = getelementptr i64, ptr %r, i64 %zrpi
  store i64 0, ptr %zrp, align 8
  %hasq = icmp slt i64 %zv, %an
  br i1 %hasq, label %zqb, label %znext
zqb:
  %zqp = getelementptr i64, ptr %q, i64 %zrpi
  store i64 0, ptr %zqp, align 8
  br label %znext
znext:
  %ziv = add i64 %zv, 1
  store i64 %ziv, ptr %zi, align 8
  br label %zloop
zq:
  %nbits = mul i64 %an, 64
  %k = alloca i64, align 8
  store i64 %nbits, ptr %k, align 8
  br label %kloop
kloop:
  %kv = load i64, ptr %k, align 8
  %kcont = icmp sgt i64 %kv, 0
  br i1 %kcont, label %kbody, label %kfin
kbody:
  %km1 = sub i64 %kv, 1
  store i64 %km1, ptr %k, align 8
  ; r <<= 1 over rn1 slots
  %t = alloca i64, align 8
  %cry = alloca i64, align 8
  store i64 0, ptr %t, align 8
  store i64 0, ptr %cry, align 8
  br label %shloop
shloop:
  %tv = load i64, ptr %t, align 8
  %tdone = icmp sge i64 %tv, %rn1
  br i1 %tdone, label %shdone, label %shbody
shbody:
  %tpi = add i64 %tv, 1
  %tp = getelementptr i64, ptr %r, i64 %tpi
  %v = load i64, ptr %tp, align 8
  %cout = lshr i64 %v, 63
  %cin = load i64, ptr %cry, align 8
  %v1 = shl i64 %v, 1
  %v2 = or i64 %v1, %cin
  store i64 %v2, ptr %tp, align 8
  store i64 %cout, ptr %cry, align 8
  %tnext = add i64 %tv, 1
  store i64 %tnext, ptr %t, align 8
  br label %shloop
shdone:
  ; set bit 0 of r to bit km1 of a
  %limbix = udiv i64 %km1, 64
  %bitix = urem i64 %km1, 64
  %alpi = add i64 %limbix, 1
  %alp = getelementptr i64, ptr %a, i64 %alpi
  %alv = load i64, ptr %alp, align 8
  %bit = lshr i64 %alv, %bitix
  %bit1 = and i64 %bit, 1
  %r1p = getelementptr i64, ptr %r, i64 1
  %r1v = load i64, ptr %r1p, align 8
  %r1n = or i64 %r1v, %bit1
  store i64 %r1n, ptr %r1p, align 8
  ; if r >= b: r -= b and set q bit
  %reff = call fastcc i64 @archx_big_mag_len(ptr %r, i64 %rn1)
  %cmp = call fastcc i64 @archx_big_mag_cmp(ptr %r, i64 %reff, ptr %b, i64 %bn)
  %ge = icmp sge i64 %cmp, 0
  br i1 %ge, label %sub, label %kloop
sub:
  call fastcc void @archx_big_mag_sub_ip(ptr %r, i64 %rn1, ptr %b, i64 %bn)
  %one = shl i64 1, %bitix
  %qpi = add i64 %limbix, 1
  %qp = getelementptr i64, ptr %q, i64 %qpi
  %qv = load i64, ptr %qp, align 8
  %qn = or i64 %qv, %one
  store i64 %qn, ptr %qp, align 8
  br label %kloop
kfin:
  %qf = call fastcc ptr @archx_big_mag_finish(ptr %q, i64 %an)
  %rf = call fastcc ptr @archx_big_mag_finish(ptr %r, i64 %rn1)
  %out0 = insertvalue { ptr, ptr } poison, ptr %qf, 0
  %out1 = insertvalue { ptr, ptr } %out0, ptr %rf, 1
  ret { ptr, ptr } %out1
}

; Signed add of two heap forms (when %negb, %b is subtracted). Fresh result buffer; inputs
; untouched. Applies the sign to the result's length word.
define private fastcc ptr @archx_big_sadd(ptr %a, ptr %b, i1 %negb) {
entry:
  %al = load i64, ptr %a, align 8
  %bl0 = load i64, ptr %b, align 8
  %bln = sub i64 0, %bl0
  %bl = select i1 %negb, i64 %bln, i64 %bl0
  %an = call i64 @llvm.abs.i64(i64 %al, i1 false)
  %bn = call i64 @llvm.abs.i64(i64 %bl, i1 false)
  %aneg = icmp slt i64 %al, 0
  %bneg = icmp slt i64 %bl, 0
  %samesign = icmp eq i1 %aneg, %bneg
  br i1 %samesign, label %add, label %sub
add:
  %ra = call fastcc ptr @archx_big_mag_add(ptr %a, i64 %an, ptr %b, i64 %bn)
  br i1 %aneg, label %anegate, label %adone
anegate:
  %alnv = load i64, ptr %ra, align 8
  %alnn = sub i64 0, %alnv
  store i64 %alnn, ptr %ra, align 8
  br label %adone
adone:
  ret ptr %ra
sub:
  %c = call fastcc i64 @archx_big_mag_cmp(ptr %a, i64 %an, ptr %b, i64 %bn)
  %is0 = icmp eq i64 %c, 0
  %ispos = icmp sgt i64 %c, 0
  br i1 %is0, label %zero, label %nz
zero:
  %z = call ptr @archx_big_alloc(i64 0)
  store i64 0, ptr %z, align 8
  ret ptr %z
nz:
  br i1 %ispos, label %abig, label %bbig
abig:
  %rab = call fastcc ptr @archx_big_mag_sub(ptr %a, i64 %an, ptr %b, i64 %bn)
  br i1 %aneg, label %aneg2, label %adone2
aneg2:
  %alv = load i64, ptr %rab, align 8
  %aln2 = sub i64 0, %alv
  store i64 %aln2, ptr %rab, align 8
  br label %adone2
adone2:
  ret ptr %rab
bbig:
  %rbb = call fastcc ptr @archx_big_mag_sub(ptr %b, i64 %bn, ptr %a, i64 %an)
  br i1 %bneg, label %bneg2, label %bdone2
bneg2:
  %blv = load i64, ptr %rbb, align 8
  %bln2 = sub i64 0, %blv
  store i64 %bln2, ptr %rbb, align 8
  br label %bdone2
bdone2:
  ret ptr %rbb
}

define private fastcc %ArchxBig @archx_bigint_wrap(ptr %heap) {
entry:
  %r0 = insertvalue %ArchxBig poison, i64 0, 0
  %r1 = insertvalue %ArchxBig %r0, ptr %heap, 1
  ret %ArchxBig %r1
}

define private fastcc %ArchxBig @archx_bigint_add(%ArchxBig %a, %ArchxBig %b) {
entry:
  %ah = extractvalue %ArchxBig %a, 1
  %bh = extractvalue %ArchxBig %b, 1
  %an = icmp eq ptr %ah, null
  %bn = icmp eq ptr %bh, null
  %both = and i1 %an, %bn
  br i1 %both, label %small, label %general
small:
  %av = extractvalue %ArchxBig %a, 0
  %bv = extractvalue %ArchxBig %b, 0
  %s = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %av, i64 %bv)
  %v = extractvalue { i64, i1 } %s, 0
  %of = extractvalue { i64, i1 } %s, 1
  br i1 %of, label %general, label %done_small
done_small:
  %r0 = insertvalue %ArchxBig poison, i64 %v, 0
  %r1 = insertvalue %ArchxBig %r0, ptr null, 1
  ret %ArchxBig %r1
general:
  %pa = call fastcc ptr @archx_big_promote(%ArchxBig %a)
  %pb = call fastcc ptr @archx_big_promote(%ArchxBig %b)
  %r = call fastcc ptr @archx_big_sadd(ptr %pa, ptr %pb, i1 false)
  call fastcc void @archx_big_maybe_free(ptr %pa, i1 %an)
  call fastcc void @archx_big_maybe_free(ptr %pb, i1 %bn)
  %w = call fastcc %ArchxBig @archx_bigint_wrap(ptr %r)
  ret %ArchxBig %w
}

define private fastcc %ArchxBig @archx_bigint_sub(%ArchxBig %a, %ArchxBig %b) {
entry:
  %ah = extractvalue %ArchxBig %a, 1
  %bh = extractvalue %ArchxBig %b, 1
  %an = icmp eq ptr %ah, null
  %bn = icmp eq ptr %bh, null
  %both = and i1 %an, %bn
  br i1 %both, label %small, label %general
small:
  %av = extractvalue %ArchxBig %a, 0
  %bv = extractvalue %ArchxBig %b, 0
  %s = call { i64, i1 } @llvm.ssub.with.overflow.i64(i64 %av, i64 %bv)
  %v = extractvalue { i64, i1 } %s, 0
  %of = extractvalue { i64, i1 } %s, 1
  br i1 %of, label %general, label %done_small
done_small:
  %r0 = insertvalue %ArchxBig poison, i64 %v, 0
  %r1 = insertvalue %ArchxBig %r0, ptr null, 1
  ret %ArchxBig %r1
general:
  %pa = call fastcc ptr @archx_big_promote(%ArchxBig %a)
  %pb = call fastcc ptr @archx_big_promote(%ArchxBig %b)
  %r = call fastcc ptr @archx_big_sadd(ptr %pa, ptr %pb, i1 true)
  call fastcc void @archx_big_maybe_free(ptr %pa, i1 %an)
  call fastcc void @archx_big_maybe_free(ptr %pb, i1 %bn)
  %w = call fastcc %ArchxBig @archx_bigint_wrap(ptr %r)
  ret %ArchxBig %w
}

define private fastcc %ArchxBig @archx_bigint_mul(%ArchxBig %a, %ArchxBig %b) {
entry:
  %ah = extractvalue %ArchxBig %a, 1
  %bh = extractvalue %ArchxBig %b, 1
  %an = icmp eq ptr %ah, null
  %bn = icmp eq ptr %bh, null
  %both = and i1 %an, %bn
  br i1 %both, label %small, label %general
small:
  %av = extractvalue %ArchxBig %a, 0
  %bv = extractvalue %ArchxBig %b, 0
  %s = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %av, i64 %bv)
  %v = extractvalue { i64, i1 } %s, 0
  %of = extractvalue { i64, i1 } %s, 1
  br i1 %of, label %general, label %done_small
done_small:
  %r0 = insertvalue %ArchxBig poison, i64 %v, 0
  %r1 = insertvalue %ArchxBig %r0, ptr null, 1
  ret %ArchxBig %r1
general:
  %pa = call fastcc ptr @archx_big_promote(%ArchxBig %a)
  %pb = call fastcc ptr @archx_big_promote(%ArchxBig %b)
  %al = load i64, ptr %pa, align 8
  %bl = load i64, ptr %pb, align 8
  %an2 = call i64 @llvm.abs.i64(i64 %al, i1 false)
  %bn2 = call i64 @llvm.abs.i64(i64 %bl, i1 false)
  %azero = icmp eq i64 %al, 0
  %bzero = icmp eq i64 %bl, 0
  %anyz = or i1 %azero, %bzero
  br i1 %anyz, label %zero, label %go
zero:
  call fastcc void @archx_big_maybe_free(ptr %pa, i1 %an)
  call fastcc void @archx_big_maybe_free(ptr %pb, i1 %bn)
  ret %ArchxBig zeroinitializer
go:
  %r = call fastcc ptr @archx_big_mag_mul(ptr %pa, i64 %an2, ptr %pb, i64 %bn2)
  %aneg = icmp slt i64 %al, 0
  %bneg = icmp slt i64 %bl, 0
  %rneg = xor i1 %aneg, %bneg
  br i1 %rneg, label %neg, label %fin
neg:
  %rl = load i64, ptr %r, align 8
  %rln = sub i64 0, %rl
  store i64 %rln, ptr %r, align 8
  br label %fin
fin:
  call fastcc void @archx_big_maybe_free(ptr %pa, i1 %an)
  call fastcc void @archx_big_maybe_free(ptr %pb, i1 %bn)
  %w = call fastcc %ArchxBig @archx_bigint_wrap(ptr %r)
  ret %ArchxBig %w
}

define private fastcc i64 @archx_bigint_cmp(%ArchxBig %a, %ArchxBig %b) {
entry:
  %ah = extractvalue %ArchxBig %a, 1
  %bh = extractvalue %ArchxBig %b, 1
  %an = icmp eq ptr %ah, null
  %bn = icmp eq ptr %bh, null
  %both = and i1 %an, %bn
  br i1 %both, label %small, label %general
small:
  %av = extractvalue %ArchxBig %a, 0
  %bv = extractvalue %ArchxBig %b, 0
  %gt = icmp sgt i64 %av, %bv
  %lt = icmp slt i64 %av, %bv
  %g1 = select i1 %gt, i64 1, i64 0
  %l1 = select i1 %lt, i64 -1, i64 0
  %r = select i1 %gt, i64 %g1, i64 %l1
  ret i64 %r
general:
  %pa = call fastcc ptr @archx_big_promote(%ArchxBig %a)
  %pb = call fastcc ptr @archx_big_promote(%ArchxBig %b)
  %al = load i64, ptr %pa, align 8
  %bl = load i64, ptr %pb, align 8
  ; sign ranks: -1, 0 (len 0), +1
  %asgn0 = icmp sgt i64 %al, 0
  %asgn1 = icmp slt i64 %al, 0
  %as2 = select i1 %asgn0, i64 1, i64 0
  %as3 = select i1 %asgn1, i64 -1, i64 %as2
  %bsgn0 = icmp sgt i64 %bl, 0
  %bsgn1 = icmp slt i64 %bl, 0
  %bs2 = select i1 %bsgn0, i64 1, i64 0
  %bs3 = select i1 %bsgn1, i64 -1, i64 %bs2
  %sdiff = icmp ne i64 %as3, %bs3
  br i1 %sdiff, label %by_sign, label %by_mag
by_sign:
  %res0 = icmp sgt i64 %as3, %bs3
  %res1 = select i1 %res0, i64 1, i64 -1
  call fastcc void @archx_big_maybe_free(ptr %pa, i1 %an)
  call fastcc void @archx_big_maybe_free(ptr %pb, i1 %bn)
  ret i64 %res1
by_mag:
  %an2 = call i64 @llvm.abs.i64(i64 %al, i1 false)
  %bn2 = call i64 @llvm.abs.i64(i64 %bl, i1 false)
  %c = call fastcc i64 @archx_big_mag_cmp(ptr %pa, i64 %an2, ptr %pb, i64 %bn2)
  %neg = icmp slt i64 %al, 0
  %cn = sub i64 0, %c
  %cf = select i1 %neg, i64 %cn, i64 %c
  call fastcc void @archx_big_maybe_free(ptr %pa, i1 %an)
  call fastcc void @archx_big_maybe_free(ptr %pb, i1 %bn)
  ret i64 %cf
}

; AX-027: equality/hash for dict/set keys (family kind 3). Hash mirrors the any-hash bigint arms
; so equal values agree regardless of small/heap single-limb representation.
define private fastcc i1 @archx_bigint_eq(%ArchxBig %a, %ArchxBig %b) {
entry:
  %c = call fastcc i64 @archx_bigint_cmp(%ArchxBig %a, %ArchxBig %b)
  %e = icmp eq i64 %c, 0
  ret i1 %e
}

define private fastcc i64 @archx_bigint_hash(%ArchxBig %a) {
entry:
  %h = extractvalue %ArchxBig %a, 1
  %isnull = icmp eq ptr %h, null
  br i1 %isnull, label %h_small, label %h_heap
h_small:
  %v = extractvalue %ArchxBig %a, 0
  %r = call fastcc i64 @archx_hash_i64(i64 %v)
  ret i64 %r
h_heap:
  %ln = load i64, ptr %h, align 8
  %neg = icmp slt i64 %ln, 0
  %ab0 = sub i64 0, %ln
  %n = select i1 %neg, i64 %ab0, i64 %ln
  %is1 = icmp eq i64 %n, 1
  br i1 %is1, label %h_one, label %h_many
h_one:
  %lp = getelementptr i64, ptr %h, i64 1
  %lv = load i64, ptr %lp, align 8
  %nv = sub i64 0, %lv
  %signed = select i1 %neg, i64 %nv, i64 %lv
  %r1 = call fastcc i64 @archx_hash_i64(i64 %signed)
  ret i64 %r1
h_many:
  %i_slot = alloca i64, align 8
  %acc_slot = alloca i64, align 8
  store i64 %n, ptr %i_slot, align 8
  store i64 %n, ptr %acc_slot, align 8
  br label %h_loop
h_loop:
  %iv = load i64, ptr %i_slot, align 8
  %more = icmp sgt i64 %iv, 0
  br i1 %more, label %h_body, label %h_done
h_body:
  %lp2 = getelementptr i64, ptr %h, i64 %iv
  %lv2 = load i64, ptr %lp2, align 8
  %acc = load i64, ptr %acc_slot, align 8
  %m = mul i64 %acc, 1000003
  %x = xor i64 %m, %lv2
  store i64 %x, ptr %acc_slot, align 8
  %im1 = sub i64 %iv, 1
  store i64 %im1, ptr %i_slot, align 8
  br label %h_loop
h_done:
  %af = load i64, ptr %acc_slot, align 8
  %nacc = sub i64 0, %af
  %f = select i1 %neg, i64 %nacc, i64 %af
  %r2 = call fastcc i64 @archx_hash_i64(i64 %f)
  ret i64 %r2
}

define private fastcc %ArchxBig @archx_bigint_neg(%ArchxBig %a) {
entry:
  %ah = extractvalue %ArchxBig %a, 1
  %an = icmp eq ptr %ah, null
  br i1 %an, label %small, label %heap
small:
  %av = extractvalue %ArchxBig %a, 0
  %ismin = icmp eq i64 %av, -9223372036854775808
  br i1 %ismin, label %heap, label %flip
flip:
  %nv = sub i64 0, %av
  %r0 = insertvalue %ArchxBig poison, i64 %nv, 0
  %r1 = insertvalue %ArchxBig %r0, ptr null, 1
  ret %ArchxBig %r1
heap:
  %p = call fastcc ptr @archx_big_promote(%ArchxBig %a)
  %ln = load i64, ptr %p, align 8
  %ab = call i64 @llvm.abs.i64(i64 %ln, i1 false)
  %bytes = mul i64 %ab, 8
  %q = call ptr @archx_big_alloc(i64 %ab)
  %qb = getelementptr i8, ptr %q, i64 8
  %pb = getelementptr i8, ptr %p, i64 8
  call void @llvm.memcpy.p0.p0.i64(ptr %qb, ptr %pb, i64 %bytes, i1 false)
  %nl = sub i64 0, %ln
  store i64 %nl, ptr %q, align 8
  call fastcc void @archx_big_maybe_free(ptr %p, i1 %an)
  %w = call fastcc %ArchxBig @archx_bigint_wrap(ptr %q)
  ret %ArchxBig %w
}

define private fastcc %ArchxBig @archx_bigint_abs(%ArchxBig %a) {
entry:
  %ah = extractvalue %ArchxBig %a, 1
  %an = icmp eq ptr %ah, null
  br i1 %an, label %small, label %heap
small:
  %av = extractvalue %ArchxBig %a, 0
  %ismin = icmp eq i64 %av, -9223372036854775808
  br i1 %ismin, label %heap, label %flip
flip:
  %nv = call i64 @llvm.abs.i64(i64 %av, i1 true)
  %r0 = insertvalue %ArchxBig poison, i64 %nv, 0
  %r1 = insertvalue %ArchxBig %r0, ptr null, 1
  ret %ArchxBig %r1
heap:
  %p = call fastcc ptr @archx_big_promote(%ArchxBig %a)
  %ln = load i64, ptr %p, align 8
  %ab = call i64 @llvm.abs.i64(i64 %ln, i1 false)
  %bytes = mul i64 %ab, 8
  %q = call ptr @archx_big_alloc(i64 %ab)
  %qb = getelementptr i8, ptr %q, i64 8
  %pb = getelementptr i8, ptr %p, i64 8
  call void @llvm.memcpy.p0.p0.i64(ptr %qb, ptr %pb, i64 %bytes, i1 false)
  store i64 %ab, ptr %q, align 8
  call fastcc void @archx_big_maybe_free(ptr %p, i1 %an)
  %w = call fastcc %ArchxBig @archx_bigint_wrap(ptr %q)
  ret %ArchxBig %w
}

; One fresh heap value holding a small i64 (used by the floored-divide fixup).
define private fastcc ptr @archx_big_from_i64_heap(i64 %v) {
entry:
  %p = call ptr @archx_big_alloc(i64 1)
  %mag = call i64 @llvm.abs.i64(i64 %v, i1 false)
  %lp = getelementptr i64, ptr %p, i64 1
  store i64 %mag, ptr %lp, align 8
  %iszero = icmp eq i64 %v, 0
  %isneg = icmp slt i64 %v, 0
  %n = select i1 %iszero, i64 0, i64 1
  %sn = sub i64 0, %n
  %ln = select i1 %isneg, i64 %sn, i64 %n
  store i64 %ln, ptr %p, align 8
  ret ptr %p
}

; Python-floored division and modulo. Returns { q, r } as freshly owned heap buffers.
define private fastcc { ptr, ptr } @archx_bigint_divmod(%ArchxBig %a, %ArchxBig %b) {
entry:
  %ah = extractvalue %ArchxBig %a, 1
  %bh = extractvalue %ArchxBig %b, 1
  %bv0 = extractvalue %ArchxBig %b, 0
  %bhz = icmp eq ptr %bh, null
  br i1 %bhz, label %chk_small, label %chk_heap
chk_small:
  %bvz = icmp eq i64 %bv0, 0
  br i1 %bvz, label %dz, label %bok
chk_heap:
  ; b is big: zero only when its length word is 0
  %bl0 = load i64, ptr %bh, align 8
  %blz = icmp eq i64 %bl0, 0
  br i1 %blz, label %dz, label %bok
dz:
  call void @archx_div_zero_fail()
  unreachable
bok:
  %an0 = icmp eq ptr %ah, null
  %both_small = and i1 %an0, %bhz
  br i1 %both_small, label %small, label %general
small:
  %av = extractvalue %ArchxBig %a, 0
  ; i64::MIN / -1 overflows; route through the big path
  %ismin = icmp eq i64 %av, -9223372036854775808
  %ism1 = icmp eq i64 %bv0, -1
  %edge = and i1 %ismin, %ism1
  br i1 %edge, label %general, label %sdiv
sdiv:
  %q0 = sdiv i64 %av, %bv0
  %r0 = srem i64 %av, %bv0
  %rnz = icmp ne i64 %r0, 0
  %rneg = icmp slt i64 %r0, 0
  %bneg = icmp slt i64 %bv0, 0
  %differ = xor i1 %rneg, %bneg
  %adj = and i1 %rnz, %differ
  br i1 %adj, label %sadj, label %snofix
snofix:
  %q1s = call fastcc ptr @archx_big_from_i64_heap(i64 %q0)
  %r1s = call fastcc ptr @archx_big_from_i64_heap(i64 %r0)
  br label %spack
sadj:
  %q0a = sub i64 %q0, 1
  %r0a = add i64 %r0, %bv0
  %q1a = call fastcc ptr @archx_big_from_i64_heap(i64 %q0a)
  %r1a = call fastcc ptr @archx_big_from_i64_heap(i64 %r0a)
  br label %spack
spack:
  %q1 = phi ptr [ %q1s, %snofix ], [ %q1a, %sadj ]
  %r1 = phi ptr [ %r1s, %snofix ], [ %r1a, %sadj ]
  %pair0 = insertvalue { ptr, ptr } poison, ptr %q1, 0
  %pair1 = insertvalue { ptr, ptr } %pair0, ptr %r1, 1
  ret { ptr, ptr } %pair1
general:
  %pa = call fastcc ptr @archx_big_promote(%ArchxBig %a)
  %pb = call fastcc ptr @archx_big_promote(%ArchxBig %b)
  %al = load i64, ptr %pa, align 8
  %bl = load i64, ptr %pb, align 8
  %an = call i64 @llvm.abs.i64(i64 %al, i1 false)
  %bn = call i64 @llvm.abs.i64(i64 %bl, i1 false)
  %bsmall = icmp eq i64 %bn, 1
  br i1 %bsmall, label %dchk, label %dbig
dchk:
  ; AX-069: the bit-serial small path assumes r < d <= 2^63 so r*2+1 fits u64. A single
  ; limb with bit 63 set is a valid bigint magnitude in (2^63, 2^64); send it to the
  ; general limb divider instead of letting the shift overflow.
  %blp = getelementptr i64, ptr %pb, i64 1
  %dl = load i64, ptr %blp, align 8
  %dpos = icmp sgt i64 %dl, 0
  br i1 %dpos, label %dsmall, label %dbig
dsmall:
  %dm = call fastcc { ptr, i64 } @archx_big_mag_divmod_small(ptr %pa, i64 %an, i64 %dl)
  %qms = extractvalue { ptr, i64 } %dm, 0
  %rms = extractvalue { ptr, i64 } %dm, 1
  %rms1 = call fastcc ptr @archx_big_from_i64_heap(i64 %rms)
  br label %have_qr
dbig:
  %dm2 = call fastcc { ptr, ptr } @archx_big_mag_divmod(ptr %pa, i64 %an, ptr %pb, i64 %bn)
  %qmb = extractvalue { ptr, ptr } %dm2, 0
  %rmb = extractvalue { ptr, ptr } %dm2, 1
  br label %have_qr
have_qr:
  %qm = phi ptr [ %qms, %dsmall ], [ %qmb, %dbig ]
  %rm = phi ptr [ %rms1, %dsmall ], [ %rmb, %dbig ]
  ; apply truncated signs: q sign = al sign xor bl sign, r sign = al sign
  %aneg = icmp slt i64 %al, 0
  %bneg2 = icmp slt i64 %bl, 0
  %qneg = xor i1 %aneg, %bneg2
  br i1 %qneg, label %qnegate, label %qdone
qnegate:
  %ql0 = load i64, ptr %qm, align 8
  %qln = sub i64 0, %ql0
  store i64 %qln, ptr %qm, align 8
  br label %qdone
qdone:
  br i1 %aneg, label %rnegate, label %rdone
rnegate:
  %rl0 = load i64, ptr %rm, align 8
  %rln = sub i64 0, %rl0
  store i64 %rln, ptr %rm, align 8
  br label %rdone
rdone:
  ; floor fixup: r != 0 and sign(r) != sign(b) -> q -= 1, r += b
  %rl = load i64, ptr %rm, align 8
  %rz = icmp eq i64 %rl, 0
  %rneg2 = icmp slt i64 %rl, 0
  %diff2 = xor i1 %rneg2, %bneg2
  %need2 = select i1 %rz, i1 false, i1 %diff2
  br i1 %need2, label %fix, label %fin
fin:
  call fastcc void @archx_big_maybe_free(ptr %pa, i1 %an0)
  call fastcc void @archx_big_maybe_free(ptr %pb, i1 %bhz)
  %out0 = insertvalue { ptr, ptr } poison, ptr %qm, 0
  %out1 = insertvalue { ptr, ptr } %out0, ptr %rm, 1
  ret { ptr, ptr } %out1
fix:
  %neg1 = call fastcc ptr @archx_big_from_i64_heap(i64 -1)
  %q2 = call fastcc ptr @archx_big_sadd(ptr %qm, ptr %neg1, i1 false)
  call void @free(ptr %neg1)
  call void @free(ptr %qm)
  %r2 = call fastcc ptr @archx_big_sadd(ptr %rm, ptr %pb, i1 false)
  call void @free(ptr %rm)
  call fastcc void @archx_big_maybe_free(ptr %pa, i1 %an0)
  call fastcc void @archx_big_maybe_free(ptr %pb, i1 %bhz)
  %outf0 = insertvalue { ptr, ptr } poison, ptr %q2, 0
  %outf1 = insertvalue { ptr, ptr } %outf0, ptr %r2, 1
  ret { ptr, ptr } %outf1
}

define private fastcc %ArchxBig @archx_bigint_floordiv(%ArchxBig %a, %ArchxBig %b) {
entry:
  %dm = call fastcc { ptr, ptr } @archx_bigint_divmod(%ArchxBig %a, %ArchxBig %b)
  %q = extractvalue { ptr, ptr } %dm, 0
  %r = extractvalue { ptr, ptr } %dm, 1
  call void @free(ptr %r)
  %w = call fastcc %ArchxBig @archx_bigint_wrap(ptr %q)
  ret %ArchxBig %w
}

define private fastcc %ArchxBig @archx_bigint_mod(%ArchxBig %a, %ArchxBig %b) {
entry:
  %dm = call fastcc { ptr, ptr } @archx_bigint_divmod(%ArchxBig %a, %ArchxBig %b)
  %q = extractvalue { ptr, ptr } %dm, 0
  %r = extractvalue { ptr, ptr } %dm, 1
  call void @free(ptr %q)
  %w = call fastcc %ArchxBig @archx_bigint_wrap(ptr %r)
  ret %ArchxBig %w
}

; Narrow to i64: the CPython/Cython boundary rule — every context that needs a machine word
; (indexing, range bounds, `int`-annotated coercion) traps OverflowError-style when the value
; does not fit.
define private fastcc i64 @archx_bigint_narrow(%ArchxBig %a) {
entry:
  %h = extractvalue %ArchxBig %a, 1
  %isnull = icmp eq ptr %h, null
  br i1 %isnull, label %small, label %heap
small:
  %v = extractvalue %ArchxBig %a, 0
  ret i64 %v
heap:
  %ln = load i64, ptr %h, align 8
  %an = call i64 @llvm.abs.i64(i64 %ln, i1 false)
  %iszero = icmp eq i64 %an, 0
  br i1 %iszero, label %retzero, label %sz
retzero:
  ret i64 0
sz:
  %toobig = icmp ugt i64 %an, 1
  br i1 %toobig, label %fail, label %one
one:
  %lp = getelementptr i64, ptr %h, i64 1
  %m = load i64, ptr %lp, align 8
  %neg = icmp slt i64 %ln, 0
  br i1 %neg, label %negcase, label %poscase
poscase:
  %over = icmp ugt i64 %m, 9223372036854775807
  br i1 %over, label %fail, label %retp
retp:
  ret i64 %m
negcase:
  ; |v| <= 2^63 fits (i64::MIN edge included)
  %over2 = icmp ugt i64 %m, -9223372036854775808
  br i1 %over2, label %fail, label %retn
retn:
  %rn = sub i64 0, %m
  ret i64 %rn
fail:
  call void @archx_bigint_narrow_fail()
  unreachable
}

define private fastcc double @archx_bigint_to_f64(%ArchxBig %a) {
entry:
  %h = extractvalue %ArchxBig %a, 1
  %isnull = icmp eq ptr %h, null
  br i1 %isnull, label %small, label %heap
small:
  %v = extractvalue %ArchxBig %a, 0
  %d = sitofp i64 %v to double
  ret double %d
heap:
  ; AX-069: correctly rounded bigint -> double (round-to-nearest-even). The old limb loop
  ; rounded each limb to double before accumulating, so a second rounding could shift the
  ; last bit (`float(10**30 + ...)` disagreed with CPython). Here we extract the top 53
  ; bits directly, fold guard+sticky into a tie-to-even increment, and assemble the IEEE-754
  ; bit pattern (overflow above exponent field 2046 traps as before).
  %sticky_slot = alloca i1, align 1
  %j = alloca i64, align 8
  %ln = load i64, ptr %h, align 8
  %an = call i64 @llvm.abs.i64(i64 %ln, i1 false)
  %iszero = icmp eq i64 %an, 0
  br i1 %iszero, label %retzero, label %nonzero
retzero:
  ret double 0.0
nonzero:
  %nneg = icmp slt i64 %ln, 0
  %top_idx = sub i64 %an, 1
  %top_addr = getelementptr i64, ptr %h, i64 %an
  %top = load i64, ptr %top_addr, align 8
  %tz = call i64 @llvm.ctlz.i64(i64 %top, i1 false)
  %ntopbits = sub i64 64, %tz
  %shiftbits = mul i64 %top_idx, 64
  %lnbits = add i64 %shiftbits, %ntopbits
  %fits = icmp sle i64 %lnbits, 53
  br i1 %fits, label %exact, label %round
exact:
  ; L <= 53 implies a single limb whose value is exactly representable.
  %limb1p = getelementptr i64, ptr %h, i64 1
  %limb1 = load i64, ptr %limb1p, align 8
  %exactmag = sitofp i64 %limb1 to double
  %exactneg = fneg double %exactmag
  %exactres = select i1 %nneg, double %exactneg, double %exactmag
  ret double %exactres
round:
  %shift = sub i64 %lnbits, 53
  %wi = lshr i64 %shift, 6
  %off = and i64 %shift, 63
  %lo_idx = add i64 %wi, 1
  %lo_addr = getelementptr i64, ptr %h, i64 %lo_idx
  %lo_limb = load i64, ptr %lo_addr, align 8
  %lo_shifted = lshr i64 %lo_limb, %off
  %offnz = icmp ne i64 %off, 0
  br i1 %offnz, label %mant_hi, label %mant_done
mant_hi:
  %hi_idx = add i64 %wi, 2
  %hi_in = icmp sle i64 %hi_idx, %an
  br i1 %hi_in, label %mant_hi_load, label %mant_done
mant_hi_load:
  %hi_addr = getelementptr i64, ptr %h, i64 %hi_idx
  %hi_limb = load i64, ptr %hi_addr, align 8
  %inv = sub i64 64, %off
  %hi_shifted = shl i64 %hi_limb, %inv
  %mant_or = or i64 %lo_shifted, %hi_shifted
  br label %mant_done
mant_done:
  %mant = phi i64 [ %lo_shifted, %round ], [ %lo_shifted, %mant_hi ], [ %mant_or, %mant_hi_load ]
  ; Guard bit: off > 0 -> bit (off-1) of limb wi (array h[wi+1]); off == 0 -> bit 63 of
  ; limb wi-1 (array h[wi]).
  %glimb_idx0 = add i64 %wi, 1
  %glimb_idx = select i1 %offnz, i64 %glimb_idx0, i64 %wi
  %gpos_off = sub i64 %off, 1
  %gpos = select i1 %offnz, i64 %gpos_off, i64 63
  %g_addr = getelementptr i64, ptr %h, i64 %glimb_idx
  %g_limb = load i64, ptr %g_addr, align 8
  %g_bit = lshr i64 %g_limb, %gpos
  %guard = and i64 %g_bit, 1
  ; Sticky: any lower bit in the guard limb plus any lower limb.
  %gpos_zero = icmp eq i64 %gpos, 0
  br i1 %gpos_zero, label %sticky_limbs, label %sticky_mask
sticky_mask:
  %onem = shl i64 1, %gpos
  %mask = sub i64 %onem, 1
  %lowbits = and i64 %g_limb, %mask
  %lownz = icmp ne i64 %lowbits, 0
  store i1 %lownz, ptr %sticky_slot, align 1
  br label %sticky_limbs
sticky_limbs:
  br i1 %gpos_zero, label %sticky_zero, label %sticky_loop_prep
sticky_zero:
  store i1 false, ptr %sticky_slot, align 1
  br label %sticky_loop_prep
sticky_loop_prep:
  %wi_m1 = sub i64 %wi, 1
  %scan_n = select i1 %offnz, i64 %wi, i64 %wi_m1
  store i64 0, ptr %j, align 8
  br label %sticky_loop
sticky_loop:
  %jv = load i64, ptr %j, align 8
  %jmore = icmp slt i64 %jv, %scan_n
  br i1 %jmore, label %sticky_body, label %sticky_done
sticky_body:
  %jl_idx = add i64 %jv, 1
  %jl_addr = getelementptr i64, ptr %h, i64 %jl_idx
  %jl = load i64, ptr %jl_addr, align 8
  %jnz = icmp ne i64 %jl, 0
  %old_st = load i1, ptr %sticky_slot, align 1
  %new_st = or i1 %old_st, %jnz
  store i1 %new_st, ptr %sticky_slot, align 1
  %jv1 = add i64 %jv, 1
  store i64 %jv1, ptr %j, align 8
  br label %sticky_loop
sticky_done:
  %sticky_final = load i1, ptr %sticky_slot, align 1
  %guardnz = icmp ne i64 %guard, 0
  %mant_odd0 = and i64 %mant, 1
  %mant_odd = icmp ne i64 %mant_odd0, 0
  %odd_or_sticky = or i1 %sticky_final, %mant_odd
  %roundup = and i1 %guardnz, %odd_or_sticky
  %ru64 = zext i1 %roundup to i64
  %mant_pre = add i64 %mant, %ru64
  %carry_lim = icmp eq i64 %mant_pre, 9007199254740992
  br i1 %carry_lim, label %carry, label %no_carry
carry:
  %lnbits1 = add i64 %lnbits, 1
  br label %assemble
no_carry:
  br label %assemble
assemble:
  %lneff = phi i64 [ %lnbits1, %carry ], [ %lnbits, %no_carry ]
  %mant_eff = phi i64 [ 4503599627370496, %carry ], [ %mant_pre, %no_carry ]
  %exp_field = add i64 %lneff, 1022
  %ovf = icmp sge i64 %exp_field, 2047
  br i1 %ovf, label %fail, label %makebits
makebits:
  %frac = and i64 %mant_eff, 4503599627370495
  %exp_shift = shl i64 %exp_field, 52
  %magbits = or i64 %exp_shift, %frac
  %negsign = select i1 %nneg, i64 -9223372036854775808, i64 0
  %bits = or i64 %magbits, %negsign
  %res = bitcast i64 %bits to double
  ret double %res
fail:
  ; AX-069: signal overflow to the caller with +inf; codegen turns that into a catchable
  ; compat OverflowError (or the native trap) so `float(10**400)` matches CPython.
  ret double 0x7FF0000000000000
}

; Decimal text of the value. Builds digits into a scratch buffer (from the end) with repeated
; division by 10^18, then hands the slice to the string runtime.
define private fastcc %ArchxStr @archx_bigint_to_str(%ArchxBig %a, ptr %reg) {
entry:
  %h = extractvalue %ArchxBig %a, 1
  %isnull = icmp eq ptr %h, null
  br i1 %isnull, label %small, label %heap
small:
  %v = extractvalue %ArchxBig %a, 0
  %s = call fastcc %ArchxStr @archx_str_from_int(i64 %v, ptr %reg)
  ret %ArchxStr %s
heap:
  %ln = load i64, ptr %h, align 8
  %an0 = call i64 @llvm.abs.i64(i64 %ln, i1 false)
  ; scratch limb copy (the divmod loop consumes it) + digit buffer: 20 chars per limb + sign
  %wbytes = mul i64 %an0, 8
  %w0 = call ptr @archx_big_alloc(i64 %an0)
  %wb = getelementptr i8, ptr %w0, i64 8
  %hb = getelementptr i8, ptr %h, i64 8
  call void @llvm.memcpy.p0.p0.i64(ptr %wb, ptr %hb, i64 %wbytes, i1 false)
  store i64 %an0, ptr %w0, align 8
  %dmax = mul i64 %an0, 20
  %dbytes = add i64 %dmax, 2
  %dbuf = call ptr @malloc(i64 %dbytes)
  %dstart = getelementptr i8, ptr %dbuf, i64 0
  %dend = getelementptr i8, ptr %dstart, i64 %dbytes
  %pos = alloca ptr, align 8
  %wn = alloca i64, align 8
  %wslot = alloca ptr, align 8
  %di = alloca i64, align 8
  %rv = alloca i64, align 8
  %rv2 = alloca i64, align 8
  store ptr %dend, ptr %pos, align 8
  store i64 %an0, ptr %wn, align 8
  store ptr %w0, ptr %wslot, align 8
  br label %loop
loop:
  %w = load ptr, ptr %wslot, align 8
  %wcur = load i64, ptr %wn, align 8
  %dm = call fastcc { ptr, i64 } @archx_big_mag_divmod_small(ptr %w, i64 %wcur, i64 1000000000000000000)
  %qn = extractvalue { ptr, i64 } %dm, 0
  %rem = extractvalue { ptr, i64 } %dm, 1
  %qlen = load i64, ptr %qn, align 8
  %qzero = icmp eq i64 %qlen, 0
  %wdead = load ptr, ptr %wslot, align 8
  call void @free(ptr %wdead)
  store ptr %qn, ptr %wslot, align 8
  store i64 %qlen, ptr %wn, align 8
  ; write the chunk: top chunk unpadded, later chunks exactly 18 digits
  br i1 %qzero, label %top_chunk, label %pad_chunk
pad_chunk:
  store i64 0, ptr %di, align 8
  store i64 %rem, ptr %rv, align 8
  br label %padloop
padloop:
  %div = load i64, ptr %di, align 8
  %ddone = icmp sge i64 %div, 18
  br i1 %ddone, label %chunk_done, label %dbody
dbody:
  %rvv = load i64, ptr %rv, align 8
  %dig = urem i64 %rvv, 10
  %quo = udiv i64 %rvv, 10
  store i64 %quo, ptr %rv, align 8
  %ch = add i64 %dig, 48
  %ch8 = trunc i64 %ch to i8
  %p0 = load ptr, ptr %pos, align 8
  %p1 = getelementptr i8, ptr %p0, i64 -1
  store i8 %ch8, ptr %p1, align 1
  store ptr %p1, ptr %pos, align 8
  %dinext = add i64 %div, 1
  store i64 %dinext, ptr %di, align 8
  br label %padloop
top_chunk:
  store i64 %rem, ptr %rv2, align 8
  br label %toploop
toploop:
  %rvv2 = load i64, ptr %rv2, align 8
  %dig2 = urem i64 %rvv2, 10
  %quo2 = udiv i64 %rvv2, 10
  store i64 %quo2, ptr %rv2, align 8
  %chb = add i64 %dig2, 48
  %chc = trunc i64 %chb to i8
  %p2 = load ptr, ptr %pos, align 8
  %p3 = getelementptr i8, ptr %p2, i64 -1
  store i8 %chc, ptr %p3, align 1
  store ptr %p3, ptr %pos, align 8
  %more = icmp ne i64 %quo2, 0
  br i1 %more, label %toploop, label %chunk_done
chunk_done:
  br i1 %qzero, label %sign, label %loop
sign:
  %neg = icmp slt i64 %ln, 0
  br i1 %neg, label %putsign, label %emit
putsign:
  %p4 = load ptr, ptr %pos, align 8
  %p5 = getelementptr i8, ptr %p4, i64 -1
  store i8 45, ptr %p5, align 1
  store ptr %p5, ptr %pos, align 8
  br label %emit
emit:
  %wf = load ptr, ptr %wslot, align 8
  call void @free(ptr %wf)
  %ps = load ptr, ptr %pos, align 8
  %len0 = ptrtoint ptr %dend to i64
  %len1 = ptrtoint ptr %ps to i64
  %dlen = sub i64 %len0, %len1
  %str = call fastcc %ArchxStr @archx_str_from_slice(ptr %ps, i64 %dlen, ptr %reg)
  call void @free(ptr %dbuf)
  ret %ArchxStr %str
}

; Parse a decimal string (digits only, no sign) into a heap bigint.
define private fastcc %ArchxBig @archx_bigint_from_decimal(ptr noalias %digits, i64 %len) {
entry:
  %acc0 = call ptr @archx_big_alloc(i64 1)
  store i64 0, ptr %acc0, align 8
  %accslot = alloca ptr, align 8
  store ptr %acc0, ptr %accslot, align 8
  %i = alloca i64, align 8
  %j = alloca i64, align 8
  %cryh = alloca i64, align 8
  %cryl = alloca i64, align 8
  store i64 0, ptr %i, align 8
  br label %loop
loop:
  %acc = load ptr, ptr %accslot, align 8
  %iv = load i64, ptr %i, align 8
  %done = icmp sge i64 %iv, %len
  br i1 %done, label %fin, label %body
body:
  %cp = getelementptr i8, ptr %digits, i64 %iv
  %c = load i8, ptr %cp, align 1
  %c0 = zext i8 %c to i64
  %d = sub i64 %c0, 48
  %al = load i64, ptr %acc, align 8
  %an = call i64 @llvm.abs.i64(i64 %al, i1 false)
  ; acc = acc * 10 + d (magnitude only; literal text is unsigned)
  %rn = add i64 %an, 1
  %r = call ptr @archx_big_alloc(i64 %rn)
  store i64 0, ptr %j, align 8
  %dh2 = lshr i64 %d, 63
  %dl2 = and i64 %d, 9223372036854775807
  store i64 %dh2, ptr %cryh, align 8
  store i64 %dl2, ptr %cryl, align 8
  br label %iloop
iloop:
  %jv = load i64, ptr %j, align 8
  %jdone = icmp sge i64 %jv, %an
  br i1 %jdone, label %itail, label %ibody
ibody:
  %jpi = add i64 %jv, 1
  %ap = getelementptr i64, ptr %acc, i64 %jpi
  %av = load i64, ptr %ap, align 8
  ; av*10 + carry in 32-bit chunks: 10*(2^32-1) fits u64 with room to spare. The carry
  ; is held as (cryh:cryl) = cryh*2^63 + cryl and stays tiny (< 12), but the shifts are
  ; written for the general 63-split anyway.
  %a_lo32 = and i64 %av, 4294967295
  %a_hi32 = lshr i64 %av, 32
  %ch = load i64, ptr %cryh, align 8
  %cl = load i64, ptr %cryl, align 8
  %cbit = and i64 %ch, 1
  %c_lo32 = and i64 %cl, 4294967295
  %c_hi0 = lshr i64 %cl, 32
  %c_hih = shl i64 %cbit, 31
  %c_hi32 = or i64 %c_hi0, %c_hih
  %pl = mul i64 %a_lo32, 10
  %s0 = add i64 %pl, %c_lo32
  %k1 = lshr i64 %s0, 32
  %ph = mul i64 %a_hi32, 10
  %s1a = add i64 %ph, %c_hi32
  %s1 = add i64 %s1a, %k1
  %lo32 = and i64 %s0, 4294967295
  %hi32 = and i64 %s1, 4294967295
  %hi32s = shl i64 %hi32, 32
  %wv = or i64 %hi32s, %lo32
  %rpi = add i64 %jv, 1
  %rp = getelementptr i64, ptr %r, i64 %rpi
  store i64 %wv, ptr %rp, align 8
  %nc = lshr i64 %s1, 32
  store i64 0, ptr %cryh, align 8
  store i64 %nc, ptr %cryl, align 8
  %jnext = add i64 %jv, 1
  store i64 %jnext, ptr %j, align 8
  br label %iloop
itail:
  %cfin = load i64, ptr %cryl, align 8
  %tpi = add i64 %an, 1
  %tp = getelementptr i64, ptr %r, i64 %tpi
  store i64 %cfin, ptr %tp, align 8
  %rf = call fastcc ptr @archx_big_mag_finish(ptr %r, i64 %rn)
  ; note: %r is freed by mag_finish when it shrinks; %rf is canonical
  call void @free(ptr %acc)
  store ptr %rf, ptr %accslot, align 8
  %inext = add i64 %iv, 1
  store i64 %inext, ptr %i, align 8
  br label %loop
fin:
  %accf = load ptr, ptr %accslot, align 8
  %w = call fastcc %ArchxBig @archx_bigint_wrap(ptr %accf)
  ret %ArchxBig %w
}

define private fastcc %ArchxBig @archx_bigint_clone(%ArchxBig %a) {
entry:
  %h = extractvalue %ArchxBig %a, 1
  %isnull = icmp eq ptr %h, null
  br i1 %isnull, label %small, label %heap
small:
  ret %ArchxBig %a
heap:
  %ln = load i64, ptr %h, align 8
  %an = call i64 @llvm.abs.i64(i64 %ln, i1 false)
  %bytes = mul i64 %an, 8
  %q = call ptr @archx_big_alloc(i64 %an)
  %qb = getelementptr i8, ptr %q, i64 8
  %hb = getelementptr i8, ptr %h, i64 8
  call void @llvm.memcpy.p0.p0.i64(ptr %qb, ptr %hb, i64 %bytes, i1 false)
  store i64 %ln, ptr %q, align 8
  %w = call fastcc %ArchxBig @archx_bigint_wrap(ptr %q)
  ret %ArchxBig %w
}

define private fastcc void @archx_bigint_drop(%ArchxBig %a) {
entry:
  %h = extractvalue %ArchxBig %a, 1
  %isnull = icmp eq ptr %h, null
  br i1 %isnull, label %done, label %heap
heap:
  call void @free(ptr %h)
  ret void
done:
  ret void
}

; Big ** big: exponent must be a non-negative i64; the result keeps growing in heap form,
; which is exactly the CPython behaviour the compat dialect promises.
define private fastcc %ArchxBig @archx_bigint_pow(%ArchxBig %base, i64 %exp) {
entry:
  %neg = icmp slt i64 %exp, 0
  br i1 %neg, label %fail, label %go
fail:
  call void @archx_neg_exp_fail()
  unreachable
go:
  %one = call fastcc ptr @archx_big_from_i64_heap(i64 1)
  %res = alloca ptr, align 8
  %ex = alloca i64, align 8
  %cur = alloca ptr, align 8
  store ptr %one, ptr %res, align 8
  store i64 %exp, ptr %ex, align 8
  %bh = extractvalue %ArchxBig %base, 1
  %bnull = icmp eq ptr %bh, null
  %pb0 = call fastcc ptr @archx_big_promote(%ArchxBig %base)
  store ptr %pb0, ptr %cur, align 8
  br label %loop
loop:
  %e = load i64, ptr %ex, align 8
  %ezero = icmp eq i64 %e, 0
  br i1 %ezero, label %done, label %body
body:
  %odd0 = and i64 %e, 1
  %odd = icmp ne i64 %odd0, 0
  br i1 %odd, label %mul_r, label %sq
mul_r:
  %r0 = load ptr, ptr %res, align 8
  %c0 = load ptr, ptr %cur, align 8
  %rl0 = load i64, ptr %r0, align 8
  %cl0 = load i64, ptr %c0, align 8
  %ra0 = call i64 @llvm.abs.i64(i64 %rl0, i1 false)
  %ca0 = call i64 @llvm.abs.i64(i64 %cl0, i1 false)
  %rz0 = icmp eq i64 %rl0, 0
  %cz0 = icmp eq i64 %cl0, 0
  %anyz0 = or i1 %rz0, %cz0
  br i1 %anyz0, label %mul_r_zero, label %mul_r_go
mul_r_zero:
  call void @free(ptr %r0)
  %z1 = call fastcc ptr @archx_big_from_i64_heap(i64 0)
  store ptr %z1, ptr %res, align 8
  br label %sq
mul_r_go:
  %rm = call fastcc ptr @archx_big_mag_mul(ptr %r0, i64 %ra0, ptr %c0, i64 %ca0)
  %rlneg = icmp slt i64 %rl0, 0
  %clneg = icmp slt i64 %cl0, 0
  %rneg0 = xor i1 %rlneg, %clneg
  br i1 %rneg0, label %mul_r_neg, label %mul_r_fin
mul_r_neg:
  %rml = load i64, ptr %rm, align 8
  %rmln = sub i64 0, %rml
  store i64 %rmln, ptr %rm, align 8
  br label %mul_r_fin
mul_r_fin:
  call void @free(ptr %r0)
  store ptr %rm, ptr %res, align 8
  br label %sq
sq:
  %e2 = lshr i64 %e, 1
  store i64 %e2, ptr %ex, align 8
  %e2z = icmp eq i64 %e2, 0
  br i1 %e2z, label %loop, label %dosq
dosq:
  %c1 = load ptr, ptr %cur, align 8
  %cl1 = load i64, ptr %c1, align 8
  %ca1 = call i64 @llvm.abs.i64(i64 %cl1, i1 false)
  %cz1 = icmp eq i64 %cl1, 0
  br i1 %cz1, label %loop, label %sq_go
sq_go:
  %sm = call fastcc ptr @archx_big_mag_mul(ptr %c1, i64 %ca1, ptr %c1, i64 %ca1)
  ; a square is never negative
  call fastcc void @archx_big_maybe_free(ptr %c1, i1 %bnull)
  store ptr %sm, ptr %cur, align 8
  br label %loop
done:
  %cf = load ptr, ptr %cur, align 8
  call fastcc void @archx_big_maybe_free(ptr %cf, i1 %bnull)
  %rf = load ptr, ptr %res, align 8
  %w = call fastcc %ArchxBig @archx_bigint_wrap(ptr %rf)
  ret %ArchxBig %w
}

; AX-069: exact `big int` vs `double` comparison. Returns -1 (n<f), 0 (=), 1 (n>f), 2 (NaN).
; Heap bigints have magnitude > i64::MAX, so any finite float with |f| < 2^63 loses on magnitude
; and only same-sign |f| >= 2^63 needs limb comparison. Those floats are exact integers
; (ulp >= 2048); decoding M * 2^exp2 into up to 17 stack limbs and comparing against the bigint's
; normalized limbs is exact and allocation-free. Small-form bigints forward to the i64 helper.
define private fastcc i64 @archx_bigint_cmp_f64(%ArchxBig %n, double %f) {
entry:
  %unord = fcmp uno double %f, %f
  br i1 %unord, label %ret2, label %chk_small
chk_small:
  %nh = extractvalue %ArchxBig %n, 1
  %isnull = icmp eq ptr %nh, null
  br i1 %isnull, label %small, label %heap
small:
  %nv = extractvalue %ArchxBig %n, 0
  %sr = call fastcc i64 @archx_cmp_i64_f64(i64 %nv, double %f)
  ret i64 %sr
heap:
  %bits = bitcast double %f to i64
  %absb = and i64 %bits, 9223372036854775807
  %isinf = icmp eq i64 %absb, 9218868437227405312
  br i1 %isinf, label %inffield, label %heap_go
inffield:
  %fneg = icmp slt i64 %bits, 0
  %ri = select i1 %fneg, i64 1, i64 -1
  ret i64 %ri
heap_go:
  %ln = load i64, ptr %nh, align 8
  %nneg = icmp slt i64 %ln, 0
  %an0 = call i64 @llvm.abs.i64(i64 %ln, i1 false)
  %fzero = icmp eq i64 %absb, 0
  br i1 %fzero, label %fzero_case, label %signs
fzero_case:
  %nzero = icmp eq i64 %an0, 0
  br i1 %nzero, label %ret0, label %fzero_ret
fzero_ret:
  %zr = select i1 %nneg, i64 -1, i64 1
  ret i64 %zr
signs:
  %fneg2 = icmp slt i64 %bits, 0
  %sdiff = xor i1 %nneg, %fneg2
  br i1 %sdiff, label %by_sign, label %same_sign
by_sign:
  %byr = select i1 %nneg, i64 -1, i64 1
  ret i64 %byr
same_sign:
  %exp_field = lshr i64 %absb, 52
  %exp_i = and i64 %exp_field, 2047
  %issub = icmp eq i64 %exp_i, 0
  br i1 %issub, label %mag_n_gt, label %normal
normal:
  %frac_mask = and i64 %absb, 4503599627370495
  %m = or i64 %frac_mask, 4503599627370496
  %exp2_0 = sub i64 %exp_i, 1075
  %exp2neg = icmp slt i64 %exp2_0, 0
  br i1 %exp2neg, label %mag_n_gt, label %cmp_bits
cmp_bits:
  %lfb = add i64 %exp2_0, 53
  %top_idx = sub i64 %an0, 1
  %top_addr = getelementptr i64, ptr %nh, i64 %an0
  %top = load i64, ptr %top_addr, align 8
  %lz = call i64 @llvm.ctlz.i64(i64 %top, i1 false)
  %ntop = sub i64 64, %lz
  %shiftbits = mul i64 %top_idx, 64
  %lnbits = add i64 %shiftbits, %ntop
  %bgt = icmp sgt i64 %lnbits, %lfb
  br i1 %bgt, label %mag_n_gt, label %chk_blt
chk_blt:
  %blt = icmp slt i64 %lnbits, %lfb
  br i1 %blt, label %mag_n_lt, label %build_f_limbs
build_f_limbs:
  %fbuf = alloca [17 x i64], align 8
  call void @llvm.memset.p0.i64(ptr align 8 %fbuf, i8 0, i64 136, i1 false)
  %word = lshr i64 %exp2_0, 6
  %off = and i64 %exp2_0, 63
  %fbase = getelementptr i64, ptr %fbuf, i64 %word
  %mlo = shl i64 %m, %off
  store i64 %mlo, ptr %fbase, align 8
  %offnz = icmp ne i64 %off, 0
  br i1 %offnz, label %spill, label %cmp_limbs
spill:
  %inv = sub i64 64, %off
  %mhi = lshr i64 %m, %inv
  %next_word = add i64 %word, 1
  %nextp = getelementptr i64, ptr %fbuf, i64 %next_word
  store i64 %mhi, ptr %nextp, align 8
  br label %cmp_limbs
cmp_limbs:
  %i = alloca i64, align 8
  store i64 %an0, ptr %i, align 8
  br label %cloop
cloop:
  %iv = load i64, ptr %i, align 8
  %cont = icmp sgt i64 %iv, 0
  br i1 %cont, label %cbody, label %ret0
cbody:
  %im1 = sub i64 %iv, 1
  store i64 %im1, ptr %i, align 8
  %nlimbi = add i64 %im1, 1
  %nptr = getelementptr i64, ptr %nh, i64 %nlimbi
  %nlimb = load i64, ptr %nptr, align 8
  %fptr = getelementptr i64, ptr %fbuf, i64 %im1
  %flimb = load i64, ptr %fptr, align 8
  %ugt = icmp ugt i64 %nlimb, %flimb
  br i1 %ugt, label %mag_n_gt, label %clt
clt:
  %ult = icmp ult i64 %nlimb, %flimb
  br i1 %ult, label %mag_n_lt, label %cloop
mag_n_gt:
  %rgt = select i1 %nneg, i64 -1, i64 1
  ret i64 %rgt
mag_n_lt:
  %rlt = select i1 %nneg, i64 1, i64 -1
  ret i64 %rlt
ret2:
  ret i64 2
ret0:
  ret i64 0
}

define private void @archx_bigint_narrow_fail() cold noreturn nounwind {
entry:
  %c = call i32 (ptr, ...) @printf(ptr @.err.narrow)
  call void @exit(i32 101)
  unreachable
}

define private void @archx_bigint_float_overflow_fail() cold noreturn nounwind {
entry:
  %c = call i32 (ptr, ...) @printf(ptr @.err.bigfloat)
  call void @exit(i32 101)
  unreachable
}

declare { i64, i1 } @llvm.uadd.with.overflow.i64(i64, i64) nounwind readnone speculatable
declare { i64, i1 } @llvm.usub.with.overflow.i64(i64, i64) nounwind readnone speculatable
declare i64 @llvm.abs.i64(i64, i1 immarg) nounwind readnone speculatable willreturn
declare i64 @llvm.ctlz.i64(i64, i1 immarg) nounwind readnone speculatable willreturn
declare double @llvm.fabs.f64(double) nounwind readnone speculatable willreturn
"#;
