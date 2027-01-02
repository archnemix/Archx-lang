#!/usr/bin/env python3
"""AX-098 sanitizer matrix harness (zero third-party dependencies).

Runs each sanitizer/hardening profile over the 11-target corpus used by the ASan+LSan gate,
checks that the profile actually instrumented the emitted IR/binary (not a silently ignored
flag), runs planted-finding probes for the bug detectors, and writes one log per profile to
`ci/logs/<profile>.log` (unless --log-dir overrides it).

Profiles and their clang flags come from the compiler itself (`archx sanitizer flags <name>`),
so the harness and the driver share one source of truth. Usage:

    python3 ci/sanitizers.py --archx target/release/archx \
        --profiles ubsan,msan,tsan,cfi,safe-stack

CI runs the x86_64 profiles in the main Linux job and `hwasan,shadow-call-stack` on the
AArch64 Linux job (see .github/workflows/ci.yml). On a host where a profile cannot work
(for example Windows zig-clang has no MSan/TSan/HWASan/SafeStack runtimes), the harness fails
unless `--allow-unsupported` is passed; with that flag it records an honest UNAVAILABLE log
instead of pretending the profile was clean.
"""

from __future__ import annotations

import argparse
import os
import platform
import re
import shlex
import shutil
import signal
import struct
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# The exact 11-target corpus of the ASan+LSan gate (AX-098 acceptance uses the same set).
TARGETS = [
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
]

ALL_PROFILES = [
    "ubsan",
    "msan",
    "tsan",
    "hwasan",
    "cfi",
    "safe-stack",
    "shadow-call-stack",
]

FINDING_PATTERNS = {
    "ubsan": re.compile(
        r"runtime error:|UndefinedBehaviorSanitizer|SUMMARY: UndefinedBehaviorSanitizer|"
        r"__archx_ubsan_|integer overflow|division by zero|shift exponent|float-cast-overflow",
        re.IGNORECASE,
    ),
    "msan": re.compile(
        r"MemorySanitizer|use-of-uninitialized-value|Uninitialized value|SUMMARY: MemorySanitizer",
        re.IGNORECASE,
    ),
    "tsan": re.compile(
        r"ThreadSanitizer|WARNING: ThreadSanitizer|data race|SUMMARY: ThreadSanitizer|"
        r"FATAL: ThreadSanitizer",
        re.IGNORECASE,
    ),
    "hwasan": re.compile(
        r"HWAddressSanitizer|HWASan|tag-mismatch|SUMMARY: HWAddressSanitizer",
        re.IGNORECASE,
    ),
    "cfi": re.compile(
        r"control flow integrity|runtime error:|UndefinedBehaviorSanitizer|ubsantrap",
        re.IGNORECASE,
    ),
    "safe-stack": re.compile(r"stack smashing|safestack|AddressSanitizer|runtime error:", re.IGNORECASE),
    "shadow-call-stack": re.compile(r"runtime error:|Sanitizer|stack smashing", re.IGNORECASE),
}

BINARY_MARKERS = {
    "msan": [b"__msan_"],
    "tsan": [b"__tsan_"],
    "hwasan": [b"__hwasan_"],
    "safe-stack": [b"safestack", b"__safestack"],
    "cfi": [b"__typeid_", b"__cfi_", b"archx.fn."],
}


def host_token() -> str:
    machine = platform.machine().lower()
    if machine in ("amd64", "x86_64", "x64"):
        arch = "x86_64"
    elif machine in ("arm64", "aarch64"):
        arch = "aarch64"
    else:
        arch = machine
    system = platform.system().lower()
    os_name = {"darwin": "macos"}.get(system, system)
    return f"{arch}-{os_name}"


def target_supported(token: str, host: str) -> bool:
    if token == "any":
        return True
    host_arch, _, host_os = host.partition("-")
    token_parts = token.split("-")
    if len(token_parts) == 1:
        return token_parts[0] == host_os
    if len(token_parts) == 2:
        return token_parts[0] == host_arch and token_parts[1] == host_os
    return token == host


class Profile:
    def __init__(self, fields: dict[str, object], env: list[tuple[str, str]]):
        self.name = str(fields["profile"])
        self.log_name = str(fields.get("log", f"{self.name.replace('-', '_')}.log"))
        self.description = str(fields.get("description", ""))
        self.opt = str(fields.get("opt", "-O1"))
        self.target = str(fields.get("target", "any"))
        self.compile_flags = list(fields.get("compile", []))
        self.link_flags = list(fields.get("link", []))
        self.env = env
        self.requires_lto = bool(fields.get("requires_lto", False))
        self.requires_harness_runtime = bool(fields.get("requires_harness_runtime", False))


class Log:
    """Collects one profile's log and echoes it to stdout."""

    def __init__(self, path: Path):
        self.path = path
        self.lines: list[str] = []

    def __call__(self, text: str = "") -> None:
        self.lines.append(text)
        print(text, flush=True)

    def write(self) -> None:
        self.path.parent.mkdir(parents=True, exist_ok=True)
        with open(self.path, "w", encoding="utf-8", newline="\n") as handle:
            handle.write("\n".join(self.lines) + "\n")


def run(cmd: list[str], *, cwd: Path | None = None, env: dict[str, str] | None = None,
        timeout: int = 300) -> subprocess.CompletedProcess:
    return subprocess.run(
        cmd,
        cwd=str(cwd) if cwd else None,
        env=env,
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
        timeout=timeout,
    )


