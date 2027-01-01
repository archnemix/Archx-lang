# AX-115 CPython conformance matrix

Target: **>= 95.0%** strict pass rate per Python version (matched / all probes; documented xfail gaps count as not passing).

Status: **FAILED**

**Gate failed.** See the issues below; no failure is silently tolerated.

## Per-version results

| Python | Interpreter | Probes | Matched | Xfail | Diverged | Xpass | Invalid | Skipped | Strict pass | Reproducible |
|---|---|---|---|---|---|---|---|---|---|---|
| 3.11 | CPython 3.11.18 | 139 | 127 | 11 | 1 | 0 | 0 | 0 | 91.4% | 99.2% |
| 3.12 | CPython 3.12.16 | 139 | 127 | 11 | 1 | 0 | 0 | 0 | 91.4% | 99.2% |
| 3.13 | CPython 3.13.18 | 139 | 127 | 11 | 1 | 0 | 0 | 0 | 91.4% | 99.2% |

Documented ratchet floor: **92.0863%** per version.

## Cross-version and integrity checks

| Check | Result |
|---|---|
| required CPython versions present | PASS |
| identical probe set across versions | PASS |
| CPython reference stdout identical across versions | PASS |
| Archx stdout identical across versions/toolchain legs | PASS |
| probe status and failure code identical across versions | PASS |
| no diverged/xpass/invalid/skipped probes | FAIL |
| strict pass rate >= 95.0% on every version | FAIL |
| no regression below documented ratchet floor | FAIL |

## Documented failures by code

| Code | Meaning | Probes |
|---|---|---|
| `C0001` | compiled output differs from CPython | 2 |
| `E0402` | type mismatch | 1 |
| `E0403` | wrong number or kind of arguments | 1 |
| `E0502` | undefined function | 1 |
| `E0504` | unknown member | 3 |
| `E0507` | module not found | 2 |
| `E0901` | internal compiler error | 1 |

## Documented gaps (xfail)

| Probe | Code | Reason |
|---|---|---|
| `035-num_bases` | `E0403` | `int(x, base)` is not implemented |
| `044-str_methods` | `E0504` | `str.title` is not implemented |
| `046-str_replace_find` | `E0504` | `str.count` is not implemented |
| `056-str_zfill_rjust` | `E0504` | `str.zfill`/`ljust`/`rjust` are not implemented |
| `060-list_append_pop` | `C0001` | arguments to one call are formatted before later ones run, so `print(xs, xs.pop())` shows the post-pop list |
| `066-list_index_count` | `E0901` | internal error: `list.index`/`list.count` reject a list that has no storage slot |
| `090-mod_sys_argv` | `E0402` | deliberate contract: `std.sys.argv()` is the Archx API; Python's `sys.argv` list attribute is intentionally unsupported |
| `091-mod_open_file` | `E0502` | the Python `open()` builtin is not implemented; use `std.fs` file APIs |
| `093-mod_os_path` | `E0507` | Python's `os` module is not bundled; use `std.fs`/`std.sys` where available |
| `095-mod_datetime` | `E0507` | Python's `datetime` module is not bundled; `std.time` provides time functions instead |
| `102-misc_type` | `C0001` | deliberate contract (AX-060): `type(x)` prints the bare Archx type name (`int`), not CPython's `<class 'int'>` |

## Provenance

| Python | Interpreter version | Archx | clang |
|---|---|---|---|
| 3.11 | 3.11.18 | 0.9.1 | Ubuntu clang version 18.1.3 (1ubuntu1) (`clang-18`) |
| 3.12 | 3.12.16 | 0.9.1 | Ubuntu clang version 18.1.3 (1ubuntu1) (`clang-18`) |
| 3.13 | 3.13.18 | 0.9.1 | Ubuntu clang version 18.1.3 (1ubuntu1) (`clang-18`) |

## Issues (fail closed)

- CPython 3.11: 1 diverged probe(s): 055-str_strip_chars[E0504]
- CPython 3.12: 1 diverged probe(s): 055-str_strip_chars[E0504]
- CPython 3.13: 1 diverged probe(s): 055-str_strip_chars[E0504]
- strict pass rate regressed below documented baseline floor 92.0863%: 3.11=91.37%, 3.12=91.37%, 3.13=91.37%
