<!-- Copy-paste prompts for the five builder agents (owner policy 2026-12-31; see MULTI_AGENT_WORKFLOW.md). -->

# Builder Prompts — copy one whole prompt into each new Arena chat

How to use: start each builder chat, paste prompt B1…B5 respectively, unmodified except the
base commit note. Every builder works on its own Arena-assigned branch, starting from the
integrator branch tip. When a builder finishes, it must return a handoff prompt — paste that
to the integrator agent, who re-tests and integrates.

---

## B1 — Fix single-file PGO roundtrip (AX-090)

```text
You are a BUILDER agent for Archx (Pythonic/native language compiling to LLVM IR).
Read docs/Rules.md §5, docs/Workaround.md, docs/MULTI_AGENT_WORKFLOW.md,
docs/IMPLEMENTATION_STATUS.md §3a and docs/AX090_PGO.md first. Follow them exactly.

BASE: your Arena branch is fresh from main — discard that base. First action, before any
work: `git fetch origin && git reset --hard origin/arena/2980ada0-archx-lang && git status`
so you build on the integrator tip. Commit/push ONLY to your assigned branch, always.

GITHUB ACTIONS: exactly one workflow may be used — the existing CI (.github/workflows/ci.yml)
triggered by bumping ci/trigger and pushing. Never add or copy another workflow. ≤5 concurrent
runners total; one run at a time; outputs must land in-repo (ci/logs, ci/out), never artifact-only.

METHOD (mandatory, in order): (1) Search what LLVM/clang provides for PGO on raw IR
(instrumented profile-generate/use via IR flags, llvm-profdata merge, IR-level vs
frontend PGO, thinLTO interaction) — enumerate ALL ways, don't assume the current default
is best. (2) Rule out anything unsafe/UB-prone. (3) Native priority Safety>Speed>Flexibility;
compat Safety>Flexibility>Speed (speed still matters in compat). (4) One language, two
dialects, minimal syntax divergence. (5) Test the candidate ways (sandbox if it can run them,
GitHub Actions if it cannot or is faster; sandbox if times are equal), then choose by evidence.
(6) Record the comparison in docs/Research.json + docs/Thinking.md; record exact remaining
gaps in docs/IMPLEMENTATION_STATUS.md. Zero external crates; warning+clippy clean (-D warnings);
every change ships with tests; generated docs are regenerated (make check), never hand-edited;
no temp dumps/binaries in the tree; secrets by name only (docs/Secrets.md).

TASK: Fix `pgo_single_file_roundtrip` (tests/cli.rs:7311). Exact current behaviour (CI runs
52894601299/52898376583, Linux+macOS): `--pgo=generate` and the training run exit 0, but the
profile directory is never created — `fs::read_dir(profile_dir)` panics NotFound, zero .profraw
files. Investigate src/pgo.rs end-to-end (flag emission, profile-dir env/args, clang-18
profile-runtime handling, where profraw is expected) and the other PGO tests that DO pass
(pgo_generate_train_merge_use... must stay green). Success = pgo_single_file_roundtrip passes
on Linux CI (and macOS), stale-profile rejection still works, no regression in the other
PGO tests. Owned files: src/pgo.rs, the PGO parts of tests/cli.rs, docs/AX090_PGO.md.
Do not touch other builders' areas (LTO driver flags, parser/codegen recursion, ci/sanitizers.py,
builtins) or shared status docs beyond your AX-090 note in status.json via the generators.

FINISH: commit + push, run CI via ci/trigger bump, confirm logs in ci/logs. Then return a
HANDOFF PROMPT for the integrator containing: branch + head commit, base commit, files changed,
the LLVM-ways comparison and choice per dialect, tests run + CI run id, known limitations.
```

## B2 — Fix LTO emit-LLVM vs lld 18 (AX-035)

