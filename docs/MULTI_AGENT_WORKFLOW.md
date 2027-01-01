<!-- How Archx is built fast with multiple AI agents: one integrator/optimiser + five builders. -->

# Multi-Agent Workflow (owner policy, 2026-12-31)

One language, built quickly and properly, by **one integrator agent + five builder agents**
working in parallel Arena chats. This file is the contract; `docs/BUILDER_PROMPTS.md` holds the
copy-paste prompts. The same method binds the integrator and every builder.

## Roles

| Role | Who | Owns |
|---|---|---|
| Owner | human | Opens the chats, carries prompts/results between agents, approves integration |
| Integrator + optimiser (this agent) | main session, branch `arena/2980ada0-archx-lang` | Writes builder prompts; fixes currently-broken things; audits everything implemented start-to-end for a better way; receives builder handoffs, re-tests, and integrates their branches into the integrator branch |
| Builders ×5 | separate Arena chats, own assigned branches | One isolated work order each (see prompts); build on top of the integrator branch tip; return a handoff prompt via the owner |

## Branch rules

1. Builders start from the **integrator branch tip**, never from `main`:
   `git fetch origin && git reset --hard origin/arena/2980ada0-archx-lang`
   (only as the very first action on their fresh assigned branch, before any own commits),
   then commit only to their assigned branch and push only there.
2. The integrator branch is the only integration target. Nobody else commits to it.
3. **Integrator folder is off-limits:** builders must not touch `integrator/` (the main AI's
   working folder — roadmap, manual tests, personal working files). See `integrator/README.md`.
4. Integration = owner brings the builder's handoff prompt → integrator fetches the builder
   branch, reviews the diff, re-runs local gates + CI on the integrated result, resolves
   conflicts, updates status docs, commits and pushes. Unintegrated builder work is never
   called "done".

## GitHub Actions rule (exactly one per builder)

- Each builder may use **the repo's single CI workflow** (`.github/workflows/ci.yml`) and no
  other workflow: trigger it by bumping `ci/trigger` and pushing their branch. Never create,
  enable, or copy another workflow file.
- Outputs come back **in the repo** per `docs/Workaround.md` (`ci/logs/`, `ci/out/`,
  `ci/test-history/` committed by `save-ci-records`) — never artifact-only.
- Global cap still applies: **≤5 concurrent runners** across everything. One CI run per
  builder at a time; if another run is already in progress, wait for it to finish.

## The method (binding on integrator and builders — from `docs/Rules.md` §5.8)

For whatever you are building or refining, in order:

1. **Research all LLVM-provided ways first.** Search what LLVM provides for that purpose and
   enumerate the possible ways. Do not just take the default (even if the default might be
   best) — see all the ways, then judge what is best possible, and for which dialect.
2. **Rule out by safety first.** Anything unsafe or UB-prone is eliminated in both dialects,
   however fast or flexible it looks.
3. **Then by dialect priority:**
   - **Native:** Safety > **Speed** > Flexibility. Rule out slower options next. Flexibility
     is welcome in native, but never bought with speed.
   - **Compat:** Safety > **Flexibility** > Speed. Compat leads with Python-like flexibility,
     but speed still matters — Python is flexible yet slow; compat must be flexible *and*
     speedy, never slow-for-flexibility's-sake.
4. **One language, two dialects.** Syntax differences between dialects stay minimal — slight
   changes only where speed or flexibility genuinely requires them. (A future AI-focused
   dialect is explicitly later; not now.)
5. **Test the candidate ways, then choose by evidence.** Run tests on the possible ways and
   assign the winner per dialect based on results (correctness, IR quality, measured speed).
   Sandbox if the sandbox can run it; GitHub Actions if it cannot, or if Actions would be
   faster; sandbox if test time is the same. (Local sandbox: 2 vCPU / ~3.8 GiB, no cargo/clang.)
6. Record the comparison and choice in `docs/Research.json` + `docs/Thinking.md` before/with
   the implementation (Rules §3.3), ship tests with the change, and record anything still not
   implemented — exact behaviour — in `docs/IMPLEMENTATION_STATUS.md`.

Plus the standing rules (`docs/Rules.md` §5): search before coding, evidence over claims,
generated docs regenerated never hand-edited, no dumps/binaries in the tree, secrets by name
only, commit + push always, final message states commit + tests + CI run.

## Integrator's ongoing optimisation duty

While builders build, the integrator continuously audits what is already implemented —
start to end, one subsystem after another (lexer → parser → resolve/check → codegen →
runtime → driver/toolchain → stdlib) — asking for each: was this the best way LLVM allows,
per dialect priority? Can it be done better (safer, faster, more flexible) without breaking
tests? Proven improvements are implemented with the same research→test→choose method;
unproven ideas are recorded as findings, not churned into code.

## Handoff protocol (builder → owner → integrator)

When a builder finishes, it returns a prompt containing: branch name + head commit, base
commit it started from, files changed, tests run (local + CI run id with logs in `ci/`),
what was verified, known limitations/conflicts with other work, and the exact research
comparison (LLVM options ruled out and why, per dialect). The owner pastes that prompt to
the integrator, who verifies independently before integrating anything.

## Integrator todo (started 2026-12-31) — canonical list now lives in `integrator/ROADMAP.md`

- [x] Audit + cleanup + CI resurrection (see `docs/REPO_AUDIT.md`); macOS stdio fix verified
- [x] This workflow + 5 builder prompts (`docs/BUILDER_PROMPTS.md`)
- [x] Fix conformance-report gate self-poisoning (verified CI run 52906131068: gate green, BELOW_TARGET)
- [ ] Optimisation audit, subsystem by subsystem, starting at the front end
      (lexer → parser → resolve/check), then codegen/runtime, then driver/toolchain
- [ ] Integrate builder branches as handoffs arrive (re-test everything, then merge)
