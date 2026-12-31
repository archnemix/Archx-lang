# Archx

**Archx** is a compiled systems & application programming language with one goal: **1:1 readable like Python, as fast as (or faster than) C**.

Archx compiles Pythonic source code directly to **LLVM IR** (`clang -O2`), using the exact same optimizer and code generator as C, Rust, Swift, Zig, and Julia — with **zero garbage collector**, **zero external Rust crate dependencies**, and **14–34 KB** stripped native binaries.

> **Status (`v0.9.1` — Milestone 9.1)**:
> - **Comprehensions, generator folds, PEP 695 generics, zero-heap `lambda` & inline sorting** (new in `v0.9.0`): **list/set/dict comprehensions & nested comprehensions** (`[x * x for x in range(n) if x % 2 == 0]`, `[[r * c for c in range(k)] for r in range(n)]`) lowered to a fused loop with **one pre-sized allocation** and `memcpy`-cheap compaction, **generator reductions with no container at all** (`sum`/`min`/`max`/`any`/`all`/`len` over `(... for ... if ...)`), **PEP 695 monomorphized generics** (`def f[T](...)`, `class Box[T]`, implicit *and* explicit instantiation — `f(3)` or `f[int](3)`), **zero-heap `lambda`** bound to a name or inlined as `key=`, **`zip(...)`** as both a fused loop header and a materialized `list[tuple[...]]`, and **inline monomorphized `sorted`/`list.sort`** (stable bottom-up merge sort, `key=` inlined with a planar Schwartzian transform, `reverse=True` still stable) — no comparator callbacks, no boxing, no closure objects.
> - **Pythonic call & loop semantics** (new in `v0.9.1`): **default parameters** (`def greet(name: str, punct: str = "!")`), **keyword arguments on user functions** (`rect(h=3, w=4)`), **`for ... else`** (the `else` body runs only when the loop finished without `break`), **function-scoped loop variables** exactly like CPython (`for j in range(2): pass` then `print(j)` prints `1`, including nested loops and `for c in "ab"`), **`map`/`filter`** with named functions, soft builtins and inline `lambda`s (lowered to pre-sized loops, never to function values), and **keyless tuple sorting** (`sorted(pairs)` compares tuples lexicographically).
> - **First-class functions, typed I/O errors, multi-file entry points & numeric spec (new in `v0.9.3`)**: **first-class function values and `Fn[...]` types** (named functions, lambdas, captures/closure environments, indirect calls, `apply(lambda x: x+1, 4)`, higher-order `map`/`filter`, `sorted(key=...)` with function values), **portable `IoError` + `Result`-returning `std.fs`/`std.io` `try_*` APIs** with legacy sentinel compatibility, **`if __name__ == "__main__"` multi-file entry-point model** (`archx run <module>`, imported modules skip `__main__`), and a **normative numeric semantics spec** with 60+ CPython differential edge cases and exact `round`/comparison/float-format fixes (no fast-math).
> - **Compat exceptions (AX-047)**: `try`/`except`/`else`/`finally`, `except T as e`, bare/typed `raise`, a built-in exception hierarchy matched by ancestor masks, `finally` on `return`/`break`/`continue`/exceptions, and runtime failures (`ZeroDivisionError`, `IndexError`, `KeyError`, `ValueError`, `TypeError`, `AssertionError`, ...) lowered as explicit pending-exception CFG with deterministic RAII drops (no LLVM unwind tables/`setjmp`); uncaught exceptions print a CPython-shaped traceback to stderr and exit 1.
> - **1:1 Pythonic syntax, algebraic types, pattern matching & collections**: `def`, `class` (`def __init__(self, ...):` + `self` methods), **zero-heap tuples & multiple returns** (`(a, b, c)` / `tuple[T1, T2]`, `lo, hi, total = analyze(xs)`, `a, b = b, a`, `for k, v in pairs:`), **unboxed `T | None` optionals & flow-sensitive narrowing** (`if x is not None:` / `if x is None: return` / `x + 1 if x is not None else -1`), **algebraic `enum` sum types & exhaustive Pythonic `match`/`case`** (`|`, `if` guards, tuple & variant destructuring), **Planar `<16 x i8>` SIMD `dict` & `set`**, **Pythonic slicing & negative indexing** (`xs[a:b:step]`, `s[::-1]`, `xs[-1]`), **Smart Two-Tier Adaptive Typing (`any`)**, top-level scripts & `if __name__ == "__main__":`, `float` (`f64`), `range`, `enumerate`, `f"..."`, `print(*args, sep=..., end=...)`, `input([prompt])`, `//`, `**`, `assert`, `pass`, and `with region:`.
> - **Systems-grade performance & zero-UB safety**: **4.4×–65.9× faster than Python 3** on Suites 2–7, matching `-O2` C on Suites 3, 4, 5, 6 and 7 and `-O` Rust on 3, 4 and 5, beating both on Suite 3 (`ci/out/benchmarks.txt`; Suite 1 `primes` is Python-favourable by design and Archx is slower there) — including compiling **unchanged Python 3.10+ code (`examples/comparison/full_tour.py` == `full_tour_pythonic.archx.lang`, byte-for-byte identical!)** to run **27.3× faster than Python 3** (`19 ms` vs `519 ms`, against `clang -O2` `16 ms` and `rustc -O` `21 ms`), with `0` leaks verified across **11 targets under ASan + LSan** and **459 automated tests** (154 unit + 299 CLI + 2 conformance + 4 diagnostics) green on **Linux, macOS, and Windows**.

