<!-- Concise version-by-version changelog tracking features added, changed, and hardened across Archx releases. -->

# Changelog

## `v0.9.3` - First-class functions, typed I/O errors, multi-file entry points and numeric semantics (AX-049, AX-064, AX-067, AX-069)
- **Added**:
  - **First-class function values and `Fn[...]` (AX-049):** named functions/lambdas as values, typed `Fn` annotations, indirect calls, refcounted closure environments with deterministic drops, compat callable `any` tag with arity/signature guards, higher-order `map`/`filter`/`sorted(key=...)`; conformance probes 116-118 and 079 un-xfailed.
  - **Portable `IoError` + Result-returning stdlib I/O (AX-064):** target-specific errno mapping for Linux/macOS/Windows, `std.fs` canonical `IoError`/`error_from_errno`/`last_error` + native `try_* -> Result[T, IoError]` APIs, `std.io` `try_*` stream APIs, legacy sentinel compatibility, cross-module enum-graft fix.
  - **Multi-file entry points / `__name__` (AX-067):** compile-time per-module `__name__`, imported modules skip `__main__` guards, guard-only dependencies emit no init call, `archx run <module>`, root/library role cache separation.
  - **Numeric semantics spec + fixes (AX-069):** `docs/SPEC.md`, 60+ CPython differential edge cases, exact `round`, exact large int/int division, exact mixed comparisons, CPython float `//`/`%`/`**`, shortest float formatting, bigint fixes; no fast-math.
- **Changed:** README test count now 359 (119 unit + 235 CLI + 1 conformance + 4 diagnostics); tracker 51/128 complete; conformance 124 probes with 99 matching CPython and 25 documented xfails.

## `v0.9.2` - Native `Result[T, E]` + `?` and compat exceptions (AX-048 + AX-047)
- **Added**:
  - **Compat exceptions (AX-047)**: `try`/`except`/`else`/`finally`, `except T as e`, tuple/bare handlers, bare/typed `raise`, built-in exception hierarchy, `finally` completion records for `return`/`break`/`continue`/exceptions, explicit pending-slot propagation with RAII cleanup (no LLVM EH/`setjmp`), runtime failures mapped to `ZeroDivisionError`/`IndexError`/`KeyError`/`ValueError`/`TypeError`/`AssertionError`, and CPython-shaped stderr tracebacks with exit 1. Tested by `tests/exceptions.rs` (12 CPython differential programs, traceback/IR/diagnostic/native-regression/ASan tests).
  - **Native `Result[T, E]` and `?` (AX-048)**: built-in compact unboxed tagged union `{ i1, [N x i64] }` (tag `true` = `Ok`, `false` = `Err`; payload at offset 8; scalar `Result[int, int]` never allocates), `Ok`/`Err`/`Result.Ok`/`Result.Err` constructors with expected-type or explicit `Ok[T, E]`/`Err[T, E]` typing (no implicit `Ok` wrapping or guessed error type), postfix `?` with exact error-type matching that runs normal scope/temp/region cleanup and returns via a plain `ret` (no unwind tables), per-type `nounwind` active-arm drop/clone helpers, generic substitution/unification through Result, exhaustive `case Ok(v)`/`Err(e)`/`Result.Ok`/`Result.Err` matching (`E0703`), and coded diagnostics (`E0402`/`E0404`/`E0403`/`E0401`/`E0802`/`E0301`) for misuse, printing, equality, `any` boxing, dialect gating and C ABI boundaries. Covers the acceptance case of recovering from a missing file via `std.fs` with no panic/leak. Tested by `tests/result.rs` (7 integration tests incl. IR layout/no-unwind assertions and an ASan/LSan stress program when supported) and a parser unit test.
  - **AX-047 exception frontend groundwork**: tokens `try`/`except`/`finally`/`raise`, AST `StmtKind::Try`/`Raise` and `ExceptHandler`, parser clauses (`except T as e`, tuple exception types, `else`, `finally`, bare/typed `raise`), and native-dialect `E0801` rejection; now lowered by AX-047 above.
- **Changed**: README test count now 326 (117 unit + 204 CLI + 1 conformance + 4 diagnostics); tracker 47/128 complete; conformance probes 082-087 and 061 now pass (94/120 match, 26 documented gaps).

