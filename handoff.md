# Archx Handoff (continued development)

Handoff date: 2026-12-28
Branch: `arena/fc59159e-archx-lang`
Remote: `origin` = `https://github.com/archnemix/Archx-lang.git`
Current local HEAD before this handoff commit: `6bbe23a`, plus the handoff commit and a follow-up README benchmark-sync commit.
Remote sync state: the branch `arena/fc59159e-archx-lang` was updated through the GitHub connector (no direct `git push`) as 10 sequential commits on top of remote commit `52cfedc` ("ci: update Linux/macOS/Windows logs and test history for 12da064"), ending at remote tree/head `d8e90fe260e8d5cd759e8f38310f0ba87ecae8d4` (before the final handoff-update commit). **Local and remote commit histories differ** (local has the original feature commits; remote has the connector sync commits with the same file content plus the remote CI-only updates to 13 CI log/test-history/base64 files). Do not force-push local history over the remote branch; if syncing again with git, fetch/rebase carefully or continue using the connector. `README.md` benchmark numbers and `ci/out/benchmarks.txt` were aligned to remote CI commit `52cfedc`.

> **Important repo rules for the next agent**
> - Do **not** commit `opencode.jsonc` (untracked local harness config). It is intentionally left untracked.
> - Keep Rust **zero-external-crate**, modular, warning-free, and clippy-clean (`cargo clippy --all-targets -- -D warnings`).
> - Safety first (memory/UB/ABI), then speed/optimization, then flexibility. Never trade safety for performance.
> - On Windows use Python `subprocess` / PowerShell; never use bash/WSL. Do not read token/secret files. Never emit binary/NUL bytes into context.
> - Conformance fixtures are UTF-8 (no BOM), line 1 is `# archx: dialect=...`; coded xfail markers must have a non-empty `[CODE] reason` in the leading comment header.
> - The proof registry is invariant: every `nsw`/`nuw` in emitted IR needs matching inline `archx.proof` evidence (`tools/audit_proofs.py`).
> - Shared/generated docs must stay in sync with their generators: `tools/gen_limitations.py`, `tools/gen_tracker.py`, `tools/gen_error_codes.py`, `tools/gen_dialect_matrix.py`, `tools/grammar_gen.py`, `tools/check_test_count.py`.

---

## 1. What is complete on this branch

All **10 Wave-2 builder work orders** from `docs/WAVE2_ROADMAP.md` are implemented and merged into main locally (and pushed with this handoff):