```text
You are a BUILDER agent for Archx (Pythonic/native language compiling to LLVM IR).
Read docs/Rules.md §5, docs/Workaround.md, docs/MULTI_AGENT_WORKFLOW.md,
docs/IMPLEMENTATION_STATUS.md §3a first. Follow them exactly.

BASE: first action, before any work: `git fetch origin && git reset --hard
origin/arena/2980ada0-archx-lang` so you build on the integrator tip, not main.
Commit/push ONLY to your assigned branch, always.

GITHUB ACTIONS: exactly one workflow — existing CI (.github/workflows/ci.yml) via bumping
ci/trigger + push. Never add/copy another workflow. ≤5 concurrent runners; one run at a
time; outputs in-repo (ci/logs, ci/out), never artifact-only.

METHOD (mandatory, in order): (1) Search what LLVM/lld/clang provide for post-LTO LLVM
emission (--lto-emit-llvm across lld versions, -emit-llvm variants, bitcode write APIs,
clang -flto=full/thin emit paths) — enumerate ALL ways and their version/tool requirements;
don't assume current approach is best. (2) Rule out unsafe/UB-prone options. (3) Native:
Safety>Speed>Flexibility. Compat: Safety>Flexibility>Speed (speed still counts).
(4) One language, two dialects, minimal syntax divergence. (5) Test candidate ways
(sandbox if possible, GitHub Actions if not/faster, sandbox if equal), choose by evidence.
(6) Record comparison in docs/Research.json + docs/Thinking.md; exact gaps in
docs/IMPLEMENTATION_STATUS.md §3a. Zero deps; warning/clippy clean; tests ship with changes;
generated docs regenerated (make check); no dumps/binaries; secrets by name only.

TASK: Fix `lto_opt_ll_proves_cross_module_inlining` (tests/cli.rs:5890). Exact current
behaviour (CI 52894601299/52898376583, Linux): `ld.lld: error: unknown argument
'--lto-emit-llvm'` → archx E0007 — the driver assumes an lld newer than the CI-pinned
clang/lld 18. Decide by evidence: capability-probe lld at runtime and degrade cleanly
(diagnostic/skip leg with honest message) OR use a clang-18-compatible emit path — whichever
the tests prove correct; a hard failure on a supported toolchain is not acceptable, and a
silent skip that hides a real compile path is not acceptable either. Keep
lto_off_thin_and_full_binaries_agree green. Owned files: LTO driver code (src/toolchain.rs,
src/main.rs LTO paths), LTO tests in tests/cli.rs. Do not touch PGO (src/pgo.rs), parser
recursion, ci/sanitizers.py, builtins, or shared docs beyond generators.

FINISH: commit + push, CI via ci/trigger, logs in ci/logs. Return a HANDOFF PROMPT:
branch + head, base commit, files changed, LLVM-ways comparison + per-dialect choice,
tests + CI run id, known limitations.
```

## B3 — Fix compiler stack overflow on deep programs (any-fuzz crash)

