# AX-066 — Chained/negative/keyword semantics pass

Status: implemented on branch `ax066-semantics-pass`.

This note records the codebase/conformance gap inspection, the options considered for each
remaining CPython divergence, the unsafe options removed first, the choices made per dialect, and
the measured evidence.

## Starting point (verified, not assumed)

* `cargo test --test conformance` on HEAD `9a3c02a`: 124 probes, 99 matched CPython, 25 documented
  xfails, 0 undocumented divergences.
* AX-069 already fixed float floor-modulo (`-7.0 % 3.0 == 2.0`) and exact-decimal/banker's
  `round` in compat (probes `109-num_float_floor_mod` and `121-num_semantics_edges`). A fresh
  differential matrix of 728 float-modulo and `round` output lines (all sign/zero/inf/NaN/finite
  combinations, ties, large magnitudes, negative ndigits) also matched CPython byte-for-byte, so no
  duplicate code was added.
* Still real on HEAD:
  * f-string `{expr=}` debug fields, `!r`/`!s` conversions, dynamic `{width}`/`{precision}`
    format-spec fields, and same-quote nested f-strings with a format spec (PEP 701) were rejected
    or mis-lexed.
  * `set.pop()` was missing.
  * compat dict/set deletion used swap-remove, reordering remaining entries instead of preserving
    CPython insertion order.
  * keyed `list.sort`/`sorted` with tuple-index lambda keys (`key=lambda p: p[0]`) inferred `any`;
    tuple-returning keys were rejected. Keyless tuple comparison and stability already matched, but
    keyed tuple/tuple-key stability was untested and the keyed-sort gather had a latent alignment-UB
    bug for rows whose stride is not a multiple of the claimed alignment.

## Approaches considered (safety first, then speed, then flexibility)

### 1. Float floor modulo and banker's rounding

Already complete via AX-069:

| Option | Verdict |
|---|---|
| Recompute `a % b` as `a - floor(a/b)*b` | **Rejected**: wrong for `inf` divisors and loses low bits for tiny ratios; CPython uses `fmod` + sign correction. |
| `frem` + sign fix + divisor-signed zero (`select` on zero) | **Chosen** (already in `expr_arith.rs`); verified against 728-line differential matrix. |
| `round(x, n)` via `x * 10**n` / `rint` / `/ 10**n` | **Rejected**: wrong ties and large values (`round(2.675, 2)` becomes 2.68). |
| Exact decimal path (`snprintf %.*f` + `strtod`, decimal-digit rounding for `n < 0`) + `rint` for `round(float)` and integer half-to-even arithmetic for `round(int, n < 0)` | **Chosen** (already in `builtins_scalar.rs`/`runtime_py_conv.rs`); verified. |

Remaining documented numeric limitation (pre-existing AX-069 contract): `round(float)` whose result
does not fit in `i64` raises `OverflowError` rather than materialising a compat bigint; this is
outside AX-066's listed semantics.

### 2. F-string debug `=`, conversions, nested expressions and dynamic specs

| Option | Verdict |
|---|---|
| String-match `=` in codegen from raw token text | **Rejected**: cannot distinguish `==`/`!=`/keyword arguments or nested strings/f-strings; breaks on nested braces. |
| Regex/naive quote scanner in lexer | **Rejected**: fails PEP 701 same-quote nested f-strings (`f"{f'{d['k']:>4}'}"`) because inner quotes terminate outer string scanning. |
| Recursive lexical scanner (`FStrRawScan`) that skips ordinary strings, triple strings, nested f-strings and nested fields, then top-level `expr[=][!conv][:spec]` split | **Chosen**: handles nested same-quote f-strings, debug prefix exact source text (including spaces around `=`), `!r/!s/!a`, empty `:` specs, and nested `{width}`/`{precision}` format-spec fields. |
| Debug output = `str()` always | **Rejected**: CPython uses `repr()` for `{x=}` with no format spec, and direct formatting (str for strings) when a spec is present; implemented exactly. |
| Dynamic format spec as runtime string + runtime parser | **Rejected for now**: larger runtime surface and error-path work; compile-time template parser supports nested spec expressions yielding `int` (`f"{x:>{w}}"`, `f"{x:0{w}d}"`, `f"{x:.{p}f}"`) and rejects non-int spec expressions clearly. String-producing nested spec expressions (`f"{x:{f'{w}d'}}"`) remain a documented compile-time rejection. |
| `!a` full non-ASCII escaping | **Deferred**: currently identical to `!r`; ASCII strings match CPython. |
| Center alignment approximated as right-aligned | **Replaced**: runtime pad helpers (`byte` and Unicode code-point variants) now implement true `^` alignment (`floor(room/2)` fill left, remainder right), sharing `align=0/1/2`. |

Ownership safety fix found while testing f-string specs: `archx_str_pad`/`archx_str_pad_cp` now
return an owned copy even in the no-padding fast path (`archx_str_clone`), and codegen tracks the
returned formatted string exactly once. This prevents both drops of borrowed heap strings and leaks
of padded heap results.

### 3. `set.pop`

Python documents the removed element as arbitrary. Options:

| Option | Verdict |
|---|---|
| Replicate CPython's internal set table layout/hash/probing just for pop | **Rejected**: unnecessary coupling to CPython internals; string hashes are process-randomised anyway, so conformant probes cannot depend on a particular element. |
| Pop from dense index 0 (oldest inserted) and compact via the same ordered-erase helper | **Chosen**: deterministic, CPython-compatible for singleton sets and common ordered small-int sets (`{1,2,3}` → `1`), raises `KeyError` with CPython's message (compat) or traps (native) on empty. |
| Pop from last dense index | **Rejected**: less likely to match common CPython examples and not more correct (order is unspecified). |

### 4. Dict deletion order

Options for preserving insertion order on delete:

| Option | Verdict |
|---|---|
| Leave holes in dense arrays + tombstones + skip-dead loops at every iterator/serializer | **Rejected for now**: touches `loops.rs`, `io.rs`, `collections_methods.rs`, clone/drop helpers, set algebra, `any` runtime; high regression risk. |
| Linked order array / swap-map indirection | **Rejected**: extra state in `%ArchxDictHdr`, more hand-written LLVM IR, and every dense access needs indirection. |
| Ordered dense compaction in compat: tombstone sparse slot, `llvm.memmove` keys/vals tail left, decrement sparse indices `> d_idx`; `used` keeps tombstone accounting so `grow` rehashes/compacts | **Chosen**: preserves the `0..len` dense-array invariant used everywhere; safe memmove ranges; reinsertion appends at end like CPython; sparse tombstones are cleaned on grow. O(n) per delete. |
| Keep O(1) swap-remove everywhere | **Rejected in compat**: breaks CPython insertion order. **Kept in native** as the deterministic speed contract; listed as `Rule::DeletionOrder` in `dialect_rules.rs` (compat: insertion order, native: O(1) swap-remove). |
| Unsafe pointer tricks / dropping stale tail aliases | **Rejected**: moved records are bitwise copies; tail beyond `len` is never dropped/freed as an element, avoiding double drops. |

### 5. Sort stability with tuples / tuple keys

| Option | Verdict |
|---|---|
| Only diagnose tuples as unsupported key types | **Rejected**: CPython supports tuple keys and lexicographic tuple ordering; keyless tuple sort already existed. |
| Keyed sort records `{ key, orig_idx }` with lexicographic tuple comparator + `orig_idx` tiebreak; clone owned tuple/string keys into records and drop them after gather | **Chosen**: stable for equal tuple keys, including `reverse=True`; key drops are balanced. |
| Recompute tuple comparison from payload during sort | **Rejected**: breaks when payload fields are not the sort key (key-extracted tuple keys) and repeats key expressions. |
| Keep claimed `align 8`/`align 16` on record copies | **Rejected (unsafe)**: record/stride offsets such as 24-byte tuple rows are not 16-byte aligned; LLVM may emit aligned vector moves and crash under `-O1`/`-O2`. All variable-offset `llvm.memcpy`s in sort now use `align 1`; `scratch_16` keeps stack scratch aligned 8 and copies are unaligned-safe. |
| Keyed sort probe alignment / bool key record | Fixed: key records pad `orig_idx` to an 8-byte boundary, Bool keys are stored as `i8` (matching the comparator), and sort key-drop/loop temporaries are flushed inside the loop body (fixing a dominance error for tuple keys). |

## Evidence

| Check | Result |
|---|---|
| `cargo build` | clean, zero warnings |
| `cargo test --bin archx` | 119 passed, 0 failed |
| `cargo test --test numeric_semantics` | 4 passed |
| `cargo test --test stdlib_collections_string_json` | 7 passed |
| `cargo test --test cli dialect_matrix_is_the_table_the_compiler_obeys` | passed |
| `python3 tools/gen_dialect_matrix.py --check` | docs/DIALECTS.md matches |
| `cargo test --test conformance -- --nocapture` | 128 probes, 103 reproduced probes match CPython, 25 documented gaps, 0 divergences/xpasses (4 new AX-066 probes: `122-ax066_num_floor_mod_round`, `123-ax066_fstring_debug_nested`, `124-ax066_set_pop_dict_order`, `125-ax066_sort_tuple_stability`) |
| 728-line numeric differential matrix (scratch, `.work/num_big.py`) | 0 line diffs against Python 3.14 |
| Native contract probe | `dict` deletion keeps deterministic swap-remove (`{a: 1, d: 4, c: 3}`), debug f-string and keyed tuple sort work |

## Remaining limitations / follow-ups

* Nested format spec expressions currently require `int` results and must occupy the whole
  width/precision slot (literal digits around a hole are rejected). String-valued nested specs
  (e.g. `f"{x:{f'{w}d'}}"`) stay a clear compile-time error.
* `!a` and `!r`/debug string repr use simple single-quote wrapping (consistent with existing
  container repr) and do not escape embedded quotes/backslashes or non-ASCII for `!a`.
* `round(float)` huge-result bigint narrowing remains the pre-existing AX-069 limitation.
* Nested `any` values that are lists/dicts still format as their type name in some string paths
  (pre-existing AX-023 dynamic-formatting gap; not part of AX-066's listed semantics).
* Compat ordered dict/set deletion is O(n) in the number of live entries; native retains O(1)
  swap-remove by documented contract (`Rule::DeletionOrder`).
