//! AX-050 acceptance tests: nested `def`/`fn`, lexical closures, direct-call lifting, heap/region
//! capture promotion, compat shared mutable cells, recursion, diagnostics, IR evidence, clang -O1
//! stress, and an ASan/LSan stress run when the host clang supports it.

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
        "archx-nested-closures-{tag}-{}-{n}",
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

fn function_chunk_containing<'a>(ir: &'a str, prefix: &str) -> &'a str {
    let start = ir
        .match_indices("define ")
        .find(|(i, _)| {
            ir[*i..]
                .lines()
                .next()
                .map(|l| l.contains(prefix))
                .unwrap_or(false)
        })
        .map(|(i, _)| i)
        .unwrap_or_else(|| panic!("no function matching `{prefix}` in IR"));
    let rest = &ir[start..];
    let end = rest.find("\n}\n").map(|e| e + 3).unwrap_or(rest.len());
    &rest[..end]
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

/// Acceptance shape from AX-050 plus nested closures returned/passed as values, matching CPython.
#[test]
fn compat_acceptance_nested_def_matches_cpython() {
    let source = r#"# archx: dialect=compat, version=1
def outer(x):
    def inner():
        return x + 1
    return inner()

def add_outer(x):
    def inner(y):
        return x + y
    return inner(10)

def make_adder(n):
    def add(x):
        return x + n
    return add

def make_greeter(prefix):
    def greet(name):
        return prefix + name
    return greet

def apply(f, x):
    return f(x)

print(outer(5))
print(add_outer(5))
add5 = make_adder(5)
print(add5(7), make_adder(10)(3))
g = make_greeter("hello-long-prefix-")
print(g("world"))
print(apply(add5, 10))
print(apply(lambda z: make_adder(z)(1), 4))
"#;
    assert_matches_cpython("compat_acceptance", source);
}

/// Compat mutable captures use shared heap cells: CPython late binding for reassigned locals,
/// mixed-type rebinding, loop lambdas capturing the loop binding, and sibling closures sharing
/// one cell all match CPython.
#[test]
fn compat_shared_cells_late_binding_matches_cpython() {
    let source = r#"# archx: dialect=compat, version=1
def late_expr():
    x = 1
    def inner():
        return x
    x = 2
    return inner

def late_lambda():
    s = "a"
    f = lambda: s
    s = "longer-value"
    return f

def mixed():
    x = 1
    def inner():
        return x
    x = "text-value"
    return inner

def loop_lambdas():
    fs = []
    i = 0
    while i < 4:
        fs.append(lambda: i)
        i = i + 1
    return fs

def loop_defs_with_string():
    fs = []
    i = 0
    while i < 4:
        s = "prefix-" + str(i) + "-suffix"
        def get():
            return s
        fs.append(get)
        i = i + 1
    return fs

def shared():
    x = 10
    def get():
        return x
    def plus(y):
        return x + y
    x = 20
    return get, plus

def string_rebind():
    s = "alpha-long-string-"
    def show():
        return s + "tail"
    s = "beta-long-string-"
    return show

def typed_local():
    x: int = 1
    def f():
        return x
    x = 5
    return f

def typed_param(x: int):
    def f():
        return x + 1
    x = 10
    return f

print(late_expr()())
print(late_lambda()())
print(mixed()())
fs = loop_lambdas()
print(fs[0](), fs[1](), fs[2](), fs[3]())
gs = loop_defs_with_string()
print(gs[0](), gs[3]())
pair = shared()
print(pair[0](), pair[1](5))
print(string_rebind()())
print(typed_local()())
print(typed_param(1)())
"#;
    assert_matches_cpython("compat_cells", source);
}

/// Mutable captured non-boxable struct values stay on the static cell layout, and mutable
/// captured function values use a dynamic cell and observe the latest reassignment.
#[test]
fn compat_mutable_captured_struct_and_function_values() {
    let source = r#"# archx: dialect=compat, version=1
struct P:
    a: int

def outer_struct():
    p = P(1)
    def get():
        return p.a
    p = P(2)
    return get()

def outer_fn():
    f = lambda x: x + 1
    def call(y):
        return f(y)
    f = lambda x: x * 2
    return call(3)

print(outer_struct())
print(outer_fn())
"#;
    let (stdout, stderr, status) = build_and_run("compat_cell_struct_fn", source);
    assert!(status.success(), "stdout={stdout} stderr={stderr}");
    assert_eq!(stderr, "");
    assert_eq!(stdout, "2\n6\n");
}