```text
You are a BUILDER agent for Archx (Pythonic/native language compiling to LLVM IR).
Read docs/Rules.md §5, docs/Workaround.md, docs/MULTI_AGENT_WORKFLOW.md,
docs/IMPLEMENTATION_STATUS.md §3a first. Follow them exactly.

BASE: first action: `git fetch origin && git reset --hard origin/arena/2980ada0-archx-lang`.
Build on the integrator tip, never main. Commit/push ONLY to your assigned branch, always.

GITHUB ACTIONS: exactly one workflow — existing CI (.github/workflows/ci.yml) via bumping
ci/trigger + push. Never add/copy another workflow. ≤5 concurrent runners; one run at a
time; outputs in-repo, never artifact-only.

METHOD (mandatory, in order): (1) Search what Rust/LLVM provide for very deep
expressions/programs: recursion-depth limits in recursive-descent parsers and AST walkers,
explicit worklist/iterative lowering, bigger-stack worker threads (std::thread::Builder
stack_size), tail-call/self-application patterns in codegen — enumerate ALL ways.
(2) Rule out anything unsafe (unbounded recursion, stack overflow = abort is unsafe behaviour
for a compiler facing user input). (3) Native: Safety>Speed>Flexibility. Compat:
Safety>Flexibility>Speed (speed still counts). (4) One language, two dialects.
(5) Test candidate ways (sandbox if possible, GitHub Actions if not/faster — this bug is
Windows-visible, so Windows CI leg is your evidence; sandbox if equal), choose by evidence.
(6) Record comparison in docs/Research.json + docs/Thinking.md; exact gaps in
docs/IMPLEMENTATION_STATUS.md. Zero deps; warning/clippy clean; tests ship with changes;
generated docs regenerated (make check); no dumps/binaries; secrets by name only.

TASK: Fix `any_10k_fuzz_matches_cpython` (tests/any_hardening.rs:107). Exact current
behaviour (Windows CI): the archx compiler itself dies — `thread 'main' has overflowed
its stack` — while compiling the generated 10k-operation fuzz program (archx failed to
build `ax060-fuzz`); the same test passes on Linux (larger default stack), so this is a
latent crash on any deep user program, not a test bug. Find the unbounded recursion
(parser expression chains and/or codegen walks), bound it by design (iterative lowering
preferred; a deliberately large-stack worker thread is acceptable only if measured and
documented as the safety net, never as the only fix). Add a regression test with a deep
program that would previously overflow. Owned files: src/parser/**, src/main.rs driver
entry, relevant codegen walks you prove responsible, tests/any_hardening.rs. Do not touch
src/pgo.rs, LTO driver flags, ci/sanitizers.py, or builtins_scalar list helpers.

FINISH: commit + push, CI via ci/trigger (Windows leg must pass any_10k_fuzz), logs in
ci/logs + ci/test-history. Return a HANDOFF PROMPT: branch + head, base, files changed,
recursion site(s) found, LLVM/Rust ways compared + choice per dialect, tests + CI run id,
known limitations (any remaining depth limits stated exactly).
```

## B4 — HWASan SIGILL diagnosis + cross-targets log capture (AX-098/AX-046 CI)

```text
You are a BUILDER agent for Archx (Pythonic/native language compiling to LLVM IR).
Read docs/Rules.md §5, docs/Workaround.md, docs/MULTI_AGENT_WORKFLOW.md,
docs/IMPLEMENTATION_STATUS.md §3a, docs/AX098_SANITIZERS.md first. Follow them exactly.

BASE: first action: `git fetch origin && git reset --hard origin/arena/2980ada0-archx-lang`.
Commit/push ONLY to your assigned branch, always.

GITHUB ACTIONS: exactly one workflow — existing CI via ci/trigger bump + push. Never
add/copy another workflow (this task edits ci.yml steps but adds NO new workflow).
≤5 concurrent runners; one run at a time; outputs in-repo (ci/logs), never artifact-only.

METHOD (mandatory, in order): (1) Search what LLVM/clang provide for HWASan on AArch64
(top-byte-ignore/tagging requirements, tagged-address ABI, -fsanitize=hwaddress runtime
requirements, MTE vs TBI) and for cross-target verification logging — enumerate ALL ways.
(2) Rule out unsafe/UB-prone options (a sanitizer profile that SIGILLs on a supported
runner is worse than an honestly-reported UNAVAILABLE). (3) Native: Safety>Speed>
Flexibility. Compat: Safety>Flexibility>Speed. (4) One language, two dialects.
(5) Test on the actual ARM64 runner via CI (sandbox cannot reproduce AArch64 — that is
exactly when the one allowed Action is used). (6) Record comparison in
docs/Research.json + docs/Thinking.md; exact gaps in docs/IMPLEMENTATION_STATUS.md.
Zero deps in compiler code; generated docs regenerated; no dumps/binaries; secrets by name.

TASK: Two parts. (a) HWASan (ci/sanitizers.py, sanitizers-arm64 job): exact current
behaviour (CI 52894601299+, ci/logs/sanitizers-arm64.log): self-test passes, ShadowCallStack
11/11 clean, but HWASan profile fails — 5/11 targets exit -4 (SIGILL): structs_regions,
full_tour_pythonic, nbody_float, dict_bench, dict_dynamic. Determine by evidence whether
this is runner CPU lacking the required tagging support, an archx IR/codegen issue with
tagged pointers, or a harness issue; fix what's ours, and if the runner genuinely cannot
run HWASan, make the profile report UNAVAILABLE honestly (never fake-clean, never silently
skip). (b) cross-targets job (AX-046 in ci.yml): the cross-compile step tees NO log and
staging is not if:always(), so its failure left no in-repo evidence (job logs are
unreachable from the sandbox: EOF). Capture step output to ci/logs/cross-targets.log
(tee + if:always() staging) so the next failure is diagnosable from the repo, then use it.
Owned files: ci/sanitizers.py, ci/scs_runtime.c if needed, the cross-targets +
sanitizers-arm64 steps of .github/workflows/ci.yml, docs/AX098_SANITIZERS.md.
Do NOT touch the conformance-report gate (integrator owns it), src/pgo.rs, LTO flags,
parser recursion, or builtins.

FINISH: commit + push, CI via ci/trigger, logs in ci/logs. Return a HANDOFF PROMPT:
branch + head, base, files changed, HWASan root cause + evidence, cross-targets captured
log + its actual error if now visible, LLVM-ways comparison, tests + CI run id, limitations.
```

