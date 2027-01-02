//! AX-060 acceptance tests: tier-2 `any` hardening.
//!
//! * deterministic 10,000-expression differential fuzz against CPython (identical values and
//!   exception classes);
//! * dynamic failures become catchable compat exceptions with traceback spans, while native
//!   traps print `<file>:<line>:<col>`;
//! * `isinstance`/`type(x)` work for user structs/enums (tag-11 boxing) and builtins;
//! * per-dialect arithmetic: compat arbitrary-precision promotion / floor `%`, native checked
//!   overflow traps and IEEE `frem`, masked shifts.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_DIR: AtomicUsize = AtomicUsize::new(0);

fn archx() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_archx"))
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

fn temp_dir(tag: &str) -> PathBuf {
    let n = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("archx-any060-{tag}-{}-{n}", std::process::id()));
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

fn norm(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).replace("\r\n", "\n")
}

/// Normalises CPython's `type(e)` representation (`<class 'TypeError'>`) to Archx's natural
/// `type(x)` name (`TypeError`). Archx deliberately prints names rather than class objects.
fn normalise_py_types(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find("<class '") {
        out.push_str(&rest[..i]);
        let tail = &rest[i + "<class '".len()..];
        if let Some(end) = tail.find("'>") {
            out.push_str(&tail[..end]);
            rest = &tail[end + 2..];
        } else {
            out.push_str(&rest[i..]);
            rest = "";
        }
    }
    out.push_str(rest);
    out
}

fn compile_source(tag: &str, file_name: &str, source: &str) -> (PathBuf, PathBuf) {
    let dir = temp_dir(tag);
    let src = dir.join(file_name);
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
        norm(&build.stderr)
    );
    (dir, exe)
}

fn run_exe(dir: &Path, exe: &Path) -> Output {
    Command::new(exe).current_dir(dir).output().unwrap()
}

fn run_python(tag: &str, source: &str) -> Output {
    let python = python_cmd().expect("python not available");
    let dir = temp_dir(&format!("{tag}-py"));
    let py = dir.join(format!("{tag}.py"));
    fs::write(&py, source).unwrap();
    let out = Command::new(python)
        .arg("-W")
        .arg("ignore")
        .arg(&py)
        .env("PYTHONIOENCODING", "utf-8")
        .env("PYTHONUTF8", "1")
        .output()
        .unwrap();
    let _ = fs::remove_dir_all(&dir);
    out
}

fn assert_matches_cpython(tag: &str, source: &str) -> (String, String) {
    let (dir, exe) = compile_source(tag, &format!("{tag}.archx.lang"), source);
    let ax = run_exe(&dir, &exe);
    let _ = fs::remove_dir_all(&dir);
    let py = run_python(tag, source);
    let ax_out = norm(&ax.stdout);
    let py_out = normalise_py_types(&norm(&py.stdout));
    assert_eq!(
        ax.status.code(),
        py.status.code(),
        "`{tag}` exit code differs\narchx stderr: {}\npython stderr: {}",
        norm(&ax.stderr),
        norm(&py.stderr)
    );
    assert_eq!(
        ax_out, py_out,
        "`{tag}` stdout differs\narchx stderr: {}\npython stderr: {}",
        norm(&ax.stderr),
        norm(&py.stderr)
    );
    (ax_out, py_out)
}

const FUZZ_SOURCE: &str = r#"# archx: dialect=compat, version=1
VALS = [None, True, False, -3, -1, 0, 1, 2, 3, 7, 100, 0.5, -2.25, 3.5, -0.75, "ab", "xy", "", [1, 2], ["a", "b"], [], {"a": 1}, {}, {1, 2}]
state = 305419896
N = 10000
for i in range(N):
    state = (state * 1103515245 + 12345) % 2147483648
    ai = state % 24
    state = (state * 1103515245 + 12345) % 2147483648
    bi = state % 24
    state = (state * 1103515245 + 12345) % 2147483648
    k = state % 22
    if k == 6 and bi >= 11 and bi <= 14:
        bi = bi % 11
    a = VALS[ai]
    b = VALS[bi]
    z = None
    try:
        if k == 0:
            z = a + b
        elif k == 1:
            z = a - b
        elif k == 2:
            z = a * b
        elif k == 3:
            z = a / b
        elif k == 4:
            z = a // b
        elif k == 5:
            z = a % b
        elif k == 6:
            z = a ** b
        elif k == 7:
            z = a & b
        elif k == 8:
            z = a | b
        elif k == 9:
            z = a ^ b
        elif k == 10:
            z = a << b
        elif k == 11:
            z = a >> b
        elif k == 12:
            z = a == b
        elif k == 13:
            z = a != b
        elif k == 14:
            z = a < b
        elif k == 15:
            z = a > b
        elif k == 16:
            z = a <= b
        elif k == 17:
            z = a >= b
        elif k == 18:
            z = -a
        elif k == 19:
            z = ~a
        elif k == 20:
            z = a in b
        else:
            z = not a
        print("OK", z)
    except Exception as e:
        print("ERR", type(e))
