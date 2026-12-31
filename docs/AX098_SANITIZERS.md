# AX-098 — Sanitizer Matrix Beyond ASan/LSan

## Overview

AX-098 adds seven sanitizer / stack-hardening profiles to the Archx driver and CI:

| Profile | Primary target | Mechanism | Published log |
|---|---|---|---|
| `ubsan` | any host (CI: x86_64 Linux) | Archx IR UBSan checks (overflow flags, div/rem, shifts, float→int casts) | `ci/logs/ubsan.log` |
| `msan` | x86_64 Linux | Clang LLVM IR MemorySanitizer pass (+ origins, PIE) | `ci/logs/msan.log` |
| `tsan` | x86_64 Linux | Clang LLVM IR ThreadSanitizer pass (PIE) | `ci/logs/tsan.log` |
| `hwasan` | AArch64 Linux | Clang LLVM IR HWASan pass (top-byte-ignore) on `ubuntu-24.04-arm` | `ci/logs/hwasan.log` |
| `cfi` | x86_64 Linux | Archx-emitted `!type` metadata + `llvm.type.test`, lowered by full LTO + lld | `ci/logs/cfi.log` |
| `safe-stack` | x86_64 Linux | SafeStack pass on Archx functions marked `safestack` | `ci/logs/safe_stack.log` |
| `shadow-call-stack` | AArch64 Linux | ShadowCallStack pass on Archx functions marked `shadowcallstack` + CI x18 runtime wrapper | `ci/logs/shadow_call_stack.log` |

Each profile runs the same **11 targets** as the existing ASan+LSan gate:

```
examples/arrays.archx.lang
examples/structs_regions.archx.lang
examples/pythonic.archx.lang
examples/collections_dynamic.archx.lang
examples/enums_matching.archx.lang
examples/comparison/full_tour_pythonic.archx.lang
examples/comparison/full_tour_speed.archx.lang
benchmarks/composite.archx.lang
benchmarks/nbody_float.archx.lang
benchmarks/dict_bench.archx.lang
benchmarks/dict_dynamic.archx.lang
```

The existing ASan+LSan and independent `ci/leakcheck.c` gates are unchanged.

## Research: what actually instruments LLVM IR input?

Archx is not a C compiler frontend: it emits textual LLVM IR and invokes clang on that `.ll`
file. Several flags that work for C/C++ input are **silent no-ops on raw LLVM IR** because the
instrumentation is emitted by Clang's C/C++ CodeGen, not by an LLVM pass. This was verified
locally with the available LLVM 22.1.8 clang by feeding hand-written `.ll` probes (`add nsw`,
`sdiv`, escaping `alloca`, indirect call) through each flag and inspecting the assembly/IR:

| Flag | Works on `.ll` directly? | Evidence | Decision for Archx |
|---|---|---|---|
| `-fsanitize=address,leak` | Yes (LLVM IR pass) | existing CI + probe emits `__asan_*` | existing ASan/LSan job kept |
| `-fsanitize=memory` | Yes (LLVM IR pass) | probe emits `__msan_param_tls`, `__msan_memset`, … | use directly |
| `-fsanitize=thread` | Yes (LLVM IR pass) | probe emits `__tsan_func_entry` / `__tsan_*` | use directly |
| `-fsanitize=hwaddress` | Yes (LLVM IR pass) | AArch64 probe emits `hwasan.module_ctor`, tag checks | use directly |
| `-fsanitize=undefined` | **No — frontend-only** | probe with `add nsw`/`sdiv`/`alloca` produced **zero** `__ubsan` checks | **rejected as a raw flag**; implement Archx IR UBSan checks |
| `-fsanitize=cfi-icall` | **No — frontend metadata** | `.ll` probe produced zero CFI checks/typeids; C input produced `llvm.type.test` + `!type !N = !{i64 0, !"..."}` + `CFI Canonical Jump Tables` flag | **rejected as a raw flag**; emit checks/metadata in Archx codegen |
| `-fsanitize=function`, `-fsanitize=kcfi` | **No — frontend metadata** | same metadata/check frontend dependency | not used |
| `-fsanitize=safe-stack` | Only for functions with the `safestack` attribute | hand `.ll` without attribute produced no unsafe stack; with `attributes #0 = { safestack }` produced `__safestack_unsafe_stack_ptr` | add `safestack` attribute to every Archx define |
| `-fsanitize=shadow-call-stack` | Only for functions with `shadowcallstack`; AArch64 only | `.ll` without attribute produced no x18 accesses; with `attributes #0 = { shadowcallstack }` produced `str x30, [x18], #8` / `ldr x30, [x18, #-8]!` | add `shadowcallstack` attribute to every Archx define; supply runtime in CI |

