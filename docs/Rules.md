<!-- Standing engineering, repository-structure, testing, and CI rules for every agent and contributor working on Archx. -->

# Project Engineering Rules

Every engineer and AI agent working on Archx must read `docs/Rules.md` before planning or modifying code and follow every rule below.

---

## 1. Repository Structure & File Hygiene

1. **Senior Rust engineering standard**: Write idiomatic, modular, warning-free Rust with zero unnecessary external dependencies and zero comment bloat ("AI slop"). Comment *why* non-obvious invariants hold, not *what* obvious lines do.
2. **Single-responsibility files of manageable size**:
   - Every file must contain *only* the code belonging to its single clear responsibility.
   - No monolithic multi-thousand-line files: split subsystems cleanly into focused submodules (~150–1,100 lines each) so adding or modifying a feature touches only its owning module.
3. **Top-of-file purpose comment**:
   - Every source, script, config, and doc file must start with a concise 1–3 line comment stating its exact purpose.
4. **Clean, separated folders with per-folder `README.md`**:
   - Every directory must hold only files belonging to that directory's responsibility — no stray scratch artifacts.
   - Every directory must contain a concise `README.md` describing what lives inside it.

---

## 2. Required Project & Engineering Documents (`docs/` & `internals/`)

Keep these documents synchronized with the codebase after each milestone or structural change:

| File | Responsibility |
|---|---|
| `docs/Rules.md` | This standing ruleset; read before every change. |
| `docs/USAGE.md` | User-facing guide to everything built so far and how to use it. |
| `docs/Roadmap.md` | Ordered implementation roadmap; each step must be 100% complete and tested before starting the next. |
| `docs/Architecture.md` | Overall product plan, compiler pipeline, data layouts, and design boundaries. |
| `docs/Thinking.md` | Engineering decision & problem-solving log (why choices were made, bugs encountered, root causes, and exact fixes). Updated after every round of work. |
| `docs/Changelog.md` | Concise version-by-version record of added/changed/fixed features. |
| `docs/Change.md` | Log of new user requests/ideas and how they update `Roadmap.md`. |
| `docs/Technical.md` | Technical breakdown of stack, modules, inputs, outputs, and invariants. |
| `docs/Logic.md` | End-to-end call-chain and control-flow map so bugs can be traced immediately. |
| `docs/IMPLEMENTATION_STATUS.md` | Canonical claims-vs-reality register: implemented / partial / not-implemented (exact behaviour), version truth. Update it whenever a feature lands or a gap closes. (Replaced `docs/Files_Info.json` on 2026-12-31: the hand-maintained index had drifted to 64 of 526 files with dead entries; `git ls-files` is the file index.) |
| `docs/Research.json` | Keyed summary + URLs of external technical research and library/LLVM references. |
| `docs/Workaround.md` | Documented workarounds for sandbox/network/CI constraints. |
| `docs/Secrets.md` | Exact names and descriptions of any required GitHub repository secrets. |
| `internals/skills/*.md` | Non-public engineering playbooks/skills for recurring compiler tasks. |

---

## 3. Sequential Completion & Zero Assumptions

1. **Finish and verify before advancing**: Never start a new feature while an existing feature is partial or has failing tests/leaks.
2. **Verify APIs & versions before coding**: Check current Rust/LLVM behavior before writing code and record external findings in `docs/Research.json`.
3. **Comparative implementation research (mandatory for every backlog item)**: Before implementing any feature, research how the same thing is done in the three reference languages — **Rust**, **C**, and **Python** (and, where relevant, Cython/Mojo) — enumerate every viable implementation strategy, evaluate each against the semantics of **latest raw LLVM IR** (poison/UB rules, `getelementptr inbounds`, `!range`, overflow intrinsics, vectorizer behavior), and then choose the approach that is **safe first, best second**: a faster approach that can turn a violated assumption into silent UB loses to a defined-behavior approach. Record the comparison, the options considered, and the chosen design (with reasons) in `docs/Research.json` and `docs/Thinking.md` *before* writing the implementation.
4. **Never guess**: If a requirement is genuinely ambiguous, ask; if a performance claim is empirical, benchmark it head-to-head in CI (`benchmarks/run.sh`) and verify the `-O2` LLVM IR (`ci/out/*.opt.ll`).

---

## 4. Testing & Cross-Platform Compatibility

1. **Focused, high-signal tests**:
   - **Unit tests (`src/**/tests.rs` / `#[cfg(test)]`)**: Validate individual module behavior (lexer tokens/indentation, parser AST/errors, codegen IR invariants).
   - **Integration tests (`tests/cli.rs`)**: Validate end-to-end multi-module compilation, execution, diagnostics, and runtime panic safety whenever integrated components change.
2. **Three-OS CI verification**:
   - Run tests across **Linux (`ubuntu-latest`), macOS (`macos-latest`), and Windows (`windows-latest`)**.
   - Keep concurrent GitHub Actions runners **at or below 5** at all times.
