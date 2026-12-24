//! On-demand LLVM IR runtime helpers for Pythonic I/O (`input`, `float` formatting),
//! type conversions (`int(s)`, `float(s)`, `str(n)`, `str(x)`), string methods
//! (`strip`, `upper`/`lower`, `startswith`/`endswith`, `find`, `repeat`, `replace`, `split`),
//! 1-byte SSO indexing (`@archx_str_byte_at`), and `assert` / math intrinsics.

use super::*;

impl Codegen {
    pub(super) fn needs_str_from_slice(&self) -> bool {
        // NOTE: `used_bigint` is deliberately NOT in this list — bigint's string needs arrive
        // through the referenced-implies-flag derivations (`archx_bigint_to_str` calls
        // `str_from_int`/`str_from_slice`), so a compare-only bigint program emits neither.
        self.used_str_from_slice
            || self.used_str_from_int
            || self.used_str_from_float
            || self.used_input
            || self.used_str_repeat
            || self.used_str_strip
            || self.used_str_case
            || self.used_str_split_ws
            || self.used_str_split_sep
            || self.used_str_replace
            || self.used_int_to_base_str
            || self.used_str_pad
            || self.used_sprintf_fmt
            || self.used_int_to_base_raw
            || self.used_str_percent_suffix
    }

    pub(super) fn finalize_runtime_flags(&mut self) {
        if self.used_bigint {
            // Declares only (malloc/free/memcpy are libc prototypes, never dead defines). The
            // *defines* a bigint segment can call get their flags from the referenced-implies-flag
            // derivations below, so a module pays for exactly the helpers it uses (AX-020).
            self.used_malloc = true;
            self.used_free = true;
            self.used_memcpy = true;
        }
        // Referenced ⇒ defined: flag-gated helpers that an emitted helper body (scanned by the
        // fixpoint) can call. This is what lets the bigint/str families emit per-helper without
        // a hand-maintained edge table, and it can only *add* defines the IR actually references.
        if self.referenced_helpers.contains("archx_oom_fail") {
            self.used_oom_fail = true;
        }
        if self.referenced_helpers.contains("archx_div_zero_fail") {
            self.used_div_zero_fail = true;
        }
        if self.referenced_helpers.contains("archx_neg_exp_fail") {
            self.used_neg_exp_fail = true;
        }
        if self.referenced_helpers.contains("archx_str_from_int") {
            self.used_str_from_int = true;
        }
        if self.referenced_helpers.contains("archx_str_from_slice") {
            self.used_str_from_slice = true;
        }
        if self.referenced_helpers.contains("archx_str_eq") {
            self.used_str_eq = true;
        }
        // AX-028: the compat Unicode helpers share the byte/fail infrastructure and build
        // results through @archx_str_from_slice. In compat, `any_len`/`any_get_idx` route
        // boxed strings through the code-point helpers (archx_slice_bounds is registered
        // through `referenced_helpers`, which is finalized before this runs).
        if self.dialect.str_code_points()
            && (self.referenced_helpers.contains("archx_any_len")
                || self.referenced_helpers.contains("archx_any_get_idx"))
        {
            self.used_str_cp = true;
        }
        if self.used_str_ucase || self.used_str_pad_cp {
            self.used_str_cp = true;
        }
        if self.used_str_cp {
            self.used_malloc = true;
            self.used_free = true;
            self.used_memcpy = true;
            self.used_oom_fail = true;
            self.used_bounds_fail = true;
            self.used_parse_fail = true;
            self.used_str_from_slice = true;
        }
        if self.used_assert_fail || self.used_input {
            self.used_str_print = true;
        }
        if self.used_str_split_sep || self.used_str_replace {
            self.used_str_find = true;
            self.used_parse_fail = true;
        }
        if self.used_str_byte_at {
            self.used_bounds_fail = true;
        }
        if self.used_int_from_str || self.used_float_from_str {
            self.used_parse_fail = true;
        }
        if self.needs_str_from_slice() {
            self.used_malloc = true;
            self.used_memcpy = true;
            self.used_oom_fail = true;
        }
        if self.used_input
            || self.used_float_from_str
            || self.used_str_case
            || self.used_str_repeat
            || self.used_str_replace
            || self.used_str_split_ws
            || self.used_str_split_sep
        {
            self.used_malloc = true;
            self.used_free = true;
            self.used_oom_fail = true;
        }
        if self.used_input
            || self.used_str_split_ws
            || self.used_str_split_sep
            || self.used_str_replace
        {
            self.used_realloc = true;
        }
        // (`str_eq` is *not* derived from `used_str_find`/`used_str_starts_ends`: neither helper's
        // body calls it — that derivation predates per-helper gating and emitted a dead define.
        // The real callers set the flag at their own sites, and the referenced-implies-flag rule
        // above covers helper-internal references.)
        if self.used_print_float {
            self.used_print_inline = true;
        }
        // AX-037 (`std.sys`): the sys runtime builds ArchxStr values from raw argv/env bytes and
        // returns a `list[str]`, so it needs the slice constructor, the vector/string types, and
        // the allocation + OOM infrastructure regardless of which source-level builtins appear in
        // `stdlib/sys.archx.lang`.
        if self.module == "std.sys" || self.module == "std.fs" {
            self.used_str_from_slice = true;
            self.used_malloc = true;
            self.used_realloc = true;
            self.used_memcpy = true;
            self.used_oom_fail = true;
            self.used_str_type = true;
            self.used_vec_type = true;
        }
        // AX-040 (`std.time`): `strftime` builds an ArchxStr from the C buffer through
        // `@archx_str_from_slice` and materialises/frees the format string with malloc/free/memcpy,
        // so it needs the same string/allocation infrastructure as std.sys/std.fs (minus vectors).
        if self.module == "std.time" {
            self.used_str_from_slice = true;
            self.used_malloc = true;
            self.used_free = true;
            self.used_memcpy = true;
            self.used_oom_fail = true;
            self.used_str_type = true;
        }
        // AX-041 (`std.io`): the stream runtime reads into malloc'd/realloc'd buffers and returns
        // ArchxStr values through `@archx_str_from_slice`; `read`/`read_all`/`read_line` free those
        // buffers, so `@free` is forced here explicitly (the sys/fs block does not list it).
        if self.module == "std.io" {
            self.used_str_from_slice = true;
            self.used_malloc = true;
            self.used_free = true;
            self.used_realloc = true;
            self.used_memcpy = true;
            self.used_oom_fail = true;
            self.used_str_type = true;
        }
    }

    pub(super) fn emit_pythonic_runtime_helpers(&self, out: &mut String) {
        self.emit_pythonic_conv_runtime(out);
        self.emit_pythonic_str_method_runtime(out);
        self.emit_pythonic_fail_and_declares(out);
    }
}
