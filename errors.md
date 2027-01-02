# Errors — todo board (actual progress from CI evidence)

_Last verified: 2027-01-01 (`a76105c`). Tick an item only from a fresh GitHub
Actions run whose save commit names the pushed sha and whose logs changed.
**Open = unticked. Completed = ticked and moved out of the open list.**
Evidence key: `ci/trigger` bump → Actions run → `save-ci-records` commit →
committed `ci/logs/*`, `ci/test-history/v0.9.1/*-test.log`,
`ci/out/conformance-matrix/report.json`._

## Current verified snapshot

- Linux/macOS tests: **472 passed** (157 unit + 309 CLI + 2 conformance +
  4 diagnostics); 24 Linux suites `test result: ok`.
- Conformance matrix (CPython 3.11/3.12/3.13): **135 matched / 4 xfail /
  0 diverged — TARGET_MET**; floor capped at **95.0%** in
  `tests/conformance/baseline.json`. Remaining xfails are deliberate
  contracts: 090, 091, 093, 102.
- AX-009 IR verify: **58 modules, 0 failures**. AX-004 warnings: **0 errors**.
- Hardened gate: **OK** (worst +1.92% in latest committed `hardened.log`).
- Benchmarks: Suite-2 `arrays` fixed — **57243166 / 348513** (run
  `53107879968`; the latest run stopped at the TSan step before benchmarks).
- Windows graft tests: **both ok**, LNK1227 count **0** (runs `53107879968`,
  `53108784057`).
- Windows-local conformance: **135 matched / 4 gaps / 0 diverged** —
  `conformance_probes_match_cpython ... ok`; Windows job fully green in
  final run `53269565981` (0 FAILED in fresh `windows-test.log`).
- TSan self-test: PASS/CLEAN in the last four sanitizer steps
  (`53112842987`, `53250852981`, `53251590190`, `53269565981`) after the
  `27f9b32` harness hardening — E2 closed (see Completed).

## Open now

_None. Every error is fixed and integrator-verified; the full-CI-green
gate (former E3) passed in run `53269565981` — all 9 jobs success
(Linux, macOS, Windows, conformance x3 + report, cross-targets,
sanitizers-arm64, save-ci-records)._

## Completed — moved out of the open list

- [x] **AX-009 committed-IR `range(...)` attributes** — downgraded in
      `8d88a9e`; run `53088388322` **58 modules, 0 failures**; still 0 in the
      latest verify log.
- [x] **macOS E0100 shared-stdlib-cache race** — atomic temp+rename in
      `src/resolve.rs` (`8d88a9e`); macOS green in `53088388322` and later runs.
- [x] **Windows graft tests died at link (LNK1227)** — errors builder
      single-definition exception slots (`bd56cfc..b386fcb`, cherry-picked as
      `56e7276` lineage); integrator runs show both graft tests `ok`, LNK1227
      count 0.
- [x] **Suite-2 `arrays` printed `0`** — loop-fill Copy-ref fix in
      `analysis.rs`; prints **57243166 / 348513**, benchmark step completes.
- [x] **Probe 066 `list.index`/`list.count` E0901** — scan-slot matching fix in
      `list_methods.rs`; probe matches CPython.
- [x] **Probe 060 print/source-order arg evaluation** — two-phase slot-deferred
      evaluation in `io.rs` (plus probe-129 render fix); probe matches CPython.
- [x] **AX-004 clippy `question_mark` in `toolchain.rs`** — integrator fix
      `7d80f44` on first combined run `53107879968`; warnings log clean on
      re-run `53108784057`.

- [x] **E1 Windows probe-121 subnormal repr (`2.0 ** -1075`)** — integrator
      verification run `53250852981`: Windows `conformance_probes_match_cpython
      ... ok` (135/4/0), Linux matrix stays 135/139 TARGET_MET. Fix (surgical
      port of the errors builder's final state, old-base hunks excluded):
      exact `2**n` codegen fold (`expr_binary.rs`, underflow edge folds only
      on Windows so Linux/macOS keep platform CRT `pow`), subnormal
      exact-expansion printing (`runtime_py_conv.rs`), `@pow` `nounwind
      nobuiltin` (no clang -O2 APFloat folding of the edge).
- [x] **E2 TSan self-test flake** — harness hardened (`27f9b32`, `usleep`
      between probe accesses); sanitizer step PASS/CLEAN in runs
      `53112842987`, `53250852981`, `53251590190`, `53269565981` (consecutive,
      incl. both hardened-probe runs). Closed 2027-01-01.
- [x] **E4 Windows ASan link 1120** — three-layer root cause found by tracing
      (subagent `3b57b31c`): (1) IR `sprintf` needs
      `-llegacy_stdio_definitions` on Windows links; (2) ASan runtime DLL
      (`clang_rt.asan_dynamic-x86_64.dll`) not on PATH -> loader died before
      main, fixed by prepending `<resource-dir>/lib/windows`; (3)
      `detect_leaks` unsupported on Windows -> `detect_leaks=0` (unwind
      checks still run). Plus codegen: `__archx_any_loc` single-definition
      in root module (linkonce_odr COMDAT rejected by MSVC linker).
      Integrator-verified run `53269565981`: Windows job success, 0 FAILED.
- [x] **E3 full-CI-green freeze gate** — passed in run `53269565981`
      (every job success; details in snapshot above).

## Watch / not errors (do not chase)

- **AX-097 hardened variance:** `composite +5.53%` FAIL in run
  `53250852981` vs `OK` (+1.38% worst) in `53112842987` on near-identical
  code — runner variance while functional equality holds. Do not chase
  single-run hardened FAILs.
- **Doc-drift gates restored** by `partial.md` B7 (run `53112842987`, all
  gate steps green); they were absent by design while `docs/` was deleted.
- **Stale-log trap:** committed logs describe the previous run until
  `save-ci-records` lands. Always check the save-commit sha + md5 changes +
  that the job step actually ran before trusting a log.
