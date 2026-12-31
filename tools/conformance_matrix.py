#!/usr/bin/env python3
"""AX-115 cross-version CPython conformance consolidator and gate.

Consumes the JSON artifacts produced by `cargo test --test conformance` for CPython 3.11/3.12/3.13,
verifies structural and cross-version invariants, publishes the honest strict pass percentage, and
enforces the acceptance target/ratchet without ever counting documented xfail gaps as passes.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from dataclasses import dataclass
from pathlib import Path
from typing import Any

DEFAULT_PYTHON_VERSIONS = ("3.11", "3.12", "3.13")
DEFAULT_TARGET_PERCENT = 95.0
DIRECTIVE = "# archx: dialect=compat, version=1"
STATUSES = ("matched", "xfail", "diverged", "xpass", "invalid", "skipped")
FAILING_STATUSES = ("diverged", "xpass", "invalid", "skipped")
MARKER_RE = re.compile(r"^# conformance: xfail \[([A-Z]\d{4})\] (.+)$")
CODE_RE = re.compile(r"^(?:E\d{4}|C000[12])$")

CONFORMANCE_CODES = {
    "C0001": "compiled output differs from CPython",
    "C0002": "compiled program exited non-zero",
}
COMPILER_CODE_MEANINGS = {
    "E0401": "operator does not accept these types",
    "E0402": "type mismatch",
    "E0403": "wrong number or kind of arguments",
    "E0502": "undefined function",
    "E0504": "unknown member",
    "E0507": "module not found",
    "E0602": "unsupported collection operation",
    "E0901": "internal compiler error",
}


class GateError(Exception):
    """A result artifact or baseline file violates the conformance schema."""


@dataclass
class VersionResult:
    major_minor: str
    version: str
    implementation: str
    executable: str
    archx_version: str
    clang_program: str
    clang_version: str
    results: list[dict[str, Any]]
    by_name: dict[str, dict[str, Any]]
    matched: int
    diverged: int
    xfail: int
    xpass: int
    invalid: int
    skipped: int
    probes: int

    @property
    def pass_rate(self) -> float:
        return 100.0 * self.matched / self.probes if self.probes else 0.0

    @property
    def reproducible_rate(self) -> float:
        reproducible = self.matched + self.diverged
        return 100.0 * self.matched / reproducible if reproducible else 0.0


@dataclass
class GateOutcome:
    status: str
    exit_code: int
    report_markdown: str
    report_json: dict[str, Any]
    issues: list[str]


def code_meaning(code: str) -> str:
    if code in CONFORMANCE_CODES:
        return CONFORMANCE_CODES[code]
    if code in COMPILER_CODE_MEANINGS:
        return COMPILER_CODE_MEANINGS[code]
    return "Archx diagnostic (see docs/ERROR_CODES.md)"


def validate_probe_markers(probe_dir: Path) -> list[str]:
    """Static check for the directive and coded xfail syntax in every probe."""
    problems: list[str] = []
    probes = sorted(probe_dir.glob("*.py"))
    if not probes:
        return [f"no probes found in {probe_dir}"]
    for probe in probes:
        lines = probe.read_text(encoding="utf-8").splitlines()
        if not lines or lines[0].strip() != DIRECTIVE:
            problems.append(f"{probe.name}: line 1 must be `{DIRECTIVE}`")
            continue
        for index, line in enumerate(lines[1:], start=2):
            stripped = line.strip()
            if not stripped.startswith("# conformance:"):
                continue
            if index != 2:
                problems.append(
                    f"{probe.name}: conformance marker must be on line 2 (found on line {index})"
                )
                break
            match = MARKER_RE.match(stripped)
            if not match:
                problems.append(
                    f"{probe.name}: malformed marker `{stripped}` "
                    "(want `# conformance: xfail [CODE] reason`)"
                )
            elif not CODE_RE.match(match.group(1)):
                problems.append(
                    f"{probe.name}: invalid failure code `{match.group(1)}` "
                    "(want E#### or C0001/C0002)"
                )
            elif not match.group(2).strip():
                problems.append(f"{probe.name}: xfail marker needs a reason")
    return problems


def load_result(path: Path) -> VersionResult:
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except Exception as exc:  # noqa: BLE001 - report any malformed artifact cleanly
        raise GateError(f"{path}: cannot parse JSON result: {exc}") from exc
    if not isinstance(data, dict):
        raise GateError(f"{path}: result root must be a JSON object")
    if data.get("schema") != 1:
        raise GateError(f"{path}: unsupported result schema {data.get('schema')!r}")
    python = data.get("python")
    if not isinstance(python, dict):
        raise GateError(f"{path}: missing `python` object")
    implementation = python.get("implementation")
    version = python.get("version")
    major_minor = python.get("major_minor")
    executable = python.get("executable", "")
    if implementation != "CPython":
        raise GateError(
            f"{path}: reference interpreter must be CPython, got {implementation!r}"
        )
    if not isinstance(version, str) or not version:
        raise GateError(f"{path}: missing Python version string")
    if not isinstance(major_minor, str) or not re.fullmatch(r"3\.\d+", major_minor):
        raise GateError(f"{path}: invalid Python major_minor {major_minor!r}")
    if not version.startswith(major_minor + "."):
        raise GateError(
            f"{path}: Python version {version!r} disagrees with major_minor {major_minor!r}"
        )
    clang = data.get("clang")
    if not isinstance(clang, dict):
        raise GateError(f"{path}: missing `clang` object")
    clang_program = clang.get("program", "")
    clang_version = clang.get("version", "")
    if not isinstance(clang_program, str) or not isinstance(clang_version, str):
        raise GateError(f"{path}: clang provenance must be strings")
    archx_version = data.get("archx_version")
    if not isinstance(archx_version, str) or not archx_version:
        raise GateError(f"{path}: missing `archx_version`")

    results = data.get("results")
    if not isinstance(results, list):
        raise GateError(f"{path}: missing `results` list")
    by_name: dict[str, dict[str, Any]] = {}
    counts = {status: 0 for status in STATUSES}
    for item in results:
        if not isinstance(item, dict):
            raise GateError(f"{path}: each result entry must be an object")
        name = item.get("name")
        status = item.get("status")
        if not isinstance(name, str) or not name:
            raise GateError(f"{path}: result entry has invalid probe name {name!r}")
        if name in by_name:
            raise GateError(f"{path}: duplicate probe result {name!r}")
        if status not in STATUSES:
            raise GateError(f"{path}: probe {name} has unknown status {status!r}")
        code = item.get("code")
        if code is not None and not isinstance(code, str):
            raise GateError(f"{path}: probe {name} has non-string code {code!r}")
        if status == "xfail":
            if not isinstance(code, str) or not CODE_RE.match(code):
                raise GateError(
                    f"{path}: xfail probe {name} needs a documented failure code "
                    f"(E####/C0001/C0002), got {code!r}"
                )
            reason = item.get("reason")
            if not isinstance(reason, str) or not reason.strip():
                raise GateError(f"{path}: xfail probe {name} needs a reason")
        if status == "matched" and code is not None:
            raise GateError(
                f"{path}: matched probe {name} unexpectedly carries code {code!r}"
            )
        for key in ("reason", "detail", "reference_stdout", "archx_stdout"):
            value = item.get(key)
            if value is not None and not isinstance(value, str):
                raise GateError(f"{path}: probe {name} field `{key}` must be a string or null")
        by_name[name] = item
        counts[status] += 1

    probes = data.get("probes")
    if not isinstance(probes, int) or probes != len(results):
        raise GateError(
            f"{path}: probes={probes!r} does not match {len(results)} result entries"
        )
    for key in ("matched", "diverged", "xfail", "xpass", "invalid", "skipped"):
        if data.get(key) != counts[key]:
            raise GateError(
                f"{path}: top-level {key}={data.get(key)!r} does not match "
                f"result tally {counts[key]}"
            )
    return VersionResult(
        major_minor=major_minor,
        version=version,
        implementation=implementation,
        executable=executable if isinstance(executable, str) else "",
        archx_version=archx_version,
        clang_program=clang_program,
        clang_version=clang_version,
        results=results,
        by_name=by_name,
        matched=counts["matched"],
        diverged=counts["diverged"],
        xfail=counts["xfail"],
        xpass=counts["xpass"],
        invalid=counts["invalid"],
        skipped=counts["skipped"],
        probes=probes,
    )


def load_baseline(path: Path) -> dict[str, Any]:
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except Exception as exc:  # noqa: BLE001
        raise GateError(f"{path}: cannot parse baseline: {exc}") from exc
    if not isinstance(data, dict) or data.get("schema") != 1:
        raise GateError(f"{path}: baseline must be a schema-1 JSON object")
    target = data.get("target_pass_rate_percent")
    minimum = data.get("minimum_pass_rate_percent")
    if not isinstance(target, (int, float)) or not isinstance(minimum, (int, float)):
        raise GateError(f"{path}: baseline needs numeric target/minimum pass rates")
    if not 0.0 < float(target) <= 100.0:
        raise GateError(f"{path}: baseline target must be in (0, 100]")
    if not 0.0 <= float(minimum) <= 100.0:
        raise GateError(f"{path}: baseline minimum must be in [0, 100]")
    if float(minimum) > float(target) + 1e-9:
        raise GateError(f"{path}: baseline minimum exceeds the target")
    return data


def _is_matrix_report(path: Path) -> bool:
    """True for this tool's own consolidated report JSON (``report.json`` shape).

    Directory scans must not mistake a previously committed matrix report for a
    per-version leg result: the report has no ``python`` object, so loading it
    as a leg failed the gate closed on every run after the first one committed
    it into the leg-upload directory (CI runs 52895109267+). Only files found
    by directory scan are filtered this way; explicitly passed --results files
    and genuinely malformed JSON still fail closed in load_result.
    """
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except Exception:  # noqa: BLE001 - malformed files stay in and fail closed downstream
        return False
    return (
        isinstance(data, dict)
        and "python" not in data
        and {"checks", "status", "baseline"} <= data.keys()
    )


def collect_result_files(results: list[Path], results_dir: Path | None) -> list[Path]:
    files: list[Path] = []
    for path in results:
        files.append(path)
    if results_dir is not None:
        if not results_dir.is_dir():
            raise GateError(f"results directory `{results_dir}` does not exist")
        files.extend(
            path for path in sorted(results_dir.rglob("*.json")) if not _is_matrix_report(path)
        )
    # Deduplicate identical paths while preserving deterministic order.
    seen: set[str] = set()
    unique: list[Path] = []
    for path in files:
        key = str(path.resolve()) if path.exists() else str(path)
        if key not in seen:
            seen.add(key)
            unique.append(path)
    return unique


def first_diff(left: str | None, right: str | None) -> str:
    if left == right:
        return "identical"
    if left is None or right is None:
        return f"left={'null' if left is None else 'present'}, right={'null' if right is None else 'present'}"
    left_lines = left.splitlines()
    right_lines = right.splitlines()
    for index in range(max(len(left_lines), len(right_lines))):
        a = left_lines[index] if index < len(left_lines) else "<missing>"
        b = right_lines[index] if index < len(right_lines) else "<missing>"
        if a != b:
            return f"line {index + 1}: {a[:80]!r} vs {b[:80]!r}"
    return "trailing newline differs"


def evaluate(
    loaded: list[VersionResult],
    *,
    required_versions: tuple[str, ...],
    target_percent: float,
    baseline: dict[str, Any] | None,
    require_target: bool,
    load_issues: list[str],
) -> GateOutcome:
    issues: list[str] = list(load_issues)
    by_version: dict[str, VersionResult] = {}
    for result in loaded:
        if result.major_minor in by_version:
            issues.append(f"duplicate result for CPython {result.major_minor}")
        else:
            by_version[result.major_minor] = result
    for version in required_versions:
        if version not in by_version:
            issues.append(
                f"missing CPython {version} result (matrix leg failed or did not upload its JSON artifact)"
            )
    for version in sorted(by_version):
        if version not in required_versions:
            issues.append(
                f"unexpected CPython {version} result (required versions: {', '.join(required_versions)})"
            )

    for version in required_versions:
        result = by_version.get(version)
        if result is None:
            continue
        for status in FAILING_STATUSES:
            bad = [entry for entry in result.results if entry["status"] == status]
            if bad:
                names = ", ".join(
                    f"{entry['name']}"
                    + (f"[{entry['code']}]" if entry.get("code") else "")
                    for entry in bad
                )
                issues.append(f"CPython {version}: {len(bad)} {status} probe(s): {names}")

    present = [by_version[v] for v in required_versions if v in by_version]
    checks: dict[str, bool] = {
        "all_versions_present": len(present) == len(required_versions) and bool(required_versions),
        "probe_sets_identical": False,
        "reference_output_identical": False,
        "archx_output_identical": False,
        "status_and_code_identical": False,
        "no_failing_statuses": not any(
            any(entry["status"] in FAILING_STATUSES for entry in result.results)
            for result in present
        ),
        "target_met": False,
        "baseline_ratchet_met": True,
    }

    if len(present) == len(required_versions) and required_versions:
        base = present[0]
        base_names = [entry["name"] for entry in base.results]
        base_set = set(base_names)
        probe_sets_ok = True
        for other in present[1:]:
            other_names = [entry["name"] for entry in other.results]
            if set(other_names) != base_set or len(other_names) != len(base_names):
                probe_sets_ok = False
                missing = sorted(base_set - set(other_names))
                extra = sorted(set(other_names) - base_set)
                issues.append(
                    f"CPython {other.major_minor} probe set differs from {base.major_minor}: "
                    f"missing={missing[:5]} extra={extra[:5]}"
                )
        checks["probe_sets_identical"] = probe_sets_ok
        if probe_sets_ok:
            reference_ok = True
            archx_ok = True
            status_ok = True
            for name in base_names:
                base_entry = base.by_name[name]
                for other in present[1:]:
                    other_entry = other.by_name[name]
                    if other_entry.get("reference_stdout") != base_entry.get("reference_stdout"):
                        reference_ok = False
                        issues.append(
                            f"CPython reference stdout differs between {base.major_minor} and "
                            f"{other.major_minor} for `{name}`: "
                            f"{first_diff(base_entry.get('reference_stdout'), other_entry.get('reference_stdout'))}"
                        )
                    if other_entry.get("archx_stdout") != base_entry.get("archx_stdout"):
                        archx_ok = False
                        issues.append(
                            f"Archx stdout differs between CPython {base.major_minor} and "
                            f"{other.major_minor} legs for `{name}` (compiler/toolchain "
                            f"nondeterminism or version-dependent behavior): "
                            f"{first_diff(base_entry.get('archx_stdout'), other_entry.get('archx_stdout'))}"
                        )
                    base_pair = (base_entry.get("status"), base_entry.get("code"))
                    other_pair = (other_entry.get("status"), other_entry.get("code"))
                    if other_pair != base_pair:
                        status_ok = False
                        issues.append(
                            f"conformance status/code for `{name}` differs across versions: "
                            f"{base.major_minor}={base_pair[0]}[{base_pair[1]}] vs "
                            f"{other.major_minor}={other_pair[0]}[{other_pair[1]}]"
                        )
            checks["reference_output_identical"] = reference_ok
            checks["archx_output_identical"] = archx_ok
            checks["status_and_code_identical"] = status_ok

    target_met = bool(present) and len(present) == len(required_versions) and all(
        result.pass_rate + 1e-9 >= target_percent for result in present
    )
    checks["target_met"] = target_met
    baseline_floor: float | None = None
    if baseline is not None:
        baseline_target = float(baseline["target_pass_rate_percent"])
        baseline_floor = float(baseline["minimum_pass_rate_percent"])
        if abs(baseline_target - target_percent) > 1e-9:
            issues.append(
                f"baseline target {baseline_target}% disagrees with requested --target "
                f"{target_percent}% (target cannot be lowered via the CLI)"
            )
        if len(present) == len(required_versions) and required_versions:
            below = [
                f"{result.major_minor}={result.pass_rate:.2f}%"
                for result in present
                if result.pass_rate + 1e-6 < baseline_floor
            ]
            if below:
                checks["baseline_ratchet_met"] = False
                issues.append(
                    "strict pass rate regressed below documented baseline floor "
                    f"{baseline_floor:.4f}%: {', '.join(below)}"
                )
        else:
            checks["baseline_ratchet_met"] = False
    strict_mode = baseline is None or require_target
    if not target_met and strict_mode:
        issues.append(
            f"strict pass rate is below the AX-115 target {target_percent:.1f}% on at least one "
            "required Python version"
        )

    if issues:
        status = "FAILED"
        exit_code = 1
    elif target_met:
        status = "TARGET_MET"
        exit_code = 0
    elif baseline is not None and not require_target:
        status = "BELOW_TARGET"
        exit_code = 0
    else:
        status = "FAILED"
        exit_code = 1

    code_counts: dict[str, int] = {}
    documented_gaps: list[dict[str, str]] = []
    if present:
        base = present[0]
        for entry in base.results:
            if entry["status"] == "xfail":
                code = entry.get("code") or "?"
                code_counts[code] = code_counts.get(code, 0) + 1
                documented_gaps.append(
                    {
                        "probe": entry["name"],
                        "code": code,
                        "reason": entry.get("reason") or "",
                    }
                )

    report_json: dict[str, Any] = {
        "schema": 1,
        "status": status,
        "exit_code": exit_code,
        "target_percent": target_percent,
        "require_target": require_target,
        "baseline": (
            {
                "minimum_pass_rate_percent": baseline_floor,
                "target_pass_rate_percent": float(baseline["target_pass_rate_percent"]),
                "recorded": baseline.get("recorded", {}),
            }
            if baseline is not None
            else None
        ),
        "required_python_versions": list(required_versions),
        "checks": checks,
        "versions": {
            result.major_minor: {
                "version": result.version,
                "implementation": result.implementation,
                "executable": result.executable,
                "archx_version": result.archx_version,
                "clang_program": result.clang_program,
                "clang_version": result.clang_version,
                "probes": result.probes,
                "matched": result.matched,
                "diverged": result.diverged,
                "xfail": result.xfail,
                "xpass": result.xpass,
                "invalid": result.invalid,
                "skipped": result.skipped,
                "pass_rate_percent": round(result.pass_rate, 6),
                "reproducible_percent": round(result.reproducible_rate, 6),
            }
            for result in present
        },
        "code_counts": dict(sorted(code_counts.items())),
        "documented_gaps": documented_gaps,
        "issues": issues,
    }
    report_markdown = render_markdown(
        status=status,
        checks=checks,
        issues=issues,
        required_versions=required_versions,
        present=present,
        by_version=by_version,
        target_percent=target_percent,
        baseline_floor=baseline_floor,
        require_target=require_target,
        code_counts=code_counts,
        documented_gaps=documented_gaps,
    )
    return GateOutcome(
        status=status,
        exit_code=exit_code,
        report_markdown=report_markdown,
        report_json=report_json,
        issues=issues,
    )


def _status_label(ok: bool) -> str:
    return "PASS" if ok else "FAIL"


def render_markdown(
    *,
    status: str,
    checks: dict[str, bool],
    issues: list[str],
    required_versions: tuple[str, ...],
    present: list[VersionResult],
    by_version: dict[str, VersionResult],
    target_percent: float,
    baseline_floor: float | None,
    require_target: bool,
    code_counts: dict[str, int],
    documented_gaps: list[dict[str, str]],
) -> str:
    lines: list[str] = []
    lines.append("# AX-115 CPython conformance matrix")
    lines.append("")
    lines.append(
        f"Target: **>= {target_percent:.1f}%** strict pass rate per Python version "
        "(matched / all probes; documented xfail gaps count as not passing)."
    )
    lines.append("")
    lines.append(f"Status: **{status}**")
    lines.append("")
    if status == "BELOW_TARGET":
        floor = f"{baseline_floor:.4f}%" if baseline_floor is not None else "n/a"
        lines.append(
            f"**Target not met.** The honest strict pass rate is below {target_percent:.1f}% "
            f"on at least one required CPython version. The documented ratchet floor in "
            f"`tests/conformance/baseline.json` is {floor}; CI fails on any regression or "
            "integrity violation and fails the target once that floor reaches the acceptance "
            "threshold. xfail gaps are never counted as passes."
        )
        lines.append("")
    elif status == "TARGET_MET":
        lines.append("**Target met on every required CPython version.**")
        lines.append("")
    else:
        lines.append("**Gate failed.** See the issues below; no failure is silently tolerated.")
        lines.append("")

    lines.append("## Per-version results")
    lines.append("")
    lines.append(
        "| Python | Interpreter | Probes | Matched | Xfail | Diverged | Xpass | Invalid | Skipped | Strict pass | Reproducible |"
    )
    lines.append("|---|---|---|---|---|---|---|---|---|---|---|")
    for version in required_versions:
        result = by_version.get(version)
        if result is None:
            lines.append(
                f"| {version} | MISSING | - | - | - | - | - | - | - | - | - |"
            )
            continue
        reproducible = (
            f"{result.reproducible_rate:.1f}%"
            if (result.matched + result.diverged) > 0
            else "n/a"
        )
        lines.append(
            f"| {version} | {result.implementation} {result.version} | {result.probes} | "
            f"{result.matched} | {result.xfail} | {result.diverged} | {result.xpass} | "
            f"{result.invalid} | {result.skipped} | {result.pass_rate:.1f}% | {reproducible} |"
        )
    lines.append("")
    if baseline_floor is not None:
        lines.append(f"Documented ratchet floor: **{baseline_floor:.4f}%** per version.")
        lines.append("")
    if require_target:
        lines.append("Strict target mode: `--require-target` is active.")
        lines.append("")

    lines.append("## Cross-version and integrity checks")
    lines.append("")
    lines.append("| Check | Result |")
    lines.append("|---|---|")
    check_labels = [
        ("all_versions_present", "required CPython versions present"),
        ("probe_sets_identical", "identical probe set across versions"),
        ("reference_output_identical", "CPython reference stdout identical across versions"),
        ("archx_output_identical", "Archx stdout identical across versions/toolchain legs"),
        ("status_and_code_identical", "probe status and failure code identical across versions"),
        ("no_failing_statuses", "no diverged/xpass/invalid/skipped probes"),
        ("target_met", f"strict pass rate >= {target_percent:.1f}% on every version"),
        ("baseline_ratchet_met", "no regression below documented ratchet floor"),
    ]
    for key, label in check_labels:
        lines.append(f"| {label} | {_status_label(checks.get(key, False))} |")
    lines.append("")

    if code_counts:
        lines.append("## Documented failures by code")
        lines.append("")
        lines.append("| Code | Meaning | Probes |")
        lines.append("|---|---|---|")
        for code in sorted(code_counts):
            lines.append(
                f"| `{code}` | {code_meaning(code)} | {code_counts[code]} |"
            )
        lines.append("")
        lines.append("## Documented gaps (xfail)")
        lines.append("")
        lines.append("| Probe | Code | Reason |")
        lines.append("|---|---|---|")
        for gap in documented_gaps:
            reason = gap["reason"].replace("|", "\\|")
            lines.append(f"| `{gap['probe']}` | `{gap['code']}` | {reason} |")
        lines.append("")

    if present:
        lines.append("## Provenance")
        lines.append("")
        lines.append("| Python | Interpreter version | Archx | clang |")
        lines.append("|---|---|---|---|")
        for result in present:
            clang = result.clang_version or "unknown"
            if result.clang_program:
                clang = f"{clang} (`{result.clang_program}`)"
            lines.append(
                f"| {result.major_minor} | {result.version} | {result.archx_version} | {clang} |"
            )
        lines.append("")

    if issues:
        lines.append("## Issues (fail closed)")
        lines.append("")
        for issue in issues:
            lines.append(f"- {issue}")
        lines.append("")

    return "\n".join(lines).rstrip() + "\n"


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "--results",
        action="append",
        type=Path,
        default=[],
        help="JSON result artifact from one conformance leg (repeatable)",
    )
    parser.add_argument(
        "--results-dir",
        type=Path,
        help="directory searched recursively for conformance result JSON artifacts",
    )
    parser.add_argument(
        "--python-versions",
        default=",".join(DEFAULT_PYTHON_VERSIONS),
        help="comma-separated required Python major.minor versions (default 3.11,3.12,3.13)",
    )
    parser.add_argument(
        "--target",
        type=float,
        default=DEFAULT_TARGET_PERCENT,
        help="strict pass-rate target percentage (default 95)",
    )
    parser.add_argument(
        "--baseline",
        type=Path,
        help="ratchet baseline JSON; without it the target is enforced strictly",
    )
    parser.add_argument(
        "--require-target",
        action="store_true",
        help="fail when the target is missed even if a below-target ratchet baseline exists",
    )
    parser.add_argument("--output", type=Path, help="write Markdown report to this path")
    parser.add_argument(
        "--json-output", type=Path, help="write machine-readable summary JSON to this path"
    )
    parser.add_argument(
        "--check-probes",
        type=Path,
        help="validate probe directives and coded xfail markers in this directory",
    )
    args = parser.parse_args(argv)

    if args.check_probes is not None:
        problems = validate_probe_markers(args.check_probes)
        if problems:
            print("conformance probes invalid:", file=sys.stderr)
            for problem in problems:
                print(f"  - {problem}", file=sys.stderr)
            return 1
        count = len(list(args.check_probes.glob("*.py")))
        print(f"conformance probes valid: {count} probes carry well-formed directives/codes")
        return 0

    if not 0.0 < args.target <= 100.0:
        print("conformance_matrix: --target must be in (0, 100]", file=sys.stderr)
        return 2
    required_versions = tuple(
        version.strip()
        for version in args.python_versions.split(",")
        if version.strip()
    )
    if not required_versions:
        print("conformance_matrix: --python-versions cannot be empty", file=sys.stderr)
        return 2
    if not args.results and args.results_dir is None:
        parser.error("provide --results FILE and/or --results-dir DIR")

    try:
        baseline = load_baseline(args.baseline) if args.baseline is not None else None
        files = collect_result_files(args.results, args.results_dir)
    except GateError as exc:
        print(f"conformance_matrix: {exc}", file=sys.stderr)
        return 2

    loaded: list[VersionResult] = []
    load_issues: list[str] = []
    if not files:
        load_issues.append("no conformance result JSON artifacts were found")
    for path in files:
        try:
            loaded.append(load_result(path))
        except GateError as exc:
            load_issues.append(str(exc))

    outcome = evaluate(
        loaded,
        required_versions=required_versions,
        target_percent=args.target,
        baseline=baseline,
        require_target=args.require_target,
        load_issues=load_issues,
    )
    if args.output is not None:
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(outcome.report_markdown, encoding="utf-8", newline="\n")
    if args.json_output is not None:
        args.json_output.parent.mkdir(parents=True, exist_ok=True)
        args.json_output.write_text(
            json.dumps(outcome.report_json, indent=2, sort_keys=True) + "\n",
            encoding="utf-8",
            newline="\n",
        )
    print(outcome.report_markdown, end="")
    print(
        f"conformance_matrix: {outcome.status} ({len(outcome.issues)} issue(s))",
        file=sys.stderr,
    )
    return outcome.exit_code


if __name__ == "__main__":
    sys.exit(main())
