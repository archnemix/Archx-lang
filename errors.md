# Errors — from actual CI test runs, not guesses

_Rewritten 2027-01-01 from fresh GitHub Actions evidence. Two real runs were executed
for this file (triggered via a fresh timestamp in `ci/trigger`, per branch rules):_

- **Run `53087797541`** (push `bd8e76f`, trigger-only): save commit `91a7885`.
  Result: Linux tests green; AX-009 verify **9 failures**; Windows **2 failed**;
  macOS **1 failed**.
- **Run `53088388322`** (push `8d88a9e` = fixes below): save commit `ef3df8a`.
  Result: Linux tests green; AX-009 verify **0 failures**; macOS **green**;
  Windows **2 failed**; benchmark step **failed (newly unmasked)**.

_Freshness check: `ci/logs/test.log`, `verify_ir.log`, `conformance.log`,
`benchmarks.log` and all three `ci/test-history/v0.9.1/*-test.log` md5s changed
between the pre-run tree and each save commit, and each save commit message names
the exact pushed sha it records (`for bd8e76f`, `for 8d88a9e`). Step-level failed
steps were read from the GitHub API (`gh run view --json jobs`)._

## Status update 2027-01-01 — integrator verification (runs 53107879968, 53108784057)

Both builders' branches were merged here (partial-B6 `1d7eca4` fast-forward,
errors `b386fcb` cherry-picked bd56cfc..b386fcb) and re-run independently.
**Items 1-4 below are FIXED and verified** on the combined tree:
- #1 Windows LNK1227: both graft tests `... ok`, LNK1227 count 0 in fresh
  windows-test.log (both runs). Root cause was per-module COMDAT weak defs of
  the exception slots; fixed single-definition in runtime_exc.rs.
- #2 Suite-2 arrays: prints 57243166/348513, benchmark step completed and
  saved fresh benchmarks.txt (run 53107879968). Fixed spurious deep-clone in
  analysis.rs loop-fill handling.
- #3 Probe 066 E0901 and #4 probe 060 eval order: both probes match; matrix
  is 135/139 TARGET_MET (see below).
Combined conformance (Linux legs): **135 matched / 4 xfail / 0 diverged** on
CPython 3.11/3.12/3.13, floor capped at 95.0%. Linux/macOS 472 tests green.
One integration lint (clippy question_mark in toolchain.rs) was found by the
first combined run and fixed (7d80f44); AX-004 clean on re-run.

