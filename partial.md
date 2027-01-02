# Partially built — todo list (what exactly remains)

_Last updated: 2027-01-01. This is the Phase 1 queue (see `ROADMAP.md`): a working
version exists, one specific piece is missing. Tick a box **only** with fresh CI
evidence (run id + date): probe passes in the 3-version conformance matrix with
0 diverged, marker removed, `tests/conformance/baseline.json` ratchet raised.
Rule: **partial** = working version exists, a case/form is missing (this file);
**not built at all** = no version exists (`not-built.md`); **broken** = `errors.md`
(a builder AI is working those now — probes 060/066 live there, not here).
Today: **A1-A10 and B1-B7 are all ticked/integrated — the partial queue
is complete.** (B7 docs restore verified by integrator run `53112842987`.) Phase 1 was verified in runs `53099999436` +
`53100508563` (128/139); the B6 round then closed 035/044/046/056/095 and —
with the errors builder's 060/066 — reached **135/139 = 97.1223% strict**
(integrator runs `53107879968` + `53108784057`, `TARGET_MET`, floor capped
at 95.0%). Caveat: B1/B2 are ticked as recorded deferral/interim-contract
decisions, not full redesigns; Windows-local conformance is 134/139 until
`errors.md` E1 (probe 121) is fixed._

## A. Language partials — do in this order

- [x] **A1. `str.strip(chars)` with argument** — probe `055-str_strip_chars` [E0403]
  - Exists: `str.strip()` / `lstrip()` / `rstrip()` with 0 arguments.
  - Remains: accept the optional `chars` argument with CPython semantics
    (strip any of the given codepoints, both ends for `strip`).
  - Done when: probe 055 matches CPython in a fresh matrix run; marker removed.
- [x] **A2. `sorted()` over dict keys** — probe `105-misc_idiom_wordcount` [E0402]
  - Exists: `sorted()` over lists.
  - Remains: accept a `dict` (iterate its keys in deterministic order) and sort like a list.
  - Done when: probe 105 matches CPython in a fresh matrix run; marker removed.
- [x] **A3. `sorted()` over sets** — probe `076-set_ops` [E0402]
  - Exists: `sorted()` over lists.
  - Remains: accept `set` values (deterministic order) and sort like a list.
  - Done when: probe 076 matches CPython in a fresh matrix run; marker removed.
- [x] **A4. `min()` / `max()` over general iterables** — probe `016-func_multiple_return` [E0402]
  - Exists: single-argument `min(seq)`/`max(seq)` for `list[int]`/`list[float]` only
    (`src/codegen/builtins_scalar.rs:862`).
  - Remains: tuple, `range`, and generator iterables; CPython-exact error on empty iterable.
  - Done when: probe 016 matches CPython in a fresh matrix run; marker removed.
- [x] **A5. Tuple slicing** — probe `077-tuple_basic` [E0602]
  - Exists: tuples, indexing (incl. negative), `len()`.
  - Remains: slice syntax on tuples (`t[1:]`, bounds, negative indices).
  - Done when: probe 077 matches CPython in a fresh matrix run; marker removed.
- [x] **A6. Python truthiness in conditions** — probe `009-pass_and_truthiness` [E0402]
  - Exists: `if`/`while` on `bool` only.
  - Remains: truthiness for `int` (`if 0:`), empty/non-empty containers and strings,
    `bool(x)` — i.e. every value type needs a defined truth value in compat.
  - Done when: probe 009 matches CPython in a fresh matrix run; marker removed.
- [x] **A7. `bool` as `int` subtype** — probe `040-num_bool_is_int` [E0401]
  - Exists: `int`/`float` arithmetic; `bool` is a separate type.
  - Remains: `True + 1 == 2`, `isinstance(True, int)`, `int(True)`/`int(False)` per CPython.
  - Done when: probe 040 matches CPython in a fresh matrix run; marker removed.
- [x] **A8. `+=` float promotion of a pre-loop int binding** — probe `113-num_augassign_loop_int_promotion` [E0402]
  - Exists: int `+=`; float accumulation works if bound as `s = 0.0` upfront.
  - Remains: per-iteration promotion when the RHS is float and the target was bound
    as int before the loop (today: hard compile error asking for `s = 0.0`).
  - Done when: probe 113 matches CPython in a fresh matrix run; marker removed.
- [x] **A9. DECIDE: `sys.argv` attribute form** — probe `090-mod_sys_argv` [E0402]
  - Exists: `std.sys.argv()` function API.
  - Remains (a decision, then work to it): either support Python's `sys.argv` list
    attribute too, or record the function API as the permanent contract with tests
    pinning it — the xfail must stop being an accident either way.
  - Done when: decision recorded in code/tests and probe status is intentional in a fresh matrix run.
- [x] **A10. DECIDE: `type(x)` repr** — probe `102-misc_type` [C0001]
  - Exists: `type(x)` prints the bare Archx name (`int`, `float`, …).
  - Remains (a decision, then work to it): print CPython's `<class 'int'>`, or keep
    bare names as a documented deliberate repr with tests pinning it.
  - Done when: decision recorded in code/tests and probe status is intentional in a fresh matrix run.

## B. Subsystem partials (code-level, from comments/logs — not single probes)

- [x] **B1. AX-015 dual-ABI split** — `src/ast.rs:243` ("AX-015, partial")
  - Exists: module-level dialect resolves the ABI.
  - Remains: full per-keyword semantic split / dual-ABI wrapper, or a formal deferral
    (blocker + interim contract) recorded in code/tests.
  - Done when: implemented with per-target ABI tests, or deferral recorded.
