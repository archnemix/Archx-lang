# AX-049 — First-class function values and `Fn[...]`

This note records the design, the alternatives considered, the safety reasoning, and the
measured evidence for AX-049. The implementation lives in `src/codegen/fn_values.rs` plus the
generics/lambda pass, parser type grammar, ownership/any runtime hooks, and `tests/function_values.rs`.
Shared summary documents are intentionally left for the release consolidation.

## What was added

* `Type::Fn { params, ret }` with native surface syntax `Fn[[int, str], bool]`,
  `Fn[(int, str), bool]`, `Fn[int, bool]` (one-parameter shorthand), and `Fn[[], None]` for a
  zero-argument void function. Compat code infers function types for lambdas and named function
  references; typed annotations also work there.
* Named functions used as values (`f = sq`), lambdas assigned, passed, returned from functions,
  stored in lists, captured by other lambdas (`lambda y: f(y)`), copied, reassigned, and called
  indirectly (`f(4)`), including from untyped compat parameters (`def apply(f, x): return f(x)`).
* Higher-order calls: `apply(lambda x: x+1, 4)` matches CPython; `map`/`filter` accept function
  values (named, lambda, local `Fn`/`any` variable); `sorted(..., key=...)` accepts lambdas,
  builtins such as `len`, and typed named/local function values.
* Reference-counted closure environments, deterministic RAII drops, cloning on copy/return,
  environment destructors for owned captures, and `%ArchxAny` tag 9 support so compat's dynamic
  `any` can carry/call function values safely.
* `tests/function_values.rs` (acceptance/CPython comparisons, native `Fn`, IR evidence,
  ownership/lifetime stress, diagnostics, runtime guards, `-O1` clang stress, conditional ASan
  stress) and conformance probes `116`–`118`; probe `079` (`key=len`) now passes.

## Representation chosen

Every first-class function value is **one pointer** to an environment object whose header is:

```llvm
{ i64 rc, ptr typed_thunk, ptr any_thunk, ptr drop_fn, i64 sig_id, capture... }
```

* `rc < 0` → immortal static environment; named functions and captureless lambdas point at a
  `private constant` header (zero heap allocation). `rc >= 0` → ordinary reference count.
* `typed_thunk(ptr env, params...) -> ret` is the fast `fastcc` indirect-call ABI. A named
  function's thunk forwards to its existing mangled `fastcc` symbol. A lambda's thunk unpacks
  captures from the environment and forwards to the lifted `__ArchxClosure_N` body (whose leading
  parameters remain the captures).
* `any_thunk(ptr env, i64 argc, ptr args_any) -> %ArchxAny` is emitted once per distinct `Fn`
  signature. It checks arity, unboxes each argument with the normal dynamic type guards, calls the
  typed thunk, checks the compat pending-exception slot, and boxes the return value.
* `drop_fn` drops owned capture fields and frees the environment when the count reaches zero.
* `sig_id` is an FNV-1a 64 hash of the canonical `Fn[...]` type, checked when unboxing `any` back
  to a static `Fn[...]`, so a signature mismatch cannot corrupt a call.
* Compat dynamic calls from `any` use tag 9: `w1 = ptrtoint(env)`. The `any` drop/clone/eq/
  truthy/type-name/print/hash runtime paths understand tag 9. Non-boxable signatures (struct,
  enum, `Result`, raw pointers) still work on the statically typed `Fn[...]` path; their dynamic
  `any` thunk is a clean type-fail stub rather than a compilation failure or wrong ABI.

## Alternatives considered and eliminated

| Option | Safety | Speed | Flexibility | Verdict |
|---|---|---|---|---|
| Raw function pointer only (no env) | Cannot carry captures; casting a capture env through a bare pointer is UB | Fastest | None for lambdas / `apply` | **Eliminated** — fails acceptance, unsafe lifetime model |
| Stack-allocated capture struct | Dangles when a closure escapes/returns from its defining function (use-after-return) | No heap | Works only if non-escaping | **Eliminated** — memory-safety violation |
| Executable trampolines / GCC nested-function style thunks | Requires W^X executable memory or non-portable platform tricks; UB with optimizer | Fast calls | Platform-specific | **Eliminated** — not portable/safe, zero external runtime |
| LLVM `setjmp`/`longjmp` or EH-based unwinding for drops | Complex ABI, conflicts with AX-047 explicit CFG cleanup, optimizer hazards | Slow | Poor | **Eliminated** — AX-047 already chose explicit pending-exception CFG |
| Env as leading typed capture arguments only (old zero-heap lifting) | Safe for direct calls only; cannot store/pass a closure | Zero heap | No first-class values | **Retained only as inlined fast paths** (`key=lambda`, `map(lambda)`, `filter(lambda)`) |
| Deep-copy closure environment on every clone | Safe (no shared mutable env) | Copies strings/lists on every copy/pass | Good | **Rejected** — unnecessary copy cost; refcount is enough because captures are immutable-by-value snapshots and cycles cannot form |
| Refcounted heap env + static immortal env for captureless/named functions | No dangling pointers, deterministic free, no cycles; signature check guards `any` unboxing | One heap alloc per capturing closure creation; zero for named/captureless; typed call is a `fastcc` indirect call | Full first-class support | **Chosen** |
| Box all function values as fat `{fn, env}` pairs directly in `any` | Pair is 2 words; `any` has 2 payload words, but dynamic calls need a signature-specific adapter; storing raw env ptr with tag 9 plus header metadata avoids duplicating headers | Similar | Needs signature checking | **Eliminated in favor of single env pointer + header** |
| Compat monomorphize every untyped `apply`/`map` call site | Would avoid boxing but changes compat's dynamic parameter contract and duplicates code per call shape | Faster for some | Breaks untyped-dynamic compat flexibility | **Rejected for compat**; native uses static `Fn[...]` directly |
| `fastcc` vs C calling convention for internal thunks | `fastcc` matches the existing Archx ABI, no mismatch; C ABI values need platform-specific coercion | `fastcc` is better for internal calls | C `extern "C"` raw pointers remain outside first-class `Fn` (explicit diagnostic) | **Chosen**: `fastcc` for internal thunks; C externs rejected as values |

