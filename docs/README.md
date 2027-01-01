<!-- Directory overview for `docs/`: user guides, language design fundamentals, optimization proofs, and engineering tracking docs. -->
<!-- Index rebuilt 2026-12-31 (repo audit): every file in this directory is listed below. Keep it that way. -->

# `docs/` — Documentation Index

All user-facing guides, architectural specifications, and engineering tracking files for Archx live here.
Status truth (what is/isn't implemented) is [`IMPLEMENTATION_STATUS.md`](IMPLEMENTATION_STATUS.md);
the forward plan is [`Roadmap.md`](Roadmap.md). Generated files are marked *(generated)* — never hand-edit them.

## Start here

- [`guides/`](guides/README.md) — task-oriented user guides (start with [`guides/dialects.md`](guides/dialects.md): compat vs native, choice guidance, safety opt-outs).
- [`IMPLEMENTATION_STATUS.md`](IMPLEMENTATION_STATUS.md) — **claims vs. reality register**: implemented / partial / not implemented (exact behaviour), version truth. Read before trusting any other doc's status claims.
- [`LANGUAGE.md`](LANGUAGE.md) — current compact language guide: syntax, types, safety rules, and Python/C/Rust comparison.
- [`USAGE.md`](USAGE.md) — complete user guide: every CLI option and language construct, with examples.

## Language specification

- [`SPEC.md`](SPEC.md) — normative semantics: dialects, numerics, ownership/RAII, ABI layouts, error model, UB boundaries, CPython divergence traceability.
- [`GRAMMAR.md`](GRAMMAR.md) — the rendered grammar *(generated from `src/grammar/spec.rs` via `tools/grammar_gen.py`)*.
- [`DIALECTS.md`](DIALECTS.md) — compat/native divergence matrix *(generated from `src/dialect_rules.rs`)*.
- [`ERROR_CODES.md`](ERROR_CODES.md) — every diagnostic code *(generated from the compiler via `archx explain`)*.
- [`LIMITATIONS.md`](LIMITATIONS.md) — measured list of what is not supported yet: the 19 coded conformance xfails *(generated from `tests/conformance/`)*.
- [`IO_ERRORS.md`](IO_ERRORS.md) — portable `IoError` mapping and the `try_*` stdlib I/O APIs.

## Architecture & performance

- [`Architecture.md`](Architecture.md) — compiler pipeline, runtime ABI layouts, `src/` module map.
- [`FUNDAMENTALS.md`](FUNDAMENTALS.md) — language philosophy, memory model, binary size, readability, safety principles.
- [`Technical.md`](Technical.md) — tech stack and file-by-file inputs/outputs/responsibilities.
- [`Logic.md`](Logic.md) — call-chain and execution-flow map across CLI, lexer, parser, codegen.
- [`OPTIMIZATION.md`](OPTIMIZATION.md) — optimization strategy and `-O2` LLVM IR proofs (SoA, `region:`, 16B SSO, planar SIMD `dict`/`set`, zero-heap tuples/`T | None`/`enum`).
- [`OPTIMIZATION_AB.md`](OPTIMIZATION_AB.md) — A/B optimization measurements referenced by `OPTIMIZATION.md`.
- [`AUDIT_AND_OPTIMIZATIONS.md`](AUDIT_AND_OPTIMIZATIONS.md) — December 2026 implementation audit and safe LLVM/clang optimization research.
- [`REPO_AUDIT.md`](REPO_AUDIT.md) — 2026-12-31 whole-repo audit: structure cleanup, claims check, test evidence.
- [`VERIFICATION.md`](VERIFICATION.md) — dated real-execution verification & speed report (historical runs; provenance corrected 2026-12-31).

## Roadmap & tracking

- [`Roadmap.md`](Roadmap.md) — completed Milestones 1–9.1 and the Phase 0→3 path to a published 1.0.
- [`V1_Tracker.md`](V1_Tracker.md) — every AX-* work order with its state *(generated from `docs/backlog/status.json`)*.
- [`backlog/`](backlog/README.md) — the AX-* work orders (`Archx-v1-backlog.md`) and their machine-readable states (`status.json`).
- [`Changelog.md`](Changelog.md) — version-by-version release history. Note: v0.9.2/v0.9.3 entries describe unreleased development state until Phase 0 ships them (see `IMPLEMENTATION_STATUS.md` §1).
- [`Change.md`](Change.md) — log of user-requested additions and how they entered the roadmap.
- [`Thinking.md`](Thinking.md) — chronological engineering decision & bug-resolution log (why choices were made, root causes, exact fixes).

## Governance & processes

- [`Rules.md`](Rules.md) — **standing rules for every contributor/agent**: structure, testing, CI, and §5 agent working rules (search-before-coding, evidence, no dumps, commit+push). Read first.
- [`Workaround.md`](Workaround.md) — sandbox/GitHub Actions workaround: repo-committed logs/outputs, trigger file, ≤5 runners, secrets-by-name.
- [`MULTI_AGENT_WORKFLOW.md`](MULTI_AGENT_WORKFLOW.md) — integrator + 5-builder operating model, branch rules, one-Action rule, and the research→dialect-priority→test→choose method binding every agent.
- [`BUILDER_PROMPTS.md`](BUILDER_PROMPTS.md) — the five copy-paste builder prompts (B1 PGO · B2 LTO/lld · B3 stack overflow · B4 HWASan/CI logs · B5 conformance batch).
- [`Secrets.md`](Secrets.md) — registry of GitHub secret **names** (never values) used by workflows.
- [`REVIEW.md`](REVIEW.md) — review notes and audit dispositions.
- [`Research.json`](Research.json) — keyed external-research summaries (Rust/C/Python/LLVM comparisons) recorded before implementing features.

## Feature design notes (AX-*)

One design note per major work order, referenced from `V1_Tracker.md` and `status.json`:

- Functions & closures: [`AX049_FN_VALUES.md`](AX049_FN_VALUES.md), [`AX050_NESTED_CLOSURES.md`](AX050_NESTED_CLOSURES.md), [`AX054_VARARGS.md`](AX054_VARARGS.md)
- Generators & types: [`AX051_GENERATORS.md`](AX051_GENERATORS.md), [`AX052_INHERITANCE.md`](AX052_INHERITANCE.md), [`AX060_ANY_HARDENING.md`](AX060_ANY_HARDENING.md)
- Semantics: [`AX066_SEMANTICS.md`](AX066_SEMANTICS.md), [`AX067_ENTRY_POINT.md`](AX067_ENTRY_POINT.md), [`AX068_PROOF_REGISTRY.md`](AX068_PROOF_REGISTRY.md)
- Performance & hardening: [`AX090_PGO.md`](AX090_PGO.md), [`AX094_ESCAPE.md`](AX094_ESCAPE.md), [`AX097_HARDENING.md`](AX097_HARDENING.md), [`AX098_SANITIZERS.md`](AX098_SANITIZERS.md), [`OPTIMIZATION.md`](OPTIMIZATION.md)
- Tooling & conformance: [`AX101_PROJECT_COMMANDS.md`](AX101_PROJECT_COMMANDS.md), [`AX102_FMT.md`](AX102_FMT.md), [`AX113_GRAMMAR.md`](AX113_GRAMMAR.md), [`AX115_CONFORMANCE_MATRIX.md`](AX115_CONFORMANCE_MATRIX.md), [`AX119_THIRD_PARTY.md`](AX119_THIRD_PARTY.md)
