<!-- Canonical claims-vs-reality register: what Archx implements, what is partial, and what is not implemented yet (exact behaviour). -->

# Implementation Status — claims vs. reality

> **Maintained under `docs/Rules.md` §5 (agent rules).** This is the single register that
> answers "is X implemented?" without trusting any one README, changelog, or roadmap line.
> Audit date: **2026-12-31** (`docs/REPO_AUDIT.md`). Sources of truth, in order:
> (1) the code + tests in this repo, (2) `docs/backlog/status.json` (AX-* states),
> (3) the conformance probes in `tests/conformance/` (which generate `docs/LIMITATIONS.md`).
> If this file and a generated doc disagree, the generated doc wins and this file is stale — fix it.

## 1. Version truth (read this first)

| Source | Version it claims |
|---|---|
| `Cargo.toml` / `Cargo.lock` (`archx --version` prints this) | **0.9.1** |
| `README.md`, `docs/Changelog.md`, `docs/USAGE.md` §20 | describe **v0.9.2 / v0.9.3** features as shipped |
| `ci/test-history/` | latest saved version dir is `v0.9.1` |

**Reality:** the v0.9.2/v0.9.3 *features* are implemented and tested in code (see §2 —
`tests/exceptions.rs`, `tests/function_values.rs`, `tests/io_errors.rs`,
`tests/entrypoint.rs`, `tests/numeric_semantics.rs` all exist), but the crate version was
never bumped and no v0.9.2/v0.9.3 release was tagged. Until the owner either bumps to
0.9.3 and tags a release, or corrects the docs down to 0.9.1, **treat "0.9.3" in prose as
unreleased development state, not a published version**. This is Roadmap Phase 0.

## 2. Implemented and test-backed (verified 2026-12-31: code + tests present; CI run recorded in `docs/REPO_AUDIT.md`)

| Feature | Where | Test evidence |
|---|---|---|
| Lexer/parser, Pythonic + native dialects, `def`/`fn`/`pub fn` | `src/lexer.rs`, `src/parser/`, `src/dialect*.rs` | unit tests; `tests/cli.rs` (160 tests) |
| LLVM IR codegen + `clang` driver, trapping `i64`, RAII/regions, SoA, SSO strings | `src/codegen/` | `tests/cli.rs`; ASan+LSan + leak gates in CI (`ci/logs/`) |
| `dict`/`set` (planar SIMD), slicing, negative indexing, `any` two-tier typing | `src/codegen/collections*.rs`, `any.rs` | `tests/any_hardening.rs`, conformance 059–081 |
| Tuples/multiple returns, `T \| None` narrowing, `enum` + exhaustive `match` | `src/codegen/tuples_enums.rs`, `pattern_match.rs` | conformance 077–078; `tests/cli.rs` |
| Comprehensions, generator folds, PEP 695 generics, zero-heap `lambda`, `zip`, inline `sorted` | `src/codegen/comprehensions.rs`, `generics*.rs`, `zip_loops.rs`, `sort*.rs` | conformance 068–069, 079–081; benchmarks suite 7 |
| Default params/kwargs, `for…else`, function-scoped loop vars, `map`/`filter` | `src/codegen/calls.rs`, `loops.rs` | conformance 005–006, 012–013 |
| Compat exceptions (`try`/`except`/`else`/`finally`/`raise`) + native `Result[T,E]`/`?` | `src/codegen/exception.rs`, `result.rs`; `src/exceptions.rs` | `tests/exceptions.rs`, `tests/result.rs` |
| First-class functions, `Fn[...]` types, closure environments | `src/codegen/fn_values.rs` | `tests/function_values.rs`, `tests/nested_closures.rs` |
| Generators (`yield`, `yield from`, `send`, cleanup) | `src/codegen/generators.rs` | `tests/generators.rs`, conformance 131–136 |
| Class inheritance, `super()`, MRO, traits, vtables | `src/codegen/inheritance.rs` | `tests/inheritance.rs` |
| `*args`/`**kwargs`, starred calls, keyword-only params | `src/codegen/varargs.rs` | `tests/varargs.rs` |
| Multi-file modules, `.axi` interfaces, `__main__` entry-point model, object cache | `src/resolve.rs`, `interface.rs`, `archive.rs`, `graft/` | `tests/entrypoint.rs`, `tests/package.rs`, `tests/libraries.rs` |
| Bundled stdlib `std.{sys,fs,io,math,time,collections,string,json}` + portable `IoError`/`try_*` | `stdlib/*.archx.lang`, `src/codegen/runtime_{fs,io,math,time}.rs` | `tests/stdlib_*.rs`, `tests/io_errors.rs` |
| Compat bigint (fast path + heap tier) | `src/codegen/runtime_bigint*.rs`, `expr_bigint.rs` | conformance 111; limits in §3 (AX-027) |
| C FFI (`extern "C"`), library crates (`.axlib`), cross targets, project builds/profiles | `src/codegen/ffi.rs`, `library.rs`, `target.rs`, `manifest.rs` | `tests/ffi.rs`, `tests/targets.rs`, `tests/package.rs` |
| `archx fmt`, `archx migrate`, `explain-perf`, coded diagnostics, grammar contract | `src/fmt.rs`, `migrate*`, `explain_perf.rs`, `grammar/` | `tests/fmt.rs`, `tests/error_codes.rs`; CI `--check` gates |
| Hardening/sanitizer profiles, IR-level PGO, proof-carrying `nsw`/`nuw` | `src/sanitizer.rs`, `src/codegen/sanitize_ir.rs`, `pgo.rs`, `proofs.rs` | `tests/cli.rs`; `ci/sanitizers.py` matrix in CI logs |
| Benchmarks (7 suites vs Python/C/Rust) + 5 third-party programs | `benchmarks/`, `examples/third_party/` | `tests/third_party.rs`; `ci/out/benchmarks.txt` (README table is generated from it) |

