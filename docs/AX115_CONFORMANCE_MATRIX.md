# AX-115 — CPython conformance on 3.11 / 3.12 / 3.13

Status: implemented on branch `ax115-conformance-3py`. **Acceptance target is not met yet and is
reported honestly:** 111 of 133 probes match CPython (strict **83.5%**), 22 documented xfail gaps,
0 undocumented divergences, 0 xpass, 0 skipped. CI runs the same probe bytes against CPython
3.11/3.12/3.13, publishes the percentage, and gates structural integrity plus a documented
non-regression ratchet; it never counts an xfail as a pass.

## Starting point (verified at base `c310833`)

- `tests/conformance/` had **133 probes** (the stale generated `conformance.md` still said 129)
  with **22 `xfail` markers** and no failure codes. `cargo test --test conformance` with the local
  Python 3.14.11 reported `111 of 111 reproducible probes match CPython, 22 documented gaps` — the
  percentage divided by `matched + diverged`, **excluding xfail from the denominator**.
- `tests/conformance.rs` hardcoded `python3`, returned success with `skipped` entries when Python or
  clang was missing (a silent skip), ran Python with the repo root as cwd, and emitted only a
  Markdown file with free-text reasons. There was no structured result to consolidate across legs.
- CI ran conformance only on the runner's default `python3` (last recorded CI toolchain: Python
  3.14.4, Ubuntu clang 21.1.8, Rust 1.100.1) on `ubuntu-latest` with an unpinned apt `clang`. No
  job compared CPython 3.11/3.12/3.13, pinned the LLVM frontend, or published a per-version matrix.
- Actually running the probes under CPython 3.11 exposed two real probe defects:
  - `128-ax066_fstring_debug_nested.py` used PEP 701 same-quote nested f-strings, a `SyntaxError`
    on CPython 3.11 (valid only on 3.12+).
  - `091-mod_open_file.py` wrote `/tmp/archx_probe.txt`, so CPython failed on Windows before Archx
    was ever invoked, hiding the real Archx diagnostic (`E0502` undefined `open`).

## Approaches considered and eliminated

| Approach | Speed / clarity | Reliability / safety | Decision |
|---|---|---|---|
| Keep one default `python3` and document that 3.11/3.12/3.13 should work | Fast, simple | **Rejected:** does not execute three CPython versions; probe 128's 3.11 SyntaxError was invisible | Eliminated |
| Install three system Pythons (deadsnakes/apt) inside one job | One runner | **Rejected:** distro packages vary in availability/patch level, adds a third-party apt repository, and a single job hides which leg failed | Eliminated |
| `actions/setup-python` version matrix (`3.11`, `3.12`, `3.13`), full harness per leg, JSON artifact, consolidation job (chosen) | Three isolated legs, per-version logs/artifacts, attribution is the leg's interpreter | **Chosen:** canonical pinned setup, same probe bytes compiled by pinned clang-18, machine-readable artifact; `max-parallel: 1` keeps total concurrent runners <=5 (`docs/Rules.md`) | **Chosen** |
| Run only CPython reference outputs across three versions and compile Archx once | Fewer compiles | **Rejected:** splits comparison logic from the harness, loses per-version compile/runtime failure attribution, and creates a second source of truth | Eliminated |
| Parse console/Markdown output for the percentage | No serializer in Rust | **Rejected:** regex-parsing human logs is brittle and easy to silently mis-count | Eliminated |
| Count only non-xfail probes (the old `100.0% (111/111)` metric) | Looks green | **Rejected:** treating documented failures as outside the denominator is "xfail as pass" in disguise; the old report was also misleading vs the 95% acceptance text | Eliminated |
| Fail CI immediately because 83.5% < 95%, or ignore the target | Simple policy | **Rejected:** an always-red gate gets ignored; ignoring 95% falsifies acceptance. Chosen: publish strict rate and explicit `BELOW_TARGET`, hard-fail all structural/regression violations, enforce strict 95% when the documented ratchet floor reaches it or with `--require-target` | Eliminated |
| Compare only per-leg pass/fail (hide version-dependent output on xfail probes) | Minimal code | **Rejected:** a probe whose CPython stdout differs between 3.11 and 3.12 must not stay hidden behind xfail or per-leg status. Chosen: consolidation compares normalized CPython stdout, Archx stdout, and status/code across all three legs | Eliminated |
| `ubuntu-latest` + distro `clang` without pinning | Zero setup | **Rejected:** Archx emits LLVM IR that clang compiles; moving runner clang major/minor can change diagnostics/codegen and attribution. Chosen: `ubuntu-24.04`, apt `clang-18` with a version assertion, `ARCHX_CC=clang-18`, Rust `1.100.1`, exact CPython patch recorded in every artifact | Eliminated |