## `v0.9.1` - Pythonic Call & Loop Semantics
- **Added**:
  - **First-class `range`/`enumerate` in compat (AX-025)**: `list(range(5, 0, -1))`, `sum(range(5))`, `len(range(10))` and `list(enumerate(xs, 5))` materialize eagerly and match CPython byte-for-byte (probe `107`); trip counts use the overflow-safe `(span-1)/|step|+1` formula with a dynamic zero-step trap. Native keeps loops fused and rejects value use with a targeted `E0801` pointing at comprehensions (new enforced matrix row `first-class iterables`). Also fixed a latent bug the feature exposed: `zip`/`enumerate` over a `list[str]` source emitted invalid IR (a string source and a string-list source were indistinguishable).
  - **Dialect-aware formatting (AX-024)**: `print(x)`, `str(x)` and `f"{x}"` share one formatter with two dialect rule sets. Compat renders `True`/`False`, repr-quotes strings inside containers (`['a', 'b']`, `{'k': 1}`, `('x', 1)`) and matches CPython byte-for-byte (probe `106`); native keeps its documented compact form (`true`, `[a, b]`). `str()`/f-strings of `list`/`dict`/`set`/`tuple` values no longer fail `E0402`.
  - **Signed safety opt-outs (AX-022)**: `@archx.boundscheck(False)`, `@archx.negative_index(False)` and `@archx.overflow(assume)` decorators remove the corresponding runtime check inside one native-dialect function. Every opt-out requires a signed `@archx.unsafe("reason")` proof marker (`E0803` without it), compat rejects them (`E0802`), and each is recorded in the `archx.safety_optouts` IR module flag and a `<output>.opt-outs.json` manifest. Assumed arithmetic emits plain wrapping ops (no `nsw`, never poison); allocation sizes and the `abs(i64::MIN)` guard stay checked.
  - **`def` / `fn` / `pub fn` keyword split (AX-015)**: `fn` is a keyword alongside `def`/`func`; `pub fn` marks a native symbol for export. Every function records its ABI (`FuncAbi`) from the module dialect; internal native calls stay direct `fastcc` with no wrapper.
  - **Native no-regression perf gate (AX-021)**: CI rebuilds the previous commit's compiler in a scratch worktree, requires byte-identical stdout from both, then interleaved best-of-25 microsecond timing fails the build on a >1% native regression (with a confirmation re-run, so shared-runner spikes cannot fail the build).
  - **Dialect module flag**: `--emit-ir` now records the contract the module was lowered against as
    `llvm.module.flags` (`archx.dialect`, `archx.directive_version`, behaviour `Error`), so two
    dialect builds never produce identical objects and a mismatched link fails.
  - **Default parameters**: `def greet(name: str, punct: str = "!")` — omitted trailing arguments are filled from their declared defaults at the call site, for positional, keyword, and (monomorphized) generic calls alike.
  - **Keyword arguments for user functions**: `rect(h=3, w=4)` matches keywords against declared parameter names, diagnoses unknown/duplicate keywords, and combines with defaults (`greet(loud=true, name="hey")`).
  - **`for ... else`**: the `else` body runs only when the loop finished without `break` (`for i in 0..n:` and `for x in xs:`), so `for i in range(n): if hit: break` … `else: return None` works as in Python. The completion flag is only materialized when the body can actually break.
  - **Function-scoped loop variables**: `range`, list, `str`, `enumerate`, `dict.items` and `zip` loop variables live at function scope and keep the last value the body saw — `for j in range(2): pass` then `print(j)` prints `1`, and nested loops no longer hide the inner variable.
  - **`map` / `filter`**: `map(f, xs)`, `filter(p, xs)`, inline `lambda`s and soft builtins (`map(str, xs)`) lower to pre-sized comprehension loops; named functions become direct `fastcc` calls and lambdas are inlined, so no function values, boxes, or per-element indirect calls remain.
  - **Keyless tuple sorting**: `sorted(pairs)` / `sorted(tuples, reverse=True)` compare tuples lexicographically component-by-component with LLVM-padding-correct offsets.
- **Fixed**: the `archx_any_binop` runtime helper dispatched bitwise/shift opcodes behind an unreachable guard and gave `%` a `phi` predecessor it did not have, so clang rejected whole programs using `%ArchxAny` arithmetic (`pipelines`, `full_tour`). Also corrected two stale CLI expectations (list `reverse`/`insert`/`remove` order and triple-quoted `len`) that had never run because `clang` was missing from the test PATH.

