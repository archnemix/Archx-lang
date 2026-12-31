<!-- Integrator's personal roadmap: manual-test + user-docs + optimisation plan for everything implemented. -->

# Integrator Roadmap — test it manually, document it for users, optimise it

Owner: main/integrator AI (see `integrator/README.md` — builders do not touch this folder).
Method for every item (owner policy, `docs/Rules.md` §5.8): research **all** LLVM-provided
ways → rule out unsafe → **native: Safety > Speed > Flexibility · compat: Safety >
Flexibility > Speed** → one language, two dialects → test candidates (sandbox if it can,
GitHub Actions if it cannot or is faster) → choose by evidence → record in
`docs/Research.json` + `docs/Thinking.md` + `docs/IMPLEMENTATION_STATUS.md`.

**How manual testing works here:** the sandbox has no `cargo`/`clang`, so manual programs are
written in `integrator/manual-tests/<area>/` (source + `expected.txt`), expected output is
generated/verified with CPython locally where the feature is Python-compatible, the program is
then promoted into the real suites (`tests/cli.rs` / `tests/conformance/` probes) so CI executes
it on Linux/macOS/Windows, and I read the committed `ci/logs/` + `ci/test-history/` results.
An item is only ticked when I have personally seen its output match the documented behaviour.

**Status legend:** `[ ]` todo · `[~]` in progress · `[x]` manually verified + documented.
Items already covered by CI suites say so — manual pass still required (run it, read it, confirm).

---

## Phase A — Front end (lexer, parser, dialects, diagnostics)

Manual tests (`integrator/manual-tests/frontend/`):
- [x] Lexer: indentation blocks, `#` comments, single/double strings + escapes, `_` numeric separators, hex/oct/bin literals, oversized literals (compat bigint growth vs native `E0202`) — manual tests 03–09 in `manual-tests/frontend/` (CPython-generated compat expected; native twins for numbers/oversized-rejection); the tests exposed missing Python surface (escapes errored, no raw strings, no radix literals, no `.5`), fixed in `3e43fbe`+`d41fa00` (Round 39): full escape table, `r`/`rf`/`fr`, `0x/0o/0b`, leading-dot floats; recorded omissions: `\N{...}`, lone surrogates, >u128 radix, `b""` bytes, triple f-strings. CI run 52921906332: 4 new unit tests ok (macOS/Windows), conformance green. Lesson: verify every edit in-tree (two edits were lost to snapshot races and broke one CI compile)
- [x] Dialect directive: `# archx: dialect=compat|native, version=1` required/malformed cases; wrong-dialect constructs rejected with the coded hint (`E0801/E0802`) — manual tests in `manual-tests/dialect/` (01 same-surface both dialects, compat side CPython-verified; 02 `E0801`; 03 `E0802`), automated coverage in CI (`dialect_directive_*`, matrix-obeys, `E0102` tests)
- [ ] Parser: `def`/`fn`/`pub fn` spellings, nested `def`, decorators (`@archx.unsafe(...)` family), type syntax (`list[int]`, `tuple[...]`, `T | None`, `Fn[...]`, `dict[K,V]`, PEP 695 `[T]`)
- [ ] Diagnostics: human output, `--message-format=json` parseable, `archx explain <code>`, unknown code handling; every shipped diagnostic has a code (CI gate exists — verify manually once)

User docs to write/update:
- [ ] `docs/guides/getting-started.md` — install/build compiler, run first program, `--emit-ir`, dialect directive explained (people must be able to run *something* in 5 minutes)
- [x] Dialect guide section: same program in compat vs native, what changes and why (table from `docs/DIALECTS.md`, in plain language) — `docs/guides/dialects.md`

Optimisation research queue:
- [ ] Lexer: single-pass tokenisation vs current structure — any redundant rescans? LLVM n/a (pure Rust), measure with a large-file timing in CI before changing anything
- [ ] Parser→AST allocations on big files: profile via `archx explain-perf`?/timing; only optimise with measured evidence

## Phase B — Core types & semantics

