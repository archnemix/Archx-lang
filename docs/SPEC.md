# Archx Language and Semantics Specification

Status: **normative for the current compiler** (`v0.9.1` development tree, Wave-2
post-merge). This document is the single dedicated specification for the language and
its numeric behaviour (AX-114 language reference + AX-069 numeric reference):

* **Sections 1-12 (numeric reference, AX-069):** the two dialects, every numeric operator
  and conversion, special values (`NaN`, `Infinity`, `-0.0`), rounding/formatting,
  overflow and bigint boundaries, LLVM lowering choices and rejected alternatives.
* **Sections 13-22 (language reference, AX-114):** evaluation order, the type system,
  ownership/RAII and the memory model, ABI/data layouts, dialect rules, the error model,
  the explicit undefined-behaviour boundary, toolchain profile contracts, and a
  traceability table mapping every known implementation-vs-CPython divergence to a
  conformance probe or a tracked gap/work-order status.

When the prose and a test disagree, the test is the evidence and the prose is a bug to fix
alongside `tools/gen_limitations.py --check`, `tools/gen_tracker.py --check` and the
documented feature notes in `docs/AX*.md`.

The acceptance suite is `tests/numeric_semantics.rs` together with the conformance
probe `tests/conformance/121-num_semantics_edges.py` (171 pinned compat output lines
exercising more than 60 distinct numeric edge cases).

---

## 1. Dialect contract at a glance

| Behaviour | `dialect=compat` | `dialect=native` |
|---|---|---|
| Promise | byte-identical stdout to CPython 3.12+ for supported programs | documented deterministic Archx semantics (speed/systems oriented) |
| `int` storage | `i64` fast path + arbitrary-precision `%ArchxBig` tier for growth paths | trapping `i64` only; out-of-range literals are rejected with `E0202` |
| `int + - *` overflow | raises catchable `OverflowError` at the `i64` boundary (does **not** grow automatically; see §8) | traps: `archx runtime panic: integer overflow`, exit 101 |
| `**`, oversized literals, `<<`/`>>` | grow through `%ArchxBig` (`BigIntGrowth`) | checked/trapping `i64` |
| `float` | IEEE-754 binary64 (`double`), no fast-math | same |
| `int / int` | `float`, true division, correctly rounded for `i64` operands | same |
| float `%` | CPython floor-mod (`-7.0 % 3.0 == 2.0`), zero remainder has divisor sign | raw IEEE `frem` (truncated remainder, `-7.0 % 3.0 == -1.0`) |
| float `//` | CPython `float_divmod` formula (handles underflow/infinite divisor like CPython) | `floor(a / b)` |
| float `**` edge cases | raises `ZeroDivisionError` for `0.0 ** negative`; raises `OverflowError` when finite operands overflow the double range | raw IEEE/libm result (`0.0 ** -1.0 == inf`, `2.0 ** 1024 == inf`) |
| float `//` / `%` / `/` by `0.0` | raises `ZeroDivisionError` | IEEE result (`1.0 / 0.0 == inf`, `0.0 / 0.0 == nan`, `7.0 // 0.0 == inf`, `7.0 % 0.0 == nan`) |
| runtime failures | catchable Python exceptions (`ZeroDivisionError`, `OverflowError`, `ValueError`) | exit code 101 with `archx runtime panic: ...` |
| float printing | shortest round-trip decimal, CPython notation (`nan`, `inf`, `-inf`, `-0.0`) | same |
| `round()` | CPython decimal-exact semantics (see §7) | same for representable results; non-finite/out-of-range conversion traps |
| comparisons | exact mathematical comparison between int/bigint and float | exact for `i64`/float; no bigint tier |

`bool` is a distinct type in Archx today (`True + 1` is rejected; `bool` is not
implicitly an `int`). Boolean-to-number conversion via `int(True) == 1` / `float(True) == 1.0`
works.

---

## 2. Numeric representations

* **`int` (`Type::Int`)** is a signed 64-bit two's-complement machine integer (`i64`) in
  both dialects. Every non-wrapping arithmetic instruction is checked:
  `+`, `-`, `*` use `@llvm.s{add,sub,mul}.with.overflow.i64`; overflow raises
  `OverflowError` (compat) or calls `@archx_int_overflow_fail` (native, exit 101).
  Unary `-` is checked the same way (`-i64::MIN` traps/raises); `abs(i64::MIN)` is
  checked and traps/raises.
* **`BigInt` (`Type::BigInt`)** exists only through the compat bigint growth paths. It is
  represented as `%ArchxBig = { i64 small, ptr heap }`: a tagged inline `i64` fast path
  when the value fits, otherwise a heap buffer `[i64 signed_len][u64 limb0]...` with
  little-endian magnitude limbs. `BigInt` arithmetic (`+ - * // % **`), shifts, unary
  `-`, `abs()` and exact comparisons are arbitrary precision. Narrowing boundaries
  (indexing, `range`, `int(big)`, etc.) trap/raise when the value does not fit `i64`.
* **`float` (`Type::Float`)** is IEEE-754 binary64 (`double`). Archx never emits
  fast-math flags (`fast`, `reassoc`, `nnan`, `ninf`, `nsz`, `arcp`, `afn`,
  `contract`) and compiles with `clang -O2 -ffp-contract=off`, so each source floating
  operation performs exactly one IEEE rounding step (no implicit FMA contraction).
  This is checked by `numeric_ir_carries_no_fast_math_flags` in
  `tests/numeric_semantics.rs`.

---

## 3. Division and modulo (`/`, `//`, `%`, `divmod`)

### 3.1 Integer `/` (true division)

`int / int` always produces `float`.

* Divisor `0` raises `ZeroDivisionError` (compat) or traps (native).
* For operands with magnitude `<= 2^53`, the lowering is a direct `sitofp` pair plus
  one `fdiv`; both integers are exactly representable in binary64, so the result is
  correctly rounded.
* When either operand has magnitude `> 2^53`, compat calls
  `@archx_i64_div_to_f64`. That helper treats `|a|, |b| <= 2^63` as unsigned
  magnitudes, computes the 53-bit quotient and exact remainder with integer long
  division, and applies round-to-nearest-even. This replaced the old
  `q + r/b` two-step approximation, whose second rounding could differ from CPython
  by one ulp (found by random differential testing). `0 / -b` produces `-0.0`;
  `i64::MIN / -1 == 2^63` is representable and exact.
* If an operand is `BigInt`, the current lowering converts both operands to `double`
  (correctly rounded via `@archx_bigint_to_f64`) and performs `fdiv`; overflow to an
  infinite value raises `OverflowError` (compat). This is **not** CPython's exact
  rational division and can differ in the last ulp for large bigint quotients (see
  §11).

### 3.2 Integer `//` (floor division) and `%` (floor modulo)

Both dialects use Python's floor convention for integer operands:

* `a // b = floor(a / b)` (toward negative infinity: `-7 // 3 == -3`, `7 // -3 == -3`).
* `a % b` has the sign of the divisor (`-7 % 3 == 2`, `7 % -3 == -2`); the result is
  `0` when divisible.
* Lowering is `sdiv`/`srem` followed by a branchless sign correction:
  `q -= (r != 0 && (a^b) < 0)`, `r += b` when `r != 0` and signs differ. This avoids
  the `i64::MIN / -1` `sdiv` trap via a safe-divisor select and the
  `i64::MIN % -1` `srem` trap.
* Constant folding obeys the same floor semantics (including negative constants).
* Divisor `0` raises `ZeroDivisionError` / traps.
* `i64::MIN // -1` (which would be `2^63`) raises `OverflowError` in compat and
  traps in native instead of wrapping; `i64::MIN % -1 == 0`.
* `divmod(a, b)` for two `int`s returns `(a // b, a % b)` using the same emitters,
  so it matches CPython for all i64 edge signs and zero-divisor exceptions. It is
  not yet implemented for `BigInt` or `float` operands (see §11).
* `BigInt // BigInt` and `%` use the arbitrary-precision limb divider with Python
  floored signs. The single-limb fast path is only taken for a positive divisor
  `<= i64::MAX`; a single magnitude limb with bit 63 set (`> 2^63`) uses the general
  limb divider, avoiding a `u64` shift overflow that previously produced wrong
  quotients for values such as `16886731087192614258`.

### 3.3 Floating-point `/`, `//`, `%`

* Float `/` is plain IEEE `fdiv`. Compat raises `ZeroDivisionError` when the divisor
  compares equal to zero (including `-0.0`); native keeps IEEE results
  (`1.0 / 0.0 == inf`, `-1.0 / 0.0 == -inf`, `0.0 / 0.0 == nan`).
