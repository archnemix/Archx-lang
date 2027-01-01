<!-- Chronological engineering reasoning log: design trade-offs, bugs encountered, root causes, and exact fixes. -->

# Engineering Thinking Log

Updated after each round of work per `docs/Rules.md`.

---

## Rounds 1–6 — Foundations through Multi-OS Modularization (`v0.1.0` – `v0.5.0`)

- **LLVM-direct IR + `clang -O2`**: Zero external crates, `align 16` allocations, `2^47` size invariant, range-guarded `for` versioning, and monotonic strided `while` bounds-check elision.
- **Milestone 5 (`v0.5.0`)**: Transparent AoS-to-SoA planarization, 16-byte German/Umbra prefix-SSO `str`, scoped 64 KB `region:` arenas with root cursor rewind & `return` heap promotion, recursive RAII drops (`0` ASan+LSan leaks), modularized `src/codegen/`, and 3-OS (`Linux`, `macOS`, `Windows`) CI.

---

## Round 7 — Milestone 6: 1:1 Pythonic Syntax, Console I/O, `float`, `class` Methods & Suite 4 (`v0.6.0`)

### 1. Architectural Choices for Zero-Overhead Pythonic Semantics
- **Implicit Python variable declaration (`x = expr`) without sacrificing SSA registers**:
  - `analysis::collect_mutated_vars` runs a two-state (`seen` vs `mutated`) pass: the *first* `AssignTarget::Var(x)` in a function is recognized as variable introduction, and `x` is only marked `mutated` if reassigned later or inside a loop (`loop_depth > 0`) before first outer sight. Thus single-assignment Python variables (`dt = 0.01`, `fi = float(i + 1)`) compile directly to pure SSA values (`VarStorage::Imm`) with zero stack `alloca`s!
- **LEGB Soft Built-ins (`sum`, `min`, `max`, `abs`, `sqrt`, `ord`, `chr`)**:
  - Reserving `sum` as a hard keyword would break user functions named `def sum(xs: list[int]):`. Instead, user `self.funcs` is checked *first*, falling back to built-in intrinsics only when unshadowed — matching Python's LEGB rule.
- **Dual-ABI `self` Methods + Transparent `float` SoA**:
  - Read-only `class` methods (`def kinetic(self) -> float:`) take `%ArchxStruct_Body` by value in registers, allowing `bodies[i].kinetic()` on a SoA array to assemble fields directly from the `align 16` `double*` planes and inline into `<2 x double>` SIMD (`ci/out/bench_nbody_float.opt.ll`). Mutating methods (`def inc(self, ...):`) pass `ptr %arg.self` with `is_param: true` for zero-copy in-place field updates.
- **Portable ISO C89 Runtime (`Windows MSVC` + `Linux` + `macOS`)**:
  - Windows UCRT defines `snprintf` inline in `<stdio.h>`; `@archx_fmt_float_buf` uses `@sprintf` (`%.15g`, max 24 chars into `[64 x i8]`) and appends `.0` when no `.`/`e`/`n`/`i` is present so `print(2.0)` outputs `2.0` just like Python. `@archx_input` uses `@fflush(ptr null)` + `@getchar()` with a 64B stack fast path and heap growth for arbitrary line lengths.

### 2. Bugs Caught During Implementation & CI Verification
1. **`%ArchxStr` SSO Length Extraction in `for ch in s:` (`src/codegen/loops.rs`)**:
   - *Root cause*: Initially masked `w0` with `lshr i64 %w0, 2` thinking the 2-bit storage tag lived in `w0`; in Archx's German/Umbra SSO layout, `w0` stores unshifted `len: u32 | (prefix4 << 32)` while the 2-bit tag (`0` static, `1` heap, `2` region) lives in `w1 & 3` when `len > 12`.
   - *Fix*: Used `and i64 %w0, 4294967295` for `len` and `and i64 %w1, -4` for long string pointer extraction across `loops.rs` and `runtime_py.rs`.
2. **Negative & Dynamic `range(start, stop, step)` Loop Condition (`src/codegen/loops.rs`)**:
   - *Root cause*: Rust's `dead_code` warning on `StepDir::Dynamic(String)` immediately flagged that `gen_for`'s `cond_label` still emitted `icmp slt` unconditionally instead of branching on `StepDir::{PosConst, NegConst, Dynamic(is_pos)}`.
   - *Fix*: Matched `StepDir` in `cond_label` (`PosConst => slt`, `NegConst => sgt`, `Dynamic(is_pos) => select i1 %is_pos, %lt, %gt`).
3. **Missing Incoming Edge in `@archx_str_split_sep` PHI Node (`src/codegen/runtime_py.rs`)**:
   - *Root cause*: In `@archx_str_split_sep`, `%start = phi i64 [ 0, %init ], [ %next_start, %pushed ]` omitted the self-edge `[ %start, %no_hit ]` when advancing `%cur` by 1 byte on non-matching characters.
   - *Fix*: Added `[ %start, %no_hit ]` to `%start`. All 32 unit tests + 18 CLI integration tests, ASan+LSan across 5 targets, and all 4 C/Rust/Archx benchmark suites passed across Linux, macOS, and Windows.

---

## Round 8 — Milestone 7: Planar `<16 x i8>` SIMD `dict` / `set`, Slicing & Two-Tier Adaptive Typing (`v0.7.0`)

- **Planar SIMD SwissTable (`%ArchxDictHdr`)**: Combined `<16 x i8>` SIMD `h2` control-byte probing + single-probe `upsert` (`first_avail` slot tracking) + dense insertion-ordered `keys[]`/`vals[]` planes + inline Prefix-SSO string hashing/equality (`@archx_hash_str`, `@archx_str_eq`), beating both `-O2` C and Rust `std::collections::HashMap` on Suite 5 (`dict_bench`).
- **Smart Two-Tier Adaptive Engine (`analyze_adaptive_types`)**: Keeps homogeneous Pythonic variables and usage-inferred `{}`/`[]` containers in zero-tag Tier-1 types while promoting heterogeneous containers and rebound variables to unboxed 24-byte `%ArchxAny`.

---

## Round 9 — Milestone 8: Zero-Heap Tuples, `T | None` Optionals, Algebraic `enum`s, Exhaustive `match`/`case`, `python3` Benchmarks & 5-Way Comparison (`v0.8.0`)

### 1. Architectural Choices
- **Zero-Heap Value Layouts Across Tuples, `T | None`, and `enum`**:
  - `(T1, T2, ...)` lowers directly to unboxed `{ IR(T1), IR(T2), ... }` LLVM aggregates (`SROA`-friendly in registers).
  - `T | None` lowers to `{ i1, IR(T) }` with flow-sensitive narrowing (`detect_optional_narrowing`) across `if x is not None:`, early-exit `if x is None: return/break/continue`, and ternary `then_expr if x is not None else else_expr`.
  - `enum Name` lowers to stack-inline `%ArchxEnum_Name = type { i64, [W x i64] }` with variant-dispatched recursive RAII drop/clone/region-promotion so heap/region strings and collections inside enum variants have zero leaks.
- **Contextual Soft Keywords (`enum`, `match`, `case`) & Python `def __init__` Inference**:
  - Parsing `enum`, `match`, and `case` contextually preserves 100% backward compatibility with variables named `match` or `case`, while `infer_fields_from_init` + constructor `__init__` dispatch allow standard Python classes (`full_tour.py`) to compile byte-for-byte unchanged (`cmp -s full_tour.py full_tour_pythonic.archx.lang`).

### 2. Bugs Caught & Resolved During CI Verification
1. **Exhaustive `enum` / `T | None` `match` Fallthrough Reachability (`src/codegen/pattern_match.rs`)**:
   - *Root cause*: `gen_match` checked `is_irrefutable_pattern(&case.pattern, &subj_ty)` only on the final `case` arm individually; for `enum Shape` where the final arm was `case Shape.Empty:`, `any_reached_end` was conservatively marked `true` even though `check_enum_exhaustiveness` had already proven all variants covered and every arm returned.
   - *Fix*: Added `is_match_exhaustive(&subj_ty, cases)` covering `Type::Enum`, `Type::Optional` (`None` + irrefutable `Some`), `Type::Bool` (`True` + `False`), and unguarded wildcard/bind arms so exhaustive returning `match` blocks emit `unreachable` at `%match.end` and set `self.terminated = true`.
2. **Expected-Type Specialization for Empty `set()` / `dict()` / `list()` / `tuple()` Calls (`src/codegen/expr.rs`, `analysis.rs`)**:
   - *Root cause*: In `full_tour.py`, `seen = set()` followed by `seen.add(idx)` caused `analysis.rs` to infer `seen: set[int]`, while `ExprKind::Call { name: "set", args: [] }` fell through to `gen_call` returning `set[any]`.
   - *Fix*: Routed unshadowed zero-arg `set()`/`dict()`/`list()`/`tuple()` calls in `eval_expr_with_expected` through `eval_set_lit` / `eval_dict_lit` / `eval_array_lit` / `eval_tuple_lit` with `expected`.
3. **Tuple Destructuring in Systems `let` Bindings (`src/parser.rs`)**:
   - *Root cause*: `full_tour_speed.archx.lang` used `let dict_score, rev_banner = ...`, whereas `parse_let` previously expected a single identifier before `:` or `=`.
   - *Fix*: Extended `TokenKind::Let` parsing to support both `let a, b = expr` and `let (a, b) = expr` via `StmtKind::TupleAssign`. All 37 unit + 23 CLI e2e tests on Linux/macOS/Windows, 11/11 ASan+LSan checks (`0` leaks), and all 6 `Python 3` / `C` / `Rust` / `Archx` benchmark suites passed cleanly (`13 ms` 1:1 Pythonic & `12 ms` Speed vs `298 ms` Python 3.14).


---

## Round 13 — v1.0 Backlog, Phase P0: Leaks, Trapping `int`, and the Dialect Directive

### 1. AX-001 — Memory Leaks (`src/codegen/{comprehensions,loops}.rs`, `ci/leakcheck.c`)

The audit attributed the leak to "a vec in `user_main`". That was wrong. Reproducing with an
allocator-wrapping harness and `addr2line` on the backtrace showed the leaks were in *three*
unrelated places, all in the collection pipeline:

1. **Comprehension growth.** `eval_list_comp` reserved the probed length as `cap`, but `push`
   grows when `len >= cap`. An unfiltered comprehension over `range(n)` therefore grew exactly
   once — on its *last* element — allocating a fresh block, copying into it, and dropping the
   pre-sized block. Fix: reserve `capacity + 1` so the common case stays on the single
   pre-sized allocation.
2. **`min`/`max` over a generator.** The sequence was materialized and then handed to
   `claim_stmt_temp`, which removes the temporary's drop *without freeing it*. The buffer is now
   released explicitly.
3. **For-each loop variable.** Python rebinds the loop variable in the *enclosing* scope, so the
   slot outlives one iteration. Every iteration stored a fresh clone over the previous value
   without dropping it, leaking one element buffer per iteration. The slot is now zero-initialized
   once and the previous binding is dropped before the new clone is stored.

**Why a new leak gate.** ASan's runtime does not link against Archx IR in this sandbox
(`__asan_unregister_elf_globals`), and a check that silently cannot run is worse than no check.
`ci/leakcheck.c` wraps the allocator and exits non-zero if any block is live at exit; a test feeds
it a deliberately leaky C program and asserts it *fails*, so the gate cannot rot into a no-op.

### 2. AX-002 — Silent Integer Wrapping (`src/codegen/expr.rs`, `runtime.rs`)

`int` wrapped silently: `MAX + 1` printed `-9223372036854775808` and exited 0. Native `int` is now
a trapping `i64` (`llvm.{sadd,ssub,smul}.with.overflow.i64` + a cold `@archx_int_overflow_fail`).

**Constant folding had to change too.** The folder used `wrapping_add`/`wrapping_mul`, so a literal
expression like `MAX * 2` was folded at compile time and the runtime check could *never* fire. It
now uses `checked_*` and leaves an overflowing fold unfolded, so the emitted check traps.

**The rejected speed-up.** Deferring the check to the end of a basic block (one `br` per region
instead of per operation) measures faster, and it was briefly implemented. Measurement killed it:
`print(MAX + 1)` printed the wrapped value *and then* panicked. A trapping language must never
expose the wrapped value, so immediate checks were restored. The honest cost is ~12 % on
`benchmarks/composite` (24 → 27 ms), where the program's own dataflow is a chain of live field
accumulations; `nbody_float`, `dict_bench`, `full_tour_pythonic` and `pipelines` are unchanged.
The correct recovery is a range proof on provably-safe arithmetic, reusing the
`loop_bounds`/`proven_bound` machinery that already powers bounds-check elision — that needs a
proof object on the IR, so it is tracked rather than guessed at.

Two implementation traps worth remembering: the deferred form leaked pending state across
function and helper-body boundaries (the helpers save/restore `next_tmp`/`next_label` but not new
fields), which produced `br i1 %t155` in a *different function*. Any new codegen-wide mutable
field must be added to those save/restore points or reset per function body.

### 3. AX-013 — The Dialect Directive (`src/dialect.rs`, `src/main.rs`)

The blocking discovery: **the lexer discards comments**, so the required
`# archx: dialect=…` first line was unrepresentable — there was no place to read it from. The
directive is therefore resolved from the source text by a dedicated module *before* lexing, which
is the only correct place: it is a property of the file, not of the token stream.

Design decisions:

* `DialectSpec { dialect, version, source }` lives on `ast::Program`, so later passes read the
  contract instead of inferring it. `source` records whether the `--dialect` flag overrode the
  module, so a diagnostic can explain which rule applied.
* `DialectRules` is a plain table (`arbitrary_precision_int`, `trapping_int_overflow`,
  `unicode_code_points`, `python_modulo`, `bit_identical_floats`). Passes consult the table rather
  than testing syntax, which is what stops a compat-only feature from changing native behaviour.
* `E0100` = no directive; `E0101` = malformed or unsupported directive. Keeping them distinct
  matters because "you forgot the header" and "your header is wrong" need different fixes.
* `--dialect` overrides a *present* directive but cannot substitute for a missing one, so no
  program can be compiled against a contract it never declared.

**The 1:1 invariant had to be preserved, not sacrificed.** `full_tour.py` and
`full_tour_pythonic.archx.lang` were byte-identical, and both `benchmarks/run.sh` and a CLI test
asserted it with `cmp`. Rather than drop the check, the comparison is now
"identical *below* the directive line", and the header itself is verified separately. A stray edit
anywhere in the body still fails.

**Test-harness decision.** Inline test sources are wrapped by `with_native_directive`, so each test
states the contract it is written against instead of relying on a default. Sources that already
carry a directive are passed through, which is how a test opts into `compat`. The blanket rewrite
initially over-matched two non-Archx files (a generated `.ll` and the C sources of the leak
harness); both were caught by the suite and reverted.

---

## Round 12 — AX-004 & AX-010: Zero Warnings, One `for…else` Node, and the Dialect Flag in the IR