Manual tests (`manual-tests/types/`):
- [ ] Native `int`: trapping overflow (`i64::MIN` edges, `**`, `abs`), wrapping opt-outs; compat `int`: bigint growth sites (`**`, literals, shifts) and documented stop sites (`+ - * // %`, narrowing)
- [ ] `float`: repr/format exactness vs CPython (`print`, f-string, containers), `round()` ties, `-0.0`, NaN/inf, true-division last-ulp; confirm `-ffp-contract=off` preserved
- [ ] `bool`: `True+1` rejection (xfail 040 — confirm exact current error), truthiness gap (xfail 009: `if 0:` rejected `E0402`)
- [ ] `str`: SSO boundary (12/13 chars), concat/repeat/slicing/negative index, byte-vs-codepoint indexing surprises, method set (title/count/zfill/ljust/rjust/strip(chars) xfails 044/046/055/056 — confirm each exact error)
- [ ] `list`: append/pop/insert/remove, slicing + slice-assign grow/shrink, negative index read/write, `list*int` (xfail 065), `index/count` internal error (xfail 066 `E0901` — confirm, priority fix candidate for integrator if builders are busy)
- [ ] `tuple`: unpack/swap/multiple-return, lexicographic compare, negative index, tuple slicing xfail 077 exact error
- [ ] `dict`/`set`: insertion order, pop/compaction, set ops (xfail 076 sorted-over-set exact error), hashing of str/int/tuple keys, region allocation
- [ ] `T | None`: narrowing in `if`, early-return, ternary; `enum`+`match`: payloads, `|` patterns, guards, exhaustiveness error, tuple/variant destructuring
- [ ] `any`: tag promotion, guarded fast paths, `isinstance`/`type()` printing (xfail 102: prints `int` not `<class 'int'>` — confirm), dynamic errors catchable in compat

Docs: [ ] types reference page in `docs/guides/` (one page per type family, with runnable examples + expected output)
Optimisation queue: [ ] float formatting path (Ryu-style vs current chunking — LLVM/libc options research) · [ ] dict probe-sequence vs SwissTable reference behaviour · [ ] `any` boxing hot paths by IR inspection (`ci/out/*.opt.ll`)

## Phase C — Control flow & functions

Manual tests (`manual-tests/flow/`):
- [ ] `if/elif/else`, `while`, `while…else`, `for…else`, `break/continue`, nested loops, function-scoped loop variables (CPython-exact, incl. after-loop value)
- [ ] Calls: defaults, kwargs (order/duplicates/unknown errors), keyword-only, `*args/**kwargs`, starred calls, recursion, mutual recursion
- [ ] Closures: captured-var mutation semantics, nested defs, zero-heap lambda inlining vs `Fn[...]` values, higher-order `map/filter/sorted(key=)`
- [ ] Comprehensions: list/set/dict, nested, multiple `for`/`if`, tuple targets; generator folds `sum/min/max/any/all/len` (standalone `any/all` xfail 080, `min/max` over general iterable xfail 016 — confirm exact errors)
- [ ] Iteration: `range` forms/steps, `enumerate(start)`, `zip` fused + materialised, `reversed()` xfail 064 exact error, `sorted` stability + `reverse=True` + key= evaluation count

Docs: [ ] control-flow/functions guide page · [ ] "Python → Archx" idioms page (what transfers 1:1, what to avoid)
Optimisation queue: [ ] comprehension pre-size estimation accuracy (IR alloc counts) · [ ] fused zip/enumerate loop IR vs C reference · [ ] lambda inlining boundaries

## Phase D — Classes, structs, regions, memory

Manual tests (`manual-tests/classes/`):
- [ ] `class` + `self` methods (mutating vs read-only receivers), `__init__` field inference, value semantics/cloning of parameters
- [ ] Inheritance: `super()`, MRO order, overriden methods via vtable, traits dispatch, plain-native-struct layout unchanged
- [ ] SoA planarisation (`[Body(...)] * n`), `with region:` bump arena + escape-to-heap promotion on return, string SSO interplay
- [ ] Ownership: RAII drop order in exceptions/`finally`, escape-promotion proof sites (no direct malloc in composite — IR check), safety opt-out decorators produce `<output>.opt-outs.json` + block-level gap (AX-022 partial — confirm exact rejection)

Docs: [ ] classes/regions guide page (when SoA happens automatically, how to force/stop it)
Optimisation queue: [ ] region size heuristics · [ ] escape analysis false-escapes (IR audit vs C) · [ ] SoA threshold tuning by benchmark, never by feel

## Phase E — Errors: exceptions, Result, IoError

Manual tests (`manual-tests/errors/`):
- [ ] Compat: `try/except/else/finally`, `except T as e`, bare/typed `raise`, hierarchy matching, `finally` on return/break/continue/raise, CPython-shaped traceback + exit 1, runtime failures mapped (ZeroDivision/Index/Key/Assertion…)
- [ ] Native: `Result[T,E]`, `?` propagation, trap (exit 101) behaviours
- [ ] `std.fs`/`std.io`: sentinel APIs vs `try_*` Result APIs, errno mapping per OS, invalid-handle behaviour

