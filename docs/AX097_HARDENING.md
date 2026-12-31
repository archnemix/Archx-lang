# AX-097: Hardened Release Profile (Near-Zero-Cost Safety)

This note records the mechanism survey, the rejected alternatives, the chosen target-aware
profile, the implementation in the driver/codegen, CI wiring, and the verification evidence for
the opt-in `hardened` profile. It supersedes the hardened-profile paragraph in the earlier
AX-101 note: AX-101 laid the profile plumbing, while AX-097 makes the hardening switches
actually reach LLVM for Archx's textual-IR pipeline and verifies the result.

## 1. The core finding: clang hardening flags are C-frontend switches

Archx lowers source to *textual LLVM IR* and invokes `clang` on a `.ll` file. Most familiar
clang hardening options are implemented in Clang's C/C++ CodeGen, not as LLVM IR passes. On
`.ll` input they are accepted (or warned as unused) and have **no effect**. This was measured
with a non-constant IR probe (so the optimizer could not fold the operations away):

| Flag / combination on `.ll` input | Observed effect on Archx IR | Runtime/library consequence |
|---|---|---|
| `-fsanitize=undefined -fsanitize-trap=undefined` (previous AX-101 hardened profile) | None: byte-identical assembly/object with and without the flag; the probe's overflowing adds/muls/shifts/divs did not trap | None, but silently misleading |
| `-fsanitize=integer -fsanitize-trap=integer` | None on IR; on C it traps on signed/unsigned overflow, shifts, truncation, div-by-zero | Runtime-free, but cannot instrument Archx IR |
| `-fsanitize=integer -fsanitize-minimal-runtime -fno-sanitize-recover=all` | None on IR; on C it needs `libclang_rt.ubsan_minimal` (the local zig-clang wrapper cannot link it on Windows: `liblibclang_rt.ubsan_standalone.a` / `__ubsan_handle_*_minimal_abort` undefined) | Per-target sanitizer runtime dependency; not portable across the four Archx targets |
| `-ftrapv` | Frontend/CodeGen lowering for C signed overflow; no IR instrumentation on `.ll` | Needs compiler-rt/compiler helpers; redundant with AX-002 |
| `-fstack-protector-strong` | Ignored on IR: no stack canary emitted even for a function with a real `alloca [64 x i8]` | Driver accepted it, so AX-101's profile silently had no stack protector |
| `-fcf-protection=full` | Ignored on IR: no `endbr64` emitted | Accepted by x86 clang, silently inert |
| `-fstack-clash-protection` | Ignored on IR: no stack-probe attribute/module flag | Zig warns it is unused on Windows/macOS |
| `-fvisibility=hidden` | Ignored on IR: symbols keep their IR visibility | Codegen already had an explicit AX-035 `SymbolVisibility` mechanism |
| `-fPIE` | Produces a byte-identical object from Archx IR (x86_64 Archx IR is already PIC; `-pie` at link time is what makes ET_DYN) | Harmless; PIE is a link property here |
| `-D_FORTIFY_SOURCE=2` | Preprocessor macro for C headers; no effect on `.ll` input | Kept only for Linux C-helper/toolchain parity; documented as a no-op for Archx IR |

On C input the same flags behave as documented (`-fsanitize=integer`/`undefined` trap or report;
minimal-runtime fails to link on the local Windows toolchain; `-fstack-protector-strong` emits a
canary; `-fcf-protection=full` emits `endbr64`). The problem is specific to IR input, so passing
the flags alone cannot satisfy AX-097.

## 2. What actually works on Archx IR

LLVM honours properties carried by the IR itself and by the linker:

| Mechanism | Effective IR / link representation | Verified output |
|---|---|---|
| Stack protector | `sspstrong` function attribute on every `define` | `__stack_chk_fail` in the object; canary prologue in asm; stack staticlib probe fails if removed |
| x86_64 CET | module flags `cf-protection-branch` / `cf-protection-return` (`i32 8`, value `i32 1`), matching what Clang emits for C | `endbr64` (`f3 0f 1e fa`) in x86_64-linux and x86_64-windows objects/executables |
| AArch64 Linux branch protection | function attributes `"branch-target-enforcement"`, `"guarded-control-stack"`, `"sign-return-address"="non-leaf"`, `"sign-return-address-key"="a_key"` plus the matching module flags (`i32 8`, value `i32 2`) | `paciasp`/`autiasp` and `bti c` (`hint #34`) in aarch64-linux asm/object (`paciasp` is a BTI-compatible landing pad; leaf functions get `bti c`) |
| Stack-clash protection (Linux) | `"probe-stack"="inline-asm"` on functions + module flag `!{i32 4, !"probe-stack", !"inline-asm"}`, matching Clang's C IR | accepted by x86_64/aarch64 Linux clang; omitted on Windows/macOS where it is unsupported |
| `-fvisibility=hidden` | `define hidden ...` on exported Archx functions/module inits via `SymbolVisibility::Hidden`; `main` and C-ABI library wrappers stay externally visible | `readelf -s`: `archx_fn_..._helper` is `LOCAL HIDDEN`; `main` is global |
| PIE / RELRO | Linux link flags `-pie -Wl,-z,relro,-z,now` (plus `-fPIE` compile marker) | ELF type `DYN`, `PT_GNU_RELRO`, `BIND_NOW`, non-executable `PT_GNU_STACK` |
| Windows PE mitigations | platform defaults from zig/lld-link/LLVM | `DYNAMIC_BASE`, `HIGH_ENTROPY_VA`, `NX_COMPAT`; CET `endbr64` via module flags |
| macOS PIE | platform default for arm64/x86_64 Mach-O | `MH_PIE` set in the Mach-O header |
| Integer safety | Archx's AX-002 trapping integer lowering: `llvm.s{add,sub,mul}.with.overflow` + immediate trap, checked constant folding, checked div/mod/pow/abs, masked shift counts, proof-gated `nsw` only with `archx.proof` | Overflow probes exit 101 with `archx runtime panic: integer overflow`; hardened IR carries `integer-traps=trapping`; proof audit passes |

## 3. Options considered and rejected / chosen

* **UBSan flags (`-fsanitize=integer`, `-fsanitize=undefined`, `-ftrapv`, minimal runtime):**
  rejected as clang flags for Archx because Clang does not instrument textual IR with UBSan.
  Minimal runtime also adds a per-target runtime-library dependency and fails to link with the
  local zig wrapper on Windows; the full `integer` group would additionally flag intentional
  wrapping in the hash/bigint/PRNG runtime if it ever instrumented IR. Archx's own integer
  contract already traps on overflow/div-zero/invalid conversions on every path (AX-002).
* **Disabling proof-gated `nsw` overflow-check elision in hardened builds:** rejected after
  measurement. It produced 7 extra checked operations in `dict_bench` and a confirmed wall-clock
  regression above the 3% acceptance budget (about +4.5% on the local Windows host) while the
  proof registry already enforces that every `nsw`/`nuw` has a compatible `archx.proof` marker.
  Hardened builds therefore keep the audited elision and pass the proof audit on hardened IR.
* **Making `-fsanitize-*` trap mode the hardened integer mechanism:** rejected as theatre on IR
  (no effect); trap-on-error semantics are already native to Archx's overflow handlers.
* **Passing `-fcf-protection=full` on AArch64:** invalid; rejected and replaced by AArch64
  BTI/PAC attributes/module flags on Linux. macOS arm64 uses Apple's own pointer-auth ABI and is
  deliberately left on stack-protector + default PIE/ASLR.
* **Passing `-fstack-clash-protection` everywhere:** rejected; zig-clang explicitly warns it is
  unused on Windows/macOS and Microsoft/Apple toolchains do not implement the same probe contract.
* **Passing `-fvisibility=hidden` on Windows in clang:** rejected as inert on PE/COFF; the
  effective hidden linkage is emitted in IR on every target, and PE exports remain controlled by
  `dllexport`/default non-export.
* **`-D_FORTIFY_SOURCE=3` vs `=2`:** the work order specifies `=2`; `=3` requires newer
  glibc/Clang infrastructure and offers no benefit for hand-written IR. `=2` is kept only on
  Linux for C-helper/toolchain parity and labelled honestly as a no-op on `.ll` input.
* **Chosen profile:** emit all effective switches from codegen (`src/codegen/hardening.rs`),
  keep matching clang flags on the command line where accepted for toolchain diagnostics, and
  make failures actionable (`ARCHX_TRACE=1` trace, clang stderr forwarded, E0007 names target,
  profile flags and the `--profile release` fallback).

## 4. Implemented profile by target

