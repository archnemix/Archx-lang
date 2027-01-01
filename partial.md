# Partially built — exists, but specific pieces remain

_Last updated: 2027-01-01. Method: conformance probe markers (`# conformance: xfail`),
code comments in `src/`, and committed CI logs. Rule used here: **partial** = a working
version exists but a case/form is missing; **not built at all** = no version exists
(that list is `not-built.md`). 19 of 139 probes carry coded xfails today
(120 match = 86.3% strict; floor 86.3309% in `tests/conformance/baseline.json`).

## Language partials (each names exactly what remains)

| Probe | Exists today | Missing piece |
|---|---|---|
| `009-pass_and_truthiness` | `if` on `bool` | Python truthiness (`if 0:`, `bool([])`) — [E0402] |
| `016-func_multiple_return` | `min`/`max` over `list[int]`/`list[float]` | General iterables (tuple/range/generator) — [E0402], `src/codegen/builtins_scalar.rs:862` |
| `040-num_bool_is_int` | `int`/`float` arithmetic; `bool` separate | `bool` as `int` subtype (`True + 1`) — [E0401] |
| `055-str_strip_chars` | `str.strip()` with 0 args | `str.strip(chars)` with argument — [E0403] |
| `076-set_ops` | `sorted()` over lists | `sorted()` over sets — [E0402] |
| `105-misc_idiom_wordcount` | `sorted()` over lists | `sorted()` over dict keys — [E0402] |
| `077-tuple_basic` | Tuples, indexing, `len` | Tuple slicing (`t[1:]`) — [E0602] |
| `090-mod_sys_argv` | `std.sys.argv()` function API | Python `sys.argv` list-attribute form is a deliberate divergence — [E0402] (decide: keep or support both) |
| `102-misc_type` | `type(x)` prints Archx name (`int`) | CPython repr `<class 'int'>` — [C0001] (decide: deliberate repr or match CPython) |
| `113-num_augassign_loop_int_promotion` | `+=` for ints; `s = 0.0` works | Float promotion of a pre-loop int binding per iteration — [E0402] |

## Subsystem partials (from code comments / logs, not probes)

| Item | Exists today | What remains | Evidence |
|---|---|---|---|
| AX-015 dual-ABI | Module-level dialect resolves ABI | Full per-keyword semantic split / dual-ABI wrapper | `src/ast.rs:243` ("AX-015, partial") |
| AX-027 compat bigint | `%ArchxBig` type exists; growth stops at the i64 boundary for `+ - * // %`, unary `-`, `abs` | Grow everywhere CPython does, or spec the boundary as contract; bigint bitwise ops, `abs(i64::MIN)` | `src/codegen/runtime_hash_any.rs:923` (AX-027) |
| AX-090 PGO | Generate/use roundtrip built and CI-verified (B1) | Acceptance measurement: ≥5% `full_tour` gain not yet confirmed on a quiet host | `src/main.rs:1173`, `PROBLEM.txt` |
| AX-094 escape promotion | Region/stack promotion implemented and tested | Full CI-evidence completion (local ASan link unavailable on some hosts) | `src/codegen/state.rs:333` |
| AX-098 sanitizers | All profiles now run: HWASan/ShadowCallStack/UBSan/MSan/TSan/CFI/SafeStack `STATUS: CLEAN` in fresh run `53088388322` | Keep green; evidence collected 2027-01-01 — this item is effectively done, re-check per release | `ci/logs/msan.log`, `tsan.log`, `cfi.log`, `safe_stack.log`; `src/sanitizer.rs:170` |
| AX-115 conformance | Harness + real 3-version matrix runs (`53087797541`, `53088388322`): 120/139, 0 diverged everywhere | 95% target: needs ≥133/139 matched, i.e. close at least 13 of the 19 gaps | `tests/conformance/baseline.json`, `ci/out/conformance-matrix/report.json` |
| Docs system | Generators in `tools/` kept | `docs/` deleted 2027-01-01 by choice; regenerate from tools and restore doc-drift gates when docs return | `Makefile` check + `ci.yml` notes |

## Not partial-by-accident

- Probe `060-list_append_pop` (eval order) and `066-list_index_count` (E0901 internal
  error) are **wrong behaviour**, so they are tracked in `errors.md`, not here.
- `any`/`all`, `reversed()`, list repeat were partial before and are now **built**
  (see `built.md`).
