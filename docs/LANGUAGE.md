# Archx Language Guide (current implementation)

This is the practical reference for what the Archx compiler in this repository accepts and does
**today** (through AX-046). It is written from the compiler, parser, tests, and behavior probes,
not from the older v0.8-era prose in parts of `USAGE.md`. For command details see
[`USAGE.md`](USAGE.md); for measured gaps see [`LIMITATIONS.md`](LIMITATIONS.md).

## 1. The design priority

Archx follows one strict priority order:

1. **Safety** - memory safety, bounds safety, checked overflow, deterministic ownership/drops,
   no use-after-free, no unchecked raw-pointer access by default.
2. **Speed** - compile to LLVM IR and native machine code; optimize layouts and IR, never by
   weakening a safety check.
3. **Flexibility** - Python-like readable syntax, dynamic `any` where useful, C FFI, generics,
   multiple target platforms.

If an optimization would require assuming away a safety property (for example `-ffast-math`,
unchecked indexing, or integer overflow wrapping by default), Archx does not take it.

---

## 2. Files, dialects and program structure

### Source files and directive

Valid extensions: `.archx.lang`, `.archx.lg`, `.ax.lang`, `.ax.lg`.

Every module **must** begin with a dialect directive on line 1:

```python
# archx: dialect=native, version=1
```

or

```python
# archx: dialect=compat, version=1
```

* There are two contracts: **`native`** (Archx systems semantics, trapping machine ints, byte
  strings) and **`compat`** (strive for CPython-compatible output: arbitrary-precision ints,
  code-point string units, `True`/`False`/repr formatting).
* A missing directive is `E0100`; a malformed/duplicate directive is `E0101`. `--dialect` can
  override a present directive, but never fill in a missing one.
* The module dialect selects semantics; it does not restrict most syntax. `def`, `func` and
  `fn` are accepted in both dialects; annotations are optional (untyped values become dynamic
  `any` where the type cannot be inferred).

### Layout rules

* Indentation is **4 spaces**; tabs in leading indentation are rejected.
* Blocks start after `:` and end at dedent.
* Statements end at newline; semicolons are not used.
* Comments start with `#`.
* `pass` is a valid no-op statement.
* Inline expression/conditional statements such as `a if cond else b` work.

### Script mode, functions and `main`

A module can be:

* **script mode**: top-level statements are executed in source order (the parser synthesizes a
  `main` for the module). Top-level bindings become module values; imported script modules run
  their top-level statements as module initialization.
* **explicit entry point**: `def main():` / `fn main():` / `func main():`, optionally with
  `if __name__ == "__main__":`.
* **library crate**: no `main` and no top-level statements needed (see section 11).

`main` cannot take parameters and returns `int` or nothing.

### Imports and visibility

```python
import util
import pkg.tools as tools
from util import answer, helper as h
from std.json import loads, dumps
from collections import repeat        # bundled stdlib aliases work too
```

* Imports are top-level only (`E0304` inside a function). Star imports (`from m import *`) are
  rejected.
* Module resolution is file-first: next to the importing file, then the root/module directory,
  then vendored package roots; bundled `std.*` modules are embedded in the compiler binary.
* Imports must be acyclic (`E0508`); unresolved modules (`E0507`), missing members (`E0504`),
  private members (`E0510`), and duplicate bindings (`E0505`) have dedicated diagnostics.
* Exported definitions use `pub` on the declaration head: `pub fn`, `pub class`/`pub struct`,
  `pub enum`, `pub NAME = literal`. `pub def` is rejected. Everything else is private.
* Exported functions get a stable module-qualified mangled symbol
  (`@archx_fn_<len>_<module>_<len>_<name>`); cross-module typed calls work, including a compat
  module calling a native `pub fn` (verified). Broadcast/boxed ABI wrappers for every dynamic
  cross-dialect signature are not finished yet (see AX-015 note in the audit).

---

## 3. Types

