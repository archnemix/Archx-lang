//! AX-097: LLVM-IR-level hardening for the opt-in `hardened` build profile.
//!
//! Archx hands clang *textual LLVM IR*, not C/C++ source. That matters for every hardening
//! switch: clang's `-fstack-protector-strong`, `-fcf-protection=full`,
//! `-fstack-clash-protection`, `-fvisibility=hidden` and `-fsanitize=*` options are implemented
//! in the C/C++ frontend, so on `.ll` input they are accepted (or warned about) and then do
//! nothing. The effective switches are the properties the IR itself carries:
//!
//! * `sspstrong` on a function definition (stack protector),
//! * `cf-protection-branch` / `cf-protection-return` module flags (x86_64 CET),
//! * `"probe-stack"="inline-asm"` on functions + the matching module flag (stack clash),
//! * aarch64 `branch-target-enforcement` / `guarded-control-stack` /
//!   `sign-return-address` function attributes and module flags (Linux BTI/PAC),
//! * `hidden` linkage on exported Archx symbols (`SymbolVisibility::Hidden`),
//! * link-time `-pie` / RELRO on ELF,
//! * explicit checked integer arithmetic with traps (the Archx-native counterpart of UBSan
//!   integer; see `expr_binary.rs`).
//!
//! This module owns the target-dependent description of what the hardened profile means, the
//! function-attribute post-pass that applies it to emitted IR, and the summary recorded in the
//! `archx.hardening` LLVM module flag. Default builds carry `Hardening::default()`, which is
//! inert and leaves emitted IR byte-for-byte unchanged.

use crate::target::{Arch, Os, Target};

/// The IR-visible hardening properties selected for one build.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hardening {
    /// Emit the `sspstrong` function attribute on every defined function.
    pub stack_protector: bool,
    /// Emit `"probe-stack"="inline-asm"` and the `probe-stack` module flag (Linux ELF).
    pub stack_clash: bool,
    /// Emit x86_64 CET branch/return module flags (`-fcf-protection=full` equivalent).
    pub cf_protection: bool,
    /// Emit aarch64 BTI/PAC attributes and module flags (`-mbranch-protection=standard`).
    pub branch_protection: bool,
    /// Record that the profile relies on Archx's trap-on-error integer contract (AX-002): every
    /// source `int` overflow traps rather than wrapping, and proof-gated `nsw`/`nuw` elision is
    /// allowed only with a verified `archx.proof`. (No extra IR pass is bolted on: clang's
    /// UBSan is a C frontend pass and cannot instrument LLVM IR, while disabling the audited
    /// proof elision was measured above the 3% budget on `dict_bench`.)
    pub integer_traps: bool,
    /// Driver emits Archx exported functions / module inits with `hidden` linkage.
    pub hidden_visibility: bool,
    /// Link as a position-independent executable (`-pie` on ELF); Windows PE is ASLR/NX by
    /// default, macOS is PIE by default.
    pub pie: bool,
    /// Pass `-D_FORTIFY_SOURCE=2` for C-toolchain/header parity (Linux/glibc; no effect on IR).
    pub fortify_source: bool,
}

impl Hardening {
    /// The hardened profile's settings for `target`.
    ///
    /// Unsupported combinations are omitted rather than passed as inert or rejected flags:
    /// CET is x86_64-only and not used by macOS; stack-clash probing is an ELF/Linux feature;
    /// aarch64 BTI/PAC is enabled for Linux (the Apple arm64 ABI has its own pointer-auth
    /// contract); ELF PIE/RELRO is Linux-only; `_FORTIFY_SOURCE` is glibc-specific.
    pub fn hardened(target: Target) -> Self {
        let linux = target.os == Os::Linux;
        let x86_64 = target.arch == Arch::X86_64;
        let aarch64 = target.arch == Arch::Aarch64;
        Self {
            stack_protector: true,
            stack_clash: linux,
            cf_protection: x86_64 && target.os != Os::Macos,
            branch_protection: aarch64 && linux,
            integer_traps: true,
            hidden_visibility: true,
            pie: linux,
            fortify_source: linux,
        }
    }

    /// Whether any hardening property is enabled (default builds are inert).
    pub fn is_hardened(&self) -> bool {
        *self != Self::default()
    }

    /// The function-attribute tokens inserted into every `define ... {` header.
    pub fn function_attributes(&self) -> Vec<&'static str> {
        let mut attrs = Vec::new();
        if self.stack_protector {
            attrs.push("sspstrong");
        }
        if self.stack_clash {
            attrs.push("\"probe-stack\"=\"inline-asm\"");
        }
        if self.branch_protection {
            attrs.push("\"branch-target-enforcement\"");
            attrs.push("\"guarded-control-stack\"");
            attrs.push("\"sign-return-address\"=\"non-leaf\"");
            attrs.push("\"sign-return-address-key\"=\"a_key\"");
        }
        attrs
    }

    /// A stable, machine-readable feature list recorded in the `archx.hardening` module flag.
    pub fn summary(&self) -> String {
        let mut parts: Vec<&str> = Vec::new();
        if self.stack_protector {
            parts.push("stack-protector=sspstrong");
        }
        if self.cf_protection {
            parts.push("cf-protection=full");
        }
        if self.branch_protection {
            parts.push("branch-protection=standard");
        }
        if self.stack_clash {
            parts.push("stack-clash=inline-asm");
        }
        if self.integer_traps {
            parts.push("integer-traps=trapping");
        }
        if self.hidden_visibility {
            parts.push("visibility=hidden");
        }
        if self.pie {
            parts.push("pie");
        }
        if self.fortify_source {
            parts.push("fortify-source=2");
        }
        parts.join(",")
    }

    /// Applies the function-attribute list to every top-level `define` in `ir`.
    ///
    /// The attributes are inserted immediately before the opening `{` of the definition, after
    /// any existing inline attributes (`nounwind`, `cold`, `noinline`, ...), which LLVM accepts
    /// in any order. Only `define` lines are touched; declarations keep their signatures. When
    /// no attribute applies the input is returned unchanged.
    pub fn apply_function_attributes(&self, ir: &str) -> String {
        let attrs = self.function_attributes();
        if attrs.is_empty() {
            return ir.to_string();
        }
        let suffix = attrs.join(" ");
        let mut out = String::with_capacity(ir.len() + 64);
        for segment in ir.split_inclusive('\n') {
            let has_newline = segment.ends_with('\n');
            let trimmed = segment.trim_end_matches('\n');
            let body = trimmed.strip_suffix('\r').unwrap_or(trimmed);
            let carriage_return = trimmed.ends_with('\r');
            if body.starts_with("define ") {
                if let Some(brace) = body.rfind('{') {
                    let prefix = body[..brace].trim_end();
                    let tail = &body[brace..];
                    out.push_str(prefix);
                    out.push(' ');
                    out.push_str(&suffix);
                    out.push(' ');
                    out.push_str(tail);
                } else {
                    // Defensive fallback for a definition whose body brace is on a later line:
                    // keep it byte-identical rather than emit invalid IR.
                    out.push_str(body);
                }
            } else {
                out.push_str(body);
            }
            if carriage_return {
                out.push('\r');
            }
            if has_newline {
                out.push('\n');
            }
        }
        out
    }
}