3. **Repo-committed CI logs & versioned test history**:
   - Because sandbox environments cannot download external GitHub Actions artifact zips or private log streams directly, CI commits logs (`ci/logs/`), IR/benchmark outputs (`ci/out/`), and versioned per-OS test results (`ci/test-history/v<VERSION>/`) directly into the repository.
   - Retain at most the **last 2 versions plus the current version** inside `ci/test-history/` so the repo stays lean.

---

## 5. Agent Working Rules (mandatory for every AI/human contributor)

Added 2026-12-31 after the repo audit (`docs/REPO_AUDIT.md`). These force clean, tested code
and search-before-coding. The repo owner adds project-specific rules to §5.8 as they arise —
agents must follow additions from the day they land.

### 5.1 Search before coding (no exceptions)

Before writing or changing code, search the repo for the thing you are about to touch:
`grep` the relevant idents, read the owning module + its `README.md`, and check
`docs/IMPLEMENTATION_STATUS.md`, `docs/backlog/status.json`, `docs/LIMITATIONS.md`, and the
latest `ci/logs/` before assuming anything is missing, broken, or already done. For external
APIs (Rust, LLVM IR, clang flags), verify current behaviour from primary docs/source first
and record findings in `docs/Research.json` (see §3.3 comparative-research rule).

### 5.2 Claims are not evidence

Never mark a feature done, green, or fast from memory or from a doc's prose. Every claim in
`README.md`, `docs/USAGE.md`, `docs/Changelog.md`, and `docs/IMPLEMENTATION_STATUS.md` must
trace to (a) code, (b) a named test, and (c) where performance/portability is claimed, a CI
record in `ci/logs/`/`ci/out/` or a head-to-head benchmark. Anything not implemented must be
recorded in `docs/IMPLEMENTATION_STATUS.md` §3/§4 with its **exact** current behaviour
(what happens today instead — error code, trap, or differing output), never just "TODO".

### 5.3 Clean, tested code only

Zero external Rust crates unless the owner approves; warning-free and clippy-clean
(`-D warnings`); single-responsibility files; top-of-file purpose comment (§1.3). Every
behaviour change ships with tests in the owning suite (`src/**/tests`, `tests/cli.rs`, or a
conformance probe). A new conformance gap needs a probe with a coded xfail reason — an
undocumented divergence is a failing build, by design.

### 5.4 Generated docs are generated, never hand-edited

`docs/LIMITATIONS.md`, `docs/V1_Tracker.md`, `docs/ERROR_CODES.md`, `docs/DIALECTS.md`, the
README benchmark table, and `tests/conformance/conformance.md` are rendered by `tools/gen_*.py`
/ `tools/sync_readme_benchmarks.py`. Regenerate (`make check` lists the gates) instead of
editing them; CI `--check` fails on drift.

### 5.5 No dumps in the repo

No temp files, scratch outputs, compiled binaries, or encoded binary blobs in the tree
(AX-005 binary scan enforces this). CI-recorded text outputs belong in their own directories
(`ci/logs/`, `ci/out/`, `ci/test-history/` — see `docs/Workaround.md`); everything else is
deleted or gitignored. If a file has no owner, no references, and no test, it gets removed
and the removal is recorded in `docs/REPO_AUDIT.md` or the changelog.

### 5.6 Sandbox vs CI (the workaround is policy)

Follow `docs/Workaround.md`: small work locally; heavy/RAM-bound work on GitHub Actions;
**≤5 concurrent runners total**; trigger runs by touching `ci/trigger` (or the workflow's own
trigger file); all needed outputs committed back into the repo — never artifact-only.
Secrets: names only, in `docs/Secrets.md`; values live in GitHub Settings, never in the tree.

### 5.7 Commit and push, always

Local-only work is invisible to the owner. Every completed change is committed and pushed to
the session branch (`git push origin <branch>`), and the final message states the commit,
what was tested, and the CI run id or where its logs landed in `ci/`.

### 5.8 Owner additions (append dated rules here; never silently drop one)

- 2026-12-31: Repository commit+push is mandatory after every change (owner has remote-only
  access). No temp dumps in the repo unless absolutely needed and justified in the commit.
- 2026-12-31 (multi-agent method, full text in `docs/MULTI_AGENT_WORKFLOW.md`, prompts in
  `docs/BUILDER_PROMPTS.md`): five builder agents on own branches branched from the integrator
  tip (never `main`), each using **exactly one** GitHub Action (the existing CI via
  `ci/trigger`); the integrator agent fixes broken things, optimises start-to-end, and
  integrates builder branches after independent re-testing. For every feature/refinement:
  **(1)** research *all* ways LLVM provides for it — never just the default; **(2)** rule out
  anything unsafe first (both dialects); **(3)** then by dialect priority — native:
  Safety > Speed > Flexibility (flexibility welcome, never at speed's cost); compat:
  Safety > Flexibility > Speed (flexibility-led, but still speedy — Python is flexible but
  slow, compat must be both); **(4)** one language, two dialects, minimal syntax divergence
  (a future AI dialect is later, not now); **(5)** test the candidate ways and choose by
  evidence — sandbox if it can run them, GitHub Actions if it cannot or is faster, sandbox
  if test times are equal. Builders copy these instructions verbatim (prompts embed them).
