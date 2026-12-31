<!-- Directory overview for `src/grammar/`: its single responsibility and contents. -->

# `src/grammar/`

Machine-checked grammar: `spec.rs` is the production table rendered by `archx --grammar`, `recognize.rs`/`contract.rs` enforce it, `probes.rs` holds dialect probes. Gated by `tools/grammar_gen.py --check` and `tools/test_grammar.py` in CI.

Contents: `contract.rs`, `mod.rs`, `probes.rs`, `recognize.rs`, `spec.rs`.