| Commit | Work order | Summary |
|---|---|---|
| `a325ee3` | **AX-102** formatter | Token/trivia-preserving idempotent `archx fmt` in `src/fmt.rs`; `--check`; CI/Makefile gate. Whole-repo idempotence + compat `py_compile` verified. |
| `873a999` | **AX-098** sanitizers | `src/sanitizer.rs`, `src/codegen/sanitize_ir.rs`, `ci/sanitizers.py`, `ci/scs_runtime.c`, CI matrix; `archx sanitizer list|flags`; UBSan IR checks; CFI/SafeStack/ShadowCallStack attributes/metadata. |
| `fbf12cc` | Audit regressions/docs | Regression tests for AX-007/011/014/017/018/022/030; corrected xfail reasons for 090/091/093/095. |
| `59169fd` | **AX-094** escape promotion | Proof-carrying AST escape analysis (`src/codegen/escape.rs`) + stack/region/return promotion (`src/codegen/promotion.rs`). Composite direct malloc/calloc/free 6/3/8 → 0/0/0. |
| `5cb9c57` | **AX-097** hardened profile | Target-aware `hardened` profile (`src/codegen/hardening.rs`): `sspstrong`, CET/BTI/PAC flags, stack-clash, hidden visibility, PIE/RELRO, `ARCHX_TRACE`, `tools/hardened_check.py`. Worst measured CPU slowdown +1.32%. |
| `44d7e60` | **AX-052** inheritance | Class inheritance, `super()`, MRO, refcounted heap objects + vtables/descriptors/global method slots, traits, static dispatch where provable, dynamic `any` tag 12. Plain native structs keep value layout. |
| `91e5232` | **AX-051** generators | LLVM coroutine-intrinsic generators (`presplitcoroutine`, `llvm.coro.*`), refcounted wrapper in `any` **tag 13** (tag 12 reserved for AX-052 boxed classes), `yield`/`yield from`, `for`/`list`/`sum`/`next`/`send`/`.__next__`, exceptions/ownership, cross-module raw-frame ABI. |
| `c9882aa` | **AX-090** PGO | IR-level PGO (`-fprofile-generate=<dir>` / `-fprofile-use=<profdata>`) in `src/pgo.rs`; `--pgo=generate|use|off`; per-benchmark profiles under `pgo/<stem>/`; IR-hash freshness manifest; profile-content hash in cache salt; CI profile recording. |
| `a044b02` | **AX-119** third-party programs | 5 programs under `examples/third_party/` (`taskctl`, `jsonkit`, `connect_four`, `pipeline`, `webish`) + tests/third_party.rs + compiler fixes: `src/codegen/place.rs` nested lvalue/method writeback, analysis mutation/loop bindings, tag-dispatched `int(any)`/`float(any)`, aggregate sort stride including class handles/enums/optionals/results, loop ownership zero-init/drop fixes. |
| `6bbe23a` | **AX-114** + closure | Complete language/semantics spec (`docs/SPEC.md` sections 13–22), updated `docs/Architecture.md` & `docs/FUNDAMENTALS.md`, grammar support for nested defs/`*args`/`**kwargs`/starred calls/`yield`, diagnostic classification for AX-051/052/119 messages, readme/tracker/conformance/limitations regeneration, stale CLI tests updated, connect_four converted to Python-valid `class Board` with explicit `copy()`, zipped-value tests rewritten to fused loops. |

Also included from the earlier audit wave on this branch:
- `c310833`: AX-024 repr escaping, AX-026 globals, AX-037/038 `str_parts` leaks, AX-030 dotted imports, AX-032 `.axi` defaults, AX-018 explain-perf.
- `333a4b6`: AX-007/008/009/010/012/019/020/022/025/037/039 fixes, regression tests, `src/migrate/infer.rs`, `src/codegen/prune.rs`, `docs/WAVE2_ROADMAP.md`.
- `1549be9`: AX-115 conformance matrix (CPython 3.11/3.12/3.13 CI matrix, coded xfails, honest ratchet gate).
- `30fd080`: clippy cleanup (AX-004), pinned CI toolchain/clang 18/runner images, `ci/out/toolchain.txt`, AX-015 dual-ABI test/docs.

---

## 2. Final verification evidence on merged main

Environment on this Windows host (used for all local runs):
```powershell
$env:Path = "C:\Users\Dua\.cargo\bin;C:\msys64\ucrt64\bin;$env:TEMP\zigbin;" + $env:Path
$env:ARCHX_CC = "$env:TEMP\zigbin\clang.exe"
$env:ARCHX_ZIG_EXE = "$env:TEMP\zig2\ziglang\zig.exe"
```

Verified after the final merge (commit `6bbe23a`):
- `cargo clippy --all-targets -- -D warnings` — **clean**
- `cargo build --release` — **clean**
- `cargo test --bin archx` — **149 passed**
- `cargo test --test cli` — **160 passed** (3 LTO cases cleanly skip locally via `known_zig_lto_link_limitation` because the local zig-clang `zigc.lib` lacks math symbols `frexpf`/`lroundl` under LTO; native CI clang/lld still exercises LTO)
- All 20 other integration test binaries — **all green**, including:
  - `third_party` 5/5, `generators` 7/7, `inheritance` 4/4, `fmt` 9/9,
  - `any_hardening` 6/6, `entrypoint` 11/11, `error_codes` 4/4, `exceptions` 6/6,
  - `ffi` 6/6, `function_values` 9/9, `io_errors` 7/7, `libraries` 6/6,
  - `nested_closures` 9/9, `numeric_semantics` 4/4, `package` 10/10, `result` 7/7,
  - `stdlib_collections_string_json` 7/7, `stdlib_io_time` 11/11, `targets` 4/4, `varargs` 9/9
