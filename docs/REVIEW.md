# Archx v1 backlog audit — 34/34 done-marked work orders, verified by execution

**Date:** 2026-11-22 · **Auditor:** Arena agent · **Method:** every item checked against its
backlog acceptance criterion by *running* the CI-built compiler binary (sha256-pinned) and its
output in a local sandbox, plus source/CI-gate inspection. No claim below rests on "the tests
passed once" — each verdict names its evidence.

## Audit environment

| | |
|---|---|
| Host | Linux 6.1.158+ x86_64, Xeon @ 2.60 GHz (2 cores), 3.8 GiB |
| Tools | Python 3.11.2, gcc 12.2.0, clang 22.1.8 (via pypi `ziglang` wheel — sandbox has no clang) |
| Binary (pre-fix audit) | archx 0.9.1, CI run 47545476110, sha256 `14e0f53f…d032` |
| Binary (post-fix verify) | archx 0.9.1, CI run 47559164276, sha256 `124d0717…97d3d` |
| CI gates cross-checked | run 47557964742 (4/4 green): 223 tests, ASan+LSan 11 CLEAN, leakcheck 12 CLEAN, verify-IR 29/0, conformance 78+xfail, reproducibility 20/20 |

## Verdict summary

**31 items: implemented properly. 3 items were done-marked with defects** (AX-002 overflow traps,
AX-023 guarded specialization, AX-027 bigint mixing) — **six concrete bugs found, all six fixed
in this audit and verified against the fixed binary.** One CI-infrastructure bug found and fixed
(records commits silently failing since the clang-bundle change).

## Defects found → fixed → re-verified locally

| # | Severity | Defect | Fix | Verified |
|---|---|---|---|---|
| F1 | **High (soundness)** | Module-level `X: int = "s"` skipped the type check: emitted invalid LLVM IR when read, compiled *silently* when unused | annotation checked against the literal in `codegen/mod.rs` → **E0402** | `X: int = "s"` → E0402 (used **and** unused), both dialects |
| F2 | **High (AX-002 miss)** | `i64::MIN / -1` printed **−9.2e18** (safe-rhs fold computed MIN/1); `i64::MIN // -1` silently returned wrapped MIN | `/` selects exact +2³ = `0x43E0000000000000`; `//` traps "integer overflow"; const folder no longer folds the edge | `/` → `9.223372036854776e+18` (= CPython), `//` → exit 101 trap |
| F3 | **High (AX-002 miss)** | unary `-x` on `i64::MIN` silently wrapped to MIN (`sub i64 0, x`) | `llvm.ssub.with.overflow(0, x)` + trap | traps with "integer overflow" |
| F4 | **Critical (silent wrong answer)** | `s = 0; for x in [1.5, 2.5]: s += x; print(s)` printed **0** (CPython: 4.0) — the int→float promotion replaced the binding in the *loop body's* scope and was popped with it; inside `def` the same idiom panicked; `s = 0.0` + int elements was a compile error — three inconsistent behaviors | promotion lands in the variable's *defining* scope (straight-line + `if` now correct); the loop case cannot be represented by single emission, so it is a **clear E0402** naming the fix (`s = 0.0`) — no silent answer possible | `if` case → 1.5 ✓; `s = 0.0` loop → 4.0 ✓; int loop → E0402 ✓ (probe 113 xfails it) |
| F5 | Moderate (AX-027 acceptance) | `[2**100] + [2]` → E0401 ("list[int] and list[int]" — misleading message too, both rendered `int`) | int side widens element-wise into tagged bigint form (`emit_list_int_to_bigint`) | `[1267650600228229401496703205376, 2]` ✓ both directions |
| F6 | Moderate (undocumented divergence) | compat `-7.0 % 3.0` → **−1.0** (IEEE frem); CPython floor-mod says **2.0** | compat lowers float `%` as frem + sign correction; native keeps frem (documented) | compat 2.0 / −2.0 ✓, native −1.0 ✓ (contract) |

**CI-infrastructure bug:** the clang-bundle base64 (≈111 MB) exceeded GitHub's 100 MB blob limit;
the records push was rejected and the `|| echo` fallback swallowed it — two runs shipped **no**
records commit. Bundle dropped (the sandbox uses the `ziglang` wheel instead); records commits
flow again (verified: `90b17f6`).

## Per-item verdicts (evidence)

