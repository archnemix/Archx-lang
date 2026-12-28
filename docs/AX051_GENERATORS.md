# AX-051 — `yield` generators and `yield from`

Status: implemented for **compat** Pythonic generator semantics, and usable from **native**
modules through explicit dynamic (`any`) generator values. See "Limitations" below for the
deliberate scope boundaries.

## Why LLVM coroutines (approach comparison)

`yield` splits a function into many entry points that share its locals, loops, temporaries,
cleanups, and `try` frames. Four lowering strategies were considered:

| Approach | What it means | Assessment |
|---|---|---|
| **LLVM coroutine intrinsics** (`llvm.coro.id/alloc/begin/save/suspend/end/free/promise/done/resume/destroy` + `presplitcoroutine`) | Keep one ordinary LLVM function body; every `yield` is a `coro.suspend`. LLVM's CoroEarly/CoroSplit passes emit the heap frame and the explicit `resume`/`destroy` state-machine functions and spill every live SSA value/local into the frame. | **Chosen.** The hosted clang 22.1.8 runs the coroutine pipeline (verified end-to-end at `-O0`, `-O1`, and ASan). The existing Archx statement/expression/ownership lowering is reused unchanged, so loops, branches, nested calls, `try`/`except`/`finally`, regions, RAII drops, and expression temporaries all stay correct across suspension. No bespoke liveness analysis is needed. |
| Explicit heap state-machine struct (hand-written `switch(state)`) | Rewrite every statement sequence into switch cases, move all locals into struct fields, spill every live SSA temp at every yield, duplicate cleanup per state. | Rejected. The Archx backend emits long-lived SSA temporaries and per-scope cleanup; doing liveness + spilling correctly by hand in every statement/expression lowering would be a large, fragile change with high UB/leak risk and would not support arbitrary `try`/`finally` interleavings for free. |
| CPS / outlined function per yield | Continuation closures past each yield point. | Rejected. Heap allocation per suspension and per captured value, function-pointer/type explosion, and no clean way to keep structured `for`/`try` cleanup and `Break`/`Continue`/`Return` semantics. |
| C++-style coroutine ABI via external compiler frontend | Generate C++ source with `co_yield` and let clang lower it. | Rejected. Archx emits LLVM IR directly and must keep its own ownership/ABI/exceptions/error spans; the hosted toolchain has no C++ standard library headers, and this would introduce a second runtime ABI. |

### Unsafe approaches eliminated

* **Missing `presplitcoroutine` attribute** — without `attributes #0 = { presplitcoroutine }` on
  the generator definition, the coroutine passes skip the function and clang's backend aborts
  on the raw intrinsics. Every generator header carries `#0` and the module emits that attribute
  group exactly when it emits the generator runtime.
* **Raw/unowned frame memory** — `llvm.coro.alloc`/`coro.size` allocate the frame with `malloc`;
  both normal completion and the suspend destroy path converge on `llvm.coro.free` + `free`, so
  the allocation cannot leak. `coro.end` uses the single fallthrough return path required by the
  splitter.
* **Borrowed parameters outliving the call** — a generator call returns immediately and its body
  runs later. Parameters are cloned into coroutine-frame slots before the initial suspend, so a
  caller temporary (`f(gen("temporary"))`) can be dropped safely.
* **Shared generator identity / double-free** — a generator value is a reference-counted heap
  wrapper (`{ i64 rc, ptr frame }`) stored as dynamic `%ArchxAny` tag 13 (`word1 = ptr | 1`; tag 12 is reserved for AX-052 boxed class/trait handles).
  Cloning shares the state (matching CPython generator identity); dropping the last reference
  calls `llvm.coro.destroy` then frees the wrapper. The promise owns yielded/sent/returned values
  exactly once and clears fields when consumed.

## Design

### Representation

* Generator function physical ABI: `define ... ptr @fn(params) #0` — the ramp returns the raw
  coroutine frame handle after the initial suspend. Call sites wrap it with `@archx_gen_wrap`,
  producing `%ArchxAny { tag = 13, word1 = wrapper_ptr | 1, word2 = 0 }`.