- Conformance (`cargo test --test conformance`) — **2/2 tests pass**:
  - **139 probes, 117 matched CPython, 22 coded xfails, 0 diverged, 0 xpass, 0 invalid markers/probes, 0 skipped = 84.2% strict** on CPython 3.14.11 local; CPython 3.11.15/3.12.13/3.13.13 produced the 133-probe baseline 111/133 = 83.5% strict before six AX-051 probes; after generators: 117/139 = 84.17%.
  - `tests/conformance/baseline.json`: target 95.0%, ratchet floor 84.1726%, recorded 139/117/22.
  - `tests/conformance/conformance.md` and `docs/LIMITATIONS.md` regenerated from the current probes.
- `archx fmt --check` (debug and release) — **pass** (exit 0); formatter tests 9/9.
- Grammar: `--grammar-selftest` **OK** (127 productions, 136 literals, 127 dialect tags, 46 probes); `tools/test_grammar.py` **6/6 OK**; validates **152 files / 62,597 tokens**.
- `python tools/audit_proofs.py --archx target/debug/archx.exe` and release binary — **OK**.
- `python tools/check_binaries.py` — **no tracked binaries (525 files scanned)**.
- Doc gates all pass:
  - `gen_limitations.py --check`, `gen_tracker.py --check`, `gen_error_codes.py --check`, `gen_dialect_matrix.py --check`, `grammar_gen.py --check`, `check_test_count.py` (`452 = 149 unit + 297 CLI + 2 conformance + 4 diagnostics`), `test_conformance_matrix.py` 15/15.
- AX-119 self-tests: taskctl 36, jsonkit 61, connect_four 25, pipeline 42, webish 53 — 0 failed; Windows allocation-counter leakcheck clean.

---

## 3. Honest partial / blocked work and known gaps

Status is tracked in `docs/backlog/status.json` and rendered into `docs/V1_Tracker.md` (**54/128 complete**; 7 partial; 1 blocked; unstarted backlog items remain untouched). Do not overstate these:

