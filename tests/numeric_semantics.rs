//! AX-069 acceptance tests: integer/float numeric semantics per dialect.
//!
//! * Compat: at least 60 numeric edge cases (171 output lines here, many with several checks)
//!   are compared byte-for-byte against CPython, and against a pinned expected transcript so the
//!   test also runs when no interpreter is installed.
//! * Native: deterministic documented results are pinned, and every overflow / invalid
//!   conversion / zero-division numeric failure is checked to trap with exit code 101.
//! * IR: the emitted numeric code carries no fast-math flags (no reassoc/nnan/nsz/contract/...).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_DIR: AtomicUsize = AtomicUsize::new(0);

fn archx() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_archx"))
}

fn has_clang() -> bool {
    if let Ok(cc) = std::env::var("ARCHX_CC") {
        if Path::new(&cc).is_file() {
            return true;
        }
    }
    if Command::new("clang")
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
    {
        return true;
    }
    if cfg!(windows) && Path::new(r"C:\Program Files\LLVM\bin\clang.exe").is_file() {
        return true;
    }
    false
}

fn python_cmd() -> Option<String> {
    for name in ["python3", "python"] {
        if Command::new(name)
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            return Some(name.to_string());
        }
    }
    None
}

fn temp_dir(tag: &str) -> PathBuf {
    let n = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("archx-numeric-{tag}-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn exe_path(dir: &Path, stem: &str) -> PathBuf {
    let mut p = dir.join(stem);
    if cfg!(windows) {
        p.set_extension("exe");
    }
    p
}

struct Run {
    stdout: String,
    stderr: String,
    code: Option<i32>,
}

fn build_and_run(tag: &str, source: &str) -> Run {
    let dir = temp_dir(tag);
    let src = dir.join(format!("{tag}.archx.lang"));
    fs::write(&src, source).unwrap();
    let exe = exe_path(&dir, tag);
    let build = Command::new(archx())
        .arg(&src)
        .arg("-o")
        .arg(&exe)
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "archx failed to build `{tag}`:\n{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let out = Command::new(&exe).current_dir(&dir).output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n");
    let stderr = String::from_utf8_lossy(&out.stderr).replace("\r\n", "\n");
    let code = out.status.code();
    let _ = fs::remove_dir_all(&dir);
    Run { stdout, stderr, code }
}

