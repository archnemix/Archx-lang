# AX-113 design notes — formal EBNF grammar for both dialects

Status: implemented on branch `ax113-ebnf-grammar`. Deliverable: [`GRAMMAR.md`](GRAMMAR.md)
(generated), `src/grammar/{mod,spec,recognize,contract,probes}.rs`,
`tools/grammar_gen.py`, `tools/test_grammar.py`, Makefile target and CI step.

## What was inspected before choosing an implementation

The parser/lexer surface was read in `src/lexer.rs`, `src/token.rs`, `src/parser/mod.rs`,
`src/parser/item.rs`, `src/parser/stmt.rs`, `src/parser/expr.rs`, `src/parser/typ.rs`,
`src/dialect.rs`, `src/dialect_rules.rs`, and `src/exceptions.rs`.

Concrete facts that the grammar had to represent faithfully:

- **Layout**: indentation-emitted `INDENT`/`DEDENT`, newline suppression inside `()[]{}`, comments and
  blank lines ignored, ASCII-only identifiers, 256 nesting limits.
- **Soft keywords**: `pub`, `enum`, `import`, `from`, `as`, `is`, `step`, `match`, `case`,
  `extern`, `archx`, `assume`, `owned`, `borrowed`, `_`, `Ok`, `Err`, `__name__`, and every type
  spelling (`int`, `list`, `Result`, `ptr`, ...) lex as `IDENT`; only hard keywords are reserved.
  Grammar literals for these match exact `IDENT` text, and `TYPE_CTOR` excludes contextual type
  spellings so the generic `Name[...]` type production cannot bypass the dialect-gated
  `Result`/`ptr`/`cstr` branches.
- **Syntactic shape**: `class`/`struct` (fields, methods, `__init__` inference), `enum` variants
  with optional labels, `def`/`func`/`fn`/`pub fn`, decorators, `extern "C"`, imports, all statement
  forms (`let`, annotated assignment, tuple/slice/field/index assignments, `for` range/range-call/
  foreach/multi-var, `while`/`for`/`else`, `if`/`elif`, `match`/`case` with patterns and guards,
  `region`/`with region`, `try`/`except`/`else`/`finally`, `raise`, `del`, `global`, `assert`),
  expression precedence, comprehensions, lambdas (including typed), f-strings, type syntax
  (`list`/`dict`/`set`/`tuple`/unions/optionals/`Result`/`Fn`/`Callable`/generic/pointers/
  tuples/arrays), patterns (or-patterns, literals, wildcard, bindings, enum/Result payload
  destructuring, sequence patterns), and semicolon statement terminators.
- **Dialect gates enforced at parse time**:
  - compat-only: `BIGINT` expressions (AX-027), `try`/`except`/`else`/`finally` and its handler
    productions, `raise`;
  - native-only: `Result[T, E]`, `ptr`/`cstr`, postfix `?`, `extern "C" fn` declarations and
    parameters, `@archx.boundscheck(False)` / `@archx.negative_index(False)` /
    `@archx.overflow(assume)` decorators (via `dialect_rules` rows);
  - both: `def`/`func`/`fn`/`pub fn` keyword surface, classes, enums, matching, regions, imports,
    `@archx.unsafe(...)`, ordinary arithmetic/collections, etc. The keyword never selects the ABI;
    the module dialect does.
- **Parser-enforced semantic predicates** that are not context-free: non-empty blocks/fields/
  variants, method `self`, decorator proof obligations and duplicates, `extern "C"` ABI/ownership,
  loop arity checks (`range`, `enumerate`, `zip`), built-in exception names, type validity,
  `pub` literal folding rules, etc. These are listed in the generated document's static-constraints
  section rather than hidden.

## Candidate approaches and elimination

| Approach | Maintainability | Speed | Flexibility | Safety / trust | Decision |
|---|---|---|---|---|---|
| Hand-maintained EBNF in `docs/GRAMMAR.md` | Low: every parser edit must be mirrored manually | Fast to read | High prose freedom | **Rejected**: a hand edit can describe syntax the parser rejects or silently omit dialect gating; no automatic diff against parser can fail CI beyond textual checks | Eliminated |
| Python generator scraping Rust parser source with regex/AST-less heuristics | Low/medium: fragile to refactors; cannot reliably recover precedence levels, backtracking branches, dialect predicates, or lookahead | Fast | Low | **Rejected**: silently stale/ambiguous when parser control flow changes; zero external crates prevents pulling `syn`; a parser refactor can change meaning without changing matched text | Eliminated |
| External parser tooling (tree-sitter `grammar.js`, ANTLR, Bison, Flex) | Requires a second toolchain and duplicate grammar source | Depends on external generator | High for general parsers, poor fit for indentation layout and dialect gates | **Rejected**: `tree-sitter`, `antlr`, `bison`, `flex`, `make` are not present in this environment; tree-sitter would duplicate the Rust parser, needs an external scanner for Archx indentation, emits generated C/Node artifacts, cannot express dialect gating or parser static checks, and adds a maintenance target outside the compiler. LLVM tooling in this repo is IR-level and offers no EBNF frontend generator. | Eliminated |
| Declarative grammar table compiled into `archx`, rendered by `archx --grammar`, consumed by `tools/grammar_gen.py`, plus a generic EBNF recognizer over the **real** `Lexer` and differential checks against the **real** `Parser` (chosen) | High: one table in `src/grammar/spec.rs`; doc and recognizer read the same object; parser/lexer contract checks catch omissions | Fast: release `--grammar` ~24 ms; selftest ~70 ms; full 129-file recognizer validation ~1.4 s; `grammar_gen.py --check` ~2.6 s | High: productions are data; gated productions are annotations; recognizer is generic, not another hand-written parser | Strong within scope: doc drift fails byte comparison; structural contract checks; 46 parser/grammar differential probes (including both-direction dialect rejections); 31,279 tokens across 129 sources accepted by both grammar and parser; actual lexer tokens reused | **Chosen** |