- **AX-115 partial**: 84.2% strict conformance is below the 95% acceptance target; 22 coded xfails are listed in `docs/LIMITATIONS.md` / `tests/conformance/conformance.md` / `docs/SPEC.md` §22. Codes: `C0001` ×2, `E0401` ×2, `E0402` ×6, `E0403` ×2, `E0502` ×3, `E0504` ×3, `E0507` ×2, `E0602` ×1, `E0901` ×1.
- **AX-090 partial**: IR-PGO pipeline works, profile application confirmed (changed binary sizes/function profiles) and outputs byte-identical; ≥5% gain on `full_tour` was **not confirmed** on noisy local Windows host (best +1.9%…+7.2% depending session; medians ~1–4% with high variance). CI records A/B in `ci/out/pgo-ab.txt`.
- **AX-094 partial**: promotion works and composite direct allocations dropped to 0; local zig-clang cannot link ASan/LSan (`__asan_*` missing on trivial C probe), so ASan/LSan 11/11 remains a Linux CI run. All 11 ASan targets compile under `-fsanitize=address -c`; local `--wrap` leak check clean except 3 any-targets blocked by an existing MinGW COFF TLS symbol `__archx_any_loc`.
- **AX-098 partial**: UBSan 11/11 clean locally; MSan/TSan/HWASan/CFI/SafeStack/ShadowCallStack require Linux/AArch64 CI runners and local zig-clang lacks those compiler-rt runtimes. CI matrix + committed logs wired; honest unavailable logs exist.
- **AX-119**: local Windows ASan unavailable; Linux CI ASan pending; Windows CRT `argv` is ANSI (non-ASCII CLI args on Windows not UTF-8; files/stdin UTF-8 verified). See `docs/AX119_THIRD_PARTY.md`.
- **AX-015 partial**: `def`/`func`/`fn` accepted in either dialect and module dialect selects ABI; compat module calling typed native `pub fn` works and is tested; full per-keyword semantic split and dual-ABI Any wrapper remain unimplemented.
- **AX-022 partial**: function/method-level signed safety opt-outs work (`boundscheck`, `negative_index`, `overflow`), dynamic negative indexing on typed lists wraps (opt-out disables it), content-mutated parameters/`self` cloned; **block-level decorators** remain unimplemented.
- **AX-027 partial**: compat bigint works for `**`, oversized literals, shifts, mixed ops and containers; remaining CPython divergences: big-int **bitwise** operators rejected with E0401, compat `abs(i64::MIN)` raises OverflowError instead of promoting to 2**63.
- **AX-036 blocked**: incremental query/watch rebuild is research-grade and intentionally deferred; object cache already covers practical unchanged-dependency reuse.
- **AX-051 limits**: no `close()`/`throw()`/`GeneratorExit` body execution; generators are module-scope functions only (no generator methods/nested defs/first-class `Fn` generator values); native generators cross dynamic `any`; `StopIteration.value` not exposed via global `next()`; repr is `<generator object>`; yield in lambda/comprehension not supported.
- **AX-052 limits**: single class base, pure trait interfaces (no default bodies/associated types), no metaclasses/class statics/descriptors, reference cycles leak (no cycle collector, non-atomic refcounts), class/trait types rejected across C ABI, cross-module trait declarations not grafted, `type(x)` bare class name.
- **AX-097 limits**: literal Clang `-fsanitize=integer`/`libclang_rt.ubsan_minimal` does not apply to textual `.ll`; Archx native traps are the equivalent guarantee; `-D_FORTIFY_SOURCE=2` is a C-header no-op; Windows CFG linker load-config not forced; nondeterministic wall clock was noisy locally so acceptance uses CPU cost (worst +1.32%).
- **AX-102 limits**: no line-width reflow/wrapping; preserves comments as trivia; no token rewriting.
- **Numeric limits** (SPEC §11): BigInt true division/mixed float last-ulp, `int(float)` targeting i64, missing complex results, non-literal negative integer exponents, `divmod` ints only, native float `%`/`//` IEEE semantics, `fsum` returns `nan` for mixed infinities/intermediate overflow.
- **Local toolchain limits**: only zig-clang 22.1.8 available on this Windows host; no native `clang`/`lld-link`/`llvm-profdata`/ASan/MSan/TSan/HWASan runtimes; non-host cross binaries inspected, not executed. GitHub CI has Linux x86_64 + AArch64 jobs and Windows/macOS jobs that must be run after push.

---

## 4. Repo state / worktrees / agents

- Current checked-out branch: `arena/fc59159e-archx-lang`. Refs: local HEAD is the full feature history (`8a057f8` plus handoff updates); remote `origin/arena/fc59159e-archx-lang` is at the connector-synced tree (`d8e90fe260e8d5cd759e8f38310f0ba87ecae8d4` plus final handoff update). Local git ref `origin/arena/fc59159e-archx-lang` is stale (`12da064`); remote moved to `52cfedc` via GitHub CI before the connector sync. Do not force-push local over remote; use the connector or merge remote CI commits first.
- Remote: `origin https://github.com/archnemix/Archx-lang.git`.
- Untracked only: `opencode.jsonc` (do not commit).
- Local temporary worktrees/branches still exist for historical builders under `%TEMP%\archx-wt-*` (ax051, ax052, ax090, ax094, ax097, ax098, ax102, ax114, ax115, ax119 etc.). All changes were cherry-picked into the branch above; these worktrees are stale/redundant and can be removed with `git worktree remove --force ...` after confirming no local-only commits remain. The `ax114-spec` worktree was reset to `c9882aa` and untouched because its agent sessions were rate-limited/cancelled; AX-114 was completed directly in main. `ax119-third-party` old worktree has partial work; final AX-119 commit is `a044b02` plus `6bbe23a`.
- No background agents are active.

---

## 5. Recommended next steps for the next AI