**AX-010 — one AST node for `for…else`.** `StmtKind::ForElse` was never constructed: `For`,
`ForEach`, `ForEnumerate`, `ForDictItems`, `ForZip` and `ForTupleUnpack` each already carry
`else_body: Option<Vec<Stmt>>`. Keeping the variant meant nine match arms (analysis, generics, the
parser's call-rewriting and value-return walks, statement lowering) described a node no parser could
produce — a second representation of the same syntax that no test could ever cover. It was removed
rather than populated: making it canonical would have meant moving every `else_body` off the loop
nodes, a large refactor whose only product is the same IR.

**A line-oriented regex cannot delete a Rust match arm.** The first attempt ran a pattern over four
files and stripped only the header line of each multi-line arm, leaving orphaned bodies
(`error: unexpected closing delimiter`). `git checkout --` restored the files and each arm was then
removed by exact-block replacement. `codegen/mod.rs` also needed a real fix rather than a deletion:
its or-pattern ended in `StmtKind::Region { body } => find_global_assigns(...)`, so removing the last
alternative left the pattern without a `=>`.

**AX-004 — 15 warnings to 0, gated.** Dead helpers (`emit_pack_dict_key`, `clauses_carry`,
`param_as_expr`, `declare_loop_var_in_outer_scope`, `forget_drop_target`) were deleted, not
`#[allow]`ed; parameters no callee ever read (`arr_name` in `emit_list_push_raw`/`emit_list_scan_var`,
`span` in four loop helpers) were removed from the signatures so a future caller cannot pass a value
that is silently ignored. The gate is `RUSTFLAGS="-D warnings" cargo build --all-targets` on Linux
**and** both cross-platform runners, because a warning that only appears under a different target is
exactly the class of defect a single-OS gate misses.

The last three warnings were `src/dialect.rs`'s `Dialect::name` and `DialectRules`, and they were a
signal, not noise: AX-013's acceptance says the IR must carry `!archx.dialect`, which nothing emitted.
Two of the three are now consumed for real — `name()` spells the flag and `DialectRules` was removed
because nothing read it (AX-016 replaces it with the table that passes actually consult). The flag is
`llvm.module.flags` metadata with behaviour bit `1` (`Error`), so linking a compat object against a
native one fails instead of choosing one `int` definition silently; a named node `!archx.dialect =
!{"native"}` was rejected by the LLVM verifier (`expected integer`) — module flags are the only
metadata form a frontend may use for a module-level property.

**AX-005 — the binary problem was three times the reported size.** The work order named two tracked
executables; scanning every tracked blob for ELF/Mach-O/PE magic found **six**: `bw`,
`call_and_loop_semantics`, and four bare build outputs (`d1`, `full_tour_pythonic`, `hello`,
`pipelines`) that `benchmarks/run.sh` produces. A name-based check (the obvious implementation) would
have removed the two named files and left four loaded executables in history. `file(1)` is not
installed in this sandbox either, so the gate became `tools/check_binaries.py`, which reads the first
four bytes of each `git ls-files` entry. It was proven to fail on a planted ELF before being wired
into CI — a gate nobody has watched fail is not a gate.

**AX-003 — the stale numbers were not just stale, they were flattering.** Regenerating the README
table from `ci/out/benchmarks.txt` exposed three separate misstatements that no test could catch
because nothing compared prose to an artifact:

* the quoted range `4.1×–69.8×` covered only the suites where Archx wins; Suite 1 (`primes`) is
  **0.3×**, slower than CPython, and the old text simply did not mention it. The range is now over
  Suites 2–7 with a different denominator (`4.0×` is `pipelines`, not `dict`), and the losing suite is
  named in the same sentence;
* `full_tour` was described as "beating `clang -O2` `25 ms` and `rustc -O` `19 ms`" — the very CI
  report the sentence cites has C at **12 ms** and Rust at **17 ms**, i.e. Archx ties Rust and loses
  to C. The sentence now states the comparison without claiming a win;
* the test count (`68`) was four tests behind, and the version was `0.9.0` in `Cargo.toml`,
  `benchmarks/run.sh` and the report header while the docs claimed `v0.9.1`.

The fix is structural rather than textual: `tools/sync_readme_benchmarks.py` owns the table *and* the
two claim sentences, `tools/check_test_count.py` owns the count, and CI runs both with `--check`.
Both gates were watched failing (an injected `999 ms` row, and a mismatched count) before being
trusted. A prose number is only as good as the check that recomputes it.

**AX-009 — "it compiles" was never the same claim as "it verifies".** The two v0.9.1 bugs (a `%` helper
whose `phi` lacked a predecessor, the `%ArchxAny` binop dispatch) were ill-formed IR that `clang`
reported only when a program walked into that helper. `ci/verify_ir.sh` now feeds every example, every
benchmark and a targeted corpus of nine programs to clang's IR parser/verifier and names the file that
emitted a bad module. Two constraints shaped it: `llvm-as`/`opt` are not on either image, and `-x ir`
is not a language clang accepts, so the gate relies on the `.ll` extension and `clang -c`.

The corpus has exactly one copy — `src/codegen/tests.rs::RUNTIME_CORPUS` — which the unit test lowers
(so a feature that cannot even produce IR fails the Rust suite) and writes to `ci/out/runtime-corpus/`
for the shell gate to verify (so a feature that produces *wrong* IR fails here). A duplicate list in
the shell script would have been two definitions of "every runtime feature" that could drift apart.
The gate was watched failing on a planted `%nonexistent_label` phi before being wired into CI.

---

## Round 13 — AX-002: the trapping contract had three more holes, found by writing the test first

The work order asks for a *differential* test: every overflowing operation must trap. Writing it
turned up two defects that the existing `MAX + 1` / `MAX * 2` checks could not catch, because they
were on different code paths than the ones already covered:

1. **`abs(i64::MIN)` printed `-9223372036854775808`.** The naive lowering was `select (val < 0)
   (0 - val) val`, and `0 - i64::MIN` wraps to itself, so the "absolute value" came back negative —
   the precise failure mode the trapping contract exists to prevent: a plausible wrong answer with no
   signal. Negation now goes through `llvm.ssub.with.overflow` and traps. The constant folder agrees.
2. **`2 ** 63` printed `-9223372036854775808`.** Integer `**` was lowered as an unchecked binary
   exponentiation loop with plain `mul`. Both multiplies now use `llvm.smul.with.overflow`.

Fixing (2) surfaced the interesting part: a *conservative* check here is wrong, not merely slow.
`2 ** 40` squares the base past the top bit in the final iteration and never reads it, and
`(2 ** 40) ** 2` overflows only in a squaring step whose result is dead. So the flags are gated on
whether the value is used at all — the product is checked only when the current exponent bit is 1,
the squared base only when another iteration follows (`e2 != 0`). With that gating, `2 ** 40`,
`2 ** 62`, `(-2) ** 63` (= `i64::MIN`, representable) and `1 ** 100` all answer correctly, while
`2 ** 63`, `(2 ** 40) ** 2` and `3 ** 40` trap. Both directions are asserted in
`tests/cli.rs::overflowing_integer_operations_trap_instead_of_wrapping`, because a check that fires on
a representable result is just as much a bug.

**On "is there more optimization to get?"** — I measured instead of assuming. `-O3`, `-O3` with a
larger unrolling threshold, `-march=native` and `-ffast-math` were all built from the same `.ll` and
timed on four suites (`docs/OPTIMIZATION_AB.md`). Every delta was inside noise except a 2% change on
an 8.5 ms program, and all variants produced byte-identical stdout. So the default stays `-O2`, close
overflow/bounds-checked code being exactly where one wants the fewest new transformations, and the
level became an explicit, validated `-O <0|1|2|3|s>` flag instead of a hard-coded argument. `-ffast-math`
is refused on principle (it breaks the CPython-identical float contract), and `-march=native` on
portability (the artifact would depend on the build host). I also verified at both `-O2` and `-O3`
that an out-of-bounds read and a loop overflow still trap, i.e. the optimizer is not deleting checks.

---

## Round 14 — AX-007/AX-008: a conformance harness that immediately paid for itself

The valuable design decision was that **one file is both programs**. Each probe starts with
`# archx: dialect=compat, version=1`, which Python reads as a comment, so `python3 probe.py` and
`archx probe.archx.lang` run the *same bytes*. Hand-writing a `.py` and an `.archx.lang` pair would
have let the two drift, and a drift is indistinguishable from a conformance bug.

The harness found two real contract violations within minutes of existing:

1. compat printed `true`/`false`; CPython prints `True`/`False`. The `bool` words now come from
   `Dialect::bool_words`.
2. compat printed `[a, b]` for a `list[str]`; CPython prints `['a', 'b']`, because a container renders
   its elements with `repr()` while `print` renders them with `str()`. Fixing this properly needed a
   new `in_container` parameter on `emit_print_inline_val` — the first attempt made *every* string
   print quoted (`'archx'`), which the probes caught immediately. That distinction (`print('a')` vs
   `print(['a'])`) only exists because the harness compares real CPython output.

**xfail with a mandatory reason, and xpass fails too.** A probe that does not reproduce CPython carries
`# conformance: xfail <reason>`; the reason is required, and `docs/LIMITATIONS.md` is *generated* from
those markers. A gap that gets fixed turns into an "unexpected pass" and fails CI until the marker is
deleted, so the limitations document cannot rot in either direction. This is the only way I could see
to keep a known-limitations list honest: it is derived from measurement, not from memory.

Result: 104 probes, 64 reproducing CPython exactly, 40 documented gaps, 0 undocumented divergences.
Two of those gaps are internal compiler errors (`list.insert`/`list.index` on a list with no storage
slot) and are recorded as such rather than dressed up as "not implemented".

**Portability bug the harness exposed in itself.** `tests/conformance.rs` first derived the compiler
path from `current_exe()`, assuming `target/<profile>/deps`. On the CI runner Cargo placed the test
binary under `target/debug/build/archx/<hash>/out/`, so the harness looked for a compiler that was
never there. The fix is `env!("CARGO_BIN_EXE_archx")`, which is Cargo's own answer to "where is the
binary this crate builds" and is correct on every profile, OS and layout. Worth recording because the
mistake is invisible locally and only a different runner surfaces it.

**Toolchain currency.** The sandbox's Rust index offers exactly one version, 1.97.0, and that is what
is installed; the C toolchain is clang 22.1.8 (via zig). CI tracks `dtolnay/rust-toolchain@stable`, so
the runners are at least as new. The optimization A/B in `docs/OPTIMIZATION_AB.md` was therefore taken
on current LLVM, and the `-O2` default is a measurement from this toolchain rather than a habit carried
over from an older one.

---

## Round 15 — AX-012: reproducibility as a safety property, not a nicety

I expected AX-012 to be paperwork (pin a version, hash a file). Running the check first turned up two
real defects, and both were *silent*:

1. **`HashMap` order reached the output.** `expand_generics_and_lambdas` collected monomorphized
   functions, structs and lifted closures in `HashMap`s and appended them with `into_values()`, so the
   order of `define` blocks in the module changed between runs. LLVM's backend assigns symbol numbering
   and lays out code in input order, so the *binaries* differed too — not just the text. Switching the
   three maps to `BTreeMap` fixed it in one line each; the maps are drained once, so it costs nothing.
2. **The temp filename was in the shipped binary.** clang names the object's file symbol after the file
   it was handed, and Archx hands it `$TMP/archx-<pid>-<n>.ll`. Every executable therefore carried a
   different string, and a sandbox path. The fix is `source_filename` in the IR — which also means
   `--emit-ir` now says which source it came from, so the module is self-describing.

Neither bug is a security hole, but both violate the property I want to be able to state: *the artifact
is a function of the source text*. Without that, no speed measurement is trustworthy — you cannot tell
a 2% win from a 2% reshuffle. That is why the gate compares **binaries**, not just IR, and why it also
runs one compilation in a separate process with a different hash seed: same-process comparisons cannot
see a per-process seed.

`MALLOC_PERTURB_` and the extra seed run are cheap, and they close the class of bug rather than the two
instances I happened to find.

## Round 16 — AX-002 truth: is `-O2` still the right default on LLVM 22?

The user asked to use the latest LLVM optimisations and to check which toolchain is actually in use, so
I re-measured rather than trusting the earlier table. Environment: **rustc 1.97.0** (the only version the
index offers here) and **clang 22.1.8**. `docs/OPTIMIZATION_AB.md` re-run:| suite | `-O2` best | `-O3` best | delta |
|---|---:|---:|---:|
| composite | 27.8 ms | 28.4 ms | +2.2% (worse) |
| nbody_float | 48.2 ms | 47.5 ms | −1.4% |
| pipelines | 8.7 ms | 8.6 ms | −1.1% |

Nothing repeatable, so `-O2` stays. I also measured `-fno-math-errno`, a flag that is *contract-safe*
(it asserts nobody reads `errno` after a math call, which is true of every Archx program) rather than a
relaxation like `-ffast-math`. Result: −0.2%, −2.6%, 0.0%, −0.4% across four suites — all inside the
spread. Not adopted. The discipline I want here is that a flag earns its place with a measurement, not
with a plausible argument; the numbers are in `docs/OPTIMIZATION_AB.md` so the next person does not
have to re-litigate it.

The genuinely useful conclusion from this round is that **the remaining performance work is not in
compiler flags** — it is in the IR Archx emits and in the checks it can prove away. Flags moved nothing;
removing a bounds check from a hot loop would. That is where the next optimization work should look.

---

## Round 17 — AX-011: codes that are a closed set, not a string prefix

The acceptance criterion is "every diagnostic has a code". The obvious implementation is to visit all
465 `Diagnostic::new(...)` sites and write the code into each message. I did not do that, for two
reasons:

1. **It makes the taxonomy everybody's business.** Every future `Err(...)` re-decides which code
   applies, and nothing notices when two sites disagree. The mapping belongs in one place.
2. **It conflates "the code" with "the text".** If the code lives inside the message string, then
   rewording a message changes the code, which is the one thing a code must not do.

So `src/diagnose.rs` holds a single ordered table: message fragment → code, specific rules before
general ones (`internal error … slot` before anything mentioning `expects`). `Diagnostic::new`
classifies. The message stays the precise, human-facing description; the code becomes a small closed
set (37 codes) that tooling can switch on.

The catch with a hand-written table is drift, and the answer is a test that reads the compiler's own
source: `tests/error_codes.rs` extracts every diagnostic literal (handling multi-line strings, `r#"…"#`,
and `format!` templates) and fails if any does not classify. It passes on all 464 literals today, and
adding an uncoded diagnostic now turns CI red. That test is the difference between "we coded the errors
once" and "no error can ship uncoded".

Two smaller decisions worth recording:

* **`E09xx` means "we broke".** Internal invariants get their own range and an `internal: true` flag in
  JSON, so a report is never ambiguous about whose fault it is. That flag matters because the alternative
  — reporting a compiler bug as a type error — sends users debugging code that is correct.
* **The output is rustc-shaped.** `error[E0402]: …` with a span and a caret. I chose that over inventing
  a format because every editor and CI log parser already understands it, and because it makes the code
  the most prominent token on the line, which is the whole point of having codes.

`docs/ERROR_CODES.md` is generated from `archx --explain`, with a drift gate, for the same reason the
benchmark table and the limitations list are generated: a document that restates behaviour will
eventually describe a compiler that no longer exists.

---

## Round 18 — AX-002: the audit that matters is "is this claim true?", not "does it pass?"

AX-002's remaining item was an opt-out (`wrapping_*`), which is the pleasant half: hashing, PRNGs and
checksums genuinely mean modular arithmetic and previously had no legal way to say so. The
implementation is small, and three decisions make it an opt-out rather than a hole in the guarantee:
native-only (a `compat` module promises arbitrary-precision `int`, where wrapping is simply a wrong
answer, so it is `E0802` there rather than a silent yes), recorded in the module flags so the artifact
admits what it did, and *local* — only the operations you wrap can wrap.

The unpleasant half was the acceptance clause I had been treating as already satisfied: **"no `add nsw`
without a proof"**. I re-read every `nsw` in the backend to check it against that sentence rather than
against the tests, and that found three defects, two of which no test could have caught because
undefined behaviour is invisible until an optimiser decides to use it:

1. `int / int` computed `|x|` by negating to choose between the fast and corrected float paths.
   `sub nsw i64 0, x` is **poison** when `x == i64::MIN` — so LLVM may conclude the branch that reads
   it is unreachable and delete the correction term for exactly the operand most in need of it. The
   output was correct on this LLVM release, which is precisely why a test would not have found it.
   Replaced with a total sign-split comparison that never forms a negation.
2. `hex`/`oct`/`bin` did the same unconditional negating on a user value; now a plain `sub`, whose bit
   pattern *is* the unsigned magnitude the digit loop consumes.
3. Removing the `nuw nsw` from the list-copy and search counters was free: those counters are bounded
   by a length that was already checked, so the attributes bought nothing and only added claims.

Verifying (2) surfaced a genuine, user-visible bug that had been shipping: the digit loop selected a
letter when the **base** was 16 instead of when the **digit** was ≥ 10, so `hex(1)` printed `0xX` and
`hex(16)` printed `0xXW`. Every small value that was not already a letter came out wrong. The
conformance harness had not caught it because every probe value I happened to write (`255`, `4095`,
`0xff`) was already in the letters-adjacent range — a reminder that a differential harness only tests
the values you think to write. The corpus now starts at zero and includes `i64::MIN`/`MAX`, negatives,
and the `:x`/`:X`/`:o`/`:b` format specs.

The lesson I want to keep: **an audit has to be phrased as a question about the artifact, not about the
test suite.** "Do the tests pass?" would have passed. "Is every claim in this IR true?" found three
bugs, one of them visible to users.

## Round 19 — AX-016: a table is only useful if something is forced through it

The tempting version of this work order is to write `DialectRules` as a struct full of fields, have
codegen read the fields, and declare victory. I did something narrower and, I think, more useful:
treat the matrix as **data** (`ROWS`) and make `value(rule, dialect)` the only accessor, then
*hierarchically reduce* the existing checks to reads of it. `Dialect::bool_words`, `container_repr` and
the `wrapping_*` gate are now one line each, and no backend code compares the dialect enum any more.

The part I want to record is the honesty problem I hit. My first pass listed eight rules and marked all
eight `enforced`. Four of them were not: `str` indexes by byte today, `1 + 1.5` is rejected rather than
widened, `7 / 2` is `3.5`, and a runtime failure traps instead of raising. None of that is a secret —
it is in `LIMITATIONS.md` — but a *matrix* that says `enforced` on those rows would be a new lie, and a
generated document cannot be corrected by editing it. So the row carries its own status, the docs print
`planned`, and a test asserts the specific rows that must remain `planned` cannot silently flip.

That also settled the "shared rule" question. `int overflow` and `int division` have the *same* value in
both contracts, so they are not divergences — but they are the two questions a reader actually asks
("does `int` overflow under compat?"). Keeping them with a test that asserts their values still coincide
means a future divergence is a one-cell change, and it keeps `6 of 8 rules differ` a generated number
rather than a claim.

`render_matrix` iterates `all()` and `is_enforced()` rather than the raw rows, which is the detail that
keeps the printed order and the table from drifting apart — and it is what makes both functions used,
so `deny(dead_code)` cannot be satisfied by an unused helper.

## Round 20 — AX-017: a gate that cannot be green by doing nothing

The work order asks for `archx check --against-python` and says CI must fail on any diff. Written
naively, three of those words are traps, and each one produces a gate that passes without checking
anything:

1. **"all 94 probes pass"** — but 40 of the probes are *documented* gaps marked `xfail`. A gate that
   demands every probe match is red forever and gets deleted within a week. So the check reads the same
   `# conformance: xfail <reason>` marker the harness reads, and — the part that matters — a marker that
   *starts* matching is a **failure** (`stale xfail`), because the only thing worse than an unfixed gap
   is a list of gaps that lies about itself.
2. **"compare with CPython"** — but a compat module *traps* where CPython raises; that is the documented
   `runtime failure` row. Comparing exit codes or stderr would make the tool unusable on the programs
   people actually write, so only stdout is judged, and the exit code is still printed so nothing is
   hidden. Judging less is what makes judging reliably possible.
3. **"CI fails on any diff"** — a runner without `python3`, or a file that is not Python at all (a native
   module with `with region:`), must not look like agreement. Exit 2, and `<skipped/>` in the JUnit
   report, so "nothing ran" and "everything agreed" are distinguishable by a machine.

The interesting design question was *where the reference answer comes from*. I could have shelled out
to the harness, but then the tool would only work inside this repository. Instead the compiler reads the
file itself: the fact that a probe is one file for both languages is the whole trick, so the gate is a
first-class feature rather than a test fixture.

Two details I want to keep. **The attributed rule is a hint, and it is narrow on purpose**: `attribute`
has to match a concrete shape (`True`→`true`, quotes added inside a container, a trapped overflow, a
truncated quotient) before it names anything. A mismatch that fits no shape is reported as a conformance
bug, because a wrong explanation is worse than none — the user stops looking. And **the compiler under
test is `current_exe()`**, so the gate can never verify a different build than the one invoked.

Finally the numbers: the gate over `tests/conformance` reports *exactly* what the harness reports —
65 matched, 40 xfail, 0 diverged, 0 failed to compile. Two independent implementations of the same
question agreeing is the point; if they ever disagree, one of them is broken and now we hear about it.

## Round 21 — AX-018: a cost note without a rewrite is noise

The work order asks for tier annotation with fix-its, and names four constructs that must produce a
*specific, actionable* warning. "Actionable" is where this kind of tool normally dies: the temptation is
to emit `warning: this expression is slow` for everything dynamic, at which point nobody reads the
output. So each detector here is one concrete shape with one concrete rewrite, and if there is no
rewrite there is no note.

That rule produced the interesting decisions:

* **`if xs:` is not "slow because collections are slow"** — it is a *length load per evaluation*. The
  fix is `if len(xs) != 0:`, and the better fix is to hoist `len` out of the loop. Naming the actual
  operation is what makes the note teach something.
* **`[1, 'a']` is not a type error** — both contracts accept it. It costs a tag check on every read
  because it cannot be `[int]`. The honest fix is "one type per list", and the note has to say *why* a
  tuple is the alternative (position, not type, distinguishes the elements).
* **`2 ** 100` is a `static`-tier note, not a `heap` one.** This surprised me: the expensive thing is not
  allocation, it is that the result is provably out of `i64`, so the emitted chain either traps or (with
  a float seed) becomes an unfolded `llvm.pow`. Same tier as a plain `+`, entirely different problem.
  The tier is about representation; the note is about the specific trap.

I also wrote a test that no fix-it may contain "unchecked", "unsafe", "disable", or "skip the check".
The user's standing rule is that optimisation never trades a safety guarantee, and a *documented*
suggestion to do so is worse than a silent one — so the rule is enforced mechanically rather than by my
memory. Every fix here changes representation, which costs nothing in this language, instead of
changing checking, which costs everything.

Two smaller things worth keeping: the `dynamic` and `collection` sets come from the same syntactic
criterion the backend uses to pick `%ArchxAny`, so the report cannot disagree with what codegen does;
and the analysis runs the front end only, so `explain-perf` works on a file that does not build yet —
which is exactly when you want to know what it is going to cost.

## Round 22 — AX-013: a 400-site refactor with a 130-site diff

The backlog asks for `NodeOrigin { dialect, span }` on *every* `Stmt`/`Expr`, parser-tagged. The naive
reading is a rewrite of every node access in the compiler — about 350 `.span` reads plus ~130
construction sites — which is exactly the kind of diff that ages a branch badly. The lever that
collapsed it: **field access auto-derefs**. `Stmt` and `Expr` store `origin: NodeOrigin` and implement
`Deref<Target = NodeOrigin>`, so `expr.span` keeps resolving (through the deref) with zero edits at read
sites. Only *construction* sites had to change, and the compiler enumerates every one of them
(`E0560`/`E0061`), so the refactor was compiler-guided end to end — there is no such thing as a missed
site.

Two subtleties the borrow checker taught:

1. **`Deref` borrows the whole node.** Three parser sites read `x.span` *after* partially moving a field
   out of `x` (e.g. `match iter_expr.kind` moves the kind, then an arm reads the span). A direct field
   read is legal after a partial move; a deref is not. The fix is to write `iter_expr.origin.span`
   explicitly at exactly those three places — the exception that documents the rule.
2. **Closures capture.** A codegen closure that received `cg: &mut Self` as a parameter captured `self`
   immutably the moment my patch referenced `self.dialect` inside it; the answer is to use the
   parameter (`cg.dialect`), which is what the closure was for.

The snapshot test earns its keep differently from most golden tests: it parses the *same* source under
both dialects and asserts the spans are identical while every tag flips. That is the property the whole
item exists for — the tag records how the node was *parsed*, not where it happens to sit — and it will
become load-bearing when AX-015 starts synthesizing native wrapper bodies inside compat modules.

The sandbox lost its toolchain between sessions; it was rebuilt from an unusual source worth recording:
`static.rust-lang.org` is unreachable from here, but the **npm registry hosts real toolchain binaries**
(`@toolchain-bin/rustc-1.99.0-x86_64-unknown-linux-gnu` and its `cargo` / `rust-std` siblings), which
assemble into a standard prefix by copying each component's contents into one directory. clang is the
`ziglang` PyPI wheel's `zig cc`. Everything is under `.work/`, ignored by git.


## Round 23 — AX-020/021/015/022: dead helpers, a perf gate that must not cry wolf, the keyword split, and signed opt-outs

**AX-020 — dead helpers.** `dict.pop` had two codegen paths emitting `@archx_dict_erase_slot` and only one set `used_dict_erase`, so the helper flag and the emission drifted apart. The rule that came out of it: gate helper emission on `referenced_helpers.contains(...)` (what the IR actually references), never on a parallel flag — and run `ci/reproducibility.sh` before pushing codegen changes, because it caught what 121 tests missed.

**AX-021 — a perf gate must not cry wolf.** The gate rebuilds the previous commit's compiler in a scratch worktree and A/B-times both compilers' outputs, because wall-clock numbers are only comparable on one machine at one moment. First CI run failed on *identical* compilers: GitHub-hosted runners have steal-time spikes, and at a ~35 ms program scale whole-millisecond truncation alone invents +2.9% "regressions". Fixes: microsecond accumulation (`date +%s%N / 1000`, format only at report time), best-of-25 interleaved pairs (best-of converges on the noise-free runtime), and a confirmation re-run before failing — a real regression reproduces, a spike does not.

**AX-015 — the keyword split is a per-function ABI, not a per-keyword behavior.** `def`/`fn`/`pub fn` now carry `FuncAbi` through the AST, but the ABI follows the *module dialect*: the AX-016 matrix holds no function-definition row, and a matrix row whose cells agree fails its own invariant, so there is no sanctioned per-keyword behavioral split. The divergence-matrix discipline beat the tempting `def`-in-native-is-an-error reading: native `def` sources (benchmarks, tests) stay legal, and `pub fn` emits the same direct `fastcc` symbol as `fn` — no wrapper cost, verified on mutually recursive functions.

**AX-022 — safety opt-outs, researched before implemented (the new `docs/Rules.md` §3.3 rule).** Comparison (`docs/Research.json` → `safety_opt_outs_ax022`): Cython's `boundscheck=False`/`wraparound=False` are silent and record nothing; Rust's `get_unchecked` is per-expression `unsafe` and records nothing; C never checks and treats signed overflow as exploitable UB; LLVM poison (`getelementptr inbounds`, `add nsw`) is how a violated assumption becomes *silent* miscompilation. The chosen design is the safest of the options: the decorators (`@archx.boundscheck(False)`, `@archx.negative_index(False)`, `@archx.overflow(assume)`) are per-function, require a signed `@archx.unsafe("proof")` marker (`E0803` without it), are compat-rejected through the matrix (`E0802`, not a local `if`), keep every GEP non-inbounds and every assumed-arithmetic op free of `nsw` (a broken promise wraps; it is never poison), and are recorded twice — an `archx.safety_optouts` module flag in the IR and a `<output>.opt-outs.json` manifest next to the binary. Two boundaries were drawn deliberately: allocation-size arithmetic (`count * elem_size`) and the `abs(i64::MIN)` corner guard stay checked even under `overflow(assume)`, because an undersized allocation is a memory-safety bug, not a wrong integer; and dynamic *tuple* indexing keeps its trap through the switch's default label, which is free — the decorator removes only the redundant pre-switch compare.


## Round 24 — AX-024: one formatter, or the dialect split is fiction

**AX-024 — one formatter, or the dialect split is fiction.** `print(True)` was already compat-correct while `f"{True}"` printed `true` and `f"{xs}"` failed `E0402` outright — three call sites that were *supposed* to share semantics had drifted onto three code paths (print's streaming printf path, `emit_value_to_str`'s hardcoded bool arm, and no container arm at all). The fix keeps a single entry point (`emit_value_to_str`) fed by the dialect rule set (`bool_words()`, `container_repr()`), so a rule change cannot update one site and forget another. The implementation's sharp edge was LLVM dominance: building a string inside a hand-rolled loop means every `archx_str_concat` temp must be *dropped in the block that creates it* (`flush_stmt_temps_from` at the back edge), and a separator block that feeds two successors cannot own a temp at all — the `", "` is prepended in the element block behind a `select` on `i > 0` instead. CPython parity is proven, not asserted: conformance probe 106 byte-compares against `python3` (106 probes, 66 matching, 40 documented gaps).


## Round 25 — AX-025: eager materialization, and the bug the new feature exposed

**AX-025 — materialize eagerly, but prove the count.** Compat `range`/`enumerate` as values lower to pre-sized lists filled by a counter loop — the lazy `range` *object* is a future optimization, since the observable surface acceptance needs (`list(...)`, `sum(...)`, `len(...)`) is satisfied exactly. The trip count is CPython's `ceil(span/|step|)` written as `(span-1)/|step|+1` with an `i64`-wrap clamp, so an absurd range can waste memory (caught by the overflow-checked allocator) but can never under-allocate and overrun. Native keeps loops fused and rejects value use with `E0801` via a new matrix row — the divergence is a documented contract, not an accidental error message. The feature immediately paid for itself as an audit: `enumerate(['a','b'])` exposed that `ZipSrc` could not tell a `str` source from a `list[str]` source (`elem_ty == Str` for both), so `zip`/`enumerate` over string lists had been emitting invalid IR all along — fixed with an explicit `str_src` flag and pinned by probe 107's `zip(['a','b'], [1,2])` case.

## Round 26 — AX-026: four small features, two latent bugs they were hired to find

**`while...else` is one flag, reused.** The `for...else` machinery already knew the answer: a loop-else body runs iff the loop completed normally, so a flag slot initialized true and cleared by `break` decides at the exit edge. `gen_while_else` sets `pending_break_flag` only when the body can break (the zero-flag fast path means `while` without `break` pays nothing), and the parser routes both loop kinds through one `maybe_parse_loop_else`. **`del xs[i]` and slice assignment are header writes, and that forced an analysis change.** An element store (`xs[i] = v`) mutates the buffer and leaves the `%ArchxVec` header untouched, so immediate storage was always fine; `del` and splice change the *length*, so the root variable must have slot storage — the mutation walker now marks slice-assign/del-index roots, which is what puts them in slots at declaration. The splice itself is textbook CPython: normalize with the same `@archx_slice_bounds` the read path uses (one rule for both directions), grow through the checked realloc only when the source is longer than the replaced span (region-backed lists trap OOM — a bump allocation cannot reallocate), memmove the tail, clone the source elements in. Aliased sources (`xs[1:3] = xs[:2]`) are cloned before anything moves. **The probes caught what the plan could not.** `@archx_slice_bounds` returned start=0 for empty slices — harmless for reads (count is 0) but exactly wrong as an *insertion point*, so `xs[6:] = [10, 11]` prepended. And `find_global_assigns` only seeded module slots for `op: None`, so `global count` + `count += 1` first failed E0501, and once seeded, stored the bare RHS (`1`) because `gen_global_store` never received the operator. Both fixes are one-line ideas with long shadows: return the clamped start on the empty path, and thread the operator through to a load-op-store that mirrors the local augmented-assign path. Eight new conformance programs (108–115) match CPython byte for byte, and two long-standing xfails (020 `func_global`, 074 `dict_delete`) came off the list.

## Round 27 — AX-027: arbitrary precision is a narrowing-boundary feature

**AX-027 — compat `int` grows; everything else is a boundary.** The design decision that made this tractable was refusing to make the machine `int` any slower: `%ArchxBig = {i64 small, ptr heap}` is a tagged pair where a value that still fits i64 is *exactly* the pair `(value, null)` — no allocation, no refcount — and only three growth sites ever produce the heap form (`int ** int` past the i64 window, oversized literals, shifts past 63 bits). Everything else is a narrowing boundary with a trap, and the interesting work was enumerating them: Soa/str/array index, `range(...)` and `for` bounds, call arguments, `let`/`=` slots, `return`, `int()`, dict keys, float conversion (OverflowError-style, distinct message). CPython never narrows — `xs[2**70]` is just a list index there — so the trap at index/range boundaries is the one honest gap, documented rather than hidden.

**CPython's division is the spec, not an afterthought.** `(-7)//2 == -4` and `(-7)%3 == 2` because the quotient rounds toward negative infinity and the remainder takes the divisor's sign; the limb-level divmod corrects both in one adjacency step after the unsigned schoolbook division. The same routine serves the decimal printer (chunks of 10^18 fit a u64, so `to_str` is repeated divmod against a constant), which is why printing `2**100` costs no new algorithm.

**Boxing is where equality semantics live.** A small-form bigint boxes as tag 2 (int), so `d[2**3]` finds `d[8]` and `isinstance(2**40, int)` is true *by construction* — no special cases. Heap values take the new tag 8, which forced an audit of every runtime helper whose dispatch ends in "else it must be a set": drop/clone/promote/truthy/hash/eq/to_str/print/type_name each grew an explicit tag-8 arm *before* the fallthrough. The eq arm is two-sided (either side may be the big one) and the hash matches `int` for the shared range, which is what makes cross-numeric dict lookups deterministic.

**The hand-written IR keeps teaching the same lesson.** Every failure this round was a class already on record: SSA names must be unique per predecessor block (a per-block `%q1`/`%r1` pair with a phi), the second operand of `or i1` is not re-typed, and — the new entry — a name like `%iv` is global to the whole function, so a helper that defines `%iv` twice (the `any_hash` float fast path *and* the new bigint limb loop) is "multiple definition" no matter how far apart the blocks are. `cargo check` sees none of this; only clang reading the emitted IR does. The fix that prevents the class is the one applied: gate optional arms on `used_bigint` (so modules without bigints emit zero bigint IR) and re-run the full gate suite — which is exactly what caught both `or i1` typos, in tests whose sources never mention bigints.

## Round 28 — AX-040/std.time + AX-041/std.io: stdlib modules stay thin, runtimes stay platform-honest

**AX-040 (`std.time`).** The module is the same bundled-stdlib shape as sys/fs/math: `stdlib/time.archx.lang` is native Archx source whose `pub fn` wrappers call four compiler-emitted `__archx_time_*` intrinsics (`monotonic_ns`, `realtime_ns`, `sleep_ns`, `strftime`), with the pointer/OS work isolated in new `src/codegen/runtime_time.rs`. Platform decisions: POSIX uses `clock_gettime` (CLOCK_MONOTONIC is 1 on Linux but **6 on macOS**, CLOCK_REALTIME is 0 on both) and `nanosleep`; Windows uses `QueryPerformanceCounter`/`QueryPerformanceFrequency` for monotonic time, `GetSystemTimeAsFileTime` for wall time, and `Sleep` for sleep. The QPC conversion splits ticks into whole seconds and a remainder before scaling by 1e9 (never `ticks * 1e9`, which overflows i64 after ~922 s), and FILETIME subtracts the 1601→1970 epoch offset before multiplying by 100 (the raw value ×100 also overflows i64). No `i128` anywhere, since Windows lld-link does not pull compiler-rt builtins. `strftime` formats UTC via `gmtime`+`strftime` into a 256-byte stack buffer and builds the ArchxStr through `@archx_str_from_slice`; the heap-materialised format string is freed on every path. `runtime_py.rs` forces `used_str_from_slice`/`used_malloc`/`used_free`/`used_memcpy`/`used_oom_fail` for `std.time` because those helpers are referenced only by hand-emitted runtime IR, which the normal reference scan cannot see.

**AX-041 (`std.io`).** `stdlib/io.archx.lang` + new `src/codegen/runtime_io.rs` follow the same split. Stream handles are opaque nonzero `int`s (the C `FILE*` cast to int; 0 = invalid sentinel). POSIX loads the extern globals `@stdin`/`@stdout`/`@stderr`; Windows must not assume those symbols exist in UCRT — it gets each stream through `__acrt_iob_func(0|1|2)` and calls `_setmode(fd, _O_BINARY)`. The binary constant is `0x8000` (32768), **not** 16384 (`0x4000` is `_O_TEXT`, the opposite mode; that would have silently broken the 1 MiB byte-exact acceptance test on Windows). `fread`/`fwrite`/`fgetc`/`feof`/`setvbuf` (`_IOFBF = 0` portably) read/write explicit lengths, so embedded NULs and non-UTF-8 bytes survive; `read_line` mirrors `input()`'s loop but reads from an arbitrary `FILE*` and strips one trailing `\r`. `read_all` uses the same growing 64 KiB chunk loop as `read_text` and never calls `fseek`/`ftell` (pipes work). `@free` is forced for `std.io` explicitly because `read`/`read_all`/`read_line` free their temporary buffers and the sys/fs flag block did not list it.

**`print(file=...)` is module-local, not a std.io dependency.** The keyword already parses as `CallKw`; codegen accepts `file=` (type-checked as `int`) alongside `sep`/`end`, skips the stdout fast path, renders every argument through the existing `emit_value_to_str` (so dialect bool words and container reprs stay correct), and calls a private `@__archx_print_to_stream(i64 handle, %ArchxStr)` helper emitted on demand by `runtime_io.rs::emit_file_print_helper` (`fwrite` with the SSO/long split, no allocation). Because the helper is private in each user module, redirecting print to a `std.fs` open handle works without importing `std.io` and without a cross-object symbol; the normal no-`file` print path is untouched (protecting conformance and the AX-021 perf gate). A non-int `file` is E0402 (`diagnose.rs` gained the classification rule), and duplicate `file=` is E0403 through the existing "duplicate keyword argument" rule.

**Test placement and sizing.** Both features' 11 integration tests live in a new `tests/stdlib_io_time.rs` crate rather than growing the 227 KB `tests/cli.rs`; the helper pattern (native directive, temp project, compile-and-run) is mirrored locally. Runtime code for each new module lives in its own ~270–450 line file instead of bloating `runtime.rs`/`runtime_py.rs`, keeping the single-responsibility layout intact.

## Round 29 - AX-042/std.collections + std.string + std.json: pure-Archx modules, any-tier JSON

**Where the code lives.** All three modules are ordinary native-dialect Archx source embedded through `BUNDLED_STDLIB` in `src/resolve.rs`, so `from std.collections import bisect_left`, `from string import swapcase`, and bare `from json import loads` resolve with no runtime flags or new LLVM IR. This also kept the compiler surface small: the only new primitives needed (committed in d9614b4) were `dict.items()` and the dialect-aware `str.isdigit/isalpha/isalnum/isspace/isupper/islower` classifiers with Unicode tables generated from CPython by `tools/gen_unicode_props.py`.

**Value semantics shaped the API.** Archx passes lists and class values by value, so in-place mutation inside a function is invisible to the caller. `std.collections` therefore returns new values: `bisect_insort_left/right`, `heappush`, `heapify`, `heappushpop`, and `heapreplace` return the updated list (or `(elem, heap)` where CPython returns an element plus the mutated heap), while `Deque(capacity)` is a class whose methods mutate a local instance, matching `collections.deque(maxlen=capacity)` eviction on full pushes. The string helpers are deliberately documented as native byte-string operations (ASCII predicates, word/line splitting, padding, prefix/suffix/truncation, frequency map); compat Unicode semantics live in the str classifier primitives where the dialect is known at codegen time.

**JSON in Archx itself.** `stdlib/json.archx.lang` is a recursive-descent parser and serializer over the `any` tier: JSON values map to `None`/`bool`/`int`/`float`/`str`/`list[any]`/`dict[str, any]` with insertion-ordered objects, so mixed arrays and objects need no tagged wrapper type. The parser validates the strict grammar (leading zeros, bare fractions/exponents, raw control chars, bad escapes, trailing data), combines UTF-16 surrogate escapes into UTF-8 bytes manually (native `chr` is byte-valued), passes raw UTF-8 bytes through, accepts Python's `NaN`/`Infinity`/`-Infinity`, and uses last-key-wins on duplicate names. Since native has no exceptions, `loads` traps with an assert on malformed input while `try_loads` returns `(ok, value)` and `is_valid` never traps. `dumps` mirrors CPython's default formatting (`, `/`: ` separators, ASCII `\uXXXX` escapes including surrogate pairs, short escapes, 127 escaped as `\u007f`, shortest-round-trip float printing) after an early Infinity bug was caught by the oracle: comparing a finite float against `1e308` misclassified values above `1e308` as Infinity, so infinity is now detected by `v - v` being NaN; `dumps_pretty(value, indent)` produces the indented layout.

**Verification.** A 31-document CPython oracle corpus (nested values, unicode keys/strings, escape forms, float edges, duplicate keys, whitespace, NaN/Infinity, and 20 malformed inputs) showed zero mismatches in parsed equality and dumped text; seven integration tests in `tests/stdlib_collections_string_json.rs` pin the collections/deque/string/bare-alias/JSON surfaces. README count moved to 278 (108 unit + 165 CLI + 1 conformance + 4 diagnostics) and the tracker regenerated (41/128 done).

## Round 30 - AX-043/package manager: deterministic lockfiles, vendored trees, offline builds

**The design is the offline split, not a registry client.** Archx has zero external crates and its builds must be reproducible without a network, so `src/registry.rs` is deliberately a local-only package manager: a registry is a directory tree (`<registry>/<name>/<version>/archx.toml`), `archx add` resolves the dependency graph, copies selected packages into `vendor/<name>/<version>/`, and writes a deterministic `archx.lock` with a SHA-256 checksum of each vendored tree. `archx build` never reads the registry: `prepare_build` validates the lockfile against `archx.toml`, hashes every vendored tree, and hands the vendored package roots to the module resolver. `--offline` is therefore an explicit assertion of a contract that already held.

**Semver and resolution are pure Rust, written from the spec.** `Version` implements SemVer 2.0 precedence (numeric core, prerelease identifiers compared numerically only when both sides are numeric, release outranks prerelease), and `Requirement` accepts exact, caret, tilde, wildcard and comma-separated comparator sets. Resolution repeatedly intersects the constraints on a package, picks the highest version that satisfies them, walks transitive dependencies, and distinguishes the failure modes with dedicated codes: `E0209` missing package, `E0210` bad requirement/name, `E0211` conflict, `E0212` cycle. The lockfile parser is hand-rolled and strict (unknown keys and unsupported versions are `E0213`), so a typo in `archx.lock` cannot silently drop a package.

**Two bugs surfaced while wiring the gates.** `Code::group()` classified manifest codes by looking only at the last digit (`E0210`-`E0214` landed under "Lexing" because their final digit was below `5`), fixed to compare the full code string against `E0205`. And `tools/gen_error_codes.py` rendered from the last-built binary, so a source change without a rebuild made the docs test disagree with the fresh test binary; rebuilding before regenerating closed the loop.

**Tests live in their own crate.** `tests/package.rs` adds 10 end-to-end tests covering highest-compatible selection, idempotent re-adds, transitive deps that do not pollute the root manifest, an offline build and run after deleting the registry, cross-package imports through a vendored transitive, tampered and missing vendor trees (`E0214`), missing and stale lockfiles (`E0213`), missing packages (`E0209`), invalid requirements and names (`E0210`), version conflicts (`E0211`), cycles (`E0212`) and `archx add` without a manifest (`E0008`). README count moved to 293 (113 unit + 175 CLI + 1 conformance + 4 diagnostics); the tracker and `docs/ERROR_CODES.md` were regenerated.

## Round 31 - AX-044/C FFI: extern "C", opaque ptr/cstr, ownership and C-ABI struct lowering

**Declarations are a separate AST node, not a bodyless function.** `Program.externs: Vec<ExternDecl>` keeps `extern "C" fn` out of the function/method tables so no pass can mistake it for something with a body. The parser accepts decorators before `extern "C" fn name(params) -> type`, requires an `@archx.unsafe("reason")` proof (`E0803`), rejects the construct and the new `ptr`/`cstr` type spellings in compat with `E0802`, and allows a trailing `@owned`/`@borrowed` only on `cstr`/`ptr` parameters. `Type::Ptr` and `Type::CStr` join the primitive type set; `i32`/`i64` are accepted in type position as spellings of the machine `int` so the backlog example `extern "C" fn puts(s: cstr) -> i32` parses.

**The IR-level C ABI is target-dependent for structs.** That was the one real surprise: emitting `%ArchxStruct_Point` directly as the argument type works on no platform reliably. An IR oracle on clang showed x86-64 SysV passes a two-`i64` struct as two `i64` arguments and returns it as `{ i64, i64 }`, Windows x64 passes every struct larger than 8 bytes as a plain pointer and returns it through `sret`, and AArch64 passes up to two eightbytes as `[N x i64]`. `src/codegen/ffi.rs` therefore reproduces clang's front-end coercion per host (`SysVx64`, `MsX64`, `Aapcs64`) for flat all-`int` structs (C `int64_t` fields) and rejects anything else with `E0301` instead of miscompiling it. On x86-64 Linux a two-field struct is extracted field-by-field and returned as a literal struct; larger structs use `byval`/`sret`; on Windows the extra pointer argument is materialized in an entry-block alloca. The same module maps scalars (`int` -> `i32` with trunc/sext, `float` -> `double`, `bool` -> `i1 zeroext`, `ptr`/`cstr` -> `ptr`), emits default-convention calls (never `fastcc`), and lowers calls through the same signature table as Archx functions.

**String conversion lives on demand in its own module.** `@archx_cstr_from_str` reconstructs the exact bytes from either SSO layout (two overlapping stores into a 12-byte scratch) or the tagged long pointer, allocates `len + 1` bytes through `malloc`, copies with `memcpy`, and appends the NUL terminator; embedded NUL bytes are preserved in the buffer. A borrowed conversion is freed immediately after the C call, while `@owned` transfers the buffer. `@archx_str_from_cstr` reads `strlen` and calls the existing `@archx_str_from_slice`, so the result is a normal owned `ArchxStr` that drops through the usual path; a null pointer calls a dedicated panic helper (exit 101) rather than crashing. Two flags (`used_cstr_from_str`, `used_str_from_cstr`) feed `finalize_runtime_flags`, which forces `malloc`/`free`/`memcpy`/`oom_fail`/`str_from_slice` declares and defines without duplicating any the stdlib runtime modules already emit.

**Verification.** `tests/ffi.rs` adds 6 integration tests: a direct libc `puts` call; a compiled C helper linked against emitted IR covering one-, two- and three-field struct arguments and returns (`i64`/register/`sret` paths), `i64 -> i32` truncation and sign extension, `int -> double`, `_Bool`, opaque `ptr`, borrowed and `@owned` `cstr`, `str(cstr)` including null panic and lengths 0/5/12/13/33, and a missing-library vs present-library manifest `libs` link test; the struct/conversion test also runs under ASan when the host clang ships an ASan runtime (the local zig wrapper has none, so the test probes and skips there; Linux CI runs it). Parser/codegen diagnostics are pinned for `E0301`/`E0802`/`E0803`/`E0505` and a manifest unit test covers `libs` validation. README count moved to 300 (114 unit + 181 CLI + 1 conformance + 4 diagnostics). Honest scope note: struct-by-value FFI covers flat all-`int` structs on the three x86-64/arm64 host ABIs and uses `cfg!` rather than an explicit target triple; parameterizing it by `--target` lands with AX-046, and `i32`/`i64` currently share the machine `int` spelling (C 32-bit at the extern boundary).

**Pre-existing defects surfaced while re-running the broader suites.** Three AX-042 tasks had been marked done without a full re-run: the guarded `%ArchxAny` float comparison used LLVM's ordered `one` predicate for `!=`, so `nan != nan` on an `any` value printed `false` (fixed to unordered-or-not-equal `une`, pinned by the existing stdlib JSON test); the AX-029 CLI test still expected the retired E0208 dependency placeholder instead of the AX-043 lockfile requirement (`E0213`), now updated to a real manifest+target fixture; and three conformance probes (`058-str_isalpha`, `073-dict_items`, `094-mod_json`) still carried stale `xfail` markers for features that already worked, so their markers were removed and `docs/LIMITATIONS.md` regenerated.

## Round 32 - AX-045/library outputs: crate types, C-ABI wrappers, symbol maps and `.axlib`

**One crate-type switch, three artifact builders.** `--crate-type=bin|lib|staticlib|cdylib` is parsed into a small `library::CrateType`; `bin` keeps the existing executable pipeline, `staticlib` stages the module objects into an ar archive, `cdylib` links them with a shared-library link, and `lib` writes an `.axlib` ar archive carrying each module's object, its `.axi` interface, a deterministic `manifest.json` and `symbols.json`. Default output names follow the crate type (`lib<stem>.axlib`, `lib<stem>.a`/`<stem>.lib`, `lib<stem>.so`/`.dylib`/`<stem>.dll`). Library crates reject top-level script statements, a `main` function and script dependencies with `E0304` (there is no process entry point to run them), and `--lto`/`--run` are `bin`-only. Every Archx-internal symbol in a library module is emitted `hidden` so the final archive/shared library exposes no accidental API.

**Wrappers are the inverse of the AX-044 boundary.** `src/codegen/library_exports.rs` plans the export table from the root module's non-generic `pub fn`s. A function whose signature passes the same C-ABI check as `extern "C"` gets a wrapper named `archx_export_<module>_<name>` that converts C scalars to the Archx `fastcc` representation, reconstructs/receives structs with the same target ABI lowering (SysV `i64`/`{i64,i64}` registers, Windows pointer/`sret`, AArch64 `[N x i64]`/`sret`), calls the mangled Archx symbol and converts the result back. Everything else is still exported to Archx consumers, and listed in `<stem>.symbols.json` with `"abi": "archx"`, `"c_symbol": null` and the reason (e.g. `str` parameter). On Windows `cdylib` wrappers carry `dllexport`; on ELF/Mach-O `link_shared` writes a temporary version script or exported-symbols list restricting dynamic exports to the wrapper symbols. Symbol-map JSON uses the crate's existing hand-rolled escaper, not a serializer dependency.

**Archives are staged deterministically.** `src/archive.rs` finds `ARCHX_AR`, `llvm-ar` or `ar` (plus LLVM's Windows install directory), stages members under deterministic names in a private temp directory (so archive layout never depends on cache hashes or temp paths), and runs `ar rcsD` first (zero timestamps) with an `rcs` fallback; a missing tool is an `E0007` with an `ARCHX_AR` hint. `.axlib` member names are sanitized module identifiers (`pkg.util` -> `pkg_util`), `manifest.json` maps them back to dotted module names, and the interface bytes are exactly `interface::render_interface` output. Alongside the library the driver writes `<stem>.symbols.json`; for `staticlib`/`cdylib` the symbol map is the only extra artifact.

**Cross-language acceptance in both directions.** `tests/libraries.rs` adds 6 integration tests: an Archx `staticlib` (with `int`, `float`, `bool`, and two-field struct argument/return wrappers) compiled and called by a C program; a `cdylib` built and dynamically loaded/called from C (`LoadLibraryA` on Windows, `dlopen` elsewhere); a `lib` crate over an import graph whose `.axlib` is parsed member-by-member to verify objects and both `.axi` interfaces; a C static library linked into an Archx program through manifest `libs` + new `lib_dirs`; diagnostics/default naming (`E0001` bad crate type/LTO/run, `E0304` library top-level/`main`, wrapper IR); and default artifact naming. `staticlib` output was also checked in a 3-field `sret` struct-return scenario. Manifest `[package] lib_dirs` is validated (`E0207`) and resolves relative paths against the project root before `-L<dir>`. README count moved to 306 (114 unit + 187 CLI + 1 conformance + 4 diagnostics); CI cross-platform validation is pending (the local host is Windows x64 with the zig clang wrapper, so the ELF/Mach-O export-list paths are reasoned from clang/ld behavior rather than executed here).

## Round 33 - AX-046/cross-compilation: target abstraction, target-selected runtime IR, zig CI matrix

**The host cfg! checks were a latent cross-compilation bug.** `runtime_sys`, `runtime_fs`, `runtime_io`, `runtime_time` and `ffi` selected platform IR and struct ABIs with `cfg!(target_os = "windows" / "macos")` / `cfg!(target_arch = ...)`, which is the machine that built the compiler, not the requested output. `src/target.rs` now defines `Target { arch: X86_64|Aarch64, os: Linux|Windows|Macos }` with the four backlog spellings, common full-triple aliases, canonical names, `archx target list` metadata, and `clang_target_args(target, sysroot)`; `GraphImports.target`/`Codegen.target` thread the selection through every emission point. `std.sys` platform bytes and env calls, `std.fs` errno/getcwd/dirent/Windows stub, `std.io` CRT stream accessors vs extern globals, `std.time` Win32 clocks vs POSIX clock ids, and `ffi`'s `struct_abi_for` (SysV x64, Windows x64, AArch64 AAPCS) all read `self.target`. `--target`/`--target=` and `--sysroot`/`--sysroot=` are accepted on the single-file driver and `archx build`; the host target deliberately omits `--target` so native Windows still uses the MSVC CRT, while non-host targets pass the canonical clang triple everywhere (compile, bitcode, static/shared link, executable link). Cross targets get their own object-cache suffix so a Windows/Linux/AArch64 object can never be reused as a host object.

**Artifacts and C ABIs follow the target.** Default names (`app.exe` for Windows, `.lib`/`.a`/`.dll`/`.so`/`.dylib`/`.axlib`) and `dllexport` wrapper emission use `Target`, not `cfg!`; library export wrappers and `extern "C"` calls both use target struct coercion. On Windows x64, a `Point` extern takes `ptr` and a returned `Point` uses `sret`; on x86-64 SysV it is two `i64` arguments and `{ i64, i64 }` return; on AArch64 it is `[2 x i64]`. The new tests assert these declarations/wrappers per target from `--emit-ir` alone (no cross toolchain needed), and assert platform runtime IR selection by lowering files named `std.fs.archx.lang`/`std.io.archx.lang`/`std.sys.archx.lang`/`std.time.archx.lang` for each target.

**Cross-compiling in CI.** Zig bundles glibc/macOS/Windows libc+linker support and is available as a PyPI wheel, so the new `cross-targets` CI job installs `ziglang`, wraps `zig cc` in a tiny shell script for `ARCHX_CC`, and builds a real executable that imports `std.sys`, `std.fs`, `std.io` and `std.time` for each of `x86_64-linux`, `aarch64-linux`, `x86_64-windows` and `arm64-macos`. The job verifies each artifact's header with Python (`ELF` e_machine 62/183, `MZ`+`PE`+AMD64, Mach-O `0xfeedfacf`+arm64) and runs the host x86_64-linux binary. Locally on Windows x64 with the zig wrapper, all four full executables and all four staticlibs built, and `tests/targets.rs` adds 4 integration tests (target list/diagnostics, per-target C-ABI IR and `dllexport`, per-target runtime IR, cross staticlib object magic). README count moved to 310 (114 unit + 191 CLI + 1 conformance + 4 diagnostics); the ELF/Mach-O link/export-list paths were compiled with zig locally but not executed, and the new CI job is the remaining cross-platform runtime check.

## Round 34 - Audit follow-up + AX-048 native `Result[T, E]` and `?` (plus AX-047 exception frontend)

**Research first, options enumerated per work order.** Two research threads ran before implementation. For AX-048 the comparison was against Rust `Result`/`?` (unboxed enum + Try operator), C sentinel/errno returns, and Python exceptions. Options considered were (a) a built-in `Type::Result` with a compact `{ i1, [N x i64] }` tagged union and direct CFG `?`, (b) extending generic enums and desugaring `Result` to the existing `%ArchxEnum_*` layout, (c) a struct holding both arms, (d) heap/`any`-boxed results, (e) `?` rewritten to `match` in the AST, and (f) a `Try`/`From` trait protocol. (a) won on safety (active-arm-only drop/clone, deterministic cleanup, explicit moves/clones), speed (zero heap for scalars/SSO, no dynamic tag or dispatch), and fit with the existing enum/optional machinery and monomorphizer; (b)-(f) either broke layout promises, expanded scope to generic enums before they exist, or hid ownership/temp-hoisting hazards. For AX-047 the exception research compared LLVM `invoke`/`landingpad` (C++/custom personality), `setjmp`/`longjmp`, and explicit propagation. `invoke`/`landingpad` was rejected for four-target portability (Itanium vs SEH/MSVC, unwind libraries, existing `nounwind` helpers, partial SSA temp cleanup still needed); `setjmp`/`longjmp` was rejected because it skips RAII/finally, cannot let `finally` override return/break/continue/raise without a resumable custom unwinder, and LLVM at `-O2` legally treats allocas modified after `setjmp` as indeterminate (confirmed with a probe); a `thread_local` pending-exception slot with unchanged `fastcc` signatures and ordinary CFG cleanup was chosen and is the next implementation step.

**`Result[T, E]` is a dedicated type, not a generic enum.** `Type::Result { ok, err }` joins `ast::Type`; `TokenKind::Question` and postfix parsing produce `ExprKind::Try`; `parser/typ.rs` parses `Result[T, E]` with mandatory two type arguments and rejects `None`/`void` arms (native-only, `E0802` in compat); `Ok`/`Err`/`Result.Ok`/`Result.Err` and explicit `Ok[T, E](v)` lower in `src/codegen/result.rs`. Layout is `%ArchxResult_R_<ok>_<err> = type { i1, [N x i64] }` with `N = max(words(ok), words(err))`, tag `true` = `Ok` / `false` = `Err`, payload at field 1 (offset 8, align 8). Result layouts are pre-registered from signatures/structs/enums/constants and emitted deterministically before functions. Active-arm-only `nounwind` drop/clone helpers are generated per concrete instantiation (`@archx_result_drop_<key>`, `@archx_result_clone_<key>`); `type_needs_drop`, `emit_drop_value`, `emit_clone_value`, `emit_promote_to_heap`, vector element sizing, struct/tuple/optional recursion all handle Result.

**`?` is ordinary CFG, never unwinding.** `gen_try_expr` requires the enclosing function's `current_ret` to be `Result[_, E]` with the exact same error type as the operand (`E0402` mismatch, `E0404` non-Result). It stores the operand in an alloca, branches on the `i1` tag, and on `Err` loads the error payload, moves it if the operand was a claimed temporary or clones it if borrowed, promotes it out of an active region, runs `flush_stmt_temps` + `emit_func_exit_cleanup`, then emits a normal `ret <Result>`. On `Ok` it yields the success payload with a tracked `TempDrop` (move for claimed temps, clone for borrowed variables). There is no `invoke`, `landingpad`, `resume`, `personality`, or `uwtable`. Pattern matching reuses `Pattern::EnumVariant` for `Ok`/`Err` and `Result.Ok`/`Result.Err` (bare `Ok`/`Err` patterns map to `Result` in the parser), with compile-time exhaustiveness requiring both arms with irrefutable payloads (`E0703`). Generics substitute/unify through Result and recurse into `?`; `Result` is explicitly rejected for printing/formatting, `==`, `any` boxing, dict/set keys and C ABI boundaries with coded diagnostics.

**Verification.** `tests/result.rs` adds 7 integration tests: `std.fs` missing-file recovery plus existing-file read matching the expected output with no panic; owned string payloads across `?` in temporaries, borrowed parameters/local Results, explicit constructors and `Result.Ok`/`Result.Err` matching; generic `Result[T, str]` functions plus `E0703` non-exhaustive match; 12 coded diagnostic cases (`E0402`/`E0404`/`E0403`/`E0401`/`E0802`/`E0301`); scalar compact-layout/no-unwind/no-`%ArchxAny`/no-malloc IR assertions and string drop/clone tag-branch helper assertions; region error payload promotion; and an ASan/LSan stress program run when the host clang provides the sanitizer runtime (the local zig wrapper lacks ASan, so it skips honestly locally while Linux CI runs it). `parser/mod.rs` adds one unit test for Result/`?` parsing and the compat-only exception frontend gate. Full suites re-run: 115 unit, 4 error-code tests, 7 result tests, conformance 87/120 (33 documented xfail) all pass; README count updated to 318 (115 unit + 198 CLI + 1 conformance + 4 diagnostics); tracker regenerated with AX-048 done (46/128).

**AX-047 frontend groundwork.** Tokens `try`/`except`/`finally`/`raise`, `StmtKind::Try`/`Raise`, `ExceptHandler`, parser clauses (`except T as e`, tuple exception types, `else`, `finally`, bare/typed `raise`), native-dialect `E0801` rejection (compat-only) and all exhaustive walkers were added in this change; codegen lowering for these statements is still a coded placeholder until AX-047's explicit pending-exception runtime and cleanup lowering land next, so compatibility and native trap behavior are unchanged until then.

## Round 35 - AX-047 compat exceptions: explicit pending-slot CFG, completion-record finally, and safety-first cleanup

**Research first, many options compared.** Five parallel research tracks inspected the compiler and compared LLVM Itanium `invoke`/`landingpad`, Windows SEH/funclets, `setjmp`/`longjmp`, Rust-style panic/unwind, hidden result/context ABI, and explicit propagation. `invoke`/`landingpad` is zero-cost on Unix but needs C++/unwind personality/runtime support, changes every call to `invoke`, is incompatible with Windows MSVC funclets, and would require auditing every hand-written `nounwind` helper and converting all drops into landing pads. SEH is Windows-only and the MSVC/MinGW split adds a second backend. `longjmp` skips RAII/finally, makes post-`setjmp` locals indeterminate under LLVM `-O2`, and cannot express finally override semantics without a shadow cleanup state machine anyway. A hidden per-function result ABI would change every compat signature, cross-module declaration, `.axi` interface, and C wrapper. The chosen design is the safe, portable middle: **explicit pending-exception propagation with ordinary CFG cleanup**. A shared `linkonce_odr` `@__archx_exc_pending`/`@__archx_exc_active` pair crosses separately compiled modules with unchanged `fastcc` signatures; every fallible call/failure checks the slot and branches through the same deterministic drops/region exits as normal exits. Safety (no unwinding over unknown frames, exactly-once RAII cleanup, heap exceptions independent of region rewinds) comes before speed (only fallible sites branch; predictable null test; native unchanged) and flexibility (hierarchy masks, typed catches, bare re-raise, finally override).

**Exception model and runtime.** `src/exceptions.rs` is the single source of truth for the hierarchy (BaseException/Exception/ArithmeticError/ZeroDivisionError/OverflowError/FloatingPointError/LookupError/IndexError/KeyError/ValueError/TypeError/AssertionError/RuntimeError/MemoryError/NameError/UnboundLocalError/OSError/ImportError/StopIteration/SystemExit/KeyboardInterrupt/GeneratorExit); ids fit in a u64 ancestor bitmask so `except T` matching is a bit test. `src/codegen/runtime_exc.rs` emits `%ArchxExc { kind, refs, %ArchxStr msg, ptr frames }`, refcounted clone/drop, prepended `%ArchxExcFrame { file, func, line }` nodes, class-name/mask helpers, an SSO/long-string stderr printer, and the uncaught `Traceback (most recent call last):` + `File "...", line N, in func` + `Class: message` printer that drops the exception and exits 1. Messages are cloned inside `archx_exc_new`, so callers keep normal temp-drop rules; `emit_raise_key_error`/parse/ord helpers snapshot and restore `stmt_temps` on branch-only error paths so success-path SSA remains dominated. Exception objects are process-heap and refcounted because region bumps can be rewound while an exception is in flight; C-ABI/native boundaries and `raise ... from`/chaining are documented gaps.

**`finally` is a completion-record state machine, not duplicated bodies.** Each `try...finally` allocates i32 act / ptr exc / ptr saved-active / typed return slots. Normal completion stores act=0; `return` evaluates the owned value once, promotes out of an active region, stores it in the frame's typed slot, sets act=1 and branches to the shared finally normal entry; `break`/`continue` set act=2/3 and defer clearing a `for...else` break flag until the transfer actually lands; exceptions enter the finally path by moving pending into the frame, saving the previous active pointer and publishing the caught exception for bare `raise`. The finally body runs in a scope whose cleanup drops its locals and restores the previous active pointer; its dispatch routes Normal/Return/Break/Continue/Exception outward, handing Return to the next enclosing finally or the function epilogue. A transfer inside a finally body overrides the frame: `emit_override_finally_frames` branches on act and drops the abandoned owned return value or exception, so `finally: return` suppresses an exception without leaking it and `finally: raise` replaces a pending return. Handler scopes save/restore active, own the caught exception ref plus an `e` clone, and cleanup them on every normal/early/exception exit. A `try` scope stays alive through its handlers/finally (so finally can read try-body locals) and is popped on merge or during final transfer.

**Runtime failures become Python exceptions only in compat.** Divisions/modulo by zero (int and float) raise ZeroDivisionError("division by zero"); list/string/tuple indexing and empty pop raise IndexError; missing dict keys (get/pop/del) and set.remove raise KeyError with Python repr (string keys quoted, int keys decimal); list.remove raises ValueError; int/float parse builds CPython's exact `...: 'x'` message via a runtime prefix/quote/concat helper; chr range, ord length (exact `ord() expected a character, but string of length N found`), range/slice zero step and empty split separator raise ValueError/TypeError; assert raises AssertionError (with or without message); raising a non-exception raises TypeError; `raise ValueError` without call constructs an empty exception. Native retains every exit-101 `archx runtime panic:` path, and the `RuntimeFailure` dialect-matrix row is now `enforced: true`. Compat runtime-helper variants for string code-point indexing, chr/ord, int/float parse, split/replace and slice bounds return safe zero values after setting pending; codegen inserts checks after helper/user/method/constructor/imported/module-init calls and after the converted operations. Some dynamic-`any` helper failures still trap and are documented.

**Bugs found while wiring it.** (1) `gen_raise` did not clear `stmt_temps` after a terminating raise, so temps created while building `KeyError("...")` leaked into later handler/else blocks as non-dominated SSA uses; clearing on terminating raise plus snapshot/restore for conditional error-message builders fixed clang's "Instruction does not dominate all uses". (2) The parser treated every statement starting with a string token as a docstring/no-op, silently dropping `"ab"[5]` and `"abc".split("")`; only a bare `ExprKind::Str` is now dropped. (3) A `finally` frame's slot zeroing helper was not actually writing allocas; every entry path initializes act/exc/active before use, so the dead helper was removed. (4) Bare except followed by another handler was initially over-rejected; validation now allows a bare handler last only. (5) Missing helper message globals (compat unicode helpers referencing `@.exc.msg.chrrange` when no exception runtime was emitted) was fixed by carrying the exception runtime when a raw compat helper variant needs it (and filtering the exception helpers themselves reference-driven to keep the AX-020 no-dead-define invariant). (6) The ASan/LSan stress program exposed a Windows heap-corruption crash (`0xC0000374`) when a function raised on a later loop iteration after earlier iterations had dropped an owned local: compact `try` scopes kept the `let` slot registered while a previous iteration's drop cleared nothing, so the handler/merge path dropped either an uninitialized or already-freed string/list pointer (and `DataPtr` SSA targets had the same stale-pointer hazard). Compat `let` slots are now zero-initialized at entry and clear to `zeroinitializer` after every drop; array/SoA `DataPtr` drops use a zero-initialized pointer slot that is nulled after `free`. The stress program now matches CPython and runs clean.

**Verification.** New `tests/exceptions.rs` adds 6 integration tests: 12 CPython differential programs (basic, hierarchy/tuple/bare, function propagation, int/float zero division, list/string/tuple indexes, dict key get/pop/del/int-key, parse/chr/ord/slice/split/assert values, finally on break/continue, finally returns/overrides, nested try/handler error, bare/active re-raise, loop-else cleanup), uncaught traceback frame/exit comparison to CPython, no-LLVM-EH/no-`setjmp` IR assertions, coded diagnostics, native exit-101 trap regression, and an ASan/LSan stress program when the runner clang ships ASan (skips honestly on the zig wrapper locally). `src/exceptions.rs` adds 2 hierarchy unit tests; parser validation covers unknown names, bare-except ordering, empty type tuples, `raise ... from`, and missing handler/finally. Conformance probes 082-087 were rewritten to catch and print errors and their xfails removed; probe 061-list_insert_remove also now passes after adding insert/remove to the mutating-method slot plan (fixing the list.remove ValueError path this feature exposes); full CLI suite: 144 passed + only the 3 pre-existing local LTO/linker `frexpf` failures (not exception-related). README count moved to 326 (117 unit + 204 CLI + 1 conformance + 4 diagnostics); tracker regenerated to 47/128; DIALECTS/LIMITATIONS/ERROR_CODES gates regenerated.

## Round 36 - Parallel agent round: AX-049 first-class functions, AX-064 I/O errors, AX-067 entry points, AX-069 numeric semantics

Four independent work orders were implemented concurrently in isolated git worktrees/branches from commit 541d05e, each required to first enumerate plausible approaches (including relevant LLVM capabilities), reject unsafe options, evaluate speed and flexibility of the remaining safe designs, and choose per dialect before implementing. All four branches were merged into the local main branch and re-verified together; nothing was pushed remotely.

**AX-049 - First-class function values and `Fn[...]`** (`4e987fd`, original branch commit `f746148`). Compared raw function pointers (no captures), stack capture environments (dangling on escape), executable trampolines (non-portable/W^X), LLVM EH/setjmp cleanup (conflicts with AX-047 explicit CFG), deep-copy environments, raw `{fn, env}` boxing in `any`, and the chosen representation: one pointer to a refcounted heap environment `{rc, typed_thunk, any_thunk, drop_fn, sig_id, captures...}` with an immortal static environment for named/captureless functions and typed/erased `fastcc` thunks. Native `Type::Fn { params, ret }` supports `Fn[[int, str], bool]`, `Fn[(int, str), bool]`, shorthand `Fn[int, bool]`, and `Fn[[], None]`; compat inferred static `Fn` uses the same unboxed pointer while dynamic `any` uses callable tag 9 with arity/type/signature guards. `extern "C"`, `main`, generic functions and bound methods are rejected as values. Captures copy by value into the env with deterministic clone/drop; old leading-capture/inline lambda paths remain fast paths for `key=`/`map`/`filter`. `apply(lambda x: x+1, 4)`, `map`/`filter` with function values, and `sorted(key=...)` match CPython; probes 116-118 added and 079 un-xfailed. Dedicated comparison/timings in `docs/AX049_FN_VALUES.md`; `tests/function_values.rs` adds 9 tests (IR/refcount/ownership, dynamic guards, clang -O1 stress, ASan when available).

**AX-064 - Portable `IoError` + Result-returning stdlib I/O** (`a276ec5`, branch `725ca2a`). Rejected replacing sentinel APIs (breaks existing callers), mapping errno in Archx source, duplicating `IoError` per module, adding public re-export syntax, and returning enum ABI directly from runtime helpers. Chosen: `std.fs` owns the single canonical `pub enum IoError` plus `error_from_errno`/`last_error`; shared `runtime_errno.rs` emits target-selected errno-kind switch tables (Linux, macOS, Windows UCRT) covering ENOENT/EACCES/EEXIST/EISDIR/ENOTDIR/ENOSPC/EPIPE/ENAMETOOLONG/EAGAIN/ETIMEDOUT/ENOTEMPTY and preserving unknown codes in `Other(code)`; native-only `try_* -> Result[T, IoError]` wrappers cover fallible `std.fs` operations, while `std.io` reuses the same mapping and adds `try_*` stream APIs with `ferror`/EOF distinction; legacy sentinel APIs stay unchanged for compatibility (including compat). Runtime errno propagation was corrected and a latent imported-signature bug (grafted enums staying `Type::Struct`) was fixed so `Result[T, IoError]`/`?` composes across modules. `tests/io_errors.rs` adds 7 tests (missing file returns `Err(NotFound)`, category mapping/fallback, whole-file/handle/dir I/O, streams, compat sentinels, IR + all four target seams); reference in `docs/IO_ERRORS.md`.

**AX-067 - `if __name__` / multi-file entry-point model** (`dc0229c`, branch `72e5da0`). Rejected runtime per-module globals, a new AST node, post-parse literal rewriting (unsafe), token substitution (unsafe), LLVM `@llvm.global_ctors` (linker/load-order and library-load hazards), and single merged modules. Chosen: parser carries module identity and `__name__` folds at compile time (`"__main__"` only for the root bin entry, canonical dotted name for imports, own module name for library roots); guards are statically folded/pruned for non-entry modules so imported modules never execute `__main__` blocks and guard-only dependencies synthesize no init symbol/call, while non-guard top-level statements still initialize once in topological order. Root vs dependency/library role is included in object-cache keys; `archx run <module>` supports source paths and dotted/plain module names under cwd/`<cwd>/src`, package-absolute imports, preserving existing `archx <file> --run`. Dedicated note in `docs/AX067_ENTRY_POINT.md`; 2 parser unit tests and 11 integration tests in `tests/entrypoint.rs`.

**AX-069 - Integer/float semantic spec and fixes** (`e9da44b`, branch `2fb617d`). Compared unsafe/incorrect integer and FP lowerings: direct `sdiv`/`srem` (wrong Python floor/mod), biased `udiv` (overflow), `f80`/`f128` or decimal `strtod` for true division (portability/double-rounding/speed), naive `floor(a/b)` float `//`/`%` (infinite divisor/underflow edges), naive `rint(x*10^n)/10^n` or fixed `%.17g` formatting, and all fast-math/reassoc/NaN assumptions (rejected; an IR test enforces absence). Chosen: guarded `sdiv`/`srem` with branchless sign correction; exact `int/int` true division via fast `<=2^53` path plus bitwise long division for large operands (measured ~3x slower only on huge operands); CPython `float_divmod` lowering in compat, plain IEEE/`frem` in native with documented deterministic differences; `llvm.pow.f64` with compat ZeroDivision/Overflow guards; decimal-exact `snprintf`/`strtod` rounding for `round`, pure-integer half-even negative digits, exact i64/float and allocation-free BigInt/float comparisons, binary-search shortest round-trip float formatting, correctly rounded bigint->double with overflow signal, plus bigint division/constant-fold fixes. `docs/SPEC.md` is the normative dialect spec; `tests/numeric_semantics.rs` adds 4 tests with 60+ CPython edge cases (pinned 171-line transcript), native deterministic transcript and 9 trap cases; probe 121 added.

**Verification after merging all four branches:** a new diagnostic classification rule was added in `src/diagnose.rs` for the 7 new function-value diagnostics reported by `error_codes::every_compiler_diagnostic_has_a_code`; all suites then passed: 119 unit, 235 CLI integration (including 9 `function_values`, 7 `io_errors`, 11 `entrypoint`, 4 `numeric_semantics`), 1 conformance (`124 probes, 99 match CPython, 25 documented xfails`), 4 diagnostics, plus result/exceptions/ffi/libraries/targets/package/stdlib suites. Full `tests/cli.rs` is 144 passed with only the 3 pre-existing local Windows Zig `lld-link` LTO/frexpf failures. README count updated to 359 (119 unit + 235 CLI + 1 conformance + 4 diagnostics); tracker 51/128; LIMITATIONS regenerated (25 gaps of 124 probes); all doc gates green. Known follow-ups: AX-050 full nested `def`/shared mutable closures, arbitrary builtins as first-class values, `IoError` re-export convenience, Windows `try_list_dir` stub, and numeric boundaries documented in `docs/SPEC.md` (bigint true-division/mixed last-ulp, int width, non-literal negative exponents, complex pow).

## Round 37 - Integrator audit #1: the dialect system was the best available design (2026-12-31)

**Question.** Was implementing compat/native as two compile-time contracts — mandatory versioned per-module directive, one divergence table (`src/dialect_rules.rs`, 14 rules), coded rejection (`E0801`/`E0802`) — the best way under the owner priorities (native: Safety > Speed > Flexibility; compat: Safety > Flexibility > Speed)? And does it work properly?

**Options compared.** Single dynamic semantics (Python: flexible, unchecked, interpreter-speed); Cython-style per-function directives without a proof gate (`boundscheck=False` etc. — fastest to adopt, but Cython's own guidelines document mystery segfaults/data corruption from blind application); one static language plus a CPython-runtime bridge (Mojo: explicitly not source-compatible, struct-over-class, negative indexing removed, per-call bridge cost, WSL-only Windows); build-mode safety stripped in release (Zig ReleaseFast precedent — safety as suggestion, with use-after-free accumulation reported at scale); gradual typing with erased types (TypeScript/mypy: no border checks, "illusion of safety" through `any`/`Any`); sound gradual typing with border checks (correct, but research systems measured up to 100x slowdowns). Full sources in `docs/Research.json` (`dialect_system_audit_2026_12_31`).

**Chosen: keep the current design.** It is the only compared option that is safe by construction in both dialects (no silent divergence: missing directive is `E0100`, foreign constructs are `E0801/E0802`, cross-module mismatch is `E0102`), fast where native promises speed (static types, fused loops, no boxing, materialization only in compat), and flexible where compat promises flexibility (CPython-true division/widening/materialized iterables/exceptions/bigint tier) without paying Python-interpreter costs. The single-table rule is the load-bearing piece: `docs/DIALECTS.md` is generated from the same rows the compiler obeys, so docs cannot drift from behaviour — the failure mode that motivated AX-016. Safety opt-outs requiring `@archx.unsafe("proof")` are strictly safer than the Cython precedent while keeping its speed when the proof exists.

**Known debts (recorded, not hidden).** AX-015 cross-dialect ABI is partial (shared value ABI covers `pub fn` calls; full per-keyword split + dual-Any wrapper outstanding); AX-022 block-level opt-outs missing (function/method level only); AX-027 compat bigint stops at the `i64` boundary for `+ - * // %` and narrowing sites; two matrix rows flagged `enforced: false` (`IntDivision` — same value both dialects, cosmetic; `MixedNumericArithmetic` — native rejection is implemented in code but not yet read through the table, so the flag is honest bookkeeping worth closing).

**Verification.** Existing suites cover the mechanism (dialect unit tests; `dialect_directive_is_required_and_checked`, `dialect_matrix_is_the_table_the_compiler_obeys`, `build_rejects_a_dialect_mismatch_as_e0102`, `native_rejects_range_and_enumerate_in_value_position` in `tests/cli.rs`; conformance probes per area), re-run in CI on this audit's commits. New manual tests in `integrator/manual-tests/dialect/` (same-surface program in both dialects — compat side generated byte-for-byte under CPython; native side derived row-by-row from the matrix; `E0801`/`E0802` rejection programs). User documentation added at `docs/guides/dialects.md` (choice guidance, the 14 differences in plain language, mixing dialects, opt-out proof rule, honest comparison with Python/C/Rust/Zig/Mojo/Cython and our remaining limits).


## Round 38 — MixedNumericArithmetic: enforce the decided row (audited behaviour change)

The audit #1 follow-up found the matrix lying in the opposite direction: the
`MixedNumericArithmetic` row said native rejects mixed `int`/`float` arithmetic
with `E0401`, marked `planned`, while `coerce_numeric_pair` silently widened via
`sitofp` in **both** dialects. A "planned" status must mean "not done yet", never
"the opposite is done" — so one side had to move. The recorded decision (matrix
row, decided before this audit) was kept and the code moved to it, for a stated
safety reason, not taste:

- `sitofp` widening is lossy above 2^53 with no trap: `9007199254740993 + 0.0`
  becomes `9007199254740992.0`. Native's whole contract is "no silent wrong
  answers" (trapping i64, bounds checks, leak-free); keeping a silent rounding
  path in it contradicts that contract. Rejecting at compile time with the
  existing matching-operands diagnostic costs nothing at runtime and keeps the
  honest exit — an explicit `float(x)` cast — exactly as Rust, Go and Swift do.
- Compat is untouched: it is the Python-shaped dialect, and Python promotion is
  the semantics its users were promised. Conformance probes 034/110/113 are
  compat-headered, so the gate is unaffected.
- Mixed **comparisons** were deliberately *not* changed: they use the exact
  `emit_i64_f64_cmp` helper (AX-069), which compares without widening, so the
  lossy-rounding objection does not apply and SPEC.md:232 already mandates
  exactness. Changing them would have been churn without a safety argument.
- `IntDivision` stays the only `planned` row: it is a shared rule (both dialects
  identical today, false-division probing is AX-086's open work), so its status
  honestly reads "documented, unified, incomplete" rather than a divergence.

The row now reads the matrix at both call sites (`expr_arith.rs`,
`assign.rs`), `enforced: true`, and `tests/cli.rs` pins native rejection +
compat widening + native exact comparisons. The user guide's native-mixed-arithmetic
line, previously wrong, is now correct.

## Round 39 — Lexer Python-surface parity (Phase A manual-test findings)

Phase A's lexer manual tests (integrator/manual-tests/frontend/03-09) went in
expecting the roadmap's listed surface — escapes, raw strings, hex/oct/bin,
leading-dot floats — and found none of it beyond a six-escape table that
*errored* on everything else, including `"\d+"`. That contradicts compat's
defining promise (byte-identical stdout to CPython) for extremely ordinary
Python code, so the fix went in with the tests instead of just recording the
gap (Research: `lexer_python_surface_parity_2026_12_31`).

Effect on the code, precisely: `src/lexer.rs` only. One shared `lex_escape`
decoder now serves plain and f-string literals (full CPython table: `\a\b\f\v`,
up-to-three-digit octal, `\xhh`/`\uhhhh`/`\Uhhhhhhhh` with exact digit counts,
backslash-newline joining, unrecognized escapes kept literally as CPython does).
Raw strings (`r"`, `rf"`, `fr"`) keep backslashes literal while an escaped
quote stays in the value without terminating — including backslash-newline,
which CPython keeps as two characters and continues the literal. Radix
literals (`0x`/`0o`/`0b`, underscores after the prefix or between digits)
decode through `u128` into the existing `Int`/`BigInt(decimal-string)` tokens,
so the established compat-grows/native-rejects split (parser, E0202) needed no
change. `.5` floats dispatch from the `.` arm only when a digit follows, so
`1..5` ranges are untouched. No token kinds, parser, codegen, or runtime
changes; the f-string raw scanner already skipped backslash+char uniformly.

Safety of the change: every previously-compiling program keeps its values —
the recognized escapes are unchanged (`\0` is still NUL). The single
deliberate correction is octal arity: `"\0123"` read as NUL+"123" before and
now reads as CPython's `"\n3"`. Programs that used to error (`"\x41"`,
`r"\d+"`, `0xFF`) now compile with CPython's meaning; nothing that compiled
can silently change except that one octal case, which was already wrong
against the compat contract.

Recorded omissions, all loud errors rather than silent divergences:
`\N{...}` Unicode names (needs a name database), lone-surrogate `\uD800`
values (unrepresentable in a Rust `String`), radix literals past `u128`,
`b"..."` bytes literals (Archx has no bytes type yet), and triple-quoted
f-strings (plain triple strings already work). CPython 3.12 warns
(SyntaxWarning) where Archx now silently keeps an unrecognized escape,
because Archx has no warning channel — the *value* matches CPython.

## Round 40 - AX-090 single-file PGO roundtrip: the clang shape was innocent, the test's `-o` path was not

**Symptom.** On Linux (pinned clang 18) and macOS (Apple clang 17) CI, `pgo_single_file_roundtrip` failed while the project-graph PGO roundtrip passed: `archx main.ax.lang --pgo=generate` exited 0, the training binary was spawned, and then the profile directory `pgo/main/` did not exist. Prior notes misattributed the panic to the `read_dir` of the profile directory; mapping the post-probe line numbers back to the base file showed the panic was the `Command::output().unwrap()` on the training binary itself.

**Ways enumerated before touching code (per work order).** For instrumenting raw `.ll` with clang PGO: (a) one-step driver IR-level flags (`-fprofile-generate=<dir>` / `-fprofile-use=<profdata>` in a single compile+link invocation — driver canonicalizes to cc1 `-fprofile-instrument=llvm`, collapses `.ll` phases into one cc1 `-emit-obj` job, adds compiler-rt profile runtime at link via `needsProfileRT`); (b) two-step compile-then-link (project-graph shape); (c) explicit `-Xclang -fprofile-instrument=llvm/-fprofile-instrument-path=` plus driver link flag; (d) frontend `-fprofile-instr-generate` (no-op on `.ll`); (e) gcov arcs (incompatible format/runtime); (f) raw `.profraw` straight into `-fprofile-use` (must `llvm-profdata merge` even for one file); (g) CSIR default (deferred, AX-091); (h) sample PGO/AutoFDO (AX-091). None of (a)–(c) is unsafe: instrumentation is additive counters plus an `atexit` dump, the baked filename is `default_%m.profraw` under the plan directory, and Archx's freshness manifest still gates reuse before clang runs. Native priority (safety > speed > flexibility) and compat priority (safety > flexibility > speed) both select the same driver-level flags, because PGO is IR/driver-level and both dialects share the pipeline — one language, two dialects, no syntax divergence introduced.

**Evidence over theory.** Clang 18 driver/backend source reading said shape (a) should instrument (cc1 receives `-fprofile-instrument=llvm`; `CodeGenAction` for `TY_LLVM_IR` loads the module and runs the backend PGO pipeline), yet CI disagreed, so a temporary probe test ran all of (a), (b) and (c) with raw clang on the exact `.ll` Archx emits (CI run 52912044278, macOS/Apple clang 17): all three wrote `<dir>/default_<m>.profraw`, each binary contained the baked `.../default_%m.profraw` filename, and `clang -###` showed the expected cc1/ld jobs. The shape was exonerated; a two-step `src/main.rs` variant added on suspicion was reverted rather than kept as unneeded churn in a non-owned area.

**Root cause.** The test built with `-o main_gen.exe` (literal) but spawned `exe_path(dir, "main_gen")` — no `.exe` suffix on Unix. Archx writes the literal `-o` path, so the instrumented binary sat at `main_gen.exe` while the test tried to run `main_gen`: spawn `NotFound` before training ever ran, hence no profile directory on every Unix leg. Windows passed by accident (`exe_path` appends `.exe`). Project-graph tests never hit this because project builds take their output path from the manifest/target layout, and `benchmarks/run.sh` computes its binary path consistently.

**Fix and hardening.** `pgo_single_file_roundtrip` now passes the `exe_path` value itself as the `-o` argument in both the generate and use legs, keeps `ARCHX_TRACE=1` capture, and panics with archx stdout/stderr plus a recursive temp-tree listing if either the training binary cannot be spawned or the profile directory is missing — the next failure mode will be self-diagnosing instead of a bare `NotFound`. No `src/` behaviour changed: one-step single-file instrumentation, two-step project-graph instrumentation, `llvm-profdata` merge, and stale-profile rejection (E0003) are all as previously designed. Comparison recorded in `docs/Research.json` (`pgo_single_file_one_step_ax090`) and `docs/AX090_PGO.md` §6.

## Round 41 - Deep-program stack safety: iterative elif chains + measured worker-thread safety net (AX-060 Windows overflow)

**Evidence first.** `any_10k_fuzz_matches_cpython` died on the Windows CI leg with `thread 'main' has overflowed its stack` while compiling `ax060-fuzz`; Linux passed. Two diagnostic CI runs located the site: run 52912017083 (parser/codegen depth traces) showed the parser reaching depth 16 and no codegen trace at all; run 52912563279 (phase markers) showed `parsed -> resolve-types -> expanded(pre)` and then overflow with no `expand-done` — i.e. inside `expand_generics_and_lambdas`, in the recursive `rewrite_stmt` elif walk, before stmt codegen ever started. The fuzz shape is only a 22-branch `elif` chain inside `try:` inside `for:`, so per-level debug frames (tens of KiB for the giant `rewrite_stmt` match on Windows MSVC) times the accumulated parser+rewrite frames exhausted the ~1MiB Windows main-thread stack; Linux/macOS default main stacks (~8MiB) hid it.

**Options compared (full table in `docs/Research.json` `deep_program_stack_ax060`).** Lowering the nesting bound was rejected (legal Python must not become an error). A big-stack thread alone was rejected as the only fix. Flattening every recursive walk (escape, analysis, codegen, graft) to explicit worklists was deferred: many passes, high semantic risk, and unnecessary inside the parser's existing 128-level bound once the proven hot spots are iterative and a measured safety net exists.

**Chosen fix.** (1) Parser: `parse_if_tail_inner` now collects `elif` branches on the heap and folds them into the same nested-`If` shape; each extra branch still charges one `MAX_NESTING` level, so the bound and error message are unchanged. (2) Generics/lambda rewrite: the `StmtKind::If` arm walks the `else_body = [If]` chain by reference, rewrites branches in source order (identical `env_types` side-effect order and per-branch origins), and folds bottom-up. (3) Safety net: `main` runs the driver on a thread named `main` with a 64MiB stack (`DRIVER_STACK_BYTES`), falling back to inline execution if spawn fails and resuming panics unchanged. Sizing: 22 levels already overflowed ~1MiB, so the walks cost tens of KiB per level in debug; the parser caps nesting at 128, giving ~13MiB worst case at a pathological 100KiB/level — 64MiB leaves >4x margin for the remaining recursive walks (escape analysis, codegen `gen_stmt`, AST drop). Both dialects share the fix; safety-first in native and compat alike, with no speed or flexibility change for ordinary programs.

**Verification.** Regression tests ship with the fix: `deep_elif_chain_and_nesting_compile_without_stack_overflow` (60-branch `elif` in `try`/`for` plus 40-deep nesting, differentially vs CPython) and the parser unit test `elif_chains_are_iterative_and_keep_the_nesting_bound` (60 branches parse; 200 branches produce the exact `maximum nesting depth (128) exceeded` diagnostic, not an overflow). Diagnostic instrumentation from the two locating runs was removed before landing. Known limitation, stated exactly: nesting is still bounded at 128 by design (parser and codegen `MAX_NESTING`); inside that bound the remaining recursive walks rely on the 64MiB worker stack — a future conversion of those walks to explicit worklists would remove even that reliance.

## Round 42 - AX-098 HWASan on AArch64 + AX-046 cross-targets logging (builder)

**Question.** Why do 5/11 HWASan targets die with SIGILL on the AArch64 runner while
ShadowCallStack and the self-test pass, and why does the cross-targets job leave no in-repo log?

**Options compared** (full table in `docs/Research.json` → `ax098_hwasan_llvm_ways`):
1. Declare HWASan UNAVAILABLE because the runner "lacks tagging". Rejected: the runner is aarch64
   Linux 7.0 with clang 18.1.3 and the HWASan runtime; TBI is architectural. That would be a fake
   skip, not evidence.
2. Relax the sanitizer (`no_sanitize`, `HWASAN_OPTIONS`, drop stack tagging) on the failing
   targets. Rejected: it hides the fault and does not change a SIGILL that bypasses the HWASan
   handler.
3. Record the faulting PC/symbol/disassembly under gdb on any signal death, then fix the faulting
   site. Chosen (safety first). Evidence against an Archx IR fault: the same five targets are clean
   under Archx UBSan on x86_64.

**Cross-targets.** Captured the step output with `exec > >(tee ci/logs/cross-targets.log) 2>&1` and
an `if: always()` staging artifact copied by `save-ci-records`. The captured log showed the real
error: archx passes the GNU triple `x86_64-w64-windows-gnu` (`src/target.rs`), which zig rejects.
The zig wrapper now rewrites `-w64-windows` to `-windows`. Run 52912162725: job SUCCESS, all four
triples verified.

**Open.** The gdb diagnosis for the HWASan SIGILL did not reach `ci/logs` in run 52912162725:
the `ci-sanitizers-arm64` artifact was not copied (`toolchain-arm64.log` unchanged). The profile
stays FAIL (honest) until that evidence is in-repo and the faulting site is fixed.

## Round 43 — Builder integrations B1/B3/B4 verified; HWASan log-transfer bug isolated

B1 (AX-090 PGO test fix), B3 (AX-060 iterative elif + worker thread) and B4
(AX-098 gdb diagnosis + AX-046 cross-targets) were integrated onto the
integrator branch from their stated bases and independently re-verified there:
run 52922473646 (`pgo_single_file_roundtrip ... ok` on macOS), run 52923034559
(`any_10k_fuzz_matches_cpython ... ok` and the deep-chain regression ok on
Windows + macOS), run 52924002286 (`cross-targets` job SUCCESS; conformance
green throughout). Remaining red is exactly the recorded pre-existing set:
HWASan SIGILL (unrootcaused), two Windows graft-link failures unmasked by B3
(clang exit 1227, bisect-proven pre-existing), one macOS entrypoint failure
(AX-067 area), and LTO/lld (B2's item, no handoff yet).

One new diagnosed-but-unfixed transfer bug: the arm64 sanitizer job's combined
log does not reach the repo faithfully. In run 52924002286 the stamp and upload
steps both succeeded, yet the committed `ci/logs/sanitizers-arm64.log` is
old-format (no `(killed by SIGILL)`, no stamp trailer) — i.e. what the save job
copied was not what the job produced. Prime suspect: filename collision with
the stale committed copy carried by the ci-linux artifact's `ci/logs/*` copy in
save-ci-records. The combined log now writes to the collision-proof
`sanitizers-arm64-run.log`; its landing (or not) on the next run decides the
theory. HWASan's gdb evidence is blocked on this until then.

## Round 44 — HWASan SIGILL root-caused: MTE tag instruction on a non-MTE runner (AX-098)

The gdb evidence finally reached the repo (Round 43's collision-proof filename
worked first try), and it names the fault exactly: `.inst 0xb2e77fe0` — a SUBG
(MTE tag-arithmetic) in HWASan's tagged-global sequence (adrp / mov / SUBG /
add-offset / bl printf) at a printf call site in `main`. Per the ARM ARM,
ADDG/SUBG/IRG are Decode_UNDEF without FEAT_MTE. The runner has TBI (HWASan's
actual requirement) but no MTE; clang's generic AArch64 profile enables +mte,
so HWASan emits MTE tag instructions for globals and the first tagged printf
SIGILLs. The 6 "clean" targets never execute that path. Identical signature:
google/sanitizers#1241 (Pi 4, 0xb2e37fe8).

Fix: `-march=armv8-a` in the HWASan profile (`src/sanitizer.rs`, the single
source the harness reads via `archx sanitizer flags hwasan`). The subtarget
loses +mte, HWASan falls back to the MOVK tagged-globals sequence, and the
same fully-instrumented binary runs on any AArch64 host. Rejected:
`-hwasan-globals=false` (weaker coverage — held as fallback only), declaring
UNAVAILABLE (fake skip; TBI mode needs no MTE), and accepting the SIGILLs.
Effect on the code: one flag in a sanitizer-profile table; no compiler,
runtime, or dialect change. Verification is the arm64 CI job itself.

## Round 45 — AX-098 closed: hwasan-globals=0 + the stale-copy transfer bug

Two stacked bugs kept HWASan red. The visible one is Round 44's: clang 18
emits SUBG (MTE tag arithmetic) for HWASan tagged globals, SIGILL on the
non-MTE runner. `-march=armv8-a` did not stop it (run 52928658039, identical
0xb2e77fe0 with the flag present — the driver/pass emission is not march-gated);
`-mllvm -hwasan-globals=0` did (run 52930792719: job SUCCESS, self-test PASS,
11/11 clean). Trade-off stated plainly: tagged globals are no longer checked;
heap/stack/UAF detection is unaffected (the planted-UAF self-test proves it).

The hidden bug took longer: fresh arm64 logs existed in the job workspace and
in the artifact (proof listings + md5s in ci/logs/zz-save-debug.log), yet the
repo kept stale copies. Root cause: the ci-cross-targets job uploaded
ci/logs/** wholesale — including stale checkout copies of hwasan.log and
sanitizers-arm64-run.log — and save-ci-records' wholesale find-copy from that
artifact ran after the sanitizers copy, overwriting fresh files with stale
ones. Brand-new filenames (zz-*) were immune, which is why the probes landed
while real logs didn't. Fixed structurally, not by ordering tricks: per-job
allowlist uploads (cross-targets ships only its two logs) and allowlist copies
in save-ci-records (sanitizers-owned names excluded from the ci-linux copy;
cross copy restricted to its own two logs; rm-before-copy for arm64-owned
destinations). md5s now match artifact vs landed every run.

Effect on the code: one pass option in the HWASan sanitizer profile
(src/sanitizer.rs) and the CI log plumbing (.github/workflows/ci.yml). No
compiler, runtime, or dialect change. AX-098's remaining note is the recorded
trade-off above, revisit if clang learns non-MTE tagged-globals codegen.

## Round 46 - `--emit-opt-ir` on the pinned toolchain: what LLVM actually offers for the post-LTO module

**The failure was a version assumption, not a missing feature.** `lto_opt_ll_proves_cross_module_inlining` failed on the Linux CI leg with `ld.lld: error: unknown argument '--lto-emit-llvm'` -> `E0007`, while `ci/out/toolchain.txt` records the pinned `Ubuntu LLD 18.1.3`: the driver hard-coded the switch that lld only gained in 19. The first candidate fix - parse `ld.lld --version` and branch on the major - was rejected on the spot: vendor builds rewrite that banner (Ubuntu prints `Ubuntu LLD 18.1.3 (compatible with GNU linkers)`, Homebrew and Apple print other shapes), and the same drift had already made the committed `ci/logs/toolchain.log` disagree with `ci/out/toolchain.txt`. What a linker *accepts* is the only capability test that cannot go stale, so the driver now attempts the switch and reacts to the outcome instead of to a version string.

**Enumerating every way LLVM can hand back a post-LTO module.** `--lto-emit-llvm` (lld 19+, `lld/ELF/Options.td:lto_emit_llvm`); `--plugin-opt=emit-llvm` (present in lld 18, alias of the above from 19); `--save-temps`/`--save-temps=<stage>` with the stage filter (`lld/ELF/Driver.cpp:saveTempsValues` includes `precodegen`); `--lto-emit-asm` (assembly, not IR); lld-link `/lldemit:llvm` and Apple ld64's `-save-temps` `.opt.bc`; `llvm-lto2 -r=...`; `llvm-link` + `opt -passes=lto<...>`; gold/BFD with `LLVMgold.so`; embedding libLTO/`lld::lldMain`; and `clang -flto -emit-llvm` on sources. The upstream sources decided the ranking rather than folklore: in LLVM 18 *and* 19/20/21, `LTO::runRegularLTO` fires only `PreOptModuleHook(0)` and `PostInternalizeModuleHook(0)`, and the pre-codegen hook comes from `LTOBackend.cpp`'s `codegen(..., Task=0, ...)` reached through `lto::backend` - which is why `--plugin-opt=emit-llvm` on lld 18 (PostInternalize) yields the module *before* import and inlining, while the `precodegen` stage yields the module *after*. The test's whole point is that the imported callee is gone, so the older alias is the one option that cannot be used even though lld 18 accepts it; `--lto-emit-asm`, `llvm-lto2`/`llvm-link`+`opt` (whole-program internalization and symbol resolution live in the linker, not in them), gold+LLVMgold (removed in LLVM 19, no binutils-gold on ubuntu-24.04) and in-process libLTO (impossible for a zero-dependency Rust binary) were rejected for the same kind of reason - they either answer a different question or quietly change what the artifact means.

**Chosen design.** Two mechanisms in order, both ELF/lld: `-Wl,--lto-emit-llvm` (documented, deterministic `-o` path, lld 19+), then `-Wl,--save-temps=precodegen` (lld 15..18 - CI's 18.1.3 takes this branch) inside a private temp directory, whose single `.precodegen.bc` is copied out and the whole directory removed. The emit link mirrors the real link's flags (opt level, target, profile/PGO and manifest link flags), because an artifact built with different flags than the program is not the program's post-LTO module. Every stage's stderr is captured and only the last non-empty line is surfaced, so a refused emit reports both attempts verbatim instead of a guess about the cause. Rendering bitcode to text is the one step no linker offers: `clang -S -emit-llvm <bc>` first, then `llvm-dis`/`opt -S` discovered from the *same* installation (`PATH`, `llvm-dis-<clang major>`, clang's own directory, `<llvm root>/bin` via `clang -print-resource-dir`) - nothing is installed, nothing is downloaded, and a toolchain that has none of them says so.

**The semantics tightening the research forced.** `--emit-opt-ir` now requires `--lto=full`, rejected at flag parsing (E0001) on every platform. ThinLTO has no single post-LTO module - the backend compiles one partition per task - and on lld 19+ the emit hook is per-task, so every partition would write the same bitcode path concurrently: the previous thin behaviour was not merely imprecise, it was a data race over the artifact. `emit_opt_ir_requires_full_lto` pins the rejection, `lto_opt_ll_proves_cross_module_inlining` now reports which mechanism the toolchain accepted (via `ARCHX_TRACE=1`), asserts the artifact is text (no NUL bytes, contains a `define`) and that no driver temp leaked, and a new `#[cfg(unix)]` test drives a clang wrapper that rejects both switches to prove the degrade leg fails loudly (E0007 naming both) *while still leaving a working `--lto=full` binary* - the two failure modes the task forbids, a hard failure on a supported toolchain and a silent skip that hides a compile path, are now each covered by a test.

## Round 38 - Reading a CI failure you cannot read: the AX-004 gate, the artifact that never landed, and lint-proofing by precedent

**The fix is not verified until the leg that runs it is green.** `52913344256` came back red with
`conformance-*` green, and `build-and-test` failing at *step 12 of 29* — the AX-004 warning/clippy
gate — so `cargo test`, the LTO A/B record, reproducibility and the leak gates were all skipped. The
AX-035 change is therefore unproven on the only platform where the artifact exists, and the honest
statement in `docs/IMPLEMENTATION_STATUS.md` §3a is "driver fixed, Linux evidence pending" rather
than "green".

**Narrowing an unreadable failure by elimination.** The runner's raw log is unreachable from the
sandbox (`gh api .../actions/jobs/<id>/logs` and `gh run view --log` both redirect to the blob
host, which answers EOF; the artifact zip endpoint uses the same host), and there is no local
rustc/cargo/clippy (only `python3`, and `static.rust-lang.org`/`sh.rustup.rs` are outside the egress
allowlist), so the failure had to be localized from what *is* in-repo. Two facts did the work.
(1) The committed `ci/test-history/v0.9.1/macos-test.log` and `windows-test.log` are produced by a
step that runs the identical `RUSTFLAGS="-D warnings" cargo build --all-targets` with the identical
toolchain (1.101.0) and contains no `warning:`/`error:` lines at all, then runs the new
`emit_opt_ir_*` tests green — so the code compiles warning-free and the tests behave. (2) The Linux
job is the only one that ever invokes `cargo clippy`. Conclusion: a **clippy-only** diagnostic, and
not a `cfg`-dependent one — nothing in the diff is behind `cfg(target_os = ...)`, and `cfg(unix)`
covers macOS as well.

**Choosing the fix strategy: precedent, not guesswork.** Rather than sprinkle
`#[allow(clippy::...)]` over code for an unnamed lint, every construct in the new code was checked
against the tree that already passes the gate: `match ...as_slice() { [one] => one.clone(), ... }`
exists in `src/cli_cmds.rs:911`, the version banner parse is byte-for-byte the code in
`src/pgo.rs:464`, `chars().take(240)` already sits in `src/toolchain.rs:364`, `.map(..).unwrap_or(false)`
in `src/codegen/fn_values.rs:105`, `filter_map(|e| e.path())` in four places, `for _ in 0..N` in
`src/fmt.rs:887`. Anything with precedent cannot be the lint (the gate is version-stable across legs
because every leg pins 1.101.0). Four constructs had no precedent and were rewritten into shapes that
do: `Result::map(closure).unwrap_or_default()` → `let Ok(entries) = ... else { return Vec::new() }`
(the spelling `precodegen_temps` already uses), a `match` whose last two arms both ended in `false` →
one value-producing match plus straight-line code (`branches_sharing_code` territory), an
if/else-if chain ending in `panic!` → a lookup table iterated in the driver's own attempt order, and
a closure parameter shadowing the outer one → the tree's `|e|` idiom. A tree-sitter parse of all four
edited files reports zero error nodes, which is as far as local verification can go.

**Making the gate observable is part of fixing the bug, not a detour.** `docs/BUILDER_PROMPTS.md`
B2 requires "outputs in-repo (ci/logs, ci/out), never artifact-only", and the branch was violating
it silently: `ci/logs/warnings.log` has not changed since `680f2bc`, and neither has any other
Linux log, because `save-ci-records` copies `/tmp/ci-collected/ci-linux/logs/*` (and a
`ci/logs/*` fallback) while the artifact's actual prefix is neither — every copy is wrapped in
`2>/dev/null || true`, so a wrong guess is indistinguishable from an unchanged file. That is also
why `ci/logs/test.log` could advertise `lto_opt_ll_proves_cross_module_inlining ... ok` for runs in
which the step never executed: stale provenance masquerading as a green result, the exact failure
mode this lane is supposed to remove. The copy now finds files by directory component
(`-path '*/logs/*'`, `-path '*/out/*'` minus the gitignored `runtime-corpus`), which is
layout-independent.

**Fail loudly, but fail last.** Keeping the hard gate and moving the *reporting* is the only change
that satisfies both constraints: the gate records `ax004_status` into `$GITHUB_ENV`, a following
`if: always()` step strips ANSI codes and publishes the denied lint names and diagnostic headers as
`::error::` check annotations (the one channel the sandbox can read back with
`gh api repos/.../check-runs/<job>/annotations`), and a final step re-raises the recorded status so
the run is still red and `Stage the release binary`'s `if: success()` still excludes a linting tree.
What that buys is a run that answers the question either way: if the precedent-based rewrite was
sufficient, the Linux leg reaches `cargo test` and prints the emit mechanism; if not, the annotation
names the lint. The alternative that was rejected first — silencing clippy (`-A clippy::all`) or
dropping `-D warnings` — turns a defect into a policy, which is precisely what AX-004 exists to
prevent.

**Round 38 confirmed, not guessed.** The reworked gate answered the question in the same run: clippy
exited 101 at `src/toolchain.rs:1210` with **`clippy::items_after_test_module`** (`error: items after
a test module`) and the job still ran `cargo test`, published the diagnostic as check annotations
(`gh api repos/archnemix/Archx-lang/check-runs/163828112655/annotations`), and went red at the end —
the exact behaviour the reorder was for. The lint is positional, so the fix is to move the module to
the end of the file rather than silence it: the tree's convention (21 files, every one of them) is
that `#[cfg(test)] mod tests` is the last item, and `toolchain.rs` had four `pub(super)` functions
after mine because the pre-existing `run_compiled_output`/`write_exclusive_temp_ir`/`find_clang`/
`clang_uses_msvc_target` block sits at the bottom. A file-local `#[allow]` would have kept the tree
inconsistent for a lint the whole repo otherwise respects. The other four rewrites in 2cc7c71 were
precautionary and unneeded — they stay because they match existing idioms, not because clippy asked.

**The collector taught the harder lesson, and I drew the wrong conclusion from it first.** Run
52917089878 landed a flattened `ci/out/report.json` while `ci/logs/test.log` did not change, and I
concluded the artifact layout had an `out` component without a `logs` component — one of the three
prefix hypotheses must be wrong, so match by name instead. Round 39 shows the inference was bad: the
glob was fine, the copy worked, and a *later* block in the same step overwrote the result. The
transferable lesson is narrower and harsher — a record whose failure you cannot observe is not a
record, so the step now publishes its own md5s; and when a single run contradicts a hypothesis you
built on it, the hypothesis goes, not the contradiction. Two guards from that run do stand: the
flatten excludes `conformance*` (the stray `ci/out/report.json` is the `conformance-matrix` report's
twin, the same duplication class as AX-115's self-poisoning bug), and the gate/verdict steps default
to *failure* when no verdict was recorded, so a skipped gate can never read as a pass.

## Round 39 - The stale log was not a wrong glob: a leg re-uploads the tree it checked out

Run 52922133172 made the AX-004 gate do its new job — clippy clean, `cargo test` executed on Linux
— and the committed `ci/logs/test.log` still did not change. My first diagnosis (wrong artifact
prefix) had already been fixed and *verified* by the step's own output: the notice printed a fresh
`test.log` containing all four `emit_opt_ir` tests, and the commit nevertheless carried the previous
run's file. A copy that succeeds and then disappears means something copied *over* it, and the only
other log copy in the step was the AArch64 one, written before it in the file and after it in
execution order.

**The structural defect:** every leg job checks out this repository, which *contains* `ci/logs/*`
(that is the whole design — logs are committed as the record), and then uploads `ci/logs/**`. So each
leg's artifact is a mix of files it produced and stale copies of files it never ran, and any
collection step that copies "all logs from artifact X" is a mechanism for turning fresh evidence into
stale evidence, with the outcome decided by block order. The AArch64 leg had been doing this to the
Linux leg on every run since `ci/logs` became the record — which is exactly why `ci/logs/test.log`
could read `lto_opt_ll_proves_cross_module_inlining ... ok` for runs whose test step was skipped.

**Fix, in the order the failure demanded.** (1) Copy the Linux logs last, so the leg that produces
them wins. (2) Stop the AArch64 block from touching anything it did not produce: name its five files
explicitly instead of globbing `*.log`. (3) Publish the provenance in the one channel that is
readable from outside the Actions UI — md5 of `test.log`/`warnings.log`, the count of emit/lto test
lines, the `emitted via` mechanism line, each `---- <test> stdout ----` header and the
`test result:` summaries — so "the log says it passed" is checkable against the run id rather than
taken on faith. (4) Keep the `conformance*` exclusion, because the stray `ci/out/report.json` from
52917089878 was the same class of bug as the AX-115 self-poisoning one: a *copy* of a report becoming
an *input* to the next report.

**Two implementation traps caught before pushing, both invisible to a YAML parser.** Inside
`run: |`, a heredoc delimiter has to be at column 0 of the *generated script*, which is the block's
base indentation — my first rewrite put `PY` and the python body at the shell's nesting level, and
the whole step then ran with an unterminated heredoc that silently swallowed the rest of the script
(detected only by replaying the extracted step body against a mock `/tmp/ci-collected` tree). And
python inside that heredoc is real code: its indentation is semantic, so the body cannot be indented
with the surrounding shell either. Both then verified by simulation: the Linux logs come out fresh,
the AArch64 names still land, `runtime-corpus` and `conformance*` stay out of `ci/out`, and the
notice renders the mechanism line.

**Why this was in scope.** The task forbids "silent skips that hide a real compile path", and the
skip that mattered was not in the driver — it was in the record: a committed green line attributed to
a run that never compiled the test. Fixing the emit path without fixing the evidence chain would
have left the next builder reading a lie.

**Outcome of round 39 (run 52923418697, head `e32b164`).** The record fix worked and the lane closed
on the same run: the gate is green, and the committed `ci/logs/test.log` — md5 `55e3a0db`, matching
the provenance annotation the collector itself published — contains

> `lto_opt_ll_proves_cross_module_inlining: emitted via lld \`--save-temps=precodegen\` (the lld 15..18 path)`
> `test lto_opt_ll_proves_cross_module_inlining ... ok`

on the pinned `Ubuntu LLD 18.1.3`. That single line answers the design question the lane started
with: the capability probe took tier 2 exactly where the version assumption used to break, the
artifact is textual IR in which the imported callee is gone, the binary it was linked from still
prints `42`, and no driver temp survived the build. All four `emit_opt_ir_*` tests are green on
Linux, macOS and Windows, `lto_off_thin_and_full_binaries_agree` stayed green, and the Linux CLI
suite is 161/162 with `pgo_single_file_roundtrip` — the PGO lane's failure — as the only red. The
lesson that generalises: the artifact a builder produces is the *evidence chain*, not the diff; a
green line in a log nobody can attribute to a run is worth less than a red one that can be.

**One more stale artifact, and the line I drew around it.** With the record fixed, `ci/out/lto-ab.txt`
was still the AX-035 acceptance table from `680f2bc`, because the step that regenerates it sits below
`cargo test`, which the PGO lane keeps red — a skipped step is again indistinguishable from an
unchanged one. `Build release` moved above the test step and the A/B step got `if: always()`: the
record needs only the release compiler, and `ci/lto_ab.sh` already exits non-zero when that binary is
missing, so making the step unconditional cannot turn a missing measurement into a silent pass. The
steps that genuinely *verify* something (reproducibility, sanitizer matrix, benchmarks, verify-ir) stay
gated on a green suite: forcing those to run after a failed test would report on a tree whose tests do
not pass, which is a different kind of misleading, and unblocking them is the PGO lane's job, not a
workflow's. That is the boundary I applied — refresh records that are pure measurements, keep gates
conditional.

**Closing the chain (runs 52925340612, 52926480186).** Two things had to hold before I could call the
lane verified rather than merely green-on-paper. First, reproducibility: the second consecutive run
produced the same Linux result — 152 unit, CLI 161 passed / 1 failed (`pgo_single_file_roundtrip`),
`lto_opt_ll_proves_cross_module_inlining` emitted via the `--save-temps=precodegen` tier — which also
confirmed the collector fix, because a clobbering copy would have reverted `test.log` to the previous
run's content instead of advancing its md5. Second, attributability: run 52926480186's notice reported
`test.log[5c03fc89]`, and the file in the commit that run produced has that md5, so the log in the tree
provably belongs to the run that is cited for it — the property whose absence created the stale
passing line this whole detour was about.

**Where I stopped.** `ci/out/lto-ab.txt` was still describing the tree at `680f2bc`, because the step
that writes it sat below `cargo test`, and this branch's PGO failure has kept that step red for every
run on the branch. I moved `Build release` above the test step and made the A/B record `if: always()`:
a measurement has no reason to be conditional on someone else's red test, and `ci/lto_ab.sh` exits 1
when its compiler is missing, so it cannot degrade into a silent skip. I did *not* un-gate the
verifying steps — reproducibility, ASan/LSan, sanitizer matrix, benchmarks, verify-IR, perf gate — because
reporting that a tree passed its leak or reproducibility checks when its test suite is red would be
its own misleading record, and the honest fix for them is the PGO lane landing. The distinction I used
is measurement versus verification: refresh records, keep gates.


## Round 47 - B2 integrated and verified (AX-035)

Cherry-picked B2's 8 authored commits (core `db249a5` first). Conflicts resolved
preserving integrator content: Round 45 allowlists in ci.yml (synthesized with B2's
name-matching collector, Linux collected last per B2 run 52922133172), B1/B3 status
rows, Round 45 docs. B2's tier-2 `--save-temps=precodegen` path is the operative
one on CI's lld 18.1.3.

Verification run 52941502438: `lto_opt_ll_proves_cross_module_inlining ... ok`,
`emit_opt_ir_*` ok, Linux leg fully green (all suites ok, 0 FAILED). Remaining reds
are the known pre-existing rows only: Windows 2x graft-link, macOS script_body.
AX-035 emit path closed on the pinned toolchain; tier 1 (lld 19+) remains
implemented-but-unexecuted anywhere (no lld >=19 runner).

## Round 48 - Conformance gaps 080 (`any`/`all`), 064 (`reversed`), 065 (`list * int`)

**Research before implementation (recorded in `docs/Research.json` under `builtin_any_all_reversed_list_repeat`).** Compared Rust (`Iterator::any/all` short-circuit, `DoubleEndedIterator::rev`, `Vec::repeat` with `T: Clone` and capacity overflow), C (early-exit loops, reverse indexing, `malloc`+`memcpy` with manual ownership), and CPython (`PyObject_IsTrue` per element, lazy `reversed` consumed by `list()`, `PySequence_Repeat` with `j % len` and overflow checks) against raw LLVM IR poison/UB rules (`nsw`/`nuw` overflow, `getelementptr inbounds` provenance, `udiv` by zero, `llvm.memcpy` non-overlap, `malloc` null check).

- **`any()`/`all()`**: rejected full-scan folds (violate CPython short-circuit side effects) and materialising a bool list (extra allocation, breaks short-circuit); chose a fused scan directly over `%ArchxVec` with an `alloca i1` accumulator, per-type inlined truthiness (mirroring `gen_conv_bool`, `@archx_any_truthy` for `Any`), and an early branch out of the loop on the first decisive element. Empty lists give `False`/`True`; `str` is `len > 0` / `True`; `GenExpr` folds continue to use `try_gen_reduction`.
- **`reversed()`**: rejected in-place source mutation (CPython must not modify the argument), reverse views (no first-class iterator value across dialects, source-mutation aliasing), `memcpy` + swap (shallow copies of owned elements double-free), and negative-stride GEP (provenance hazard). Chose a fresh materialised list `dst[i] = clone(src[len - 1 - i])`, where the source index is computed only inside the `i < len` body so `len >= 1` and the GEP is in bounds; owned elements are cloned and `TempDrop` owns the result, which `list(...)` can claim.
- **`list * int`**: rejected `memcpy` geometric doubling and `memset` zero fill (only safe for trivially-copyable/zero-constant elements; owned `Str`/`Array`/`Any`/`BigInt` would alias and double-free), flat `i % len` (per-element division), and comprehension materialisation (extra temporary). Chose fused nested loops (`k` repetitions, `i` over `len`, `dst[k*len+i] = clone(src[i])`) with no division, CPython guards `n <= 0` -> `[]` and `len == 0` -> `[]` (including huge `n`), and `len > MAX_ARRAY_LEN / max(n, 1)` -> `archx_oom_fail` so `total = mul nuw nsw len * eff` is proven inbounds. Both `list * int` and `int * list` lower identically; `Any` arithmetic already has `@archx_any_list_repeat`.

**Parser boundary for repeat counts.** The parser marks `[val] * n` and `n * [val]` as Python repetition while retaining the zero-overhead `ArrayRepeat` optimization for both literal and dynamic counts. Codegen clamps only that marked form's effective count to `max(n, 0)`, giving CPython's empty-list result for negative counts; the explicit `[val; n]` constructor keeps its native negative-count trap. This keeps the two syntaxes' contracts distinct without losing SoA promotion or changing ordinary positive-literal repetition.

**One language, two dialects.** All three lowerings are identical in native and compat: no aliasing, no UB, exact short-circuit/non-mutation/repetition semantics. The implementation touches call dispatch (`calls.rs`), soft/builtin name registration (`generics.rs`), `builtins_scalar.rs`, `expr_binary.rs`, the narrow parser repeat guard, and the probe markers/LIMITATIONS; no `any.rs` internals, `pgo.rs`, LTO flags, parser recursion, sanitizers, or fuzz tests. Baseline diagnostics for the three xfails were confirmed with the last CI-built compiler before the change (`E0502` for `any`/`reversed`, `E0401` for `[1, 2] * 2`).

## Round 49 - AX-102 was red on integrator scratch fixtures, not on B5 code

B5 verification run 52944352970: AX-003 fixed, then AX-102 (`archx fmt --check`)
failed and skipped the Linux test step (stale test.log landed again — the
allowlist collector faithfully copies a leg that produced nothing). The tee'd
`ci/logs/fmt-check.log` (run 52946632084, after adding a per-file diagnostic
pass) named 8 files, all in `integrator/manual-tests/frontend/` (Round 39):
07/08/09 are deliberately invalid lexer fixtures; 03/04 are valid programs
whose formatted output now fails re-validation ("expected `)`, found string
literal / identifier `xFF`") — a suspected B5-parser interaction to triage
once cargo test runs again. Fix: `fmt` discovery now skips `integrator/`
(scratch folder charter; invalid fixtures must never read as format drift).

## Round 50 - B5 verification unmasked a latent -O2 use-after-free (fixed)

With AX-102/AX-003 fixed, the Linux suite finally runs end-to-end (it had been
skipped since Round 39 and fail-fast masked each next failure). B5's own 3
tests passed immediately. The remaining failures, in unmasking order:
script_body (test -o stem bug, fixed), every_compiler_diagnostic_has_a_code
(7 unclassified literals from Phase A + B5 truthiness, ruled E0202/E0204/E0402
with precise per-radix lexer messages), exceptions (ASan test double directive;
CPython-exact per-operation zero-divisor messages), numeric (native source used
float**int against Round 38's RequireMatching; test fixed to 1024.0).

Last: `result_region_error_payload_is_promoted` garbled at -O1/-O2, correct at
-O0 and under ASan. -O1 IR proved the optimiser sank the return-promotion clone
BELOW the region-slab release and memcpy'd from the freed slab: our
`archx_region_alloc*` definitions claimed a `noalias` return, but they return
slab-interior pointers whose slab base is stored in the passed region struct —
a false promise licensing the reorder. Fix: drop `noalias` from the three
allocator definitions (malloc callsites keep theirs; they are true). This was a
real memory-safety bug in shipped-codegen IR, latent since the region runtime
gained the attribute, not a B5 regression.

## Round 52 - full Linux suite green; AX-097 audit crash; tuple-unpack UAF closed

Run 53018766338: Linux test step PASSED end-to-end for the first time
(24 suites ok). Two latent bugs closed on the way: (1) tuple-unpack slots
(`path, rest = f()`) were registered for drop without the zeroinitializer
store define_local performs — an exception from the RHS dropped stack
garbage (taskctl SIGSEGV; layout-sensitive, hence the bizarre toggle
probes). Fixed in tuples_enums.rs, compat-gated like stmt.rs. (2)
rewrite_kw_args applied the sort-key rewrite to EVERY `key=` kwarg,
rejecting `pack(key=s)`; narrowed to sorted()/sort() callees in
generics.rs (native+compat codegen; sort behavior unchanged).

Next masked failures: AX-097 step dies in audit_proofs.py —
Path(long_source).is_file() raises ENAMETOOLONG (not False) on py3.12;
guarded with try/except OSError. macOS libraries test had its own BSD ar
parser copy; given the same #1/<len> handling as targets.rs.
