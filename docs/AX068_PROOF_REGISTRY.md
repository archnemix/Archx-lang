# AX-068: Constant Evaluation and Compile-Time Proof Registry

This note records the proof-registry design, the safety argument, the LLVM capabilities
evaluated, the alternatives rejected, and the verification evidence for AX-068.

## What was added

* `src/codegen/proofs.rs` defines the single `Proof` enum:

  | Variant | Meaning | Typical justification |
  |---|---|---|
  | `Range { lo, hi }` | value known in inclusive `[lo, hi]` | constant index/repeat count, checked index branch, fixed-width mask/shift |
  | `NonNull` | pointer is known non-null | the `ptr != null` branch dominates the use |
  | `Disjoint { other }` | two live buffers cannot overlap | sibling SoA planes from distinct allocations |
  | `NoOverflow` | signed/unsigned arithmetic cannot overflow | constant/loop interval witness, guarded multiplication, bounded length arithmetic |
  | `Aligned { bytes }` | pointer is aligned to at least `bytes` | `malloc`/`calloc`/`realloc` API contract (declared `align 16`) |
  | `NoAlias { other }` | pointer does not alias other live objects | `malloc`/`calloc` declaration carries `noalias` |
  | `LoopBound { var, upper }` | induction variable is bounded by `upper` | `for` bounds, `i < len`, loop counter guards |

* `ProofRegistry`/`ProofRecord` attach every proof to an IR value (or to a
  pseudo-value `bounds:<array>[<index>]` for an elided bounds check), together with a
  site tag, source line/column, and a one-line justification.
* Codegen emission helpers (`emit_proven_inst`, `emit_proven_binop`,
  `emit_proven_arith`, `emit_proof_comment`) write the instruction or check and its
  proof citation together, so a proof cannot be separated from the claim it supports.
* Every emitted `nsw`/`nuw` instruction carries an inline
  `; archx.proof kind=... value=... site=... detail=...` citation. After all runtime
  helpers are appended, `attach_and_audit_proofs` scans every function body and
  **fails compilation** if any `nsw`/`nuw` lacks a compatible proof. It also emits a
  machine-readable `!archx.proofs` named-metadata table attached to function/value.
* Every elided bounds check emits a proof comment and a metadata record:
  * constant in-range index -> `Range { lo: c, hi: c }` (`bounds-elided`);
  * induction variable bounded by `len(arr)` or by a constant `<= known_len` ->
    `LoopBound` (`bounds-elided`), including `SameAsVar`/`SameAsArray` length facts.
* `archx explain-perf` prints the same proof records after the tier notes, and emits
  `{"severity":"proof",...}` JSON objects in `--message-format=json` mode.
* `tools/audit_proofs.py` (wrapped by `ci/audit_proofs.sh`) audits emitted IR, proof
  metadata, bounds-elision citations, raw codegen-source IR literals, and a built-in
  probe suite. It exits nonzero on any unproven flag or malformed/mismatched record.

## Safety rules

1. **No proof -> no unchecked claim.** If a site cannot establish a proof from
   constants, conservative intervals, loop bounds, runtime-checked ranges, or
   allocation facts, codegen keeps the trapping `*.with.overflow` intrinsic or the
   runtime bounds check. A false `nsw`/`nuw` becomes LLVM poison and can become
   arbitrary UB, which is strictly worse than a redundant branch.
2. **Bounds elision is only proven or explicitly opted out.** The two `can_elide`
   paths now return a `Proof` plus a human reason; an `@archx.boundscheck(False)`
   opt-out emits a distinct `; archx.optout ...` marker (never an `archx.proof`
   record) and remains recorded in the module flag and `<output>.opt-outs.json`.
3. **Conservative ranges only.** `proven_int_range` trusts exact constants and
   `for` induction variables with proven constant upper bounds. `prove_int_arith_no_overflow`
   checks all four arithmetic corners with `i64::checked_*`; any overflow or unknown
   returns `None` and the normal checked intrinsic is emitted.