- [x] **B2. AX-027 compat bigint boundary** — `src/codegen/runtime_hash_any.rs:923`
  - Exists: `%ArchxBig` type; compat `+ - * // %`, unary `-`, `abs` stop at the i64 boundary.
  - Remains: grow everywhere CPython does (incl. bigint bitwise ops, `abs(i64::MIN)`)
    **or** spec the i64 boundary as the permanent contract with tests pinning it.
  - Done when: boundary implemented or formally specced; differential tests at i64 edges pass.
- [x] **B3. AX-090 PGO acceptance measurement** — `src/main.rs:1173`, `PROBLEM.txt`
  - Exists: PGO generate/use roundtrip built and CI-verified.
  - Remains: measure on a quiet host — confirm or refute the ≥5% `full_tour` gain
    acceptance bar; record the number either way. Code is done; evidence is not.
  - Done when: a recorded measurement (CI run id + %) confirms or formally drops the bar.
- [x] **B4. AX-094 escape-promotion evidence** — `src/codegen/state.rs:333`
  - Exists: region/stack promotion implemented and tested.
  - DONE (evidence): ASan+LSan legs CLEAN (0 leaks) and sanitizer profiles
    CLEAN in fresh runs 53106696304 / 53107879968. Caveat: the TSan
    instrumentation *self-test* (runner clang, 0 Archx targets) flakes
    intermittently — see errors.md item 5; not an escape-analysis issue.
- [x] **B5. AX-098 sanitizer evidence — DONE 2027-01-01 (CI run `53088388322`)**
  - HWASan, ShadowCallStack, UBSan, MSan, TSan, CFI, SafeStack all `STATUS: CLEAN`
    in fresh `ci/logs/*.log`. Re-check per release; nothing to build.
- [x] **B6. AX-115 conformance target ≥95%** — `tests/conformance/baseline.json`
  - Exists: harness + real 3-version matrix (128/139 at Phase 1, runs
    `53099999436` / `53100508563`; ratchet floor was then 92.0863%).
  - DONE 2027-01-01: 135/139 = 97.1% strict, TARGET_MET on 3.11/3.12/3.13
    (integrator runs 53107879968 + 53100508563 lineage; closable probes
    035/044/046/056/095 closed by B6 builder, 060/066 by errors builder).
    Floor capped at 95.0% target. Remaining 4 xfails are deliberate contracts
    (090/091/093/102). Windows-local conformance was 134/139 until the E1
    probe-121 fix (integrator run `53250852981`: ok, 135/4/0).
  - Done when: fresh matrix shows ≥95% strict on 3.11/3.12/3.13, 0 diverged/xpass.
- [x] **B7. Docs system restore (Phase 4)** — `Makefile`, `.github/workflows/ci.yml`
  - Exists: generators in `tools/` (`gen_limitations`, `gen_error_codes`,
    `gen_dialect_matrix`, `grammar_gen`, `gen_tracker`).
  - DONE 2027-01-01 (builder `9eb6b57`, integrator-verified run
    `53112842987`): `docs/` regenerated/restored (`LIMITATIONS.md` +
    `V1_Tracker.md` regenerated; `ERROR_CODES.md`/`DIALECTS.md`/`GRAMMAR.md`
    restored and gate-verified; backlog inputs restored) and the doc-drift
    `--check` gates are back in `make check` + CI — all gate steps green in a
    fully successful `build-and-test`. Known leftovers (not generator
    outputs): some narrative docs referenced by generators/sources
    (`SPEC.md`, `USAGE.md`, …) were not authored; AX-115 tracker entry
    flipped to done by the integrator during integration.

## Recently completed — do not redo

- [x] `any` / `all` — probe `080-sum_any_all` now matches (was [E0502]).
- [x] `reversed()` — probe `064-list_reverse` now matches (was [E0502]).
- [x] list repetition `list * int` — probe `065-list_concat_repeat` now matches (was [E0401]).
  (All three matrix-verified, run `52942303662`; see `built.md`.)

## Verified 2027-01-01 (integrator re-runs `53099999436`, `53100508563`)

- A1-A8: probes matched on CPython 3.11/3.12/3.13 (128 matched / 11 xfail /
  0 diverged / 0 xpass, all integrity checks true); markers removed by builder,
  baseline floor raised 86.3309% -> 92.0863%.
- A9/A10: DECIDED — `std.sys.argv()` API and bare `type()` names kept as
  documented contracts, pinned by tests in `tests/cli.rs`; markers retained
  with clarified reasons (still counted in the 11 xfails).
- B1/B2: formal deferral/interim contracts recorded in `src/ast.rs` /
  `src/codegen/runtime_hash_any.rs`, pinned by tests; full dual-ABI and bigint
  growth remain future redesigns.
- B3: PGO measured (builder +0.00%/+5.26%, integrator re-run +0.00%/+0.00%):
  the blanket >=5% bar is refuted on CI runners; PGO itself verified working.
- Round 2 (B6 + errors builders, integrated at `56e7276` lineage and
  re-verified in runs `53107879968` + `53108784057`): probes
  035/044/046/056/095 closed, 060/066 closed, 091/093 decided as
  `std.fs`/`std.sys` contracts — **135/139 TARGET_MET**, floor 95.0%.
  B4/B6 ticked above; B7 (docs restore) was then completed and
  integrator-verified in run `53112842987` — **no unticked items remain in
  this file.** Windows probe 121 is tracked in `errors.md` E1.
