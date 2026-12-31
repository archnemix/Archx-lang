<!-- How to build, test, and contribute to Archx without breaking its invariants. -->

# Contributing to Archx

**Read `docs/Rules.md` first** — especially §5 (agent/contributor working rules):
search before coding, evidence over claims, generated docs are regenerated (never
hand-edited), no dumps/binaries in the tree, and commit + push when you are done.

## Build & test locally

Requirements: Rust 1.75+ and clang 15+.

```sh
cargo build --release
cargo test                      # unit + integration + conformance (452 tests)
make check                      # every generated-doc / format gate CI runs
./target/release/archx examples/hello.archx.lang --run
```

## The short version of the rules

- Zero external Rust crates; warning-free and clippy-clean (`-D warnings`).
- Every behaviour change ships with tests; every new CPython gap ships as a conformance
  probe with a coded xfail reason (`docs/LIMITATIONS.md` is generated from the probes).
- Record what is **not** implemented, with exact current behaviour, in
  `docs/IMPLEMENTATION_STATUS.md` — never leave it as a silent TODO.
- Heavy/locally-impossible work runs on GitHub Actions under the
  `docs/Workaround.md` policy (≤5 concurrent runners, outputs committed back to
  `ci/logs/` + `ci/out/`, runs triggered by touching `ci/trigger`).
- Secrets are referenced **by name only** (`docs/Secrets.md`); values live in GitHub
  repo Settings and are never committed.