4. **No false optimizer assumptions were introduced.** Proof annotations are comments
   and named metadata ignored by LLVM's code generator; they do not change the runtime
   semantics of an instruction. Actual `nsw`/`nuw` flags are emitted only at proven
   sites.
5. **Latent unproven flags were demoted.** During the audit several pre-existing
   `nsw`/`nuw` flags had no valid proof for arbitrary inputs (range-length probe
   difference/headroom, `str_pad` width, `fs_read_all` length sums, `fs_list_dir`
   result counter, dynamic `enumerate` start). Those now emit ordinary defined
   arithmetic (or the trapping add for dynamic enumerate), rather than an unsound
   poison promise.

## Proof semantics and wiring

* Arithmetic overflow elision (native and compat): `add`/`sub`/`mul nsw` only with
  `Proof::NoOverflow` carrying the operand/result intervals; otherwise the existing
  `@llvm.sadd/ssub/smul.with.overflow` pair and trap remain.
* Loop steps and internal traversal loops (list methods, sort engine, zip,
  comprehensions, dict/set helpers, printing, slicing, etc.): `LoopBound` proofs cite
  `i < len <= MAX_ARRAY_LEN (2^47)` or the `for` end bound; increments use
  `add nsw`/`add nuw nsw` with the proof attached.
* Bounds-check elision (`src/codegen/memory.rs`):
  * constant index + known literal length -> `Range` proof;
  * `for i in ... len(arr)` or constant multiplicity -> `LoopBound` proof.
  * `emit_raw_len_bounds_check` (SoA paths) uses the same proof gate.
* Repeat-count checks: constant counts and `len(...)` counts that skip the runtime
  check cite `Range`/`LoopBound`; runtime-checked counts keep their branch.
* Allocation facts: `emit_checked_malloc`/`calloc`/`realloc` record
  `Aligned { bytes: 16 }` on the allocation call and `NonNull`/`NoAlias` after the
  dominating null check / from the declared `malloc`/`calloc` `noalias` attribute.
  SoA planes record `Disjoint` against the previous live plane.
* Runtime helper IR (`runtime*.rs`, generated ownership/collections helpers): each
  raw `nsw`/`nuw` instruction line carries an inline proof citation with the helper
  invariant (bounded string length `<= 2^32-1`, live container length
  `<= MAX_ARRAY_LEN`, guarded capacity/digit counters, etc.). The source-literal scan
  in the audit script prevents a new raw flag from being added without a citation.

## LLVM capabilities and alternatives considered

Safety-unsafe options were removed before choosing the implementation:

| Option | Safety | Speed / IR effect | Flexibility | Decision |
|---|---|---|---|---|
| Emit `nsw`/`nuw`/`inbounds` directly wherever code "looks safe" without recorded proof | Unsound: violated flags become poison/UB | Fastest optimizer view | Easy to add flags | **Removed** |
| Use `llvm.assume` for proven invariants and let LLVM eliminate checks | UB if any proof is wrong; optimizer may propagate poison into unrelated paths | Potentially removes more checks | Hard to audit; assumes must be placed before dominated uses | **Rejected** for AX-068; keep explicit proof-gated `nsw` or retain runtime checks |
| Attach broad `!range`, `nonnull`, `align`, `noalias`, `!tbaa`, `!alias.scope` metadata/attributes to every value | Unsound without proof; a wrong `!range`/`noalias` is immediate UB/miscompile | Could help alias analysis | High maintenance surface | **Deferred/rejected**: only existing allocator `noalias`/`align` facts are cited; broader IR facts belong to AX-083 |
| Treat `@archx.overflow(assume)` / `@archx.boundscheck(False)` as proofs | Wrong: an unsafe user opt-out is not a compile-time fact; violated assumption may wrap/panic or be out-of-bounds | No extra work | Misleading audit/explain-perf | **Rejected**: opt-outs get distinct `archx.optout` markers and stay in module flags/manifest |
| Pattern/regex proof annotations added in a post-pass only | Unsound if pattern misses a guard; cannot carry operand intervals | Low code churn | Fragile | **Removed**: proofs are computed at the emission site from actual AST/loop state; post-pass only audits |
| Single typed `Proof` enum in codegen + raw comments (no metadata) | Safe | Zero runtime/metadata cost | Human-readable only | **Retained as part of chosen design** |
| Inline comments only, no metadata | Safe | Minimal IR size | Machine readers must parse comments | **Not chosen alone** |
| Named metadata only, no inline citations | Safe | Small instruction lines | Hard to audit a specific instruction at a glance | **Not chosen alone** |
| **Inline `; archx.proof` citation attached to each value/check + `!archx.proofs` named metadata (chosen)** | Strong: compilation fails on unproven `nsw`/`nuw`; audit cross-checks both forms | Comments/metadata are ignored by clang codegen and verified accepted by clang 22; no runtime cost | Structured records drive `explain-perf` and audit script; works in both dialects | **Selected** |
| Hand-written proof catalog for runtime helpers instead of inline source citations | Safe if catalog maintained | Same | Easier to drift from IR line | **Rejected**: runtime raw lines cite proofs directly; source scan enforces it |
| Allow a false `sub nsw` to keep an old optimization rather than demote | Unsound (poison) | Faster by one branch on rare paths | No | **Removed**: unsafe flags were changed to defined arithmetic |

