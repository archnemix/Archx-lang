<!-- Roadmap for the Archx core language up to V1.0.0. The standard library is out of scope until the core is complete. -->

# Archx Core Roadmap (to V1.0.0)

Status: **draft for owner review.** Nothing in this file is decided until the owner approves it.

## 1. What the core must have and do

The core is the language itself, without the standard library.

1. **Source form**: Python-style indentation blocks, `#` comments, UTF-8 source.
2. **Values**: `int`, `float`, `bool` (`True` / `False`), `str`, `None`.
3. **Collections**: `list`, `dict`, `set`, `tuple`.
4. **Names**: assignment and typed/annotated names.
5. **Operators**: arithmetic, comparison, `and` / `or` / `not`, `in`.
6. **Control flow**: `if` / `elif` / `else`, `while`, `for ... in`, `break`, `continue`, `pass`, `return`.
7. **Functions**: one keyword, parameters with defaults, return values, multiple returns through tuples.
8. **Classes**: one keyword, methods, a constructor.
9. **Errors**: one error model (decision needed, see §3).
10. **Modules**: one file is one module; import by name.
11. **Entry point**: a program runs from its main file.
12. **Formatter**: code is formatted automatically when it is run.
13. **Compiler commands**: build, run, check.
14. **Diagnostics**: every error has a stable code and a plain message.
15. **Memory safety**: one model, enforced in both dialects (decision needed, see §3).

Out of the core for now (decide later, not in V1.0.0 unless approved): generators, lambdas/closures, pattern matching, generics, arena regions, SIMD collections, foreign function interface, the adaptive `any` type.

## 2. Parts

Each part: the worker first researches every LLVM method, shortlists them, and records the chosen one with reasons. Then builds, tests, and hands a contract to the manager.

- **Part 0 — Clean base.** Remove the standard library, tests that depend on it, and obsolete gates. Exit: CI runs only the remaining core tests, and the baseline result is recorded in `ci/`.
- **Part 1 — Specification.** Agree keywords, naming, bool rules, error model, memory model, and the dialect difference list. Exit: owner approves a written spec.
- **Part 2 — Front end.** Lexer and parser for the agreed keyword set; automatic formatting on run; file-size and single-responsibility rules enforced.
- **Part 3 — Values and collections.** Types, literals, `list`, `dict`, `set`, `tuple`.
- **Part 4 — Control flow and functions.**
- **Part 5 — Classes and modules.**
- **Part 6 — Errors and memory safety.** The chosen models, enforced in each dialect.
- **Part 7 — Core benchmarks.** Manager runs them against Go, Rust, C, CPython, and Python, three runs each, with machine details recorded in `ci/`.
- **Part 8 — Core V1.0.0.** Stabilise, freeze the spec, then the standard library sub-manager starts.

## 3. Decisions needed from the owner

- **Function keyword**: `def` (Python) or another? Current code accepts `def`, `func`, and `fn`.
- **Variables**: plain `x = 1` with no keyword, or keep `let`?
- **Bool and 1/0**: `True`/`False` are the only bool literals. Do `1` and `0` stay integers only, or may they be used as booleans in conditions?
- **Memory model** (each has trade-offs):
  - *Ownership with compile-time checks* (Rust-like): no runtime cost, catches misuse before running; hardest to learn.
  - *Automatic reference counting* (Swift-like): simple and predictable; small runtime cost on every copy; cycles need special handling.
  - *Tracing garbage collector* (Go/Java-like): easiest to use; runtime pauses and memory overhead; hard to beat C on speed. The repo's earlier design rejected this.
  - *Scope-based cleanup with runtime checks* (closest to the current code): simple and fast; does not fully prevent aliasing bugs.
  - *Regions/arenas*: very fast; lifetime mistakes are easy to make.
  - Proposal: a worker researches these options for each dialect, and the benchmark data decides. The owner chooses the final model.
- **Error model**: exceptions (`try` / `except`) or return-based results (`Result`-style)?
- **Dialect rules**: to be written after Part 1, with the priorities from the charter.