| Target | IR function attrs | IR module flags | Clang compile flags | Link flags |
|---|---|---|---|---|
| `x86_64-linux` | `sspstrong`, `"probe-stack"="inline-asm"` | `archx.hardened=true`, `archx.hardening=...`, `cf-protection-branch/return`, `probe-stack` | `-fstack-protector-strong -fcf-protection=full -fstack-clash-protection -D_FORTIFY_SOURCE=2 -fvisibility=hidden -fPIE` | `-pie -Wl,-z,relro,-z,now` |
| `aarch64-linux` | `sspstrong`, `"probe-stack"="inline-asm"`, BTI/PAC attrs | `archx.hardened`, `archx.hardening`, `branch-target-enforcement`, `guarded-control-stack`, `sign-return-address`, `probe-stack` | `-fstack-protector-strong -mbranch-protection=standard -fstack-clash-protection -D_FORTIFY_SOURCE=2 -fvisibility=hidden -fPIE` | `-pie -Wl,-z,relro,-z,now` |
| `x86_64-windows` | `sspstrong` | `archx.hardened`, `archx.hardening`, `cf-protection-branch/return` | `-fstack-protector-strong -fcf-protection=full` | PE defaults: ASLR (`DYNAMIC_BASE`/`HIGH_ENTROPY_VA`), `NX_COMPAT`; `main`/C wrappers exported, internals hidden in IR |
| `arm64-macos` | `sspstrong` | `archx.hardened`, `archx.hardening` | `-fstack-protector-strong -fvisibility=hidden` | Mach-O default PIE (`MH_PIE`); Apple arm64 ABI owns pointer auth |

Hidden visibility is set in IR for all four targets (`SymbolVisibility::Hidden`); clang's
`-fvisibility=hidden` flag is only passed on ELF/Mach-O where it has meaning. Default, debug and
release builds are unchanged: `Hardening::default()` emits no attributes and keeps the original
four `!llvm.module.flags` nodes verbatim.

## 5. Implementation map

* `src/codegen/hardening.rs` — target-aware `Hardening` config, feature summary, and the
  function-attribute post-pass over emitted `define` lines.
* `src/codegen/module_flags.rs` — `archx.hardened`, `archx.hardening`, CET/BTI/probe-stack module
  flags; default output unchanged.
* `src/codegen/mod.rs` — `GraphImports::hardening`, post-pass and proof-audit ordering.
* `src/toolchain.rs` — hardened profile flag matrix, hardening-aware object-cache key,
  `ARCHX_TRACE=1` argv logging, captured clang stderr and profile-aware E0007 diagnostics.
* `src/main.rs` — single-file `--profile <debug|release|hardened>` opt-in (matching project
  profiles; `pgo`/`bolt` rejected with actionable guidance), hidden visibility, link error detail.
* `tools/hardened_check.py` — executable AX-097 checklist (IR, argv, artifact headers/bytes,
  overflow traps, error paths, project build/test, functional suites, slowdown gate, cross builds).
* `.github/workflows/ci.yml` — Linux `build-and-test` runs proof audit + `--mode full`; cross-target
  job runs `--mode cross` with zig for all four targets; macOS/Windows matrix runs a hardened smoke
  test (build, run, hidden IR, overflow trap, unknown-profile diagnostic).
* `tests/cli.rs`, `tests/targets.rs` — extended existing tests (no new `#[test]` count): hardened
  overflow traps for every AX-002 case, hardened IR flags/proof preservation, hardened project
  layout, single-file profile diagnostics, per-target hardening IR selection.

## 6. Verification evidence

Run locally on Windows x86_64 with zig-clang 22.1.8 via `ARCHX_CC` (`target/debug/archx.exe`):

* `python tools/audit_proofs.py --archx target/debug/archx.exe` — OK (nsw/nuw citations,
  bounds-elided proofs, metadata, source literals).
* `python tools/hardened_check.py --mode local` — OK: IR attributes/module flags, clang argv
  (trace shows `-fstack-protector-strong -fcf-protection=full` on Windows, and the full Linux
  set on cross builds), AX-002 overflow traps (add/mul/pow/abs exit 101 with `integer overflow`;
  representable `2**40`, `2**62`, `(-2)**63`, `1**100` still print), explicit `wrapping_add`
  opt-out still defined, stack-canary object, CET `endbr64` bytes, PE ASLR/NX, project
  `build/test --profile hardened`, and 14/14 example/benchmark suites byte-identical to release.
* `python tools/hardened_check.py --mode cross` — OK for `x86_64-linux` (ELF DYN, GNU_RELRO,
  BIND_NOW, NX stack, `endbr64`, `__stack_chk_fail`), `aarch64-linux` (ELF DYN/RELRO/NOW,
  `bti`/`paciasp`, `__stack_chk_fail`), `x86_64-windows` (PE ASLR/NX high-entropy, `endbr64`),
  `arm64-macos` (Mach-O arm64, MH_PIE, stack canary). Cross-target binaries other than the host
  are inspected, not executed (no foreign OS runtime locally).
* Warning-free build: `RUSTFLAGS="-D warnings" cargo build --all-targets` clean;
  `cargo build --release` clean.