### Why this choice fits both dialects

A single production table with per-production `[both]` / `[compat]` / `[native]` annotations
avoids two failure modes: dialect-blind productions (accepting a compat-only construct in native
or vice versa) and two drifting hand-written grammars. Compat and native share the entire lexical
token set; only parser gates differ. Each gate is checked when the recognizer enters the gated
production, using the same table the document renders. Separate dialect grammars were rejected
because they double maintenance for no syntax benefit and make cross-dialect examples harder to
compare.

## Validation design and evidence

- **Single source**: `src/grammar/spec.rs` holds 122 productions; `archx --grammar` renders the
  lexical grammar, syntax grammar with 122 dialect annotations, and generated gate summary.
  `tools/grammar_gen.py` wraps this in `docs/GRAMMAR.md`; `--check` compares exact UTF-8 bytes.
- **Generic recognizer**: `src/grammar/recognize.rs` interprets the production table with
  memoized end-position sets (union semantics for EBNF alternatives/repetition, not PEG ordered
  choice), over `Token` values emitted by the real `crate::lexer::Lexer`. It caps recursion at 1024.
  It is not a second hand-written AST parser, so grammar edits do not require recognizer edits.
- **Contract checks** (`archx --grammar-selftest` via `src/grammar/contract.rs`): unique names,
  defined and reachable nonterminals, non-nullable repetition bodies, all three dialect tags, every
  quoted literal lexes to one matching token, literal spellings that lex as `IDENT` are documented
  contextual spellings, every `TokenKind` variant (81 sampled kinds) has a grammar terminal, and
  keyword/boolean aliases match `Lexer`.
- **Differential probes** (`src/grammar/probes.rs`): 46 probes (24 accept, 22 reject) covering core
  syntax, soft keywords, generics/lambdas/types, patterns, imports, semicolons, class inference,
  `pub` constants, every dialect gate in both directions, and malformed input. Each probe must have
  both the recognizer and `Parser::parse_program` match its declared accept/reject expectation.
- **Corpus validation** (`archx --grammar-validate`): 129 files, 27 native + 102 compat, 31,279
  tokens: all 15 `examples/**/*.archx.lang`, 8 `stdlib/**/*.archx.lang`, 7
  `benchmarks/**/*.archx.lang`, and 99 non-xfail `tests/conformance/*.py` probes. Every file is
  lexed with the real lexer; both the grammar recognizer and real parser must accept it (and agree).
- **Measured on this Windows worktree** (release binary, best of 3 except check script):
  `--grammar` 24.1 ms; `--grammar-selftest` 70.2 ms; `--grammar-validate <129 files>` 1423.9 ms;
  `tools/grammar_gen.py --check` 2597.2 ms. Debug build timings were slower but still ~7.7 s for full
  check; CI uses the built compiler before the gate.
- **Tests**: `tools/test_grammar.py` (6 Python unittest cases) verifies committed-doc currency,
  required sections/gates, stale-doc failure via `--check --doc`, regeneration, selftest, corpus
  acceptance, and dialect rejection/acceptance on temporary files. `Makefile check` and the CI
  `Reject stale grammar document (AX-113)` step run `grammar_gen.py --check` and
  `test_grammar.py`.

## Remaining limitations / honest scope

- The table is co-located declarative grammar data in the compiler, not mechanically extracted from
  the imperative parser source. Differential probes, corpus validation, and lexer/token contract
  checks are the drift protection; they are strong but not a formal proof of equivalence for every
  possible source string. Rewriting the parser to consume the EBNF would have been a behavior-changing
  rewrite outside AX-113.
- The EBNF encodes syntax and dialect gates; parser static predicates listed in `docs/GRAMMAR.md`
  (e.g. `range()` arity, decorator proof rules, `extern "C"` ABI/ownership, type validity, class field
  inference, tuple/assignment target restrictions beyond the lvalue grammar) remain semantic checks.
  The grammar therefore may syntactically accept a few shapes that the parser rejects with a
  dedicated diagnostic; the constraints are documented rather than silently accepted.
- The character-level lexical EBNF is documented and aligned by contract checks on literals/token
  kinds/keyword aliases; it is not executed by a separate character-level recognizer. Runtime
  validation deliberately uses the real lexer to avoid a second lexer implementation.
- The 3 current `# conformance: xfail` probes (nested `def`, `*args`, `**kwargs`) are intentionally
  rejected by the parser as unimplemented features and are excluded from validation; all other 99
  probes are included.
- Grammar doc framing/static-constraint prose lives in `tools/grammar_gen.py`; changing parser
  behavior that would alter those notes must update the prose explicitly (the document drift gate
  still enforces regeneration).