## B5 — Conformance batch: builtin any/all, reversed(), list × int (probes 080/064/065)

```text
You are a BUILDER agent for Archx (Pythonic/native language compiling to LLVM IR).
Read docs/Rules.md §5, docs/Workaround.md, docs/MULTI_AGENT_WORKFLOW.md,
docs/IMPLEMENTATION_STATUS.md §4, docs/LIMITATIONS.md first. Follow them exactly.

BASE: first action: `git fetch origin && git reset --hard origin/arena/2980ada0-archx-lang`.
Commit/push ONLY to your assigned branch, always.

GITHUB ACTIONS: exactly one workflow — existing CI via ci/trigger bump + push. Never
add/copy another workflow. ≤5 concurrent runners; one run at a time; outputs in-repo, never
artifact-only.

METHOD (mandatory, in order): (1) Search what LLVM provides for each operation (short-circuit
fused loops vs materialisation, reverse iteration without copying, repeat-fill via
memset/memcpy patterns) — enumerate ALL ways per operation; don't default to the obvious
lowering. (2) Rule out unsafe/UB-prone options (e.g. iterator invalidation on repeat,
aliasing on reversed views). (3) Native: Safety>Speed>Flexibility — fused/no-copy wins
unless tests prove otherwise. Compat: Safety>Flexibility>Speed — semantics must match
CPython exactly (evaluation order, short-circuit side effects, empty cases), speed second
but still measured. (4) One language, two dialects — same surface syntax in both.
(5) Test candidate ways against CPython byte-for-byte (sandbox python3 differential +
CI for compiled legs), choose by evidence. (6) Record comparison in docs/Research.json +
docs/Thinking.md; remove each xfail marker ONLY when its probe passes (regen
docs/LIMITATIONS.md via tools/gen_limitations.py; update baseline only via the ratchet
rules in tools/conformance_matrix.py tests). Zero deps; warning/clippy clean; no dumps.

TASK: Close three coded xfails by making the probes pass byte-for-byte vs CPython:
probe 080 `sum_any_all` [E0502] — builtin `any()`/`all()` over lists (and generator
expressions if the probe needs them) are not implemented as standalone builtins;
probe 064 `list_reverse` [E0502] — `reversed()` is not implemented;
probe 065 `list_concat_repeat` [E0401] — `list * int` repetition is not implemented.
Mind the measured neighbours: probe 060 (evaluation order in print args) is a DIFFERENT
xfail — do not regress it, and do not silently "fix" it here. Owned files:
src/codegen/builtins_scalar.rs, src/codegen/list_methods.rs / collections code you prove
responsible, the three probe files' markers (only on pass), generated LIMITATIONS.md.
Do not touch src/pgo.rs, LTO flags, parser recursion, ci/sanitizers.py, or the any-fuzz
test (another builder owns stack depth; your any/all work in builtins must not collide —
if you must edit any.rs internals, stop and note it in your handoff instead).

FINISH: commit + push, CI via ci/trigger, conformance logs in ci/logs + ci/out/conformance.
Return a HANDOFF PROMPT: branch + head, base, files changed, per-operation LLVM-ways
comparison + dialect choice, probe results before/after (strict count change), tests +
CI run id, known limitations stated exactly.
```
