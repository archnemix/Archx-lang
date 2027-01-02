//! AX-054 acceptance tests: `*args`, `**kwargs`, keyword-only parameters, `f(*xs)`, `f(**d)`,
//! combined defaults/keywords, CPython-differential call shapes, static and runtime binding
//! errors, native typed lowering, ownership/return semantics, IR evidence, and `-O1` / ASan stress
//! when the host toolchain supports it.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

/// E4: on Windows the ASan exe needs clang_rt.asan_dynamic-x86_64.dll from the clang resource
/// dir, which is not on PATH (without it the loader fails before main: STATUS_DLL_NOT_FOUND,
/// exit 3221225781). Returns the PATH override for that run only.
fn win_asan_path() -> Option<(&'static str, std::ffi::OsString)> {
    if !cfg!(windows) {
        return None;
    }
    let clang = clang_program()?;
    let resource = Command::new(&clang).arg("-print-resource-dir").output().ok()?;
    let dir = std::path::Path::new(String::from_utf8_lossy(&resource.stdout).trim())
        .join("lib")
        .join("windows");
    let mut path = dir.into_os_string();
    path.push(";");
    path.push(std::env::var_os("PATH").unwrap_or_default());
    Some(("PATH", path))
}

static NEXT_DIR: AtomicUsize = AtomicUsize::new(0);

fn archx() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_archx"))
}

fn python_cmd() -> Option<String> {
    for candidate in ["python3", "python"] {
        if Command::new(candidate)
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            return Some(candidate.to_string());
        }
    }
    None
}

fn clang_program() -> Option<String> {
    if let Ok(cc) = std::env::var("ARCHX_CC") {
        if Path::new(&cc).is_file() {
            return Some(cc);
        }
    }
    if Command::new("clang")
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
    {
        return Some("clang".to_string());
    }
    if cfg!(windows) {
        let path = r"C:\Program Files\LLVM\bin\clang.exe";
        if Path::new(path).is_file() {
            return Some(path.to_string());
        }
    }
    None
}

fn temp_dir(tag: &str) -> PathBuf {
    let n = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "archx-varargs-{tag}-{}-{n}",
        std::process::id()
    ));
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

fn build_and_run(tag: &str, source: &str) -> (String, String, std::process::ExitStatus) {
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
        norm(&build.stderr)
    );
    let output = Command::new(&exe).current_dir(&dir).output().unwrap();
    let stdout = norm(&output.stdout);
    let stderr = norm(&output.stderr);
    let _ = fs::remove_dir_all(&dir);
    (stdout, stderr, output.status)
}

fn assert_matches_cpython(tag: &str, source: &str) {
    let Some(python) = python_cmd() else {
        eprintln!("skipping cpython comparison for {tag}: python not found");
        return;
    };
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
        norm(&build.stderr)
    );
    let got = Command::new(&exe).current_dir(&dir).output().unwrap();

    let py_src = dir.join(format!("{tag}.py"));
    fs::write(&py_src, source).unwrap();
    let want = Command::new(&python)
        .arg(&py_src)
        .env("PYTHONIOENCODING", "utf-8")
        .env("PYTHONUTF8", "1")
        .output()
        .unwrap();

    let got_out = norm(&got.stdout);
    let want_out = norm(&want.stdout);
    assert_eq!(
        got.status.code(),
        want.status.code(),
        "`{tag}` exit code differs\narchx stderr: {}\npython stderr: {}",
        norm(&got.stderr),
        norm(&want.stderr)
    );
    assert_eq!(
        got_out, want_out,
        "`{tag}` stdout differs\narchx stderr: {}\npython stderr: {}",
        norm(&got.stderr),
        norm(&want.stderr)
    );
    let _ = fs::remove_dir_all(&dir);
}

fn emit_ir(tag: &str, source: &str) -> String {
    let dir = temp_dir(&format!("{tag}-ir"));
    let src = dir.join(format!("{tag}.archx.lang"));
    fs::write(&src, source).unwrap();
    let output = Command::new(archx())
        .arg(&src)
        .arg("--emit-ir")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "archx --emit-ir failed:\n{}",
        norm(&output.stderr)
    );
    let ir = norm(&output.stdout);
    let _ = fs::remove_dir_all(&dir);
    ir
}

