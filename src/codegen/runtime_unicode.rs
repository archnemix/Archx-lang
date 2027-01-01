//! Compat Unicode string semantics (AX-028): code-point-unit `len`, indexing, slicing,
//! `ord`/`chr`, and full Unicode `upper`/`lower` on top of the unchanged UTF-8 byte storage.
//!
//! Everything here is emitted only when a compat module references it (`used_str_cp` /
//! `used_str_ucase` / `used_str_pad_cp`); native modules keep the byte-unit helpers in
//! `runtime_py.rs`. The case tables come from `unicode_case.rs` (@generated from CPython's own
//! `str.upper`/`str.lower`, so the mappings match the conformance reference by construction).
//!
//! IR conventions (hard-won — see `runtime_bigint.rs` and docs/Thinking.md): no i128, no
//! float-int conversions (MSVC's lld-link cannot resolve the compiler-rt builtins), every SSA
//! name unique within its function, allocas in the entry block, PHI inputs named per
//! predecessor, and no `inbounds`/`nsw` unless the range proof is trivial.

use std::fmt::Write;

use super::unicode_case::{CASED, CASE_IGNORABLE, LOWER_RANGES, LOWER_SPECIAL, UPPER_RANGES, UPPER_SPECIAL};
use super::Codegen;

impl Codegen {
    /// Emits the compat Unicode string runtime once, gated on `used_str_cp` / `used_str_ucase`.
    /// The helpers reference the shared fail helpers (`bounds`, `parse`, `oom`), malloc/free/
    /// memcpy, `@archx_str_from_slice` and `@archx_slice_bounds`; `finalize_runtime_flags`
    /// turns those on together with the flags here.
    pub(super) fn emit_unicode_runtime(&self, out: &mut String) {
        if !self.used_str_cp && !self.used_str_pad_cp && !self.used_str_ucase && !self.used_str_classify {
            return;
        }
        out.push_str(
            r#"
; ---- AX-028: compat Unicode string helpers (code-point units over UTF-8 bytes) ----

; Base byte pointer for a string's bytes: short strings (<= 12 bytes) are materialized into
; the caller's scratch (>= 16 bytes), long strings expose the heap pointer.
define private fastcc ptr @archx_str_bytes(%ArchxStr %s, ptr %scratch) {
entry:
  %w0 = extractvalue %ArchxStr %s, 0
  %w1 = extractvalue %ArchxStr %s, 1
  %len = and i64 %w0, 4294967295
  %short = icmp ule i64 %len, 12
  br i1 %short, label %mat, label %long
mat:
  store i64 %w0, ptr %scratch, align 8
  %sc8 = getelementptr i8, ptr %scratch, i64 8
  store i64 %w1, ptr %sc8, align 8
  %sbase = getelementptr i8, ptr %scratch, i64 4
  ret ptr %sbase
long:
  %raw = and i64 %w1, -4
  %hp = inttoptr i64 %raw to ptr
  ret ptr %hp
}

; Decode one UTF-8 code point at %p: returns { code point, byte length } (input is always
; well-formed — every archx string is built from valid UTF-8).
define private fastcc { i64, i64 } @archx_utf8_decode(ptr %p) {
entry:
  %b0 = load i8, ptr %p, align 1
  %b0w = zext i8 %b0 to i64
  %is1 = icmp ult i8 %b0, -128
  br i1 %is1, label %one, label %chk2
one:
  %r1a = insertvalue { i64, i64 } poison, i64 %b0w, 0
  %r1b = insertvalue { i64, i64 } %r1a, i64 1, 1
  ret { i64, i64 } %r1b
chk2:
  %is2 = icmp ult i8 %b0, -32
  br i1 %is2, label %two, label %chk3
two:
  %p2a = getelementptr i8, ptr %p, i64 1
  %b2a = load i8, ptr %p2a, align 1
  %b2aw = zext i8 %b2a to i64
  %h2 = and i64 %b0w, 31
  %h2s = shl i64 %h2, 6
  %l2 = and i64 %b2aw, 63
  %cp2 = or i64 %h2s, %l2
  %r2a = insertvalue { i64, i64 } poison, i64 %cp2, 0
  %r2b = insertvalue { i64, i64 } %r2a, i64 2, 1
  ret { i64, i64 } %r2b
chk3:
  %is3 = icmp ult i8 %b0, -16
  br i1 %is3, label %three, label %four
three:
  %p3a = getelementptr i8, ptr %p, i64 1
  %b3a = load i8, ptr %p3a, align 1
  %b3aw = zext i8 %b3a to i64
  %p3b = getelementptr i8, ptr %p, i64 2
  %b3b = load i8, ptr %p3b, align 1
  %b3bw = zext i8 %b3b to i64
  %h3 = and i64 %b0w, 15
  %h3s = shl i64 %h3, 12
  %m3 = and i64 %b3aw, 63
  %m3s = shl i64 %m3, 6
  %l3 = and i64 %b3bw, 63
  %cp3a = or i64 %h3s, %m3s
  %cp3 = or i64 %cp3a, %l3
  %r3a = insertvalue { i64, i64 } poison, i64 %cp3, 0
  %r3b = insertvalue { i64, i64 } %r3a, i64 3, 1
  ret { i64, i64 } %r3b
four:
  %p4a = getelementptr i8, ptr %p, i64 1
  %b4a = load i8, ptr %p4a, align 1
  %b4aw = zext i8 %b4a to i64
  %p4b = getelementptr i8, ptr %p, i64 2
  %b4b = load i8, ptr %p4b, align 1
  %b4bw = zext i8 %b4b to i64
  %p4c = getelementptr i8, ptr %p, i64 3
  %b4c = load i8, ptr %p4c, align 1
  %b4cw = zext i8 %b4c to i64
  %h4 = and i64 %b0w, 7
  %h4s = shl i64 %h4, 18
  %m4a = and i64 %b4aw, 63
  %m4as = shl i64 %m4a, 12
  %m4b = and i64 %b4bw, 63
  %m4bs = shl i64 %m4b, 6
  %l4 = and i64 %b4cw, 63
  %cp4a = or i64 %h4s, %m4as
  %cp4b = or i64 %cp4a, %m4bs
  %cp4 = or i64 %cp4b, %l4
  %r4a = insertvalue { i64, i64 } poison, i64 %cp4, 0
  %r4b = insertvalue { i64, i64 } %r4a, i64 4, 1
  ret { i64, i64 } %r4b
}

; Encode %cp (a valid scalar value) as UTF-8 at %dst (>= 4 bytes); returns the byte count.
define private fastcc i64 @archx_utf8_encode(i64 %cp, ptr %dst) {
entry:
  %is1 = icmp ult i64 %cp, 128
  br i1 %is1, label %one, label %chk2
one:
  %c1 = trunc i64 %cp to i8
  store i8 %c1, ptr %dst, align 1
  ret i64 1
chk2:
  %is2 = icmp ult i64 %cp, 2048
  br i1 %is2, label %two, label %chk3
two:
  %t2h = lshr i64 %cp, 6
  %t2a = or i64 %t2h, 192
  %t2ai = trunc i64 %t2a to i8
  store i8 %t2ai, ptr %dst, align 1
  %t2l = and i64 %cp, 63
  %t2b = or i64 %t2l, 128
  %t2bi = trunc i64 %t2b to i8
  %d2b = getelementptr i8, ptr %dst, i64 1
  store i8 %t2bi, ptr %d2b, align 1
  ret i64 2
chk3:
  %is3 = icmp ult i64 %cp, 65536
  br i1 %is3, label %three, label %four
three:
  %t3h = lshr i64 %cp, 12
  %t3a = or i64 %t3h, 224
  %t3ai = trunc i64 %t3a to i8
  store i8 %t3ai, ptr %dst, align 1
  %t3m0 = lshr i64 %cp, 6
  %t3m = and i64 %t3m0, 63
  %t3b = or i64 %t3m, 128
  %t3bi = trunc i64 %t3b to i8
  %d3b = getelementptr i8, ptr %dst, i64 1
  store i8 %t3bi, ptr %d3b, align 1
  %t3l = and i64 %cp, 63
  %t3c = or i64 %t3l, 128
  %t3ci = trunc i64 %t3c to i8
  %d3c = getelementptr i8, ptr %dst, i64 2
  store i8 %t3ci, ptr %d3c, align 1
  ret i64 3
four:
  %t4h = lshr i64 %cp, 18
  %t4a = or i64 %t4h, 240
  %t4ai = trunc i64 %t4a to i8
  store i8 %t4ai, ptr %dst, align 1
  %t4m0 = lshr i64 %cp, 12
  %t4m = and i64 %t4m0, 63
  %t4b = or i64 %t4m, 128
  %t4bi = trunc i64 %t4b to i8
  %d4b = getelementptr i8, ptr %dst, i64 1
  store i8 %t4bi, ptr %d4b, align 1
  %t4l0 = lshr i64 %cp, 6
  %t4l = and i64 %t4l0, 63
  %t4c = or i64 %t4l, 128
  %t4ci = trunc i64 %t4c to i8
  %d4c = getelementptr i8, ptr %dst, i64 2
  store i8 %t4ci, ptr %d4c, align 1
  %t4w = and i64 %cp, 63
  %t4d = or i64 %t4w, 128
  %t4di = trunc i64 %t4d to i8
  %d4d = getelementptr i8, ptr %dst, i64 3
  store i8 %t4di, ptr %d4d, align 1
  ret i64 4
}

; Byte length of %cp's UTF-8 encoding (valid scalars only).
define private fastcc i64 @archx_utf8_len(i64 %cp) {
entry:
  %is1 = icmp ult i64 %cp, 128
  %is2 = icmp ult i64 %cp, 2048
  %is3 = icmp ult i64 %cp, 65536
  %n12 = select i1 %is1, i64 1, i64 2
  %n34 = select i1 %is3, i64 3, i64 4
  %n = select i1 %is2, i64 %n12, i64 %n34
  ret i64 %n
}

; Pack 1..4 bytes at %p into an inline short string.
define private fastcc %ArchxStr @archx_str_pack4(ptr %p, i64 %nb) {
entry:
  %b0 = load i8, ptr %p, align 1
  %b0w = zext i8 %b0 to i64
  %w0a = shl i64 %b0w, 32
  %w0 = or i64 %w0a, %nb
  %m1 = icmp sgt i64 %nb, 1
  br i1 %m1, label %l1, label %fin0
l1:
  %p1 = getelementptr i8, ptr %p, i64 1
  %b1 = load i8, ptr %p1, align 1
  %b1w = zext i8 %b1 to i64
  %b1s = shl i64 %b1w, 40
  %w01 = or i64 %w0, %b1s
  %m2 = icmp sgt i64 %nb, 2
  br i1 %m2, label %l2, label %fin1
l2:
  %p2 = getelementptr i8, ptr %p, i64 2
  %b2 = load i8, ptr %p2, align 1
  %b2w = zext i8 %b2 to i64
  %b2s = shl i64 %b2w, 48
  %w02 = or i64 %w01, %b2s
  %m3 = icmp sgt i64 %nb, 3
  br i1 %m3, label %l3, label %fin2
l3:
  %p3 = getelementptr i8, ptr %p, i64 3
  %b3 = load i8, ptr %p3, align 1
  %b3w = zext i8 %b3 to i64
  %b3s = shl i64 %b3w, 56
  %w03 = or i64 %w02, %b3s
  br label %fin3
fin0:
  %r0a = insertvalue %ArchxStr poison, i64 %w0, 0
  %r0b = insertvalue %ArchxStr %r0a, i64 0, 1
  ret %ArchxStr %r0b
fin1:
  %r1a = insertvalue %ArchxStr poison, i64 %w01, 0
  %r1b = insertvalue %ArchxStr %r1a, i64 0, 1
  ret %ArchxStr %r1b
fin2:
  %r2a = insertvalue %ArchxStr poison, i64 %w02, 0
  %r2b = insertvalue %ArchxStr %r2a, i64 0, 1
  ret %ArchxStr %r2b
fin3:
  %r3a = insertvalue %ArchxStr poison, i64 %w03, 0
  %r3b = insertvalue %ArchxStr %r3a, i64 0, 1
  ret %ArchxStr %r3b
}

; len() in code points: count bytes that are not UTF-8 continuation bytes.
"#,
        );
        if self.used_str_cp {
            let block_start = out.len();
            out.push_str(
                r#"
define private fastcc i64 @archx_str_cp_len(%ArchxStr %s) {
entry:
  %scratch = alloca [16 x i8], align 8
  %w0 = extractvalue %ArchxStr %s, 0
  %len = and i64 %w0, 4294967295
  %base = call fastcc ptr @archx_str_bytes(%ArchxStr %s, ptr %scratch)
  %i = alloca i64, align 8
  %n = alloca i64, align 8
  store i64 0, ptr %i, align 8
  store i64 0, ptr %n, align 8
  br label %loop
loop:
  %iv = load i64, ptr %i, align 8
  %cont = icmp slt i64 %iv, %len
  br i1 %cont, label %body, label %fin
body:
  %bp = getelementptr i8, ptr %base, i64 %iv
  %b = load i8, ptr %bp, align 1
  %bw = zext i8 %b to i64
  %top = and i64 %bw, 192
  %iscont = icmp eq i64 %top, 128
  %nv = load i64, ptr %n, align 8
  %ninc = add i64 %nv, 1
  %nsel = select i1 %iscont, i64 %nv, i64 %ninc
  store i64 %nsel, ptr %n, align 8
  %inext = add i64 %iv, 1
  store i64 %inext, ptr %i, align 8
  br label %loop
fin:
  %nf = load i64, ptr %n, align 8
  ret i64 %nf
}

; Code-point count of the first %bidx bytes (for `find`: byte hit -> code-point index).
define private fastcc i64 @archx_str_cp_of_byte(%ArchxStr %s, i64 %bidx) {
entry:
  %scratch = alloca [16 x i8], align 8
  %base = call fastcc ptr @archx_str_bytes(%ArchxStr %s, ptr %scratch)
  %i = alloca i64, align 8
  %n = alloca i64, align 8
  store i64 0, ptr %i, align 8
  store i64 0, ptr %n, align 8
  br label %loop
loop:
  %iv = load i64, ptr %i, align 8
  %cont = icmp slt i64 %iv, %bidx
  br i1 %cont, label %body, label %fin
body:
  %bp = getelementptr i8, ptr %base, i64 %iv
  %b = load i8, ptr %bp, align 1
  %bw = zext i8 %b to i64
  %top = and i64 %bw, 192
  %iscont = icmp eq i64 %top, 128
  %nv = load i64, ptr %n, align 8
  %ninc = add i64 %nv, 1
  %nsel = select i1 %iscont, i64 %nv, i64 %ninc
  store i64 %nsel, ptr %n, align 8
  %inext = add i64 %iv, 1
  store i64 %inext, ptr %i, align 8
  br label %loop
fin:
  %nf = load i64, ptr %n, align 8
  ret i64 %nf
}

; s[idx] by code point: negative indices wrap, bounds trap in code-point units.
define private fastcc %ArchxStr @archx_str_cp_at(%ArchxStr %s, i64 %idx) {
entry:
  %scratch = alloca [16 x i8], align 8
  %n = call fastcc i64 @archx_str_cp_len(%ArchxStr %s)
  %neg = icmp slt i64 %idx, 0
  %adj = add i64 %idx, %n
  %ei = select i1 %neg, i64 %adj, i64 %idx
  %oob = icmp uge i64 %ei, %n
  br i1 %oob, label %fail, label %ok
fail:
  call void @archx_bounds_fail(i64 %idx, i64 %n)
  unreachable
ok:
  %base = call fastcc ptr @archx_str_bytes(%ArchxStr %s, ptr %scratch)
  %i = alloca i64, align 8
  %off = alloca i64, align 8
  store i64 0, ptr %i, align 8
  store i64 0, ptr %off, align 8
  br label %scan
scan:
  %iv = load i64, ptr %i, align 8
  %done = icmp sge i64 %iv, %ei
  br i1 %done, label %at, label %step
step:
  %ov = load i64, ptr %off, align 8
  %sp = getelementptr i8, ptr %base, i64 %ov
  %dc = call fastcc { i64, i64 } @archx_utf8_decode(ptr %sp)
  %nb = extractvalue { i64, i64 } %dc, 1
  %onext = add i64 %ov, %nb
  store i64 %onext, ptr %off, align 8
  %inext = add i64 %iv, 1
  store i64 %inext, ptr %i, align 8
  br label %scan
at:
  %fo = load i64, ptr %off, align 8
  %fp = getelementptr i8, ptr %base, i64 %fo
  %fdc = call fastcc { i64, i64 } @archx_utf8_decode(ptr %fp)
  %fnb = extractvalue { i64, i64 } %fdc, 1
  %packed = call fastcc %ArchxStr @archx_str_pack4(ptr %fp, i64 %fnb)
  ret %ArchxStr %packed
}

; s[a:b:c] by code points: slice bounds are computed in code-point units (exact CPython
; clamping via @archx_slice_bounds), then mapped to byte ranges through an offset table.
"#,
            );
            if self.is_compat() {
                let old = "fail:\n  call void @archx_bounds_fail(i64 %idx, i64 %n)\n  unreachable";
                let n = "string index out of range".len();
                let new = format!(
                    "fail:\n  call fastcc void @archx_exc_raise_cstr(i64 7, ptr @.exc.msg.strindex, i64 {n})\n  ret %ArchxStr zeroinitializer"
                );
                let seg = out[block_start..].replacen(old, &new, 1);
                out.truncate(block_start);
                out.push_str(&seg);
            }
        }
        if self.used_str_cp && self.referenced_helpers.contains("archx_str_cp_slice") {
            out.push_str(
                r#"
define private fastcc %ArchxStr @archx_str_cp_slice(%ArchxStr %s, i64 %start, i1 %hs, i64 %stop, i1 %he, i64 %step, ptr %reg) {
entry:
  %scratch = alloca [16 x i8], align 8
  %w0 = extractvalue %ArchxStr %s, 0
  %len = and i64 %w0, 4294967295
  %n = call fastcc i64 @archx_str_cp_len(%ArchxStr %s)
  %bnds = call fastcc { i64, i64 } @archx_slice_bounds(i64 %n, i64 %start, i1 %hs, i64 %stop, i1 %he, i64 %step)
  %si = extractvalue { i64, i64 } %bnds, 0
  %cnt = extractvalue { i64, i64 } %bnds, 1
  %empty = icmp sle i64 %cnt, 0
  br i1 %empty, label %ret_empty, label %go
ret_empty:
  ret %ArchxStr zeroinitializer
go:
  %base = call fastcc ptr @archx_str_bytes(%ArchxStr %s, ptr %scratch)
  %tn = add i64 %n, 1
  %tbytes = mul i64 %tn, 8
  %tab = call noalias ptr @malloc(i64 %tbytes)
  %tnull = icmp eq ptr %tab, null
  br i1 %tnull, label %oom, label %fillpre
oom:
  call void @archx_oom_fail()
  unreachable
fillpre:
  %i = alloca i64, align 8
  %off = alloca i64, align 8
  store i64 0, ptr %i, align 8
  store i64 0, ptr %off, align 8
  br label %floop
floop:
  %iv = load i64, ptr %i, align 8
  %fcont = icmp slt i64 %iv, %n
  br i1 %fcont, label %fbody, label %fdone
fbody:
  %tp = getelementptr i64, ptr %tab, i64 %iv
  %ov = load i64, ptr %off, align 8
  store i64 %ov, ptr %tp, align 8
  %bp = getelementptr i8, ptr %base, i64 %ov
  %dc = call fastcc { i64, i64 } @archx_utf8_decode(ptr %bp)
  %nb = extractvalue { i64, i64 } %dc, 1
  %on = add i64 %ov, %nb
  store i64 %on, ptr %off, align 8
  %in = add i64 %iv, 1
  store i64 %in, ptr %i, align 8
  br label %floop
fdone:
  %tpn = getelementptr i64, ptr %tab, i64 %n
  store i64 %len, ptr %tpn, align 8
  %obytes = add i64 %len, 8
  %obuf = call noalias ptr @malloc(i64 %obytes)
  %onull = icmp eq ptr %obuf, null
  br i1 %onull, label %oom, label %gpre
gpre:
  %k = alloca i64, align 8
  %cur = alloca i64, align 8
  %oi = alloca i64, align 8
  store i64 0, ptr %k, align 8
  store i64 %si, ptr %cur, align 8
  store i64 0, ptr %oi, align 8
  br label %gloop
gloop:
  %kv = load i64, ptr %k, align 8
  %gcont = icmp slt i64 %kv, %cnt
  br i1 %gcont, label %gbody, label %gdone
gbody:
  %cv = load i64, ptr %cur, align 8
  %gtp = getelementptr i64, ptr %tab, i64 %cv
  %bo = load i64, ptr %gtp, align 8
  %cv1 = add i64 %cv, 1
  %gtp1 = getelementptr i64, ptr %tab, i64 %cv1
  %bo1 = load i64, ptr %gtp1, align 8
  %gnb = sub i64 %bo1, %bo
  %src = getelementptr i8, ptr %base, i64 %bo
  %oiv = load i64, ptr %oi, align 8
  %dst = getelementptr i8, ptr %obuf, i64 %oiv
  call void @llvm.memcpy.p0.p0.i64(ptr %dst, ptr %src, i64 %gnb, i1 false)
  %oin = add i64 %oiv, %gnb
  store i64 %oin, ptr %oi, align 8
  %cn = add i64 %cv, %step
  store i64 %cn, ptr %cur, align 8
  %kn = add i64 %kv, 1
  store i64 %kn, ptr %k, align 8
  br label %gloop
gdone:
  %olen = load i64, ptr %oi, align 8
  %res = call fastcc %ArchxStr @archx_str_from_slice(ptr %obuf, i64 %olen, ptr %reg)
  call void @free(ptr %obuf)
  call void @free(ptr %tab)
  ret %ArchxStr %res
}

; ord(s): the string must hold exactly one code point (byte length == its UTF-8 length).
"#,
            );
        }
        if self.used_str_cp {
            let block_start = out.len();
            out.push_str(
                r#"
define private fastcc i64 @archx_str_ord(%ArchxStr %s) {
entry:
  %scratch = alloca [16 x i8], align 8
  %w0 = extractvalue %ArchxStr %s, 0
  %len = and i64 %w0, 4294967295
  %z = icmp eq i64 %len, 0
  br i1 %z, label %fail, label %go
fail:
  call void @archx_parse_fail()
  unreachable
go:
  %base = call fastcc ptr @archx_str_bytes(%ArchxStr %s, ptr %scratch)
  %dc = call fastcc { i64, i64 } @archx_utf8_decode(ptr %base)
  %cp = extractvalue { i64, i64 } %dc, 0
  %nb = extractvalue { i64, i64 } %dc, 1
  %one = icmp eq i64 %nb, %len
  br i1 %one, label %ret, label %fail
ret:
  ret i64 %cp
}

; chr(cp): scalar values only — surrogates and values past U+10FFFF trap like CPython's ValueError.
define private fastcc %ArchxStr @archx_str_chr(i64 %cp) {
entry:
  %buf = alloca [8 x i8], align 8
  %big = icmp ugt i64 %cp, 1114111
  br i1 %big, label %fail, label %chksur
chksur:
  %ge = icmp uge i64 %cp, 55296
  %le = icmp ule i64 %cp, 57343
  %sur = and i1 %ge, %le
  br i1 %sur, label %fail, label %ok
fail:
  call void @archx_parse_fail()
  unreachable
ok:
  %nb = call fastcc i64 @archx_utf8_encode(i64 %cp, ptr %buf)
  %r = call fastcc %ArchxStr @archx_str_pack4(ptr %buf, i64 %nb)
  ret %ArchxStr %r
}
"#,
            );
            if self.is_compat() {
                let old_ord = "fail:\n  call void @archx_parse_fail()\n  unreachable";
                let n_ord = "ord() expected a character".len();
                let new_ord = format!(
                    "fail:\n  call fastcc void @archx_exc_raise_cstr(i64 10, ptr @.exc.msg.ordchar, i64 {n_ord})\n  ret i64 0"
                );
                let old_chr = "fail:\n  call void @archx_parse_fail()\n  unreachable";
                let n_chr = "chr() arg not in range(0x110000)".len();
                let new_chr = format!(
                    "fail:\n  call fastcc void @archx_exc_raise_cstr(i64 9, ptr @.exc.msg.chrrange, i64 {n_chr})\n  ret %ArchxStr zeroinitializer"
                );
                let seg = out[block_start..]
                    .replacen(old_ord, &new_ord, 1)
                    .replacen(old_chr, &new_chr, 1);
                out.truncate(block_start);
                out.push_str(&seg);
            }
        }
        self.emit_unicode_case_runtime(out);
        self.emit_unicode_pad_runtime(out);
        self.emit_str_classify_runtime(out);
    }
}

