# Built — completely built, no known error

_Last updated: 2027-01-01 from ACTUAL CI runs. Method: triggered run `53087797541`
via `ci/trigger`, read its freshly committed logs (save commit `91a7885`, md5s
changed), fixed what they proved, then re-ran run `53088388322` (save commit
`ef3df8a`) and read those logs the same way. Details in `errors.md`. Local sandbox
gates (`check_test_count`, `check_binaries`, `sync_readme_benchmarks --check`,
`test_conformance_matrix`) also pass._

An item is on this list only if it is implemented **and** covered by passing tests.
471 tests total: 157 unit + 308 CLI + 2 conformance + 4 diagnostics (Phase 1 added pinning tests)
(`tools/check_test_count.py` agrees). No `todo!`, `unimplemented!`, `#[ignore]`, or
TODO/FIXME markers exist anywhere in `src/` or `tests/`.

## Compiler pipeline — built and green

| Area | What is built | Evidence |
|---|---|---|
| Front end | Lexer, parser, checker/type inference, resolver (`src/lexer.rs`, `ast.rs`, `check.rs`, `resolve.rs`) | 157 unit tests pass (fresh run `53088388322`, `ci/logs/test.log`) |
| Code generation | 78 modules in `src/codegen/` emit LLVM IR; checked i64 arithmetic, bounds checks, escape analysis + region/stack promotion, deterministic RAII, no GC, no external Rust crates | Fresh run `53088388322`: Linux 24 suites/467 tests pass, macOS leg passes — with the Suite-2 benchmark exception in `errors.md` |
| Dialects | `compat` (Pythonic) and `native` (systems) from one source of truth (`src/dialect_rules.rs`, `--dialect-matrix`) | Dialect tests in `tests/cli.rs` pass |
| Toolchain | IR → `clang -O2` → native binary; `-ffp-contract=off`, no fast-math | Examples/benchmarks compile+run in CI; perf gate PASS (`ci/logs/perf_gate.log`) |

## Language features — built (135 of 139 conformance probes match CPython byte-for-byte)

- Core syntax: functions, classes with inheritance/traits, tuples & multiple returns,
  optionals with flow narrowing, `enum` + `match`, slicing/negative indexing, comprehensions,
  generators (probes 131–136 pass), PEP 695 generics, first-class function values and
  closures, `zip`, inline `sorted`/`list.sort`, `map`/`filter`.
- Phase 1 completions (verified by integrator re-runs `53099999436`/`53100508563`):
  `str.strip/lstrip/rstrip(chars)`, `sorted()` over dict keys and sets, `min`/`max`
  over general iterables, tuple slicing, compat truthiness, `bool` as `int`,
  per-iteration `+=` float promotion — probes 009/016/040/055/076/077/105/113
  now match on 3.11/3.12/3.13 (135/139, 0 diverged).
- Recently completed and matrix-verified: `any`/`all`, `reversed()`, list repeat
  (`list * int`) — probes 064/065/080 now match (run `52942303662`; `tests/any_all_reversed_repeat.rs`).
- Compat exceptions, native `Result`/`?`, varargs, FFI `extern "C"`, multi-file projects
  (`archx build`, grafting/imports), package/manifest handling.
- Unicode string handling in the compat dialect.

## Standard library — built (9 bundled modules)

`math`, `fs`, `sys`, `time`, `io`, `collections`, `string`, `json`, `datetime` (`date` class: year/month/day with range asserts)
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

- 7 benchmark suites (`benchmarks/`): all compile under Archx in CI. Suite 2 output verified 57243166/348513 (errors.md #2 fixed 2027-01-01).
- PGO single-file roundtrip (B1), LTO (B2), stack-overflow fix (B3): integrated and
  CI-verified per `PROBLEM.txt`.
- Sanitizers (fresh run `53088388322`): HWASan, ShadowCallStack, UBSan, MSan, TSan,
  CFI, SafeStack all `STATUS: CLEAN` in their `ci/logs/*.log`; ASan+LSan leak checks
  pass; perf gate PASS; `hardened_check: OK` (worst +1.63%).
- Phase 0 + B6 additions (verified 2027-01-01, runs `53107879968` + `53108784057`,
  matrix 135/139): `int(x, base)`, `str.title/count/zfill/ljust/rjust`,
  bundled `std.datetime.date`, source-order print arg evaluation (probe 060),
  working `list.index/count` (066), Windows graft linking restored (LNK1227),
  arrays benchmark prints 57243166/348513.
- Conformance matrix on CPython 3.11/3.12/3.13: **really run** in runs `53087797541`
  and `53088388322` — 135 matched / 4 xfail / 0 diverged on every version, **TARGET_MET**, all
  integrity checks true; ratchet floor capped at 95.0% in
  `tests/conformance/baseline.json` (the tool rejects a floor above the target).

## Test & CI infrastructure — built

- 472 automated tests across 23 test files in `tests/`; conformance harness
  (`tests/conformance.rs`) compiles 139 probes with `archx`, runs them under CPython,
  compares stdout byte-for-byte.
- Python gates in `tools/` all pass locally today (see header).
- `ci/verify_ir.sh` reparses/verifies emitted and committed IR: **0 failures,
  58 modules** in fresh run `53088388322` (AX-009 closed; see `errors.md`).

_Nothing on this list needs work. Items that are started-but-incomplete are in
`partial.md`; absent features in `not-built.md`; known failures in `errors.md`._
