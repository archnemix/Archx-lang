# AX-101: Project Commands and Build Profiles

This note records the design, the alternatives considered (including the unsafe ones rejected
before implementation), the toolchain probe evidence, and the remaining limitations of the
`archx build` / `run` / `test` / `clean` command set.

## 1. Starting point

Before AX-101 the CLI had:

* `archx <file> [options]` and `archx <file> --run` (single-file compile/run, also module graph).
* `archx run <module>` (AX-067): source path or dotted/plain module name, `__name__ == "__main__"`.
* `archx build [--manifest-path] [--profile] [-O] [--lto] [--offline] [--target] [--sysroot]`:
  project build for `archx.toml`, default profile `dev`, only manifest `[profile.<name>] opt = ...`
  overrides, outputs `target/<profile>/` plus `.axi` files and a shared `.archx-obj/` cache.
* No `test`, no `clean`, and profile names were limited to manifest-defined `opt` tables.

The target was to keep every existing form and test green while adding the four project commands
and the built-in profiles `debug|release|hardened|pgo|bolt`.

## 2. Alternatives considered and rejected first (safety > speed > flexibility)

### Clean / destructive operations

| Alternative | Why rejected |
|---|---|
| `clean` accepting an arbitrary path, or deleting `target` from the caller's cwd without a manifest | Could delete outside the project; clean now requires `archx.toml`, canonicalizes the project root, and only ever joins the fixed names `target` / `.archx-obj` inside it. |
| Following `target` or `.archx-obj` symlinks (e.g. `remove_dir_all` on a resolved symlink) | A symlink in a project could point at user files (or outside the project). Symlinks are unlinked themselves and never traversed; symlinked directories are skipped while searching for caches. |
| Deleting any file found at `target` / `.archx-obj` | A non-directory file at an artifact path may be user data; clean refuses it instead of deleting it. |
| Clearing the whole project tree or vendored package files | `clean` removes only `target/` and `.archx-obj/` cache directories; sources, manifests, `archx.lock`, and `vendor/` files stay. |
| Adding `--all` / `--force` escape hatches in v1 | Unnecessary attack surface for this work order; `--profile` already restricts to one artifact directory. |

### Profile flag mappings

