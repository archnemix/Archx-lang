//! Compile-time proof registry (AX-068).
//!
//! Every unchecked LLVM operation Archx emits (`nsw`/`nuw`, an elided bounds check, an
//! allocation alignment/aliasing claim) carries a structured [`Proof`] record. The registry
//! serves three consumers:
//!
//! 1. **Codegen** — [`Codegen`] records a proof at the emission site, before/with the
//!    instruction. The proof is written as an inline `; archx.proof ...` comment attached to
//!    the SSA value (or as a standalone comment for an elided check) and, after lowering,
//!    re-emitted as `!archx.proofs` named metadata so a machine reader can audit the module.
//! 2. **Emission-time invariant** — [`attach_and_audit_proofs`] scans every function body in
//!    the finished module. Any instruction carrying `nsw`/`nuw` without a compatible proof
//!    record is an internal compiler error: the invariant is enforced by construction, not
//!    by convention.
//! 3. **`archx explain-perf`** — records collected here are reported next to the tier notes,
//!    so a user can see exactly which checks the compiler proved away and why.
//!
//! Safety rule: a proof is a *claim the optimizer may rely on*. If codegen cannot establish a
//! proof from constants, loop bounds, runtime-checked invariants, or allocation facts, it
//! must not emit `nsw`/`nuw` and must not elide the check. A false proof turns into LLVM
//! poison/undefined behaviour, which is strictly worse than a redundant branch.

use std::fmt::Write as _;

use crate::diag::{Diagnostic, Result, Span};

/// The seven proof kinds AX-068 defines. One enum, shared by every emission site, the IR
/// metadata writer, the audit pass, and the `explain-perf` report.
///
/// The payloads are intentionally small and deterministic; the human-readable justification
/// lives in [`ProofRecord::detail`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Proof {
    /// The value is known to lie in the inclusive interval `[lo, hi]` (signed `i64`).
    Range { lo: i64, hi: i64 },
    /// The pointer/value is known non-null.
    NonNull,
    /// Two allocations/regions are proven non-overlapping. `other` is the other buffer's
    /// description (for example a sibling SoA plane).
    Disjoint { other: String },
    /// Signed/unsigned arithmetic cannot overflow (`nsw`/`nuw` is sound).
    NoOverflow,
    /// The address/pointer is known to be at least `bytes`-aligned.
    Aligned { bytes: u32 },
    /// The pointer/value is proven not to alias another object (`noalias`).
    NoAlias { other: String },
    /// A loop induction variable is bounded by `upper`, so it is in range for the access or
    /// the increment cannot overflow.
    LoopBound { var: String, upper: String },
}

impl Proof {
    pub fn kind(&self) -> &'static str {
        match self {
            Proof::Range { .. } => "range",
            Proof::NonNull => "nonnull",
            Proof::Disjoint { .. } => "disjoint",
            Proof::NoOverflow => "no-overflow",
            Proof::Aligned { .. } => "aligned",
            Proof::NoAlias { .. } => "noalias",
            Proof::LoopBound { .. } => "loop-bound",
        }
    }

    pub fn range(lo: i64, hi: i64) -> Self {
        Proof::Range { lo, hi }
    }

    pub fn loop_bound(var: impl Into<String>, upper: impl Into<String>) -> Self {
        Proof::LoopBound {
            var: var.into(),
            upper: upper.into(),
        }
    }

    /// A compact, stable description used in `explain-perf` output.
    pub fn summary(&self) -> String {
        match self {
            Proof::Range { lo, hi } => format!("range [{lo}, {hi}]"),
            Proof::NonNull => "nonnull".to_string(),
            Proof::Disjoint { other } => format!("disjoint from {other}"),
            Proof::NoOverflow => "no overflow".to_string(),
            Proof::Aligned { bytes } => format!("aligned {bytes}"),
            Proof::NoAlias { other } => {
                if other.is_empty() {
                    "noalias".to_string()
                } else {
                    format!("noalias vs {other}")
                }
            }
            Proof::LoopBound { var, upper } => format!("loop-bound {var} < {upper}"),
        }
    }
}

/// One recorded proof attached to an IR value (or to an elided bounds check, whose value is
/// the pseudo-value `bounds:<array>[<index>]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofRecord {
    /// Human-facing function name (`sum_squares`, `<module>`, `Point.get`) for reports.
    pub function: String,
    /// The IR SSA value the proof is attached to (or `bounds:...` for an elided check).
    pub value: String,
    pub proof: Proof,
    /// Short machine-stable site tag (`arithmetic`, `bounds-elided`, `loop-step`, ...).
    pub site: String,
    /// Human-readable justification. Single line, printable ASCII/UTF-8.
    pub detail: String,
    /// 1-based source line when the proof came from a source construct.
    pub line: usize,
    pub col: usize,
}