def run_bytes(cmd: list[str], *, cwd: Path | None = None, env: dict[str, str] | None = None,
              timeout: int = 300) -> subprocess.CompletedProcess:
    return subprocess.run(
        cmd,
        cwd=str(cwd) if cwd else None,
        env=env,
        capture_output=True,
        timeout=timeout,
    )


def tail(text: str, limit: int = 2400) -> str:
    text = text.strip()
    if len(text) <= limit:
        return text
    return "..." + text[-limit:]


def archx_spec(archx: Path, name: str) -> Profile:
    result = run([str(archx), "sanitizer", "flags", name], cwd=ROOT, timeout=60)
    if result.returncode != 0:
        raise RuntimeError(
            f"archx sanitizer flags {name} failed (exit {result.returncode}): {tail(result.stderr)}"
        )
    fields: dict[str, object] = {}
    env: list[tuple[str, str]] = []
    for line in result.stdout.splitlines():
        if ":" not in line:
            continue
        key, value = line.split(":", 1)
        key = key.strip()
        value = value.strip()
        if key == "compile":
            fields[key] = shlex.split(value) if value else []
        elif key == "link":
            fields[key] = shlex.split(value) if value else []
        elif key == "env":
            if "=" in value:
                k, v = value.split("=", 1)
                env.append((k, v))
        elif key == "requires_lto":
            fields[key] = value.lower() == "true"
        elif key == "requires_harness_runtime":
            fields[key] = value.lower() == "true"
        else:
            fields[key] = value
    return Profile(fields, env)


def find_cc() -> str:
    for key in ("ARCHX_CC", "CC"):
        value = os.environ.get(key)
        if value:
            return value
    return "clang"


def profile_env(profile: Profile) -> dict[str, str]:
    env = dict(os.environ)
    for key, value in profile.env:
        env[key] = value
    return env


def compile_ir(cc: str, profile: Profile, ll: Path, exe: Path, cwd: Path) -> subprocess.CompletedProcess:
    flags = [profile.opt, "-Wno-override-module", *profile.compile_flags, *profile.link_flags]
    if profile.requires_lto:
        flags = [profile.opt, "-Wno-override-module", "-flto", "-fuse-ld=lld",
                 *profile.compile_flags, *profile.link_flags]
    cmd = [cc, *flags, str(ll)]
    if os.name != "nt":
        cmd.append("-lm")
    cmd.extend(["-o", str(exe)])
    return run(cmd, cwd=cwd, timeout=240)


def elf_undefined_symbols(path: Path) -> list[str]:
    """Minimal ELF64 little-endian reader for an ET_REL object's undefined global symbols.

    Used by the ShadowCallStack harness to generate x18-preserving `--wrap` stubs for every
    libc/compiler-rt symbol the Archx object calls. No binutils dependency.
    """
    data = path.read_bytes()
    if len(data) < 64 or data[:4] != b"\x7fELF" or data[4] != 2 or data[5] != 1:
        raise RuntimeError(f"{path}: not an ELF64 little-endian object")
    e_shoff = struct.unpack_from("<Q", data, 0x28)[0]
    e_shentsize, e_shnum, _e_shstrndx = struct.unpack_from("<HHH", data, 0x3A)
    if e_shentsize < 64 or e_shoff == 0 or e_shnum == 0:
        raise RuntimeError(f"{path}: missing section headers")

    def section(index: int) -> tuple[int, int, int, int, int, int]:
        off = e_shoff + index * e_shentsize
        sh_name, sh_type, _flags, _addr, sh_offset, sh_size, sh_link = struct.unpack_from(
            "<IIQQQQI", data, off
        )
        return sh_name, sh_type, sh_offset, sh_size, sh_link, struct.unpack_from("<Q", data, off + 56)[0]

    sections = [section(i) for i in range(e_shnum)]
    symbols: set[str] = set()
    for _name, sh_type, sh_offset, sh_size, sh_link, sh_entsize in sections:
        if sh_type != 2:  # SHT_SYMTAB
            continue
        if not (0 <= sh_link < len(sections)):
            continue
        str_off = sections[sh_link][2]
        str_size = sections[sh_link][3]
        strtab = data[str_off:str_off + str_size]
        entsize = sh_entsize if sh_entsize >= 24 else 24
        for off in range(sh_offset, sh_offset + sh_size, entsize):
            if off + 24 > len(data):
                break
            st_name, st_info, _st_other, st_shndx, _st_value, _st_size = struct.unpack_from(
                "<IBBHQQ", data, off
            )
            if st_shndx != 0 or st_name == 0 or st_name >= len(strtab):
                continue
            binding = st_info >> 4
            if binding != 1:  # STB_GLOBAL only (skip local / weak undefined)
                continue
            end = strtab.find(b"\0", st_name)
            if end < 0:
                end = len(strtab)
            name = strtab[st_name:end].decode("ascii", "replace")
            if not name or name.startswith("__real_") or name.startswith("__wrap_"):
                continue
            if name == "_GLOBAL_OFFSET_TABLE_":
                continue
            symbols.add(name)
    return sorted(symbols)


