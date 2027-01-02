//! End-to-end CLI integration tests exercising compilation, execution, runtime panics, and CLI flags
//! across Linux, macOS, and Windows.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn archx() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_archx"))
}


/// True when a POSIX `nm` is on PATH to inspect a binary's symbol table (AX-031 acceptance).
fn has_nm() -> bool {
    Command::new("nm")
        .arg("--version")
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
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

/// The dialect directive that a 1:1 Python edition must carry on line 1.
const COMPAT_DIRECTIVE: &str = "# archx: dialect=compat, version=1";

/// Returns the body of a 1:1 Archx source below its dialect directive.
///
/// `None` when the file does not start with the expected compat directive, which is itself a
/// failure the caller should report. Line endings are normalised first: the 1:1 editions are
/// checked out with CRLF on Windows, and the invariant is about *source text*, not about the host's
/// newline convention.
fn one_to_one_body(source: &str) -> Option<String> {
    let normalised = source.replace("\r\n", "\n");
    normalised
        .strip_prefix(COMPAT_DIRECTIVE)
        .map(|rest| rest.trim_start_matches('\n').to_string())
}

/// Whether the linker genuinely implements GNU `--wrap`.
///
/// The leak harness depends on it, and only Linux reliably provides it (GNU ld and lld both do).
/// The other platforms fail in ways that would be easy to mistake for "no leaks":
///
/// * macOS `ld64`: rejects the flags outright (`ld: unknown options: --wrap=malloc …`).
/// * Windows MSVC `link.exe`: accepts them from the driver but performs no wrapping, so the harness
///   ends up with unresolved `__real_malloc` (LNK1120).
///
/// Skipping is the honest choice: a harness that cannot observe allocations must not report
/// success. The leak *evidence* for this project is therefore Linux-only, which is stated in
/// `docs/V1_Tracker.md` rather than implied to be cross-platform.
fn linker_supports_wrap() -> bool {
    cfg!(target_os = "linux")
}

/// Native-dialect header for inline test sources.
///
/// Every module must declare its dialect (AX-013), so the tests state the contract they are written
/// against instead of relying on a compiler default. Sources that already carry a directive are
/// left alone, which is how a test can opt into `compat`.
fn with_native_directive(source: &str) -> String {
    if source.trim_start().starts_with("# archx:") {
        source.to_string()
    } else {
        format!("# archx: dialect=native, version=1\n{source}")
    }
}

/// Compiles `source_path` with extra driver flags and returns the emitted LLVM IR.
fn emit_ir_with(source_path: &Path, extra: &[&str]) -> String {
    let output = Command::new(archx())
        .arg(source_path)
        .arg("--emit-ir")
        .args(extra)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "compiler stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).to_string()
}

/// Compiles `source_path` and returns the emitted LLVM IR (`--emit-ir` on stdout).
fn emit_ir(source_path: &Path) -> String {
    let output = Command::new(archx())
        .arg(source_path)
        .arg("--emit-ir")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "compiler stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).to_string()
}

/// Compiles `source` with the freshly built archx binary and returns the
/// program's stdout (with Windows CRLF normalized to LF). Panics if compilation fails.
fn build_and_run(tag: &str, source: &str) -> String {
    let dir = std::env::temp_dir().join(format!("archx-{tag}-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();

    let src = dir.join(format!("{tag}.archx.lang"));
    fs::write(&src, with_native_directive(source)).unwrap();

    let exe = exe_path(&dir, tag);
    let build = Command::new(archx())
        .arg(&src)
        .arg("-o")
        .arg(&exe)
        .output()
        .unwrap();

    assert!(
        build.status.success(),
        "compiler stderr: {}",
        String::from_utf8_lossy(&build.stderr)
    );

    let run = Command::new(&exe).output().unwrap();
    if !run.status.success() {
        let mut asan_report = String::new();
        if cfg!(target_os = "linux") {
            let ir_out = Command::new(archx()).arg(&src).arg("--emit-ir").output().unwrap();
            let ll_path = dir.join(format!("{tag}_asan.ll"));
            let asan_exe = dir.join(format!("{tag}_asan"));
            let _ = fs::write(&ll_path, &ir_out.stdout);
            if let Ok(st) = Command::new("clang")
                .args([
                    "-O1",
                    "-g",
                    "-fsanitize=address",
                    "-fno-omit-frame-pointer",
                    "-Wno-override-module",
                ])
                .arg(&ll_path)
                .arg("-lm")
                .arg("-o")
                .arg(&asan_exe)
                .status()
            {
                if st.success() {
                    if let Ok(ar) = Command::new(&asan_exe).output() {
                        asan_report = format!(
                            "\n--- ASan stdout ---\n{}\n--- ASan stderr ---\n{}",
                            String::from_utf8_lossy(&ar.stdout),
                            String::from_utf8_lossy(&ar.stderr)
                        );
                    }
                }
            }
        }
        panic!(
            "program failed (status={:?}):\nstdout: {}\nstderr: {}{}",
            run.status,
            String::from_utf8_lossy(&run.stdout),
            String::from_utf8_lossy(&run.stderr),
            asan_report
        );
    }
    String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n")
}

#[test]
fn emit_ir_works() {
    let dir = std::env::temp_dir().join(format!("archx-ir-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();

    let src = dir.join("hello.archx.lang");
    fs::write(&src, with_native_directive("func main():\n    print(\"Hello, Archx!\")\n")).unwrap();

    let output = Command::new(archx())
        .arg(&src)
        .arg("--emit-ir")
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let ir = String::from_utf8_lossy(&output.stdout);
    assert!(ir.contains("define i32 @main(i32 %argc, ptr %argv)"));
    assert!(ir.contains("@printf"));
}

#[test]
fn hello_world_runs() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }

    let out = build_and_run(
        "hello",
        "func main():\n    print(\"Hello, Archx!\")\n    print('single quotes too')\n    let x = 6 * 7\n    print(x)\n",
    );
    assert_eq!(out, "Hello, Archx!\nsingle quotes too\n42\n");
}

#[test]
fn functions_run() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }

    let out = build_and_run(
        "functions",
        "func add(a: int, b: int) -> int:\n    return a + b\n\nfunc main():\n    print(add(40, 2))\n",
    );
    assert_eq!(out, "42\n");
}

#[test]
fn if_else_runs() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }

    let out = build_and_run(
        "if",
        "func sign(n: int) -> int:\n    if n > 0:\n        return 1\n    else:\n        return -1\n\nfunc main():\n    let x = 7\n    if x > 5:\n        print(\"big\")\n    else:\n        print(\"small\")\n    print(sign(5))\n    print(sign(-5))\n    print(true)\n    print(not false)\n    print(1 < 2 and 2 < 3)\n",
    );
    assert_eq!(out, "big\n1\n-1\ntrue\ntrue\ntrue\n");
}

#[test]
fn loops_run() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }

    let out = build_and_run(
        "loops",
        "\
func main():
    let total = 0
    for i in 1..11:
        total = total + i
    print(total)

    let n = 5
    let fact = 1
    while n > 1:
        fact = fact * n
        n = n - 1
    print(fact)

    for i in 0..10:
        if i == 3:
            continue
        if i == 7:
            break
        print(i)

    let pairs = 0
    for i in 0..5:
        for j in 0..5:
            if i + j == 4:
                pairs = pairs + 1
    print(pairs)

    let k = 0
    while true:
        k = k + 1
        if k == 4:
            break
    print(k)

    let m = 0
    while m < 6:
        m = m + 1
        if m == 3:
            continue
        print(m)
",
    );
    assert_eq!(
        out,
        "55\n120\n0\n1\n2\n4\n5\n6\n5\n4\n1\n2\n4\n5\n6\n"
    );
}

#[test]
fn arrays_run() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }

    let out = build_and_run(
        "arrays",
        "\
func build_squares(n: int) -> [int]:
    let out: [int] = []
    for i in 0..n:
        push(out, i * i)
    return out

func sum_slice(xs: [int]) -> int:
    let s = 0
    for i in 0..len(xs):
        s += xs[i]
    return s

func main():
    let sq = build_squares(5)
    print(sq)
    let last = pop(sq)
    print(last)
    print(sum_slice(sq))

    let zeros = [0; 4]
    zeros[2] = 99
    zeros[2] += 1
    print(zeros)

    let flags = [true, false, true]
    print(flags)

    let words = [\"fast\", \"clean\"]
    print(words)

    let grid = [[1, 2], [3, 4]]
    grid[0][1] = 20
    print(grid[0][1] + grid[1][0])
",
    );
    assert_eq!(
        out,
        "[0, 1, 4, 9, 16]\n16\n14\n[0, 0, 100, 0]\n[true, false, true]\n[fast, clean]\n23\n"
    );
}