### LLVM / toolchain attribution

Archx compiles each probe from emitted LLVM IR via clang. The 3.11/3.12/3.13 legs use the same
pinned OS image and clang 18, and every JSON artifact records the interpreter patch version, Archx
version, clang program/version, plus normalized stdout. Consolidation fails if Archx stdout differs
between legs (toolchain/compiler nondeterminism) or if CPython reference stdout differs (a
version-dependent probe that would otherwise be silently tolerated). The pinned matrix is deliberately
separate from the existing default-Python CI step, and future clang-range expansion belongs to AX-123.

## Chosen design

### Probe contract (`tests/conformance/`)

- Every probe starts with `# archx: dialect=compat, version=1`.
- Known gaps carry `# conformance: xfail [<CODE>] <reason>` on line 2. `<CODE>` is either the exact
  compiler diagnostic the run produces (`E####`, extracted from `error[E####]`) or a conformance
  code: `C0001` (compiled stdout differs from CPython), `C0002` (compiled program exited non-zero).
- `tests/conformance.rs` validates the marker statically and at runtime:
  - a compile/runtime/stdout failure must match the declared code; a stale/mismatched code is an
    `invalid` failure, not an xfail;
  - an xfail probe that starts matching is an `xpass` failure (existing contract, kept);
  - a missing Python/clang, an invalid UTF-8 probe, a CPython syntax/runtime failure, an uncoded
    Archx compile failure, or an Archx spawn failure is a hard failure — there is no skip path;
  - every `.py` file in `tests/conformance/` gets exactly one result entry (asserted).
- Python runs the same copied bytes as Archx in a per-probe work directory with
  `PYTHONIOENCODING=utf-8`, `PYTHONUTF8=1`, `PYTHONHASHSEED=0`, `PYTHONDONTWRITEBYTECODE=1`; stdout
  comparison is byte-for-byte after CRLF->LF normalization (`C0001` on difference).
- The interpreter is selected by `ARCHX_CONFORMANCE_PYTHON` (explicit failure if invalid), otherwise
  `python3` then `python`; `ARCHX_CONFORMANCE_EXPECT_PYTHON` guards the requested major.minor;
  non-CPython implementations are rejected. Local single-Python runs keep working unchanged.
- `ARCHX_CONFORMANCE_RESULT=<path>` writes a schema-1 JSON artifact (`python`, `clang`,
  `archx_version`, counts, strict/reproducible percentages, and per-probe status/code/reason/detail/
  reference_stdout/archx_stdout). `conformance.md` now shows both the honest strict percentage
  (xfail counted as not passing) and the secondary reproducible-probe percentage explicitly labelled
  as excluding documented gaps.

### Failure codes documented on the current tree (22 gaps)

| Code | Count | Probes |
|---|---|---|
| `E0401` | 2 | `040-num_bool_is_int`, `065-list_concat_repeat` |
| `E0402` | 6 | `009-pass_and_truthiness`, `016-func_multiple_return`, `076-set_ops`, `090-mod_sys_argv`, `105-misc_idiom_wordcount`, `113-num_augassign_loop_int_promotion` |
| `E0403` | 2 | `035-num_bases`, `055-str_strip_chars` |
| `E0502` | 3 | `064-list_reverse`, `080-sum_any_all`, `091-mod_open_file` |
| `E0504` | 3 | `044-str_methods`, `046-str_replace_find`, `056-str_zfill_rjust` |
| `E0507` | 2 | `093-mod_os_path`, `095-mod_datetime` |
| `E0602` | 1 | `077-tuple_basic` |
| `E0901` | 1 | `066-list_index_count` — internal compiler error (`scan slot missing`), a real bug |
| `C0001` | 2 | `060-list_append_pop` (argument evaluation/format order), `102-misc_type` (`type(x)` repr) |

