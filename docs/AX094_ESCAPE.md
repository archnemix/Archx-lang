# AX-094: Escape-Analysis-Driven Stack / Region Promotion

This note records the AX-094 design, the LLVM mechanisms evaluated, the unsafe alternatives
removed, the chosen implementation, proof-carrying invariants, and the verification evidence.

## Scope and semantics

Archx's heap-owning values are:

* `list[T]` (`%ArchxVec { len, cap, ptr }`) — data buffer allocated by `malloc`/`calloc`;
  `cap > 0` means heap-owned, `cap < 0` is the existing region marker (drop skips `free`, clone
  copies to the heap, growth copies out instead of `realloc`ing);
* `str` (`%ArchxStr`) — `<= 12` bytes inline SSO; longer strings are heap-tagged (`tag 1`),
  region-tagged (`tag 2`), or borrowed/static (`tag 0`);
* `struct`/`enum`/`tuple`/`option`/`Result` values — already unboxed stack/register LLVM
  aggregates. They have no heap header of their own; their drop-needing fields (strings, lists,
  nested composites) carry the allocations above. Returning a composite from `region:` recursively
  promotes those fields.

AX-094 adds a pre-LLVM semantic escape analysis (`src/codegen/escape.rs`) and promotion codegen
(`src/codegen/promotion.rs`) for local bindings whose storage provably never leaves the defining
frame. It removes source-level `malloc`/`calloc`/`free` pairs for:

* fixed-size non-escaping lists (literals and repeat expressions with constant counts up to the
  stack budget): an entry-block `alloca [N x i8], align 16` with a negative region-marker
  capacity, so the ordinary drop helper skips `free` and the POD `DataPtr` fast path is suppressed;
* dynamic-size / larger non-escaping lists and SoA planes allocated once per frame (not inside a
  loop): an implicit function-local region (`%frame.region`), kept separate from the lexical
  `%func.region` so `region:` rewinds cannot reclaim them;
* non-escaping string-producing initializers (concat, f-string, case/slice/format helpers taking a
  region argument): the same implicit frame region, so strings are region-tagged (tag 2),
  drop-free, and still clone/promote safely if copied;
* returning region-backed values (`return`, `?` error propagation): the existing deep-clone
  promotion is now proof-carrying (`site=return-promote`) and the POD-list promotion has a
  release-safe fast path.

## LLVM mechanisms and alternatives evaluated

| Option | Safety | Speed / IR effect | Flexibility | Decision |
|---|---|---|---|---|
| Rely solely on LLVM `mem2reg`/SROA or `-O2` to delete `malloc`/`free` | LLVM cannot prove Archx's paired `malloc`/`free` non-observable across helper calls and aliasing in all cases; it also cannot reason about Archx's negative-capacity / region-tag ownership conventions | Sometimes deletes nothing, sometimes keeps allocator calls | None at source level | **Rejected** as the primary mechanism: Archx emits explicit allocator calls and FFI/observable allocation behavior, so semantic proof must precede IR lowering |
| Stack-allocate every allocation (`alloca` dynamic size) | Unsafe: unbounded dynamic stack allocation can exhaust the stack; returning/capturing an alloca pointer is use-after-return UB | Fast for small cases | Attractive but unsound | **Eliminated**; dynamic non-escaping values use a frame region instead, stack buffers are fixed-size and byte-capped (4096 B) |
| Stack-promote values whose address escapes (stored in a struct/container/global, returned, captured by a closure, passed to a user call) | Unsafe: dangling pointer / use-after-return / double free | Maximal malloc elision | Simple pattern match | **Eliminated**; escape analysis rejects all leaking uses |
| Use `realloc` on stack storage when a promoted list grows | Unsafe: `realloc` of a non-heap pointer is UB | Keeps stack path for growing lists | Simple | **Eliminated**; promoted lists are proven non-mutating/non-growing, and the negative capacity marker routes any accidental growth through the copy-out path, never `realloc` |
| Tag stack storage with borrowed tag 0 / zero capacity so drop skips free | Unsafe for strings (tag 0 is shallow-copied, so a missed escape could return a stack pointer) and capacity 0 makes `push` take the heap-growth/realloc path | Cheap | Easy | **Eliminated**; reuse existing region marker (`cap < 0`, string tag 2), whose clone/promotion paths already deep-copy to the heap |
| Emit `llvm.lifetime.start/end` or `!noalias`/`!capture` metadata to convince LLVM | Not needed for correctness; metadata claims without a proof are an AX-068 violation; lifetime intrinsics do not change source-level drop/free ownership | Could help stack coloring after inlining | High audit surface | **Rejected** for this work order; plain `alloca` + existing `noalias`/`align` allocation facts are sufficient. `llvm.lifetime` can be revisited under AX-083 metadata policy |
| Run a post-IR pass to rewrite `malloc`/`free` to `alloca` | Cannot see Archx source ownership/drop/escape rules; unsafe with `free` helpers and region markers; fragile | Low source churn | Poor auditability | **Rejected** |
| Pre-LLVM AST escape analysis + proof-carrying stack/frame-region promotion (chosen) | Sound: only non-escaping, non-growing bindings are promoted; negative-capacity/tag-2 mechanisms make clone/drop/return safe even at the IR boundary; every decision emits an `archx.proof` record | Removes direct `malloc`/`calloc`/`free` call sites; stack lists are zero-allocator; small non-escaping repeated temporaries share a 64 KB frame slab | Works uniformly in both dialects, no external crates, auditable via `tools/audit_proofs.py` and `explain-perf` | **Selected** |