fn expect_diag(tag: &str, source: &str, needles: &[&str]) {
    let dir = temp_dir(&format!("{tag}-diag"));
    let src = dir.join("bad.archx.lang");
    fs::write(&src, source).unwrap();
    let output = Command::new(archx())
        .arg(&src)
        .arg("--emit-ir")
        .output()
        .unwrap();
    let stderr = norm(&output.stderr);
    assert!(
        !output.status.success(),
        "expected a diagnostic for:\n{source}"
    );
    for needle in needles {
        assert!(
            stderr.contains(needle),
            "expected `{needle}` in diagnostic:\n{stderr}"
        );
    }
    let _ = fs::remove_dir_all(&dir);
}

fn asan_supported(dir: &Path, clang: &str) -> bool {
    let probe = dir.join("asan_probe.c");
    fs::write(&probe, "int main(void) { return 0; }\n").unwrap();
    let exe = exe_path(dir, "asan_probe");
    Command::new(clang)
        .args(["-fsanitize=address", "-fno-omit-frame-pointer"])
        .arg(&probe)
        .arg("-o")
        .arg(&exe)
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

/// Acceptance: a dozen CPython-differential call shapes covering `*args`, `**kwargs`,
/// keyword-only parameters, defaults, `f(*xs)`, `f(**d)`, combined unpacking, forwarding and
/// `print(*xs)`.
#[test]
fn compat_varargs_kwargs_and_call_shapes_match_cpython() {
    let source = r#"# archx: dialect=compat, version=1
def total(*args):
    s = 0
    for a in args:
        s += a
    return s

def show(**kw):
    return len(kw)

def greet(name, punct="!"):
    return name + punct

def best(a, b=10, *rest, scale=1, **opts):
    t = a + b + scale
    for r in rest:
        t += r
    return t + len(opts)

def kwonly(*, a, b=2):
    return a * 100 + b

def forward(*args, **kw):
    return best(*args, **kw)

def show_args(*args):
    print(*args)
    print(*args, sep="|", end=".\n")

def identity(*args, **kw):
    return (args, kw)

print(total(), total(1), total(1, 2, 3, 4))
print(total(*[5, 6, 7]))
xs = [8, 9, 10]
print(total(*xs))
print(show(), show(a=1), show(a=1, b=2, c=3))
print(greet("ada"), greet("ada", "?"), greet(name="bob", punct="!!"))
print(best(3), best(3, 4), best(3, 4, 5, 6))
print(best(3, scale=2), best(3, 4, 5, scale=2, x=1, y=2))
print(best(a=1, b=2, scale=5, z=3))
print(best(*[1, 2, 3, 4]))
ys = [2, 3, 4]
print(best(*ys))
d = {"a": 7, "b": 8, "scale": 2, "extra": 9}
print(best(**d))
d2 = {"b": 20, "q": 1}
print(best(1, **d2))
print(best(1, *[2, 3], scale=4, **{"k": 5}))
print(kwonly(a=3), kwonly(a=3, b=9))
print(forward(1, 2, 3, scale=5, flag=7))
show_args(1, "two", 3.5)
tup = identity(1, "a", k=2)
print(tup[0], tup[1], len(tup[0]), len(tup[1]))
"#;
    assert_matches_cpython("compat_shapes", source);
}

/// Runtime binding errors from dynamic `*`/`**` are catchable `TypeError`s whose control flow
/// (including cleanup of packed temporaries) matches CPython in try/except blocks.
#[test]
fn compat_binding_runtime_errors_match_cpython() {
    let source = r#"# archx: dialect=compat, version=1
def g(a, b=2):
    return a + b

def h(**kw):
    return len(kw)

print(g(1), g(1, 2), g(a=4, b=5))
dok = {"b": 5}
print(g(1, **dok))
d_dup = {"a": 9}
try:
    print(g(1, **d_dup))
except TypeError:
    print("dup-pos")
d_dupkw = {"b": 3}
try:
    print(g(1, b=4, **d_dupkw))
except TypeError:
    print("dup-kw")
d_un = {"z": 0}
try:
    print(g(1, **d_un))
except TypeError:
    print("unexpected")
d1 = {"x": 1}
d2 = {"x": 2}
try:
    print(h(**d1, **d2))
except TypeError:
    print("dup-two-stars")
print(h(**d1))
empty = []
try:
    print(g(*empty))
except TypeError:
    print("missing")
long = [1, 2, 3]
try:
    print(g(*long))
except TypeError:
    print("too-many")
nonstr = {1: 2}
try:
    print(h(**nonstr))
except TypeError:
    print("non-string-key")
mixed = {"a": 3, "b": 4}
print(g(**mixed))
print("done")
"#;
    assert_matches_cpython("compat_errors", source);
}

/// Static calls with only literal arguments keep the compile-time diagnostics for duplicate,
/// unexpected, missing, too-many and keyword-only violations.
#[test]
fn static_call_binding_errors_are_diagnostics() {
    let header = "# archx: dialect=compat, version=1\n";
    expect_diag(
        "dup_pos_kw",
        &format!(
            "{header}def f(a, b=1):\n    return a + b\nprint(f(1, a=2))\n"
        ),
        &["multiple values", "parameter `a`"],
    );
    expect_diag(
        "dup_kw",
        &format!(
            "{header}def f(a, b=1):\n    return a + b\nprint(f(a=1, a=2))\n"
        ),
        &["multiple values", "parameter `a`"],
    );
    expect_diag(
        "unexpected_kw",
        &format!(
            "{header}def f(a, b=1):\n    return a + b\nprint(f(1, z=2))\n"
        ),
        &["has no parameter named `z`"],
    );
    expect_diag(
        "missing_arg",
        &format!(
            "{header}def f(a, b=1):\n    return a + b\nprint(f())\n"
        ),
        &["expects 2 arguments", "0 were supplied"],
    );
    expect_diag(
        "too_many_pos",
        &format!(
            "{header}def f(a, b=1):\n    return a + b\nprint(f(1, 2, 3))\n"
        ),
        &["expects 2 argument", "3 were supplied"],
    );
    expect_diag(
        "kwonly_positional",
        &format!(
            "{header}def f(a, *, b):\n    return a + b\nprint(f(1, 2))\n"
        ),
        &["expects 1 argument", "2 were supplied"],
    );
    expect_diag(
        "kwonly_missing",
        &format!(
            "{header}def f(*, b):\n    return b\nprint(f())\n"
        ),
        &["missing a value for parameter `b`"],
    );
    expect_diag(
        "star_too_many",
        &format!(
            "{header}def f(a, b=1):\n    return a + b\nprint(f(*[1, 2, 3]))\n"
        ),
        &["expects 2 argument", "3 were supplied"],
    );
    expect_diag(
        "nonmapping_unpack",
        &format!(
            "{header}def f(a):\n    return a\nx = 5\nprint(f(**x))\n"
        ),
        &["argument after `**` must be a mapping", "int"],
    );
    expect_diag(
        "variadic_first_class",
        &format!(
            "{header}def f(*args):\n    return len(args)\ng = f\nprint(g(1))\n"
        ),
        &["variadic", "first-class"],
    );
}

/// Native dialect: typed `*args: T` lowers to `list[T]`, typed `**kw: T` to `dict[str, T]`,
/// dynamic `*`/`**` calls bind/unbox at runtime, and keyword-only/defaults work statically.
#[test]
fn native_typed_varargs_kwargs_and_dynamic_unpack() {
    let source = r#"# archx: dialect=native, version=1
fn total(*args: int) -> int:
    let s = 0
    for a in args:
        s = s + a
    return s

fn combo(a: int, b: int = 2, *args: int, c: int = 3, **kw: int) -> int:
    return a + b + c + len(args) + len(kw)

fn kwonly(*, a: int, b: int = 2) -> int:
    return a * 100 + b

fn show(*args: int):
    print(*args)

fn main():
    let xs: list[int] = [1, 2, 3]
    print(total(), total(1, 2, 3), total(*xs))
    let empty: list[int] = []
    print(total(*empty))
    print(combo(1), combo(1, 4, 5, 6, c=7, x=8, y=9))
    let d: dict[str, int] = {"b": 10, "c": 20}
    print(combo(1, **d))
    print(kwonly(a=4), kwonly(a=4, b=5))
    let arr: list[int] = [3, 4, 5]
    print(total(*arr))
    show(7, 8, 9)
"#;
    let (stdout, stderr, status) = build_and_run("native_varargs", source);
    assert!(status.success(), "stdout={stdout} stderr={stderr}");
    assert_eq!(stderr, "");
    assert_eq!(
        stdout,
        "0 6 6\n0\n6 16\n31\n402 405\n12\n7 8 9\n"
    );
}

/// Returning packed `*args`/`**kwargs`, repeated dynamic binding in a loop, and string/list
/// payloads exercise owned packed containers, cloning on return and deterministic drops.
#[test]
fn ownership_returns_and_stress_match_cpython() {
    let source = r#"# archx: dialect=compat, version=1
def pack(*args, **kw):
    return (args, kw)

def echo_args(*args):
    return args

def echo_kw(**kw):
    return kw

a = echo_args(1, "two", 3.5)
print(a, len(a), a[1])
k = echo_kw(x=10, y="z")
print(k, len(k), k["y"])
acc = 0
i = 0
while i < 120:
    s = "item-" + str(i)
    t = pack(i, s, [i, i + 1], k=s, n=i)
    acc = acc + len(t[0]) + len(t[1])
    a2 = echo_args(*[i, s, i + 2])
    k2 = echo_kw(**{"k": s, "n": i})
    acc = acc + len(a2) + len(k2)
    i = i + 1
print("ok", acc)
"#;
    assert_matches_cpython("ownership_stress", source);
}

/// IR evidence: compat `*args` uses the dynamic tuple tag 10, `**` binding uses string-keyed
/// dict lookup/upsert, dynamic iteration uses the `any` runtime, and the packed spills have RAII
/// drops in the dedicated binder scope.
#[test]
fn ir_shows_tuple_tag_dict_binding_and_runtime_helpers() {
    let source = r#"# archx: dialect=compat, version=1
def f(a, b=2, *args, **kw):
    return a + b + len(args) + len(kw)

def apply_any(xs):
    return f(*xs)

xs = [1, 2, 3]
print(apply_any(xs))
d = {"a": 7, "b": 8}
print(f(**d))
"#;
    let ir = emit_ir("varargs_ir", source);
    assert!(ir.contains("i64 10"), "expected tuple tag 10 in IR");
    assert!(
        ir.contains("@archx_any_len"),
        "expected dynamic iterable length helper in IR"
    );
    assert!(
        ir.contains("@archx_dict_lookup_str"),
        "expected string-keyed dict lookup for ** unpacking"
    );
    assert!(
        ir.contains("@archx_str_eq"),
        "expected keyword-name comparison helper"
    );
    assert!(
        ir.contains("call fastcc void @archx_any_drop") || ir.contains("@archx_any_drop"),
        "expected RAII drop of packed argument containers"
    );
}

/// Same-dialect imported variadic functions pack against the defining module's ABI; a
/// cross-dialect variadic import is rejected rather than silently mismatching `any` vs `list[T]`.
#[test]
fn imported_variadic_same_dialect_and_cross_dialect_guard() {
    let dir = temp_dir("import");
    let helper = dir.join("helper.archx.lang");
    fs::write(
        &helper,
        r#"# archx: dialect=native, version=1
pub fn total(*args: int) -> int:
    let s = 0
    for a in args:
        s = s + a
    return s
"#,
    )
    .unwrap();
    let main_src = dir.join("main.archx.lang");
    fs::write(
        &main_src,
        r#"# archx: dialect=native, version=1
from helper import total

fn main():
    let xs: list[int] = [1, 2, 3]
    print(total(1, 2), total(*xs))
"#,
    )
    .unwrap();
    let exe = exe_path(&dir, "main");
    let build = Command::new(archx())
        .arg(&main_src)
        .arg("-o")
        .arg(&exe)
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "imported variadic build failed:\n{}",
        norm(&build.stderr)
    );
    let run = Command::new(&exe).current_dir(&dir).output().unwrap();
    assert!(run.status.success());
    assert_eq!(norm(&run.stdout), "3 6\n");

    let bad_main = dir.join("bad_main.archx.lang");
    fs::write(
        &bad_main,
        r#"# archx: dialect=compat, version=1
from helper import total
print(total(1, 2))
"#,
    )
    .unwrap();
    let bad = Command::new(archx())
        .arg(&bad_main)
        .arg("--emit-ir")
        .output()
        .unwrap();
    assert!(!bad.status.success());
    let err = norm(&bad.stderr);
    assert!(
        err.contains("cross-dialect import of variadic function"),
        "expected cross-dialect diagnostic, got:\n{err}"
    );
    let _ = fs::remove_dir_all(&dir);
}