Additional platform constraints verified or established from the LLVM/Ubuntu packages:

* **Mutually exclusive sanitizers:** ASan, MSan, TSan and HWASan cannot be combined (separate
  runtimes, conflicting shadow memory). Every profile is a separate executable and separate
  log. CFI/safe-stack/shadow-call-stack run as standalone profiles too.
* **MSan:** requires PIE, all program code instrumented (including the Archx runtime IR, which is
  in the same module), and libc interceptors. The Ubuntu compiler-rt package ships
  `libclang_rt.msan-x86_64.a` for x86_64 Linux; this matrix runs it there with
  `-fsanitize-memory-track-origins=2 -fPIE -fno-omit-frame-pointer -fno-optimize-sibling-calls`
  and `-pie`.
* **TSan:** Linux x86_64, PIE; Ubuntu ships `libclang_rt.tsan-x86_64.a`. Newer Ubuntu kernels
  can use high ASLR entropy (`vm.mmap_rnd_bits=32`) which trips TSan's
  `unexpected memory mapping` shadow-memory check. CI sets `vm.mmap_rnd_bits=28` when
  permitted, and `ci/sanitizers.py` also retries under `setarch $(uname -m) -R`.
* **HWASan:** production-ready on AArch64 Linux (kernel 5.4+ tagged address ABI). x86_64 HWASan
  is experimental and requires Intel LAM hardware/kernel support not present on CI; Windows
  zig-clang rejects `-fsanitize=hwaddress` outright. Cross-compiling from x86_64 Ubuntu cannot
  use the host `libclang-rt-dev` package (its amd64 file list only contains x86_64/i386 runtimes),
  and QEMU user-mode does not faithfully emulate AArch64 TBI/tagged-address ABI. The genuinely
  best option is a native AArch64 runner: the workflow uses `ubuntu-24.04-arm` and verifies
  `libclang_rt.hwasan-aarch64.a` from `libclang-rt-<major>-dev` before running.
* **CFI:** Clang docs require LTO and hidden LTO visibility; Ubuntu ships `lld` and
  `libclang_rt.cfi-*.a` plus `share/cfi_ignorelist.txt`. Archx uses **full LTO** (`-flto`):
  locally, `-flto=thin` on LLVM 22 + lld hit `error: inconsistent LTO Unit splitting (recompile
  with -fsplit-lto-unit)` even on plain C input through the zig driver, while full LTO linked.
  Thin LTO is unnecessary for the 11 small single-module targets. All indirectly-called Archx
  functions (closure/named typed thunks, erased-ABI `any` thunks, drop functions) have **internal
  linkage**, which is hidden LTO visibility for LowerTypeTests. The driver forces LTO for `cfi`
  and the harness adds `-flto -fuse-ld=lld -fsanitize=cfi-icall`.
* **SafeStack:** compiler-rt ships `libclang_rt.safestack-{x86_64,aarch64}.a`; DSOs are not
  supported by SafeStack, so sanitizer profiles reject library crate types. The Archx corpus has
  no `setjmp`/exceptions/signal-alternate-stack interactions.
