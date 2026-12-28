# AX-050 — Nested `def`/`fn` and real lexical closures

This note records the design, alternatives considered, safety reasoning, and verification for
AX-050. Shared summary documents are intentionally left for release consolidation; the
implementation touches the AST/parser, the monomorphizer/lambda-lifting pass, codegen
(`fn_values.rs`, new `cells.rs`, ownership/state), diagnostics, and tests.

## What was added

* **Nested function definitions** (`StmtKind::LocalFunc`) in both dialects, e.g.
  `def outer(x): def inner(): return x + 1; return inner()` and the typed native `fn inner(...)`.
  Nested functions support parameters, defaults, keyword calls, multiple returns, control flow,
  recursion, several nesting levels, captures from any enclosing local, and first-class use
  (returning, storing in lists/tuples, passing to higher-order helpers, calling through `Fn[...]`
  or compat dynamic `any`).
* **Lifting to `fastcc` functions with leading capture parameters.** The existing lambda lifter is
  extended: each nested function becomes a private `__ArchxClosure_<id>` body whose leading
  parameters are its lexical captures, followed by the user parameters.
* **Direct-call fast path (zero heap, by-borrow).** A nested function used only through direct
  calls in its enclosing function is lifted to a plain `fastcc` function and each call is rewritten
  to a direct call with the captures passed as leading arguments. No environment, no reference
  count, no allocation; capture expressions are evaluated/borrowed at the call site (so a local
  reassigned before a non-escaping call is observed, matching CPython).
* **Escaping closures (refcounted heap environment, by value).** Any nested function that escapes
  as a value (returned, stored, passed, captured, rebound) is bound as a `Fn[...]` closure value
  using the AX-049 refcounted environment. Owned captures (`str`, lists, dicts, sets, bigints,
  function values, structs with owned fields, `any`, ...) are cloned into the environment and
  dropped by its destructor; scalars are copied. Captures coming from a `region:` are cloned onto
  the heap by the environment path, so a closure can safely outlive the region (verified by the
  `region_closure` native test).
* **Compat shared mutable cells (CPython late binding).** In compat, a capture whose local can
  change after closure creation (rebound, loop variable, assignment inside a loop, in-place
  container mutation) is stored in a heap cell `{ i64 rc, T value }` allocated once at function
  entry. The enclosing frame and every closure environment own one reference; closure thunks load
  the current value from the cell on every call. Unannotated mutable compat locals use a dynamic
  `any` cell so incompatible rebinding (`x = 1; ...; x = "text"`) stays CPython-correct; explicitly
  typed locals keep their static cell layout. Immutable captures stay by-value snapshots and
  native captures remain static by-value/borrow with no dynamic cell machinery.
* **Self-recursion without reference cycles.** A recursive nested `def` gets a hidden leading self
  parameter carrying its own environment pointer; the thunk passes `%env` directly, so the
  environment never has to store a pointer to itself (no `env -> env` cycle, no leak). Captureless
  recursive closures still use an immortal static environment.
* **Diagnostics** for unsupported shapes: `nonlocal` rebinding, generic nested functions, decorators
  on nested functions, forward/mutually recursive nested functions (which would need a shared
  function-binding cell and risk a reference cycle), calls to a nested function before its
  definition, and captures of names that are not locals of the enclosing function.
* **Tests**: `tests/nested_closures.rs` (9 tests: CPython differential acceptance, compat shared
  cells/late binding, compat mutable struct/function-value cells, native typed/recursive/region/method
  nested functions, IR evidence for direct/env/cell paths, captured-string lifetime stress, clang
  `-O1` stress with optional ASan/LSan, diagnostics) plus conformance probes `015` (un-xfailed),
  `122`, and `123`.

## Semantics by dialect

* **Compat** promises CPython-compatible output for accepted programs. Nested `def` closures use
  shared cells for mutable captures (rebinding, mixed types, loop late binding), by-value snapshots
  for immutable captures, and direct-call lowering for non-escaping functions. All tested
  nested-def/closure programs match CPython byte-for-byte.
* **Native** keeps static unboxed captures: direct-call-only nested `fn`s cost zero heap; escaping
  nested `fn`s use the refcounted environment with owned capture drops. Native has no dynamic
  `any` cell promotion; captures are value/borrow snapshots by design.