Additional LLVM choices: no `readnone`/`noalias` attributes are claimed on user thunks (compat can
raise and captures can be dropped), `nounwind` is not asserted broadly, and the environment is
addressed with `getelementptr inbounds` on a literal header/struct type. No `invoke`/`landingpad`
is emitted; dynamic Any thunks participate in the AX-047 pending-exception CFG.

## Dialect fit

* **Native (`Fn[...]`)**: purely static, unboxed single-pointer value, typed `fastcc` indirect
  call through `env->typed_thunk`, zero runtime checks per call, static environments for named
  functions and captureless lambdas. Verified LLVM `-O2` devirtualizes/inlines the typed indirect
  call when the function value is locally known.
* **Compat (Pythonic)**: inferred `Fn[...]` values where signatures are known (lambdas/named
  functions/typed functions), and tag-9 boxed callables when values flow through untyped `any`
  parameters/results. The erased `any_thunk` gives CPython-compatible "pass any callable to an
  untyped function" behavior with runtime arity/type guards, while `map`/`filter` and `key=`
  lambda fast paths stay inlined.

## Evidence

* `tests/function_values.rs`: 9/9 passed (including CPython byte-for-byte acceptance, IR
  structure assertions, `-O1` clang stress; ASan case skips honestly because the host zig-clang
  has no ASan runtime).
* `cargo test --test conformance`: 123 probes, 98 matched CPython, 0 diverged, 25 documented
  xfails, 0 xpasses; probes `116`–`118` added and `079` un-xfailed.
* `cargo test --bin archx`: 117/117 passed.
* `cargo test --test result --test exceptions`: 13/13 passed.
* `cargo test --test cli`: 144 passed, 3 environment-specific LTO/linker failures
  (`lld-link` undefined symbols from the zig toolchain) unrelated to function values.
* Micro-probe (native, 20M iterations, clang `-O2`, median of 5 warm runs):
  direct call ~85 ms; typed `Fn` variable ~74 ms; captureless lambda ~131 ms; capturing lambda
  (one heap env, still an indirect call in optimized IR) ~159 ms. Optimized IR for direct,
  `Fn`, and captureless lambda contains no remaining indirect call; the capturing closure retains
  the expected `malloc` + indirect call + `archx_fn_drop`/`free`. Compat dynamic `any` call loop
  (2M iterations) ~41 ms (box/unbox + `any_thunk`), i.e. noticeably slower per call than the
  statically typed native path, which is why native does not box `Fn[...]`.

(These timings are host/VM-noisy; the structural IR observation and safety proofs are the primary
evidence, not the wall-clock numbers.)

## Known limitations (honest scope)

* **Not full AX-050 closures/nested `def`.** Lambdas capture free variables **by value at closure
  creation** (owned captures are cloned into the env; scalar captures copied). There is no shared
  mutable cell, so Python late-binding differences exist when a captured variable is reassigned
  after closure creation, and loop-created lambdas capture the per-iteration value rather than
  CPython's final loop cell. Nested `def` syntax is still rejected (conformance `015` remains
  xfail). This is intentional for AX-049's safe capture environments.
* Builtin functions are callable in `map`/`filter`/`key=` special forms (`map(str, xs)`,
  `key=len`) but not every builtin is a first-class value (`f = len` is not supported yet).
* `extern "C"` functions are rejected as first-class values (explicit diagnostic); bound methods,
  generic functions as values, and omitting trailing default arguments through a `Fn` value are
  not supported (a `Fn` call requires the declared arity).
* Compat `sorted(key=user_function)` requires a typed user function signature so the key type is
  statically sortable; untyped compat functions return dynamic `any` and are rejected for keyed
  sorting. `map`/`filter` over an untyped `any` iterable remains the pre-existing iterable-type
  limitation.
* Printing a function value renders `<function>` (both static and boxed); it does not reproduce
  CPython's address-bearing repr, which is outside the deterministic-output conformance set.
* ASan/LSan could not be run on this host because the zig-provided clang has no ASan runtime (the
  test detects this and skips with a message); `-O1` clang compilation/run and IR drop-helper
  inspection are run instead.