## `v0.8.0` — Milestone 8: Zero-Heap Tuples, `T | None` Optionals, Algebraic `enum`s, Exhaustive `match`/`case`, `python3` Benchmarks & 5-Way Comparison Showcase
- **Added**:
  - **Zero-Heap Value Tuples & Unpacking**: `(T1, T2, ...)` and `tuple[T1, T2, ...]` compiled directly to unboxed LLVM register/stack aggregates (`{ T1, T2, ... }`), bare tuple returns (`return lo, hi, total`), Python & systems tuple unpacking (`a, b = expr`, `let a, b = expr`, `(a, b) = expr`, `a, b = b, a` swap, `for k, v in pairs:`), constant positive/negative indexing (`t[0]`, `t[-1]`), `==`/`!=`/`<`/`<=`/`>`/`>=`, `len(t)`, `bool(t)`, and `print`/`str`/`f"{t}"`.
  - **Unboxed `T | None` Optionals & Flow-Sensitive Narrowing**: Stack/register `{ i1, T }` optionals with zero heap boxing, implicit `T` and `None` coercions on assignment/call/return (including implicit `None` fallthrough in `-> T | None` functions), and flow-sensitive type narrowing in `if x is not None:`, early-exit `if x is None: return/break/continue`, and conditional expressions (`x + 1 if x is not None else -1`).
  - **Algebraic `enum` Sum Types & Pythonic `match` / `case`**: Unit and payload-carrying `enum`s (`%ArchxEnum_Name = type { i64, [W x i64] }`) with recursive RAII drop/clone and `with region:` return heap promotion; `match subject:` / `case ...:` supporting literals, bindings, `_`, nested tuple & `Enum.Variant(...)` destructuring, transparent `T | None` unwrapping, `|` OR-patterns, `if` guards, and compile-time `enum` exhaustiveness checking.
  - **Python `def __init__(self, ...):` Constructors & Empty Factory Specialization**: Automatic class field inference and constructor lowering for `def __init__(self, ...):`, plus expected-type specialization for zero-arg `set()` / `dict()` / `list()` / `tuple()` calls.
  - **6-Suite `Python 3` / `C` / `Rust` / `Archx` Benchmarks & 5-Way Comparison (`examples/comparison/`)**: Added `.py` reference benchmarks across all suites (`14.6×`–`70.5×` faster than `Python 3.14.4`!) and `examples/comparison/full_tour.{py,c,rs}` + byte-identical `full_tour_pythonic.archx.lang` (`13 ms` vs `298 ms` Python 3 = **22.9× faster**, tying `rustc -O` `13 ms`) + `full_tour_speed.archx.lang` (`12 ms` = **24.8× faster**), verified with `0` leaks across 11 ASan+LSan targets and 37 unit + 23 CLI tests green on Linux, macOS, and Windows (`ci/test-history/v0.8.0/`).

## `v0.7.0` — Milestone 7: Planar SIMD `dict` / `set`, Slicing, Negative Indexing & Smart Adaptive Typing (`any`)
- **Added**:
  - **Planar `<16 x i8>` SIMD SwissTable `dict[K, V]` & `set[T]`**: 16-wide SIMD control-byte probing paired with dense insertion-ordered planar `keys[]` and `vals[]` arrays, single-probe `@archx_dict_find_h_*` / `@archx_dict_upsert_*`, inline register Prefix-SSO `@archx_hash_str` & `@archx_str_eq`, backward-shift `.pop()` compaction, and `with region:` arena allocation + `return` heap promotion.
  - **Pythonic Slicing & Negative Indexing**: `xs[-1]`, `xs[-1] = v`, `s[-1]`, `xs[start:stop:step]`, and `s[start:stop:step]` (`s[::-1]`).
  - **Smart Two-Tier Adaptive Type Engine & 24-Byte `%ArchxAny`**: Whole-function `analyze_adaptive_types` pass + unboxed 24-byte `%ArchxAny` (`{ i64 tag, i64 w1, i64 w2 }`), `is` / `is not`, `type(x)`, and Suite 5 (`dict_bench.*` & `dict_dynamic.archx.lang`).

## `v0.6.0` — Milestone 6: 1:1 Pythonic Syntax, Console I/O, `float`, `class` Methods & Suite 4 Benchmark
- **Added**: 1:1 Pythonic syntax (`def`, `class`, `self` methods, script mode, `float`, `range`, `enumerate`, `f"..."`, `print(sep, end)`, `input()`, `//`, `**`, `a if c else b`, `in`/`not in`, list & string methods, LEGB soft built-ins) and Suite 4 (`nbody_float.*`).

## `v0.5.0` — Milestone 5 + Safety Hardening & Multi-OS Modularization
- **Added**: Value `struct`s + transparent AoS-to-SoA planarization, scoped `region:` 64 KB bump arenas + escape checker + `return` heap promotion, 16-byte German/Umbra prefix-SSO `str`, recursive RAII, ASan+LSan CI, Suite 3 (`composite`), modular `src/codegen/`, and 3-OS CI.

## `v0.4.0` — Milestone 4: Safe Arrays & Bounds-Check Elision
- **Added**: `[T]` arrays, `elif`, compound assignments, range-guarded `for` & strided `while` elision, and Suite 2 (`arrays`).

## `v0.3.0` — Milestone 3: Loops & Scalar Benchmarks
- **Added**: `while`, `for i in a..b:`, `break`, `continue`, SSA `VarStorage::Imm`, and Suite 1 (`primes`).

## `v0.2.0` — Milestone 2: Booleans & Conditionals
- **Added**: `bool`, `if` / `else`, comparisons, and short-circuit `and`, `or`, `not`.

## `v0.1.0` — Milestone 1: Core Compiler
- **Added**: Indentation-aware lexer, recursive-descent parser, `func`, `let`, `return`, `print`, textual LLVM IR backend, and `clang -O2` driver (`14 KB` stripped).
