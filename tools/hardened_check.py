#!/usr/bin/env python3
"""AX-097 hardened release profile verification.

This is the executable checklist for the hardened profile. It exists because most hardening
flags people pass to clang (`-fstack-protector-strong`, `-fcf-protection=full`,
`-fstack-clash-protection`, `-fsanitize=*`) are C/C++ frontend options: Archx hands clang
*textual LLVM IR*, so the driver must emit the effective switches as IR attributes/module flags
and link properties. The checks below inspect the emitted IR, the exact clang argv (via
`ARCHX_TRACE=1`), the linked binary headers/instructions, runtime integer-overflow traps, cross
targets, honest toolchain-failure diagnostics, and the measured slowdown against `release`.

Modes:
  smoke   IR + clang argv + host run + overflow traps + profile diagnostics
  local   smoke + artifact hardening markers + project build/test + functional suites
  bench   functional output equality + interleaved slowdown gate (default 3%)
  full    local + bench (the Linux CI build-and-test lane)
  cross   all four supported targets with the configured ARCHX_CC (zig in CI)
  all     full + cross

Usage:
  python3 tools/hardened_check.py --archx ./target/release/archx --mode full
  python3 tools/hardened_check.py --archx ./target/debug/archx --mode cross
"""

from __future__ import annotations

import argparse
import os
import re
import shutil
import stat
import struct
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EXE_SUFFIX = ".exe" if os.name == "nt" else ""
TARGETS = ["x86_64-linux", "aarch64-linux", "x86_64-windows", "arm64-macos"]
ENDBR64 = b"\xf3\x0f\x1e\xfa"  # endbr64 instruction
BTI_C = b"\x5f\x24\x03\xd5"  # `bti c` (hint #34) on AArch64
PACIASP = b"\x3f\x23\x03\xd5"  # `paciasp` (hint #25): PAC plus BTI-compatible landing pad
HARDENING_FLAGS = [
    "-fstack-protector-strong",
    "-fcf-protection=full",
    "-mbranch-protection=standard",
    "-fstack-clash-protection",
    "-D_FORTIFY_SOURCE=2",
    "-fvisibility=hidden",
    "-fPIE",
    "-pie",
    "-Wl,-z,relro,-z,now",
]

FUNCTIONAL_SOURCES = [
    "examples/arrays.archx.lang",
    "examples/structs_regions.archx.lang",
    "examples/pythonic.archx.lang",
    "examples/collections_dynamic.archx.lang",
    "examples/enums_matching.archx.lang",
    "examples/comparison/full_tour_pythonic.archx.lang",
    "examples/comparison/full_tour_speed.archx.lang",
    "benchmarks/composite.archx.lang",
    "benchmarks/nbody_float.archx.lang",
    "benchmarks/dict_bench.archx.lang",
    "benchmarks/dict_dynamic.archx.lang",
    "benchmarks/pipelines.archx.lang",
    "benchmarks/primes.archx.lang",
    "benchmarks/arrays.archx.lang",
]

BENCH_SOURCES = [
    "benchmarks/primes.archx.lang",
    "benchmarks/arrays.archx.lang",
    "benchmarks/composite.archx.lang",
    "benchmarks/nbody_float.archx.lang",
    "benchmarks/dict_bench.archx.lang",
    "benchmarks/dict_dynamic.archx.lang",
    "benchmarks/pipelines.archx.lang",
    "examples/comparison/full_tour_pythonic.archx.lang",
    "examples/comparison/full_tour_speed.archx.lang",
]

FLAGS_PROBE = """# archx: dialect=native, version=1
pub fn add(a: int, b: int) -> int:
    return a + b
pub fn square(n: int) -> int:
    return n * n
pub fn label(n: int) -> int:
    let s = str(n)
    let t = s + '!'
    return len(t) + len(s)
fn main():
    let x = 3
    let y = add(x, 4)
    print(y, square(x), 'hardened works', label(12))
"""

# String construction forces real stack buffers (`alloca [N x i8]`) so `sspstrong` has an
# eligible function to guard even at -O2.
STACK_PROBE = """# archx: dialect=native, version=1
pub fn label(n: int) -> int:
    let s = str(n)
    let t = s + '!'
    return len(t) + len(s)
"""

BOUNDED_PROBE = """# archx: dialect=native, version=1
fn sum_squares(n: int) -> int:
    let total = 0
    for i in 0..1000:
        total = total + i * i
    return total
fn main() -> int:
    print(sum_squares(1000))
    return 0
"""

OVERFLOW_CASES = {
    "add_max": ("let v = 9223372036854775807\n    print(v + 1)", "integer overflow"),
    "runtime_add": (
        "let a = 9223372036854775800\n    let b = 100\n    print(a + b)",
        "integer overflow",
    ),
    "mul": ("let a = 3037000500\n    print(a * a)", "integer overflow"),
    "pow": ("print(2 ** 63)", "integer overflow"),
    "abs_min": (
        "let v = -9223372036854775807 - 1\n    print(abs(v))",
        "integer overflow",
    ),
}

REPRESENTABLE_CASES = [
    ("2 ** 40", "1099511627776"),
    ("2 ** 62", "4611686018427387904"),
    ("(-2) ** 63", "-9223372036854775808"),
    ("1 ** 100", "1"),
]


class CheckFailure(Exception):
    pass


def check(condition: bool, message: str) -> None:
    if not condition:
        raise CheckFailure(message)


def safe(text: bytes | str, limit: int = 800) -> str:
    if isinstance(text, bytes):
        text = text.decode("utf-8", "replace")
    text = text.replace("\x00", "\\0")
    return text if len(text) <= limit else text[:limit] + "…"


def normalized_output(data: bytes) -> bytes:
    return data.replace(b"\r\n", b"\n")


