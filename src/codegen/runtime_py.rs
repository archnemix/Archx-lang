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
            || self.used_str_strip_chars
            || self.used_str_case
            || self.used_str_split_ws
            || self.used_str_split_sep
            || self.used_str_replace
            || self.used_str_count
            || self.used_int_to_base_str
            || self.used_str_pad
            || self.used_sprintf_fmt
            || self.used_int_to_base_raw
            || self.used_str_percent_suffix
    }

    pub(super) fn finalize_runtime_flags(&mut self) {
        // The pad helpers return an owned copy in their fast path (AX-066) so formatted results
        // have a uniform drop-once ownership contract.
        if self.used_str_pad
            || self.used_str_pad_cp
            || self.referenced_helpers.contains("archx_str_pad")
            || self.referenced_helpers.contains("archx_str_pad_cp")
        {
            self.used_str_clone = true;
        }
        // AX-044: `@archx_cstr_from_str` allocates via `malloc`, copies through `memcpy`, and
        // panics through `@archx_oom_fail`; the borrowed-buffer cleanup frees it.
        if self.used_cstr_from_str {
            self.used_malloc = true;
            self.used_free = true;
            self.used_memcpy = true;
            self.used_oom_fail = true;
            self.used_str_type = true;
        }
        // AX-044: `@archx_str_from_cstr` calls `@archx_str_from_slice`, which pulls in the
        // string allocation infrastructure through `needs_str_from_slice`.
        if self.used_str_from_cstr {
            self.used_str_from_slice = true;
            self.used_malloc = true;
            self.used_memcpy = true;
            self.used_oom_fail = true;
            self.used_str_type = true;
        }
        if self.used_bigint {
            // Declares only (malloc/free/memcpy are libc prototypes, never dead defines). The
            // *defines* a bigint segment can call get their flags from the referenced-implies-flag
            // derivations below, so a module pays for exactly the helpers it uses (AX-020).
            self.used_malloc = true;
            self.used_free = true;
            self.used_memcpy = true;
        }
        // AX-069: the normalized float formatter copies the scientific-notation result back into
        // the caller's buffer, and the round helper's formatted snippet uses the normal runtime.
        if self.used_print_float || self.used_str_from_float || self.used_round_f64 {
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
            if !self.is_compat() {
                self.used_bounds_fail = true;
                self.used_parse_fail = true;
            }
            self.used_str_from_slice = true;
        }
        if self.used_assert_fail || self.used_input {
            self.used_str_print = true;
        }
        if self.used_str_split_sep || self.used_str_replace {
            self.used_str_find = true;
            if !self.is_compat() {
                self.used_parse_fail = true;
            }
        }
        if self.used_str_byte_at {
            self.used_bounds_fail = true;
        }
        if (self.used_int_from_str || self.used_float_from_str)
            && !self.is_compat() {
                self.used_parse_fail = true;
            }
        if self.needs_str_from_slice() {
            self.used_malloc = true;
            self.used_memcpy = true;
            self.used_oom_fail = true;
        }
        if self.used_str_title {
            self.used_malloc = true;
            self.used_free = true;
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
        // AX-047: exception-helper references contributed by the compat runtime-helper variants
        // that are emitted as raw IR (not visible to the function-body reference scan), plus the
        // helper->helper dependency closure for per-helper emission gating (AX-020).
        if self.dialect == crate::dialect::Dialect::Compat {
            if self.used_str_cp
                || self.used_str_replace
                || self.used_str_split_sep
                || self.used_slice_rt
            {
                self.used_exception_rt = true;
                self.referenced_helpers.insert("archx_exc_raise_cstr".to_string());
            }
            if self.used_int_from_str || self.used_float_from_str {
                self.used_exception_rt = true;
                self.referenced_helpers.insert("archx_exc_raise_parse".to_string());
            }
        }
        // AX-060: `type(e)` needs the executable's str builder for the class-name slice.
        if self.referenced_helpers.contains("archx_exc_type_name") {
            self.referenced_helpers.insert("archx_str_from_slice".to_string());
        }
        let exc_deps: &[(&str, &[&str])] = &[
            (
                "archx_exc_raise_cstr",
                &["archx_str_from_slice", "archx_str_drop", "archx_exc_new"],
            ),
            (
                "archx_exc_raise_parse",
                &[
                    "archx_str_from_slice",
                    "archx_str_concat",
                    "archx_str_drop",
                    "archx_exc_new",
                ],
            ),
            ("archx_exc_new", &["archx_str_clone", "archx_oom_fail"]),
            ("archx_exc_type_name", &["archx_exc_class_name", "archx_str_from_slice"]),
            ("archx_exc_push_frame", &["archx_oom_fail"]),
            ("archx_exc_drop", &["archx_str_drop"]),
            ("archx_exc_to_str", &["archx_str_clone"]),
            (
                "archx_exc_print_uncaught",
                &[
                    "archx_exc_stderr",
                    "archx_exc_write_cstr",
                    "archx_exc_write_str",
                    "archx_exc_class_name",
                    "archx_exc_drop",
                ],
            ),
        ];
        loop {
            let mut grew = false;
            for (parent, deps) in exc_deps {
                if self.referenced_helpers.contains(*parent) {
                    for dep in *deps {
                        grew |= self.referenced_helpers.insert((*dep).to_string());
                    }
                }
            }
            if !grew {
                break;
            }
        }
        // AX-047: force only the support flags whose defines the referenced exception helpers
        // actually call; reference-driven gating keeps compat modules free of dead runtime
        // defines (AX-020).
        if self.used_exception_rt
            && self
                .referenced_helpers
                .iter()
                .any(|n| n.starts_with("archx_exc_"))
        {
            let refs = &self.referenced_helpers;
            let uses_str = refs.contains("archx_str_clone")
                || refs.contains("archx_str_drop")
                || refs.contains("archx_str_from_slice")
                || refs.contains("archx_str_concat");
            if uses_str {
                self.used_str_type = true;
            }
            if uses_str
                || refs.contains("archx_exc_new")
                || refs.contains("archx_exc_push_frame")
            {
                self.used_malloc = true;
            }
            if uses_str || refs.contains("archx_exc_drop") {
                self.used_free = true;
            }
            if refs.contains("archx_str_clone")
                || refs.contains("archx_str_from_slice")
                || refs.contains("archx_str_concat")
            {
                self.used_memcpy = true;
            }
            if refs.contains("archx_oom_fail") {
                self.used_oom_fail = true;
            }
            if refs.contains("archx_str_clone") {
                self.used_str_clone = true;
            }
            if refs.contains("archx_str_drop") {
                self.used_str_drop = true;
            }
            if refs.contains("archx_str_from_slice") {
                self.used_str_from_slice = true;
            }
            if refs.contains("archx_str_concat") {
                self.used_str_concat = true;
            }
        }
    }

    pub(super) fn emit_pythonic_runtime_helpers(&self, out: &mut String) {
        self.emit_pythonic_conv_runtime(out);
        self.emit_pythonic_str_method_runtime(out);
        self.emit_pythonic_fail_and_declares(out);
        self.emit_ffi_runtime(out);
    }
}
