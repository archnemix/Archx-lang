#!/usr/bin/env python3
"""AX-068 proof-registry audit.

Enforces the acceptance invariant:

  * every emitted instruction carrying `nsw` or `nuw` has a same-line
    `; archx.proof ...` citation with a proof kind that justifies the flag;
  * every proof citation is a valid seven-kind Proof record and appears in the
    module's `!archx.proofs` named metadata attached to the same function/value;
  * every elided bounds check (`site=bounds-elided`) cites a range/loop-bound
    proof (never an unproven claim);
  * source-level raw IR string lines that contain `nsw`/`nuw` carry an inline
    proof citation (runtime/helper bodies cannot drift silently).

With no `--file`, the script emits IR for a small built-in probe suite using the
`archx` compiler (locating target/release or target/debug, optionally building
with cargo) and audits those modules. Pass `--file <source>` to audit arbitrary
sources, or `--ir <module.ll>` to audit already-emitted IR without invoking the
compiler.

Exit code 0 means every audited module satisfied the invariant; any violation
is printed and exits nonzero (CI gate).
"""

from __future__ import annotations

import argparse
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

KINDS = {"range", "nonnull", "disjoint", "no-overflow", "aligned", "noalias", "loop-bound"}
PROOF_FOR_NSW = {"no-overflow", "range", "loop-bound"}
PROOF_FOR_NUW = {"no-overflow", "range", "loop-bound", "aligned", "nonnull"}

MARKER_RE = re.compile(
    r"archx\.proof\s+kind=([^\s]+)\s+value=([^\s]+)\s+site=([^\s]+)"
    r"(?:\s+line=([0-9]+))?\s+detail=(.*)$"
)
META_NODE_RE = re.compile(
    r'^!(\d+) = !\{!"function", !"([^"]*)", !"value", !"([^"]*)", !"kind", !"([^"]*)", '
    r'!"site", !"([^"]*)", !"line", !"([^"]*)", !"detail", !"([^"]*)"\}$'
)


class AuditFailure(Exception):
    pass


def token_flags(code: str) -> tuple[bool, bool]:
    nsw = nuw = False
    for token in re.split(r"[^A-Za-z0-9_]+", code):
        if token == "nsw":
            nsw = True
        elif token == "nuw":
            nuw = True
    return nsw, nuw


def flags_supported(kind: str, nsw: bool, nuw: bool) -> bool:
    if kind not in KINDS:
        return False
    if nsw and kind not in PROOF_FOR_NSW:
        return False
    if nuw and kind not in PROOF_FOR_NUW:
        return False
    return True


