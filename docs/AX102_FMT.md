# AX-102: Formatter `archx fmt`

Status: implemented in `src/fmt.rs` (CLI dispatch in `src/main.rs`, help in `src/cli_cmds.rs`),
tests in `tests/fmt.rs` + `tests/fmt/fixtures/`, CI gate in `.github/workflows/ci.yml`, Makefile
`check` target, and one shared lexer seam (`FStrRawScan` visibility in `src/lexer.rs`).

## 1. Starting points from the compiler

- `src/lexer.rs` discards comments and blank lines entirely and emits tokens with start spans
  only. `TokenKind` stores normalized values (`Int(i64)`, `Float(f64)`, `Str(String)`,
  `FStr(Vec<FStrTokenPart>)`), and `def`/`func`, `class`/`struct`, `True`/`true` collapse to the
  same kind.
- `src/parser.rs` + `src/ast.rs` normalize constructs (for example `func`/`def`, `test` syntax
  sugar, `x is None` into `==`, f-strings into parsed parts). `src/migrate.rs` already illustrates
  this: its AST emitter intentionally drops comments and rewrites the dialect.
- Dialect is a checked first-line directive (`src/dialect.rs`): `# archx: dialect=compat|native,
  version=1`; `parse_directive` also rejects a second directive line. The file extension is only a
  hint. Formatter must preserve line 1 exactly and never change dialect-bearing tokens.
- Zero external Rust crates (`Cargo.toml` has an empty `[dependencies]`), cross-platform CI
  (Linux/macOS/Windows), and the existing CLI conventions (`test`/`clean`/`migrate` etc.) were
  inspected before implementation. `archx --help`, `archx fmt --help`, and `--version` stay
  consistent.

## 2. Approaches compared and eliminated first

| Approach | Correctness / safety | Speed | Flexibility / maintainability | Implementation risk | Decision |
|---|---|---|---|---|---|
| **AST printer + comment reattachment** | Unsafe for this codebase: the AST has no comments/trivia and normalizes raw tokens. A printer would turn `func` into `def` or vice versa, lose quote style and numeric underscores, rewrite f-string debug fields, and drop/reorder comments. Recovering all of that requires attaching exact lexemes/trivia to every AST node — effectively a second syntax tree. | Fast output pass | Low/medium: every AST change forces printer changes; dialect preservation becomes accidental | High risk of corrupting semantics (`f"{x = }"` debug output depends on exact spacing) and compat/native surface | **Eliminated** |
| **External formatter (LLVM `clang-format`, Python `black`, etc.)** | `clang-format` targets C-family/Java/JS/etc., not Python or Archx; it does not know `let`, `fn`, `..`, `region`, `match`/`case`, decorators or dialect directives. `black` only knows Python and rejects native syntax. Both can reflow tokens/strings and are not dialect-aware. | External process overhead | Low: depends on local tools and versions; not reproducible across CI runners | Non-hermetic, unavailable in some environments, violates the zero-external-dependency constraint; LLVM's own formatting tooling has no Archx frontend | **Eliminated** |
| **Token-stream/trivia formatter invoking the real parser only for validation (chosen)** | Strong: preserves every raw token (strings/f-strings verbatim, quotes, numeric spellings, `def`/`func`, `class`/`struct`, `True`/`true`), preserves comments and blank lines, validates input and output with the real `Lexer`/`Parser` under the declared dialect, and re-checks line 1. | Linear scan + one parse of input/output; ~milliseconds per file, no subprocess, no dependencies | High: scanner/layout/spacing are separate pure stages; rules are small functions; fixtures + whole-repo tests protect changes | Medium-low: scanner mirrors lexer boundaries, but shares `FStrRawScan` for f-string fields and is guarded by real parser validation plus idempotence corpus tests | **Chosen** |
| **Hybrid: token formatter with AST span reflow** | Could reflow long lines, but AST spans lack end offsets/comment positions; adding spans is invasive and risks mismatching comments/trivia | Slower | Higher | High for v1; not needed for safe canonical formatting | Deferred (documented limitation: no line-width reflow) |