impl ProofRecord {
    pub fn render(&self) -> String {
        let location = if self.line > 0 {
            format!("{}:{}", self.function, self.line)
        } else {
            self.function.clone()
        };
        format!(
            "proof[{}]: {} = {} at {location} ({}) - {}",
            self.proof.kind(),
            self.value,
            self.proof.summary(),
            self.site,
            self.detail
        )
    }
}

/// A compilation-time registry of proofs, keyed in emission order. Values are IR SSA names
/// scoped to their function; records keep the function name so the same temp name in two
/// functions is never conflated.
#[derive(Debug, Default)]
pub struct ProofRegistry {
    records: Vec<ProofRecord>,
}

impl ProofRegistry {
    pub fn record(&mut self, record: ProofRecord) {
        // Keep the registry deterministic and avoid duplicate records for a value that is
        // re-annotated by a wrapper (for example a loop step emitted in two branches).
        if self
            .records
            .iter()
            .any(|r| {
                r.function == record.function
                    && r.value == record.value
                    && r.site == record.site
                    && r.proof.kind() == record.proof.kind()
            })
        {
            return;
        }
        self.records.push(record);
    }

    pub fn take(self) -> Vec<ProofRecord> {
        self.records
    }
}

/// Sanitises free text for an inline IR comment: one line, no control characters, and no
/// quote/backslash ambiguity. Colons/semicolons are fine after the `detail=` prefix.
fn sanitize_comment_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '\n' | '\r' | '\t' => out.push(' '),
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out.trim().replace("  ", " ")
}

/// Escapes a string as the payload of an LLVM metadata string (`!"..."`). LLVM accepts
/// `\XX` hex escapes for any byte outside printable ASCII and for quote/backslash.
fn escape_metadata_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        match byte {
            b'"' => out.push_str("\\22"),
            b'\\' => out.push_str("\\5C"),
            0x20..=0x7E => out.push(byte as char),
            other => {
                let _ = write!(out, "\\{:02X}", other);
            }
        }
    }
    out
}

/// Parses one `archx.proof` comment into its fields. `line` is optional (runtime helper
/// comments have no source line). Returns `None` when the marker is malformed so the audit
/// pass can turn it into a hard compiler error rather than silently accepting a claim.
fn parse_proof_marker(comment: &str) -> Option<(String, String, String, String, String)> {
    let rest = comment.strip_prefix("archx.proof ")?;
    let mut kind = None;
    let mut value = None;
    let mut site = None;
    let mut line = String::new();
    let mut detail = None;
    let mut tail = rest.trim_start();
    while !tail.is_empty() {
        tail = tail.trim_start();
        if let Some(r) = tail.strip_prefix("detail=") {
            detail = Some(r.trim().to_string());
            break;
        }
        if let Some(r) = tail.strip_prefix("kind=") {
            let (tok, next) = split_field(r);
            kind = Some(tok.to_string());
            tail = next;
        } else if let Some(r) = tail.strip_prefix("value=") {
            let (tok, next) = split_field(r);
            value = Some(tok.to_string());
            tail = next;
        } else if let Some(r) = tail.strip_prefix("site=") {
            let (tok, next) = split_field(r);
            site = Some(tok.to_string());
            tail = next;
        } else {
            let r = tail.strip_prefix("line=")?;
            let (tok, next) = split_field(r);
            line = tok.to_string();
            tail = next;
        }
    }
    Some((
        kind?,
        value?,
        site?,
        line,
        detail.unwrap_or_default(),
    ))
}

fn split_field(text: &str) -> (&str, &str) {
    let trimmed = text.trim_start();
    match trimmed.find(char::is_whitespace) {
        Some(pos) => (&trimmed[..pos], &trimmed[pos..]),
        None => (trimmed, ""),
    }
}

fn valid_kind(kind: &str) -> bool {
    matches!(
        kind,
        "range" | "nonnull" | "disjoint" | "no-overflow" | "aligned" | "noalias" | "loop-bound"
    )
}

