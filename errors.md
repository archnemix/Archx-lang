# Errors — known failures, wrong behaviour, and unverified items

_Last updated: 2027-01-01. Ordered by fix priority (ROADMAP Phase 0). Evidence is the
committed CI logs (`ci/logs/`, `ci/test-history/v0.9.1/`), `PROBLEM.txt`, and probe
markers. Local Python gates all pass today; this sandbox has no `rustc`/`clang`/Windows
runner, so items 1–2 cannot be reproduced or fixed here — their next steps are single
CI runs, stated below instead of guessed._

## 1. Windows: two graft tests die at LINK with exit 1227 (undiagnosed)

- Failing tests: `a_signature_type_is_grafted_without_being_imported_by_name`,
  `imported_defaults_fill_at_the_call_site`
  (`ci/test-history/v0.9.1/windows-test.log` lines 214, 294; 160 sibling tests pass).
- Symptom: `clang: error: linker command failed with exit code 1227`, and the linker
  itself prints nothing. Both object files exist before the link.
- Cause: **unknown — not determined in this pass.** Per `PROBLEM.txt` Problem 2, the
  next step is one diagnostic run: re-run the exact link argv capturing stdout/stderr
  separately (plus object sizes), then drop `-Wl,/Brepro`, then
  `-llegacy_stdio_definitions`, one flag at a time, to find which flag the runner's
  linker rejects.
- Corroboration: the Windows leg of current run `53086750380` also concluded
  `failure` while macOS/Linux-side legs succeeded (run still in progress at writing).

## 2. AX-009: committed `.opt.ll` IR used clang-19+ syntax, CI pins clang 18

- Evidence (pre-fix committed log `ci/logs/verify_ir.log`): 14 committed
  `ci/out/*.opt.ll` files failed to parse under clang 18 (`inbounds nuw`,
  `zext/uitofp nneg`, `icmp samesign`; originally also `captures(...)`/`trunc nuw` —
  see `PROBLEM.txt` Problem 1). The log's own summary also wrongly said "1 failures"
  (counter bug in `ci/verify_ir.sh`, now fixed to count properly).
- Status: **fix applied** (commit `65cea1e` — committed artifacts downgraded to the
  plain forms clang 18 parses; semantics unchanged) but **not yet verified**:
  verification is the AX-009 step of run `53086750380`, still in progress at writing
  (its Linux `build-and-test` job had not concluded; conformance/cross-targets/macOS/
  sanitizers-arm64 legs already succeeded). If it still fails, the exact offending
  lines will be in the newly committed `ci/logs/verify_ir.log` — remove that one
  construct the same way; do not redesign anything around it.

## 3. `list.index` / `list.count` internal error E0901 (probe 066)

- `error[E0901]: internal error: scan slot missing` when the list has no storage slot.
  An internal error is never an acceptable user-facing result: either make it work
  (give the scan a slot) or reject with a coded user diagnostic (E04xx/E05xx).
- Probe: `tests/conformance/066-list_index_count.py` [E0901].

## 4. Call-argument evaluation order diverges (probe 060, C0001)

- `print(xs, xs.pop())` prints the post-pop list first; CPython prints the pre-pop
  list. Wrong stdout, no crash. Arguments must be formatted in source order
  (evaluate/format earlier args before later side effects run).
- Probe: `tests/conformance/060-list_append_pop.py` [C0001].

## 5. Stale records (not code errors — do not chase)

- Committed `ci/logs/verify_ir.log` and `ci/test-history/` describe pre-fix runs;
  they are overwritten by `save-ci-records` after each CI run. Cite run IDs, not
  file age.
- MSan/TSan/CFI/SafeStack logs say `UNAVAILABLE` on the Windows host — host-gated,
  not failures (see `partial.md`).

## Explicitly checked and NOT errors

- No `todo!`/`unimplemented!`/`#[ignore]`/TODO-FIXME in `src/` or `tests/`.
- Local gates pass today: `check_test_count` (467), `check_binaries` (496 files,
  no binaries), `sync_readme_benchmarks --check`, `test_conformance_matrix` (16 tests).
- The removed doc-drift gates (`gen_* --check` in `Makefile`/`ci.yml`) fail by
  design while `docs/` is deleted — intentional, restored in ROADMAP Phase 4.