### LLVM facts used / not used

* `nsw`/`nuw` are used only with a recorded `Proof::NoOverflow`, `Range`, or
  `LoopBound` witness; `nsw` justification is signed-wrap freedom, `nuw` additionally
  requires non-negativity/boundedness.
* `inbounds` GEPs remain as emitted by existing lowering; they are **not** audited by
  AX-068's `nsw`/`nuw`/bounds-elision gate. The registry carries `Range`/`LoopBound`/
  `Disjoint` facts needed by the later AX-083 inbounds/alias metadata work. This
  limitation is documented below.
* `nonnull`, `align 16`, and `noalias` citations reflect the existing allocator API
  contracts and dominating null checks; no new C-level attributes are invented.
* `!range` on loads/values, `!prof`, `!tbaa`, `llvm.expect`, and fast-math flags are
  intentionally not introduced here: fast-math is forbidden in compat and opt-in,
  and the other facts need a proof site plus AX-083's broader metadata policy.

### Per-dialect choice

Both `native` and `compat` use the same registry and the same audit invariant.
`native`'s trapping `i64` and `compat`'s arbitrary-precision/bigint paths retain the
existing checked arithmetic; proof-gated elision only removes dead overflow traps
when ranges are known, and bounds elision only applies to statically proven indices.
Safety opt-outs remain native-only (as enforced by AX-022). No fast-math or wrapping
flags are introduced in either dialect.

## Audit script

`python3 tools/audit_proofs.py` (or `ci/audit_proofs.sh`):

* finds the compiler (`--archx`, `ARCHX_BIN`, or `target/{debug,release}/archx`,
  optionally `cargo build`ing if absent);
* runs the static codegen-source scan (raw IR string literals with `nsw`/`nuw` must
  carry `archx.proof` on the same line);
* emits and audits a built-in probe suite: native bounded arithmetic + loop-bound and
  constant-index bounds elision, compat runtime helpers, and an explicit
  `@archx.boundscheck(False)` opt-out (checked as an opt-out, not a proof);
* validates every instruction line with `nsw`/`nuw` has a compatible inline proof,
  every proof kind is one of the seven, every `bounds-elided` citation is
  range/loop-bound/no-overflow, and inline citations match `!archx.proofs` metadata
  records one-for-one by function/value/kind/site/detail;
* accepts `--file <source>` for arbitrary sources and `--ir <file.ll>` for emitted IR.

The Rust lowering pass also enforces the same invariant in-process: any missing
proof is an internal compiler error, so tests that lower new runtime features fail
immediately if a proof site was not wired.

## Alternatives/evidence