def audit_ir(text: str, label: str) -> list[str]:
    """Audits one emitted LLVM module; returns a list of failures (empty = pass)."""
    failures: list[str] = []
    current_fn: str | None = None
    comments: list[tuple[str, str, str, str, str]] = []
    # (function, value, kind, site, detail)

    module_optouts = "none"
    for line in text.splitlines():
        m = re.search(r'!"archx\.safety_optouts", !"([^"]*)"', line)
        if m:
            module_optouts = m.group(1)

    for lineno, raw in enumerate(text.splitlines(), 1):
        if current_fn is None:
            m = re.match(r"^define\b.*?@([^\s(]+)\(", raw)
            if m:
                current_fn = m.group(1)
            continue
        if raw == "}":
            current_fn = None
            continue

        code = raw.split(";", 1)[0]
        nsw, nuw = token_flags(code)

        # Collect proof markers on this line. Normally there is at most one; a
        # standalone `; archx.proof ...` comment line has none on code.
        markers: list[tuple[str, str, str, str]] = []
        pos = 0
        while True:
            p = raw.find("archx.proof", pos)
            if p < 0:
                break
            before = raw[:p]
            if not (before.rstrip().endswith(";") or before.strip() == ""):
                failures.append(
                    f"{label}:{lineno}: `archx.proof` marker is not in a comment: {raw.strip()}"
                )
                break
            tail = raw[p:].strip()
            mm = MARKER_RE.match(tail)
            if not mm:
                failures.append(
                    f"{label}:{lineno}: malformed archx.proof marker in {current_fn}: {raw.strip()}"
                )
                break
            kind, value, site, _line, detail = mm.groups()
            if kind not in KINDS:
                failures.append(
                    f"{label}:{lineno}: unknown proof kind `{kind}` in {current_fn}"
                )
            if not value or not site or not detail.strip():
                failures.append(
                    f"{label}:{lineno}: proof record needs value/site/detail in {current_fn}"
                )
            markers.append((kind, value, site, detail))
            comments.append((current_fn, value, kind, site, detail))
            break  # one inline marker per line in Archx output

        if nsw or nuw:
            if not markers:
                failures.append(
                    f"{label}:{lineno}: unproven `nsw`/`nuw` instruction in {current_fn}: {raw.strip()}"
                )
            elif not any(flags_supported(k, nsw, nuw) for k, _v, _s, _d in markers):
                failures.append(
                    f"{label}:{lineno}: proof kind does not justify nsw={nsw}/nuw={nuw} in {current_fn}: {raw.strip()}"
                )

        for kind, _value, site, _detail in markers:
            if site == "bounds-elided" and kind not in {"range", "loop-bound", "no-overflow"}:
                failures.append(
                    f"{label}:{lineno}: bounds-elided proof has invalid kind `{kind}` in {current_fn}"
                )

        if "archx.optout" in raw:
            if "rule=boundscheck" in raw and "boundscheck" not in module_optouts.split(","):
                failures.append(
                    f"{label}:{lineno}: boundscheck opt-out marker without module safety-optout flag"
                )

    # Named metadata must carry every proof record, one node per marker.
    refs_line = None
    for line in text.splitlines():
        if line.startswith("!archx.proofs = !{"):
            refs_line = line
            break
    meta: list[tuple[str, str, str, str, str]] = []
    if refs_line is not None:
        refs = re.findall(r"!(\d+)", refs_line)
        nodes: dict[str, tuple[str, str, str, str, str]] = {}
        for line in text.splitlines():
            mn = META_NODE_RE.match(line)
            if not mn:
                continue
            nid, fn, value, kind, site, _line, detail = mn.groups()
            nodes[nid] = (fn, value, kind, site, detail)
        if len(refs) != len(set(refs)):
            failures.append(f"{label}: duplicate metadata node references in !archx.proofs")
        for ref in refs:
            if ref not in nodes:
                failures.append(f"{label}: !archx.proofs references missing node !{ref}")
            else:
                meta.append(nodes[ref])
        if len(set(refs)) != len(refs):
            pass
    if len(meta) != len(comments):
        failures.append(
            f"{label}: proof metadata count {len(meta)} != proof citations count {len(comments)}"
        )
    # Multiset comparison by (function, value, kind, site, detail).
    from collections import Counter

    c_comments = Counter(comments)
    c_meta = Counter(meta)
    for record, count in c_comments.items():
        if c_meta[record] != count:
            failures.append(
                f"{label}: proof citation missing/mismatched in !archx.proofs metadata: {record[:4]}"
            )
    for record, count in c_meta.items():
        if c_comments[record] != count:
            failures.append(
                f"{label}: metadata node has no matching inline citation: {record[:4]}"
            )
    return failures


def audit_source(root: Path) -> list[str]:
    """Static guard for raw IR string literals in codegen source."""
    failures: list[str] = []
    cg = root / "src" / "codegen"
    if not cg.is_dir():
        return failures
    instr_re = re.compile(r"%[A-Za-z0-9_.]+\s*=\s*(?:add|sub|mul|shl)\b.*\b(?:nsw|nuw)\b")
    for path in sorted(cg.glob("*.rs")):
        if path.name in {"tests.rs", "proofs.rs"}:
            continue
        for lineno, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            stripped = line.strip()
            if stripped.startswith(("//", "/*", "*", ";", "#", "!")):
                continue
            if instr_re.search(line) and "archx.proof" not in line:
                # Only raw emitted IR lines (not Rust code lines that merely
                # mention flags in a variable name/string argument) are targeted:
                # require the line to contain a string literal carrying the IR.
                if '"' in line or "r#\"" in line:
                    failures.append(
                        f"{path.relative_to(root)}:{lineno}: raw IR nsw/nuw emission lacks inline proof marker"
                    )
    return failures


PROBES = {
    "bounds_and_overflow": (
        "# archx: dialect=native, version=1\n"
        "fn sum_squares(n: int) -> int:\n"
        "    let acc = 0\n"
        "    for i in 0..1000:\n"
        "        acc = acc + i * i\n"
        "    return acc\n"
        "fn total(xs: list[int]) -> int:\n"
        "    let s = 0\n"
        "    for i in 0..len(xs):\n"
        "        s = s + xs[i]\n"
        "    return s\n"
        "fn main() -> int:\n"
        "    let a = [1, 2, 3]\n"
        "    print(sum_squares(10), total(a), a[2])\n"
        "    return 0\n",
        ["bounds-elided", "no-overflow"],
    ),
    "compat_runtime": (
        "# archx: dialect=compat, version=1\n"
        "def main():\n"
        "    xs = [3, 1, 2]\n"
        "    xs.append(4)\n"
        "    print(len('hello'), 'abc'.upper(), xs.index(2), sorted(xs))\n"
        "main()\n",
        ["site=runtime"],
    ),
    "opt_out_bounds": (
        "# archx: dialect=native, version=1\n"
        "@archx.unsafe('caller guarantees i < len(xs)')\n"
        "@archx.boundscheck(False)\n"
        "fn get(xs: list[int], i: int) -> int:\n"
        "    return xs[i]\n"
        "fn main() -> int:\n"
        "    let a = [1, 2, 3]\n"
        "    print(get(a, 1))\n"
        "    return 0\n",
        ["archx.optout rule=boundscheck"],
    ),
}