def run(
    argv: list[str],
    *,
    env: dict[str, str] | None = None,
    cwd: Path | None = None,
    timeout: int = 900,
) -> subprocess.CompletedProcess[bytes]:
    return subprocess.run(
        argv,
        env=env,
        cwd=str(cwd) if cwd else None,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        timeout=timeout,
    )


def run_archx(
    archx: Path,
    args: list[str],
    *,
    env: dict[str, str] | None = None,
    cwd: Path | None = None,
    timeout: int = 900,
) -> subprocess.CompletedProcess[bytes]:
    return run([str(archx), *args], env=env, cwd=cwd, timeout=timeout)


def must_archx(
    archx: Path,
    args: list[str],
    *,
    env: dict[str, str] | None = None,
    cwd: Path | None = None,
    what: str = "archx invocation",
) -> subprocess.CompletedProcess[bytes]:
    result = run_archx(archx, args, env=env, cwd=cwd)
    check(
        result.returncode == 0,
        f"{what} failed (exit {result.returncode}): {safe(result.stderr)}\nstdout: {safe(result.stdout)}",
    )
    return result


def find_archx(explicit: str | None) -> Path:
    if explicit:
        path = Path(explicit)
        if not path.is_file():
            raise CheckFailure(f"archx binary not found at {path}")
        return path.resolve()
    for profile in ("release", "debug"):
        candidate = ROOT / "target" / profile / f"archx{EXE_SUFFIX}"
        if candidate.is_file():
            return candidate.resolve()
    raise CheckFailure("no archx binary found; run cargo build or pass --archx PATH")


def host_target() -> str:
    import platform

    machine = platform.machine().lower()
    arch = "x86_64" if machine in ("x86_64", "amd64") else "aarch64"
    if sys.platform == "win32":
        return f"{arch}-windows"
    if sys.platform == "darwin":
        return f"{arch}-macos"
    return f"{arch}-linux"


def target_shape(target: str) -> tuple[str, str]:
    if target.startswith("x86_64"):
        arch = "x86_64"
    elif target.startswith(("aarch64", "arm64")):
        arch = "aarch64"
    else:
        raise CheckFailure(f"unknown target in verification script: {target}")
    if target.endswith("linux"):
        os_name = "linux"
    elif target.endswith("windows"):
        os_name = "windows"
    else:
        os_name = "macos"
    return arch, os_name


def write_source(directory: Path, name: str, text: str) -> Path:
    path = directory / f"{name}.archx.lang"
    path.write_text(text, encoding="utf-8", newline="\n")
    return path


def trace_lines(stderr: bytes) -> list[str]:
    return [
        line
        for line in safe(stderr, limit=100000).splitlines()
        if line.startswith("[archx] clang:")
    ]


