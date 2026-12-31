<!-- Manual-test programs written and owned by the integrator AI (see ../README.md). -->

# `manual-tests/` — Integrator Manual Tests

One subfolder per roadmap phase (`frontend/`, `types/`, `flow/`, `classes/`, `errors/`,
`modules/`, `stdlib/`, `cli/`). Each test is a small `.archx.lang` program plus its
`expected.txt`. Expected output for Python-compatible programs is generated with CPython
locally; Archx execution happens via the real suites in CI after promotion (see
`../ROADMAP.md` for the protocol). Nothing here is shipped behaviour — these are the
integrator's working verification files until promoted into `tests/`.