| Alternative | Why rejected |
|---|---|
| `release` = `-O3`, `-Ofast`, `-ffast-math`, `-march=native` | `-ffast-math`/`-Ofast` break IEEE/CPython-identical float semantics; `-march=native` breaks reproducibility/portability; `-O3` was already measured as a noisy <2% win over `-O2` with more code. Release stays `-O2`; `-O3`/LTO remain explicit flags. |
| Enabling LTO in `release` by default | Requires `lld`/`lld-link`; fails on toolchains without it (including the local zig wrapper's link step). LTO stays `--lto=thin|full` opt-in. |
| Passing hardening flags unconditionally on every target | Probed: `-fcf-protection=full` is a hard error on `aarch64-linux` and `arm64-macos`; `-fstack-clash-protection` is reported unused by the zig-wrapped Windows/macOS clang. Hardened flags are selected per target (x86 CET only where supported; ELF stack-clash/PIE/RELRO on Linux only). |
| Hardened with `-fno-stack-protector`, `-fvisibility=hidden` globally, or disabling bounds/overflow checks | Safety regressions; Archx already hides internals under LTO/libraries, and public symbols must stay visible. No check bypass is exposed by any profile. |
| UBSan hardened build without trap mode | Would require linking a sanitizer runtime and platform runtimes; `-fsanitize=undefined -fsanitize-trap=undefined` gives runtime-free trap checks and linked/ran cleanly on the local clang for the 20-module and example programs. |
| `pgo` silently building without profile data | A "pgo" binary that was not profile-guided is misleading. `pgo` requires `pgo/default.profdata` (or `ARCHX_PGO_PROFILE`); missing data is a clear `E0003` error instead of a silent fallback. |
| `bolt` silently skipping when unsupported | BOLT is a Linux x86-64 ELF post-link optimizer requiring `llvm-bolt` and `.fdata`; other hosts/targets fail with an explicit `E0001`/`E0007` error, never a fake "bolt" build. ICF is never enabled. |
| Invoking `llvm-bolt` or `llvm-profdata` through a shell string | Command injection/quoting risk. External tools are found by path (`ARCHX_BOLT`/PATH) and invoked with an argument vector, no shell; BOLT writes to a temporary sibling and renames only on success. |

### Run / target selection / argument forwarding

| Alternative | Why rejected |
|---|---|
| Replacing `archx run <module>` with project-only `run` | Would break AX-067 and existing tests (`archx run pkg.tools`, `archx run app.archx.lang`). Module/source runs remain the fallback when no project target matches. |
| Requiring `--bin` for every project, even single-target | Poor UX and unnecessary for the 20-module test; a single target uses its package binary, a multi-target project defaults to a unique `main` target, otherwise `--bin` or an explicit target/source selector is required with a clear `E0001`. |
| Treating all extra `run` words as program arguments | Ambiguous with module paths/targets and flags; `--` is the explicit boundary (`archx run ... -- args`), matching cargo-style conventions. `--` without `--run`/`run` is rejected. |
| Executing cross-compiled binaries in `run`/`test` | Cannot run a foreign target binary on the host; rejected with a clear error, before compilation. |
| Passing program arguments through a shell | Same injection/quoting issue; arguments are passed as separate `Command::args` entries. |

### Test discovery and cache behavior

| Alternative | Why rejected |
|---|---|
| Waiting for AX-106 (`test fn`, `assert` runner) | AX-106 is a separate backlog item. `archx test` v1 discovers test **programs** (exit 0 = pass), while keeping the command shape ready for AX-106. |
| Requiring tests always | A 20-module project may have no test directory; `cargo test`-style empty test sets report `0 passed; 0 failed` and exit 0. |
| Failing on a test binary's non-zero exit while skipping later tests | All tests run; failures are summarized with exit code/stdout/stderr and the command exits 1. Compilation errors are fatal and reported with normal diagnostics. |
| Sharing profile objects in the default cache path | Hardened/debug/PGO compile flags change object bytes. The extra compile flag list is hashed into a `-p<hash>` component of `.archx-obj/<module>/<opt+...>`; the empty flag list keeps the old `O2`/`O2-lto-thin` paths so existing cache-layout tests stay green. |
| Treating auto-discovered library helpers as standalone binaries | A 20-module project with `[package] name` and no `targets` discovered all 20 sources and failed with E0502 on module files lacking `main`. Auto-discovered candidates without an entry are pruned; explicit `targets` are never filtered. |

## 3. Toolchain probe evidence

Probes were run with the local `clang 22.1.8` zig wrapper (`ARCHX_CC`) using a small C compile/link
and cross-target `-c` checks:

* Host compile accepted: `-O0/-O2/-O3`, `-g`, `-fstack-protector-strong`,
  `-fstack-clash-protection` (zig warns unused), `-fcf-protection=full`, `-fPIE`,
  `-fsanitize=undefined`, `-fsanitize-trap=undefined`, `-fprofile-instr-generate`, `-flto=thin`.
* Host link accepted: `-fstack-protector-strong`, `-fcf-protection=full`,
  `-fstack-protector-strong -fstack-clash-protection -fcf-protection=full`,
  `-fsanitize=undefined -fsanitize-trap=undefined`, `-fPIE -pie`, `-Wl,-z,relro,-z,now`.
* Host link failures observed (and therefore not made default): `-fprofile-instr-generate`
  (missing `__llvm_profile_runtime` with the zig wrapper), `-flto=thin` (missing libc math symbols
  in zigc), `-Wl,-q` (unsupported linker arg).
* Cross compile: `aarch64-linux` and `arm64-macos` reject `-fcf-protection=full`; all Linux/macOS
  targets accept stack-protector, stack-clash, PIE, `-fprofile-instr-generate`, UBSan and trap mode.
  `-fstack-clash-protection` produces an unused-argument warning on Windows/macOS zig wrappers.
* Profile outputs on the 20-module project: `dev`, `debug`, `release`, `hardened` all compiled,
  ran, and produced identical stdout; `build --profile debug|release|hardened` went to
  `target/<profile>/`; `pgo` failed clearly with missing `pgo/default.profdata`; `bolt` failed
  clearly as unsupported on Windows; unknown `bogus` profile returned `E0001`.

## 4. Implemented behavior summary

* **Profiles** (`src/toolchain.rs`, `src/main.rs`): built-ins `debug` (`-O0 -g`), `release` (`-O2`),
  `hardened` (target-validated stack protector + UBSan trap + x86 CET + Linux ELF stack-clash/PIE/
  RELRO), `pgo` (`-O2 -fprofile-instr-use=<profdata>`; needs data), `bolt` (`-O2 -Wl,--emit-relocs`
  + post-link `llvm-bolt`; Linux x86-64 only). Legacy default remains `dev` (`[package] opt` or
  `-O2`, no extra flags). Manifest `[profile.<name>] opt` and CLI `-O` still override.
* **`build`**: same manifest/target/`.axi` behavior, now with profile flags reaching every clang
  compile/link path (single-file, graph objects, LTO, libraries) and profile cache separation.
* **`run`**: no positional -> project binary (single target, or unique `main` default, else
  `--bin`/selector error); `--bin <name>`, `--profile`, `--manifest-path`, `--offline`, `--target`,
  `--sysroot`, `-O`, `--lto`, and `-- [program args...]`. Existing `run <module>` and `<file>
  --run` forms keep working, including in a project directory.
* **`test`**: discovers tests under `tests/` (recursive, sorted) or fallback `test`/`test_*`/`*_test`
  sources at root/`src/`; compiles each into `target/<profile>/tests/`, adds project root and
  `src/` as module search roots, runs with project root cwd, supports one positional path filter,
  reports every failure, and exits 1 on any failure (0 for an empty set).
* **`clean`**: requires `archx.toml`; removes `target/` and `.archx-obj/` directories only; with
  `--profile <name>` removes only `target/<name>/`; rejects unknown/traversal profile names,
  refuses non-directory artifact files, unlinks symlinks rather than following them, and skips
  symlinked directories while searching.
* **Auto-discovery**: manifest sources are still discovered under `src/`; library-only candidates
  without an entry are pruned only for auto-discovered lists, so a 20-module project without an
  explicit `targets` key builds and runs too.
* **Docs/help**: `--help`, per-command `--help`, and `docs/USAGE.md` updated.

## 5. Acceptance and verification

* Generated 20-module project (`src/main.archx.lang` importing 19 helper modules, `tests/` with a
  passing and a deliberately failing test):
  * `archx build` -> exit 0, `target/dev/app20.exe`, output `sum=190`.
  * `archx test` with failing test -> exit 1, reports passing/failing tests and exit code; after
    removing the failing test -> exit 0, `1 passed`.
  * `archx run` -> exit 0, `sum=190`; with `-- --flag two` -> program sees `argc=3`,
    `arg(1)=--flag`, `arg(2)=two`; also tested `--bin`, module/source run, and single-file `--run`
    forwarding.
  * Auto-discovery variant (`[package] name = "auto20"`, no `targets` key, 20 modules) also builds,
    runs (`sum=190`), and tests (`0 passed; 0 failed`) with exit 0.
  * Debug/release/hardened builds of three example programs compile, run, and match stdout.
* Safety probes: clean with a Windows junction `target` pointing at an outside directory removed
  only the link and left the outside victim file intact; clean with a file named `target` refused
  (`E0003`) and kept the file; `clean --profile ../src` rejected (`E0001`) and sources remained;
  clean after profile-specific build left other profiles intact, and full clean removed `target/`
  and all `.archx-obj/` caches.
* Regression suites run: `cargo test --bin archx` (119 passed), `entrypoint` (11 passed),
  `package` (10 passed), `libraries` (6 passed), `targets` (4 passed), `cli` build subset
  (12 passed, 1 pre-existing zig-LTO link failure in `build_accepts_an_lto_mode_for_every_target`),
  `cli sys_argv` (1 passed), plus Rust build with `-D warnings` clean.

## 6. Remaining limitations

* **PGO workflow**: `pgo` consumes existing `.profdata`; the full instrument -> train ->
  `llvm-profdata merge` -> use pipeline is AX-090, and the profile file content is not part of the
  object cache salt beyond its path/flag (changing profile contents at the same path should be
  accompanied by a clean or AX-090 stale-profile handling).
* **BOLT**: implemented behind explicit Linux x86-64 + `llvm-bolt` + `.fdata` checks, but cannot be
  exercised on this Windows host; flag compatibility depends on the installed LLVM tool version.
  BOLT profile generation/training remains AX-092.
* **Debug info**: `debug` passes `-g`, but DWARF line/variable metadata comes with AX-105; current
  IR carries no `!dbg` metadata.
* **Test framework**: program-level tests only (exit code 0 = pass); `test fn`, `assert` discovery,
  per-function reporting, and coverage await AX-106. Cross-compiled tests cannot run and are
  rejected.
* **Manifest profiles**: custom `[profile.<name>]` tables still only accept `opt`; built-in extra
  flags are not manifest-configurable. `dev` remains the default for backward compatibility;
  explicit `--profile debug` selects `target/debug` with `-O0 -g`.
* **Hardened cross-target verification**: flag selection is target-aware and cross-compiles were
  probed per flag, but full hardened cross-linked binaries were not run on foreign OSes.
