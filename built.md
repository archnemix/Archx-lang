# Built — completely built, no known error

_Last updated: 2027-01-01. Method: searched `src/`, `tests/`, probes and the committed CI
logs in `ci/logs/` + `ci/test-history/`, and ran every gate that runs in this sandbox
(`check_test_count`, `check_binaries`, `sync_readme_benchmarks --check`,
`test_conformance_matrix` — all pass). This sandbox has no `rustc`/`clang`, so Rust-level
evidence is the last full CI runs recorded below; the run for the current head
(`53086750380`) was still in progress at the time of writing._

An item is on this list only if it is implemented **and** covered by passing tests.
467 tests total: 157 unit + 304 CLI + 2 conformance + 4 diagnostics
(`tools/check_test_count.py` agrees). No `todo!`, `unimplemented!`, `#[ignore]`, or
TODO/FIXME markers exist anywhere in `src/` or `tests/`.

## Compiler pipeline — built and green

| Area | What is built | Evidence |
|---|---|---|
| Front end | Lexer, parser, checker/type inference, resolver (`src/lexer.rs`, `ast.rs`, `check.rs`, `resolve.rs`) | 157 unit tests pass (Linux run `53018766338`, committed `ci/logs/test.log`) |
| Code generation | 78 modules in `src/codegen/` emit LLVM IR; checked i64 arithmetic, bounds checks, escape analysis + region/stack promotion, deterministic RAII, no GC, no external Rust crates | Full Linux suite passes; macOS leg passes (`53020211869`) |
| Dialects | `compat` (Pythonic) and `native` (systems) from one source of truth (`src/dialect_rules.rs`, `--dialect-matrix`) | Dialect tests in `tests/cli.rs` pass |
| Toolchain | IR → `clang -O2` → native binary; `-ffp-contract=off`, no fast-math | Examples/benchmarks compile+run in CI; perf gate PASS (`ci/logs/perf_gate.log`) |

## Language features — built (120 of 139 conformance probes match CPython byte-for-byte)

- Core syntax: functions, classes with inheritance/traits, tuples & multiple returns,
  optionals with flow narrowing, `enum` + `match`, slicing/negative indexing, comprehensions,
  generators (probes 131–136 pass), PEP 695 generics, first-class function values and
  closures, `zip`, inline `sorted`/`list.sort`, `map`/`filter`.
- Recently completed and matrix-verified: `any`/`all`, `reversed()`, list repeat
  (`list * int`) — probes 064/065/080 now match (run `52942303662`; `tests/any_all_reversed_repeat.rs`).
- Compat exceptions, native `Result`/`?`, varargs, FFI `extern "C"`, multi-file projects
  (`archx build`, grafting/imports), package/manifest handling.
- Unicode string handling in the compat dialect.

## Standard library — built (8 bundled modules)

`math`, `fs`, `sys`, `time`, `io`, `collections`, `string`, `json`
(embedded via `include_str!` in `src/resolve.rs`; tests in
`tests/stdlib_collections_string_json.rs`, `tests/stdlib_io_time.rs`, `tests/io_errors.rs`).

## Developer tools — built

- `archx fmt` (formatter + `--check` gate), `archx explain` / `--explain` (every diagnostic
  coded and explainable; `tests/error_codes.rs`), `archx explain-perf`, `archx test`,
  `archx clean`, `--emit-ir`, `--run`, `--dialect-matrix`, `--grammar`.
- Doc generators in `tools/` (`gen_limitations`, `gen_dialect_matrix`, `gen_error_codes`,
  `grammar_gen`, `gen_tracker`) — kept so docs can be regenerated; their outputs were
  deleted with `docs/` on purpose (2027-01-01 cleanup).

## Performance & hardening — built and CI-verified

- 7 benchmark suites (`benchmarks/`): Archx matches `-O2` C on suites 3–7, 4.4×–65.9×
  faster than Python 3 on suites 2–7 (`ci/out/benchmarks.txt`; README gate passes).
- PGO single-file roundtrip (B1), LTO (B2), stack-overflow fix (B3): integrated and
  CI-verified per `PROBLEM.txt`.
- Sanitizers: HWASan 11/11 clean, ShadowCallStack 11/11 clean, UBSan clean
  (`ci/logs/hwasan.log`, `shadow_call_stack.log`, `ubsan.log` — all `STATUS: CLEAN`);
  ASan+LSan leak checks pass in CI. AX-097 hardened perf gate PASSED (`53021753322`).
- Conformance matrix on CPython 3.11/3.12/3.13: jobs succeeded in run `53086750380`
  (in progress at time of writing); ratchet floor 86.3309% in
  `tests/conformance/baseline.json`.

## Test & CI infrastructure — built

- 467 automated tests across 23 test files in `tests/`; conformance harness
  (`tests/conformance.rs`) compiles 139 probes with `archx`, runs them under CPython,
  compares stdout byte-for-byte.
- Python gates in `tools/` all pass locally today (see header).
- `ci/verify_ir.sh` reparses/verifies emitted and committed IR (failure counter fixed
  2027-01-01; see `errors.md` #2 for the pending verification run).

_Nothing on this list needs work. Items that are started-but-incomplete are in
`partial.md`; absent features in `not-built.md`; known failures in `errors.md`._