## Options considered and eliminated first (safety)

| Option | Safety | Speed | Flexibility | Verdict |
|---|---|---|---|---|
| Executable trampolines / GCC-style nested-function thunks | Needs W^X executable memory or platform-specific ABI tricks; optimizer/UB hazards | Fast calls | Platform-only | **Eliminated** — not portable/safe with zero runtime |
| Capture by raw pointer to the enclosing stack frame | Dangling pointer / use-after-return as soon as the closure escapes or the frame returns | Zero heap | Fails escaping closures | **Eliminated** — memory-safety violation |
| Stack-allocated capture environment without escape proof | Dangles when stored/returned/passed to an escaping call | No heap | Only non-escaping | **Eliminated** — unsound unless proven non-escaping (the direct-call fast path gives the safe version of this win) |
| Region-allocated environment unconditionally | Region rewind frees the env while a returned/stored closure still points to it | Cheap bump alloc | Wrong lifetime | **Eliminated**; environments stay heap-owned and capture values from regions are promoted by cloning to heap |
| LLVM `invoke`/`landingpad` or `setjmp`/`longjmp` unwinding for drops | Complex ABI conflicts with AX-047's explicit pending-exception CFG; optimizer hazards | Slow | Poor | **Eliminated** — existing explicit cleanup CFG retained |
| Environment self-pointer stored inside its own environment (`env -> env`) | Reference-count cycle never reaches zero -> leak | Simple | Self-recursion | **Eliminated** — solved instead by passing `%env` as a hidden leading self parameter |
| Mutually recursive function cells capturing each other | Reference-count cycle between closure envs/cells unless weak refs or tracing GC are added | Compact | Mutual recursion | **Eliminated for now** — explicit diagnostic instead of a deterministic leak |
| Deep-copy closure environment on every copy | Safe but copies strings/containers on every pass/copy | Slow | Good | **Rejected** — refcount is enough for value/env cells; deep-clone only on creation/region promotion |
| Atomic reference counts for cells/env | Safe under multi-threading, but Archx has no thread runtime and single-threaded execution cannot race | Costly atomics | Unused | **Eliminated** — plain `i64` RC matches the AX-049 environment model |
| Raw function pointer + global/static capture slot | Only one live closure per slot; reentrancy/recursion corrupts captures; not thread/reentrancy safe | Fastest | Broken closures | **Eliminated** — wrong semantics/safety |
| Wrong ABI (C convention for internal thunks or passing owned captures as borrowed without lifetime ownership) | Stack/ABI mismatch or use-after-free | — | — | **Eliminated** — all internal lifted bodies/thunks are `fastcc`; ownership transfer is refcounted |

## Remaining safe options, measured/compared, and choice

| Option | Safety | Speed (structural + measured) | Flexibility | Fit |
|---|---|---|---|---|
| A. Lift every nested def to a direct `fastcc` function with leading capture args, no env | Safe only when the name never escapes/rebinds; direct calls pass borrowed captures valid for the call | Best: zero heap/refcount, clang inlines trivial bodies (see micro-probe) | Only direct positional/keyword calls; cannot return/store/pass the function | **Chosen for non-escaping direct-call-only nested defs in both dialects** |
| B. Heap refcounted env, capture by value (AX-049 env, extended) | Safe/deterministic; clones owned captures, drops in destructor, no dangling | One env alloc per capturing closure creation; `fastcc` indirect call; zero alloc for captureless static env | First-class values, returns, lists, `apply`/`map`/`filter`, dynamic `any` tag 9 | **Chosen for escaping/immutable captures in both dialects** |
| C. Heap refcounted shared cells for compat mutable captures | Safe/deterministic; cell RC balanced by frame + envs; no cycles (cell never owns closure; self uses param) | One cell alloc per mutable local per function invocation + env alloc if escaping; thunk adds one load | CPython late binding, mixed-type rebinding, loop lambdas, sibling closures sharing state | **Chosen only for compat mutable captures** (static analysis `mutable_locals_of`) |
| D. Shared cells for every capture (compat and native) | Safe | Extra cell alloc for every closure even immutable params/consts; hurts native speed | Same as C plus uniform representation | **Rejected** — costs leak into native and immutable compat captures; optimum is selective C + B + A |
| E. Monomorphize/inline every nested call site | Safe only for static direct calls; duplicates code | Fastest direct calls, but code size blowup and not general | No first-class closures | **Rejected as the general path**; clang already inlines A's small direct calls |
| F. Static immortal env for captureless/named functions | Safe (`rc = -1`, drop/clone no-ops) | Zero heap for named functions, captureless nested defs/lambdas, captureless recursive defs | Captureless closures | **Chosen alongside A/B/C** |

