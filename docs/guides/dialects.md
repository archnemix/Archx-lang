<!-- User guide: choosing and using Archx's two dialects (compat and native). -->

# Dialects: compat vs native — which one do you write, and why

Archx is **one language with two contracts**. Every module declares which contract it is
written against, on its first line:

```python
# archx: dialect=compat, version=1
```

```python
# archx: dialect=native, version=1
```

There is no default and no guessing: a module without the directive is a compile error
(`E0100`), because the same text can legally mean different things in each dialect
(`1 << 64` is `0` in native and `18446744073709551616` in compat). The file extension never
selects the dialect, and `--dialect compat|native` on the command line overrides the
directive for single-module compilations only.

| | **compat** | **native** |
|---|---|---|
| Promise | Byte-identical stdout to CPython | Documented Archx semantics, built for speed |
| Think of it as | "my Python program, compiled" | "my systems program, Python-shaped" |
| Priority order | Safety > **Flexibility** > Speed (but still speedy) | Safety > **Speed** > Flexibility |
| Typical use | Porting/keeping Python code, scripts, data work | New performance-critical or systems code |

## What actually differs

Only **14 decisions** differ between the dialects. They live in one table in the compiler
(`src/dialect_rules.rs`) and the readable version of that table is generated in
[`../DIALECTS.md`](../DIALECTS.md) — if this guide and that table ever disagree, the table wins.
In plain language:

| Area | compat | native |
|---|---|---|
| `int` overflow | Traps at the same `i64` boundary (see bigint row below) | Traps (`archx runtime panic`, exit 101) |
| Big ints | Grows: `2**100` just works (fast `i64` path + heap tier) | No growth; out-of-range is an error |
| `1 + 1.5` | Widens to `2.5` | Rejected: operands must match |
| `7 / 2` | `3.5` (true division) | `3.5` (true division) |
| `print(True)` | `True` | `true` |
| `print([1, "a"])` | `[1, 'a']` (repr, quoted) | `[1, a]` (raw) |
| `len("héllo")` / indexing | 5 — counts Unicode code points | 6 — counts UTF-8 bytes |
| Runtime failure (e.g. `1 // 0`) | Raises a Python exception you can catch | Traps: panic message, exit 101 |
| `list(range(3))` as a value | Materializes to `[0, 1, 2]` | Rejected (`E0801`): `range` is a fused loop header only |
| `wrapping_add`, `@archx.boundscheck(False)` … | Rejected (`E0802`) | Allowed, with a proof (see below) |
| `dict`/`set` delete | Insertion order preserved | O(1) swap-remove: last entry fills the slot |

Everything else — syntax, classes, `enum`/`match`, comprehensions, generators, modules,
the stdlib — is the same language in both. Constructs that exist in only one dialect are
*limitations*, not silent divergences: the compiler rejects them with a coded error
(`E0801` dialect-specific, `E0802` forbidden opt-out) instead of guessing.

## Same program, both dialects

```python
# archx: dialect=compat, version=1
print(True, [1, "a"])      # → True [1, 'a']
print(7 / 2, 1 + 1.5)      # → 3.5 2.5
print(len("héllo"))        # → 5
print(list(range(3)))      # → [0, 1, 2]
```

```python
# archx: dialect=native, version=1
fn main():
    print(True, [1, "a"])  # → true [1, a]
    print(7 / 2)           # → 3.5
    print(len("héllo"))    # → 6   (bytes!)
```

## Choosing

- **Start in compat** if you are porting Python, need byte-identical output, want Python
  exceptions (`try`/`except`), arbitrary-precision ints, or_cp-style values
  (`list(range(...))`, first-class `range`/`enumerate`/`zip`).
- **Start in native** if you are writing new systems/performance code, want trapping
  arithmetic and byte-oriented strings, fused loops with no materialization, or proven
  safety opt-outs for hot paths.
- You can decide **per module**: a compat program may import a native module (the shared
  value ABI covers `pub fn` calls today). What is *not* finished yet (tracked as AX-015 in
  [`../IMPLEMENTATION_STATUS.md`](../IMPLEMENTATION_STATUS.md) §3): the full
  per-keyword ABI split and a dual-ABI `any` wrapper for compat callers of native code.
  Keep cross-dialect boundaries at module level and simple until that lands.
