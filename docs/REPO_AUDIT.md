<!-- Whole-repo audit report: state of Archx, cleanup performed, and test evidence. -->

# Repo Audit — 2026-12-31

Scope: everything tracked (526 files at audit start). Method: code/docs/CI cross-checks in the
sandbox (Python-level gates + structural audits), then a full CI run on the cleaned tree via the
`docs/Workaround.md` policy (repo-committed logs in `ci/logs/`, ≤5 runners). Companion docs:
`docs/IMPLEMENTATION_STATUS.md` (claims vs. reality), `docs/Roadmap.md` (renewed plan),
`docs/Rules.md` §5 (new agent working rules).

## 1. What Archx is (verified, not quoted)

A zero-dependency Rust compiler (`Cargo.toml`: no `[dependencies]`, `Cargo.lock` = 1 package)
compiling Pythonic/native-dialect source to textual LLVM IR through `clang -O2`, with RAII/region
memory management (no GC), trapping `i64` arithmetic, planar-SIMD `dict`/`set`, tuples/`enum`/`match`,
compat exceptions, generators, inheritance, FFI, and an 8-module bundled stdlib. Test surface:
**457 `#[test]`s** (152 unit + 299 integration/CLI + 2 conformance + 4 diagnostics — counted, and
`tools/check_test_count.py` agrees), **139 conformance probes** vs CPython (117 match, 22 coded
xfails = 84.2% strict).

## 2. Findings (each with evidence)

### Claims vs. reality — the one big lie-by-staleness: versions
`README.md`/`docs/Changelog.md`/`docs/USAGE.md` describe v0.9.2/v0.9.3 features, but
`Cargo.toml` is **0.9.1** and the roadmap stopped at 9.1 with Milestone 10's items (imports,
exceptions, generators, inheritance, fn-values…) unchecked — all of which **are** implemented
with tests (see `IMPLEMENTATION_STATUS.md` §2). `docs/README.md` still labelled five docs
"v0.8.0". Verdict: features real, versioning/release hygiene not done → Roadmap Phase 0.
No feature was found claimed-but-absent; the 7 partial + 1 blocked AX items and 22 xfails are
already honestly recorded in `status.json`/`LIMITATIONS.md` and are now consolidated in
`IMPLEMENTATION_STATUS.md` §3–§4 with exact missing behaviour.

### Broken CI (found by running it — fixed in this commit)
The first CI run on the cleaned tree failed at startup in 0s with no jobs — and so had
**every run since the Wave-2 sync**: last green run was PR #1 (46878500297, 28 days before
the audit); the PR #2 merge run on `main` (52892918276) and all Wave-2 branch runs failed
identically. Root cause: two step names in `.github/workflows/ci.yml` contained an unquoted
`: ` (`Sanitizer matrix (AX-098): UBSan…`, lines 308/425), which is invalid YAML — GitHub
rejects the whole workflow at parse time, so **no test has run in CI since**. The names are
now quoted and the file re-validates (`yaml.safe_load`: 7 jobs parse). Any "green on
Linux/macOS/Windows" prose predating this fix refers to the pre-breakage era or local runs,
not to CI on current `main`. **Lesson encoded in Rules §5.1/§5.2: validate workflow YAML
before pushing, and never trust a green badge from memory.**

### Stale dumps removed (this commit)
| Removed | Evidence |
|---|---|
| `handoff.md` | Session handoff for old branch `arena/fc59159e…`, dated 2026-12-28, **0 references** anywhere |
| `docs/WAVE2_ROADMAP.md` | Dec-2026 parallel-builder plan; all 10 orders merged; only ref was `handoff.md` |
| `docs/Files_Info.json` | Hand-maintained index drifted to 64/526 files, version 0.9.0, entry for deleted `src/parser.rs`, no generator exists. Replaced by `IMPLEMENTATION_STATUS.md` + `git ls-files` |
| `ci/out/archx-linux.base64` (4.9 MB) + `.sha256` | Compiled binary committed as base64 — violates AX-005 ("binaries are build output, never source"); `VERIFICATION.md`'s recorded sha256/run-id no longer matched the committed blob. CI no longer generates it (workflows/ci.yml comment); binaries belong in artifacts/releases |
| `ci/test-history/v0.8.0/` | Oldest of 3 retained versions; Rules retain last-2 + current |
| `ci/logs/.gitkeep`, `ci/out/.gitkeep` | Redundant — both directories are populated and recreated by CI |