**Dialect selection:** native uses A + B/F (no cells, no dynamic promotion); compat uses A + B/F
plus C for mutable captures. This keeps native's static/zero-boxing contract (no `any` runtime
emitted solely for closures) while compat matches CPython late-binding semantics.

## LLVM/ABI and ownership details

* Lifted bodies and closure thunks are internal `fastcc` functions. Typed thunk ABI is
  `fastcc ret @thunk(ptr %env, params...)`, matching AX-049; dynamic compat calls still go through
  the per-signature erased `any_thunk` with arity/type guards. C `extern "C"` declarations remain
  outside the closure ABI.
* Closure environment header remains `{ i64 rc, ptr typed_thunk, ptr any_thunk, ptr drop_fn,
  i64 sig_id, captures... }`. Environment fields are inline capture values, except compat
  mutable-capture fields which are cell pointers (`ptr`). The environment destructor calls
  `archx_cell_drop_<T>` for cell fields and normal capture drops for value fields, then `free`.
* A compat cell is `{ i64 rc, T value }` with per-type helpers:
  `@archx_cell_drop_<key>(ptr)` decrements `rc`, and on zero loads `T`, runs the normal
  `emit_drop_value(T)` sequence (so strings/cells/structs/Results/function values all use their
  existing deterministic destructors), then frees the cell. `@archx_cell_new`/alloc is emitted at
  function entry; the SSA pointer to the value field is used as the variable's ordinary
  `VarStorage::Slot`, so reads, assignments, augmented assignments, field/index writes, and
  in-place container methods reuse existing code paths unchanged.
* Ownership invariants:
  - A cell is allocated once per function invocation with `rc = 1` owned by that frame; each
    environment capture increments `rc` and its destructor decrements it. The last owner drops
    `T` and frees the cell. Cells never own closures, so closure self-recursion (hidden `%env`
    self parameter) and sibling closures sharing a cell stay acyclic.
  - Escaping value captures are cloned into the environment (`emit_clone_value`) and dropped by
    the environment destructor; captures from `region:` arrays are cloned by `vec_clone` onto the
    normal heap (positive capacity), never left pointing into the region slab.
  - Direct-call-only functions borrow captures for the duration of the call; no ownership is
    transferred and the lifted body's capture parameters are borrowed (`is_param`), so a direct
    call cannot double-free or leak a caller-owned string/list.
  - Return path skips the normal slot fast-path for cell-backed locals so it clones the value
    before releasing the frame's cell reference (no returning a pointer into a freed cell).
  - Struct-layout and type-mangling changes are local to captures/cells; no public layout or
    exported ABI changed.

## Verification evidence

* `cargo test --test nested_closures` — 9/9 passed (see exact run log in final report).
  Tests cover:
  - acceptance shape `def outer(x): def inner(): return x + 1; return inner()` and CPython
    differential output for escaped closures, higher-order passes, returns;
  - compat shared cells: rebinding after definition, lambda late binding, mixed `int`→`str`
    rebinding, loop lambdas/defs capturing loop bindings, sibling closures sharing one cell,
    typed local/parameter mutable captures;
  - native typed nested `fn`: escaping string closure, direct-call path, recursive self closure,
    region-captured list promoted out of a `region:`, method-local nested function capturing
    `self`;
  - IR evidence: direct-call path emits no `@__archx_fnv_env_`/drop for the nested def; escaping
    closure destructor contains `@archx_str_drop` + `@free`; compat mutable capture emits
    `%ArchxAny` cell + `@archx_cell_drop_y` whose destructor drops the `any` value and frees;
  - captured-string lifetime stress (80/100 iterations, copies, lists, mutation) matches CPython;
  - clang `-O1` compile/link/run stress; ASan/LSan run when the host clang has a runtime (skipped
    honestly on hosts without one, as with AX-049);
  - diagnostics for `nonlocal`, generic nested defs, nested decorators, mutual recursion,
    use-before-definition, and unknown captures.