def scs_wrappers_assembly(symbols: list[str]) -> tuple[str, list[str]]:
    lines = ["\t.text"]
    generated: list[str] = []
    for index, symbol in enumerate(symbols):
        if not re.fullmatch(r"[A-Za-z_][A-Za-z0-9_.]*", symbol):
            continue
        generated.append(symbol)
        x18 = f".Lsaved_x18_{index}"
        x30 = f".Lsaved_x30_{index}"
        lines.extend([
            "\t.p2align 2",
            f"\t.globl __wrap_{symbol}",
            f"\t.type __wrap_{symbol}, %function",
            f"__wrap_{symbol}:",
            f"\tadrp x16, {x18}",
            f"\tstr x18, [x16, :lo12:{x18}]",
            f"\tadrp x16, {x30}",
            f"\tstr x30, [x16, :lo12:{x30}]",
            f"\tbl __real_{symbol}",
            f"\tadrp x16, {x30}",
            f"\tldr x30, [x16, :lo12:{x30}]",
            f"\tadrp x16, {x18}",
            f"\tldr x18, [x16, :lo12:{x18}]",
            "\tret",
            f"\t.size __wrap_{symbol}, .-__wrap_{symbol}",
        ])
    lines.append("\t.bss")
    for index, _symbol in enumerate(generated):
        lines.extend([
            "\t.p2align 3",
            f".Lsaved_x18_{index}:\t.zero 8",
            f".Lsaved_x30_{index}:\t.zero 8",
        ])
    lines.append('\t.section .note.GNU-stack,"",@progbits')
    return "\n".join(lines) + "\n", generated


def build_scs(cc: str, profile: Profile, ll: Path, work: Path, exe: Path,
              log: Log) -> tuple[bool, int, str]:
    """Compiles IR with ShadowCallStack, verifies x18 instrumentation, links the CI runtime.

    Compiler-rt has no ShadowCallStack runtime and Linux AArch64 does not reserve x18, so the
    harness supplies:
      * `ci/scs_runtime.c`: initializes x18 to a static shadow stack before calling the
        instrumented `main` (linked with `-Wl,--wrap=main`);
      * generated `__wrap_<libc symbol>` stubs: save x18 and x30 before calling the real libc
        symbol and restore them afterwards, so glibc may freely clobber x18 while the shadow
        stack pointer survives across libc calls.
    Returns (ok, x18_instruction_count, message).
    """
    asm = work / f"{ll.stem}.s"
    obj = work / f"{ll.stem}.o"
    wrappers_s = work / f"{ll.stem}.wrappers.s"
    wrappers_o = work / f"{ll.stem}.wrappers.o"
    runtime_o = work / "scs_runtime.o"
    runtime_c = ROOT / "ci" / "scs_runtime.c"

    compile_asm = run([
        cc, profile.opt, "-fPIE", "-Wno-override-module",
        *profile.compile_flags, "-S", str(ll), "-o", str(asm),
    ], cwd=work, timeout=180)
    if compile_asm.returncode != 0:
        return False, 0, f"SCS compile -S failed:\n{tail(compile_asm.stderr)}"
    text = asm.read_text(encoding="utf-8", errors="replace")
    x18_count = len(re.findall(r"str\s+x30,\s*\[x18", text)) + len(
        re.findall(r"ldr\s+x30,\s*\[x18", text)
    )
    if x18_count == 0:
        return False, 0, (
            "ShadowCallStack instrumentation missing: no `str/ldr x30, [x18` instructions in "
            "the assembly (Archx IR `shadowcallstack` attribute/pass was a no-op)"
        )

    assemble = run([cc, "-fPIE", "-c", str(asm), "-o", str(obj)], cwd=work, timeout=120)
    if assemble.returncode != 0:
        return False, x18_count, f"SCS assemble failed:\n{tail(assemble.stderr)}"

    try:
        symbols = elf_undefined_symbols(obj)
    except Exception as error:  # noqa: BLE001 - surfaced as a build failure
        return False, x18_count, f"SCS ELF symbol scan failed: {error}"

    wrapper_text, wrapped = scs_wrappers_assembly(symbols)
    wrappers_s.write_text(wrapper_text, encoding="utf-8", newline="\n")
    assemble_wrap = run([cc, "-c", str(wrappers_s), "-o", str(wrappers_o)], cwd=work, timeout=120)
    if assemble_wrap.returncode != 0:
        return False, x18_count, f"SCS wrapper stub assembly failed:\n{tail(assemble_wrap.stderr)}"

    if not runtime_c.is_file():
        return False, x18_count, f"missing SCS runtime source: {runtime_c}"
    compile_runtime = run([
        cc, profile.opt, "-fPIE", "-ffixed-x18", "-c", str(runtime_c), "-o", str(runtime_o),
    ], cwd=work, timeout=120)
    if compile_runtime.returncode != 0:
        return False, x18_count, f"SCS runtime compile failed:\n{tail(compile_runtime.stderr)}"

    link_cmd = [
        cc, profile.opt, "-fPIE", "-pie", "-fuse-ld=lld",
        *profile.link_flags,
        "-Wl,--wrap=main",
    ]
    link_cmd.extend(f"-Wl,--wrap={symbol}" for symbol in wrapped)
    link_cmd.extend([str(obj), str(runtime_o), str(wrappers_o), "-lm", "-o", str(exe)])
    link = run(link_cmd, cwd=work, timeout=180)
    if link.returncode != 0:
        return False, x18_count, (
            "SCS link failed (wrapped "
            f"{len(wrapped)} libc/compiler-rt symbols):\n{tail(link.stderr)}"
        )
    log(f"   SCS: {x18_count} x18 save/restore instructions; wrapped {len(wrapped)} external symbols")
    return True, x18_count, ""


