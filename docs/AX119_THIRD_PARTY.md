# AX-119: Third-Party Program Validation

Five self-contained, third-party-style Archx programs live under `examples/third_party/`. They are
written in a Pythonic/CLI style rather than as compiler micro-tests, and exercise imports, CLI
argument parsing, file I/O, exceptions, containers, sorting, classes/structs, HTTP framing, and
error paths. Each program has its own `--self-test` and deterministic CLI behavior.

## Programs

| Program | Source | What it validates |
|---|---|---|
| Task tracker CLI | `examples/third_party/cli_tool/taskctl.archx.lang` | TSV persistence with escaping, `argv`, file I/O, classes, sorting by key, `str` methods, exception-to-exit-code mapping, Unicode data round-tripping |
| Strict JSON parser/formatter | `examples/third_party/json_parser/jsonkit.archx.lang` | Hand-written RFC 8259 parser, UTF-8/UTF-16 surrogate escapes, nesting limit, line/column diagnostics, pretty/compact serializers, stdin/file I/O |
| Connect Four game + alpha-beta AI | `examples/third_party/game/connect_four.archx.lang` | Value-semantics board copies, nested `self.cells[r][c] = v` writes, recursion, immutable/mutable struct fields, stdin interaction, deterministic AI |
| CSV sales pipeline | `examples/third_party/data_pipeline/pipeline.archx.lang` | Quoted CSV parsing, row validation and skipped-row reporting, typed summaries, keyed struct sorting, float formatting, text/JSON/CSV renderers via `std.json` |
| Web-ish HTTP/1.1 API core | `examples/third_party/web_server/webish.archx.lang` | Byte-counted Content-Length framing, pipelined requests, percent/UTF-8 decoding, mini JSON parser/writer, router, in-memory CRUD API, 4xx responses |

Usage and exit codes are documented in each source header. `connect_four` declares `Board` as a
`struct` (value layout) because AX-052 made compat `class` declarations reference-counted
Python-style objects; the game's search and tests rely on independent `child = board` copies.

## Compiler and runtime fixes exposed

All fixes are in the current tree and were required for the programs to build, run correctly, and
stay memory-clean on current main:

* **Value-semantics nested lvalues (`src/codegen/place.rs`, `assign.rs`, `methods.rs`, `mod.rs`)**:
  nested index/field assignment (`self.cells[r][c] = player`) and mutating methods on nested
  places (`report.errors.append(...)`, `self.extra_headers.append(...)`,
  `region_map[key].add(sale)`) clone the receiver into an owned temporary, mutate it, and write it
  back into the parent place with normal RAII cleanup.
* **Mutation/loop-scope analysis (`src/codegen/analysis.rs`)**: mutating methods include
  `sort`/`reverse`/`extend`/`insert`, nested field/index writes and mutating method calls mark
  their root variable mutated, and loop variables remain bound after `for`/`enumerate`/`dict.items`/
  `zip`/tuple-unpack loops. Without this, later assignments such as `a = args[i]` failed with
  `E0901: mutated variable 'a' lacked a slot`.
* **Dynamic scalar conversions (`src/codegen/builtins_scalar.rs`)**: `int(any)` and `float(any)`
  dispatch on the `%ArchxAny` tag (bool/int/float/str/bigint) and raise a typed runtime failure
  for unsupported tags instead of performing an invalid unbox. Needed by the JSON/pipeline parsing
  paths.
* **Static aggregate sort stride (`src/codegen/memory.rs`, `sort.rs`)**: compile-time LLVM layout
  for structs (value aggregates and boxed AX-052 one-pointer handles), enums, optionals, results,
  bigints and tuples so keyed sorts over struct elements use the correct payload stride.