* `cargo test --test function_values` — 9/9 passed (AX-049 regression check).
* `cargo test --test error_codes` — 4/4 passed (all new diagnostics classify).
* `cargo test --bin archx` — 119/119 unit tests passed.
* Conformance probes `015`, `122`, `123` match CPython; full conformance suite: 126 probes,
  102 match CPython, 0 diverged, 24 documented xfails, 0 xpasses (shared summary docs untouched).
* Full integration run (all non-CLI test binaries): all passed (entrypoint 11, error_codes 4,
  exceptions 6, ffi 6, function_values 9, io_errors 7, libraries 6, nested_closures 9,
  numeric_semantics 4, package 10, result 7, stdlib_collections_string_json 7,
  stdlib_io_time 11, targets 4). `cargo test --test cli`: 144 passed, 3 pre-existing
  host-toolchain LTO/`lld-link` failures (`build_accepts_an_lto_mode_for_every_target`,
  `emit_opt_ir_fails_explicitly_without_lld`, `lto_off_thin_and_full_binaries_agree`), unrelated
  to nested closures.

### Micro-probe (structural evidence + timings)

Micro-probe (`tmp-probe` was scratch-only and is not committed; clang `-O2`, 20M-iteration
`while` loop, host/VM-noisy):

| Program | Medians (two runs, ms) | Structural IR (optimized) |
|---|---|---|
| native direct nested `fn` (A) | ~205–221 | zero malloc/env/cell refs; direct `fastcc` call inlined |
| native escaping nested `fn` (B) | ~702–837 | one heap env allocation per closure creation + `archx_fn_drop`/free; no cell |
| compat immutable capture closure (B) | ~526–639 | env alloc/drop only; no cell |
| compat mutable cell closure (C) | ~691–809 | env + cell alloc/drop (`archx_cell_drop_y`); thunk loads current cell value |

The wall-clock numbers are noisy (VM scheduling; individual runs vary 2x), so the structural IR
results and the CPython differential tests are the primary evidence. The direct path's zero
allocation and the selective cell cost (only mutable compat captures; native pays zero cell cost)
are deterministic in the emitted IR.

## Known limitations (honest scope)

* **Mutual recursion between sibling nested functions** is a clear compile-time diagnostic rather
  than silently wrong output; supporting it safely needs either a function-cell cycle broken by
  weak refs/GC or direct-call group lifting. Self-recursion is fully supported (direct and
  escaping closures).
* **`nonlocal`** rebinding is rejected with a diagnostic (AX-056 scope). Assignment to a captured
  name inside a nested function is otherwise treated as a local parameter/binding as in the
  existing lambda model; reading and outer-function reassignment are supported through compat
  cells.
* **Nested-nested late binding through an intermediate closure**: compat cells are propagated to
  direct captures of a function; a closure created inside a lifted escaping closure receives the
  intermediate function's capture parameter by value (a second-level mutation after the
  intermediate call is not tracked). Single-level compat late binding, loops, mixed types, and
  sibling closures sharing a cell are covered.
* **Mutable method mutation of a captured container inside the inner function** is limited by
  Archx's borrowed-parameter rule (the inner body receives a borrowed snapshot/value; mutating
  borrowed parameters is rejected). Outer-side container mutation with inner reads is shared via
  cells in compat.
* **Native** keeps by-value captures (documented native semantics); mutable late binding is a
  compat-only guarantee.
* **Generic nested functions** (type parameters on the inner def) and nested defs inside a
  monomorphized generic template that spell a template type parameter in inner annotations remain
  unsupported/diagnosed or outside AX-050's scope; top-level generics and nested defs inside
  ordinary functions work.
* Omitting trailing default arguments through a `Fn` *value* remains an AX-049 limitation; direct
  calls to nested defs with defaults/keywords work.
* Function-scoped binding of a nested `def` inside an `if`/loop branch follows Archx's existing
  block-scope local variable model (calling it inside the branch works; calling it after the
  branch is not function-scoped like CPython).