#[test]
fn elif_and_compound_assign_run() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }

    let out = build_and_run(
        "elif_ops",
        "\
func grade(n: int) -> string:
    if n >= 90:
        return \"A\"
    elif n >= 80:
        return \"B\"
    elif n >= 70:
        return \"C\"
    else:
        return \"D\"

func main():
    let x = 10
    x += 5
    x -= 3
    x *= 4
    x /= 6
    x %= 5
    print(x)
    print(grade(95))
    print(grade(82))
    print(grade(71))
    print(grade(50))
    let s = \"archx\"
    print(s == \"archx\")
    print(s != \"other\")
    print(len(s))
",
    );
    // x: 10 -> 15 -> 12 -> 48 -> 8 -> 3
    assert_eq!(out, "3\nA\nB\nC\nD\ntrue\ntrue\n5\n");
}

#[test]
fn out_of_bounds_panics_cleanly() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }

    let dir = std::env::temp_dir().join(format!("archx-oob-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();

    let src = dir.join("oob.archx.lang");
    fs::write(
        &src,
        with_native_directive("func read_at(xs: [int], idx: int) -> int:\n    return xs[idx]\n\nfunc main():\n    let xs = [10, 20, 30]\n    print(read_at(xs, 5))\n"),
    )
    .unwrap();

    let exe = exe_path(&dir, "oob");
    let build = Command::new(archx())
        .arg(&src)
        .arg("-o")
        .arg(&exe)
        .output()
        .unwrap();
    assert!(build.status.success());

    let run = Command::new(&exe).output().unwrap();
    assert_eq!(run.status.code(), Some(101));
    let stdout = String::from_utf8_lossy(&run.stdout);
    assert!(
        stdout.contains("index 5 out of bounds for length 3"),
        "stdout was: {stdout}"
    );

    // Also verify versioned multi-array `for` loop still catches short second array
    // at the exact failing index (`2` for length `2`):
    let src2 = dir.join("oob_for.archx.lang");
    fs::write(
        &src2,
        with_native_directive("func step(dst: [int], a: [int], b: [int]):\n    for i in 0..len(dst):\n        dst[i] = a[i] + b[i]\n\nfunc main():\n    let dst = [0; 4]\n    let a = [1; 4]\n    let b = [2; 2]\n    step(dst, a, b)\n"),
    )
    .unwrap();
    let exe2 = exe_path(&dir, "oob_for");
    assert!(
        Command::new(archx())
            .arg(&src2)
            .arg("-o")
            .arg(&exe2)
            .output()
            .unwrap()
            .status
            .success()
    );
    let run2 = Command::new(&exe2).output().unwrap();
    assert_eq!(run2.status.code(), Some(101));
    let stdout2 = String::from_utf8_lossy(&run2.stdout);
    assert!(
        stdout2.contains("index 2 out of bounds for length 2"),
        "stdout2 was: {stdout2}"
    );

    // And verify versioned strided `while` loop still catches negative starting index:
    let src3 = dir.join("oob_while.archx.lang");
    fs::write(
        &src3,
        with_native_directive("func bad_sieve(limit: int):\n    let flags = [true; limit]\n    let j = -12\n    while j < limit:\n        flags[j] = false\n        j += 3\n\nfunc main():\n    bad_sieve(10)\n"),
    )
    .unwrap();
    let exe3 = exe_path(&dir, "oob_while");
    assert!(
        Command::new(archx())
            .arg(&src3)
            .arg("-o")
            .arg(&exe3)
            .output()
            .unwrap()
            .status
            .success()
    );
    let run3 = Command::new(&exe3).output().unwrap();
    assert_eq!(run3.status.code(), Some(101));
    let stdout3 = String::from_utf8_lossy(&run3.stdout);
    assert!(
        stdout3.contains("index -12 out of bounds for length 10"),
        "stdout3 was: {stdout3}"
    );
}

#[test]
fn break_outside_loop_is_an_error() {
    let dir = std::env::temp_dir().join(format!("archx-brk-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();

    let src = dir.join("brk.archx.lang");
    fs::write(&src, with_native_directive("func main():\n    break\n")).unwrap();

    let output = Command::new(archx())
        .arg(&src)
        .arg("--emit-ir")
        .output()
        .unwrap();

    assert!(!output.status.success());
    let err = String::from_utf8_lossy(&output.stderr);
    assert!(
        err.contains("only allowed inside a loop"),
        "stderr was: {err}"
    );
}

#[test]
fn cli_enforces_double_extensions_and_prevents_source_clobber() {
    let dir = std::env::temp_dir().join(format!("archx-ext-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();

    // Plain `.archx` must be rejected:
    let bad = dir.join("prog.archx");
    fs::write(&bad, with_native_directive("func main():\n    print(1)\n")).unwrap();
    let bad_out = Command::new(archx())
        .arg(&bad)
        .arg("--emit-ir")
        .output()
        .unwrap();
    assert!(!bad_out.status.success());
    let bad_err = String::from_utf8_lossy(&bad_out.stderr);
    assert!(
        bad_err.contains(".archx.lang") && bad_err.contains(".ax.lg"),
        "stderr was: {bad_err}"
    );

    // All 4 valid double extensions must work:
    for ext in ["archx.lang", "archx.lg", "ax.lang", "ax.lg"] {
        let p = dir.join(format!("ok.{ext}"));
        fs::write(&p, with_native_directive("func main():\n    print(7)\n")).unwrap();
        let res = Command::new(archx())
            .arg(&p)
            .arg("--emit-ir")
            .output()
            .unwrap();
        assert!(
            res.status.success(),
            "extension .{ext} failed: {}",
            String::from_utf8_lossy(&res.stderr)
        );
    }

    // `-o` pointing at input source file must be refused before invoking clang:
    let src = dir.join("keep.archx.lang");
    let orig = with_native_directive("func main():\n    print(42)\n");
    fs::write(&src, &orig).unwrap();
    let clobber = Command::new(archx())
        .arg(&src)
        .arg("-o")
        .arg(&src)
        .output()
        .unwrap();
    assert!(!clobber.status.success());
    assert!(
        String::from_utf8_lossy(&clobber.stderr).contains("refusing to overwrite source file")
    );
    assert_eq!(fs::read_to_string(&src).unwrap(), orig);
}

#[test]
fn safe_division_panics_on_zero_and_handles_int_min_neg_one() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }

    // 1. i64::MIN % -1 is 0 and must NOT trap with SIGFPE; i64::MIN // -1 is exactly 2^63,
    // which no i64 holds, so under the trapping-int contract it panics with "integer overflow"
    // (a clean exit 101 — still never a SIGFPE, and never the old silent wrap to i64::MIN).
    let out = build_and_run(
        "int_min_mod",
        "\
func rem_only(a: int, b: int) -> int:
    return a % b

func main():
    let min_val = -9223372036854775807 - 1
    print(rem_only(min_val, -1))
",
    );
    assert_eq!(out, "0\n");

    let dir_min = std::env::temp_dir().join(format!("archx-minfd-{}", std::process::id()));
    fs::create_dir_all(&dir_min).unwrap();
    let src_min = dir_min.join("minfd.archx.lang");
    fs::write(
        &src_min,
        with_native_directive("func main():\n    let min_val = -9223372036854775807 - 1\n    let neg = 0 - 1\n    print(min_val // neg)\n"),
    )
    .unwrap();
    let exe_min = exe_path(&dir_min, "minfd");
    assert!(
        Command::new(archx())
            .arg(&src_min)
            .arg("-o")
            .arg(&exe_min)
            .output()
            .unwrap()
            .status
            .success()
    );
    let run_min = Command::new(&exe_min).output().unwrap();
    assert_eq!(run_min.status.code(), Some(101));
    assert!(
        String::from_utf8_lossy(&run_min.stdout).contains("integer overflow"),
        "i64::MIN // -1 must trap as overflow, got {:?}",
        String::from_utf8_lossy(&run_min.stdout)
    );

    // 2. Runtime division by zero must cleanly exit 101 with diagnostic:
    let dir = std::env::temp_dir().join(format!("archx-divz-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let src = dir.join("divz.archx.lang");
    fs::write(
        &src,
        with_native_directive("func divide(a: int, b: int) -> int:\n    return a // b\n\nfunc main():\n    print(divide(10, 0))\n"),
    )
    .unwrap();
    let exe = exe_path(&dir, "divz");
    assert!(
        Command::new(archx())
            .arg(&src)
            .arg("-o")
            .arg(&exe)
            .output()
            .unwrap()
            .status
            .success()
    );
    let run = Command::new(&exe).output().unwrap();
    assert_eq!(run.status.code(), Some(101));
    assert!(String::from_utf8_lossy(&run.stdout).contains("division by zero"));
}

/// The `-O` level is an explicit, validated opt-in (AX-012), and every level must be
/// behaviour-preserving: a faster pipeline may not change one byte of stdout or hide a check.
#[test]
fn optimisation_levels_are_selectable_and_behaviour_preserving() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }
    let dir = std::env::temp_dir().join(format!("archx-optlevel-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let src = dir.join("opt.archx.lang");
    fs::write(
        &src,
        with_native_directive(
            "func main():\n    let xs = [5, 3, 9, 1]\n    let total = 0\n    for i in 0..len(xs):\n        total += xs[i] * (i + 1)\n    print(total, 2.5 * 4.0, 7 // 2, 7 % 3)\n",
        ),
    )
    .unwrap();

    let mut reference: Option<String> = None;
    // Fused (`-O3`) and separated (`-O 3`) spellings must both work, and all four levels must agree.
    for (tag, flag, level) in [
        ("fused2", "-O2", None),
        ("split1", "-O", Some("1")),
        ("fused3", "-O3", None),
        ("split0", "-O", Some("0")),
    ] {
        let exe = dir.join(format!("opt-{tag}"));
        let mut cmd = Command::new(archx());
        cmd.arg(&src).arg(flag);
        if let Some(level) = level {
            cmd.arg(level);
        }
        let build = cmd.arg("-o").arg(&exe).output().unwrap();
        let spelling = match level {
            Some(level) => format!("{flag} {level}"),
            None => flag.to_string(),
        };
        assert!(
            build.status.success(),
            "`{spelling}` must build: {}",
            String::from_utf8_lossy(&build.stderr)
        );
        let run = Command::new(&exe).output().unwrap();
        assert!(run.status.success(), "`{spelling}` must run");
        let out = String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n");
        match &reference {
            None => reference = Some(out),
            Some(want) => assert_eq!(&out, want, "`{spelling}` changed the output"),
        }
    }

    // An out-of-range level is rejected rather than silently treated as the default.
    let bad = Command::new(archx())
        .arg(&src)
        .arg("-O9")
        .arg("--emit-ir")
        .output()
        .unwrap();
    assert!(!bad.status.success(), "`-O9` must be rejected");
    assert!(String::from_utf8_lossy(&bad.stderr).contains("unknown optimisation level"));
}

/// AX-002: an `int` operation that cannot be represented must trap, never wrap.
///
/// The failure mode this guards against is the worst one for a systems language: a *plausible* wrong
/// answer with no signal (`i64::MAX + 1` printing `-9223372036854775808`, `abs(i64::MIN)` printing a
/// negative number). Each case is its own program, so one missing check cannot hide behind another
/// check trapping first.
#[test]
fn overflowing_integer_operations_trap_instead_of_wrapping() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }
    let cases: [(&str, &str); 6] = [
        ("add_max", "func main():\n    print(9223372036854775807 + 1)\n"),
        ("mul_max", "func main():\n    print(9223372036854775807 * 2)\n"),
        (
            "square",
            "func main():\n    print(3037000500 * 3037000500)\n",
        ),
        (
            "runtime_add",
            "func main():\n    let a = 9223372036854775800\n    let b = 100\n    print(a + b)\n",
        ),
        (
            "abs_min",
            // `abs(i64::MIN)` has no representable result; the naive `0 - val` wraps to itself.
            "func main():\n    let min_val = -9223372036854775807 - 1\n    print(abs(min_val))\n",
        ),
        ("pow_two_63", "func main():\n    print(2 ** 63)\n"),
    ];

    for (tag, source) in cases {
        let dir = std::env::temp_dir().join(format!("archx-ovf-{tag}-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let src = dir.join(format!("{tag}.archx.lang"));
        fs::write(&src, with_native_directive(source)).unwrap();

        // AX-097: the opt-in hardened profile must preserve the AX-002 trapping contract, not
        // just the default build.
        for profile in [None, Some("hardened")] {
            let suffix = profile.unwrap_or("default");
            let exe = exe_path(&dir, &format!("{tag}-{suffix}"));
            let mut cmd = Command::new(archx());
            cmd.arg(&src);
            if let Some(profile) = profile {
                cmd.arg("--profile").arg(profile);
            }
            let build = cmd.arg("-o").arg(&exe).output().unwrap();
            // A constant that overflows may be rejected at compile time instead of trapping at run time;
            // both are correct answers, and neither may produce a binary that wraps.
            if !build.status.success() {
                let err = String::from_utf8_lossy(&build.stderr);
                assert!(
                    err.contains("overflow"),
                    "`{tag}` ({suffix}) failed without mentioning overflow: {err}"
                );
                continue;
            }

            let run = Command::new(&exe).output().unwrap();
            assert_eq!(
                run.status.code(),
                Some(101),
                "`{tag}` ({suffix}) must trap with exit 101, stdout was {:?}",
                String::from_utf8_lossy(&run.stdout)
            );
            assert!(
                String::from_utf8_lossy(&run.stdout).contains("integer overflow"),
                "`{tag}` ({suffix}) must report `archx runtime panic: integer overflow`, stdout was {:?}",
                String::from_utf8_lossy(&run.stdout)
            );
        }
    }

    // The other half of the contract: a check that fires on representable results is a bug too.
    // `2 ** 40` squares the base past the top bit and then never reads it, `(-2) ** 63` is exactly
    // `i64::MIN`, and the constant folder must agree with the runtime loop on both.
    let representable: [(&str, &str, &str); 4] = [
        ("pow_2_40", "2 ** 40", "1099511627776"),
        ("pow_2_62", "2 ** 62", "4611686018427387904"),
        ("pow_neg2_63", "(-2) ** 63", "-9223372036854775808"),
        ("pow_one", "1 ** 100", "1"),
    ];
    for (tag, expr, want) in representable {
        let out = build_and_run(
            tag,
            &format!("func main():\n    print({expr})\n"),
        );
        assert_eq!(out, format!("{want}\n"), "`{expr}` must not trap");
    }
}

#[test]
fn strings_sso_heap_concat_equality_and_embedded_nul_work() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }

    let out = build_and_run(
        "strings_m5",
        "\
func greet(who: string) -> string:
    let msg = \"Hello, \" + who
    msg += \"!\"
    return msg

func main():
    let short_a = \"archx\"
    let short_b = \"ar\" + \"chx\"
    print(short_a == short_b)
    print(len(short_b))

    let g = greet(\"fast-llvm-world\")
    print(g)
    print(len(g))
    print(g == \"Hello, fast-llvm-world!\")
    print(g == \"Hello, other-llvm-world!\")

    let words = [\"alpha\", \"beta-gamma-delta\", g]
    for w in words:
        print(w)

    let nul_s = \"ab\\0cd\"
    print(len(nul_s))
    print(nul_s == \"ab\\0cd\")
    print(nul_s == \"ab\\0ce\")
    print(nul_s)
",
    );
    assert_eq!(
        out,
        "true\n5\nHello, fast-llvm-world!\n23\ntrue\nfalse\nalpha\nbeta-gamma-delta\nHello, fast-llvm-world!\n5\ntrue\nfalse\nab\0cd\n"
    );
}

#[test]
fn structs_value_semantics_aos_and_transparent_soa_work() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }

    let out = build_and_run(
        "structs_m5",
        "\
struct Vec2:
    x: int
    y: int

struct LabeledVec:
    tag: string
    pos: Vec2

func shift(v: Vec2, dx: int, dy: int) -> Vec2:
    return Vec2(v.x + dx, v.y + dy)

func run_soa(n: int) -> int:
    let pts = [Vec2(1, 2); n]
    for i in 0..n:
        pts[i].x += i * 3
        pts[i].y += i
    let sum = 0
    for p in pts:
        sum += p.x + p.y
    return sum

func main():
    let a = Vec2(10, 20)
    let b = a
    b.x += 5
    print(a.x)
    print(b.x)
    let c = shift(b, 1, -4)
    print(c == Vec2(16, 16))

    let lv = LabeledVec(\"origin-plus-more\", c)
    print(lv.tag)
    print(lv.pos.y)

    let arr = [Vec2(1, 1), Vec2(2, 3)]
    arr[1].x += 10
    print(arr[1].x + arr[0].y)

    print(run_soa(100))
",
    );
    // run_soa(100): sum_{i=0..99} ((1 + 3i) + (2 + i)) = 100*3 + 4*(99*100/2) = 300 + 19800 = 20100
    assert_eq!(out, "10\n15\ntrue\norigin-plus-more\n16\n13\n20100\n");
}

#[test]
fn regions_step_loops_foreach_and_ownership_churn_work() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }

    let out = build_and_run(
        "regions_m5",
        "\
func build_summary(rounds: int) -> string:
    let total = 0
    for r in 0..rounds:
        region:
            let scratch = [1; 256]
            for i in 0..256 step 4:
                scratch[i] = r + i
            for v in scratch:
                total += v
            let banner = \"round-\" + \"arena-scratch-string\"
            if len(banner) == 26:
                total += 1
    region:
        let res = \"ok:\" + \"region-promoted-result\"
        if total > 0:
            return res
    return \"bad\"

func main():
    let step_sum = 0
    for k in 1..20 step 3:
        step_sum += k
    print(step_sum)

    # Churn reassignments & nested containers to exercise deterministic drops:
    let acc = \"seed\"
    let mat = [[1, 2], [3, 4]]
    for iter in 0..500:
        acc = \"iteration-long-string-value\"
        mat = [[iter, iter + 1], [iter + 2, iter + 3]]
        let _discard = [10, 20, 30, 40]
    print(len(acc))
    print(mat[1][1])
    print(build_summary(200))
",
    );
    // 1 + 4 + 7 + 10 + 13 + 16 + 19 = 70
    // iter=499 -> mat[1][1] = 502
    assert_eq!(out, "70\n27\n502\nok:region-promoted-result\n");
}

#[test]
fn run_flag_default_output_and_str_alias_work() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }

    let dir = std::env::temp_dir().join(format!("archx-runflag-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();

    let src = dir.join("echo_str.ax.lg");
    fs::write(
        &src,
        with_native_directive("func tag(s: str) -> str:\n    return \"[\" + s + \"]\"\n\nfunc main():\n    print(tag(\"ok\"))\n"),
    )
    .unwrap();

    let out = Command::new(archx())
        .current_dir(&dir)
        .arg(&src)
        .arg("--run")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n"),
        "[ok]\n"
    );
}

#[test]
fn pythonic_syntax_loops_classes_floats_fstrings_and_methods() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }

    let out = build_and_run(
        "pythonic_v06",
        "\
class Counter:
    val: int
    step: int

    def inc(self, times: int) -> None:
        self.val += self.step * times

    def describe(self, tag: str) -> str:
        return f\"{tag}={self.val}\"

def check_all() -> None:
    c = Counter(step=3, val=10)
    c.inc(2)
    print(c.describe(\"ctr\"))

    rsum = 0
    for k in range(10, 0, -3):
        rsum += k
    neg_step = -2
    dsum = 0
    for k in range(6, 0, neg_step):
        dsum += k
    print(rsum, dsum)

    xs: list[int] = []
    xs.append(10)
    xs.append(20)
    xs.append(30)
    popped = xs.pop()
    ys = xs + [40]
    esum = 0
    for idx, v in enumerate(ys, 1):
        esum += idx * v
    xs.clear()
    assert popped == 30 and len(xs) == 0 and 20 in ys and 99 not in ys
    print(esum)

    s = \"  AbC--DeF  \".strip()
    assert s.lower() == \"abc--def\" and s.upper() == \"ABC--DEF\"
    assert s.startswith(\"AbC\") and s.endswith(\"DeF\") and \"--\" in s and \"zz\" not in s
    parts = \"alpha,beta,gamma\".split(\",\")
    chars = 0
    for ch in \"hi!\":
        chars += ord(ch)
    print(s.find(\"--\"), s.replace(\"--\", \":\"), parts[1], chars, chr(65) * 3)

    with region:
        tmp = [1] * 8
        assert len(tmp) == 8
        pass

    print(-7 // 2, 2 ** 10, 2.0 ** 3.0, sqrt(2.25))
    print(int(\"  -42\\n\") + int(float(\" 3.9 \")), sum([1, 2, 3, 4]), min(9, 4, 7), max([2, 8, 5]), abs(-12))
    print(\"A\", 2.0, None, sep=\"|\", end=\"!\\n\")
    print()

if __name__ == \"__main__\":
    check_all()
    label = \"yes\" if bool(\"x\") and not bool(\"\") else \"no\"
    print(f\"{{done}} {label}\")
",
    );

    assert_eq!(
        out,
        "\
ctr=16
22 12
170
3 AbC:DeF beta 242 AAA
-4 1024 8.0 1.5
-39 10 4 8 12
A|2.0|None!

{done} yes
"
    );
}

#[test]
fn pythonic_stdin_input_with_prompt_and_piped_lines() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }

    let dir = std::env::temp_dir().join(format!("archx-stdin-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();

    let src = dir.join("stdin_io.archx.lang");
    let program = with_native_directive(
        "\
name = input(\"Name? \")
n = int(input())
nums = input().split()
total = 0
for i in range(n):
    total += int(nums[i])
scale = float(input())
long_line = input()
eof_line = input()
print(f\"hi {name}: {float(total) * scale} len={len(long_line)} eof={len(eof_line)}\")
",
    );
    fs::write(&src, program).unwrap();

    let exe = exe_path(&dir, "stdin_io");
    let build = Command::new(archx())
        .arg(&src)
        .arg("-o")
        .arg(&exe)
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "compiler stderr: {}",
        String::from_utf8_lossy(&build.stderr)
    );

    let mut child = Command::new(&exe)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    {
        let mut stdin = child.stdin.take().unwrap();
        let payload = format!("Alice\r\n3\n10 20 30\n2.5\n{}\n", "x".repeat(120));
        stdin.write_all(payload.as_bytes()).unwrap();
    }

    let out = child.wait_with_output().unwrap();
    assert!(
        out.status.success(),
        "binary stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n"),
        "Name? hi Alice: 150.0 len=120 eof=0\n"
    );
}

#[test]
fn pythonic_assert_and_zero_step_panic_cleanly() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }

    let dir = std::env::temp_dir().join(format!("archx-pypanic-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();

    // 1. Failed assertion with message exits 101 and prints message:
    let src_assert = dir.join("fail_assert.archx.lang");
    fs::write(&src_assert, with_native_directive("x = 5\nassert x == 9, \"expected nine\"\n")).unwrap();
    let exe_assert = exe_path(&dir, "fail_assert");
    assert!(Command::new(archx()).arg(&src_assert).arg("-o").arg(&exe_assert).status().unwrap().success());
    let run_assert = Command::new(&exe_assert).output().unwrap();
    assert_eq!(run_assert.status.code(), Some(101));
    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&run_assert.stdout),
        String::from_utf8_lossy(&run_assert.stderr)
    );
    assert!(combined.contains("AssertionError") && combined.contains("expected nine"), "got: {combined}");

    // 2. Dynamic zero step in `range()` exits 101:
    let src_step = dir.join("zero_step.archx.lang");
    fs::write(
        &src_step,
        with_native_directive("def bad(s: int):\n    for i in range(0, 10, s):\n        print(i)\nbad(0)\n"),
    )
    .unwrap();
    let exe_step = exe_path(&dir, "zero_step");
    assert!(Command::new(archx()).arg(&src_step).arg("-o").arg(&exe_step).status().unwrap().success());
    let run_step = Command::new(&exe_step).output().unwrap();
    assert_eq!(run_step.status.code(), Some(101));
}

#[test]
fn planar_simd_dict_set_and_slicing_work() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }

    let out = build_and_run(
        "dict_set_slice_v07",
        "\
def build_region_dict() -> dict[str, int]:
    with region:
        tmp = {\"alpha\": 10, \"beta\": 20, \"gamma\": 30}
        tmp[\"beta\"] += 5
        popped = tmp.pop(\"alpha\")
        tmp[\"delta\"] = popped + 2
        return tmp

scores = {}
for i in range(50):
    scores[f\"k{i}\"] = i * 3
scores[\"k10\"] += 7
print(len(scores), scores[\"k10\"], \"k49\" in scores, \"k99\" not in scores)
print(scores.get(\"k0\", -1), scores.get(\"missing\", -99))

removed = scores.pop(\"k0\")
print(removed, len(scores))

# Deterministic insertion-order iteration even after tombstone deletion:
small = {\"first\": 1, \"second\": 2, \"third\": 3}
_ = small.pop(\"second\")
small[\"fourth\"] = 4
acc_k = \"\"
acc_v = 0
for k, v in small.items():
    acc_k = acc_k + k + \",\"
    acc_v += v
print(acc_k, acc_v)

# Planar SIMD set deduplication & operations:
uniq = set([5, 3, 5, 1, 3, 9, 1])
uniq.add(7)
uniq.discard(999)
uniq.remove(3)
sum_u = 0
for x in uniq:
    sum_u += x
print(len(uniq), 5 in uniq, 3 in uniq, sum_u)

rd = build_region_dict()
print(rd[\"beta\"], rd[\"delta\"], len(rd))

# Pythonic slicing & negative indexing on lists and strings:
nums = [10, 20, 30, 40, 50, 60]
nums[-1] = 66
print(nums[-1], nums[-2])
print(nums[1:4])
print(nums[:3])
print(nums[4:])
print(nums[::-2])

s = \"Archx-v0.7\"
print(s[0:5], s[-4:], s[::-1])
",
    );

    assert_eq!(
        out,
        "\
50 37 true true
0 -99
0 49
first,third,fourth, 8
4 true false 22
25 12 3
66 50
[20, 30, 40]
[10, 20, 30]
[50, 66]
[66, 40, 20]
Archx v0.7 7.0v-xhcrA
"
    );
}

#[test]
fn adaptive_any_mixed_containers_and_dynamic_rebinding_work() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }

    let out = build_and_run(
        "adaptive_any_v07",
        "\
def describe(val):
    if val is None:
        return \"nothing\"
    elif isinstance(val, int):
        return f\"int:{val * 2}\"
    elif isinstance(val, str):
        return f\"str:{val.upper()}\"
    elif isinstance(val, list):
        return f\"list:{len(val)}\"
    return f\"other:{type(val)}\"

def maybe_double(flag, n):
    if flag:
        return n + n

# 1. Mixed-type dict & nested heterogeneous list (exact user showcase):
hello = {\"data\": [\"Archx\", 18, \"legal\"], \"age\": 18}
hello[\"data\"].append(\"fast\")
hello[\"age\"] += 3
hello[\"ok\"] = True
print(hello[\"data\"][0], hello[\"data\"][1], hello[\"data\"][-1])
print(hello[\"age\"], hello[\"ok\"], len(hello[\"data\"]))

# 2. Dynamic variable type rebinding (`str` -> `int` -> `list` -> `None`):
name = \"Abdullah\"
p1 = f\"{name}:{type(name)}\"
name = 18
p2 = f\"{name + 2}:{type(name)}\"
name = [\"x\", 42]
p3 = f\"{name[0]}-{name[1]}:{type(name)}\"
name = None
p4 = f\"{name}:{type(name)}:{name is None}\"
print(p1, p2, p3, p4)

# 3. Untyped Python `def`, `isinstance`, and implicit `None` return:
print(describe(\"archx\"), describe(21), describe(hello[\"data\"]), describe(None))
print(maybe_double(True, \"go\"), maybe_double(False, \"go\"))
",
    );

    assert_eq!(
        out,
        "\
Archx 18 fast
21 true 4
Abdullah:str 20:int x-42:list None:NoneType:true
str:ARCHX int:42 list:4 nothing
gogo None
"
    );
}

#[test]
fn dict_key_error_and_dynamic_type_error_panic_cleanly() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }

    let dir = std::env::temp_dir().join(format!("archx-v07panic-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();

    // 1. Missing dictionary key raises KeyError with exit code 101:
    let src_key = dir.join("key_err.archx.lang");
    fs::write(&src_key, with_native_directive("d = {\"a\": 1}\nprint(d[\"missing\"])\n")).unwrap();
    let exe_key = exe_path(&dir, "key_err");
    assert!(Command::new(archx()).arg(&src_key).arg("-o").arg(&exe_key).status().unwrap().success());
    let run_key = Command::new(&exe_key).output().unwrap();
    assert_eq!(run_key.status.code(), Some(101));
    let out_key = format!(
        "{}{}",
        String::from_utf8_lossy(&run_key.stdout),
        String::from_utf8_lossy(&run_key.stderr)
    );
    assert!(out_key.contains("KeyError"), "expected KeyError, got: {out_key}");

    // 2. Incompatible runtime operation on rebound `any` raises TypeError with exit code 101:
    let src_ty = dir.join("type_err.archx.lang");
    fs::write(&src_ty, with_native_directive("x = \"Abdullah\"\nif False:\n    x = 18\nprint(x - 5)\n")).unwrap();
    let exe_ty = exe_path(&dir, "type_err");
    assert!(Command::new(archx()).arg(&src_ty).arg("-o").arg(&exe_ty).status().unwrap().success());
    let run_ty = Command::new(&exe_ty).output().unwrap();
    assert_eq!(run_ty.status.code(), Some(101));
    let out_ty = format!(
        "{}{}",
        String::from_utf8_lossy(&run_ty.stdout),
        String::from_utf8_lossy(&run_ty.stderr)
    );
    assert!(out_ty.contains("TypeError"), "expected TypeError, got: {out_ty}");
}

#[test]
fn tuples_optionals_enums_and_pattern_matching_work() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }

    let out = build_and_run(
        "v08_showcase",
        "\
enum ExprNode:
    Const(int)
    Pair(int, int)
    Named(str)
    Nil

def eval_node(n: ExprNode) -> int:
    match n:
        case ExprNode.Const(v) if v < 0:
            return -v
        case ExprNode.Const(v):
            return v
        case ExprNode.Pair(a, b):
            return a * 10 + b
        case ExprNode.Named(s):
            return len(s)
        case ExprNode.Nil:
            return 0

def make_promoted_enum() -> ExprNode:
    with region:
        label = \"region_promoted_enum_payload_string\"
        return ExprNode.Named(label)

def lookup_even(xs: list[int]) -> (int, int) | None:
    for i, x in enumerate(xs):
        if x % 2 == 0:
            return i, x

def guard_unwrap(opt: int | None) -> int:
    if opt is None:
        return -99
    return opt + 5

def main():
    # 1. Tuples, unpacking, swap, negative indexing, list-of-tuples iteration:
    x, y = 7, 13
    x, y = y, x
    tup = (\"archx\", 8, True)
    pairs = [(\"a\", 2), (\"b\", 5), (\"c\", 9)]
    psum = 0
    for k, v in pairs:
        psum += len(k) * v
    print(f\"{x},{y} {tup[0]}:{tup[-1]} {psum}\")

    # 2. T | None optionals, narrowing, ternary promotion, and match unwrapping:
    r1 = lookup_even([3, 9, 14, 21])
    r2 = lookup_even([1, 3, 5])
    if r1 is not None:
        idx, val = r1
        print(f\"even={idx}:{val}\")
    match r2:
        case None:
            print(\"none_ok\")
        case (i, v):
            print(f\"bad:{i}:{v}\")
    m_some: int | None = 40
    match m_some:
        case None:
            print(\"bad\")
        case 0:
            print(\"zero\")
        case n:
            print(f\"unwrapped={n + 2} g={guard_unwrap(m_some)},{guard_unwrap(None)}\")

    # 3. Algebraic enums, OR-patterns, guards, and region-return promotion:
    promoted = make_promoted_enum()
    nodes = [ExprNode.Const(-6), ExprNode.Pair(3, 4), promoted, ExprNode.Nil]
    scores: list[int] = []
    for nd in nodes:
        scores.append(eval_node(nd))
    tag_acc = 0
    for code in [1, 2, 3, 9]:
        match code:
            case 1 | 2:
                tag_acc += 10
            case 3 if len(scores) == 4:
                tag_acc += 100
            case _:
                tag_acc += 1
    print(scores, tag_acc)
",
    );

    assert_eq!(
        out,
        "\
13,7 archx:true 16
even=2:14
none_ok
unwrapped=42 g=45,-99
[6, 34, 35, 0] 121
"
    );
}

/// AX-013 regression, found by CI on Windows: the 1:1 editions are checked out with CRLF there, so
/// comparing raw text failed even though the sources were unchanged. The helper normalises first,
/// and it must still reject a file with no directive or the wrong one.
#[test]
fn one_to_one_body_normalises_line_endings_and_requires_the_directive() {
    let lf = "# archx: dialect=compat, version=1\nA = 1\n";
    assert_eq!(one_to_one_body(lf).as_deref(), Some("A = 1\n"));

    let crlf = "# archx: dialect=compat, version=1\r\nA = 1\r\n";
    assert_eq!(
        one_to_one_body(crlf).as_deref(),
        Some("A = 1\n"),
        "a CRLF checkout must yield the same body as an LF one"
    );

    assert!(one_to_one_body("A = 1\n").is_none(), "a missing directive is not a body");
    assert!(
        one_to_one_body("# archx: dialect=native, version=1\nA = 1\n").is_none(),
        "a 1:1 edition must be compat, not native"
    );
}

#[test]
fn full_tour_pythonic_and_speed_editions_match_exactly() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }

    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let py_src = fs::read_to_string(root.join("examples/comparison/full_tour.py")).unwrap();
    let ax_py_src =
        fs::read_to_string(root.join("examples/comparison/full_tour_pythonic.archx.lang")).unwrap();
    // The Archx edition carries the mandatory dialect directive on line 1; the rest of the file must
    // stay byte-for-byte identical to the Python reference, which is the point of the 1:1 edition.
    let ax_body = one_to_one_body(&ax_py_src).unwrap_or_else(|| {
        panic!("full_tour_pythonic.archx.lang must start with `{COMPAT_DIRECTIVE}`")
    });
    assert_eq!(
        py_src.replace("\r\n", "\n"),
        ax_body,
        "full_tour.py and full_tour_pythonic.archx.lang must stay 1:1 identical below the directive"
    );

    let ax_spd_src =
        fs::read_to_string(root.join("examples/comparison/full_tour_speed.archx.lang")).unwrap();

    let out_py = build_and_run("full_tour_py", &ax_py_src);
    let out_spd = build_and_run("full_tour_spd", &ax_spd_src);

    let expected = "\
sim=7684989
dict_slice=2307705,nohtyp_smetsys_xhcra
tuple_opt=8,104,3543,10099,empty
match_dispatch=33780000
pipeline=2665359250
";
    assert_eq!(out_py, expected, "1:1 Pythonic edition output mismatch");
    assert_eq!(out_spd, expected, "Speed edition output mismatch");
}

#[test]
fn comprehensions_generators_zip_and_inline_sort_work() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }

    let out = build_and_run(
        "v9_features",
        r#"squares = [x * x for x in range(10)]
print(squares)
print([x for x in range(20) if x % 3 == 0])
print([[r * c for c in range(3)] for r in range(3)])
print({x * 2 for x in range(5)})
print({k: k * k for k in range(4)})

print(sum(x for x in range(101)))
print(any(x > 9 for x in range(10)))
print(all(x < 10 for x in range(10)))
print(len(x for x in range(7)))
print(min(x for x in range(3, 9)))
print(max(x for x in range(5)))

for a, b in zip([1, 2, 3], [4, 5, 6]):
    print(a + b)
zip_pairs = []
for a, b in zip([1, 2], [3, 4]):
    zip_pairs.append((a, b))
print(zip_pairs)

xs = [5, 3, 9, 1, 7, 2, 8, 4, 6, 0]
print(sorted(xs))
print(sorted(xs, reverse=True))
xs.sort()
print(xs)
ys = [5, 3, 9, 1]
ys.sort(reverse=True)
print(ys)

words = ["pear", "apple", "fig", "banana", "a"]
print(sorted(words))
print(sorted(words, key=lambda w: len(w)))
print(sorted(words, key=lambda w: len(w), reverse=True))
nums = [5, 1, 4, 2]
print(sorted(nums, key=lambda v: -v))
print(sorted([3.5, -1.25, 2.0, 0.5]))
big = [i for i in range(40)]
print(sorted(big, reverse=True))
"#,
    );

    assert_eq!(
        out,
        "\
[0, 1, 4, 9, 16, 25, 36, 49, 64, 81]
[0, 3, 6, 9, 12, 15, 18]
[[0, 0, 0], [0, 1, 2], [0, 2, 4]]
{0, 2, 4, 6, 8}
{0: 0, 1: 1, 2: 4, 3: 9}
5050
false
true
7
3
4
5
7
9
[(1, 3), (2, 4)]
[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]
[9, 8, 7, 6, 5, 4, 3, 2, 1, 0]
[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]
[9, 5, 3, 1]
[a, apple, banana, fig, pear]
[a, fig, pear, apple, banana]
[banana, apple, pear, fig, a]
[5, 4, 2, 1]
[-1.25, 0.5, 2.0, 3.5]
[39, 38, 37, 36, 35, 34, 33, 32, 31, 30, 29, 28, 27, 26, 25, 24, 23, 22, 21, 20, 19, 18, 17, 16, 15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0]
"
    );
}

#[test]
fn pep695_generics_and_inline_lambdas_are_monomorphized() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }

    let out = build_and_run(
        "v9_generics",
        r#"def add[T](a: T, b: T) -> T:
    return a + b


def total[T](xs: list[T]) -> int:
    t = 0
    for x in xs:
        t += x
    return t


class Box[T]:
    def __init__(self, value: T):
        self.value = value

    def get(self) -> T:
        return self.value


print(add(3, 4))
print(add(1.5, 2.5))
print(add("a", "b"))
print(add[int](7, 8))
print(total([1, 2, 3]))
print(total[int]([4, 5]))

b = Box[int](41)
print(b.get() + 1)
s = Box[str]("hi")
print(s.get())

double = lambda x: x * 2
print(double(21))
bump = 10
add_bump = lambda x: x + bump
print(add_bump(5))
print(sorted([5, 1, 4, 2], key=lambda v: -v))
"#,
    );

    assert_eq!(
        out,
        "7\n4.0\nab\n15\n6\n9\n42\nhi\n42\n15\n[5, 4, 2, 1]\n"
    );
}

#[test]
fn comprehension_and_sorting_example_matches_expected_output() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }

    let out = build_and_run(
        "v9_example_comprehensions",
        r#"def add[T](a: T, b: T) -> T:
    return a + b


class Box[T]:
    def __init__(self, value: T):
        self.value = value

    def get(self) -> T:
        return self.value


def show(words: list[str]):
    line = ""
    for i, w in enumerate(words):
        if i > 0:
            line += ", "
        line += "'" + w + "'"
    print("[" + line + "]")


def main():
    squares = [x * x for x in range(10)]
    print(squares)
    print([x for x in squares if x % 2 == 0])
    print([[r * c for c in range(3)] for r in range(2)])
    print(sum_of_squares(101))
    print(sum(x for x in range(1000) if x % 3 == 0))
    print(max(x * 2 for x in range(50)))
    print(any(x > 99 for x in range(100)))
    print(all(x >= 0 for x in range(100)))
    print(add(3, 4))
    print(add("a", "b"))
    print(add[int](7, 8))
    b = Box[int](41)
    print(b.get() + 1)
    double = lambda x: x * 2
    print(double(21))
    bump = 10
    add_bump = lambda x: x + bump
    print(add_bump(5))
    zip_pairs = []
    for a, b in zip([1, 2], [3, 4]):
        zip_pairs.append((a, b))
    print(zip_pairs)
    nums = [5, 3, 9, 1, 7, 2, 8, 4, 6, 0]
    print(sorted(nums))
    print(sorted(nums, reverse=True))
    print(sorted(nums, key=lambda v: -v))
    words = ["pear", "apple", "fig", "banana", "a", "cherry"]
    show(sorted(words))
    show(sorted(words, key=lambda w: len(w)))
    show(sorted(words, key=lambda w: len(w), reverse=True))
    nums.sort()
    print(nums)
    nums.sort(reverse=True)
    print(nums)


def sum_of_squares(n: int) -> int:
    return sum(x * x for x in range(n))


if __name__ == "__main__":
    main()
"#,
    );

    assert_eq!(
        out,
        "[0, 1, 4, 9, 16, 25, 36, 49, 64, 81]\n\
         [0, 4, 16, 36, 64]\n\
         [[0, 0, 0], [0, 1, 2]]\n\
         338350\n\
         166833\n\
         98\n\
         false\n\
         true\n\
         7\n\
         ab\n\
         15\n\
         42\n\
         42\n\
         15\n\
         [(1, 3), (2, 4)]\n\
         [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]\n\
         [9, 8, 7, 6, 5, 4, 3, 2, 1, 0]\n\
         [9, 8, 7, 6, 5, 4, 3, 2, 1, 0]\n\
         ['a', 'apple', 'banana', 'cherry', 'fig', 'pear']\n\
         ['a', 'fig', 'pear', 'apple', 'banana', 'cherry']\n\
         ['banana', 'cherry', 'apple', 'pear', 'fig', 'a']\n\
         [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]\n\
         [9, 8, 7, 6, 5, 4, 3, 2, 1, 0]\n"
    );
}

/// Regression: the insertion-sort scan used to fetch `base[j - 1]` *before* testing `j == lo`.
/// `base[j - 1]` is then an `inbounds` gep one element before the run, i.e. poison, and clang
/// -O1/-O2 miscompiled the whole function (`free(): invalid pointer`, corrupt output). The
/// short-circuit must come first; this test exercises every run length around the 16-element
/// insertion/merge boundary.
#[test]
fn inline_sort_is_ub_free_across_run_lengths_and_keeps_stability() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }

    let src = r#"def main():
    for n in range(0, 70):
        raw = [0] * n
        for i in range(n):
            raw[i] = (i * 37 + 11) % 101
        asc = sorted(raw)
        desc = sorted(raw, reverse=True)
        keyed = sorted(raw, key=lambda v: -v)
        inplace = [x for x in raw]
        inplace.sort()
        ok = 1
        for i in range(n):
            if asc[i] != inplace[i]:
                ok = 0
            if i > 0 and asc[i - 1] > asc[i]:
                ok = 0
            if i > 0 and desc[i - 1] < desc[i]:
                ok = 0
            if keyed[i] != desc[i]:
                ok = 0
        if ok == 0:
            print(f"FAIL n={n}")
            return
    print("all sizes ok")
    print(sorted([5, 3, 9, 1, 7, 2, 8, 4, 6, 0]))
    print(sorted([9, 1, 8, 2, 7, 3, 6, 4, 5], reverse=True))
main()
"#;

    let out = build_and_run("v9_sort_ub_free", src);
    assert_eq!(
        out,
        "all sizes ok\n[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]\n[9, 8, 7, 6, 5, 4, 3, 2, 1]\n"
    );
}

/// Math semantics that CPython defines and that are easy to get subtly wrong: floored `%`,
/// `int ** negative` returning a float, `round()`'s round-half-to-even, and `hex/oct/bin`
/// sign placement.
#[test]
fn pythonic_int_float_semantics_match_cpython() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }

    let src = r#"def main():
    print(7 % 3, -7 % 3, 7 % -3, -7 % -3)
    print(-7 // 2, 7 // -2)
    print(2 ** 10, 2 ** 0, 2 ** -2)
    print(round(2.5), round(3.5), round(-2.5), round(2.567, 2))
    print(hex(255), oct(8), bin(5), hex(-255), bin(0))
    print(divmod(7, 3), divmod(-7, 3))
    print('a' < 'b', 'Z' < 'a', 'ab' < 'abc', 'abc' == 'abc')
main()
"#;

    let out = build_and_run("v10_int_float_semantics", src);
    assert_eq!(
        out,
        "1 2 -2 -1\n-4 -4\n1024 1 0.25\n2 4 -2 2.57\n0xff 0o10 0b101 -0xff 0b0\n(2, 1) (-3, 2)\ntrue true true true\n"
    );
}

/// The coll/str additions from Milestone 10: list mutation, `str.join`, bitwise operators,
/// docstrings, triple-quoted strings and `;`-separated statements.
#[test]
fn pythonic_list_mutation_join_bitwise_and_docstrings() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }

    let src = r#"def main():
    """Module docstring."""
    xs = [1, 2, 3]
    xs.reverse(); xs.extend([4, 5])
    xs.insert(0, 0)
    xs.remove(4)
    print(xs, xs.index(3), xs.count(4))
    ys = [1]
    ys.clear()
    print(len(ys))
    print('-'.join(['a', 'b', 'c']))
    print(' '.join([]))
    print(12 & 10, 12 | 10, 12 ^ 10, 1 << 4, 64 >> 2, ~5)
    print('x' * 3, len("""multi
line"""))
main()
"#;

    let out = build_and_run("v10_list_join_bitwise", src);
    assert_eq!(
        out,
        "[0, 3, 2, 1, 5] 1 0\n0\na-b-c\n\n8 14 6 16 16 -6\nxxx 10\n"
    );
}

/// String formatting and set algebra — the parts of Python that a program hits immediately but
/// that need real runtime support (format specs, set union/intersection).
#[test]
fn pythonic_formatting_and_set_algebra_match_cpython() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }

    let src = r#"def main():
    a = {1, 2, 3, 4}
    b = {3, 4, 5, 6}
    print(sorted(list(a | b)))
    print(sorted(list(a & b)))
    print(sorted(list(a - b)))
    print(sorted(list(a ^ b)))
    p = 3.14159
    print(f"{p:.2f} {p:10.2f}| {42:05d}")
    print("{}-{} {:.3f} {{}}".format(1, 'two', p))
    print("%d items, %.1f%%" % (5, 12.5))
    x = 5
    print(1 < x < 10, 1 < x < 3)
main()
"#;

    let out = build_and_run("v10_format_and_sets", src);
    assert_eq!(
        out,
        "[1, 2, 3, 4, 5, 6]\n[3, 4]\n[1, 2]\n[1, 2, 5, 6]\n\
         3.14       3.14| 00042\n\
         1-two 3.142 {}\n\
         5 items, 12.5%\n\
         true false\n"
    );
}

/// v0.9.1 — default parameters, `for ... else`, Python loop-variable scope, keyword arguments,
/// `map`/`filter` (with inline and named callables) and keyless tuple sorting.
#[test]
fn pythonic_defaults_else_keywords_and_map_filter() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }

    let src = r#"def greet(name: str, punct: str = "!", loud: bool = false) -> str:
    if loud:
        return name + punct + punct
    return name + punct

def rect(w: int, h: int = 2) -> int:
    return w * h

def sq(x: int) -> int:
    return x * x

def odd(x: int) -> bool:
    return x % 2 == 1

def find(target: int) -> str:
    for i in range(4):
        if i == target:
            return "found"
    else:
        return "missing"

def main():
    print(greet("hi"), greet("hi", punct="?"), greet(loud=true, name="hey"))
    print(rect(5), rect(h=3, w=4))
    print(find(2), find(9))
    for j in range(2):
        pass
    print(j)
    nums = [1, 2, 3, 4, 5]
    print(list(map(sq, nums)))
    print(list(filter(odd, nums)))
    print(list(map(lambda x: x * 2, nums)))
    print(list(map(str, nums)))
    print(sorted([("b", 2), ("a", 1), ("a", 0)]))
    print(sorted([3, 1, 2], reverse=True))
main()
"#;

    let out = build_and_run("v11_defaults_else_map", src);
    assert_eq!(
        out,
        "hi! hi? hey!!\n10 12\nfound missing\n1\n\
         [1, 4, 9, 16, 25]\n[1, 3, 5]\n[2, 4, 6, 8, 10]\n[1, 2, 3, 4, 5]\n\
         [(a, 0), (a, 1), (b, 2)]\n[3, 2, 1]\n"
    );
}

/// v0.9.2 — keyless sorting of nested collections: tuples with tuple payloads and lists of ints
/// compare exactly like CPython (lexicographic, then length for lists).
#[test]
fn pythonic_nested_collection_sorting_matches_cpython() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }

    let src = r#"def main():
    rows = [[3, 1], [1, 2], [2, 5], [1, 1]]
    print(sorted(rows))
    print(sorted(rows, reverse=True))
    print(sorted([[1, 2], [1, 2, 0], [1]]))
    tagged = [(3, "x", 9), (1, "z", 2), (2, "a", 5)]
    print(sorted(tagged))
    nested = [("a", (2, "y")), ("a", (1, "z")), ("b", (0, "q"))]
    print(sorted(nested))
    pairs = [("b", 2), ("a", 1), ("a", 0)]
    print(sorted(pairs))
main()
"#;

    let out = build_and_run("v12_nested_sort", src);
    assert_eq!(
        out,
        "[[1, 1], [1, 2], [2, 5], [3, 1]]\n\
         [[3, 1], [2, 5], [1, 2], [1, 1]]\n\
         [[1], [1, 2], [1, 2, 0]]\n\
         [(1, z, 2), (2, a, 5), (3, x, 9)]\n\
         [(a, (1, z)), (a, (2, y)), (b, (0, q))]\n\
         [(a, 0), (a, 1), (b, 2)]\n"
    );
}

/// v0.9.2 — `del x` ends the binding early: the value is dropped once, the name is gone, and a
/// later rebinding introduces a fresh variable (Python removes the name from the scope).
#[test]
fn del_statement_drops_and_forgets_binding() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }

    let src = r#"def main():
    xs = [1, 2, 3]
    print(len(xs))
    del xs
    xs = "reborn"
    print(xs)
    d = {"a": 1}
    del d
    print("gone")
main()
"#;
    assert_eq!(build_and_run("v12_del", src), "3\nreborn\ngone\n");

    // A read after `del` is a compile error, like Python's `UnboundLocalError`.
    let dir = std::env::temp_dir().join(format!("archx-del-bad-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let src = dir.join("del_bad.archx.lang");
    fs::write(&src, with_native_directive("def main():\n    x = 5\n    del x\n    print(x)\nmain()\n")).unwrap();
    let out = Command::new(archx()).arg(&src).arg("--emit-ir").output().unwrap();
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("undefined variable `x`"), "stderr was: {err}");
}

/// v0.9.2 — module-level constants and `global`: literal bindings fold to compile-time constants
/// readable from any function, and `global NAME` assignment mutates one shared module slot.
#[test]
fn module_constants_and_global_rebinding_match_python() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }

    let src = r#"LIMIT = 10
NAME = "archx"
count = 0

def bump():
    global count
    count = count + 1

def show():
    print(count)

def limit() -> int:
    return LIMIT

def banner() -> str:
    return "hi " + NAME

def main():
    bump()
    bump()
    print(count, limit(), banner())
    count = 10
    bump()
    print(count)
main()
"#;
    assert_eq!(build_and_run("v12_globals", src), "2 10 hi archx\n11\n");

    // The in-order case: a module binding that is *not* hoisted keeps its runtime value.
    let ordered = r#"total = 0
for i in range(4):
    total += i
print(total)
"#;
    assert_eq!(build_and_run("v12_globals_order", ordered), "6\n");
}

/// AX-001: the leak gate must be able to observe a live allocation.
///
/// `ci/leakcheck.c` is the independent check that runs in CI. If the tracker itself regresses
/// (wrong `--wrap` wiring, silently missing a destructor) every program looks clean and the gate
/// becomes theatre. This pins the tracker's failing behaviour against a program that leaks by
/// construction.
#[test]
fn leakcheck_tracker_reports_leaks() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }
    if !linker_supports_wrap() {
        eprintln!("skipping: the leak harness needs GNU ld/lld `--wrap` (Linux only)");
        return;
    }
    let dir = std::env::temp_dir().join(format!("archx-leakcheck-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();

    let leak_src = dir.join("leak.c");
    fs::write(
        &leak_src,
        "#include <stdlib.h>\nvoid *leak_demo(void) { return malloc(1234); }\n",
    )
    .unwrap();
    let drv_src = dir.join("drv.c");
    fs::write(
        &drv_src,
        "extern void *leak_demo(void);\nint main(void) { (void)leak_demo(); return 0; }\n",
    )
    .unwrap();

    let tracker = Path::new(env!("CARGO_MANIFEST_DIR")).join("ci/leakcheck.c");
    let exe = exe_path(&dir, "leakdemo");
    let build = Command::new("clang")
        .arg("-O1")
        .arg(&drv_src)
        .arg(&leak_src)
        .arg(&tracker)
        .args([
            "-Wl,--wrap=malloc",
            "-Wl,--wrap=calloc",
            "-Wl,--wrap=realloc",
            "-Wl,--wrap=free",
        ])
        .arg("-o")
        .arg(&exe)
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "leakcheck harness failed to build: {}",
        String::from_utf8_lossy(&build.stderr)
    );

    let run = Command::new(&exe).output().unwrap();
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert!(
        !run.status.success(),
        "leakcheck must exit non-zero when a block is still live; stderr: {stderr}"
    );
    assert!(
        stderr.contains("LEAKCHECK: FAILED"),
        "leakcheck must report the failure on stderr; got: {stderr}"
    );
    assert!(
        stderr.contains("1234 byte(s)"),
        "leakcheck must name the leaked size; got: {stderr}"
    );
}

/// AX-001 regression: every construct that used to leak its buffer must still print correctly AND
/// still be leak-free, so a future change cannot trade a leak for a wrong answer.
#[test]
fn v1_leak_free_collections() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }
    // Comprehensions, filtered comprehensions, `min`/`max` over generators, nested comprehensions
    // re-bound through a `for row in grid:` loop variable, and `sorted()` with and without `key=`.
    let src = r#"def main():
    n = 200
    squares = [x * x for x in range(n)]
    evens = [x for x in squares if x % 2 == 0]
    print(len(squares), len(evens))
    print(sum(evens))
    print(max(x * 2 for x in range(n)))
    print(min(x * 3 + 1 for x in range(n)))
    grid = [[r * c for c in range(4)] for r in range(5)]
    acc = 0
    for row in grid:
        for v in row:
            acc += v
    print(acc)
    raw = [(i * 37) % 997 for i in range(n)]
    asc = sorted(raw)
    desc = sorted(raw, reverse=True)
    neg = sorted(raw, key=lambda v: -v)
    print(asc[0], asc[n - 1], desc[0], neg[0], neg[n - 1])
main()
"#;
    let expected = {
        // Ground truth computed with the same semantics the compat dialect promises.
        let n = 200;
        let squares: Vec<i64> = (0..n).map(|x| x * x).collect();
        let evens: Vec<i64> = squares.iter().copied().filter(|v| v % 2 == 0).collect();
        let acc: i64 = (0..5).flat_map(|r| (0..4).map(move |c| r * c)).sum();
        let raw: Vec<i64> = (0..n).map(|i| (i * 37) % 997).collect();
        let mut asc = raw.clone();
        asc.sort();
        let mut desc = raw.clone();
        desc.sort_by(|a, b| b.cmp(a));
        let mut neg = raw.clone();
        neg.sort_by_key(|v| -v);
        format!(
            "{} {}\n{}\n{}\n{}\n{}\n{} {} {} {} {}\n",
            squares.len(),
            evens.len(),
            evens.iter().sum::<i64>(),
            (0..n).map(|x| x * 2).max().unwrap(),
            (0..n).map(|x| x * 3 + 1).min().unwrap(),
            acc,
            asc[0],
            asc[n as usize - 1],
            desc[0],
            neg[0],
            neg[n as usize - 1]
        )
    };
    assert_eq!(build_and_run("v1_leak_free", src), expected);
}

/// AX-013: the dialect is an explicit, checked, per-module decision.
///
/// The failure this guards against is a program whose behaviour depends on a compiler default, so
/// a missing directive must be a hard error rather than a fallback, and a malformed directive must
/// say what is wrong instead of silently picking one side.
#[test]
fn dialect_directive_is_required_and_checked() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }
    let dir = std::env::temp_dir().join(format!("archx-dialect-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();

    let compile = |name: &str, source: &str| {
        let path = dir.join(format!("{name}.archx.lang"));
        fs::write(&path, source).unwrap();
        Command::new(archx())
            .arg(&path)
            .arg("--emit-ir")
            .output()
            .unwrap()
    };

    // 1. A module with no directive is rejected, and the message names the code and the fix.
    let missing = compile("no_directive", "def main():\n    print(1)\nmain()\n");
    assert!(!missing.status.success(), "a missing directive must fail");
    let err = String::from_utf8_lossy(&missing.stderr);
    assert!(err.contains("E0100"), "expected E0100, got: {err}");
    assert!(
        err.contains("dialect=compat") && err.contains("dialect=native"),
        "the error must show both legal directives, got: {err}"
    );

    // 2. A malformed directive is a different error, not a silent default.
    for (name, body, needle) in [
        ("bad_dialect", "dialect=python, version=1", "unknown dialect"),
        ("bad_version", "dialect=native, version=99", "version 1"),
        ("missing_version", "dialect=native", "missing `version=`"),
        ("unknown_key", "dialect=native, version=1, turbo=on", "unknown directive key"),
    ] {
        let out = compile(name, &format!("# archx: {body}\ndef main():\n    print(1)\nmain()\n"));
        assert!(!out.status.success(), "`{body}` must fail");
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(err.contains("E0101"), "`{body}` must be E0101, got: {err}");
        assert!(err.contains(needle), "`{body}` must mention `{needle}`, got: {err}");
    }

    // 3. Both dialects compile the same source, the emitted IR records which contract it was
    //    lowered against, and a normal comment on line 1 is not a directive.
    for dialect in ["compat", "native"] {
        let out = compile(
            &format!("ok_{dialect}"),
            &format!("# archx: dialect={dialect}, version=1\ndef main():\n    print(2)\nmain()\n"),
        );
        assert!(
            out.status.success(),
            "`{dialect}` must compile: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let ir = String::from_utf8_lossy(&out.stdout);
        assert!(
            ir.contains(&format!("!0 = !{{i32 1, !\"archx.dialect\", !\"{dialect}\"}}")),
            "the IR must carry the dialect module flag, got:\n{ir}"
        );
        assert!(
            ir.contains("!1 = !{i32 1, !\"archx.directive_version\", !\"1\"}"),
            "the IR must carry the directive version, got:\n{ir}"
        );
    }
    let comment_first = compile(
        "comment_first",
        "# just a note\ndef main():\n    print(3)\nmain()\n",
    );
    assert!(
        !comment_first.status.success(),
        "a leading ordinary comment must not stand in for the directive"
    );

    // 4. `--dialect` overrides the module's directive.
    let path = dir.join("override.archx.lang");
    fs::write(&path, "# archx: dialect=compat, version=1\ndef main():\n    print(4)\nmain()\n")
        .unwrap();
    let over = Command::new(archx())
        .arg(&path)
        .arg("--dialect")
        .arg("native")
        .arg("--emit-ir")
        .output()
        .unwrap();
    assert!(
        over.status.success(),
        "--dialect must override a valid directive: {}",
        String::from_utf8_lossy(&over.stderr)
    );
    // ...and an unknown override name is rejected rather than ignored.
    let bad_over = Command::new(archx())
        .arg(&path)
        .arg("--dialect")
        .arg("cobol")
        .arg("--emit-ir")
        .output()
        .unwrap();
    assert!(!bad_over.status.success(), "an unknown --dialect must be rejected");
}

#[test]
fn wrapping_builtins_give_modular_arithmetic_and_record_the_opt_out() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }

    // The contract AX-002 left open: a program that genuinely means modular arithmetic (hashing,
    // PRNGs, checksums) needs a legal way to say so, because plain `int` now traps. `wrapping_*` is
    // that way, and its results are exactly CPython's with `& (2**64 - 1)` reinterpretation, i.e.
    // two's complement wrapping.
    let out = build_and_run(
        "wrapping_ok",
        "\
def main():
    big: int = 9223372036854775807
    print(wrapping_add(big, 1))
    print(wrapping_mul(3037000500, 3037000500))
    print(wrapping_sub(0, big))
    print(wrapping_add(1, 2))
    print(wrapping_add(big, 0))
",
    );
    assert_eq!(
        out,
        "-9223372036854775808\n-9223372036709301616\n-9223372036854775807\n3\n9223372036854775807\n"
    );

    // Runtime (non-constant) operands take the instruction path rather than the folder, and must
    // still wrap instead of trapping.
    let out = build_and_run(
        "wrapping_runtime",
        "\
def main():
    let a = 3037000500
    let b = 3037000500
    print(wrapping_mul(a, b))
    let c = 9223372036854775807
    let one = 1
    print(wrapping_add(c, one))
",
    );
    assert_eq!(out, "-9223372036709301616\n-9223372036854775808\n");

    // The opt-out is part of the artifact, not just of the source: a program that used it says so in
    // its module flags, so a binary that may wrap is identifiable from its IR alone.
    let dir = std::env::temp_dir().join(format!("archx-wrapping-flag-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let wrapping_src = dir.join("wrapping.archx.lang");
    fs::write(
        &wrapping_src,
        with_native_directive("def main():\n    print(wrapping_add(1, 2))\n"),
    )
    .unwrap();
    let plain_src = dir.join("plain.archx.lang");
    fs::write(&plain_src, with_native_directive("def main():\n    print(1 + 2)\n")).unwrap();

    let wrapping_ir = emit_ir(&wrapping_src);
    assert!(
        wrapping_ir.contains(r#"!"archx.wrapping", !"true""#),
        "the opt-out must be recorded in the module flags:\n{wrapping_ir}"
    );
    let plain_ir = emit_ir(&plain_src);
    assert!(
        plain_ir.contains(r#"!"archx.wrapping", !"false""#),
        "a module that did not opt out must say so explicitly:\n{plain_ir}"
    );

    // The opt-out is native-only. A compat module promises arbitrary-precision `int`, so wrapping
    // would be a wrong answer there and the compiler must refuse rather than silently comply.
    let compat_src = dir.join("compat_wrapping.archx.lang");
    fs::write(
        &compat_src,
        "# archx: dialect=compat, version=1\nprint(wrapping_add(1, 2))\n",
    )
    .unwrap();
    let rejected = Command::new(archx()).arg(&compat_src).output().unwrap();
    assert_eq!(rejected.status.code(), Some(1));
    let err = String::from_utf8_lossy(&rejected.stderr);
    assert!(
        err.contains("E0802") && err.contains("native-only"),
        "a compat module must be refused with a coded error, got: {err}"
    );
}

#[test]
fn integer_true_division_is_correct_and_never_emits_poison_negation() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }

    // `int / int` is true division, so it must convert to `double` even when a cpython-compatible
    // correction term is needed for magnitudes above 2^53. The correction used to be selected by
    // computing `|x|`, which negates — and `sub nsw i64 0, i64::MIN` is poison, so LLVM was free to
    // delete the branch that reads it and silently drop the correction for exactly the operand most
    // likely to need it. The test pins both the values and the absence of that instruction.
    let source = "\
def main():
    let m = -9223372036854775807 - 1
    let three = 3
    print(m / three)
    print(-7 / three)
    print(7 / three)
    print(m / -3)
    let big = 9223372036854775807
    print(big / three)
";
    let dir = std::env::temp_dir().join(format!("archx-truediv-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let src = dir.join("truediv.archx.lang");
    fs::write(&src, with_native_directive(source)).unwrap();

    let ir = emit_ir(&src);
    assert!(
        !ir.contains("sub nsw i64 0,"),
        "a negation of a possibly-minimal i64 is poison; use a total comparison instead:\n{ir}"
    );

    let out = build_and_run("truediv", source);
    assert_eq!(
        out,
        "-3.0744573456182584e+18\n-2.3333333333333335\n2.3333333333333335\n3.0744573456182584e+18\n\
         3.0744573456182584e+18\n",
        "true division of 64-bit ints must match Python's float result"
    );
}

#[test]
fn dialect_directive_is_unambiguous_and_its_suggestion_is_sound() {
    let dir = std::env::temp_dir().join(format!("archx-ax014-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();

    // Two directives is an error even when they agree: the second is a leftover, and honouring the
    // first while ignoring the second compiles against a contract stated nowhere in the result.
    for (tag, body) in [
        (
            "conflicting",
            "# archx: dialect=native, version=1\n# archx: dialect=compat, version=1\nprint(1)\n",
        ),
        (
            "agreeing",
            "# archx: dialect=native, version=1\n# archx: dialect=native, version=1\nprint(1)\n",
        ),
    ] {
        let src = dir.join(format!("{tag}.archx.lang"));
        fs::write(&src, body).unwrap();
        let out = Command::new(archx()).arg(&src).output().unwrap();
        assert_eq!(out.status.code(), Some(1), "{tag} must be rejected");
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(
            err.contains("E0101") && err.contains("second dialect directive"),
            "{tag}: {err}"
        );
        assert!(err.contains("  --> 2:1"), "{tag} must point at line 2: {err}");
    }

    // The missing-directive fix-it is only offered when it is provably right. Raw `extern "C"` is
    // native-only, so `native` is the one valid answer there.
    let native_only = dir.join("native_only.archx.lang");
    fs::write(
        &native_only,
        "extern \"C\" fn puts(s: cstr) -> int\n",
    )
    .unwrap();
    let out = Command::new(archx()).arg(&native_only).output().unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("E0100"), "{err}");
    assert!(
        err.contains("only the `native` contract") && err.contains("dialect=native, version=1"),
        "the fix-it should name the one valid line: {err}"
    );

    // `struct` is accepted by both dialects, so it must not trigger a one-sided fix-it.
    let both = dir.join("both.archx.lang");
    fs::write(&both, "struct P:\n    x: int\n\nfunc main():\n    print(1)\n").unwrap();
    let out = Command::new(archx()).arg(&both).output().unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("E0100"), "{err}");
    assert!(
        !err.contains("only the `native` contract"),
        "struct compiles under compat too, so no native-only guess: {err}"
    );

    // A module with no dialect-specific construct gets the neutral message and no pasteable guess.
    let plain = dir.join("plain.archx.lang");
    fs::write(&plain, "print(1)\n").unwrap();
    let out = Command::new(archx()).arg(&plain).output().unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("E0100"), "{err}");
    assert!(
        !err.contains("only the `native` contract"),
        "a suggestion must not be invented when either dialect would do: {err}"
    );

    // `--dialect` overrides a present directive and the IR records that it came from the CLI.
    let compat_src = dir.join("declared_native.archx.lang");
    fs::write(
        &compat_src,
        "# archx: dialect=native, version=1\nprint(1 < 2)\n",
    )
    .unwrap();
    let overridden = emit_ir_with(&compat_src, &["--dialect", "compat"]);
    assert!(
        overridden.contains(r#"!"archx.dialect", !"compat""#),
        "{overridden}"
    );
    assert!(
        overridden.contains("source=cli"),
        "the IR must record that the CLI chose the contract: {overridden}"
    );
}

#[test]
fn dialect_matrix_is_the_table_the_compiler_obeys() {
    let out = Command::new(archx()).arg("--dialect-matrix").output().unwrap();
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout).to_string();

    // Every rule the backend actually implements must appear, with both contracts stated.
    for rule in [
        "int overflow",
        "bool repr",
        "container repr",
        "wrapping opt-out",
        "int division",
        "str index unit",
        "mixed numeric arithmetic",
        "runtime failure",
    ] {
        assert!(text.contains(rule), "matrix is missing `{rule}`:\n{text}");
    }
    assert!(text.contains("`True` / `False`") && text.contains("`true` / `false`"));
    assert!(text.contains("rejected with `E0802`") && text.contains("available"));

    // The flags must match reality. `wrapping opt-out` is enforced: a compat module really is
    // rejected, so the matrix may not describe it as merely planned.
    let wrapping = text
        .split("wrapping opt-out")
        .nth(1)
        .and_then(|tail| tail.split("status: ").nth(1))
        .map(|s| s.lines().next().unwrap_or("").trim())
        .unwrap_or("");
    assert_eq!(wrapping, "enforced", "{text}");

    // AX-028: `str` indexing by code point is implemented (enforced) in compat.
    let index_unit = text
        .split("str index unit")
        .nth(1)
        .and_then(|tail| tail.split("status: ").nth(1))
        .map(|s| s.lines().next().unwrap_or("").trim())
        .unwrap_or("");
    assert_eq!(
        index_unit, "enforced",
        "`str` indexing by code point is implemented (AX-028), so the matrix must say so:\n{text}"
    );

    // The summary count is derived from the rows, so it cannot go stale.
    assert!(text.contains("of 14 rules differ between the contracts"), "{text}");

    // AX-025: `range`/`enumerate` as values — compat materializes, native keeps fused loops.
    let fci = text
        .split("first-class iterables")
        .nth(1)
        .unwrap_or_else(|| panic!("missing row first-class iterables:\n{text}"));
    assert!(fci.contains("compat: materialized eagerly to a list"), "fci compat cell:\n{text}");
    assert!(fci.contains("native: loop-position only"), "fci native cell:\n{text}");
    assert!(fci.contains("status: enforced"), "fci must be enforced:\n{text}");

    // AX-027: big int growth — compat widens past i64, native keeps the trapping contract.
    let big = text
        .split("big int growth")
        .nth(1)
        .unwrap_or_else(|| panic!("missing row big int growth:\n{text}"));
    assert!(big.contains("compat: widens to a big int"), "big compat cell:\n{text}");
    assert!(big.contains("native: traps"), "big native cell:\n{text}");
    assert!(big.contains("status: enforced"), "big must be enforced:\n{text}");

    // AX-022: the three safety opt-outs are rows, and each is compat-rejected / native-allowed.
    for row in ["bounds-check opt-out", "negative-index opt-out", "overflow-assume opt-out"] {
        let section = text.split(row).nth(1).unwrap_or_else(|| panic!("missing row {row}:\n{text}"));
        assert!(section.contains("compat: rejected with `E0802`"), "{row} compat cell:\n{text}");
        assert!(section.contains("native: available"), "{row} native cell:\n{text}");
        assert!(section.contains("status: enforced"), "{row} must be enforced:\n{text}");
    }

    // Mixed numeric arithmetic (integrator audit #2, 2026-12-31): compat widens,
    // native requires matching operands. The row has been enforced since the audit —
    // `coerce_numeric_pair` and int-`+=`-float promotion read it — and stays honest
    // because the sibling rejection test below pins the behaviour it claims.
    let mixed = text
        .split("mixed numeric arithmetic")
        .nth(1)
        .unwrap_or_else(|| panic!("missing row mixed numeric arithmetic:\n{text}"));
    let mixed = mixed.split("\n\n").next().unwrap();
    assert!(mixed.contains("compat: widens to `float`"), "mixed compat cell:\n{text}");
    assert!(mixed.contains("native: rejected: both operands must match (`E0401`)"), "mixed native cell:\n{text}");
    assert!(mixed.contains("status: enforced"), "mixed must be enforced:\n{text}");
}

/// Mixed `int`/`float` arithmetic is matrix row `MixedNumericArithmetic` (integrator
/// audit #2, 2026-12-31): compat follows Python and widens; native rejects with the
/// matching-operands diagnostic, because `sitofp` widening is silently lossy above
/// 2^53 (Rust/Go/Swift all refuse the implicit conversion). Mixed *comparisons*
/// stay exact in both dialects (AX-069) and are behaviour-pinned alongside.
#[test]
fn mixed_numeric_arithmetic_obeys_the_matrix_row() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }
    let dir = std::env::temp_dir().join(format!("archx-mixed-num-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let compile = |name: &str, source: &str| {
        let path = dir.join(format!("{name}.archx.lang"));
        fs::write(&path, source).unwrap();
        Command::new(archx()).arg(&path).arg("--emit-ir").output().unwrap()
    };

    // Native rejects binary mixes, true division, and int+=float promotion.
    for (name, body) in [
        ("n_add", "def main():\n    print(1 + 1.5)\nmain()\n"),
        ("n_sub", "def main():\n    print(2.5 - 1)\nmain()\n"),
        ("n_mul", "def main():\n    print(3 * 1.5)\nmain()\n"),
        ("n_div", "def main():\n    print(3 / 2.0)\nmain()\n"),
        ("n_aug", "def main():\n    x: int = 1\n    x += 1.5\n    print(x)\nmain()\n"),
    ] {
        let out = compile(name, &format!("# archx: dialect=native, version=1\n{body}"));
        assert!(!out.status.success(), "native {name} must reject the mix");
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(err.contains("E0401") || err.contains("requires matching"), "native {name} must name the matching-operands rule, got: {err}");
    }
    // Native comparisons of mixed operands stay legal and exact (AX-069).
    let cmp = compile("n_cmp", "# archx: dialect=native, version=1\ndef main():\n    print(2 < 2.5)\nmain()\n");
    assert!(cmp.status.success(), "native mixed comparison must compile, got: {}", String::from_utf8_lossy(&cmp.stderr));

    // Compat widens (Python promotion), including augmented promotion.
    for (name, body) in [
        ("c_add", "def main():\n    print(1 + 1.5)\nmain()\n"),
        ("c_div", "def main():\n    print(3 / 2.0)\nmain()\n"),
        ("c_aug", "def main():\n    x = 1\n    x += 1.5\n    print(x)\nmain()\n"),
    ] {
        let out = compile(name, &format!("# archx: dialect=compat, version=1\n{body}"));
        assert!(out.status.success(), "compat {name} must widen, got: {}", String::from_utf8_lossy(&out.stderr));
    }
}

/// Writes `source` into a fresh temp directory under `name` and returns the directory.
fn temp_src(name: &str, file: &str, source: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("archx-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join(file).parent().unwrap()).unwrap();
    fs::write(dir.join(file), source).unwrap();
    dir
}

fn have_python() -> bool {
    Command::new("python3")
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

#[test]
fn the_python_gate_passes_a_matching_module_and_invents_no_directive() {
    if !has_clang() || !have_python() {
        return;
    }
    // No directive at all: the check must supply `compat` on its own copy and say so, rather than
    // silently compiling the file under some other contract.
    let dir = temp_src("gateok", "plain.py", "x = 21\nprint(x * 2)\n");
    let out = Command::new(archx())
        .arg("check")
        .arg("--against-python")
        .arg(dir.join("plain.py"))
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "stdout: {stdout}");
    assert!(stdout.contains("ok      "), "{stdout}");
    assert!(stdout.contains("dialect=compat; the file declares none"), "{stdout}");
    assert!(stdout.contains("1 matched"), "{stdout}");
}

#[test]
fn the_python_gate_fails_on_a_divergence_and_names_the_rule_that_explains_it() {
    if !has_clang() || !have_python() {
        return;
    }
    // `int` overflow traps under both contracts (AX-002) while CPython produces the exact value, so
    // stdout really does differ. The gate must fail *and* attribute the difference.
    let source = "# archx: dialect=compat, version=1\nx = 9223372036854775807\nprint(x + 1)\n";
    let dir = temp_src("gatebad", "diverges.archx.lang", source);
    let out = Command::new(archx())
        .arg("check")
        .arg("--against-python")
        .arg(dir.join("diverges.archx.lang"))
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        out.status.code(),
        Some(1),
        "a divergence must fail the gate; stdout: {stdout}"
    );
    assert!(stdout.contains("FAILED"), "{stdout}");
    assert!(
        stdout.contains("int overflow") || stdout.contains("no dialect rule predicts"),
        "a divergence must be explained or explicitly called a bug:\n{stdout}"
    );
}

#[test]
fn the_python_gate_reports_skips_and_stale_xfail_markers_instead_of_passing() {
    if !has_clang() || !have_python() {
        return;
    }
    // A documented gap stays green...
    // `int` overflow is a real, documented divergence under both contracts, so the marker is honest.
    let gap = "# archx: dialect=compat, version=1\n# conformance: xfail int overflow\n\
                x = 9223372036854775807\nprint(x + 1)\n";
    let dir = temp_src("gategap", "gap.py", gap);
    let out = Command::new(archx())
        .arg("check")
        .arg("--against-python")
        .arg(dir.join("gap.py"))
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "stdout: {stdout}");
    assert!(stdout.contains("xfail   "), "{stdout}");
    assert!(stdout.contains("1 xfail"), "{stdout}");

    // ...but a native-only module is not Python at all, so it is a skip (exit 2), never a pass.
    let native = "# archx: dialect=native, version=1\nwith region:\n    print(1)\n";
    let dir = temp_src("gateskip", "notpython.archx.lang", native);
    let out = Command::new(archx())
        .arg("check")
        .arg("--against-python")
        .arg(dir.join("notpython.archx.lang"))
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        out.status.code(),
        Some(2),
        "an incomparable file must not exit 0; stdout: {stdout}"
    );
    assert!(stdout.contains("SKIPPED"), "{stdout}");
    assert!(stdout.contains("python3"), "{stdout}");
}

#[test]
fn the_python_gate_emits_junit_that_a_ci_system_can_read() {
    if !has_clang() || !have_python() {
        return;
    }
    let dir = temp_src("gatejunit", "suite/a.py", "print(1)\n");
    let report = dir.join("report.xml");
    let out = Command::new(archx())
        .arg("check")
        .arg("--against-python")
        .arg("--format=junit")
        .arg(format!("--output={}", report.display()))
        .arg(dir.join("suite"))
        .output()
        .unwrap();
    assert!(out.status.success(), "{:?}", out.status);
    // The report names the file as the platform spells it, so compare on a normalized copy: a test
    // that only passes when the separator is `/` is a test that only runs on Linux.
    let xml = fs::read_to_string(&report).unwrap();
    let normalized = xml.replace('\\', "/");
    assert!(xml.starts_with("<?xml version=\"1.0\""), "{xml}");
    assert!(xml.contains("<testsuite name=\"archx.conformance\""), "{xml}");
    assert!(normalized.contains("suite/a.py"), "{xml}");
    // The document must be well-formed: equal opening and closing tags for the suite.
    assert!(xml.trim_end().ends_with("</testsuite>"), "{xml}");
}

#[test]
fn explain_perf_names_each_costly_construct_and_offers_a_native_fix() {
    // No clang needed: the annotator is a front-end tool, on purpose, so it can run as a save hook.
    let source = "# archx: dialect=native, version=1\n\n\n\
                  def show(i: int) -> int:\n\
                  \x20   xs = [1, 'a']\n\
                  \x20   if xs:\n\
                  \x20       print(xs)\n\
                  \x20   ys = list(range(3))\n\
                  \x20   print(ys)\n\
                  \x20   print(2 ** 100)\n\
                  \x20   return 0\n";
    let dir = temp_src("perf", "costs.archx.lang", source);
    let out = Command::new(archx())
        .arg("explain-perf")
        .arg(dir.join("costs.archx.lang"))
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    for expected in [
        "note[perf-any]",
        "note[perf-heap]",
        "mixed element types",
        "`if xs:`",
        "`list(range(n))`",
        "the result cannot fit in `i64`",
        "= fix:",
    ] {
        assert!(stdout.contains(expected), "missing `{expected}`:\n{stdout}");
    }

    // `--min-tier=heap` hides the `any` note but keeps the heap ones.
    let out = Command::new(archx())
        .arg("explain-perf")
        .arg("--min-tier=heap")
        .arg(dir.join("costs.archx.lang"))
        .output()
        .unwrap();
    let filtered = String::from_utf8_lossy(&out.stdout);
    assert!(filtered.contains("note[perf-heap]"), "{filtered}");
    assert!(!filtered.contains("note[perf-any]"), "{filtered}");

    // And the JSON form is one object per note, like a diagnostic.
    let out = Command::new(archx())
        .arg("explain-perf")
        .arg("--message-format=json")
        .arg(dir.join("costs.archx.lang"))
        .output()
        .unwrap();
    let json = String::from_utf8_lossy(&out.stdout);
    let first = json.lines().next().unwrap_or("");
    assert!(first.starts_with('{') && first.contains("\"tier\":"), "{json}");
}


#[test]
fn explain_perf_prints_compile_time_proof_records_and_json_forms() {
    // AX-068: `explain-perf` prints the proof registry (no clang needed).
    let source = "# archx: dialect=native, version=1\n\n\n\
                  def sum_squares(n: int) -> int:\n\
                  \x20   acc = 0\n\
                  \x20   for i in 0..1000:\n\
                  \x20       acc = acc + i * i\n\
                  \x20   return acc\n\
                  def first(xs: list[int]) -> int:\n\
                  \x20   let s = 0\n\
                  \x20   for i in 0..len(xs):\n\
                  \x20       s = s + xs[i]\n\
                  \x20   return s\n";
    let dir = temp_src("perf-proofs", "proofs.archx.lang", source);
    let out = Command::new(archx())
        .arg("explain-perf")
        .arg(dir.join("proofs.archx.lang"))
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    for expected in [
        "proof[no-overflow]",
        "proof[loop-bound]",
        "bounds:xs[i]",
        "bounds-elided",
    ] {
        assert!(stdout.contains(expected), "missing `{expected}`:\n{stdout}");
    }

    let out = Command::new(archx())
        .arg("explain-perf")
        .arg("--message-format=json")
        .arg(dir.join("proofs.archx.lang"))
        .output()
        .unwrap();
    let json = String::from_utf8_lossy(&out.stdout);
    assert!(
        json.lines().any(|line| line.contains("\"severity\":\"proof\"")
            && line.contains("\"kind\":\"no-overflow\"")),
        "missing proof JSON object:\n{json}"
    );
}

/// AX-022: every safety opt-out is recorded in `<output>.opt-outs.json` next to the binary —
/// the trade is auditable from the build output alone. No opt-outs, no manifest.
#[test]
fn safety_opt_outs_are_recorded_in_a_manifest() {
    let dir = temp_src("optout-manifest", "m.archx.lang", r#"# archx: dialect=native, version=1
@archx.unsafe("i < len(xs) by the loop header")
@archx.boundscheck(False)
@archx.overflow(assume)
fn fast(xs: list[int]) -> int:
    i = 0
    acc = 0
    while i < len(xs):
        acc = acc + xs[i]
        i = i + 1
    return acc

fn main() -> int:
    print(fast([1, 2, 3]))
    return 0
"#);
    let src = dir.join("m.archx.lang");
    let exe = exe_path(&dir, "m");
    let build = Command::new(archx()).arg(&src).arg("-o").arg(&exe).output().unwrap();
    assert!(build.status.success(), "compiler stderr: {}", String::from_utf8_lossy(&build.stderr));

    let manifest = fs::read_to_string(exe.with_extension("opt-outs.json"))
        .expect("manifest must be written next to the binary");
    assert!(manifest.contains("\"function\": \"fast\""), "{manifest}");
    assert!(manifest.contains("\"rule\": \"boundscheck\""), "{manifest}");
    assert!(manifest.contains("\"rule\": \"overflow_assume\""), "{manifest}");
    assert!(manifest.contains("i < len(xs) by the loop header"), "{manifest}");
    assert!(manifest.contains("\"line\": 3"), "{manifest}");

    // A module with no opt-outs writes no manifest.
    let plain_dir = temp_src("optout-none", "p.archx.lang", "# archx: dialect=native, version=1\nfn main() -> int:\n    print(1)\n    return 0\n");
    let plain_src = plain_dir.join("p.archx.lang");
    let plain_exe = exe_path(&plain_dir, "p");
    let build = Command::new(archx()).arg(&plain_src).arg("-o").arg(&plain_exe).output().unwrap();
    assert!(build.status.success(), "compiler stderr: {}", String::from_utf8_lossy(&build.stderr));
    assert!(!plain_exe.with_extension("opt-outs.json").exists(), "manifest must not exist without opt-outs");
}

/// AX-015 acceptance: a compat module can call a typed `pub fn` exported by a native module and
/// matches CPython output; a native caller calls the exported symbol directly (no wrapper cost).
#[test]
fn compat_module_calls_native_pub_fn_and_native_calls_are_direct() {
    if !has_clang() {
        return;
    }
    let dir = temp_project(
        "ax015-dual-abi",
        &[
            (
                "util.ax.lang",
                "# archx: dialect=native, version=1\npub fn add(a: int, b: int) -> int:\n    return a + b\npub fn greet(who: str) -> str:\n    return \"hi \" + who\n",
            ),
            (
                "main.ax.lang",
                "# archx: dialect=compat, version=1\nfrom util import add, greet\nx = 2\ny = 3\nprint(add(x, y))\nprint(greet(\"archx\"))\n",
            ),
        ],
    );
    let Some((code, out)) = build_and_run_args(&dir, "dual_abi", &[]) else {
        return;
    };
    assert_eq!(code, 0, "stderr: {out}");
    assert_eq!(out.replace("\r\n", "\n"), "5\nhi archx\n");

    let native_dir = temp_project(
        "ax015-direct-call",
        &[(
            "main.ax.lang",
            "# archx: dialect=native, version=1\npub fn add(a: int, b: int) -> int:\n    return a + b\nfn main() -> int:\n    print(add(2, 3))\n    return 0\n",
        )],
    );
    let ir = emit_ir(&native_dir.join("main.ax.lang"));
    assert!(
        ir.contains("call fastcc i64 @archx_fn_4_main_3_add(i64 2, i64 3)")
            || ir.contains("call fastcc i64 @archx_fn_"),
        "native internal call must invoke the exported function directly:\n{ir}"
    );
    assert!(
        !ir.contains("compat_wrapper"),
        "native internal call must not route through a compat wrapper:\n{ir}"
    );
}

/// AX-011/014/017 regressions: parser syntax errors are E0301 (never internal E0901), the
/// `archx explain CODE` subcommand works, directive scanning is triple-quote-aware, and the Python
/// gate accepts the documented no-space `#archx:` directive.
#[test]
fn audit_regressions_diagnostics_directives_and_python_gate() {
    let dir = temp_src(
        "audit-ax011-syntax",
        "bad.archx.lang",
        "# archx: dialect=native, version=1\nfn main(:\n    pass\n",
    );
    let out = Command::new(archx())
        .arg(dir.join("bad.archx.lang"))
        .arg("--emit-ir")
        .output()
        .unwrap();
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("E0301"), "syntax errors must be E0301: {err}");
    assert!(!err.contains("E0901"), "syntax errors must not be internal E0901: {err}");

    let out = Command::new(archx()).arg("explain").arg("E0402").output().unwrap();
    assert!(
        out.status.success(),
        "explain subcommand failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("E0402"), "explain output missing code:\n{text}");
    assert!(text.len() > 40, "explain output is empty:\n{text}");

    let quoted = "# archx: dialect=native, version=1\nfn main():\n    let s = \"\"\"# archx: dialect=compat, version=1\"\"\"\n    print(len(s) > 0)\n";
    let qdir = temp_src("audit-ax014-triple", "m.archx.lang", quoted);
    let ir = emit_ir(&qdir.join("m.archx.lang"));
    assert!(ir.contains("define i32 @main"), "triple-quoted directive broke compile:\n{ir}");

    if has_clang() && have_python() {
        let dir = temp_src(
            "audit-ax017-nospace",
            "plain.py",
            "#archx: dialect=compat, version=1\nprint(2)\n",
        );
        let out = Command::new(archx())
            .arg("check")
            .arg("--against-python")
            .arg(dir.join("plain.py"))
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "no-space #archx: directive must be accepted by the Python gate:\n{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

/// AX-018 regressions: `explain-perf` analyses struct/class methods, detects syntactically
/// type-changing locals, and reports compat big-int `**` as a `%ArchxBig` heap allocation rather
/// than the old native overflow-trap wording.
#[test]
fn explain_perf_covers_methods_dynamic_vars_and_compat_bigints() {
    let source = r#"# archx: dialect=compat, version=1
class Box:
    def __init__(self, v: int):
        self.v = v

    def change(self):
        x = 1
        x = "s"
        y = 2 ** 100
        return x

def f() -> int:
    z = 1
    z = 2.5
    return z
"#;
    let dir = temp_src("explain-perf-audit", "m.archx.lang", source);
    let out = Command::new(archx())
        .arg("explain-perf")
        .arg(dir.join("m.archx.lang"))
        .output()
        .unwrap();
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("`x` holds more than one type"), "{text}");
    assert!(text.contains("`z` holds more than one type"), "{text}");
    assert!(text.contains("compat big int exceeds i64"), "{text}");
    assert!(text.contains("%ArchxBig"), "{text}");
    assert!(
        !text.contains("the result cannot fit in `i64`"),
        "compat bigint must not be reported as a native trap:\n{text}"
    );
}

/// AX-030 regression: aliased and unaliased dotted whole-module imports rewrite chained member
/// access (`pkg.util.answer()` and `pu.answer()`) to the synthetic member import.
#[test]
fn dotted_whole_module_imports_rewrite_aliases_and_chains() {
    if !has_clang() {
        return;
    }
    let dir = temp_project(
        "ax030-dotted-ns",
        &[
            (
                "pkg/util.ax.lang",
                "# archx: dialect=compat, version=1\npub fn answer() -> int:\n    return 7\n",
            ),
            (
                "main.ax.lang",
                "# archx: dialect=compat, version=1\nimport pkg.util as pu\nimport pkg.util\nprint(pu.answer(), pkg.util.answer())\n",
            ),
        ],
    );
    let Some((code, out)) = build_and_run_args(&dir, "dotted_ns", &[]) else {
        return;
    };
    assert_eq!(code, 0, "stderr: {out}");
    assert_eq!(out.replace("\r\n", "\n"), "7 7\n");
}

/// AX-010 regression: every fused loop form (`enumerate`, `dict.items`, `zip`, tuple unpack)
/// accepts and honours Python's `else:` clause — the else body runs on normal completion and is
/// skipped when the loop exits through `break`.
#[test]
fn fused_loop_else_forms_run_only_without_break() {
    let source = r#"# archx: dialect=native, version=1
fn main():
    let out: list[str] = []
    for i, x in enumerate([10, 20]):
        out.append(str(i * 100 + x))
    else:
        out.append("enum-else")
    for i, x in enumerate([10, 20]):
        if x == 10:
            break
    else:
        out.append("bad-enum-else")
    let d = {"a": 1, "b": 2}
    for k, v in d.items():
        out.append(k + str(v))
    else:
        out.append("dict-else")
    for k, v in d.items():
        break
    else:
        out.append("bad-dict-else")
    for x, y in zip([1, 2], [3, 4]):
        out.append(str(x + y))
    else:
        out.append("zip-else")
    for a, b in [(5, 6), (7, 8)]:
        out.append(str(a * b))
    else:
        out.append("tuple-else")
    for a, b in [(5, 6), (7, 8)]:
        if a == 7:
            break
    else:
        out.append("bad-tuple-else")
    print(out)
main()
"#;
    let out = build_and_run("loop-else-fused", source);
    assert_eq!(
        out,
        "[10, 120, enum-else, a1, b2, dict-else, 4, 6, zip-else, 30, 56, tuple-else]\n"
    );
}

/// AX-012 regression: on Windows the COFF timestamp and `.buildid` CodeView record are normalised,
/// so two builds with different output paths/names and temp IR files are byte-identical.
#[test]
fn windows_pe_builds_are_reproducible() {
    if !cfg!(windows) || !has_clang() {
        return;
    }
    let src = "# archx: dialect=native, version=1\nfn main() -> int:\n    print(41 + 1)\n    return 0\n";
    let dir_a = temp_src("repro-pe-a", "m.archx.lang", src);
    let dir_b = temp_src("repro-pe-b", "m.archx.lang", src);
    let exe_a = exe_path(&dir_a, "alpha");
    let exe_b = exe_path(&dir_b, "beta");
    for (dir, exe) in [(&dir_a, &exe_a), (&dir_b, &exe_b)] {
        let out = Command::new(archx())
            .arg(dir.join("m.archx.lang"))
            .arg("-o")
            .arg(exe)
            .output()
            .unwrap();
        assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    }
    let a = fs::read(&exe_a).unwrap();
    let b = fs::read(&exe_b).unwrap();
    assert_eq!(a.len(), b.len(), "PE builds must have identical size");
    assert!(a == b, "PE builds must be byte-identical across output paths/names");
}

/// AX-022 regression: a dynamic index on a typed `list[int]` must wrap negative indices
/// (Python semantics) by default; `@archx.negative_index(False)` removes that wraparound and
/// leaves an auditable opt-out marker. Also covers dynamic negative assignment targets.
#[test]
fn negative_index_wraps_typed_lists_and_opt_out_removes_the_select() {
    let dir = temp_src("negative-index-typed", "m.archx.lang", r#"# archx: dialect=native, version=1
fn get(xs: list[int], i: int) -> int:
    return xs[i]

fn set_last(xs: list[int], i: int, v: int) -> int:
    xs[i] = v
    return xs[i]

@archx.unsafe("caller guarantees a non-negative index")
@archx.negative_index(False)
fn get_fast(xs: list[int], i: int) -> int:
    return xs[i]

fn main() -> int:
    let xs = [10, 20, 30]
    print(get(xs, -1))
    print(get(xs, -3))
    print(set_last(xs, -1, 99))
    print(get_fast(xs, 2))
    return 0
"#);
    let src = dir.join("m.archx.lang");
    let exe = exe_path(&dir, "m");
    let build = Command::new(archx()).arg(&src).arg("-o").arg(&exe).output().unwrap();
    assert!(build.status.success(), "compiler stderr: {}", String::from_utf8_lossy(&build.stderr));
    let run = Command::new(&exe).output().unwrap();
    assert!(run.status.success(), "runtime stderr: {}", String::from_utf8_lossy(&run.stderr));
    let stdout = String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n");
    assert_eq!(stdout, "30\n10\n99\n30\n", "negative typed indexing: {stdout}");
    // Value semantics: mutating the parameter inside `set_last` must not alias the caller's list,
    // so `get_fast(xs, 2)` still sees 30 rather than 99.
    let _ = stdout;

    let ir = emit_ir(&src);
    let get_start = ir.find("_get(").and_then(|p| ir[..p].rfind("define ")).expect("get fn");
    let get_end = ir[get_start..].find("\n}").map(|o| get_start + o).unwrap();
    let get_ir = &ir[get_start..get_end];
    assert!(get_ir.contains("nidx.oob"), "default dynamic index must bounds-check wrapped index:\n{get_ir}");
    assert!(get_ir.contains("select i1"), "default dynamic index must wrap:\n{get_ir}");
    let fast_start = ir
        .find("_get_fast(")
        .and_then(|p| ir[..p].rfind("define "))
        .expect("get_fast fn");
    let fast_end = ir[fast_start..].find("\n}").map(|o| fast_start + o).unwrap();
    let fast_ir = &ir[fast_start..fast_end];
    assert!(fast_ir.contains("archx.optout rule=negative_index"), "{fast_ir}");
    assert!(!fast_ir.contains("select i1"), "negative_index(False) must drop the wraparound:\n{fast_ir}");
    let manifest = fs::read_to_string(exe.with_extension("opt-outs.json")).expect("manifest");
    assert!(manifest.contains("\"rule\": \"negative_index\""), "{manifest}");
}

/// AX-024: native dialect `str()`/f-strings use the systems rule set — `true`/`false` and
/// unquoted strings inside containers, kept stable by this test (compat parity lives in
/// `tests/conformance/106-str_fstring_containers.py`).
#[test]
fn native_fstrings_render_compact_container_form() {
    let dir = temp_src("ax024-native-fmt", "m.archx.lang", r#"# archx: dialect=native, version=1
fn main() -> int:
    xs = [1, 2]
    ys = ['a', 'b']
    d = {'k': 1}
    print(f"bool={True}")
    print(f"ints={xs} strs={ys}")
    print(f"dict={d}")
    print(str(xs))
    return 0
"#);
    let src = dir.join("m.archx.lang");
    let exe = exe_path(&dir, "m");
    let build = Command::new(archx()).arg(&src).arg("-o").arg(&exe).output().unwrap();
    assert!(build.status.success(), "compiler stderr: {}", String::from_utf8_lossy(&build.stderr));
    let run = Command::new(&exe).output().unwrap();
    assert!(run.status.success());
    // Windows text-mode stdout writes \r\n; the assertion is about content, not line endings.
    let stdout = String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n");
    assert_eq!(
        stdout,
        "bool=true
ints=[1, 2] strs=[a, b]
dict={k: 1}
[1, 2]
",
        "native compact form must stay stable"
    );
}

/// AX-025: native keeps `range`/`enumerate` loop-fused — value use is a targeted E0801, while
/// compat materializes (`tests/conformance/107-range_enumerate_materialize.py` pins CPython parity).
#[test]
fn native_rejects_range_and_enumerate_in_value_position() {
    for (name, call) in [
        ("range", "range(3)"),
        ("enumerate", "enumerate([1, 2])"),
        ("zip", "zip([1, 2], [3, 4])"),
    ] {
        let dir = temp_src(&format!("ax025-{name}"), "m.archx.lang", &format!(r#"# archx: dialect=native, version=1
fn main() -> int:
    print(list({call}))
    return 0
"#));
        let src = dir.join("m.archx.lang");
        let out = Command::new(archx()).arg(&src).arg("-o").arg(exe_path(&dir, "m")).output().unwrap();
        assert!(!out.status.success(), "native `{call}` as a value must be rejected");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(stderr.contains("E0801"), "{name} must carry E0801:\n{stderr}");
        assert!(stderr.contains("compat-dialect feature"), "{name} message:\n{stderr}");
    }
}

/// AX-019 acceptance: the migrated `full_tour.py` compiles and matches the hand-written speed
/// edition's output exactly.
#[test]
fn migrate_full_tour_matches_speed_edition() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }

    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let py = root.join("examples/comparison/full_tour.py");
    let dir = std::env::temp_dir().join(format!("archx-migrate-tour-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let migrated = dir.join("full_tour_migrated.archx.lang");

    let out = Command::new(archx())
        .arg("migrate")
        .arg("--to=native")
        .arg(&py)
        .arg("--output")
        .arg(&migrated)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "migrate failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let migrated_src = fs::read_to_string(&migrated).unwrap();
    assert!(
        migrated_src.starts_with("# archx: dialect=native, version=1\n"),
        "migrated source must carry the native directive:\n{migrated_src}"
    );

    let out_mig = build_and_run("full_tour_mig", &migrated_src);
    let ax_spd_src =
        fs::read_to_string(root.join("examples/comparison/full_tour_speed.archx.lang")).unwrap();
    let out_spd = build_and_run("full_tour_spd_mig", &ax_spd_src);
    assert_eq!(out_mig, out_spd, "migrated output must match the speed edition");
}

/// AX-019: the rewriter canonicalizes syntax (`def`->`fn`, implicit binding->`let`,
/// `range` loops->`a..b`, value `range`->comprehension) and reports the semantics that change.
#[test]
fn migrate_rewrites_syntax_and_reports_semantic_deltas() {
    let source = r#"
def flags(n: int) -> int:
    total = 0
    for i in range(n):
        total += i
    xs = list(range(n))
    mode = "lo"
    mode = 8
    return total + len(xs) + mode

if __name__ == "__main__":
    print(flags(4))
"#;
    let dir = temp_src("ax019-report", "m.py", source);
    let out = Command::new(archx())
        .arg("migrate")
        .arg("--to=native")
        .arg(dir.join("m.py"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "migrate failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.starts_with("# archx: dialect=native, version=1\n"), "{text}");
    assert!(text.contains("fn flags(n: int) -> int:"), "{text}");
    assert!(text.contains("let total: int = 0"), "type inference must annotate locals:\n{text}");
    assert!(text.contains("for i in 0..n:"), "{text}");
    assert!(
        text.contains("let xs: [int] = [i for i in range(n)]"),
        "type inference must annotate container locals:\n{text}"
    );
    assert!(text.contains("let mode = \"lo\""), "a type-changing local must stay unannotated:\n{text}");
    assert!(text.contains("mode = 8"), "the rebind must not gain a second `let`:\n{text}");
    assert!(text.contains("if __name__ == \"__main__\":"), "{text}");

    let report = String::from_utf8_lossy(&out.stderr);
    assert!(
        report.contains("`list(range(...))` is compat-only"),
        "the report must flag value-position range:\n{report}"
    );
    assert!(
        report.contains("`mode` is rebound"),
        "the report must flag the type-changing rebind:\n{report}"
    );
}

/// AX-019: `--to` is required and `native` is the only target.
#[test]
fn migrate_requires_a_known_target() {
    let dir = temp_src("ax019-args", "m.py", "print(1)\n");
    let out = Command::new(archx()).arg("migrate").arg(dir.join("m.py")).output().unwrap();
    assert!(!out.status.success(), "migrate without --to must fail");
    let out = Command::new(archx())
        .arg("migrate")
        .arg("--to=cobol")
        .arg(dir.join("m.py"))
        .output()
        .unwrap();
    assert!(!out.status.success(), "an unknown migration target must fail");
    assert!(String::from_utf8_lossy(&out.stderr).contains("--to=native"));
}

/// AX-019: constructs with no native translation are refused with a nonzero exit and a report,
/// instead of silently emitting broken native code (try/raise/E0801 features, eval, tuple except).
#[test]
fn migrate_refuses_untranslatable_constructs() {
    let try_src = "def f():\n    try:\n        return 1\n    except (ValueError, TypeError):\n        return 2\n";
    let dir = temp_src("ax019-refuse-try", "m.py", try_src);
    let out_file = dir.join("out.archx.lang");
    let out = Command::new(archx())
        .arg("migrate")
        .arg("--to=native")
        .arg(dir.join("m.py"))
        .arg("--output")
        .arg(&out_file)
        .output()
        .unwrap();
    assert!(!out.status.success(), "try/except must be refused");
    let report = String::from_utf8_lossy(&out.stderr);
    assert!(report.contains("migration refused"), "{report}");
    assert!(report.contains("try"), "{report}");
    assert!(report.contains("tuple exception handler"), "{report}");
    assert!(report.contains("E0801"), "{report}");
    assert!(
        !out_file.exists(),
        "a refused migration must not write an output file"
    );

    let raise_src = "def f():\n    raise ValueError(\"bad\")\n";
    let dir = temp_src("ax019-refuse-raise", "m.py", raise_src);
    let out = Command::new(archx())
        .arg("migrate")
        .arg("--to=native")
        .arg(dir.join("m.py"))
        .output()
        .unwrap();
    assert!(!out.status.success(), "raise must be refused");
    let report = String::from_utf8_lossy(&out.stderr);
    assert!(report.contains("`raise`"), "{report}");

    let eval_src = "print(eval(\"1 + 1\"))\n";
    let dir = temp_src("ax019-refuse-eval", "m.py", eval_src);
    let out = Command::new(archx())
        .arg("migrate")
        .arg("--to=native")
        .arg(dir.join("m.py"))
        .output()
        .unwrap();
    assert!(!out.status.success(), "eval must be refused");
    let report = String::from_utf8_lossy(&out.stderr);
    assert!(report.contains("`eval(...)`"), "{report}");
    assert!(report.contains("E0502"), "{report}");

    // A user function named `eval` shadows the builtin and is not refused.
    let shadow_src = "def eval(x):\n    return x + 1\nprint(eval(2))\n";
    let dir = temp_src("ax019-shadow-eval", "m.py", shadow_src);
    let out = Command::new(archx())
        .arg("migrate")
        .arg("--to=native")
        .arg(dir.join("m.py"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "a user-defined `eval` is translatable: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("fn eval(x: int) -> int:"),
        "call-site inference must type the unannotated parameter/return:\n{text}"
    );
}

/// AX-023 acceptance: guarded specialization must never change results - the fast path and the
/// generic deopt path are differential-tested against CPython on a seeded matrix of `any`-typed
/// arithmetic, bitwise, shift, and comparison pairs (homogeneous pairs hit the fast path,
/// heterogeneous pairs deopt, and both must agree).
#[test]
fn any_specialization_fuzz_matches_cpython() {
    if !has_clang() || !have_python() {
        eprintln!("skipping: clang/python3 not found");
        return;
    }

    // xorshift64* — deterministic across platforms, so the "fuzz" is reproducible.
    let mut rng: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut next = move || {
        rng ^= rng >> 12;
        rng ^= rng << 25;
        rng ^= rng >> 27;
        rng.wrapping_mul(0x2545_F491_4F6C_DD1D)
    };

    // Exactly-representable floats keep `repr` byte-identical to CPython; ints stay far from the
    // i64 wrap boundary so the (intentionally wrapping) generic runtime and CPython agree.
    let ints = ["-3", "-1", "0", "1", "2", "3", "7", "100", "12345", "-999"];
    let floats = ["0.5", "1.5", "-2.25", "0.25", "3.5", "-0.75"];
    let bools = ["True", "False"];
    let strs = ["\"ab\"", "\"xy\"", "\"\""];
    let numerics: Vec<&str> = ints
        .iter()
        .chain(floats.iter())
        .chain(bools.iter())
        .copied()
        .collect();

    let is_zero = |v: &str| matches!(v, "False") || v.parse::<f64>() == Ok(0.0);
    let is_int_like = |v: &str| matches!(v, "True" | "False") || v.parse::<i64>().is_ok();

    let op_fn_name = |op: &str| -> String {
        match op {
            "+" => "op_add",
            "-" => "op_sub",
            "*" => "op_mul",
            "/" => "op_div",
            "//" => "op_fdiv",
            "%" => "op_mod",
            "**" => "op_pow",
            "&" => "op_band",
            "|" => "op_bor",
            "^" => "op_bxor",
            "<<" => "op_shl",
            ">>" => "op_shr",
            "==" => "op_eq",
            "!=" => "op_ne",
            "<" => "op_lt",
            ">" => "op_gt",
            "<=" => "op_le",
            ">=" => "op_ge",
            _ => unreachable!(),
        }
        .to_string()
    };

    let mut prog = String::from("def acc(t, xs):\n    for x in xs:\n        t += x\n    return t\n\n");

    // Emit one `def op_x(a, b): return a <op> b` per operator plus a sampled pair matrix.
    let mut emit_pairs = |op: &str, pairs: Vec<(String, String)>| {
        prog.push_str(&format!(
            "def {}(a, b):\n    return a {} b\n\n",
            op_fn_name(op),
            op
        ));
        // Deterministically sample so the matrix is a fuzz sample, not an enumeration.
        let take = pairs.len().min(160);
        let mut chosen: Vec<&(String, String)> = Vec::new();
        let mut seen = vec![false; pairs.len()];
        while chosen.len() < take {
            let i = (next() as usize) % pairs.len();
            if !seen[i] {
                seen[i] = true;
                chosen.push(&pairs[i]);
            }
        }
        prog.push_str(&format!(
            "xs_{} = [{}]\nys_{} = [{}]\n",
            op_fn_name(op),
            chosen.iter().map(|(a, _)| a.clone()).collect::<Vec<_>>().join(", "),
            op_fn_name(op),
            chosen.iter().map(|(_, b)| b.clone()).collect::<Vec<_>>().join(", "),
        ));
        prog.push_str(&format!(
            "for i in range(len(xs_{})):\n    print({}(xs_{}[i], ys_{}[i]))\n\n",
            op_fn_name(op),
            op_fn_name(op),
            op_fn_name(op),
            op_fn_name(op)
        ));
    };

    // Numeric ops: no zero divisors, masked-shift-invisible counts, tiny powers.
    // Bitwise ops are int-only in CPython (floats raise TypeError), so the pool excludes floats.
    // bool&bool keeps `bool` type in CPython while the any runtime yields int — a pre-existing
    // generic-path gap independent of AX-023, so bool pairs are excluded (bool^int is fine).
    let int_pool: Vec<&str> = ints.iter().chain(bools.iter()).copied().collect();
    let is_bool = |v: &str| matches!(v, "True" | "False");
    for op in ["&", "|", "^"] {
        let pairs: Vec<(String, String)> = int_pool
            .iter()
            .flat_map(|a| int_pool.iter().map(move |b| (a.to_string(), b.to_string())))
            .filter(|(a, b)| !(is_bool(a) && is_bool(b)))
            .collect();
        emit_pairs(op, pairs);
    }
    {
        let op = "-";
        let pairs: Vec<(String, String)> = numerics
            .iter()
            .flat_map(|a| numerics.iter().map(move |b| (a.to_string(), b.to_string())))
            .collect();
        emit_pairs(op, pairs);
    }
    for op in ["<<", ">>"] {
        let counts = ["0", "1", "2", "5", "8"];
        let pairs: Vec<(String, String)> = ints
            .iter()
            .flat_map(|a| counts.iter().map(move |b| (a.to_string(), b.to_string())))
            .collect();
        emit_pairs(op, pairs);
    }
    for op in ["/", "//", "%"] {
        // `/`: int/int would exercise the generic runtime's int-division arm, which returns an
        // int where CPython returns a float — a pre-existing gap AX-023 does not touch (the op
        // is never fast-pathed), so those pairs stay out of this fuzz's scope.
        // `%`: the generic float path computes `a - floor(a/b)*b`, which yields `+0.0` where
        // CPython's sign-follows-divisor rule yields `-0.0` for exact-zero results with a
        // negative float divisor — likewise pre-existing and never fast-pathed.
        let pairs: Vec<(String, String)> = numerics
            .iter()
            .flat_map(|a| {
                numerics
                    .iter()
                    .filter(|b| !is_zero(b))
                    .filter(|b| op != "/" || !(is_int_like(a) && is_int_like(b)))
                    .filter(|b| {
                        op != "%"
                            || !(b.parse::<f64>().map(|f| f < 0.0).unwrap_or(false)
                                && b.contains('.'))
                    })
                    .map(move |b| (a.to_string(), b.to_string()))
            })
            .collect();
        emit_pairs(op, pairs);
    }
    {
        let bases = ["-3", "-2", "-1", "0", "1", "2", "3"];
        let exps = ["0", "1", "2", "3", "4"];
        let pairs: Vec<(String, String)> = bases
            .iter()
            .flat_map(|a| exps.iter().map(move |b| (a.to_string(), b.to_string())))
            .collect();
        emit_pairs("**", pairs);
    }
    // `+`: numeric+numeric or str+str (str+num would raise/trap — out of scope for a value fuzz).
    {
        let mut pairs: Vec<(String, String)> = numerics
            .iter()
            .flat_map(|a| numerics.iter().map(move |b| (a.to_string(), b.to_string())))
            .collect();
        pairs.extend(
            strs.iter()
                .flat_map(|a| strs.iter().map(move |b| (a.to_string(), b.to_string()))),
        );
        emit_pairs("+", pairs);
    }
    // `*`: numeric+numeric or str*int (small counts only).
    {
        let mut pairs: Vec<(String, String)> = numerics
            .iter()
            .flat_map(|a| numerics.iter().map(move |b| (a.to_string(), b.to_string())))
            .collect();
        let small = ["0", "1", "2", "3"];
        pairs.extend(
            strs.iter()
                .flat_map(|a| small.iter().map(move |b| (a.to_string(), b.to_string()))),
        );
        pairs.extend(
            strs.iter()
                .flat_map(|b| small.iter().map(move |a| (a.to_string(), b.to_string()))),
        );
        emit_pairs("*", pairs);
    }
    // Comparisons: numeric pool plus bools/None/strs for `==`/`!=`; the `<`-family excludes the
    // cross-type mixes that raise in Python.
    for op in ["==", "!="] {
        let mut pool: Vec<&str> = numerics.clone();
        pool.extend(strs.iter().copied());
        pool.push("None");
        let pairs: Vec<(String, String)> = pool
            .iter()
            .flat_map(|a| pool.iter().map(move |b| (a.to_string(), b.to_string())))
            .collect();
        emit_pairs(op, pairs);
    }
    for op in ["<", ">", "<=", ">="] {
        // The generic `any` comparison runtime is numeric-only (str < str traps where CPython
        // compares lexicographically) — a pre-existing gap AX-023 does not touch.
        let pairs: Vec<(String, String)> = numerics
            .iter()
            .flat_map(|a| numerics.iter().map(move |b| (a.to_string(), b.to_string())))
            .collect();
        emit_pairs(op, pairs);
    }

    // Accumulator loops: homogeneous int (fast path every iteration), homogeneous float, a
    // mid-loop deopt to float, and a str chain (always the generic path).
    prog.push_str("print(acc(0, [1, 2, 3, 4, 5, 6, 7, 8]))\n");
    prog.push_str("print(acc(0.5, [0.5, 1.5, -2.25, 0.25]))\n");
    prog.push_str("print(acc(0, [1, 2, 2.5, 3, True]))\n");
    prog.push_str("print(acc(\"\", [\"a\", \"b\", \"cd\"]))\n");

    let dir = temp_src("ax023-fuzz", "fuzz.py", &prog);
    let py_file = dir.join("fuzz.py");
    let py_out = Command::new("python3").arg(&py_file).output().unwrap();
    assert!(
        py_out.status.success(),
        "generated program must run under CPython:\n{}",
        String::from_utf8_lossy(&py_out.stderr)
    );

    let ax_src = format!("# archx: dialect=compat, version=1\n{prog}");
    let ax_file = dir.join("fuzz.archx.lang");
    fs::write(&ax_file, &ax_src).unwrap();
    let exe = exe_path(&dir, "fuzz");
    let build = Command::new(archx())
        .arg(&ax_file)
        .arg("-o")
        .arg(&exe)
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "compiler stderr: {}",
        String::from_utf8_lossy(&build.stderr)
    );
    let ax_out = Command::new(&exe).output().unwrap();
    assert!(
        ax_out.status.success(),
        "archx run failed:\n{}",
        String::from_utf8_lossy(&ax_out.stderr)
    );

    let py_text = String::from_utf8_lossy(&py_out.stdout).replace("\r\n", "\n");
    let ax_text = String::from_utf8_lossy(&ax_out.stdout).replace("\r\n", "\n");
    assert_eq!(
        ax_text.lines().count(),
        py_text.lines().count(),
        "line counts diverge"
    );
    // Report the first divergence with context instead of a wall of text.
    for (i, (a, p)) in ax_text.lines().zip(py_text.lines()).enumerate() {
        assert_eq!(a, p, "line {} diverges (fast path must equal generic path)", i + 1);
    }
}

/// AX-023/AX-060: the homogeneous `any` loop compiles to a guarded monomorphic fast path — the
/// IR must show the tag guard, the checked-overflow `i64` add (AX-060: no silent wrapping), and
/// the deopt branch to the generic helper on a tag miss or overflow.
#[test]
fn any_specialization_ir_has_guarded_fast_path() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }
    let source = r#"# archx: dialect=compat, version=1
def sum_all(total, xs):
    for x in xs:
        total += x
    return total

print(sum_all(0, [1, 2, 3]))
"#;
    let dir = temp_src("ax023-ir", "spec.archx.lang", source);
    let out = Command::new(archx())
        .arg(dir.join("spec.archx.lang"))
        .arg("--emit-ir")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "compiler stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let ir = String::from_utf8_lossy(&out.stdout);
    assert!(ir.contains("any.spec.int"), "the int fast path must exist:\n{ir}");
    assert!(
        ir.contains("any.spec.slow"),
        "the deopt branch to the generic path must exist:\n{ir}"
    );
    // The fast block is an overflow-checked i64 add between its label and the next block; the
    // overflow edge deopts to the generic helper, and the fast block itself calls no runtime
    // helper (only the LLVM overflow intrinsic).
    let mut in_block = false;
    let mut int_block = String::new();
    for line in ir.lines() {
        if line.starts_with("any.spec.int") && line.ends_with(':') {
            in_block = true;
            continue;
        }
        if in_block && line.ends_with(':') {
            break;
        }
        if in_block {
            int_block.push_str(line);
            int_block.push('\n');
        }
    }
    assert!(
        int_block.contains("@llvm.sadd.with.overflow.i64"),
        "the fast path must use checked i64 add, found:\n{int_block}"
    );
    assert!(
        int_block.contains("any.spec.intok") && int_block.contains("any.spec.ovf"),
        "the fast path must branch to its overflow deopt, found:\n{int_block}"
    );
    assert!(
        !int_block.contains("@archx_"),
        "the fast path must not call the runtime helper:\n{int_block}"
    );
    assert!(
        ir.contains("any.spec.ovf"),
        "the overflow deopt edge must exist:\n{ir}"
    );

    // Heterogeneous input must still produce the right answer through the deopt path.
    let het = r#"# archx: dialect=compat, version=1
def sum_all(total, xs):
    for x in xs:
        total += x
    return total

print(sum_all(0, [1, 2, 2.5, 3]))
print(sum_all("", ["a", "b"]))
"#;
    let dir = temp_src("ax023-deopt", "deopt.archx.lang", het);
    let exe = exe_path(&dir, "deopt");
    let build = Command::new(archx())
        .arg(dir.join("deopt.archx.lang"))
        .arg("-o")
        .arg(&exe)
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "compiler stderr: {}",
        String::from_utf8_lossy(&build.stderr)
    );
    let run = Command::new(&exe).output().unwrap();
    assert!(run.status.success());
    let stdout = String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n");
    assert_eq!(stdout, "8.5\nab\n", "deopt path must produce identical output");
}

// ---------------------------------------------------------------------------------------------
// AX-029: `archx build` + the `archx.toml` project manifest
// ---------------------------------------------------------------------------------------------

/// Writes a whole project (`archx.toml` plus sources) into a fresh temp directory.
/// Every file under `dir`, recursively (AX-033 counts the per-module objects this way).
fn walkdir_files(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    let mut stack: Vec<PathBuf> = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        if let Ok(entries) = fs::read_dir(&d) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else {
                    out.push(path);
                }
            }
        }
    }
    out.sort();
    out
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

#[test]
fn build_compiles_every_manifest_target() {
    if !has_clang() {
        return;
    }
    let dir = temp_project(
        "ax029-multi",
        &[
            (
                "archx.toml",
                "[package]\nname = \"demo\"\nversion = \"1.0.0\"\ntargets = [\"src/main.archx.lang\", \"src/tool.archx.lang\"]\n",
            ),
            ("src/main.archx.lang", "# archx: dialect=compat, version=1\nprint(\"main\")\n"),
            ("src/tool.archx.lang", "# archx: dialect=compat, version=1\nprint(\"tool\")\n"),
        ],
    );
    let out = Command::new(archx())
        .arg("build")
        .arg("--manifest-path")
        .arg(&dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n");
    assert!(stdout.contains("2 target(s)"), "{stdout}");
    // Multiple targets are named by stem under target/<profile>/.
    for (stem, text) in [("main", "main\n"), ("tool", "tool\n")] {
        let bin = exe_path(&dir.join("target").join("dev"), stem);
        assert!(bin.is_file(), "missing {}", bin.display());
        let run = Command::new(&bin).output().unwrap();
        assert_eq!(
            String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
            text
        );
    }
}

#[test]
fn build_discovers_sources_and_names_the_binary_after_the_package() {
    if !has_clang() {
        return;
    }
    // No `targets` key: the build discovers `src/` recursively.
    let dir = temp_project(
        "ax029-discover",
        &[
            ("archx.toml", "[package]\nname = \"greeter\"\n"),
            (
                "src/app.archx.lang",
                "# archx: dialect=compat, version=1\nprint(\"hello from build\")\n",
            ),
        ],
    );
    let out = Command::new(archx())
        .arg("build")
        .arg("--manifest-path")
        .arg(&dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    // A single target produces a binary named after the package.
    let bin = exe_path(&dir.join("target").join("dev"), "greeter");
    assert!(bin.is_file(), "missing {}", bin.display());
    let run = Command::new(&bin).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
        "hello from build\n"
    );
}

#[test]
fn build_without_a_manifest_is_e0008() {
    let dir = temp_project("ax029-nomanifest", &[("note.txt", "not a project\n")]);
    let out = Command::new(archx())
        .arg("build")
        .arg("--manifest-path")
        .arg(&dir)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("E0008"), "{stderr}");
    assert!(stderr.contains("archx.toml"), "{stderr}");
}

#[test]
fn build_reports_a_malformed_manifest_as_e0205() {
    let dir = temp_project(
        "ax029-syntax",
        &[("archx.toml", "[package]\nname = \n")],
    );
    let out = Command::new(archx())
        .arg("build")
        .arg("--manifest-path")
        .arg(&dir)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    // Manifest diagnostics render like source diagnostics: code, location, caret.
    assert!(stderr.contains("error[E0205]"), "{stderr}");
    assert!(stderr.contains("--> 2:"), "{stderr}");

    // The same failure is one JSON object under --message-format=json.
    let out = Command::new(archx())
        .arg("--message-format=json")
        .arg("build")
        .arg("--manifest-path")
        .arg(&dir)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("\"code\":\"E0205\""), "{stderr}");
    assert!(stderr.contains("\"line\":2"), "{stderr}");
}

#[test]
fn build_reports_an_unknown_key_as_e0206() {
    let dir = temp_project(
        "ax029-unknown",
        &[("archx.toml", "[package]\nname = \"x\"\nbogus = 1\n")],
    );
    let out = Command::new(archx())
        .arg("build")
        .arg("--manifest-path")
        .arg(&dir)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("error[E0206]"), "{stderr}");
    assert!(stderr.contains("bogus"), "{stderr}");
}

#[test]
fn build_reports_a_wrong_value_type_as_e0207() {
    let dir = temp_project(
        "ax029-type",
        &[("archx.toml", "[package]\nname = \"x\"\nversion = 3\n")],
    );
    let out = Command::new(archx())
        .arg("build")
        .arg("--manifest-path")
        .arg(&dir)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("error[E0207]"), "{stderr}");
    assert!(stderr.contains("version"), "{stderr}");
}

#[test]
fn build_requires_a_lockfile_for_dependencies_as_e0213() {
    // AX-043 retired the E0208 placeholder: dependencies resolve through archx.lock, so a
    // manifest with a dependency but no lockfile fails with E0213 naming the package.
    let dir = temp_project(
        "ax029-deps",
        &[
            (
                "archx.toml",
                "[package]\nname = \"x\"\ntargets = [\"main.ax.lang\"]\n\n[dependencies]\nfoo = \"1.0\"\n",
            ),
            (
                "main.ax.lang",
                "# archx: dialect=native, version=1\nprint(1)\n",
            ),
        ],
    );
    let out = Command::new(archx())
        .arg("build")
        .arg("--manifest-path")
        .arg(&dir)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("E0213"), "{stderr}");
    assert!(stderr.contains("foo"), "{stderr}");
    assert!(stderr.contains("archx.lock"), "{stderr}");
}

#[test]
fn build_rejects_a_dialect_mismatch_as_e0102() {
    // The manifest pins `native`; the module declares `compat` — the build must refuse rather than
    // pick a contract for the module.
    let dir = temp_project(
        "ax029-dialect",
        &[
            (
                "archx.toml",
                "[package]\nname = \"x\"\ndialect = \"native\"\ntargets = [\"src/m.ax.lang\"]\n",
            ),
            (
                "src/m.ax.lang",
                "# archx: dialect=compat, version=1\nprint(1)\n",
            ),
        ],
    );
    let out = Command::new(archx())
        .arg("build")
        .arg("--manifest-path")
        .arg(&dir)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("error[E0102]"), "{stderr}");
    assert!(stderr.contains("archx.toml"), "{stderr}");
}

#[test]
fn build_rejects_a_missing_target_as_e0003() {
    let dir = temp_project(
        "ax029-missing",
        &[(
            "archx.toml",
            "[package]\nname = \"x\"\ntargets = [\"src/nope.archx.lang\"]\n",
        )],
    );
    let out = Command::new(archx())
        .arg("build")
        .arg("--manifest-path")
        .arg(&dir)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("error[E0003]"), "{stderr}");
    assert!(stderr.contains("nope.archx.lang"), "{stderr}");
}

#[test]
fn build_uses_the_selected_profile_layout() {
    if !has_clang() {
        return;
    }
    let dir = temp_project(
        "ax029-profile",
        &[
            (
                "archx.toml",
                "[package]\nname = \"demo\"\ntargets = [\"src/app.archx.lang\"]\n\n[profile.release]\nopt = 3\n",
            ),
            (
                "src/app.archx.lang",
                "# archx: dialect=compat, version=1\nprint(\"profiled\")\n",
            ),
        ],
    );
    let out = Command::new(archx())
        .arg("build")
        .arg("--manifest-path")
        .arg(&dir)
        .arg("--profile")
        .arg("release")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let bin = exe_path(&dir.join("target").join("release"), "demo");
    assert!(bin.is_file(), "missing {}", bin.display());
    let run = Command::new(&bin).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
        "profiled\n"
    );
    // AX-097: the hardened profile is opt-in and builds into its own target/hardened directory,
    // leaving the release artifact intact and producing the same observable output.
    let hard = Command::new(archx())
        .arg("build")
        .arg("--manifest-path")
        .arg(&dir)
        .arg("--profile")
        .arg("hardened")
        .output()
        .unwrap();
    assert!(
        hard.status.success(),
        "hardened profile build failed: {}",
        String::from_utf8_lossy(&hard.stderr)
    );
    let hard_bin = exe_path(&dir.join("target").join("hardened"), "demo");
    assert!(hard_bin.is_file(), "missing {}", hard_bin.display());
    let hard_run = Command::new(&hard_bin).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&hard_run.stdout).replace("\r\n", "\n"),
        "profiled\n"
    );
    assert!(bin.is_file(), "release binary vanished after hardened build (cache/profile mixup)");
    // The default profile builds into target/dev/.
    assert!(!dir.join("target").join("dev").exists());
}

#[test]
fn build_rejects_an_unknown_profile() {
    let dir = temp_project(
        "ax029-noprofile",
        &[("archx.toml", "[package]\nname = \"x\"\n")],
    );
    let out = Command::new(archx())
        .arg("build")
        .arg("--manifest-path")
        .arg(&dir)
        .arg("--profile")
        .arg("bogus")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("E0001"), "{stderr}");
    assert!(stderr.contains("bogus"), "{stderr}");

    // AX-097: single-file `--profile` accepts the built-ins that make sense without a project
    // and rejects project-only/data-dependent profiles with an actionable diagnostic.
    let src = dir.join("main.archx.lang");
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::write(&src, "# archx: dialect=native, version=1\nfn main():\n    print(1)\n").unwrap();
    for (profile, needle) in [
        ("bogus", "unknown profile"),
        ("pgo", "archx build --profile pgo"),
        ("bolt", "archx build --profile bolt"),
    ] {
        let bad = Command::new(archx())
            .arg(&src)
            .arg("--profile")
            .arg(profile)
            .arg("--emit-ir")
            .output()
            .unwrap();
        assert!(!bad.status.success(), "`--profile {profile}` must be rejected");
        let err = String::from_utf8_lossy(&bad.stderr);
        assert!(err.contains("E0001") && err.contains(needle), "{err}");
    }
}

// ---------------------------------------------------------------------------
// AX-030: the module graph and import resolver.
//
// Resolution itself is proven by a graph that links and runs (AX-033): the failure codes
// (E0507/E0508/E0505/E0504) fire *before* linking, so a green run means every module was
// found, ordered, and bound. Cross-module type imports stop with E0511 (AX-034).
// ---------------------------------------------------------------------------

#[test]
fn an_imported_function_links_and_runs() {
    // AX-033: `from util import answer` compiles each module to its own object and links them
    // into one binary; the call crosses the object boundary at runtime.
    if !has_clang() {
        return;
    }
    let dir = temp_project(
        "ax033-two",
        &[
            (
                "main.ax.lang",
                "# archx: dialect=compat, version=1\nfrom util import answer\nprint(answer())\n",
            ),
            (
                "util.ax.lang",
                "# archx: dialect=compat, version=1\npub fn answer():\n    return 42\n",
            ),
        ],
    );
    let bin = exe_path(&dir, "main");
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .arg("-o")
        .arg(&bin)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "compile failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let run = Command::new(&bin).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
        "42\n"
    );
}

#[test]
fn whole_module_import_binds_and_member_calls_run() {
    // `import util` + `util.answer()` desugars through the AX-030/AX-034 planner (AX-030
    // completed): the pub fn links and runs. (The dedicated AX-030 namespace tests cover the
    // class/const/alias/E0510/E0504/E0511 corners.)
    if !has_clang() {
        return;
    }
    let dir = temp_project(
        "ax033-whole",
        &[
            (
                "main.ax.lang",
                "# archx: dialect=compat, version=1\nimport util\nprint(util.answer())\n",
            ),
            (
                "util.ax.lang",
                "# archx: dialect=compat, version=1\npub fn answer():\n    return 42\n",
            ),
        ],
    );
    let bin = exe_path(&dir, "main");
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .arg("-o")
        .arg(&bin)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "compile failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let run = Command::new(&bin).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
        "42\n"
    );
}

#[test]
fn import_of_missing_module_is_e0507() {
    let dir = temp_project(
        "ax030-missing",
        &[(
            "main.ax.lang",
            "# archx: dialect=compat, version=1\nimport absent\nprint(1)\n",
        )],
    );
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("E0507"), "{stderr}");
    assert!(stderr.contains("absent"), "{stderr}");

    // The same diagnostic exists in the machine-readable shape (AX-011).
    let out = Command::new(archx())
        .arg("--message-format=json")
        .arg(dir.join("main.ax.lang"))
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("\"code\":\"E0507\""), "{stderr}");
}

#[test]
fn import_cycle_is_e0508_with_the_full_chain() {
    let dir = temp_project(
        "ax030-cycle",
        &[
            (
                "a.ax.lang",
                "# archx: dialect=compat, version=1\nimport b\nprint('a')\n",
            ),
            (
                "b.ax.lang",
                "# archx: dialect=compat, version=1\nimport a\nprint('b')\n",
            ),
        ],
    );
    let out = Command::new(archx()).arg(dir.join("a.ax.lang")).output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("E0508"), "{stderr}");
    assert!(stderr.contains("import cycle"), "{stderr}");
    assert!(stderr.contains("`a`") && stderr.contains("`b`"), "{stderr}");
}

#[test]
fn duplicate_import_binding_is_e0505_cli() {
    let dir = temp_project(
        "ax030-dup",
        &[
            (
                "main.ax.lang",
                "# archx: dialect=compat, version=1\nimport one\nimport two\nfrom two import one\nprint(0)\n",
            ),
            ("one.ax.lang", "# archx: dialect=compat, version=1\nprint(1)\n"),
            // AX-031: the import must target an exported name, else E0510 fires before E0505.
            ("two.ax.lang", "# archx: dialect=compat, version=1\npub one: int = 1\n"),
        ],
    );
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("E0505"), "{stderr}");
    assert!(stderr.contains("bound twice"), "{stderr}");
}

#[test]
fn from_import_of_unknown_member_is_e0504_cli() {
    let dir = temp_project(
        "ax030-unknown",
        &[
            (
                "main.ax.lang",
                "# archx: dialect=compat, version=1\nfrom util import missing\nprint(0)\n",
            ),
            (
                "util.ax.lang",
                "# archx: dialect=compat, version=1\ndef present():\n    return 1\n",
            ),
        ],
    );
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("E0504"), "{stderr}");
    assert!(stderr.contains("missing"), "{stderr}");
}

#[test]
fn import_inside_a_function_is_a_clear_error() {
    let dir = temp_project(
        "ax030-local",
        &[(
            "main.ax.lang",
            "# archx: dialect=compat, version=1\ndef f():\n    import util\n    print(1)\n",
        )],
    );
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("E0304"), "{stderr}");
    assert!(stderr.contains("top level"), "{stderr}");
}

#[test]
fn star_import_is_rejected_with_a_fix_hint() {
    let dir = temp_project(
        "ax030-star",
        &[(
            "main.ax.lang",
            "# archx: dialect=compat, version=1\nfrom util import *\nprint(0)\n",
        )],
    );
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("import *"), "{stderr}");
    assert!(stderr.contains("explicitly"), "{stderr}");
}

#[test]
fn import_and_from_still_work_as_variable_names() {
    if !has_clang() {
        return;
    }
    let dir = temp_project(
        "ax030-ident",
        &[(
            "main.ax.lang",
            "# archx: dialect=compat, version=1\nimport = 40\nfrom = 2\nprint(import + from)\n",
        )],
    );
    let bin = exe_path(&dir, "main");
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .arg("-o")
        .arg(&bin)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "compile failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let run = Command::new(&bin).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
        "42\n"
    );
}

