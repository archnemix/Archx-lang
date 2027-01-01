# AX-090: Instrumented PGO pipeline

This note records the LLVM mechanisms evaluated, the unsafe/unreliable options rejected, the
implemented `archx --pgo=generate|use` pipeline, its safety properties (format matching, stale
profiles, object cache), CI integration, and honest local verification limits.

## 1. Why IR-level PGO is the only correct mode for Archx

Archx emits textual LLVM IR (`*.ll`) and invokes clang to optimise and link it. Clang offers two
instrumentation mechanisms:

| Mechanism | Flags | Where instrumentation happens | Works on Archx's `.ll` input? |
|---|---|---|---|
| Frontend (AST) instrumentation | `-fprofile-instr-generate` / `-fprofile-instr-use` | Clang's source AST → IR codegen | **No.** Probed with clang 22 on `full_tour_speed.ll`: the binary contains no counters, emits no `instrprof` references, and writes no `.profraw` at run time (it only links the runtime). |
| IR-level instrumentation (FDO) | `-fprofile-generate[=<dir>]` / `-fprofile-use[=<file>]` | LLVM `PGOInstrumentationGen` / `PGOInstrumentationUse` backend passes | **Yes.** Emits IR counters (`__profd_*`, `__profc_*`, `__profn_*`), runs, and writes raw profiles merged by `llvm-profdata merge`. |

Archx therefore uses **IR-level PGO**: `-fprofile-generate=<dir>` for the instrumented build and
`-fprofile-use=<profdata>` for the optimised build. Passing `-fprofile-instr-use` on an `.ll` input
happened to produce the same optimised IR as `-fprofile-use` in a local probe, but it is the
frontend-PGO spelling and is not the documented IR-PGO consumer; the pipeline uses
`-fprofile-use`.

### Alternatives considered and eliminated