def find_archx(root: Path, explicit: str | None, allow_build: bool) -> Path:
    if explicit:
        p = Path(explicit)
        if not p.is_file():
            raise AuditFailure(f"archx binary not found at {p}")
        return p
    names = ["archx", "archx.exe"]
    for profile in ("debug", "release"):
        for name in names:
            p = root / "target" / profile / name
            if p.is_file():
                return p
    env_bin = os.environ.get("ARCHX_BIN") or os.environ.get("ARCHX")
    if env_bin and Path(env_bin).is_file():
        return Path(env_bin)
    if allow_build:
        print("audit_proofs: no archx binary found; building debug binary ...", file=sys.stderr)
        r = subprocess.run(
            ["cargo", "build"], cwd=str(root), capture_output=True, text=True
        )
        if r.returncode == 0:
            for name in names:
                p = root / "target" / "debug" / name
                if p.is_file():
                    return p
        raise AuditFailure(
            "no archx binary found and `cargo build` failed: " + (r.stderr or "")[-800:]
        )
    raise AuditFailure("no archx binary found (run cargo build or pass --archx PATH)")


def main() -> int:
    ap = argparse.ArgumentParser(description="Audit Archx's AX-068 proof registry invariant")
    ap.add_argument("--archx", help="path to the archx compiler binary")
    ap.add_argument("--file", action="append", default=[], help="source file(s) to emit and audit")
    ap.add_argument("--ir", action="append", default=[], help="existing emitted IR file(s) to audit")
    ap.add_argument("--no-build", action="store_true", help="do not cargo-build if no binary is found")
    ap.add_argument("--skip-source", action="store_true", help="skip the static codegen-source scan")
    ap.add_argument("--skip-probes", action="store_true", help="do not run built-in probes")
    args = ap.parse_args()

    root = Path(__file__).resolve().parent.parent
    failures: list[str] = []

    if not args.skip_source:
        failures.extend(audit_source(root))

    for ir_path in args.ir:
        path = Path(ir_path)
        if not path.is_file():
            failures.append(f"{ir_path}: file not found")
            continue
        failures.extend(audit_ir(path.read_text(encoding="utf-8", errors="replace"), str(path)))

    sources: list[tuple[str, str, list[str]]] = []
    for f in args.file:
        path = Path(f)
        if not path.is_file():
            failures.append(f"{f}: file not found")
            continue
        # Read expectations solely from probes if the path matches; arbitrary
        # `--file` inputs have no probe-specific marker expectations.
        sources.append((str(path), str(path), []))

    if not args.skip_probes and not args.file and not args.ir:
        for name, (source, expectations) in PROBES.items():
            sources.append((name, source, expectations))

    if sources:
        try:
            archx = find_archx(root, args.archx, not args.no_build)
        except AuditFailure as exc:
            print(f"audit_proofs: {exc}", file=sys.stderr)
            return 2
        with tempfile.TemporaryDirectory(prefix="archx-audit-proofs-") as td:
            for name, source_or_path, expectations in sources:
                # A probe entry is either a real path or inlined source text;
                # probing a >255-byte source string as a path raises
                # ENAMETOOLONG instead of returning False (run 53018766338).
                try:
                    is_real_path = Path(source_or_path).is_file()
                except OSError:
                    is_real_path = False
                if is_real_path:
                    src_path = Path(source_or_path)
                    label = src_path.name
                else:
                    src_path = Path(td) / f"{name}.archx.lang"
                    with open(src_path, "w", encoding="utf-8", newline="\n") as handle:
                        handle.write(source_or_path)
                    label = name
                r = subprocess.run(
                    [str(archx), str(src_path), "--emit-ir"],
                    capture_output=True,
                    cwd=str(root),
                )
                if r.returncode != 0:
                    failures.append(
                        f"{label}: archx --emit-ir failed: {r.stderr.decode('utf-8', 'replace')[:800]}"
                    )
                    continue
                ir = r.stdout.decode("utf-8", "replace")
                module_failures = audit_ir(ir, label)
                failures.extend(module_failures)
                for needle in expectations:
                    if needle not in ir:
                        failures.append(
                            f"{label}: expected proof evidence `{needle}` not present in emitted IR"
                        )

    if failures:
        print(f"audit_proofs: FAIL ({len(failures)} violation(s))", file=sys.stderr)
        for f in failures:
            print(f"  - {f}", file=sys.stderr)
        return 1
    print("audit_proofs: OK (nsw/nuw citations, bounds-elided proofs, metadata, source literals)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