def verify_ir(archx: Path, work: Path, target: str, env: dict[str, str]) -> None:
    """Checks the IR-level hardening switches and that default builds stay inert."""
    arch, os_name = target_shape(target)
    src = write_source(work, "flags", FLAGS_PROBE)
    common = ["--emit-ir", f"--target={target}"] if target != host_target() else ["--emit-ir"]

    default = must_archx(archx, [str(src), *common], env=env, what=f"default --emit-ir ({target})")
    default_ir = default.stdout.decode("utf-8", "replace")
    check(
        "archx.hardened" not in default_ir,
        f"default IR for {target} unexpectedly carries archx.hardened:\n{safe(default_ir)}",
    )
    check(
        "sspstrong" not in default_ir,
        f"default IR for {target} unexpectedly carries sspstrong:\n{safe(default_ir)}",
    )
    check(
        "!llvm.module.flags = !{!0, !1, !2, !3}" in default_ir,
        f"default IR module flags changed for {target}",
    )
    check(
        "define fastcc" in default_ir and "define hidden" not in default_ir,
        f"default build must not hide exported Archx symbols or add hardening attributes:\n{safe(default_ir)}",
    )

    hardened = must_archx(
        archx,
        [str(src), *common, "--profile", "hardened"],
        env=env,
        what=f"hardened --emit-ir ({target})",
    )
    ir = hardened.stdout.decode("utf-8", "replace")

    defs = [line for line in ir.splitlines() if line.startswith("define ")]
    check(defs, f"hardened IR for {target} has no function definitions")
    check(
        any(line.startswith("define hidden fastcc") for line in defs),
        f"hardened IR for {target} must emit exported Archx functions as hidden",
    )
    check(
        any(re.match(r"^define i32 @main\b", line) for line in defs),
        f"hardened IR for {target} must keep main externally visible",
    )
    for line in defs:
        check(
            "sspstrong" in line,
            f"hardened IR for {target}: function definition missing sspstrong: {safe(line, 200)}",
        )
    check(
        '!{i32 1, !"archx.hardened", !"true"}' in ir,
        f"hardened IR for {target} missing archx.hardened module flag",
    )

    summary_match = re.search(r'!"archx\.hardening", !"([^"]*)"', ir)
    check(summary_match is not None, f"hardened IR for {target} missing archx.hardening summary")
    summary = summary_match.group(1) if summary_match else ""
    required_summary = ["stack-protector=sspstrong", "integer-traps=trapping", "visibility=hidden"]
    if os_name == "linux":
        required_summary += ["stack-clash=inline-asm", "pie", "fortify-source=2"]
    if arch == "x86_64" and os_name != "macos":
        required_summary += ["cf-protection=full"]
    if arch == "aarch64" and os_name == "linux":
        required_summary += ["branch-protection=standard"]
    for token in required_summary:
        check(token in summary, f"hardened IR for {target} summary lacks `{token}`: {summary}")

    if os_name == "linux":
        for line in defs:
            check(
                '"probe-stack"="inline-asm"' in line,
                f"hardened IR for {target}: definition missing probe-stack attribute: {safe(line, 200)}",
            )
        check(
            '!{i32 4, !"probe-stack", !"inline-asm"}' in ir,
            f"hardened IR for {target} missing probe-stack module flag",
        )
    else:
        check('"probe-stack"' not in ir, f"hardened IR for {target} must not emit stack-clash attrs")

    if arch == "x86_64" and os_name != "macos":
        check(
            '!{i32 8, !"cf-protection-branch", i32 1}' in ir
            and '!{i32 8, !"cf-protection-return", i32 1}' in ir,
            f"hardened IR for {target} missing CET module flags",
        )
    else:
        check("cf-protection-" not in ir, f"hardened IR for {target} must not emit CET flags")

    if arch == "aarch64" and os_name == "linux":
        for line in defs:
            check(
                '"branch-target-enforcement"' in line and '"sign-return-address"="non-leaf"' in line,
                f"hardened IR for {target}: definition missing AArch64 branch-protection attrs",
            )
        for flag in (
            '!{i32 8, !"branch-target-enforcement", i32 2}',
            '!{i32 8, !"guarded-control-stack", i32 2}',
            '!{i32 8, !"sign-return-address", i32 2}',
        ):
            check(flag in ir, f"hardened IR for {target} missing `{flag}`")
    else:
        check("branch-target-enforcement" not in ir, f"hardened IR for {target} must not emit BTI attrs")

    check("-fsanitize" not in ir, f"hardened IR for {target} unexpectedly mentions sanitizer flags")

    # AX-097 integer defense: hardened builds keep AX-002 trapping semantics and the proof
    # invariant (nsw/nuw only with an inline proof), so a proven elision is never unproven.
    bounded_src = write_source(work, "bounded", BOUNDED_PROBE)
    hardened_bounded = must_archx(
        archx,
        [str(bounded_src), *common, "--profile", "hardened"],
        env=env,
        what=f"hardened bounded IR ({target})",
    ).stdout.decode("utf-8", "replace")
    check(
        "sadd.with.overflow.i64" in hardened_bounded
        and "archx_int_overflow_fail" in hardened_bounded,
        f"hardened IR for {target} lost the checked accumulator add/trap",
    )
    check("!archx.proofs = !{" in hardened_bounded, f"hardened IR for {target} lost proof metadata")
    for line in hardened_bounded.splitlines():
        code = line.split(";", 1)[0]
        tokens = re.split(r"[^A-Za-z0-9_]+", code)
        if "nsw" in tokens or "nuw" in tokens:
            check(
                "archx.proof" in line,
                f"hardened IR for {target}: unproven nsw/nuw survives in: {safe(line, 200)}",
            )
    audit_script = ROOT / "tools" / "audit_proofs.py"
    if target == host_target() and audit_script.is_file():
        audit_ll = work / "hardened-audit.ll"
        audit_ll.write_text(hardened_bounded, encoding="utf-8", newline="\n")
        audit = run(
            [sys.executable, str(audit_script), "--ir", str(audit_ll), "--skip-source"],
            env=env,
        )
        check(
            audit.returncode == 0,
            f"proof audit failed on hardened IR: {safe(audit.stderr)}\n{safe(audit.stdout)}",
        )
    default_bounded = must_archx(
        archx, [str(bounded_src), *common], env=env, what=f"default bounded IR ({target})"
    ).stdout.decode("utf-8", "replace")
    check(
        "mul nsw i64" in default_bounded and "archx.proof" in default_bounded,
        f"default bounded probe must keep proof-carrying nsw elision for {target}",
    )
    check(
        "mul nsw i64" in hardened_bounded and "archx.proof" in hardened_bounded,
        f"hardened bounded probe must preserve the audited proof-gated nsw elision for {target}",
    )


def expected_profile_flags(target: str) -> list[str]:
    arch, os_name = target_shape(target)
    required = ["-fstack-protector-strong"]
    if arch == "x86_64" and os_name != "macos":
        required.append("-fcf-protection=full")
    if arch == "aarch64" and os_name == "linux":
        required.append("-mbranch-protection=standard")
    if os_name == "linux":
        required += [
            "-fstack-clash-protection",
            "-D_FORTIFY_SOURCE=2",
            "-fvisibility=hidden",
            "-fPIE",
            "-pie",
            "-Wl,-z,relro,-z,now",
        ]
    elif os_name == "macos":
        required.append("-fvisibility=hidden")
    return required


def verify_trace_and_build(
    archx: Path, work: Path, target: str, env: dict[str, str]
) -> tuple[Path, list[str]]:
    src = write_source(work, "flags", FLAGS_PROBE)
    out = work / f"trace-{target}{EXE_SUFFIX}"
    trace_env = dict(env)
    trace_env["ARCHX_TRACE"] = "1"
    target_args = [f"--target={target}"] if target != host_target() else []
    result = must_archx(
        archx,
        [str(src), "--profile", "hardened", *target_args, "-o", str(out)],
        env=trace_env,
        what=f"hardened build with trace ({target})",
    )
    lines = trace_lines(result.stderr)
    check(lines, f"ARCHX_TRACE=1 produced no clang command line for {target}")
    joined = "\n".join(lines)
    for flag in expected_profile_flags(target):
        check(
            f" {flag} " in f" {joined} ",
            f"hardened build for {target} did not pass {flag} to clang:\n{joined}",
        )
    check(
        "-fsanitize" not in joined,
        f"hardened build for {target} passed an inert `-fsanitize` flag to clang on IR input:\n{joined}",
    )
    # Default/release build must not pick up hardening flags.
    release = must_archx(
        archx,
        [str(src), "--profile", "release", *target_args, "-o", str(work / f"rel-{target}{EXE_SUFFIX}")],
        env=trace_env,
        what=f"release build with trace ({target})",
    )
    rel_joined = "\n".join(trace_lines(release.stderr))
    for flag in HARDENING_FLAGS:
        check(
            f" {flag} " not in f" {rel_joined} ",
            f"release build for {target} unexpectedly passed hardening flag {flag}",
        )
    return out, lines