def verify_ir(profile: Profile, ir: bytes) -> tuple[bool, str, dict[str, int]]:
    text = ir.decode("utf-8", "replace")
    stats: dict[str, int] = {}
    if profile.name == "ubsan":
        calls = len(re.findall(r"call void @__archx_ubsan_", text))
        helpers = len(re.findall(r"define private void @__archx_ubsan_", text))
        stats = {"checks": calls, "helpers": helpers}
        if calls == 0:
            return False, "UBSan IR has no __archx_ubsan_* check calls (pass did not instrument)", stats
        return True, f"IR: {calls} UBSan check calls, {helpers} helper definitions", stats
    if profile.name == "cfi":
        type_tests = len(re.findall(r"call i1 @llvm\.type\.test\(", text))
        type_meta = len(re.findall(r"!type !\d+", text))
        has_flag = "CFI Canonical Jump Tables" in text
        stats = {"type_tests": type_tests, "type_metadata": type_meta}
        if not has_flag:
            return False, "CFI IR is missing the CFI Canonical Jump Tables module flag", stats
        needs_test = ("call fastcc void %df(" in text) or ("__archx_fnv_thunk_" in text) or (
            "__archx_fnv_any_" in text
        )
        if needs_test and type_tests == 0:
            return False, "CFI IR calls function values but has no llvm.type.test check", stats
        has_indirect_defs = bool(
            re.search(r"define .*@__archx_fnv_(?:thunk|any|drop)_", text)
        )
        if has_indirect_defs and type_meta == 0:
            return False, "CFI IR defines indirect-call targets but has no !type metadata", stats
        return True, f"IR: {type_tests} llvm.type.test calls, {type_meta} !type attachments", stats
    if profile.name == "safe-stack":
        has_attr = re.search(r"attributes #\d+ = \{ safestack \}", text) is not None
        defines = len(re.findall(r"^define ", text, re.MULTILINE))
        marked = len(re.findall(r"^define .*#\d+ \{", text, re.MULTILINE))
        stats = {"defines": defines, "marked": marked}
        if not has_attr or marked == 0:
            return False, "SafeStack IR is missing `safestack` function attributes", stats
        if marked != defines:
            return False, f"SafeStack IR marked {marked}/{defines} function definitions", stats
        return True, f"IR: `safestack` attribute on {marked}/{defines} definitions", stats
    if profile.name == "shadow-call-stack":
        has_attr = re.search(r"attributes #\d+ = \{ shadowcallstack \}", text) is not None
        defines = len(re.findall(r"^define ", text, re.MULTILINE))
        marked = len(re.findall(r"^define .*#\d+ \{", text, re.MULTILINE))
        stats = {"defines": defines, "marked": marked}
        if not has_attr or marked == 0:
            return False, "ShadowCallStack IR is missing `shadowcallstack` function attributes", stats
        if marked != defines:
            return False, f"ShadowCallStack IR marked {marked}/{defines} function definitions", stats
        return True, f"IR: `shadowcallstack` attribute on {marked}/{defines} definitions", stats
    return True, "", {}


def verify_binary(profile: Profile, exe: Path, ir_stats: dict[str, int]) -> tuple[bool, str, int]:
    data = exe.read_bytes()
    markers = BINARY_MARKERS.get(profile.name)
    if markers:
        present = any(marker in data for marker in markers)
        count = sum(data.count(marker) for marker in markers)
        if profile.name == "cfi":
            # Targets without indirect calls legitimately have no type id globals, and LTO may
            # constant-fold a type test away. The CFI self-test proves lowering/trapping.
            if ir_stats.get("type_tests", 0) > 0 and present:
                return True, f"binary CFI marker present ({count} matches)", count
            return True, "binary CFI marker absent (folded/no indirect call; self-test verifies)", count
        if profile.name == "safe-stack":
            # The safestack runtime is only pulled from the archive when some function actually
            # uses the unsafe stack; targets whose stack objects are all statically safe legitimately
            # have no runtime symbol. The planted unsafe-alloca self-test + IR attributes cover it.
            if present:
                return True, f"binary safestack marker present ({count} matches)", count
            return True, "binary safestack runtime absent (no unsafe-stack frame in this target)", count
        if not present:
            return False, f"no expected runtime/instrumentation marker in binary ({markers!r})", 0
        return True, f"binary marker present ({count} matches)", count
    return True, "", 0


def signal_name(code: int) -> str:
    try:
        return signal.Signals(-code).name
    except ValueError:
        return f"signal {-code}"


