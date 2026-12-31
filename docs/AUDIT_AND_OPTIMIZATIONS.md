# Audit & Safe LLVM Optimization Research (December 2026)

This round audited the current implementation through AX-046 and researched additional LLVM/clang
optimization options under Archx's priority order: **Safety > Speed > Flexibility**. No unsafe
optimization was enabled; unsafe options are explicitly listed and rejected.

## 1. What was checked

Repository state audited at `dfc5ef9` (AX-046) on branch `arena/fc59159e-archx-lang`; only
`opencode.jsonc` is untracked and nothing is pushed to remote.

### Tests run / re-run

| Suite | Result |
|---|---|
| `cargo test --bin archx` | 114 passed |
| `tests/error_codes.rs` | 4 passed (every emitted diagnostic still has a code) |
| `tests/ffi.rs` | 6 passed |
| `tests/libraries.rs` | 6 passed |
| `tests/targets.rs` | 4 passed |
| `tests/package.rs` | 10 passed |
| `tests/stdlib_io_time.rs` | 11 passed (previous run, unchanged) |
| `tests/stdlib_collections_string_json.rs` | 7 passed (previous run, includes NaN fix) |
| `tests/conformance.rs` | 1 passed: 124 probes, 99 match CPython, 25 documented xfail, 0 undocumented |
| Doc/consistency gates | all pass: `check_test_count`, `gen_tracker --check`, `gen_limitations --check`, `gen_error_codes --check`, `gen_dialect_matrix --check`, `sync_readme_benchmarks --check` |
| `RUSTFLAGS="-D warnings" cargo build --all-targets` | clean |
| Direct behavior probes | verified `/` true division, mixed int/float widening, value semantics, optional `let`, `def`/`fn` cross-dialect acceptance, typed native `pub fn` called from compat module, compat division-by-zero trap |

Known environment caveat: running the full `tests/cli.rs` on this Windows host with the zig-clang
wrapper has 3 pre-existing LTO/linker-runtime failures (compiler link toolchain limitation, not
an Archx logic failure); the rest of the CLI suite passed in the earlier run. CI runs the same
tests with real clang/lld on Linux/macOS/Windows.

### Audit findings (actual behavior differences / stale docs)

These were found by comparing source, behavior probes, generated docs, and prose:

1. **Dialect matrix drift (`docs/DIALECTS.md` / `src/dialect_rules.rs`):**
   * `runtime failure` was marked `enforced` with compat=`raises`, but real compat behavior is
     trap + exit 101 (also `LIMITATIONS.md` says this). Fix applied: row is now honestly
     `enforced: false` (planned CPython exceptions, AX-047).
   * `mixed numeric arithmetic` says native rejects int/float mixing, but real current behavior
     in both dialects widens to `float` (probe: `x=1; y=1.5; print(x+y)` -> `2.5`). The row is
     already marked `planned`; it is documented as intended future strictness, while
     `LANGUAGE.md` documents actual current behavior.
   * `int division` is marked `planned` but actual behavior already matches both cells (true
     division float; `7 / 2 -> 3.5`).
2. **Direct dialect check outside the matrix (`src/codegen/expr_arith.rs:206`):** float `%` uses
   `self.dialect == Dialect::Compat` directly (compat floor-mod vs native IEEE `frem`) instead of
   a matrix row. `REVIEW.md` records it as F6, but `DIALECTS.md` has no row. This violates the
   AX-016 "all divergences live in one table" rule; should become `Rule::FloatMod` in the matrix.
3. **`USAGE.md` stale statements** (fixed in this round): version title stayed `v0.8.0`;
   `/` was described as truncating int division (actually true float division); native Unicode
   row said code points (actually bytes); the Section 13 printing note claimed "no `repr` layer"
   (contradicting AX-024 compat repr); `pub fn` note said dual-ABI wrapper still awaited the
   module graph. `def`/`fn` and typed/untyped behavior is now described accurately in
   `docs/LANGUAGE.md`.
4. **README stale counts** (fixed): said 107/104 conformance probes while the probe set is 120.
5. **`LIMITATIONS.md` stale reason text:** generated from probe `xfail` comments; several still
   say "import is not implemented" (`090-mod_sys_argv`, `091-mod_open_file`, etc.) even though
   imports are implemented and the probes fail for different/remaining reasons. The generated
   limitation list is accurate about *which* probes fail, but the human reason strings need a
   pass updating probe comments.
