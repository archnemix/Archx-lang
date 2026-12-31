# Wave 2 Roadmap (December 2026)

Wave 2 runs **10 independent builders in isolated git worktrees** from verified base
`c310833`, while the main workspace closes the remaining audit defects and regression
tests from the AX-001..040 audits. The main agent owns all shared status/docs and
cherry-picks each finished branch after independent re-verification.

## Builder agents (10 parallel work orders)

| # | Work order | Priority | Branch / worktree | Focus |
|---|---|---|---|---|
| 1 | AX-051 | P3 P1 | `ax051-generators` / `archx-wt-ax051-generators` | `yield` generators, resume/done protocol, `yield from`, `for`/`sum`/`list` integration |
| 2 | AX-052 | P3 P1 | `ax052-inheritance` / `archx-wt-ax052-inheritance` | class inheritance, `super()`, vtables/virtual methods, traits/protocols, static dispatch where provable |
| 3 | AX-090 | P5 P1 | `ax090-pgo` / `archx-wt-ax090-pgo` | instrumented PGO (`--pgo=generate`, training run, `llvm-profdata merge`, `--pgo=use`), benchmark integration |
| 4 | AX-094 | P5 P1 | `ax094-escape` / `archx-wt-ax094-escape` | escape-analysis-driven stack/region promotion, malloc/free elision, return-promotion proof |
| 5 | AX-097 | P5 P1 | `ax097-hardened` / `archx-wt-ax097-hardened` | hardened release profile (UBSan-trap, stack protector, fortify, CF protection, PIE, hidden visibility), <3% cost |
| 6 | AX-098 | P5 P1 | `ax098-sanitizers` / `archx-wt-ax098-sanitizers` | sanitizer matrix beyond ASan/LSan: UBSan, MSan, TSan, HWASan, CFI, safe-stack/shadow-call-stack + CI logs |
| 7 | AX-102 | P6 P1 | `ax102-fmt` / `archx-wt-ax102-fmt` | `archx fmt`: idempotent, dialect-preserving, 4-space canonical style, `--check` gate |
| 8 | AX-114 | P7 P0 | `ax114-spec` / `archx-wt-ax114-spec` | `docs/SPEC.md`: eval order, type system, ownership/RAII, ABI layouts, dialect/num/float/memory/error/UB rules |
| 9 | AX-115 | P7 P0 | `ax115-conformance-3py` / `archx-wt-ax115-conformance-3py` | CPython 3.11/3.12/3.13 conformance CI matrix and published pass percentage/failure codes |
| 10 | AX-119 | P7 P0 | `ax119-third-party` / `archx-wt-ax119-third-party` | 5 third-party-style programs (CLI, JSON parser, game, data pipeline, web-ish server), tests, ASan-clean fixes |

Deferred deliberately: **AX-071** (Cargo workspace split) is held until the feature wave
lands so it does not rewrite every source file underneath nine concurrent branches; it is
the first structural task of the next wave once these branches merge.

Each builder must:
1. Stay exclusively in its own worktree/branch, commit locally, never push, never touch
   shared summary docs (`README.md`, `docs/backlog/status.json`, `docs/V1_Tracker.md`,
   `docs/Thinking.md`, `docs/Change.md`, `docs/Changelog.md`, `docs/LIMITATIONS.md`,
   `docs/Files_Info.json`, `docs/Research.json`, `docs/AUDIT_AND_OPTIMIZATIONS.md`).
2. Research the relevant LLVM mechanisms/options first, enumerate plausible approaches,
   eliminate unsafe or unsound ones, compare the safe ones for speed/flexibility, and pick
   the genuinely best fit for Archx per dialect rather than following another language's
   default or the most direct shortcut.
3. Build modular, single-responsibility, warning-free, zero-external-crate code; preserve
   the proof-carrying IR invariant (`nsw`/`nuw` requires an inline `archx.proof` marker).
4. Test severely (runtime probes vs CPython where applicable, IR verification/proof audit,
   full relevant suites) and only report complete after confirming the feature is fully
   built and verified; state remaining limitations honestly.

## Main-workspace stream (audit closure)

1. Finish remaining audit defects: AX-015 (`def`/`fn` split decision/implementation),
   AX-012 reproducibility, AX-019 migrate `fn`/refusals, AX-039 `fsum` edge behavior,
   AX-022 negative-index coverage, AX-010/025/037 documentation gaps, AX-004/007/008/009/020,
   stale notes for AX-003/021/029/033/035/036.
2. Add regression tests for every fixed audit item.
3. When builders finish: independently re-test each branch, cherry-pick, resolve conflicts,
   re-run proof audit, full conformance, unit/integration/CLI suites, doc gates; regenerate
   tracker/limitations/conformance report; update status.json, README, changelog, roadmap.
4. All commits local only. Never commit untracked `opencode.jsonc`.