### Why not rely on LLVM alone?

Archx lowers allocator calls to textual LLVM IR calling libc `malloc`/`calloc`/`realloc`/`free`.
LLVM may eliminate some paired calls after inlining, but this is not a semantics-preserving
guarantee when allocation helpers, region bookkeeping, and FFI are present (and libc allocation is
observable through OOM/panic hooks and custom allocators). More importantly, Archx's own RAII
drops, region marker capacity, and deep-clone/promote helpers must agree on ownership at the
source boundary; an IR-only transformation would have to duplicate all of those rules. Doing the
escape proof in the AST before lowering gives a deterministic, auditable decision and lets the
existing runtime ownership conventions be reused unchanged.

## Escape analysis rules

`analyze_escape` classifies each local binding (`let`, first assignment, parameters are
non-candidates):

* **Allowed (non-escaping)** uses: `len`, `print`, `str`, `repr`, `type`, `isinstance`, `abs`,
  `min`, `max`, `sum`, `enumerate`, `zip`, `range`, `divmod`, `round`, base conversion, `chr/ord`,
  indexing/slicing reads, arithmetic/comparisons, iteration, f-string interpolation, pure string
  methods, list element assignment (`xs[i] = v`, `xs[i].field = v` without list growth), and
  element reads/copies.
* **Escaping** uses: direct return of the binding (or storing it in a returned container/tuple/
  enum), storing it into a variable/struct/container/global/slice, passing it as a call argument
  to a non-read-only call, mutating methods (`append`/`extend`/`insert`/`remove`/`clear`/`pop`/
  `sort`/`reverse`/set-dict mutators), slice assignment, `del`/`del xs[i]`, nested element/index
  writes through loaded elements, closure/lambda capture, and tuple unpacking targets.
* Bindings inside loop bodies are never put in the function-scoped implicit region (so a loop
  cannot accumulate one region allocation per iteration); fixed-size non-escaping list literals
  may still use the single reused entry-block stack buffer.
* Bindings typed `any` or dynamically rebound are excluded and stay on the existing heap/boxing
  paths.

## Codegen invariants and proofs

* Stack list: `%stack.vec = alloca [bytes x i8], align 16`, pointer exposed through an
  `inbounds` zero GEP; capacity is `-N` (negative region marker). Byte size is computed from a
  conservative static type-size table (`bool 1`, 64-bit scalars/pointers 8, `bigint/str 16`,
  `list/any 24`); structurally laid-out aggregates conservatively return `None` (heap path).
  A `site=stack-promote` proof (`kind=aligned value=%ptr`) is emitted.
* Implicit frame region: `%frame.region` is lazily created on first promotion in a function,
  zero-initialized in the entry block; its chain is released in `emit_func_exit_cleanup` and on
  compat exception unwind edges. It is separate from lexical `%func.region`. Region allocations
  emit `site=region-promote` (`kind=disjoint value=%ptr`) and a binding-level proof on the binding
  value when an initializer performed frame-region allocations. String helpers receive the region
  pointer via `alloc_region_arg`, producing tag-2 strings.
* Drop safety: promoted vectors are tracked in `promoted_vector_data`; the direct POD `DataPtr`
  drop path is skipped for them (generic drop helpers already gate `free` on `cap > 0`).