def diagnose_signal(exe: Path, env: dict[str, str], work: Path, log: Log) -> None:
    """Records where a sanitized binary died (faulting PC, symbol, disassembly) via gdb.

    Without this, a signal death (e.g. SIGILL) leaves no in-repo evidence of the faulting
    instruction. Requires `gdb` on PATH (installed by the AArch64 CI job); if absent the log says so.
    """
    gdb = shutil.which("gdb")
    if gdb is None:
        log("   diagnosis: gdb not on PATH; faulting PC not captured (install gdb)")
        return
    cmds_file = work / "gdb-diagnose.cmd"
    cmds_file.write_text(
        "set pagination off\n"
        "set confirm off\n"
        "run\n"
        "info registers pc\n"
        "info symbol $pc\n"
        "x/12i $pc-24\n"
        "bt 8\n"
        "kill\n",
        encoding="utf-8",
    )
    try:
        result = run([gdb, "-batch", "-x", str(cmds_file), str(exe)], cwd=work, env=env, timeout=180)
    except subprocess.TimeoutExpired:
        log("   diagnosis: gdb timed out")
        return
    keep = [
        line for line in (result.stdout + "\n" + result.stderr).splitlines()
        if line.strip() and not line.startswith("[Thread")
    ]
    log("   diagnosis (gdb):")
    for line in keep[-60:]:
        log(f"     {line}")


def run_target(profile: Profile, exe: Path, env: dict[str, str], timeout: int,
               log: Log) -> tuple[int | None, str, str, str]:
    """Runs the sanitized binary; retries TSan under `setarch -R` on high-entropy ASLR hosts."""
    try:
        result = run([str(exe)], cwd=ROOT, env=env, timeout=timeout)
    except subprocess.TimeoutExpired:
        return None, "", "", f"timed out after {timeout}s"

    combined = result.stdout + "\n" + result.stderr
    if profile.name == "tsan" and (
        "unexpected memory mapping" in combined or "can not mmap the shadow memory" in combined
    ):
        setarch = shutil.which("setarch")
        if setarch:
            arch = platform.machine()
            log(f"   TSan ASLR mapping conflict; retrying with `setarch {arch} -R`")
            try:
                retry = run([setarch, arch, "-R", str(exe)], cwd=ROOT, env=env, timeout=timeout)
            except subprocess.TimeoutExpired:
                return None, "", "", f"timed out after {timeout}s (setarch retry)"
            return retry.returncode, retry.stdout, retry.stderr, "setarch -R retry"
    return result.returncode, result.stdout, result.stderr, ""


def finding_lines(profile: Profile, combined: str) -> list[str]:
    pattern = FINDING_PATTERNS.get(profile.name)
    if pattern is None:
        return []
    hits = []
    for line in combined.splitlines():
        if pattern.search(line):
            hits.append(line.strip())
            if len(hits) >= 8:
                break
    return hits


# ---------------------------------------------------------------------------
# Planted-finding / instrumentation self-tests
# ---------------------------------------------------------------------------

def compile_c_probe(cc: str, profile: Profile, source: str, work: Path, name: str,
                    extra_flags: list[str] | None = None) -> tuple[Path | None, str]:
    c_file = work / f"{name}.c"
    exe = work / f"{name}{'.exe' if os.name == 'nt' else ''}"
    c_file.write_text(source, encoding="utf-8")
    flags = [profile.opt, *profile.compile_flags, *profile.link_flags, *(extra_flags or [])]
    result = run([cc, *flags, str(c_file), "-o", str(exe)], cwd=work, timeout=120)
    if result.returncode != 0:
        return None, f"planted probe build failed:\n{tail(result.stderr)}"
    return exe, ""


def selftest_ubsan(archx: Path, cc: str, profile: Profile, work: Path, log: Log) -> tuple[bool, str]:
    """Plants a division-by-zero call in real UBSan-instrumented Archx IR and expects a report."""
    source = (
        "# archx: dialect=native, version=1\n"
        "fn quotient(a: int, b: int) -> int:\n"
        "    return a // b\n"
        "fn main():\n"
        "    total = 0\n"
        "    i = 1\n"
        "    while i < 4:\n"
        "        total = total + quotient(100 + i, i)\n"
        "        i = i + 1\n"
        "    print(total)\n"
    )
    src = work / "ubsan_probe.archx.lang"
    src.write_text(source, encoding="utf-8")
    emitted = run_bytes([str(archx), str(src), "--sanitizer", "ubsan", "--emit-ir"], cwd=ROOT, timeout=120)
    if emitted.returncode != 0:
        return False, f"emit-ir failed: {emitted.stderr.decode('utf-8', 'replace')[:400]}"
    text = emitted.stdout.decode("utf-8", "replace")
    match = re.search(r"call void @__archx_ubsan_sdiv_i64\(i64 [^,]+, i64 [^)]+\)", text)
    if not match:
        return False, "self-test could not find the expected sdiv check in emitted UBSan IR"
    planted = text[:match.start()] + "call void @__archx_ubsan_sdiv_i64(i64 1, i64 0)" + text[match.end():]
    ll = work / "ubsan_probe.ll"
    ll.write_text(planted, encoding="utf-8")
    exe = work / f"ubsan_probe{'.exe' if os.name == 'nt' else ''}"
    built = compile_ir(cc, profile, ll, exe, work)
    if built.returncode != 0:
        return False, f"planted IR build failed:\n{tail(built.stderr)}"
    result = run([str(exe)], cwd=ROOT, env=profile_env(profile), timeout=60)
    combined = result.stdout + "\n" + result.stderr
    if result.returncode == 0 or "runtime error: division by zero" not in combined:
        return False, (
            f"planted division-by-zero was not reported (exit {result.returncode}): {tail(combined)}"
        )
    return True, f"planted division-by-zero caught (exit {result.returncode})"