### Structure fixes
- **16 directory READMEs added** (`tools/`, `stdlib/`, `src/{parser,grammar,migrate,graft}/`,
  `docs/backlog/`, `tests/fmt/fixtures/`, `benchmarks/crossmod/`, `examples/third_party/**`) —
  the repo's own Rules §1.4 require one per directory; 11+ were missing.
- **`docs/README.md` rebuilt** as a complete index: 26 of 47 docs (incl. `SPEC.md`,
  `VERIFICATION.md`, all 18 `AX*.md` design notes) were previously unlisted.
- **`docs/VERIFICATION.md` corrected**: binary provenance and the stale "217 tests, 0 partial"
  status line now point at the living registers; the dated speed tables are kept as history.
- **`CONTRIBUTING.md` + `SECURITY.md` added** (root) — a published language needs both; neither existed.
- **`docs/Roadmap.md` renewed**: stale Milestone-10 checklist replaced with Phase 0 (release
  hygiene) → Phase 1 (1.0 criteria) → Phase 2 (LSP/debugger/packaging/docs-site) → Phase 3
  (concurrency etc.), each with binary exit criteria.
- **`docs/Rules.md` §5 added**: mandatory agent working rules (search-before-coding,
  evidence-for-claims, record-exact-gaps, generated-docs discipline, no-dumps, workaround
  policy, commit+push) with an owner-additions log (§5.8).

### Known issues recorded, deliberately NOT churned in this cleanup
- **Conformance numbering**: probes 109–113 each appear twice, 119–120 are missing
  (139 files, max number 136). Cosmetic; renumbering touches generated docs for no behaviour
  gain. Fix opportunistically when a probe in that range changes.
- **Oversized source files**: 39 `src/` files exceed the Rules ~1,100-line guideline
  (worst: `src/codegen/runtime_any_ops.rs`, 3,972 lines; `src/main.rs`, 2,965). Splitting is
  tracked in Roadmap Phase 3 — a big-bang split without feature work is risk without evidence.
- **Doc sprawl**: 47 files in `docs/`. Mitigated by the rebuilt index + status register;
  merging the AX-* design notes is Phase 1/2 work, not a drive-by deletion (they are linked
  from code, tests, and the tracker).

## 3. Test evidence

### Local (sandbox, Python-level gates — no `cargo`/`clang` in sandbox by design)
- `tools/check_binaries.py` — no tracked binaries (516 files scanned after cleanup) ✅
- `tools/check_test_count.py` — 457 = 152 + 299 + 2 + 4 ✅
- `tools/gen_limitations.py --check`, `tools/gen_tracker.py --check`,
  `tools/sync_readme_benchmarks.py --check` — all generated docs in sync ✅
- `tools/test_conformance_matrix.py` — 15/15 ✅
- Own structural audits: every non-exempt directory has a `README.md`; every `docs/*.md` is
  indexed; no references to removed files remain (except intentional historical notes);
  all 139 conformance probes `py_compile` clean under CPython; all 22 xfail markers match
  `[CODE] reason` format; all 8 stdlib modules resolve in `src/resolve.rs`; no dead modules
  (`mod` declarations match files in `src/` and `src/codegen/`).
- `tools/test_grammar.py` — needs a built compiler; covered by CI below.

### CI (full suite on the cleaned tree, via GitHub Actions)
Run **52894601299** on commit `2707afb` (after the YAML fix; logs committed back by
`save-ci-records` as `8e89a89` — read them in `ci/logs/` + `ci/test-history/v0.9.1/`).
This was the first CI run to actually execute jobs since the Wave-2 sync. Result: **not
green** — the dead-CI period hid real, pre-existing failures:

| Job | Result | Exact failure (from committed logs) |
|---|---|---|
| `conformance-python` ×3 (3.11/3.12/3.13) + `conformance-report` | ✅ pass (gate: BELOW_TARGET vs 95%, no regression below 84.1726% floor) | 139 probes: 117 matched / 22 xfail / 0 diverged on every version (`ci/out/conformance/report.md`) |
| `build-and-test` (Linux) | ❌ `cargo test --test cli`: **158 passed, 2 failed** | `lto_opt_ll_proves_cross_module_inlining`: `ld.lld: error: unknown argument '--lto-emit-llvm'` (lld 18 in the pinned clang-18 toolchain lacks the flag the test/driver assumes) · `pgo_single_file_roundtrip`: panics at `tests/cli.rs:7311`, `fs::read_dir(profile_dir)` → `NotFound` (generate+train exited 0 but no `.profraw` dir was produced) |
| `cross-platform-test (windows-2022)` | ❌ exit 101 | `any_10k_fuzz_matches_cpython` (`tests/any_hardening.rs:107`): the **compiler itself** dies with `thread 'main' has overflowed its stack` compiling the generated fuzz program (deep recursion; Windows default stack) |
| `cross-platform-test (macos-14)` | 🚫 cancelled, 0 steps | GitHub retired the `macos-14` image (`'macos-14-arm64-us-default' is not supported`). Fixed in the follow-up commit: `macos-14` → `macos-15` |
| `sanitizers-arm64` | ❌ HWASan fail / ShadowCallStack clean | HWASan: 5/11 targets exit `-4` (SIGILL) — `structs_regions`, `full_tour_pythonic`, `nbody_float`, `dict_bench`, `dict_dynamic`; self-test passes, ShadowCallStack 11/11 clean (`ci/logs/sanitizers-arm64.log`) |
| `cross-targets` (AX-046) | ❌ cross-compile step | Exact error unavailable in-repo: the step tees no log and its staging step is not `if: always()`, and the sandbox cannot fetch the job log (`EOF` from the log receiver — the known workaround limitation). First fix on retry: tee the step output to `ci/logs/cross-targets.log` |

**Follow-up runs** (same day): 52895109267 (macos-15 leg first executed: `any_hardening`
5/6 link-failed with `undefined symbol _stderr` from `l_archx_exc_print_uncaught` →
fixed by emitting Darwin's `__stdinp`/`__stdoutp`/`__stderrp` globals in
`runtime_io.rs`/`runtime_exc.rs`, after two ruled-out spellings `@stderr` and
`@__stderr`), 52897806039 (`___stderr` undefined — spelling ruled out), and
**52898376583: macOS leg runs the full suite — 159 passed, 1 failed**
(`pgo_single_file_roundtrip`, the same failure as Linux). The macOS stdio fix is
verified; Linux remains 158/160 CLI (`lto-emit-llvm` vs lld 18 + PGO) and Windows
remains blocked on the `any` fuzz compiler stack overflow. `conformance-report`
flipped from pass (52894601299, status BELOW_TARGET) to fail (status FAILED) with
identical per-version checks — only the ≥95% target check fails in both; the gate's
exit-status logic needs its own look (recorded, not chased here).

**AX-035 lane runs** (`52906131068` baseline, `52913344256` with the driver fix): the fix removed
the `--lto-emit-llvm` version assumption (lld 15..18 now get the post-LTO module through
`--save-temps=precodegen`), and `--emit-opt-ir` requires `--lto=full`. Run 52913344256 then failed
the **Linux** leg one step *earlier* than before — at `Reject compiler warnings and clippy lints` —
which skipped `cargo test`, so two CI observability defects had to be fixed before the lane could
be judged: the AX-004 gate aborted every later step (a lint hid the entire test/LTO/sanitizer
record; it now records its verdict, annotates the diagnostics, and is re-raised at the end of the
job), and `save-ci-records` never collected the `ci-linux` artifact at all, which is why the
committed `ci/logs/*.log` disagreed with the runs named above. Both are in
`.github/workflows/ci.yml`; the macOS and Windows legs of 52913344256 compiled the new code with a
clean `-D warnings` build and ran the new `emit_opt_ir_*` tests green, leaving only the pre-existing
`pgo_single_file_roundtrip` (macOS) and `any_10k_fuzz_matches_cpython` (Windows) failures.