> - **Systems-grade performance & zero-UB safety**: **4.4×–65.9× faster than Python 3** on Suites 2–7, matching `-O2` C on Suites 3, 4, 5, 6 and 7 and `-O` Rust on 3, 4 and 5, beating both on Suite 3 (`ci/out/benchmarks.txt`; Suite 1 `primes` is Python-favourable by design and Archx is slower there) — including compiling **unchanged Python 3.10+ code (`examples/comparison/full_tour.py` == `full_tour_pythonic.archx.lang`, byte-for-byte identical!)** to run **27.3× faster than Python 3** (`19 ms` vs `519 ms`, against `clang -O2` `16 ms` and `rustc -O` `21 ms`), with `0` leaks verified across **11 targets under ASan + LSan** and **454 automated tests** (149 unit + 299 CLI + 2 conformance + 4 diagnostics) green on **Linux, macOS, and Windows**.

> - **Systems-grade performance & zero-UB safety**: **4.4×–65.9× faster than Python 3** on Suites 2–7, matching `-O2` C on Suites 3, 4, 5, 6 and 7 and `-O` Rust on 3, 4 and 5, beating both on Suite 3 (`ci/out/benchmarks.txt`; Suite 1 `primes` is Python-favourable by design and Archx is slower there) — including compiling **unchanged Python 3.10+ code (`examples/comparison/full_tour.py` == `full_tour_pythonic.archx.lang`, byte-for-byte identical!)** to run **27.3× faster than Python 3** (`19 ms` vs `519 ms`, against `clang -O2` `16 ms` and `rustc -O` `21 ms`), with `0` leaks verified across **11 targets under ASan + LSan** and **455 automated tests** (149 unit + 300 CLI + 2 conformance + 4 diagnostics) green on **Linux, macOS, and Windows**.
>
> **New here?** Read [`docs/LANGUAGE.md`](docs/LANGUAGE.md) for the current compact language guide, [`docs/USAGE.md`](docs/USAGE.md) for the complete user guide, [`docs/LIMITATIONS.md`](docs/LIMITATIONS.md) for the measured list of what is **not** supported yet (generated from 139 conformance probes that are valid Python *and* valid Archx; 117 match CPython and 22 gaps carry coded xfails, 84.2% strict: the 95% AX-115 target is not yet met), [`examples/comparison/`](examples/comparison/) for the 5-way `Python 3` / `Archx Pythonic` / `Archx Speed` / `C` / `Rust` showcase, and [`docs/Roadmap.md`](docs/Roadmap.md) for the roadmap.

## Install & Usage

You need **Rust** `1.75+` and **clang** `15+`:

```sh
cargo build --release

./target/release/archx examples/enums_matching.archx.lang --run                  # compile and run
./target/release/archx examples/comparison/full_tour_pythonic.archx.lang --run   # run 1:1 Python file natively!
./target/release/archx examples/comparison/full_tour_speed.archx.lang --emit-ir  # inspect LLVM IR
./target/release/archx examples/comprehensions_and_sorting.archx.lang --run       # v0.9.0 tour
./target/release/archx examples/pythonic.archx.lang -o app                       # native executable
```