/// Native nested `fn`: typed closures, direct-call path, escaping strings, self-recursion,
/// region-captured list promoted to the heap, and a method-local nested function reading `self`.
#[test]
fn native_nested_fn_closures_direct_recursion_and_region_promotion() {
    let source = r#"# archx: dialect=native, version=1
struct Counter:
    value: int

    def __init__(self, v: int):
        self.value = v

    def make_getter(self, add: int) -> Fn[[], int]:
        fn get() -> int:
            return self.value + add
        return get

fn make_adder(n: int) -> Fn[[int], int]:
    fn add(x: int) -> int:
        return x + n
    return add

fn make_prefix(prefix: str) -> Fn[[str], str]:
    fn wrap(s: str) -> str:
        return prefix + s
    return wrap

fn make_fact() -> Fn[[int], int]:
    fn fact(k: int) -> int:
        if k <= 1:
            return 1
        return k * fact(k - 1)
    return fact

fn fact_outer(n: int) -> int:
    fn fact(k: int) -> int:
        if k <= 1:
            return 1
        return k * fact(k - 1)
    return fact(n)

fn direct_outer(x: int) -> int:
    fn inner(y: int) -> int:
        return x + y
    return inner(10)

fn region_closure() -> Fn[[int], int]:
    region:
        let xs = [10, 20, 30]
        let get = lambda (i: int): xs[i]
        return get

fn main():
    let add5 = make_adder(5)
    print(add5(7))
    let w = make_prefix("native-prefix-")
    print(w("ok"))
    let f = make_fact()
    print(f(5), fact_outer(6))
    print(direct_outer(5))
    let r = region_closure()
    print(r(0), r(1), r(2))
    let c = Counter(7)
    let g = c.make_getter(3)
    print(g())
"#;
    let (stdout, stderr, status) = build_and_run("native_nested", source);
    assert!(status.success(), "stdout={stdout} stderr={stderr}");
    assert_eq!(stderr, "");
    assert_eq!(stdout, "12\nnative-prefix-ok\n120 720\n15\n10 20 30\n10\n");
}

/// IR evidence: direct-call-only nested defs lift to `fastcc` functions called directly with
/// leading capture args and allocate no environment; escaping closures get refcounted envs whose
/// destructor drops captured strings; compat mutable captures emit a shared cell + cell destructor.
#[test]
fn nested_def_ir_shows_direct_call_env_and_cell_paths() {
    let direct = r#"# archx: dialect=compat, version=1
def outer(x):
    def inner(y):
        return x + y
    return inner(2)
print(outer(1))
"#;
    let ir = emit_ir("nested_direct", direct);
    assert!(
        ir.contains("__ArchxClosure_0"),
        "lifted nested body missing:\n{ir}"
    );
    assert!(
        ir.contains("call fastcc %ArchxAny @archx_fn_")
            && ir.lines().any(|l| {
                l.contains("call fastcc %ArchxAny @archx_fn_)") || l.contains("__ArchxClosure_0(")
            }),
        "direct nested call missing:\n{ir}"
    );
    assert!(
        !ir.contains("@__archx_fnv_drop___ArchxClosure_0"),
        "direct-call-only nested def must not allocate a closure env:\n{ir}"
    );
    assert!(
        !ir.contains("@__archx_fnv_env___ArchxClosure_0"),
        "direct-call-only nested def must not have a closure env symbol:\n{ir}"
    );

    let escaped = r#"# archx: dialect=compat, version=1
def make(prefix: str):
    def inner() -> str:
        return prefix + "!"
    return inner
print(make("x")())
"#;
    let ir = emit_ir("nested_escape", escaped);
    assert!(
        ir.contains("@__archx_fnv_drop___ArchxClosure_0"),
        "escaping nested def destructor missing:\n{ir}"
    );
    let drop_chunk =
        function_chunk_containing(&ir, "define internal fastcc void @__archx_fnv_drop_");
    assert!(
        drop_chunk.contains("@archx_str_drop") && drop_chunk.contains("@free"),
        "closure destructor must drop captured string and free env:\n{drop_chunk}"
    );
    let thunk_chunk = function_chunk_containing(&ir, "@__archx_fnv_thunk_");
    assert!(
        thunk_chunk.contains("load %ArchxStr") || thunk_chunk.contains("load %ArchxAny"),
        "typed thunk must unpack the capture field:\n{thunk_chunk}"
    );

    let cell = r#"# archx: dialect=compat, version=1
def late():
    x = "a-longer-string-value"
    def inner():
        return x
    x = "b-longer-string-value"
    return inner
print(late()())
"#;
    let ir = emit_ir("nested_cell", cell);
    assert!(
        ir.contains("@archx_cell_drop_y")
            && ir.contains("getelementptr inbounds { i64, %ArchxAny }"),
        "mutable compat capture must use a heap cell:\n{ir}"
    );
    let cell_drop = function_chunk_containing(&ir, "define private fastcc void @archx_cell_drop_");
    assert!(
        cell_drop.contains("@archx_any_drop") && cell_drop.contains("@free"),
        "cell destructor must drop the stored any value and free the cell:\n{cell_drop}"
    );
}

