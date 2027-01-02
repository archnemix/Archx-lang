//! Pythonic fail helpers (`assert`, negative exponents, zero step, parse failures)
//! and the libm/intrinsic `declare` block. Emitted in the original source order;
//! the orchestrator is in `runtime_py.rs`.
use super::*;

impl Codegen {
    pub(super) fn emit_pythonic_fail_and_declares(&self, out: &mut String) {
        if self.used_neg_exp_fail {
            emit_cstr_global(
                out,
                "@.err.negexp",
                "archx runtime panic: negative exponent in integer `**` (convert to `float` first)\n",
            );
            out.push_str(
                r#"
define private void @archx_neg_exp_fail() cold noreturn nounwind {
entry:
  %c = call i32 (ptr, ...) @printf(ptr @.err.negexp)
  call void @exit(i32 101)
  unreachable
}

"#,
            );
        }

        if self.used_zero_step_fail {
            emit_cstr_global(
                out,
                "@.err.zstep",
                "archx runtime panic: `range()` step argument must not be zero\n",
            );
            out.push_str(
                r#"
define private void @archx_zero_step_fail() cold noreturn nounwind {
entry:
  %c = call i32 (ptr, ...) @printf(ptr @.err.zstep)
  call void @exit(i32 101)
  unreachable
}

"#,
            );
        }

        if self.used_parse_fail {
            emit_cstr_global(
                out,
                "@.err.parse",
                "archx runtime panic: ValueError in string/character conversion\n",
            );
            out.push_str(
                r#"
define private void @archx_parse_fail() cold noreturn nounwind {
entry:
  %c = call i32 (ptr, ...) @printf(ptr @.err.parse)
  call void @exit(i32 101)
  unreachable
}

"#,
            );
        }

        if self.used_value_missing_fail {
            emit_cstr_global(
                out,
                "@.err.valmissing",
                "archx runtime panic: ValueError: list.remove(x): x not in list\n",
            );
            out.push_str(
                r#"
define private void @archx_value_missing_fail() cold noreturn nounwind {
entry:
  %c = call i32 (ptr, ...) @printf(ptr @.err.valmissing)
  call void @exit(i32 101)
  unreachable
}

"#,
            );
        }

        if self.used_assert_fail {
            emit_cstr_global(
                out,
                "@.err.assert.nomsg",
                "archx runtime panic: AssertionError at line %lld\n",
            );
            emit_cstr_global(
                out,
                "@.err.assert.pre",
                "archx runtime panic: AssertionError at line %lld: ",
            );
            out.push_str(
                r#"
define private void @archx_assert_fail(%ArchxStr %msg, i1 %has_msg, i64 %line) cold noreturn {
entry:
  br i1 %has_msg, label %with_msg, label %no_msg
with_msg:
  %c1 = call i32 (ptr, ...) @printf(ptr @.err.assert.pre, i64 %line)
  call fastcc void @archx_str_print(%ArchxStr %msg, i1 true)
  call void @exit(i32 101)
  unreachable
no_msg:
  %c2 = call i32 (ptr, ...) @printf(ptr @.err.assert.nomsg, i64 %line)
  call void @exit(i32 101)
  unreachable
}

"#,
            );
        }

        if self.used_print_float
            || self.used_str_from_float
            || self.used_str_from_int
            || self.used_sprintf_fmt
        {
            out.push_str("declare i32 @sprintf(ptr nocapture writeonly, ptr nocapture readonly, ...) nounwind\n");
        }
        // `strtod` is used both for `float("...")` and for the round-trip probe in the shortest
        // float formatter, so one declaration covers both.
        if self.used_float_from_str
            || self.used_print_float
            || self.used_str_from_float
            || self.used_round_f64
        {
            out.push_str("declare i32 @snprintf(ptr, i64, ptr, ...) nounwind\n");
            out.push_str("declare double @strtod(ptr nocapture readonly, ptr nocapture writeonly) nounwind\n");
        }
        if self.used_input {
            out.push_str("declare i32 @getchar()\n");
            out.push_str("declare i32 @fflush(ptr)\n");
        }
        if self.used_rint_f64 {
            out.push_str("declare double @llvm.rint.f64(double) nounwind readnone speculatable\n");
        }
        if self.used_copysign_f64 {
            out.push_str("declare double @llvm.copysign.f64(double, double) nounwind readnone speculatable\n");
        }
        if self.used_int_to_base_str {
            emit_cstr_global(out, "@.fmt.hexp", "0x%llx");
            emit_cstr_global(out, "@.fmt.octp", "0o%llo");
            emit_cstr_global(out, "@.fmt.binp", "0b%llb");
            out.push_str(
                r#"
; Python renders hex/oct/bin of a negative int with a leading `-` and the magnitude in
; base, which is what the `%llx`-style specifiers cannot express, so build it by hand.
define private fastcc %ArchxStr @archx_int_to_base_str(i64 %n, i32 %base, ptr %reg) {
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
  ; A digit is a letter when its *value* reaches 10, not when the base is 16. Selecting on the base
  ; printed `hex(1)` as `0xX` (it emitted the digit for 33) — every digit that was not already a
  ; letter came out as one of the six letters `V`-`z`. Only bases 16 and 8 reach this code with a
  ; digit >= 10 (octal never does), and both use the same `a`-`f` run, so one comparison suffices.
  %isalpha = icmp uge i64 %rem, 10
  %dig10 = add i64 %rem, 48
  %digalpha = add i64 %rem, 87
  %dig = select i1 %isalpha, i64 %digalpha, i64 %dig10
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
  ; Ascending addresses must read  ['0'] [letter] ['-'] digits, i.e. `-0xff` rather than
  ; `0x-ff`. Write the sign first, then let the prefix overwrite it when the value is
  ; non-negative (the letter lands exactly where the '-' would have been).
  ; The prefix is always `0` + letter in the two bytes below the digits; a negative value
  ; additionally puts its `-` in front of them.
  %psign = getelementptr inbounds i8, ptr %start, i64 -3
  store i8 45, ptr %psign, align 1
  %iz = icmp eq i32 %base, 16
  %io = icmp eq i32 %base, 8
  %pzf = select i1 %iz, i8 120, i8 98
  %pletter = select i1 %io, i8 111, i8 %pzf
  %pzptr = getelementptr inbounds i8, ptr %start, i64 -2
  store i8 48, ptr %pzptr, align 1
  %plptr = getelementptr inbounds i8, ptr %start, i64 -1
  store i8 %pletter, ptr %plptr, align 1
  %pneg2 = getelementptr inbounds i8, ptr %start, i64 -3
  %pstart = select i1 %neg, ptr %pneg2, ptr %pzptr
  %lenp = ptrtoint ptr %end to i64
  %leni = ptrtoint ptr %pstart to i64
  %len = sub i64 %lenp, %leni
  %res = call fastcc %ArchxStr @archx_str_from_slice(ptr nonnull %pstart, i64 %len, ptr %reg)
  ret %ArchxStr %res
}

"#,
            );
        }
        if self.used_pow_f64 {
            // Call the platform CRT `pow` directly, marked `nobuiltin`. CPython computes
            // float `**` by calling the C library `pow`, and the platform libm is the only
            // implementation whose underflow edge matches CPython on every OS: MSVC's CRT
            // returns the smallest subnormal for `pow(2.0, -1075.0)` (so `2.0 ** -1075`
            // prints `5e-324` on Windows) while glibc flushes it to `0.0` (matching Linux
            // CPython). Without `nobuiltin`, clang at -O2 recognises `@pow` as a builtin
            // libcall and SimplifyLibCalls constant-folds `pow(2.0, -1075.0)` with APFloat
            // arithmetic to `0.0` at compile time on every target, which diverges from
            // Windows CPython. The `nobuiltin` function attribute (inherited by every call)
            // makes `LibCallSimplifier::optimizeCall` bail out immediately, so the call is
            // emitted verbatim and resolves to the platform CRT `pow` at runtime.
            out.push_str("declare double @pow(double, double) nounwind nobuiltin\n");
        }
        if self.used_floor_f64 {
            out.push_str("declare double @llvm.floor.f64(double) nounwind readnone speculatable\n");
        }
        if self.used_fabs_f64 && !self.used_bigint {
            out.push_str("declare double @llvm.fabs.f64(double) nounwind readnone speculatable\n");
        }
        if self.used_sqrt_f64 {
            out.push_str("declare double @llvm.sqrt.f64(double) nounwind readnone speculatable\n");
        }
        if self.used_fptosi_sat {
            out.push_str("declare i64 @llvm.fptosi.sat.i64.f64(double) nounwind readnone speculatable\n");
        }
        if self.used_int_div_exact && !self.helper_preamble.contains("llvm.ctlz.i64") {
            out.push_str("declare i64 @llvm.ctlz.i64(i64, i1 immarg) nounwind readnone speculatable willreturn\n");
        }
    }
}
