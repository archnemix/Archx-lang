<!-- The single roadmap for the Archx core language, from a clean base to V1.0.0. Standard library work starts only after V1.0.0 core is frozen. -->

# Archx Core Roadmap (to V1.0.0)

Status: **draft for owner approval.** Nothing here is final until the owner approves it. This file is the only roadmap; older plans are removed.

## 0. Principles

1. **One way to do each thing.** One keyword per concept; no synonyms.
2. **Familiar names.** Keywords and built-in names follow Python where the meaning matches.
3. **One language, two dialects.** A single syntax. The dialects differ only in the priority order in `MANAGEMENT.md` §6, and in small syntax changes that are needed for speed or flexibility.
4. **Build in thin slices.** Each stage produces something that runs end to end, then widens it. No stage starts until the previous one is green on Linux, macOS, and Windows.
5. **Small, single-purpose files.** Each file has one responsibility. Long files are split before they grow past the limit below.
6. **Measured, not claimed.** Performance claims need benchmark records from the manager (see Stage 15).
7. **Every stage begins with research.** Workers list every way LLVM provides for the feature, shortlist them against the dialect priorities, and record the choice and its reasons before writing code.

**File size guideline (proposal):** target 300–600 lines per file; a file over 1,000 lines must be split unless the owner approves otherwise.

## 1. What the core is

The core is the language itself, without the standard library. It includes:

| Area | Must have |
|---|---|
| Source form | Indentation blocks, `#` comments, UTF-8 source |
| Values | `int`, `float`, `bool` (`True`/`False` only), `str`, `None` |
| Collections | `list`, `dict`, `set`, `tuple` |
| Names | assignment, scope rules, annotations |
| Operators | arithmetic, comparison, `and` / `or` / `not`, `in` |
| Control flow | `if` / `elif` / `else`, `while`, `for … in`, `break`, `continue`, `pass`, `return` |
| Functions | one keyword, parameters with defaults, return values, multiple returns via tuples |
| Classes | one keyword, methods, a constructor |
| Errors | one model (decision in §4) |
| Modules | one file is one module; import by name; one entry point |
| Memory | one model, enforced in both dialects (decision in §4) |
| Tooling | formatter (runs automatically), build / run / check commands, diagnostics with stable codes |

**Not in the core** (decide later; not part of V1.0.0 unless approved): generators, lambdas and closures, pattern matching, generics, arena regions, SIMD collections, foreign function interface, the adaptive `any` type, the standard library, a package manager, an editor server, a debugger.

## 2. Stages

Each stage has an **exit test**: what must be true before the next stage starts. Tests run on Linux, macOS, and Windows through CI, and results are saved in `ci/`.

**Stage 0 — Clean base.** Choose the starting point (see §3). Set up the repository layout, one test runner, the CI pipeline, and the single keyword table. *Exit:* CI runs on three systems and an empty program builds and runs on each.

**Stage 1 — Tracer bullet.** A program that prints one fixed string goes through every stage: source → tokens → tree → IR → native binary. *Exit:* `print("hello")` builds and runs on three systems.

**Stage 2 — Lexer.** Indentation, comments, names, keywords, integer / float / string / bool literals. Invalid input gives a diagnostic with a code. *Exit:* token tests for each literal form and each indentation error.

**Stage 3 — Parser and tree.** Expressions, statements, blocks. *Exit:* parse tests for every construct in §1; every syntax error has a code and a location.

**Stage 4 — Formatter.** One canonical format; runs automatically before `run` and `build`. Output is stable (formatting twice changes nothing). *Exit:* idempotence tests and a check that formatting never changes meaning.

**Stage 5 — Names and types.** Scope rules, name resolution, type checking (static or dynamic per the decision in §4). *Exit:* one test per rule, including each error.

**Stage 6 — Values and operators.** `int`, `float`, `bool`, `str`, `None`; operators; integer overflow behaviour as decided in §4. *Exit:* behaviour tests per value and operator; both dialects covered.

**Stage 7 — Collections.** `list`, `tuple`, `dict`, `set`; indexing and iteration. *Exit:* tests per collection, including out-of-range and missing-key errors.

**Stage 8 — Control flow.** `if`, `while`, `for … in`, `break`, `continue`, `pass`, `return`. *Exit:* tests for each form, including nested loops.

**Stage 9 — Functions.** Definition, parameters, defaults, returns, tuple returns. *Exit:* call tests, default-argument tests, and recursion test.

**Stage 10 — Classes.** Definition, methods, constructor, attribute access. *Exit:* tests for construction, method calls, and attributes.

**Stage 11 — Modules and entry point.** Import by name, one entry point. *Exit:* a two-module program builds and runs; a missing import gives a coded error.

**Stage 12 — Errors.** The chosen error model, end to end. *Exit:* raising, catching, and the uncaught-error output are tested in both dialects.

**Stage 13 — Memory safety.** The chosen model, enforced. *Exit:* tests that each known misuse (use after release, double release, out-of-range access) is rejected or safely trapped in both dialects.

**Stage 14 — Dialects.** Write the dialect rules from the priority lists in `MANAGEMENT.md` §6. The syntax stays one; only the listed differences apply. *Exit:* each difference has a test in each dialect.

**Stage 15 — Benchmarks.** The manager runs the benchmarks against Go, Rust, C, CPython, and Python, three runs each, recording machine details in `ci/`. Each result is compared with the design choice it measures. *Exit:* a recorded benchmark set for each dialect.

**Stage 16 — Core V1.0.0.** Freeze the written specification, close open defects, and tag the release. *Exit:* all stage tests green on three systems; benchmark records in `ci/`; owner approval. Only then does the standard library sub-manager start.

## 3. Starting point

The current compiler (about 109,000 lines, many partial features, and a test suite that depends on removed files) is the main source of confusion. Options:

- **A. Fresh start in place.** Remove the current compiler source, tests, and tools from the branch; keep only the repository shell and CI; build from Stage 0. Old code stays in git history as reference only.
- **B. Fresh start in a new folder.** Build the new core under a new folder while the old one stays in the tree until Stage 16, then remove it.
- **C. Keep and trim.** Keep the existing compiler and remove features outside the core; refactor toward §1.

Recommendation: **A**, because the existing code's design was built for a different goal and mixing it with the new core would keep the confusion you want to remove.

## 4. Decisions

**Decided by the owner (2027-01-02):**
1. **Starting point:** A — fresh start in place (§3). Execution waits for the research roadmap described in §5.
2. **Function keyword:** `def`. Keywords follow Python's names where the meaning matches.
3. **Variables:** plain assignment, `x = 1`, with no declaration keyword.

**Still open (owner to decide, or to be answered by the research roadmap):**
4. **Bool and numbers:** may `1` and `0` act as booleans in conditions, or are they integers only?
5. **Typing:** static types checked before running, dynamic types checked while running, or a mix?
6. **Integer overflow:** trap (stop with an error), wrap around, or grow to any size?
7. **Memory model:** ownership with compile-time checks; automatic reference counting; garbage collection; scope-based cleanup with runtime checks; or regions. Workers research the options and benchmarks decide; the owner makes the final choice.
8. **Error model:** exceptions, or result values that must be handled?

## 5. Next steps

1. Owner's research AI produces its roadmap; owner sends it to the manager.
2. Manager compares it with this roadmap, lists differences, and applies the changes the owner approves.
3. Open items in §4 are answered in that roadmap.
4. Stage 0 (fresh start, option A) begins only after step 2 is approved.
5. PR #5 is updated to match the approved roadmap before any merge.