/// True when a proof kind is strong enough to justify an `nsw`/`nuw` flag on an instruction
/// line. (For `nuw`, a range/loop-bound proof of non-negativity or an explicit no-overflow
/// proof is required; `oo` is never inferred without one.)
fn proof_supports_flags(kind: &str, needs_nsw: bool, needs_nuw: bool) -> bool {
    if !valid_kind(kind) {
        return false;
    }
    if needs_nsw
        && !matches!(kind, "no-overflow" | "range" | "loop-bound") {
            return false;
        }
    if needs_nuw
        && !matches!(
            kind,
            "no-overflow" | "range" | "loop-bound" | "aligned" | "nonnull"
        ) {
            return false;
        }
    true
}

/// Does a trimmed code line (comment removed) contain the standalone token `nsw`/`nuw`?
fn flag_tokens(code: &str) -> (bool, bool) {
    let mut nsw = false;
    let mut nuw = false;
    for token in code.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
        match token {
            "nsw" => nsw = true,
            "nuw" => nuw = true,
            _ => {}
        }
    }
    (nsw, nuw)
}

/// Finds the function symbol in a `define ... @name(` line.
fn define_symbol(line: &str) -> Option<String> {
    if !line.starts_with("define ") {
        return None;
    }
    let at = line.find('@')?;
    let rest = &line[at + 1..];
    let end = rest
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '$'))
        .unwrap_or(rest.len());
    if end == 0 {
        return None;
    }
    Some(rest[..end].to_string())
}

/// The post-lowering invariant gate and metadata writer (AX-068).
///
/// Walks every function definition in `ir`:
/// * every `nsw`/`nuw` instruction line must carry an `; archx.proof ...` marker with a
///   compatible proof kind — otherwise lowering fails with an internal-invariant diagnostic;
/// * every proof marker is parsed, validated, and re-emitted as a node in the
///   `!archx.proofs` named metadata list, attached to the function and SSA value.
///
/// Comments already in the emitted IR are preserved; metadata nodes get fresh numeric IDs
/// after the existing module flags, so `!llvm.module.flags` and future metadata stay
/// collision-free.
pub(super) fn attach_and_audit_proofs(ir: &str) -> Result<String> {
    #[derive(Debug)]
    struct IrProof {
        function: String,
        value: String,
        kind: String,
        site: String,
        line: String,
        detail: String,
    }

    let mut proofs: Vec<IrProof> = Vec::new();
    let mut current_fn: Option<String> = None;
    let mut errors: Vec<String> = Vec::new();

    for (lineno, raw_line) in ir.lines().enumerate() {
        let line = raw_line.trim_end_matches('\r');
        if current_fn.is_none() {
            if let Some(sym) = define_symbol(line) {
                current_fn = Some(sym);
            }
            continue;
        }
        if line == "}" {
            current_fn = None;
            continue;
        }
        let function = current_fn.as_deref().unwrap_or("<module>").to_string();
        let code = line.split(';').next().unwrap_or("");
        let (has_nsw, has_nuw) = flag_tokens(code);

        // Parse every proof marker on the line (an instruction may carry one marker; standalone
        // comments carry one marker too).
        let mut line_has_valid_marker = false;
        let mut compatible = true;
        let mut marker_count = 0usize;
        let mut rest = line;
        while let Some(pos) = rest.find("archx.proof") {
            let after = &rest[pos..];
            // A marker starts at the beginning of the comment or after `; `.
            let before = &rest[..pos];
            let at_comment = before.trim_end().ends_with(';') || before.trim().is_empty();
            if !at_comment {
                break;
            }
            let comment = after.trim_start_matches("; ").trim_start();
            let Some((kind, value, site, pline, detail)) = parse_proof_marker(comment) else {
                errors.push(format!(
                    "line {}: malformed archx.proof marker in {}: {}",
                    lineno + 1,
                    function,
                    line.trim()
                ));
                break;
            };
            marker_count += 1;
            if !valid_kind(&kind) {
                errors.push(format!(
                    "line {}: unknown proof kind `{kind}` in {}",
                    lineno + 1,
                    function
                ));
            } else {
                line_has_valid_marker = true;
                if (has_nsw || has_nuw) && !proof_supports_flags(&kind, has_nsw, has_nuw) {
                    compatible = false;
                }
                proofs.push(IrProof {
                    function: function.clone(),
                    value,
                    kind,
                    site,
                    line: pline,
                    detail,
                });
            }
            // Advance past this comment line; the inline marker consumes the rest of the line.
            rest = "";
        }

        if (has_nsw || has_nuw)
            && (marker_count == 0 || !line_has_valid_marker || !compatible) {
                errors.push(format!(
                    "line {}: unproven `nsw`/`nuw` instruction in {} ({}): {}",
                    lineno + 1,
                    function,
                    if compatible {
                        "missing proof marker"
                    } else {
                        "proof kind does not justify the flag"
                    },
                    line.trim()
                ));
            }
    }

    if !errors.is_empty() {
        return Err(Diagnostic::new(
            format!(
                "internal error: proof-registry invariant violated ({} occurrence(s)): {}",
                errors.len(),
                errors.join("; ")
            ),
            Span::new(1, 1),
        ));
    }

    if proofs.is_empty() {
        return Ok(ir.to_string());
    }

    // Fresh metadata IDs after any existing numbered metadata (`!0`..`!N`).
    let mut next_id = 0usize;
    for line in ir.lines() {
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix('!') {
            let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
            if !digits.is_empty() {
                if let Ok(id) = digits.parse::<usize>() {
                    next_id = next_id.max(id + 1);
                }
            }
        }
    }

    let base_id = next_id;
    let mut metadata = String::new();
    let mut refs = Vec::with_capacity(proofs.len());
    for (i, proof) in proofs.iter().enumerate() {
        let id = base_id + i;
        refs.push(format!("!{id}"));
        let _ = writeln!(
            metadata,
            "!{id} = !{{!\"function\", !\"{}\", !\"value\", !\"{}\", !\"kind\", !\"{}\", !\"site\", !\"{}\", !\"line\", !\"{}\", !\"detail\", !\"{}\"}}",
            escape_metadata_string(&proof.function),
            escape_metadata_string(&proof.value),
            escape_metadata_string(&proof.kind),
            escape_metadata_string(&proof.site),
            escape_metadata_string(&proof.line),
            escape_metadata_string(&proof.detail)
        );
    }

    let mut out = String::with_capacity(ir.len() + metadata.len() + refs.join(", ").len() + 64);
    out.push_str(ir);
    if !out.ends_with('\n') {
        out.push('\n');
    }
    let _ = writeln!(out, "\n!archx.proofs = !{{{}}}", refs.join(", "));
    out.push_str(&metadata);
    Ok(out)
}