"#;

#[test]
fn any_10k_fuzz_matches_cpython() {
    if !has_clang() || python_cmd().is_none() {
        eprintln!("skipping any_10k_fuzz_matches_cpython: clang or python not found");
        return;
    }
    let (dir, exe) = compile_source("ax060-fuzz", "fuzz.archx.lang", FUZZ_SOURCE);
    let ax = run_exe(&dir, &exe);
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(
        ax.status.code(),
        Some(0),
        "archx fuzz run failed: {}",
        norm(&ax.stderr)
    );
    let py = run_python("ax060-fuzz", FUZZ_SOURCE);
    assert_eq!(
        py.status.code(),
        Some(0),
        "python fuzz run failed: {}",
        norm(&py.stderr)
    );
    let ax_out = norm(&ax.stdout);
    let py_out = normalise_py_types(&norm(&py.stdout));
    let ax_lines: Vec<&str> = ax_out.lines().collect();
    let py_lines: Vec<&str> = py_out.lines().collect();
    assert_eq!(ax_lines.len(), 10_000, "fuzz must evaluate 10,000 expressions");
    assert_eq!(py_lines.len(), 10_000, "CPython fuzz transcript length");
    let mut ok = 0usize;
    let mut err = 0usize;
    for (i, (a, p)) in ax_lines.iter().zip(py_lines.iter()).enumerate() {
        if a.starts_with("OK ") {
            ok += 1;
        } else if a.starts_with("ERR ") {
            err += 1;
        }
        assert_eq!(
            a,
            p,
            "fuzz case #{i} diverges:\n  archx:  {a:?}\n  python: {p:?}"
        );
    }
    assert!(ok > 1_000, "fuzz must exercise successful results (got {ok})");
    assert!(err > 1_000, "fuzz must exercise TypeError/arithmetic errors (got {err})");
}

/// Regression: compiling a deep `elif` chain used to overflow the compiler's own
/// stack on Windows (`thread 'main' has overflowed its stack` while building
/// `ax060-fuzz` above: the parser's per-branch frames and the generics/lambda
/// rewrite's per-branch `rewrite_stmt` frames accumulated past the ~1MiB
/// Windows main-thread stack in debug builds). The parser and the rewrite now
/// walk `elif` chains iteratively, and the driver runs on a large-stack worker
/// thread as a safety net for the remaining recursive walks. A 60-branch chain
/// (nearly 3x the fuzz shape) plus 40-deep statement nesting must compile and
/// match CPython exactly.
#[test]
fn deep_elif_chain_and_nesting_compile_without_stack_overflow() {
    if !has_clang() || python_cmd().is_none() {
        eprintln!("skipping deep_elif_chain_and_nesting: clang or python not found");
        return;
    }
    let mut chain = String::from(
        "# archx: dialect=compat, version=1\ntotal = 0\nfor i in range(70):\n    try:\n        if i == 0:\n            total += 1\n",
    );
    for k in 1..60 {
        chain.push_str(&format!("        elif i == {k}:\n            total += {k}\n"));
    }
    chain.push_str(
        "        else:\n            total += 1000\n    except Exception:\n        total += 7\nprint(total)\n",
    );
    assert_matches_cpython("ax-deep-elif", &chain);

    let mut nested = String::from("# archx: dialect=compat, version=1\nx = 1\n");
    for depth in 0..40 {
        nested.push_str(&format!("{}if x > 0:\n", "    ".repeat(depth)));
    }
    nested.push_str(&format!("{}print(x)\n", "    ".repeat(40)));
    assert_matches_cpython("ax-deep-nesting", &nested);
}