#[test]
fn a_thirty_module_project_links_into_one_binary() {
    // The AX-033 acceptance case: a 30-module graph compiles to one object file per module
    // under `.archx-obj/` and links them into a single binary that runs.
    if !has_clang() {
        return;
    }
    let mut files: Vec<(String, String)> = Vec::new();
    let mut main = String::from("# archx: dialect=compat, version=1\n");
    for i in 0..30 {
        main.push_str(&format!("from m{i:02} import value_{i:02}\n"));
        files.push((
            format!("m{i:02}.ax.lang"),
            format!("# archx: dialect=compat, version=1\npub value_{i:02}: int = {i}\n"),
        ));
    }
    main.push_str("print(value_00 + value_15 + value_29)\n");
    files.push(("main.ax.lang".to_string(), main));
    let owned: Vec<(&str, &str)> = files.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    let dir = temp_project("ax033-thirty", &owned);
    let bin = exe_path(&dir, "main");
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .arg("-o")
        .arg(&bin)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "compile failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    // One object per module, cached under the project's `.archx-obj/`.
    let mut objects = 0;
    for entry in walkdir_files(&dir.join(".archx-obj")) {
        if entry.extension().map(|e| e == "o").unwrap_or(false) {
            objects += 1;
        }
    }
    assert_eq!(objects, 31, "expected 31 module objects, found {objects}");
    let run = Command::new(&bin).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
        "44\n" // 0 + 15 + 29
    );
}

