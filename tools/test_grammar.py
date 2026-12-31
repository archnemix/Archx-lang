#!/usr/bin/env python3
"""Tests for the AX-113 grammar generator and doc/parser drift gate.

Run directly (`python3 tools/test_grammar.py`) or via unittest discovery. These are Python-level
tests on purpose: the crate's test-count gate in `tools/check_test_count.py` owns the Rust `#[test]`
count quoted in README.md, so the grammar suite lives beside the generator and runs in CI next to it.
"""

import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

TOOLS = Path(__file__).resolve().parent
sys.path.insert(0, str(TOOLS))
import grammar_gen  # noqa: E402


class GrammarGateTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.binary = grammar_gen.binary()

    def run_archx(self, *args: str) -> subprocess.CompletedProcess[bytes]:
        return subprocess.run(
            [str(self.binary), *args], capture_output=True, check=False
        )

    def test_committed_grammar_document_is_current(self) -> None:
        expected = grammar_gen.render_expected()
        self.assertTrue(
            grammar_gen.document_matches(grammar_gen.DOC, expected),
            "docs/GRAMMAR.md is stale; run python3 tools/grammar_gen.py",
        )
        text = grammar_gen.DOC.read_text(encoding="utf-8")
        for required in (
            "## Lexical grammar",
            "## Syntactic grammar",
            "## Dialect-gated productions",
            "try_stmt [compat]",
            "raise_stmt [compat]",
            "result_type [native]",
            "pointer_type [native]",
            "extern_decl [native]",
            "bigint_literal [compat]",
            "try_suffix [native]",
            "safety_opt_out_decorator [native]",
            "single_pattern [both]",
            "type_inner [both]",
            "program [both]",
        ):
            self.assertIn(required, text)

    def test_stale_document_fails_check(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            stale = Path(tmp) / "GRAMMAR.md"
            stale.write_bytes(
                grammar_gen.DOC.read_bytes() + b"\n<!-- hand edit -->\n"
            )
            self.assertFalse(
                grammar_gen.document_matches(stale, grammar_gen.render_expected())
            )
            result = subprocess.run(
                [
                    sys.executable,
                    str(TOOLS / "grammar_gen.py"),
                    "--check",
                    "--doc",
                    str(stale),
                ],
                capture_output=True,
                check=False,
            )
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("stale", result.stderr.decode("utf-8", "replace"))

    def test_generator_rewrites_stale_document(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            target = Path(tmp) / "GRAMMAR.md"
            target.write_bytes(b"hand written\n")
            result = subprocess.run(
                [
                    sys.executable,
                    str(TOOLS / "grammar_gen.py"),
                    "--doc",
                    str(target),
                ],
                capture_output=True,
                check=False,
            )
            self.assertEqual(result.returncode, 0, result.stderr.decode("utf-8", "replace"))
            self.assertTrue(
                grammar_gen.document_matches(target, grammar_gen.render_expected())
            )

    def test_grammar_selftest_contract_and_probes(self) -> None:
        result = self.run_archx("--grammar-selftest")
        output = (result.stdout + result.stderr).decode("utf-8", "replace")
        self.assertEqual(result.returncode, 0, output)
        self.assertIn("grammar contract ok", output)
        self.assertIn("parser/grammar agree", output)

    def test_every_example_stdlib_and_benchmark_parses(self) -> None:
        corpus = grammar_gen.collect_corpus()
        self.assertGreaterEqual(len(corpus), 15)
        self.assertTrue(any("examples" in p.parts for p in corpus))
        self.assertTrue(any("stdlib" in p.parts for p in corpus))
        self.assertTrue(any("benchmarks" in p.parts for p in corpus))
        self.assertTrue(any("conformance" in p.parts for p in corpus))
        code, output = grammar_gen.run_validation(corpus)
        self.assertEqual(code, 0, output)
        self.assertIn("grammar accepted and matched parser", output)

    def test_validation_rejects_wrong_dialect_and_accepts_right_one(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp)
            compat = base / "ok.archx.lang"
            compat.write_bytes(
                b"# archx: dialect=compat, version=1\n"
                b"try:\n    pass\nexcept ValueError:\n    pass\n"
            )
            native = base / "bad.archx.lang"
            native.write_bytes(
                b"# archx: dialect=native, version=1\n"
                b"try:\n    pass\nexcept ValueError:\n    pass\n"
            )
            good = self.run_archx("--grammar-validate", str(compat))
            self.assertEqual(
                good.returncode, 0, good.stderr.decode("utf-8", "replace")
            )
            bad = self.run_archx("--grammar-validate", str(native))
            self.assertNotEqual(bad.returncode, 0)
            self.assertFalse(
                grammar_gen.document_matches(base / "missing.md", "anything")
            )


if __name__ == "__main__":
    unittest.main()