/// `-O1` clang compilation of the dynamic binder IR (including error edges and the loop) catches
/// LLVM dominance/verifier issues even when the host lacks ASan.
#[test]
fn dynamic_binder_ir_passes_clang_o1() {
    let Some(clang) = clang_program() else {
        eprintln!("skipping dynamic_binder_ir_passes_clang_o1: clang not found");
        return;
    };
    let source = r#"# archx: dialect=compat, version=1
def f(a, b=2, *args, **kw):
    return a + b + len(args) + len(kw)

def total(*args):
    s = 0
    for x in args:
        s += x
    return s

xs = [1, 2, 3]
print(f(*xs))
d = {"a": 7, "b": 8}
print(f(**d))
try:
    bad = {"a": 9}
    print(f(1, **bad))
except TypeError:
    print("dup")
print(total(*xs), total(*[4, 5]))
"#;
    let ir = emit_ir("varargs_o1", source);
    let dir = temp_dir("o1");
    let ll = dir.join("varargs.ll");
    fs::write(&ll, &ir).unwrap();
    let obj = dir.join("varargs.o");
    let exe = exe_path(&dir, "varargs");
    let compile = Command::new(&clang)
        .args(["-O1", "-Wno-override-module", "-c"])
        .arg(&ll)
        .arg("-o")
        .arg(&obj)
        .output()
        .unwrap();
    assert!(
        compile.status.success(),
        "clang -O1 failed to compile varargs IR:\n{}",
        norm(&compile.stderr)
    );
    let mut link = Command::new(&clang);
    link.arg(&obj).arg("-o").arg(&exe);
    if !cfg!(windows) {
        link.arg("-lm");
    } else {
        // E4: the IR calls `sprintf`; the UCRT exports it only via legacy_stdio_definitions.lib.
        link.arg("-llegacy_stdio_definitions");
    }
    let linked = link.output().unwrap();
    assert!(
        linked.status.success(),
        "clang failed to link varargs stress:\n{}",
        norm(&linked.stderr)
    );
    let run = Command::new(&exe).output().unwrap();
    let stdout = norm(&run.stdout);
    let stderr = norm(&run.stderr);
    assert!(
        run.status.success(),
        "varargs -O1 stress failed:\nstdout: {stdout}\nstderr: {stderr}"
    );
    assert_eq!(stdout, "4\n15\ndup\n6 9\n");
    let _ = fs::remove_dir_all(&dir);
}