/// Captured strings are cloned/promoted into closure environments and cells, copies share
/// references safely, closures escaping after many iterations drop cleanly, and outputs match
/// CPython.
#[test]
fn captured_strings_lifetime_stress_matches_cpython() {
    let source = r#"# archx: dialect=compat, version=1
def make_holder(prefix, i):
    label = prefix + str(i) + "-tail"
    def get():
        return label
    def bang():
        return label + "!"
    label = label + "-mut"
    return [get, bang]

total = 0
i = 0
while i < 80:
    pair = make_holder("prefix-long-abcdefghijklmnopqrstuvwxyz-", i)
    copy = pair[0]
    a = pair[0]()
    b = pair[1]()
    c = copy()
    total = total + len(a) + len(b) + len(c)
    i = i + 1
print("total", total)
"#;
    assert_matches_cpython("nested_string_lifetime", source);
}

/// Native captured long string returned from a nested function and called repeatedly through
/// copies and a list; checks deterministic drops and no dangling pointer.
#[test]
fn native_captured_string_escapes_and_copies() {
    let source = r#"# archx: dialect=native, version=1
fn make(prefix: str) -> Fn[[], str]:
    fn get() -> str:
        return prefix
    return get

fn main():
    let total = 0
    let i = 0
    while i < 60:
        let f = make("long-captured-string-prefix-abcdefghijklmnopqrstuvwxyz-")
        let g = f
        let fs: list[Fn[[], str]] = [f, g]
        total = total + len(fs[i % 2]())
        i = i + 1
    print("total", total)
"#;
    let (stdout, stderr, status) = build_and_run("native_strings", source);
    assert!(status.success(), "stdout={stdout} stderr={stderr}");
    assert_eq!(stderr, "");
    let one = "long-captured-string-prefix-abcdefghijklmnopqrstuvwxyz-".len();
    assert_eq!(stdout, format!("total {}\n", one * 60));
}