Not implemented at all (no code, by design or omission — see Roadmap for the plan):
**threads/concurrency, `async`/`await`, a debugger, an LSP/language server, `build --watch`**
(AX-036, blocked), **crates.io-style publishing of user packages** (local `archx add` only).

## 3. Partial / blocked work orders (exact missing behaviour)

Full notes live in `docs/backlog/status.json`; the decisive gaps are:

| AX | State | What is still missing (exact behaviour) |
|---|---|---|
| AX-015 | partial | Partial. `def`/`func`/`fn` keywords are accepted in either dialect and a module's dialect selects its ABI; `pub fn` emits a fast native `fastcc` symbol and a compat module calling a typed native `pub fn` works through the shared value ABI (covered by tests/cli.rs). Still unimplemented: the full per-keyword semantic spl |
| AX-022 | partial | Partial. Signed `@archx.boundscheck(False)`, `@archx.negative_index(False)` and `@archx.overflow(assume)` function/method decorators require `@archx.unsafe("proof")`, are rejected in compat (E0802), remove the corresponding check in native IR, emit `archx.safety_optouts` plus `<output>.opt-outs.json`, and use safe lowe |
| AX-027 | partial | Compat bigint with small-int fast path (AX-027). Compat `int` is arbitrary precision; native keeps trapping i64. New `%ArchxBig = {i64 small, ptr heap}` tagged repr — values that fit i64 live in `small` with heap == null; a promoted value's heap buffer is `[i64 signed_len][u64 LE limbs]` (alloc via checked malloc, free |
| AX-036 | blocked | Deferred, not implemented — disposition recorded. AX-036 is an XL/high-risk incremental query-based rebuild (salsa-style memoized `parse/resolve/typecheck/codegen` queries plus `archx build --watch`). It is not a prerequisite for the P2 stdlib lane: AX-037/038 only need AX-029 (build/manifest) and AX-030 (module graph) |
| AX-090 | partial | Implemented IR-level instrumented PGO (`-fprofile-generate=<dir>` / `-fprofile-use=<profdata>`), per-benchmark/target profiles under `pgo/<stem>/` (ARCHX_PGO_DIR/ARCHX_PGO_PROFILE overrides), freshness manifest with IR hashes, stale-profile rejection, profile-content hash in object-cache key, `--pgo=generate|use|off` o |
| AX-094 | partial | Implemented proof-carrying AST escape analysis and promotion: fixed-size non-escaping lists become entry-block stack allocas (4096 B cap, negative region-marker cap so drops/growth never free/realloc), dynamic non-escaping lists/strings/SoA planes promote to an implicit per-frame region separate from lexical regions; t |
| AX-098 | partial | Implemented sanitizer/stack-hardening profiles beyond ASan/LSan: new src/sanitizer.rs, src/codegen/sanitize_ir.rs (Archx-IR checks for nsw/nuw overflow, div/rem zero/INT_MIN/-1, shift counts, float->int casts; CFI `!type` metadata/tests + hidden LTO; safestack/shadowcallstack attributes), driver `--sanitizer` and proje |
| AX-115 | partial | Implemented harden conformance matrix: coded xfail markers with mandatory non-empty reason ([CODE] reason), 6 IR/ownership generator probes 131-136, tools/conformance_matrix.py + 15 unittests, CPython 3.11/3.12/3.13 CI matrix + report jobs and max-parallel:1, baseline ratchet tests/conformance/baseline.json target 95%  |

