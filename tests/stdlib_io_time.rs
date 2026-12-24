//! End-to-end tests for the bundled `std.time` (AX-040) and `std.io` (AX-041) stdlib modules.
//!
//! These live in their own integration-test crate so the stdlib surface stays covered without
//! growing `tests/cli.rs`; the helpers mirror the CLI suite's pattern (native directive, temporary
//! projects, compile-and-run via the `archx` binary under test).

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn archx() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_archx"))
}

fn has_clang() -> bool {
    if Command::new("clang")
        .arg("--version")
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
    {
        return true;
    }
    if cfg!(windows) {
        return Path::new(r"C:\Program Files\LLVM\bin\clang.exe").is_file();
    }
    false
}

fn exe_path(dir: &Path, stem: &str) -> PathBuf {
    let mut p = dir.join(stem);
    if cfg!(windows) {
        p.set_extension("exe");
    }
    p
}

fn with_native_directive(source: &str) -> String {
    if source.trim_start().starts_with("# archx:") {
        source.to_string()
    } else {
        format!("# archx: dialect=native, version=1\n{source}")
    }
}

fn temp_project(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("archx-proj-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    for (rel, text) in files {
        let path = dir.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    dir
}

/// Compiles `main.ax.lang` in `dir` to `stem` for the stdlib tests; returns None without clang.
fn compile_fixture(dir: &Path, stem: &str) -> Option<PathBuf> {
    if !has_clang() {
        return None;
    }
    let bin = exe_path(dir, stem);
    let build = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .arg("-o")
        .arg(&bin)
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "compile failed: {}",
        String::from_utf8_lossy(&build.stderr)
    );
    Some(bin)
}

/// Compiles and runs `main.ax.lang` in `dir` with `args`; returns (exit code, stdout).
fn build_and_run_args(dir: &Path, stem: &str, args: &[&str]) -> Option<(i32, String)> {
    let bin = compile_fixture(dir, stem)?;
    let run = Command::new(&bin).args(args).output().unwrap();
    Some((
        run.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
    ))
}

// ============================================================================
// AX-040: `std.time` — monotonic and wall clocks, sleeping, and UTC strftime.
//
// The sleep assertions use generous lower bounds (>= 20 ms for a 30-50 ms
// request) so a coarse OS timer tick (Windows ~15.6 ms) or CI scheduling noise
// cannot make a correct runtime look wrong; the upper bounds only catch a
// runaway sleep (seconds instead of milliseconds).
// ============================================================================

/// A native module that imports the bundled `std.time`. Like the sys/fs/math fixtures, the tests
/// use the `from ... import ...` form because multi-segment namespaces aren't rewritten for member
/// access in v1.
fn time_fixture(name: &str, main_body: &str) -> PathBuf {
    temp_project(
        name,
        &[(
            "main.ax.lang",
            &with_native_directive(&format!(
                "from std.time import monotonic_ns, time_ns, monotonic, time, perf_counter, sleep, sleep_ms, sleep_ns, strftime\n{main_body}"
            )),
        )],
    )
}

#[test]
fn time_monotonic_ns_is_positive_and_non_decreasing() {
    let dir = time_fixture(
        "ax040-mono",
        "def main():\n    let a = monotonic_ns()\n    let b = monotonic_ns()\n    let c = monotonic_ns()\n    print(a > 0)\n    print(b >= a)\n    print(c >= b)\n",
    );
    let Some((code, out)) = build_and_run_args(&dir, "time_mono", &[]) else {
        return;
    };
    assert_eq!(code, 0);
    let truthy = |s: &str| s == "true" || s == "True";
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 3, "monotonic output: {out}");
    for (i, line) in lines.iter().enumerate() {
        assert!(truthy(line), "monotonic check {i}: {out}");
    }
}