* **Loop variable ownership (`src/codegen/loops.rs`)**: native `any` `for` loops zero-initialize
  the shared loop-variable slot before the first drop/function-scope cleanup (fixes a heap
  corruption at `-O1+` when `std.json.__JsonWriter.dump` recursed into nested `any` dicts, which
  broke the pipeline's JSON renderer), and `enumerate`'s function-scoped owning element slot is
  zero-initialized, owned by function scope, and drops the previous iteration's value before each
  store (fixes a leaked long `argv` string when the loop variable was reassigned later).

## Automated tests

`tests/third_party.rs` compiles each example with the freshly built `archx` into an isolated
temporary directory (including an isolated `TMPDIR`/`TEMP`/`TMP` so bundled `std.*` objects are
rebuilt by this compiler rather than reused from an older cache). Each program test checks:

* the exact `--self-test` summary line and exit status;
* golden CLI happy paths (task lifecycle/search/stats, JSON compact/pretty/check, Connect Four
  deterministic human+AI exchange, pipeline text/JSON/CSV/filters, webish health/create/404/413 and
  pipelined CRUD/query);
* representative error paths (usage errors, malformed input, corrupt store, missing files,
  invalid JSON/CSV, bad HTTP framing, missing route/item, oversized body).

Tests skip cleanly when no clang backend is available. Run them with:

```text
cargo test --test third_party
```

The support files in `examples/third_party/support/` are local verification helpers only, never
part of the compiler or runtime:

* `ir_capture_cc.c` transparently captures each module's emitted LLVM IR when set as `ARCHX_CC`
  and forwards to `ARCHX_REAL_CC`.
* `windows_leakcheck.c` replaces the allocator at link time with a live-block counter (the
  Windows fallback for the Linux `--wrap`/ASan leak gates) and reports/exit-fails if any block is
  still live at exit.

## Verification evidence

Run locally on Windows with zig-clang 22.1.8 (`ARCHX_CC` wrapper), current branch:

* All five `--self-test` runs pass: taskctl `36 passed, 0 failed`, jsonkit `61 passed, 0 failed`,
  connect_four `25 passed, 0 failed`, pipeline `42 passed, 0 failed`, webish `53 passed, 0 failed`.
* `cargo test --test third_party`: 5/5 tests pass (happy paths + error paths).
* All five programs compile and pass `--self-test` at `-O0`, `-O1`, `-O2`, and with
  `--sanitizer ubsan` (Archx IR UBSan checks), with no UB diagnostics.
* Leak check: whole-program IR captured for each program, recompiled and linked with
  `windows_leakcheck.c`; all five self-tests and exercised CLI happy paths report
  `LEAKCHECK-WIN: clean (0 live blocks)`, including the pipeline text/JSON/CSV paths with a skipped
  malformed row.
* `cargo clippy --all-targets -- -D warnings` passes; `cargo test --bin archx` passes (149 unit
  tests); `tools/audit_proofs.py` reports `OK`; relevant integration suites (`any_hardening`,
  `ffi`, `generators`, `inheritance`, `nested_closures`, `result`, `stdlib_collections_string_json`,
  `stdlib_io_time`) pass.

### Honest local limits

* **ASan/LSan on this Windows toolchain**: the local zig-clang `x86_64-unknown-windows-gnu` target
  does not link the sanitizer runtimes (`zig: error: unsupported option '-fsanitize=leak'`;
  `-fsanitize=address` fails with undefined `__asan_report_load*/store*`). Local leak evidence is
  therefore the link-time allocation counter above; CI/Linux should continue to run the ASan+LSan
  gate (`tests/cli.rs` / `ci/`).
* **Windows non-ASCII argv**: the Windows CRT `main(int, char**)` exposes arguments in the ANSI
  code page, not UTF-8, so passing non-ASCII characters on the command line to `taskctl` on
  Windows is not a UTF-8 round-trip (valid UTF-8 read from the TSV store, JSON/CSV stdin and files
  works and is tested; `--self-test` checks `chr(233)` unicode escaping). On POSIX argv bytes are
  UTF-8.
* The tests use `--self-test` plus deterministic CLI golden outputs; they do not spawn a real TCP
  socket because `webish` is intentionally a stream-oriented HTTP/1.1 core (stdin request stream →
  stdout response stream).
