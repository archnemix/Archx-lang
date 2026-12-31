<!-- Complete user manual and language reference for everything built in Archx through v0.9.1 (AX-046). -->

# Archx Language & Usage Guide (`v0.9.1`)

> For a compact, current-language reference (syntax, types, safety rules, and Python/C/Rust
> comparison), see [`LANGUAGE.md`](LANGUAGE.md). For the latest audit and safe LLVM optimization
> research, see [`AUDIT_AND_OPTIMIZATIONS.md`](AUDIT_AND_OPTIMIZATIONS.md).

Archx gives you **1:1 Pythonic syntax, zero-heap tuples & unpacking, stack-inline `T | None` optionals, algebraic `enum` sum types, exhaustive `match`/`case`, Planar SIMD `dict`/`set`, slicing, smart two-tier adaptive typing (`any`), and standard console I/O** (`def`, `class`, `def __init__`, `enum`, `match`/`case`, `dict`, `set`, `xs[a:b:step]`, `xs[-1]`, `range`, `enumerate`, `f"..."`, `print(..., sep=..., end=...)`, `input()`, `float`, `list[T]`) compiled directly to **native machine code via LLVM IR (`clang -O2`)** with **zero garbage collector**, **transparent AoS-to-SoA SIMD**, **16-byte prefix-SSO strings**, and **scoped `region:` bump arenas**.

---

## 1. Prerequisites & Building the Compiler

Archx requires:
- **Rust** `1.75+` (`cargo` and `rustc`)
- **Clang** `15+` (`clang` on `PATH`, or pointed to via `ARCHX_CC=/path/to/clang`)

Build the release compiler binary:

```sh
cargo build --release
# Binary is at ./target/release/archx (or target\release\archx.exe on Windows)
```

---

## 2. Command-Line Usage (`archx`)

### Valid source extensions

Every Archx source file must use one of four double extensions:
- `.archx.lang` (canonical)
- `.archx.lg`
- `.ax.lang`
- `.ax.lg`

The extension is only a hint for editors. It does **not** choose the language contract — see below.

### Declaring the dialect (required)

Archx has two contracts and a module must state which one it wants. The declaration is the **first
line** of the file:

```
# archx: dialect=native, version=1
```

* `dialect=native` — documented Archx semantics: trapping `i64` `int`, UTF-8 byte strings, IEEE
  `frem`, static dispatch, `struct`, `Result[T, E]` + `?`.
* `dialect=compat` — byte-identical stdout to CPython 3.12+: arbitrary-precision `int`, Unicode
  code-point strings, Python `%`/truthiness/`repr`.

A module **without** this line is a compile error (`E0100`) — the compiler never guesses, because a
program whose behaviour depends on a compiler default is not reproducible. A malformed or
unsupported directive is `E0101` and names the offending field.

Exactly **one** directive is allowed. A second one is `E0101` even when the two agree: the first line
chooses the contract, and silently ignoring the second would compile the module against a contract that
appears nowhere in the result. When a module has no directive *and* uses a construct only `native`
provides (`struct`, `enum`, `region:`, `pub fn`), the `E0100` message suggests the exact line to insert
— a fix-it is only offered when it is provably right, because users paste them.

`--dialect compat|native` overrides a directive that is present; it cannot substitute for a missing
one:

```sh
archx examples/pythonic.archx.lang --dialect compat --run
```

The chosen contract is recorded in the emitted IR, both as a comment and as an LLVM module flag, so
an object file can be attributed to a contract without the source:

```
; archx.dialect=native version=1 source=directive
!llvm.module.flags = !{!0, !1}
!0 = !{i32 1, !"archx.dialect", !"native"}
!1 = !{i32 1, !"archx.directive_version", !"1"}
```

Behaviour bit `1` (`Error`) means linking a compat module against a native one is an error rather
than a silent choice between two incompatible `int` definitions.

### Defining functions: `def`, `fn`, and `pub fn`

Both function keywords are accepted in either dialect; the **module dialect** decides the calling
contract (ABI), not the keyword. `def` is the idiomatic compat spelling, `fn` the native one, and
`func` remains a synonym for `def`:

* `dialect=compat` — every function uses Pythonic call semantics: dynamic dispatch, boxed `any`
  arguments, defaults, and `None` results.
* `dialect=native` — every function is statically typed: explicit locals, static dispatch, and a
  direct `fastcc` symbol call with **no wrapper cost** on internal calls (the AX-021 perf gate
  verifies this).

Prefixing `fn` with `pub` marks a native symbol for export to other modules:

```archx
# archx: dialect=native, version=1
pub fn add(a: int, b: int) -> int:
    return a + b
```

A `pub fn` generates the fast native symbol; typed cross-module calls work through the module
graph (including a compat module calling a typed native `pub fn`). A separate boxed/dual-ABI
wrapper for fully dynamic cross-dialect signatures is still future polish. `pub` is a modifier
before `fn`, `class`/`struct`, `enum`, and module constants; elsewhere it is an ordinary
identifier.

### CLI commands & flags

`-O <0|1|2|3|s>` selects the `clang` optimisation level (default `-O2`). Every level is
behaviour-preserving: the suite asserts identical stdout across `-O0`…`-O3`, and the bounds/overflow
checks survive all of them (`docs/OPTIMIZATION_AB.md` records why `-O2` is the default, and why
`-ffast-math` and `-march=native` are not options).

```sh
# 1. Compile to native executable in current directory (e.g. ./pythonic or .\pythonic.exe):
archx examples/pythonic.archx.lang

# 2. Compile to a custom output path (-o refuses to overwrite the input source file):
archx examples/pythonic.archx.lang -o build/app

# 3. Compile and immediately execute (propagating stdin/stdout and exit code):
archx examples/pythonic.archx.lang --run

# 4. Print the generated textual LLVM IR to stdout without invoking clang:
archx examples/pythonic.archx.lang --emit-ir

# 5. Show help or compiler version:
archx --help
archx --version

# 6. Machine-readable diagnostics (one JSON object per line on stderr):
archx examples/pythonic.archx.lang --message-format=json

# 7. Explain an error code, or list every code:
archx explain E0402
archx explain

# 8. Rewrite a compat (or plain-Python) module as native-dialect source:
archx migrate --to=native examples/comparison/full_tour.py --output full_tour_native.archx.lang
archx migrate --to=native my_script.py            # prints to stdout

# 9. Manage local project dependencies (AX-043):
archx add util@^1.2                                # resolve, vendor, write archx.lock, edit archx.toml
archx build --offline                              # build using only archx.toml + archx.lock + vendor/

# 10. Library outputs (AX-045; see section 16):
archx mathlib.archx.lang --crate-type=staticlib -o libmathlib.a   # + mathlib.symbols.json
archx mathlib.archx.lang --crate-type=cdylib -o libmathlib.so
archx libroot.archx.lang --crate-type=lib -o libroot.axlib        # archive with .axi interfaces

# 11. Cross-compilation and target triples (AX-046; see section 17):
archx target list                                   # x86_64-linux, aarch64-linux, x86_64-windows, arm64-macos
archx app.archx.lang --target=x86_64-windows -o app.exe
archx app.archx.lang --target=arm64-macos --sysroot /path/to/sdk -o app-macos

# 12. Project commands and profiles (AX-101; see "Projects" below):
archx build --profile release                      # target/release/<bin>
archx test                                         # discover + run tests under tests/
archx run -- --flag value                          # build + run the project binary, forwarding args
archx run --bin tool -- --flag value               # select a target in a multi-target project
archx clean [--profile release]                    # remove target/ and .archx-obj/ only
```

### Link-time optimization: `--lto=thin|full|off` (AX-035)

