# AX-115 CPython conformance matrix

Target: **>= 95.0%** strict pass rate per Python version (matched / all probes; documented xfail gaps count as not passing).

Status: **TARGET_MET**

**Target met on every required CPython version.**

## Per-version results

| Python | Interpreter | Probes | Matched | Xfail | Diverged | Xpass | Invalid | Skipped | Strict pass | Reproducible |
|---|---|---|---|---|---|---|---|---|---|---|
| 3.11 | CPython 3.11.18 | 139 | 133 | 6 | 0 | 0 | 0 | 0 | 95.7% | 100.0% |
| 3.12 | CPython 3.12.16 | 139 | 133 | 6 | 0 | 0 | 0 | 0 | 95.7% | 100.0% |
| 3.13 | CPython 3.13.18 | 139 | 133 | 6 | 0 | 0 | 0 | 0 | 95.7% | 100.0% |

Documented ratchet floor: **95.0000%** per version.

## Cross-version and integrity checks

| Check | Result |
|---|---|
| required CPython versions present | PASS |
| identical probe set across versions | PASS |
| CPython reference stdout identical across versions | PASS |
| Archx stdout identical across versions/toolchain legs | PASS |
| probe status and failure code identical across versions | PASS |
| no diverged/xpass/invalid/skipped probes | PASS |
| strict pass rate >= 95.0% on every version | PASS |
| no regression below documented ratchet floor | PASS |

## Documented failures by code

| Code | Meaning | Probes |
|---|---|---|
| `C0001` | compiled output differs from CPython | 2 |
| `E0402` | type mismatch | 1 |
| `E0502` | undefined function | 1 |
| `E0507` | module not found | 1 |
| `E0901` | internal compiler error | 1 |

## Documented gaps (xfail)

| Probe | Code | Reason |
|---|---|---|
| `060-list_append_pop` | `C0001` | arguments to one call are formatted before later ones run, so `print(xs, xs.pop())` shows the post-pop list |
| `066-list_index_count` | `E0901` | internal error: `list.index`/`list.count` reject a list that has no storage slot |
| `090-mod_sys_argv` | `E0402` | deliberate contract: `std.sys.argv()` is the Archx API; Python's `sys.argv` list attribute is intentionally unsupported |
| `091-mod_open_file` | `E0502` | deliberate contract: `open()` is not bundled; use `std.fs` file APIs |
| `093-mod_os_path` | `E0507` | deliberate contract: `os` is not bundled; use `std.fs`/`std.sys` instead |
| `102-misc_type` | `C0001` | deliberate contract (AX-060): `type(x)` prints the bare Archx type name (`int`), not CPython's `<class 'int'>` |

## Provenance

| Python | Interpreter version | Archx | clang |
|---|---|---|---|
| 3.11 | 3.11.18 | 0.9.1 | Ubuntu clang version 18.1.3 (1ubuntu1) (`clang-18`) |
| 3.12 | 3.12.16 | 0.9.1 | Ubuntu clang version 18.1.3 (1ubuntu1) (`clang-18`) |
| 3.13 | 3.13.18 | 0.9.1 | Ubuntu clang version 18.1.3 (1ubuntu1) (`clang-18`) |