* **ShadowCallStack:** the LLVM docs explicitly state that compiler-rt provides **no runtime**
  and that the OS/application must allocate the shadow stack. The runtime uses x18; Linux
  AArch64 does not reserve x18 in AAPCS64 (glibc may clobber it), and Clang rejects the flag on
  Darwin (`error: ShadowCallStack attribute not supported on Darwin`). Android bionic is the
  only production OS runtime. Simply linking an AArch64 Linux binary with the flag and no
  runtime crashes at the first prologue (false security). The chosen solution is:
  1. Archx IR marks every function `shadowcallstack`;
  2. `ci/scs_runtime.c` is compiled **without** SCS instrumentation (`-ffixed-x18`) and linked
     with `-Wl,--wrap=main`; `__wrap_main` sets x18 to a static 1 MiB shadow stack and calls the
     instrumented `main`;
  3. `ci/sanitizers.py` reads the undefined symbols of the Archx object with a zero-dependency
     ELF64 reader and generates `__wrap_<symbol>` stubs that save x18/x30, call `__real_<symbol>`,
     and restore them — so glibc (and compiler-rt builtins) may freely clobber x18 across libc
     calls without corrupting the shadow stack pointer;
  4. the harness compiles each target to assembly first and **requires** x18 save/restore
     instructions (`str/ldr x30, [x18...]`) before linking; missing instrumentation fails the
     run.
  This runtime assumes a single-threaded program with no libc callbacks into Archx code (true
  for the 11-target corpus); a threaded embedding would need per-thread shadow stacks and a
  `pthread_create` hook.
* **Windows zig-clang limits:** the local Windows zig-clang 22 accepts `-fsanitize=undefined`
  (zig ships its own UBSan runtime) and `-fsanitize=address` fails to link (`__asan_init`
  unresolved), while MSan/TSan/HWASan/SafeStack are rejected for the
  `x86_64-unknown-windows-gnu` target and CFI has no Linux lld/ignorelist. The sanitizer matrix
  is therefore CI-gated on Linux runners; only UBSan could be executed locally (and does not rely
  on zig's frontend UBSan — Archx's own IR checks run).

## Implementation

### Driver (`src/sanitizer.rs`, `src/main.rs`, `src/toolchain.rs`)

* `Sanitizer` enum/spec is the single source of truth for profile name, target contract, opt
  level (`-O1` for all profiles; `-O` overrides), compile/link flags, runtime env and LTO/runtime
  requirements.
* Single-file CLI: `archx <file> --sanitizer <name>` (aliases: `undefined`, `memory`, `thread`,
  `hwaddress`, `safestack`, `scs`). `--emit-ir` still emits IR; CFI/UBSan/SafeStack/SCS IR
  transforms are applied at emission time so `--sanitizer cfi --emit-ir` is inspectable on any
  host and is what `ci/sanitizers.py` feeds to clang.
* Introspection subcommand used by scripts and humans:
  * `archx sanitizer list` — profiles, target requirement, description.
  * `archx sanitizer flags <name>` — machine-readable `profile/log/opt/target/compile/link/env/
    requires_lto/requires_harness_runtime` lines.
* Project built-in profiles: `archx build --profile ubsan|msan|tsan|hwasan|cfi|safe-stack|
  shadow-call-stack` (alongside the existing `debug|release|hardened|pgo|bolt`). Target
  validation rejects unsupported `<profile, target>` pairs with `E0001` before invoking clang.
  Library crate types are rejected for sanitizer profiles. `shadow-call-stack` is
  instrumentation-only in the driver: linking it directly fails with an actionable error
  explaining that the CI harness supplies `ci/scs_runtime.c` + x18-preserving wrappers (no
  silently crashing binary).
* CFI forces full LTO and hidden visibility; other profiles combine with `--lto` if requested.
  Compile flags join the `.archx-obj` cache key (existing AX-101 mechanism), so sanitized objects
  never collide with ordinary ones.

### IR transforms (`src/codegen/sanitize_ir.rs`, `src/codegen/fn_values.rs`)