def verify_host_runtime(archx: Path, work: Path, env: dict[str, str]) -> Path:
    src = write_source(work, "flags", FLAGS_PROBE)
    release = work / f"flags-release{EXE_SUFFIX}"
    hardened = work / f"flags-hardened{EXE_SUFFIX}"
    must_archx(archx, [str(src), "--profile", "release", "-o", str(release)], env=env, what="release build")
    must_archx(archx, [str(src), "--profile", "hardened", "-o", str(hardened)], env=env, what="hardened build")
    rel_run = run([str(release)], env=env)
    hard_run = run([str(hardened)], env=env)
    check(rel_run.returncode == 0 and hard_run.returncode == 0, "probe binary failed to run")
    check(
        normalized_output(rel_run.stdout)
        == normalized_output(hard_run.stdout)
        == b"7 9 hardened works 5\n",
        f"hardened stdout mismatch: release={safe(rel_run.stdout)!r} hardened={safe(hard_run.stdout)!r}",
    )

    # AX-002 overflow traps must hold in the hardened build (and match release semantics).
    for tag, (body, needle) in OVERFLOW_CASES.items():
        ov_src = write_source(work, f"ov-{tag}", f"# archx: dialect=native, version=1\nfn main():\n    {body}\n")
        ov_exe = work / f"ov-{tag}-hardened{EXE_SUFFIX}"
        must_archx(
            archx,
            [str(ov_src), "--profile", "hardened", "-o", str(ov_exe)],
            env=env,
            what=f"hardened overflow probe `{tag}` build",
        )
        result = run([str(ov_exe)], env=env)
        out = safe(result.stdout + result.stderr, limit=400)
        check(
            result.returncode == 101 and needle in out,
            f"hardened overflow probe `{tag}` must trap with exit 101 and `{needle}`, got exit {result.returncode}, output {out!r}",
        )
        check(
            "-9223372036854775808" not in out or tag == "abs_min",
            f"hardened overflow probe `{tag}` leaked a wrapped value: {out!r}",
        )

    for expr, want in REPRESENTABLE_CASES:
        src_ok = write_source(
            work, "representable", f"# archx: dialect=native, version=1\nfn main():\n    print({expr})\n"
        )
        ok_exe = work / f"repr-hardened{EXE_SUFFIX}"
        must_archx(
            archx,
            [str(src_ok), "--profile", "hardened", "-o", str(ok_exe)],
            env=env,
            what=f"hardened representable probe `{expr}` build",
        )
        result = run([str(ok_exe)], env=env)
        check(
            result.returncode == 0 and normalized_output(result.stdout) == f"{want}\n".encode(),
            f"hardened representable `{expr}` must print {want!r}, got exit {result.returncode}, stdout {safe(result.stdout)!r}",
        )

    # Wrapping opt-out remains explicit and recorded, even under the hardened profile.
    wrap_src = write_source(
        work,
        "wrapping",
        "# archx: dialect=native, version=1\nfn main():\n    print(wrapping_add(9223372036854775807, 1))\n",
    )
    wrap_exe = work / f"wrapping-hardened{EXE_SUFFIX}"
    must_archx(
        archx, [str(wrap_src), "--profile", "hardened", "-o", str(wrap_exe)], env=env, what="wrapping probe build"
    )
    wrap_run = run([str(wrap_exe)], env=env)
    check(
        wrap_run.returncode == 0 and wrap_run.stdout.strip() == b"-9223372036854775808",
        f"explicit wrapping_add must stay defined in hardened builds, got {safe(wrap_run.stdout)!r}",
    )
    wrap_ir = must_archx(
        archx,
        [str(wrap_src), "--profile", "hardened", "--emit-ir"],
        env=env,
        what="wrapping hardened IR",
    ).stdout.decode("utf-8", "replace")
    check('!"archx.wrapping", !"true"' in wrap_ir, "hardened wrapping opt-out lost archx.wrapping marker")
    return hardened


def parse_ar_members(data: bytes) -> list[bytes]:
    check(data.startswith(b"!<arch>\n"), "static library is not an ar archive")
    pos = 8
    members: list[bytes] = []
    while pos + 60 <= len(data):
        header = data[pos : pos + 60]
        size_text = header[48:58].decode("ascii", "replace").strip()
        try:
            size = int(size_text)
        except ValueError:
            break
        start = pos + 60
        end = start + size
        if end > len(data):
            break
        name = header[:16].decode("utf-8", "replace").strip()
        if name not in ("/", "/SYM64/", "//") and not name.startswith("__.SYMDEF"):
            members.append(data[start:end])
        pos = end + (end % 2)
    return members


def object_has_canary(obj: bytes) -> bool:
    return any(
        marker in obj
        for marker in (
            b"__stack_chk_fail",
            b"__stack_chk_guard",
            b"__security_cookie",
            b"__security_check_cookie",
        )
    )


