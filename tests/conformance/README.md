<!-- Directory overview for `tests/conformance/`: dual-valid Python/Archx conformance probes, coded xfail markers, and the AX-115 baseline. -->

# `tests/conformance/` — CPython conformance probes

Each `*.py` file is one program that is legal CPython **and** legal Archx compat source:

- Line 1 is the dialect directive (`# archx: dialect=compat, version=1`); CPython reads it as a comment.
- Line 2 may be `# conformance: xfail [<CODE>] <reason>`, documenting a known, measured gap. The code
  must be the compiler diagnostic the probe triggers (`E####`, e.g. `E0402`) or a conformance code
  (`C0001` compiled stdout differs, `C0002` compiled program exited non-zero). The harness checks the
  code against the actual failure, and a probe marked xfail that starts passing fails the run.
- Every other probe must produce stdout byte-identical to CPython.

`cargo test --test conformance` runs all probes against one CPython interpreter (default `python3`,
falling back to `python`; set `ARCHX_CONFORMANCE_PYTHON` to pin one). It writes the generated
`conformance.md` report next to the probes and, when `ARCHX_CONFORMANCE_RESULT` is set, a JSON
artifact consumed by `tools/conformance_matrix.py` to consolidate CPython 3.11/3.12/3.13 runs.

`baseline.json` records the AX-115 acceptance target (95% strict pass rate, matched / all probes;
xfail gaps count as not passing) and the honest documented ratchet floor currently measured
(111/133 = 83.5%). `docs/AX115_CONFORMANCE_MATRIX.md` documents the design, comparison, evidence,
and remaining limitations.

Local single-version check:

```bash
cargo test --test conformance -- --nocapture
ARCHX_CONFORMANCE_PYTHON=/path/to/python3.11 cargo test --test conformance -- --nocapture
python3 tools/conformance_matrix.py --check-probes tests/conformance
```