| Item | Verdict | Evidence |
|---|---|---|
| AX-001 leaks | ✅ proper | leakcheck reproduced locally: **12/12 targets 0 live blocks**; CI ASan+LSan log 11 CLEAN / 0 ERROR |
| AX-002 overflow traps | ✅ **after F2/F3** | add/sub/mul/pow/const-fold/var all trap (probed); MIN edges + negate fixed & re-probed |
| AX-003 version/docs | ✅ proper | Cargo.toml 0.9.1 == `archx --version` == README; README↔benchmarks sync tool + CI gate exist |
| AX-004 warnings | ✅ proper | `-D warnings` in CI; warnings.log clean |
| AX-005 hygiene | ✅ proper | LICENSE present, no committed ELF/Mach-O/PE |
| AX-006 merge/tag | ✅ proper | tag `v0.9.1` on origin; release binary runs |
| AX-007 conformance | ✅ proper | 119 probes in-repo, harness publishes conformance.md, CI green (was 115; +4 audit probes) |
| AX-008 limitations | ✅ proper | LIMITATIONS.md generated from xfail markers; drift-gated |
| AX-009 IR verify | ✅ proper | CI: 29 modules 0 failures (llvm-as unavailable in sandbox — CI-sourced) |
| AX-010 ForElse | ✅ proper | single representation in ast.rs |
| AX-011 diagnostics | ✅ proper | `--message-format=json` parses (code/severity/span); `--explain E0502` works |
| AX-012 reproducibility | ✅ proper | two local builds **byte-identical**; CI 20/20 |
| AX-013/014 dialect | ✅ proper | IR carries `!archx.dialect`; flags distinct; missing directive → E0100 with fix-it |
| AX-015 def/fn dual-ABI | ✅ proper | compat module called native `pub fn twice` → 42 |
| AX-016 divergence matrix | ✅ proper | DIALECTS.md generated from dialect_rules.rs, CI drift-gated |
| AX-017 check gate | ✅ proper | `archx check --against-python` green locally vs CPython 3.11.2 |
| AX-018 explain-perf | ✅ proper | all 4 constructs produce specific actionable notes |
| AX-019 migrate | ✅ proper | migrated full_tour compiles; output matches the hand-written speed edition |
| AX-020 dialect isolation | ✅ proper | native hello IR: **0** ArchxAny references |
| AX-021 perf gate | ✅ proper | perf_gate.sh green in CI; benchmarks re-run post-fix unchanged |
| AX-022 safety opt-outs | ✅ proper | `@no_boundscheck` removes checks from IR (8→0); compat rejects (E0301) |
| AX-023 guarded specialization | ✅ **after F4** | the `+=` any-promotion miscompile fixed (see F4); homogeneous/heterogeneous outputs now match CPython |
| AX-024 print/repr | ✅ proper | True/list/dict/tuple all byte-match CPython |
| AX-025 range/enumerate/zip | ✅ proper | `list(range(5,0,-1))`, enumerate, zip all match |
| AX-026 while-else/del/global/slice | ✅ proper | all four match CPython |
| AX-027 bigint | ✅ **after F5** | 2**100, 10**40, mixed add match; list concat fixed & re-probed |
| AX-028 unicode | ✅ proper | `len('میں')==3`, indexing, `[::-1]` all match |
| AX-029 manifest | ✅ proper | `archx build` compiled a 2-target project; bad manifest → E02xx |
| AX-030 module graph | ✅ proper | cycle → E0508, missing → E0507, dup → E0505, **namespaces** (util.answer() → 42, class+const → 50, E0510/E0504) |
| AX-031 visibility/mangling | ✅ proper | `archx_fn_<mod>_<name>` symbols; private unreachable (E0510) |
| AX-032 .axi interfaces | ✅ proper | body-only edit leaves .axi hash unchanged |
| AX-033 separate compilation | ✅ proper | content-hash object cache; editing one module recompiled **exactly one** object |
| AX-034 cross-module monomorphization | ✅ proper | `Box[int]` + `dec[T]` graft into the importer, run correctly (14) |

## Safety & memory summary

- **Leaks:** 12/12 leakcheck targets clean locally (exact CI `--wrap` method), re-verified on the
  post-fix binary for the touched paths (full_tour_speed, dict_dynamic, composite).
- **UB/overflow:** every overflow path probed traps; the two silent-wrap edges found are fixed.
- **Miscompiles:** one silent wrong answer found (F4) — eliminated; the loop form now fails loudly.
- **Not reproducible locally:** ASan (no sanitizer runtime for the zig driver) and Rust timings
  (no rustc) — both are covered by the CI records and labelled `[CI]` in docs/VERIFICATION.md.

## Residual known gaps (tracked, not regressions)

- `s = 0; for …: s += <float>` is a compile error (E0402) rather than a promotion — documented in
  probe 113's xfail; closing it needs a pre-pass that promotes the accumulator before the loop.
- 37 conformance xfails remain (docs/LIMITATIONS.md), e.g. try/except, *args/**kwargs, `any`/`all`.
- AX-060-class runtime gaps from earlier sessions (generic-any `list+list`, etc.) unchanged.

## Status after this audit: 34/34 items verified, 6 defects fixed, 223 tests green on 3 OSes (CI run 47559164276).