def verify_stack_object(archx: Path, work: Path, target: str, env: dict[str, str]) -> None:
    """Compiles a staticlib with real stack buffers and proves the object carries the canary
    reference, endbr64/BTI instructions, and target-appropriate machine type."""
    arch, os_name = target_shape(target)
    src = write_source(work, "stacklib", STACK_PROBE)
    archive = work / f"stack-{target}.a"
    target_args = [f"--target={target}"] if target != host_target() else []
    must_archx(
        archx,
        [str(src), "--profile", "hardened", *target_args, "--crate-type=staticlib", "-o", str(archive)],
        env=env,
        what=f"hardened stack staticlib ({target})",
    )
    members = parse_ar_members(archive.read_bytes())
    check(members, f"staticlib for {target} has no members")
    objects = [m for m in members if not m.lstrip().startswith(b'{"') and not m[:4] == b"!<ar" and len(m) > 32]
    check(
        any(object_has_canary(obj) for obj in objects),
        f"hardened object for {target} does not reference the stack canary (sspstrong ineffective)",
    )
    if arch == "x86_64":
        check(
            any(ENDBR64 in obj for obj in objects),
            f"hardened x86_64 object for {target} contains no endbr64 (CET ineffective)",
        )
    if arch == "aarch64" and os_name == "linux":
        check(
            any(BTI_C in obj or PACIASP in obj for obj in objects),
            f"hardened aarch64-linux object for {target} contains no bti/paciasp instruction",
        )


def parse_elf_info(data: bytes) -> dict:
    check(data[:4] == b"\x7fELF" and data[4] == 2, "not a 64-bit ELF file")
    endian = "<" if data[5] == 1 else ">"
    e_type = struct.unpack_from(endian + "H", data, 16)[0]
    machine = struct.unpack_from(endian + "H", data, 18)[0]
    phoff = struct.unpack_from(endian + "Q", data, 32)[0]
    phentsize = struct.unpack_from(endian + "H", data, 54)[0]
    phnum = struct.unpack_from(endian + "H", data, 56)[0]
    relro = False
    nx_stack = False
    dynamic_off = dynamic_size = None
    for i in range(phnum):
        off = phoff + i * phentsize
        p_type, p_flags = struct.unpack_from(endian + "II", data, off)
        p_offset = struct.unpack_from(endian + "Q", data, off + 8)[0]
        p_filesz = struct.unpack_from(endian + "Q", data, off + 32)[0]
        if p_type == 0x6474E552:  # PT_GNU_RELRO
            relro = True
        if p_type == 0x6474E551:  # PT_GNU_STACK
            nx_stack = (p_flags & 0x1) == 0
        if p_type == 2:  # PT_DYNAMIC
            dynamic_off = p_offset
            dynamic_size = p_filesz
    bind_now = False
    if dynamic_off is not None and dynamic_size is not None:
        pos = dynamic_off
        end = dynamic_off + dynamic_size
        while pos + 16 <= end:
            tag, val = struct.unpack_from(endian + "qQ", data, pos)
            pos += 16
            if tag == 0:
                break
            if tag == 30 and (val & 0x8):  # DT_FLAGS & DF_BIND_NOW
                bind_now = True
            if tag == 24:  # DT_BIND_NOW
                bind_now = True
            if tag == 0x6FFFFFFB and (val & 0x1):  # DT_FLAGS_1 & DF_1_NOW
                bind_now = True
    return {
        "type": e_type,
        "machine": machine,
        "relro": relro,
        "nx_stack": nx_stack,
        "bind_now": bind_now,
        "pie": e_type == 3,
    }


def parse_pe_info(data: bytes) -> dict:
    check(data[:2] == b"MZ", "not a PE file")
    pe = struct.unpack_from("<I", data, 0x3C)[0]
    check(data[pe : pe + 4] == b"PE\0\0", "bad PE signature")
    machine = struct.unpack_from("<H", data, pe + 4)[0]
    opt = pe + 24
    dllchar = struct.unpack_from("<H", data, opt + 70)[0]
    return {
        "machine": machine,
        "dynamic_base": bool(dllchar & 0x40),
        "high_entropy_va": bool(dllchar & 0x20),
        "nx_compat": bool(dllchar & 0x100),
    }


def parse_macho_info(data: bytes) -> dict:
    magic = struct.unpack_from("<I", data, 0)[0]
    check(magic == 0xFEEDFACF, "not a 64-bit Mach-O file")
    cputype = struct.unpack_from("<I", data, 4)[0]
    filetype = struct.unpack_from("<I", data, 12)[0]
    flags = struct.unpack_from("<I", data, 24)[0]
    return {"cputype": cputype, "filetype": filetype, "pie": bool(flags & 0x200000)}


def verify_executable(work: Path, target: str, exe: Path) -> None:
    data = exe.read_bytes()
    arch, os_name = target_shape(target)
    if os_name == "linux":
        info = parse_elf_info(data)
        check(info["pie"], f"{target}: hardened executable is not PIE (ELF type {info['type']})")
        check(info["relro"], f"{target}: hardened ELF lacks PT_GNU_RELRO")
        check(info["nx_stack"], f"{target}: hardened ELF has executable stack")
        check(info["bind_now"], f"{target}: hardened ELF lacks BIND_NOW")
        want_machine = 62 if arch == "x86_64" else 183
        check(info["machine"] == want_machine, f"{target}: wrong ELF machine {info['machine']}")
        if arch == "x86_64":
            check(ENDBR64 in data, f"{target}: hardened ELF has no endbr64 instruction (CET absent)")
        if arch == "aarch64":
            check(
                BTI_C in data or PACIASP in data,
                f"{target}: hardened ELF has no bti/paciasp instruction (branch protection absent)",
            )
        check(b"__stack_chk_fail" in data, f"{target}: hardened ELF has no stack canary symbol/reference")
    elif os_name == "windows":
        # Windows MinGW/zig may fold the canary implementation into the CRT without leaving the
        # symbol name in the final PE; the staticlib object check proves sspstrong fired.
        info = parse_pe_info(data)
        check(info["machine"] == 0x8664, f"{target}: wrong PE machine {info['machine']:#x}")
        check(info["dynamic_base"], f"{target}: PE lacks DYNAMIC_BASE (ASLR)")
        check(info["high_entropy_va"], f"{target}: PE lacks HIGH_ENTROPY_VA")
        check(info["nx_compat"], f"{target}: PE lacks NX_COMPAT")
        check(ENDBR64 in data, f"{target}: hardened PE has no endbr64 instruction (CET absent)")
    else:
        info = parse_macho_info(data)
        check(info["cputype"] == 0x0100000C, f"{target}: wrong Mach-O cputype {info['cputype']:#x}")
        check(info["pie"], f"{target}: hardened Mach-O lacks MH_PIE")
        if arch == "aarch64":
            # Branch protection is Linux-only; stack protector must still be visible as a symbol.
            check(b"__stack_chk_fail" in data, f"{target}: hardened Mach-O lacks stack canary reference")