#[test]
fn time_sleep_and_perf_counter_advance_the_clocks() {
    // `sleep_ns` and the float/ms wrappers all bottom out in the same sleep primitive; the elapsed
    // monotonic deltas must clear the generous lower bounds and stay well under a second.
    let dir = time_fixture(
        "ax040-sleep",
        "def main():\n    let a = monotonic_ns()\n    sleep_ns(30000000)\n    let b = monotonic_ns()\n    let d = b - a\n    print(d >= 20000000)\n    print(d < 5000000000)\n    let p0 = perf_counter()\n    sleep(0.05)\n    let p1 = perf_counter()\n    let pd = p1 - p0\n    print(pd >= 0.02)\n    print(pd < 5.0)\n    let m0 = monotonic()\n    sleep_ms(30)\n    let m1 = monotonic()\n    print(m1 - m0 >= 0.02)\n",
    );
    let Some((code, out)) = build_and_run_args(&dir, "time_sleep", &[]) else {
        return;
    };
    assert_eq!(code, 0);
    let truthy = |s: &str| s == "true" || s == "True";
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 5, "sleep output: {out}");
    for (i, line) in lines.iter().enumerate() {
        assert!(truthy(line), "sleep check {i}: {out}");
    }
}

#[test]
fn time_wall_clock_is_in_epoch_range_and_agrees_with_time_ns() {
    let dir = time_fixture(
        "ax040-wall",
        "def main():\n    let ns = time_ns()\n    let s = time()\n    print(ns >= 1000000000000000000)\n    print(ns <= 4000000000000000000)\n    let approx = float(ns) / 1000000000.0\n    let diff = s - approx\n    if diff < 0.0:\n        diff = 0.0 - diff\n    print(diff < 1.0)\n",
    );
    let Some((code, out)) = build_and_run_args(&dir, "time_wall", &[]) else {
        return;
    };
    assert_eq!(code, 0);
    let truthy = |s: &str| s == "true" || s == "True";
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 3, "wall-clock output: {out}");
    for (i, line) in lines.iter().enumerate() {
        assert!(truthy(line), "wall-clock check {i}: {out}");
    }
}

#[test]
fn time_strftime_formats_utc() {
    // Epoch 0 and 1700000000 (2023-11-14T22:13:20Z) pin the UTC gmtime path; an empty format
    // yields the empty string (C strftime returns 0).
    let dir = time_fixture(
        "ax040-strftime",
        "def main():\n    print(strftime(\"%Y-%m-%d %H:%M:%S\", 0))\n    print(strftime(\"%Y-%m-%d %H:%M:%S\", 1700000000))\n    print(len(strftime(\"\", 0)))\n",
    );
    let Some((code, out)) = build_and_run_args(&dir, "time_strftime", &[]) else {
        return;
    };
    assert_eq!(code, 0);
    assert_eq!(
        out.replace("\r\n", "\n"),
        "1970-01-01 00:00:00\n2023-11-14 22:13:20\n0\n",
        "strftime UTC output: {out}"
    );
}

#[test]
fn bare_time_import_resolves_to_the_bundled_stdlib() {
    // `from time import ...` is the same bundled module as `from std.time import ...`.
    let dir = temp_project(
        "bare-time",
        &[(
            "main.ax.lang",
            "# archx: dialect=native, version=1\nfrom time import monotonic_ns, strftime\nfn main() -> int:\n    print(monotonic_ns() > 0)\n    print(strftime(\"%Y-%m-%d\", 0))\n    return 0\n",
        )],
    );
    let Some((code, out)) = build_and_run_args(&dir, "bare_time", &[]) else {
        return;
    };
    assert_eq!(code, 0);
    let lines: Vec<&str> = out.lines().collect();
    let truthy = |s: &str| s == "true" || s == "True";
    assert!(truthy(lines[0]), "bare time monotonic_ns: {out}");
    assert_eq!(lines[1], "1970-01-01", "bare time strftime: {out}");
}

// ============================================================================
// AX-041: `std.io` — standard streams, buffered writes, read_line, and
// `print(..., file=...)`. The 1 MiB round-trip is the acceptance test and
// compares raw bytes (no CRLF normalization), so it also pins Windows binary
// mode for the inherited streams.
// ============================================================================

fn io_fixture(name: &str, body: &str) -> PathBuf {
    let source = with_native_directive(body);
    temp_project(name, &[("main.ax.lang", source.as_str())])
}

#[test]
fn io_std_streams_write_flush_and_invalid_handle() {
    let dir = io_fixture(
        "ax041-streams",
        "from std.io import stdout, stderr, write, flush\nfn main() -> int:\n    write(stdout(), \"out\\n\")\n    write(stderr(), \"err\\n\")\n    print(flush(stdout()))\n    print(flush(stderr()))\n    print(flush(0))\n    return 0\n",
    );
    let Some(bin) = compile_fixture(&dir, "io_streams") else {
        return;
    };
    let run = Command::new(&bin).output().unwrap();
    assert!(
        run.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
        "out\ntrue\ntrue\nfalse\n",
        "stdout stream/flush output"
    );
    assert_eq!(
        String::from_utf8_lossy(&run.stderr).replace("\r\n", "\n"),
        "err\n",
        "stderr stream output"
    );
}