1. **Confirm remote push and CI**: check GitHub Actions runs for the pushed branch; fix any Linux-only/CI-only failures (especially LTO native clang/lld, ASan/LSan 11/11, MSan/TSan/CFI/SafeStack/SCS, cross-target jobs, PGO profile recording).
2. **Close AX-115 conformance gaps** (priority P0): implement/fix the 22 xfails until strict ≥95% is reached; remove markers only when passing and regenerate `conformance.md`, `LIMITATIONS.md`, `baseline.json`. Read `docs/AX115_CONFORMANCE_MATRIX.md` and `tests/conformance/`.
3. **Complete AX-090 acceptance**: run `benchmarks/run.sh` on Linux CI/native clang, verify `ci/out/pgo-ab.txt` shows real ≥5% full_tour gain (or adjust profile/training); inspect `docs/AX090_PGO.md` limitations.
4. **Verify Linux/AArch64 sanitizer & leak gates** from CI: ASan/LSan 11/11, `ci/sanitizers.py` profiles, `ci/verify_ir.sh`, `ci/reproducibility.sh`, `tools/hardened_check.py --mode full/cross`.
5. **Close remaining partials if in scope**: AX-015 dual-ABI Any wrapper, AX-022 block-level opt-outs, AX-027 BigInt bitwise + `abs(i64::MIN)` promotion; AX-036 remains intentionally blocked. Also consider implementing known limits in `docs/AX051_GENERATORS.md` / `AX052_INHERITANCE.md` / `AX094_ESCAPE.md`.
6. **Keep gates green** whenever editing:
   ```powershell
   $env:Path = "C:\Users\Dua\.cargo\bin;C:\msys64\ucrt64\bin;$env:TEMP\zigbin;" + $env:Path
   $env:ARCHX_CC="$env:TEMP\zigbin\clang.exe"
   $env:ARCHX_ZIG_EXE="$env:TEMP\zig2\ziglang\zig.exe"
   cargo clippy --all-targets -- -D warnings
   cargo test --bin archx
   cargo test --test cli
   cargo test --test conformance
   cargo test --test third_party
   python tools/audit_proofs.py --archx target/debug/archx.exe
   python tools/gen_limitations.py --check
   python tools/gen_tracker.py --check
   python tools/gen_error_codes.py --check
   python tools/gen_dialect_matrix.py --check
   python tools/grammar_gen.py --check
   python tools/test_grammar.py
   python tools/check_test_count.py
   target\debug\archx.exe fmt --check
   ```
   If compiler diagnostics change, update `src/diagnose.rs` and run `tests/error_codes.rs`; if grammar changes, regenerate `docs/GRAMMAR.md` with `python tools/grammar_gen.py`; if dialect rules change, regenerate `docs/DIALECTS.md`; if conformance probes change, regenerate `tests/conformance/conformance.md` via `cargo test --test conformance` and `docs/LIMITATIONS.md` via `python tools/gen_limitations.py`.

---

## 6. Key file map

- `docs/SPEC.md` — normative language + numeric semantics, ABI/data layouts, UB boundary, complete CPython divergence traceability (§22).
- `docs/Architecture.md`, `docs/FUNDAMENTALS.md` — architecture/design essays (updated for Wave-2 modules & ABI).
- `docs/backlog/status.json`, `docs/V1_Tracker.md`, `docs/LIMITATIONS.md`, `tests/conformance/conformance.md` — generated/tracked state; edit only through their sources/generators.
- `docs/WAVE2_ROADMAP.md` — Wave-2 work-order assignment and rules.
- Feature notes: `docs/AX051_GENERATORS.md`, `AX052_INHERITANCE.md`, `AX090_PGO.md`, `AX094_ESCAPE.md`, `AX097_HARDENING.md`, `AX098_SANITIZERS.md`, `AX102_FMT.md`, `AX115_CONFORMANCE_MATRIX.md`, `AX119_THIRD_PARTY.md`.
- Compiler entry points: `src/main.rs`, `src/toolchain.rs`, `src/grammar/` (spec/recognize/contract/probes), `src/diagnose.rs`, `src/error_codes.rs`, `src/codegen/{generators,inheritance,promotion,escape,place,hardening,sanitize_ir,prune,proofs}.rs`, `src/pgo.rs`, `src/sanitizer.rs`, `src/fmt.rs`, `src/migrate/`.
- CI: `.github/workflows/ci.yml`; scripts under `tools/` and `ci/`.