By default (`--lto=off`) every module compiles to a finished object file and the linker is the only
stage that sees more than one module — calls across modules stay real calls. With `--lto=thin` or
`--lto=full` each module is emitted as LLVM *bitcode* instead, and the link runs the LTO pipeline
over the whole program: cross-module inlining, then internalization of every symbol the entry
point does not need exported (exported Archx symbols are emitted with `hidden` visibility in the
IR for exactly this pass — clang's own `-fvisibility` never reaches IR input). `thin` partitions
the cross-module work so it parallelises; `full` optimizes the merged module as one unit.

```sh
archx src/main.ax.lang --lto=thin -o app
archx build --lto=full                       # the flag works for `archx build` too
archx src/main.ax.lang --lto=full --emit-opt-ir   # also writes app.opt.ll — the post-LTO module
```

`--emit-opt-ir` writes the *post-LTO* optimized IR next to the binary (`app.opt.ll`), which is
where cross-module inlining is visible — the same `.opt.ll` convention CI uses. It requires
`--lto=full`: ThinLTO produces one module per partition, so there is no single post-LTO module to
write, and `--lto=thin` is refused with `E0001` before the toolchain runs. The whole-program module
exists only inside the linker's LTO pipeline, so the artifact comes from a second link that mirrors
the real one's flags (opt level, target, profile, PGO, manifest `link-libs`/`link-paths`). The
driver asks the linker for that module instead of guessing a version — what an `ld.lld` accepts is
the only capability test that cannot go stale against a vendor build:

1. `-Wl,--lto-emit-llvm` — the documented switch, added in lld 19; it writes the post-optimization
   module to the `-o` path and stops before codegen, so it is a separate link.
2. `-Wl,--save-temps=precodegen` — the same pre-codegen module through lld's `-save-temps` stage
   filter, which lld 15..18 already implements (CI's pinned clang/lld **18.1.3** takes this
   branch). The driver links into a private temporary directory, copies the one
   `.precodegen.bc` out, and deletes the directory, so no throwaway binary or bitcode survives
   the build. More than one pre-codegen module (a non-default `--lto-partitions`) is refused by
   name rather than silently picking one.

lld's older `--plugin-opt=emit-llvm` is deliberately unused: on lld 18 and earlier it fires after
internalization but *before* import and inlining, so the artifact would look like the post-LTO
module while still containing every un-inlined callee.

The bitcode is rendered to text by `clang -S -emit-llvm`, then by `llvm-dis` or `opt -S` from the
*same* LLVM installation (searched as `PATH` name, `llvm-dis-<clang major>`, clang's own directory,
and the `bin` sibling of `clang -print-resource-dir`); nothing is installed and nothing is
downloaded.

The artifact is a **Linux artifact**: only `ld.lld`'s ELF driver implements either switch — Apple's
ld64 has no equivalent, and lld-link *ignores* `--lto-emit-llvm` (verified on CI: it warns
"ignoring unknown argument" and links a normal PE). There the driver fails with an explicit error
naming both switches rather than silently skipping the artifact, while the `--lto` build itself
works on all three platforms. An LTO link needs a bitcode-aware linker: `lld` on Linux, LLVM's
`lld-link` on Windows; the compiler installs nothing and says so if the link fails. LTO never
changes observable behaviour — the test suite runs the same program through `off`/`thin`/`full` and
asserts identical output.

### `archx migrate --to=native` (AX-019)

The migrator parses a compat-dialect module (a plain `.py` file works — no directive needed) and
re-emits it as canonical native source: `def` → `func`, `class` → `struct` (pure `self.x = x`
`__init__` boilerplate folds into the field list), first bindings gain `let`, `for i in range(n)`
becomes `for i in 0..n`, annotations respell (`list[int]` → `[int]`, `tuple[a, b]` → `(a, b)`),
and value-position `range`/`enumerate`/`zip` materialize as comprehensions. The migrated
`examples/comparison/full_tour.py` compiles and runs byte-identical to the hand-written speed
edition.

The rewrite is syntax; the **report on stderr** is the semantics. Each note points at a source
location whose meaning changes under the native contract — `True` prints as `true`, string
indexing counts bytes not code points, big ints trap instead of widening, a type-changing rebind
is boxed as `any` — so the reader reviews deltas instead of discovering them in production.

### Modular arithmetic: `wrapping_add`, `wrapping_sub`, `wrapping_mul`

`int` traps on overflow; that is the point — a wrapped value is a wrong answer with no signal. But
hashing, PRNGs, checksums and bit-mixing genuinely mean modular arithmetic, so there is an explicit way
to ask for it:

```python
# archx: dialect=native, version=1
def hash_step(h: int, byte: int) -> int:
    return wrapping_add(wrapping_mul(h, 31), byte)

def main():
    print(wrapping_add(9223372036854775807, 1))   # -9223372036854775808
```

Three properties make this an opt-out rather than a hole in the guarantee:

* **It is native-only.** A `compat` module promises CPython's arbitrary-precision `int`, where wrapping
  would be a wrong answer, so the compiler rejects the name there with `E0802` instead of complying.
* **The artifact records it.** Emitting any `wrapping_*` sets `archx.wrapping = "true"` in the IR
  module flags, so a binary that may wrap is identifiable without its source.
* **It is local.** Only the operations you wrap can wrap; the rest of the program keeps trapping.

Constant operands are folded with the same modular semantics, so `wrapping_add(MAX, 1)` costs nothing
at run time.

### Safety opt-outs: `@archx.boundscheck(False)`, `@archx.negative_index(False)`, `@archx.overflow(assume)`

Native-dialect functions may sign away individual safety checks with decorators (AX-022). Each
opt-out requires an `@archx.unsafe("reason")` marker on the same function — the reason is the
proof obligation, and it is recorded in the build:

```archx
# archx: dialect=native, version=1
@archx.unsafe("i < n and n == len(xs) at the call site")
@archx.boundscheck(False)
@archx.overflow(assume)
fn sum_fast(xs: list[int], n: int) -> int:
    acc = 0
    i = 0
    while i < n:
        acc = acc + xs[i]
        i = i + 1
    return acc
```

* `@archx.boundscheck(False)` removes the runtime index-in-range compare+branch on array reads
  and writes in that function. Compile-time out-of-range constants still error. (Dynamic *tuple*
  indexing keeps its trap through the switch's default label, which is free — only the redundant
  pre-check is removed.)
* `@archx.negative_index(False)` treats every index as-is: `xs[-1]` no longer means the last
  element (a negative *constant* is a compile-time error, since wraparound is off).
* `@archx.overflow(assume)` lowers `+`, `-`, `*` and `**` to plain wrapping ops with no trap and
  no `nsw` — a violated assumption wraps two's-complement (defined), it is never UB. Allocation
  sizes and the `abs(i64::MIN)` corner guard stay checked regardless.

The compat dialect rejects all of them with `E0802` (a compat module promises CPython semantics).
Every opt-out is recorded in `archx.safety_optouts` in the module's IR flags and in
`<output>.opt-outs.json` next to the binary, so the trade is auditable from the artifact. A
missing or empty `@archx.unsafe` proof is `E0803`.

### Diagnostics and error codes

Every error carries a stable code, printed as `error[E0402]: …` with the source line and a caret:

```
error[E0402]: type mismatch: expected `int`, found `str`
  --> demo.archx.lang:3:14
   |
 3 |     x: int = "hello"
   |              ^
```

The code is the part to script against: messages get reworded, codes do not. `--message-format=json`
turns that report into one object per line, which is what editors and build systems should consume:

```json
{"code":"E0402","severity":"error","message":"type mismatch: expected `int`, found `str`","summary":"type mismatch","file":"demo.archx.lang","line":3,"column":14,"internal":false}
```

`internal: true` means the `E09xx` range: the compiler broke an invariant. Those are Archx bugs and
the message says so. The full registry — one entry per code, each with an explanation — is
[`docs/ERROR_CODES.md`](ERROR_CODES.md), generated from the compiler itself.

### Finding what costs time (`archx explain-perf`)

Archx keeps values unboxed whenever it can prove one type per binding. When it cannot, the value becomes
`%ArchxAny` and every read pays a tag check. `archx explain-perf` shows where that happens, before you
run anything:

```console
$ archx explain-perf demo.archx.lang
note[perf-any]: `xs = [1, 'a']` — mixed element types int + str
  --> 5:10
   = why: a list literal with two element types cannot be `[int]` or `[str]`; it becomes `[any]`, so
     every read is a tag check and every element is boxed
   = fix: keep one element type per list (`xs: [str]` with `['a', 'b']`), or hold the two shapes in a
     tuple (`(1, 'a')`) if the position — not the type — is what distinguishes them
```

Tiers, from cheapest to most expensive: `static` (unboxed, vectorizable), `iterator` (closed-form
`range`, zero per-iteration work), `any` (boxed, tag dispatch), `heap` (allocated per value), `unwind`
(crosses a `region:` boundary and must be promoted). `--min-tier=heap` shows only the last two.

Points worth knowing:

* **A note always carries a rewrite.** If there is no better way to write the construct, the tool is
  silent — it never just says "slow".
* **No fix-it removes a check.** Bounds checks, overflow checks, and ownership rules stay; the notes
  change representation, never checking.
* **It is front-end only** — no clang, no linking — so it is fast enough for a save hook and works on a
  file that does not compile yet.
* `--message-format=json` emits one object per note with `tier`, `message`, `why`, and `fix`, the same
  shape as a diagnostic, so an editor can render cost notes like errors.
* The tier counts end each run (`351 expression(s) classified: 335 static, 12 iterator, 4 any`), so a
  refactor's effect on the whole module is visible in one number.

### Checking a module against CPython (`archx check --against-python`)

A compat module keeps **Pythonic syntax and readability** — and because line 1 is the dialect
directive, which Python reads as a comment, CPython can run the same source too. That is what lets
the compiler answer the only question that really matters about a compat module (Archx is not Python
and does not aim to replace it; the CPython run is a *conformance gate*, nothing more):

```console
$ archx check --against-python demo.archx.lang
ok      demo.archx.lang
        matches Python 3.12.1
```

It compiles the file, runs the binary and `python3` on the same bytes, and compares **stdout** byte for
byte. When a line differs, it says where and, when the difference is one the dialect matrix predicts,
which rule explains it:

```console
$ archx check --against-python overflow.archx.lang
FAILED  overflow.archx.lang
        stdout differs at line 2:
          python3: 9223372036854775808
          archx:   archx runtime panic: integer overflow
        this looks like the `int overflow` divergence; run `archx --dialect-matrix` for the contract
```

A difference that **no** rule predicts is reported as a conformance bug, not excused:

```console
        no dialect rule predicts this difference, so it is a conformance bug
```

Points worth knowing:

* **Directories work.** `archx check --against-python tests/conformance` checks every probe; it is the
  same gate the test suite runs, available to users.
* **Only stdout is judged.** The exit code and stderr are *reported but not compared*; compat
  modules that raise print a traceback on stderr and exit 1 while caught exceptions compare stdout
  exactly (uncaught traceback fidelity is covered by `tests/exceptions.rs`).
* **A file without a directive is compiled as `compat`**, and the report says so — the check never
  implies a module declared a contract it did not.
* **Known gaps stay green.** A `# conformance: xfail <reason>` marker on line 2 (the same marker the
  probes use) turns an expected difference into `xfail`, and a marker that starts matching now
  **fails** as stale. Exit codes: `0` all agree, `1` a divergence or compile failure, `2` nothing could
  be compared — so a machine without `python3` cannot turn the gate into a passing no-op.
* **`--format=junit --output=report.xml`** writes a JUnit report, which every CI system renders and
  which distinguishes `skipped` from `passed` natively.

### Projects: `archx build` and `archx.toml`

`archx <file>` compiles one module; `archx build` compiles a *project*. It reads `archx.toml` from
the current directory (or `--manifest-path <dir|file>`) and compiles every target into
`target/<profile>/`:

```console
$ archx build
compiled `src/main.archx.lang` -> `target/dev/hello`
built `hello` v0.1.0 — 1 target(s) -> `target/dev`
```

```toml
[package]
name = "hello"                        # required; names the binary of a single-target project
version = "0.1.0"                     # optional (default "0.0.0")
dialect = "compat"                    # optional: every target must declare this dialect (E0102)
opt = 2                               # optional: 0, 1, 2, 3 or "s" (default 2)
targets = ["src/main.archx.lang"]     # optional: default discovers `src/` recursively, then the root
                                      # (auto-discovery keeps sources with an entry; explicit entries are built as listed)
libs = ["m", "helper"]                # optional: extra link libraries (`-l<name>`, AX-044)
lib_dirs = ["lib"]                    # optional: linker search directories (`-L<dir>`, AX-045)

[profile.release]                     # `archx build --profile release` -> target/release/
opt = 3

[dependencies]                        # semver requirements resolved by `archx add`
util = "^1.2"
fmt = "~0.4.0"
```

Rules for dependencies (AX-043):

* **`archx add <name>[@<requirement>]...`** resolves the full graph against the local registry
  (`ARCHX_REGISTRY`, else `<project>/registry/`, else `~/.archx/registry/`), vendors every selected
  package under `vendor/<name>/<version>/`, writes the deterministic `archx.lock` with a SHA-256
  checksum per vendored tree, and records the root requirement in `archx.toml`. Requirements may be
  `*`, exact (`1.2.3`), caret (`^1.2`), tilde (`~1.2.3`), or comma-separated comparators
  (`>=1.0, <2.0`).
* **Resolution picks the highest version satisfying every constraint** on a package, includes
  transitive dependencies, and reports dedicated codes: `E0209` package not in the registry,
  `E0210` invalid requirement or package name, `E0211` version conflict, `E0212` dependency cycle.
* **`archx build` never consults the registry.** It verifies `archx.lock` against `archx.toml`
  (`E0213` when the lockfile is missing, stale, or has extra/mismatching entries), checks every
  vendored tree's checksum (`E0214` when edited or missing), and adds the vendored package roots to
  module resolution after the importing file and project root. `--offline` makes that contract
  explicit and builds from `archx.toml` + `archx.lock` + `vendor/` alone.
* **Project sources shadow vendored packages**: an import is looked up next to the importer and in
  the project root before the vendored roots.

Rules worth knowing:

* **Targets build in manifest order** (or sorted discovery order) and the build stops at the first
  module that fails, so the error shown is always the first one. When `[package] targets` is
  omitted, auto-discovery considers every source under `src/` but keeps only candidates that
  define an entry (`main` / top-level script), so library-only helper modules imported by
  `src/main.archx.lang` are not built as broken standalone binaries; list `targets` explicitly to
  build library-only files or force every listed target to be built.
* **One target names the package** (`target/dev/hello`); several targets keep their source stems
  (`target/dev/main`, `target/dev/tool`).
* **Profiles.** Built-in profiles are `debug`, `release`, `hardened`, `pgo` and `bolt`; `dev` is
  the legacy default and builds `-O2` without extra flags. Selecting a built-in produces
  `target/<profile>/`; `[profile.<name>] opt = ...` (or `--profile <custom>`) still overrides a
  profile's optimization level, and `-O` on the command line overrides everything. Unknown profile
  names are `E0001` (only built-ins, `dev`, and `[profile.*]` tables in the manifest are accepted):

  | Profile | Default flags (validated per target) |
  |---|---|
  | `debug` | `-O0 -g` (optimization off; debug line info requested) |
  | `release` | `-O2` (the measured safe baseline; `-O3`/`--lto` stay explicit) |
  | `hardened` | `-O2 -fstack-protector-strong`, `-fsanitize=undefined -fsanitize-trap=undefined` (trap mode, no runtime), plus target-appropriate `-fcf-protection=full` on x86, and Linux ELF `-fstack-clash-protection -fPIE` / `-pie -Wl,-z,relro,-z,now` |
  | `pgo` | `-O2 -fprofile-instr-use=<profdata>`; requires `pgo/default.profdata` (or `ARCHX_PGO_PROFILE`) and fails clearly when absent |
  | `bolt` | `-O2 -Wl,--emit-relocs` then `llvm-bolt`; Linux x86-64 ELF only, requires `llvm-bolt` (`ARCHX_BOLT`) and `pgo/bolt.fdata` (or `ARCHX_BOLT_PROFILE`) |

  Hardened never enables fast-math, `-march=native`, or any bounds/overflow-check bypass; all
  profile extra compile flags join the `.archx-obj` cache key so hardened/PGO/debug objects never
  collide with default objects.
* **`archx run`** without a positional argument builds and runs the project's selected target:
  a single-target project uses its package binary; a multi-target project defaults to a unique
  `main` target and otherwise requires `--bin <name>` (or `archx run <target|source>`). The program's
  exit code is returned. `archx run <module>` (AX-067, by source path or dotted module name) and
  `archx <file> --run` are unchanged; a `--` separator forwards all remaining arguments verbatim to
  the program (`archx run --bin tool -- --flag value`). `--target` must be the host for `run`.
* **`archx test [filter] [--profile <name>]`** discovers test programs deterministically: if
  `<root>/tests/` exists, every Archx source below it (recursively, sorted) is a test; otherwise
  `test.*`, `test_*`, and `*_test` sources at the root or under `src/` are discovered. Each test is
  compiled as a normal Archx binary into `target/<profile>/tests/` (with `<root>` and `<root>/src`
  added as module search roots so tests can import project modules) and run with `<root>` as its
  working directory. Exit 0 passes; any compile failure or non-zero exit fails (the summary reports
  every failure and `archx test` exits 1). An empty test set succeeds with `0 passed; 0 failed`.
  A positional substring filters test paths.
* **`archx clean [--profile <name>]`** removes only build artifacts: `target/` and `.archx-obj/`
  object caches under the project root; `--profile` removes just `target/<profile>/`. It never
  deletes sources, manifests, `archx.lock`, or vendored files, refuses to delete a non-directory
  file at a build-artifact path, unlinks symlinks instead of following them, and skips symlinked
  directories while searching for caches, so it cannot escape the project root.
* **`-O` on the command line beats the profile, which beats `[package] opt`.** Built-in profile
  defaults sit at the profile level (a manifest `[profile.<name>] opt` still overrides them); the
  legacy default `dev` falls through to `[package] opt`, then `-O2`.
* **`[package] libs`** lists extra link libraries (AX-044): each `name` is passed to clang as
  `-l<name>` on every link step (single-file and module-graph/LTO). Entries must be non-empty and
  contain no whitespace (`E0207`); the build fails at link time if a library cannot be found.
* **`[package] lib_dirs`** lists linker search directories (AX-045), passed as `-L<dir>` before the
  `-l` flags. Relative directories are resolved against the project root; an empty path is `E0207`.
* **The manifest is a strict TOML subset**: bare keys, strings, integers, booleans, single-line
  arrays, `[table]` and `[table.name]` headers. Malformed syntax is `E0205` with a caret; an unknown
  key or table is `E0206`; a wrong value type is `E0207` — unknown keys are never silently ignored,
  so a typo cannot change your build.
* **`[package] dialect` is a consistency pin**, not a default: every module still carries its own
  `# archx: dialect=…` directive, and a module that declares a different dialect fails the build.

### Importing other modules (`import`, `from ... import`)

A module can name another module at the top level, in Python's spelling:

```python
import util                 # binds `util`
import pkg.tools as tools   # binds `tools`
from util import answer     # binds `answer`, which `util` must define at its top level
from pkg.tools import run as go
```

The resolver (AX-030) turns those declarations into a module graph before anything is compiled:

* **Lookup is relative and deterministic.** `a.b` is searched next to the *importing* file first,
  then in the root module's directory: `<dir>/a/b.archx.lang` (or the other source extensions),
  then `<dir>/a/b/__init__.archx.lang` for a package. First match wins; nothing is searched on
  `$PATH` or in system directories.
* **Every module declares its own dialect.** A compat module may import a native one; under
  `archx build` the manifest pin (`[package] dialect`) applies to every module in the graph.
* **The graph must be acyclic.** A cycle is `E0508` and the diagnostic prints the whole chain
  with the location of every hop. A module that cannot be found is `E0507`. A name bound twice
  (two imports, or an import colliding with a local definition) is `E0505`, and
  `from m import f` where `m` has no `f` at all is `E0504`.
* **`from m import *` does not exist.** Every binding a module introduces must be nameable in
  the source, so star imports are rejected at parse time.
* Imports are **top-level only** — inside a function body they are `E0304`.

#### Visibility: `pub` exports, private by default

A module's interface is exactly the definitions it marks `pub`; everything else is private and
cannot be imported (AX-031). `pub` attaches to the four top-level declaration heads, in either
dialect:

```python
pub fn answer() -> int:     # exported function
    return 42

pub class Point:            # exported type (its methods ride with it)
    x: int

pub enum Color:             # exported enum
    Red

pub LIMIT: int = 100        # exported constant — must be a literal declared before any
                            # statement and never rebound (its value is part of the interface)
```

`from util import hidden` where `hidden` exists but is not `pub` fails with `E0510` and points at
the definition that is missing the modifier; a name that does not exist at all stays `E0504`.
`pub def` is rejected — the exported spelling is `pub fn` in both dialects, because the module's
dialect (not the keyword) decides the ABI. Everywhere outside these four heads, `pub` remains an
ordinary identifier, so `pub = 3` still assigns a variable.

Each function's ABI name is stable and module-qualified — `@archx_fn_4_util_6_answer` is
`util.answer`, `@archx_fn_3_pkg_5_tools_3_run` is `pkg.tools.run` (every segment length-prefixed,
so `a_b.c` and `a.b_c` can never collide). `pub` functions get external linkage and appear in the
binary's symbol table (`nm` shows the mangled names); private functions keep `internal` linkage,
are unreachable from other objects, and may be discarded by the linker.

#### Interface files (`.axi`)

`archx <file> --emit-interface` prints the module's interface: the dialect plus every `pub`
signature and layout — generic templates as written (`pub fn ident[T](x: T) -> T`), struct fields
in declaration order (that *is* the layout), enum variants, and constants with their literal
values. Nothing else appears: a private helper, and above all a function **body**, are invisible.
The file is stamped with a hash of its own contents (`# hash:`), so a build system compares hashes
instead of timestamps:

```console
$ archx util.ax.lang --emit-interface
# archx interface v1
# hash: 8c2f…
# module: util
# dialect: compat, version=1
pub fn answer() -> int
pub LIMIT: int = 100
```

Editing `answer`'s body leaves the file byte-identical — a dependent module rebuilds only when the
contract it compiles against actually changes (that is the acceptance property of AX-032).
`archx build` writes one `<target>.axi` per target into `target/<profile>/` next to the binaries.
Two deliberate v1 limits: a parameter default that is not a literal is marked
`# default is a runtime expression`, and a module's own imports are not recorded — both become
meaningful when consumers link against these files (AX-033/AX-034).

**Status:** the graph resolves, links, and runs end to end (AX-033): every module compiles to
its own object under `.archx-obj/` (keyed on the source hash, so editing one file recompiles only
that module) and one link step joins them into the binary. A dependency's top-level statements
are its initialization — the root's `main` runs them once, dependencies first, before its own
body. Types and generic templates cross the boundary too (AX-034): the definition is grafted
into the importing module — with its private dependencies, transitively — and specialized there,
so `Box[int]` defined in one module and used in another has exactly one specialization (in the
importer, the only module that uses it). A type named only inside an imported signature (a
function returning `Point`) is grafted automatically. Two limits remain by design: a grafted
body's names must be free in the importer — a collision is a precise E0511, never a silent
rebind — and whole-module `import util` binds the namespace but `util.f()` calls wire up with
AX-035 (`from util import f` is the fully supported form). Multi-binary projects work too:
`archx build` compiles each manifest target.

### Bundled standard library (`std.*`)

Seven standard-library modules are embedded in the compiler binary (AX-037—AX-042), so they
resolve from any project with no files to copy. Each is ordinary native-dialect Archx source:
the system wrappers call compiler-emitted `__archx_*` intrinsics, while `std.string`,
`std.collections`, and `std.json` are pure Archx source. They also answer to their
Python-style bare names (`from math import sqrt`, `from time import monotonic_ns`,
`from io import stdout`, `from json import loads`). A real on-disk file with the same name
shadows the bundled one.

| Module | Surface |
|---|---|
| `std.sys` | `argv`/`argc`/`prog`, `exit`/`abort`, `getenv`/`setenv`/`unsetenv`, `platform`, and a small flag/opt/positional command-line parser |
| `std.fs` | `read_text`/`write_text`/`append_text`, handle-based `open_read`/`open_write`/`open_append`/`read`/`write`/`flush`/`close`, `exists`/`remove`, `cwd`/`list_dir`, path helpers, sentinel + `errno()`/`strerror()` error model |
| `std.math` | libm functions (`sqrt`, `pow`, `sin`, … `fma`), constants `pi`/`e`/`tau`, `isnan`/`isinf`/`isfinite`, and correctly rounded `fsum` |
| `std.time` | `monotonic_ns`/`time_ns` (i64 nanoseconds), `monotonic`/`time`/`perf_counter` (float seconds), `sleep`/`sleep_ms`/`sleep_ns`, and UTC `strftime(fmt, epoch_seconds)` |
| `std.io` | standard stream handles `stdin()`/`stdout()`/`stderr()` (opaque `int` `FILE*`), `write`/`writeln`, `flush`, `set_buffer`, `read`, `read_all`, `read_line`/`read_line_from`, `eof` |
| `std.collections` | `bisect_left`/`bisect_right`/`bisect_insort_left`/`bisect_insort_right`, value-returning heap helpers (`heappush`/`heappop`/`heapify`/`heappushpop`/`heapreplace`), `accumulate`/`pairwise`/`chain`/`repeat`/`islice`/`flatten`/`count_values`, and bounded `Deque(capacity)` |
| `std.string` | native byte-string helpers: `is_ascii`/`is_blank`/`is_title`/`is_identifier`, `capitalize`/`title`/`swapcase`, padding (`ljust`/`rjust`/`center`), character-class strip, `count_sub`/`find_last`/`remove_prefix`/`remove_suffix`, `common_prefix`/`common_suffix`, `lines`/`words`/`truncate`/`char_freq` |
| `std.json` | pure-Archx JSON: `loads(text) -> any` (JSON values map to `None`/`bool`/`int`/`float`/`str`/`list[any]`/`dict[str, any]`, insertion order preserved), `try_loads(text) -> (ok, value)`, `is_valid(text)`, `dumps(value)` (CPython `json.dumps` default spacing with ASCII escapes), `dumps_pretty(value, indent)` |

`std.io` streams are binary-safe on every OS (Windows switches each stream to binary mode and
talks to the UCRT streams through `__acrt_iob_func`), so a 1 MiB piped payload containing NUL,
CR, LF, 0x1A and high bytes round-trips byte-identically. `print` also accepts a stream handle:

```python
# archx: dialect=native, version=1
from std.io import stdout, stderr
from std.time import monotonic_ns, sleep_ms

fn main() -> int:
    let t0 = monotonic_ns()
    sleep_ms(5)
    print("elapsed_ns =", monotonic_ns() - t0, file=stderr())
    print("hello", "world", sep="-", end="!\n", file=stdout())
    return 0
```

`print(file=...)` accepts any handle — `std.io.stdout()`/`stderr()` or a handle opened with
`std.fs.open_write`/`open_append` — and renders values through the same dialect-aware formatter
as f-strings and `str()` (including `sep=` and `end=`). The normal `print(...)` path is
unchanged when `file` is omitted. Stream functions use the same sentinel contract as `std.fs`
(`-1` / `false` / `""` on failure or EOF; `0` is never a valid handle). `std.time.strftime`
formats UTC and returns `""` when the format is empty, unrepresentable, or longer than the
256-byte result buffer.

---

## 3. Program Structure: Pythonic Script Mode & `def main():`

Archx supports **1:1 Python top-level scripts**, `if __name__ == "__main__":`, and explicit `def main():` / `func main():`:

```python
# Top-level statements run directly in native `main()` — no boilerplate needed!
def square(x: int) -> int:
    return x * x

if __name__ == "__main__":
    n = 12
    print(f"{n}^2 = {square(n)}")
```

Layout rules:
- **4-space indentation**: Blocks start after `:` and indent by 4 spaces per level (tabs in leading indentation are rejected with a line/column diagnostic).
- **No semicolons**: Statements end at a newline; newlines inside `(...)` and `[...]` are ignored.
- **Comments**: `#` starts a comment to end of line.
- **No-op blocks**: `pass` is supported in empty functions, classes, loops, and branches.

---

## 4. Types, Literals & Pythonic Variable Binding

### Built-in types

| Pythonic syntax | Legacy alias | Description | LLVM ABI representation |
|---|---|---|---|
| `int` | `int` | 64-bit signed integer (`1_000_000` underscores supported) | `i64` (overflow-checked) |
| `float` | `float` | 64-bit IEEE-754 double (`3.14`, `1e-5`, `2.5e3`) | `double` (`f64`) |
| `bool` | `bool` | `True` / `False` (also `true` / `false`) | `i1` in SSA, `i8` in `list[bool]` |
| `str` | `string` | Immutable UTF-8 16-byte prefix-SSO string | `%ArchxStr` (`{ i64, i64 }`) |
| `list[T]` | `[T]` | Homogeneous contiguous dynamic array (`list[int]`, `list[Body]`) | `%ArchxVec` or SoA planes |
| `dict[K, V]` | `dict` | Planar `<16 x i8>` SIMD SwissTable dictionary (`dict` = `dict[any, any]`) | `i64` tagged `%ArchxDictHdr*` |
| `set[T]` | `set` | Planar `<16 x i8>` SIMD SwissTable hash set (`set` = `set[any]`) | `i64` tagged `%ArchxDictHdr*` (`v_sz = 0`) |
| `any` | — | Unboxed 24-byte dynamic value (`None`, `bool`, `int`, `float`, `str`, `list`, `dict`, `set`) | `%ArchxAny` (`{ i64, i64, i64 }`) |
| `ClassName` | `StructName` | Value class / struct | `%ArchxStruct_Name` |
| `None` | `void` | Empty / unit return type (`-> None` or omitted `->`) or dynamic `None` value | `void` / `%ArchxAny` (`tag = 0`) |

### Variable assignment without `let` & Smart Adaptive Typing

First assignment in a function/script introduces the variable automatically (`let` remains supported for backward compatibility). Archx's **Two-Tier Adaptive Type Engine** (`analyze_adaptive_types`) inspects the entire function body:
1. **Tier 1 (Zero-Tag Static Specialization)**: Variables whose types stay uniform — including empty `{}` and `[]` inferred from subsequent `scores["a"] = 1` or `xs.append(42)` — compile to **100% unboxed static registers and specialized Planar SIMD containers** with zero tag bits!
2. **Tier 2 (Automatic `%ArchxAny` Dynamic Promotion)**: Variables rebound across incompatible types (`name = "Abdullah"` then `name = 18` or `name = None`), mixed container literals (`{"data": ["Archx", 18, "legal"], "age": 18}`), or untyped parameters (`def describe(val):`) automatically promote to 24-byte stack-register `%ArchxAny`:

```python
x = 42                      # Tier 1: pure i64 SSA register
scores = {}                 # Tier 1: inferred as dict[str, int] from usage below!
scores["k0"] = 100

name = "Abdullah"           # Tier 2: promoted to %ArchxAny because rebound below!
name = 18
name = ["x", 42]
name = None
```

---

## 5. Console I/O (`print`, `input`) & `f"..."` Strings

### `print(*args, sep=" ", end="\n")`
Works just like Python's built-in `print()`:
- Zero, one, or arbitrarily many positional arguments of any type (`int`, `float`, `bool`, `str`, `None`, `list[T]`, `class`/`struct`).
- Keyword arguments `sep="..."` and `end="..."`.
- Whole-valued floats print with `.0` (`print(2.0)` → `2.0`), matching Python.

```python
print()                                 # prints a newline
print("score", 98.5, None, sep=" | ")   # score | 98.5 | None
print("loading...", end="")             # no trailing newline
```

### `input([prompt]) -> str`
Reads a line from `stdin` (stripping trailing `\n` or `\r\n`, returning `""` at `EOF`). If a prompt is passed, prints and flushes `stdout` before reading:

```python
name = input("Enter name: ")
count = int(input("Count: "))
tokens = input().split()
```

### `f"..."` String Interpolation
Arbitrary expressions may appear inside `{...}` (escape literal braces with `{{` and `}}`):

```python
a = 7
b = 2.5
print(f"result={{ok}}: {a} * {b} = {float(a) * b}")
```

### One formatting entry point, two rule sets (AX-024)
`print(x)`, `str(x)` and `f"{x}"` all go through the **same formatter**, so they can never
disagree. What the formatter prints depends only on the module's dialect:

| value | compat (CPython-identical) | native (systems) |
|---|---|---|
| `True` / `False` | `True` / `False` | `true` / `false` |
| `str` inside a container | repr-quoted: `['a', 'b']` | raw: `[a, b]` |
| `str` on its own | as-is (no quotes) | as-is (no quotes) |
| Unicode | code points, byte-identical to CPython | UTF-8 bytes |

```python
xs = ['a', 'b']
print(f"vals={xs}")     # compat: vals=['a', 'b']   native: vals=[a, b]
print(str({'k': 1}))    # compat: {'k': 1}          native: {k: 1}
```

Divergences are pinned by the `bool repr` and `container repr` rows of the
[dialect matrix](DIALECTS.md); conformance probe
`tests/conformance/106-str_fstring_containers.py` byte-compares the compat rule set
against CPython.

---

## 6. Operators, Math & Built-in Conversions

### Arithmetic & comparisons
- `+`, `-`, `*`: checked 64-bit `int` or IEEE-754 `float` (plus `str + str`, `list + list`, `str * int`, `[val] * n`).
- `/`: IEEE-754 true division (`int / int` and `float / float` both produce `float`: `7 / 2 == 3.5` in both dialects).
- `//` and `//=`: **Python floor division** rounding toward $-\infty$ (`-7 // 2 == -4`, `-7.0 // 2.0 == -4.0`).
- `**`: **Exponentiation** (`2 ** 10 == 1024`, `2.0 ** 3.5`; negative integer exponents panic cleanly directing you to `float`).
- `%`: Overflow- and zero-safe remainder.
- Inline conditional expression: `val = a if cond else b` (short-circuiting).
- Membership: `sub in text`, `sub not in text`, `elem in xs`, `elem not in xs`.

### Type conversions & math/sequence built-ins
- `int(x)` — parses `str` (trimmed base-10, panics on invalid text), saturates `float` (`@llvm.fptosi.sat.i64.f64`, zero UB on `NaN`/`Inf`), converts `bool` (`0`/`1`).
- `float(x)` — parses `str` via `strtod`, converts `int` or `bool`.
- `str(x)` — formats `int`, `float`, `bool`, `None`, or `str` directly into 16-byte SSO.
- `bool(x)` — Python truthiness at explicit conversion sites (`0`, `0.0`, `""`, `[]` → `False`).
- `len(x)` — element count of `list[T]` or byte length of `str`.
- `abs(x)`, `sqrt(x)`, `min(...)`, `max(...)`, `sum(xs)`, `ord(ch)`, `chr(code)` (resolved via Python's LEGB rule so user-defined functions with the same name cleanly shadow them).
- `assert cond` and `assert cond, "message"` — panics with `AssertionError` (`exit 101`) when `cond` is false.

---

## 7. Pythonic Loops (`range`, `enumerate`, `for`, `while`)

```python
# 1. range(stop), range(start, stop), range(start, stop, step) — positive OR negative step!
for i in range(10):             # 0..9 (bounds checks elided automatically!)
    pass

for k in range(10, 0, -2):      # 10, 8, 6, 4, 2
    print(k)

# 2. enumerate(xs) and enumerate(xs, start) — zero-allocation index + value unpacking!
names = ["ada", "grace", "linus"]
for idx, name in enumerate(names, 1):
    print(f"{idx}. {name}")

# 3. Compat dialect: range/enumerate are also first-class values (AX-025) — they
#    materialize eagerly to a list, matching CPython byte-for-byte:
print(list(range(5, 0, -1)))      # [5, 4, 3, 2, 1]
print(sum(range(5)))              # 10
print(list(enumerate(["a", "b"])))  # [(0, 'a'), (1, 'b')]
#    Native keeps loops fused: `range(...)`/`enumerate(...)` in value position are
#    rejected with `E0801` (use `[i for i in 0..n]`); see the `first-class iterables`
#    row of the dialect matrix (docs/DIALECTS.md).

# 3. Direct element & character iteration:
for ch in "archx":              # yields 1-byte SSO strings with zero heap allocation!
    print(ch, end=" ")
print()
```

Legacy `for i in a..b:` and `for i in a..b step k:` remain fully supported.

---

## 8. Lists (`list[T]`) & Strings (`str`) Methods

### List operations & methods
```python
xs: list[int] = [1, 2]
xs.append(3)                    # in-place growth (alias for push(xs, 3))
last = xs.pop()                 # 3
combined = xs + [4, 5]          # [1, 2, 4, 5]
zeros = [0.0] * 1_000           # fast zero-page calloc!
xs.clear()                      # drops elements and resets len to 0
```

### String indexing & methods (16-byte SSO aware)
```python
s = "  Hello, Archx!  ".strip() # "Hello, Archx!"
print(s[0])                     # "H" (1-byte inline SSO string, zero heap alloc)
print(s.lower())                # "hello, archx!"
print(s.upper())                # "HELLO, ARCHX!"
print(s.startswith("Hello"))    # true
print(s.endswith("!"))          # true
print(s.find("Archx"))          # 7 (-1 if not found)
print(s.replace("Archx", "LLVM"))
words = "one two  three".split()
csv = "a,b,c".split(",")
```

---

## 9. `class` (Value Structs), `self` Methods & Automatic SoA SIMD

`class` (alias for `struct`) defines unboxed, zero-GC value objects with positional **or keyword** construction and `def method(self, ...):` methods:

```python
class Body:
    x: float
    vx: float
    mass: float

    # Mutating `self` automatically passes `ptr %self` under the hood!
    def integrate(self, dt: float) -> None:
        self.x += self.vx * dt

    # Read-only `self` passes unboxed value registers and inlines at -O2!
    def kinetic(self) -> float:
        return 0.5 * self.mass * self.vx * self.vx

b = Body(mass=2.0, x=0.0, vx=3.0)
b.integrate(0.5)
print(b.x, b.kinetic())         # 1.5 9.0
```

### Automatic AoS-to-SoA Planarization (`[Body(...)] * n`)
When a local array of scalar-field `class`/`struct` values (`bodies = [Body(0.0, 1.0, 2.0)] * n`) does not escape and only calls read-only methods or accesses fields, Archx **transparently splits it into separate 16-byte-aligned per-field SIMD planes** (`double* x`, `double* vx`, `double* mass`), beating `-O2` C and `-O` Rust on floating-point N-body simulations (`benchmarks/nbody_float.*`).

---

## 10. Scoped `with region:` Bump Arenas

Both `with region:` and `region:` activate a 64 KB bump-allocated arena slab (`O(1)` pointer bump, reused across loop iterations, compile-time escape-checked, with automatic heap promotion on `return`):

```python
def run_batches(rounds: int) -> str:
    acc = 0
    for r in range(rounds):
        with region:
            scratch = [0] * 512
            scratch[0] = r
            acc += scratch[0]
    with region:
        out = f"completed {rounds} rounds (acc={acc})"
        return out              # automatically promoted to heap before region unwind!
```

---

## 11. Planar SIMD Dictionaries (`dict`), Sets (`set`), Slicing & Dynamic `any`

### Planar `<16 x i8>` SIMD Dictionaries & Sets
Archx `dict[K, V]` and `set[T]` combine **16-wide `<16 x i8>` SwissTable SIMD control-byte probing** with **dense insertion-ordered planar `keys[]` and `vals[]` arrays** (like CPython's compact dict, without GC or PyObject pointer chasing) and full `with region:` arena support:

```python
scores = {"alpha": 10, "beta": 20}
scores["alpha"] += 5
print(scores.get("gamma", -1))      # -1
removed = scores.pop("beta")        # 20 (preserves insertion order!)

for k, v in scores.items():         # dense 0..len plane scan — skips 0 empty buckets!
    print(k, v)

uniq = set([5, 3, 5, 1, 9])         # or {5, 3, 1, 9}
uniq.add(7)
uniq.discard(99)
print(3 in uniq, len(uniq))         # true 5
```

### Pythonic Slicing & Negative Indexing (`xs[a:b:step]`, `xs[-1]`, `s[::-1]`)
Lists, strings, and dynamic `any` sequences support Python negative indices (`idx < 0` adds `len` once before bounds checking) and full `start:stop:step` clamping (including negative steps):

```python
nums = [10, 20, 30, 40, 50, 60]
nums[-1] = 66
print(nums[1:4])                    # [20, 30, 40] (contiguous memcpy fast path!)
print(nums[::-2])                   # [66, 40, 20]

s = "Archx-v0.7"
print(s[0:5], s[-4:], s[::-1])      # Archx v0.7 7.0v-xhcrA
```

### Dynamic Containers, Untyped Functions, `is None` & `type(x)`
```python
def describe(val):                  # untyped parameter defaults to %ArchxAny
    if val is None:
        return "empty"
    return f"{type(val)}:{val}"

hello = {"data": ["Archx", 18, "legal"], "age": 18}
hello["data"].append("fast")        # mutates nested list in place!
hello["age"] += 3
print(describe(hello["data"]), describe(None))
```

---

## 12. Tuples, `T | None` Optionals, Algebraic `enum`s & Structural `match` / `case` (`v0.8.0`)

### Zero-Heap Tuples & Unpacking (`(a, b)`, `tuple[T1, T2]`, `a, b = b, a`)
Tuples compile directly to unboxed LLVM register/stack aggregates (`{ i64, %ArchxStr }`) with **zero heap allocation**:

```python
def min_max_sum(xs: list[int]) -> tuple[int, int, int]:   # or `-> (int, int, int):`
    lo, hi, total = xs[0], xs[0], 0
    for x in xs:
        if x < lo:
            lo = x
        if x > hi:
            hi = x
        total += x
    return lo, hi, total

lo, hi, total = min_max_sum([12, 5, 42, 19])
a, b = 10, 99
a, b = b, a                                               # zero-temp register swap
pair = ("archx", 8, True)
print(lo, hi, total, a, b, pair[0], pair[-1], len(pair))

for k, v in [("x", 2), ("y", 5)]:
    print(k, v)
```

### Stack-Inline `T | None` Optionals & Flow-Sensitive Narrowing
`T | None` lowers to `{ i1, T }` on the stack/in registers (zero heap boxing!), automatically coercing `T` and `None` on assignment/return and narrowing `x` to `T` after `if x is not None:`, `if x is None: return`, or `x + 1 if x is not None else -1`:

```python
def find_spike(xs: list[int], threshold: int) -> int | None:
    for i, x in enumerate(xs):
        if x >= threshold:
            return i
    return None

idx = find_spike([4, 9, 25, 11], 20)
if idx is not None:
    print(idx + 100)                                      # `idx` narrowed to `int`!
```

### Algebraic `enum` Sum Types & Exhaustive `match` / `case`
`enum` declares stack-inline tagged sum types (`%ArchxEnum_Name = type { i64, [W x i64] }`) supporting unit and payload-carrying variants (including heap/SSO `str`, `list`, `dict`, tuples, and `with region:` return promotion). `match` / `case` supports literals, bindings, `_`, tuple patterns, `Enum.Variant(...)` destructuring, `|` OR-patterns, and `if` guards — and **rejects non-exhaustive `enum` matches at compile time**:

```python
enum Event:
    Circle(float)
    Rect(float, float)
    Tag(str)
    Idle

def score(ev: Event) -> float:
    match ev:
        case Event.Circle(r) if r >= 10.0:
            return 3.14159 * r * r
        case Event.Circle(r):
            return 2.0 * 3.14159 * r
        case Event.Rect(w, h):
            return w * h
        case Event.Tag(s):
            return float(len(s))
        case Event.Idle:
            return 0.0
```

### Python `def __init__(self, ...):` Constructors
Classes can declare fields either PEP-526 style (`x: float`) or standard Python `def __init__(self, x: float, y: float): self.x = x; self.y = y` (or both). See [`examples/comparison/`](../examples/comparison/README.md) for a complete **byte-for-byte identical** Python 3.10+ vs Archx 1:1 Pythonic vs Archx Speed vs C vs Rust comparison!

## 13. Comprehensions, Generator Folds, Generics, `lambda` & Inline Sorting (`v0.9.0`)

### List / set / dict comprehensions & nested comprehensions
Each comprehension lowers to a fused loop nest over a **single pre-sized buffer**, so an
unfiltered map never reallocates (`range(...)` is resolved to a length before the buffer is
allocated) and filters only ever shrink the result:

```python
squares = [x * x for x in range(10)]                    # one allocation, no growth
evens = [x for x in squares if x % 2 == 0]
flat = [v for row in grid for v in row]                 # multiple `for` clauses
pairs = [(a, b) for a in range(n) for b in range(n) if (a + b) % 7 == 0]
tags = {x % 5 for x in range(100)}                      # set comprehension
table = {k: k * k for k in range(16)}                   # dict comprehension
grid = [[r * c for c in range(4)] for r in range(4)]    # nested comprehension
```

### Generator reductions — no intermediate list at all
`sum`, `min`, `max`, `any`, `all`, and `len` accept a generator expression and fold it in a
**single pass**, evaluating the element expression exactly once. `any`/`all` short-circuit;
`min`/`max` are a branch-free `select` scan with no calls:

```python
print(sum(x * x for x in range(101)))                    # 338350
print(sum(x for x in range(1000) if x % 3 == 0))
print(max(x * 2 for x in range(50)))
print(any(x > 99 for x in xs))
print(all(x >= 0 for x in xs))
```

### PEP 695 generic functions & classes
Type parameters are **monomorphized**: one concrete function or struct is emitted per set of
type arguments, so a generic is exactly as fast as a hand-specialized copy. Instantiation can be
**explicit** (`add[int](7, 8)`) or **implicit** — the type arguments are resolved from the
static types of the arguments (`add(3, 4)` → `T = int`):

```python
def add[T](a: T, b: T) -> T:
    return a + b

def total[T](xs: list[T]) -> list[T]:  # works for every element type
    ...

class Box[T]:
    def __init__(self, value: T):
        self.value = value

    def get(self) -> T:
        return self.value

print(add(3, 4))              # 7        (implicit T = int)
print(add("a", "b"))          # ab       (implicit T = str)
print(add[int](7, 8))         # 15       (explicit)
b = Box[int](41)
print(b.get() + 1)            # 42
```

### Zero-heap `lambda`
A `lambda` is lifted to a `fastcc` function whose captures become leading scalar arguments — no
heap-allocated closure object, no indirect call — and is used either bound to a name or inlined
as `key=`:

```python
double = lambda x: x * 2
print(double(21))                                  # 42
print(sorted(xs, key=lambda v: -v))
```

### `zip(...)`
`zip` is a fused loop header (`for a, b in zip(xs, ys)`) *and* a value materialized as
`list[tuple[...]]` in one pre-sized buffer:

```python
for a, b in zip([1, 2, 3], [4, 5, 6]):
    print(a + b)

print(list(zip([1, 2], [3, 4])))                  # [(1, 3), (2, 4)]
```

### Inline monomorphized sorting: `sorted(...)` and `list.sort(...)`
Both forms compile to an inline **stable bottom-up merge sort**: `O(N log N)` compares and moves
with no quadratic worst case, no recursion, and no comparator callback. `key=` is inlined into
the record-fill loop (evaluated exactly `N` times) with a planar `{ key, orig_idx }` Schwartzian
transform, and `reverse=True` stays **stable** — only the key ordering is inverted:

```python
xs = [5, 3, 9, 1, 7]
print(sorted(xs))                          # [1, 3, 5, 7, 9]
print(sorted(xs, reverse=True))            # [9, 7, 5, 3, 1]
print(sorted(words, key=lambda w: len(w)))
print(sorted(fs, key=lambda v: -v))        # descending without `reverse=`
xs.sort()                                  # in place
xs.sort(key=lambda v: v % 3, reverse=True)
```

Keyless element types are `int`, `float`, `bool`, `str`, and **tuples of comparable components**
(`sorted(pairs)` orders `(name, count)` tuples lexicographically, component by component, with
`reverse=True` reversing that order). Strings compare through an SSO-aware three-way compare, so
short strings cost no heap traffic. Any other element type needs a `key=` that returns one of those.

> **Printing note.** Native `print` on a container renders `str` elements unquoted (`[a, apple]`);
> compat renders repr-quoted elements (`['a', 'apple']`) like CPython. Use `compat` or quote
> explicitly if you need byte-identical CPython output. Everything else — ordering, `zip`, `sorted` —
> matches CPython exactly.

See [`examples/comprehensions_and_sorting.archx.lang`](../examples/comprehensions_and_sorting.archx.lang)
for a complete file whose output is verified byte-identical to CPython in the test suite.


---

## 14. Pythonic Call & Loop Semantics (`v0.9.1`)

### Default parameters and keyword arguments
```python
def greet(name: str, punct: str = "!", loud: bool = false) -> str:
    return name + punct + punct if loud else name + punct

def rect(w: int, h: int = 2) -> int:
    return w * h

print(greet("hi"))                     # hi!
print(greet("hi", punct="?"))          # hi?
print(greet(loud=true, name="hey"))    # hey!!
print(rect(h=3, w=4), rect(5))         # 12 10
```
Defaults bind at the call site, keywords are matched against the declared parameter names,
and unknown or duplicated keywords are compile errors.

### `for ... else`
The `else` body runs only when the loop finished **without** `break` — the idiomatic Python
search loop needs no sentinel variable:

```python
def find(target: int) -> str:
    for i in range(4):
        if i == target:
            return "found"
    else:
        return "missing"
```
Both `for i in 0..n:` and `for x in iterable:` forms accept `else:`. The completion flag is only
materialized when the body can actually `break`, so the common loop pays nothing for it.

### Loop variables are function-scoped, like CPython
```python
for j in range(2):
    pass
print(j)                                   # 1  (the last value the body saw)

for row in range(2):
    for col in range(3):
        pass
print(row, col)                            # 1 2
```
This holds for `range`, list, `str`, `enumerate`, `dict.items` and `zip` headers, including nested
loops and `for c in "ab"`.

### `map` / `filter`
Both lower to a pre-sized comprehension loop: a named function becomes a direct `fastcc` call,
an inline `lambda` is inlined, and soft builtins work too — no function values, no boxing.

```python
nums = [1, 2, 3, 4, 5]
print(list(map(lambda x: x * x, nums)))     # [1, 4, 9, 16, 25]
print(list(filter(lambda x: x % 2 == 1, nums)))  # [1, 3, 5]
print(sum(map(sq, nums)))                   # named function, same inlining
print(list(map(str, nums)))                 # ['1', ...] (printed unquoted)
```

---

## 15. C FFI: `extern "C"` declarations (AX-044)

Native-dialect modules can call C functions through bodyless `extern "C"` declarations. Every
declaration needs an `@archx.unsafe("reason")` proof marker, and `extern "C"` is native-only: a
`compat` module trying to declare or call one is rejected with `E0802`.

```python
# archx: dialect=native, version=1
@archx.unsafe("puts takes a NUL-terminated string from the C runtime")
extern "C" fn puts(s: cstr @borrowed) -> i32

class Point:
    x: int
    y: int

@archx.unsafe("the C helper takes Point by value as two int64_t fields")
extern "C" fn point_norm(p: Point) -> i32

fn main():
    puts("hello from C")
    print(point_norm(Point(3, 4)))   # 25
```

The C ABI mapping at the boundary:

* **`int` / `i32`** map to C `int` (32-bit): arguments truncate `i64 -> i32`, and returns
  sign-extend back to Archx `int`.
* **`float`** maps to C `double` (integer arguments widen with `sitofp`); **`bool`** maps to C
  `_Bool` (`i1 zeroext`).
* **`cstr`** is a NUL-terminated C string (`char *`). An Archx `str` argument is copied into a
  temporary heap buffer at the call: by default (`@borrowed`) the buffer is freed after the call;
  with `@owned` ownership is transferred to the C function (which must free it). Use
  `str(cstr_value)` to copy a C-returned string into an owned Archx `str`; a null pointer panics
  cleanly (exit 101).
* **`ptr`** is an opaque raw pointer: store it, pass it back to C and compare with `==`, but never
  dereference or print it (`print` of `ptr`/`cstr` is rejected with `E0402`).
* **Structs** (`class`/`struct`) with only `int` fields cross by value against a C struct of
  `int64_t` fields. The compiler reproduces clang's target ABI lowering (x86-64 SysV, Windows x64,
  AArch64; other host architectures reject struct-by-value FFI with `E0301`), including indirect
  pointer/`byval` arguments and register or `sret` returns. Structs with any other field type,
  enums, lists, dicts, optionals, tuples and `str` are rejected with `E0301`.

Diagnostics: a missing or empty `@archx.unsafe` proof is `E0803`; an unsupported ABI string,
unrepresentable type, parameter default or type parameter is `E0301`; a duplicate declaration name
is `E0505`. `extern "C"` declarations are type-checked like ordinary Archx functions at their call
sites, and their `@archx.unsafe` proof is recorded as `extern_c` in `<output>.opt-outs.json`.

Link extra C libraries through the manifest (`libs = ["m", "helper"]` in `[package]`, passed to
every link step as `-l<name>`; `lib_dirs = ["lib"]` adds `-L<dir>` search paths relative to the
project root). The linker command runs through `clang`, so the library must be in a search path or
reachable through `lib_dirs`.

---

## 16. Library crate types: `--crate-type`, symbol map and `.axlib` (AX-045)

By default a module compiles to an executable with a C `main` (`--crate-type=bin`). The other
crate types produce linkable libraries; none of them requires `main`, and a library crate rejects
top-level script statements or a `main` function with `E0304`:

| `--crate-type` | default artifact | contents |
|---|---|---|
| `bin` | `<stem>` / `<stem>.exe` | executable entry point |
| `lib` | `lib<stem>.axlib` | ar archive: each module's `.o`, its `.axi` interface, `manifest.json`, `symbols.json` |
| `staticlib` | `lib<stem>.a` (Windows `<stem>.lib`) | ar archive of every graph object, linkable from C |
| `cdylib` | `lib<stem>.so` (macOS `.dylib`, Windows `.dll`) | shared library loadable with `dlopen`/`LoadLibrary` |

* **Exported symbol map.** Every library artifact gets a deterministic `<stem>.symbols.json` next
  to it listing every non-generic root `pub fn`: its `archx_symbol` (the mangled internal name) and,
  when its signature is representable in the C ABI, `"abi": "C"` plus a `c_symbol`. C-ABI-safe
  functions (same boundary types as §15: `int`, `float`, `bool`, `ptr`, `cstr`, and flat `int`-field
  structs) receive a default-convention wrapper named `archx_export_<module>_<name>` that converts
  values exactly like the `extern "C"` boundary in reverse (`int` ↔ C `i32`, `float` ↔ `double`,
  `bool` ↔ `i1 zeroext`, plus target-specific struct register/`sret` coercion). Functions taking
  `str`, lists, dicts, enums, optionals, tuples or generic parameters stay Archx-only and appear with
  `"abi": "archx"`, `"c_symbol": null` and a `reason`.
* **C link example.** With a source `mathlib.archx.lang` exporting `pub fn add(a: int, b: int) -> int`:

  ```sh
  archx mathlib.archx.lang --crate-type=staticlib -o libmathlib.a
  # symbol map: libmathlib.symbols.json -> archx_export_mathlib_add

  cat > main.c <<'EOF'
  #include <stdio.h>
  extern int archx_export_mathlib_add(int, int);
  int main(void) { printf("%d\n", archx_export_mathlib_add(20, 22)); return 0; }
  EOF
  clang main.c libmathlib.a -o c_app && ./c_app   # prints 42
  ```

  Structs cross by value as C structs whose fields are `int64_t` (matching Archx `int` fields), with
  the same per-target ABI support as §15. `cdylib` links with an ELF version script or macOS
  exported-symbol list so only the wrapper symbols are exported; on Windows the wrappers carry
  `dllexport`. C libraries are linked into Archx programs through `extern "C"` declarations plus
  manifest `libs`/`lib_dirs` (see §15 and the manifest rules above).
* **`.axlib` archive.** `--crate-type=lib` writes an ar archive whose members are one `<id>.o` per
  module in the graph (root and imports), one `<id>.axi` interface per module (the same format as
  `--emit-interface`, containing every `pub` signature/layout and a content hash), a deterministic
  `manifest.json` mapping module names to object/interface members, and `symbols.json`. The archive
  is staged with the platform `ar` (`ARCHX_AR`, `llvm-ar`, or `ar`; deterministic `rcsD` with a
  plain `rcs` fallback); if no tool is found the driver reports `E0007` with the `ARCHX_AR` hint.
* **Mode restrictions.** LTO (`--lto`) and `--run` require `--crate-type=bin`; `--emit-ir` works for
  library types and prints the root module with wrapper definitions but without a C `main`.
  `--crate-type=lib|staticlib|cdylib` works on the module-graph path too, archiving/linking the
  root and every imported module.

---

## 17. Cross-compilation and target triples (AX-046)

`--target <name>` (or `--target=<name>`) selects the architecture/OS the emitted IR, runtime
helpers, C-ABI wrappers and clang driver are built for. Without it, the target is the host.
`archx target list` prints the supported set and marks the host:

| `--target` | clang triple | default artifact suffix |
|---|---|---|
| `x86_64-linux` | `x86_64-linux-gnu` | ELF (`lib*.so`, no executable suffix) |
| `aarch64-linux` | `aarch64-linux-gnu` | ELF (`lib*.so`, no executable suffix) |
| `x86_64-windows` | `x86_64-w64-windows-gnu` | PE/COFF (`.exe`, `.dll`, `.lib`) |
| `arm64-macos` | `aarch64-macos` | Mach-O (`.dylib`, no executable suffix) |

Common full triples (`x86_64-unknown-linux-gnu`, `aarch64-apple-darwin`, `x86_64-pc-windows-msvc`,
...) are accepted as aliases.

* **Target-selected runtime IR.** The compiler emits platform code for `std.sys` (`setenv`/
  `unsetenv` vs `_putenv_s`/`_putenv`; `platform()` reports the target's OS), `std.fs` (errno cell
  `__errno_location` / `__error` / `_errno`, `getcwd`/`_getcwd`, `opendir` listing and the
  Linux/macOS `d_name` offset, Windows list_dir stub), `std.io` (POSIX `stdin`/`stdout`/`stderr`
  globals vs `__acrt_iob_func` + `_setmode(_O_BINARY)`), and `std.time` (POSIX `clock_gettime` with
  `CLOCK_MONOTONIC` 1 on Linux / 6 on macOS vs Windows `QueryPerformanceCounter`/`GetSystemTimeAsFileTime`).
  The C-ABI struct lowering in section 15/16 also follows `--target` (`i64` registers / `{i64,i64}`
  on x86-64 SysV, pointer/`sret` on Windows x64, `[N x i64]` on AArch64) instead of the host.
* **Cross-compilation driver.** For a non-host target the driver passes `--target=<triple>` to
  clang for object compilation, LTO bitcode, static/shared linking and executable linking. Clang
  must have that target backend plus target libraries/CRT (or a cross/zig driver on `ARCHX_CC`).
  `--sysroot <dir>` / `--sysroot=<dir>` is forwarded as `--sysroot=<dir>` to every clang
  invocation. Using `zig cc` as `ARCHX_CC` (via a tiny wrapper executable) is the portable way to
  cross-compile all four targets on a single host; CI does this in the `cross-targets` job and
  verifies ELF machine type, Windows PE/AMD64 headers and arm64 Mach-O magic before running the
  host target binary.
* **Artifacts and caches.** Default executable/library names and extensions use the selected
  target (`app.exe`, `libfoo.so`/`.dylib`, `foo.lib`/`libfoo.a`), `dllexport` wrappers are emitted
  for Windows `cdylib` targets regardless of host, and cross-target objects are cached under a
  target-qualified cache directory key (`O2-x86_64-windows`, ...) so a cross object can never be
  reused as a host object.
* **CLI forms.** `--target` and `--sysroot` are accepted by the single-file compiler and
  `archx build`; `archx target list` prints the four canonical spellings, clang triples, host
  marker and sysroot note. Unknown targets are `E0001`, missing values `E0002`.

## 18. Native `Result[T, E]` and `?` (AX-048)

Native modules have a built-in unboxed `Result[T, E]` type plus postfix `?` error propagation:

```python
from std.fs import exists, read_text, errno

enum IoError:
    NotFound
    Other(int)

fn read_checked(path: str) -> Result[str, IoError]:
    if not exists(path):
        return Err(IoError.NotFound)
    let body = read_text(path)
    let e = errno()
    if e != 0:
        return Err(IoError.Other(e))
    return Ok(body)

fn first_len(path: str) -> Result[int, IoError]:
    let body = read_checked(path)?
    return Ok(len(body))

fn main():
    match first_len("missing.txt"):
        case Ok(n):
            print("ok", n)
        case Err(IoError.NotFound):
            print("missing: recovered")
        case Err(_):
            print("other error")
```

* Layout: `%ArchxResult_R_<ok>_<err> = type { i1, [N x i64] }` with `N = max(words(ok), words(err))`,
  tag `true` = `Ok`, `false` = `Err`, payload at offset 8. `Result[int, int]` is 16 bytes with no
  allocation. Only the active arm is dropped or cloned, via generated per-type `nounwind` helpers.
* Constructors: `Ok(v)`, `Err(e)`, `Result.Ok(v)`, `Result.Err(e)`, and explicit
  `Ok[T, E](v)` / `Err[T, E](e)`. The expected type supplies `T` and `E`; there is no implicit
  `T -> Ok(T)` conversion and no default error type (`E0404` asks for an annotation).
* `?` requires the enclosing function to return `Result[_, E]` with the same error type (`E0402`
  otherwise). On error it runs normal scope/temporary/region cleanup and returns normally; it
  never uses `invoke`, landing pads, exception tables, or unwinding.
* `match` supports both `case Ok(v):` / `Err(e):` and `case Result.Ok(v):` / `Result.Err(e):`;
  exhaustiveness requires both arms with a binding/wildcard payload (`E0703` otherwise).
* Restrictions: `Result` cannot be printed/formatted, compared with `==`, boxed into `any`, used
  as a dict/set key, or passed across C ABI boundaries; match on it instead. `Result[T, E]` and
  `?` are native-only (`E0802` in compat).
* Tests: `tests/result.rs` covers file-not-found recovery via `std.fs`, owned string/list
  payloads across `?` and borrowed variables, generic `Result[T, str]` functions, region error
  payload promotion, compact-layout/no-unwind IR assertions, diagnostics, and an ASan/LSan stress
  run when the host clang provides the sanitizer runtime.

---

## 19. Compat exceptions (AX-047)

`compat` modules support Python-style exception handling:

```python
# archx: dialect=compat, version=1
try:
    x = int("not-a-number")
except ValueError as e:
    print("bad input:", e)
except (TypeError, LookupError) as e:
    print("other:", e)
else:
    print("parsed", x)
finally:
    print("done")
```

* **Syntax:** `try:` with one or more `except` clauses, optional `else:` (runs only after a
  normal try body), optional `finally:`; `except T:` / `except (T1, T2):` / bare `except:`;
  `except T as e:` binds the exception inside the handler only; `raise` (re-raise pending/active),
  `raise ValueError("message")` (or another built-in class constructor), and `raise e`.
  Native modules reject this syntax with `E0801`; compat rejects `Result[T, E]`/`?` with `E0802`.
* **Hierarchy:** built-ins are `BaseException` ? `Exception` ? `ArithmeticError`
  (`ZeroDivisionError`, `OverflowError`, `FloatingPointError`), `LookupError` (`IndexError`,
  `KeyError`), `ValueError`, `TypeError`, `AssertionError`, `RuntimeError`, `MemoryError`,
  `NameError` (`UnboundLocalError`), `OSError`, `ImportError`, `StopIteration`; direct
  `BaseException` subclasses are `SystemExit`, `KeyboardInterrupt`, `GeneratorExit`. `except T`
  also catches subclasses (e.g. `except LookupError` catches `KeyError`/`IndexError`); bare
  `except:` catches everything. `BaseException()`/`Exception()` etc. are built-in constructors
  taking zero or one message argument; `KeyError("k")` formats its message with Python-style
  quotes.
* **`finally`:** runs once on normal completion, after a matching handler, on `return`,
  `break`, `continue`, and uncaught exceptions. A `return`/`raise`/`break`/`continue` inside
  `finally` overrides the pending transfer and drops abandoned owned values/exceptions.
* **Runtime failures become exceptions in compat:** division/modulo by zero (int and float) ?
  `ZeroDivisionError: division by zero`; list/string/tuple index and empty `pop()` ?
  `IndexError`; missing dict key (`d[k]`, `d.pop(k)`, `del d[k]`) and `set.remove` ? `KeyError`
  with the key's repr; `list.remove(x)` missing ? `ValueError`; `int(s)`/`float(s)` parse,
  `chr` range, `ord` length, range/slice zero step, empty `split` separator ?
  `ValueError`/`TypeError`; `assert` ? `AssertionError`; raising a non-exception ? `TypeError`.
  Native modules keep their exit-101 `archx runtime panic:` traps.
* **Implementation and safety:** no LLVM `invoke`/`landingpad`/personality/`uwtable` and no
  `setjmp`/`longjmp`. A shared pending-exception pointer and active-exception pointer carry
  exceptions across calls; every fallible call/failure site branches through the same explicit
  RAII drops, region exits and `finally` completion records as normal exits. Exception objects
  are reference-counted process-heap `%ArchxExc` values (message + traceback frame list), never
  region-allocated; diverging regions cannot free an in-flight exception. Uncaught exceptions in
  `main` write a `Traceback (most recent call last):` with `File "...", line N, in func` frames
  to stderr and exit 1. C-ABI/library wrappers and native callers of compat code are not yet
  exception-aware, and `raise ... from`, exception chaining, user-defined exception subclasses
  (AX-052), and source excerpt/caret traceback lines are not implemented yet.
* **Tests:** `tests/exceptions.rs` runs 12 differential programs against CPython, checks uncaught
  traceback frames/exit status, asserts IR contains no LLVM EH/`setjmp`, covers coded parser
  diagnostics and native trap regression, and runs an ASan/LSan unwind stress program when the
  host clang ships an ASan runtime. Conformance probes `082`?`087` now pass.

---

## 20. New in v0.9.3: functions, I/O errors, entry points, numeric semantics

* **First-class functions and `Fn[...]` (AX-049):** functions and lambdas can be assigned, passed, returned and called indirectly (`f = sq; f(4)`, `apply(lambda x: x+1, 4)`, `map`/`filter` with function values, `sorted(key=...)`). Native code can annotate `Fn[[int, str], bool]`, `Fn[(int, str), bool]`, `Fn[int, int]` shorthand, or `Fn[[], None]`. Captures are copied into a refcounted closure environment with deterministic destruction; see `docs/AX049_FN_VALUES.md` for the ABI/ownership and safety/speed comparison. Full nested `def`/shared mutable cells are still pending AX-050.
* **Portable `IoError` and `Result`-returning I/O (AX-064):** `std.fs` now exports `IoError`, `error_from_errno`, `last_error`, and native `try_*` wrappers returning `Result[T, IoError]` for all fallible file/directory operations; `std.io` reuses the same `IoError`/mapping and adds `try_*` stream APIs with EOF/error distinction. Existing sentinel APIs remain available for backward compatibility. Example:

  ```python
  from std.fs import read_text_try, IoError
  match read_text_try("missing.txt"):
      case Ok(text): print(text)
      case Err(IoError.NotFound): print("missing")
      case Err(e): print("io error", e)
  ```

  See `docs/IO_ERRORS.md` for the full mapping and target tables.
* **Multi-file entry points and `__name__` (AX-067):** `__name__` is constant per module: `"__main__"` only for the root bin entry, canonical dotted module name for imports, and the module's own name for library roots. Imported modules skip `if __name__ == "__main__":` blocks (guards are folded away and guard-only dependencies emit no init call); top-level statements outside guards run once in dependency order. `archx run <module>` runs a source path or dotted/plain module name; see `docs/AX067_ENTRY_POINT.md`.
* **Numeric semantics spec and tests (AX-069):** `docs/SPEC.md` documents division, modulo, `**`, `int()`/`float()`, NaN/Inf, `-0.0`, overflow, rounding and formatting per dialect, with 60+ differential CPython edge cases in `tests/numeric_semantics.rs` and conformance probe 121. Compat matches CPython on exact `round`, large `int/int` division, comparisons, float `//`/`%`/`**` and shortest-round-trip formatting; fast-math is never used. Native differences and remaining boundaries are listed in `docs/SPEC.md`.