def verify_artifact_host(archx: Path, work: Path, env: dict[str, str]) -> None:
    target = host_target()
    exe = work / f"flags-hardened{EXE_SUFFIX}"
    if not exe.is_file():
        exe = verify_host_runtime(archx, work, env)
    verify_executable(work, target, exe)
    verify_stack_object(archx, work, target, env)


def verify_profile_diagnostics(archx: Path, work: Path, env: dict[str, str]) -> None:
    src = write_source(work, "flags", FLAGS_PROBE)
    result = run_archx(archx, [str(src), "--profile", "bogus", "--emit-ir"], env=env)
    check(result.returncode != 0, "unknown profile `bogus` must fail")
    text = safe(result.stderr)
    check("unknown profile" in text and "hardened" in text, f"unexpected unknown-profile diagnostic: {text}")
    for name in ("pgo", "bolt"):
        result = run_archx(archx, [str(src), "--profile", name, "-o", str(work / "never.exe")], env=env)
        check(result.returncode != 0, f"single-file `--profile {name}` must be rejected clearly")
        text = safe(result.stderr)
        check(
            name in text and "archx build --profile" in text,
            f"single-file `--profile {name}` diagnostic is not actionable: {text}",
        )

    if os.name == "nt":
        print("  note: fake-clang flag-rejection test is POSIX-only (skipped on Windows)")
    else:
        fake = work / "fake-clang.sh"
        fake.write_text(
            "#!/bin/sh\necho \"error: unknown argument '-fstack-protector-strong'\" >&2\nexit 1\n",
            encoding="utf-8",
            newline="\n",
        )
        fake.chmod(fake.stat().st_mode | stat.S_IEXEC)
        fail_env = dict(env)
        fail_env["ARCHX_CC"] = str(fake)
        result = run_archx(
            archx,
            [str(src), "--profile", "hardened", "-o", str(work / f"should-not-exist{EXE_SUFFIX}")],
            env=fail_env,
        )
        check(result.returncode != 0, "hardened build with a rejecting clang must fail, not silently succeed")
        check(not (work / f"should-not-exist{EXE_SUFFIX}").exists(), "failed hardened build left an executable behind")
        text = safe(result.stderr)
        check(
            "hardened" in text
            and "-fstack-protector-strong" in text
            and host_target() in text
            and "--profile release" in text
            and "unknown argument" in text,
            f"hardened failure diagnostic is missing profile/target/fallback context: {text}",
        )

    missing_env = dict(env)
    missing_env["ARCHX_CC"] = str(work / "definitely-missing-clang")
    missing = run_archx(
        archx,
        [str(src), "--profile", "hardened", "-o", str(work / f"missing-clang{EXE_SUFFIX}")],
        env=missing_env,
    )
    check(missing.returncode != 0, "hardened build with a missing compiler must fail honestly")
    missing_text = safe(missing.stderr)
    check(
        "E0007" in missing_text and "hardened" in missing_text and "--profile release" in missing_text,
        f"missing-compiler diagnostic lacks hardened context: {missing_text}",
    )


def verify_project(archx: Path, work: Path, env: dict[str, str]) -> None:
    project = work / "project"
    (project / "src").mkdir(parents=True)
    (project / "tests").mkdir()
    (project / "archx.toml").write_text(
        '[package]\nname = "hdproj"\ntargets = ["src/main.archx.lang"]\n', encoding="utf-8"
    )
    (project / "src" / "main.archx.lang").write_text(
        "# archx: dialect=native, version=1\n"
        "pub fn twice(x: int) -> int:\n"
        "    return x * 2\n"
        "fn main():\n"
        "    print(twice(21), 'project-hardened')\n",
        encoding="utf-8",
    )
    (project / "tests" / "test_math.archx.lang").write_text(
        "# archx: dialect=native, version=1\n"
        "from main import twice\n"
        "print(twice(4))\n",
        encoding="utf-8",
    )
    # Tests import the project root; main.archx.lang lives in src/, which `archx test` adds as
    # an explicit module search root after the project root.
    must_archx(
        archx,
        ["build", "--manifest-path", str(project / "archx.toml"), "--profile", "hardened"],
        env=env,
        cwd=ROOT,
        what="project `archx build --profile hardened`",
    )
    target_exe = project / "target" / "hardened" / f"hdproj{EXE_SUFFIX}"
    check(target_exe.is_file(), f"hardened project binary missing at {target_exe}")
    result = run([str(target_exe)], env=env)
    check(
        result.returncode == 0
        and normalized_output(result.stdout) == b"42 project-hardened\n",
        f"project binary output: {safe(result.stdout)!r} {safe(result.stderr)!r}",
    )
    test = must_archx(
        archx,
        ["test", "--manifest-path", str(project / "archx.toml"), "--profile", "hardened"],
        env=env,
        cwd=ROOT,
        what="project `archx test --profile hardened`",
    )
    check(b"1 passed" in test.stdout and b"0 failed" in test.stdout, f"hardened project tests failed:\n{safe(test.stdout)}")
    # Release/default project build must still use target/<name>/ and leave hardened artifacts alone.
    must_archx(
        archx,
        ["build", "--manifest-path", str(project / "archx.toml"), "--profile", "release"],
        env=env,
        cwd=ROOT,
        what="project `archx build --profile release`",
    )
    check((project / "target" / "release" / f"hdproj{EXE_SUFFIX}").is_file(), "release project binary missing")
    check(target_exe.is_file(), "hardened project binary vanished after release build (cache/profile mixup)")