impl Codegen {
    /// Case-mapping tables and the `upper`/`lower` runtime (only when referenced).
    fn emit_unicode_case_runtime(&self, out: &mut String) {
        if !self.used_str_ucase {
            return;
        }
        out.push_str(
            r#"
%UcaseRange = type { i32, i32, i32 }
%UcaseSpecial = type { i32, i32, [12 x i8] }
%CIRange = type { i32, i32 }
"#,
        );
        // Case-ignorable + cased ranges for the final-sigma rule.
        let _ = writeln!(
            out,
            "@.ucase.ci = private unnamed_addr constant [{} x %CIRange] [",
            CASE_IGNORABLE.len()
        );
        for (i, (lo, hi)) in CASE_IGNORABLE.iter().enumerate() {
            let comma = if i + 1 == CASE_IGNORABLE.len() { "" } else { "," };
            let _ = writeln!(out, "  %CIRange {{ i32 {lo}, i32 {hi} }}{comma}");
        }
        out.push_str("]\n");
        let _ = writeln!(
            out,
            "@.ucase.cased = private unnamed_addr constant [{} x %CIRange] [",
            CASED.len()
        );
        for (i, (lo, hi)) in CASED.iter().enumerate() {
            let comma = if i + 1 == CASED.len() { "" } else { "," };
            let _ = writeln!(out, "  %CIRange {{ i32 {lo}, i32 {hi} }}{comma}");
        }
        out.push_str("]\n");
        let mut emit_ranges = |name: &str, rows: &[(u32, u32, i32)]| {
            let _ = writeln!(
                out,
                "@.ucase.{name} = private unnamed_addr constant [{} x %UcaseRange] [",
                rows.len()
            );
            for (i, (lo, hi, delta)) in rows.iter().enumerate() {
                let comma = if i + 1 == rows.len() { "" } else { "," };
                let _ = writeln!(out, "  %UcaseRange {{ i32 {lo}, i32 {hi}, i32 {delta} }}{comma}");
            }
            out.push_str("]\n");
        };
        emit_ranges("up", UPPER_RANGES);
        emit_ranges("lo", LOWER_RANGES);
        let mut emit_specials = |name: &str, rows: &[(u32, &[u8])]| {
            let _ = writeln!(
                out,
                "@.ucase.{name}.sp = private unnamed_addr constant [{} x %UcaseSpecial] [",
                rows.len()
            );
            for (i, (cp, bytes)) in rows.iter().enumerate() {
                let mut padded = String::new();
                for j in 0..12 {
                    let b = bytes.get(j).copied().unwrap_or(0);
                    let _ = write!(padded, "i8 {b}, ");
                }
                padded.truncate(padded.len() - 2);
                let comma = if i + 1 == rows.len() { "" } else { "," };
                let _ = writeln!(
                    out,
                    "  %UcaseSpecial {{ i32 {cp}, i32 {}, [12 x i8] [{padded}] }}{comma}",
                    bytes.len()
                );
            }
            out.push_str("]\n");
        };
        emit_specials("up", UPPER_SPECIAL);
        emit_specials("lo", LOWER_SPECIAL);

        let _ = write!(
            out,
            r#"
; 1:1 case delta for %cp via binary search over the range table; i64 max = no 1:1 mapping.
define private fastcc i64 @archx_ucase_map(i64 %cp, i1 %upper) {{
entry:
  %tab = select i1 %upper, ptr @.ucase.up, ptr @.ucase.lo
  %n = select i1 %upper, i64 {up_n}, i64 {lo_n}
  %lo = alloca i64, align 8
  %hi = alloca i64, align 8
  store i64 0, ptr %lo, align 8
  store i64 %n, ptr %hi, align 8
  br label %loop
loop:
  %lov = load i64, ptr %lo, align 8
  %hiv = load i64, ptr %hi, align 8
  %more = icmp slt i64 %lov, %hiv
  br i1 %more, label %body, label %miss
body:
  %sum = add i64 %lov, %hiv
  %mid = lshr i64 %sum, 1
  %rp = getelementptr %UcaseRange, ptr %tab, i64 %mid
  %rlo_p = getelementptr %UcaseRange, ptr %tab, i64 %mid, i32 0
  %rlo32 = load i32, ptr %rlo_p, align 4
  %rlo64 = sext i32 %rlo32 to i64
  %rhi_p = getelementptr %UcaseRange, ptr %tab, i64 %mid, i32 1
  %rhi32 = load i32, ptr %rhi_p, align 4
  %rhi64 = sext i32 %rhi32 to i64
  %below = icmp slt i64 %cp, %rlo64
  %above = icmp sgt i64 %cp, %rhi64
  br i1 %below, label %go_lo, label %chk_hi
chk_hi:
  br i1 %above, label %go_hi, label %hit
go_lo:
  store i64 %mid, ptr %hi, align 8
  br label %loop
go_hi:
  %midp = add i64 %mid, 1
  store i64 %midp, ptr %lo, align 8
  br label %loop
hit:
  %rd_p = getelementptr %UcaseRange, ptr %tab, i64 %mid, i32 2
  %rd32 = load i32, ptr %rd_p, align 4
  %rd64 = sext i32 %rd32 to i64
  ret i64 %rd64
miss:
  ret i64 9223372036854775807
}}

; Length-changing mapping for %cp: writes the expansion bytes to %dst (when non-null) and
; returns the byte count, or 0 when %cp has no special mapping.
define private fastcc i64 @archx_ucase_special(i64 %cp, i1 %upper, ptr %dst) {{
entry:
  %tab = select i1 %upper, ptr @.ucase.up.sp, ptr @.ucase.lo.sp
  %n = select i1 %upper, i64 {up_sn}, i64 {lo_sn}
  %lo = alloca i64, align 8
  %hi = alloca i64, align 8
  store i64 0, ptr %lo, align 8
  store i64 %n, ptr %hi, align 8
  br label %loop
loop:
  %lov = load i64, ptr %lo, align 8
  %hiv = load i64, ptr %hi, align 8
  %more = icmp slt i64 %lov, %hiv
  br i1 %more, label %body, label %miss
body:
  %sum = add i64 %lov, %hiv
  %mid = lshr i64 %sum, 1
  %rcp_p = getelementptr %UcaseSpecial, ptr %tab, i64 %mid, i32 0
  %rcp32 = load i32, ptr %rcp_p, align 4
  %rcp64 = sext i32 %rcp32 to i64
  %below = icmp slt i64 %cp, %rcp64
  %above = icmp sgt i64 %cp, %rcp64
  br i1 %below, label %go_lo, label %chk_hi
chk_hi:
  br i1 %above, label %go_hi, label %hit
go_lo:
  store i64 %mid, ptr %hi, align 8
  br label %loop
go_hi:
  %midp = add i64 %mid, 1
  store i64 %midp, ptr %lo, align 8
  br label %loop
hit:
  %rlen_p = getelementptr %UcaseSpecial, ptr %tab, i64 %mid, i32 1
  %rlen32 = load i32, ptr %rlen_p, align 4
  %rlen = sext i32 %rlen32 to i64
  %write = icmp eq ptr %dst, null
  br i1 %write, label %ret, label %copy
copy:
  %bytes_p = getelementptr %UcaseSpecial, ptr %tab, i64 %mid, i32 2, i64 0
  call void @llvm.memcpy.p0.p0.i64(ptr %dst, ptr %bytes_p, i64 %rlen, i1 false)
  br label %ret
ret:
  ret i64 %rlen
miss:
  ret i64 0
}}
"#,
            up_n = UPPER_RANGES.len(),
            lo_n = LOWER_RANGES.len(),
            up_sn = UPPER_SPECIAL.len(),
            lo_sn = LOWER_SPECIAL.len(),
        );

        let _ = write!(
            out,
            r#"
; Full Unicode upper/lower (AX-028). ASCII-only strings take the byte loop; anything else is
; decoded per code point, mapped (special expansion, else 1:1 delta, else identity), and
; re-encoded. Two passes: exact output length first, then the fill.

; Greek final-sigma context check (Unicode Default Case Conversion): the Sigma occupying
; bytes [%si, %si+%snb) is FINAL iff a cased code point precedes it (scanning left past
; case-ignorable) AND no cased code point follows it (scanning right past case-ignorable).
; cased = General_Category Lu/Ll/Lt (@.ucase.cased); case-ignorable = @.ucase.ci table.
; %base = byte pointer, %nbytes = byte length. Returns i1 true = final (map to 03C2).
define private fastcc i1 @archx_ucase_sig(ptr %base, i64 %nbytes, i64 %si, i64 %snb) {{
entry:
  ; ---- scan left for a preceding cased char ----
  br label %bl
bl:
  %bj = phi i64 [ %si, %entry ], [ %bj1, %bskip ]
  %ble0 = icmp sle i64 %bj, 0
  br i1 %ble0, label %bnoc, label %bhave
bhave:
  ; walk back one code point: continuation bytes are (b & 0xC0) == 0x80
  %bstart = sub i64 %bj, 1
  br label %bfind
bfind:
  %bk = phi i64 [ %bstart, %bhave ], [ %bk1, %bcont ]
  %bkp = getelementptr i8, ptr %base, i64 %bk
  %bkb = load i8, ptr %bkp, align 1
  %bkbw = zext i8 %bkb to i64
  %bcontq = and i64 %bkbw, 192
  %biscont = icmp eq i64 %bcontq, 128
  %bkgt = icmp sgt i64 %bk, 0
  %bback = and i1 %biscont, %bkgt
  br i1 %bback, label %bcont, label %bdec
bcont:
  %bk1 = sub i64 %bk, 1
  br label %bfind
bdec:
  %bdc = call fastcc {{ i64, i64 }} @archx_utf8_decode(ptr %bkp)
  %bcp = extractvalue {{ i64, i64 }} %bdc, 0
  %bci = call fastcc i1 @archx_ucase_ci(i64 %bcp)
  br i1 %bci, label %bskip, label %bchkcase
bskip:
  %bj1 = sub i64 %bk, 0
  br label %bl
bchkcase:
  %bcased = call fastcc i1 @archx_ucase_cased(i64 %bcp)
  br i1 %bcased, label %byesc, label %bnoc
byesc:
  br label %after
bnoc:
  ; no cased char before -> not final
  ret i1 false
after:
  ; ---- scan right: any cased char (past case-ignorable) blocks final ----
  %fstart = add i64 %si, %snb
  br label %fl
fl:
  %fj = phi i64 [ %fstart, %after ], [ %fj1, %fskip ]
  %fge = icmp sge i64 %fj, %nbytes
  br i1 %fge, label %ffinal, label %fhave
fhave:
  %fp = getelementptr i8, ptr %base, i64 %fj
  %fdc = call fastcc {{ i64, i64 }} @archx_utf8_decode(ptr %fp)
  %fcp = extractvalue {{ i64, i64 }} %fdc, 0
  %fnb = extractvalue {{ i64, i64 }} %fdc, 1
  %fci = call fastcc i1 @archx_ucase_ci(i64 %fcp)
  br i1 %fci, label %fskip, label %fchkcase
fskip:
  %fj1 = add i64 %fj, %fnb
  br label %fl
fchkcase:
  %fcased = call fastcc i1 @archx_ucase_cased(i64 %fcp)
  br i1 %fcased, label %fnotfinal, label %fstop
fstop:
  ; a non-CI, non-cased char ends the word -> final
  br label %ffinal
fnotfinal:
  ret i1 false
ffinal:
  ret i1 true
}}

; Case-ignorable membership (binary search over @.ucase.ci ranges).
define private fastcc i1 @archx_ucase_ci(i64 %cp) {{
entry:
  %lo = alloca i64, align 8
  %hi = alloca i64, align 8
  store i64 0, ptr %lo, align 8
  store i64 {ci_n}, ptr %hi, align 8
  br label %loop
loop:
  %lov = load i64, ptr %lo, align 8
  %hiv = load i64, ptr %hi, align 8
  %more = icmp slt i64 %lov, %hiv
  br i1 %more, label %body, label %miss
body:
  %sum = add i64 %lov, %hiv
  %mid = lshr i64 %sum, 1
  %rlo_p = getelementptr %CIRange, ptr @.ucase.ci, i64 %mid, i32 0
  %rlo32 = load i32, ptr %rlo_p, align 4
  %rlo64 = sext i32 %rlo32 to i64
  %rhi_p = getelementptr %CIRange, ptr @.ucase.ci, i64 %mid, i32 1
  %rhi32 = load i32, ptr %rhi_p, align 4
  %rhi64 = sext i32 %rhi32 to i64
  %below = icmp slt i64 %cp, %rlo64
  %above = icmp sgt i64 %cp, %rhi64
  br i1 %below, label %go_lo, label %chk_hi
chk_hi:
  br i1 %above, label %go_hi, label %hit
go_lo:
  store i64 %mid, ptr %hi, align 8
  br label %loop
go_hi:
  %midp = add i64 %mid, 1
  store i64 %midp, ptr %lo, align 8
  br label %loop
hit:
  ret i1 true
miss:
  ret i1 false
}}

; Cased membership (Lu/Ll/Lt) for the final-sigma rule: binary search over @.ucase.cased.
define private fastcc i1 @archx_ucase_cased(i64 %cp) {{
entry:
  %lo = alloca i64, align 8
  %hi = alloca i64, align 8
  store i64 0, ptr %lo, align 8
  store i64 {cased_n}, ptr %hi, align 8
  br label %loop
loop:
  %lov = load i64, ptr %lo, align 8
  %hiv = load i64, ptr %hi, align 8
  %more = icmp slt i64 %lov, %hiv
  br i1 %more, label %body, label %miss
body:
  %sum = add i64 %lov, %hiv
  %mid = lshr i64 %sum, 1
  %rlo_p = getelementptr %CIRange, ptr @.ucase.cased, i64 %mid, i32 0
  %rlo32 = load i32, ptr %rlo_p, align 4
  %rlo64 = sext i32 %rlo32 to i64
  %rhi_p = getelementptr %CIRange, ptr @.ucase.cased, i64 %mid, i32 1
  %rhi32 = load i32, ptr %rhi_p, align 4
  %rhi64 = sext i32 %rhi32 to i64
  %below = icmp slt i64 %cp, %rlo64
  %above = icmp sgt i64 %cp, %rhi64
  br i1 %below, label %go_lo, label %chk_hi
chk_hi:
  br i1 %above, label %go_hi, label %hit
go_lo:
  store i64 %mid, ptr %hi, align 8
  br label %loop
go_hi:
  %midp = add i64 %mid, 1
  store i64 %midp, ptr %lo, align 8
  br label %loop
hit:
  ret i1 true
miss:
  ret i1 false
}}

define private fastcc %ArchxStr @archx_str_ucase(%ArchxStr %s, i1 %upper, ptr %reg) {{
entry:
  %scratch = alloca [16 x i8], align 8
  %w0 = extractvalue %ArchxStr %s, 0
  %len = and i64 %w0, 4294967295
  %z = icmp eq i64 %len, 0
  br i1 %z, label %ret_empty, label %go
ret_empty:
  ret %ArchxStr zeroinitializer
go:
  %base = call fastcc ptr @archx_str_bytes(%ArchxStr %s, ptr %scratch)
  %i = alloca i64, align 8
  store i64 0, ptr %i, align 8
  br label %scan
scan:
  %iv = load i64, ptr %i, align 8
  %scont = icmp slt i64 %iv, %len
  br i1 %scont, label %sbody, label %ascii
sbody:
  %sbp = getelementptr i8, ptr %base, i64 %iv
  %sb = load i8, ptr %sbp, align 1
  %hi = icmp slt i8 %sb, 0
  br i1 %hi, label %slow1, label %snext
snext:
  %inext = add i64 %iv, 1
  store i64 %inext, ptr %i, align 8
  br label %scan
ascii:
  %abuf = call noalias ptr @malloc(i64 %len)
  %anull = icmp eq ptr %abuf, null
  br i1 %anull, label %oom, label %aloop_pre
oom:
  call void @archx_oom_fail()
  unreachable
aloop_pre:
  store i64 0, ptr %i, align 8
  br label %aloop
aloop:
  %aiv = load i64, ptr %i, align 8
  %acont = icmp slt i64 %aiv, %len
  br i1 %acont, label %abody, label %adone
abody:
  %abp = getelementptr i8, ptr %base, i64 %aiv
  %ab = load i8, ptr %abp, align 1
  ; upper: [a-z] -> -32; lower: [A-Z] -> +32
  %abw = zext i8 %ab to i64
  %islo = icmp uge i64 %abw, 97
  %ishiz = icmp ule i64 %abw, 122
  %islc = and i1 %islo, %ishiz
  %isup = icmp uge i64 %abw, 65
  %isuz = icmp ule i64 %abw, 90
  %isuc = and i1 %isup, %isuz
  %hit_up = and i1 %islc, %upper
  %notu = xor i1 %upper, true
  %hit_lo = and i1 %isuc, %notu
  %hit = or i1 %hit_up, %hit_lo
  %dn = sub i64 %abw, 32
  %up_ = add i64 %abw, 32
  %sel1 = select i1 %hit_up, i64 %dn, i64 %abw
  %sel2 = select i1 %hit_lo, i64 %up_, i64 %sel1
  %seli = trunc i64 %sel2 to i8
  %adp = getelementptr i8, ptr %abuf, i64 %aiv
  store i8 %seli, ptr %adp, align 1
  %ainext = add i64 %aiv, 1
  store i64 %ainext, ptr %i, align 8
  br label %aloop
adone:
  %ares = call fastcc %ArchxStr @archx_str_from_slice(ptr %abuf, i64 %len, ptr %reg)
  call void @free(ptr %abuf)
  ret %ArchxStr %ares
slow1:
  ; pass 1: exact output byte length
  %off = alloca i64, align 8
  %total = alloca i64, align 8
  store i64 %iv, ptr %off, align 8
  store i64 %iv, ptr %total, align 8
  br label %p1loop
p1loop:
  %p1off = load i64, ptr %off, align 8
  %p1cont = icmp slt i64 %p1off, %len
  br i1 %p1cont, label %p1body, label %p1done
p1body:
  %p1bp = getelementptr i8, ptr %base, i64 %p1off
  %p1dc = call fastcc {{ i64, i64 }} @archx_utf8_decode(ptr %p1bp)
  %p1cp = extractvalue {{ i64, i64 }} %p1dc, 0
  %p1nb = extractvalue {{ i64, i64 }} %p1dc, 1
  %p1sp = call fastcc i64 @archx_ucase_special(i64 %p1cp, i1 %upper, ptr null)
  %p1issp = icmp sgt i64 %p1sp, 0
  br i1 %p1issp, label %p1spb, label %p1map
p1spb:
  %p1t = load i64, ptr %total, align 8
  %p1tn = add i64 %p1t, %p1sp
  store i64 %p1tn, ptr %total, align 8
  br label %p1next
p1map:
  %p1d = call fastcc i64 @archx_ucase_map(i64 %p1cp, i1 %upper)
  %p1has = icmp ne i64 %p1d, 9223372036854775807
  ; Greek final-sigma rule (lowercase only, needs the rest of the word, so it cannot be a table entry)
  %p1issg = icmp eq i64 %p1cp, 931
  %p1notu = xor i1 %upper, true
  %p1sgc = and i1 %p1issg, %p1notu
  br i1 %p1sgc, label %p1sig, label %p1hasc
p1sig:
  %p1fin = call fastcc i1 @archx_ucase_sig(ptr %base, i64 %len, i64 %p1off, i64 %p1nb)
  br i1 %p1fin, label %p1enc2, label %p1hasc
p1hasc:
  br i1 %p1has, label %p1enc, label %p1id
p1enc2:
  ; final sigma maps to 03C2 (2 bytes); the non-final table entry 03C3 is also 2 bytes.
  %p1t4 = load i64, ptr %total, align 8
  %p1tn4 = add i64 %p1t4, 2
  store i64 %p1tn4, ptr %total, align 8
  br label %p1next
p1enc:
  %p1mcp = add i64 %p1cp, %p1d
  %p1ml = call fastcc i64 @archx_utf8_len(i64 %p1mcp)
  %p1t2 = load i64, ptr %total, align 8
  %p1tn2 = add i64 %p1t2, %p1ml
  store i64 %p1tn2, ptr %total, align 8
  br label %p1next
p1id:
  %p1t3 = load i64, ptr %total, align 8
  %p1tn3 = add i64 %p1t3, %p1nb
  store i64 %p1tn3, ptr %total, align 8
  br label %p1next
p1next:
  %p1on = add i64 %p1off, %p1nb
  store i64 %p1on, ptr %off, align 8
  br label %p1loop
p1done:
  %tlen = load i64, ptr %total, align 8
  %tbufsz = add i64 %tlen, 8
  %tbuf = call noalias ptr @malloc(i64 %tbufsz)
  %tnull = icmp eq ptr %tbuf, null
  br i1 %tnull, label %oom, label %p2pre
p2pre:
  %oi = alloca i64, align 8
  store i64 0, ptr %off, align 8
  store i64 0, ptr %oi, align 8
  br label %p2loop
p2loop:
  %p2off = load i64, ptr %off, align 8
  %p2cont = icmp slt i64 %p2off, %len
  br i1 %p2cont, label %p2body, label %p2done
p2body:
  %p2bp = getelementptr i8, ptr %base, i64 %p2off
  %p2dc = call fastcc {{ i64, i64 }} @archx_utf8_decode(ptr %p2bp)
  %p2cp = extractvalue {{ i64, i64 }} %p2dc, 0
  %p2nb = extractvalue {{ i64, i64 }} %p2dc, 1
  %p2oi = load i64, ptr %oi, align 8
  %p2dst = getelementptr i8, ptr %tbuf, i64 %p2oi
  %p2sp = call fastcc i64 @archx_ucase_special(i64 %p2cp, i1 %upper, ptr %p2dst)
  %p2issp = icmp sgt i64 %p2sp, 0
  br i1 %p2issp, label %p2spb, label %p2map
p2spb:
  %p2oin = add i64 %p2oi, %p2sp
  store i64 %p2oin, ptr %oi, align 8
  br label %p2next
p2map:
  %p2d = call fastcc i64 @archx_ucase_map(i64 %p2cp, i1 %upper)
  %p2has = icmp ne i64 %p2d, 9223372036854775807
  %p2issg = icmp eq i64 %p2cp, 931
  %p2notu = xor i1 %upper, true
  %p2sgc = and i1 %p2issg, %p2notu
  br i1 %p2sgc, label %p2sig, label %p2hasc
p2sig:
  %p2fin = call fastcc i1 @archx_ucase_sig(ptr %base, i64 %len, i64 %p2off, i64 %p2nb)
  br i1 %p2fin, label %p2sigw, label %p2hasc
p2sigw:
  ; final sigma: write 03C2 (0xCF 0x82). The table entry for 931 is the non-final 03C3.
  store i8 -49, ptr %p2dst, align 1
  %p2dst1 = getelementptr i8, ptr %p2dst, i64 1
  store i8 -126, ptr %p2dst1, align 1
  %p2oin4 = add i64 %p2oi, 2
  store i64 %p2oin4, ptr %oi, align 8
  br label %p2next
p2hasc:
  ; non-final sigma falls through to the table entry (03C2)
  br i1 %p2has, label %p2enc, label %p2id
p2enc:
  %p2mcp = add i64 %p2cp, %p2d
  %p2w = call fastcc i64 @archx_utf8_encode(i64 %p2mcp, ptr %p2dst)
  %p2oin2 = add i64 %p2oi, %p2w
  store i64 %p2oin2, ptr %oi, align 8
  br label %p2next
p2id:
  call void @llvm.memcpy.p0.p0.i64(ptr %p2dst, ptr %p2bp, i64 %p2nb, i1 false)
  %p2oin3 = add i64 %p2oi, %p2nb
  store i64 %p2oin3, ptr %oi, align 8
  br label %p2next
p2next:
  %p2on = add i64 %p2off, %p2nb
  store i64 %p2on, ptr %off, align 8
  br label %p2loop
p2done:
  %tres = call fastcc %ArchxStr @archx_str_from_slice(ptr %tbuf, i64 %tlen, ptr %reg)
  call void @free(ptr %tbuf)
  ret %ArchxStr %tres
}}
"#,
            ci_n = CASE_IGNORABLE.len(),
            cased_n = CASED.len(),
        );
    }