## 3a. Implemented but failing on CI legs (found 2026-12-31, run 52894601299 — first CI execution since the Wave-2 sync broke workflow YAML; see `REPO_AUDIT.md`)

| Test / job | Platform | Exact current behaviour |
|---|---|---|
| `lto_opt_ll_proves_cross_module_inlining` (`tests/cli.rs`) | Linux CI (clang/lld 18) | **Fixed and CI-verified (run 52923418697, head `e32b164`):** the Linux `cargo test` log prints `lto_opt_ll_proves_cross_module_inlining: emitted via lld `--save-temps=precodegen` (the lld 15..18 path)` followed by `... ok` — the tiered probe takes tier 2 on the pinned `Ubuntu LLD 18.1.3` (recorded in the same run's `ci/out/toolchain.txt`), the artifact is textual IR with `@main` and no `archx_fn_4_util_6_double`, the built binary still prints `42`, and no driver temp leaks. `emit_opt_ir_requires_full_lto`, `emit_opt_ir_reports_both_lld_emit_paths_when_the_linker_refuses` and `emit_opt_ir_fails_explicitly_without_lld` are `ok` on Linux, macOS and Windows; `lto_off_thin_and_full_binaries_agree` stays `ok`. Was: `ld.lld: error: unknown argument '--lto-emit-llvm'` → `E0007`, because the emit path hard-coded the switch lld gains in 19 |
| `pgo_single_file_roundtrip` (`tests/cli.rs`) | Linux/macOS CI | **Fixed (B1 integrated, verified run 52922473646):** root cause was the test itself — it built with a literal `-o main_gen.exe` but spawned `exe_path(dir, "main_gen")` (no suffix on Unix), so the training binary was never found and no profile was written; Windows passed by accident. Test now passes the `exe_path` value as `-o`. Remaining AX-090 gap: ≥5% `full_tour` gain still unconfirmed |
| `any_10k_fuzz_matches_cpython` (`tests/any_hardening.rs`) | Windows CI | **Fixed (B3 integrated):** compiler crashed with `thread 'main' has overflowed its stack` compiling the 10k-op fuzz program (22-branch `elif` chain in `try:` in `for:`). Proven site (builder CI 52912017083 + 52912563279): per-`elif` recursion in parser and `expand_generics_and_lambdas` exhausted the ~1MiB Windows main-thread stack. Fix: iterative `elif` handling in parser + generics rewrite (`MAX_NESTING=128` charge/error unchanged) plus a measured 64MiB-stack driver worker thread as safety net for remaining recursive walks. Regression: `deep_elif_chain_and_nesting_compile_without_stack_overflow` (60-branch elif + 40-deep nesting vs CPython) + parser unit test. Unmasked by the fix (cargo fail-fast previously stopped at `any_hardening`): two PRE-EXISTING Windows CLI graft-link failures (`a_signature_type_is_grafted_without_being_imported_by_name`, `imported_defaults_fill_at_the_call_site`, clang exit 1227) — bisect-proven unrelated, need their own investigation |
| AX-004 gate aborted every later Linux step | Linux CI (`build-and-test`) | **Fixed in this commit:** run 52913344256 died at `Reject compiler warnings and clippy lints`, so steps 13-27 (`cargo test`, reproducibility, ASan/LSan, benchmarks, the LTO A/B record) never executed. The gate now records its verdict, publishes the diagnostics it produced as check annotations (readable through the REST API — the raw runner log is not), and is re-raised by a final `Fail on the recorded AX-004 verdict` step, so a lint still makes the job red but never hides the evidence |
| `save-ci-records` never collected the Linux artifact | GitHub Actions | **Root cause found in run 52922133172, fixed:** two independent defects. (a) The copy assumed the `ci-linux` artifact contained `logs/` and `out/` at a known prefix — it does not, so *nothing* from the Linux leg was ever committed and `ci/logs/test.log` kept whatever the checkout brought. (b) Even after (a) was fixed by matching file names, the AArch64 block *below* it ran `find ci-sanitizers-arm64 -name '*.log' -exec cp` — and every leg checks out this tree, so its artifact carries the committed copy of every other log: the stale `test.log` from the previous run overwrote the fresh one (the step's own notice reported `test.log` with all four emit_opt_ir tests in it, while the commit still carried the previous file). Linux logs are now collected **last**, the AArch64 copy is restricted to the five names that leg produces, and the step publishes `test.log`/`warnings.log` md5s, the `emit_lines` count, the `emitted via` mechanism line and every `---- <test> stdout ----` header as a `::notice::` annotation so the record is verifiable from the API|
| Linux `cargo test` failure(s) after the AX-004 fix | Linux CI (`build-and-test`) | **Identified (run 52923418697): only `pgo_single_file_roundtrip`.** The genuine `ci/logs/test.log` reads `161 passed; 1 failed` (plus 152 unit and 6 `fmt` tests green), so every LTO/`--emit-opt-ir` test passes on Linux; the remaining failure is the PGO profile-dir contract below, which is a different lane. Because the step is `cargo test … | tee`, that one failure still skips the release build, reproducibility, sanitizer, benchmark, PGO and LTO A/B steps — so `ci/out/lto-ab.txt` and friends stay stale on this branch until the PGO lane lands |
| `pgo_single_file_roundtrip` (`tests/cli.rs:7311`) | Linux CI | `--pgo=generate` + training run exit 0, but the profile directory is never created (`read_dir` → `NotFound`, no `.profraw` files) — profile-dir contract broken on clang-18 env |
| `any_10k_fuzz_matches_cpython` (`tests/any_hardening.rs:107`) | Windows CI | Compiler crashes: `thread 'main' has overflowed its stack` while compiling the generated 10k-op fuzz program (unbounded recursion in the compiler) |
| `script_body_and_explicit_main_selection_is_defined` (`tests/entrypoint.rs`) | Linux/macOS CI | **Root cause found (run 52949300058 Linux log):** test bug, same class as B1's PGO fix — `exe_path(&dir, source)` passed the full source filename as the binary stem, so on Unix `-o` targeted the source itself and the (correct) E0005 clobber guard refused; Windows passed by accident via `.exe`. Fixed by stripping `.archx.lang` before `exe_path`. Compiler behaviour was never wrong |
| macOS leg of `cross-platform-test` | GitHub Actions | **Fixed during audit:** runner label `macos-14` retired by GitHub → `macos-15`; raw-IR `@stderr`/`@__stderr` undefined on Darwin → now emits libSystem's `__stdinp`/`__stdoutp`/`__stderrp`. Verified run 52898376583: leg executes fully, 159 passed / 1 failed (only the shared PGO failure below) |
| HWASan profile (AX-098) | AArch64 Linux CI | **RESOLVED (run 52930792719, job SUCCESS):** 11/11 targets clean, self-test PASS. Root cause was two stacked bugs: (1) clang 18 emits MTE SUBG tag instructions for HWASan tagged globals, SIGILL on the non-MTE runner (gdb-proven, 0xb2e77fe0); fixed with `-mllvm -hwasan-globals=0` in the HWASan profile (trade-off: globals unchecked; heap/stack unaffected). (2) save-ci-records overwrote fresh arm64 logs with stale checkout copies shipped in the ci-cross-targets artifact; fixed with allowlist uploads/copies (Round 45) |
| `cross-targets` job (AX-046) | Linux CI | **Fixed (run 52912162725, job SUCCESS).** Earlier failure was `archx: error: E0007: clang failed to compile module std.fs ... unable to parse target query 'x86_64-w64-windows-gnu': UnknownOperatingSystem` (archx passes the GNU triple from `src/target.rs`; zig spells it `x86_64-windows-gnu`). The zig wrapper now rewrites `-w64-windows` to `-windows`. Step output is captured in `ci/logs/cross-targets.log` (all four triples built and verified: x86_64-linux, aarch64-linux, x86_64-windows, arm64-macos; host probe ran `linux true true true true`). Staging is `if: always()` and `save-ci-records` copies it. |
| `conformance-report` gate (AX-115) | GitHub Actions | **Fixed by integrator (run 52906131068, SUCCESS):** self-poisoning — committed matrix `report.json` inside the leg-upload directory was re-uploaded by every leg and mis-loaded as a leg result. Legs now upload only their 3 files, report persists to `ci/out/conformance-matrix/`, collector skips matrix-report-shaped JSON. Status honestly BELOW_TARGET (117/139 ≥ floor, < 95% target) |

Everything else in the Linux suite passed on that run (158/160 CLI tests + all other
binaries), Windows passed except the fuzz crash above, and conformance matched on
CPython 3.11/3.12/3.13 (117/139, §4).

**Later runs of the AX-035 lane** (`docs/REPO_AUDIT.md` §6 records the earlier ones):

- **52906131068** (`06b29c7`): `build-and-test` reached `cargo test` and failed on
  `lto_opt_ll_proves_cross_module_inlining` — the baseline this lane exists to fix. The gate
  steps above it (including AX-004) passed, which is what proves the warning failure below is new.
- **52913344256** (`db249a5`, the driver/test fix): `conformance-python` ×3, `conformance-report`
  and `save-ci-records` passed. `build-and-test` failed at the AX-004 gate (step 12 of 29) and so
  skipped `cargo test` — no Linux LTO evidence at all. The macOS leg *did* compile and run the new
  tests: 152 unit and `emit_opt_ir_requires_full_lto`,
  `emit_opt_ir_reports_both_lld_emit_paths_when_the_linker_refuses`,
  `emit_opt_ir_fails_explicitly_without_lld` all `ok`; its only CLI failure is the pre-existing
  `pgo_single_file_roundtrip`. The Windows leg's warning gate was clean too and failed on the
  pre-existing `any_10k_fuzz_matches_cpython` stack overflow.
- Because rustc `-D warnings` passed on both other legs with the same toolchain (1.101.0) and the
  same sources, the Linux failure had to be **clippy-only** — and that was confirmed rather than
  guessed. **52917089878** (`2cc7c71`, the CI-rework commit): the gate step recorded its verdict
  instead of aborting, `cargo test` therefore executed on Linux for the first time on this branch,
  and the check annotations published the message — `error: items after a test module` at
  `src/toolchain.rs:1210`, lint `clippy::items_after_test_module`: the new `#[cfg(test)] mod tests`
  was not the file's last item (`run_compiled_output`, `write_exclusive_temp_ir`, `find_clang` and
  `clang_uses_msvc_target` followed it). Fixed by moving the module to the end of the file; the
  other `2cc7c71` rewrites (let-else, no shared trailing match arm, lookup table instead of an
  if-chain, `filter_map(|e| e.path())`) were precautionary and stay because they match the tree's
  existing idioms.
- **52922133172** (`75521da`, tests module last): the AX-004 gate passed — `clippy::items_after_test_module`
  was the only lint — and `cargo test` ran on Linux and failed (step 14 of 30, exit 101). Which test
  failed is still unknown, and the reason is now pinned exactly: the step's own notice reported a
  fresh `ci/logs/test.log` (md5 `08c975f7`, containing all four `emit_opt_ir` tests), and the commit
  carried the previous run's file, because the AArch64 copy block runs *after* the Linux one and that
  leg's artifact contains the `ci/logs/*.log` it checked out. So the earlier "wrong artifact prefix"
  diagnosis was incomplete: the glob worked, a second copy undid it. Collection order is now
  Linux-last, the AArch64 copy is restricted to the five names it produces, `conformance*` stays out
  of the `ci/out` flatten, and a provenance annotation (md5s, `emit_lines`, the `emitted via`
  mechanism line, failing-test headers, `test result:` summaries) is published from the collected
  file.
- **52923418697** (`e32b164`, tests module last + collector reorder): the AX-004 gate passed (so the
  lint was the only one), and `cargo test` ran the whole Linux suite for the first time — 152 unit
  green, CLI 161 passed / 1 failed with `pgo_single_file_roundtrip` the only failure, and the emit
  tests green, `lto_opt_ll_proves_cross_module_inlining` reporting the `--save-temps=precodegen`
  mechanism. This is also the first run whose `ci/logs/test.log` is genuine: the collector's notice
  published `test.log[55e3a0db] warnings.log[a48d2db6] emit_lines=6`, and the committed file's md5 is
  that value, so the AArch64 overwrite is gone.
- **52925340612** (`b79a17b`) repeated it and **52926480186** (`5c47975`, `Build release` moved above
  the test step + `if: always()` on the A/B record) closed the last gap: `ci/out/lto-ab.txt` is now
  current (`date: 2026-12-31T07:53:07Z`): the six single-module suites land at 0.98x-1.02x thin-vs-off — honestly no gain, one module is already whole-program to clang — while `crossmod` (50M calls of `util.score` across a module boundary) measures **2.15x** (84 ms -> 39 ms), which is the effect AX-035 exists to deliver. The collector's notice md5 `test.log[5c03fc89]` also equals the md5 of the file in the resulting commit — the record chain is verifiable from outside the Actions UI, which is what makes
  the green line above citable at all.
- Stale-record warning: `ci/logs/test.log` and `ci/test-history/v0.9.1/linux-test.log` up to and
  including `e9e0e5b` advertise `lto_opt_ll_proves_cross_module_inlining ... ok` for runs whose test
  step never ran (the file was the checked-out copy re-uploaded by a leg, then re-clobbered by the
  AArch64 copy). From `e2e8a76` on the file is trustworthy, and each run's notice carries its md5.
- Since rustc `-D warnings` passed on both other legs with the same toolchain (1.101.0) and the
  same sources, the Linux failure is a **clippy-only** diagnostic. The new code was therefore
  rewritten onto idioms the tree already uses (`let-else` instead of
  `Result::map(..).unwrap_or_default()`, a match without a shared trailing statement, the
  `filter_map(|e| e.path())` spelling, a lookup table instead of an if-chain), and the follow-up run
  either comes back green or names the lint in an annotation.
- Stale-record warning: `ci/logs/test.log` and `ci/test-history/v0.9.1/linux-test.log` in the
  `save-ci-records` commits of this branch show
  `lto_opt_ll_proves_cross_module_inlining ... ok` for runs whose test step never ran. Do not cite
  them as evidence; re-check them after the collection fix lands.

## 4. Not implemented yet — CPython conformance gaps (exact behaviour)

Snapshot generated from the probe markers on 2026-12-31. The living source of truth is
`docs/LIMITATIONS.md` (regenerate with `python3 tools/gen_limitations.py`); a gap leaves
this list only by making its probe pass. 139 probes: 117 match CPython byte-for-byte,
22 coded xfails (84.2% strict; the 95% AX-115 target is **not** met).

| Probe | Code | What is missing |
|---|---|---|
| `009-pass_and_truthiness.py` | `E0402` | `if` requires `bool`; Python truthiness (`if 0:`, `bool([])`) is not implemented |
| `016-func_multiple_return.py` | `E0402` | `min(seq)`/`max(seq)` accept only `list[int]`/`list[float]`, not a general iterable |
| `035-num_bases.py` | `E0403` | `int(x, base)` is not implemented |
| `040-num_bool_is_int.py` | `E0401` | `bool` is not a subtype of `int` (`True + 1` is rejected) |
| `044-str_methods.py` | `E0504` | `str.title` is not implemented |
| `046-str_replace_find.py` | `E0504` | `str.count` is not implemented |
| `055-str_strip_chars.py` | `E0403` | `str.strip(chars)` with an argument is not implemented |
| `056-str_zfill_rjust.py` | `E0504` | `str.zfill`/`ljust`/`rjust` are not implemented |
| `060-list_append_pop.py` | `C0001` | arguments to one call are formatted before later ones run, so `print(xs, xs.pop())` shows the post-pop list |
| `064-list_reverse.py` | `E0502` | `reversed()` is not implemented |
| `065-list_concat_repeat.py` | `E0401` | `list * int` repetition is not implemented |
| `066-list_index_count.py` | `E0901` | internal error: `list.index`/`list.count` reject a list that has no storage slot |
| `076-set_ops.py` | `E0402` | `sorted()` accepts only lists, not sets |
| `077-tuple_basic.py` | `E0602` | tuple slicing is not implemented |
| `080-sum_any_all.py` | `E0502` | `any`/`all` are not implemented |
| `090-mod_sys_argv.py` | `E0402` | Python's `sys.argv` list attribute is not the Archx API (`std.sys.argv()` is a function); attribute access resolves to that function value |
| `091-mod_open_file.py` | `E0502` | the Python `open()` builtin is not implemented; use `std.fs` file APIs |
| `093-mod_os_path.py` | `E0507` | Python's `os` module is not bundled; use `std.fs`/`std.sys` where available |
| `095-mod_datetime.py` | `E0507` | Python's `datetime` module is not bundled; `std.time` provides time functions instead |
| `102-misc_type.py` | `C0001` | `type(x)` prints the Archx type name (`int`), not CPython's `<class 'int'>` |
| `105-misc_idiom_wordcount.py` | `E0402` | `sorted()` accepts only lists, not a dict's keys |
| `113-num_augassign_loop_int_promotion.py` | `E0402` | `+=` with a float right-hand side on an int bound before the loop is a compile error (E0402): the promotion cannot be applied per-iteration, so Archx rejects it and asks for an explicit float binding (`s = 0.0`) |

## 5. Deliberate divergences (by contract, not bugs)

Specified in `docs/SPEC.md` §11/§22 and summarised in `docs/LIMITATIONS.md`: native `int`
is a trapping `i64`; compat `+ - * // %`/unary `-`/`abs` stop at the `i64` boundary
instead of growing (AX-027); exception chaining (`raise … from`), caret tracebacks and
exception-aware C-ABI wrappers are out of scope; `type(x)` prints the bare type name;
`sys.argv` is the `std.sys.argv()` function, not a list attribute.

## 6. How to update this file

After any feature lands: (1) update `docs/backlog/status.json` with evidence, (2) regenerate
the generated docs (`make check` lists the gates), (3) move the feature between §2/§3/§4
here with its test evidence. Never mark something "implemented" from memory — Rules §5.2.
