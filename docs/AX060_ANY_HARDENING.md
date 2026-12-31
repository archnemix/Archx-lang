# AX-060 — `any` tier-2 hardening

This note records the design comparison, the safe option selected per dialect, and the verification
evidence for AX-060. The work was done in `src/codegen/any.rs`,
`src/codegen/runtime_hash_any.rs`, the new focused runtime generators
`src/codegen/runtime_any_err.rs` and `src/codegen/runtime_any_ops.rs`, plus `src/codegen/fn_values.rs`,
`src/codegen/slicing.rs`, `src/codegen/ownership.rs`, `src/codegen/runtime_exc.rs`,
`src/codegen/ir_text.rs`, `src/codegen/state.rs`, `src/codegen/mod.rs`,
`src/codegen/runtime_py.rs`, and `tests/any_hardening.rs` (with the AX-023 IR test updated for
checked overflow).

## 1. Problem statement (what was actually broken)

Before this change the Tier-2 `%ArchxAny` runtime:

* called a location-less `@archx_type_fail(ptr)` that printed `archx runtime panic: TypeError: ...`
  to stdout and exited 101 in **both** dialects — compat could not catch a dynamic `TypeError`, and
  the failure carried no source line/column;
* had generic arithmetic/compare holes recorded by AX-023: `int / int` returned `int` instead of
  float true division; `bool & bool` returned `int`; `str < str` trapped; float `%` produced `+0.0`
  where CPython requires the divisor's `-0.0`; `list + list` had no concat arm;
* wrapped `i64` arithmetic silently in the guarded fast path and in the runtime helper (unsafe in
  both dialects: native promises trapping `i64`, compat promises CPython results);
* masked shift counts in the fast path even under compat (so `1 << 70` gave `64`), and did not
  reject negative shift counts;
* rejected boxing structs/enums into `any`, so dynamic `isinstance(x, UserType)` could never be
  true and dynamic `type(x)` could never name a user type; moreover `type(e)` for a caught
  exception always reported the static base name `Exception`.

## 2. Approaches considered (including LLVM/IR strategies)

### 2.1 Error reporting and source spans

| Option | Verdict |
|---|---|
| Keep `@archx_type_fail` panic | **Rejected**: no span, not catchable in compat, wrong exception class. |
| Inline every type check and error message at each call site | **Rejected as primary strategy**: duplicates dispatch logic and bloats code; kept only for compile-time-known unbox guards. |
| LLVM `invoke`/`landingpad` + personality / `uwtable` | **Rejected**: requires unwinding runtime/personality per OS (Itanium vs SEH), changes every call to `invoke`, conflicts with AX-047's no-unwind/`nounwind` helper design and explicit RAII cleanup; source location would still need metadata. |
| `setjmp`/`longjmp` | **Rejected** (already rejected in AX-047): skips RAII/`finally`, indeterminate locals at `-O2`. |
| Hidden result ABI (return exception pointer every dynamic op) | **Rejected**: changes helper signatures/ABI and adds overhead on the success path. |
| Global current-span slot (non-TLS) | **Rejected**: data race if threads arrive; not reentrant-safe. |
| **Thread-local packed span + compat pending-exception slot + native trap helper** | **Chosen**. `@__archx_any_loc = linkonce_odr thread_local global i64` stores `line << 32 | col`. Compat helpers call `@archx_any_fail(kind, msg)`, which builds a `%ArchxExc` and stores it in the existing `@__archx_exc_pending`; the call site's existing `emit_exc_check` pushes the traceback frame and runs RAII/`finally` cleanup. Native helpers call the same fail entry point, which prints `archx runtime panic: <file>:<line>:<col>: <Class>: <message>` and exits 101. The source file is embedded per module. Loc stores are omitted in compat (traceback frames already carry line numbers). |

Cold-path messages are produced by a generated `@archx_any_error_msg(pattern, a, b)` table
(CPython-shaped operand/compare/index/len/membership templates resolved through
`@archx_any_type_name`). It runs only after an error and drops every temporary string. Compat
uncaught dynamic failures now use the normal traceback (exit 1), while native keeps exit-101 traps.