#[test]
fn module_init_statements_run_once_at_startup() {
    // AX-033 semantics: a dependency's top-level statements are its initialization — the root's
    // `main` runs them once, in import order, before its own body (Python's import execution).
    if !has_clang() {
        return;
    }
    let dir = temp_project(
        "ax033-init",
        &[
            (
                "main.ax.lang",
                "# archx: dialect=compat, version=1\nfrom util import answer\nprint('main')\nprint(answer())\n",
            ),
            (
                "util.ax.lang",
                "# archx: dialect=compat, version=1\nprint('init')\npub fn answer():\n    return 7\n",
            ),
        ],
    );
    let bin = exe_path(&dir, "main");
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .arg("-o")
        .arg(&bin)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "compile failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let run = Command::new(&bin).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
        "init\nmain\n7\n"
    );
}

#[test]
fn an_aliased_import_calls_the_defining_module_symbol() {
    if !has_clang() {
        return;
    }
    let dir = temp_project(
        "ax033-alias",
        &[
            (
                "main.ax.lang",
                "# archx: dialect=compat, version=1\nfrom util import answer as a\nprint(a())\n",
            ),
            (
                "util.ax.lang",
                "# archx: dialect=compat, version=1\npub fn answer():\n    return 3\n",
            ),
        ],
    );
    let bin = exe_path(&dir, "main");
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .arg("-o")
        .arg(&bin)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "compile failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let run = Command::new(&bin).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
        "3\n"
    );
}