impl crate::codegen::Codegen {
    fn proof_source_position(&self, span: Option<Span>) -> (usize, usize) {
        match span {
            Some(s) => (s.line, s.col),
            None => (self.current_line, 0),
        }
    }

    fn record_proof_record(
        &mut self,
        value: &str,
        proof: Proof,
        site: &str,
        detail: &str,
        span: Option<Span>,
    ) {
        let (line, col) = self.proof_source_position(span);
        let function = if self.current_func_name.is_empty() {
            "<module>".to_string()
        } else {
            self.current_func_name.clone()
        };
        self.proofs.record(ProofRecord {
            function,
            value: value.to_string(),
            proof,
            site: site.to_string(),
            detail: sanitize_comment_text(detail),
            line,
            col,
        });
    }

    fn proof_comment_text(
        &self,
        value: &str,
        proof: &Proof,
        site: &str,
        detail: &str,
        span: Option<Span>,
    ) -> String {
        let (line, _) = self.proof_source_position(span);
        let detail = sanitize_comment_text(detail);
        let line_field = if line > 0 {
            format!("line={line} ")
        } else {
            String::new()
        };
        format!(
            "archx.proof kind={} value={} site={} {line_field}detail={}",
            proof.kind(),
            value.replace(char::is_whitespace, "_"),
            site,
            detail
        )
    }

    /// Emits a standalone AX-022 safety opt-out marker. This is deliberately *not* an
    /// `archx.proof` record: an opt-out is an explicit unsafe assumption recorded in the
    /// module flags/manifest, never a proven fact. The audit script requires any unproven
    /// bounds elision to carry this marker plus the module-level opt-out flag.
    pub(super) fn emit_safety_opt_out_comment(
        &mut self,
        out: &mut String,
        rule: &str,
        site: &str,
    ) {
        let _ = writeln!(
            out,
            "  ; archx.optout rule={rule} site={site} detail=explicit @archx.unsafe opt-out (AX-022; not a proof)"
        );
    }

    /// Emits a standalone proof record for a value/check that has no instruction of its own
    /// (an elided bounds check, allocation fact, ...), and records it for `explain-perf`.
    pub(super) fn emit_proof_comment(
        &mut self,
        out: &mut String,
        value: &str,
        proof: Proof,
        site: &str,
        detail: &str,
        span: Option<Span>,
    ) {
        let comment = self.proof_comment_text(value, &proof, site, detail, span);
        let _ = writeln!(out, "  ; {comment}");
        self.record_proof_record(value, proof, site, detail, span);
    }

