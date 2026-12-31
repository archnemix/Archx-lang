#!/usr/bin/env python3
"""Severe tests for the AX-115 conformance consolidator, JSON schema, and gate policy.

Run directly (`python3 tools/test_conformance_matrix.py`) or via unittest discovery. These tests
plant every forbidden outcome (missing leg, hidden version-dependent output, xpass, skip, bad code,
threshold miss, baseline regression) and assert the gate fails closed or reports the honest rate.
"""

from __future__ import annotations

import contextlib
import io
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

TOOLS = Path(__file__).resolve().parent
ROOT = TOOLS.parent
sys.path.insert(0, str(TOOLS))
import conformance_matrix as cm  # noqa: E402

DIRECTIVE = "# archx: dialect=compat, version=1"
VERSIONS = ("3.11", "3.12", "3.13")
FULL_VERSIONS = {"3.11": "3.11.15", "3.12": "3.12.13", "3.13": "3.13.13"}
BASELINE_FILE = ROOT / "tests" / "conformance" / "baseline.json"
XFAIL_CODES = ["E0402"] * 20 + ["C0001"] * 2


def make_entry(
    name: str,
    status: str,
    *,
    code: str | None = None,
    reason: str | None = None,
    detail: str | None = None,
    reference_stdout: str | None = "ok\n",
    archx_stdout: str | None = "ok\n",
) -> dict:
    return {
        "name": name,
        "status": status,
        "code": code,
        "reason": reason,
        "detail": detail,
        "reference_stdout": reference_stdout,
        "archx_stdout": archx_stdout,
    }


def matched_and_xfail(
    matched_count: int, xfail_codes: list[str], prefix: str = "p"
) -> list[dict]:
    entries: list[dict] = []
    for index in range(matched_count):
        name = f"{prefix}{index:03d}"
        output = f"{prefix}-out-{index}\n"
        entries.append(
            make_entry(name, "matched", reference_stdout=output, archx_stdout=output)
        )
    for index, code in enumerate(xfail_codes):
        name = f"{prefix}x{index:03d}"
        entries.append(
            make_entry(
                name,
                "xfail",
                code=code,
                reason=f"documented gap [{code}]",
                reference_stdout=f"ref-{index}\n",
                archx_stdout=None,
            )
        )
    return entries


def build_artifact(
    major_minor: str,
    results: list[dict],
    *,
    implementation: str = "CPython",
    archx_version: str = "0.9.1",
    clang_version: str = "clang version 18.1.3",
) -> dict:
    counts = {status: 0 for status in cm.STATUSES}
    for entry in results:
        counts[entry["status"]] += 1
    version = FULL_VERSIONS.get(major_minor, f"{major_minor}.1")
    return {
        "schema": 1,
        "python": {
            "executable": f"python{major_minor}",
            "implementation": implementation,
            "version": version,
            "major_minor": major_minor,
        },
        "clang": {"program": "clang-18", "version": clang_version},
        "archx_version": archx_version,
        "target_percent": 95.0,
        "probes": len(results),
        "matched": counts["matched"],
        "diverged": counts["diverged"],
        "xfail": counts["xfail"],
        "xpass": counts["xpass"],
        "invalid": counts["invalid"],
        "skipped": counts["skipped"],
        "pass_rate_percent": 100.0 * counts["matched"] / len(results) if results else 0.0,
        "reproducible_percent": 100.0,
        "status": "OK",
        "results": results,
    }


def write_artifact(directory: Path, artifact: dict, filename: str | None = None) -> Path:
    version = artifact["python"]["major_minor"]
    path = directory / (filename or f"result-py{version}.json")
    path.write_text(json.dumps(artifact, indent=2), encoding="utf-8")
    return path


def make_artifacts(
    directory: Path,
    *,
    matched: int = 111,
    codes: list[str] | None = None,
    versions: tuple[str, ...] = VERSIONS,
    mutate=None,
) -> list[Path]:
    codes = XFAIL_CODES if codes is None else codes
    paths: list[Path] = []
    for version in versions:
        results = [dict(item) for item in matched_and_xfail(matched, codes)]
        if mutate is not None:
            mutate(version, results)
        artifact = build_artifact(version, results)
        paths.append(write_artifact(directory, artifact))
    return paths


