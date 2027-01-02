# Not built at all — no version exists yet

_Last updated: 2027-01-01. Evidence: the 4 remaining conformance xfails
(090/091/093/102 — all deliberate contracts) + the absences below
re-confirmed against integrator runs `53107879968` + `53108784057`
(135 matched / 4 xfail / 0 diverged, TARGET_MET). Probes
035/044/046/056/095 were closed in the B6 round and are therefore no longer
listed here. "Build next" priority is sequenced in `ROADMAP.md`._

## Language/stdlib features with no implementation

| Probe | CPython surface intentionally not bundled | Compiler says today |
|---|---|---|
| `091-mod_open_file` | Python `open()` builtin | `error[E0502]: undefined function open` (DECIDED contract: use `std.fs`) |
| `093-mod_os_path` | Python `os` module (`os.path` etc.) | `error[E0507]: module os not found` (DECIDED contract: use `std.fs`/`std.sys`) |

These two are **decisions, not pending builds**: the Archx stdlib APIs are the
permanent contract, pinned by tests (probe markers retained). Revisit only if
the owner explicitly reverses the decision. (`datetime` was decided the other
way for a minimal slice: bundled `std.datetime.date` exists — year/month/day
with range asserts only; full CPython datetime arithmetic/formatting is not
built and is stdlib-manager backlog, not a conformance probe.)

## Smaller absences found in code

| Item | Evidence |
|---|---|
| Unicode named escapes `\N{...}` in strings | `src/lexer.rs:756` — "Unicode character names are not implemented" |
| LSP server (`textDocument/*`, hover, go-to-definition) | No LSP module exists under `src/` (26 top-level modules, none LSP) — candidate post-1.0 work, not a 1.0 blocker unless wanted |

## Removed by choice (not a gap, do not rebuild blindly)

- `integrator/` (31 files), `internals/` (3 files), `NEXT_AI.md` — deleted
  2027-01-01 to focus on the compiler and remain deleted. `docs/` was also
  deleted then, but regenerated/restored under B7 (2027-01-01, run
  `53112842987`) with its generator `--check` gates back in `make check` +
  CI. This file set (`built.md`, `partial.md`, `not-built.md`, `errors.md`,
  `ROADMAP.md`) replaces the old roadmap.

## Release item not yet built

- **Version 1.0.0 itself**: `Cargo.toml` still says `version = "0.9.1"`. Publishing
  1.0.0 is Phase 4 in `ROADMAP.md`; it is now blocked on the `errors.md` E1
  Windows fix + a full-green CI run (E3), then B7/Phase 4 — not on missing
  language features.