        if self.used_str_title {
            out.push_str(
                r#"
; CPython str.title: upper-case the first cased char of each word, lower-case the rest.
define private fastcc %ArchxStr @archx_str_title(%ArchxStr %s, ptr %reg) {
entry:
  %scratch = alloca [16 x i8], align 8
  %w0 = extractvalue %ArchxStr %s, 0
  %len = and i64 %w0, 4294967295
  %z = icmp eq i64 %len, 0
  br i1 %z, label %ret_empty, label %go
ret_empty:
  ret %ArchxStr zeroinitializer
go:
  %base = call fastcc ptr @archx_str_bytes(%ArchxStr %s, ptr %scratch)
  %bufsz = mul i64 %len, 4
  %buflen = add i64 %bufsz, 8
  %buf = call noalias ptr @malloc(i64 %buflen)
  %isnull = icmp eq ptr %buf, null
  br i1 %isnull, label %oom, label %pre
oom:
  call void @archx_oom_fail()
  unreachable
pre:
  %off = alloca i64, align 8
  %outpos = alloca i64, align 8
  %word = alloca i1, align 1
  store i64 0, ptr %off, align 8
  store i64 0, ptr %outpos, align 8
  store i1 false, ptr %word, align 1
  br label %loop
loop:
  %i = load i64, ptr %off, align 8
  %more = icmp slt i64 %i, %len
  br i1 %more, label %body, label %done
body:
  %bp = getelementptr i8, ptr %base, i64 %i
  %dc = call fastcc { i64, i64 } @archx_utf8_decode(ptr %bp)
  %cp = extractvalue { i64, i64 } %dc, 0
  %nb = extractvalue { i64, i64 } %dc, 1
  %cased = call fastcc i1 @archx_ucase_cased(i64 %cp)
  br i1 %cased, label %cased_cp, label %plain_cp
cased_cp:
  %inword = load i1, ptr %word, align 1
  %upper = xor i1 %inword, true
  %d = call fastcc i64 @archx_ucase_map(i64 %cp, i1 %upper)
  %hasmap = icmp ne i64 %d, 9223372036854775807
  br i1 %hasmap, label %mapped, label %copy_cased
mapped:
  %mcp = add i64 %cp, %d
  %oi = load i64, ptr %outpos, align 8
  %dst = getelementptr i8, ptr %buf, i64 %oi
  %w = call fastcc i64 @archx_utf8_encode(i64 %mcp, ptr %dst)
  %oin = add i64 %oi, %w
  store i64 %oin, ptr %outpos, align 8
  store i1 true, ptr %word, align 1
  br label %next
copy_cased:
  %oi2 = load i64, ptr %outpos, align 8
  %dst2 = getelementptr i8, ptr %buf, i64 %oi2
  call void @llvm.memcpy.p0.p0.i64(ptr %dst2, ptr %bp, i64 %nb, i1 false)
  %oin2 = add i64 %oi2, %nb
  store i64 %oin2, ptr %outpos, align 8
  store i1 true, ptr %word, align 1
  br label %next
plain_cp:
  %oi3 = load i64, ptr %outpos, align 8
  %dst3 = getelementptr i8, ptr %buf, i64 %oi3
  call void @llvm.memcpy.p0.p0.i64(ptr %dst3, ptr %bp, i64 %nb, i1 false)
  %oin3 = add i64 %oi3, %nb
  store i64 %oin3, ptr %outpos, align 8
  store i1 false, ptr %word, align 1
  br label %next
next:
  %n = load i64, ptr %off, align 8
  %n2 = add i64 %n, %nb
  store i64 %n2, ptr %off, align 8
  br label %loop
done:
  %tlen = load i64, ptr %outpos, align 8
  %res = call fastcc %ArchxStr @archx_str_from_slice(ptr %buf, i64 %tlen, ptr %reg)
  call void @free(ptr %buf)
  ret %ArchxStr %res
}

"#,
            );
        }
    }

    /// Compat format-width padding: width is measured in code points (CPython), bytes copied.
    fn emit_unicode_pad_runtime(&self, out: &mut String) {
        if !self.used_str_pad_cp {
            return;
        }
        out.push_str(
            r#"
; str_pad with the width measured in code points (compat); fill is a single byte.
define private fastcc %ArchxStr @archx_str_pad_cp(%ArchxStr %s, i64 %width, i8 %fill, i64 %align, ptr %reg) {
entry:
  %w0 = extractvalue %ArchxStr %s, 0
  %blen = and i64 %w0, 4294967295
  %cplen = call fastcc i64 @archx_str_cp_len(%ArchxStr %s)
  %room = sub i64 %width, %cplen
  %fits = icmp sle i64 %room, 0
  br i1 %fits, label %ret_raw, label %build
ret_raw:
  %cloned = call fastcc %ArchxStr @archx_str_clone(%ArchxStr %s)
  ret %ArchxStr %cloned
build:
  %sbuf = alloca [16 x i8], align 8
  %sptr = call fastcc ptr @archx_str_bytes(%ArchxStr %s, ptr %sbuf)
  %tot = add i64 %blen, %room
  %bufsz = add i64 %tot, 8
  %buf = call noalias ptr @malloc(i64 %bufsz)
  %isnull = icmp eq ptr %buf, null
  br i1 %isnull, label %oom, label %fill_left
oom:
  call void @archx_oom_fail()
  unreachable
fill_left:
  %is_left = icmp eq i64 %align, 0
  br i1 %is_left, label %pad_right, label %chk_center
chk_center:
  %is_center = icmp eq i64 %align, 2
  br i1 %is_center, label %pad_center, label %pad_left
pad_right:
  call void @llvm.memcpy.p0.p0.i64(ptr %buf, ptr %sptr, i64 %blen, i1 false)
  %rbase = getelementptr i8, ptr %buf, i64 %blen
  call void @llvm.memset.p0.i64(ptr %rbase, i8 %fill, i64 %room, i1 false)
  br label %done
pad_left:
  call void @llvm.memset.p0.i64(ptr %buf, i8 %fill, i64 %room, i1 false)
  %lbase = getelementptr i8, ptr %buf, i64 %room
  call void @llvm.memcpy.p0.p0.i64(ptr %lbase, ptr %sptr, i64 %blen, i1 false)
  br label %done
pad_center:
  %left_pad = lshr i64 %room, 1
  %right_pad = sub i64 %room, %left_pad
  call void @llvm.memset.p0.i64(ptr %buf, i8 %fill, i64 %left_pad, i1 false)
  %cbase = getelementptr i8, ptr %buf, i64 %left_pad
  call void @llvm.memcpy.p0.p0.i64(ptr %cbase, ptr %sptr, i64 %blen, i1 false)
  %crbase = getelementptr i8, ptr %cbase, i64 %blen
  call void @llvm.memset.p0.i64(ptr %crbase, i8 %fill, i64 %right_pad, i1 false)
  br label %done
done:
  %res = call fastcc %ArchxStr @archx_str_from_slice(ptr %buf, i64 %tot, ptr %reg)
  call void @free(ptr %buf)
  ret %ArchxStr %res
}
"#,
        );
    }
}