#[test]
fn any_dynamic_errors_are_catchable_with_traceback_and_native_spans() {
    if !has_clang() {
        eprintln!("skipping dynamic error test: clang not found");
        return;
    }
    // 1. Compat: every dynamic failure is a catchable Python-class exception (class parity with
    // CPython is checked separately from exact wording, which differs between Python versions).
    let compat = r#"# archx: dialect=compat, version=1
def show(f):
    try:
        print(f())
    except Exception as e:
        print(type(e), str(e))

def idx():
    xs = [1, 2]
    k = 5
    return xs[k]
def idxstr():
    s = "ab"
    k = 5
    return s[k]
def lenf(a):
    return len(a)
def badlen():
    return lenf(1)
def get(a, b):
    return a[b]
def badidx():
    return get([1], "x")
def unhash():
    return get({1: 2}, [1])
def missingkey():
    return get({"a": 1}, "z")
def neg(a):
    return -a
def badneg():
    return neg("x")
def bitorf(a, b):
    return a | b
def bitor():
    return bitorf([1], [2])
def inf(a, b):
    return a in b
def badin():
    return inf(1, 2)
def subf(a, b):
    return a - b
def badsub():
    return subf("a", 1)
def cmpf(a, b):
    return a < b
def badcmp():
    return cmpf("a", 1)
def modf(a, b):
    return a % b
def divz():
    return modf(1, 0)
def shl(a, b):
    return a << b
def shift():
    return shl(1, -1)
show(idx); show(idxstr); show(badlen); show(badidx); show(unhash); show(missingkey)
show(badneg); show(bitor); show(badin); show(badsub); show(badcmp); show(divz); show(shift)
"#;
    let (dir, exe) = compile_source("ax060-err", "errors.archx.lang", compat);
    let ax = run_exe(&dir, &exe);
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(ax.status.code(), Some(0), "stderr: {}", norm(&ax.stderr));
    let ax_out = norm(&ax.stdout);
    let expected_classes = [
        "IndexError",
        "IndexError",
        "TypeError",
        "TypeError",
        "TypeError",
        "KeyError",
        "TypeError",
        "TypeError",
        "TypeError",
        "TypeError",
        "TypeError",
        "ZeroDivisionError",
        "ValueError",
    ];
    let lines: Vec<&str> = ax_out.lines().collect();
    assert_eq!(lines.len(), expected_classes.len(), "got:\n{ax_out}");
    for (line, class) in lines.iter().zip(expected_classes.iter()) {
        assert!(
            line.starts_with(&format!("{class} ")),
            "expected {class}, got {line:?}"
        );
    }
    for needle in [
        "TypeError unsupported operand type(s) for -: 'str' and 'int'",
        "TypeError '<' not supported between instances of 'str' and 'int'",
        "TypeError object of type 'int' has no len()",
        "TypeError list indices must be integers or slices, not str",
        "TypeError bad operand type for unary -: 'str'",
        "TypeError unsupported operand type(s) for |: 'list' and 'list'",
        "ZeroDivisionError division by zero",
        "ValueError negative shift count",
        "IndexError list index out of range",
        "IndexError string index out of range",
    ] {
        assert!(ax_out.contains(needle), "missing {needle:?} in:\n{ax_out}");
    }
    // Class parity against CPython (stdout type names after normalisation).
    let py = run_python("ax060-err", compat);
    let py_classes: Vec<String> = normalise_py_types(&norm(&py.stdout))
        .lines()
        .map(|l| l.split_whitespace().next().unwrap_or("").to_string())
        .collect();
    let ax_classes: Vec<String> = lines
        .iter()
        .map(|l| l.split_whitespace().next().unwrap_or("").to_string())
        .collect();
    assert_eq!(ax_classes, py_classes, "dynamic error classes diverge from CPython");

    // 2. Compat uncaught dynamic error: real traceback with per-frame source lines (exit 1), not
    // a location-less panic.
    let uncaught = r#"# archx: dialect=compat, version=1
def f(a, b):
    return a - b

def g():
    return f("hi", 1)

print("before")
print(g())
"#;
    let (dir, exe) = compile_source("ax060-uncaught", "uncaught.archx.lang", uncaught);
    let out = run_exe(&dir, &exe);
    let _ = fs::remove_dir_all(&dir);
    let stdout = norm(&out.stdout);
    let stderr = norm(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "stderr:\n{stderr}");
    assert_eq!(stdout, "before\n");
    assert!(stderr.starts_with("Traceback (most recent call last):\n"), "{stderr}");
    assert!(
        stderr.contains("  File \"uncaught.archx.lang\", line 9, in <module>"),
        "{stderr}"
    );
    assert!(
        stderr.contains("  File \"uncaught.archx.lang\", line 6, in g"),
        "{stderr}"
    );
    assert!(
        stderr.contains("  File \"uncaught.archx.lang\", line 3, in f"),
        "{stderr}"
    );
    assert!(
        stderr.ends_with("TypeError: unsupported operand type(s) for -: 'str' and 'int'\n"),
        "{stderr}"
    );
    assert!(!stderr.contains("archx runtime panic"), "{stderr}");

    // 3. Native dynamic failure: exit-101 trap carries `<file>:<line>:<col>` and the TypeError.
    let native = r#"# archx: dialect=native, version=1
def sub(a, b):
    return a - b

def main():
    let xs = [1, "s"]
    print(sub(xs[1], xs[0]))
"#;
    let (dir, exe) = compile_source("ax060-nat-err", "nat_err.archx.lang", native);
    let out = run_exe(&dir, &exe);
    let _ = fs::remove_dir_all(&dir);
    let text = norm(&out.stdout);
    assert_eq!(out.status.code(), Some(101), "stdout: {text}");
    assert!(
        text.contains("archx runtime panic: nat_err.archx.lang:3:"),
        "native trap must include the expression span, got: {text}"
    );
    assert!(
        text.contains("TypeError: unsupported operand type(s) for -: 'str' and 'int'"),
        "got: {text}"
    );

    // 4. Native dynamic overflow traps (checked fast path deopts to the trapping helper).
    let native_ovf = r#"# archx: dialect=native, version=1
def add(a, b):
    return a + b

def main():
    let xs = [9223372036854775807, 1]
    print(add(xs[0], xs[1]))
"#;
    let (dir, exe) = compile_source("ax060-nat-ovf", "nat_ovf.archx.lang", native_ovf);
    let out = run_exe(&dir, &exe);
    let _ = fs::remove_dir_all(&dir);
    let text = norm(&out.stdout);
    assert_eq!(out.status.code(), Some(101), "stdout: {text}");
    assert!(
        text.contains("archx runtime panic: nat_ovf.archx.lang:3:")
            && text.contains("OverflowError: integer overflow"),
        "got: {text}"
    );
}