| Type spelling | Meaning / representation | Notes |
|---|---|---|
| `int` (also `i32`, `i64` in FFI signatures) | 64-bit signed machine integer, `i64` | Checked `+ - *` (overflow traps, exit 101) in both dialects; compat grows to arbitrary precision for `**`, oversized literals, and some shifts via internal `%ArchxBig`; narrowing back traps on overflow |
| `float` | IEEE-754 binary64 (`double`) | Printing matches shortest-round-trip Python; no `-ffast-math` |
| `bool` | `True`/`False` or `true`/`false` | `i1` in SSA; conditions require `bool` (no implicit Python truthiness) |
| `str` / `string` | Immutable UTF-8 string, 16-byte prefix-SSO `%ArchxStr` | Native: byte-oriented indexing/len; compat: code-point units; values <= 12 bytes stay in registers |
| `None` / `void` | Unit/no value or optional `None` | `None` literal has type `Void`/`NoneType`; use `T | None` for optional values |
| `list[T]` / `[T]` | Contiguous dynamic array `%ArchxVec` | `list` without `[T]` means `list[any]`; value semantics (see below) |
| `dict[K, V]` / `dict` | Insertion-ordered planar SIMD SwissTable dict | Keys must be hashable (`int`, `bool`, `str`, `any`); `dict` alone is `dict[any, any]` |
| `set[T]` / `set` | Planar SIMD hash set | `set` alone is `set[any]` |
| `tuple[T1, T2, ...]` / `(T1, T2, ...)` | Unboxed LLVM aggregate, zero heap | Also written `tuple[...]` / `(...)`; supports indexing, unpacking, multiple returns |
| `T | None` | Stack-inline `{ i1, T }` optional | Flow-sensitive narrowing after `is None`/`is not None` |
| `Result[T, E]` (native only) | Compact tagged union `{ i1, [N x i64] }` | `true` tag = `Ok(ok)` / `false` = `Err(err)`; payload at offset 8; `?` propagates the error type; unboxed and no unwind tables |
| `any` / `Any` | 24-byte tagged dynamic value `%ArchxAny` | Tags: None, bool, int, float, str, list, dict, set; guards deopt to generic helpers |
| `class Name` / `struct Name` | Unboxed value object `%ArchxStruct_Name` | Fields and methods; pass-by-value semantics; automatic SoA for local scalar-field arrays |
| `enum Name` | Tagged sum `{ i64 tag, [W x i64] payload }` | Algebraic variants, exhaustive `match` check |
| `Name[T]` | Generic type instantiation (PEP 695 style) | Monomorphized before LLVM; `class Box[T]` |
| `ptr` (native only) | Opaque raw pointer (`ptr` in LLVM) | Never dereferenced or printed; only passed/compared/returned through `extern "C"` |
| `cstr` (native only) | NUL-terminated C string (`char*`) | `str` arguments convert to a heap buffer at `extern "C"` calls; `str(cstr)` copies back |
| `None` in annotations | `-> None` or omitted return | `void` is also accepted as the internal spelling |

