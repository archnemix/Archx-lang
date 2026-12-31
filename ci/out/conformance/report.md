# AX-115 CPython conformance matrix

Target: **>= 95.0%** strict pass rate per Python version (matched / all probes; documented xfail gaps count as not passing).

Status: **BELOW_TARGET**

**Target not met.** The honest strict pass rate is below 95.0% on at least one required CPython version. The documented ratchet floor in `tests/conformance/baseline.json` is 84.1726%; CI fails on any regression or integrity violation and fails the target once that floor reaches the acceptance threshold. xfail gaps are never counted as passes.

## Per-version results

| Python | Interpreter | Probes | Matched | Xfail | Diverged | Xpass | Invalid | Skipped | Strict pass | Reproducible |
|---|---|---|---|---|---|---|---|---|---|---|
| 3.11 | CPython 3.11.18 | 139 | 117 | 22 | 0 | 0 | 0 | 0 | 84.2% | 100.0% |
| 3.12 | CPython 3.12.16 | 139 | 117 | 22 | 0 | 0 | 0 | 0 | 84.2% | 100.0% |
| 3.13 | CPython 3.13.18 | 139 | 117 | 22 | 0 | 0 | 0 | 0 | 84.2% | 100.0% |

Documented ratchet floor: **84.1726%** per version.

## Cross-version and integrity checks

| Check | Result |
|---|---|
| required CPython versions present | PASS |
| identical probe set across versions | PASS |
| CPython reference stdout identical across versions | PASS |
| Archx stdout identical across versions/toolchain legs | PASS |
| probe status and failure code identical across versions | PASS |
| no diverged/xpass/invalid/skipped probes | PASS |
| strict pass rate >= 95.0% on every version | FAIL |
| no regression below documented ratchet floor | PASS |

## Documented failures by code

| Code | Meaning | Probes |
|---|---|---|
| `C0001` | compiled output differs from CPython | 2 |
| `E0401` | operator does not accept these types | 2 |
| `E0402` | type mismatch | 6 |
| `E0403` | wrong number or kind of arguments | 2 |
| `E0502` | undefined function | 3 |
| `E0504` | unknown member | 3 |
| `E0507` | module not found | 2 |
| `E0602` | unsupported collection operation | 1 |
| `E0901` | internal compiler error | 1 |

## Documented gaps (xfail)

| Probe | Code | Reason |
|---|---|---|
| `009-pass_and_truthiness` | `E0402` | `if` requires `bool`; Python truthiness (`if 0:`, `bool([])`) is not implemented |
| `016-func_multiple_return` | `E0402` | `min(seq)`/`max(seq)` accept only `list[int]`/`list[float]`, not a general iterable |
| `035-num_bases` | `E0403` | `int(x, base)` is not implemented |
| `040-num_bool_is_int` | `E0401` | `bool` is not a subtype of `int` (`True + 1` is rejected) |
| `044-str_methods` | `E0504` | `str.title` is not implemented |
| `046-str_replace_find` | `E0504` | `str.count` is not implemented |
| `055-str_strip_chars` | `E0403` | `str.strip(chars)` with an argument is not implemented |
| `056-str_zfill_rjust` | `E0504` | `str.zfill`/`ljust`/`rjust` are not implemented |
| `060-list_append_pop` | `C0001` | arguments to one call are formatted before later ones run, so `print(xs, xs.pop())` shows the post-pop list |
| `064-list_reverse` | `E0502` | `reversed()` is not implemented |
| `065-list_concat_repeat` | `E0401` | `list * int` repetition is not implemented |
| `066-list_index_count` | `E0901` | internal error: `list.index`/`list.count` reject a list that has no storage slot |
| `076-set_ops` | `E0402` | `sorted()` accepts only lists, not sets |
| `077-tuple_basic` | `E0602` | tuple slicing is not implemented |
| `080-sum_any_all` | `E0502` | `any`/`all` are not implemented |
| `090-mod_sys_argv` | `E0402` | Python's `sys.argv` list attribute is not the Archx API (`std.sys.argv()` is a function); attribute access resolves to that function value |
| `091-mod_open_file` | `E0502` | the Python `open()` builtin is not implemented; use `std.fs` file APIs |
| `093-mod_os_path` | `E0507` | Python's `os` module is not bundled; use `std.fs`/`std.sys` where available |
| `095-mod_datetime` | `E0507` | Python's `datetime` module is not bundled; `std.time` provides time functions instead |
| `102-misc_type` | `C0001` | `type(x)` prints the Archx type name (`int`), not CPython's `<class 'int'>` |
| `105-misc_idiom_wordcount` | `E0402` | `sorted()` accepts only lists, not a dict's keys |
| `113-num_augassign_loop_int_promotion` | `E0402` | `+=` with a float right-hand side on an int bound before the loop is a compile error (E0402): the promotion cannot be applied per-iteration, so Archx rejects it and asks for an explicit float binding (`s = 0.0`) |

## Provenance

| Python | Interpreter version | Archx | clang |
|---|---|---|---|
| 3.11 | 3.11.18 | 0.9.1 | Ubuntu clang version 18.1.3 (1ubuntu1) (`clang-18`) |
| 3.12 | 3.12.16 | 0.9.1 | Ubuntu clang version 18.1.3 (1ubuntu1) (`clang-18`) |
| 3.13 | 3.13.18 | 0.9.1 | Ubuntu clang version 18.1.3 (1ubuntu1) (`clang-18`) |
