# Archx roadmap to 1.0.0 — fix errors, complete partials, build the rest

_Built 2027-01-01 from `built.md`, `partial.md`, `not-built.md`, `errors.md`.
Order is deliberate: **errors first, then partials, then missing features, then
release.** One item at a time; an item closes only when its probe/test passes in CI
(never by reclassifying an xfail as a pass). Conformance ratchet may only rise
(**current floor 95.0% = 135/139 TARGET_MET** on the 3.11/3.12/3.13 Linux legs;
Windows-local is 134/139 until `errors.md` E1 is fixed)._

## Phase 0 — Fix errors (`errors.md`)

- [x] **0.1 AX-009 closed (done 2027-01-01, CI run `53088388322`).** Run `53087797541`
      showed 9 failures, all `range(…)` param attributes; downgraded the committed
      `ci/out/*.opt.ll` accordingly; re-run verifies **58 modules, 0 failures**.
- [x] **0.2 Windows graft link 1227.** One diagnostic run (capture link stdout/stderr
      separately; then drop `-Wl,/Brepro`, then `-llegacy_stdio_definitions`, one at a
      time). Fix the identified flag/argv issue; do not guess before this run.
      _Exit: `a_signature_type_is_grafted_without_being_imported_by_name` and
      `imported_defaults_fill_at_the_call_site` pass on windows-2022._
- [x] **0.3 Probe 066 E0901.** `list.index`/`list.count` without a storage slot must
      work or fail with a coded user diagnostic — never E0901. Un-xfail the probe.
- [x] **0.4 Probe 060 eval order.** Format call arguments in source order so
      `print(xs, xs.pop())` matches CPython. Un-xfail the probe.
- [x] **0.5 Suite 2 `arrays` benchmark mismatch (found 2027-01-01, run `53088388322`).**
      Archx prints `0` for `vec_kernel(1000000, 60)`, expected `57243166`
      (`ci/logs/benchmarks.log`). Unmasked by 0.1 (fail-fast previously skipped the
      benchmark step); not caused by cleanup changes (benchmark has no imports,
      codegen untouched). First diagnostic: `-O0` vs `-O2` compile of
      `benchmarks/arrays.archx.lang` in CI + inspect `vec_step` IR.
      _Exit: benchmark step green, all 7 suites match._
- [x] **macOS E0100 flake fixed (2027-01-01, run `53088388322`).** Shared stdlib
      cache was written non-atomically (`src/resolve.rs`); now temp-file + rename.
      macOS leg green in the verification run.
- [x] **0.6 Windows probe 121 subnormal float repr (`errors.md` E1).**
      Fixed (exact `2**n` fold + subnormal exact-expansion repr + `nobuiltin`
      CRT pow); integrator-verified run `53250852981` (Windows conformance
      `ok` 135/4/0, Linux TARGET_MET).
- [ ] **0.7 TSan runner self-test flake (`errors.md` E2).** Intermittent
      `SELFTEST: FAIL` with 0 Archx targets run (PASS in `53107879968`, FAIL in
      `53108784057`, same code). Infrastructure unless proven otherwise.
      _Exit: fresh sanitizer step `SELFTEST: PASS` + `STATUS: CLEAN` 11/11._

- [ ] **0.8 Windows ASan exception-unwind link 1120 (`errors.md` E4).**
      `asan_exception_unwind_is_clean_when_available` fails to link with
      `-fsanitize=address` on windows-2022 (`tests/exceptions.rs:809`).
      Capture `-v` link output/unresolved symbols first; fix or evidence-gate.
      _Exit: test passes on Windows or carries a recorded skip reason._

## Phase 1 — Complete the partials (`partial.md`, cheapest honest wins first)

_Done 2027-01-01 via builder branch `eilnaazenterprise-netizen/Subagents@9ad7540`,
merged and independently verified (integrator CI runs `53099999436`, `53100508563`:
471 tests green, conformance 128/139). 1.11 also done earlier (see Phase 0 note)._

- [x] **1.1 `str.strip(chars)`** (055) — argument form of an existing method.
- [x] **1.2 `sorted()` over dict keys** (105), then **over sets** (076) — deterministic
      order documented; reuse list sort machinery.