6. **AX-015 status note** says the compat-calling-native wrapper awaits the module graph; a probe
   calling a native typed `pub fn answer() -> int` from a compat module worked (`42`). Broader
   dynamic/untagged cross-dialect signature combinations still need dedicated tests; note is
   stale rather than a confirmed breakage.
7. **Pre-existing compiler assertions verified working:** bounds/overflow trapping at `-O2`,
   value semantics for passing class/list to functions, `nan != nan` for `%ArchxAny` fixed in
   AX-044 round, C FFI struct ABI and target-selected runtime IR covered by `tests/{ffi,libraries,targets}.rs`.
8. **Still genuinely incomplete (tracked):** remaining P3 features (nested `def`/mutable-cell
   closures, generators, inheritance/interfaces, dunders, `*args`/`**kwargs`, general `with`,
   full pattern matching, traits/borrow annotations, async); AX-036 query-based incremental
   rebuilds (blocked); 25 conformance xfails; Windows `std.fs.list_dir` stub; `any` operator
   semantic gaps recorded in AX-023 notes (e.g. `bool & bool` result type, `str < str` trap,
   mixed any concat). AX-047 exceptions, AX-049 function values, AX-064 I/O errors, AX-067 entry
   points and AX-069 numeric semantics are now complete.

## 2. Current optimization pipeline (what already exists)

`src/toolchain.rs` / `src/main.rs` invoke clang with:

* default `-O2` (explicitly chosen over `-O3` after measurements in `OPTIMIZATION_AB.md`);
* `-ffp-contract=off` to preserve bit-identical IEEE/Python floating semantics;
* `-Wno-override-module` (IR is target-selected by codegen flags);
* optional `--lto=thin|full` (`-flto=thin`/`-flto`) with hidden visibility for LTO;
* `-fPIC` for `cdylib` objects on non-Windows; target `--target`/`--sysroot` for cross builds;
* link flags: `-lm` (non-Windows), `-llegacy_stdio_definitions` (Windows MSVC), manifest libs/dirs,
  ELF version script / macOS exported-symbols list for cdylib.

Compiler/IR-level safe optimizations already built:

* deterministic RAII drops/clones and on-demand runtime helper gating (dead helpers never emitted);
* internal/private linkage for private functions and helpers; `fastcc` internal ABI;
* checked integer overflow via `llvm.s*.with.overflow`; proven-bounded induction loops use
  `add nuw nsw`; constant-divisor guards elided;
* transparent AoS-to-SoA planarization for scalar-field local struct arrays (`noalias align 16`);
* 64 KB region bump arenas with root slab reuse and escape checking + return promotion;
* 16-byte prefix-SSO strings; prefix-reject short/long comparisons; compile-time constant folding;
* planar `<16 x i8>` SIMD SwissTable dict/set; 24-byte `%ArchxAny` with guarded specialization
  and deopt to generic helpers;
* unboxed tuples / `T | None` / stack algebraic enums with exhaustive match lowering;
* inline monomorphized generics, zero-heap lambdas, pre-sized comprehensions, generator folds,
  inline merge sort with inlined `key=`;
* range-guarded loop versioning and bounds-check elision where ranges are proven;
* checked `int(float)` via `llvm.fptosi.sat`; SIMD-friendly loop shapes verified in `ci/out/*.opt.ll`.

Measurements already recorded (do not redo without a reason): `-O3` ~0-2% noisy win and bigger
code so `-O2` stays default; `-march=native` rejected for portability/reproducibility;
`-ffast-math` rejected because it breaks CPython bit-identity; `-fno-math-errno` measured no
repeatable win and was not adopted; LTO is available as an explicit opt-in.

## 3. LLVM / clang optimization options researched

Sources consulted: Clang Compiler User's Manual (PGO section, optimization reports),
LLVM Language Reference (function/parameter attributes, metadata, aliases, vectorization,
loop metadata), and local `clang --help`/`zig cc --help` output.

### Already available / safe to keep or expose as explicit options

