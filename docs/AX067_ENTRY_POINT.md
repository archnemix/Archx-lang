# AX-067: Module Entry Points and `__name__`

This note defines the multi-file entry-point model implemented for AX-067 and records the
design alternatives that were rejected.

## Semantics

Every module has a statically-known `__name__`:

| Module role | `__name__` | Program entry |
|---|---|---|
| Root of a `bin` build (`archx file`, `archx file --run`, `archx run <module>`, `archx build`) | `"__main__"` | yes |
| Imported module (including bundled `std.*` modules) | canonical dotted module name (`pkg.tools`, `std.math`) | no |
| Root of a library crate (`--crate-type=lib`, `staticlib`, `cdylib`) | its module name (source stem) | no |

Rules:

1. **`__name__` is lowered at parse time.** It folds to the module's static name string, so
   `__name__` in functions, f-strings, guards, and constants is a compile-time literal. No
   runtime global or comparison is emitted for the value itself.
2. **Imported modules keep their top-level initialization.** Top-level statements outside a
   `__main__` guard still run once at startup, dependencies first, through the root's generated
   `main` calling each dependency's `__archx_init_<module>` in topological order (AX-033).
3. **Imported modules skip their `__main__` block.** For a non-entry module, a top-level
   `if __name__ == "__main__":` (or `!=`, either operand order, or negated) is statically
   decided and replaced by the branch that actually runs. A dependency whose only script body
   was that guard therefore synthesizes no init function and costs no startup call. A guard with
   an `else` branch keeps the `else` branch when the condition is false.
4. **Linked modules are not entry modules.** A dependency's user-written `def main()` is an
   ordinary mangled function; it is only an entry point when it is the root of a `bin` build.
   Only a dependency's synthesized script `main` becomes its init symbol.
5. **Root entry selection.**
   - Top-level script statements (after pruning for non-entry modules) are the root's entry:
     the parser synthesizes a `main` that runs them.
   - If the root also defines `main()`, that user function is kept as
     `__archx_user_main` and calls to `main()` in the script are rewritten to it; the script
     body is still the entry and can call it explicitly.
   - If the root has no top-level statements, an explicit `main()` function is the entry.
   - A `bin` root with neither is rejected with a diagnostic that names both ways to provide an
     entry point.
6. **Library crates.** A library crate root is not a program entry, so its `__name__` is its
   module name and a top-level `__main__` guard is dead and elided. Non-guard top-level
   statements, a library root `main`, and top-level statements in a dependency remain `E0304`.
7. **Object cache.** The cache key mixes module role, module identity, crate type, and effective
   `__name__`, so compiling the same file as a `bin` root and later importing it as a dependency
   cannot reuse an object built for the other role.

## CLI

`archx run <module>` is the explicit subcommand form of `archx <file> --run`:

- `<module>` may be a source path (`app.archx.lang`, `pkg/tools.archx.lang`) or a module name
  (`app`, `pkg.tools`). A module name is resolved against the working directory (and `<cwd>/src`)
  using the resolver's `<path>.<ext>` then `<path>/__init__.<ext>` order.
- The working directory is also searchable for package-absolute imports, so
  `archx run pkg.tools` can resolve `from pkg.util import ...`.
- The module named on the command line is the root program entry and gets `__name__ =
  "__main__"`. Exit status is propagated.

## Design alternatives considered

| Option | Safety | Speed / size | Flexibility | Decision |
|---|---|---|---|---|
| **Parse-time constant `__name__` + static guard pruning (chosen)** | Strong: deterministic per module role; no runtime state; guard pruning only for statically folded `__name__` comparisons | Best: zero runtime cost for `__name__`; guard-only dependencies emit no init symbol or call | Covers both dialects and all roles (bin root, dependency, library root) | **Selected** |
| Runtime per-module global `__name__` string (or private constant global) | Safe if qualified per module, but adds relocations/globals and another role-dependent object difference | Extra load + string compare on every guard evaluation; prevents pruning guard-only init | Could allow future mutable `__name__`, not needed by the language | Rejected: overhead and no required flexibility |
| New `ExprKind::ModuleName` lowered in codegen | Safe but touches every AST walk (checker, graft, generics, migration) | Same codegen result as a literal, no gain | More invasive and bug-prone | Rejected |
| Post-parse AST rewrite of literal `"__main__"` | **Unsafe**: cannot distinguish `__name__` from a user literal `"__main__"`; would corrupt comparison/migration tests | n/a | n/a | Rejected |
| Token-stream substitution before parsing | **Unsafe**: lexical rewrite can affect assignment/shadowing/attribute positions; bypasses parser span semantics | n/a | n/a | Rejected |
| LLVM `@llvm.global_ctors` per module instead of explicit init calls | **Unsafe**: constructor order is linker/priority dependent, not the import topological order; runs before the root's `argv` handshake; library objects would execute on load; risk of duplicate/unordered side effects | Avoids explicit calls but adds global ctor tables and startup code in every object | Not controllable per-root | Rejected |
| Separate root `main` plus no dependency Init symbols (inline everything into root) | Safe but loses AX-033 separate compilation | Worse build parallelism and cache reuse; duplicate code | Less flexible | Rejected; existing one-object-per-module model kept |

LLVM-level notes: the selected design keeps the existing explicit `@main` selection (only the
root emits C `main`) and module-qualified hidden/external init symbols
(`@archx_init_<len>_<module>`), with no `llvm.global_ctors`, no weak/interposable init symbols,
and no duplicate side effects. Both `compat` and `native` use the same parser-level `__name__`
and guard rules; dialect semantics only affect the lowered body.

## Measured evidence

- Unit tests: `parser::tests::ax067_*` verify imported `__name__` folds to `pkg.util`, a
  guard-only dependency synthesizes no script main and keeps its user `main` unrenamed, and a
  root keeps its guard/script entry.
- IR measurement (debug compiler, `--emit-ir`): a root importing a guard-only module emitted
  **0** `@archx_init_*` declarations/calls (30 IR lines), while the same graph with one real
  top-level effect emitted exactly **1 declare + 1 call** for that dependency; no
  `global_ctors` appeared in either IR.
- Integration tests: `tests/entrypoint.rs` covers compat and native guards, f-string
  `__name__`, dotted package names, dependency user `main`, root entry selection, library root
  naming, cache role separation, `archx run`, and `archx build`.
- Full regression runs: see the AX-067 final report; all suites except the host's known Zig
  `lld-link` LTO limitation pass.