* **UBSan:** every function body is scanned; before relevant instructions the pass inserts calls
  to private helpers that report `runtime error: ...` via `printf` and `exit(1)`:
  * `add/sub/mul` with `nsw` → signed overflow intrinsics check (`llvm.s{add,sub,mul}.with.overflow`);
  * `add/sub/mul` with `nuw` → unsigned overflow intrinsics check;
  * `sdiv/srem` → divisor zero and `INT_MIN / -1` / `INT_MIN % -1`; `udiv/urem` → divisor zero;
  * `shl/lshr/ashr` → shift amount ≥ bit width; `shl nuw/nsw` → shifted-out bits check;
  * `fptosi/fptoui` (double/float → i8/i16/i32/i64) → NaN/range check.
  Helpers/globals/declarations are only emitted for operations actually present; no flags or
  runtime library are required. Bounds/null/alignment are already guarded by Archx's emitted
  checks and the ASan/LSan job.
* **CFI:** `fn_values.rs` emits a `cfi` `llvm.type.test` + `llvm.ubsantrap(i8 2)` guard before
  every Archx indirect call (`%df` drop, typed thunk call in `archx_fn_drop`/`any` thunk/typed
  call, erased `any_thunk` call). Type IDs are `archx.fn.<sig-hash>`, `archx.fn.any`,
  `archx.fn.drop`. Thunk/drop define lines carry a temporary `; archx.cfi_type=` marker;
  `sanitize_ir` converts it to `!type !N` metadata, adds
  `!{i32 4, !"CFI Canonical Jump Tables", i32 1}` to `!llvm.module.flags`, and declares the two
  intrinsics. `llvm.type.test` is lowered by LLVM's LowerTypeTests pass during the full-LTO link.
  The harness self-test links two hand-written CFI probes: matching type-id must exit 0; a
  mismatched type-id must trap.
* **SafeStack / ShadowCallStack:** `sanitize_ir` appends `#N` to every `define` and emits
  `attributes #N = { safestack }` or `{ shadowcallstack }` before module metadata. This is what
  makes the LLVM passes actually instrument handwritten IR.
* All transforms are gated by the selected profile; default IR and all non-sanitizer behaviors /
  object-cache paths are unchanged.

### Harness (`ci/sanitizers.py`, `ci/scs_runtime.c`)

* Reads flags/env from `archx sanitizer flags <name>`, emits IR with `--emit-ir --sanitizer`,
  verifies expected IR instrumentation (`__archx_ubsan_*` checks, CFI type tests/metadata/
  module flag, safestack/shadowcallstack attributes on all defines, SCS x18 asm instructions),
  builds with clang (`-flto -fuse-ld=lld` for CFI), checks runtime/binary markers, runs the
  binary with the profile's `*_OPTIONS`, scans stdout+stderr for sanitizer findings, and fails
  on any finding, non-zero exit, missing instrumentation, build failure or missing target.
* Planted-finding self-tests run before the corpus for every profile:
  * UBSan: mutates a real UBSan-instrumented Archx IR `sdiv` check to divide by zero and expects
    `runtime error: division by zero` + non-zero exit;
  * MSan: uninitialized malloc read;
  * TSan: two-thread unsynchronized increment (`pthread_create`);
  * HWASan: heap use-after-free;
  * CFI: positive + mismatched-type probes as above;
  * SafeStack: escaping volatile stack buffer, expects `__safestack` instrumentation in asm;
  * SCS: each target's assembly must contain `x18` save/restore instructions.
* Writes `ci/logs/<profile>.log` per profile (`safe_stack.log`, `shadow_call_stack.log` for
  hyphenated names) and prints a summary. Strict by default; `--allow-unsupported` exists only
  for local audits on hosts where a profile cannot run and records an honest `UNAVAILABLE` log
  instead of claiming clean. Timeouts are configurable (`--timeout`).
* `ci/scs_runtime.c` is the minimal AArch64 Linux ShadowCallStack runtime (x18 init + main
  wrapper); wrapper stubs are generated from the object's ELF undefined symbols.

### CI wiring (`.github/workflows/ci.yml`)