`tools/gen_limitations.py` now validates the coded marker syntax and renders a Code column;
`docs/LIMITATIONS.md` itself is left for consolidation regeneration (it was already stale at base).

### Consolidator and gate (`tools/conformance_matrix.py`)

- Reads result JSON artifacts recursively; validates schema, CPython-only reference, exact required
  versions (3.11, 3.12, 3.13), no duplicates/extras, unique probe names, count consistency, coded
  xfail markers and reasons, and no `matched` entry carrying a code.
- Cross-version checks: identical probe sets, identical normalized CPython stdout for every probe
  (even xfail ones), identical Archx stdout where it ran, identical status/code; any mismatch is an
  issue named with the probe and versions.
- Computes **strict pass rate = matched / all probes** per version (xfail counts as not passing)
  and reports the reproducible-probe rate only as secondary context. Any `diverged`, `xpass`,
  `invalid`, or `skipped` entry fails the gate, including at >=95%.
- Acceptance policy: target `95%` (documented in `tests/conformance/baseline.json` with a ratchet
  floor of `83.4586%`, matching `111/133`). With `--baseline` (what CI runs), a rate below the floor
  fails; a rate in `[floor, 95%)` yields `BELOW_TARGET` and exit 0 with an explicit "Target not met"
  report; `--require-target` enforces strict 95% today. Without a baseline the target is strict.
  The baseline target cannot be lowered through the CLI, and the floor must only rise.
- `--check-probes` statically validates every probe directive/marker. `--output`/`--json-output`
  write Markdown + JSON reports; reports are still written on gate failure so CI summaries show why.
- `tools/test_conformance_matrix.py` (15 unittest cases) plants missing/duplicate/unexpected legs,
  non-CPython, malformed artifacts/markers, each failing status, hidden version-dependent CPython or
  Archx output, probe-set/status-code drift, exact 95% boundary, strict vs ratchet thresholds,
  baseline regression/improvement, and verifies the real probes and baseline.

### CI wiring (`.github/workflows/ci.yml`)

- `build-and-test` adds `conformance_matrix.py --check-probes` + `test_conformance_matrix.py`, and
  its existing conformance step now logs the honest strict percentage (into the repo-committed
  `ci/logs/conformance.log` via `save-ci-records`).
- `conformance-python`: `ubuntu-24.04`, Rust `1.100.1` via SHA-pinned
  `dtolnay/rust-toolchain@d915a31d3cb64096b97269d1c7dd6373c82e7d31`, `actions/setup-python@v5`
  matrix `["3.11", "3.12", "3.13"]` (asserted against `python --version`), apt `clang-18` asserted,
  `ARCHX_CC=clang-18`, `max-parallel: 1` for the <=5 concurrent-runner rule; each leg runs
  `cargo test --test conformance -- --nocapture` and uploads its JSON + toolchain/probe log artifact.
- `conformance-report` (`needs: conformance-python`, `if: always()`): downloads the three artifacts,
  runs `tools/conformance_matrix.py --target 95 --baseline tests/conformance/baseline.json`,
  appends the Markdown report to `$GITHUB_STEP_SUMMARY`, uploads the matrix report artifact, and
  exits non-zero on structural failures, missing/mismatched legs, baseline regression, or strict
  target misses when the ratchet floor reaches 95%. `save-ci-records` now waits for this job and
  copies the uploaded report into `ci/out/conformance/` so the published percentage is also
  committed with the other repo-persisted CI outputs.

## Verification evidence (measured, not remembered)