### 2.2 Dynamic dispatch / LLVM IR shape

* **Monolithic hand-written IR** (the original): compact but hard to extend; adding branches by
  hand caused duplicate-SSA/phi bugs (the v0.9.1 `%` bug class). **Partially retained** for
  lifecycle helpers (drop/clone/hash/print) where the logic is simple and fixed.
* **Fully inline per-expression lowering**: maximal constant folding and no helper call, but huge
  code growth for every dynamic op and duplicates semantics. **Rejected.**
* **Guarded monomorphic fast path + generic deopt helper** (AX-023): kept (it is the performance
  contract), but strengthened for safety:
  * `int + int`, `int - int`, `int * int` fast paths now use
    `@llvm.s{add,sub,mul}.with.overflow.i64` and branch to the generic helper on overflow: compat
    promotes to the bigint tier, native traps. No silent wrapping.
  * `bool`/floats/heterogeneous operands deopt; so do `<<`, `>>`, `/`, `//`, `%`, `**` (arbitrary
    precision shifts and negative-count checks cannot be expressed by a masked machine shift).
  * Integer `&`, `|`, `^` stay a single instruction (cannot overflow); bool/bool goes through the
    generic helper to return `bool`.
  * The generic fallback helpers (`@archx_any_binop`, `@archx_any_cmp`, `@archx_any_eq`,
    `@archx_any_in`, unary/unary-invert, indexing/length) are now **generated from Rust** so every
    SSA name is unique, control flow is explicit, and dialect branches are visible in one place.
* **LLVM fast-math / nnan / nsz** for float `%`/comparisons: **Rejected** — breaks CPython bit
  identity and NaN/signed-zero semantics. IEEE `frem`/`fadd`/`fcmp` and explicit sign-of-zero
  correction are used instead.
* **Tagged values**: the existing 24-byte `%ArchxAny { i64 tag, i64 w1, i64 w2 }` is retained.
  Tags 0–9 keep their meaning; **tag 11** is added (tag 10 is the compat tuple) for boxed user structs/enums with a stable
  FNV-1a type id in word 2 and a heap/region cell holding the aggregate inline.

### 2.3 Boxing user types / `isinstance` / `type(x)`

* Rejecting user types forever (old): **Rejected** — fails the work order requirement.
* Global type registry / GC metadata: **Rejected** — cross-module linkage and lifecycle complexity.
* **Tag 11 + stable hash id + per-type drop/clone helpers + runtime switch dispatchers**:
  **Chosen**. Boxing allocates a cell (heap tag 1 or region tag 2), moves/clones the owned aggregate
  into it, and stores the type id in word 2. `isinstance(any, UserType)` is a tag+id comparison;
  `archx_any_type_name` switches on the id to the user type name; unboxing checks tag+id and clones
  the payload so the `any` keeps its own copy. `any_drop`, `any_clone` and `any_print` handle tag
  10. Per-type drop/clone helpers are pre-emitted by `prepare_any_user_helpers` only when the
  module actually uses `any`. `type(e)` for caught exceptions calls the new
  `@archx_exc_type_name(ptr)` helper over the exception's kind id.
* Compat dynamic `isinstance(True, int)` now returns `true` (Python's bool/int subclass model in
  the dynamic tier); static Archx types keep their documented strict model.

### 2.4 Arithmetic semantics per dialect

