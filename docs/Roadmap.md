<!-- Ordered milestone roadmap for Archx: completed Milestones 1-9.1 and the path to a published 1.0 language. -->
<!-- Renewed 2026-12-31 from the repo audit (docs/REPO_AUDIT.md). Status truth: docs/IMPLEMENTATION_STATUS.md. -->

# Archx Roadmap

Each phase must be **100% implemented, leak-checked, and tested across Linux, macOS, and Windows**
before advancing. "Implemented" means code + tests + CI evidence in this repo — never a README claim
(see `docs/IMPLEMENTATION_STATUS.md` §1 for why this sentence exists).

---

## Completed history (Milestones 1–9.1, v0.1.0–v0.9.1)

| Milestone | Version | Delivered |
|---|---|---|
| 1 | v0.1.0 | Lexer/parser, textual LLVM IR + `clang` driver |
| 2 | v0.2.0 | `bool`, control flow, short-circuit logic |
| 3 | v0.3.0 | Loops, SSA scalars, Suite 1 (`primes`) |
| 4 | v0.4.0 | Safe arrays, bounds-check elision, Suite 2 (`arrays`) |
| 5 | v0.5.0 | SoA structs, `region:` arenas, prefix-SSO strings, ASan+LSan, Suite 3 |
| 6 | v0.6.0 | 1:1 Pythonic syntax, `float`, `class`/`self`, `print`/`input`/`f"…"` |
| 7 | v0.7.0 | Planar SIMD `dict`/`set`, slicing, negative indexing, adaptive `any` |
| 8 | v0.8.0 | Tuples, `T \| None`, `enum`/`match`, 6-suite benchmarks, 5-way showcase |
| 9 | v0.9.0 | Comprehensions, generator folds, PEP 695 generics, zero-heap `lambda`, `zip`, inline `sorted` |
| 9.1 | v0.9.1 | Default params/kwargs, `for…else`, CPython loop-variable scope, `map`/`filter`, tuple sorting |

Since v0.9.1 (implemented and tested in code, **not yet released** — see Phase 0):
compat exceptions + native `Result[T,E]`/`?` (AX-047/048), first-class functions/`Fn[...]`
(AX-049), nested closures (AX-050), `yield` generators (AX-051), inheritance/traits (AX-052),
`*args`/`**kwargs` (AX-054), hardened/sanitizer profiles (AX-097/098), IR-level PGO (AX-090),
escape promotion (AX-094), `archx fmt` (AX-102), `docs/SPEC.md` (AX-114), conformance matrix
(AX-115), third-party programs (AX-119), portable `IoError` (AX-064), entry-point model (AX-067),
numeric semantics (AX-069). Evidence per feature: `docs/IMPLEMENTATION_STATUS.md` §2.

---

## Phase 0 — Release hygiene (before any new feature)

The published-language blockers found by the 2026-12-31 audit. Exit criteria are binary.

- [ ] **Resolve the version mismatch**: bump `Cargo.toml`/`Cargo.lock` to the next release
      (0.9.3, matching `README.md`/`docs/Changelog.md`/`docs/USAGE.md`), update every
      version-labelled doc (`docs/README.md` still says v0.8.0 in places), tag the release,
      and publish binaries as **GitHub Release assets** (Linux/macOS/Windows, with sha256) —
      never as committed blobs in the tree (the retired `ci/out/archx-linux.base64`).
- [ ] **Install story**: one-command install for end users (release binary download +
      `cargo install` path documented), verified from a clean machine/CI job. Today only
      "build from source with Rust + clang" exists.
- [ ] **Repo hygiene gates that already exist stay green**: `make check`, binary scan,
      test-count gate, generated-doc gates, `archx fmt --check`, 3-OS CI with logs committed
      back (`ci/logs/`, `ci/out/`), ≤5 concurrent runners.
- [ ] **Missing community files**: `CONTRIBUTING.md`, `SECURITY.md` (created 2026-12-31 —
      keep them accurate), issue templates once the repo is public-facing.

## Phase 1 — v1.0 criteria (feature-complete, honest conformance)

v1.0 is a promise that nothing in §2 of `IMPLEMENTATION_STATUS.md` regresses and that every
§3/§4 gap is either closed or explicitly carried into 1.0's documented limitations.