#[test]
fn io_read_line_strips_newlines_and_read_all_drains_the_rest() {
    let dir = io_fixture(
        "ax041-readline",
        "from std.io import stdin, read_line, read_all\nfn main() -> int:\n    print(read_line())\n    print(read_line())\n    print(len(read_all(stdin())))\n    print(len(read_line()))\n    return 0\n",
    );
    let Some(bin) = compile_fixture(&dir, "io_readline") else {
        return;
    };
    let mut child = Command::new(&bin)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"alpha\r\nbeta\nrest")
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n"),
        "alpha\nbeta\n4\n0\n",
        "read_line/read_all output"
    );
}

#[test]
fn io_print_file_keyword_redirects_and_keeps_dialect_formatting() {
    let dir = io_fixture(
        "ax041-print-file",
        "from std.io import stdout, stderr\nfn main() -> int:\n    print(\"a\", \"b\", sep=\"|\", end=\"!\\n\", file=stderr())\n    print(\"x\", 42, true, [1, 2], file=stdout())\n    print(\"default\")\n    return 0\n",
    );
    let Some(bin) = compile_fixture(&dir, "io_print_file") else {
        return;
    };
    let run = Command::new(&bin).output().unwrap();
    assert!(
        run.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
        "x 42 true [1, 2]\ndefault\n",
        "print(file=stdout()) output"
    );
    assert_eq!(
        String::from_utf8_lossy(&run.stderr).replace("\r\n", "\n"),
        "a|b!\n",
        "print(file=stderr(), sep=..., end=...) output"
    );
}

#[test]
fn io_print_file_rejects_non_handle_values_with_e0402() {
    let dir = io_fixture(
        "ax041-print-file-err",
        "fn main() -> int:\n    print(\"x\", file=\"nope\")\n    return 0\n",
    );
    if !has_clang() {
        return;
    }
    let build = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .arg("--emit-ir")
        .output()
        .unwrap();
    assert!(!build.status.success(), "non-int `file` must be rejected");
    let err = String::from_utf8_lossy(&build.stderr);
    assert!(
        err.contains("E0402") && err.contains("`file` must be a stream handle"),
        "diagnostic was: {err}"
    );
}

#[test]
fn io_piped_one_megabyte_roundtrips_byte_identically() {
    let dir = io_fixture(
        "ax041-1mb",
        "from std.io import stdin, stdout, read, write, flush\nfn main() -> int:\n    let hin = stdin()\n    let hout = stdout()\n    let more = true\n    while more:\n        let chunk = read(hin, 65536)\n        if len(chunk) == 0:\n            more = false\n        else:\n            write(hout, chunk)\n    flush(hout)\n    return 0\n",
    );
    let Some(bin) = compile_fixture(&dir, "io_1mb") else {
        return;
    };
    let payload: Vec<u8> = (0..1024 * 1024)
        .map(|i| ((i * 7 + 3) % 256) as u8)
        .collect();
    let expected = payload.clone();
    let mut child = Command::new(&bin)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut child_in = child.stdin.take().unwrap();
    // Feed stdin from a thread while the main thread drains stdout through `wait_with_output`;
    // otherwise 1 MiB in both directions can fill both pipes and deadlock.
    let writer = std::thread::spawn(move || {
        child_in.write_all(&payload).unwrap();
    });
    let out = child.wait_with_output().unwrap();
    writer.join().unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.stdout.len(), expected.len(), "round-trip length differed");
    assert!(out.stdout == expected, "1 MiB piped round-trip differed");
}

#[test]
fn bare_io_import_resolves_to_the_bundled_stdlib() {
    let dir = io_fixture(
        "bare-io",
        "from io import stdout, write, flush\nfn main() -> int:\n    write(stdout(), \"bare-io\\n\")\n    flush(stdout())\n    return 0\n",
    );
    let Some(bin) = compile_fixture(&dir, "bare_io") else {
        return;
    };
    let run = Command::new(&bin).output().unwrap();
    assert!(
        run.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
        "bare-io\n",
        "bare `from io import ...` must run the bundled module"
    );
}
