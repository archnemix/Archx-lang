//! AX-039 (`std.math`): the libm runtime behind `stdlib/math.archx.lang`.
//!
//! This file owns the part of `std.math` that Archx source cannot express — the language has no
//! `extern "C"` declarations yet (that is AX-044) — namely the calls into the platform C math
//! library (`sqrt`, `cbrt`, `pow`, `sin`, `cos`, `log`, `exp`, …). Every intrinsic here is a
//! one-line typed passthrough: `double` in, `double` out (or `i1` for the predicates), so the
//! stdlib wrappers typecheck and emit like ordinary `pub fn`s.
//!
//! ## Bit-for-bit contract (the acceptance criterion)
//!
//! CPython's `math` module is itself a thin wrapper over the same platform libm, so calling libm
//! directly is what makes `std.math.sqrt(2.0)` byte-identical to `math.sqrt(2.0)` *on the same
//! machine*. Three properties keep that honest:
//!
//! * The exactly-specified operations (`sqrt`, `floor`, `ceil`, `trunc`, `fabs`, `copysign`,
//!   `fma`, `hypot`, `fmod`, `floor_mod`) are correctly rounded or bit-exact by C99/IEEE-754 on
//!   every target, so they match everywhere, not just on one host. `cbrt` is a deliberate
//!   exception to "bit-for-bit vs CPython": CPython's `math.cbrt` is *correctly rounded* while
//!   glibc's `cbrt` is not (glibc `cbrt(27.0)` is `3.0000000000000004`, CPython's is `3.0`), so a
//!   last-ulp difference there is a platform-libm difference, not an Archx bug.
//! * The transcendental functions (`sin`, `cos`, `log`, `exp`, …) are *not* correctly rounded by
//!   any libm, so they can differ in the last ulp across platforms — but they always match the
//!   CPython that shares the platform's libm, which is what the acceptance test compares against.
//! * The emitted IR carries no fast-math flags, so LLVM never contracts a `fmul`+`fadd` pair into
//!   an `fma` — the `-ffp-contract=off` condition the work order names is satisfied structurally
//!   (contraction is driven by IR flags, and these instructions have none).
//!
//! The definitions appear only in the module that *is* `std.math` (the emitter gates on
//! `self.module == "std.math"`), exactly like the `std.sys`/`std.fs` runtimes. Return types match
//! the injected signatures exactly (`double` for the functions, `i1` for the predicates) — see
//! the `std.fs` note in `runtime_fs.rs` for why the types must agree with `inject_math_intrinsics`.

use super::*;

impl Codegen {
    /// Emits the `__archx_math_*` intrinsics that back `stdlib/math.archx.lang`: the libm
    /// declares, one typed passthrough per function, the `inf`/`nan` constants, and the three
    /// classification predicates. No Archx heap types appear here — everything is `double`,
    /// `i64`, or `i1`, so the module needs no forced runtime flags (unlike `std.sys`/`std.fs`).
    pub(super) fn emit_math_runtime(&self, out: &mut String) {
        // libm declares. All of these are C99 (log2/log1p/expm1/cbrt/hypot/fma/copysign/trunc
        // included), so they exist in glibc/musl (Linux), libSystem (macOS), and the UCRT
        // (Windows); `-lm` is already on every link line for the float `**` builtin.
        const LIBM_UNARY: &[&str] = &[
            "cbrt", "sin", "cos", "tan", "asin", "acos", "atan", "sinh", "cosh", "tanh", "log",
            "log2", "log10", "log1p", "exp", "expm1", "sqrt", "floor", "ceil", "trunc", "fabs",
        ];
        const LIBM_BINARY: &[&str] = &["pow", "fmod", "atan2", "hypot", "copysign"];
        for f in LIBM_UNARY {
            let _ = writeln!(out, "declare double @{f}(double) nounwind");
        }
        for f in LIBM_BINARY {
            // `pow` is marked `nobuiltin` so clang at -O2 cannot constant-fold it through
            // SimplifyLibCalls: the platform CRT `pow` (which CPython itself calls) is the
            // only implementation whose underflow edge matches CPython on every OS
            // (MSVC returns the smallest subnormal for `pow(2.0, -1075.0)`, glibc flushes
            // it to `0.0`), so the call must reach the CRT at runtime.
            if *f == "pow" {
                let _ = writeln!(out, "declare double @pow(double, double) nounwind nobuiltin");
            } else {
                let _ = writeln!(out, "declare double @{f}(double, double) nounwind");
            }
        }
        out.push_str("declare double @fma(double, double, double) nounwind\n");
        out.push('\n');

        // Unary passthroughs: `__archx_math_<f>(x) = <f>(x)`.
        for f in LIBM_UNARY {
            let _ = writeln!(
                out,
                "define fastcc double @__archx_math_{f}(double %x) {{\nentry:\n  %r = call double @{f}(double %x)\n  ret double %r\n}}\n"
            );
        }
        // Binary passthroughs.
        for f in LIBM_BINARY {
            let _ = writeln!(
                out,
                "define fastcc double @__archx_math_{f}(double %x, double %y) {{\nentry:\n  %r = call double @{f}(double %x, double %y)\n  ret double %r\n}}\n"
            );
        }

        // fma: one rounding for `x * y + z` (C99 fma). Used by the `fsum` wrapper's error-free
        // transforms only where the algorithm allows; exposed directly too.
        out.push_str(
            "define fastcc double @__archx_math_fma(double %x, double %y, double %z) {\nentry:\n  %r = call double @fma(double %x, double %y, double %z)\n  ret double %r\n}\n\n",
        );

        // inf / nan as compile-time bit patterns: 0x7FF0… is +inf, 0x7FF8… is a quiet NaN.
        // LLVM accepts the hex bit-pattern spelling for a double constant, which avoids any
        // dependence on libm's `INFINITY`/`NAN` macros.
        out.push_str(
            r#"define fastcc double @__archx_math_inf() {
entry:
  ret double 0x7FF0000000000000
}

define fastcc double @__archx_math_nan() {
entry:
  ret double 0x7FF8000000000000
}

"#,
        );

        // The classification predicates return `i1`, matching `Type::Bool` in the injected
        // signatures exactly.
        out.push_str(
            r#"define fastcc i1 @__archx_math_isnan(double %x) {
entry:
  %c = fcmp uno double %x, %x
  ret i1 %c
}

define fastcc i1 @__archx_math_isinf(double %x) {
entry:
  %a = call double @fabs(double %x)
  %c = fcmp oeq double %a, 0x7FF0000000000000
  ret i1 %c
}

define fastcc i1 @__archx_math_isfinite(double %x) {
entry:
  %a = call double @fabs(double %x)
  %c = fcmp olt double %a, 0x7FF0000000000000
  ret i1 %c
}

"#,
        );
    }
}