def make_baseline(directory: Path, minimum: float = 83.4586) -> Path:
    # Non-.json extension so --results-dir's *.json artifact scan does not pick up the baseline.
    path = directory / "baseline.txt"
    path.write_text(
        json.dumps(
            {
                "schema": 1,
                "target_pass_rate_percent": 95.0,
                "minimum_pass_rate_percent": minimum,
                "recorded": {
                    "probes": 133,
                    "matched": 111,
                    "xfail": 22,
                    "python_versions": ["3.11", "3.12", "3.13"],
                },
                "note": "synthetic test baseline",
            }
        ),
        encoding="utf-8",
    )
    return path


def run_cli(args: list[str]) -> tuple[int, str, str]:
    out, err = io.StringIO(), io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
        code = cm.main(args)
    return code, out.getvalue(), err.getvalue()


class ConformanceMatrixTests(unittest.TestCase):
    def test_exact_95_percent_boundary_passes_and_below_fails(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            make_artifacts(tmp_path, matched=19, codes=["E0402"])
            code, stdout, _ = run_cli(
                ["--results-dir", str(tmp_path), "--python-versions", "3.11,3.12,3.13"]
            )
            self.assertEqual(code, 0, stdout)
            self.assertIn("Status: **TARGET_MET**", stdout)
            self.assertIn("| 3.11 | CPython 3.11.15 | 20 | 19 | 1 | 0 | 0 | 0 | 0 | 95.0% |", stdout)

        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            make_artifacts(tmp_path, matched=18, codes=["E0402", "C0001"])
            code, stdout, _ = run_cli(
                ["--results-dir", str(tmp_path), "--python-versions", "3.11,3.12,3.13"]
            )
            self.assertEqual(code, 1, stdout)
            self.assertIn("Status: **FAILED**", stdout)
            self.assertIn("below the AX-115 target", stdout)

    def test_honest_below_target_baseline_ratchet_never_counts_xfail_as_pass(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            make_artifacts(tmp_path)
            report_md = tmp_path / "report.md"
            report_json = tmp_path / "report.json"
            code, stdout, _ = run_cli(
                [
                    "--results-dir",
                    str(tmp_path),
                    "--baseline",
                    str(make_baseline(tmp_path)),
                    "--output",
                    str(report_md),
                    "--json-output",
                    str(report_json),
                ]
            )
            self.assertEqual(code, 0, stdout)
            self.assertIn("Status: **BELOW_TARGET**", stdout)
            self.assertIn("83.5%", stdout)
            self.assertIn("Target not met", stdout)
            self.assertIn("xfail gaps are never counted as passes", stdout)
            self.assertIn("| 3.11 | CPython 3.11.15 | 133 | 111 | 22 | 0 | 0 | 0 | 0 | 83.5% |", stdout)
            self.assertEqual(report_md.read_text(encoding="utf-8"), stdout)
            summary = json.loads(report_json.read_text(encoding="utf-8"))
            self.assertEqual(summary["status"], "BELOW_TARGET")
            self.assertEqual(summary["checks"]["target_met"], False)
            self.assertEqual(summary["checks"]["baseline_ratchet_met"], True)
            self.assertEqual(summary["code_counts"]["E0402"], 20)
            self.assertEqual(summary["code_counts"]["C0001"], 2)
            self.assertEqual(sum(summary["code_counts"].values()), 22)
            self.assertEqual(len(summary["documented_gaps"]), 22)
            for version in VERSIONS:
                entry = summary["versions"][version]
                self.assertEqual(entry["matched"], 111)
                self.assertEqual(entry["xfail"], 22)
                self.assertAlmostEqual(entry["pass_rate_percent"], 83.458647, places=5)

    def test_strict_target_and_require_target_fail_below_95(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            make_artifacts(tmp_path)
            code, stdout, _ = run_cli(["--results-dir", str(tmp_path)])
            self.assertEqual(code, 1, stdout)
            self.assertIn("below the AX-115 target", stdout)

            code, stdout, _ = run_cli(
                [
                    "--results-dir",
                    str(tmp_path),
                    "--baseline",
                    str(make_baseline(tmp_path)),
                    "--require-target",
                ]
            )
            self.assertEqual(code, 1, stdout)
            self.assertIn("Status: **FAILED**", stdout)

    def test_baseline_regression_fails_but_improvement_below_target_passes_ratchet(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            make_artifacts(tmp_path, matched=110, codes=["E0402"] * 23)
            code, stdout, _ = run_cli(
                ["--results-dir", str(tmp_path), "--baseline", str(make_baseline(tmp_path))]
            )
            self.assertEqual(code, 1, stdout)
            self.assertIn("regressed below documented baseline floor", stdout)

        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            make_artifacts(tmp_path, matched=112, codes=["E0402"] * 21)
            code, stdout, _ = run_cli(
                ["--results-dir", str(tmp_path), "--baseline", str(make_baseline(tmp_path))]
            )
            self.assertEqual(code, 0, stdout)
            self.assertIn("Status: **BELOW_TARGET**", stdout)

    def test_baseline_target_cannot_be_lowered_via_cli(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            make_artifacts(tmp_path)
            code, stdout, _ = run_cli(
                [
                    "--results-dir",
                    str(tmp_path),
                    "--baseline",
                    str(make_baseline(tmp_path)),
                    "--target",
                    "80",
                ]
            )
            self.assertEqual(code, 1, stdout)
            self.assertIn("target cannot be lowered", stdout)

    def test_matrix_report_inside_results_dir_is_not_a_leg_result(self) -> None:
        # Regression (CI 52895109267+): save-ci-records committed the consolidated
        # report.json into ci/out/conformance/, legs uploaded the whole directory,
        # and the collector then tried to load our own report as a leg result
        # ("missing `python` object"), failing every later consolidation.
        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            make_artifacts(tmp_path, matched=111)
            (tmp_path / "report.json").write_text(
                json.dumps(
                    {
                        "status": "FAILED",
                        "checks": {"target_met": False},
                        "baseline": {"minimum_pass_rate_percent": 84.1726},
                        "versions": [],
                    }
                ),
                encoding="utf-8",
            )
            code, stdout, _ = run_cli(
                ["--results-dir", str(tmp_path), "--baseline", str(make_baseline(tmp_path))]
            )
            self.assertEqual(code, 0, stdout)
            self.assertIn("Status: **BELOW_TARGET**", stdout)
            self.assertNotIn("missing `python` object", stdout)

    def test_missing_duplicate_and_unexpected_versions_fail_closed(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            make_artifacts(tmp_path, versions=("3.11", "3.12"))
            code, stdout, _ = run_cli(
                ["--results-dir", str(tmp_path), "--baseline", str(make_baseline(tmp_path))]
            )
            self.assertEqual(code, 1, stdout)
            self.assertIn("missing CPython 3.13 result", stdout)
            self.assertIn("| 3.13 | MISSING |", stdout)

        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            make_artifacts(tmp_path, versions=("3.11", "3.12", "3.13", "3.14"))
            code, stdout, _ = run_cli(
                ["--results-dir", str(tmp_path), "--baseline", str(make_baseline(tmp_path))]
            )
            self.assertEqual(code, 1, stdout)
            self.assertIn("unexpected CPython 3.14 result", stdout)

        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            paths = make_artifacts(tmp_path)
            write_artifact(
                tmp_path,
                json.loads(paths[0].read_text(encoding="utf-8")),
                filename="duplicate-3.11.json",
            )
            code, stdout, _ = run_cli(
                ["--results-dir", str(tmp_path), "--baseline", str(make_baseline(tmp_path))]
            )
            self.assertEqual(code, 1, stdout)
            self.assertIn("duplicate result for CPython 3.11", stdout)

    def test_non_cpython_and_malformed_artifacts_fail(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            entries = matched_and_xfail(19, ["E0402"])
            artifact = build_artifact("3.11", entries, implementation="PyPy")
            path = write_artifact(tmp_path, artifact)
            with self.assertRaises(cm.GateError) as ctx:
                cm.load_result(path)
            self.assertIn("must be CPython", str(ctx.exception))

            artifact = build_artifact("3.11", entries)
            artifact["matched"] = 999
            path.write_text(json.dumps(artifact), encoding="utf-8")
            with self.assertRaises(cm.GateError) as ctx:
                cm.load_result(path)
            self.assertIn("does not match result tally", str(ctx.exception))

            bad = tmp_path / "broken.json"
            bad.write_text("{not json", encoding="utf-8")
            make_artifacts(tmp_path, matched=19, codes=["E0402"], versions=("3.12", "3.13"))
            code, stdout, _ = run_cli(
                ["--results-dir", str(tmp_path), "--baseline", str(make_baseline(tmp_path))]
            )
            self.assertEqual(code, 1, stdout)
            self.assertIn("cannot parse JSON result", stdout)

    def test_xfail_markers_require_valid_code_and_reason(self) -> None:
        for field, value, needle in [
            ("code", None, "needs a documented failure code"),
            ("code", "X123", "needs a documented failure code"),
            ("reason", "", "needs a reason"),
            ("reason", None, "needs a reason"),
        ]:
            with self.subTest(field=field, value=value):
                with tempfile.TemporaryDirectory() as tmp:
                    tmp_path = Path(tmp)
                    entries = matched_and_xfail(19, ["E0402"])
                    entries[-1][field] = value
                    artifact = build_artifact("3.11", entries)
                    path = write_artifact(tmp_path, artifact)
                    with self.assertRaises(cm.GateError) as ctx:
                        cm.load_result(path)
                    self.assertIn(needle, str(ctx.exception))

        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            entries = matched_and_xfail(19, ["E0402"])
            entries[0]["code"] = "E0402"
            path = write_artifact(tmp_path, build_artifact("3.11", entries))
            with self.assertRaises(cm.GateError) as ctx:
                cm.load_result(path)
            self.assertIn("matched probe", str(ctx.exception))

    def test_every_failing_status_is_rejected_even_at_95_percent(self) -> None:
        for status in ("diverged", "xpass", "invalid", "skipped"):
            with self.subTest(status=status):
                with tempfile.TemporaryDirectory() as tmp:
                    tmp_path = Path(tmp)

                    def mutate(version: str, results: list[dict]) -> None:
                        target = results[0]
                        target["status"] = status
                        target["code"] = (
                            "E0402" if status in ("diverged", "xpass") else None
                        )
                        target["reason"] = "gap" if status == "xpass" else None
                        target["detail"] = f"planted {status}"
                        target["archx_stdout"] = None if status in ("diverged", "invalid", "skipped") else target["archx_stdout"]

                    make_artifacts(tmp_path, matched=19, codes=[], mutate=mutate)
                    code, stdout, _ = run_cli(
                        [
                            "--results-dir",
                            str(tmp_path),
                            "--baseline",
                            str(make_baseline(tmp_path)),
                        ]
                    )
                    self.assertEqual(code, 1, stdout)
                    self.assertIn("Status: **FAILED**", stdout)
                    self.assertIn(f"1 {status} probe(s)", stdout)
                    self.assertIn("p000", stdout)

    def test_hidden_version_dependent_reference_output_fails(self) -> None:
        for label, mutator, needle in [
            (
                "reference_stdout",
                lambda entry: entry.__setitem__("reference_stdout", "different\n"),
                "CPython reference stdout differs",
            ),
            (
                "archx_stdout",
                lambda entry: entry.__setitem__("archx_stdout", "nondeterministic\n"),
                "Archx stdout differs",
            ),
            (
                "status/code",
                lambda entry: entry.__setitem__("code", "E0403"),
                "status/code for",
            ),
        ]:
            with self.subTest(label=label):
                with tempfile.TemporaryDirectory() as tmp:
                    tmp_path = Path(tmp)

                    def mutate(version: str, results: list[dict]) -> None:
                        if version != "3.12":
                            return
                        for entry in results:
                            if label == "archx_stdout":
                                if entry["status"] == "matched":
                                    mutator(entry)
                                    break
                            elif entry["status"] == "xfail":
                                mutator(entry)
                                break

                    make_artifacts(tmp_path, matched=19, codes=["E0402"], mutate=mutate)
                    code, stdout, _ = run_cli(["--results-dir", str(tmp_path)])
                    self.assertEqual(code, 1, stdout)
                    self.assertIn(needle, stdout)
                    self.assertIn("Status: **FAILED**", stdout)

    def test_probe_set_mismatch_fails(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)

            def mutate(version: str, results: list[dict]) -> None:
                if version == "3.13":
                    results.pop()

            make_artifacts(tmp_path, matched=19, codes=["E0402"], mutate=mutate)
            code, stdout, _ = run_cli(["--results-dir", str(tmp_path)])
            self.assertEqual(code, 1, stdout)
            self.assertIn("probe set differs", stdout)

    def test_cli_subprocess_and_report_files(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            make_artifacts(tmp_path, matched=19, codes=["E0402"])
            report_md = tmp_path / "out" / "report.md"
            report_json = tmp_path / "out" / "report.json"
            completed = subprocess.run(
                [
                    sys.executable,
                    str(TOOLS / "conformance_matrix.py"),
                    "--results-dir",
                    str(tmp_path),
                    "--output",
                    str(report_md),
                    "--json-output",
                    str(report_json),
                ],
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(completed.returncode, 0, completed.stderr + completed.stdout)
            self.assertIn("TARGET_MET", completed.stdout)
            self.assertTrue(report_md.is_file())
            self.assertTrue(report_json.is_file())
            summary = json.loads(report_json.read_text(encoding="utf-8"))
            self.assertEqual(summary["status"], "TARGET_MET")
            self.assertEqual(summary["code_counts"], {"E0402": 1})
            self.assertEqual(summary["versions"]["3.11"]["pass_rate_percent"], 95.0)

    def test_failure_report_is_still_written_for_ci_summary(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            make_artifacts(tmp_path, matched=18, codes=["E0402", "C0001"])
            report_md = tmp_path / "fail.md"
            report_json = tmp_path / "fail.json"
            code, stdout, _ = run_cli(
                [
                    "--results-dir",
                    str(tmp_path),
                    "--output",
                    str(report_md),
                    "--json-output",
                    str(report_json),
                ]
            )
            self.assertEqual(code, 1)
            self.assertIn("Status: **FAILED**", report_md.read_text(encoding="utf-8"))
            self.assertEqual(
                json.loads(report_json.read_text(encoding="utf-8"))["exit_code"], 1
            )

    def test_check_probes_flag_validates_marker_syntax(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            probe_dir = Path(tmp)
            (probe_dir / "001-ok.py").write_text(
                f"{DIRECTIVE}\n# conformance: xfail [E0402] missing feature\nprint(1)\n",
                encoding="utf-8",
            )
            code, stdout, _ = run_cli(["--check-probes", str(probe_dir)])
            self.assertEqual(code, 0, stdout)
            self.assertIn("1 probes", stdout)

            (probe_dir / "002-bad.py").write_text(
                f"{DIRECTIVE}\n# conformance: xfail missing code\nprint(1)\n",
                encoding="utf-8",
            )
            code, stdout, stderr = run_cli(["--check-probes", str(probe_dir)])
            self.assertEqual(code, 1, stdout)
            self.assertIn("002-bad.py", stderr)
            self.assertIn("malformed marker", stderr)

            (probe_dir / "002-bad.py").write_text(
                f"# archx: dialect=native, version=1\n# conformance: xfail [E0402] wrong line1\nprint(1)\n",
                encoding="utf-8",
            )
            code, _, stderr = run_cli(["--check-probes", str(probe_dir)])
            self.assertEqual(code, 1)
            self.assertIn("line 1 must be", stderr)

    def test_repository_probes_and_baseline_are_valid(self) -> None:
        probe_dir = ROOT / "tests" / "conformance"
        problems = cm.validate_probe_markers(probe_dir)
        self.assertEqual(problems, [], "\n".join(problems))
        probes = sorted(probe_dir.glob("*.py"))
        self.assertGreaterEqual(len(probes), 94)

        baseline = cm.load_baseline(BASELINE_FILE)
        self.assertEqual(baseline["target_pass_rate_percent"], 95.0)
        self.assertLessEqual(
            baseline["minimum_pass_rate_percent"],
            baseline["target_pass_rate_percent"],
        )
        recorded = baseline["recorded"]
        self.assertGreater(recorded["probes"], 0)
        self.assertGreaterEqual(recorded["matched"], 0)
        self.assertLessEqual(recorded["matched"], recorded["probes"])
        self.assertLessEqual(
            baseline["minimum_pass_rate_percent"],
            100.0 * recorded["matched"] / recorded["probes"],
        )


if __name__ == "__main__":
    unittest.main(verbosity=2)