| Area | compat (CPython contract) | native (Archx contract) |
|---|---|---|
| `i64 + - *` overflow | promote through `@archx_bigint_*`, box as tag 2/8 | trap: `OverflowError: integer overflow` with span |
| `/` | true division → float; exact `@archx_i64_div_to_f64` | same true division → float |
| `//`, `%` ints | CPython floor semantics; `MIN // -1` promotes/overflows; `MIN % -1 == 0` | floor semantics; overflow trap on `MIN // -1` |
| `%` floats | floor-mod sign correction incl. `-0.0` | IEEE `frem` (documented native divergence) |
| `**` | negative int exponent → float; non-negative int → bigint growth; `0 ** neg` → `ZeroDivisionError`; finite overflow → `OverflowError` | negative integer exponent traps; non-negative exponent checked trap on overflow; `0.0 ** neg` IEEE/static semantics |
| shifts | arbitrary precision via bigint (`1 << 70` = 2^70); negative count → `ValueError` | masked count `&63` (static native contract) |
| sequences | `str+str`, `list+list`, `str/list * int`, set algebra (`-`, `&`, `|`, `^`) | same compact/safe implementations; errors trap with span |
| bitwise | int/bool; `bool op bool` returns `bool`; big-int bitwise explicitly errors (no silent wrong result) | int/bool only; checked where applicable |
| comparisons | exact int/float/bigint (`@archx_cmp_i64_f64`, bigint cmp); NaN predicates; str lexicographic; list lexicographic; set subset/superset; otherwise `TypeError` | same numeric/container comparisons; failures are trapped with span |
| bool truth | `True/False`; bool is numeric in dynamic ops | `true/false` repr; same dynamic numeric coercion |
| failures | catchable `TypeError`/`ZeroDivisionError`/`ValueError`/`IndexError`/`KeyError`/`OverflowError` via pending slot | exit-101 `archx runtime panic: file:line:col: Class: message` |

Unsafe options removed before implementation: silent wrapping `add/sub/mul`, masked-compat shifts,
ignoring wrong operand types, returning wrong exception classes, treating float `%` as plain
`frem` under compat, dropping the sign of zero in float `%`, unspanned panics, unchecked user-type
payload access (type-id guard before load), and shallow byte-copying of user payloads with owned
fields (per-type deep clone/drop helpers are used).

## 3. Verification evidence

Environment: Windows x86_64, `rustc 1.101.0`, `clang 22.1.8` (zig-bundled), CPython 3.14.11.
Commands run with the work-order environment variables (`ARCHX_CC`, `ARCHX_ZIG_EXE`, PATH).

### 3.1 Deterministic 10,000-expression differential fuzz