**52917089878** (`2cc7c71`) proved the reworked gate: clippy failed, the step recorded the verdict
and still let `cargo test` run, and the check annotations carried the message — `error: items after
a test module --> src/toolchain.rs:1210`, lint `clippy::items_after_test_module`, the one shape in
the new code that nothing else in the tree uses (a `#[cfg(test)] mod tests` before four more
functions). Fixed by moving the module to the end of `src/toolchain.rs`. That run also showed the real reason Linux logs never landed: the step's own notice printed a fresh `test.log` with all four `emit_opt_ir` tests in it, and the commit still carried the old file, because the AArch64 `-name '*.log'` copy runs after the Linux one and that leg's artifact contains the stale `ci/logs/*.log` it had checked out. Linux collection is now last, the AArch64 copy is limited to its own file names, and the step publishes a provenance annotation.
**52922133172** (`75521da`) then showed the gate green (so `clippy::items_after_test_module` was
the last lint) and `cargo test` executing, yet `ci/logs/test.log` *still* did not update: the
AArch64 block below the Linux copy runs `find … -name '*.log' -exec cp`, and because every leg
checks out this tree its artifact carries the committed copy of every other log — the stale
`test.log` overwrote the fresh one the same step had just reported. Linux collection now runs
last, the AArch64 copy is limited to its own five file names, and the step publishes the
`test.log`/`warnings.log` md5s, the `emit_lines` count, the mechanism line and each failing test
header as a `::notice::` annotation. The next run's `ci/logs/test.log` is the first genuine
Linux `cargo test` record on this branch, and its step-14 failure (if any) will be attributable
instead of invisible.

**52923418697** (`e32b164`) closes the lane: the gate is green, `cargo test` runs on Linux, and the
genuine committed `ci/logs/test.log` shows `lto_opt_ll_proves_cross_module_inlining` **ok** on
`Ubuntu LLD 18.1.3` via the `--save-temps=precodegen` tier (its own trace line names the mechanism),
all four `emit_opt_ir_*` tests ok on Linux/macOS/Windows, `lto_off_thin_and_full_binaries_agree` ok,
and 161/162 CLI with `pgo_single_file_roundtrip` as the only Linux failure — so §3a's remaining Linux
red is the PGO lane, not AX-035. **52925340612** and **52926480186**
repeated the same Linux result (`161 passed; 1 failed`, `pgo_single_file_roundtrip`) and made the
record self-proving: the collector's notice md5 for `ci/logs/test.log` equals the md5 of the file in
the commit that follows, and `ci/out/lto-ab.txt` was refreshed on the same run after `Build release`
moved above the test step and the A/B step became `if: always()` (that record now shows 2.15x for `crossmod`, the cross-module case LTO exists for, and ~1.00x for the single-module suites).

These are **pre-existing Wave-2-era defects**, not regressions from the cleanup commit
(the cleanup touched no compiler code; the YAML fix only let CI start). They are recorded
in `IMPLEMENTATION_STATUS.md` §3a with repro test names. Fixing them (lld flag probing,
PGO profile-dir contract, compiler stack-depth/`any` fuzz recursion, HWASan-on-runner
support, cross-target log capture) is Roadmap Phase 0/1 work for a session with a local
toolchain — they are not safely fixable blind from the sandbox, and this audit does not
pretend otherwise. A follow-up CI run on the macos-15 fix verifies the macOS leg executes;
its result is appended here when it lands.

## 4. Bottom line

Archx is a real, broadly-implemented pre-1.0 compiler whose engineering gates (generated
docs, binary scan, test counts, conformance xfails) genuinely work — the audit found **no
fake features**. What was fake was the *framing*: version labels ahead of the crate, a stale
roadmap, a binary blob in the tree, and indexes pointing at ghosts. The work needed to be a
published language is now Roadmap Phases 0–3, in that order; the biggest missing language
pieces are concurrency, editor/debugger tooling, and a release/install story — not more
syntax.
