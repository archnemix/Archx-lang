<!-- Documented workarounds for sandbox environment restrictions and GitHub Actions log/output retrieval. -->
<!-- Canonical policy saved from the repo owner (2026-12-31). Read this before any heavy
     build/test/benchmark work or before adding a GitHub Actions workflow. -->

# Sandbox & CI Workarounds

## 0. GitHub Actions workaround — canonical rules (owner policy, 2026-12-31)

> **Why this exists:** the agent sandbox has highly restrictive outbound internet and a
> limited-permission token — it cannot reliably use GitHub Actions directly, stream or
> download Actions logs, or fetch workflow artifacts. Heavy work therefore runs on
> GitHub-hosted runners and its results are read back **from the repository itself**.

### Rule 1 — Every output lives in the repo, never only in artifacts

- Every log, download, generated file, and any other result needed afterwards is saved
  **directly into the repository** (committed by the workflow, e.g. `ci/logs/`, `ci/out/`,
  `ci/test-history/`). **Do not rely on GitHub Actions artifacts** — the sandbox cannot
  access them, so an artifact-only result is effectively lost.
- Logs included: tee/redirect step output to a file in the repo (e.g. `2>&1 | tee ci/logs/<step>.log`),
  even on failure (`if: always()` collection), so a red run is still diagnosable from the repo.
- Artifacts may still be used *inside* a workflow to pass files runner→runner
  (upload in one job, download in the consolidation job) — but the final, agent-visible
  copy **must** land in the repo via a `save-*` job with `permissions: contents: write`.
- After a run, the agent does `git pull --rebase origin <branch>` and reads the committed
  logs/outputs directly from the working tree.

### Rule 2 — Trigger by modifying a file

- Set the workflow's `on.push.paths` (or equivalent) to include a trigger file, so a run
  is started deliberately by modifying that file and pushing.
- Existing trigger: touching **`ci/trigger`** (listed in `.github/workflows/ci.yml` paths)
  forces a CI run even when no source paths changed. Bump its contents (e.g. a new number)
  to re-run. A dedicated workflow gets its own trigger file in its own directory (Rule 3).

### Rule 3 — Clean, optimised, readable inputs/outputs, each in its own directory

- A workflow's inputs (trigger/config) and outputs (logs, results, generated files) stay
  clean, optimised (don't commit huge/binary junk — see AX-005 binary scan), and readable,
  each in **its own directory** (e.g. `ci/logs/`, `ci/out/`, `ci/test-history/v<VERSION>/`
  for CI; a new workflow gets its own `<area>/logs|out/` directory, not a shared dump).
- Each output directory carries a short `README.md` saying what lives there and who writes it.

### Rule 4 — Balance local sandbox vs GitHub Actions by size

- GitHub-hosted runners give roughly **4 cores / 16 GB RAM**; the agent sandbox has
  **2 vCPU / ~2–4 GB RAM** (measured 2026-12-31: 2 vCPU, 3.8 GiB, and no local
  `cargo`/`clang` at all).
- **Small / light work → local sandbox** (reading, editing, Python scripts, tiny checks).
- **RAM-heavy, compute-heavy, slow, or locally-impossible work → GitHub Actions**
  (full `cargo` builds/tests, clang sanitizer matrices, benchmarks, cross-OS runs).
- Keep it balanced; don't pay runner time for what the sandbox does fine, and don't
  attempt locally what will OOM/time out.

### Rule 5 — Hard cap: at most 5 concurrent runners

- At any moment, **≤ 5 runners** may run in total — whether that is 1 workflow × a
  5-way matrix, 5 workflows × 1 runner each, or any mix. Matrix expansions and
  parallel jobs all count.
- To stay under the cap: use `strategy.max-parallel`, `needs:` chains, or
  `concurrency:` groups to serialise the overflow instead of expanding parallelism.
  (`ci.yml` already budgets this way, e.g. the conformance matrix runs `max-parallel: 1`.)

### Rule 6 — Secrets: names in the repo, values only in GitHub Settings

- If a test needs a website/API key the sandbox cannot reach: the owner sets the secret
  in **GitHub repo Settings → Secrets**, and only its **name** is saved in the repo —
  in [`docs/Secrets.md`](Secrets.md) (name, purpose, required-by, status) — never the value.
- The workflow then uses it as `env: NAME: ${{ secrets.NAME }}`. Secret values are never
  committed, logged, or echoed. Currently zero custom secrets are required.

### Checklist for any new/changed workflow

1. `on.push.paths` includes its trigger file; `workflow_dispatch` kept for manual runs.
2. `permissions: contents: write` only where the save-back job needs it.
3. Every step's output tee'd to `<area>/logs/*.log`; results written under `<area>/out/`.
4. A final `if: always()` save job commits logs/outputs back into the repo (no artifact-only results).
5. Concurrent runners (jobs × matrix, across all simultaneously-triggered workflows) ≤ 5.
6. Any secret referenced by name is registered in `docs/Secrets.md` (name only).

## 1. GitHub Actions Repo-Committed Logs & Outputs Workaround (as implemented in `ci.yml`)

- **Constraint**: Coding agent sandboxes have restricted outbound network access (`github.com`, `api.github.com`, `crates/pypi/npm`) and cannot stream Azure Blob logs (`gh run view --log-failed` fails with `EOF` against `results-receiver.actions.githubusercontent.com`) or lack local `clang` / `cargo` installations.
- **Workaround (`.github/workflows/ci.yml`)**:
  1. CI runs `build-and-test` (`ubuntu-24.04`), `cross-targets`, `sanitizers-arm64` (`ubuntu-24.04-arm`), and `cross-platform-test` (`macos-14`, `windows-2022` matrix), plus a `max-parallel: 1` CPython-conformance matrix — budgeted to stay within the **≤ 5 concurrent runner** cap (Rule 5).
  2. A final `save-ci-records` job (`if: always()`, `permissions: contents: write`) collects outputs from all runners and commits them directly back into the branch under:
     - `ci/logs/` — latest build, test, toolchain, example, ASan+LSan, and benchmark logs.
     - `ci/out/` — generated `.ll`, `-O2` `.opt.ll` IR dumps, example outputs, and `benchmarks.txt`.
     - `ci/test-history/v<VERSION>/` — `linux-test.log`, `macos-test.log`, and `windows-test.log` (automatically pruned to retain at most the **3 latest versions**: previous 2 + current).
  3. After watching a run (`gh run watch <RUN_ID>`), run `git pull --rebase origin <branch>` and inspect `ci/logs/*`, `ci/out/*`, and `ci/test-history/*` directly with `read_file`.
  4. Touching `ci/trigger` forces a CI run even when no source paths changed.
- **Status**: implemented and in use (see `ci/logs/`, `ci/out/`, `ci/test-history/` committed by CI).

## 2. Windows MSVC Raw LLVM IR `@printf` Linking

- **Constraint**: On Windows (`x86_64-pc-windows-msvc`), Microsoft's UCRT defines `printf` as an inline C header wrapper around `__stdio_common_vfprintf`, so passing raw `.ll` calling `@printf` directly to `clang` fails with `unresolved external symbol printf` unless `legacy_stdio_definitions.lib` is linked.
- **Workaround (`src/main.rs`)**: When `cfg!(windows)` and `clang --version` reports a `windows-msvc` target, `archx` automatically appends `-llegacy_stdio_definitions` to the `clang` invocation and checks `C:\Program Files\LLVM\bin\clang.exe` if `clang` is not yet on `PATH`.
