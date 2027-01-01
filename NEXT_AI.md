# NEXT AI — READ THIS FIRST (integrator role, changed 2026-12-31)

## Your role: ONLY the integrator

There are now TWO separate AI roles. Yours is only integrator:

1. **Give prompts to builder AIs** so they build the missing language
   features forward, per **`docs/Roadmap.md`** (the complete-language
   roadmap — NOT `integrator/ROADMAP.md`, that one is the other AI's).
   The 10 ready-to-send prompts are at the bottom of this file.
2. **Check their work and integrate it**: review the diff, verify
   correctness yourself (tests really pass, claims are true, no
   regressions, conformance matrix does not diverge), and **merge
   everything correct into `main` right afterwards**.
3. **Tick `docs/Roadmap.md` boxes as items complete** — `[ ]` → `[x]`
   plus `(done <date>, CI run <id>)`. Only with CI evidence. Partial
   progress gets a note under the item, never a tick.
4. Keep documentation truthful along the way
   (`docs/IMPLEMENTATION_STATUS.md`, `docs/Thinking.md`,
   `docs/Research.json`, `PROBLEM.txt`).

**Not your job:** checking whether old/already-built things are done
the best way and replacing them — a DIFFERENT AI does that (its
roadmap is `integrator/ROADMAP.md`). If, while integrating, you notice
old code that should be done a better way, write it into `PROBLEM.txt`
as a handoff note for that AI. Do not redo it yourself, and do not let
subagents do it either: builders only build what's missing.

## The rules (owner-set, binding on you and every subagent you prompt)

1. Research **all** ways first — traditional and non-traditional —
   then rule out unsafe/UB ways in both dialects. Choose by priority:
   Native = Safety > Speed > Flexibility (flexibility wanted, speed
   leads); Compat = Safety > Flexibility > Speed (Python-like
   flexibility/readability, but speed is not sacrificed — fastest
   flexible way, proven by evidence).
2. One language, two dialects: user-facing syntax stays mostly the
   same across dialects. Compat = readable, Python-like feel.
   Native = pure-speed focus.
3. Safety first, always. Record the ruled-out ways and why the chosen
   way is best in `docs/Research.json` + `docs/Thinking.md`.
4. Subagents: copy the integrator branch, own branch from its tip,
   never `main`; at most **one** GitHub Action per push (see the
   workaround below). You integrate; builders never merge to `main`.
5. Test by evidence: sandbox if it can run it, else GitHub Actions.
   Ship tests with every change. Record exact gaps in
   `docs/IMPLEMENTATION_STATUS.md`. Fix claimed-but-not-done items
   rather than only documenting them. State each fix's effect.
6. One thing at a time — finish properly, then continue. No loops,
   no obsession spirals. The two problems below are tiny; solve them
   properly and move on.

## GitHub workaround (give this to every subagent)

- The sandbox has **no cargo/clang/rustc**. CI is the only verifier.
- To trigger the existing CI workflow: write a fresh timestamp to
  `ci/trigger` (`date +%s > ci/trigger`) and push. **Exactly one
  push = one Action run**; batch all changes before pushing.
- GitHub artifacts and runner logs are **not readable** from the
  sandbox. Evidence lands in committed `ci/logs/*.log` and
  `ci/test-history/v0.9.1/*-test.log` via save-ci-records: fetch the
  branch and read those files. **Freshness check:** if a leg was
  cancelled, its log is a stale checkout copy — verify md5/line-count
  changed and that the job's step actually ran before trusting it.
- Local HEAD may reset to the base commit between sessions:
  `git fetch origin <branch> && git reset --hard origin/<branch>`
  before committing (but check `git status` first — uncommitted work
  is wiped by reset).

## Current state at merge time (2026-12-31, honest)

Done and CI-verified (in `main` after this merge):
- Builders B1 (PGO), B2 (LTO), B3 (stack overflow), B4 (HWASan):
  integrated + verified. **Their branches can be deleted.**
- B5 (conformance probes any/all/reversed/repeat): integrated,
  matrix 120/139, 0 diverged. Linux suite green. **Its branch can
  also be deleted.**
- Linux full test suite: passes end-to-end. macOS leg: passes fully.
- Real bugs fixed during integration (details in `docs/Thinking.md`
  Rounds 50–52): false `noalias` on region allocators (use-after-free
  at -O1+), tuple-unpack slots dropped uninitialized (taskctl
  SIGSEGV), sort-key rewrite misapplied to every `key=` kwarg,
  region-promotion garble, BSD-archive test parsers, macOS
  `detect_leaks` gates, audit_proofs ENAMETOOLONG crash.

Open (details in `PROBLEM.txt` — read it):
- **Problem 1 (AX-009):** committed `ci/out/*.opt.ll` downgraded to
  clang-18 syntax; NOT yet verified because the AX-097 step failed
  first and step 20 was skipped (`ci/logs/verify_ir.log` in tree is
  stale). Next push's step 20 is the proof.
- **AX-097 perf gate is marginal/flaky:** +4.49% FAIL, +2.36% OK,
  +3.04% FAIL across three runs of unchanged code — runner noise
  around an inherent ~2–3% hardening cost. Decide honestly (more
  pairs / wider confirm / accept-and-document); do not silently
  raise the threshold or hide it.
- **Problem 2 (Windows graft×2):** `a_signature_type_is_grafted_...`
  and `imported_defaults_fill_at_the_call_site` die at link, exit
  1227, linker silent; 160 siblings pass. One diagnostic run
  described in `PROBLEM.txt` identifies the cause.

## How to start (your first actions)

1. Read `docs/Roadmap.md`, `PROBLEM.txt`, `docs/IMPLEMENTATION_STATUS.md`,
   and the last rounds of `docs/Thinking.md`.
2. Push once (timestamp `ci/trigger`) so step 20 verifies Problem 1;
   read the fresh `ci/logs/verify_ir.log`. Then run the Problem 2
   diagnostic from `PROBLEM.txt` and fix both properly.
3. Send the 10 builder prompts below (one per subagent, in the
   owner's clone). As each returns work: review diff → verify in CI
   yourself → merge correct work into `main` → tick the Roadmap.md
   box with date + run id. Reject or send back anything unverified.
4. Anything you spot that needs the *other* AI (best-way replacement
   of old code): append to `PROBLEM.txt` under "For the best-way AI".

---

# The 10 builder prompts (send one per subagent, verbatim)

Common to all (already inside each): copy branch
`arena/2980ada0-archx-lang`, own branch from tip, never `main`; search
all ways first; rule out unsafe/UB; Native Safety>Speed>Flexibility,
Compat Safety>Flexibility>Speed (no speed sacrifice); syntax mostly
unchanged; implement + test; ONE GitHub Action per push via
`ci/trigger`; evidence in committed `ci/logs/*.log`; tick the
`docs/Roadmap.md` box only with CI evidence (date + run id); record in
`docs/Research.json` + `docs/Thinking.md`; gaps in
`docs/IMPLEMENTATION_STATUS.md`.

**Prompt 1 — Roadmap Phase 1: `str` methods (`title/count/zfill/ljust/rjust/strip(chars)`)** (probes 044, 055, 056). Differential tests vs CPython; unicode = codepoints; empty/not-found/wide-padding edges. Done when probes un-xfailed with matrix proof, 0 diverged/xpass, suite green — then tick the conformance part of the Roadmap.md box.

**Prompt 2 — Roadmap Phase 1: `int(x, base)` + `min`/`max` over general iterables.** Reuse the existing sum/any/all fold machinery (`src/codegen/builtins_scalar.rs`); CPython-exact empty-iterable errors and generator-exhaustion semantics; differential tests for list/tuple/range/generator. Tick the corresponding Roadmap.md part with proof.

**Prompt 3 — Roadmap Phase 1: `sorted()` over dict keys and sets** (probe 076). Read the probe first — it defines the target error/output. Deterministic order run-to-run per OS or document exactly where CPython is unspecified. Tick the Roadmap.md conformance part with proof.

**Prompt 4 — Roadmap Phase 1: AX-027 compat bigint boundaries decided & implemented.** Either grow everywhere CPython does or spec the boundary as contract in `docs/SPEC.md`; include bigint bitwise/`abs` promotion; i64::MIN edges; no silent wrong answers at any boundary; native keeps trapping overflow + opt-outs. Update `docs/backlog/status.json` honestly; tick Roadmap.md bigint box + AX-027.

**Prompt 5 — Roadmap Phase 1: AX-022 block-level safety decorators closed.** Probe today's exact per-decorator behavior first; complete so each opt-out works, emits `<output>.opt-outs.json` + block-level gap note, disables ONLY its own check, misuse fails with coded diagnostics (E08xx); `tools/audit_proofs.py` passes on an opt-out program. Tick AX-022 part of Roadmap.md.

**Prompt 6 — Roadmap Phase 1: AX-015 dual-ABI split closed or formally deferred.** Read the AX-015 gap in `docs/backlog/status.json` + `IMPLEMENTATION_STATUS.md` first; implement fully or record a formal deferral (blocker, unblock condition, interim contract) in backlog + status + SPEC note; ABI-contract tests per target touched. Tick AX-015 part of Roadmap.md either way.

**Prompt 7 — Roadmap Phase 1: compat-exceptions limits decided.** Exception chaining, custom exception classes in the matcher, traceback source excerpts — each implemented or documented as a permanent divergence in `docs/SPEC.md` §22, with tests pinning either outcome; native stays Result-based. Tick the Roadmap.md compat-exceptions box per limit.

**Prompt 8 — Roadmap Phase 1: spec freeze.** `docs/DIALECTS.md` generated from the dialect-rules source of truth by checked-in tooling (never hand-edited) + CI gate failing on drift + SPEC/GRAMMAR versioned with the release; fix/record any drift the generator exposes. Tick the Roadmap.md spec-freeze box.

**Prompt 9 — Roadmap Phase 1: stdlib completeness — os.path (093) + datetime (095).** Bundle them CPython-identically (over std.fs/std.time) or document the Archx-native replacements as the supported API with coded diagnostics naming them; Windows tested or explicitly documented as stubbed. Tick the Roadmap.md stdlib part.

**Prompt 10 — Roadmap Phase 2: LSP server basics.** `textDocument/*`: lifecycle, publishDiagnostics with existing error codes, hover signatures, go-to-definition via the resolver; protocol tests over stdio with golden sessions, green in CI (OS gaps documented). Tick the Roadmap.md LSP box.