Docs: [ ] error-handling guide page (compat exceptions vs native Result — when to use which, exact limits incl. no exception chaining)
Optimisation queue: [ ] exception CFG overhead on the non-throwing path (IR: pending-slot cost) · [ ] traceback formatting cost

## Phase F — Modules, projects, packages, FFI

Manual tests (`manual-tests/modules/`):
- [ ] `import mod`, `from mod import fn`, dotted imports, `pub` visibility errors (`E0510` style), star-import rejection with hint
- [ ] `.axi` interface files: generate, mismatch hash behaviour; multi-file `if __name__=="__main__"` (imported modules skip main), `archx run <module>`
- [ ] Projects: `archx build` + `archx.toml` profiles, object-cache reuse (unchanged dep), `archx add` local path, library crates `.axlib` + symbol map, cross-module generic grafting
- [ ] FFI: `extern "C"` declarations, calling C from Archx + callback direction limits, linking with/without clang driver

Docs: [ ] projects/packages guide page (archx.toml reference, profiles, linking) · [ ] FFI guide page with a complete C example
Optimisation queue: [ ] object-cache hit behaviour on header/interface change · [ ] grafted-generic instantiation cost

## Phase G — Standard library (std.*)

Manual tests (`manual-tests/stdlib/`, one file per module, CPython-differential where applicable):
- [ ] `std.sys`: `argv()` function form (xfail 090 list-attr exact behaviour), env, exit codes, platform strings
- [ ] `std.fs`: read/write/append text (byte-identical), handle APIs, exists/remove/list_dir, cwd/path helpers (incl. Windows stub honesty)
- [ ] `std.io`: stream handles, print-to-file, read_line/read_all, binary safety (embedded NUL), megabyte roundtrip
- [ ] `std.math`: exact ops bit-for-bit table, `fsum` edges (mixed inf/NaN per dialect), trig ulp tolerances
- [ ] `std.time`: monotonic/wall clocks, sleep, strftime UTC
- [ ] `std.collections` / `std.string` / `std.json`: surface inventory vs Python equivalents; gaps recorded exactly (open()/os/datetime xfails 091/093/095 are compat-dialect surface decisions — document the Archx-native replacements as *the* supported API)

Docs: [ ] stdlib reference (one page per module: every function, signature, dialect notes, example)
Optimisation queue: [ ] io buffering defaults · [ ] json parser allocation profile (third-party example as workload)

## Phase H — CLI & toolchain surface

Manual tests (`manual-tests/cli/`):
- [ ] Compile/run/emit-ir/-o/-O0..3, `--lto`, `--pgo` flags, `--target` triples (link + format check per target), `--crate-type`
- [ ] `archx fmt` (idempotent, dialect-preserving, `--check`), `archx migrate --to=native` (success + refusal report cases)
- [ ] `archx explain`, `archx explain-perf`, `archx check --against-python`, `archx sanitizer list|flags`, hardened profile flags, `archx target list`
- [ ] Help/version output exactness; exit codes everywhere (0/1/101 semantics)

Docs: [ ] CLI reference page (every command/flag, exit codes) · [ ] install/release page (Phase 0 of `docs/Roadmap.md`: download binaries vs build from source, clang/Rust prerequisites per OS)
Optimisation queue: [ ] compile-time hotspots (driver subprocess overhead) · [ ] `--emit-ir` determinism spot-checks (AX-012)

## Phase I — Performance verification (manual, measured)

- [ ] Re-run `benchmarks/run.sh` evidence per suite (via CI records): confirm README table = `ci/out/benchmarks.txt`, Suite 1 honesty (Python-favourable) intact
- [ ] Full-tour 5-way comparison: re-verify byte-identical outputs, timings within noise of records
- [ ] Perf-gate behaviour: planted-regression sanity (gate script against itself ~±0.7%)

Docs: [ ] benchmarking guide (how to reproduce every number in README)

## Phase J — Optimisation audits (start-to-end, one subsystem at a time)

Order follows the pipeline. Each audit: read code → enumerate LLVM-provided alternatives →
rule out unsafe → apply dialect priorities → test candidates → keep only proven wins.