| Mechanism | What it does | Safety / verdict |
|---|---|---|
| `-O2`, `-O3`, `-Os` | LLVM middle-end optimization levels | safe; `-O2` measured best default, `-O3`/`-Os` remain user-selectable |
| `-flto=thin` / `-flto` | cross-module inlining/IPO + internalization | safe; already optional; good for multi-module graphs |
| `-fno-math-errno`, `-fno-trapping-math` etc. | assume math calls don't observe errno/traps | **not adopted**: changes observable float/errno contract; conservatively reject |
| PGO: `-fprofile-instr-generate` / `llvm-profdata` / `-fprofile-instr-use`, `-fcs-profile-generate`, `-fprofile-sample-use` | profile-driven branch layout, inlining, hot/cold splitting, register allocation hints | **semantically safe** (does not change program results); best next opt-in for real apps, provided profile files are committed for reproducible builds and CI validates identical stdout + ASan/LSan |
| `-fno-semantic-interposition` | allow optimizations assuming local definition isn't interposed | safe for executables/fully hidden libraries; we already use hidden visibility under LTO; test carefully for plugin/symbol interposition |
| `-fno-plt` (x86 ELF) | direct GOT calls instead of PLT for external calls | semantically safe; measure before adopting; not portable default |
| `-ffunction-sections` + `-fdata-sections` + linker `--gc-sections` / `-dead_strip` | drop unreferenced functions/data | safe *if exported symbols remain roots*; must not strip `pub fn` symbols (existing nm/export tests); best for cdylib or explicit opt-in, not silently for normal binaries |
| `--icf=all` (lld) | identical code folding | **not yet safe**: can merge distinct function addresses; wait until AX-049 function-value semantics are defined, or use safe ICF only with no address-identity assumptions |
| `-fomit-frame-pointer` | omit frame pointers where possible | default at `-O1+` on x86-64; already effectively active; sanitizer builds override |
| `-fmerge-constants` / `-fmerge-all-constants` | constant merging | default merge is fine; `-fmerge-all-constants` can change address identity and is not standard-conforming for mutable/address-observed things; avoid |
| `-fdata-sections` + PGO late splitting (`-fsplit-machine-functions`) | hot/cold function splitting | PGO-based, semantically safe, only useful once PGO is adopted |
| `-fstack-protector-strong`, `-fcf-protection`, `-Wl,-z,relro,-z,now` | security hardening (not speed) | safety/security positives; should be evaluated as opt-in/hardened build mode; stack protector may cost a few % |

### Safe IR-level improvements (Archx codegen, no UB assumptions)

1. **Proof-gated attributes/metadata on generated IR**
   * Add `noundef` to internal `fastcc` parameters/returns and runtime helper arguments where
     codegen guarantees initialized values (reduces poison-safe rewrites and helps SROA/IPO).
   * Add `nounwind`/`willreturn` to non-panicking runtime helpers and `nocapture`/`readonly`/
     `writeonly` to helpers whose contracts are already encoded in their signatures (many runtime
     helpers have partial annotations already; audit systematically).
   * Add `noalias`/`!alias.scope`/`!noalias` only where allocation/SoA ownership already proves
     non-aliasing; add `!range`, `!nonnull`, `!align`, `!dereferenceable` on SSA values from
     checked allocations and proven bounds.
   * Add `llvm.expect` / branch-weight metadata for trap/cold paths and loop guards; already
     `cold noreturn` on fail helpers — keep consistent.
   * Use `llvm.lifetime.start/end` on stack allocas (helps stack slot coloring) and
     `llvm.assume` for proven bounds conditions only.

2. **More proof-based check elimination**
   * Extend the existing monotonic `while`/range-guarded loop analysis to more induction
     patterns; remove a bounds/overflow check only when a proof holds, keep the fallback trap
     otherwise.
   * Hoist loop-invariant bounds/len loads and checks out of loop bodies.
   * Mark proven induction updates with `nuw nsw` only after a validated range proof.

3. **Safe representation optimizations already on the roadmap**
   * Multi-operand string concatenation fusion (`"a" + b + "c"`) into one computed-length
     allocation + memcpy (preserves SSO/ownership; avoid intermediate allocations).
   * Whole-program/SoA parameter passing for internal helpers that don't escape/alias; keep
     proof checks and fallback AoS path.
   * Escape analysis promotion of non-escaping heap lists/strings to stack/region storage with
     deterministic drops (never move address-observed values unsafely).
   * Small-buffer/temporary stack promotion in string-building loops; never bypass bounds/drop.
   * Better codegen for repeated `len(list)`/`len(str)` in loops from the same unchanged binding
     (already partially done); verify aliasing/mutation invalidation.