def run_measured(
    exe: Path, *, env: dict[str, str], cwd: Path
) -> tuple[int, int]:
    """Returns (cpu_metric, wall_ns) for one program run.

    Wall clock on a shared/contended host is dominated by scheduling noise (the local Windows
    VM swung by >10% between identical binaries). The acceptance gate therefore compares the
    CPU cost of the two binaries: user+sys time via `resource` on POSIX, or per-process CPU cycles
    via `QueryProcessCycleTime` on Windows. Wall time is still reported for transparency.
    """
    if os.name == "nt":
        try:
            import ctypes

            kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
            kernel32.QueryProcessCycleTime.argtypes = [
                ctypes.c_void_p,
                ctypes.POINTER(ctypes.c_ulonglong),
            ]
            kernel32.QueryProcessCycleTime.restype = ctypes.c_int
            t0 = time.perf_counter_ns()
            proc = subprocess.Popen(
                [str(exe)],
                env=env,
                cwd=str(cwd),
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
            )
            handle = int(proc._handle)  # type: ignore[attr-defined]
            rc = proc.wait()
            t1 = time.perf_counter_ns()
            check(rc == 0, f"{exe.name} exited {rc}")
            cycles = ctypes.c_ulonglong()
            if kernel32.QueryProcessCycleTime(handle, ctypes.byref(cycles)) and cycles.value > 0:
                return cycles.value, t1 - t0
            return t1 - t0, t1 - t0
        except CheckFailure:
            raise
        except Exception:
            pass
    else:
        try:
            import resource

            before = resource.getrusage(resource.RUSAGE_CHILDREN)
            t0 = time.perf_counter_ns()
            result = run([str(exe)], env=env, cwd=cwd)
            t1 = time.perf_counter_ns()
            after = resource.getrusage(resource.RUSAGE_CHILDREN)
            check(result.returncode == 0, f"{exe.name} exited {result.returncode}")
            cpu_ns = int(
                ((after.ru_utime - before.ru_utime) + (after.ru_stime - before.ru_stime)) * 1e9
            )
            if cpu_ns > 0:
                return cpu_ns, t1 - t0
            return t1 - t0, t1 - t0
        except CheckFailure:
            raise
        except Exception:
            pass
    t0 = time.perf_counter_ns()
    result = run([str(exe)], env=env, cwd=cwd)
    t1 = time.perf_counter_ns()
    check(result.returncode == 0, f"{exe.name} exited {result.returncode}")
    return t1 - t0, t1 - t0


def verify_functional_and_bench(
    archx: Path, work: Path, env: dict[str, str], *, bench: bool
) -> None:
    functional_dir = work / "functional"
    functional_dir.mkdir(exist_ok=True)
    built: dict[str, tuple[Path, Path]] = {}
    for rel in FUNCTIONAL_SOURCES:
        source = ROOT / rel
        check(source.is_file(), f"benchmark/example source missing: {rel}")
        stem = rel.replace("/", "_").replace(".archx.lang", "")
        base = functional_dir / f"{stem}-release{EXE_SUFFIX}"
        hard = functional_dir / f"{stem}-hardened{EXE_SUFFIX}"
        must_archx(archx, [str(source), "--profile", "release", "-o", str(base)], env=env, what=f"release build {rel}")
        must_archx(archx, [str(source), "--profile", "hardened", "-o", str(hard)], env=env, what=f"hardened build {rel}")
        built[rel] = (base, hard)
        base_run = run([str(base)], env=env, cwd=ROOT)
        hard_run = run([str(hard)], env=env, cwd=ROOT)
        check(
            base_run.returncode == 0 and hard_run.returncode == 0,
            f"{rel}: run failed (release exit {base_run.returncode}, hardened exit {hard_run.returncode}): {safe(hard_run.stderr)}",
        )
        check(
            normalized_output(base_run.stdout) == normalized_output(hard_run.stdout),
            f"{rel}: hardened stdout differs from release\nrelease: {safe(base_run.stdout, 300)!r}\nhardened: {safe(hard_run.stdout, 300)!r}",
        )
    print(f"  functional output equality: {len(FUNCTIONAL_SOURCES)} examples/benchmarks identical")
    if not bench:
        return

    pairs = int(os.environ.get("HARDENED_BENCH_RUNS", "15"))
    confirm_pairs = int(os.environ.get("HARDENED_BENCH_CONFIRM_RUNS", str(max(pairs * 2, 31))))
    threshold = float(os.environ.get("HARDENED_BENCH_THRESHOLD_PCT", "3.0"))
    cases = [rel for rel in BENCH_SOURCES if rel]

    def time_pairs(
        base: Path, hard: Path, count: int
    ) -> tuple[int, int, int, int]:
        best_metric_base = best_metric_hard = 1 << 62
        best_wall_base = best_wall_hard = 1 << 62
        for i in range(count):
            order = (base, hard) if i % 2 == 0 else (hard, base)
            for binary in order:
                metric, wall = run_measured(binary, env=env, cwd=ROOT)
                if binary is base:
                    best_metric_base = min(best_metric_base, metric)
                    best_wall_base = min(best_wall_base, wall)
                else:
                    best_metric_hard = min(best_metric_hard, metric)
                    best_wall_hard = min(best_wall_hard, wall)
        return best_metric_base, best_wall_base, best_metric_hard, best_wall_hard

    metric_label = "CPU cycles (M)" if os.name == "nt" else "CPU ms"
    metric_divisor = 1e6
    print(
        f"  slowdown gate: best-of interleaved pairs ({pairs}, confirm {confirm_pairs}), "
        f"threshold <{threshold:.1f}% on {metric_label} (wall shown for transparency)"
    )
    print(
        f"  {'program':<54} {'rel wall ms':>10} {'hard wall ms':>11} {'rel CPU':>9} "
        f"{'hard CPU':>9} {'CPU delta':>8}  verdict"
    )
    failures: list[str] = []
    max_delta = -1e9
    for rel in cases:
        base, hard = built[rel]
        # Warm caches / page-in allocator state once.
        run_measured(base, env=env, cwd=ROOT)
        run_measured(hard, env=env, cwd=ROOT)
        b_metric, b_wall, h_metric, h_wall = time_pairs(base, hard, pairs)
        delta = (h_metric - b_metric) * 100.0 / max(b_metric, 1)
        confirmed = True
        confirm_note = ""
        if delta > threshold:
            b2, bw2, h2, hw2 = time_pairs(base, hard, confirm_pairs)
            delta2 = (h2 - b2) * 100.0 / max(b2, 1)
            confirmed = delta2 > threshold
            b_metric, b_wall, h_metric, h_wall = b2, bw2, h2, hw2
            delta = delta2
            confirm_note = f" (confirmed on {confirm_pairs} pairs)"
        max_delta = max(max_delta, delta)
        verdict = "ok"
        if delta > threshold:
            verdict = f"FAIL >{threshold:.1f}%{confirm_note}"
            failures.append(
                f"{rel}: hardened {delta:.2f}% slower CPU (release {b_metric/metric_divisor:.2f}, "
                f"hardened {h_metric/metric_divisor:.2f}; wall {b_wall/1e6:.2f}->{h_wall/1e6:.2f} ms)"
            )
        print(
            f"  {rel:<54} {b_wall/1e6:>10.2f} {h_wall/1e6:>11.2f} "
            f"{b_metric/metric_divisor:>9.2f} {h_metric/metric_divisor:>9.2f} "
            f"{delta:>+7.2f}%  {verdict}"
        )
    print(f"  worst measured hardened CPU slowdown: {max_delta:+.2f}%")
    check(
        not failures,
        "hardened slowdown exceeded the 3% acceptance gate:\n  " + "\n  ".join(failures),
    )