### Why the chosen design fits both dialects

Both dialects use the same lexical token set; dialect differences live in parser gates and in
surface keywords/literals (`fn`/`let`/`..`/`Result` vs `def`/`class`/range/raise). A token-preserving
formatter keeps those spellings and the first-line directive unchanged, while checking syntax under
the declared dialect (or `--dialect` override). Plain Python compat files without a directive are
validated as compat and formatted without adding a directive. No token is ever rewritten, so the
formatter cannot turn compat source into native-only syntax.

## 3. Canonical style implemented

- **Indentation:** 4 spaces per block level. Original indentation is measured with the lexer's
  tab-stop rule (`tab` advances to next multiple of 4) and mapped to canonical block levels.
  Bracket continuations use opener-line indent + 4; lines starting with a closing bracket align with
  the opener's line indent. Blank lines are empty (no trailing spaces).
- **Token spacing:**
  - no spaces inside `()`, `[]`, `{}`; no space before `, ; : . ?`; one space after commas and
    semicolons when followed on the same line;
  - binary operators (arithmetic, comparison, bitwise, shifts, assignment/augmented assignment,
    `->`, `**` in expressions) have one space on each side; unary `+ - ~` and variadic/unpacking
    `* **` bind tightly (`-1`, `*args`, `**kw`, `[*xs]`, `{**d}`);
  - `=` in calls/parameters is tight for keyword arguments and unannotated defaults
    (`sep=" | "`, `def f(a, b=2)`), and spaced for annotated defaults (`x: int = 1`) and
    assignments (`x = 1`) — matching the existing corpus/Black style;
  - slice colons are tight (`xs[1:2]`, `xs[::2]`, `xs[:]`); dict/annotation/lambda/header colons
    have no space before and one space after (headers have no trailing space at line end);
  - `..` is tight (`0..n`), postfix `?` is tight (`f()?`), decorators are tight (`@archx.unsafe`),
    multi-word operators (`not in`, `is not`, `and`, `or`) keep single spaces;
  - inline comments are separated by two spaces before `#`; full-line comments preserve their text
    after `#` (trailing whitespace trimmed).
- **Comments/blank lines:** all comments are preserved in order. Runs of blank lines are capped at
  two; leading and trailing blank lines are dropped; exactly one final newline is emitted. Triple
  strings/f-strings are raw tokens, so `#`, blank lines, tabs, CRLF, and indentation inside them are
  untouched byte-for-byte (only line 1's directive is likewise byte-for-byte preserved).
- **Dialect:** line 1's directive is copied verbatim if valid (including non-standard field order or
  spacing); a malformed/missing-second directive is reported as a syntax diagnostic and no file is
  written. Every formatted result is re-lexed and re-parsed under the same dialect, and its
  directive is checked again before returning/writing.

## 4. CLI behavior

```
archx fmt [--check] [--dialect <compat|native>] [--stdout] [-o <file>] <path>...
```

- `<path>` can be a source file or a directory. Directories are searched recursively (sorted,
  skipping symlinks and `.git`/`target`/`.archx-obj`) for `.archx.lang`, `.archx.lg`, `.ax.lang`,
  `.ax.lg`, plus `.py` files whose first line carries an `# archx:` directive. Explicit files may use
  any extension. No path means `.`.
- Default mode rewrites changed files in place (only after every input has been read, formatted and
  validated, so a syntax error in a later input cannot partially rewrite earlier ones).
- `--check`: formats in memory, prints `would reformat: <path>` for each drifted file, exits 1 if any
  differ and 0 otherwise; never writes. Syntax errors exit 1 with normal `archx` diagnostics (JSON
  object on stderr under `--message-format=json`). `--check` cannot be combined with `--stdout` or
  `--output`.
- `--stdout` prints the single formatted input; `-o/--output` writes it to another path. `-` as the
  only input reads stdin (printing to stdout, or `--check -` for a no-write drift check).
- Exit code 0 on success, 1 on drift/syntax/unreadable input/CLI errors. `--dialect` overrides only
  validation for inputs without a usable directive (or mirrors compiler override behavior with one);
  it never edits the directive.