## 1:1 Python Syntax + Algebraic `enum`s, Tuples, `T | None` & `match`

```python
enum Event:
    Circle(float)
    Rect(float, float)
    Idle

def stats_and_hit(xs: list[int], limit: int) -> ((int, int), int | None):
    lo, hi = xs[0], xs[0]
    found: int | None = None
    for i, x in enumerate(xs):
        if x < lo:
            lo = x
        if x > hi:
            hi = x
        if found is None and x >= limit:
            found = i
    return (lo, hi), found

def eval_event(ev: Event) -> float:
    match ev:                                   # compiler-verified exhaustive!
        case Event.Circle(r) if r > 10.0:
            return 3.14159 * r * r
        case Event.Circle(r):
            return 2.0 * 3.14159 * r
        case Event.Rect(w, h):
            return w * h
        case Event.Idle:
            return 0.0

(lo, hi), idx = stats_and_hit([12, 5, 42, 19], 20)
if idx is not None:                             # flow-sensitive narrowing: `idx` is `int`!
    print(f"range={lo}..{hi} hit={idx} area={eval_event(Event.Rect(4.0, 5.0))}")
```

## Benchmarks (`Python 3` vs `C` vs `Rust` vs `Archx`)

`benchmarks/run.sh` runs all **seven suites** across `python3`, `clang -O2 -ffp-contract=off`, `rustc -O`, and `archx -O2`, verifying byte-identical stdout via `cmp`. The table below is generated from the committed CI report by `python3 tools/sync_readme_benchmarks.py`, and CI fails if it drifts (`ci/out/benchmarks.txt`):

| Suite | Implementation | Best ms (mean) | vs Python 3 | Stripped KB |
|---|---|---:|---:|---:|
| **1. Scalar (`primes`)** | Python 3 (`python3`) | **48 ms (48)** | 1.0× | n/a |
|  | C (`clang -O2`) | 119 ms (119) | 0.4× | 14 KB |
|  | Rust (`rustc -O`) | 119 ms (119) | 0.4× | 330 KB |
|  | **Archx (`archx -O2`)** | 131 ms (131) | **0.4×** | **14 KB** |
| **2. Arrays (`arrays`)** | Python 3 (`python3`) | 3,950 ms (3,971) | 1.0× | n/a |
|  | C raw / checked (`clang -O2`) | 54 ms (55) | 73.1× | 14 KB |
|  | C checked, slice struct (`clang -O2`) | **52 ms (56)** | 76.0× | 14 KB |
|  | Rust (safe `Vec` `-O`) | 56 ms (57) | 70.5× | 331 KB |
|  | **Archx (safe `list[T]` `-O2`)** | 81 ms (82) | **48.8×** | **14 KB** |
| **3. Composite (`composite`)** | Python 3 (`python3`) | 1,147 ms (1,162) | 1.0× | n/a |
|  | C (`AoS + malloc/strcmp -O2`) | **22 ms (23)** | 52.1× | 14 KB |
|  | Rust (`Vec<Body> + String -O`) | 25 ms (26) | 45.9× | 332 KB |
|  | **Archx (`SoA + region + SSO -O2`)** | 23 ms (24) | **49.9×** | **14 KB** |
| **4. Pythonic Float N-Body (`nbody_float`)** | Python 3 (`python3`) | 4,088 ms (4,119) | 1.0× | n/a |
|  | C (`AoS Body* -O2 -lm`) | 67 ms (67) | 61.0× | 14 KB |
|  | Rust (`Vec<Body> -O`) | 67 ms (67) | 61.0× | 332 KB |
|  | **Archx (`Pythonic class + SoA -O2`)** | **62 ms (64)** | **65.9×** | **14 KB** |
| **5. Planar SIMD Dict (`dict_bench`)** | Python 3 (built-in C `dict`) | 276 ms (277) | 1.0× | n/a |
|  | C (`AoS open-addressing -O2`) | 61 ms (62) | 4.5× | 14 KB |
|  | Rust (`std::HashMap` `-O`) | 52 ms (52) | 5.3× | 354 KB |
|  | **Archx Static (`Planar SIMD + region`)** | **49 ms (49)** | **5.6×** | **22 KB** |
|  | **Archx Dynamic (`%ArchxAny dict[any]`)** | 71 ms (71) | **3.9×** | **22 KB** |
| **6. 5-Way Full-Feature Tour (`full_tour`)** | Python 3 (`full_tour.py`) | 519 ms (525) | 1.0× | n/a |
|  | **Archx Pythonic (`1:1 == full_tour.py`)** | 19 ms (19) | **27.3×** | **54 KB** |
|  | **Archx Speed (`SoA + region + enum`)** | 19 ms (19) | **27.3×** | **38 KB** |
|  | Clang C (`full_tour.c -O2 -lm`) | **16 ms (16)** | 32.4× | 18 KB |
|  | Rust (`full_tour.rs` `rustc -O`) | 21 ms (21) | 24.7× | 377 KB |
| **7. Comprehensions, Generators, `zip` & Inline Sorting (`pipelines`)** | Python 3 (`pipelines.py`) | 48 ms (48) | 1.0× | n/a |
|  | **Archx Pythonic (`1:1 == pipelines.py`)** | 11 ms (11) | **4.4×** | **38 KB** |
|  | Clang C (`pipelines.c -O2`) | 13 ms (13) | 3.7× | 18 KB |
|  | Rust (`pipelines.rs` `rustc -O`) | **10 ms (11)** | 4.8× | 399 KB |

