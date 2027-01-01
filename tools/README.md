<!-- Directory overview for `tools/`: its single responsibility and contents. -->

# `tools/`

Repository maintenance scripts: generated-doc sync/check gates (`gen_*.py`, `check_*.py`, `sync_readme_benchmarks.py`), proof audit (`audit_proofs.py`), grammar/conformance tooling and tests (`test_*.py`), and the hardened/cross checks. Each script's header states its purpose and inputs/outputs; CI runs the `--check` gates.

Contents: `__pycache__`, `audit_proofs.py`, `check_binaries.py`, `check_test_count.py`, `conformance_matrix.py`, `gen_conformance_probes.py`, `gen_dialect_matrix.py`, `gen_error_codes.py`, `gen_limitations.py`, `gen_tracker.py`, `gen_unicode_case.py`, `gen_unicode_props.py`….
