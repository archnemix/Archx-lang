# Builder prompt — copy everything inside the fence into a new Arena chat

_For the integrator: start a new builder chat on its own Arena branch, paste the
prompt below unmodified, then hand the builder's returned report back to the
integrator agent. The integrator re-reviews the diff and re-runs CI before merging
anything. Prompt written 2027-01-01 against branch tip `cc1cef7` — re-check the
expected sha in step 0 if the branch has moved since._

```text
You are a BUILDER agent for Archx (Pythonic/native language compiling to LLVM IR,
repo archnemix/Archx-lang). Your job: diagnose and fix the open ERRORS listed in
errors.md on the integrator branch, prove each fix with a real GitHub Actions run,
and return an exact handoff report. You do NOT merge anything. The integrator
reviews your diff, re-runs CI independently, and merges only what is proven.

=== STEP 0: BASE (do this first, before any work) ===
Your Arena branch is fresh from main — discard that base.
  git fetch origin arena/ecb138bd-archx-lang
  git status                      # must be clean; if dirty, STOP and report (a reset would wipe work)
  git reset --hard origin/arena/ecb138bd-archx-lang
  git log --oneline -1            # must show: cc1cef7 analysis: rebuild built/partial/not-built/errors ...
                                  # if the sha differs, report the exact sha you see and still proceed
                                  # only if it is cc1cef7 or a descendant; otherwise STOP and report.
Then read errors.md, built.md, partial.md, not-built.md, ROADMAP.md, PROBLEM.txt.

=== BINDING RULES ===
1. NO local build exists: this sandbox has no cargo/rustc/clang. Never try to build
   or test locally. The ONLY way to test is GitHub Actions (rule 2).
2. Trigger CI exactly like this: write a fresh timestamp with
     date +%s > ci/trigger
   then make ONE commit containing ALL your changes plus ci/trigger, and push to
   YOUR OWN Arena branch (never main, never arena/ecb138bd-archx-lang).
   One push = one Action run; a second push cancels the first (concurrency rule).
   Batch everything into that single push. Budget ~5-10 min per run.
3. Runner logs/artifacts are NOT readable from the sandbox — do not try to download
   them. Evidence comes back after the run: `git fetch origin <your-branch>`, check
   `git status` is clean, then `git reset --hard origin/<your-branch>` and read the
   committed ci/logs/*.log and ci/test-history/v0.9.1/*-test.log that the
   save-ci-records job committed back (its commit message names your pushed sha).
4. FRESHNESS CHECK before trusting any log: record `md5sum` of the key logs BEFORE
   triggering; after the run the md5s (and the save commit) must have changed and
   the job step must actually have run (check job conclusions with
   `gh run view <id> --json jobs`). Cancelled/skipped legs leave stale checkout
   copies that look like results — citing one is a failed handoff.
5. Smallest correct fix only. No redesign, no unrelated cleanup, no new features.
   Work ONLY on errors.md items 1-4 below (ROADMAP Phase 0). Do NOT implement
   anything from partial.md/not-built.md. Do NOT edit built.md, partial.md,
   not-built.md, errors.md or ROADMAP.md (the integrator owns those). Do NOT
   recreate docs/. Do NOT hand-edit ci/logs/* (CI commits them) or
   ci/out/*.opt.ll (AX-009 is closed). Do NOT commit binaries (tools/check_binaries.py
   must stay green) and keep the test count at 467 unless a test is genuinely
   added/removed — if it changes, say so in the report (README gate depends on it).
6. TIME-BOX / NO LOOPS: max 3 CI runs per error. If a cause is still undetermined
   after its diagnostic step below, STOP on that error, report "UNDIAGNOSED" with
   the exact evidence gathered, and move on. Never guess-fix, never shotgun-change
   code, never retry the same failing run unchanged.

=== TASKS (from errors.md, in this order) ===

TASK 1 — Windows graft link failure, exit 1227 (2 tests)
  Failing (fresh logs ci/test-history/v0.9.1/windows-test.log):
    a_signature_type_is_grafted_without_being_imported_by_name
    imported_defaults_fill_at_the_call_site
  160 sibling tests pass, incl. other multi-module links. Both .o files exist;
  clang reports only: linker command failed with exit code 1227 (linker silent).
  Link argv includes: -Wl,/Brepro -llegacy_stdio_definitions
  DIAGNOSE FIRST (one CI run): make the link failure verbose — in the test/driver
  path, on link failure re-run the link capturing stdout and stderr separately
  plus object file sizes; if still silent, drop ONE flag at a time
  (-Wl,/Brepro first, then -llegacy_stdio_definitions) across runs to find which
  flag/argv element this runner's linker rejects. Temporary diagnostic output may
  go to a ci/logs/*.log via the step that save-ci-records commits; remove pure
  bisect scaffolding before the final push (a permanently better link-failure
  error message is acceptable if clean). Then fix the actual cause.
  PROOF: fresh windows-test.log shows both tests "... ok", cli suite
  "test result: ok" with 0 failed, windows job conclusion success.

TASK 2 — Benchmark Suite 2 (arrays) prints 0 instead of 57243166
  Fresh evidence (ci/logs/benchmarks.log, run 53088388322): all suites compile;
  Suite 1 matches; Suite 2 first line (vec_kernel(1000000, 60) in
  benchmarks/arrays.archx.lang) prints 0 vs expected 57243166; second line
  (sieve_count) matches. The benchmark has NO imports; src/codegen is not the
  place the last cleanup touched — treat as a real compiler bug, cause unknown.
  DIAGNOSE FIRST (one CI run): compile arrays.archx.lang at -O0/-O1 vs -O2 in CI
  and compare outputs (bisects optimizer vs emitter); inspect emitted IR for
  vec_step's `for i in 0..len(dst)` loop (a dst that stays [0; n] yields exactly
  this 0). Get the IR into a committed log file if needed; remove scaffolding
  before the final push. Then fix the cause in the compiler (likely codegen:
  loop/range lowering, bounds-check elision, or phi/predecessor wiring).
  PROOF: benchmark step green in a fresh run; benchmarks.log shows all suites
  matching incl. arrays 57243166 / 348513. Linux cargo test still 467/467 green
  (a codegen fix that breaks tests is not a fix).

TASK 3 — Probe 066: list.index/list.count internal error E0901
  tests/conformance/066-list_index_count.py fails with
  "E0901 internal error: scan slot missing" when the list has no storage slot.
  Fix so it either works correctly or fails with a coded user diagnostic
  (E04xx/E05xx) — an internal error is never acceptable.
  Only if the probe now truly matches CPython (fresh matrix: probe matched,
  0 diverged overall): remove its `# conformance: xfail` marker AND update
  tests/conformance/baseline.json (matched/xfail counts;
  minimum_pass_rate_percent = matched/139*100, 4 decimal places, e.g.
  121/139 = 87.0504). Do NOT hand-edit ci/out/conformance-matrix/report.* —
  CI regenerates them.
  PROOF: fresh conformance legs (3.11/3.12/3.13) + report job success with the
  new counts, and Linux tests still green.