See [`examples/comparison/`](examples/comparison/), [`benchmarks/README.md`](benchmarks/README.md), and [`docs/OPTIMIZATION.md`](docs/OPTIMIZATION.md) for the side-by-side code and `-O2` LLVM IR proofs.

## Architecture

```text
.archx.lang source (1:1 Python syntax + optional SoA / region: / enum speedups)
    │
    ▼  src/lexer.rs + src/parser.rs
ast::Program (classes/__init__, enums, functions, match/case, tuples, synthesized main)
    │
    ▼  src/codegen/ (Adaptive 2-Tier Engine, Tuples/T|None/Enums, Planar SIMD dict/set, SoA, region:, SSO, RAII)
LLVM IR (textual .ll)
    │
    ▼  clang -O2 (-lm on Unix, -llegacy_stdio_definitions on Windows MSVC)
Native Executable (Linux ELF, macOS Mach-O, Windows PE .exe — 14–34 KB stripped)
```

## Guarantees CI enforces

These are checked on every push, so they are properties of the project rather than claims in a README:

| Property | Gate |
|---|---|
| **Same source → same artifact.** Emitted IR *and* the linked binary are byte-identical across compilations (including a separate process with a different hash seed), and stdout/stderr never depend on the build. | `ci/reproducibility.sh` (AX-012) |
| **CPython conformance is measured, not assumed.** 139 programs that are legal Python *and* legal Archx run under both; 117 match CPython and 22 documented coded xfails remain (84.2% strict; target 95% not yet met); a divergence must carry a documented `xfail` reason, and a stale marker fails the build. | `cargo test --test conformance` (AX-007), [`docs/LIMITATIONS.md`](docs/LIMITATIONS.md) (AX-008) |
| **No leaks, no UB.** Every target runs under ASan + LSan, plus an independent `--wrap=malloc` leak gate on Linux. | ASan/LSan steps in `.github/workflows/ci.yml` |
| **Every emitted module verifies.** Each generated `.ll` is re-parsed and verified by LLVM, at `-O2` as well as unoptimised. | `ci/verify_ir.sh` (AX-009) |
| **The compiler can tell you what costs time.** `archx explain-perf` prices every expression by representation tier (`static` / `iterator` / `any` / `heap` / `unwind`) and prints a concrete native rewrite for each costly one — never just "this is slow", and never a fix that removes a check. | `src/explain_perf.rs` (AX-018) |
| **Every dialect divergence is one table row.** `compat` and `native` cannot disagree by accident: each difference is decided in `src/dialect_rules.rs`, and `--dialect-matrix` (with [`docs/DIALECTS.md`](docs/DIALECTS.md)) is generated from it. | `tests/cli.rs` (AX-016) |
| **Every diagnostic is coded and explainable.** A message that ships without a code fails the suite (it scans the compiler's own source), and `--message-format=json` is parseable by construction. | `tests/error_codes.rs` (AX-011), [`docs/ERROR_CODES.md`](docs/ERROR_CODES.md) |
| **Overflow traps instead of wrapping.** Checked `i64` arithmetic and checked `abs`/`pow` trap on overflow, and the constant folder obeys the same rule. | trap probes in `tests/cli.rs` (AX-002) |

## License

MIT
