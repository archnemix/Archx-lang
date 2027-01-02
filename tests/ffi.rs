//! AX-044 acceptance tests: C FFI declarations, C ABI calls, struct arguments and returns,
//! `str`/`cstr` ownership annotations, `-l` link flags from the manifest, diagnostics, and an
//! AddressSanitizer run when the host clang supports it.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_DIR: AtomicUsize = AtomicUsize::new(0);

fn archx() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_archx"))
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
        .map(|output| output.status.success())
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
    let dir = std::env::temp_dir().join(format!("archx-ffi-{tag}-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn exe_path(dir: &Path, stem: &str) -> PathBuf {
    let mut path = dir.join(stem);
    if cfg!(windows) {
        path.set_extension("exe");
    }
    path
}

fn run_binary(exe: &Path) -> (bool, String, String) {
    run_binary_with_env(exe, &[])
}

fn run_binary_with_env(exe: &Path, env: &[(&str, &str)]) -> (bool, String, String) {
    let mut cmd = Command::new(exe);
    for (k, v) in env {
        cmd.env(k, v);
    }
    if cfg!(windows) {
        // E4: the ASan-instrumented exe needs clang_rt.asan_dynamic-x86_64.dll, which lives in
        // <resource-dir>/lib/windows and is not on PATH. Without it the loader fails before main
        // (STATUS_DLL_NOT_FOUND, exit 3221225781). Prepend that directory for this run only.
        if let Some(clang) = clang_program() {
            let resource = Command::new(&clang)
                .arg("-print-resource-dir")
                .output()
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
                .unwrap_or_default();
            let mut path = Path::new(&resource).join("lib").join("windows").into_os_string();
            path.push(";");
            path.push(std::env::var_os("PATH").unwrap_or_default());
            cmd.env("PATH", path);
        }
    }
    let output = cmd.output().unwrap();
    (
        output.status.success(),
        String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n"),
        String::from_utf8_lossy(&output.stderr).replace("\r\n", "\n"),
    )
}

/// Checks that compiling `source` with `--emit-ir` fails with diagnostic code `code` and a
/// message containing `needle`.
fn expect_code(source: &str, code: &str, needle: &str) {
    let dir = temp_dir("diag");
    let src = dir.join("bad.archx.lang");
    fs::write(&src, source).unwrap();
    let output = Command::new(archx())
        .arg(&src)
        .arg("--emit-ir")
        .output()
        .unwrap();
    assert!(
        !output.status.success(),
        "expected a diagnostic for:\n{source}"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains(code),
        "expected `{code}` in stderr:\n{stderr}"
    );
    assert!(
        stderr.contains(needle),
        "expected `{needle}` in stderr:\n{stderr}"
    );
    let _ = fs::remove_dir_all(&dir);
}

/// Whether this clang can build and link a trivial ASan binary (the zig cc wrapper on some
/// hosts ships no ASan runtime; the test still runs the program normally there).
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

/// Compiles `source` + `helper_c` into one binary, optionally with ASan, and returns its path.
fn build_ffi_program(
    dir: &Path,
    tag: &str,
    source: &str,
    helper_c: &str,
    asan: bool,
) -> PathBuf {
    let clang = clang_program().expect("clang checked by caller");
    let src = dir.join(format!("{tag}.archx.lang"));
    fs::write(&src, source).unwrap();
    let ir_out = Command::new(archx())
        .arg(&src)
        .arg("--emit-ir")
        .output()
        .unwrap();
    assert!(
        ir_out.status.success(),
        "archx --emit-ir failed:\n{}",
        String::from_utf8_lossy(&ir_out.stderr)
    );
    let ll = dir.join(format!("{tag}.ll"));
    fs::write(&ll, &ir_out.stdout).unwrap();
    let helper = dir.join("helper.c");
    fs::write(&helper, helper_c).unwrap();
    let helper_o = dir.join(format!("{tag}_helper.o"));
    let main_o = dir.join(format!("{tag}_main.o"));
    let exe = exe_path(dir, tag);

    let mut common: Vec<String> = Vec::new();
    if asan {
        common.extend([
            "-O1".to_string(),
            "-g".to_string(),
            "-fsanitize=address".to_string(),
            "-fno-omit-frame-pointer".to_string(),
        ]);
    }
    let compile_c = Command::new(&clang)
        .args(&common)
        .arg("-c")
        .arg(&helper)
        .arg("-o")
        .arg(&helper_o)
        .output()
        .unwrap();
    assert!(
        compile_c.status.success(),
        "clang failed to compile helper.c:\n{}",
        String::from_utf8_lossy(&compile_c.stderr)
    );
    let compile_ll = Command::new(&clang)
        .args(&common)
        .arg("-Wno-override-module")
        .arg("-c")
        .arg(&ll)
        .arg("-o")
        .arg(&main_o)
        .output()
        .unwrap();
    assert!(
        compile_ll.status.success(),
        "clang failed to compile generated IR:\n{}",
        String::from_utf8_lossy(&compile_ll.stderr)
    );
    let mut link = Command::new(&clang);
    if asan {
        link.arg("-fsanitize=address");
    }
    link.arg(&main_o).arg(&helper_o).arg("-o").arg(&exe);
    if cfg!(windows) {
        // E4 (same root cause as tests/exceptions.rs): the IR calls `sprintf`, which the UCRT
        // exports only via legacy_stdio_definitions.lib; src/toolchain.rs adds it to archx links.
        link.arg("-llegacy_stdio_definitions");
    }
    let linked = link.output().unwrap();
    if !linked.status.success() {
        // The MSVC linker writes LNK* diagnostics to stdout, so report both streams.
        panic!(
            "clang failed to link FFI test (status {:?}):\nstdout: {}\nstderr: {}",
            linked.status.code(),
            String::from_utf8_lossy(&linked.stdout).replace("\r\n", "\n"),
            String::from_utf8_lossy(&linked.stderr).replace("\r\n", "\n"),
        );
    }
    exe
}

#[test]
fn extern_c_calls_libc_puts() {
    if clang_program().is_none() {
        eprintln!("skipping extern_c_calls_libc_puts: clang not found");
        return;
    }
    let dir = temp_dir("puts");
    let src = dir.join("puts.archx.lang");
    fs::write(
        &src,
        r#"# archx: dialect=native, version=1
@archx.unsafe("puts is provided by the C runtime; the buffer is NUL-terminated")
extern "C" fn puts(s: cstr @borrowed) -> i32

fn main():
    r = puts("hello from libc")
    print(r >= 0)
"#,
    )
    .unwrap();
    let exe = exe_path(&dir, "puts");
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
    let (ok, out, err) = run_binary(&exe);
    assert!(ok, "program failed: {err}");
    assert_eq!(out, "hello from libc\ntrue\n");
    let _ = fs::remove_dir_all(&dir);
}

const FFI_HELPER_C: &str = r#"#include <stdint.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdlib.h>
#include <string.h>

typedef struct { int64_t x; int64_t y; } Point;
typedef struct { int64_t x; } One;
typedef struct { int64_t x; int64_t y; int64_t z; } Triple;

int32_t point_norm(Point p) { return (int32_t)(p.x * p.x + p.y * p.y); }
Point make_point(int32_t x, int32_t y) {
    Point p = {(int64_t)x * 10, (int64_t)y + 1};
    return p;
}
int32_t read_one(One p) { return (int32_t)p.x; }
One make_one(int32_t x) { One p = {(int64_t)x + 100}; return p; }
int32_t triple_sum(Triple p) { return (int32_t)(p.x + p.y + p.z); }
Triple make_triple(int32_t a) {
    Triple t = {a, a + 1, a + 2};
    return t;
}
int32_t add_i32(int32_t a, int32_t b) { return a + b; }
double scale_d(double x) { return x * 1.5; }
bool negate_bool(bool b) { return !b; }
const char* greeting(void) { return "hello from C helper"; }
int32_t cstr_len(const char* s) { return (int32_t)strlen(s); }
int32_t owned_len(char* s) {
    int32_t n = (int32_t)strlen(s);
    free(s);
    return n;
}
void* null_ptr(void) { return NULL; }
int32_t ptr_is_null(void* p) { return p == NULL; }
"#;

const FFI_PROGRAM: &str = r#"# archx: dialect=native, version=1
@archx.unsafe("struct argument; the C struct mirrors the two int64_t fields")
extern "C" fn point_norm(p: Point) -> int
@archx.unsafe("struct return by value from C")
extern "C" fn make_point(x: int, y: int) -> Point
@archx.unsafe("single-field struct argument")
extern "C" fn read_one(p: One) -> int
@archx.unsafe("single-field struct return")
extern "C" fn make_one(x: int) -> One
@archx.unsafe("three-field struct argument passed indirectly")
extern "C" fn triple_sum(p: Triple) -> int
@archx.unsafe("three-field struct return through sret")
extern "C" fn make_triple(a: int) -> Triple
@archx.unsafe("calls libc puts through a borrowed cstr")
extern "C" fn puts(s: cstr @borrowed) -> int
@archx.unsafe("i64 -> i32 truncation and sign extension on return")
extern "C" fn add_i32(a: int, b: int) -> int
@archx.unsafe("int -> double argument conversion")
extern "C" fn scale_d(x: float) -> float
@archx.unsafe("bool ABI zeroext")
extern "C" fn negate_bool(b: bool) -> bool
@archx.unsafe("C returns a static string; str() copies it")
extern "C" fn greeting() -> cstr
@archx.unsafe("measures converted str arguments")
extern "C" fn cstr_len(s: cstr) -> int
@archx.unsafe("takes ownership of the converted buffer")
extern "C" fn owned_len(s: cstr @owned) -> int
@archx.unsafe("opaque ptr return")
extern "C" fn null_ptr() -> ptr
@archx.unsafe("opaque ptr argument")
extern "C" fn ptr_is_null(p: ptr) -> int

class Point:
    x: int
    y: int

class One:
    x: int

class Triple:
    x: int
    y: int
    z: int

fn main():
    p = Point(3, 4)
    print(point_norm(p))
    q = make_point(7, 2)
    print(q.x, q.y)
    print(read_one(One(42)))
    o = make_one(5)
    print(o.x)
    print(triple_sum(Triple(1, 2, 3)))
    t = make_triple(10)
    print(t.x, t.y, t.z)
    print(add_i32(4294967297, 2))
    print(add_i32(-5, 2))
    f = scale_d(4)
    print(f)
    print(negate_bool(true))
    puts("borrowed hello")
    g = greeting()
    print(str(g))
    print(cstr_len("short"))
    print(cstr_len("a string longer than twelve bytes"))
    print(cstr_len(""))
    print(owned_len("owned transfer value"))
    print(cstr_len("twelve chars"))
    print(cstr_len("thirteen char"))
    n = null_ptr()
    print(ptr_is_null(n) == 1)
    print(n == null_ptr())
"#;

const FFI_EXPECTED: &str = "25\n70 3\n42\n105\n6\n10 11 12\n3\n-3\n6.0\nfalse\nborrowed hello\nhello from C helper\n5\n33\n0\n20\n12\n13\ntrue\ntrue\n";

#[test]
fn extern_c_structs_conversions_and_ownership() {
    if clang_program().is_none() {
        eprintln!("skipping extern_c_structs_conversions_and_ownership: clang not found");
        return;
    }
    let dir = temp_dir("structs");
    let exe = build_ffi_program(&dir, "ffi", FFI_PROGRAM, FFI_HELPER_C, false);
    let (ok, out, err) = run_binary(&exe);
    assert!(ok, "program failed:\nstdout: {out}\nstderr: {err}");
    assert_eq!(out, FFI_EXPECTED);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn extern_c_under_asan_is_clean() {
    let Some(clang) = clang_program() else {
        eprintln!("skipping extern_c_under_asan_is_clean: clang not found");
        return;
    };
    let dir = temp_dir("asan");
    if !asan_supported(&dir, &clang) {
        eprintln!("skipping extern_c_under_asan_is_clean: clang has no ASan runtime");
        let _ = fs::remove_dir_all(&dir);
        return;
    }
    let exe = build_ffi_program(&dir, "ffi_asan", FFI_PROGRAM, FFI_HELPER_C, true);
    // LeakSanitizer is unsupported on macOS and Windows (same gate as tests/exceptions.rs;
    // E4 evidence: "AddressSanitizer: detect_leaks is not supported on this platform").
    let leaks: &str = if cfg!(any(target_os = "macos", windows)) {
        "detect_leaks=0"
    } else {
        "detect_leaks=1"
    };
    let (ok, out, err) = run_binary_with_env(&exe, &[("ASAN_OPTIONS", leaks)]);
    assert!(ok, "ASan run failed:\nstdout: {out}\nstderr: {err}");
    assert_eq!(out, FFI_EXPECTED);
    assert!(
        !err.contains("AddressSanitizer") && !err.contains("LeakSanitizer"),
        "sanitizer reported an issue:\n{err}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn str_of_null_cstr_panics_cleanly() {
    if clang_program().is_none() {
        eprintln!("skipping str_of_null_cstr_panics_cleanly: clang not found");
        return;
    }
    let dir = temp_dir("nullcstr");
    let helper = r#"#include <stddef.h>
const char* null_cstr(void) { return NULL; }
"#;
    let source = r#"# archx: dialect=native, version=1
@archx.unsafe("C function may return NULL")
extern "C" fn null_cstr() -> cstr

fn main():
    c = null_cstr()
    print(str(c))
"#;
    let exe = build_ffi_program(&dir, "nullcstr", source, helper, false);
    let output = Command::new(&exe).output().unwrap();
    let out = String::from_utf8_lossy(&output.stdout);
    assert_eq!(output.status.code(), Some(101));
    assert!(out.contains("null `cstr` passed to `str()`"), "stdout: {out}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn extern_c_diagnostics() {
    expect_code(
        "# archx: dialect=native, version=1\nextern \"C\" fn puts(s: cstr) -> i32\nfn main():\n    pass\n",
        "E0803",
        "extern \"C\"",
    );
    expect_code(
        "# archx: dialect=native, version=1\n@archx.unsafe(\"\")\nextern \"C\" fn puts(s: cstr) -> i32\nfn main():\n    pass\n",
        "E0803",
        "non-empty proof",
    );
    expect_code(
        "# archx: dialect=compat, version=1\n@archx.unsafe(\"raw C\")\nextern \"C\" fn puts(s: cstr) -> i32\nfn main():\n    pass\n",
        "E0802",
        "is native-only",
    );
    expect_code(
        "# archx: dialect=compat, version=1\nfn f(p: ptr):\n    pass\nfn main():\n    pass\n",
        "E0802",
        "is native-only",
    );
    expect_code(
        "# archx: dialect=native, version=1\n@archx.unsafe(\"x\")\nextern \"stdcall\" fn f()\nfn main():\n    pass\n",
        "E0301",
        "unsupported extern ABI",
    );
    expect_code(
        "# archx: dialect=native, version=1\n@archx.unsafe(\"x\")\nextern \"C\" fn f() -> str\nfn main():\n    pass\n",
        "E0301",
        "not representable",
    );
    expect_code(
        "# archx: dialect=native, version=1\nclass Bad:\n    name: str\n@archx.unsafe(\"x\")\nextern \"C\" fn f(b: Bad) -> int\nfn main():\n    pass\n",
        "E0301",
        "only `int` fields",
    );
    expect_code(
        "# archx: dialect=native, version=1\n@archx.unsafe(\"x\")\nextern \"C\" fn f(x: int @owned) -> int\nfn main():\n    pass\n",
        "E0301",
        "`@owned` only applies",
    );
    expect_code(
        "# archx: dialect=native, version=1\n@archx.unsafe(\"x\")\nextern \"C\" fn f() -> int\nfn f() -> int:\n    return 1\nfn main():\n    pass\n",
        "E0505",
        "defined more than once",
    );
}

#[test]
fn manifest_libs_reach_the_linker() {
    if clang_program().is_none() {
        eprintln!("skipping manifest_libs_reach_the_linker: clang not found");
        return;
    }
    let dir = temp_dir("libs");
    let src = dir.join("main.archx.lang");
    fs::write(
        &src,
        "# archx: dialect=native, version=1\nfn main():\n    print(1)\n",
    )
    .unwrap();

    let missing = "archx_missing_lib_xyz";
    fs::write(
        dir.join("archx.toml"),
        format!(
            "[package]\nname = \"libflag\"\nlibs = [\"{missing}\"]\ntargets = [\"main.archx.lang\"]\n"
        ),
    )
    .unwrap();
    let build = Command::new(archx())
        .arg("build")
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        !build.status.success(),
        "build should fail when the manifest links a missing library"
    );
    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&build.stdout),
        String::from_utf8_lossy(&build.stderr)
    );
    assert!(
        combined.contains(missing),
        "the linker error should name the missing library:\n{combined}"
    );

    // A library every host has (or that the bundled linker resolves by default).
    let good = if cfg!(windows) { "user32" } else { "m" };
    fs::write(
        dir.join("archx.toml"),
        format!(
            "[package]\nname = \"libflag\"\nlibs = [\"{good}\"]\ntargets = [\"main.archx.lang\"]\n"
        ),
    )
    .unwrap();
    let build = Command::new(archx())
        .arg("build")
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "manifest libs `{good}` failed to link:\n{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let mut exe = dir.join("target").join("dev").join("libflag");
    if cfg!(windows) {
        exe.set_extension("exe");
    }
    let (ok, out, err) = run_binary(&exe);
    assert!(ok, "program failed: {err}");
    assert_eq!(out, "1\n");
    let _ = fs::remove_dir_all(&dir);
}
