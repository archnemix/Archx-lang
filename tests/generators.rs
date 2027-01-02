//! AX-051 acceptance tests: LLVM coroutine-backed generators (`yield`, `yield from`), the
//! resume/done protocol, `next`/`send` and generator methods, `for`/`list`/`sum` integration,
//! nested delegation, exception propagation and cleanup, both dialects, diagnostics, IR evidence,
//! and an optional ASan/LSan stress run.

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
    None
}

fn temp_dir(tag: &str) -> PathBuf {
    let n = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "archx-generators-{tag}-{}-{n}",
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
    let py = dir.join(format!("{tag}.py"));
    fs::write(&py, source).unwrap();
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
    let want = Command::new(&python)
        .arg(&py)
        .current_dir(&dir)
        .env("PYTHONIOENCODING", "utf-8")
        .env("PYTHONUTF8", "1")
        .output()
        .unwrap();
    assert_eq!(
        got.status.code(),
        want.status.code(),
        "`{tag}` exit code differs\narchx stdout: {}\narchx stderr: {}\npython stderr: {}",
        norm(&got.stdout),
        norm(&got.stderr),
        norm(&want.stderr)
    );
    assert_eq!(
        norm(&got.stdout),
        norm(&want.stdout),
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

/// Acceptance: six generator programs in the conformance suite match CPython byte-for-byte,
/// including nested `yield from`, `send`, `for`/`list`/`sum` integration, exceptions and cleanup.
#[test]
fn generator_conformance_probes_match_cpython() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let names = [
        "131-generators_basic.py",
        "132-generators_yield_from.py",
        "133-generators_for_list_sum.py",
        "134-generators_send.py",
        "135-generators_exceptions_cleanup.py",
        "136-generators_ownership.py",
    ];
    for name in names {
        let path = root.join("tests").join("conformance").join(name);
        let source = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
        assert_matches_cpython(name, &source);
    }
}

#[test]
fn generator_builtin_send_next_and_protocol() {
    let source = r#"# archx: dialect=compat, version=1
def gen():
    x = yield 1
    print("x", x)
    y = yield from sub()
    print("y", y)
    yield x

def sub():
    a = yield 5
    yield a + 1
    return "done"

g = gen()
print(next(g))
print(send(g, 42))
print(send(g, 7))
print(next(g))
print(next(g, "end"))
print(next(g, "end2"))

def ret(n):
    i = 0
    while i < n:
        yield i
        if i == 2:
            return i * 10
        i += 1

print(list(ret(5)), list(ret(2)))
print(sum([x for x in ret(4) if x > 0]))
"#;
    let (stdout, stderr, status) = build_and_run("builtin_send", source);
    assert!(status.success(), "generator program failed:\n{stderr}");
    assert_eq!(
        stdout,
        "1\nx 42\n5\n8\ny done\n42\nend\nend2\n[0, 1, 2] [0, 1]\n3\n",
        "unexpected stdout:\n{stdout}"
    );
}

#[test]
fn generator_native_dialect_uses_coroutine_abi() {
    let source = r#"# archx: dialect=native, version=1
fn count(n: int) -> any:
    let i: int = 0
    while i < n:
        yield i
        i += 1

fn pairs() -> any:
    yield 10
    yield 20

fn nested() -> any:
    yield 1
    yield from pairs()

fn main():
    let g = count(4)
    print(next(g), next(g))
    for x in nested():
        print("n", x)
    print(list(count(3)))
    print(sum(count(5)))
"#;
    let (stdout, stderr, status) = build_and_run("native", source);
    assert!(status.success(), "native generator program failed:\n{stderr}");
    assert_eq!(stdout, "0 1\nn 1\nn 10\nn 20\n[0, 1, 2]\n10\n");
}

#[test]
fn generator_ir_has_coroutine_state_machine_and_tag13_glue() {
    let source = r#"# archx: dialect=compat, version=1
def g(n):
    i = 0
    while i < n:
        yield i
        i += 1
    return "end"

print(list(g(3)))
"#;
    let ir = emit_ir("evidence", source);
    for needle in [
        "attributes #0 = { presplitcoroutine }",
        "call token @llvm.coro.id(",
        "call ptr @llvm.coro.begin(",
        "call i8 @llvm.coro.suspend(",
        "call void @llvm.coro.end(",
        "call ptr @llvm.coro.free(",
        "call ptr @llvm.coro.promise(",
        "@archx_gen_wrap",
        "@archx_gen_step",
    ] {
        assert!(ir.contains(needle), "expected `{needle}` in generator IR");
    }
    // Produced IR must pass the proof-registry invariant: every nsw/nuw carries its proof comment.
    for line in ir.lines() {
        if (line.contains("nsw") || line.contains("nuw")) && !line.trim_start().starts_with(';') {
            assert!(
                line.contains("archx.proof"),
                "nsw/nuw without proof marker: {line}"
            );
        }
    }
}

#[test]
fn generator_diagnostics_are_clear() {
    let dir = temp_dir("diag");
    let cases: &[(&str, &[&str])] = &[
        (
            "# archx: dialect=compat, version=1\nyield 1\n",
            &["yield", "only allowed inside a function body"],
        ),
        (
            "# archx: dialect=compat, version=1\ndef g() -> int:\n    yield 1\n",
            &["generator function", "return annotation"],
        ),
        (
            "# archx: dialect=compat, version=1\ndef g():\n    yield 1\nf = g\n",
            &["generator function", "first-class function value"],
        ),
    ];
    for (idx, (source, needles)) in cases.iter().enumerate() {
        let src = dir.join(format!("bad{idx}.archx.lang"));
        fs::write(&src, source).unwrap();
        let out = Command::new(archx())
            .arg(&src)
            .arg("--emit-ir")
            .output()
            .unwrap();
        let stderr = norm(&out.stderr);
        assert!(!out.status.success(), "expected rejection for:\n{source}");
        for needle in *needles {
            assert!(
                stderr.contains(needle),
                "expected `{needle}` in diagnostic:\n{stderr}"
            );
        }
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn generator_cross_module_import_uses_raw_frame_abi() {
    let dir = temp_dir("project");
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::write(
        dir.join("archx.toml"),
        "[package]\nname = \"gap\"\nversion = \"0.1.0\"\ntargets = [\"src/main.ax.lang\"]\n",
    )
    .unwrap();
    fs::write(
        dir.join("src").join("util.ax.lang"),
        r#"# archx: dialect=compat, version=1
pub fn count(n):
    i = 0
    while i < n:
        yield i
        i += 1

pub fn named():
    yield "a"
    yield from count(2)
    return 9
"#,
    )
    .unwrap();
    fs::write(
        dir.join("src").join("main.ax.lang"),
        r#"# archx: dialect=compat, version=1
from util import count, named
print(list(count(4)))
print(list(named()))
"#,
    )
    .unwrap();
    let build = Command::new(archx())
        .arg("build")
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "project build failed:\n{}",
        norm(&build.stderr)
    );
    let exe = dir
        .join("target")
        .join("dev")
        .join(if cfg!(windows) { "gap.exe" } else { "gap" });
    let run = Command::new(&exe).current_dir(&dir).output().unwrap();
    assert!(run.status.success(), "project run failed:\n{}", norm(&run.stderr));
    assert_eq!(norm(&run.stdout), "[0, 1, 2, 3]\n['a', 0, 1]\n");
    let _ = fs::remove_dir_all(&dir);
}

/// ASan/LSan stress over generator frame allocation, yield/sent/returned promise ownership,
/// abandoned generators and nested delegation; skipped when the host clang lacks ASan.
#[test]
fn generator_asan_stress_when_available() {
    let Some(clang) = clang_program() else {
        eprintln!("skipping generator_asan_stress_when_available: clang not found");
        return;
    };
    let dir = temp_dir("asan");
    if !asan_supported(&dir, &clang) {
        eprintln!("skipping generator_asan_stress_when_available: clang lacks an ASan runtime");
        let _ = fs::remove_dir_all(&dir);
        return;
    }
    let source = r#"# archx: dialect=compat, version=1
def hold(n):
    xs = []
    i = 0
    while i < n:
        name = "item-" + str(i) + "-payload"
        xs.append(name)
        yield name
        i += 1
    return len(xs)

def delegate(prefix):
    a = yield prefix + "-a"
    b = yield from hold(4)
    return a + ":" + str(b)

acc = 0
i = 0
while i < 80:
    g = hold(12)
    s1 = next(g)
    s2 = next(g)
    acc = acc + len(s1) + len(s2)
    if i % 3 == 0:
        acc = acc + len(list(g))
    d = delegate("p")
    acc = acc + len(next(d))
    acc = acc + len(d.send("val"))
    acc = acc + len(list(d))
    i = i + 1
print("ok", acc > 0)
"#;
    let src = dir.join("stress.archx.lang");
    fs::write(&src, source).unwrap();
    let ir_out = Command::new(archx())
        .arg(&src)
        .arg("--emit-ir")
        .output()
        .unwrap();
    assert!(
        ir_out.status.success(),
        "emit-ir failed:\n{}",
        norm(&ir_out.stderr)
    );
    let ll = dir.join("stress.ll");
    fs::write(&ll, &ir_out.stdout).unwrap();
    let obj = dir.join("stress.o");
    let exe = exe_path(&dir, "stress");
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
        "clang failed to compile generator ASan stress:\n{}",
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
        "clang failed to link generator ASan stress:\n{}",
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
        "generator ASan stress failed:\nstdout: {stdout}\nstderr: {stderr}"
    );
    for bad in ["AddressSanitizer", "LeakSanitizer", "ERROR:"] {
        assert!(
            !stderr.contains(bad),
            "sanitizer reported `{bad}`:\n{stderr}"
        );
    }
    assert_eq!(stdout, "ok True\n");
    let _ = fs::remove_dir_all(&dir);
}