#[test]
fn any_isinstance_type_and_user_types() {
    if !has_clang() {
        eprintln!("skipping user type test: clang not found");
        return;
    }
    let source = r#"# archx: dialect=compat, version=1
class Point:
    x: int
    y: int
    def __init__(self, x: int, y: int):
        self.x = x
        self.y = y

struct Box:
    label: str
    nums: list[int]

enum Colour:
    Red(int)
    Blue

def describe(v):
    print(type(v), isinstance(v, Point), isinstance(v, Box), isinstance(v, Colour), isinstance(v, int))

def kinds(v):
    print(type(v), isinstance(v, int), isinstance(v, bool), isinstance(v, float), isinstance(v, str), isinstance(v, list), isinstance(v, dict), isinstance(v, set))

p = Point(1, 2)
describe(p)
b = Box("hi", [1, 2])
describe(b)
c = Colour.Red(5)
describe(c)
print(type(p), isinstance(p, Point), isinstance(p, Box), isinstance(p, Colour))
print(type(b), isinstance(b, Box))
print(type(c), isinstance(c, Colour))
print(type(None), isinstance(None, NoneType))
print(type((1, 2)), isinstance((1, 2), tuple), isinstance((1, 2), list))
kinds(True)
kinds(False)
kinds(1)
kinds(2 ** 100)
kinds(2.5)
kinds("x")
kinds([1])
kinds({"a": 1})
kinds({1})
kinds(None)
try:
    raise ValueError("boom")
except Exception as e:
    print(type(e), str(e))
"#;
    let (dir, exe) = compile_source("ax060-user", "user.archx.lang", source);
    let out = run_exe(&dir, &exe);
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", norm(&out.stderr));
    let got = norm(&out.stdout);
    let expected = "\
Point True False False False
Box False True False False
Colour False False True False
Point True False False
Box True
Colour True
NoneType True
tuple True False
bool True True False False False False False
bool True True False False False False False
int True False False False False False False
int True False False False False False False
float False False True False False False False
str False False False True False False False
list False False False False True False False
dict False False False False False True False
set False False False False False False True
NoneType False False False False False False False
ValueError boom
";
    assert_eq!(got, expected);

    // Native dialect: `isinstance(True, int)` keeps the static Archx strict-type contract even
    // through an `any` value; user types still round-trip with names.
    let native = r#"# archx: dialect=native, version=1
struct P:
    x: int
    y: int

def describe(v):
    print(type(v), isinstance(v, P), isinstance(v, int))

fn main():
    let xs = [P(1, 2), True, 7]
    describe(xs[0])
    describe(xs[1])
    describe(xs[2])
"#;
    let (dir, exe) = compile_source("ax060-user-nat", "user_nat.archx.lang", native);
    let out = run_exe(&dir, &exe);
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", norm(&out.stderr));
    assert_eq!(
        norm(&out.stdout),
        "P true false\nbool false false\nint false true\n"
    );
}