* `build-and-test` (ubuntu-latest x86_64): the existing clang-setup step now also ensures `lld`
  and the runtime package matching `clang -dumpversion` (`libclang-rt-<major>-dev`, fallback
  `libclang-rt-dev`) so MSan/TSan/CFI/SafeStack runtimes and `cfi_ignorelist.txt` exist. After
  the ASan/LSan and independent leakcheck steps it runs
  `python3 ci/sanitizers.py --archx ./target/release/archx --profiles ubsan,msan,tsan,cfi,safe-stack`.
  Logs land in `ci/logs/{ubsan,msan,tsan,cfi,safe_stack}.log` + `ci/logs/sanitizers-x86.log`.
* New `sanitizers-arm64` job (`ubuntu-24.04-arm`, the fifth concurrent runner): installs
  clang/lld + `libclang-rt-<major>-dev`, checks `libclang_rt.hwasan-aarch64.a`, builds release,
  runs `python3 ci/sanitizers.py --archx ./target/release/archx --profiles hwasan,shadow-call-stack`,
  publishes `ci/logs/{hwasan,shadow_call_stack}.log`, `sanitizers-arm64.log`,
  `toolchain-arm64.log`, `build-arm64.log` as artifact `ci-sanitizers-arm64`.
* `save-ci-records` now needs `sanitizers-arm64` too and copies its `*.log` files into
  `ci/logs/`, so all seven sanitizer logs are committed alongside the existing CI logs and
  uploaded in the `ci-linux` / `ci-sanitizers-arm64` artifacts. No existing job/step was removed.

## Local verification vs CI-gated status (honest report)

Environment: Windows x86_64, zig-clang 22.1.8 (LLVM 22.1.8), rustc/cargo 1.101, Python 3.14;
`ARCHX_CC` points at the zig-clang wrapper. Never claim all seven ran locally.

**Ran clean locally (real execution on the 11 targets):**

* **UBSan** (`python ci/sanitizers.py --archx target/debug/archx.exe --profiles ubsan`):
  planted division-by-zero self-test caught (exit 1, `runtime error: division by zero`);
  11/11 targets emitted 14..550 IR checks each, built and ran with exit 0 and 0 findings
  (log `ci/logs/ubsan.log`). Note: this is Archx's IR UBSan pass, not zig's frontend UBSan.

**CI-gated (could not link/run on Windows; logged honestly as UNAVAILABLE locally):**

* **MSan, TSan** — require x86_64 Linux runtimes (`libclang_rt.msan/tsan-x86_64.a`), not present
  in Windows zig-clang. Local evidence: clang IR pass probes emitted `__msan_*` / `__tsan_*` on
  Archx IR; planted C probes and 11-target runs are in the Linux CI job.
* **CFI** — needs Linux ELF + lld + ignorelist/full LTO; verified locally that emitted CFI IR
  parses/compiles with clang (`-flto -fsanitize=cfi-icall -fno-sanitize-ignorelist`) and that a
  full-LTO link of Archx's captured-closure CFI IR succeeds; LowerTypeTests trap behavior and
  11-target runs are CI-gated (self-test positive/negative probes gate them in CI).
* **SafeStack** — Windows zig-clang rejects `-fsanitize=safe-stack` for the target; local cross
  compilation (`--target=x86_64-linux-gnu -O1 -fsanitize=safe-stack -S`) of Archx IR verified
  `safestack`/`unsafe_stack`/TLS instrumentation on every sampled target (`arrays`,
  `structs_regions`, `pythonic`, `collections_dynamic`, `full_tour_pythonic`; e.g. 26
  instrumented functions in `collections_dynamic`), and the planted unsafe-alloca C probe emits
  `__safestack_unsafe_stack_ptr`. Runtime link/run is CI-gated.
* **HWASan** — AArch64-only; local AArch64 cross-compile asm probe emitted HWASan globals/tag
  checks, but there is no usable AArch64 HWASan runtime/execution on Windows x86_64; native
  `ubuntu-24.04-arm` CI job runs it.
