<!-- Directory overview for `ci/`: repo-persisted CI logs, LLVM IR outputs, benchmarks, and versioned multi-OS test records. -->

# `ci/` — Persisted CI Outputs & Test History

Auto-updated by `.github/workflows/ci.yml` so build logs, optimized LLVM IR, ASan/LSan verification, the AX-098 sanitizer matrix (UBSan, MSan, TSan, CFI, safe-stack on x86_64 Linux; HWASan + ShadowCallStack on AArch64 Linux), C/Rust/Archx benchmarks, and multi-OS test results can be inspected directly in Git:

- `logs/` — Latest Linux toolchain, build, unit/CLI test, example, ASan+LSan, per-sanitizer (AX-098), and benchmark logs.
- `out/` — Latest generated `.ll`, `-O2` `.opt.ll` IR dumps, example outputs, and `benchmarks.txt`.
- `test-history/` — Per-version test logs across Linux, macOS, and Windows (pruned automatically to retain at most the latest 3 versions).
- `sanitizers.py` / `scs_runtime.c` — AX-098 matrix harness and AArch64 Linux ShadowCallStack runtime (see `docs/AX098_SANITIZERS.md`).
- `trigger` — Touch this file to trigger a CI run without code changes.