**Value semantics.** Lists, dicts, sets, strings, tuples, classes and enums are value types at
the language level: passing a list/class to a function gives the callee a copy (verified:
mutating `self`/list inside a function does not change the caller's binding), and
comprehensions/operations return new values. This avoids shared-mutation aliasing and is what
makes deterministic RAII drops and SoA optimization possible. C FFI raw pointers (`ptr`/`cstr`)
are the explicit boundary where C memory rules apply.

**`int` vs `float` operations (actual current behavior):**

* `int / int` produces a `float` with true division (`7 / 2 == 3.5`) in both dialects.
* Mixed `int`/`float` arithmetic widens the int to `float` in both dialects currently.
  (The dialect matrix lists a stricter native rule as *planned/not enforced*.)
* `//` is floor division (rounds toward negative infinity); `%` is checked remainder for ints.
  Float `%` is floor-mod in compat and IEEE `frem` in native.
* `**` with integer exponents is checked; compat grows to a big int when needed, native traps on
  overflow. Negative integer exponents trap and direct you to use floats.
* Bitwise `& | ^ << >>`, unary `- + ~`, comparisons, chained comparisons (`a < b < c`), `in` /
  `not in`, `and`/`or`/`not`, and `a if cond else b` are supported. Conditions must be `bool`.

---

## 4. Variable bindings

```python
x = 42                 # first assignment introduces the variable
x = "now a string"     # rebinding to another type promotes x to dynamic any
name: str = "Ada"      # optional annotation
let answer = 42        # `let` is accepted too (optional in current syntax)
```

* `let` is optional; the first assignment in a function/script introduces the variable.
* The **two-tier adaptive type engine** specializes variables that keep one type into unboxed
  registers/containers, and promotes genuinely mixed variables/containers/untyped parameters to
  24-byte `%ArchxAny`.
* Loop variables are function-scoped like CPython (`for j in range(2): ...` leaves `j == 1`).
* `del x`, `del xs[i]`, `del d[k]`, `global NAME`, slice assignment `xs[a:b] = ys`, and
  compound assignment (`+=`, etc.) are supported (with limitations in `LIMITATIONS.md` for some
  method/slice cases).
* Module constants: `NAME = literal` before the first statement can fold into compile-time
  constants; `pub NAME: T = literal` exports one. Rebound/nonliteral top-level bindings become
  script variables, not compile-time constants.

---

## 5. Functions, calls and lambdas

```python
def add(a: int, b: int) -> int:
    return a + b

fn multiply(a: int, b: int = 2) -> int:
    return a * b

func stringify(value) -> str:     # untyped parameter is dynamic `any`
    return str(value)

pub fn exported(x: int) -> int:   # visible to importers / C library export layer
    return x + 1
```

* `def`, `func` and `fn` are accepted spellings; the module dialect chooses the default calling
  contract. `pub fn` is the exported spelling in both dialects.
* Type annotations are optional; typed parameters/returns are statically checked where known,
  while untyped/dynamic values use `any`. Missing return on a path that promises a value is
  `E0702`.
* **Default parameters** and **keyword arguments** on user functions work:
  `rect(h=3, w=4)`, `greet("hi", punct="?")`. Unknown/duplicate keywords are compile errors.
* No `*args`, `**kwargs`, or starred call unpacking yet. No nested `def`/real closures yet.
* `lambda` is expression-only and zero-heap (lifted to a `fastcc` function out of explicit
  captures); it works bound to a name or inline as `key=`/`map`/`filter` with direct call
  lowering. General **first-class function values** and indirect calls are not implemented yet
  (AX-049).

---

### First-class functions and `Fn[...]` (AX-049)

```python
def sq(x: int) -> int:
    return x * x

apply = lambda f, x: f(x)     # functions/lambdas are values in both dialects
print(apply(sq, 5))            # named function value
print(apply(lambda x: x + 1, 4))

def make_adder(n: int) -> Fn[int, int]:
    return lambda x: x + n
```

* Functions and lambdas are first-class values: assign them, pass/return them, call indirectly.
  Native `Fn[...]` types accept `Fn[int, int]` (single argument shorthand),
  `Fn[[int, str], bool]` or `Fn[(int, str), bool]`, and `Fn[[], None]`.
* Captures are copied into a refcounted environment at closure creation (deterministic drop, no
  GC, no dangling stack captures); captureless/named functions use an immortal static env.
  Compat dynamic `any` values carry callable tag 9 with signature/arity guards; `map`/`filter`
  and `sorted(key=...)` accept function values and builtins like `len` in key position.
* `extern "C"` functions, bound methods, generic functions and `main` cannot be used as values;
  full nested `def`/shared mutable closure cells remain AX-050.

## 6. Control flow

```python
if cond:
    ...
elif other:
    ...
else:
    ...

while cond:
    ...
else:
    ...          # runs only if the loop finished without break

for i in range(10):          # 0..9; range(stop), range(start, stop, range(start, stop, step))
    ...
for i in 0..n:               # native ranged loop
    ...
for i in a..b step 2:        # optional step
    ...
for idx, value in enumerate(xs, start=1):
    ...
for ch in "abc":
    ...
for k, v in d.items():
    ...
for a, b in zip(xs, ys):
    ...
for x in xs:
    ...
else:
    ...

for x in xs:
    if x == target:
        break
    ...
# every loop form supports `break`, `continue` and `for ... else`
```

* Conditions must be `bool`; Python truthiness is not implicit (`if xs:`/`if 0:` is `E0402`,
  use `len(xs) != 0` or `bool(x)`).
* `range`/`enumerate` exist as first-class *values* only in compat (materialized lists). In
  native they are loop-position only; value use is `E0801` (`[i for i in 0..n]` instead).
* `match` / `case` supports literals, bindings, `_`, tuple patterns, `Enum.Variant(...)`
  destructuring, `|` OR-patterns and `if` guards; exhaustive matching of `enum`s is checked at
  compile time (`E0703`). Sequence/mapping/class patterns are not yet supported.
* `assert cond` / `assert cond, "msg"`: native traps with exit 101 on failure; compat raises
  `AssertionError` (catchable with `try`/`except`).
* **Compat exceptions (AX-047)**: `try:` / `except T as e:` (or `except (T1, T2):`, bare
  `except:`) / `else:` / `finally:` and `raise` / `raise Expr` / bare re-raise. Built-in classes
  form the CPython hierarchy (`BaseException` ? `Exception` ? `ArithmeticError` ?
  `ZeroDivisionError`/`OverflowError`, `LookupError` ? `IndexError`/`KeyError`, `ValueError`,
  `TypeError`, `AssertionError`, `RuntimeError`, ...). `finally` runs on normal completion,
  `return`, `break`, `continue`, and exceptions, with override semantics (a transfer inside
  `finally` replaces the pending one). Exceptions propagate through ordinary calls via a shared
  pending-exception slot and explicit CFG cleanup ? never LLVM `landingpad`/`setjmp`. Runtime
  failures in compat raise (`1/0` ? `ZeroDivisionError`, list/string/tuple OOB ? `IndexError`,
  missing dict/set keys ? `KeyError`, parse/range/slice/chr/ord/assert failures ?
  `ValueError`/`TypeError`/`AssertionError`); native keeps exit-101 traps. Uncaught compat
  exceptions print `Traceback (most recent call last):` frames (file, line, function) and exit 1.
  Known limits: no exception chaining (`raise ... from` rejected), no user-defined exception
  subclasses until inheritance (AX-052), tracebacks omit source-excerpt/caret lines, and some
  dynamic-`any` helper failures still trap.
* Native errors are values: `Result[T, E]` + `?` (section 8); `Result[T, E]` is native-only
  (`E0802` in compat).

---

## 7. Strings, lists, dicts, sets and tuples

### Strings

```python
s = "Hello" + " " + "Archx"     # concat, 16-byte SSO-aware
len(s)                          # native: byte length; compat: code-point count
s[0], s[-1], s[1:4], s[::-1]    # indexing/slicing; native bytes, compat code points
s.lower(), s.upper(), s.strip(), s.split(), split(sep),
s.find(sub), s.replace(old, new), s.startswith(x), s.endswith(x),
s.isalpha(), s.isdigit(), s.isalnum(), s.isspace(), s.isupper(), s.islower()
```

* Strings are immutable byte sequences; native `chr`/`ord` are byte-oriented (0..255), compat
  handles Unicode code points with a single code-point check.
* String literals support ordinary escapes (`\n`, `\t`, `\r`, `\"`, `\\`); `\uXXXX` escapes are
  **not** supported in string literals (f-string interpolation can embed `chr(...)` or raw UTF-8).
* f-strings (`f"...{expr}..."`, optional format specs like `{x:.2f}`) and `%` formatting on
  literal templates are supported. `print`, `str()` and f-strings share one dialect-aware
  formatter: compat renders `True`/`False` and repr-quoted string elements inside containers;
  native renders `true`/`false` and raw container elements.
* Not yet implemented: `str.title`, `str.count`, `str.strip(chars)` argument form,
  `str.zfill/ljust/rjust`, Unicode-aware native string semantics beyond bytes.

### Lists

```python
xs: list[int] = [1, 2]
xs.append(3)          # also push(xs, 3)
xs.pop()              # last element
xs + [4, 5]           # concatenation
[0] * n               # repeat (checked allocation)
xs[a:b:step]          # slicing with negative indices/steps
[len(xs) ...]         # comprehensions: [x * x for x in range(10) if x % 2 == 0]
```

Lists have value semantics (passing returns a copy; C FFI can cross pointers). Pythonic
`reversed`, `list * int` repetition, and some list method forms (`insert`/`remove`/`index`/`count`
on expression results) are still documented gaps.

### Dicts and sets

```python
d = {"alpha": 10, "beta": 20}   # optionally `d: dict[str, int] = {}`
d["alpha"] += 5
d.get("missing", -1), d.pop("beta"), d.keys(), d.values(), d.items(), d.clear()
for k, v in d.items():
    ...

u = {5, 3, 5, 1}                # set[int]
u.add(7); u.discard(99); 3 in u
```

Dict/set use a planar `<16 x i8>` SIMD SwissTable layout, preserve insertion order for dicts,
and support `1:1` indexing membership checks. `sorted(d)`/set-sort forms are not all supported
(see `LIMITATIONS.md`).

### Tuples

```python
t = (1, "x", True)
a, b, c = t
pair = min_max(xs)              # multiple return: return lo, hi, total
a, b = b, a                     # register swap
t[0], t[-1], len(t)             # indexing; tuple slicing is not implemented yet
```

Tuples are unboxed aggregates (`{ T1, T2, ... }`) with zero heap allocation and deterministic
recursive drops/clones where needed.

---

## 8. Classes, enums, optionals, generics, comprehensions

### Classes / structs

```python
class Body:
    x: float
    vx: float
    mass: float

    def __init__(self, x: float, vx: float, mass: float):
        self.x = x
        self.vx = vx
        self.mass = mass

    def integrate(self, dt: float) -> None:   # mutating self -> passed by pointer
        self.x += self.vx * dt

    def kinetic(self) -> float:               # read-only self -> passed by value
        return 0.5 * self.mass * self.vx * self.vx

b = Body(mass=2.0, x=0.0, vx=3.0)   # positional or keyword construction
```

* `class` and `struct` are synonyms for value objects. Fields can be declared as annotations
  and/or assigned in `__init__`. Constructors accept positional or keyword arguments.
* Methods taking/mutating `self` are lowered with a pointer receiver; read-only methods use
  value receiver and can inline. Local arrays of scalar-field structs can be transparently
  planarized to SoA (`[Body(...)] * n`) for SIMD/cache wins.
* **No inheritance/interfaces yet** (AX-052); no dunder operator/iteration overloading except
  `__init__` semantics (AX-053). Value semantics apply.

### `T | None` optionals

```python
def find(xs: list[int], threshold: int) -> int | None:
    for i, x in enumerate(xs):
        if x >= threshold:
            return i
    return None

idx = find([4, 9, 20], 20)
if idx is not None:
    print(idx + 1)             # narrowed to int
```

Optionals are stack-inline `{ i1, T }`; `is None` / `is not None` narrow the value in the guarded
branch and in conditional expressions.

### Enums and matching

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

`case` supports literals, bindings, `_`, tuple patterns, enum variants, `|` OR-patterns and
guards. Non-exhaustive enum matches are rejected at compile time.

### `Result[T, E]` and `?` (native only)

```python
enum IoError:
    NotFound
    Other(int)

fn read_checked(path: str) -> Result[str, IoError]:
    if not exists(path):
        return Err(IoError.NotFound)
    return Ok(read_text(path))

fn first_len(path: str) -> Result[int, IoError]:
    let body = read_checked(path)?     # Err(e) returns Err(e) from first_len
    return Ok(len(body))

match first_len(path):
    case Ok(n):
        print(n)
    case Err(IoError.NotFound):
        print("missing")
    case Err(_):
        print("other error")
```

* `Result[T, E]` is a native-only built-in type (`E0802` in compat). Its layout is
  `%ArchxResult_R_<ok>_<err> = type { i1, [N x i64] }` where `N = max(words(T), words(E))`;
  tag `true` = `Ok`, `false` = `Err`, payload starts at byte offset 8 (align 8). Scalar
  `Result[int, int]` is 16 bytes and never allocates.
* Constructors are `Ok(v)` / `Err(e)` and `Result.Ok(v)` / `Result.Err(e)`, plus explicit
  `Ok[T, E](v)` / `Err[T, E](e)`. The full result type comes from the expected binding/return/
  argument type or explicit type arguments; it is never guessed, and `T` is never implicitly
  wrapped in `Ok`.
* `?` is postfix on a `Result[T, E]` and requires the enclosing function/method to return
  `Result[_, E]` with the **exact same error type** (`E0402` otherwise). On `Ok(v)` it yields `v`;
  on `Err(e)` it clones/moves the error payload, promotes it out of any active `region:` block,
  runs the normal scope/temp/region cleanup, and executes a plain `ret` — ordinary control flow,
  no `invoke`/`landingpad`/unwind tables. Owned temporary operands are moved; borrowed operands
  are cloned before use/return.
* `match` on a Result reuses `case Ok(v):` / `Err(e):` (or `Result.Ok`/`Result.Err`) and
  exhaustiveness requires both arms with an irrefutable payload pattern (`_` or a binding).
* Payloads may be any sized native type except `None`/`void`, including strings, lists, structs,
  enums, nested Results and `any`. Only the active arm is dropped/cloned. `Result` itself cannot
  be printed, compared with `==`, boxed into `any`, or passed across `extern "C"`/C export
  boundaries (`E0402`/`E0401`/`E0301`); match on it and handle the payloads.

### Generics, comprehensions, generators, sorting

```python
def add[T](a: T, b: T) -> T:
    return a + b
class Box[T]:
    def __init__(self, value: T):
        self.value = value
    def get(self) -> T:
        return self.value

squares = [x * x for x in range(10)]            # list comprehension
evens = {x for x in range(20) if x % 2 == 0}   # set comprehension
table = {k: k * k for k in range(8)}           # dict comprehension
total = sum(x * x for x in range(101))         # generator fold, no list

xs = sorted(xs)                                 # inline stable merge sort
xs = sorted(words, key=lambda w: len(w), reverse=True)
xs.sort(key=lambda v: v % 3)
```

* PEP 695-style `[T]` parameters are monomorphized (explicit `add[int](...)` or inferred).
* `sum`/`min`/`max`/`any`/`all`/`len` fold `(... for ...)` generators directly. `zip`,
  `map`, `filter`, and `sorted`/`list.sort` are supported (see limitations for keyless sorting
  types and named `key=` functions).
* `lambda` is expression-only with zero-heap lifting; general function values are pending.

---

## 9. Regions and memory management

```python
def batches(rounds: int) -> str:
    acc = 0
    for r in range(rounds):
        with region:
            scratch = [0] * 512
            scratch[0] = r
            acc += scratch[0]
    with region:
        out = f"done {rounds} ({acc})"
        return out        # promoted to heap before region unwinds
```

* Both `with region:` and `region:` activate a 64 KiB bump-arena (`%ArchxRegion { cur, end, head,
  tail }`); allocations are pointer-bump fast and slabs are reused.
* Escape analysis rejects storing region-backed values into outer scopes; returning a region
  string/list from inside a region promotes it to the heap automatically.
* Default lifetime model is **deterministic RAII/drops**, no GC and no refcounting cycles. Every
  bound value is recursively dropped at scope exit or on early return. Cyclic ownership graphs
  are not handled yet (AX-062 pending).

---

## 10. Safety rules and escape hatches

### Default guarantees

* **Bounds**: list/string/tuple indexing and slicing are bounds-checked; negative indices wrap
  safely (Python style) and out-of-range access traps (or is rejected at compile time when
  statically known).
* **Integer overflow**: `int` `+ - *` traps on overflow (`archx runtime panic: integer overflow`,
  exit 101) instead of wrapping silently. Division by zero and `i64::MIN / -1` trap. Constant
  folding follows the same rules.
* **Allocation**: allocation sizes are checked against `2^47` and overflow; failed allocation
  calls `@archx_oom_fail` (exit 101) rather than producing a null pointer.
* **Strings**: embedded NULs are safe in native `str`; SSO guarantees exact lifetime; string
  operations check lengths.
* **Ownership/drops**: compiler-inserted RAII drops/clones maintain heap/regions; CI checks
  ASan+LSan and a leak gate.
* **`any`**: dynamic values are tagged; fast paths are guarded and deopt to generic runtime
  helpers on tag mismatch. `any` arithmetic with unsupported combos traps rather than UB.
* **Pattern matching**: enum `match` exhaustiveness is checked at compile time.
* **Raw pointers**: `ptr` is opaque — you cannot dereference it in Archx; `extern "C"` is
  native-only and requires a proof marker (below). C structs crossing FFI are limited to flat
  `int`-field (C `int64_t`) layouts with a target-matched ABI.
* **C string ownership**: `str`→`cstr` arguments allocate a temporary, freed after the call
  unless the parameter is annotated `@owned`; `str(cstr)` copies into an owned Archx string and
  traps cleanly on null instead of dereferencing it.

### Explicit unsafe escape hatches

Only native modules can use these; every use requires a non-empty `@archx.unsafe("proof")`
marker on the same declaration. Compat rejects them with `E0802`. Missing/empty proof is
`E0803`; proofs are recorded in `<output>.opt-outs.json` (and `extern_c` proofs) for audit.

```python
@archx.unsafe("loop index is bounded by construction")
@archx.boundscheck(False)
def fast(xs: list[int]) -> int:
    ...

@archx.unsafe("indices are always non-negative")
@archx.negative_index(False)
def fast2(xs: list[int]) -> int:
    ...

@archx.unsafe("operands fit in i64 by the caller's contract")
@archx.overflow(assume)
def wrap_add(a: int, b: int) -> int:
    return a + b       # plain two's-complement wrap, never LLVM poison
```

What the opt-outs actually mean:

* `@archx.boundscheck(False)` removes the runtime range check. A violated assumption is
  **memory-unsafe** (may read/write out of bounds); the GEP remains non-inbounds so LLVM is not
  told a false fact, but the source program is still responsible.
* `@archx.negative_index(False)` treats negative indices as-is instead of adding length.
* `@archx.overflow(assume)` emits plain `add/sub/mul` **without `nsw`** — a violated assumption
  wraps in two's-complement, never becomes LLVM poison/UB.
* `extern "C"` declarations similarly require `@archx.unsafe` and use `cstr`/`ptr` boundaries.
  The compiler converts/checks string ownership, but the C function's own memory behavior is
  trusted like any FFI call.
* `wrapping_add/sub/mul` are explicit native wrapping helpers (compat rejects them).

If you never write an `@archx.unsafe` opt-out or `extern "C"` declaration, Archx programs are
designed to be free of undefined behavior and memory-unsafety under the supported operations.

---

## 11. C FFI, libraries and targets in brief

* **`extern "C"`** (native only): `@archx.unsafe("...") extern "C" fn puts(s: cstr @borrowed) -> i32`.
  Supported boundary types: `int` (C 32-bit `int`), `float` (`double`), `bool` (`_Bool`), `ptr`,
  `cstr`, and flat structs of `int` fields (C `int64_t` fields) by value. `@owned`/`@borrowed`
  controls `str`→`cstr` buffer ownership; target-specific ABI lowering (x86-64 SysV, Windows x64,
  AArch64) matches clang. Unsupported layouts are rejected `E0301`.
* **`--crate-type`**: `bin` (default), `lib` (`.axlib` archive containing objects, `.axi`
  interfaces, manifest, symbol map), `staticlib` (`.a`/`.lib`), `cdylib` (`.so`/`.dylib`/`.dll`).
  Root `pub fn`s with C-ABI-safe signatures get `archx_export_<module>_<name>` wrappers and a
  `<stem>.symbols.json` map; library crates reject top-level statements and `main` (`E0304`).
* **Projects**: `archx.toml` `[package]` (`name`, `version`, `dialect`, `opt`, `targets`, `libs`,
  `lib_dirs`), `[profile.<name>]`, `[dependencies]`. `archx add` resolves/vendors packages and
  writes `archx.lock`; `archx build [--offline]` verifies lockfile and vendor checksums.
* **Cross-compilation**: `--target x86_64-linux|aarch64-linux|x86_64-windows|arm64-macos`,
  `--sysroot <dir>`, `archx target list`. Runtime IR, struct ABI, `dllexport`, artifact extensions
  and cache slots follow the selected target. `ARCHX_CC` selects clang/cross driver (e.g. zig cc
  wrapper).

---

## 12. Standard library overview

Bundled pure-Archx modules (usable with `from std.<name> import ...` and bare aliases):

| Module | Main surface |
|---|---|
| `std.sys` | `argc`, `argv`, `prog`, `arg`, `env` get/set/unset, `exit`, `abort`, `platform`, platform predicates, simple CLI args parser |
| `std.fs` | `read_text`, `write_text`, `append_text`, `open_read`/`open_write`/`append`, `close`, `read`, `write`, `flush`, `exists`, `remove`, `cwd`, `list_dir` (POSIX; Windows stub), path helpers (`join`, `basename`, `dirname`, `ext`, `stem`), `errno`/`strerror` |
| `std.math` | libm wrappers (`sqrt`, `sin`, `cos`, `pow`, `fmod`, `floor`, `ceil`, `fabs`, `fsum`, ...), constants (`pi`, `e`, `tau`), `isnan`/`isinf`/`isfinite` |
| `std.time` | `monotonic_ns`, `time_ns`, `monotonic`, `time`, `perf_counter`, `sleep`, `sleep_ms`, `sleep_ns`, UTC `strftime` |
| `std.io` | `stdin`/`stdout`/`stderr` handles, `write`/`writeln`, `flush`, buffering, `read`, `read_all`, `read_line`, `eof`; `print(file=...)` works without importing `std.io` |
| `std.collections` | `bisect_*`, value-returning heap helpers, `accumulate`, `pairwise`, `chain`, `repeat`, `islice`, `flatten`, `count_values`, `Deque(capacity)` |
| `std.string` | native byte-string helpers (`is_ascii`, `is_blank`, `capitalize`, `title`, `swapcase`, padding, `count_sub`, `find_last`, `remove_prefix/suffix`, `lines`, `words`, `truncate`, ...) |
| `std.json` | `loads`, `try_loads`, `is_valid`, `dumps`, `dumps_pretty` (CPython `json` formatting semantics) |

---

## 13. Python vs C vs Rust vs Archx comparison

### Positioning

| | **Python** | **C** | **Rust** | **Archx (current)** |
|---|---|---|---|---|
| Main goal | readable, flexible scripting | minimal portable systems language | safe systems language with borrow checker | readable Pythonic syntax + systems-level safety/perf |
| Execution | interpreter / GC / optional JIT | native (AOT) | native (AOT) | native via LLVM IR (clang `-O2` + optional LTO) |
| Memory management | refcount + GC | manual `malloc`/`free` | ownership + lifetimes, RAII, no GC | deterministic RAII drops/clones, no GC, value semantics + region arenas |
| Memory safety | runtime checks + refcount | none by default (UB on bugs) | compile-time borrow checks, safe by default | runtime bounds/overflow/allocation checks + safe default ops; explicit opt-out markers for unsafe checks; no borrow checker yet |
| Integer overflow | arbitrary precision, no overflow | undefined behavior for signed overflow | panics in debug, wraps in release unless checked | traps (exit 101) for machine `int`; compat `**`/literals grow to bigint |
| Error handling | exceptions | return codes/errno | `Result`/`Option` + `?` | native `Result[T, E]` + `?` (unboxed, exact error type, no unwind tables); compat `try`/`except`/`else`/`finally`/`raise` over explicit pending-slot CFG (no unwind tables); native runtime failures trap (exit 101), compat failures raise |
| Type system | dynamic typing + hints | static, weak, nominal | static, strong, algebraic + traits | optional static types + PEP 695 generics; `any` dynamic tier; tuples, `T | None`, enums; no traits/inheritance yet |
| Syntax feel | indentation, dynamic | curly braces/pointers | curly braces, strict types | indentation, Python-like; `def`/`fn`, classes, comprehensions, `match` |
| FFI | ctypes/C ext (GIL costs) | native | `extern`/unsafe, zero-cost FFI | `extern "C"` with unsafe proof + value/ownership annotations, staticlib/cdylib |
| Concurrency | GIL threads/async | manual/platform | safe threads | not implemented yet (AX-061 planned) |
| Optimization | interpreter overhead | compiler-dependent, UB assumptions | LLVM, borrow-check-free aliasing info | LLVM `-O2`, LTO, SoA planarization, SSO strings, SIMD dicts/sets, unboxed tuples/enums/optionals, region bumps |
| Works-in-practice | huge ecosystem | universal | growing ecosystem | small self-contained compiler/stdlib; no third-party ecosystem yet |

### Measured performance (from `ci/out/benchmarks.txt`, best-of runs on CI)

Archx currently beats Python by roughly **3.6x-53.2x** on Suites 2-7, matches `clang -O2` C on
several suites and beats it on the composite/SoA workload, and is in the same range as
`rustc -O` (Archx stripped binaries are in the **14-38 KB** range vs Rust's hundreds of KB).
Suite 1 (`primes`) is intentionally Python-favourable and Archx is slower there; benchmarks are
microbenchmarks, not a universal proof. All measured runs keep stdout byte-identical and zero
leaks under ASan/LSan/leak gates.

### Safety comparison summary

* **Python** protects memory by refusing direct pointers and checking indexes, but has GC and
  interpreter overhead; errors are exceptions.
* **C** is fast and flexible but has no bounds/overflow/lifetime safety by default; a single bug
  can corrupt memory.
* **Rust** proves memory/thread safety at compile time with a borrow checker and `Result`, at
  the cost of more upfront type/lifetime ceremony and a larger binary/toolchain.
* **Archx** aims for Python-like readability with C-like native speed by combining runtime
  safety checks (bounds, overflow, allocation, ownership drops), compact layouts, LLVM
  optimization, and explicit audited escape hatches. Today it is **safer and faster than
  Python**, **safer than C by default**, and **simpler/more dynamic than Rust**, while still
  missing Rust's compile-time borrow checker, traits, and exception/Result ergonomics.

---

## 14. What is missing / what to expect next

The authoritative measured gap list is [`LIMITATIONS.md`](LIMITATIONS.md) (25 documented
conformance gaps out of 124 probes today) plus the backlog at 51/128 work orders complete.
Major missing features in the P3 language track:

* exception chaining (`raise ... from`), user-defined exception classes, and source-excerpt
  traceback lines (within/after AX-047)
* real nested `def`/mutable-cell closures (AX-050) and generators/`yield`/`yield from` (AX-051),
  class inheritance/interfaces (AX-052), dunder
  operator/iteration overloading (AX-053), `*args`/`**kwargs`/unpacking (AX-054), general
  context managers (AX-055), `nonlocal`/full assignment targets (AX-056), decorators (AX-057),
  fuller pattern matching (AX-058), union types/traits/generic constraints (AX-059),
  `any` hardening (AX-060), async/threads/atomics (AX-061), move/borrow annotations & cycle
  handling (AX-062), optional `comptime` macros (AX-063).
* Other known gaps: `int(x, base)`, truthiness (`if 0:`), `str.title`/`count`/argument-strip,
  `reversed`, tuple slicing, `sorted` on sets/dict keys/named keys, several `any` operator
  edge cases, Windows `list_dir` stub, incremental query engine (AX-036 blocked), and
  cross-platform CI verification of the newest export/library paths.