| Alternative | Verdict / reason |
|---|---|
| Frontend `-fprofile-instr-generate` + `-fprofile-instr-use` | **Eliminated:** a no-op on Archx's `.ll` input (writes no profile). Would look like it worked while silently compiling an uninstrumented binary. |
| GCC/gcov `-fprofile-arcs` / `.gcda` | **Eliminated:** wrong format and tool; clang's IR PGO consumes indexed `.profdata` only. |
| Passing raw `.profraw` straight to `-fprofile-use` | **Eliminated:** clang/LLVM requires an indexed profile produced by `llvm-profdata merge`; the pipeline checks for merged `.profdata` and errors with the exact merge command when only raw profiles exist. |
| Silently ignoring a missing profile and building a plain `-O2` binary | **Eliminated:** a "pgo" build that is not profile-guided is misleading. Missing, empty, corrupt, and stale profiles fail with actionable errors (`E0003`/`E0007`). |
| Keeping a stale profile after source changes | **Eliminated:** each generate build writes an IR-hash freshness manifest; a use build compares its lowered module IR against it and rejects stale profiles before clang runs. The profile file's content hash also salts the object cache so re-merging a new profile at the same path cannot reuse old objects. External/legacy profiles without a manifest remain accepted (LLVM diagnostics plus `-pgo-warn-missing-function` apply) for compatibility. |
| Context-sensitive CSIR PGO (`-fcs-profile-generate`) as default | **Not chosen:** needs a separate nested-context profile flow; a local probe on full_tour showed no improvement over plain IR PGO (0.9–1.3% vs ~2–4%). Reserved for future work. |
| Sample PGO / AutoFDO / CSSPGO (`-fprofile-sample-use`) | **Out of scope:** AX-091, requires perf/`llvm-profgen` and separate stale-profile rules. |
| Committing binary profiles without LLVM version compatibility checking | **Avoided:** profiles are generated on the same toolchain that consumes them in CI (`benchmarks/run.sh`), and the manifest records the exact IR the profile was generated from; an incompatible/corrupt `.profdata` is rejected by clang and named in Archx's error. |
| LLVM 22 compressed names in raw profiles by default | **Disabled for clang >= 22** with `-mllvm -enable-name-compression=false`: raw format v10 otherwise zlib-compresses the names section, which fails with `llvm-profdata` builds lacking zlib (e.g. rustup's LLVM tools). Older LLVM has no such toggle and does not compress names. |

## 2. CLI and profile layout

`--pgo=<off|generate|use>` (space form also accepted) is available on:

* `archx build` (project builds): `--pgo=generate` builds instrumented binaries; after training
  and merging, `--pgo=use` builds optimized binaries. The built-in `--profile pgo` is equivalent
  to `--pgo=use`; combining it with `--pgo=generate` or `--pgo=off` is rejected (`E0001`).
* single-file compiles (`archx <file> --pgo=generate|use`), which is how
  `benchmarks/run.sh` builds the `full_tour` editions.

Profiles are stored **per benchmark/target**:

```
<base>/pgo/<stem>/
    default_<module-hash>.profraw      # raw profile(s) written by the training run
    default.profdata                   # merged indexed profile (llvm-profdata merge)
    default.profdata.manifest          # Archx IR-hash freshness manifest (written at generate build)
```

For `archx build`, `<base>` is the project root and `<stem>` is the target binary stem (package
name for a single-target project, source stem when there are several targets). For single-file
compiles, `<base>` is the current working directory and `<stem>` is the source stem.

Environment overrides:

* `ARCHX_PGO_DIR=<dir>`: use `<dir>/<stem>/` instead of `<base>/pgo/<stem>/` (used by
  `benchmarks/run.sh` to store profiles under `ci/out/profiles/<benchmark>/`).
* `ARCHX_PGO_PROFILE=<file>`: use an explicit merged `.profdata` path (the freshness manifest is
  its sibling `<file>.manifest` if present). For `--pgo=use`, name lookup order is:
  `ARCHX_PGO_PROFILE`, `<dir>/<stem>/default.profdata`, `<dir>/<stem>.profdata`, then the legacy
  `<root>/pgo/default.profdata`.
* `ARCHX_PGO_RUNTIME=<archive>`: optional explicit compiler-rt profile runtime archive for
  toolchains whose clang wrapper does not ship/link `libclang_rt.profile` (see §4).
* `ARCHX_LLVM_PROFDATA=<tool>`: optional path used by Archx's missing-profile diagnostic to print
  the exact `llvm-profdata merge` command.

The pipeline is explicit:

```console
$ archx build --pgo=generate          # or: archx src.archx.lang --pgo=generate -o app
... run the instrumented binary once as the training workload ...
$ llvm-profdata merge -o pgo/<stem>/default.profdata pgo/<stem>/*.profraw
$ archx build --pgo=use               # or: archx src.archx.lang --pgo=use -o app
```

Generate builds clear stale `*.profraw` files in that benchmark's profile directory before
training, so an old module hash cannot silently pollute the next merge. The freshness manifest is
written only after the generate build succeeds.

### Stale-profile and cache safety

* **Freshness manifest:** `archx-pgo-manifest 1` / `format ir-pgo` plus one
  `module <16-hex-fnv1a64> <module-name>` line per lowered module (IR is deterministic under
  AX-012). `--pgo=use` verifies every current module's IR hash and that no extra modules remain
  from an older build; a mismatch fails with `E0003` telling the user to regenerate, retrain, merge,
  and rebuild.
* **Content-addressed object cache:** the `.archx-obj` suffix hash includes the PGO compile flags
  **and** the merged profile's FNV-1a-64 content fingerprint (plus size). Re-merging a changed
  profile at the same path selects a new cache slot instead of reusing stale objects. Non-PGO
  builds keep their existing cache paths byte-for-byte.
* **Error paths:** missing profile (`E0003`, lists checked paths, raw-profile count, exact merge
  command, and tool lookup), empty profile (`E0003`), corrupt profile (clang fails; Archx appends
  the profile path and hints at corruption/incompatible LLVM), malformed manifest (`E0003`), and
  missing profile runtime (`E0007` with `ARCHX_PGO_RUNTIME` guidance).

## 3. Implementation

* `src/pgo.rs` — mode parsing, per-benchmark path resolution, profile validation/content
  fingerprinting, IR-hash manifest read/write/verify, compile/link flag planning, runtime override,
  `llvm-profdata` discovery, and diagnostics. No external crates.
* `src/main.rs` — `--pgo` parsing on the single-file and `build`/`run` project paths; per-target
  plan resolution; manifest verification before compilation and manifest write after a successful
  build; clear hints on compile/link failures; library crates reject PGO explicitly.
* `src/toolchain.rs` — PGO flags/salt in the object-cache key; link-step runtime/profile arguments
  (`-fprofile-generate` for generate link steps, `-fprofile-use` for LTO links, optional
  `ARCHX_PGO_RUNTIME` archive) and failure hints.
* `benchmarks/run.sh` — runs the complete generate → training → `llvm-profdata merge` → use
  pipeline for `full_tour_speed` and `full_tour_pythonic`, stores per-benchmark profiles under
  `ci/out/profiles/<benchmark>/`, checks training and final stdout byte-for-byte against the
  baseline, records a PGO A/B table in `ci/out/pgo-ab.txt` (interleaved best/mean wall ms), and
  removes raw `.profraw` files before CI commits the merged profiles + manifests.
* `.github/workflows/ci.yml` — installs `llvm-profdata`/profile runtime when the runner lacks
  them, records their versions, runs `ARCHX_PGO_REQUIRE=1 bash benchmarks/run.sh`, verifies both
  per-benchmark profiles and manifests exist, and logs `ci/out/pgo-ab.txt`. `save-ci-records`
  already commits `ci/out/**`, so the profile is recorded with the CI run.

## 4. Toolchain probe evidence and local verification

Environment probe (this sandbox):

* `ARCHX_CC` is a **zig-bundled clang 22.1.8** (`x86_64-unknown-windows-gnu`) that does not ship
  compiler-rt's profile runtime: linking `-fprofile-generate` fails with
  `undefined symbol: __llvm_profile_runtime`. For local verification a compiler-rt `release/22.x`
  profile runtime archive was compiled into a temp directory with the same clang and supplied via
  `ARCHX_PGO_RUNTIME`. Without it, Archx fails the generate link with an explicit `E0007` message
  naming the runtime and `ARCHX_PGO_RUNTIME`; no fake success.
* `llvm-profdata` was **not on PATH**. `rustup`'s LLVM 23 tools reject clang 22 raw format v10
  (`raw profile version mismatch ... 10 ... expected 11`) and are built without zlib; Rust 1.98.0's
  `llvm-tools` ships LLVM 22.1.8 `llvm-profdata`, which matches the clang raw format and merges the
  uncompressed raw profiles produced with the name-compression toggle disabled. Archx's
  `find_llvm_profdata` checks `ARCHX_LLVM_PROFDATA`, PATH, clang siblings, common LLVM directories,
  and rustup toolchains (preferring the major matching clang) for diagnostics. CI installs distro
  `llvm`/compiler-rt.

### Tests run

* `cargo test --bin archx pgo` → 4/4 unit tests pass (mode parsing, path sanitisation, manifest
  sibling naming, IR hash stability/sensitivity).
* `cargo test --test cli pgo_ -- --nocapture` with `ARCHX_PGO_RUNTIME` and matching
  `llvm-profdata` → 4/4 integration tests pass:
  * unknown mode/conflicts/library rejection (`E0001`);
  * missing/empty/corrupt profile and malformed manifest error paths (`E0003`/`E0007`);
  * project `--pgo=generate` → training → merge → `--pgo=use` roundtrip with byte-identical
    stdout, manifest contents, raw-profile creation, and stale-source rejection (`E0003`);
  * single-file roundtrip with cwd-relative per-stem profile storage.
* `RUSTFLAGS="-D warnings" cargo check --all-targets` → clean (no warnings).
* `python tools/audit_proofs.py --archx target/debug/archx.exe` → `audit_proofs: OK`.

### Evidence that PGO is actually applied and output is byte-identical

Release `archx` (`v0.9.1`) with clang 22.1.8 on `full_tour`:

| Benchmark | Baseline binary | PGO binary | stdout | Profile summary (`llvm-profdata show`) |
|---|---:|---:|---|---|
| `full_tour_speed` | 251,904 B | 248,832 B | 134 B byte-identical (training + PGO) | IR instrumentation, 15 functions, 611 blocks, total count 6,377,539 |
| `full_tour_pythonic` | 268,800 B | 267,264 B | 134 B byte-identical (training + PGO) | IR instrumentation, 24 functions, 923 blocks, total count 5,836,849 |

The generate-time manifest contained one module entry per file (e.g.
`module efdf728ba6c2a2cd full_tour_speed`), and a source edit after profiling caused
`build --pgo=use` to fail with `stale PGO profile` before invoking clang.

### Performance measurement (honest local result)

This shared Windows sandbox is heavily loaded and its process-start overhead/CPU scheduling noise
is large relative to the ~16 ms CI `full_tour` runtime (wall-clock medians varied 2× between
batches). Measured with the release compiler and 80 interleaved baseline/PGO runs per binary:

* `full_tour_speed`: observed best-of-80 gains ranged **+2.87% to +7.20%** across two measurement
  sessions; median gain was **+3.75%** in one session and **+1.59%** in the other; mean gain
  **+3.26%** / **+1.01%**.
* `full_tour_pythonic`: best-of-80 gain **+1.90%**, median **−0.14%**, mean **−0.54%** in the
  same loaded conditions.
* Earlier repeated-workload probes (same tour workload looped in one process to amortise process
  startup) showed roughly **+2–3%** on both editions; a separate noisy session saw larger swings
  in both directions, so it is not evidence of a stable ≥5% win.

**Acceptance status:** byte-identical output and actual profile application are verified; a stable
**≥5% gain on `full_tour` could not be confirmed in this local environment** (the observed median
gain is ~1–4% with high variance, best run +7.2%). `benchmarks/run.sh` / CI now record the real
A/B measurement per run in `ci/out/pgo-ab.txt`, so the Linux CI result can confirm or refute the
threshold under its own toolchain.

## 5. Remaining limitations

* The local zig clang wrapper lacks compiler-rt's profile runtime; end-to-end generate builds
  locally require `ARCHX_PGO_RUNTIME` pointing at a compatible `libclang_rt.profile` archive. On
  stock LLVM/Clang toolchains the driver links it automatically.
* `ARCHX_CC` clang version and `llvm-profdata` version must agree on raw profile format; Archx
  surfaces clang/merge errors clearly but does not auto-convert raw profiles.
* There is no built-in `merge` subcommand: the merge is the explicit `llvm-profdata merge` step
  (the missing-profile error prints the exact command and checks for `llvm-profdata`).
* Legacy/external `.profdata` files without an Archx freshness manifest are accepted for
  compatibility; only profiles generated by Archx carry the hard stale-IR check.
* LTO+PGO paths are wired through `link_objects` but not exercised locally because the local zig
  wrapper's LTO link is already known to fail on libc math (AX-101).
* Cross-target profiles are keyed only by benchmark/target stem; use separate `ARCHX_PGO_DIR` or
  `ARCHX_PGO_PROFILE` paths when profiling different target triples.
* CSIR (`-fcs-profile-generate`), sample PGO/AutoFDO/CSSPGO (AX-091), and BOLT (AX-092) are not
  part of this pipeline.

## 6. Single-file roundtrip CI failure: root cause (2026-12-31)

`pgo_single_file_roundtrip` failed on Linux and macOS CI while the project-graph
roundtrip passed: `--pgo=generate` exited 0, but the profile directory never
appeared. Investigation with a temporary raw-clang shape probe (CI run
52912044278) exonerated the driver invocation: one-step, two-step, and
cc1-flagged one-step clang builds of the exact `.ll` Archx emits all wrote
`<dir>/default_%m.profraw` on Apple clang 17. The failing assertion was the
training-run spawn, not the profile read: the test built with a literal
`-o main_gen.exe` but executed `exe_path(dir, "main_gen")`, which has no
suffix on Unix, so the instrumented binary (written at the literal `-o` path)
was never run and no profile could exist. Windows passed only because
`exe_path` appends `.exe` there. The test now passes the `exe_path` value
itself as `-o` in both legs, and panics with the captured archx output plus a
temp-tree listing if the binary or profile directory is missing. The
one-step single-file clang shape is retained unchanged (see
`pgo_single_file_one_step_ax090` in `docs/Research.json`); stale-profile
rejection and the project-graph pipeline are untouched. Verified green on
Linux and macOS in CI run 52912931713 (all AX-090 CLI tests `ok`).