- [ ] **Close or formally defer the 7 partial AX items** (AX-015 dual-ABI split, AX-022
      block-level safety decorators, AX-027 bigint bitwise/`abs` promotion, AX-090 PGO
      acceptance measurement, AX-094/AX-098 CI-evidence completion, AX-115 ≥95% conformance).
      Each closes only with tests + CI logs, per Rules §5.
- [ ] **Conformance**: 120/139 (86.3%) → agreed 1.0 target (the AX-115 ratchet floor is
      86.3309%, target 95% unmet). Cheapest honest wins first: `str.title/count/zfill/ljust/rjust/strip(chars)`,
      `int(x, base)`, `min/max` over general iterables, `sorted()` over dict keys/sets,
      tuple slicing, truthiness, `bool <: int`, `open()`, `os`/`datetime`, eval order, `type(x)` repr.
- [ ] **Compat-exceptions limits decided**: exception chaining, custom exception classes in
      the matcher, traceback source excerpts — implement or document as permanent dialect
      divergences in `docs/SPEC.md` §22.
- [ ] **Compat bigint boundaries decided**: `+ - * // %` growth vs. documented `i64` stop
      (AX-027) — either grow everywhere CPython does or spec the boundary as contract.
- [ ] **Spec freeze**: `docs/SPEC.md` + `docs/GRAMMAR.md` versioned with the release;
      dialect matrix (`docs/DIALECTS.md`) generated, never hand-edited.
- [ ] **Stdlib completeness pass**: audit `std.*` against the Python modules users expect
      (`os.path`, `datetime` probes 093/095 are currently xfails — bundle them or document
      the Archx-native replacements as the supported API).

## Phase 2 — Tooling a published language is expected to have

- [ ] **LSP server** (`textDocument/*` basics: diagnostics with codes, hover signatures,
      go-to-definition via the resolver) — today there is no editor integration at all.
- [ ] **Debugger story**: at minimum DWARF/CodeView-friendly `-g` output verified with
      `gdb`/`lldb`/`winpty` basics; a real `archx` debug adapter is post-1.0.
- [ ] **Incremental rebuilds**: AX-036 (query-based rebuild + `build --watch`) stays
      **blocked/deferred** until Phase 1 closes; the AX-033 object cache is the interim.
- [ ] **Package ecosystem**: remote registry/index design (signing, yank, semver policy),
      `archx add` beyond local paths, lockfile format documented and frozen for 1.0.
- [ ] **Docs site**: generated HTML from `docs/` (LANGUAGE/USAGE/SPEC/ERROR_CODES) with
      versioned releases; `archx explain <code>` already provides the error-code source.
- [ ] **REPL/interpreter mode** decision: implement a `archx repl` or record why compiled-only.

## Phase 3 — Language growth after 1.0 (only with Phase 1 green)

- [ ] **Concurrency model**: the largest missing piece of any modern language — no threads,
      no `async` (0 hits in `src/`). Requires a memory-model spec section first (SPEC §20),
      then threads + synchronization primitives in stdlib, TSan multi-threaded corpus.
- [ ] **Remaining Pythonic surface**: truthiness semantics (probe 009), `bool <: int`
      (probe 040), `open()` builtin (probe 091) — each needs a dialect decision, not a hack.
- [ ] **Performance**: PGO acceptance (AX-090), LTO+PGO matrix, escape-promotion extension
      (AX-094 limits), file-size debt: 39 `src/` files exceed the Rules ~1,100-line guideline
      (largest `runtime_any_ops.rs` 3,972 lines) — split opportunistically per feature,
      never in a big-bang refactor; AX-071 (workspace split) only after Phase 1.
- [ ] **Governance**: RFC process for syntax changes, deprecation policy, LTS/release cadence,
      `CHANGELOG.md` at repo root generated from `docs/Changelog.md`.

## Explicitly not on the roadmap

- A garbage collector, exception unwinding via LLVM EH tables, and `fast-math` — rejected by
  design (`docs/SPEC.md` §10/§20); `-ffp-contract=off` stays.
- Committing build outputs (binaries, base64 blobs, IR dumps beyond the CI-recorded
  `ci/out/` set) to the source tree.