* Coroutine promise (passed to `llvm.coro.id`, read by `llvm.coro.promise(frame, 16, false)`):
  `{ %ArchxAny yielded, %ArchxAny sent, %ArchxAny returned }`.
  * `yield expr` evaluates `expr` as an owned `%ArchxAny`, stores it in `yielded`, calls
    `llvm.coro.save` + `llvm.coro.suspend`; the expression result on resume is the cleared
    `sent` field (owned).
  * `yield from sub` loops on `@archx_gen_step(sub, sent, out)`, forwards sent values, yields
    each element outward, and on exhaustion reads the delegate's `returned` value via
    `@archx_gen_take_returned`. Non-generator delegates (`list`, `tuple`, `dict`, `set`, `str`)
    iterate through `@archx_any_iter_get` (dict/set yield keys, matching CPython).
* `@archx_gen_step(gen, sent, out) -> i1`: clones `sent` into the promise, checks
  `coro.done`, calls `coro.resume`, and either moves `yielded` into `out` (true) or reports done
  (false). Every caller runs the usual compat pending-exception check immediately afterwards, so
  exceptions raised inside a generator propagate to the resuming `next`/`for`/`list`/`sum` site;
  uncaught generator exceptions final-suspend with the pending exception intact.
* StopIteration: `next(g)` / `send(g, v)` raise compat `StopIteration` on exhaustion (catchable),
  or trap through the native dynamic-failure helper in native modules. `next(g, default)` returns
  the lazily evaluated default. `g.send(v)` and `g.__next__()` are supported methods on dynamic
  values, alongside global `next`/`send`.
* Integration: `for x in g` (`gen_foreach_any`) branches on tag 13 and drives
  `@archx_gen_step`; loop variables live in function scope (persist after the loop) and previous
  values are dropped before overwrite. `list(g)` / `list(any-iterable)` materializes
  `list[any]` through the codegen's dynamic-iterator helper; `sum(g)` and
  `sum(list[any])` accumulate with `@archx_any_binop` (CPython numeric addition) starting at
  `0` or the optional start value.
* Destroy/cleanup: each suspend's `i8 == 1` branch and the initial-suspend destroy path drop live
  statement temporaries, promise fields, all active scopes and regions before freeing the frame.
  Normal completion drops yielded/sent fields, suspends at final suspend, and keeps `returned`
  readable until `yield from` takes it or the wrapper is dropped.

### Dialect choice

* **Compat**: fully Pythonic — values are dynamic `%ArchxAny`, `for`/`list`/`sum` accept any
  iterable, `send`/`next` and exceptions follow CPython behavior.
* **Native**: the same coroutine engine is available, but generator values are exposed as the
  explicit dynamic type `any` (so a generator function declares `-> any`). A dedicated static
  `Generator[T]` type with unboxed element ABI would require a new type through the type
  resolver, C ABI, generics, and every dynamic-conversion surface; rather than silently claiming
  static typing, native generators use the audited `any` boundary and trap on exhausted `next`.
  Static typed generators remain a future extension.

## Tests and evidence

* `tests/generators.rs`: compares all six conformance probes against CPython, tests
  `next`/`send`/`.__next__`/default/StopIteration, native dialect, IR evidence
  (`presplitcoroutine`, `llvm.coro.*`, `@archx_gen_step`, proof-marker invariant), diagnostics,
  and an optional ASan/LSan stress over abandoned generators and nested delegation.
* `tests/conformance/131-generators_basic.py` … `136-generators_ownership.py`: six dual-valid
  CPython/Archx programs (basic yield, nested `yield from` + return values, `for`/`list`/`sum`,
  send protocol, exceptions + normal-completion cleanup, lifetime/ownership).
* `python tools/audit_proofs.py --archx <archx>`: clean (no `nsw`/`nuw` without citations; the
  generator codegen emits no new `nsw`/`nuw` instructions).

## Limitations

* No `g.close()` / `g.throw()` and no `GeneratorExit` semantics: dropping an abandoned generator
  deterministically frees its frame, locals, strings, lists and regions, but does not execute
  user `try/finally` bodies that were suspended at a `yield` inside them. Normal completion and
  return-through-finally do run `finally`.
* Generators are module-scope functions: generator methods/classes and nested `def` generators
  are rejected with explicit diagnostics; generator functions cannot yet be used as first-class
  `Fn[...]` values (explicit diagnostic).
* Native dialect generator elements cross the `any` boundary (dynamic boxing); no static
  `Generator[T]` type/ABI yet.
* `StopIteration.value` is not exposed through global `next()`; it is consumed by `yield from`
  and returned as the delegation expression's value matching CPython.
* `print(generator)` renders `<generator object>` (not CPython's address-bearing repr).
* `yield` inside `lambda`/comprehensions (outside generator function bodies) is not supported.