TASK 4 — Probe 060: call-argument evaluation order (C0001)
  print(xs, xs.pop()) prints the post-pop list first; CPython prints pre-pop
  (tests/conformance/060-list_append_pop.py). Fix argument formatting/
  evaluation to source order in conformance (native dialect rules unchanged
  unless a dialect-matrix row demands it — if you touch dialect_rules, say why).
  Same un-xfail + baseline.json rule as Task 3, only on fresh proof.
  PROOF: as Task 3.

If a task's root cause is outside these four (e.g. a test harness bug), fix the
harness minimally and say so explicitly in the report — do not silently widen scope.

=== RETURN REPORT (mandatory format, be exact) ===
## Handoff report
### Branch and commits
- Branch: <your branch>; base sha: <...>; commit(s): <sha + subject per commit>
### Per-error results (one subsection per Task 1-4, even if undiagnosed)
- Task N: FIXED / UNDIAGNOSED / NOT ATTEMPTED
  - Root cause: <what was actually wrong, with file:line and/or log evidence>
  - Fix: <files changed with line refs, smallest-diff explanation>
  - Proof: <CI run id(s)>; job conclusions; exact fresh log lines
    (e.g. "test a_signature_type_is_grafted_without_being_imported_by_name ... ok",
    "test result: ok. 162 passed; 0 failed", benchmarks arrays 57243166,
    verify_ir "0 failures", conformance matched/xfail/diverged counts)
  - Freshness: <pre-run md5 -> post-run md5 changed for the logs cited; save commit sha>
### Not fixed / undiagnosed
- <evidence gathered, exact next step you recommend, why you stopped>
### Full change list
- <every file changed; confirm: no manual ci/logs edits, no ci/out/*.opt.ll edits,
  test count still 467 or explain the change>
### CI evidence summary
- Run id(s): <...>; per-job conclusions table (build-and-test, windows, macos,
  conformance x3 + report, cross-targets, sanitizers-arm64, save-ci-records)
### Risks for the integrator to re-check
- <anything you are unsure about; the integrator will re-run CI before merging,
  so overclaiming will be caught and wastes everyone's time>
```

**Integrator note (not part of the prompt):** when the report comes back, fetch the
builder branch, review the diff against `errors.md`, push the fixes onto
`arena/ecb138bd-archx-lang` with a fresh `ci/trigger`, and re-read the fresh logs
yourself before merging to `main` — merge only what the re-run proves.
