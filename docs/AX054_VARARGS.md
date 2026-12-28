# AX-054 — `*args`, `**kwargs`, keyword-only `*`, and call unpacking

This note records the design, the alternatives considered (including LLVM/codegen calling
conventions and packed-representation choices), the safety reasoning, and the measured evidence
for AX-054. The implementation lives in `src/codegen/varargs.rs` plus the parser parameter/call
grammar, `FuncSig`/`Gen_func` lowering, the dynamic `any` tuple tag, and `tests/varargs.rs`.
Shared summary documents are intentionally left for release consolidation.

## What was added

* **Function definitions** (top-level `def`/`fn`/`func`):
  * `*args` (compat: dynamic tuple bound to `any`; native: typed `list[T]`, or `list[any]` if
    unannotated). In native `*args: T` means the element type is `T`.
  * `**kwargs` (compat: `dict[str, any]`; native: `dict[str, T]` where `T` is the annotation or
    `any`). A `**kwargs: T` annotation is the value type.
  * bare `*` keyword-only parameters (`def f(a, *, b=2)`), plus keyword-only parameters after
    `*args`, with defaults and keyword-only missing/duplicate checks.
  * Parser rules: `*args`/`**kwargs` cannot have defaults; parameters cannot follow `**kwargs`;
    only one `*`/`*args`; bare `*` must introduce at least one keyword-only parameter.
* **Calls**:
  * `f(*xs)` with static literals (`*[...]`, `*(...)`), typed lists, tuples, and dynamic
    `any` list/tuple values.
  * `f(**d)` with static dict literals (`**{...}` with string keys), typed dicts
    (`dict[str, T]`, `dict[any, T]`), and dynamic `any` dicts. Non-string keys fail with a
    `TypeError` (compat) / type-fail trap (native).
  * Combined positional, `*args`, named keywords, `**d`, defaults, keyword-only parameters and
    multiple `**` dictionaries, in source order.
  * `print(*xs, sep=..., end=...)` dynamic unpacking; literal `*[...]` / `**{...}` expands for any
    direct call/builtin before dispatch.
  * Forwarding: `def f(*args, **kw): return g(*args, **kw)` works in both directions.
* **Errors**:
  * Static calls: compile-time diagnostics for duplicate parameter values, unexpected keywords,
    missing required arguments, too many positional arguments, keyword-only passed positionally,
    and non-mapping `**`.
  * Dynamic calls: runtime `TypeError` (compat, catchable by the existing `try`/`except`
    pending-exception CFG) or `@archx_type_fail` trap (native) for duplicate/unexpected/missing/
    too-many arguments, non-string keys, non-mapping `**`, and incompatible dynamic values.
* **Representations/ownership**:
  * Compat `*args` is a **tag-10 dynamic tuple**: a 24-byte cell holding `%ArchxVec` of
    `%ArchxAny`, allocated with the same ownership tag scheme as boxed lists. The `any` runtime
    handles tag 10 in drop, clone, print (parentheses + single-element trailing comma), `len`,
    indexing, iteration, truthiness, `in`, equality, `type()` and `isinstance(..., tuple)`.
  * Native `*args` is an ordinary typed `list[T]` (`%ArchxVec` fastcc parameter) and native
    `**kwargs` is an ordinary `dict[str, T]` handle. No new LLVM struct/ABI type is introduced.
  * Packed containers and runtime fixed-argument slots live in a dedicated RAII scope owned by
    the call expression; they are dropped immediately after the callee returns, and on every
    error/exception edge through the existing AX-047 cleanup. Callees borrow these arguments
    using the same conventions as ordinary parameters (mutating/assigning clones them into an
    owned slot; returning a heap value clones).
  * `tests/varargs.rs` (9 tests, including 10+ CPython-differential call shapes, runtime error
    matching, static diagnostics, native typed lowering, ownership stress, IR evidence, clang
    `-O1` verification and conditional ASan) and conformance probes `017`, `018`, `122`–`124`.

## Alternatives considered and eliminated

