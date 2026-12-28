<!-- Directory overview for `ci/logs/`: latest CI build, test, sanitizer, and benchmark execution logs. -->

# `ci/logs/` — Latest CI Logs

Holds the latest CI logs (`toolchain.log`, `build.log`, `test.log`, `examples.log`, `compile-*.log`, `asan_lsan.log`, `leakcheck.log`, the AX-098 sanitizer logs `ubsan.log`, `msan.log`, `tsan.log`, `hwasan.log`, `cfi.log`, `safe_stack.log`, `shadow_call_stack.log`, `sanitizers-x86.log`, `sanitizers-arm64.log`, and `benchmarks.log`), committed by `.github/workflows/ci.yml`. Logs for profiles that have not run on the matching Linux CI runner are marked `UNAVAILABLE` explicitly rather than claimed clean.
