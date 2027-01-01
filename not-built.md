# Not built at all — no version exists yet

_Last updated: 2027-01-01. Evidence: conformance probe xfails + the exact diagnostics
the compiler emits today (each missing feature currently fails with a coded error,
reproduced in the probe markers), re-confirmed by fresh matrix runs `53087797541`
and `53088388322` (120 matched / 19 xfail / 0 diverged on CPython 3.11/3.12/3.13).
"Build next" priority for 1.0.0 is sequenced in `ROADMAP.md`._

## Language/stdlib features with no implementation

| Probe | Missing entirely | Compiler says today |
|---|---|---|
| `035-num_bases` | `int(x, base)` — two-argument `int()` | `error[E0403]: int() takes at most 1 argument` |
| `044-str_methods` | `str.title` | `error[E0504]: str has no method title` |
| `046-str_replace_find` | `str.count` | `error[E0504]: str has no method count` |
| `056-str_zfill_rjust` | `str.zfill`, `str.ljust`, `str.rjust` | `error[E0504]: str has no method zfill` |
| `091-mod_open_file` | Python `open()` builtin | `error[E0502]: undefined function open` (use `std.fs` today) |
| `093-mod_os_path` | Python `os` module (`os.path` etc.) | `error[E0507]: module os not found` (use `std.fs`/`std.sys`) |
| `095-mod_datetime` | Python `datetime` module | `error[E0507]: module datetime not found` (`std.time` covers time functions) |

For `open`/`os`/`datetime` there is a real decision to make before building: bundle
CPython-identical modules over `std.fs`/`std.time`/`std.sys`, or declare the Archx
stdlib API the permanent contract and keep the coded diagnostic. Either choice closes
the probe honestly; guessing halfway does not.

## Smaller absences found in code

| Item | Evidence |
|---|---|
| Unicode named escapes `\N{...}` in strings | `src/lexer.rs:756` — "Unicode character names are not implemented" |
| LSP server (`textDocument/*`, hover, go-to-definition) | No LSP module exists under `src/` (26 top-level modules, none LSP) — candidate post-1.0 work, not a 1.0 blocker unless wanted |

## Removed by choice (not a gap, do not rebuild blindly)

- `docs/` (54 files incl. the old roadmap), `integrator/` (31 files), `internals/`
  (3 files), `NEXT_AI.md` — deleted 2027-01-01 to focus on the compiler. The doc
  generators remain in `tools/`; docs are regenerated from them when wanted
  (see `ROADMAP.md` Phase 4). This file set (`built.md`, `partial.md`,
  `not-built.md`, `errors.md`, `ROADMAP.md`) replaces the old roadmap.

## Release item not yet built

- **Version 1.0.0 itself**: `Cargo.toml` still says `version = "0.9.1"`. Publishing
  1.0.0 is Phase 4 in `ROADMAP.md` and is blocked on Phases 0–2, not on paperwork.