| Check | Result |
|---|---|
| Local CPython reference differential, 133 probes across 3.11.15 / 3.12.13 / 3.13.13 / 3.14.11 | After fixing 128 and 091: 0 CPython failures, 0 stdout differences between versions. Before fixing 128: SyntaxError on 3.11; before fixing 091: FileNotFoundError on Windows. |
| Full Rust harness, CPython 3.11.15 (Windows, zig clang 22.1.8) | 133 probes: **111 matched (83.5% strict), 22 xfail, 0 diverged, 0 xpass, 0 invalid, 0 skipped**; JSON schema verified, every xfail code matched its real failure; 427.40s |
| Full Rust harness, CPython 3.12.13 | 133 probes: **111 matched (83.5% strict), 22 xfail, 0 diverged, 0 xpass, 0 invalid, 0 skipped**; 451.60s |
| Full Rust harness, CPython 3.13.13 | 133 probes: **111 matched (83.5% strict), 22 xfail, 0 diverged, 0 xpass, 0 invalid, 0 skipped**; 447.13s |
| Local one-Python fallback (`cargo`/default `python3`, no `ARCHX_CONFORMANCE_PYTHON` env) | CPython 3.14.11: 133 probes, 111 matched (83.5% strict), 22 xfail, 0 diverged/xpass/invalid/skipped; 294.66s; JSON artifact written |
| Consolidation over the three real local JSON artifacts | `BELOW_TARGET` with baseline ratchet exit 0, 0 issues; all cross-version checks PASS (probe sets, CPython reference stdout, Archx stdout, status/code); 3.11/3.12/3.13 each 111/133 = 83.5%, code counts `C0001:2, E0401:2, E0402:6, E0403:2, E0502:3, E0504:3, E0507:2, E0602:1, E0901:1`; `--require-target` and no-baseline strict mode both exit 1 |
| Fail-closed harness env checks | Nonexistent `ARCHX_CONFORMANCE_PYTHON`, wrong `ARCHX_CONFORMANCE_EXPECT_PYTHON`, and nonexistent `ARCHX_CC` all fail fast (exit 101, no silent skip) |
| `python tools/test_conformance_matrix.py` | 15 tests, OK (2.3s) |
| `python tools/conformance_matrix.py --check-probes tests/conformance` | 133 probes carry well-formed directives/codes |
| `RUSTFLAGS="-D warnings" cargo build --all-targets` | Clean, zero warnings (1m43s) |
| `cargo test --test cli the_python_gate_reports_skips_and_stale_xfail_markers_instead_of_passing` | Passed (existing `archx check` xfail behavior unchanged) |
| `python tools/audit_proofs.py --archx target/debug/archx.exe` | OK (nsw/nuw citations, bounds-elided proofs, metadata, source literals) |
| GitHub Actions YAML parse (`yaml.safe_load`) | Valid; jobs include `conformance-python` matrix and `conformance-report` |

## Post-merge addendum (Wave-2 integration)

After AX-051 (generators) merged, six generator probes (`131`-`136`) were added and all six match CPython. The current tree has **139 probes, 117 matched, 22 coded xfails, 0 diverged/xpass/invalid/skipped = 84.2% strict** (`tests/conformance/conformance.md`); the ratchet floor in `tests/conformance/baseline.json` is 84.1726% and the 95% target is still not met. The 133-probe/83.5% numbers below are the measured AX-115 baseline evidence at its merge commit.

## Honest remaining limitations

- **AX-115 acceptance is not met:** the honest strict compat pass rate is 83.5% (111/133), below the
  95% target. The 22 gaps above need compiler features/fixes (truthiness, builtins/methods/imports,
  tuple slicing, list repetition/sorted-acceptance, eval-order/type repr fixes, and the `E0901`
  internal error in `066`). Fixing them is compiler work outside this work order; none was hidden or
  reclassified as a pass.
- The GitHub Actions matrix itself has not been executed from this local Windows worktree. Local
  severe testing covered the real harness logic end-to-end on all three CPython versions via
  uv-provided CPython 3.11.15/3.12.13/3.13.13 and clang 22.1.8; CI will be the first Linux
  ubuntu-24.04 + clang 18 + pinned Rust 1.100.1 run. The workflow pins `clang-18`, Rust `1.100.1`
  (pinned action SHA), and action major versions (`checkout@v4`, `setup-python@v5`,
  `upload/download-artifact@v4`).
- `max-parallel: 1` serializes the three matrix legs to keep total workflow concurrency <=5; this
  favors correctness and the repo runner cap over wall-clock, at the cost of three sequential builds.
- Generated/shared documentation (`tests/conformance/conformance.md`, `docs/LIMITATIONS.md`, README
  counts, tracker) is intentionally left for main-agent consolidation; `conformance.md` was restored
  after local runs and `gen_limitations.py` must be rerun so the new Code column lands in
  `LIMITATIONS.md`.
- `archx check --against-python` (`src/check.rs`) continues to accept legacy `xfail <reason>` markers
  for arbitrary user files; the coded-marker requirement is enforced for the committed probe suite by
  the Rust harness, `conformance_matrix.py`, `test_conformance_matrix.py`, and `gen_limitations.py`.