* **ShadowCallStack** — local AArch64 cross-compile verified `str/ldr x30, [x18]` instrumentation
  on all 11 targets (4..50 x18 pairs per target), `ci/scs_runtime.c` compiles for
  `aarch64-linux-gnu -ffixed-x18`, the ELF64 undefined-symbol reader finds all libc/compiler-rt
  references (20 distinct symbols across the corpus), and generated wrapper stubs assemble
  cleanly for AArch64. Running under the x18 runtime is CI-gated on `ubuntu-24.04-arm`.

**Existing checks run locally:** `RUSTFLAGS="-D warnings" cargo build --all-targets` (clean, no
warnings); `cargo test --no-fail-fast` ran all test binaries: 128/128 unit tests pass, and every
integration suite passes except 3 pre-existing local Windows zig-clang LTO link tests
(`build_accepts_an_lto_mode_for_every_target`, `emit_opt_ir_fails_explicitly_without_lld`,
`lto_off_thin_and_full_binaries_agree`), which fail inside `lld-link` with missing long-double
symbols from zig's `compiler_rt` (`lrintl`, `modfl`, `frexpl`, …) before AX-098 code runs — the
same failure any raw `-flto` link hits with this local zig install; `python
tools/audit_proofs.py --archx target/debug/archx.exe` reports OK; `python tools/check_binaries.py`
reports no tracked binaries; no new `#[test]` attributes were added (the base commit c310833
already has 393 test attributes while README claimed 359, so `tools/check_test_count.py` is
pre-existing stale and untouched because README is outside AX-098's allowed files).

## Remaining limitations

* **UBSan scope:** Archx's IR pass covers arithmetic overflow (`nsw`/`nuw`), div/rem,
  shifts and float→int casts. It is not Clang's full `-fsanitize=undefined` runtime suite: pointer
  bounds/null/alignment/VLA/object-size checks are Archx's own emitted guards/ASan's job, and C
  FFI helper code is not instrumented. This is deliberate because clang's
  `-fsanitize=undefined` is a no-op on `.ll` input.
* **MSan:** requires all code instrumented; Archx runtime IR is in the same module (so it is
  instrumented) and libc uses MSan interceptors, but calling into an uninstrumented external C
  library via FFI can produce false positives/negatives. Only x86_64 Linux is enabled in the
  matrix.
* **TSan:** the 11-target corpus is single-threaded, so TSan's value there is runtime/toolchain
  coverage (a planted pthread race self-test proves the detector actually fires). High-entropy
  ASLR kernels may need `vm.mmap_rnd_bits=28` or `setarch -R`; the harness retries but cannot
  guarantee a locked-down runner allows personality changes.
* **HWASan/SCS:** require the AArch64 Linux runner (`ubuntu-24.04-arm`) and its kernel tagged
  address ABI. SCS's CI runtime assumes single-threaded execution/no libc callbacks and wraps
  external symbols discovered in the Archx object; a threaded program or callbacks from libc
  (e.g. `qsort` comparator into instrumented code) would need a per-thread runtime and
  additional wrappers.
* **CFI:** covers Archx first-class function values and closure/drop/any thunk calls, requires
  full LTO + lld + Linux ELF, and does not implement cross-DSO CFI. Raw `extern "C"` function
  pointers are not first-class Archx values (as documented in AX-049), so they are outside CFI's
  indirect-call set.
* **SafeStack:** binary crates only (shared libraries unsupported by SafeStack); no unsafe
  stack is created for targets/functions whose stack objects the pass proves safe, which is why
  the planted escaping-alloca probe is the authoritative pass self-test.
* **Toolchain/runtime packages:** the Linux jobs install `lld` and the compiler-rt runtime
  package matching the default clang major version; on Windows zig-clang only UBSan ran locally,
  and all non-UBSan local logs are intentionally `UNAVAILABLE` (CI-gated), not claims of zero
  findings. The AArch64 job requires the `ubuntu-24.04-arm` GitHub-hosted runner.

## AArch64 HWASan status and LLVM/clang requirements (AX-098 follow-up)

Requirements checked against the Clang HWASan design and user docs
(clang.llvm.org/docs/HardwareAssistedAddressSanitizer.html and ...Design.html):

* AArch64 HWASan needs Top-Byte-Ignore (address tagging), which is architectural in ARMv8; the
  Linux tagged-address ABI needs kernel 5.4+. Errors are raised by `HLT` and handled by the
  HWASan runtime's signal handler; an unhandled signal death (here SIGILL) therefore means the
  runtime handler did not take the fault, not that the sanitizer is absent.
* Heap is tagged by malloc, stack by the prologue/epilogue, globals by a static tag in the symbol
  address plus the `hwasan_globals` section. Functions can be excluded with
  `__attribute__((no_sanitize("hwaddress")))` or an ignorelist.
* x86_64 HWASan is experimental (Intel LAM, or page aliasing for heap only and unsafe with fork).

Current evidence (CI run 52912162725, commit 2b8be93): HWASan self-test PASS, 6/11 CLEAN, 5/11 die
with SIGILL. The runner is aarch64 Linux 7.0 with clang 18.1.3 and `libclang_rt.hwasan-aarch64.a`,
so the profile is not honestly UNAVAILABLE; it stays FAIL until the faulting site is known.
Archx UBSan (x86_64) is clean on the same five targets, so the fault is HWASan-specific.

Harness change: a sanitized binary that dies by signal is now re-run under `gdb -batch` and the
faulting PC, symbol and disassembly are logged (`diagnose_signal` in `ci/sanitizers.py`). gdb is
installed by the AArch64 job. The AArch64 sanitizer step now writes its log directly (no pipe)
after deleting any stale copy, and appends `harness exit code`.

Limitation (open): the gdb diagnosis did not reach `ci/logs` in run 52912162725 because the
`ci-sanitizers-arm64` artifact was not copied by `save-ci-records`. Next step: capture it in-repo
and fix the faulting codegen/runtime site, or keep the profile FAIL.

## Root cause found (integrator, 2026-12-31; run 52924616961)

The gdb diagnosis reached the repo once the combined log was renamed to the
collision-proof `ci/logs/sanitizers-arm64-run.log` (the old filename was
overwritten in save-ci-records by the stale committed copy). Faulting
instruction: `.inst 0xb2e77fe0` — a SUBG (MTE tag-arithmetic) in HWASan's
tagged-global addressing sequence at a printf call site. ADDG/SUBG/IRG are
Decode_UNDEF without FEAT_MTE (ARM ARM); the runner CPU has TBI but no MTE, and
clang's generic AArch64 enables +mte, so HWASan emits them for globals. Same
signature as google/sanitizers#1241 (Raspberry Pi 4).

Fix integrated: `-march=armv8-a` added to the HWASan profile compile flags in
`src/sanitizer.rs` (the harness reads flags via `archx sanitizer flags hwasan`).
Without +mte the backend uses the MOVK tagged-globals sequence; instrumentation
coverage is unchanged. Fallback if SIGILL persists: `-mllvm -hwasan-globals=false`.
Verification: the next `sanitizers-arm64` CI job (expect 11/11 targets to run to
completion instead of 5 SIGILL deaths).

## Resolution (integrator, 2026-12-31; run 52930792719 — job SUCCESS)

`-march=armv8-a` alone did not stop the SUBG emission (run 52928658039). The
operative fix is `-mllvm -hwasan-globals=0` in the HWASan profile
(`src/sanitizer.rs`): no tagged globals, no SUBG, heap/stack instrumentation
unchanged (planted-UAF self-test still PASS, 11/11 targets clean). Trade-off:
global-variable bounds are not checked by this profile.

En route, a CI transfer bug masked all of this for several runs: the
ci-cross-targets artifact shipped stale checkout copies of the arm64 logs
(wholesale ci/logs/** upload) and save-ci-records copied them back over the
fresh files. Fixed with per-job allowlisted uploads/copies; zz-save-debug.log
now proves artifact==landed by md5 on every run.