/// Compiles the nested-closure stress program through clang -O1 (optimizer/IR verifier check),
/// and attempts an ASan/LSan build when the host clang ships a sanitizer runtime.
#[test]
fn nested_closures_clang_o1_and_asan_stress() {
    let Some(clang) = clang_program() else {
        eprintln!("skipping nested_closures_clang_o1_and_asan_stress: clang not found");
        return;
    };
    let dir = temp_dir("nested_clang");
    let src = dir.join("stress.archx.lang");
    let source = r#"# archx: dialect=compat, version=1
def make(prefix, n):
    label = prefix + str(n)
    def get():
        return label
    def both():
        return get() + "!"
    label = label + "-mut"
    return both

def apply(f):
    return f()

acc = 0
i = 0
while i < 100:
    f = make("prefix-abcdefghijklmnopqrstuvwxyz-", i)
    g = f
    s = apply(g)
    acc = acc + len(s)
    i = i + 1
print("ok", acc)
"#;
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
        .args(["-O1", "-Wno-override-module", "-c"])
        .arg(&ll)
        .arg("-o")
        .arg(&obj)
        .output()
        .unwrap();
    assert!(
        compile.status.success(),
        "clang failed to compile nested closure stress IR:\n{}",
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
        "clang failed to link nested closure stress:\n{}",
        norm(&linked.stderr)
    );
    let run = Command::new(&exe).output().unwrap();
    let stdout = norm(&run.stdout);
    let stderr = norm(&run.stderr);
    assert!(
        run.status.success(),
        "nested closure stress failed:\nstdout: {stdout}\nstderr: {stderr}"
    );
    let mut acc = 0usize;
    for i in 0..100usize {
        let s = format!("prefix-abcdefghijklmnopqrstuvwxyz-{i}-mut!");
        acc += s.len();
    }
    assert_eq!(stdout, format!("ok {acc}\n"));

    if asan_supported(&dir, &clang) {
        let obj_a = dir.join("stress_asan.o");
        let exe_a = exe_path(&dir, "stress_asan");
        let compile_a = Command::new(&clang)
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
            .arg(&obj_a)
            .output()
            .unwrap();
        assert!(
            compile_a.status.success(),
            "clang failed to compile nested closure ASan stress:\n{}",
            norm(&compile_a.stderr)
        );
        let mut link_a = Command::new(&clang);
        link_a.arg("-fsanitize=address").arg(&obj_a).arg("-o").arg(&exe_a);
        if !cfg!(windows) {
            link_a.arg("-lm");
        } else {
            // E4: the IR calls `sprintf`; the UCRT exports it only via legacy_stdio_definitions.lib.
            link_a.arg("-llegacy_stdio_definitions");
        }
        let linked_a = link_a.output().unwrap();
        assert!(
            linked_a.status.success(),
            "clang failed to link nested closure ASan stress:\n{}",
            norm(&linked_a.stderr)
        );
        let run_a = Command::new(&exe_a)
            .envs(win_asan_path())
            .env("ASAN_OPTIONS", if cfg!(any(target_os = "macos", windows)) {
            "detect_leaks=0:halt_on_error=1"
        } else {
            "detect_leaks=1:halt_on_error=1"
        })
            .output()
            .unwrap();
        let so = norm(&run_a.stdout);
        let se = norm(&run_a.stderr);
        assert!(
            run_a.status.success(),
            "nested closure ASan stress failed:\nstdout: {so}\nstderr: {se}"
        );
        for bad in ["AddressSanitizer", "LeakSanitizer", "ERROR:"] {
            assert!(!se.contains(bad), "sanitizer reported `{bad}`:\n{se}");
        }
    } else {
        eprintln!("skipping ASan nested closure stress: clang lacks an ASan runtime");
    }
    let _ = fs::remove_dir_all(&dir);
}

/// Unsupported nested-closure shapes produce targeted diagnostics instead of miscompiling.
#[test]
fn nested_closure_diagnostics() {
    expect_diag(
        "nested_nonlocal",
        "# archx: dialect=compat, version=1\ndef outer():\n    x = 1\n    def inner():\n        nonlocal x\n        x = 2\n    return inner\n",
        &["nonlocal", "not supported"],
    );
    expect_diag(
        "nested_generic",
        "# archx: dialect=compat, version=1\ndef outer():\n    def inner[T](x: T) -> T:\n        return x\n    return inner(1)\n",
        &["nested functions cannot declare type parameters"],
    );
    expect_diag(
        "nested_decorator",
        "# archx: dialect=compat, version=1\ndef outer():\n    @archx.unsafe(\"probe\")\n    def inner():\n        return 1\n    return inner()\n",
        &["decorators on nested functions"],
    );
    expect_diag(
        "nested_mutual",
        "# archx: dialect=compat, version=1\ndef outer(n):\n    def even(k):\n        if k == 0:\n            return True\n        return odd(k - 1)\n    def odd(k):\n        if k == 0:\n            return False\n        return even(k - 1)\n    return even(n)\nprint(outer(2))\n",
        &["mutually recursive nested functions", "before its definition"],
    );
    expect_diag(
        "nested_before_def",
        "# archx: dialect=compat, version=1\ndef outer():\n    x = inner()\n    def inner():\n        return 1\n    return x\nprint(outer())\n",
        &["called before its definition"],
    );
    expect_diag(
        "nested_unknown_capture",
        "# archx: dialect=compat, version=1\ndef outer():\n    def inner():\n        return missing + 1\n    return inner()\nprint(outer())\n",
        &["captures `missing`", "not a local variable"],
    );
}