* Return promotion: inside an active lexical region every drop-needing return value goes through
  `emit_promote_return_value`, which calls `emit_promote_to_heap` and emits
  `site=return-promote` (`kind=noalias value=%ret other=region-slab`). POD lists only clone when
  `cap < 0` (region/stack); drop-needing-element lists always deep-clone elements and drop the old
  elements (even if the outer header is heap-owned, because its elements may be region-tagged).
  `?` error propagation uses the same proof-carrying helper.

## Per-dialect behavior

Both `native` and `compat` share the same escape analysis and promotion codegen. The dialect
difference is only the normal codegen paths around it: compat's implicit first assignment is
treated as a binding candidate just like `native` `let`, and compat exceptions release the
implicit frame region on function unwind. The compatibility mirror and native `region:` escape
checks remain unchanged.

## Verification evidence

* `benchmarks/composite.archx.lang` raw emitted IR (`archx --emit-ir`), before → after:
  * direct `@malloc` calls: 6 → 3 (all remaining are inside runtime helpers
    `archx_region_alloc_slow`, `archx_str_clone`, `archx_str_concat`);
  * direct `@calloc` calls: 3 → 0;
  * direct `@free` calls: 8 → 2;
  * user-function direct `malloc`/`calloc`/`free`: 6/3/8 → 0/0/0;
  * SoA planes in `particle_sim` are bump-allocated from the implicit frame region (6
    `site=region-promote` proofs), while `arena_and_strings` keeps its explicit lexical region.
* `clang -O2 -S -emit-llvm` on the composite IR: `@malloc` calls 4 → 1, `@calloc` 3 → 0,
  `@free` 9 → 4 compared with the committed baseline `ci/out/bench_composite.opt.ll`.
* Runtime output: composite `14248875\n421461999`; all 12 example/benchmark targets produce the
  expected outputs (examples matched `ci/out/*.txt` byte-for-byte).
* `python tools/audit_proofs.py --archx target/debug/archx.exe` passes (built-in probes + all 12
  example/benchmark `--file` audits).
* `cargo test --bin archx`: 133 unit tests pass (129 existing + 4 AX-094 unit tests).
* Local sanitizer limitation: the only clang available on this Windows host is zig's clang, which
  does not ship an ASan runtime (`__asan_*` link failures on a trivial C probe). Therefore:
  * all 11 CI ASan+LSan targets were verified to compile under
    `clang -O1 -g -fsanitize=address -c` (ASan instrumentation passes without error);
  * an independent allocator `--wrap=malloc/calloc/realloc/free` leak gate (`ci/leakcheck.c`)
    was linked (via MinGW gcc) for the targets that do not use the COFF TLS `__archx_any_loc`
    symbol; every promoted run showed exactly the same 2 baseline Windows CRT live blocks as a
    trivial `print("hi")` program (no extra blocks), including 5000-iteration stack-list loops,
    1000-iteration stack-string loops, compat exception/region tests, and composite;
  * the three `%ArchxAny` targets (`collections_dynamic`, `full_tour_speed`, `dict_dynamic`) were
    run normally and matched expected outputs/`ci/out/*.txt`; their leak check could not be linked
    with MinGW ld because of the existing COFF TLS relocation on `__archx_any_loc`.
  ASan/LSan 11/11 must be re-run on a host with a linkable ASan runtime (CI/Linux) before claiming
  that gate green.

## Limitations / follow-ups

* No stack string buffer yet: non-escaping long strings are region-promoted at frame top level
  (removing their heap `malloc`/`free` from user code and using the region slab), but string
  temporaries inside loops stay heap/SSO and may still allocate; a bounded small-string stack
  buffer with a cold heap/region fallback is a possible follow-up.
* Dynamic non-escaping lists inside loops stay on the heap; promoting them requires per-iteration
  region rewind checkpoints, which is deferred to avoid unsound scope-lifetime interactions.
* Static stack sizing covers scalar/bool/pointer/`bigint`/`str`/`list`/`any` elements; lists of
  structs/enums/tuples/optionals/results (whose LLVM layout is computed structurally) remain on
  the heap/region path. Those composite values themselves are already stack-inline zero-heap
  aggregates, and return promotion recursively clones their drop-needing fields.
* Lists of drop-needing elements use the stack for the outer buffer but still allocate/copy their
  element payloads on the heap as before; return promotion keeps the conservative deep-clone path
  for drop-needing element lists (required when outer headers are heap-owned but elements are
  region-backed).
* Only read-only builtins and non-mutating methods are allowed for promoted bindings; user
  function calls and closure captures conservatively escape. Interprocedural promotion is not
  attempted.