#[test]
fn any_compat_and_native_dialect_semantics_are_explicit() {
    if !has_clang() {
        eprintln!("skipping dialect semantics test: clang not found");
        return;
    }
    let body = r#"def mod(a, b):
    return a % b
def shl(a, b):
    return a << b
def add(a, b):
    return a + b
print(mod(-7.0, 3.0), mod(7.0, -3.0), mod(-7, 3), mod(7, -3))
# maxint + 1: compat grows, native traps (not run under native here)
print(shl(1, 70))
"#;
    let compat = format!("# archx: dialect=compat, version=1\n{body}print(add(9223372036854775807, 1))\n");
    let (out, _) = assert_matches_cpython("ax060-compat-sem", &compat);
    assert_eq!(
        out,
        "2.0 -2.0 2 -2\n1180591620717411303424\n9223372036854775808\n"
    );

    let native = "# archx: dialect=native, version=1\nfn main():\n    let m = -7.0 % 3.0\n    let n = 7.0 % -3.0\n    let sh = 1 << 70\n    print(m, n, -7 % 3, 7 % -3, sh)\n".to_string();
    let (dir, exe) = compile_source("ax060-native-sem", "native_sem.archx.lang", &native);
    let out = run_exe(&dir, &exe);
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", norm(&out.stderr));
    // Native: IEEE frem (-1.0/1.0); same floor `%` for ints; masked shift count (70 & 63 = 6).
    assert_eq!(norm(&out.stdout), "-1.0 1.0 2 -2 64\n");
}

#[test]
fn any_bigint_and_float_edge_cases_match_cpython() {
    if !has_clang() || python_cmd().is_none() {
        eprintln!("skipping bigint edge test: clang or python not found");
        return;
    }
    let source = r#"# archx: dialect=compat, version=1
def add(a, b):
    return a + b
def sub(a, b):
    return a - b
def mul(a, b):
    return a * b
def mod(a, b):
    return a % b
def fdiv(a, b):
    return a // b
def eq(a, b):
    return a == b
def lt(a, b):
    return a < b
def neg(a):
    return -a
def inv(a):
    return ~a
print(add(9223372036854775807, 1))
print(sub(-9223372036854775808, 1))
print(mul(2 ** 60, 1024))
print(add(2 ** 100, 1))
print(fdiv(2 ** 100, 3), mod(2 ** 100, 3))
print(eq(2 ** 53 + 1, float(2 ** 53)), lt(float(2 ** 53), 2 ** 53 + 1))
print(eq(1, 1.0), eq(True, 1), eq(True, True))
print(neg(2 ** 100), inv(2 ** 100))
print(neg(True), inv(True), inv(False))
print((2 ** 100) / 2, (2 ** 100) / 3)
"#;
    assert_matches_cpython("ax060-big", source);
}

#[test]
fn any_ir_has_checked_fast_path_and_spanned_failure_runtime() {
    if !has_clang() {
        eprintln!("skipping any IR test: clang not found");
        return;
    }
    let source = "# archx: dialect=compat, version=1\n\
def f(a, b):\n\
\x20   return a * b + a % b\n\
print(f(2, 3))\n";
    let dir = temp_dir("ax060-ir");
    let src = dir.join("ir.archx.lang");
    fs::write(&src, source).unwrap();
    let out = Command::new(archx())
        .arg(&src)
        .arg("--emit-ir")
        .output()
        .unwrap();
    let _ = fs::remove_dir_all(&dir);
    assert!(out.status.success(), "compile failed: {}", norm(&out.stderr));
    let ir = norm(&out.stdout);
    assert!(
        ir.contains("@llvm.smul.with.overflow.i64"),
        "dynamic `*` fast path must be checked"
    );
    assert!(ir.contains("any.spec.ovf"), "overflow must deopt to the generic helper");
    assert!(ir.contains("@archx_any_binop"), "generic semantics helper missing");
    assert!(ir.contains("@archx_any_error_msg"), "formatter helper missing");
    // E4/LNK1227: the root module defines the shared location slot once (plain thread_local global);
    // non-root modules only declare it external.
    assert!(ir.contains("@__archx_any_loc = thread_local global i64 0"), "location slot missing");
    assert!(
        !ir.contains("call void @archx_type_fail"),
        "dynamic failures must not route through the old generic panic"
    );
}