* Compat float `//` and `%` implement CPython's `float_divmod` algorithm. For `%`:
  `frem(a, b)` is adjusted by adding `b` when the non-zero remainder and divisor have
  opposite signs; a zero remainder takes the divisor's sign (`copysign(0.0, b)`), and
  a NaN remainder stays NaN. For `//`: compute `r0 = frem(a, b)`, `div = (a - r0)/b`,
  subtract `1.0` and add `b` in the sign-fix case, apply `llvm.floor`, apply
  CPython's `div - floor > 0.5` upward correction, and use `copysign(0.0, a/b)`
  when `div == 0`. This fixes cases where naive `floor(a/b)` disagrees with CPython:
  `-5.0 // inf == -1.0`, `5.0 // -inf == -1.0`, and underflowing tiny ratios such as
  `1.727414120987218e-179 // -2.651519284816759e+199 == -1.0`.
* Native float `//` is `floor(a / b)` and native float `%` is plain LLVM `frem`.
  These are deterministic IEEE results, but deliberately not CPython's floor-mod
  semantics (documented divergence; see §10).
* Compat `+`, `-`, `*`, `/`, `//`, `%` reject a zero float divisor with
  `ZeroDivisionError` in all of `/`, `//`, `%`; `0.0 ** negative` is handled in §4.

---

## 4. Exponentiation (`**`)

### 4.1 Integer `**`

* Non-negative integer exponents use exponentiation by squaring with checked
  `@llvm.smul.with.overflow.i64`; compat `int ** int` grows through `%ArchxBig` when
  the result exceeds `i64` (`BigIntGrowth`), native traps on overflow.
* `0 ** 0 == 1`, `1 ** n == 1`, `(-1) ** n` alternates sign, `0 ** positive == 0`.
* A negative literal exponent (`2 ** -1`, `(-2) ** -3`, `(10 ** 30) ** -1`) takes the
  float path: the base is widened to `double` (bigint via correctly rounded
  `@archx_bigint_to_f64`) and `llvm.pow.f64` is called; `0 ** -1` raises
  `ZeroDivisionError` in compat (native yields `inf`). Results such as
  `(10**30) ** -1 == 9.999999999999999e-31` match CPython because CPython also
  converts the base through double for a negative integer exponent.
* A **non-literal** negative exponent (e.g. `a = 2; b = -1; a ** b`) cannot change the
  static result type from integer to float. In compat this reaches
  `@archx_neg_exp_fail` and traps with `archx runtime panic: negative exponent in
  integer ** (convert to float first)` (exit 101); native does the same. This is a
  documented limitation of static result typing, not a wrong numeric value.
* `i64` overflow on negative `**` results, or `BigInt` sizes beyond memory, are not
  representable; overflow raises `OverflowError` / traps per the overflow rule.

### 4.2 Float `**`

* Both dialects lower to `llvm.pow.f64` (platform libm `pow`, matching CPython's
  libm call on the same host).
* Compat guards: base comparing equal to `0.0` (including `-0.0`) with exponent `< 0`
  raises `ZeroDivisionError`; finite base and finite exponent whose result is
  `±inf` raise `OverflowError` (`2.0 ** 1024`, `1e308 ** 2`, `1e-300 ** -400`).
  `inf ** 2 == inf` and `2 ** inf == inf` remain non-raising.
* Native has no guard: `0.0 ** -1.0 == inf` and `2.0 ** 1024 == inf`.
* **Complex results are not representable.** CPython returns a `complex` for a
  negative finite base with a non-integer exponent (e.g. `(-1.0) ** 0.5`); Archx has no
  `complex` type and returns `nan` (compat and native). This is documented in §11;
  programs must avoid complex-valued `**`.

---

## 5. Conversions: `int()`, `float()`, `bool()`

### 5.1 `int(x)`

| Input | Compat | Native |
|---|---|---|
| `int` | identity | identity |
| `float` | truncates toward zero; NaN raises `ValueError`; `±inf` or value outside `[-2^63, 2^63)` raises `OverflowError` | same checks, but failures trap exit 101 |
| `bool` | `0` / `1` | same |
| `str` | parses optional surrounding whitespace, `+`/`-`, decimal digits, and `_` separators (`int(" -17 ")`, `int("1_000")`); invalid text raises `ValueError` | same / traps on parse failure |
| `BigInt` | narrows to `i64`; OverflowError-style trap if out of range (`int(10**30)` cannot return a bigint because `int()` is typed `int`) | n/a |
| other | compile-time error | compile-time error |