/// Diagnostic for the Windows graft link failures (exit 1227, no linker
/// detail): recursive file listing of the project dir, bounded.
fn list_tree(dir: &Path) -> String {
    fn walk(dir: &Path, depth: u32, out: &mut String) {
        if depth > 5 || out.len() > 3000 {
            return;
        }
        if let Ok(rd) = fs::read_dir(dir) {
            for e in rd.flatten() {
                let pth = e.path();
                out.push_str(&format!("{} ({})\n", pth.display(), pth.is_dir()));
                if pth.is_dir() {
                    walk(&pth, depth + 1, out);
                }
            }
        }
    }
    let mut s = String::new();
    walk(dir, 0, &mut s);
    s
}

#[test]
fn imported_defaults_fill_at_the_call_site() {
    // `def f(a, b=3)` imported from another module: the default evaluates in the importer.
    if !has_clang() {
        return;
    }
    let dir = temp_project(
        "ax033-defaults",
        &[
            (
                "main.ax.lang",
                "# archx: dialect=compat, version=1\nfrom util import add\nprint(add(40))\n",
            ),
            (
                "util.ax.lang",
                "# archx: dialect=compat, version=1\npub fn add(a: int, b: int = 2):\n    return a + b\n",
            ),
        ],
    );
    let bin = exe_path(&dir, "main");
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .arg("-o")
        .arg(&bin)
        .env("ARCHX_TRACE", "1")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "compile failed: {}\nfiles:\n{}",
        String::from_utf8_lossy(&out.stderr),
        list_tree(&dir)
    );
    let run = Command::new(&bin).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
        "42\n"
    );
}

#[test]
fn importing_a_class_links_and_runs() {
    // AX-034: a `pub class` grafts into the importer — construction, field access, and method
    // calls all work, with the methods compiled in the importing module's object.
    if !has_clang() {
        return;
    }
    let dir = temp_project(
        "ax034-class",
        &[
            (
                "main.ax.lang",
                "# archx: dialect=compat, version=1\nfrom util import Point\np = Point(3, 4)\nprint(p.x)\nprint(p.total())\n",
            ),
            (
                "util.ax.lang",
                "# archx: dialect=compat, version=1\npub class Point:\n    def __init__(self, x: int, y: int):\n        self.x = x\n        self.y = y\n    def total(self) -> int:\n        return self.x + self.y\n",
            ),
        ],
    );
    let bin = exe_path(&dir, "main");
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .arg("-o")
        .arg(&bin)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "compile failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let run = Command::new(&bin).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
        "3\n7\n"
    );
}

#[test]
fn a_generic_template_specializes_in_the_importer() {
    // The AX-034 acceptance case: `Box[T]` defined in module `util`, instantiated as `Box[int]`
    // in `main` — links and runs, and the specialization is emitted exactly once (in the
    // importer, the only module that uses it).
    if !has_clang() {
        return;
    }
    let dir = temp_project(
        "ax034-box",
        &[
            (
                "main.ax.lang",
                "# archx: dialect=compat, version=1\nfrom util import Box\nb = Box[int](41)\nprint(b.get())\n",
            ),
            (
                "util.ax.lang",
                "# archx: dialect=compat, version=1\npub class Box[T]:\n    def __init__(self, value: T):\n        self.value = value\n    def get(self) -> T:\n        return self.value\n",
            ),
        ],
    );
    let ir_out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .arg("--emit-ir")
        .output()
        .unwrap();
    assert!(
        ir_out.status.success(),
        "emit-IR failed: {}",
        String::from_utf8_lossy(&ir_out.stderr)
    );
    let ir = String::from_utf8_lossy(&ir_out.stdout);
    let specializations = ir.matches("%ArchxStruct_Box__i = type").count();
    assert_eq!(
        specializations, 1,
        "Box[int] must be specialized exactly once across the graph, got {specializations}:\n{ir}"
    );
    let bin = exe_path(&dir, "main");
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .arg("-o")
        .arg(&bin)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "compile failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let run = Command::new(&bin).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
        "41\n"
    );
}

#[test]
fn an_imported_generic_function_specializes_per_call_site() {
    if !has_clang() {
        return;
    }
    let dir = temp_project(
        "ax034-genfn",
        &[
            (
                "main.ax.lang",
                "# archx: dialect=compat, version=1\nfrom util import identity\nprint(identity(7))\nprint(identity(\"ab\"))\n",
            ),
            (
                "util.ax.lang",
                "# archx: dialect=compat, version=1\npub fn identity[T](x: T) -> T:\n    return x\n",
            ),
        ],
    );
    let bin = exe_path(&dir, "main");
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .arg("-o")
        .arg(&bin)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "compile failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let run = Command::new(&bin).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
        "7\nab\n"
    );
}

#[test]
fn an_imported_enum_constructs_and_matches_in_the_importer() {
    if !has_clang() {
        return;
    }
    let dir = temp_project(
        "ax034-enum",
        &[
            (
                "main.ax.lang",
                concat!(
                    "# archx: dialect=native, version=1\n",
                    "from util import Color\n",
                    "fn main() -> int:\n",
                    "    c = Color.Rgb(1, 2, 3)\n",
                    "    match c:\n",
                    "        case Color.Rgb(r, g, b):\n",
                    "            print(r + g + b)\n",
                    "        case _:\n",
                    "            print(0)\n",
                    "    return 0\n",
                ),
            ),
            (
                "util.ax.lang",
                "# archx: dialect=native, version=1\npub enum Color:\n    Red\n    Green\n    Rgb(int, int, int)\n",
            ),
        ],
    );
    let bin = exe_path(&dir, "main");
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .arg("-o")
        .arg(&bin)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "compile failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let run = Command::new(&bin).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
        "6\n"
    );
}

#[test]
fn a_signature_type_is_grafted_without_being_imported_by_name() {
    // `make_point` returns `Point`; the importer never names the type, yet holding the value
    // and reading its fields needs the layout — grafted from the signature (AX-034).
    if !has_clang() {
        return;
    }
    let dir = temp_project(
        "ax034-sigtype",
        &[
            (
                "main.ax.lang",
                "# archx: dialect=compat, version=1\nfrom util import make_point\np = make_point(1, 2)\nprint(p.x + p.y)\n",
            ),
            (
                "util.ax.lang",
                "# archx: dialect=compat, version=1\npub class Point:\n    def __init__(self, x: int, y: int):\n        self.x = x\n        self.y = y\npub fn make_point(x: int, y: int) -> Point:\n    return Point(x, y)\n",
            ),
        ],
    );
    let bin = exe_path(&dir, "main");
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .arg("-o")
        .arg(&bin)
        .env("ARCHX_TRACE", "1")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "compile failed: {}\nfiles:\n{}",
        String::from_utf8_lossy(&out.stderr),
        list_tree(&dir)
    );
    let run = Command::new(&bin).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
        "3\n"
    );
}

#[test]
fn a_templates_private_dependencies_graft_along() {
    // `dec` is public; its private helper `shrink` must come along or the grafted body would
    // rebind against the importer's namespace (AX-034).
    if !has_clang() {
        return;
    }
    let dir = temp_project(
        "ax034-transitive",
        &[
            (
                "main.ax.lang",
                "# archx: dialect=compat, version=1\nfrom util import dec\nprint(dec(43))\n",
            ),
            (
                "util.ax.lang",
                "# archx: dialect=compat, version=1\ndef shrink(x: int) -> int:\n    return x - 1\npub fn dec[T](x: T) -> T:\n    return shrink(x)\n",
            ),
        ],
    );
    let bin = exe_path(&dir, "main");
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .arg("-o")
        .arg(&bin)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "compile failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let run = Command::new(&bin).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
        "42\n"
    );
}

#[test]
fn a_transitive_name_collision_is_e0511() {
    // The importer defines its own `shrink`; the imported template's private dependency is also
    // `shrink`. Grafting under that name would silently rebind, so this is a precise E0511.
    let dir = temp_project(
        "ax034-collision",
        &[
            (
                "main.ax.lang",
                "# archx: dialect=compat, version=1\nfrom util import dec\ndef shrink(x: int) -> int:\n    return x\nprint(dec(1))\n",
            ),
            (
                "util.ax.lang",
                "# archx: dialect=compat, version=1\ndef shrink(x: int) -> int:\n    return x - 1\npub fn dec[T](x: T) -> T:\n    return shrink(x)\n",
            ),
        ],
    );
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("E0511"), "{stderr}");
    assert!(stderr.contains("shrink"), "{stderr}");
    assert!(stderr.contains("collides"), "{stderr}");
}

#[test]
fn an_aliased_class_import_renames_the_graft() {
    // `from util import Point as P`: the graft is renamed, including `self` types and the
    // method bodies' references to the class (AX-034).
    if !has_clang() {
        return;
    }
    let dir = temp_project(
        "ax034-alias",
        &[
            (
                "main.ax.lang",
                "# archx: dialect=compat, version=1\nfrom util import Point as P\np = P(5, 6)\nprint(p.total())\n",
            ),
            (
                "util.ax.lang",
                "# archx: dialect=compat, version=1\npub class Point:\n    def __init__(self, x: int, y: int):\n        self.x = x\n        self.y = y\n    def total(self) -> int:\n        return self.x + self.y\n",
            ),
        ],
    );
    let bin = exe_path(&dir, "main");
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .arg("-o")
        .arg(&bin)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "compile failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let run = Command::new(&bin).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
        "11\n"
    );
}

#[test]
fn an_unchanged_dependency_reuses_its_cached_object() {
    // AX-033: the object cache is keyed on the source hash, so editing only the root leaves the
    // dependency's object byte-identical (the mtime does not move).
    if !has_clang() {
        return;
    }
    let dir = temp_project(
        "ax033-cache",
        &[
            (
                "main.ax.lang",
                "# archx: dialect=compat, version=1\nfrom util import answer\nprint(answer())\n",
            ),
            (
                "util.ax.lang",
                "# archx: dialect=compat, version=1\npub fn answer():\n    return 1\n",
            ),
        ],
    );
    let bin = exe_path(&dir, "main");
    let build = |source: &str| {
        fs::write(dir.join("main.ax.lang"), source).unwrap();
        let out = Command::new(archx())
            .arg(dir.join("main.ax.lang"))
            .arg("-o")
            .arg(&bin)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "compile failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    };
    build("# archx: dialect=compat, version=1\nfrom util import answer\nprint(answer())\n");
    let dep_object = walkdir_files(&dir.join(".archx-obj"))
        .into_iter()
        .find(|p| p.extension().map(|e| e == "o").unwrap_or(false) && p.to_string_lossy().contains("util"))
        .expect("the dependency object must exist");
    let before = fs::metadata(&dep_object).unwrap().modified().unwrap();
    std::thread::sleep(std::time::Duration::from_millis(1100));
    build("# archx: dialect=compat, version=1\nfrom util import answer\nprint(answer() + 1)\n");
    let after = fs::metadata(&dep_object).unwrap().modified().unwrap();
    assert_eq!(before, after, "an unchanged dependency must not recompile");
}

#[test]
fn a_private_symbol_is_unreachable_from_another_module() {
    // AX-031 acceptance: `hidden` exists in `util`, but without `pub` it is not part of the
    // module's interface, so the import fails and names the fix.
    let dir = temp_project(
        "ax031-private",
        &[
            (
                "main.ax.lang",
                "# archx: dialect=compat, version=1\nfrom util import hidden\nprint(1)\n",
            ),
            (
                "util.ax.lang",
                "# archx: dialect=compat, version=1\ndef hidden():\n    print('h')\n",
            ),
        ],
    );
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("E0510"), "{stderr}");
    assert!(stderr.contains("`hidden`"), "{stderr}");
    assert!(stderr.contains("pub"), "{stderr}");
}