| Option | Safety | Speed | Flexibility | Verdict |
|---|---|---|---|---|
| C variadic ABI (`...` / `va_list`) for user functions | Type/arity erased; `va_list` ABI differs on Win64/x86-64/AArch64; easy to read the wrong argument | No packing in caller, but callee must walk an untyped list | Poor; no keyword names, defaults, or runtime type checks | **Eliminated** — ABI/lifetime hazard and cannot express Python binding |
| Monomorphize every variadic call into a fixed tuple/arity specialization | Safe, but code bloat and hidden call-shape explosion; cannot handle dynamic `*xs` length | Fastest for static shapes | Fails `*xs` from a runtime list and dynamic `**d` | **Eliminated** — fails acceptance flexibility |
| Fat `{ptr, len}` slice hidden parameters separate from packed container | Safe if borrowed, but caller must keep backing storage alive and callee would need new `Slice` type / indexing / drop rules | Avoids heap list allocation for native `*args` | Medium | **Rejected** — new ABI type touches ownership, type names, and printing; `list[T]` reuses the existing representation and clang can eliminate the allocation in optimized code |
| Callee owns and drops packed `*args`/`**kwargs` | Risk of double-free with caller temporaries/default temps if ownership transfer is missed; exceptions in callee need extra cleanup contract | Same | Medium | **Rejected** — caller-owned RAII scope is simpler and matches existing borrowed-parameter semantics |
| Pass a single dynamic frame (`list[Any] args, dict kwargs`) for *all* compat calls | Safe if container drop rules are right | Slower on every fixed-arity call; breaks existing fast paths and function-value thunks | High | **Rejected** — fixed calls keep the existing fast path; only variadic/dynamic calls pay for packing |
| Keyword arguments as `list[tuple[str, Any]]` | Safe | O(n) binding, no hash lookup | Poor repr/`len`/`in`/method compatibility | **Rejected** — existing SwissTable `dict[str, T]` gives O(1) lookup, insertion order, printing and the right Python mapping surface |
| Compat `*args` reuses list tag 5 | Safe, smallest change | Same | Wrong Python semantics (`print(args)` would show `[...]`, `isinstance(args, tuple)` false, tuple/list equality wrong) | **Eliminated** — added dynamic tuple tag 10 |
| Compat `*args` as a typed fixed `Type::Tuple` | Safe | No dynamic alloc for static arity | Can only represent one arity; no runtime list/tuple forwarding | **Eliminated** — fails `f(*xs)` |
| Dynamic binder as a generic runtime helper function | Would need boxing all args/results and cannot evaluate defaults in the caller's lexical scope; native typed params need per-signature unboxing | One helper call per dynamic call | Low for native typed/unboxed paths | **Rejected** — inline per-call CFG lets native slots stay typed and defaults stay call-site AST expressions |
| Silently truncating/ignoring extra args or keywords | Would hide bugs; violates CPython contract | Fast | Bad | **Eliminated** — static diagnostics + runtime checks |
| Let variadic functions be first-class `Fn[...]` values with the fixed-arity ABI | Thunk would forward wrong ABI/arity; unsafe ABI mismatch | N/A | Not required by AX-054 | **Rejected for now** — explicit diagnostic; `Fn[...]` has no parameter names/defaults/collectors |
| Cross-dialect variadic imports (`compat` importer of a `native` variadic `pub fn`, or vice versa) | Physical container ABI is `any`/`dict[str,any]` vs `list[T]`/`dict[str,T]`; mismatching would be silent UB | N/A | Only same-dialect imports (the common case) work | **Rejected** — compile diagnostic instead of ABI mismatch |

Additional LLVM/codegen choices: internal calls keep `fastcc`; `extern "C"` declarations are not
given variadic binders; native packed lists/dicts are ordinary LLVM values (no new struct), and
compat dynamic tuples use the existing 24-byte cell layout so allocator tags and region-aware
drop/clone logic stay uniform. No `nsw`/`noalias` claims are added on binder loads/stores; all
mutable binder state is in entry-block `alloca`s; every branch target is emitted with the existing
`next_label`/`start_block` discipline so LLVM dominance holds (verified under clang `-O1`).

## Dialect fit

* **Native (`fn`)** — `*args: T` lowers to an unboxed typed `list[T]` parameter and
  `**kw: T` to `dict[str, T]`; static calls pack arguments directly into those containers with no
  `any` boxing. Calls with dynamic `*xs`/`**d` still work through a typed slot binder that unboxes
  each value once at the call site. Struct/Result values remain valid in statically expanded
  calls, but dynamic `*`/`**` of non-boxable values is rejected because `any` cannot carry them.
  `*args` is a list, not a Python tuple, which is the dialect-appropriate mutable/list view.
* **Compat (`def`)** — `*args` is a dynamic tag-10 tuple and `**kwargs` a `dict[str, any]`;
  all values are boxed in `%ArchxAny` and runtime binding reproduces CPython's acceptance/error
  behavior, catchable via `try`/`except TypeError`. Static literal shapes still bind at compile
  time and skip the runtime CFG.

## Evidence