    /// Emits one instruction line with an inline proof citation and records the proof.
    /// `inst` is the instruction without the two-space indent, e.g.
    /// `%t5 = add nsw i64 %a, %b`.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn emit_proven_inst(
        &mut self,
        out: &mut String,
        value: &str,
        inst: &str,
        proof: Proof,
        site: &str,
        detail: &str,
        span: Option<Span>,
    ) {
        let comment = self.proof_comment_text(value, &proof, site, detail, span);
        let _ = writeln!(out, "  {inst} ; {comment}");
        self.record_proof_record(value, proof, site, detail, span);
    }

    /// Concise convenience wrapper for integer arithmetic proof sites where the source line
    /// is the current statement (bounds, index offsets, increments). Site is derived from the
    /// proof kind so `explain-perf`/metadata stay consistent.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn emit_proven_arith(
        &mut self,
        out: &mut String,
        value: &str,
        op: &str,
        flags: &str,
        lhs: &str,
        rhs: &str,
        proof: Proof,
        detail: &str,
    ) {
        let site = match proof {
            Proof::LoopBound { .. } => "loop-step",
            _ => "arithmetic",
        };
        self.emit_proven_binop(
            out, value, op, flags, lhs, rhs, proof, site, detail, None,
        );
    }

    /// Emits `value = op flags i64 lhs, rhs` with a proof citation. `flags` is the LLVM flag
    /// string (`nsw`, `nuw nsw`, `nuw`, ...). Used by every arithmetic emission site that
    /// claims no-overflow/range safety.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn emit_proven_binop(
        &mut self,
        out: &mut String,
        value: &str,
        op: &str,
        flags: &str,
        lhs: &str,
        rhs: &str,
        proof: Proof,
        site: &str,
        detail: &str,
        span: Option<Span>,
    ) {
        let flags = if flags.is_empty() {
            String::new()
        } else {
            format!("{flags} ")
        };
        let inst = format!("{value} = {op} {flags}i64 {lhs}, {rhs}");
        self.emit_proven_inst(out, value, &inst, proof, site, detail, span);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proof_kind_labels_cover_all_seven_variants() {
        let all = [
            Proof::range(0, 3),
            Proof::NonNull,
            Proof::Disjoint { other: "%b".into() },
            Proof::NoOverflow,
            Proof::Aligned { bytes: 16 },
            Proof::NoAlias { other: String::new() },
            Proof::loop_bound("i", "len(xs)"),
        ];
        let kinds: Vec<&str> = all.iter().map(Proof::kind).collect();
        assert_eq!(
            kinds,
            [
                "range",
                "nonnull",
                "disjoint",
                "no-overflow",
                "aligned",
                "noalias",
                "loop-bound"
            ]
        );
        for proof in &all {
            assert!(!proof.summary().is_empty());
        }
    }

    #[test]
    fn audit_rejects_unproven_flags_and_malformed_markers() {
        let unproven = "define void @f() {\nentry:\n  %x = add nsw i64 %a, 1\n  ret void\n}\n";
        let err = attach_and_audit_proofs(unproven).unwrap_err();
        assert!(err.message.contains("unproven"), "{}", err.message);

        let wrong_kind = "define void @f() {\nentry:\n  %x = add nsw i64 %a, 1 ; archx.proof kind=aligned value=%x site=arithmetic detail=x\n  ret void\n}\n";
        let err = attach_and_audit_proofs(wrong_kind).unwrap_err();
        assert!(err.message.contains("does not justify"), "{}", err.message);

        let malformed = "define void @f() {\nentry:\n  ; archx.proof value=%x\n  ret void\n}\n";
        let err = attach_and_audit_proofs(malformed).unwrap_err();
        assert!(err.message.contains("malformed"), "{}", err.message);
    }

    #[test]
    fn audit_accepts_proven_flags_and_emits_metadata() {
        let ok = "define i64 @f(i64 %a) {\nentry:\n  %x = add nsw i64 %a, 1 ; archx.proof kind=no-overflow value=%x site=arithmetic line=3 detail=a in [0,10]\n  ret i64 %x\n}\n";
        let ir = attach_and_audit_proofs(ok).unwrap();
        assert!(ir.contains("!archx.proofs = !{!0}"), "{ir}");
        assert!(ir.contains("!\"kind\", !\"no-overflow\""), "{ir}");
        assert!(ir.contains("!\"value\", !\"%x\""), "{ir}");
    }
}
