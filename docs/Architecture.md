<!-- Product architecture, compiler pipeline, runtime ABI layouts, and module boundaries for Archx. -->

# Archx Architecture (current v0.9.1 development tree)

This document describes how the compiler is structured today. The normative language
semantics, ABI details, UB boundary and gap traceability live in [`docs/SPEC.md`](SPEC.md);
feature design notes live in `docs/AX*.md`.

## 1. Product Goal & Design Boundary

Archx compiles **Pythonic source** (`dialect=compat`) and **systems-oriented Archx source**
(`dialect=native`) directly to native executables via **LLVM IR** and `clang`:

- **Compiler:** 100% safe Rust, **zero external crate dependencies**.
- **Runtime model:** Zero tracing garbage collector, zero VM, and no C++/LLVM unwind tables
  (compat exceptions use explicit pending-exception slots and CFG cleanup). Executables link
  only the system C runtime (`libc`/`-lm` on Unix, UCRT + `legacy_stdio_definitions` on
  Windows MSVC); stripped benchmark binaries are small (see the measured table in
  `ci/out/benchmarks.txt` and `README.md`).
- **Safety contract (safe subset):** checked integer arithmetic (native traps; compat traps
  or raises on overflow/narrowing), checked division/shift/index operations, explicit escape
  analysis for regions and stack promotion, deterministic recursive RAII cleanup, and
  guarded `any` operations. Escape hatches (`extern "C"`, `@archx.boundscheck(False)`,
  `@archx.negative_index(False)`, `@archx.overflow(assume)`) are native-only, require a
  non-empty `@archx.unsafe("proof")` marker, and are recorded in manifests/IR flags. See
  SPEC.md section 20 for the exact undefined-behaviour boundary.

---

## 2. Compiler Pipeline

```text
source (.archx.lang / .archx.lg / .ax.lang / .ax.lg)
  -> src/dialect.rs        directive parsing, duplicates/malformed diagnostics, --dialect override
  -> src/lexer.rs          indentation-aware tokens, f-string segments, numeric literals, keywords
  -> src/parser/           recursive-descent parser (expr/stmt/item/typ), both dialects -> AST
  -> src/resolve.rs        module graph resolution, imports, bundled stdlib, vendored packages
  -> src/type_resolve.rs   typing/annotations, generics monomorphisation, validation
  -> src/codegen/          AST -> textual LLVM IR (SSA, ownership, regions, runtime helpers)
  -> clang                 textual .ll -> object / LTO bitcode / executable (driver: main.rs, toolchain.rs)
```

Toolchain/modes layered around the pipeline:

- `src/pgo.rs` — IR-level PGO (`-fprofile-generate` / `-fprofile-use`), per-benchmark
  profile directories and freshness manifests (AX-090).
- `src/sanitizer.rs` + `src/codegen/sanitize_ir.rs` — sanitizer/hardening profiles and
  IR-side instrumentation (UBSan checks, CFI metadata/tests, SafeStack/ShadowCallStack
  attributes; AX-098).
- `src/codegen/hardening.rs` — target-aware `hardened` profile IR attributes/module flags
  (AX-097).
- `src/fmt.rs` — token/trivia-preserving idempotent `archx fmt` (AX-102).
- `src/migrate.rs` + `src/migrate/infer.rs` — compat→native source rewriter (AX-019).
- `src/explain_perf.rs`, `src/check.rs` — representation-tier cost notes and
  CPython differential gate (AX-018/AX-017).
- `src/target.rs` — four target triples, clang target arguments, platform runtime selection.
- `src/codegen/prune.rs`, `src/codegen/proofs.rs` — dead private helper/global pruning
  (AX-020) and proof-carrying `nsw`/`nuw` registry/audit (AX-068).
- `src/codegen/place.rs` — value-semantics lvalue writeback for nested places/method calls
  (AX-119).

---

## 3. Core Memory & ABI Representations

Full layouts and tags are normative in SPEC.md section 17; the summary:

| Archx Construct | LLVM IR Representation | Key Invariants |
|---|---|---|
| `int` | `i64` (`align 8`) | Checked `+ - *` via `llvm.s{add,sub,mul}.with.overflow.i64`; `nsw`/`nuw` only with `archx.proof`. Compat growth sites use `%ArchxBig { i64 small, ptr heap }`. |
| `float` | `double` (`align 8`) | IEEE-754 binary64; `-ffp-contract=off`; no fast-math. |
| `bool` | `i1` in SSA, `i8` in containers | `True`/`False` (`true`/`false`); conditions require `bool`. |
| `str` (`string`) | `%ArchxStr = { i64, i64 }` (16 B) | Word 0 = `(len:u32) \| (prefix4 << 32)`; word 1 = inline `bytes[4..12]` when `len <= 12`, else `(ptr & -4) \| tag` (0 static, 1 heap, 2 region). |
| `list[T]` / `[T]` | `%ArchxVec = { i64 len, i64 cap, ptr data }` (24 B, align 16) | `0 <= len <= 2^47`; positive capacity = heap, negative capacity = borrowed stack/region effective capacity `-cap` (AX-094). |
| `dict[K,V]` / `set[T]` | `%ArchxDictHdr { len, used, mask, meta, ctrl, keys, vals }` (64 B), tagged header pointer in `i64` | Dense insertion-ordered arrays + SIMD control bytes; pointer tag 1 heap / 2 region. |
| `(T1, ...)` | `{ IR(T1), ... }` | Unboxed stack/register aggregate; recursive drop/clone/promotion. |
| `T \| None` | `{ i1, IR(T) }` | Flow-sensitively narrowed; `None` = 0, `Some` = 1. |
| `Result[T, E]` (native) | `%ArchxResult_R_<ok>_<err> = { i1, [N x i64] }` | `N = max(type_slot_words(ok), type_slot_words(err))`; payload at byte offset 8; no unwind tables. |
| `enum Name` | `%ArchxEnum_Name = { i64, [W x i64] }` | Tagged stack-inline sum; exhaustiveness checked in `match`; variant-dispatched drop/clone/promotion. |
| `struct Name` | `%ArchxStruct_Name = { fields... }` | Unboxed value layout; SoA planes for fixed local arrays; unchanged by AX-052 boxed classes. |
| `class` / `trait` | Handle `%ArchxStruct_C = { ptr }`; object `%ArchxObj_C = { ptr vtable, i64 rc, base fields..., own fields... }` | Single base + multiple traits; vtable `[dtor, descriptor, method slots...]`; direct `fastcc` calls when unique implementation is provable, vtable dispatch otherwise; dynamic `any` tag 12 carries object cell + descriptor. |
| generator value | Refcounted wrapper `{ i64 rc, ptr frame }`; `%ArchxAny` tag 13 | LLVM coroutine intrinsics (`presplitcoroutine`, `llvm.coro.*`); promise `{ yielded, sent, returned }`; CoroSplit owns frame state machine. |
| `any` (Tier-2 dynamic) | `%ArchxAny = { i64 tag, i64 w1, i64 w2 }` (24 B) | Tags 0 None, 1 bool, 2 int, 3 float, 4 str, 5 list, 6 dict, 7 set, 8 heap bigint, 9 function env, 10 boxed tuple, 11 user struct/enum cell, 12 boxed class/trait, 13 generator. |
| `Fn[...]` | Pointer to refcounted env `{ rc, typed_thunk, any_thunk, drop_fn, sig_id, captures... }` | Direct-call fast path for non-escaping nested functions; captures cloned by value. |
| `with region:` / `region:` | `%ArchxRegion = { ptr, ptr, ptr, ptr }` | `{ cur, end, head, tail }` over 64 KiB align-16 slabs; outermost exit rewinds `cur` to `head + 16`. |
| compat exception | `%ArchxExc { kind, refs, %ArchxStr msg, frames }` | Refcounted process-heap record + traceback frames; shared `linkonce_odr` pending/active slots. |

**Ownership.** Values are deterministic RAII (deep clone on copy, recursive drop on scope
exit/overwrite/return/break/continue/exception unwinding). Boxed classes, closure
environments and generator wrappers use non-atomic refcounts; cycles leak by design
(no cycle collector yet). Escape analysis promotes non-escaping allocations to stack/region
with proof markers; escaping returns/error arms deep-clone into heap ownership. See SPEC.md
section 16 and `docs/AX094_ESCAPE.md`.

---

## 4. Modular Source Layout

The compiler is deliberately split by responsibility rather than kept in one file:

- **Driver/CLI:** `src/main.rs` (argument parsing, single-file/project build/run, `fmt`,
  `migrate`, `check`, `explain`, PGO/sanitizer/profile selection, Windows PE normalization),
  `src/cli_cmds.rs`, `src/toolchain.rs`, `src/target.rs`, `src/manifest.rs`, `src/registry.rs`,
  `src/library.rs`, `src/archive.rs`, `src/interface.rs`, `src/pgo.rs`, `src/sanitizer.rs`.
- **Frontend:** `src/dialect.rs`, `src/lexer.rs`, `src/token.rs`, `src/ast.rs`,
  `src/parser/{mod,item,stmt,expr,typ}.rs`, `src/grammar/` (formal grammar/recognition),
  `src/migrate.rs` + `src/migrate/` (source rewriter/inference), `src/fmt.rs`.
- **Semantics/program graph:** `src/resolve.rs`, `src/type_resolve.rs`, `src/graft.rs` /
  `src/graft/`, `src/dialect_rules.rs`, `src/exceptions.rs`, `src/stdlib*`/bundled modules
  under `stdlib/`.
- **Backend (`src/codegen/`):** AST→IR lowering and ownership/runtime generation, including
  `mod.rs`, `stmt.rs`, `expr*.rs`, `loops.rs`, `functions`/`calls`/`methods`/`place.rs`
  (`assign.rs`), `ownership.rs`, `memory.rs`, `escape.rs` + `promotion.rs`, `generators.rs`,
  `inheritance.rs`, `fn_values.rs`/`cells.rs`, `tuples_enums.rs`, `pattern_match.rs`,
  `result.rs`, `exception.rs`, `any.rs`, `ffi.rs`, `library_exports.rs`,
  `hardening.rs`, `sanitize_ir.rs`, `prune.rs`, `proofs.rs`, `module_flags.rs`, and
  runtime emission modules (`runtime*.rs`).
- **Diagnostics/tooling:** `src/diag.rs`, `src/error_codes.rs`, `src/diagnose.rs`,
  `src/explain_perf.rs`, `src/check.rs`, plus `tools/` generators/auditors and `ci/` gates.