* `cargo test --test varargs`: 9/9 passed.
  * `compat_varargs_kwargs_and_call_shapes_match_cpython` — 20+ call shapes (defaults, `*args`,
    `**kwargs`, keyword-only, `f(*xs)`, `f(**d)`, combined, forwarding, `print(*args)` and
    identity/return) compared byte-for-byte with CPython.
  * `compat_binding_runtime_errors_match_cpython` — runtime duplicate/unexpected/missing/
    too-many/non-string-key errors in `try`/`except TypeError`, byte-for-byte with CPython.
  * `static_call_binding_errors_are_diagnostics` — compile-time duplicate/unexpected/missing/
    too-many/keyword-only/star-too-many/non-mapping/first-class diagnostics.
  * `native_typed_varargs_kwargs_and_dynamic_unpack` — typed native `list[int]`/`dict[str,int]`
    parameter lowering, defaults, keyword-only, dynamic `*xs` and `**d`, and `print(*args)`.
  * `ownership_returns_and_stress_match_cpython` — returning packed tuples/dicts and 120
    loop iterations with strings/lists through dynamic `*`/`**`, matching CPython.
  * `ir_shows_tuple_tag_dict_binding_and_runtime_helpers` — IR contains tuple tag 10,
    `@archx_any_len`/`@archx_any_get_idx`, `@archx_dict_lookup_str`, `@archx_str_eq` and RAII
    drops.
  * `dynamic_binder_ir_passes_clang_o1` — emitted IR compiles cleanly and runs under clang
    `-O1` (including the exception/duplicate path).
  * `varargs_asan_stress_when_available` — conditional ASan/LSan stress (skips honestly if the
    host clang has no ASan runtime, as on this Windows zig-clang host).
* `cargo test --bin archx`: 119/119 passed (zero warnings in `cargo check`).
* `cargo test --test conformance`: 127 probes, 104 matched CPython, 0 diverged, 23 documented
  gaps, 0 xpasses; probes `017`/`018` un-xfailed and `122`–`124` added.
* `cargo test --test function_values --test result --test exceptions`: 9/9 + 7/7 + 6/6 passed.
* `cargo test --test libraries --test package --test numeric_semantics`: 6/6 + 10/10 + 4/4
  passed.
* Micro-probe (clang `-O2`, median of 5 warm runs, host-noisy):
  * Native 3,000,000 fixed 3-arg calls: ~36.1 ms; native variadic `*args: int` with the same
    body: ~33.6 ms (both 18,000,000 result). The packed list allocation is optimized away/inlined
    by clang for this static shape; structural IR is the primary evidence.
  * Compat 500,000 fixed 3-arg calls: ~53.4 ms; compat variadic `*args` (tuple pack + dynamic
    `any` indexing): ~361.0 ms (~6.8x). This is why native keeps the typed `list[T]` fast path
    and compat only pays dynamic packing for Pythonic variadic calls.
* A two-module native import test (`pub fn total(*args: int)` imported and called statically and
  with dynamic `*xs`) compiled and produced `3 6`.

## Known limitations (honest scope)

* `*args` compat values support iteration, `len`, indexing, truthiness, equality, `in`, `print`,
  `type`/`isinstance` and forwarding; tuple slicing, `tuple.count`/`index`, tuple hashing, and
  `str()`/f-string formatting of dynamic containers (pre-existing `any` formatting gap) are not
  implemented. `max(*xs)`/`min(*xs)`/`sum(*xs)` support literal `*[...]` expansion but not a
  dynamic list variable; `print(*xs)` is supported dynamically (without `file=`).
* `print(**d)` with a dynamic dict is not supported (`**{...}` literal expands).
* Lambdas and `class`/`struct` methods cannot declare `*args`/`**kwargs` (methods still reject
  the syntax; top-level functions are the AX-054 scope). Variadic `pub fn`s are rejected as
  C-ABI library exports and cannot be used as first-class `Fn[...]` values.
* Variadic generic functions preserve parameter kinds through monomorphization, but implicit
  type-argument inference for a generic `*args: T` is not specifically handled; use explicit type
  arguments or non-generic variadics.
* Dynamic `*` requires a list, tuple, or dynamic `any` value implementing `len`/index (strings,
  dicts and sets as star iterables are rejected); dynamic `*` boxes values through `any` so
  non-boxable structs/enums/Result payloads require a statically expanded literal call.
* Cross-dialect imports of variadic functions are rejected to avoid an ABI mismatch; same-
  dialect local/imported variadics work.
* Defaults are still evaluated at the call site when omitted (existing Archx semantics); the
  runtime binder evaluates a default lazily only on the missing-argument branch.
* Runtime `TypeError` messages are CPython-shaped (e.g. `f() got multiple values for argument
  'a'`, `missing required argument: 'a'`, `keywords must be strings`) but dynamic key names/counts
  are not interpolated into every message.