def verify_cross(archx: Path, work: Path, env: dict[str, str]) -> None:
    print("  cross-target hardened builds (ARCHX_CC must provide all four target toolchains)")
    for target in TARGETS:
        verify_ir(archx, work, target, env)
        verify_stack_object(archx, work, target, env)
        src = write_source(work, "cross", FLAGS_PROBE)
        out = work / f"cross-{target}{'.exe' if target.endswith('windows') else ''}"
        args = [str(src), "--profile", "hardened", f"--target={target}", "-o", str(out)]
        result = run_archx(archx, args, env=env)
        check(
            result.returncode == 0,
            f"cross hardened build for {target} failed: {safe(result.stderr)}",
        )
        verify_executable(work, target, out)
        if target == host_target():
            run_result = run([str(out)], env=env)
            check(
                run_result.returncode == 0
                and normalized_output(run_result.stdout) == b"7 9 hardened works 5\n",
                f"host-target cross binary failed: exit {run_result.returncode}, stdout {safe(run_result.stdout)!r}",
            )
        print(f"  {target}: IR, object and executable hardening verified")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--archx", help="path to the archx compiler binary")
    parser.add_argument(
        "--mode",
        choices=["smoke", "local", "bench", "full", "cross", "all"],
        default="full",
        help="which verification stages to run (default: full)",
    )
    args = parser.parse_args()
    archx = find_archx(args.archx)
    env = dict(os.environ)
    target = host_target()
    print(f"== AX-097 hardened profile verification ({args.mode}) ==")
    print(f"archx:  {archx}")
    print(f"host:   {target}")
    print(f"clang:  {env.get('ARCHX_CC') or shutil.which('clang') or 'unset'}")
    try:
        with tempfile.TemporaryDirectory(prefix="archx-hardened-") as td:
            work = Path(td)
            if args.mode in ("smoke", "local", "bench", "full", "all"):
                print("  [IR] target-aware hardening attributes/module flags and proof invariants")
                verify_ir(archx, work, target, env)
                print("  [argv] ARCHX_TRACE=1 shows the hardening flags reaching clang")
                verify_trace_and_build(archx, work, target, env)
                print("  [runtime] hardened build runs and AX-002 integer overflow traps")
                verify_host_runtime(archx, work, env)
                verify_profile_diagnostics(archx, work, env)
            if args.mode in ("local", "full", "all"):
                print("  [artifact] stack-canary object + PIE/RELRO/CET/ASLR headers")
                verify_artifact_host(archx, work, env)
                print("  [project] `archx build/test --profile hardened`")
                verify_project(archx, work, env)
                if args.mode == "local":
                    print("  [suites] hardened examples/benchmarks output equality")
                    verify_functional_and_bench(archx, work, env, bench=False)
            if args.mode in ("bench", "full", "all"):
                print("  [suites+bench] hardened output equality and slowdown gate")
                verify_functional_and_bench(archx, work, env, bench=True)
            if args.mode in ("cross", "all"):
                verify_cross(archx, work, env)
    except CheckFailure as error:
        print(f"hardened_check: FAIL: {error}", file=sys.stderr)
        return 1
    print("hardened_check: OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
