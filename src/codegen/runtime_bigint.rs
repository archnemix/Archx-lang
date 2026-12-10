//! Arbitrary-precision integers for the compat dialect (AX-027).
//!
//! Representation: `%ArchxBig = { i64 small, ptr heap }`. When `heap` is null the value is the
//! inline `i64` (the small-int fast path — no allocation). Otherwise `heap` points at a malloc'd
//! buffer `[i64 signed_len][u64 limb0][u64 limb1]...`: the sign of `signed_len` is the sign of the
//! value, `|signed_len|` is the number of little-endian magnitude limbs, and `signed_len == 0` is
//! zero. Heap buffers are owned by the value and freed by `@archx_bigint_drop`.
//!
//! Every public `@archx_bigint_*` op tries the inline-i64 path first (LLVM checked-overflow
//! intrinsics) and only promotes to limb arithmetic when a heap operand is present or the i64
//! result would not fit. Division and modulo follow Python's *floored* semantics, and narrowing
//! back to a machine word (`@archx_bigint_narrow`) traps with an OverflowError-style message,
//! which is the boundary every index/range/`int` coercion goes through.

use super::runtime_bigint_defs::BIGINT_DEFINES;
use super::*;

impl Codegen {
    /// AX-020 pattern applied to AX-027: the bigint runtime is emitted *per helper*, gated on the
    /// reference fixpoint (`collect_helper_references` calls this while scanning), never
    /// wholesale — a program that only uses `**` must not pay for add/sub/mul/divmod defines it
    /// never calls. The shared fail/str helpers the segments reference get their flags from the
    /// referenced-implies-flag derivations in `finalize_runtime_flags`.
    pub(super) fn emit_bigint_runtime(&self, out: &mut String) {
        if !self.used_bigint {
            return;
        }
        emit_referenced_segments(out, BIGINT_DEFINES, &self.referenced_helpers);
        // The message globals follow their users (the two fail helpers are per-segment too).
        if self.referenced_helpers.contains("archx_bigint_narrow_fail") {
            emit_cstr_global(
                out,
                "@.err.narrow",
                "archx runtime panic: big int too large to fit in machine int\\n",
            );
        }
        if self.referenced_helpers.contains("archx_bigint_float_overflow_fail") {
            emit_cstr_global(
                out,
                "@.err.bigfloat",
                "archx runtime panic: big int too large to convert to float\\n",
            );
        }
    }
}