`tests/any_hardening.rs::any_10k_fuzz_matches_cpython` generates a fixed 10,000-case transcript
using a small LCG over 24 atom values (`None`, bools, bounded ints, floats, strings, lists, dicts,
a set, including empty containers) and 22 dynamic operators (`+ - * / // % ** & | ^ << >> == != < >
<= >=`, unary `-`, `~`, `in`, `not`) inside a loop over dynamic `%ArchxAny` values. Both CPython
and Archx run the same source; exception outcomes print the exception class (`type(e)` normalized
from CPython's `<class 'X'>` to `X`), successful outcomes print the value. Results: **10,000/10,000
lines match; 6,070 error cases and 3,930 successful cases; zero divergences** (debug compiler build
on the work-order machine; runtime of the native binary about 0.14 s, compile about 4 s). Complex
numbers from negative-float base with float exponent are excluded from the generator because Archx
has no complex type; exponent selection is remapped to an integer/bool/None atom for `**`.

Focused bigint/float edge cases (`2**100`, `2**60*1024`, mixed exact `2**53+1` comparisons,
`~`/unary on bool and bigint, `div`/`mod` of bigints, signed-zero float `%`) are separately checked
byte-for-byte against CPython in `any_bigint_and_float_edge_cases_match_cpython`.

### 3.2 Focused tests (`tests/any_hardening.rs`: 6 passed)

* `any_10k_fuzz_matches_cpython` — described above.
* `any_dynamic_errors_are_catchable_with_traceback_and_native_spans` — compat dynamic errors are
  catchable exceptions with CPython class parity and pinned CPython-shaped messages; uncaught
  compat error prints a real traceback (`File "uncaught.archx.lang", line 9/6/3`,
  `TypeError: unsupported operand type(s) for -: 'str' and 'int'`, exit 1). Native trap prints
  `archx runtime panic: nat_err.archx.lang:3:<col>: TypeError: ...` (exit 101) and dynamic overflow
  prints `nat_ovf.archx.lang:3:<col>: OverflowError: integer overflow`.
* `any_isinstance_type_and_user_types` — dynamic `isinstance`/`type()` for struct/class/enum user
  types, owned-payload user types, builtins, tuple/list distinction, `type(e)` exception name, and
  native user-type round-trip.
* `any_compat_and_native_dialect_semantics_are_explicit` — compat vs native float `%`, bigint
  growth vs trap, and arbitrary-precision vs masked shifts on the same source shapes.
* `any_bigint_and_float_edge_cases_match_cpython` — byte-identical to CPython.
* `any_ir_has_checked_fast_path_and_spanned_failure_runtime` — IR asserts checked
  `@llvm.smul.with.overflow.i64`, deopt edge, formatter/location helpers, and no reachable
  `@archx_type_fail` call.

### 3.3 Existing suites re-run

| Suite | Result |
|---|---|
| `cargo test --bin archx` | 119 passed |
| `cargo test --test any_hardening` | 6 passed |
| `cargo test --test exceptions` | 6 passed (all 12 CPython exception programs byte-identical) |
| `cargo test --test numeric_semantics` | 4 passed |
| `cargo test --test conformance` | 1 passed: 99/99 reproducible probes match CPython, 25 documented gaps |
| `cargo test --test function_values --test result` | 9 + 7 passed |
| `cargo test --test stdlib_collections_string_json` | 7 passed |
| `cargo test --test cli any_specialization` | 2 passed (AX-023 fuzz + updated checked-overflow IR test) |
| `cargo test --test cli adaptive_any` | 1 passed |
| `cargo test --test cli full_tour` | 2 passed |
| `cargo test --test cli dict_key_error_and_dynamic_type_error_panic_cleanly` | 1 passed |
| `cargo test --test cli pythonic_syntax_loops_classes_floats_fstrings_and_methods` | 1 passed |
| `cargo check` | clean, zero warnings |

### 3.4 Speed measurement (safe fast path retained)

20M-iteration homogeneous `any` accumulation (`def loop(total, n): while i < n: total += 1` with an
untyped `total`) vs the same function with `total: int`, both compiled by the work-order compiler
(clang `-O2`, Windows host, wall clock median of 5 runs including process startup):
dynamic `any` **~74 ms** vs statically typed **~22 ms**. The checked-overflow fast path still runs
at register speed with no runtime helper call; the residual over static is the loop-carried tag
check plus overflow branch, the deliberate cost of removing silent wrapping.

## 4. Remaining limitations

* **Complex numbers**: not represented; negative-float base with non-integral float exponent has no
  CPython-compatible result (omitted from the fuzz pool).
* **String `%` formatting**: generated `%` handles no-conversion format strings with list/dict
  operands (returns the format) and otherwise raises `TypeError: not all arguments converted
  during string formatting`; conversion specifiers (`%s`, `%d`, `%r`, …) are not implemented in the
  dynamic `any` runtime. All other binary/unary operators are complete.
* **Big-int bitwise** (`&`, `|`, `^` on heap bigints) is rejected with a descriptive `TypeError`
  rather than silently truncating; big-int shifts/arithmetic/comparisons are supported.
* **Dynamic `str()`/`repr()` of containers** (`archx_any_to_str`) still falls back to the type name
  for list/dict/set/function; `print(any_value)` does render containers, strings with compat
  quoting inside containers, empty `set()`, and user types as `<Name>`.
* **User-type dynamic equality** uses box identity/type id (no structural deep compare); dynamic
  method calls on user types are still static-only. User structs/enums can be boxed, cloned,
  dropped, printed, `type()`-inspected and `isinstance`-checked.
* **Tuples in `any`** retain the existing boxed-list cell representation (tag 5); static
  `type((1,2))` is `tuple`, but a tuple passed through `any` is indistinguishable from a list.
* Exact wording of a few error messages (KeyError key repr, unhashable-key phrasing, callable
  wording) is close to but not identical to every CPython version; the exception class, span and
  control-flow behaviour are CPython-compatible and the 10k fuzz compares exception classes and
  values.