- [ ] J1 Lexer/parser allocations & recursion shape (feeds Builder B3 findings if overlapping — coordinate, don't collide)
- [ ] J2 Resolve/check passes: redundant walks, string cloning of names
- [ ] J3 Codegen hot loops: `any` runtime, collections, string ops — IR vs C/Rust `-O2` (`ci/out/*.opt.ll`)
- [ ] J4 Runtime helpers: dead-helper pruning coverage, helper splitting opportunities
- [ ] J5 Driver/toolchain: clang invocation overhead, LTO/PGO flag surface (coordinate with B1/B2)
- [ ] J6 Stdlib Archx-level code: algorithmic wins available in source (sort/parse paths)

## Standing integrator duties (between phases)

- [ ] Integrate builder handoffs as they arrive (fetch → review diff → local gates → CI → merge → status docs)
- [ ] Keep `docs/IMPLEMENTATION_STATUS.md` truthful after every change; keep this roadmap ticked honestly
- [ ] Never mark manual/hardware items done without seen output in `ci/logs/` or local CPython diff

## Progress log

- 2026-12-31: Folder created. Phase A started: `manual-tests/frontend/01` (compat loop +
  f-string, expected output generated under CPython 3.11: `sum=0..4 -> 10`) and `02`
  (native range loop, expected `10`) written; Archx-side execution pending promotion into
  the CI suites (sandbox has no cargo/clang). All other items intentionally unticked.

- 2026-12-31 (ops lesson): a new session may restart local HEAD at the base commit while
  carrying file changes over — first commit duplicated history and was rejected. **Every
  session: `git fetch` + reset to `origin/arena/2980ada0-archx-lang` before committing**,
  then re-apply only the new files. Recovered cleanly; remote tip `b43d0d5`.

- 2026-12-31: **Audit #1 (dialects) done end-to-end.** Research vs Python/C/Rust/Zig/Mojo/
  Cython/TypeScript recorded in `docs/Research.json` (`dialect_system_audit_2026_12_31`) +
  Thinking Round 37. Verdict: current design is the best of the compared options under both
  dialect priority orders; keep it. Debts recorded (AX-015/022/027, unenforced-row bookkeeping).
  User guide shipped: `docs/guides/dialects.md`.
- 2026-12-31: **Builder integrations B1/B3/B4 done and independently verified** on the
  integrator branch: B1 PGO test fix (run 52922473646, macOS ok), B3 AX-060 stack fix
  (run 52923034559, Windows any_10k + deep regression ok), B4 cross-targets fix + gdb
  diagnosis harness (run 52924002286, cross-targets SUCCESS). HWASan AX-098 RESOLVED
  2026-12-31 (runs 52928658039→52930792719): root cause = MTE SUBG emission for tagged
  globals on a non-MTE runner (fix: -hwasan-globals=0; trade-off: globals unchecked) +
  a CI transfer bug (cross-targets artifact overwriting fresh logs with stale copies;
  fixed by allowlists, Round 45). B2 (LTO/lld) and B5 (conformance probes) handoffs not
  yet received. Test count now 459 (154+299+2+4, tools/check_test_count.py).
- 2026-12-31: **Audit #2 (MixedNumericArithmetic) done — behaviour change, reason recorded.**
  The matrix row was `planned` while code widened silently in both dialects. Enforced the
  decided row instead of rewriting it: native now rejects mixed `int`/`float` arithmetic
  (`E0401`, binary ops + true division + int+=float promotion) because `sitofp` widening is
  silently lossy above 2^53 — a wrong answer with no trap, breaking native's safety-first
  contract; compat keeps Python widening untouched. Exact mixed comparisons (AX-069)
  deliberately unchanged. `IntDivision` stays the sole `planned` row (shared placeholder,
  AX-086). Research `mixed_numeric_arithmetic_audit_2026_12_31`, Thinking Round 38, test
  `mixed_numeric_arithmetic_obeys_the_matrix_row`. CI run 52916138455: new test ok (macOS
  cli 160 passed, only known PGO fail), matrix test ok (Linux), conformance 117/0/22
  unchanged on 3.11/3.12/3.13. Next single thing: Phase A — lexer manual tests.
- 2026-12-31: Audit #1 CI verification run 52913033961: all dialect tests pass
  (unit `dialect::`/`dialect_rules::`, CLI `dialect_directive_*`, `E0102` mismatch,
  matrix-obeys, any-dialect semantics); conformance legs + report green. Remaining red
  jobs are the known builder-owned latent failures (PGO, LTO/lld, Windows fuzz stack,
  HWASan, cross-targets), unchanged by this docs/research commit.