4. **Loop/vectorization metadata after proofs**
   * `llvm.loop.vectorize.enable` / `interleave.count` / `unroll.count` only on loops proven
     alias-free and bounds-safe; currently LLVM auto-vectorizes where it can prove this.
   * `llvm.loop.parallel_accesses` / `llvm.access.group` only for provably independent
     iterations (SoA planes, independent list updates); never speculative on user aliasing.
   * Prefer cheap multi-versioning fallback (scalar path) over unsafe assumptions.

5. **PGO workflow (recommended next opt-in feature)**
   * CLI `--pgo-generate <dir>` and `--pgo-use <file>`; compile with
     `-fprofile-instr-generate`, run workload, merge with `llvm-profdata merge`, rebuild with
     `-fprofile-instr-use=<profdata>`.
   * Safety: profile only guides layout/inlining/branch probabilities; results must remain
     byte-identical in tests; commit the `.profdata` or use deterministic CI profile; ASan/LSan
     and cross-platform output tests must pass both with and without profile.
   * Optionally add `-fcs-profile-generate` (context-sensitive) and sample PGO
     (`-fprofile-sample-use`) later; sampling avoids instrumentation overhead.

6. **Linker/size optimizations (safe, measured)**
   * `-fno-plt` on ELF (measure first).
   * Function/data sections + GC for `cdylib`/`staticlib` (preserve exported wrapper roots and
     symbol-map contract; check `nm` tests).
   * Linker dead stripping on macOS (`-Wl,-dead_strip`) and `/OPT:REF` on Windows MSVC target
     only after tests prove exported symbols survive.
   * Optional `--strip` (size only, not speed; removes debug/symbol tables; keep opt-in and off
     for reproducibility artifacts that expect symbol checks).

7. **Security/safety hardening to evaluate (priority > speed)**
   * CI already runs ASan+LSan; add UBSan (`-fsanitize=undefined`) and potentially
     `-fsanitize=integer`/bounds on a test subset (with known intentional traps).
   * Optional hardened build mode with `-fstack-protector-strong`, `-D_FORTIFY_SOURCE` for any
     embedded C runtime helpers, PIE/RELRO/full RELRO link flags.
   * Miri-like/UB-check pass over emitted IR attributes: reject unjustified `nsw/nuw`, `inbounds`
     on possibly out-of-bounds GEPs, `dereferenceable`/`nonnull` without proof.

### Unsafe or rejected options (do not enable by default)

* `-ffast-math`, `-Ofast`, `-fno-signed-zeros`, `-freciprocal-math`, `-fno-trapping-math`,
  `-funsafe-math-optimizations`: break IEEE/Python-identical float results and NaN behavior.
* `-march=native`: breaks portable/reproducible builds (would generate host-specific binaries);
  could be an explicit `--cpu=native` opt-in only, with clear documentation, never default.
* Disabling bounds checks/overflow traps globally (`-fno-sanitize`-style language bypass, or
  replacing checks with `nsw`/`inbounds` without proof): forbidden by safety priority; only the
  existing per-function audited `@archx.unsafe` opt-outs may waive them.
* `-fno-stack-protector` / `-fno-unwind-tables` as defaults: no safety/perf trade; unwind tables
  will matter for AX-047 exceptions; stack protector is a safety feature.
* `--icf=all` before function-value semantics are settled; `-fmerge-all-constants` before
  address identity rules are settled.
* `-polly` / polyhedral transforms: not shipped by the current clang/zig toolchain; revisit only
  if available and measured, with the same safety gates.
* `-fprofile-use` without committing profile data: would break AX-012 byte-identical
  reproducibility; only allow with explicit profile path and documented reproducibility policy.

### Recommended implementation order (safe first)

1. Add missing proof-gated IR attributes/metadata + loop fallback tests (biggest low-risk LLVM win).
2. Implement multi-concat string fusion and hoisted/proved bounds checks; bench with ASan/leak
   gates and `ci/perf_gate.sh`.
3. Add optional PGO CLI workflow with committed-profile reproducibility test.
4. Add optional safe linker size flags for libraries (`--gc-sections`/dead_strip) while preserving
   exported symbol contract; measure `-fno-plt`.
5. Add UBSan/hardened-build CI lane; always keep `-ffp-contract=off` and no fast-math.

## 4. Practical usage guide for the current language

See [`LANGUAGE.md`](LANGUAGE.md) for the complete current syntax, type table, rules, safety
contract, and the Python/C/Rust/Archx comparison.