* `cargo test` (full unit + integration suite) results are recorded in the final
  AX-068 work-order report; proof-specific unit tests:
  * `codegen::proofs::tests::proof_kind_labels_cover_all_seven_variants`
  * `codegen::proofs::tests::audit_rejects_unproven_flags_and_malformed_markers`
  * `codegen::proofs::tests::audit_accepts_proven_flags_and_emits_metadata`
  * `codegen::tests::bounded_loop_proofs_are_attached_to_ir_and_metadata`
  * `codegen::tests::safety_opt_out_is_marked_separately_from_proofs`
  * `explain_perf::tests::proofs_are_rendered_by_explain_perf`
  * `cli::explain_perf_prints_compile_time_proof_records_and_json_forms`
* `python3 tools/audit_proofs.py` passes on the probe suite and on all
  `ci/out/runtime-corpus/*.ll` modules produced by the unit corpus.
* Emitted IR with inline citations and `!archx.proofs` metadata was compiled with
  clang 22 (`-Wno-override-module -c`), confirming LLVM accepts the custom named
  metadata and comments.
* Performance / no-regression evidence (baseline release compiler vs new debug
  compiler, clang 22 `-Wno-override-module -c` object SHA-256 prefixes):
  * `examples/loops.archx.lang`: 5 -> 5 `nsw`/`nuw` occurrences, object hash
    `aa03f4c54fc6af27` identical.
  * `examples/arrays.archx.lang`: 14 -> 14, object `c62fc9a0b1bb747f` identical.
  * `examples/comprehensions_and_sorting.archx.lang`: 607 -> 590 flags (the 17
    previously unproven range/headroom flags were demoted to defined arithmetic),
    object `8ad6612e84bea12e` still byte-identical.
  * `benchmarks/arrays.archx.lang`: 6 -> 6, object `02f6fcb1d0e7160c` identical.
  * `examples/if.archx.lang` and `examples/functions.archx.lang`: 0 -> 0 flags,
    objects identical (`9715b244922ec62b`, `c1904c722f84c0ae`).
  Thus proof comments/metadata do not perturb LLVM codegen, and existing proven
  flags are preserved on hot loops.
* Verification notes: the repository examples, comparison programs, benchmarks and
  the nine-module runtime corpus all lower and pass `tools/audit_proofs.py`; clang
  accepts the emitted custom named metadata.
* Full debug test suite (`cargo test --no-fail-fast`): `src/main.rs` unit tests
  125/125 passed; integration targets passed for conformance (1), entrypoint (11),
  error_codes (4), exceptions (6), ffi (6), function_values (9), io_errors (7),
  libraries (6), numeric_semantics (4), package (10), result (7),
  stdlib_collections_string_json (7), stdlib_io_time (11), targets (4); `cli`
  passed 145/148. The only three failures are the pre-existing LTO-link tests
  (`--lto=thin`/`full`) in this Windows environment because `lld-link` cannot
  resolve symbols in the bundled `zigc.lib`/toolchain (`frexpf`, `wmemchr`, ...);
  they are unrelated to proof emission (no proof/metadata diagnostics, and the
  same linker/toolchain error is reported for all LTO modes).

## Remaining limitations

* GEP `inbounds` auditing and broad LLVM attributes/alias/range metadata are
  deferred to AX-083; AX-068 records the facts but does not gate every inbounds GEP.
* Interval analysis is deliberately conservative: constants, `for` induction
  variables, and known array lengths only; arbitrary parameter ranges, if-conditions,
  and interprocedural value ranges are not inferred yet.
* Runtime helper proof details are assertions tied to source invariants (length caps,
  allocation/overflow guards) checked by review/audit, not a machine-checked
  separation logic.
* `Proof::Disjoint` is currently attached to SoA plane pairs and `Proof::Aligned`/
  `NonNull`/`NoAlias` to allocation sites; other alias/alignment facts are not
  inferred.
* Explicit `@archx.unsafe` opt-outs are intentionally outside the proof registry;
  they are auditable via `archx.safety_optouts`/`archx.optout` markers and the
  opt-outs manifest.