- [x] **1.3 `min`/`max` over general iterables** (016) — tuple/range/generator;
      CPython-exact empty-iterable error.
- [x] **1.4 Tuple slicing** (077).
- [x] **1.5 Truthiness** (009) — `if 0:`, `bool([])` etc. in compat.
- [x] **1.6 `bool` <: `int`** (040) — `True + 1`, `isinstance(True, int)`.
- [x] **1.7 `+=` float promotion in loops** (113) — per-iteration promotion or a
      clearly coded rejection that matches the probe decision.
- [x] **1.8 Decide deliberate divergences**: `type(x)` repr (102) and `sys.argv`
      attribute form (090) — implement CPython behaviour or record as permanent
      contract with tests pinning it. Either way the probe stops being an accident.
- [x] **1.9 AX-015 / AX-027 scope decisions** — implement fully or record formal
      deferral (blocker + interim contract) in code/tests.
- [x] **1.10 AX-090 PGO measurement** — confirm or refute ≥5% `full_tour` gain on a
      quiet host; record the number either way.
- [x] **1.11 AX-098 evidence collected (2027-01-01, run `53088388322`)** —
      MSan/TSan/CFI/SafeStack legs ran on Linux: all `STATUS: CLEAN`. AX-094 escape
      evidence remains tied to keeping those legs green.

_Exit: every probe above either passes or carries a recorded decision; conformance
floor raised to the new measured value._

## Phase 2 — Build what does not exist (`not-built.md`)

- [x] **2.1 `int(x, base)`** (035).
- [x] **2.2 `str.title`, `str.count`, `str.zfill`, `str.ljust`, `str.rjust`**
      (044, 046, 056) — unicode = codepoints; CPython edge cases (empty, not-found,
      wide padding).
- [x] **2.3 `open()` / `os` / `datetime`** (091, 093, 095) — first decide: bundle
      CPython-identical modules over `std.fs`/`std.time`/`std.sys`, or declare the
      Archx stdlib the contract. Then implement to that decision.
- [ ] **2.4** (optional, post-1.0 candidates) `\N{...}` unicode escapes; LSP server
      basics. Not blockers for 1.0.0 unless explicitly pulled in.

_Exit reached 2027-01-01: 135/139 (97.1223%) TARGET_MET, 0 diverged/xpass on
the 3.11/3.12/3.13 legs; floor capped at 95.0%._

## Phase 3 — Freeze & verify

- [ ] Full CI green on Linux, macOS, Windows (all jobs, including AX-009 verify,
      Windows graft tests, sanitizer legs). Blocked by 0.7/0.8 above.
- [x] Conformance: CPython 3.11/3.12/3.13 matrix at ≥95% strict (**135/139
      TARGET_MET**, runs `53107879968` + `53108784057`); floor raised to the
      95.0% cap in `tests/conformance/baseline.json`.
- [x] Benchmarks re-run and README table synced (`sync_readme_benchmarks --check`);
      test count rechecked (`check_test_count`, currently **472**).

## Phase 4 — Publish 1.0.0

- [x] Regenerate `docs/` from `tools/` (`gen_limitations`, `gen_error_codes`,
      `gen_dialect_matrix`, `grammar_gen`, `gen_tracker`) and restore the doc-drift
      gates in `Makefile` + `ci.yml` (done 2027-01-01, integrator run
      `53112842987`, all gate steps green).
- [ ] Bump `Cargo.toml` `0.9.1` → `1.0.0`; update README status block to match.
- [ ] Tag `v1.0.0`; write release notes from `built.md` (what 1.0.0 contains) +
      the Phase 1–2 closures.
- [ ] Refresh `built.md` / `partial.md` / `not-built.md` / `errors.md` so the four
      lists describe 1.0.0 truthfully.

## How to use these files

- `built.md` — done and green; do not redo.
- `errors.md` — broken; Phase 0 works only here.
- `partial.md` — started; Phase 1 finishes these.
- `not-built.md` — absent; Phase 2 builds these.
- This file — the order. Tick boxes only with CI evidence (run ID + date).