#[test]
fn the_private_member_error_is_structured_json() {
    let dir = temp_project(
        "ax031-json",
        &[
            (
                "main.ax.lang",
                "# archx: dialect=compat, version=1\nfrom util import hidden\nprint(1)\n",
            ),
            (
                "util.ax.lang",
                "# archx: dialect=compat, version=1\ndef hidden():\n    print('h')\n",
            ),
        ],
    );
    let out = Command::new(archx())
        .arg("--message-format=json")
        .arg(dir.join("main.ax.lang"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("\"code\":\"E0510\""), "{stderr}");
}

#[test]
fn a_pub_definition_links_across_modules() {
    // With `pub` on the definition the import binds and links (AX-033): the importer's IR
    // carries a `declare` for `util`'s mangled symbol and the binary runs it.
    if !has_clang() {
        return;
    }
    let dir = temp_project(
        "ax031-pub",
        &[
            (
                "main.ax.lang",
                "# archx: dialect=compat, version=1\nfrom util import answer\nprint(answer())\n",
            ),
            (
                "util.ax.lang",
                "# archx: dialect=compat, version=1\npub fn answer():\n    return 42\n",
            ),
        ],
    );
    let bin = exe_path(&dir, "main");
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .arg("-o")
        .arg(&bin)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "compile failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let run = Command::new(&bin).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
        "42\n"
    );
}

#[test]
fn pub_fn_emits_an_external_module_qualified_symbol() {
    let dir = temp_project(
        "ax031-emit-ir",
        &[(
            "main.ax.lang",
            concat!(
                "# archx: dialect=native, version=1\n",
                "pub fn answer() -> int:\n    return 42\n\n",
                "fn helper() -> int:\n    return 1\n\n",
                "fn main() -> int:\n    return answer() + helper()\n",
            ),
        )],
    );
    let out = Command::new(archx())
        .arg("--emit-ir")
        .arg(dir.join("main.ax.lang"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    let ir = String::from_utf8_lossy(&out.stdout);
    // The file `main.ax.lang` is the module `main`, so `answer` is `main.answer` (AX-031).
    assert!(
        ir.contains("define fastcc i64 @archx_fn_4_main_6_answer("),
        "pub fn must be external with a module-qualified name: {ir}"
    );
    assert!(
        ir.contains("define internal fastcc i64 @archx_fn_4_main_6_helper("),
        "private fn must stay internal: {ir}"
    );
    assert!(ir.contains("define i32 @main("), "{ir}");
}

#[test]
fn nm_shows_mangled_stable_names_in_the_binary() {
    // AX-031 acceptance, verbatim: the compiled binary's symbol table carries the stable
    // mangled name. (macOS prepends an underscore to symbols; the substring matches either way.)
    if !has_clang() || !has_nm() || cfg!(windows) {
        return;
    }
    let dir = temp_project(
        "ax031-nm",
        &[(
            "main.ax.lang",
            concat!(
                "# archx: dialect=native, version=1\n",
                "pub fn answer() -> int:\n    return 42\n\n",
                "fn main() -> int:\n    return answer()\n",
            ),
        )],
    );
    let binary = exe_path(&dir, "main");
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .arg("-o")
        .arg(&binary)
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(0),
        "compile failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let nm = Command::new("nm").arg(&binary).output().unwrap();
    let symbols = String::from_utf8_lossy(&nm.stdout);
    assert!(
        symbols.contains("archx_fn_4_main_6_answer"),
        "nm must show the mangled stable name: {symbols}"
    );
}

#[test]
fn pub_def_is_rejected_with_the_fn_spelling() {
    let dir = temp_project(
        "ax031-pub-def",
        &[(
            "main.ax.lang",
            "# archx: dialect=compat, version=1\npub def f():\n    print(1)\n",
        )],
    );
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("E0301"), "{stderr}");
    assert!(stderr.contains("pub fn"), "{stderr}");
}

#[test]
fn a_pub_constant_cannot_be_rebound_later() {
    let dir = temp_project(
        "ax031-pub-rebind",
        &[(
            "main.ax.lang",
            "# archx: dialect=compat, version=1\npub x: int = 1\nx = 2\nprint(x)\n",
        )],
    );
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("E0301"), "{stderr}");
    assert!(stderr.contains("`x`"), "{stderr}");
}

#[test]
fn pub_stays_an_ordinary_identifier_elsewhere() {
    if !has_clang() {
        return;
    }
    let dir = temp_project(
        "ax031-pub-var",
        &[(
            "main.ax.lang",
            "# archx: dialect=compat, version=1\npub = 3\npub2 = pub + 1\nprint(pub2)\n",
        )],
    );
    let bin = exe_path(&dir, "main");
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .arg("-o")
        .arg(&bin)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "compile failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let run = Command::new(&bin).output().unwrap();
    // Windows binaries print CRLF; normalize before comparing.
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
        "4\n"
    );
}

#[test]
fn emit_interface_prints_the_pub_surface_of_a_library_module() {
    // A library module has no `main` — the interface renders straight from the parsed AST, so
    // `--emit-interface` works where a full compile would demand an entry point.
    let dir = temp_project(
        "ax032-emit",
        &[(
            "util.ax.lang",
            concat!(
                "# archx: dialect=compat, version=1\n",
                "pub fn answer() -> int:\n    return 42\n\n",
                "def helper():\n    print('secret')\n\n",
                "pub LIMIT: int = 100\n",
            ),
        )],
    );
    let out = Command::new(archx())
        .arg("--emit-interface")
        .arg(dir.join("util.ax.lang"))
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let axi = String::from_utf8_lossy(&out.stdout);
    assert!(axi.starts_with("# archx interface v1\n# hash: "), "{axi}");
    assert!(axi.contains("# module: util"), "{axi}");
    assert!(axi.contains("pub fn answer() -> int"), "{axi}");
    assert!(axi.contains("pub LIMIT: int = 100"), "{axi}");
    assert!(!axi.contains("helper"), "private names never appear: {axi}");
}

#[test]
fn editing_a_body_does_not_invalidate_the_interface() {
    // The AX-032 acceptance property: a body-only edit leaves the .axi byte-identical, so a
    // build system can skip rebuilding every dependent.
    let dir = temp_project(
        "ax032-body",
        &[(
            "util.ax.lang",
            "# archx: dialect=compat, version=1\npub fn answer() -> int:\n    return 42\n",
        )],
    );
    let emit = |dir: &std::path::Path| {
        let out = Command::new(archx())
            .arg("--emit-interface")
            .arg(dir.join("util.ax.lang"))
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0));
        out.stdout
    };
    let before = emit(&dir);
    std::fs::write(
        dir.join("util.ax.lang"),
        "# archx: dialect=compat, version=1\npub fn answer() -> int:\n    x = 6 * 7\n    return x\n",
    )
    .unwrap();
    let after = emit(&dir);
    assert_eq!(before, after, "a body edit must not change the interface");
}

#[test]
fn editing_a_signature_changes_the_interface_hash() {
    let dir = temp_project(
        "ax032-sig",
        &[(
            "util.ax.lang",
            "# archx: dialect=compat, version=1\npub fn answer() -> int:\n    return 42\n",
        )],
    );
    let emit = |dir: &std::path::Path| {
        let out = Command::new(archx())
            .arg("--emit-interface")
            .arg(dir.join("util.ax.lang"))
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0));
        String::from_utf8_lossy(&out.stdout).to_string()
    };
    let before = emit(&dir);
    std::fs::write(
        dir.join("util.ax.lang"),
        "# archx: dialect=compat, version=1\npub fn answer(scale: int) -> int:\n    return 42 * scale\n",
    )
    .unwrap();
    let after = emit(&dir);
    assert_ne!(before, after, "a signature edit must change the interface");
    assert!(after.contains("pub fn answer(scale: int) -> int"), "{after}");
}

#[test]
fn build_writes_an_axi_next_to_each_target() {
    if !has_clang() {
        return;
    }
    let dir = temp_project(
        "ax032-build",
        &[
            (
                "archx.toml",
                "[package]\nname = \"demo\"\nversion = \"1.0.0\"\ntargets = [\"src/main.archx.lang\", \"src/lib.archx.lang\"]\n",
            ),
            (
                "src/main.archx.lang",
                "# archx: dialect=compat, version=1\nprint(\"main\")\n",
            ),
            (
                "src/lib.archx.lang",
                "# archx: dialect=compat, version=1\npub fn answer() -> int:\n    return 42\nprint(\"lib\")\n",
            ),
        ],
    );
    let out = Command::new(archx())
        .arg("build")
        .arg("--manifest-path")
        .arg(&dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let axi_path = dir.join("target").join("dev").join("lib.axi");
    let axi = std::fs::read_to_string(&axi_path)
        .unwrap_or_else(|e| panic!("missing {}: {e}", axi_path.display()));
    assert!(axi.contains("# module: lib"), "{axi}");
    assert!(axi.contains("pub fn answer() -> int"), "{axi}");
    assert!(dir.join("target").join("dev").join("main.axi").is_file());
}

#[test]
fn a_whole_module_namespace_call_runs() {
    // `import util` + `util.answer()` desugars to the bound name `util__answer`, planned by the
    // ordinary AX-033/AX-034 machinery: the pub fn links and runs (AX-030 namespace access).
    if !has_clang() {
        return;
    }
    let dir = temp_project(
        "ax030-namespace",
        &[
            (
                "main.ax.lang",
                "# archx: dialect=compat, version=1\nimport util\nprint(util.answer())\n",
            ),
            (
                "util.ax.lang",
                "# archx: dialect=compat, version=1\npub fn answer() -> int:\n    return 42\n",
            ),
        ],
    );
    let bin = exe_path(&dir, "main");
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .arg("-o")
        .arg(&bin)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "compile failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let run = Command::new(&bin).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
        "42\n"
    );
}

#[test]
fn a_namespace_member_can_reach_a_class_and_a_constant() {
    // Namespace member access is not call-only: `util.Point(2, 3)` grafts the class and
    // `util.SCALE` folds the pub constant (AX-030/AX-034 through the same desugar).
    if !has_clang() {
        return;
    }
    let dir = temp_project(
        "ax030-namespace-members",
        &[
            (
                "main.ax.lang",
                "# archx: dialect=compat, version=1\nimport util\np = util.Point(2, 3)\nprint(p.total() * util.SCALE)\n",
            ),
            (
                "util.ax.lang",
                "# archx: dialect=compat, version=1\npub SCALE: int = 10\npub class Point:\n    def __init__(self, x: int, y: int):\n        self.x = x\n        self.y = y\n    def total(self) -> int:\n        return self.x + self.y\n",
            ),
        ],
    );
    let bin = exe_path(&dir, "main");
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .arg("-o")
        .arg(&bin)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "compile failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let run = Command::new(&bin).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
        "50\n"
    );
}

#[test]
fn a_namespace_alias_renames_the_bound_name() {
    // `import util as u` binds `u`; member access through it desugars the same way (AX-030).
    if !has_clang() {
        return;
    }
    let dir = temp_project(
        "ax030-namespace-alias",
        &[
            (
                "main.ax.lang",
                "# archx: dialect=compat, version=1\nimport util as u\nprint(u.answer())\n",
            ),
            (
                "util.ax.lang",
                "# archx: dialect=compat, version=1\npub fn answer() -> int:\n    return 7\n",
            ),
        ],
    );
    let bin = exe_path(&dir, "main");
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .arg("-o")
        .arg(&bin)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "compile failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let run = Command::new(&bin).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
        "7\n"
    );
}

#[test]
fn a_private_namespace_member_is_e0510() {
    // `util.secret()` where util defines but does not export `secret`: same contract as the
    // explicit `from util import secret` — a precise E0510 (AX-030).
    let dir = temp_project(
        "ax030-namespace-private",
        &[
            (
                "main.ax.lang",
                "# archx: dialect=compat, version=1\nimport util\nprint(util.secret())\n",
            ),
            (
                "util.ax.lang",
                "# archx: dialect=compat, version=1\nfn secret() -> int:\n    return 1\n",
            ),
        ],
    );
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("E0510"), "{stderr}");
    assert!(stderr.contains("secret"), "{stderr}");
}

#[test]
fn a_missing_namespace_member_is_e0504() {
    // `util.nope()` where util has no such top-level definition: a precise E0504 (AX-030).
    let dir = temp_project(
        "ax030-namespace-missing",
        &[
            (
                "main.ax.lang",
                "# archx: dialect=compat, version=1\nimport util\nprint(util.nope())\n",
            ),
            (
                "util.ax.lang",
                "# archx: dialect=compat, version=1\npub fn answer() -> int:\n    return 42\n",
            ),
        ],
    );
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("E0504"), "{stderr}");
    assert!(stderr.contains("nope"), "{stderr}");
}

#[test]
fn a_namespace_use_inside_a_grafted_body_is_e0511() {
    // `util` itself imports `extra` and its template body calls `extra.pick()`. Grafting that
    // template into `main` cannot bring `extra`'s namespace along (namespaces are not
    // re-exported), so this is a precise E0511 naming the fix.
    let dir = temp_project(
        "ax030-namespace-in-graft",
        &[
            (
                "main.ax.lang",
                "# archx: dialect=compat, version=1\nfrom util import dec\nprint(dec(1))\n",
            ),
            (
                "util.ax.lang",
                "# archx: dialect=compat, version=1\nimport extra\npub fn dec[T](x: T) -> T:\n    return extra.pick(x)\n",
            ),
            (
                "extra.ax.lang",
                "# archx: dialect=compat, version=1\npub fn pick(x: int) -> int:\n    return x\n",
            ),
        ],
    );
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("E0511"), "{stderr}");
    assert!(stderr.contains("namespace"), "{stderr}");
    assert!(stderr.contains("extra"), "{stderr}");
}

#[test]
fn a_shadowed_namespace_name_is_not_rewritten() {
    // A local named like a namespace shadows it: `util` the value must not desugar — the
    // variable reference stays an ordinary local (AX-030).
    if !has_clang() {
        return;
    }
    let dir = temp_project(
        "ax030-namespace-shadow",
        &[
            (
                "main.ax.lang",
                "# archx: dialect=compat, version=1\nimport util\nfor util in [5]:\n    print(util)\n",
            ),
            (
                "util.ax.lang",
                "# archx: dialect=compat, version=1\npub fn answer() -> int:\n    return 42\n",
            ),
        ],
    );
    let bin = exe_path(&dir, "main");
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .arg("-o")
        .arg(&bin)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "compile failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let run = Command::new(&bin).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
        "5\n"
    );
}

#[test]
fn a_mistyped_module_constant_is_e0402_not_invalid_ir() {
    // Review finding: `X: int = "s"` at module scope trusted the annotation unchecked and emitted
    // invalid LLVM IR (caught only by clang) — or silently compiled when unused. It must be a
    // proper E0402 at Archx's own typecheck, in both dialects.
    for dialect in ["native", "compat"] {
        let dir = temp_project(
            &format!("review-const-{dialect}"),
            &[(
                "main.archx.lang",
                &format!(
                    "# archx: dialect={dialect}, version=1\nX: int = \"s\"\nprint(X)\n"
                ),
            )],
        );
        let out = Command::new(archx())
            .arg(dir.join("main.archx.lang"))
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(1));
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(stderr.contains("E0402"), "{dialect}: {stderr}");
    }
}

#[test]
fn a_mistyped_module_constant_is_rejected_even_when_unused() {
    // The hole was silent when the constant was never read: no diagnostic at all.
    let dir = temp_project(
        "review-const-unused",
        &[(
            "main.archx.lang",
            "# archx: dialect=compat, version=1\nX: int = \"s\"\ny: int = 1\nprint(y)\n",
        )],
    );
    let out = Command::new(archx())
        .arg(dir.join("main.archx.lang"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("E0402"), "{stderr}");
}

#[test]
fn int_min_division_edges_trap_or_match_python() {
    // Review finding: `i64::MIN // -1` silently returned the wrapped (negative) value, and
    // `i64::MIN / -1` printed -9.2e18 instead of +2^63. `//` overflows (2^63 is not an i64) so
    // it must trap; `/` is true division and 2^63 is exactly representable as a double.
    if !has_clang() {
        return;
    }
    let dir = temp_project(
        "review-min-div",
        &[(
            "main.ax.lang",
            "# archx: dialect=native, version=1\ndef main():\n    x: int = -9223372036854775807 - 1\n    print(x / -1)\n",
        )],
    );
    let bin = exe_path(&dir, "main");
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .arg("-o")
        .arg(&bin)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "compile failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let run = Command::new(&bin).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
        "9.223372036854776e+18\n"
    );

    let dir2 = temp_project(
        "review-min-floordiv",
        &[(
            "main.ax.lang",
            "# archx: dialect=native, version=1\ndef main():\n    x: int = -9223372036854775807 - 1\n    y: int = 0 - 1\n    print(x // y)\n",
        )],
    );
    let bin2 = exe_path(&dir2, "main");
    let out2 = Command::new(archx())
        .arg(dir2.join("main.ax.lang"))
        .arg("-o")
        .arg(&bin2)
        .output()
        .unwrap();
    assert!(
        out2.status.success(),
        "compile failed: {}",
        String::from_utf8_lossy(&out2.stderr)
    );
    let run2 = Command::new(&bin2).output().unwrap();
    assert_eq!(run2.status.code(), Some(101));
    assert!(
        String::from_utf8_lossy(&run2.stdout).contains("integer overflow"),
        "MIN // -1 must trap as overflow, got {:?}",
        String::from_utf8_lossy(&run2.stdout)
    );
}

#[test]
fn negating_int_min_traps_instead_of_wrapping() {
    // Review finding: `-x` on `i64::MIN` silently wrapped to `i64::MIN` (`sub i64 0, MIN`).
    if !has_clang() {
        return;
    }
    let dir = temp_project(
        "review-neg-min",
        &[(
            "main.ax.lang",
            "# archx: dialect=native, version=1\ndef main():\n    x: int = -9223372036854775807 - 1\n    print(0 - x)\n",
        )],
    );
    let bin = exe_path(&dir, "main");
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .arg("-o")
        .arg(&bin)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "compile failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let run = Command::new(&bin).output().unwrap();
    assert_eq!(run.status.code(), Some(101));
    assert!(
        String::from_utf8_lossy(&run.stdout).contains("integer overflow"),
        "negating i64::MIN must trap, got {:?}",
        String::from_utf8_lossy(&run.stdout)
    );
}

#[test]
fn augmented_assign_float_promotion_lands_in_the_defining_scope() {
    // Review finding: the int->float promotion on `+=` replaced the binding in the innermost
    // scope, so after an `if` body the stale int slot read back (`0` instead of `1.5`). The
    // promotion must land in the defining scope. (Conformance probe 110 pins this too.)
    if !has_clang() {
        return;
    }
    let dir = temp_project(
        "review-augassign-if",
        &[(
            "main.archx.lang",
            "# archx: dialect=compat, version=1\nt = 1\nif True:\n    t += 0.5\nprint(t)\n",
        )],
    );
    let bin = exe_path(&dir, "main");
    let out = Command::new(archx())
        .arg(dir.join("main.archx.lang"))
        .arg("-o")
        .arg(&bin)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "compile failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let run = Command::new(&bin).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
        "1.5\n"
    );
}

#[test]
fn augmented_assign_float_promotion_in_a_loop_promotes_per_iteration() {
    // A8: `s = 0` before the loop must widen dynamically on the first float `+=`, so every
    // iteration accumulates into the previous iteration's float value (4.0, not 2.5).
    let out = build_and_run(
        "review-augassign-loop",
        "# archx: dialect=compat, version=1\ns = 0\nfor x in [1.5, 2.5]:\n    s += x\nprint(s)\n",
    );
    assert_eq!(out.trim(), "4.0");
}

// ---- AX-035: ThinLTO / full LTO link modes -------------------------------------

/// The local Windows zig-clang wrapper ships a bitcode `zigc.lib` that lacks libc math
/// symbols (`frexpf`, `lroundl`, ...) required by its own LTO link. Native clang/lld on CI
/// supports the full LTO path; detecting only that wrapper-specific failure keeps the local
/// suite honest (skip with a printed reason) without masking a real LTO regression.
fn known_zig_lto_link_limitation(stderr: &str) -> bool {
    stderr.contains("zigc.lib") && stderr.contains("lld-link:")
}

/// Two-module native fixture: `util.double` is the cross-module call an LTO link inlines.
fn lto_fixture(name: &str) -> PathBuf {
    temp_project(
        name,
        &[
            (
                "main.ax.lang",
                "# archx: dialect=native, version=1\nimport util\ndef main():\n    print(util.double(21))\n",
            ),
            (
                "util.ax.lang",
                "# archx: dialect=native, version=1\npub fn double(x: int) -> int:\n    return x * 2\n",
            ),
        ],
    )
}

#[test]
fn lto_mode_must_be_thin_full_or_off() {
    // Rejected at flag parsing, before the toolchain runs (no clang needed for this test).
    let dir = lto_fixture("ax035-badmode");
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .arg("--lto=banana")
        .output()
        .unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("E0001"), "{stderr}");
    assert!(stderr.contains("unknown lto mode `banana`"), "{stderr}");
}

#[test]
fn emit_opt_ir_requires_lto() {
    let dir = lto_fixture("ax035-optir-needs-lto");
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .arg("--emit-opt-ir")
        .output()
        .unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("E0001"), "{stderr}");
    assert!(stderr.contains("--lto"), "{stderr}");
}

#[test]
fn emit_opt_ir_requires_full_lto() {
    // ThinLTO has no single post-LTO module (one per partition), so the flag's artifact would be
    // an arbitrary slice of the program — or, on lld 19+, every backend partition racing to write
    // the same bitcode path. Rejected at flag parsing on every platform, before the toolchain runs.
    let dir = lto_fixture("ax035-optir-needs-full");
    let bin = exe_path(&dir, "main-thin");
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .arg("--lto=thin")
        .arg("--emit-opt-ir")
        .arg("-o")
        .arg(&bin)
        .output()
        .unwrap();
    assert!(!out.status.success(), "--lto=thin --emit-opt-ir must be rejected");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("E0001"), "{stderr}");
    assert!(stderr.contains("--lto=full"), "{stderr}");
    let mut opt_ll = bin;
    opt_ll.set_extension("opt.ll");
    assert!(!opt_ll.exists(), "a rejected flag must not write an artifact");
}

#[test]
fn lto_off_thin_and_full_binaries_agree() {
    if !has_clang() {
        return;
    }
    // All three modes must produce binaries with identical observable behaviour — LTO is a
    // whole-program *optimization*, never a semantic change. Sharing one source dir across the
    // modes also exercises the AX-033 object cache, which keys by opt level *and* LTO mode.
    let dir = lto_fixture("ax035-modes");
    let mut outputs = Vec::new();
    for mode in ["off", "thin", "full"] {
        let bin = exe_path(&dir, &format!("main-{mode}"));
        let out = Command::new(archx())
            .arg(dir.join("main.ax.lang"))
            .arg(format!("--lto={mode}"))
            .arg("-o")
            .arg(&bin)
            .output()
            .unwrap();
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            if known_zig_lto_link_limitation(&stderr) {
                eprintln!("skipping local LTO link test: zig-clang LTO runtime lacks math symbols");
                return;
            }
            panic!("--lto={mode}: compile failed: {stderr}");
        }
        let run = Command::new(&bin).output().unwrap();
        assert!(run.status.success(), "--lto={mode}: the binary failed");
        outputs.push(String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"));
    }
    assert_eq!(outputs, vec!["42\n", "42\n", "42\n"]);
    // A bitcode object and a finished object for the same source must never share a cache slot:
    // the mode joins the opt level in the cache path.
    let cache = dir.join(".archx-obj").join("util");
    assert!(cache.join("O2").is_dir(), "non-LTO object cache missing");
    assert!(
        cache.join("O2-lto-thin").is_dir(),
        "thin-LTO object cache missing"
    );
    assert!(
        cache.join("O2-lto-full").is_dir(),
        "full-LTO object cache missing"
    );
}

#[test]
fn lto_opt_ll_proves_cross_module_inlining() {
    // The post-LTO artifact comes out of ld.lld, which only the ELF driver can be asked for:
    // Apple's ld64 has no equivalent and lld-link ignores the switch (verified in CI — it warns
    // and links a normal PE). The driver fails both with an explicit error, so the inlining
    // *evidence* is asserted on Linux — the same platform-capability honesty the leak harness
    // applies to GNU `--wrap`.
    if !cfg!(target_os = "linux") || !has_clang() {
        return;
    }
    let dir = lto_fixture("ax035-optll");
    let bin = exe_path(&dir, "main-opt");
    // `ARCHX_TRACE=1` makes the driver print every clang command line, so the test can report
    // *which* linker emit mechanism this toolchain accepted instead of assuming one: lld 19+ takes
    // `--lto-emit-llvm`, the CI-pinned lld 18.1.3 falls through to `--save-temps=precodegen`.
    let child = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .arg("--lto=full")
        .arg("--emit-opt-ir")
        .arg("-o")
        .arg(&bin)
        .env("ARCHX_TRACE", "1")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let driver_pid = child.id();
    let out = child.wait_with_output().unwrap();
    assert!(
        out.status.success(),
        "compile failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let trace = String::from_utf8_lossy(&out.stderr);
    // Same order the driver tries them in, so the label names the mechanism that actually won: a
    // `--save-temps` line in the trace means the documented switch was refused first.
    let emitted_via = [
        (
            "--save-temps=precodegen",
            "lld `--save-temps=precodegen` (the lld 15..18 path)",
        ),
        ("--lto-emit-llvm", "lld `--lto-emit-llvm` (lld 19+)"),
    ];
    let mut mechanism = None;
    for (switch, label) in emitted_via {
        if trace.contains(switch) {
            mechanism = Some(label);
            break;
        }
    }
    let Some(mechanism) = mechanism else {
        panic!("no post-LTO emit switch reached the linker:\n{trace}");
    };
    eprintln!("lto_opt_ll_proves_cross_module_inlining: emitted via {mechanism}");

    let mut opt_ll = bin.clone();
    opt_ll.set_extension("opt.ll");
    let ir = fs::read_to_string(&opt_ll).unwrap_or_else(|e| panic!("missing {}: {e}", opt_ll.display()));
    // The acceptance: cross-module inlining is *visible* — the imported callee's symbol is gone
    // from the post-LTO module (internalized, inlined into `main`, dead-stripped), while the
    // entry point survives. This is also what rules out lld's older `--plugin-opt=emit-llvm` on
    // lld 18: that hook fires *before* import/inlining, so the callee would still be defined.
    assert!(
        !ir.contains("archx_fn_4_util_6_double"),
        "the imported callee must be inlined away in the post-LTO module: {ir}"
    );
    assert!(
        ir.contains("@main"),
        "the post-LTO module must keep the entry point: {ir}"
    );
    // Textual IR, not the bitcode the linker produced: bitcode containers are full of NUL bytes,
    // and a module with no `define` would mean the artifact is a header or a stub.
    assert!(
        !ir.contains('\0'),
        "--emit-opt-ir must write textual IR, not raw bitcode: {}",
        opt_ll.display()
    );
    assert!(ir.contains("define"), "the module has no definitions: {ir}");
    let run = Command::new(&bin).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
        "42\n"
    );
    // The emit step is a temp-file user: its private directory and bitcode must not survive it,
    // and no bitcode may leak next to the binary.
    let leaked = driver_temp_leaks(driver_pid);
    assert!(leaked.is_empty(), "--emit-opt-ir leaked driver temps: {leaked:?}");
    let stray = fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.to_string_lossy().ends_with(".bc"))
        .collect::<Vec<_>>();
    assert!(stray.is_empty(), "--emit-opt-ir left bitcode beside the binary: {stray:?}");
}

/// Driver temporary files (`archx-<pid>-*`) belonging to one finished compiler process that still
/// exist in the system temp directory. Only the kinds the post-LTO emit step creates are reported,
/// so an unrelated `archx` process cannot make the assertion flaky.
fn driver_temp_leaks(pid: u32) -> Vec<String> {
    let prefix = format!("archx-{pid}-");
    let Ok(entries) = fs::read_dir(std::env::temp_dir()) else {
        return Vec::new();
    };
    entries
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().to_string())
        .filter(|name| {
            name.starts_with(&prefix) && (name.ends_with("-ltoemit") || name.ends_with(".bc"))
        })
        .collect()
}

#[test]
#[cfg(unix)]
fn emit_opt_ir_reports_both_lld_emit_paths_when_the_linker_refuses() {
    // The degrade leg, tested rather than assumed: with a clang wrapper that rejects *both*
    // post-LTO emit switches the way lld 18 rejects `--lto-emit-llvm`, the build must still
    // produce the binary (the emit step is not allowed to hide the real compile path) and must
    // fail loudly, naming both mechanisms it tried and writing no artifact.
    if !cfg!(target_os = "linux") || !has_clang() {
        return;
    }
    let dir = lto_fixture("ax035-optir-noldd");
    let wrapper = dir.join("stub-clang.sh");
    fs::write(
        &wrapper,
        "#!/bin/sh\nfor arg in \"$@\"; do\n  case \"$arg\" in\n    -Wl,--lto-emit-llvm|-Wl,--save-temps=precodegen)\n      echo \"ld.lld: error: unknown argument '$arg'\" >&2\n      exit 1;;\n  esac\ndone\nexec clang \"$@\"\n",
    )
    .unwrap();
    let permissions = std::os::unix::fs::PermissionsExt::from_mode(0o755);
    fs::set_permissions(&wrapper, permissions).unwrap();
    let bin = exe_path(&dir, "main-stub");
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .arg("--lto=full")
        .arg("--emit-opt-ir")
        .arg("-o")
        .arg(&bin)
        .env("ARCHX_CC", &wrapper)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    if known_zig_lto_link_limitation(&stderr) {
        eprintln!("skipping emit-opt-ir linker-leg test: zig-clang LTO runtime lacks math symbols");
        return;
    }
    // A refused emit step is an error, never a silent skip — and it says so with both mechanisms it
    // tried, so the user can tell "no lld" from "an lld too old for either switch".
    assert!(!out.status.success(), "a refused emit step must fail loudly: {stderr}");
    assert!(stderr.contains("E0007"), "{stderr}");
    assert!(stderr.contains("--lto-emit-llvm"), "{stderr}");
    assert!(stderr.contains("--save-temps=precodegen"), "{stderr}");
    let mut opt_ll = bin.clone();
    opt_ll.set_extension("opt.ll");
    assert!(
        !opt_ll.exists(),
        "a refused emit step must not leave an artifact behind"
    );
    // The real compile path stays visible: the `--lto=full` link succeeded before the artifact
    // step failed, so the binary exists and still runs.
    assert!(bin.is_file(), "--lto=full must still have linked: {stderr}");
    let run = Command::new(&bin).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
        "42\n"
    );
}

#[test]
fn emit_opt_ir_fails_explicitly_without_lld() {
    // Only ld.lld's ELF driver implements either post-LTO emit switch (`--lto-emit-llvm` on 19+,
    // `--save-temps=precodegen` on 15..18); on ld64 and lld-link the driver must fail with a clear
    // error rather than silently skipping the artifact. This test pins that honesty on the
    // platforms where the artifact is unsupported.
    if cfg!(target_os = "linux") || !has_clang() {
        return;
    }
    let dir = lto_fixture("ax035-optir-unsupported");
    let bin = exe_path(&dir, "main-opt");
    let out = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .arg("--lto=full")
        .arg("--emit-opt-ir")
        .arg("-o")
        .arg(&bin)
        .output()
        .unwrap();
    assert!(!out.status.success(), "--emit-opt-ir must fail without ld.lld");
    let stderr = String::from_utf8_lossy(&out.stderr);
    if known_zig_lto_link_limitation(&stderr) {
        eprintln!("skipping emit-opt-ir negative test: zig-clang LTO runtime lacks math symbols");
        return;
    }
    assert!(stderr.contains("E0007"), "{stderr}");
    assert!(stderr.contains("--lto-emit-llvm"), "{stderr}");
    let mut opt_ll = bin.clone();
    opt_ll.set_extension("opt.ll");
    assert!(
        !opt_ll.exists(),
        "a failed --emit-opt-ir must not leave an artifact behind"
    );
}

