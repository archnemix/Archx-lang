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
- Windows-local conformance: **134/139, 1 diverged** — probe 121 only (open E1).
- TSan self-test: PASS/CLEAN in run `53112842987` (full `build-and-test`
  success), FAIL in `53108784057` — intermittent (open E2,
  runner/infrastructure).

## Open now

- [ ] **E1. Windows subnormal float repr — probe 121 diverges** (new;
      unmasked when E4 below removed the link failure)
  - Evidence: fresh `ci/test-history/v0.9.1/windows-test.log` —
    `conformance_probes_match_cpython ... FAILED`, `134/139 … 1 diverged`;
    `print(5e-324)` prints `0.0` on Windows CRT, `5e-324` under CPython/Linux.
  - Cause direction: MSVC CRT flushes subnormal doubles in sprintf/strtod
    shortest-round-trip repr. Likely fix: subnormal fast-path/exact decimal
    expansion from IEEE-754 bits in the float-repr IR
    (`src/codegen/runtime_py_conv.rs`).
  - Done when: Windows `conformance_probes_match_cpython` is `ok`
    (135 matched / 4 documented gaps / 0 diverged) **and** the Linux matrix
    stays 135/139 TARGET_MET with byte-identical non-subnormal output.
- [ ] **E2. TSan instrumentation self-test intermittently fails on the runner**
  - Evidence: `SELFTEST: FAIL / STATUS: FAIL`, 0 of 11 Archx targets run, in
    runs `53097629501`, `53099999436`, `53100508563`, `53108784057`; PASS/CLEAN
    in `53088388322`, `53106696304`, `53107879968`. The self-test compiles a
    planted probe with the runner clang directly — no Archx target executes.
  - Treatment: infrastructure flake unless a run proves otherwise. Do not
    weaken the gate or attribute it to compiler code without target evidence.
  - Done when: a fresh sanitizer step reports `SELFTEST: PASS` and
    `STATUS: CLEAN` (11/11) in a run that also completes the downstream steps.
- [ ] **E3. Full-CI-green freeze gate** (release gate, blocked by E1 + E2)
  - Done when: one post-E1 run shows Linux, macOS, and Windows jobs all
    success (tests, AX-004, AX-009, conformance, sanitizers, benchmarks),
    then `ROADMAP.md` Phase 3 can be ticked.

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

## Watch / not errors (do not chase)

- **AX-097 hardened variance:** `composite +5.19%` FAIL once vs `OK`/lower on
  identical code — runner variance while functional equality holds.
- **Doc-drift gates restored** by `partial.md` B7 (run `53112842987`, all
  gate steps green); they were absent by design while `docs/` was deleted.
- **Stale-log trap:** committed logs describe the previous run until
  `save-ci-records` lands. Always check the save-commit sha + md5 changes +
  that the job step actually ran before trusting a log.