def selftest_detector(cc: str, profile: Profile, work: Path, log: Log) -> tuple[bool, str]:
    if profile.name == "msan":
        source = (
            "#include <stdlib.h>\n"
            "int main(void) { volatile int *p = (volatile int *)malloc(sizeof(int)); "
            "return *p ? 1 : 0; }\n"
        )
        expected = "MemorySanitizer"
    elif profile.name == "tsan":
        source = (
            "#include <pthread.h>\n"
            "#include <unistd.h>\n"
            "int shared;\n"
            "static void *worker(void *unused) { (void)unused; shared++; return 0; }\n"
            "int main(void) { pthread_t t; pthread_create(&t, 0, worker, 0); "
            # Keep the two accesses apart in time: TSan can miss exactly simultaneous
            # ones. A sleep adds no happens-before edge, so it is still a race.
            "usleep(100000); shared++; "
            "pthread_join(t, 0); return 0; }\n"
        )
        expected = "ThreadSanitizer"
    elif profile.name == "hwasan":
        source = (
            "#include <stdlib.h>\n"
            "int main(void) { char *p = (char *)malloc(8); free(p); "
            "return ((volatile char *)p)[1]; }\n"
        )
        expected = "HWAddressSanitizer"
    else:
        return True, ""

    extra = ["-pthread"] if profile.name == "tsan" else []
    exe, error = compile_c_probe(cc, profile, source, work, f"{profile.name}_probe", extra)
    if exe is None:
        return False, error
    code, stdout, stderr, note = run_target(profile, exe, profile_env(profile), 120, log)
    combined = stdout + "\n" + stderr
    if code == 0 or expected.lower() not in combined.lower():
        return False, (
            f"planted {profile.name} probe was not reported (exit {code}{', ' + note if note else ''}): "
            f"{tail(combined)}"
        )
    return True, f"planted {profile.name} finding caught (exit {code})"


def selftest_safestack(cc: str, profile: Profile, work: Path, log: Log) -> tuple[bool, str]:
    source = (
        "#include <stdint.h>\n"
        "volatile int idx;\n"
        "int escape(int value) { volatile char buf[64]; int i = idx; buf[i] = (char)value; "
        "return buf[i]; }\n"
        "int main(void) { return escape(3) & 0; }\n"
    )
    c_file = work / "safestack_probe.c"
    c_file.write_text(source, encoding="utf-8")
    asm = work / "safestack_probe.s"
    exe = work / f"safestack_probe{'.exe' if os.name == 'nt' else ''}"
    compiled_asm = run([
        cc, profile.opt, "-fno-omit-frame-pointer", "-fsanitize=safe-stack",
        "-S", str(c_file), "-o", str(asm),
    ], cwd=work, timeout=120)
    if compiled_asm.returncode != 0:
        return False, f"safe-stack probe -S failed:\n{tail(compiled_asm.stderr)}"
    text = asm.read_text(encoding="utf-8", errors="replace")
    if "__safestack" not in text and "safestack" not in text:
        return False, "SafeStack pass did not instrument the planted unsafe-alloca probe"
    flags = [profile.opt, *profile.compile_flags, *profile.link_flags]
    built = run([cc, *flags, str(c_file), "-o", str(exe)], cwd=work, timeout=120)
    if built.returncode != 0:
        return False, f"safe-stack probe build failed:\n{tail(built.stderr)}"
    result = run([str(exe)], cwd=ROOT, env=profile_env(profile), timeout=60)
    if result.returncode != 0:
        return False, f"safe-stack probe failed (exit {result.returncode}): {tail(result.stderr)}"
    return True, "SafeStack pass instrumented the planted escaping alloca and ran clean"


def selftest_cfi(cc: str, profile: Profile, work: Path, log: Log) -> tuple[bool, str]:
    """Verifies LowerTypeTests actually lowers our !type/llvm.type.test layout under LTO.

    Two probes: matching type-id exits 0; mismatched type-id traps (LLVM's cfi-icall trap).
    """
    template = """source_filename = "{name}.ll"
declare i1 @llvm.type.test(ptr, metadata)
declare void @llvm.ubsantrap(i8 immarg)
@g = global ptr @f
define hidden i32 @f(i32 %x) !type !1 {{
entry:
  %r = add i32 %x, 1
  ret i32 %r
}}
define hidden i32 @main() !type !2 {{
entry:
  %p = load ptr, ptr @g
  %ok = call i1 @llvm.type.test(ptr %p, metadata !"{want}")
  br i1 %ok, label %good, label %bad
bad:
  call void @llvm.ubsantrap(i8 2)
  unreachable
good:
  ret i32 0
}}
!llvm.module.flags = !{{!0}}
!0 = !{{i32 4, !"CFI Canonical Jump Tables", i32 1}}
!1 = !{{i64 0, !"archx.probe.a"}}
!2 = !{{i64 0, !"archx.probe.main"}}
"""
    for label, want, expect_clean in (("positive", "archx.probe.a", True), ("negative", "archx.probe.b", False)):
        ll = work / f"cfi_{label}.ll"
        ll.write_text(template.format(name=label, want=want), encoding="utf-8")
        exe = work / f"cfi_{label}{'.exe' if os.name == 'nt' else ''}"
        built = compile_ir(cc, profile, ll, exe, work)
        if built.returncode != 0:
            return False, f"CFI {label} probe build failed:\n{tail(built.stderr)}"
        result = run([str(exe)], cwd=ROOT, env=profile_env(profile), timeout=60)
        if expect_clean and result.returncode != 0:
            return False, (
                f"CFI positive probe trapped (exit {result.returncode}): "
                f"{tail(result.stderr)}"
            )
        if not expect_clean and result.returncode == 0:
            return False, "CFI negative probe did not trap: llvm.type.test was not lowered"
    return True, "CFI positive probe ran clean and mismatched-type probe trapped"