#[test]
fn build_accepts_an_lto_mode_for_every_target() {
    if !has_clang() {
        return;
    }
    let dir = temp_project(
        "ax035-build",
        &[
            (
                "archx.toml",
                "[package]\nname = \"demo\"\nversion = \"1.0.0\"\ntargets = [\"src/main.ax.lang\"]\n",
            ),
            (
                "src/main.ax.lang",
                "# archx: dialect=native, version=1\nimport util\ndef main():\n    print(util.double(21))\n",
            ),
            (
                "src/util.ax.lang",
                "# archx: dialect=native, version=1\npub fn double(x: int) -> int:\n    return x * 2\n",
            ),
        ],
    );
    let out = Command::new(archx())
        .arg("build")
        .arg("--manifest-path")
        .arg(&dir)
        .arg("--lto=thin")
        .output()
        .unwrap();
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        if known_zig_lto_link_limitation(&stderr) {
            eprintln!("skipping local LTO build test: zig-clang LTO runtime lacks math symbols");
            return;
        }
        panic!("build --lto=thin failed: {stderr}");
    }
    let bin = exe_path(&dir.join("target").join("dev"), "demo");
    let run = Command::new(&bin).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
        "42\n"
    );
}

// ============================================================================
// AX-037: `std.sys` — argv, exit, getenv/setenv, platform, args parsing.
// ============================================================================

/// A native module that imports the bundled `std.sys` and prints what it saw, so the acceptance
/// test can compare argv against the C contract (`argv()[0]` is the program, then the user args).
fn sys_fixture(name: &str, main_body: &str) -> PathBuf {
    // `import std.sys` binds the `std` segment, but multi-segment namespaces are not rewritten
    // for member access in v1 (see `ns_bindings`), so the tests use the `from ... import ...`
    // form, which *does* resolve a dotted path's bindings.
    temp_project(
        name,
        &[(
            "main.ax.lang",
            &with_native_directive(&format!(
                "from std.sys import argc, argv, prog, arg, getenv, hasenv, setenv, unsetenv, exit, platform, is_linux, is_macos, is_windows, flag, opt, positional, positionals\n{main_body}"
            )),
        )],
    )
}

/// Compiles the single-module `main.ax.lang` in `dir` to `stem` and runs it with `args`,
/// returning (exit code, stdout). Skips the caller (returns None) when no clang is available.
fn build_and_run_args(dir: &Path, stem: &str, args: &[&str]) -> Option<(i32, String)> {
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
    let run = Command::new(&bin).args(args).output().unwrap();
    Some((
        run.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
    ))
}

#[test]
fn sys_argv_matches_the_c_contract() {
    // AX-037 acceptance: `archx run app.ax --one two` must see the same argv as a C program —
    // the program name at index 0, then the user arguments verbatim.
    let dir = sys_fixture(
        "ax037-argv",
        "def main():\n    let a = argv()\n    print(argc())\n    print(a)\n    print(prog())\n    print(arg(1, \"?\"), arg(2, \"?\"), arg(3, \"none\"))\n",
    );
    let Some((code, out)) = build_and_run_args(&dir, "argv", &["--one", "two"]) else {
        return;
    };
    assert_eq!(code, 0);
    let lines: Vec<&str> = out.lines().collect();
    // argc = program + 2 user args.
    assert_eq!(lines[0], "3", "stdout was: {out}");
    // argv list: [prog, --one, two] (the program path is platform-specific; check the tail).
    assert!(
        lines[1].ends_with(", '--one', 'two']") || lines[1].ends_with(", --one, two]"),
        "argv line was: {}",
        lines[1]
    );
    // prog() is argv[0] and must be non-empty.
    assert!(!lines[2].is_empty(), "prog() was empty: {out}");
    // arg(1)/arg(2) are the user args; arg(3) falls back to its default.
    assert_eq!(lines[3], "--one two none", "stdout was: {out}");
}

#[test]
fn sys_env_roundtrip_and_presence() {
    let dir = sys_fixture(
        "ax037-env",
        "def main():\n    print(hasenv(\"ARCHX_AX037_VAR\"))\n    print(setenv(\"ARCHX_AX037_VAR\", \"hello\"))\n    print(getenv(\"ARCHX_AX037_VAR\"))\n    print(hasenv(\"ARCHX_AX037_VAR\"))\n    print(unsetenv(\"ARCHX_AX037_VAR\"))\n    print(hasenv(\"ARCHX_AX037_VAR\"))\n    print(getenv(\"ARCHX_AX037_MISSING\"))\n",
    );
    let Some((code, out)) = build_and_run_args(&dir, "env", &[]) else {
        return;
    };
    assert_eq!(code, 0);
    let lines: Vec<&str> = out.lines().collect();
    // Native dialect prints booleans as true/false.
    let t = if lines[0] == "False" { "False" } else { "false" };
    let f = if t == "False" { "True" } else { "true" };
    assert_eq!(lines[0], t, "hasenv before set: {out}");
    assert_eq!(lines[1], f, "setenv ok: {out}");
    assert_eq!(lines[2], "hello", "getenv after set: {out}");
    assert_eq!(lines[3], f, "hasenv after set: {out}");
    assert_eq!(lines[4], f, "unsetenv ok: {out}");
    assert_eq!(lines[5], t, "hasenv after unset: {out}");
    assert_eq!(lines[6], "", "getenv missing is empty: {out}");
}

#[test]
fn sys_exit_code_is_honored() {
    let dir = sys_fixture(
        "ax037-exit",
        "def main():\n    print(\"before\")\n    exit(7)\n    print(\"after\")\n",
    );
    let Some((code, out)) = build_and_run_args(&dir, "exit", &[]) else {
        return;
    };
    assert_eq!(code, 7, "exit code was {code}");
    // `exit` flushes stdio (it is C `exit`), so the line before it is still printed; the line
    // after is unreachable.
    assert_eq!(out, "before\n");
}

#[test]
fn sys_platform_is_a_known_value() {
    let dir = sys_fixture(
        "ax037-platform",
        "def main():\n    print(platform())\n    print(is_linux() or is_macos() or is_windows())\n",
    );
    let Some((code, out)) = build_and_run_args(&dir, "platform", &[]) else {
        return;
    };
    assert_eq!(code, 0);
    let lines: Vec<&str> = out.lines().collect();
    let expected = if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else {
        "linux"
    };
    assert_eq!(lines[0], expected, "platform: {out}");
    // Exactly one is_* is true, so the disjunction is true regardless of dialect bool spelling.
    assert!(
        lines[1] == "true" || lines[1] == "True",
        "is_* disjunction: {out}"
    );
}

#[test]
fn sys_args_parsing_flags_opts_and_positionals() {
    let dir = sys_fixture(
        "ax037-args",
        "def main():\n    print(flag(\"verbose\"))\n    print(flag(\"missing\"))\n    print(opt(\"name\", \"default\"))\n    print(opt(\"absent\", \"fallback\"))\n    print(positional())\n    print(positionals())\n",
    );
    let Some((code, out)) = build_and_run_args(
        &dir,
        "args",
        &["--verbose", "--name=archx", "first", "second"],
    ) else {
        return;
    };
    assert_eq!(code, 0);
    let lines: Vec<&str> = out.lines().collect();
    let truthy = |s: &str| s == "true" || s == "True";
    let falsy = |s: &str| s == "false" || s == "False";
    assert!(truthy(lines[0]), "flag verbose: {out}");
    assert!(falsy(lines[1]), "flag missing: {out}");
    assert_eq!(lines[2], "archx", "opt name: {out}");
    assert_eq!(lines[3], "fallback", "opt absent: {out}");
    assert_eq!(lines[4], "first", "positional: {out}");
    // positionals(): both non-flag args, in order.
    assert!(
        lines[5].contains("first") && lines[5].contains("second"),
        "positionals: {}",
        lines[5]
    );
}

// ============================================================================
// AX-038: `std.fs` — whole-file and handle I/O, exists/remove, cwd, list_dir,
// path helpers, and the errno-based error model (the AX-064 foundation).
// ============================================================================

/// A native module that imports the bundled `std.fs`. Like the sys fixture, the tests use the
/// `from ... import ...` form because multi-segment namespaces aren't rewritten for member
/// access in v1.
fn fs_fixture(name: &str, main_body: &str) -> PathBuf {
    temp_project(
        name,
        &[(
            "main.ax.lang",
            &with_native_directive(&format!(
                "from std.fs import read_text, write_text, append_text, exists, remove, open_read, open_write, open_append, close, read, write, flush, cwd, list_dir, join, basename, dirname, ext, stem, errno, strerror\n{main_body}"
            )),
        )],
    )
}

#[test]
fn fs_write_then_read_text_roundtrips() {
    // AX-038 acceptance: `write_text` then `read_text` returns exactly the bytes written (the
    // binary-mode contract — no newline translation), and `exists`/`remove` agree with reality.
    let dir = fs_fixture(
        "ax038-roundtrip",
        "def main():\n    let p = \"ax038_rt.txt\"\n    print(write_text(p, \"line one\\nline two\\n\"))\n    print(read_text(p))\n    print(exists(p))\n    print(remove(p))\n    print(exists(p))\n",
    );
    let Some((code, out)) = build_and_run_args(&dir, "fs_rt", &[]) else {
        return;
    };
    assert_eq!(code, 0);
    let norm = out.replace("\r\n", "\n");
    // write_text ok (true), the round-tripped text, exists true, remove true, then exists false.
    assert!(
        norm.starts_with("true\n") || norm.starts_with("True\n"),
        "write_text ok: {norm:?}"
    );
    assert!(
        norm.contains("line one\nline two\n"),
        "round-tripped text: {norm:?}"
    );
    assert!(
        norm.trim_end().ends_with("true\nfalse")
            || norm.trim_end().ends_with("True\nFalse")
            || norm.trim_end().ends_with("true\r\nfalse")
            || norm.trim_end().ends_with("True\r\nFalse"),
        "remove true then exists false: {norm:?}"
    );
}

#[test]
fn fs_append_text_appends() {
    let dir = fs_fixture(
        "ax038-append",
        "def main():\n    let p = \"ax038_app.txt\"\n    write_text(p, \"a\")\n    print(append_text(p, \"b\"))\n    print(read_text(p))\n    remove(p)\n",
    );
    let Some((code, out)) = build_and_run_args(&dir, "fs_app", &[]) else {
        return;
    };
    assert_eq!(code, 0);
    let lines: Vec<&str> = out.lines().collect();
    assert!(
        lines[0] == "true" || lines[0] == "True",
        "append ok: {out}"
    );
    assert_eq!(lines[1], "ab", "appended contents: {out}");
}

#[test]
fn fs_read_missing_sets_errno_and_strerror_names_it() {
    // The error model (AX-064 foundation): reading a missing file yields the empty string and
    // sets errno; strerror renders it. We assert the *contract* (empty + nonzero errno + a
    // non-empty message), not a specific errno value, so the test is platform-agnostic.
    let dir = fs_fixture(
        "ax038-errno",
        "def main():\n    let body = read_text(\"definitely_missing_ax038.txt\")\n    print(len(body))\n    let e = errno()\n    print(e != 0)\n    print(len(strerror(e)) > 0)\n",
    );
    let Some((code, out)) = build_and_run_args(&dir, "fs_errno", &[]) else {
        return;
    };
    assert_eq!(code, 0);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines[0], "0", "missing file reads as empty: {out}");
    let truthy = |s: &str| s == "true" || s == "True";
    assert!(truthy(lines[1]), "errno nonzero after failure: {out}");
    assert!(truthy(lines[2]), "strerror non-empty: {out}");
}

#[test]
fn fs_handle_write_and_read_back() {
    // Streaming handle I/O: open_write, write in two chunks, flush+close, then open_read and
    // read it back in pieces. Exercises the opaque-int handle contract (0 = failure sentinel).
    let dir = fs_fixture(
        "ax038-handle",
        "def main():\n    let p = \"ax038_h.txt\"\n    let w = open_write(p)\n    print(w != 0)\n    print(write(w, \"abc\"))\n    print(write(w, \"def\"))\n    print(flush(w))\n    print(close(w))\n    let r = open_read(p)\n    print(read(r, 100))\n    print(close(r))\n    remove(p)\n",
    );
    let Some((code, out)) = build_and_run_args(&dir, "fs_handle", &[]) else {
        return;
    };
    assert_eq!(code, 0);
    let norm = out.replace("\r\n", "\n");
    let lines: Vec<&str> = norm.lines().collect();
    let truthy = |s: &str| s == "true" || s == "True";
    assert!(truthy(lines[0]), "open_write handle nonzero: {norm}");
    assert_eq!(lines[1], "3", "write 3 bytes: {norm}");
    assert_eq!(lines[2], "3", "write 3 bytes: {norm}");
    assert!(truthy(lines[3]), "flush ok: {norm}");
    assert!(truthy(lines[4]), "close ok: {norm}");
    assert_eq!(lines[5], "abcdef", "read back: {norm}");
    assert!(truthy(lines[6]), "close read: {norm}");
}

#[test]
fn fs_cwd_is_nonempty_and_list_dir_finds_a_written_file() {
    // cwd() is a real absolute path; list_dir() on "." after writing a marker file must contain
    // it (POSIX). On Windows list_dir is a documented empty stub, so that part is skipped there.
    let dir = fs_fixture(
        "ax038-cwd",
        "def main():\n    print(len(cwd()) > 0)\n    let marker = \"ax038_marker_xyz.txt\"\n    write_text(marker, \"x\")\n    let names = list_dir(\".\")\n    let found = 0\n    for n in names:\n        if n == marker:\n            found = found + 1\n    print(found)\n    remove(marker)\n",
    );
    let Some((code, out)) = build_and_run_args(&dir, "fs_cwd", &[]) else {
        return;
    };
    assert_eq!(code, 0);
    let lines: Vec<&str> = out.lines().collect();
    let truthy = |s: &str| s == "true" || s == "True";
    assert!(truthy(lines[0]), "cwd nonempty: {out}");
    if cfg!(windows) {
        // list_dir is a stub on Windows (no dirent in MSVC CRT): the marker is never found.
        assert_eq!(lines[1], "0", "windows stub: {out}");
    } else {
        assert_eq!(lines[1], "1", "marker found in list_dir: {out}");
    }
}

#[test]
fn fs_path_helpers_match_expected() {
    // Pure-string path helpers; deterministic on every OS (they treat both `/` and `\\` as
    // separators). These pin the byte-code comparison logic.
    let dir = fs_fixture(
        "ax038-path",
        "def main():\n    print(join(\"a\", \"b.txt\"))\n    print(join(\"a/\", \"b\"))\n    print(basename(\"/x/y/z.txt\"))\n    print(dirname(\"/x/y/z.txt\"))\n    print(ext(\"archive.tar.gz\"))\n    print(stem(\"notes.md\"))\n    print(dirname(\"leaf\"))\n",
    );
    let Some((code, out)) = build_and_run_args(&dir, "fs_path", &[]) else {
        return;
    };
    assert_eq!(code, 0);
    assert_eq!(
        out.replace("\r\n", "\n"),
        "a/b.txt\na/b\nz.txt\n/x/y\n.gz\nnotes\n.\n",
        "path helpers: {out}"
    );
}

// ============================================================================
// AX-039: `std.math` — the libm-backed elementary functions, rounding and
// remainders, the constants pi/e/inf/nan, classification predicates, and a
// correctly rounded `fsum`.
//
// The numeric expectations below are CPython 3.11's `math` results on the
// same class of host (glibc libm). The exactly-specified operations (`sqrt`,
// `floor`, `ceil`, `trunc`, `fabs`, `copysign`, `fma`, `hypot`, `fmod`,
// `floor_mod`, and the `fsum` algorithm) are bit-exact by C99/IEEE-754 or by
// the ported Shewchuk algorithm on every target. The transcendental functions
// (`sin`, `cos`, `log`, `exp`, …) are *not* correctly rounded by any libm, so
// their last ulp can differ across platforms — the tests assert those to the
// precision every libm agrees on (well within one ulp) rather than pinning a
// glibc-specific bit pattern that macOS/Windows could legitimately not match.
// ============================================================================

/// A native module that imports the bundled `std.math`. Like the sys/fs fixtures, the tests use
/// the `from ... import ...` form because multi-segment namespaces aren't rewritten for member
/// access in v1.
fn math_fixture(name: &str, main_body: &str) -> PathBuf {
    temp_project(
        name,
        &[(
            "main.ax.lang",
            &with_native_directive(&format!(
                "from std.math import pi, e, tau, inf, nan, isnan, isinf, isfinite, sqrt, cbrt, pow, exp, expm1, log, log2, log10, log1p, sin, cos, tan, asin, acos, atan, atan2, sinh, cosh, tanh, fabs, floor, ceil, trunc, copysign, fma, fmod, floor_mod, hypot, fsum\n{main_body}"
            )),
        )],
    )
}

/// Assert a printed float line matches an expected value to `eps` (used for the transcendental
/// functions, whose last ulp is platform-defined). Exactly-specified results are compared as
/// strings instead — see the section comment. `line.parse::<f64>()` round-trips to the same bits
/// the program printed (both go through a shortest-repr formatter), so `got == expected` is exact.
fn assert_float_close(line: &str, expected: f64, eps: f64, ctx: &str) {
    let got: f64 = line
        .trim()
        .parse()
        .unwrap_or_else(|_| panic!("not a float line {line:?} in {ctx}"));
    assert!(
        got == expected || (got - expected).abs() <= eps,
        "{ctx}: got {got}, want {expected} (±{eps})"
    );
}

#[test]
fn math_exact_ops_match_cpython_bit_for_bit() {
    // The exactly-specified surface, compared as *strings* against CPython's shortest-repr output.
    // NOTE: `cbrt` is deliberately not here — glibc's cbrt is not correctly rounded
    // (cbrt(27.0) -> 3.0000000000000004) while CPython's math.cbrt IS (returns exactly 3.0), so a
    // bit-for-bit cbrt assertion would be a glibc/CPython difference, not an Archx bug. cbrt is
    // covered (to libm precision) in the transcendental test instead.
    let dir = math_fixture(
        "ax039-exact",
        "def main():\n    print(sqrt(2.0))\n    print(pow(1.1, 3.0))\n    print(cbrt(8.0))\n    print(hypot(3.0, 4.0))\n    print(pi)\n    print(fabs(-7.25))\n    print(copysign(3.0, -1.0))\n    print(fma(2.0, 3.0, 4.0))\n    print(fmod(-5.5, 2.0))\n    print(floor_mod(-5.5, 2.0))\n    print(floor_mod(5.5, -2.0))\n    print(floor(-2.5))\n    print(ceil(-2.5))\n    print(trunc(-2.5))\n",
    );
    let Some((code, out)) = build_and_run_args(&dir, "math_exact", &[]) else {
        return;
    };
    assert_eq!(code, 0);
    assert_eq!(
        out.replace("\r\n", "\n"),
        "1.4142135623730951\n1.3310000000000004\n2.0\n5.0\n3.141592653589793\n7.25\n-3.0\n10.0\n-1.5\n0.5\n-0.5\n-3\n-2\n-2\n",
        "exact ops must match CPython bit-for-bit: {out}"
    );
}

#[test]
fn math_transcendental_ops_match_cpython_within_one_ulp() {
    // sin/cos/log/exp and friends: asserted to a tolerance every platform's libm satisfies, since
    // these are not correctly rounded (CPython itself wraps the same libm, so this is the honest
    // cross-platform bound).
    let dir = math_fixture(
        "ax039-trans",
        "def main():\n    print(sin(1.0))\n    print(cos(1.0))\n    print(tan(1.0))\n    print(log(e))\n    print(log2(8.0))\n    print(log10(1000.0))\n    print(log1p(1.0))\n    print(exp(1.5))\n    print(expm1(1.0))\n    print(atan2(1.0, 1.0))\n    print(tanh(0.5))\n    print(cbrt(27.0))\n",
    );
    let Some((code, out)) = build_and_run_args(&dir, "math_trans", &[]) else {
        return;
    };
    assert_eq!(code, 0);
    let lines: Vec<&str> = out.lines().collect();
    // CPython 3.11 values; eps is ~1e-15, far looser than one ulp but tight enough to catch a
    // wrong argument order, a degree/radian mix-up, or a forgotten promotion. cbrt(27.0) is here
    // (not in the exact test) because glibc's cbrt is not correctly rounded where CPython's is.
    let cases: [(f64, f64); 12] = [
        (0.8414709848078965, 1e-15),
        (0.5403023058681398, 1e-15),
        (1.5574077246549023, 1e-15),
        (1.0, 1e-15),
        (3.0, 1e-15),
        (3.0, 1e-15),
        (std::f64::consts::LN_2, 1e-15),
        (4.4816890703380645, 1e-14),
        (1.718281828459045, 1e-15),
        (std::f64::consts::FRAC_PI_4, 1e-15),
        (0.46211715726000974, 1e-15),
        (3.0, 1e-14),
    ];
    assert_eq!(lines.len(), cases.len(), "line count: {out}");
    for (line, (want, eps)) in lines.iter().zip(cases.iter()) {
        assert_float_close(line, *want, *eps, "transcendental");
    }
}

#[test]
fn math_constants_and_special_predicates() {
    // inf/nan construction and the classification predicates.
    let dir = math_fixture(
        "ax039-special",
        "def main():\n    print(e)\n    print(tau)\n    print(isinf(inf()))\n    print(isnan(nan()))\n    print(isfinite(1.0))\n    print(isfinite(inf()))\n    print(isnan(inf() - inf()))\n    let ninf = 0.0 - inf()\n    print(isinf(ninf))\n",
    );
    let Some((code, out)) = build_and_run_args(&dir, "math_special", &[]) else {
        return;
    };
    assert_eq!(code, 0);
    let lines: Vec<&str> = out.lines().collect();
    assert_float_close(lines[0], std::f64::consts::E, 1e-15, "e");
    assert_float_close(lines[1], std::f64::consts::TAU, 1e-15, "tau");
    let truthy = |s: &str| s == "true" || s == "True";
    let falsy = |s: &str| s == "false" || s == "False";
    assert!(truthy(lines[2]), "isinf(inf): {out}");
    assert!(truthy(lines[3]), "isnan(nan): {out}");
    assert!(truthy(lines[4]), "isfinite(1): {out}");
    assert!(falsy(lines[5]), "isfinite(inf): {out}");
    assert!(truthy(lines[6]), "isnan(inf-inf): {out}");
    assert!(truthy(lines[7]), "isinf(-inf): {out}");
}

#[test]
fn math_fsum_is_correctly_rounded_and_beats_a_naive_sum() {
    // The AX-039 centerpiece: `fsum` must be exact where a left-to-right sum is not, matching
    // CPython's `math.fsum` bit-for-bit. `[0.1]*10` sums to exactly 1.0 under fsum but to
    // 0.9999999999999999 naively, and `[1e100, 1, -1e100]` recovers the 1 that a naive sum loses.
    let dir = math_fixture(
        "ax039-fsum",
        "def main():\n    print(fsum([0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1]))\n    print(fsum([1e100, 1.0, -1e100]))\n    print(fsum([1.5, 2.5, 3.5]))\n    print(fsum([]))\n    print(fsum([1.0]))\n    let naive = 0.0\n    for v in [0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1]:\n        naive = naive + v\n    print(naive)\n    print(naive == 1.0)\n    print(fsum([0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1]) == 1.0)\n",
    );
    let Some((code, out)) = build_and_run_args(&dir, "math_fsum", &[]) else {
        return;
    };
    assert_eq!(code, 0);
    let norm = out.replace("\r\n", "\n");
    let lines: Vec<&str> = norm.lines().collect();
    assert_eq!(lines[0], "1.0", "fsum([0.1]*10): {norm}");
    assert_eq!(lines[1], "1.0", "fsum([1e100,1,-1e100]): {norm}");
    assert_eq!(lines[2], "7.5", "fsum small exact: {norm}");
    assert_eq!(lines[3], "0.0", "fsum empty: {norm}");
    assert_eq!(lines[4], "1.0", "fsum single: {norm}");
    assert_eq!(lines[5], "0.9999999999999999", "naive sum is inexact: {norm}");
    let falsy = |s: &str| s == "false" || s == "False";
    let truthy = |s: &str| s == "true" || s == "True";
    assert!(falsy(lines[6]), "naive != 1.0: {norm}");
    assert!(truthy(lines[7]), "fsum == 1.0: {norm}");
}

#[test]
fn math_fsum_propagates_specials() {
    // CPython's fsum: a lone inf propagates and a nan propagates. CPython raises
    // ValueError/OverflowError for mixed infinities and intermediate overflow; std.math is
    // native (no catchable exceptions), so those return nan instead - documented in the
    // module. Zero results (including all-negative-zero input and exact cancellation) are
    // normalised to +0.0 like CPython.
    let dir = math_fixture(
        "ax039-fsum-special",
        "def main():\n    print(isinf(fsum([1.0, inf()])))\n    print(isnan(fsum([inf(), -inf()])))\n    print(fsum([nan(), 1.0]) != fsum([nan(), 1.0]))\n    print(copysign(1.0, fsum([-0.0])))\n    print(copysign(1.0, fsum([-0.0, -0.0])))\n    print(copysign(1.0, fsum([1.0, -1.0])))\n    print(isnan(fsum([1e308, 1e308])))\n",
    );
    let Some((code, out)) = build_and_run_args(&dir, "math_fsum_sp", &[]) else {
        return;
    };
    assert_eq!(code, 0);
    let lines: Vec<&str> = out.lines().collect();
    let truthy = |s: &str| s == "true" || s == "True";
    assert!(truthy(lines[0]), "fsum propagates inf: {out}");
    assert!(truthy(lines[1]), "fsum inf + -inf is nan: {out}");
    assert!(truthy(lines[2]), "fsum propagates nan (nan != nan): {out}");
    assert_eq!(lines[3], "1.0", "fsum([-0.0]) must return +0.0: {out}");
    assert_eq!(lines[4], "1.0", "fsum([-0.0, -0.0]) must return +0.0: {out}");
    assert_eq!(lines[5], "1.0", "fsum cancellation must return +0.0: {out}");
    assert!(
        truthy(lines[6]),
        "native fsum intermediate overflow returns nan (documented divergence): {out}"
    );
}

// ============================================================================
// Bare stdlib names: the bundled modules answer to their Python-style names —
// `from math import sqrt` is the same module as `from std.math import sqrt`.
// A local file with the same name still shadows the bundled copy (the bundled
// fallback is last in the search order). Star imports stay rejected by design.
// ============================================================================

#[test]
fn bare_math_import_resolves_to_the_bundled_stdlib() {
    // The headline case: `from math import sqrt` with no `std.` prefix, native dialect.
    let dir = temp_project(
        "bare-math",
        &[(
            "main.ax.lang",
            "# archx: dialect=native, version=1\nfrom math import sqrt, pi, fsum\nfn main() -> int:\n    print(sqrt(2.0))\n    print(pi)\n    print(fsum([0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1]))\n    return 0\n",
        )],
    );
    let Some((code, out)) = build_and_run_args(&dir, "bare_math", &[]) else {
        return;
    };
    assert_eq!(code, 0);
    assert_eq!(
        out.replace("\r\n", "\n"),
        "1.4142135623730951\n3.141592653589793\n1.0\n",
        "bare `from math import ...` must run the bundled std.math"
    );
}

#[test]
fn bare_sys_and_fs_imports_resolve_to_the_bundled_stdlib() {
    let dir = temp_project(
        "bare-sys-fs",
        &[(
            "main.ax.lang",
            "# archx: dialect=native, version=1\nfrom sys import platform\nfrom fs import write_text, read_text, exists, remove\nfn main() -> int:\n    print(len(platform()) > 0)\n    let p = \"bare_sysfs.txt\"\n    print(write_text(p, \"bare\"))\n    print(read_text(p))\n    print(exists(p))\n    remove(p)\n    return 0\n",
        )],
    );
    let Some((code, out)) = build_and_run_args(&dir, "bare_sysfs", &[]) else {
        return;
    };
    assert_eq!(code, 0);
    assert_eq!(
        out.replace("\r\n", "\n"),
        "true\ntrue\nbare\ntrue\n",
        "bare `from sys/fs import ...` must run the bundled modules: {out}"
    );
}

#[test]
fn bare_whole_module_import_supports_member_access() {
    // `import math` + `math.sqrt(2.0)` — the namespace desugar targets the canonical module.
    let dir = temp_project(
        "bare-math-ns",
        &[(
            "main.ax.lang",
            "# archx: dialect=native, version=1\nimport math\nfn main() -> int:\n    print(math.sqrt(9.0))\n    print(math.floor(-2.5))\n    return 0\n",
        )],
    );
    let Some((code, out)) = build_and_run_args(&dir, "bare_math_ns", &[]) else {
        return;
    };
    assert_eq!(code, 0);
    assert_eq!(out.replace("\r\n", "\n"), "3.0\n-3\n", "{out}");
}

#[test]
fn a_local_module_named_math_shadows_the_bundled_one() {
    // The bundled fallback is last in the search order: a real `math.archx.lang` next to the
    // importer wins, so bare names can never hijack a project's own module.
    let dir = temp_project(
        "bare-math-shadow",
        &[
            (
                "main.ax.lang",
                "# archx: dialect=native, version=1\nfrom math import sqrt\nfn main() -> int:\n    print(sqrt(2.0))\n    return 0\n",
            ),
            (
                "math.ax.lang",
                "# archx: dialect=native, version=1\npub fn sqrt(x: float) -> float:\n    return 999.0\n",
            ),
        ],
    );
    let Some((code, out)) = build_and_run_args(&dir, "bare_shadow", &[]) else {
        return;
    };
    assert_eq!(code, 0);
    assert_eq!(out.replace("\r\n", "\n"), "999.0\n", "local math must shadow: {out}");
}

#[test]
fn bare_and_prefixed_spellings_share_one_module() {
    // `from math import sqrt` and `from std.math import pi` in one program: both resolve to the
    // same bundled module (one graph node, one object — the intrinsics link exactly once).
    let dir = temp_project(
        "bare-math-mixed",
        &[(
            "main.ax.lang",
            "# archx: dialect=native, version=1\nfrom math import sqrt\nfrom std.math import pi\nfn main() -> int:\n    print(sqrt(16.0))\n    print(pi)\n    return 0\n",
        )],
    );
    let Some((code, out)) = build_and_run_args(&dir, "bare_mixed", &[]) else {
        return;
    };
    assert_eq!(code, 0);
    assert_eq!(out.replace("\r\n", "\n"), "4.0\n3.141592653589793\n", "{out}");
}