/// ASan/LSan stress for packed argument drops, skipped honestly when the host clang lacks an
/// ASan runtime.
#[test]
fn varargs_asan_stress_when_available() {
    let Some(clang) = clang_program() else {
        eprintln!("skipping varargs_asan_stress_when_available: clang not found");
        return;
    };
    let dir = temp_dir("asan-probe");
    if !asan_supported(&dir, &clang) {
        eprintln!("skipping varargs_asan_stress_when_available: clang lacks an ASan runtime");
        let _ = fs::remove_dir_all(&dir);
        return;
    }
    let source = r#"# archx: dialect=compat, version=1
def pack(*args, **kw):
    return (args, kw)

acc = 0
i = 0
while i < 80:
    s = "asan-" + str(i) + "-padding"
    t = pack(i, s, [i, i + 1], key=s, n=i)
    acc = acc + len(t[0]) + len(t[1])
    d = {"x": s, "y": i}
    t2 = pack(**d)
    acc = acc + len(t2[1])
    i = i + 1
print("clean", acc)
"#;
    let ir = emit_ir("varargs_asan", source);
    let ll = dir.join("asan.ll");
    fs::write(&ll, &ir).unwrap();
    let obj = dir.join("asan.o");
    let exe = exe_path(&dir, "asan");
    let compile = Command::new(&clang)
        .args([
            "-O1",
            "-g",
            "-fsanitize=address",
            "-fno-omit-frame-pointer",
            "-Wno-override-module",
            "-c",
        ])
        .arg(&ll)
        .arg("-o")
        .arg(&obj)
        .output()
        .unwrap();
    assert!(
        compile.status.success(),
        "clang failed to compile varargs ASan stress:\n{}",
        norm(&compile.stderr)
    );
    let mut link = Command::new(&clang);
    link.arg("-fsanitize=address").arg(&obj).arg("-o").arg(&exe);
    if !cfg!(windows) {
        link.arg("-lm");
    } else {
        // E4: the IR calls `sprintf`; the UCRT exports it only via legacy_stdio_definitions.lib.
        link.arg("-llegacy_stdio_definitions");
    }
    let linked = link.output().unwrap();
    assert!(
        linked.status.success(),
        "clang failed to link varargs ASan stress:\n{}",
        norm(&linked.stderr)
    );
    let run = Command::new(&exe)
        .envs(win_asan_path())
        .env("ASAN_OPTIONS", if cfg!(any(target_os = "macos", windows)) {
            "detect_leaks=0:halt_on_error=1"
        } else {
            "detect_leaks=1:halt_on_error=1"
        })
        .output()
        .unwrap();
    let stdout = norm(&run.stdout);
    let stderr = norm(&run.stderr);
    assert!(
        run.status.success(),
        "varargs ASan stress failed:\nstdout: {stdout}\nstderr: {stderr}"
    );
    for bad in ["AddressSanitizer", "LeakSanitizer", "ERROR:"] {
        assert!(
            !stderr.contains(bad),
            "sanitizer reported `{bad}`:\n{stderr}"
        );
    }
    let _ = fs::remove_dir_all(&dir);
}