def run_selftest(archx: Path, cc: str, profile: Profile, work: Path, log: Log) -> tuple[bool, str]:
    if profile.name == "ubsan":
        return selftest_ubsan(archx, cc, profile, work, log)
    if profile.name in ("msan", "tsan", "hwasan"):
        return selftest_detector(cc, profile, work, log)
    if profile.name == "cfi":
        return selftest_cfi(cc, profile, work, log)
    if profile.name == "safe-stack":
        return selftest_safestack(cc, profile, work, log)
    if profile.name == "shadow-call-stack":
        return True, "ShadowCallStack instrumentation is verified per target via x18 assembly scan"
    return True, ""


def profile_work(profile: Profile, args: argparse.Namespace, host: str, log: Log) -> str:
    log(f"== AX-098 sanitizer profile: {profile.name} ==")
    log(f"host: {host}")
    log(f"archx: {args.archx}")
    log(f"description: {profile.description}")
    log(
        "flags: opt={} compile=[{}] link=[{}] env={}".format(
            profile.opt,
            " ".join(profile.compile_flags),
            " ".join(profile.link_flags),
            " ".join(f"{k}={v}" for k, v in profile.env) or "(none)",
        )
    )

    if not target_supported(profile.target, host):
        reason = (
            f"profile `{profile.name}` requires `{profile.target}`; this host is `{host}` "
            "(CI-gated on the matching Linux runner)"
        )
        if profile.name == "shadow-call-stack":
            reason += "; AArch64 Linux also needs ci/scs_runtime.c + x18-preserving libc wrappers"
        log(f"STATUS: UNAVAILABLE - {reason}")
        log(f"TARGETS RUN: 0 of {len(TARGETS)} (not run on this host)")
        return "unavailable"

    cc = find_cc()
    if shutil.which(cc) is None and not Path(cc).is_file():
        log(f"STATUS: FAIL - clang/cc not found (`{cc}`); set ARCHX_CC or CC")
        return "fail"
    work = Path(args.work_dir) / profile.name
    work.mkdir(parents=True, exist_ok=True)
    env = profile_env(profile)
    log(f"cc: {cc}")
    log(f"targets: {len(TARGETS)}; work: {work}")

    if profile.requires_harness_runtime and profile.name == "shadow-call-stack" and platform.machine().lower() not in (
        "aarch64",
        "arm64",
    ):
        log("STATUS: FAIL - ShadowCallStack harness requires an AArch64 host")
        return "fail"

    ok_self, message = run_selftest(Path(args.archx), cc, profile, work, log)
    log(f"SELFTEST: {'PASS' if ok_self else 'FAIL'} - {message}")
    if not ok_self:
        log("STATUS: FAIL - instrumentation self-test failed; refusing to report clean")
        log(f"TARGETS RUN: 0 of {len(TARGETS)}")
        return "fail"

    failures = 0
    run_count = 0
    total_checks = 0
    started = time.time()
    for target in TARGETS:
        name = Path(target).stem
        log(f"== {profile.name}: {target} ==")
        try:
            emitted = run_bytes(
                [str(args.archx), target, "--sanitizer", profile.name, "--emit-ir"],
                cwd=ROOT,
                timeout=180,
            )
        except subprocess.TimeoutExpired:
            log("FAIL: emit-ir timed out")
            failures += 1
            continue
        if emitted.returncode != 0:
            log(f"FAIL: emit-ir failed (exit {emitted.returncode})")
            log(tail(emitted.stderr.decode("utf-8", "replace")))
            failures += 1
            continue
        ll = work / f"{name}.ll"
        ll.write_bytes(emitted.stdout)
        ir_ok, ir_msg, ir_stats = verify_ir(profile, emitted.stdout)
        if not ir_ok:
            log(f"FAIL: {ir_msg}")
            failures += 1
            continue
        if ir_msg:
            log(f"   {ir_msg}")
        total_checks += ir_stats.get("checks", 0) + ir_stats.get("type_tests", 0)

        exe = work / f"{name}{'.exe' if os.name == 'nt' else ''}"
        try:
            if profile.name == "shadow-call-stack":
                built_ok, x18_count, build_msg = build_scs(cc, profile, ll, work, exe, log)
                if not built_ok:
                    log(f"FAIL: {build_msg}")
                    failures += 1
                    continue
                ir_stats["x18_instructions"] = x18_count
            else:
                built = compile_ir(cc, profile, ll, exe, work)
                if built.returncode != 0:
                    log(f"FAIL: clang build failed (exit {built.returncode})")
                    log(tail(built.stderr))
                    failures += 1
                    continue
        except subprocess.TimeoutExpired:
            log("FAIL: clang build timed out")
            failures += 1
            continue

        bin_ok, bin_msg, _marker_count = verify_binary(profile, exe, ir_stats)
        if not bin_ok:
            log(f"FAIL: {bin_msg}")
            failures += 1
            continue
        if bin_msg:
            log(f"   {bin_msg}")

        try:
            code, stdout, stderr, note = run_target(profile, exe, env, args.timeout, log)
        except Exception as error:  # noqa: BLE001
            log(f"FAIL: could not run binary: {error}")
            failures += 1
            continue
        run_count += 1
        if note:
            log(f"   note: {note}")
        combined = stdout + "\n" + stderr
        hits = finding_lines(profile, combined)
        detail_bits = []
        if ir_stats:
            detail_bits.append(" ".join(f"{k}={v}" for k, v in sorted(ir_stats.items())))
        if code is None:
            log(f"FAIL: {note}")
            failures += 1
            continue
        if hits:
            log(f"FAIL: sanitizer finding(s) (exit {code}):")
            for hit in hits:
                log(f"   {hit}")
            log(tail(combined))
            failures += 1
            continue
        if code != 0:
            log(f"FAIL: non-zero exit {code}" + (f" (killed by {signal_name(code)})" if code < 0 else ""))
            log(tail(combined))
            if code < 0:
                diagnose_signal(exe, env, work, log)
            failures += 1
            continue
        suffix = f" ({', '.join(detail_bits)})" if detail_bits else ""
        log(f"CLEAN: {target} (exit 0, 0 findings{suffix})")

    elapsed = time.time() - started
    if failures:
        log(f"STATUS: FAIL - {failures} target(s) failed; {run_count} of {len(TARGETS)} ran ({elapsed:.1f}s)")
        return "fail"
    if run_count != len(TARGETS):
        log(f"STATUS: FAIL - only {run_count} of {len(TARGETS)} targets ran")
        return "fail"
    if profile.name == "ubsan" and total_checks == 0:
        log("STATUS: FAIL - UBSan instrumentation was absent across the corpus")
        return "fail"
    log(f"SUMMARY: {profile.name}: 11/11 targets clean, 0 findings ({elapsed:.1f}s)")
    log("STATUS: CLEAN")
    return "clean"