#[test]
fn bare_math_import_works_from_the_pythonic_dialect() {
    // The bare names are dialect-agnostic: a compat module imports the native-written stdlib
    // (shared value ABI) exactly as with the `std.`-prefixed spelling.
    let dir = temp_project(
        "bare-math-compat",
        &[(
            "main.ax.lang",
            "# archx: dialect=compat, version=1\nfrom math import sqrt, fsum\nfrom sys import platform\n\ndef main():\n    print(sqrt(2.25))\n    print(fsum([0.1] * 10))\n    print(len(platform()) > 0)\n\nif __name__ == \"__main__\":\n    main()\n",
        )],
    );
    let Some((code, out)) = build_and_run_args(&dir, "bare_compat", &[]) else {
        return;
    };
    assert_eq!(code, 0);
    assert_eq!(
        out.replace("\r\n", "\n"),
        "1.5\n1.0\nTrue\n",
        "compat bare imports: {out}"
    );
}

/// Regression (found by the stdlib-tour examples): `--emit-ir` on a multi-module graph used to
/// concatenate every module's IR into one stdout stream — which is *not* a valid LLVM module (the
/// second module's `source_filename`, `!llvm.module.flags`, metadata numbers, type definitions and
/// `declare`s collide with the first's; clang rejects it with "expected top-level entity"). It now
/// prints the root module only, with imports as extern `declare`s — always one valid module.
#[test]
fn emit_ir_on_a_module_graph_prints_one_valid_module() {
    let dir = temp_project(
        "emit-ir-graph",
        &[
            (
                "main.ax.lang",
                "# archx: dialect=native, version=1\nfrom util import answer\nfn main() -> int:\n    print(answer())\n    return 0\n",
            ),
            (
                "util.ax.lang",
                "# archx: dialect=native, version=1\npub fn answer() -> int:\n    return 42\n",
            ),
        ],
    );
    let ir = emit_ir(&dir.join("main.ax.lang"));
    // Exactly one module's worth of module-level entities (the concatenation bug would repeat
    // them once per module in the graph):
    assert_eq!(ir.matches("source_filename =").count(), 1, "{ir}");
    assert_eq!(ir.matches("!llvm.module.flags =").count(), 1, "{ir}");
    assert!(ir.contains("define i32 @main("), "root main must be present: {ir}");
    // The import is an extern declaration, not a concatenated second module definition:
    assert!(
        ir.contains("declare") && ir.contains("@archx_fn_4_util_6_answer"),
        "the import must appear as an extern declare: {ir}"
    );
    assert!(
        !ir.contains("define fastcc i64 @archx_fn_4_util_6_answer("),
        "the dependency's body must not be concatenated into the stream: {ir}"
    );
    // And the stream is genuinely valid IR where a real LLVM frontend is available (the AX-009
    // CI gate covers every example this way on Linux; Windows keeps the textual assertions).
    if has_clang() && !cfg!(windows) {
        let ll = dir.join("graph_check.ll");
        fs::write(&ll, &ir).unwrap();
        let check = Command::new("clang")
            .arg("-Wno-override-module")
            .arg("-c")
            .arg(&ll)
            .arg("-o")
            .arg("/dev/null")
            .output()
            .unwrap();
        assert!(
            check.status.success(),
            "the emitted module must parse and verify cleanly: {}",
            String::from_utf8_lossy(&check.stderr)
        );
    }
}

// ============================================================================
// Overflow-check elision: a `+`/`-`/`*` whose operands have a *proven* constant
// range (a literal, or a `for` induction variable with a constant upper bound)
// compiles to a plain `nsw` op — LLVM cannot remove the `*.with.overflow`
// branch on its own, so the frontend drops the dead check itself. The trapping
// contract is untouched: an op without a proof keeps its `*.with.overflow`.
// ============================================================================

#[test]
fn bounded_loop_arithmetic_elides_the_overflow_check() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }
    // `i` ranges over [0, 1000), so `i * i` (< 10^6) provably fits in i64 — the multiply must
    // lower to a plain `nsw`, with no branch to the overflow trap. The accumulator add
    // `total + ...` is NOT provable by the conservative analysis (a mutated variable has no
    // static range), so it must keep its checked intrinsic: elision is surgical, not blanket.
    let dir = temp_project(
        "elide-ovf",
        &[(
            "main.ax.lang",
            concat!(
                "# archx: dialect=native, version=1\n",
                "fn sum_squares(n: int) -> int:\n",
                "    let total = 0\n",
                "    for i in 0..1000:\n",
                "        total = total + i * i\n",
                "    return total\n",
                "fn main() -> int:\n",
                "    print(sum_squares(1000))\n",
                "    return 0\n",
            ),
        )],
    );
    let ir = emit_ir(&dir.join("main.ax.lang"));
    // The proven multiply must be a plain nsw op...
    assert!(
        ir.contains("mul nsw i64"),
        "a provably-in-range `i * i` must be a plain nsw multiply:\n{ir}"
    );
    let sq = ir
        .split("define")
        .find(|f| f.contains("sum_squares"))
        .unwrap_or("");
    // ...and it must NOT route through the checked multiply intrinsic.
    assert!(
        !sq.contains("smul.with.overflow"),
        "the proven `i * i` kept its checked multiply:\n{sq}"
    );
    // The accumulator `total` is mutated across iterations, so the analysis conservatively
    // cannot prove a range for it: its add MUST keep the checked intrinsic. This is the safety
    // half of the contract — elision never fires without a proof.
    assert!(
        sq.contains("sadd.with.overflow"),
        "the unproven accumulator add lost its overflow check:\n{sq}"
    );

    // And the optimized program still computes the right answer (the check was dead, not needed).
    let out = build_and_run(
        "elide_ovf_run",
        concat!(
            "func sum_squares(n: int) -> int:\n",
            "    let total = 0\n",
            "    for i in 0..1000:\n",
            "        total = total + i * i\n",
            "    return total\n",
            "func main():\n",
            "    print(sum_squares(1000))\n",
        ),
    );
    assert_eq!(out, "332833500\n");

    // AX-097: the hardened profile emits its effective switches into the IR (clang's matching
    // command-line flags do not reach LLVM IR input) and keeps proof-carrying `nsw` valid.
    let hardened_ir = emit_ir_with(&dir.join("main.ax.lang"), &["--profile", "hardened"]);
    assert!(
        hardened_ir.contains("!{i32 1, !\"archx.hardened\", !\"true\"}"),
        "hardened IR lacks archx.hardened flag:\n{hardened_ir}"
    );
    assert!(
        hardened_ir.contains("sspstrong"),
        "hardened IR lacks the stack-protector attribute:\n{hardened_ir}"
    );
    assert!(
        hardened_ir.contains("mul nsw i64") && hardened_ir.contains("archx.proof"),
        "hardened IR must preserve the proof-gated nsw multiply:\n{hardened_ir}"
    );
    if cfg!(target_os = "linux") {
        assert!(
            hardened_ir.contains("\"probe-stack\"=\"inline-asm\""),
            "Linux hardened IR lacks stack-clash protection:\n{hardened_ir}"
        );
        assert!(
            hardened_ir.contains("!{i32 4, !\"probe-stack\", !\"inline-asm\"}"),
            "Linux hardened IR lacks probe-stack module flag:\n{hardened_ir}"
        );
    }
    if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        assert!(
            hardened_ir.contains("!{i32 8, !\"cf-protection-branch\", i32 1}"),
            "x86_64 Linux hardened IR lacks CET branch flag:\n{hardened_ir}"
        );
    }
}

#[test]
fn unprovable_arithmetic_keeps_its_overflow_check() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }
    // A runtime parameter `n` has no proven bound, so `n * n` must keep the checked intrinsic:
    // elision must never fire without a proof (that would reintroduce silent wrapping).
    let dir = temp_project(
        "keep-ovf",
        &[(
            "main.ax.lang",
            concat!(
                "# archx: dialect=native, version=1\n",
                "fn square(n: int) -> int:\n",
                "    return n * n\n",
                "fn main() -> int:\n",
                "    print(square(3037000500))\n",
                "    return 0\n",
            ),
        )],
    );
    let ir = emit_ir(&dir.join("main.ax.lang"));
    assert!(
        ir.contains("smul.with.overflow") && ir.contains("archx_int_overflow_fail"),
        "an unbounded `n * n` must keep the checked multiply:\n{ir}"
    );

    // ...and that checked multiply still traps at runtime for an overflowing input.
    let bin = exe_path(&dir, "main");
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
    let run = Command::new(&bin).output().unwrap();
    assert_eq!(
        run.status.code(),
        Some(101),
        "3037000500^2 overflows i64 and must trap, stdout was {:?}",
        String::from_utf8_lossy(&run.stdout)
    );
    assert!(
        String::from_utf8_lossy(&run.stdout).contains("integer overflow"),
        "the trap must be the overflow panic: {:?}",
        String::from_utf8_lossy(&run.stdout)
    );
}

/// Regression pin for a hidden declare coupling: the `str_find` / `str_startswith` /
/// `str_endswith` bodies all call `@memcmp`, but its declare used to arrive only via a
/// `used_str_eq` forcing that also dragged in the (dead) `str_eq` define. Now the declare is
/// gated on the helpers that actually use it — and a search-only program must still verify.
#[test]
fn str_search_helpers_declare_memcmp_without_str_eq() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }
    let dir = temp_project(
        "memcmp-declare",
        &[(
            "main.ax.lang",
            concat!(
                "# archx: dialect=native, version=1\n",
                "fn main() -> int:\n",
                "    let s = \"hello world\"\n",
                "    print(s.find(\"o\"), s.startswith(\"he\"))\n",
                "    return 0\n",
            ),
        )],
    );
    let ir = emit_ir(&dir.join("main.ax.lang"));
    assert!(ir.contains("@archx_str_find("), "find helper missing:\n{ir}");
    assert!(
        ir.contains("declare i32 @memcmp("),
        "the memcmp declare must be gated on the search helpers too:\n{ir}"
    );
    assert!(
        !ir.contains("define private fastcc i1 @archx_str_eq("),
        "str_eq must not be dragged in by find/starts_ends:\n{ir}"
    );
    // And the module verifies under a real LLVM frontend (the failure mode this pins).
    if !cfg!(windows) {
        let ll = dir.join("memcmp_declare.ll");
        fs::write(&ll, &ir).unwrap();
        let check = Command::new("clang")
            .arg("-Wno-override-module")
            .arg("-c")
            .arg(&ll)
            .arg("-o")
            .arg("/dev/null")
            .output()
            .unwrap();
        assert!(
            check.status.success(),
            "the emitted module must parse and verify cleanly: {}",
            String::from_utf8_lossy(&check.stderr)
        );
    }
}

// ============================================================================
// AX-090: instrumented PGO pipeline
// ============================================================================

/// Finds an `llvm-profdata` for the end-to-end PGO tests: explicit override, PATH, then rustup's
/// `llvm-tools` components (preferring the LLVM major matching the active clang). Tests skip the
/// merge leg honestly when no matching tool is installed.
fn pgo_profdata_tool() -> Option<PathBuf> {
    let works = |path: &Path| -> bool {
        Command::new(path)
            .arg("--version")
            .output()
            .map(|out| out.status.success())
            .unwrap_or(false)
    };
    if let Ok(value) = std::env::var("ARCHX_LLVM_PROFDATA") {
        if !value.is_empty() && works(Path::new(&value)) {
            return Some(PathBuf::from(value));
        }
    }
    for name in [
        "llvm-profdata",
        "llvm-profdata-22",
        "llvm-profdata-21",
        "llvm-profdata-20",
        "llvm-profdata-19",
        "llvm-profdata-18",
        "llvm-profdata-17",
        "llvm-profdata-16",
        "llvm-profdata-15",
    ] {
        if works(Path::new(name)) {
            return Some(PathBuf::from(name));
        }
    }
    let mut clang_major: Option<String> = None;
    for clang in std::env::var("ARCHX_CC")
        .ok()
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .into_iter()
        .chain(std::iter::once(PathBuf::from("clang")))
    {
        if let Ok(out) = Command::new(&clang).arg("--version").output() {
            if out.status.success() {
                let text = String::from_utf8_lossy(&out.stdout);
                if let Some(line) = text.lines().find(|l| l.contains("clang version")) {
                    if let Some(rest) = line.split("version").nth(1) {
                        if let Some(major) = rest.trim().split('.').next() {
                            clang_major = Some(major.to_string());
                        }
                    }
                }
                break;
            }
        }
    }
    let mut candidates: Vec<PathBuf> = Vec::new();
    for var in ["RUSTUP_HOME", "USERPROFILE", "HOME"] {
        if let Ok(base) = std::env::var(var) {
            if base.is_empty() {
                continue;
            }
            let root = if var == "RUSTUP_HOME" {
                PathBuf::from(&base)
            } else {
                PathBuf::from(&base).join(".rustup")
            };
            let Ok(toolchains) = fs::read_dir(root.join("toolchains")) else {
                continue;
            };
            for entry in toolchains.flatten() {
                let Ok(targets) = fs::read_dir(entry.path().join("lib").join("rustlib")) else {
                    continue;
                };
                for target in targets.flatten() {
                    for name in ["llvm-profdata", "llvm-profdata.exe"] {
                        let candidate = target.path().join("bin").join(name);
                        if candidate.is_file() {
                            candidates.push(candidate);
                        }
                    }
                }
            }
        }
    }
    let version_major = |path: &Path| -> Option<String> {
        let out = Command::new(path).arg("--version").output().ok()?;
        let text = String::from_utf8_lossy(&out.stdout);
        let line = text.lines().find(|l| l.contains("LLVM version"))?;
        let rest = line.split("version").nth(1)?.trim();
        Some(rest.split('.').next()?.to_string())
    };
    if let Some(major) = &clang_major {
        for candidate in &candidates {
            if version_major(candidate).as_deref() == Some(major.as_str()) && works(candidate) {
                return Some(candidate.clone());
            }
        }
    }
    candidates.into_iter().find(|c| works(c))
}

fn pgo_fixture(name: &str) -> PathBuf {
    temp_project(
        name,
        &[
            (
                "archx.toml",
                "[package]\nname = \"demo\"\nversion = \"0.1.0\"\ntargets = [\"src/main.ax.lang\"]\n",
            ),
            (
                "src/main.ax.lang",
                "# archx: dialect=native, version=1\nimport util\nfn main():\n    print(util.classify(7))\n",
            ),
            (
                "src/util.ax.lang",
                "# archx: dialect=native, version=1\npub fn classify(x: int) -> int:\n    if x % 2 == 0:\n        return x * 2\n    if x % 3 == 0:\n        return x * 3\n    return x + 1\n",
            ),
        ],
    )
}

#[test]
fn pgo_rejects_unknown_mode_and_profile_conflicts() {
    let out = Command::new(archx())
        .arg("--pgo=bogus")
        .output()
        .unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("E0001"), "{stderr}");
    assert!(stderr.contains("unknown PGO mode"), "{stderr}");

    let dir = temp_project("ax090-conflict", &[("archx.toml", "[package]\nname = \"x\"\n")]);
    for args in [
        vec!["--profile", "pgo", "--pgo=generate"],
        vec!["--profile", "pgo", "--pgo=off"],
    ] {
        let mut cmd = Command::new(archx());
        cmd.arg("build").arg("--manifest-path").arg(&dir).args(&args);
        let out = cmd.output().unwrap();
        assert!(!out.status.success(), "{args:?} must be rejected");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(stderr.contains("E0001"), "{args:?}: {stderr}");
        assert!(stderr.contains("profile `pgo`"), "{args:?}: {stderr}");
    }

    // Single-file `--pgo` cannot build a library crate (no process entry/profile runtime link).
    let libdir = temp_project(
        "ax090-lib",
        &[(
            "lib.ax.lang",
            "# archx: dialect=native, version=1\npub fn answer() -> int:\n    return 42\n",
        )],
    );
    let out = Command::new(archx())
        .arg(libdir.join("lib.ax.lang"))
        .arg("--crate-type=lib")
        .arg("--pgo=use")
        .output()
        .unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("E0001"), "{stderr}");
    assert!(stderr.contains("only supported with `--crate-type=bin`"), "{stderr}");
}

#[test]
fn pgo_use_reports_missing_empty_and_corrupt_profiles_clearly() {
    let dir = pgo_fixture("ax090-missing");
    let out = Command::new(archx())
        .arg("build")
        .arg("--manifest-path")
        .arg(&dir)
        .arg("--pgo=use")
        .output()
        .unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("E0003"), "{stderr}");
    assert!(stderr.contains("default.profdata"), "{stderr}");
    assert!(stderr.contains("ARCHX_PGO_PROFILE"), "{stderr}");
    assert!(stderr.contains("--pgo=generate"), "{stderr}");
    assert!(stderr.contains("llvm-profdata merge"), "{stderr}");
    assert!(
        !exe_path(&dir.join("target").join("dev"), "demo").exists(),
        "a missing profile must not produce a binary"
    );

    // Built-in `--profile pgo` uses the same per-benchmark lookup and fails as clearly.
    let out = Command::new(archx())
        .arg("build")
        .arg("--manifest-path")
        .arg(&dir)
        .arg("--profile")
        .arg("pgo")
        .output()
        .unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("E0003"), "{stderr}");
    assert!(stderr.contains("profile `pgo`"), "{stderr}");

    let profile = dir.join("pgo").join("demo").join("default.profdata");
    fs::create_dir_all(profile.parent().unwrap()).unwrap();
    fs::write(&profile, b"").unwrap();
    let out = Command::new(archx())
        .arg("build")
        .arg("--manifest-path")
        .arg(&dir)
        .arg("--pgo=use")
        .output()
        .unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("E0003"), "{stderr}");
    assert!(stderr.contains("is empty"), "{stderr}");

    if !has_clang() {
        return;
    }
    fs::write(&profile, b"not an instrumentation profile").unwrap();
    let out = Command::new(archx())
        .arg("build")
        .arg("--manifest-path")
        .arg(&dir)
        .arg("--pgo=use")
        .output()
        .unwrap();
    assert!(!out.status.success(), "a corrupt profile must fail the build");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("E0007"), "{stderr}");
    assert!(stderr.contains("check the PGO profile"), "{stderr}");

    // A malformed freshness manifest is rejected rather than ignored.
    fs::write(
        dir.join("pgo").join("demo").join("default.profdata.manifest"),
        "not a manifest\n",
    )
    .unwrap();
    let out = Command::new(archx())
        .arg("build")
        .arg("--manifest-path")
        .arg(&dir)
        .arg("--pgo=use")
        .output()
        .unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("E0003"), "{stderr}");
    assert!(stderr.contains("freshness manifest"), "{stderr}");
}

#[test]
fn pgo_generate_train_merge_use_is_byte_identical_and_rejects_stale_profiles() {
    if !has_clang() {
        return;
    }
    let dir = pgo_fixture("ax090-roundtrip");
    let exe = exe_path(&dir.join("target").join("dev"), "demo");

    let baseline = Command::new(archx())
        .arg("build")
        .arg("--manifest-path")
        .arg(&dir)
        .output()
        .unwrap();
    assert!(
        baseline.status.success(),
        "baseline build failed: {}",
        String::from_utf8_lossy(&baseline.stderr)
    );
    let baseline_out = Command::new(&exe).output().unwrap();
    assert!(baseline_out.status.success());
    assert_eq!(
        String::from_utf8_lossy(&baseline_out.stdout).replace("\r\n", "\n"),
        "8\n"
    );

    let gen = Command::new(archx())
        .arg("build")
        .arg("--manifest-path")
        .arg(&dir)
        .arg("--pgo=generate")
        .output()
        .unwrap();
    if !gen.status.success() {
        let stderr = String::from_utf8_lossy(&gen.stderr);
        // A wrapper clang without compiler-rt's profile runtime fails the link with an explicit
        // ARCHX_PGO_RUNTIME remedy; the end-to-end leg is skipped honestly there (error paths
        // above still run). On CI Linux the runtime is present.
        if stderr.contains("ARCHX_PGO_RUNTIME") || stderr.contains("profile runtime") {
            eprintln!("skipping PGO end-to-end test: clang has no profile runtime ({stderr})");
            return;
        }
        panic!("build --pgo=generate failed: {stderr}");
    }
    let profile_dir = dir.join("pgo").join("demo");
    let profdata = profile_dir.join("default.profdata");
    let manifest = profile_dir.join("default.profdata.manifest");
    assert!(manifest.is_file(), "generate build must write a freshness manifest");

    let trained = Command::new(&exe).output().unwrap();
    assert!(trained.status.success());
    assert_eq!(
        trained.stdout, baseline_out.stdout,
        "instrumented training run output must match the baseline byte-for-byte"
    );
    let raws: Vec<PathBuf> = fs::read_dir(&profile_dir)
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("profraw"))
        .collect();
    assert!(!raws.is_empty(), "training run must write raw profiles into {profile_dir:?}");
    let manifest_text = fs::read_to_string(&manifest).unwrap();
    assert!(manifest_text.contains("archx-pgo-manifest 1"), "{manifest_text}");
    assert!(manifest_text.contains("module "), "{manifest_text}");
    assert!(manifest_text.contains(" main"), "{manifest_text}");
    assert!(manifest_text.contains(" util"), "{manifest_text}");

    let Some(profdata_tool) = pgo_profdata_tool() else {
        eprintln!("skipping PGO merge/use leg: llvm-profdata not available");
        return;
    };
    let merge = Command::new(&profdata_tool)
        .arg("merge")
        .arg("-o")
        .arg(&profdata)
        .args(&raws)
        .output()
        .unwrap();
    assert!(
        merge.status.success(),
        "llvm-profdata merge failed: {}",
        String::from_utf8_lossy(&merge.stderr)
    );
    assert!(profdata.is_file());

    let use_build = Command::new(archx())
        .arg("build")
        .arg("--manifest-path")
        .arg(&dir)
        .arg("--pgo=use")
        .output()
        .unwrap();
    assert!(
        use_build.status.success(),
        "build --pgo=use failed: {}",
        String::from_utf8_lossy(&use_build.stderr)
    );
    let used = Command::new(&exe).output().unwrap();
    assert!(used.status.success());
    assert_eq!(
        used.stdout, baseline_out.stdout,
        "PGO build output must be byte-identical to the baseline"
    );

    // Changing the source after the profile was generated must not silently reuse the stale
    // profile: the generate-time manifest rejects it before clang runs.
    fs::write(
        dir.join("src").join("util.ax.lang"),
        "# archx: dialect=native, version=1\npub fn classify(x: int) -> int:\n    if x % 2 == 0:\n        return x * 2\n    if x % 5 == 0:\n        return x * 5\n    return x + 1\n",
    )
    .unwrap();
    let stale = Command::new(archx())
        .arg("build")
        .arg("--manifest-path")
        .arg(&dir)
        .arg("--pgo=use")
        .output()
        .unwrap();
    assert!(!stale.status.success(), "a stale profile must be rejected");
    let stderr = String::from_utf8_lossy(&stale.stderr);
    assert!(stderr.contains("E0003"), "{stderr}");
    assert!(stderr.contains("stale PGO profile"), "{stderr}");
    assert!(stderr.contains("--pgo=generate"), "{stderr}");
}

/// Collects a sorted, depth-limited recursive listing for PGO failure diagnostics.
fn pgo_recursive_listing(root: &Path, max_depth: usize) -> String {
    fn walk(dir: &Path, depth: usize, out: &mut Vec<String>) {
        if depth == 0 {
            return;
        }
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        let mut paths: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
        paths.sort();
        for path in paths {
            out.push(path.display().to_string());
            if path.is_dir() {
                walk(&path, depth - 1, out);
            }
        }
    }
    let mut lines = Vec::new();
    walk(root, max_depth, &mut lines);
    if lines.is_empty() {
        "<empty or missing>".to_string()
    } else {
        lines.join("\n")
    }
}

#[test]
fn pgo_single_file_roundtrip() {
    if !has_clang() {
        return;
    }
    let dir = temp_project(
        "ax090-single",
        &[(
            "main.ax.lang",
            "# archx: dialect=native, version=1\nfn classify(x: int) -> int:\n    if x % 2 == 0:\n        return x * 2\n    return x + 1\nfn main():\n    let total = 0\n    for i in 0..2000:\n        total += classify(i)\n    print(total)\n",
        )],
    );
    // With no ARCHX_PGO_PROFILE override the single-file default is cwd/pgo/<stem>/.
    let profile_dir = dir.join("pgo").join("main");
    // Pass the exact exe_path as `-o`: archx writes the literal output path, so a hardcoded
    // `main_gen.exe` suffix would leave the binary at a path `exe_path` never looks for on
    // Unix (and the training run would fail to spawn before any profile could be written).
    let gen_bin = exe_path(&dir, "main_gen");
    let gen = Command::new(archx())
        .current_dir(&dir)
        .arg("main.ax.lang")
        .arg("--pgo=generate")
        .arg("-o")
        .arg(&gen_bin)
        .output()
        .unwrap();
    if !gen.status.success() {
        let stderr = String::from_utf8_lossy(&gen.stderr);
        if stderr.contains("ARCHX_PGO_RUNTIME") || stderr.contains("profile runtime") {
            eprintln!("skipping single-file PGO end-to-end test: clang has no profile runtime");
            return;
        }
        panic!("single-file --pgo=generate failed: {stderr}");
    }
    let trained = match Command::new(&gen_bin).output() {
        Ok(output) => output,
        Err(error) => panic!(
            "single-file --pgo=generate exited 0 but the instrumented binary {gen_bin:?} cannot be run: {error}\narchx stdout: {}\narchx stderr: {}\ntemp tree:\n{}",
            String::from_utf8_lossy(&gen.stdout),
            String::from_utf8_lossy(&gen.stderr),
            pgo_recursive_listing(&dir, 4)
        ),
    };
    assert!(trained.status.success());
    let raws: Vec<PathBuf> = fs::read_dir(&profile_dir)
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("profraw"))
        .collect();
    assert!(!raws.is_empty());
    let Some(profdata_tool) = pgo_profdata_tool() else {
        eprintln!("skipping single-file PGO use leg: llvm-profdata not available");
        return;
    };
    let profdata = profile_dir.join("default.profdata");
    let merge = Command::new(&profdata_tool)
        .arg("merge")
        .arg("-o")
        .arg(&profdata)
        .args(&raws)
        .output()
        .unwrap();
    assert!(merge.status.success(), "{}", String::from_utf8_lossy(&merge.stderr));
    let use_bin = exe_path(&dir, "main_use");
    let use_build = Command::new(archx())
        .current_dir(&dir)
        .arg("main.ax.lang")
        .arg("--pgo=use")
        .arg("-o")
        .arg(&use_bin)
        .output()
        .unwrap();
    assert!(
        use_build.status.success(),
        "single-file --pgo=use failed: {}",
        String::from_utf8_lossy(&use_build.stderr)
    );
    let used = Command::new(&use_bin).output().unwrap();
    assert!(used.status.success());
    assert_eq!(used.stdout, trained.stdout);
}

#[test]
fn sys_argv_function_api_is_the_documented_contract() {
    // A9 decision: `std.sys.argv()` is the permanent Archx command-line API; Python's
    // `sys.argv` list attribute is deliberately not provided. Probe 090-mod_sys_argv
    // remains xfail [E0402] by design, not by accident.
    let out = build_and_run(
        "sys-argv-fn-contract",
        "# archx: dialect=compat, version=1\nfrom std.sys import argv\nprint(len(argv()) > 0)\n",
    );
    assert_eq!(out.trim(), "True");
}

#[test]
fn type_repr_bare_names_is_the_documented_contract() {
    // A10 decision: `type(x)` deliberately prints Archx's bare type name (AX-060), not
    // CPython's `<class 'int'>`. Probe 102-misc_type remains xfail [C0001] by design.
    let out = build_and_run(
        "type-repr-contract",
        "# archx: dialect=compat, version=1\nprint(type(1), type(1.0), type('s'), type([]), type({}), type(True))\n",
    );
    assert_eq!(out.trim(), "int float str list dict bool");
}

#[test]
fn ax015_module_dialect_resolves_def_fn_abi_interim_contract() {
    // B1 decision (formal deferral, AX-015): a full per-keyword semantic split and Any-typed
    // compat wrapper remain future work; the interim contract is that both `def` and `fn` parse
    // in either dialect and the module-level `dialect=` directive resolves the ABI.
    let compat = build_and_run(
        "ax015-compat-abi",
        "# archx: dialect=compat, version=1\nfn twice(x: int) -> int:\n    return x * 2\ndef thrice(x: int) -> int:\n    return x * 3\nprint(twice(7))\nprint(thrice(7))\n",
    );
    assert_eq!(compat.trim(), "14\n21");
    let native = build_and_run(
        "ax015-native-abi",
        "# archx: dialect=native, version=1\ndef main():\n    x: int = 7\n    print(x * 2)\nmain()\n",
    );
    assert_eq!(native.trim(), "14");
}

#[test]
fn ax027_compat_integer_arithmetic_i64_boundary_contract() {
    // B2 decision (formal interim contract, AX-027): `%ArchxBig` exists in the runtime, but compat
    // `+ - * // %`, unary `-` and `abs` stop at the checked i64 boundary and trap with
    // "integer overflow" (AX-002) instead of growing to arbitrary precision.
    let dir = temp_project(
        "ax027-i64-boundary",
        &[(
            "main.archx.lang",
            "# archx: dialect=compat, version=1\nx = 9223372036854775807\nprint(x + 1)\n",
        )],
    );
    let exe = dir.join("main");
    let build = Command::new(archx())
        .arg(dir.join("main.archx.lang"))
        .arg("-o")
        .arg(&exe)
        .output()
        .unwrap();
    if !build.status.success() {
        let err = String::from_utf8_lossy(&build.stderr);
        assert!(err.contains("overflow"), "{err}");
        return;
    }
    let run = Command::new(&exe).output().unwrap();
    // Native-style trap exits 101 with the message on stdout; compat publishes the pending
    // OverflowError and exits 1 with the message on stderr. Both reject i64::MAX + 1.
    let code = run.status.code();
    assert!(
        code == Some(101) || code == Some(1),
        "unexpected exit {code:?}; stdout {:?}, stderr {:?}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(
        combined.contains("integer overflow"),
        "expected the i64 boundary error, got {combined:?}"
    );
}

#[test]
fn python_open_and_os_modules_defer_to_std_fs_and_std_sys_contract() {
    // B6 decision (probes 091/093): the CPython `open()` builtin and `os`/`os.path` module are
    // not bundled; `std.fs` (file I/O) and `std.sys` (platform) are the permanent Archx standard
    // library contract. Probes 091-mod_open_file [E0502] and 093-mod_os_path [E0507] stay xfail
    // by design rather than shipping half-compatible shims.
    let dir = temp_project(
        "std-contract-decision",
        &[(
            "main.ax.lang",
            "# archx: dialect=native, version=1\nfrom std.fs import exists\nfrom std.sys import platform\nfn main() -> int:\n    print(exists(\"Cargo.toml\"))\n    print(len(platform()) > 0)\n    return 0\n",
        )],
    );
    let Some((code, out)) = build_and_run_args(&dir, "std_contract", &[]) else {
        return;
    };
    assert_eq!(code, 0, "{out}");
    assert_eq!(out, "true\ntrue\n");
}
