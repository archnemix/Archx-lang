# AX-115 CPython conformance matrix

Target: **>= 95.0%** strict pass rate per Python version (matched / all probes; documented xfail gaps count as not passing).

Status: **FAILED**

**Gate failed.** See the issues below; no failure is silently tolerated.

## Per-version results

| Python | Interpreter | Probes | Matched | Xfail | Diverged | Xpass | Invalid | Skipped | Strict pass | Reproducible |
|---|---|---|---|---|---|---|---|---|---|---|
| 3.11 | MISSING | - | - | - | - | - | - | - | - | - |
| 3.12 | MISSING | - | - | - | - | - | - | - | - | - |
| 3.13 | MISSING | - | - | - | - | - | - | - | - | - |

Documented ratchet floor: **92.0863%** per version.

## Cross-version and integrity checks

| Check | Result |
|---|---|
| required CPython versions present | FAIL |
| identical probe set across versions | FAIL |
| CPython reference stdout identical across versions | FAIL |
| Archx stdout identical across versions/toolchain legs | FAIL |
| probe status and failure code identical across versions | FAIL |
| no diverged/xpass/invalid/skipped probes | PASS |
| strict pass rate >= 95.0% on every version | FAIL |
| no regression below documented ratchet floor | FAIL |

## Issues (fail closed)

- no conformance result JSON artifacts were found
- missing CPython 3.11 result (matrix leg failed or did not upload its JSON artifact)
- missing CPython 3.12 result (matrix leg failed or did not upload its JSON artifact)
- missing CPython 3.13 result (matrix leg failed or did not upload its JSON artifact)