## 5. Safety and verification evidence

- **Whole-repo idempotence:** `tests/fmt.rs` copies all 172 corpus sources (32 shipped
  `.archx.lang`/`.ax.lang` files, 133 conformance `.py` probes, 7 Python reference `.py` files) into
  a temporary tree, runs `archx fmt` on it twice, and asserts `fmt(fmt(x)) == fmt(x)` byte-for-byte
  for every file; it also asserts the checked-in corpus is already canonical (same bytes) on LF
  checkouts and that `archx fmt --check` passes on the copy. The direct CI gate runs
  `archx fmt --check` from the repo root.
- **Compat stays valid CPython:** `tests/fmt.rs` formats all 143 compat/reference corpus files and
  runs `python -m py_compile` over them in batches (subprocess, no NUL output); fixtures
  (`compat_*.in`, `marker_*.in`) are also compiled. CPython tokenization hazards are handled (e.g.
  `1 .real` keeps its separating space so Python does not read `1.` as a float; adjacent operators
  that could merge are separated).
- **Fixtures:** `tests/fmt/fixtures/` covers native constructs (decorators, `extern "C"`, structs,
  enums, match/case, regions, `Result`/`?`, `.. step -1`, f-string debug spacing, multiline
  docstring), compat constructs (classes, try/except/else/finally, kwargs/defaults, slices,
  comprehensions, lambdas, bigint, single/double quotes, triple string with `#`), plain Python
  without a directive, exact marker preservation, semicolon statements, and `1 .real`.
- **Safety probes:** syntax errors and malformed directives return non-zero without modifying the
  file, including JSON mode; `--check` detects drift and leaves bytes untouched; directory discovery
  skips `target/`, non-directive `.py`, and symlinks; conflicts and unknown options fail clearly;
  help/version output includes `fmt` consistently.
- **Unit tests:** 12 formatter unit tests in `src/fmt.rs` cover spacing, 4-space indentation,
  comments/blank lines, multiline verbatim strings/f-strings, exact line-1 directive, native/compat
  constructs, plain Python, token-merge/CPython number edges, syntax errors, CRLF handling, and
  bracket continuations.
- **Build/test gates run:** `cargo build`, `RUSTFLAGS="-D warnings" cargo build --all-targets`,
  `cargo test --bin archx fmt::tests`, `cargo test --test fmt`, `archx fmt --check` on the repo,
  and `python tools/audit_proofs.py --archx target/debug/archx.exe`.

## 6. Honest remaining limitations

- **No line wrapping/reflowing:** the formatter canonicalizes whitespace and indentation but
  preserves existing line breaks outside literal tokens. It will not split a long single-line call
  or join short lines; this is intentionally conservative to keep diffs/comments stable and avoid
  reflow bugs.
- **Raw literal interiors are left verbatim:** triple-quoted strings and f-strings keep every byte
  inside their delimiters (including CRLF inside multiline strings). In particular spacing inside
  f-string replacement fields is not normalized because `f"{x = }"` makes that spacing part of the
  program's observable debug output. String quotes/escapes and numeric literal spellings are also
  preserved rather than normalized.
- **Blank-line policy is cap-at-two, not semantic regrouping:** runs of >2 blank lines collapse to 2,
  leading/trailing blank lines are removed; intentional single vs double blank lines are retained.
- **Archx-parseable corpus only:** arbitrary Python scripts outside the Archx compat grammar (e.g.
  `tools/*.py` using unsupported imports/syntax) are rejected with syntax diagnostics and left
  untouched. A directive-less native file must be validated with `--dialect native`, and no
  directive is inserted.
- **No token rewriting:** by design, `fmt` never rewrites `def`↔`func`, `class`↔`struct`,
  `True`↔`true`, quotes, numeric spellings, or imports; it is a whitespace/trivia formatter, not a
  normalizer. `--check` output is path-based, not a unified diff. Files are rewritten directly
  (only changed ones, after all inputs validate); no atomic temp-file rename is performed.