const COMPAT_SOURCE: &str = r#"# archx: dialect=compat, version=1
def main():
    print(7 // 3, -7 // 3, 7 // -3, -7 // -3)
    print(7 % 3, -7 % 3, 7 % -3, -7 % -3)
    print(divmod(7, 3), divmod(-7, 3), divmod(7, -3), divmod(-7, -3))
    print(divmod(5, 2), divmod(-5, 2), divmod(5, -2), divmod(-5, -2))
    print(7.0 // 3.0, -7.0 // 3.0, 7.0 // -3.0, -7.0 // -3.0)
    print(7.0 % 3.0, -7.0 % 3.0, 7.0 % -3.0, -7.0 % -3.0)
    print(7.5 // 2.0, -7.5 // 2.0, 7.5 % 2.0, -7.5 % 2.0)
    print(5.0 % float('inf'), -5.0 % float('inf'), 5.0 % float('-inf'), -5.0 % float('-inf'))
    print(5.0 // float('inf'), -5.0 // float('inf'))
    print(7 / 2, -7 / 2, 1 / 3, 2 / 3, 10 / 3, -10 / 3)
    print(9223372036854775807 / 2, 9223372036854775807 // 2, -9223372036854775807 // 2)
    print(9223372036854775807 % 2, -9223372036854775807 % 2)
    print((10 ** 20) / 3, (2 ** 100) / (3 ** 50))
    print(2 ** 10, 2 ** 0, 2 ** -2, (-2) ** 3, (-2) ** -3)
    print(0 ** 0, 0 ** 1, 1 ** -1, (-1) ** -1, (-1) ** -2)
    print(2 ** 62, 2 ** 63, 2 ** 64, 10 ** 30, (-2) ** 63)
    print(2 ** 100 // 3, 2 ** 100 % 3, -(2 ** 100) // 3, -(2 ** 100) % 3)
    print((10 ** 30) ** -1, (10 ** 30) ** -3)
    print(2 ** 0.5, 4.0 ** 0.5, 2.0 ** -3, 2.0 ** -1075)
    print((-1.0) ** 1024, (-1.0) ** 1025, (-0.0) ** 3, (-0.0) ** 2)
    print(0.0 ** 0.0, (-0.0) ** 0.0, 0.0 ** 2.5, 2.0 ** 1000)
    print(0.0 / 1.0, -0.0, str(-0.0), -0.0 == 0.0, 0.0 * -1.0, -0.0 + 0.0)
    print(-0.0 + -0.0, -(-0.0), -0.0 * -1.0, -0.0 / 1.0, -0.0 / -1.0, abs(-0.0))
    print(float('inf'), float('-inf'), float('nan'))
    print(float('nan') == float('nan'), float('nan') != float('nan'), float('nan') < 1.0)
    print(float('nan') > 1.0, float('nan') <= 1.0, float('nan') >= 1.0)
    print(float('nan') == 1, float('nan') != 1, float('inf') > 1.0, float('-inf') < 1.0)
    print(float('inf') == float('inf'), float('inf') + float('-inf') != float('inf') + float('-inf'))
    print(1e308 * 10.0 == float('inf'), -1e308 * 10.0 == float('-inf'))
    print(float('1e-400'), float('1e400'), float('  inf  '), float('Infinity'), float('-NaN'))
    print(float(' 1.5 '), float('+2'), float('-.5'), float('1_000.5'))
    print(int('42'), int(' -17 '), int('+5'), int('1_000'))
    print(int(3.9), int(-3.9), int(-3.0), int(0.9), int(-0.9), int(1e15))
    print(int(-0.0), int(2.9999999999999996), int(-2.9999999999999996))
    print(int(-9223372036854775808.0), int(9223372036854774784.0))
    print(float(5), float(-5), float(2 ** 53 + 1), float(2 ** 60 + 12345))
    print(float(10 ** 30 + 1), float(10 ** 30 + 123456789), float(-(10 ** 30 + 1)))
    print((2 ** 53 + 1) == float(2 ** 53), (2 ** 53 + 1) > float(2 ** 53))
    print(9007199254740993 > 9007199254740992.0, 9007199254740993 == 9007199254740992.0)
    print(9007199254740993 < 9007199254740994.0, 9007199254740993 == 9007199254740992.5)
    print(10 ** 30 == 1e30, 10 ** 30 > 1e30, 10 ** 30 < 1e30, 1e30 == 10 ** 30)
    print(10 ** 400 > float('inf'), 10 ** 400 < float('inf'), 10 ** 400 == float('inf'))
    print(-(10 ** 400) > float('-inf'), -(10 ** 400) < float('-inf'))
    print(round(2.5), round(3.5), round(-2.5), round(-3.5), round(0.5), round(-0.5))
    print(round(2.675, 2), round(1.005, 2), round(2.567, 2), round(-2.567, 2))
    print(round(1.2345, 2), round(1.2345, 3), round(123.456, -1), round(0.0, 5), round(-0.0, 5))
    print(round(1234, -2), round(1250, -2), round(15, -1), round(25, -1), round(-15, -1), round(-25, -1))
    print(round(123456789012345678, -1), round(123456789012345678, -2))
    print(round(1234567890123456789, 0), round(1234567890123456789, 5))
    print(round(5.0, 0), round(-0.4, 0), round(-0.0, 0), round(2, 0))
    print(round(1e300, 10), round(1e300, 400), round(1e-300, -400), round(1e-300, 10))
    print(round(float('inf'), 10), round(float('-inf'), -10), round(float('nan'), 0) != round(float('nan'), 0))
    x = 2.675
    d = 2
    print(round(x, d), round(x, -1), round(float('nan'), d) != round(float('nan'), d))
    n = -2
    print(round(1234, n), round(15, n), round(-15, n))
    print(round(-7.239170728756835e+63, -25), round(1.4728304071258164e+79, -5))
    print(round(9.027236225722824e+238, -20))
    print(0.1 + 0.2, 0.1 * 3.0, 1e16 + 1.0, 1e16 + 2.0, 1e-323 / 10.0)
    print(1e15, 1e16, 1e17, 1e-4, 1e-5, 1.5e16, 1.5e-5)
    print(1234567890123456.0, 12345678901234567.0, 9999999999999998.0)
    print(0.000123, 0.0000123, -1e-5, -1e-4)
    print(2.2250738585072014e-308, 5e-324, 1.7976931348623157e308)
    # E1: subnormal repr pin — exact decimal expansion from the IEEE-754 bits (MSVC CRT
    # flushes subnormals in sprintf/strtod, so the %.*g round-trip cannot spell these).
    print(5e-324, 1e-323, 1.5e-323, 2e-323, 2.225073858507201e-308, 1e-310, -5e-324, -1.5e-323, -2.225073858507201e-308, 1.234e-320)
    print(12345678901234567890, 1 << 65, (1 << 65) >> 3, -(1 << 65) >> 3)
    print(2 ** 100 + 3 ** 50, 2 ** 100 - 3 ** 50, 2 ** 100 * 3 ** 50)
    print(-(2 ** 100) // 7, -(2 ** 100) % 7, (2 ** 100) // -7, (2 ** 100) % -7)
    try:
        print(7 // 0)
    except ZeroDivisionError:
        print('ZeroDivisionError://')
    try:
        print(7 % 0)
    except ZeroDivisionError:
        print('ZeroDivisionError:%')
    try:
        print(7.0 // 0.0, 7.0 % 0.0)
    except ZeroDivisionError:
        print('ZeroDivisionError:float')
    try:
        print(1 / 0)
    except ZeroDivisionError:
        print('ZeroDivisionError:/')
    try:
        print(0 ** -1)
    except ZeroDivisionError:
        print('ZeroDivisionError:intpow')
    try:
        print(0.0 ** -1.0)
    except ZeroDivisionError:
        print('ZeroDivisionError:floatpow')
    try:
        print(2.0 ** 1024)
    except OverflowError:
        print('OverflowError:pow')
    try:
        print(float(10 ** 400))
    except OverflowError:
        print('OverflowError:floatbig')
    try:
        print((10 ** 400) + 0.0)
    except OverflowError:
        print('OverflowError:mixedbig')
    try:
        print(int(float('inf')))
    except OverflowError:
        print('OverflowError:intinf')
    print(6.0 % -3.0, -6.0 % 3.0, -5.0 // float('inf'), 5.0 // float('-inf'))
    print(1.727414120987218e-179 // -2.651519284816759e+199)
    print(690848264825564125285108252478782501020120333796207859976 // 16886731087192614258)
    print(690848264825564125285108252478782501020120333796207859976 % 16886731087192614258)
    try:
        print(int(float('nan')))
    except ValueError:
        print('ValueError:intnan')
    try:
        print(round(float('inf')))
    except OverflowError:
        print('OverflowError:roundinf')
    try:
        print(round(float('nan')))
    except ValueError:
        print('ValueError:roundnan')
    try:
        print(7 % 0.0)
    except ZeroDivisionError:
        print('ZeroDivisionError:mixedmod')
    print(-7 % 3.0, 7 % -3.0, -7.0 // 3, 7 // 3.0)
    print(divmod(9223372036854775807, -7), divmod(-9223372036854775807, 7))
    print(round(2.675, 2) == 2.67, round(2.5) == 2, round(3.5) == 4)
main()
"#;

const COMPAT_EXPECTED: &str = r#"2 -3 -3 2
1 2 -2 -1
(2, 1) (-3, 2) (-3, -2) (2, -1)
(2, 1) (-3, 1) (-3, -1) (2, -1)
2.0 -3.0 -3.0 2.0
1.0 2.0 -2.0 -1.0
3.0 -4.0 1.5 0.5
5.0 inf -inf -5.0
0.0 -1.0
3.5 -3.5 0.3333333333333333 0.6666666666666666 3.3333333333333335 -3.3333333333333335
4.611686018427388e+18 4611686018427387903 -4611686018427387904
1 1
3.333333333333333e+19 1765780.963259017
1024 1 0.25 -8 -0.125
1 0 1.0 -1.0 1.0
4611686018427387904 9223372036854775808 18446744073709551616 1000000000000000000000000000000 -9223372036854775808
422550200076076467165567735125 1 -422550200076076467165567735126 2
9.999999999999999e-31 1e-90
1.4142135623730951 2.0 0.125 0.0
1.0 -1.0 -0.0 0.0
1.0 1.0 0.0 1.0715086071862673e+301
0.0 -0.0 -0.0 True -0.0 0.0
-0.0 0.0 0.0 -0.0 0.0 0.0
inf -inf nan
False True False
False False False
False True True True
True True
True True
0.0 inf inf inf nan
1.5 2.0 -0.5 1000.5
42 -17 5 1000
3 -3 -3 0 0 1000000000000000
0 2 -2
-9223372036854775808 9223372036854774784
5.0 -5.0 9007199254740992.0 1.1529215046068593e+18
1e+30 1e+30 -1e+30
False True
True False
True False
False False True False
False True False
True False
2 4 -2 -4 0 0
2.67 1.0 2.57 -2.57
1.23 1.234 120.0 0.0 -0.0
1200 1200 20 20 -20 -20
123456789012345680 123456789012345700
1234567890123456789 1234567890123456789
5.0 -0.0 -0.0 2
1e+300 1e+300 0.0 0.0
inf -inf True
2.67 0.0 True
1200 0 0
-7.239170728756835e+63 1.4728304071258164e+79
9.027236225722824e+238
0.30000000000000004 0.30000000000000004 1e+16 1.0000000000000002e+16 0.0
1000000000000000.0 1e+16 1e+17 0.0001 1e-05 1.5e+16 1.5e-05
1234567890123456.0 1.2345678901234568e+16 9999999999999998.0
0.000123 1.23e-05 -1e-05 -0.0001
2.2250738585072014e-308 5e-324 1.7976931348623157e+308
5e-324 1e-323 1.5e-323 2e-323 2.225073858507201e-308 1e-310 -5e-324 -1.5e-323 -2.225073858507201e-308 1.234e-320
12345678901234567890 36893488147419103232 4611686018427387904 -4611686018427387904
1267651318126217093349291975625 1267649882330241709644114435127 910043815000214977332758527534256632492715260325658624
-181092942889747057356671886483 5 -181092942889747057356671886483 -5
ZeroDivisionError://
ZeroDivisionError:%
ZeroDivisionError:float
ZeroDivisionError:/
ZeroDivisionError:intpow
ZeroDivisionError:floatpow
OverflowError:pow
OverflowError:floatbig
OverflowError:mixedbig
OverflowError:intinf
-0.0 0.0 -1.0 -1.0
-1.0
40910716304917264300117418685357756304
11837791653168077544
ValueError:intnan
OverflowError:roundinf
ValueError:roundnan
ZeroDivisionError:mixedmod
2.0 -2.0 -3.0 2.0
(-1317624576693539401, 0) (-1317624576693539401, 0)
True True True
"#;

const NATIVE_SOURCE: &str = r#"# archx: dialect=native, version=1
def main():
    print(7 // 3, -7 // 3, 7 // -3, -7 // -3)
    print(7 % 3, -7 % 3, 7 % -3, -7 % -3)
    print(7.0 // 3.0, -7.0 // 3.0, 7.0 // -3.0, -7.0 // -3.0)
    print(7.0 % 3.0, -7.0 % 3.0, 7.0 % -3.0, -7.0 % -3.0)
    print(6.0 % -3.0, -6.0 % 3.0, 5.0 % float('inf'), -5.0 % float('inf'))
    print(5.0 // float('inf'), -5.0 // float('inf'), -0.0 // 3.0)
    print(2 ** 10, 2 ** 0, (-2) ** 3, 2 ** -2, (-2) ** -3)
    # 1024.0, not 1024: native RequireMatching (AX-069) rejects float-to-int mixes.
    print(0.0 ** 0.0, 0.0 ** -1.0, 2.0 ** 1024.0)
    print(7 / 2, -7 / 2, 1 / 3, 9223372036854775807 / 2)
    print(0.0, -0.0, 1.0 / 0.0, -1.0 / 0.0, 0.0 / 0.0)
    print(7.0 / 0.0, 7.0 // 0.0, 7.0 % 0.0)
    print(float('inf'), float('-inf'), float('nan'))
    print(float('nan') == float('nan'), float('nan') != float('nan'), float('nan') < 1.0)
    print(int(3.9), int(-3.9), int(-0.0), int(2.5), int(1e18))
    print(float(5), float(-5), float(2 ** 53 + 1))
    print(round(2.5), round(3.5), round(-2.5), round(2.675, 2), round(1234, -2), round(15, -1))
    print(round(1e300, 10), round(float('inf'), 2), float('nan') != round(float('nan'), 2))
    print(1e16 + 2.0, 5e-324, 1e15, 1e-5)
    print((2 ** 53) + 1, -9223372036854775807 - 1)
    print(9007199254740993 > 9007199254740992.0, 9007199254740993 == 9007199254740992.0)
    print(round(-7.239170728756835e+63, -25))
main()
"#;

const NATIVE_EXPECTED: &str = r#"2 -3 -3 2
1 2 -2 -1
2.0 -3.0 -3.0 2.0
1.0 -1.0 1.0 -1.0
0.0 -0.0 5.0 -5.0
0.0 -0.0 -0.0
1024 1 -8 0.25 -0.125
1.0 inf inf
3.5 -3.5 0.3333333333333333 4.611686018427388e+18
0.0 -0.0 inf -inf nan
inf inf nan
inf -inf nan
false true false
3 -3 0 2 1000000000000000000
5.0 -5.0 9007199254740992.0
2 4 -2 2.67 1200 20
1e+300 inf true
1.0000000000000002e+16 5e-324 1000000000000000.0 1e-05
9007199254740993 -9223372036854775808
true false
-7.239170728756835e+63
"#;

#[test]
fn compat_numeric_edge_cases_match_cpython() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }
    // E1: `2.0 ** -1075` sits on the platform libm `pow` underflow edge that CPython inherits:
    // MSVC's CRT returns the smallest subnormal (`5e-324`) on Windows, while glibc/Darwin
    // libm flush it to `0.0` on Linux/macOS. Pin the transcript to the host CPython's spelling.
    let compat_expected = if cfg!(windows) {
        COMPAT_EXPECTED.replace(
            "1.4142135623730951 2.0 0.125 0.0",
            "1.4142135623730951 2.0 0.125 5e-324",
        )
    } else {
        COMPAT_EXPECTED.to_string()
    };
    let run = build_and_run("compat_numbers", COMPAT_SOURCE);
    assert_eq!(run.code, Some(0), "stderr:\n{}", run.stderr);
    assert_eq!(run.stdout, compat_expected, "compat numeric transcript drifted");
    let cases = run.stdout.lines().count();
    assert!(cases >= 60, "AX-069 needs at least 60 numeric cases, found {cases}");
    if let Some(py) = python_cmd() {
        let dir = temp_dir("py_numbers");
        let probe = dir.join("numbers.py");
        fs::write(&probe, COMPAT_SOURCE).unwrap();
        let out = Command::new(&py)
            .arg(&probe)
            .env("PYTHONIOENCODING", "utf-8")
            .env("PYTHONUTF8", "1")
            .output()
            .unwrap();
        let _ = fs::remove_dir_all(&dir);
        assert!(
            out.status.success(),
            "probe is not valid Python:\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let pyout = String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n");
        assert_eq!(pyout, compat_expected, "pinned compat output must equal CPython");
        assert_eq!(run.stdout, pyout, "compat stdout must match CPython byte-for-byte");
    }
}

#[test]
fn native_numeric_semantics_are_deterministic() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }
    let run = build_and_run("native_numbers", NATIVE_SOURCE);
    assert_eq!(run.code, Some(0), "stderr:\n{}", run.stderr);
    assert_eq!(run.stdout, NATIVE_EXPECTED, "native numeric transcript drifted");
}

#[test]
fn native_numeric_failures_trap_exit_101() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }
    let cases: [(&str, &str); 9] = [
        ("int_add_overflow", "x = 9223372036854775807\n    print(x + 1)"),
        ("int_mul_overflow", "x = 3037000500\n    print(x * x)"),
        ("int_pow_overflow", "print(2 ** 63)"),
        ("int_div_zero", "print(7 // 0)"),
        ("int_mod_zero", "print(7 % 0)"),
        ("int_float_nan", "print(int(float('nan')))"),
        ("int_float_inf", "print(int(float('inf')))"),
        ("round_nan", "print(round(float('nan')))"),
        ("round_overflow", "print(round(9223372036854775807, -1))"),
    ];
    for (tag, body) in cases {
        let source = format!(
            "# archx: dialect=native, version=1\ndef main():\n    {body}\n"
        );
        let run = build_and_run(tag, &source);
        assert_eq!(
            run.code,
            Some(101),
            "`{tag}` must trap with exit 101; stdout={:?} stderr={:?}",
            run.stdout,
            run.stderr
        );
        let all = format!("{}{}", run.stdout, run.stderr);
        assert!(
            all.contains("archx runtime panic"),
            "`{tag}` must report an archx runtime panic, got: {all}"
        );
    }
}

#[test]
fn numeric_ir_carries_no_fast_math_flags() {
    let dir = temp_dir("ir_flags");
    let src = dir.join("flags.archx.lang");
    fs::write(
        &src,
        "# archx: dialect=compat, version=1\ndef main():\n    a = 1.5\n    b = 2.5\n    print((a * b + a) / b % 3.0, a ** b, a // b, round(a, 2))\n",
    )
    .unwrap();
    let out = Command::new(archx())
        .arg(&src)
        .arg("--emit-ir")
        .output()
        .unwrap();
    let _ = fs::remove_dir_all(&dir);
    assert!(
        out.status.success(),
        "--emit-ir failed:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let ir = String::from_utf8_lossy(&out.stdout);
    let forbidden = [
        "fast",
        "reassoc",
        "nnan",
        "ninf",
        "nsz",
        "arcp",
        "contract",
        "afn",
    ];
    for line in ir.lines() {
        let code = line.trim_start();
        if code.starts_with(';') {
            continue; // human-readable IR comments are not flags
        }
        for tok in code.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
            assert!(
                !forbidden.contains(&tok),
                "emitted IR contains forbidden fast-math flag `{tok}` in: {line}"
            );
        }
    }
}