def parse_profiles(raw: list[str]) -> list[str]:
    names: list[str] = []
    for item in raw:
        for piece in item.split(","):
            piece = piece.strip()
            if not piece:
                continue
            if piece == "all":
                names.extend(ALL_PROFILES)
            else:
                if piece not in ALL_PROFILES:
                    raise SystemExit(
                        f"unknown sanitizer profile `{piece}` (expected: {', '.join(ALL_PROFILES)} or all)"
                    )
                names.append(piece)
    # Preserve order, drop duplicates.
    seen = set()
    ordered = []
    for name in names:
        if name not in seen:
            seen.add(name)
            ordered.append(name)
    return ordered


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="AX-098 sanitizer matrix harness")
    parser.add_argument("--archx", default=str(ROOT / "target" / "release" / "archx"))
    parser.add_argument("--profiles", action="append", default=[],
                        help="comma-separated profiles or `all` (repeatable)")
    parser.add_argument("--log-dir", default=str(ROOT / "ci" / "logs"))
    parser.add_argument("--work-dir", default=None)
    parser.add_argument("--timeout", type=int, default=300, help="per-binary run timeout in seconds")
    parser.add_argument("--allow-unsupported", action="store_true",
                        help="record UNAVAILABLE logs instead of failing on profiles this host cannot run")
    parser.add_argument("--keep-work", action="store_true")
    parser.add_argument("--list-profiles", action="store_true")
    args = parser.parse_args(argv)

    if args.list_profiles:
        print(" ".join(ALL_PROFILES))
        return 0

    profiles = parse_profiles(args.profiles) if args.profiles else list(ALL_PROFILES)
    archx = Path(args.archx).resolve()
    if not archx.is_file():
        print(f"error: archx binary not found at {archx} (set --archx)", file=sys.stderr)
        return 2
    args.archx = str(archx)
    host = host_token()
    logs_dir = Path(args.log_dir)
    if not logs_dir.is_absolute():
        logs_dir = ROOT / logs_dir
    cleanup_work = False
    if args.work_dir:
        args.work_dir = str(Path(args.work_dir).resolve())
        Path(args.work_dir).mkdir(parents=True, exist_ok=True)
    else:
        args.work_dir = tempfile.mkdtemp(prefix="archx-sanitizers-")
        cleanup_work = True

    results: dict[str, str] = {}
    try:
        for name in profiles:
            try:
                profile = archx_spec(archx, name)
            except Exception as error:  # noqa: BLE001
                print(f"error: {error}", file=sys.stderr)
                return 2
            log = Log(logs_dir / profile.log_name)
            try:
                status = profile_work(profile, args, host, log)
            except Exception as error:  # noqa: BLE001
                log(f"STATUS: FAIL - harness error: {error}")
                status = "fail"
            finally:
                log.write()
            results[name] = status
    finally:
        if cleanup_work and not args.keep_work:
            shutil.rmtree(Path(args.work_dir), ignore_errors=True)

    print("")
    print("== sanitizer matrix summary ==")
    for name in profiles:
        print(f"  {name:<20} {results[name]}")
    failed = [name for name, status in results.items() if status == "fail"]
    unavailable = [name for name, status in results.items() if status == "unavailable"]
    if failed:
        return 1
    if unavailable and not args.allow_unsupported:
        print(
            "error: " + ", ".join(unavailable) + " unavailable on this host; "
            "run on the CI runner or pass --allow-unsupported for a local audit",
            file=sys.stderr,
        )
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