- A project build rejects dialect mismatches between linked modules with `E0102` rather
  than silently mixing contracts — fix the directive, don't fight it.

## Safety opt-outs (native only, proof required)

Native lets you switch off specific checks — `@archx.boundscheck(False)`,
`@archx.negative_index(False)`, `@archx.overflow(assume)`, `wrapping_add` and friends —
**only** together with `@archx.unsafe("your proof")`. The opt-outs are recorded in the
build artifact (`<output>.opt-outs.json`), so a binary that may wrap or skip checks is
identifiable without its source. In compat every one of these is rejected with `E0802`:
compat's contract is CPython behaviour, and unchecked arithmetic is not CPython behaviour.

This is deliberately stricter than the obvious precedent, Cython's compiler directives
(`boundscheck=False` etc.): Cython offers the same per-function switches with no proof
requirement, and its own guidelines warn that blindly decorating everything leads to
mystery segfaults and data corruption. Archx keeps the speed when you can state the proof,
and removes the foot-gun otherwise. Known limit today: opt-outs are function/method-level
only — block-level opt-outs are tracked (AX-022) and rejected for now.

## Errors you will meet

| Code | Meaning | Fix |
|---|---|---|
| `E0100` | Missing/malformed dialect directive | Add `# archx: dialect=compat, version=1` (or `native`) as line 1 |
| `E0102` | Linked modules disagree on dialect | Make the directives agree (project build) |
| `E0801` | Construct is dialect-specific (e.g. value-position `range()` in native, `try` in native) | Use it in the other dialect, or the documented alternative |
| `E0802` | Safety opt-out used where forbidden (compat) | Move the code to native + add `@archx.unsafe("proof")`, or drop the opt-out |

Run `archx explain E0801` for the full text of any code.

## How this compares to other languages (honestly)

- **Python** has one dynamic semantics: maximally flexible, but types are unchecked at
  runtime, hints are inert, and speed is whatever the interpreter gives you. Compat chases
  its *behaviour* without the interpreter's cost.
- **C** has one semantics too — with undefined behaviour as the escape hatch. Fast, and
  unsafe by default. Native Archx keeps the speed while making overflow/indexing defined
  (trap) unless you prove an opt-out.
- **Rust** has one static semantics and proves memory safety at compile time; the price is
  the borrow-checker learning curve (months to fluency for many) and compile times.
  Native Archx aims at the same "errors at compile time / defined traps at runtime"
  safety with Python-shaped syntax and RAII/regions instead of lifetimes.
- **Zig** bets on manual memory management plus runtime checks that exist in Debug/
  ReleaseSafe and are stripped in ReleaseFast; large codebases have hit the
  use-after-free limits of that bet. Archx checks are dialect contracts (traps in native,
  exceptions in compat), not build-mode suggestions.
- **Mojo** is *one* static language with Python-like syntax: it is explicitly not
  source-compatible with Python (no Python class system, negative indexing removed,
  `fn` removed in favour of unified `def`), and reaches Python through a CPython-runtime
  bridge whose per-call cost it then has to amortise. Archx instead makes Python
  compatibility a first-class compiled dialect, so the bridge cost is paid only where
  you choose compat semantics.
- **Cython** compiles Python to C with per-function directives (`boundscheck`,
  `wraparound`, `cdivision`) — the closest precedent for Archx's opt-outs, minus the
  proof requirement and dialect gate (see above).

Known limits of *our* approach today (full list in `IMPLEMENTATION_STATUS.md`): cross-dialect
ABI still partial (AX-015); the int-division matrix row is a shared placeholder (both
dialects do true division today; false-division probing is AX-086's open work); compat
bigint stops at the `i64` boundary for `+ - * // %` instead of growing everywhere CPython
does (AX-027); block-level safety opt-outs missing (AX-022). Mixed numeric arithmetic
**is** enforced (native rejects `1 + 1.5` with `E0401`; write `float(1) + 1.5`). None of
these change behaviour silently — each is a coded rejection or a documented divergence.