**New open issue (pre-existing, unmasked by #1):** Windows-only probe
`121-num_semantics_edges` diverges — `print(5e-324)` prints `0.0` on Windows
CRT (subnormal flush in sprintf/strtod); Linux/CPython print `5e-324`.
Windows conformance: 134/139, 1 diverged → windows job red on that single
test. Fix direction: subnormal fast-path in float repr
(`src/codegen/runtime_py_conv.rs`). Tracked here until fixed; NOT caused by
the Phase 0/1 changes (masked before because the Windows job died at link).

**TSan self-test (item 5 below):** intermittent runner failure — PASS/CLEAN
in run 53107879968, FAIL in 53108784057 (0 Archx targets run either way the
self-test goes). Infra flake, still open as a runner issue.

## Former open errors (now fixed — kept for the record)

## Open errors (fix first — ROADMAP Phase 0)

### 1. Windows: two graft tests die at LINK with exit 1227 — undiagnosed

- Fresh in both runs (`ci/test-history/v0.9.1/windows-test.log`):
  `a_signature_type_is_grafted_without_being_imported_by_name` FAILED and
  `imported_defaults_fill_at_the_call_site` FAILED; the cli suite otherwise passes
  (160 passed, 2 failed). Same two tests as before the cleanup — not a regression
  from it; the code path is untouched by the cleanup commits.
- Symptom: `clang: error: linker command failed with exit code 1227`, linker prints
  nothing, both object files exist. Link argv includes `-Wl,/Brepro` and
  `-llegacy_stdio_definitions`.
- Cause: **unknown — I cannot determine it from this sandbox** (no Windows runner).
  Next step is one diagnostic run (per `PROBLEM.txt`): re-run the exact link capturing
  stdout/stderr separately plus object sizes, then drop `-Wl,/Brepro`, then
  `-llegacy_stdio_definitions`, one flag at a time. Do not guess-fix before that run.

### 2. Benchmark Suite 2 (`arrays`): Archx prints `0`, everyone else `57243166`

- Fresh in run `53088388322`, step "Benchmark against Python 3, C, and Rust"
  (`ci/logs/benchmarks.log`): suites 1–7 all compile, Suite 1 outputs match, then
  Suite 2 mismatches on the **first** line only (`vec_kernel(1000000, 60)` → `0`
  vs `57243166`); the second line (`sieve_count(5000000)` → `348513`) matches.
- Why it surfaced now: the AX-009 verify step runs before the benchmark step and
  fail-fast skipped it while verify was red. It is **not** caused by the cleanup
  branch changes: `benchmarks/arrays.archx.lang` has no imports (so the
  `resolve.rs` materialisation fix cannot affect it), `src/codegen/` is untouched
  on this branch, and the committed-IR downgrades only touch recorded artifacts.
- Cause: **not diagnosed in this pass** (no `archx`/`clang` in the sandbox to
  reproduce). Next diagnostic step: compile `arrays.archx.lang` at `-O0`/`-O1` vs
  `-O2` in a CI job and compare; inspect the emitted IR for `vec_step`'s
  `0..len(dst)` loop. A loop that writes nothing (dst stays `[0; n]`) produces
  exactly this `0`.

### 3. `list.index` / `list.count` internal error E0901 (probe 066)

- `error[E0901]: internal error: scan slot missing` when the list has no storage
  slot. Internal errors are never an acceptable user result: make it work or reject
  with a coded user diagnostic. Probe: `tests/conformance/066-list_index_count.py`.
  (Conformance gate passes because the gap is documented — behaviour is still wrong.)

### 4. Call-argument evaluation order diverges (probe 060, C0001)

- `print(xs, xs.pop())` prints the post-pop list first; CPython prints pre-pop.
  Wrong stdout, no crash. Probe: `tests/conformance/060-list_append_pop.py`.

## Fixed and verified by run `53088388322`

### AX-009 verify — CLOSED

- Run `53087797541`: 9 committed `ci/out/*.opt.ll` files rejected by pinned clang 18,
  every error on the `range(i64 …)` parameter attribute (139 occurrences; the
  earlier `inbounds nuw`/`nneg`/`samesign` constructs from the pre-cleanup log were
  already gone). Freshly emitted IR verified clean even then.
- Fix (commit `8d88a9e`): removed the `range(…)` attributes from the committed
  artifacts (optimizer hints only; CI regenerates them each run).
- Run `53088388322`: `verified 58 modules … 0 failures`. The `ci/verify_ir.sh`
  counter fix is also proven: it reported the true count (9, then 0), not "1".

### macOS E0100 flake — FIXED (root cause found in code)

- Run `53087797541` macOS leg failed only
  `bare_stdlib_aliases_resolve_collections_string_and_json`, panicking with
  `E0100: this module does not declare its dialect` at an empty line 1
  (`ci/test-history/v0.9.1/macos-test.log`). The same code had passed macOS in run
  `53086750380` — intermittent.
- Cause: `bundled_stdlib_file` (`src/resolve.rs`) materialises the embedded stdlib
  into a shared temp cache with a non-atomic truncate-and-write. Parallel `archx`
  processes from other tests can read the file mid-write and get an empty first
  line. Fix: write to a per-process temp file + atomic rename (`8d88a9e`).
- Run `53088388322`: macOS leg **success** (all suites). One green run plus a
  mechanism that explains the intermittency; keep an eye on it, don't re-open
  without a failing log.

### 5. TSan instrumentation self-test fails on the CI runner (infrastructure)

- Fresh in builder final run `53097629501` and integrator runs `53099999436`,
  `53100508563`: `SELFTEST: FAIL - planted tsan probe was not reported (exit 0)`
  then `STATUS: FAIL ... TARGETS RUN: 0 of 11` (`ci/logs/tsan.log`). The self-test
  compiles a planted probe with the runner's clang-18 directly — no Archx target
  runs, so this is a runner/clang environment failure, not a compiler-code
  regression (same tree was `STATUS: CLEAN` on 2027-01-01 run `53088388322`, and
  every other sanitizer profile is CLEAN). It currently blocks the sanitizer-matrix
  step, which in turn skips the benchmark step on fail-fast — so Suite 2 (item 2)
  could not be re-verified by the integrator runs; the builder's committed
  `benchmarks.log` evidence (mismatch present) still stands.
- Also seen once: AX-097 hardened gate `composite +5.19%` in run `53099999436`,
  passed (+1.60%) on identical code in `53100508563` — confirmed runner variance.

## Checked fresh in run `53088388322` and green

- Linux `cargo test`: 24 suites, **467 passed, 0 failed** (`ci/logs/test.log`).
- macOS `cargo test`: all suites pass (job success).
- Conformance matrix (real run, 3.11/3.12/3.13): **120 matched / 19 xfail /
  0 diverged / 0 xpass / 0 invalid / 0 skipped** on every version; all integrity
  checks true; `target_met=false` only because 86.33% < 95%
  (`ci/out/conformance-matrix/report.json`, freshly regenerated).
- cross-targets, sanitizers-arm64: success. HWASan, ShadowCallStack, UBSan, and
  (newly collected on Linux) MSan/TSan/CFI/SafeStack: `STATUS: CLEAN`.
  Perf gate PASS; `hardened_check: OK` (worst +1.63%); leakcheck clean.
- Failed steps in the run, exactly: Windows test step, benchmark step. Nothing else.

## Not errors (do not chase)

- `gen_* --check` doc gates in `Makefile`/`ci.yml` are removed while `docs/` is
  deleted — by design, restored in ROADMAP Phase 4.
- `ci/logs/zz-*.log` and `fmt-check.log` reappear every run: `ci.yml` writes them.
  Deleting the committed copies (previous cleanup) was cosmetic only.
- Committed logs always describe the *previous* run until `save-ci-records` lands;
  trust the save commit message (it names the pushed sha) and md5 changes.