`int(float)` performs explicit NaN and range checks before `fptosi`; the old
saturating `llvm.fptosi.sat` was removed from this path because it silently mapped
`int(1e19)` to `i64::MAX`, `int(inf)` to `i64::MAX` and `int(nan)` to `0`.
`int(-0.0) == 0`. Values such as `int(-9223372036854775808.0)` and
`int(9223372036854774784.0)` are accepted exactly. (CPython returns arbitrary-precision
integers outside the `i64` range; Archx's typed `i64` boundary is documented in §11.)

### 5.2 `float(x)`

| Input | Compat (and native when applicable) |
|---|---|
| `float` | identity (including `-0.0`, NaN, infinities) |
| `int` | `sitofp` to double, correctly rounded for all `i64` values (including `2^53+1 -> 9007199254740992.0`) |
| `bool` | `0.0` / `1.0` |
| `str` | parses decimal/scientific text, surrounding whitespace, `+`/`-`, `_` separators, `inf`/`Infinity`/`nan` with optional sign (`float("  inf ")`, `float("-NaN")`); overflow text such as `"1e400"` yields `inf` like CPython; malformed text raises `ValueError` |
| `BigInt` | correctly rounded conversion (`@archx_bigint_to_f64`, round-to-nearest-even); if the magnitude rounds above the finite double range (exponent field >= 2047), raises catchable `OverflowError` in compat / trap in native (`float(10**400)`, `(10**400) + 0.0`) |

`archx_bigint_to_f64` was rewritten from a limb-accumulation loop (which rounded each
limb to double before accumulating and could be one ulp off) to direct extraction of
the top 53 bits, guard/sticky bits, and tie-to-even rounding, assembling the IEEE bit
pattern without allocation. Random differential testing over 50+ large integers now
matches CPython's `float(big)` exactly.

---

## 6. NaN, Infinity, `-0.0`, and comparisons

* **NaN**: printing/stringifying always produces `nan` (never the CRT's `-nan(ind)`).
  `nan == nan` is `False`, `nan != nan` is `True`; `<`, `>`, `<=`, `>=` against any
  value are all `False`. Comparisons use ordered predicates (`oeq`, `olt`, `ogt`,
  `ole`, `oge`) or the unordered-aware comparison helpers.
* **Infinity**: prints as `inf` / `-inf`. `inf == inf` is `True`; finite integers of
  any size compare less than `+inf` and greater than `-inf`.
* **`-0.0`**: unary `-`, multiplication by `-1`, `-0.0 + 0.0`, `0.0 * -1.0` and
  `-0.0` literals preserve the sign bit; `-0.0 == 0.0` is `True`; `str(-0.0)` and
  printing produce `-0.0`; `abs(-0.0)` produces `0.0`. Compat float modulo and floor
  division produce signed zero according to CPython's `copysign` rules; native float
  `frem`/`floor(a/b)` follow IEEE operand signs.
* **Exact mixed `int`/`float` and `bigint`/`float` comparisons**:
  * `i64` vs `double`: `@archx_cmp_i64_f64` returns `-1/0/1` for the exact
    mathematical ordering or `2` for unordered. It checks infinities and the
    `[-2^63, 2^63)` range, truncates the double only inside that range, compares the
    integer parts, and compares the double against the exact integer cast back to
    detect a fractional remainder. Therefore `2**53 + 1 > float(2**53)` is `True` and
    `2**53 + 1 == float(2**53)` is `False` (widening the int to double would get both
    wrong).
  * `BigInt` vs `double`: `@archx_bigint_cmp_f64` forwards small-form values to the
    i64 helper and compares heap values by sign, bit length, and exact decoding of
    the float `M * 2^exp2` into up to 17 stack limbs. This handles `10**30 == 1e30`
    (`False`), `10**30 > 1e30` (`True`), and `10**400 > float('inf')` (`False`)
    without ever converting the bigint to a double (which would overflow or lose
    precision).
  * Bigint/int comparisons use `@archx_bigint_cmp`.

---

## 7. Rounding and float formatting

### 7.1 `round()`

* `round(int)` is the identity. `round(int, ndigits)` with `ndigits >= 0` is the
  identity; with `ndigits < 0`, `@archx_round_i64_ndigits` computes the nearest
  multiple of `10^k` with ties-to-even using pure integer arithmetic and a checked
  final multiply:
  * `k = -ndigits`; `k >= 20` always rounds to `0` (all i64 magnitudes are below
    `5 * 10^19`);
  * `k == 19` only rounds to `0` for `|x| <= 5 * 10^18`, and raises `OverflowError`
    (compat) / traps (native) otherwise;
  * `1 <= k <= 18`: `q = trunc(x / 10^k)`, `r = x % 10^k`, adjust away from zero iff
    `|r| > 10^k/2` or `|r| == 10^k/2` and `q` is odd, then `q * 10^k` checked.
  * Results that would exceed `i64` raise `OverflowError` (compat) / trap (native).
    `ndigits` is evaluated at runtime (variables are supported and produce the same
    i64 result).
* `round(float)` (no `ndigits`) uses `llvm.rint.f64` (round-half-to-even) and then
  the checked float-to-i64 conversion: `round(2.5) == 2`, `round(3.5) == 4`,
  `round(-2.5) == -2`, `round(-0.0) == 0`. NaN raises `ValueError`, infinity or an
  out-of-i64-range result raises `OverflowError` (compat) / traps (native).
* `round(float, ndigits)` (return type `float`) calls
  `@archx_round_f64_ndigits`:
  * non-finite input returns itself unchanged (`round(inf, n) == inf`,
    `round(nan, n) != round(nan, n)`), matching CPython;
  * `ndigits > 323` returns the input unchanged; `ndigits < -308` returns signed zero;
  * `ndigits >= 0`: `snprintf("%.*f", ndigits, x)` followed by `strtod` — libc's
    fixed-point rounding is exact and ties-to-even on the exact decimal expansion,
    matching CPython's `_Py_dg_dtoa`-based rounding (`round(2.675, 2) == 2.67`,
    `round(1.005, 2) == 1.0`, `round(1e300, 10) == 1e300`);
  * `ndigits < 0` (`k = -ndigits`, `1..308`): render `x` with `snprintf("%.30f")`
    (enough fractional digits to decide every tie and side of a tie, since a double
    near the half-way point of a decimal decade differs from it by ~1e-16 relative),
    then round the integer decimal digits directly with ties-to-even, append `k`
    zeros, and `strtod` once. This avoids scaling by an inexact `10**k` double, which
    previously produced last-ulp errors for large magnitudes
    (`round(-7.239170728756835e+63, -25)`).
  * `round(x, 0)` returns a float (`5.0`, `-0.0`), unlike `round(x)` which returns an
    `int`.

### 7.2 Float formatting (`print(float)`, `str(float)`, container repr)

`@archx_fmt_float_buf` implements CPython's `repr(float)` contract:

1. NaN/Inf are spelled `nan`/`inf`/`-inf` directly from the sign/exponent bits.
2. Finite values use the shortest decimal that round-trips: the helper binary-searches
   the minimal precision `p` in `1..17` for which `sprintf("%.*g", p, x)` parsed by
   `strtod` equals `x`, then renders once at that precision. The binary search
   (monotone round-trip property) needs ~5 conversions instead of up to 17 and still
   finds short representations such as `5e-324` (which naive `%.15g` prints as
   `4.94065645841247e-324`).
3. Output notation follows Python: scientific when the decimal exponent is `< -4` or
   `>= 16`, fixed otherwise (`1e15` -> `1000000000000000.0`, `1e16` -> `1e+16`,
   `1e16 + 2.0` -> `1.0000000000000002e+16`, `1.5e16` -> `1.5e+16`, `1e-5` ->
   `1e-05`, `0.0001` -> `0.0001`). Integral fixed values append `.0`; integral
   scientific values keep the `e` form (`1e+16`, not `1.0e+16`).
4. Negative zero prints `-0.0`.

Validation: 814 random/edge doubles compared against CPython with 0 byte
differences after this rewrite.

---

## 8. Overflow and bigint boundaries (compat)

The compat contract currently has a two-tier integer model with explicit boundaries:

* **Growth paths** (arbitrary precision): integer literals outside `i64`, `int ** int`
  (`BigIntGrowth`), and compat shifts `<<`/`>>`. Results are `BigInt` values with exact
  `+ - * // % **`, unary negation, `abs`, and exact comparisons. `float(BigInt)` and
  mixed bigint/float comparisons are exact/correctly rounded as described above.
* **Machine-word paths**: `+ - *`, unary `-`, `abs`, `//`, `%` on `int` operands are
  checked `i64` operations. If the result does not fit `i64`, compat raises a
  catchable `OverflowError` (native traps exit 101). They do **not** automatically
  widen to `BigInt` (e.g. `x = 9223372036854775807; x + 1` raises in compat, whereas
  CPython returns `9223372036854775808`). This is a documented limitation (§11).
* **Narrowing boundaries**: `int(big)`, indices, `range` bounds, and `BigInt`
  shifts/exponents that must become a machine word produce the existing
  `big int too large to fit in machine int` trap when out of `i64` range.
  `BigInt` true division converts to double and raises `OverflowError` on double
  overflow (`(10**400) / 1`).

No overflow path wraps silently: every `i64` addition/subtraction/multiplication is
checked via the `with.overflow` intrinsics or checked arithmetic, and native
`@archx.overflow(assume)` emits plain wrapping instructions **without** `nsw`/`nuw`
(a violated assumption wraps deterministically rather than becoming poison).

---

## 9. Native deterministic differences (pinned by tests)

The Rust test `native_numeric_semantics_are_deterministic` pins the complete native
transcript; `native_numeric_failures_trap_exit_101` checks ten failure cases exit 101
with `archx runtime panic`. The key deterministic choices:

* Integer arithmetic, `**`, `//`/`%` divide-by-zero, `i64::MIN // -1`, `int(float)`
  NaN/Inf/out-of-range, `round(float)` NaN/Inf/out-of-range and overflowing
  `round(int, ndigits)` all trap with exit code 101 (no exceptions, no wrap, no silent
  saturation).
* Floating-point arithmetic is IEEE binary64 with libm `pow`/`frem`/`floor`; divide by
  zero and `0.0 ** negative` produce IEEE infinities/NaN; overflow of finite `pow`
  produces `inf` instead of raising.
* Float formatting, shortest round-trip printing, `round(float, ndigits)`,
  `round(int, negative)`, exact `int / int` and exact `i64`-vs-float comparisons share
  the same implementations as compat, so those results are deterministic and match
  CPython for representable inputs.
* Native has no BigInt tier and rejects out-of-i64 literals with `E0202`.

---

## 10. Implementation options researched and rejected/selected

Safety > speed > flexibility was the selection rule. All fast-math and undefined-
behaviour options were removed first before comparing safe alternatives.

### 10.1 Integer division/modulo lowering

| Option | Safety | Speed | Flexibility | Decision |
|---|---|---|---|---|
| `sdiv`/`srem` truncating directly | wrong sign for `//`/`%` | fastest hardware idiv | trivial | rejected for Python floor semantics; kept as primitive under correction |
| `sdiv`/`srem` + branchless sign correction (select/add) | safe after guarding `b==0` and `MIN/-1` | 2 idivs for `a//b, a%b`; no branch divergence | works for const and runtime operands | **selected** for both dialects' integer floor ops |
| Bias-to-positive + `udiv` | requires careful overflow handling at `i64::MIN`; risk of wrong/UB if miscomputed | similar | lower | rejected (no measured win, higher risk) |
| libcall/software division | safe | much slower | portable | rejected for default; only bigint limb divider uses bit-serial long division |
| Compiler constant folding with wrapping | wrong for `-7 % 3` / overflow | compile-time | — | fixed to use checked/floor arithmetic; overflow leaves unfolded so runtime check fires |

### 10.2 `int / int` true division

| Option | Safety / correctness | Speed | Decision |
|---|---|---|---|
| `sitofp` + `fdiv` for all inputs | wrong rounding above 2^53 (int loses bits before divide) | fast | rejected for large operands |
| Old two-step `q + r/b` (`f64`) | double rounding: last-ulp differences found by differential fuzz | fast | rejected |
| `f80`/`f128` intermediate divide then truncate | non-portable (Windows `long double == double`); double-rounding still possible near midpoints; soft-float runtime dependency | unknown | rejected |
| libc `strtod` of decimal rational | correct | slow/alloc | rejected |
| Exact `i64` bitwise long-division helper for `|a|,|b| > 2^53`, fast `sitofp`+`fdiv` path otherwise | correctly rounded, no UB, no allocation | small-operand path unchanged; measured 3M varying divisions 18.4 ms fast vs 54.7 ms exact helper (~3×; ~12 ns extra only for huge operands) | **selected** |

### 10.3 Float modulo / floor division

| Option | Semantics | Decision |
|---|---|---|
| LLVM `frem` only | IEEE truncated remainder (`-7 % 3 == -1`) | **selected for native** (documented divergence) |
| Compat floor-mod `frem` + sign correction + zero-sign fix | matches CPython `%` incl. infinities and signed zero | **selected for compat** |
| Compat `floor(a/b)` | differs from CPython on infinite divisor / underflow (`-5//inf`, tiny ratio) | rejected |
| CPython `float_divmod` formula (`frem`, `(a-r)/b`, floor + 0.5 correction, `copysign(0, a/b)`) | matches CPython `//` exactly on edge cases | **selected for compat** |
| Fast-math (`reassoc`, `nsz`, `nnan`, `arcp`, `contract`) | breaks NaN, signed-zero, exact rounding contracts | rejected outright (compiler emits none; test guards IR) |
| libm `fmod` | same IEEE result as `frem` | no benefit; rejected |

### 10.4 Float `pow` and rounding

| Option | Correctness / safety | Decision |
|---|---|---|
| LLVM `llvm.pow.f64` (libm `pow`) | same host libm CPython uses; no fast-math | **selected** for float `**` |
| Custom exp/log approximation | last-ulp and special-case mismatches | rejected |
| Compat guards: zero-negative -> `ZeroDivisionError`, finite overflow -> `OverflowError` | matches CPython exception behaviour | **selected for compat**, absent in native |
| Naive `round`: `x * 10^n`, `rint`, `/ 10^n` | wrong ties (`round(2.675, 2)` -> `2.68`), overflows at `1e300`, wrong negative-digit handling | rejected/removed |
| `snprintf("%.*f")` + `strtod` for `ndigits >= 0`; decimal-digit rounding with `%.30f` for negative digits | decimal-exact, ties-to-even, matches CPython across fuzz | **selected** for `round(float, ndigits)` in both dialects |
| Pure integer decimal rounding for `round(int, negative)` | exact for i64, no double round-off, checked overflow | **selected** |

### 10.5 Float formatting

| Option | Correctness | Speed | Decision |
|---|---|---|---|
| `printf("%.17g")` always | not shortest (`0.1` prints `0.1000...`), wrong notation threshold | fast | rejected |
| sequential precision `1..17` with `%.*g` + `strtod` | shortest round-trip, fixes subnormals | up to 17 conversions (~9 µs/call measured) | improved |
| binary search precision `1..17` + final render | short, same shortest result (814-value fuzz clean) | ~5 conversions (~3.8 µs/call measured, ~2.3× faster than sequential; 100k values 384 ms vs 901 ms) | **selected** |
| Ryu/Grisu implementation in IR | fastest possible | large implementation/portability surface | deferred (no external crates; correctness first) |
| fast-math or CRT default `%g` for NaN | `-nan(ind)`, `-nan` mismatch | — | rejected; special-case bytes `nan`/`inf`/`-inf` emitted directly |

### 10.6 Mixed comparisons and bigint conversion

| Option | Correctness | Decision |
|---|---|---|
| Widen int/bigint to double and `fcmp` | loses bits above 2^53; `10**400` traps/rounds to inf; wrong equality/order | rejected |
| Exact i64/float helper and bigint/float limb-decoding helper | matches CPython mathematical comparison incl. NaN/inf; allocation-free | **selected** |
| Old bigint->double limb accumulation | double rounding off by 1 ulp | replaced by direct top-53-bit extraction with guard/sticky tie-to-even |
| Small-limb divider assuming positive divisor `<= 2^63` | wrong quotient when divisor limb has bit 63 set | fixed by routing such divisors to general limb divider |

### 10.7 Type-level and LLVM safety choices

* All checked integer arithmetic uses `llvm.s{add,sub,mul}.with.overflow.i64`; no
  `nsw` is emitted without a proven range, and the unsafe opt-out (`@archx.overflow
  (assume)`) emits plain wrapping arithmetic without poison-producing `nsw`.
* Division/modulo guard zero before `sdiv`/`srem`, and guard `i64::MIN / -1`, the only
  LLVM `sdiv`/`srem` overflow cases; `fptosi` only executes after explicit range
  checks.
* The compiler passes `-ffp-contract=off` to clang; emitted numeric IR contains no
  fast-math flags (verified by a dedicated IR test).
* Platform libm is used only where CPython itself uses the same libm (`pow`, `fmod`,
  `floor`), so results agree on a given host without claiming cross-libm
  transcendental bit-identity.

---

## 11. Known limitations (measured, not silent)

These are the remaining numeric gaps after AX-069. They are documented and are not
covered by the pinned CPython-matching transcript:

1. **BigInt true division / BigInt mixed with float arithmetic** converts bigint
   operands to correctly-rounded `double` then performs IEEE ops rather than CPython's
   exact rational rounding. Differential test of 60 random bigint quotients found
   last-ulp differences in 15 cases. Use `//`/`%` for exact bigint quotients or keep
   operands within `i64` for exact `/`.
2. **Compat `int` arithmetic does not grow at the `i64` boundary for `+ - * // %`,
   unary `-`, `abs`.** Those raise catchable `OverflowError` (native traps). Growth is
   implemented for `**`, oversized literals, and compat shifts. This is the existing
   two-tier design (AX-027), not silent wrapping.
3. **`int(float)` / `round(float)` / `int(big)` target `i64`.** Out-of-range results
   raise `OverflowError` / trap rather than producing arbitrary-precision Python ints
   (`int(1e19)` raises in Archx compat; CPython returns `10000000000000000000`).
   `round(bigint, n)` is rejected at compile time.
4. **`divmod()` is implemented for two `int`s only** (not BigInt/float operands);
   `min`/`max` require matching numeric types (no mixed int/float arguments).
5. **Non-literal negative integer exponents** (`a ** b` where `b` is not a negative
   literal) trap in compat/native instead of returning a float, because the static
   result type is integer; literal negative exponents work and return float.
6. **Complex results are not representable**: `(-1.0) ** 0.5` returns `nan` instead of
   CPython's complex value. Negative real bases with fractional exponents are outside
   the numeric tower.
7. **Native float `%`/`//`** intentionally differ from CPython (IEEE `frem` and
   `floor(a/b)`), and native float divide-by-zero / `0.0 ** negative` produce IEEE
   `inf`/`nan` rather than raising.
8. **Transcendental libm functions** (via `std.math`) can differ across platforms in
   the last ulp because libm is not correctly rounded; this matches CPython on the
   same host but is not a cross-platform bit-identical guarantee.

---

## 12. Verification performed for AX-069

* `tests/numeric_semantics.rs`: 4 tests — compat suite matches CPython and pinned
  transcript (171 output lines, >=60 cases), native deterministic transcript,
  9 native trap cases (exit 101 + panic text), and no-fast-math IR check.
* `tests/conformance/121-num_semantics_edges.py`: added to the differential
  conformance harness; matches CPython byte-for-byte in compat.
* `cargo test --bin archx` (117 unit tests), existing integration suites
  (`error_codes`, `exceptions`, `result`, `stdlib_*`, `ffi`, `libraries`, `targets`,
  `package`), and `conformance`.
* Differential fuzz runs used during development (not committed): 814 random/edge
  floats formatted vs CPython (0 diffs), 270 edge/random `round(..., -k)` cases
  (0 diffs after fix), 503 mixed numeric operations (0 diffs after fixes), 60 random
  large bigint quotients (15 last-ulp diffs -> documented limitation §11.1).

---

# Part II - Language reference (AX-114)

## 13. Dialects, source contract and conformance

Every module starts with a directive on line 1:

```python
# archx: dialect=compat, version=1    # or dialect=native
```

* `version` must be `1`; the directive accepts either `# archx:` or `#archx:` spacing and
  arbitrary field order/spacing. A missing directive is `E0100`; a malformed, unknown or
  duplicate directive is `E0101`. `--dialect compat` cannot substitute for a missing
  directive; it only overrides one that is present (the emitted IR comment records
  `source=cli`).
* File extensions (`.archx.lang`, `.archx.lg`, `.ax.lang`, `.ax.lg`, plus `.py` accepted by
  `archx migrate`/`check --against-python`) are hints, never a dialect selector.
* Source is UTF-8, indentation-delimited (4-space blocks; malformed indentation is rejected;
  `archx fmt` canonicalises tabs/indentation with `--check` drift gating).
* Syntax is mostly shared between dialects, while semantics are chosen per module by the
  directive. `def`, `func` and `fn` are accepted spellings in both; the module dialect
  chooses the ABI. Dialect-only features (`Result`/`?` and `extern "C"` in native;
  `try`/`except`/`raise` in compat) are rejected in the other dialect with `E0801`/`E0802`.
* **compat** aims for CPython-compatible stdout and exception behaviour on the supported
  subset; **native** provides deterministic Archx systems semantics (trapping `i64`,
  UTF-8 byte strings, explicit `Result[T,E]`/`?`). Neither dialect silently wraps integer
  overflow or skips bounds checks.
* Conformance is measured by `tests/conformance/` (currently **139 probes** against CPython
  3.14.11 locally and 3.11/3.12/3.13 in CI): **117 matched, 22 coded xfails, 0 diverged,
  0 xpass, 0 invalid markers/probes, 0 skipped = 84.2% strict**. The AX-115 target is 95%;
  it is **not met**, and every gap is listed in section 22 and `docs/LIMITATIONS.md`.
  Documented xfails are not counted as passes; `tests/conformance/baseline.json` carries
  the rising ratchet floor (84.1726%).

## 14. Evaluation order and execution model

* **Entry and module initialisation.** A binary root module executes its top-level
  statements in source order (in a synthesized script `main`) or its explicit `main`.
  Imported modules are initialised once, dependencies before importers, through their
  `__archx_init_<module>` functions; only the program root treats `if __name__ ==
  "__main__":` as true (imported modules fold `__name__` to their dotted name and prune
  guard-only functions). Library roots have no program entry. `archx run <module>` is a
  host-only convenience wrapper around the same model.
* **Bindings.** The first assignment introduces a binding; `let` is optional. Annotations
  are optional. A binding that keeps one static type is unboxed; a binding that is
  reassigned with another type is represented as dynamic `%ArchxAny` (with guards on each
  use). Loop variables are function-scoped and remain bound after the loop, matching
  CPython. `del`, slice assignment, augmented assignment, `global` and tuple unpacking are
  implemented for the forms covered by the test suite; unsupported forms are compile
  errors, not silent reinterpretations.
* **Expression order.** Operands of binary operators, call arguments and container
  literals are evaluated left to right; `and`/`or` short-circuit; chained comparisons
  evaluate each operand once and short-circuit. Function arguments bind to parameters in
  declaration order and keyword arguments are resolved by name (duplicate/unknown
  keywords are compile-time errors). One measured exception is tracked in section 22:
  `060-list_append_pop` (`print(xs, xs.pop())` formats an earlier argument after a later
  mutation).
* **Assignments and places.** Assignments to a local, field, index or slice evaluate the
  right-hand side once. Containers have value semantics: reading a nested place produces
  an owned clone and a subsequent mutating operation (`d[k][i] = v`, `self.items.append(x)`,
  `groups[k].append(v)`, `self.meta[k] = v`) writes the modified owner back into its parent
  place; function parameters and `self` whose contents are mutated are cloned first so a
  callee cannot alias the caller's value. Explicit class instances are reference objects
  (identity semantics); plain native structs and built-in containers are values.
* **Statements and control flow.** `if` requires a `bool` condition (no implicit Python
  truthiness; gap `009-pass_and_truthiness`); `while`, `for`, `enumerate`, `dict.items`,
  `zip`, tuple-unpack and comprehensions execute bodies in source order. `break` skips a
  loop's `else`; normal exhaustion/`continue` runs it, including all fused loop forms.
  `return` unwinds scopes with deterministic drops; `try`/`except`/`else`/`finally` and
  `with region:` preserve cleanup on every exit path (see sections 16 and 19).
* **Generator suspension.** A call to a generator function creates a suspended coroutine
  and returns a generator value; nothing in its body runs until the first `next()`/`send()`
  or iteration step. `yield` evaluates its expression when reached, suspends the frame and
  resumes after the caller sends a value; `yield from` delegates and forwards `send`/
  return values. Abandoning a generator destroys its frame and drops live locals/regions.

## 15. Type system and value domains

Archx uses a hybrid static/dynamic type system: typed code lowers to unboxed SSA and
checked machine operations; genuinely dynamic values use the 24-byte tagged `%ArchxAny`
with guarded fast paths and deoptimisation/traps for unsupported dynamic combinations.

| Type | Meaning and rules |
|---|---|
| `int` / `i64` / `i32` (FFI spellings) | Signed 64-bit machine integer in native (trapping `i64`); compat uses the `i64` fast path plus `%ArchxBig` growth for `**`, oversized literals and shifts. `+ - *`, unary `-`, `/`, `%`, `abs`, narrowing trap/raise on overflow (`E0202` rejects out-of-range native literals). `bool` is distinct from `int` (gap `040-num_bool_is_int`). |
| `float` | IEEE-754 binary64 (`double`), no fast-math, `-ffp-contract=off`; see sections 1-12 for exact NaN/Infinity/-0.0, rounding, `%`/`//`, `**` and conversion rules. |
| `bool` | `true`/`false` or `True`/`False`; SSA `i1`, stored as `i8` in containers. Conditions require `bool`. |
| `str` / `string` | Immutable UTF-8 bytes in a 16-byte `%ArchxStr` SSO representation. Native `len`/index/slice use bytes; compat uses Unicode code points (gap table records method gaps such as `title`, `count`, `strip(chars)`, `zfill/ljust/rjust`). |
| `None` / `void` / `T \| None` | `None` literal/absence; `T \| None` is a stack-inline `{ i1, T }` optional (`0 = None`, `1 = Some(T)`) narrowed flow-sensitively. |
| `list[T]` / `[T]` | Growable contiguous `%ArchxVec` of `T`; value semantics, recursive drops/clones; negative indices wrap safely (Python-style; disabled by `@archx.negative_index(False)`); fallible accesses raise `IndexError` in compat or trap in native. |
| `dict[K, V]` / `set[T]` | Insertion-ordered open-addressed/SIMD SwissTable-style dictionary or set; hashable keys only; value semantics; missing keys raise `KeyError` in compat or trap in native. |
| `tuple[T1, ...]` | Unboxed LLVM aggregate `{ IR(T1), ... }`, zero heap in static types; supports indexing/unpacking/multiple returns; tuple slicing is a tracked gap (`077-tuple_basic`). In dynamic `any`, tuples use tag 10. |
| `enum Name` | Stack-inline tagged sum type `{ i64 tag, [W x i64] }`, exhaustiveness checked in `match`, per-variant drop/clone/promotion. |
| `struct Name` | Value aggregate with fields and methods, unboxed/topological layout; can be planarised to SoA for fixed local arrays. |
| `class Name` / `trait` | Polymorphic reference object: single class base, multiple traits/interfaces, `super()`, MRO resolution, refcounted heap object + `{ptr}` handle, direct call when a unique implementation is provable and vtable dispatch otherwise. Compat class instances have reference identity; plain native structs remain values. See section 17 and `docs/AX052_INHERITANCE.md`. |
| `Result[T, E]` (native) | Compact unboxed `{ i1, [N x i64] }`; `Ok`/`Err` constructors, exhaustive `match`, and `?` propagate the error arm with RAII cleanup. Cannot be printed, boxed into `any`, compared with `==` or exported across the C ABI. |
| `Fn[[P...], R]` | First-class function value: named functions, lambdas, nested closures; captures by value in a refcounted environment, with direct-call fast path for non-escaping nested functions. Builtins, `extern "C"` functions, generic functions and generator functions are not first-class values. |
| `ptr` / `cstr` (native FFI) | Opaque pointer / NUL-terminated C string boundary types; `ptr` cannot be dereferenced in Archx; `cstr` conversion and `@owned`/`@borrowed` rules are described in section 20. |
| `any` | 24-byte tagged dynamic value (tags in section 17); guards/shape checks trap/raise on invalid operations; mixed-type containers may become `list[any]`. |
| exception types (compat) | Built-in hierarchy (`BaseException` → `Exception` → `ArithmeticError`/`LookupError`/`ValueError`/`TypeError`/`OSError`/`RuntimeError`/`ImportError`/`StopIteration`/`SystemExit`/`KeyboardInterrupt`/`GeneratorExit`, etc.); values are refcounted `%ArchxExc` records with traceback frames. |

Function signatures may omit annotations (parameters become dynamic `any` where inference
cannot prove a concrete type); generic functions/structs/templates are monomorphised before
codegen. Missing returns on value-returning paths and provable type/arity/name mismatches
are compile-time diagnostics (`E0702`, `E04xx`, `E05xx`). Type-changing rebindings are
explicitly boxed rather than silently reinterpreted.

## 16. Ownership, RAII and the memory model

Archx has **no tracing garbage collector**. Memory safety is built from deterministic
value ownership plus a small set of explicitly proven lifetime mechanisms:

1. **Value semantics and recursive RAII.** Containers and aggregates own their elements;
   copying an owning value deep-clones it; scope exit, overwrite, `return`, `break`,
   `continue`, exception unwinding and generator destroy drop owned values in reverse,
   deterministic order. Closures capture owned values by clone (or copy scalars) and drop
   them with the environment.
2. **Heap containers.** `%ArchxVec`, `%ArchxStr` (long form), `%ArchxBig`, dict/set headers,
   closure environments, boxed class objects and generator wrappers are heap/region-owned
   and refcounted where identity is shared. Reference-counted graphs with cycles are not
   collected (cycles leak; documented limitation). Allocation sizes are checked against
   `2^47`; allocation failure calls `@archx_oom_fail` (exit 101) rather than returning null.
3. **Scoped regions (`region:` / `with region:`).** A `%ArchxRegion { cur, end, head, tail }`
   bump-allocates from 64 KiB aligned slabs; leaving a region rewinds it in O(1). Static
   escape analysis rejects storing region-backed values into outer scopes; returning a
   region value promotes it to heap ownership (or an implicit frame region) before unwind.
   The allocator never hands region pointers to `free`/`realloc`.
4. **Escape-analysis promotion (AX-094).** Non-escaping fixed-size lists (<= 4096 bytes)
   become entry-block `alloca`s with a negative capacity marker so drop/growth paths treat
   them as borrowed; dynamic non-escaping lists, SoA planes and string-producing
   initialisers use an implicit per-frame region separate from lexical `region:` scopes.
   Escaping returns and `?` error arms deep-clone promoted fields and emit proof records
   (`site=stack-promote`, `region-promote`, `return-promote`). Calls/captures
   conservatively escape; loop-local dynamic allocations and aggregates in list buffers
   stay on the heap (see `docs/AX094_ESCAPE.md`).
5. **Refcounted identities.** Boxed class/trait objects, closure environments and generator
   wrappers use non-atomic refcounts; drops run destructors deterministically. They must
   not be shared across OS threads (section 20). Function closure cycles also leak.
6. **Static proofs.** Optimised arithmetic uses `nsw`/`nuw` only when a proof is emitted
   inline (`archx.proof`) and validated by `tools/audit_proofs.py`; inferred `<<`/region
   markers and bounds-check elisions carry explicit proof metadata. An unjustified flag is
   an internal compile error, never silently emitted.

## 17. ABI, data layouts and targets

The compiler emits textual LLVM IR consumed by clang/LLVM; target data layout and ABI
lowering follow the selected triple (`x86_64-linux`, `aarch64-linux`, `x86_64-windows`,
`arm64-macos`) with `--target`/`--sysroot`. Internal layouts are implementation details
(not a stable ABI promise) except the C-ABI/library wrappers and `.axi` contracts.

| Construct | LLVM representation | Notes |
|---|---|---|
| `int` | `i64` (`align 8`) | Checked ops via `llvm.s{add,sub,mul}.with.overflow.i64`; proven `nsw/nuw` carry proofs. |
| `float` | `double` | IEEE-754 binary64; no fast-math; `-ffp-contract=off`. |
| `bool` | `i1` (SSA), `i8` in containers | Conditions are `i1`; conversion to int/float is explicit (`int(True) == 1`). |
| `str` | `%ArchxStr = { i64, i64 }` (16 B) | Word 0 = `(len:u32) \| (prefix4 << 32)`; word 1 = inline `bytes[4..12]` when `len <= 12`, else `(ptr & -4) \| tag` (`0` static, `1` heap, `2` region). Static string globals are `align 4`. |
| `list[T]` | `%ArchxVec = { i64 len, i64 cap, ptr data }` (24 B, align 16) | Positive capacity = heap/owned; negative capacity = stack/region-borrowed effective capacity `-cap`; `data` is `align 16`; `0 <= len <= 2^47`. |
| `dict[K,V]` / `set[T]` | `%ArchxDictHdr { len, used, mask, meta, ctrl, keys, vals }` (64 B), header pointer tagged in `i64` | Dense insertion-ordered keys/vals arrays + SIMD control bytes; `tag 1` heap, `tag 2` region. |
| `%ArchxAny` | `{ i64 tag, i64 w1, i64 w2 }` (24 B) | Tags: `0=None`, `1=bool`, `2=int`, `3=float`, `4=str` (inline in w1/w2), `5=list`, `6=dict`, `7=set`, `8=heap bigint`, `9=function env`, `10=boxed tuple`, `11=user struct/enum cell`, `12=boxed class/trait handle`, `13=generator`. |
| `%ArchxBig` | `{ i64 small, ptr heap }` | If `heap == null`, the value fits in `small`; otherwise heap is `[i64 signed_len][u64 LE limbs]` owned/refcounted by the bigint runtime. |
| `(T1, ...)` | `{ IR(T1), ... }` | Stack/register aggregate; recursive drop/clone/region promotion. |
| `T \| None` | `{ i1, IR(T) }` | Flow-sensitive narrowing; `None` = 0, `Some(T)` = 1. |
| `Result[T,E]` | `%ArchxResult_R_<ok>_<err> = { i1, [N x i64] }` | `N = max(type_slot_words(ok), type_slot_words(err))`; tag `true=Ok`, `false=Err`; payload at field 1 (byte offset 8, align 8). |
| `enum E` | `%ArchxEnum_E = { i64 tag, [W x i64] }` | `tag` in `0..V`, payload in `W` 8-byte words; per-variant dispatch. |
| `struct S` | `%ArchxStruct_S = { fields... }` | Unboxed value layout; SoA planes for fixed local arrays of eligible structs. |
| `class C` handle | `%ArchxStruct_C = { ptr }`; object `%ArchxObj_C = { ptr vtable, i64 rc, base fields..., own fields... }` | Vtable `[dtor, descriptor, method slots...]`; descriptor carries class name pointer/len and dynamic type metadata; direct method slots in global tables for dynamic `any` dispatch. Tag 12 in `%ArchxAny` is `w1 = cell_ptr \| alloc_tag` (cell holds object pointer) and `w2 = ptrtoint(descriptor)`. |
| generator value | wrapper `{ i64 rc, ptr frame }`; tag 13 `w1 = wrapper_ptr \| 1`, `w2 = 0` | LLVM coroutine frame with promise `{ %ArchxAny yielded, %ArchxAny sent, %ArchxAny returned }` (align 16), `presplitcoroutine`; frame moved/destroyed by LLVM coroutine passes through `llvm.coro.destroy`. |
| function value | pointer to refcounted env `{ rc, typed_thunk, any_thunk, drop_fn, sig_id, captures... }` | Named/captureless static environments are immortal; capturing envs are heap-allocated with capture drop functions; tag 9 in `any`. |
| exception (compat) | `%ArchxExc { kind, refs, %ArchxStr msg, frames }` | Refcounted process-heap memory independent of region rewinds; frame list `{ file, func, line }`; shared `linkonce_odr` pending/active slots instead of LLVM unwind tables. |
| region | `%ArchxRegion = { ptr cur, ptr end, ptr head, ptr tail }` | 64 KiB aligned slabs; outermost exit rewinds `cur` to `head + 16`. |
| `ptr` / `cstr` | `ptr` | `cstr` is NUL-terminated; `@owned`/`@borrowed` govern str→cstr temporary ownership. |

**C ABI / FFI.** `extern "C"` declarations (native only, with `@archx.unsafe("proof")`) and
library export wrappers use target-specific C ABI lowering: scalar `int`/`i32` ↔ C
`int` (`i32`, truncated on call and sign-extended on return), `float` ↔ `double`,
`bool` ↔ `_Bool` (`i1 zeroext`), `ptr`/`cstr` ↔ `ptr`, and flat all-`int` structs by
value whose C mirror fields are `int64_t` using x86-64 SysV,
Windows x64 or AArch64 coercion (larger structs by hidden pointer/sret). Unsupported C ABI
signatures are rejected with `E0301`; C-ABI wrappers are named `archx_export_<module>_<name>`
and recorded in a deterministic `.symbols.json`. Library artifacts are `.axlib`/staticlib/
cdylib as described in `docs/USAGE.md`; `.axi` files record the hash-stamped pub surface.

**Toolchain contracts.** The driver invokes clang on textual IR with `-ffp-contract=off`
and `-Wno-override-module`; no fast-math. Reproducible builds normalise Windows PE headers
and `.buildid`, pass `-Wl,/Brepro` for MSVC-target links, and use sorted/stable IR and
object-cache keys (AX-012). The opt-in `hardened` profile implements effective switches in
IR (`sspstrong`, CET/BTI/PAC module flags, stack-clash probes, hidden visibility, PIE/RELRO
link flags where supported) because clang's `-fstack-protector`/`-fcf-protection`/`-fPIE`
flags are frontend-only on `.ll` input; default builds emit no extra attributes. Sanitizer
profiles (`ubsan`, `msan`, `tsan`, `hwasan`, `cfi`, `safe-stack`, `shadow-call-stack`) add
Archx-IR checks/attributes and driver flags as documented in `docs/AX098_SANITIZERS.md`;
PGO uses IR-level `-fprofile-generate`/`-fprofile-use` with freshness manifests and cache
salting (`docs/AX090_PGO.md`); `archx fmt` is token-preserving/idempotent (`docs/AX102_FMT.md`).

## 18. Dialect rules and gates

The generated matrix in `docs/DIALECTS.md` is produced from `src/dialect_rules.rs` and is
the single table the backend consults. Its current **14 rows** classify behaviour; enforced
rows include bool/container repr, wrapping/opt-out rejection in compat, code-point vs byte
string indexing, runtime failure exception-vs-trap, compat materialisation vs native
rejection of value-position iterables, big-int growth in compat, and mixed numeric
arithmetic (compat widens `int`/`float`; native requires matching operands with `E0401`,
while mixed *comparisons* stay exact in both dialects). The one row still marked
**planned**, `int division`, is a shared placeholder: both dialects do true division
today, and false-division probing is tracked separately (AX-086). Summary of the dialect split:

* **compat:** `True`/`False`, quoted/repr container elements, code-point string units,
  arbitrary-precision growth via `%ArchxBig` for growth sites, catchable Python exceptions
  (`try`/`except`/`else`/`finally`/`raise`), closing gaps tracked in section 22.
* **native:** `true`/`false`, raw container values, byte string units, trapping `i64`
  arithmetic, `Result[T,E]`/`?`, `extern "C"`, wrapping helpers and signed opt-out
  decorators (with proof obligations); runtime failures exit 101 with a panic message.
* **Shared:** keywords `def`/`func`/`fn` (ABI selected by module dialect), `pub` visibility,
  modules/imports, structs/classes/enums/optionals/generics/closures/generators, `region:`
  and escape promotion. `@archx.boundscheck(False)`, `@archx.negative_index(False)` and
  `@archx.overflow(assume)` are native-only and require `@archx.unsafe("proof")` (E0802
  compat, E0803 missing/empty proof); function/method-level decorators are supported,
  block-level decorators are not yet parsed (`AX-022` partial).

## 19. Error model

* **Compile-time diagnostics.** Every diagnostic has a stable code in the closed registry
  `src/error_codes.rs` (E00xx driver, E01xx dialect, E02xx lexing, E03xx parsing, E04xx
  types/calls, E05xx names/modules, E06xx collections, E07xx control flow, E08xx dialect,
  E09xx internal), a message, source span and optional remediation. Human output is
  rustc-style; `--message-format=json` emits one JSON object per line; `archx explain
  [CODE]` documents each code; `tests/error_codes.rs` fails if a diagnostic literal lacks
  a classification. Compile errors produce no output artifact (library/test tools report
  refusal explicitly, as in `archx migrate`).
* **Native runtime failures.** Deterministic panic + exit code **101** with an
  `archx runtime panic: ...` stderr message: integer overflow/division by zero/`MIN % -1`,
  out-of-bounds indexing/slicing, bad shift counts, failed allocation, invalid narrowing,
  dynamic `any` type/shape failures, `assert` failures, unreachable branch traps. No
  unwinding or partial results; a trap must never expose a wrapped/wrong value (AX-002).
* **Compat exceptions.** `try`/`except`/`except (A,B)`/`else`/`finally`, `except T as e`,
  bare/typed `raise` and bare re-raise use the built-in hierarchy and refcounted
  `%ArchxExc` records with traceback frames (`{ file, func, line }`), deterministic
  cleanup/drops and `finally` override rules; no LLVM `invoke`/`landingpad`/personality or
  `setjmp`/`longjmp`. Runtime failures map to `ZeroDivisionError`, `OverflowError`,
  `IndexError`, `KeyError`, `ValueError`, `TypeError`, `AssertionError`, `OSError`, etc.
  Uncaught exceptions print a CPython-shaped traceback to stderr and exit 1. Missing:
  `raise ... from`/implicit chaining, custom exception classes wired into the built-in
  matcher, source-excerpt/caret lines, exception-aware C-ABI/native wrappers, some dynamic
  helper failures still trap (documented and tracked).
* **Recoverable I/O and library APIs.** `std.fs`/`std.io` provide both legacy sentinel
  APIs (`errno()`/`strerror`) and portable `Result[T, IoError]`/`?` wrappers
  (`docs/IO_ERRORS.md`); `std.math` returns IEEE values (`fsum` normalises signed zero and
  returns `nan` for mixed infinities/intermediate overflow rather than raising CPython
  exceptions); `std.json` traps only through `loads` on malformed input and exposes
  `try_loads`/`is_valid`.
* **Differential tooling.** `archx check --against-python` compiles with `env::current_exe()`,
  runs CPython and Archx on the same bytes, compares stdout byte-for-byte, honours coded
  `xfail` markers, reports dialect-rule hints or conformance bugs, and exits 2 when nothing
  could be compared; JUnit output distinguishes skipped from pass. `archx explain-perf`
  reports representation-tier costs and native rewrites without suggesting disabled checks.

## 20. Undefined behaviour, unsafe boundaries and safety guarantees

**Safe subset guarantee.** For source compiled without `extern "C"`, without `@archx.unsafe`
opt-outs, without external C/OS thread races and on a supported toolchain/target, Archx
programs are designed to be free of language-level undefined behaviour: bounds and
negative-index wraps are checked, integer overflow/div-zero/shift/float-to-int checks trap
or raise, allocation sizes are checked, ownership/RAII prevents double-free/use-after-free
of compiler-managed values, regions/stack promotion reject escaping references at compile
time, and dynamic `any` operations trap on tag/shape mismatch. Resource exhaustion (OOM
aborts 101; OS stack overflow/kill) is outside the memory-safety guarantee but is not a
silent wrong answer.

Explicit unsafe/UB boundary (these are the only ways user code can create UB):

| Boundary | What is undefined / risky | Required marker / mitigation |
|---|---|---|
| `@archx.boundscheck(False)` | Violating the proof removes the range check; an out-of-range GEP/load/store is memory-unsafe UB (GEP stays non-inbounds so LLVM is not given a false inbounds fact, but the source is responsible). | Native only; non-empty `@archx.unsafe("proof")` on the same function/method; proof recorded in `archx.safety_optouts` and `<output>.opt-outs.json`. |
| `@archx.negative_index(False)` | Negative indices are not wrapped; if an unchecked negative index reaches memory it is out-of-bounds UB (with bounds checks still enabled it can trap rather than access memory). | Same signed proof + manifest; `@archx.negative_index(False)` alone only changes the wrap, not the bounds obligation. |
| `@archx.overflow(assume)` | **Not UB by itself:** emits plain wrapping `add/sub/mul` without `nsw` (two's-complement wrap is defined). A violated proof yields a mathematically wrong value/trap-free wrap, not LLVM poison. | Same signed proof + manifest. |
| `extern "C"` / FFI (`ptr`, `cstr`, `@owned`/`@borrowed`, C structs) | UB if the declared signature disagrees with the C symbol/ABI, if a pointer is invalid/null where C dereferences it, if C accesses beyond buffers, if an `@owned` buffer is retained/used after transfer or freed twice, or if a borrowed `cstr` outlives the call. `ptr` is opaque in Archx; C code behind it is trusted like any FFI. | Native only; `@archx.unsafe("proof")` on the extern declaration; non-C-ABI types rejected E0301; `extern_c` proofs recorded in the manifest. |
| Native threads / shared runtime objects | Non-atomic refcounts, globals and `%ArchxExc` slots are not thread-safe; data races or sharing boxed classes/closures/generators across threads are UB. The language has no thread primitives yet (AX-061). | Do not share Archx values across threads; TSan target corpus is single-threaded and only validates runtime/toolchain wiring. |
| Custom `@archx.unsafe` proofs / `wrapping_add/sub/mul` | A false proof does not make LLVM UB for wrapping helpers or `overflow(assume)` (defined wrap), but it breaks the safety contract and can produce wrong results; `wrapping_*` are rejected in compat (E0802). | Proof marker + manifest; CI proof audit rejects unjustified `nsw`/`nuw`. |

Other non-UB but documented limits: reference cycles leak (boxed classes/closure
environments); `region:` values cannot escape by construction; stack promotions are
limited to proven non-escaping fixed-size lists; `any` values preserve identity markers
(tag 12/13) so unboxing checks descriptors/tags and traps rather than type-punning.
Every `nsw`/`nuw` instruction in emitted IR must carry inline `archx.proof` evidence
compatible with `tools/audit_proofs.py`; a missing/mismatched proof is an internal error.

## 21. Change, compatibility and document contracts

* Semantics are tied to the compiler version (`Cargo.toml`, currently `0.9.1`); the
  language contract above is normative for this tree. `.axi` module interfaces carry a
  versioned header and an FNV-1a hash of the module body to invalidate dependents only on
  contract changes. C-ABI wrapper layouts and target triples are documented in
  `docs/USAGE.md`; internal IR/data layouts may change with compiler releases.
* Generated/shared documents are maintained by gates: `tools/gen_limitations.py --check`
  (from conformance xfails), `tools/gen_tracker.py --check` (from backlog + status.json),
  `tools/gen_error_codes.py --check` (from the compiler code registry),
  `tools/gen_dialect_matrix.py --check` (from the live compiler), and
  `tools/check_test_count.py` (README count equals `#[test]` attributes). Feature/design
  notes (`docs/AX*.md`) record alternatives eliminated and measured evidence; this
  specification is the entry point, with `docs/LIMITATIONS.md` as the measured gap list.

## 22. CPython divergence traceability

The conformance harness (`tests/conformance.rs`, 139 probes) compares Archx compat output
byte-for-byte with CPython. Unknown silent divergences fail the suite; documented xfails
carry a non-empty reason and a compiler/conformance code (`E####` or `C0001`/`C0002`), and
`tools/conformance_matrix.py` validates 3.11/3.12/3.13 artifacts. Current local result:
**117 matched, 22 xfails, 0 diverged, 0 xpass, 0 invalid/skipped = 84.2% strict** (target
95%, not met; ratchet floor 84.1726%). Every measured gap is one of the following:

| Probe(s) | Code | Measured gap | Tracking |
|---|---|---|---|
| `009-pass_and_truthiness` | `E0402` | `if` requires `bool`; Python truthiness (`if 0:`, `bool([])`) not implemented | Open tracked gap (AX-115 limitations) |
| `016-func_multiple_return` | `E0402` | `min(seq)`/`max(seq)` accept only `list[int]`/`list[float]`, not general iterables | Open tracked gap |
| `035-num_bases` | `E0403` | `int(x, base)` not implemented | Open tracked gap |
| `040-num_bool_is_int` | `E0401` | `bool` is not an `int` subtype (`True + 1` rejected) | Open tracked gap |
| `044-str_methods` | `E0504` | `str.title` not implemented | Open tracked gap |
| `046-str_replace_find` | `E0504` | `str.count` not implemented | Open tracked gap |
| `055-str_strip_chars` | `E0403` | `str.strip(chars)` with argument not implemented | Open tracked gap |
| `056-str_zfill_rjust` | `E0504` | `str.zfill`/`ljust`/`rjust` not implemented | Open tracked gap |
| `060-list_append_pop` | `C0001` | A single call's earlier argument formatting observes a later mutation (`print(xs, xs.pop())`) | Open evaluation-order gap |
| `064-list_reverse` | `E0502` | `reversed()` not implemented | Open tracked gap |
| `065-list_concat_repeat` | `E0401` | `list * int` repetition not implemented | Open tracked gap |
| `066-list_index_count` | `E0901` | `list.index`/`list.count` internal error when list has no storage slot | Open tracked gap (bug) |
| `076-set_ops` | `E0402` | `sorted()` accepts only lists, not sets | Open tracked gap |
| `077-tuple_basic` | `E0602` | tuple slicing not implemented | Open tracked gap |
| `080-sum_any_all` | `E0502` | `any`/`all` not implemented | Open tracked gap |
| `090-mod_sys_argv` | `E0402` | Python `sys.argv` list attribute differs from Archx `std.sys.argv()` API | Deliberate API divergence (tracked) |
| `091-mod_open_file` | `E0502` | Python `open()` builtin not implemented; use `std.fs` | Open tracked gap / deliberate stdlib API |
| `093-mod_os_path` | `E0507` | Python `os` module not bundled; use `std.fs`/`std.sys` | Deliberate module surface |
| `095-mod_datetime` | `E0507` | Python `datetime` not bundled; `std.time` covers time functions | Deliberate module surface |
| `102-misc_type` | `C0001` | `type(x)` prints bare Archx type name (`int`), not CPython `<class 'int'>` | Deliberate repr convention |
| `105-misc_idiom_wordcount` | `E0402` | `sorted()` accepts only lists, not a dict's keys | Open tracked gap |
| `113-num_augassign_loop_int_promotion` | `E0402` | `+=` with float RHS on an int bound before a loop cannot promote per iteration; asks for explicit float binding | Open tracked gap |

**Other deliberate/contractual differences:** native trapping `i64` vs compat
`%ArchxBig` growth sites (section 1/11; compat `+ - * // %`, unary `-`, `abs` raise
`OverflowError` at i64 bounds; `abs(i64::MIN)` and big-int bitwise operators are tracked
AX-027 partial gaps); compat exceptions with the limits in section 19; native
`Result`/`?` and `extern "C"` syntax rejected in compat; `bool` words and container repr;
native byte-string vs compat code-point string units; class print `<ClassName>`, generator
print `<generator object>` (no address), `type(x)` bare names; native float `%`/`//` and
divide-by-zero/`**` IEEE semantics; BigInt true division/mixed float last-ulp rounding;
`int(float)`/`round(float)`/`int(big)` targeting `i64`; missing complex results;
non-literal negative integer exponents; `divmod` ints only; native `fsum` `nan` on mixed
infinities/intermediate overflow.

**Additional tracked feature gaps (specified in dedicated notes):** AX-015 partial
(per-keyword semantic split/dual-ABI wrapper); AX-022 partial (block-level opt-out
decorators); AX-027 partial (BigInt bitwise + `abs(i64::MIN)` promotion); AX-051 generator
limits (no `close()`/`throw()`/`GeneratorExit` body execution, module-scope functions only,
native crosses `any`, `StopIteration.value` not exposed via `next()`; `docs/AX051_GENERATORS.md`);
AX-052 inheritance limits (single class base, pure trait interfaces, no metaclasses/
descriptors, cycles leak, non-atomic refcounts, class/trait types rejected across C ABI,
cross-module traits not grafted; `docs/AX052_INHERITANCE.md`); AX-090 PGO partial (>=5%
full_tour gain not confirmed on noisy local host; LTO+PGO not exercised locally;
`docs/AX090_PGO.md`); AX-094 escape partial (local ASan link unavailable; limitations in
`docs/AX094_ESCAPE.md`); AX-097 hardened limits (`docs/AX097_HARDENING.md`); AX-098
sanitizer partial (CI-gated MSan/TSan/HWASan/CFI/SafeStack/SCS runs, IR-scoped UBSan,
FFI uninstrumented; `docs/AX098_SANITIZERS.md`); AX-102 formatter no reflow/line wrapping
(`docs/AX102_FMT.md`); AX-115 partial (95% target unmet; CI matrix not yet run from the
local worktree; `docs/AX115_CONFORMANCE_MATRIX.md`); AX-119 third-party programs verified
locally with allocation-counter leak fallback (local ASan/LSan link unavailable on Windows
zig-clang; Linux CI ASan run remains; `docs/AX119_THIRD_PARTY.md`).