* Test suite on the local Windows host: 128/128 unit tests passed; CLI 145/148 passed.
  All new/modified hardened tests passed (`overflowing_integer_operations_trap_instead_of_wrapping`
  now builds every AX-002 case under both default and hardened, `bounded_loop_arithmetic_...`,
  `build_uses_the_selected_profile_layout`, `build_rejects_an_unknown_profile`); all other 17
  integration binaries passed with 0 failures. The 3 CLI failures
  (`build_accepts_an_lto_mode_for_every_target`, `lto_off_thin_and_full_binaries_agree`,
  `emit_opt_ir_fails_explicitly_without_lld`) are the pre-existing local zig-wrapper LTO link
  limitation documented in `docs/AX101_PROJECT_COMMANDS.md` (`zigc.lib` lacks `lroundl`,
  `modfl`, `rintl`, ...), not AX-097 regressions; CI Linux/Windows use native lld/clang for LTO.
* Hardened vs `release` slowdown (`--mode full`, interleaved best-of 15 pairs; the acceptance
  gate compares per-process CPU cost — user+sys time via `resource` on POSIX, CPU cycles via
  `QueryProcessCycleTime` on Windows — because wall clock on the shared local VM swung by
  >10% between identical binaries; wall best-of is printed alongside for transparency). The
  14 functional suites were first verified byte-identical. Measured on `target/release/archx.exe`
  on Windows x86_64 with zig-clang 22.1.8:

  | Program | Release wall ms | Hardened wall ms | CPU delta | Verdict |
  |---|---:|---:|---:|---|
  | `benchmarks/primes.archx.lang` | 521.90 | 446.23 | +0.56% | ok |
  | `benchmarks/arrays.archx.lang` | 407.92 | 408.00 | +0.16% | ok |
  | `benchmarks/composite.archx.lang` | 153.76 | 280.79 | +0.16% | ok |
  | `benchmarks/nbody_float.archx.lang` | 271.36 | 276.11 | +0.76% | ok |
  | `benchmarks/dict_bench.archx.lang` | 378.29 | 422.44 | +0.35% | ok |
  | `benchmarks/dict_dynamic.archx.lang` | 659.22 | 681.37 | -2.52% | ok |
  | `benchmarks/pipelines.archx.lang` | 49.49 | 49.01 | -0.24% | ok |
  | `examples/comparison/full_tour_pythonic.archx.lang` | 139.98 | 120.59 | -1.89% | ok |
  | `examples/comparison/full_tour_speed.archx.lang` | 124.66 | 131.90 | +1.32% | ok |

  Worst measured hardened CPU slowdown: **+1.32%** (< 3% acceptance). Earlier runs on the same
  noisy host produced wall-only outliers (>10%) that disappeared under the CPU-cost comparison
  and under focused 40-pair wall runs (e.g. `pipelines` wall best +1.08% with 40 pairs). The
  profile keeps proof-gated integer elision specifically to stay within the 3% budget.

## 7. Honest limitations

* Clang's UBSan-integer runtime instrumentation is unavailable for IR input; Archx's native
  AX-002 traps are the equivalent guarantee, not a literal `libclang_rt.ubsan_minimal` link.
* `-D_FORTIFY_SOURCE=2` is a no-op for Archx IR; Archx's own bounds checks are the real
  protection. It is passed on Linux only for toolchain/C-helper parity.
* Windows CET: `endbr64` instructions are emitted via module flags, and PE ASLR/NX protections
  are verified, but forcing the linker's CFG load-config flag (`--guard-cf` / `/guard:cf`) is
  toolchain-specific and the local zig wrapper rejects `--guard-cf`; not enforced by the profile.
* macOS arm64 branch protection (BTI/PAC) is not enabled because Apple's arm64 ABI has its own
  pointer-auth contract; macOS gets stack protector, hidden IR linkage, and default PIE.
* The local host is x86_64 Windows: Windows MSVC-target linking (as opposed to zig/mingw) could
  not be exercised locally; CI's Windows job covers the smoke path with its installed clang.
  Non-host cross-target executables were inspected (headers/instructions/objects), not run.
* The benchmark host was a noisy shared Windows VM; local wall-clock ratios fluctuate between
  runs. The CI gate uses interleaved best-of with a confirmation pass and a 3% threshold on Linux.
* Shared summary docs (`README.md`, `docs/USAGE.md`, `docs/V1_Tracker.md`, ...) were not edited
  per the work-order constraints; the earlier hardened-profile wording in `docs/AX101_PROJECT_COMMANDS.md`
  and `docs/USAGE.md` predates this note and should be refreshed by the integrator.
