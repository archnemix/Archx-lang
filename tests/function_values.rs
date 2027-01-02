//! AX-049 acceptance tests: first-class function values, `Fn[...]` types, closure environments,
//! indirect calls, higher-order `apply`/`map`/`filter`/sort-key, capture lifetimes and drops,
//! diagnostics, and an ASan stress run when the host clang supports it.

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
        "archx-fnvalues-{tag}-{}-{n}",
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

fn function_chunk<'a>(ir: &'a str, symbol: &str) -> &'a str {
    let needle = format!("{symbol}(");
    let start = ir
        .match_indices("define ")
        .find(|(i, _)| {
            ir[*i..]
                .lines()
                .next()
                .map(|line| line.contains(&needle))
                .unwrap_or(false)
        })
        .map(|(i, _)| i)
        .unwrap_or_else(|| panic!("function `{symbol}` not found in IR"));
    let rest = &ir[start..];
    let end = rest.find("\n}\n").map(|e| e + 3).unwrap_or(rest.len());
    &rest[..end]
}

fn function_chunk_containing<'a>(ir: &'a str, prefix: &str) -> &'a str {
    let start = ir
        .match_indices("define ")
        .find(|(i, _)| ir[*i..].lines().next().map(|l| l.contains(prefix)).unwrap_or(false))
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

/// Acceptance: `apply(lambda x: x+1, 4)` and higher-order `map`/`filter` with function values
/// match CPython byte-for-byte in the compat dialect.
#[test]
fn compat_apply_lambda_and_higher_order_map_match_cpython() {
    let source = r#"# archx: dialect=compat, version=1
def sq(x):
    return x * x

def apply(f, x):
    return f(x)

def apply_twice(f, x):
    return f(f(x))

def apply2(f, a, b):
    return f(a, b)

print(apply(lambda x: x + 1, 4))
print(apply2(lambda a, b: a * b, 6, 7))
print(apply(sq, 5))
print(apply_twice(lambda x: x * 2, 3))
print(sq(4))
f = sq
print(f(4))
nums = [1, 2, 3, 4, 5]
print(list(map(f, nums)))
print(list(filter(lambda x: x % 2 == 1, nums)))
p = lambda x: x > 3
print(list(filter(p, nums)))
print(list(map(lambda x: x * 10, nums)))
print(list(map(str, nums)))
def make_adder(n):
    return lambda x: x + n
add5 = make_adder(5)
print(add5(7))
print(apply(add5, 10))
g = lambda x: x + 100
print(g(1))
g = sq
print(g(6))
"#;
    assert_matches_cpython("compat_acceptance", source);
}

/// Compat closure captures by value, supports nested lambdas and function values returned from
/// functions, and keeps named functions callable through local variables and untyped params.
#[test]
fn compat_function_values_and_captures() {
    let source = r#"# archx: dialect=compat, version=1
def sq(x):
    return x * x

def apply(f, x):
    return f(x)

def make_greeter(prefix):
    return lambda s: prefix + s

def maker():
    f = sq
    return f

greeter = make_greeter("long-prefix-to-heap-")
print(greeter("abc"))
print(apply(greeter, "xy"))
print(maker()(9))
bump = 10
add_bump = lambda x: x + bump
print(add_bump(5))
pair = lambda a: lambda b: a * 10 + b
print(pair(3)(4))
xs = [lambda x: x + 1, lambda x: x * 2]
print(xs[0](10), xs[1](10))
f = sq
print(f(3))
def make_wrap(op):
    return lambda y: op(y) * 2
w = make_wrap(sq)
print(w(3))
"#;
    let (stdout, stderr, status) = build_and_run("compat_fn_values", source);
    assert!(status.success(), "stdout={stdout} stderr={stderr}");
    assert_eq!(stderr, "");
    assert_eq!(
        stdout,
        "long-prefix-to-heap-abc\nlong-prefix-to-heap-xy\n81\n15\n34\n11 20\n9\n18\n"
    );
}

/// Native `Fn[...]` values: named functions, typed lambdas, captures, returning closures from
/// functions, lists of functions, and non-boxable struct signatures (typed path still works).
#[test]
fn native_fn_type_indirect_calls_and_closures() {
    let source = r#"# archx: dialect=native, version=1
struct Pair:
    a: int
    b: int

fn sq(x: int) -> int:
    return x * x

fn apply(f: Fn[[int], int], x: int) -> int:
    return f(x)

fn apply_str(f: Fn[[str], str], s: str) -> str:
    return f(s)

fn make_adder(n: int) -> Fn[[int], int]:
    return lambda (x: int): x + n

fn addp(p: Pair, q: Pair) -> Pair:
    return Pair(p.a + q.a, p.b + q.b)

fn use_pair(f: Fn[[Pair, Pair], Pair], p: Pair, q: Pair) -> Pair:
    return f(p, q)

fn main():
    let f: Fn[[int], int] = sq
    print(f(4))
    print(apply(sq, 4))
    print(apply(lambda (x: int): x + 1, 4))
    let bump = 10
    let g = lambda (x: int): x + bump
    print(g(5))
    print(apply(g, 5))
    let pre = "hello-"
    let sfn = lambda (s: str): pre + s
    print(apply_str(sfn, "world"))
    let add7 = make_adder(7)
    print(add7(35))
    print(make_adder(2)(10))
    let fns: list[Fn[[int], int]] = [lambda (x: int): x + 1, lambda (x: int): x * 2]
    print(fns[0](10), fns[1](10))
    let word = "capture-me-long-string"
    let shown = lambda (): word
    print(shown())
    let pf: Fn[[Pair, Pair], Pair] = addp
    let r = use_pair(pf, Pair(1, 2), Pair(3, 4))
    print(r.a, r.b)
    print(f == sq)
    let add2: Fn[(int, int), int] = lambda (a: int, b: int): a + b
    print(add2(2, 3))
    let inc: Fn[int, int] = lambda (x: int): x + 1
    print(inc(9))
"#;
    let (stdout, stderr, status) = build_and_run("native_fn_values", source);
    assert!(status.success(), "stdout={stdout} stderr={stderr}");
    assert_eq!(stderr, "");
    assert_eq!(
        stdout,
        "16\n16\n5\n15\n15\nhello-world\n42\n12\n11 20\ncapture-me-long-string\n4 6\ntrue\n5\n10\n"
    );
}

/// IR evidence: indirect calls go through the environment header, the environment carries
/// refcount/drop/signature metadata, and compat `any` handles tag 9.
#[test]
fn ir_shows_indirect_calls_env_refcount_and_any_tag() {
    let native = r#"# archx: dialect=native, version=1
fn sq(x: int) -> int:
    return x * x

fn apply(f: Fn[[int], int], x: int) -> int:
    return f(x)

fn main():
    let f: Fn[[int], int] = sq
    print(apply(f, 3))
"#;
    let ir = emit_ir("native", native);
    assert!(
        ir.contains("define internal fastcc i64 @__archx_fnv_thunk_named_"),
        "named function value must have a typed thunk:\n{ir}"
    );
    assert!(
        ir.contains("define internal fastcc %ArchxAny @__archx_fnv_any_"),
        "signature any-thunk missing:\n{ir}"
    );
    let apply_chunk = function_chunk(&ir, "_6_native_5_apply");
    assert!(
        apply_chunk.contains("getelementptr inbounds { i64, ptr, ptr, ptr, i64 }")
            && apply_chunk.contains("load ptr, ptr"),
        "apply must load the thunk from the environment header:\n{apply_chunk}"
    );
    assert!(
        apply_chunk.lines().any(|l| l.contains("= call fastcc i64 %")),
        "apply must make an indirect typed call:\n{apply_chunk}"
    );
    assert!(
        ir.contains("define private fastcc void @archx_fn_drop(ptr %env)")
            && ir.contains("define private fastcc ptr @archx_fn_clone(ptr %env)"),
        "function value refcount helpers missing:\n{ir}"
    );

    let compat = r#"# archx: dialect=compat, version=1
def apply(f, x):
    return f(x)
long = "captured-long-string"
g = lambda x: x + len(long)
print(apply(g, 4))
"#;
    let cir = emit_ir("compat", compat);
    assert!(
        cir.contains("$env") || cir.contains("ptr %env"),
        "closure environment parameter missing:\n{cir}"
    );
    assert!(
        cir.contains("define internal fastcc void @__archx_fnv_drop_"),
        "heap closure destructor missing:\n{cir}"
    );
    assert!(
        cir.contains("icmp eq i64 %tag, 9"),
        "compat any runtime must recognize function tag 9:\n{cir}"
    );
    let drop_chunk = function_chunk_containing(&cir, "define internal fastcc void @__archx_fnv_drop_");
    assert!(
        drop_chunk.contains("@archx_str_drop") && drop_chunk.contains("@free"),
        "closure destructor must drop captured string and free env:\n{drop_chunk}"
    );
}

/// Ownership/lifetime stress: closures escape their defining function with owned string/list
/// captures, are copied, reassigned, stored in lists and looped across many iterations.
#[test]
fn closure_ownership_lifetimes_and_drops() {
    let source = r#"# archx: dialect=native, version=1
fn make_adder(n: int, prefix: str) -> Fn[[int], str]:
    return lambda (x: int): prefix + str(n) + ":" + str(x)

fn main():
    let total = 0
    let i = 0
    while i < 60:
        let f = make_adder(i, "prefix-abcdefghijklmnopqrstuvwxyz-")
        let g = f
        let h = g
        let s = h(i)
        total = total + len(s)
        let list_fn: list[Fn[[int], str]] = [f, g, h]
        let s2 = list_fn[i % 3](i)
        total = total + len(s2)
        i = i + 1
    print("total", total)
    let captured = ["alpha", "beta", "gamma"]
    let show = lambda (j: int): captured[j]
    let copy = show
    print(show(1), copy(2))
    let joined = ""
    let k = 0
    while k < 5:
        let fn2 = lambda (x: int): x * 3 + k
        joined = joined + str(fn2(k)) + ","
        k = k + 1
    print(joined)
"#;
    let (stdout, stderr, status) = build_and_run("closure_ownership", source);
    assert!(status.success(), "stdout={stdout} stderr={stderr}");
    assert_eq!(stderr, "");
    // 60 iterations, each string has "prefix-abcdefghijklmnopqrstuvwxyz-" (33) + digits of i
    // plus ":" + digits -> compute expected lengths in Rust to keep the assertion exact.
    let mut total = 0usize;
    for i in 0..60usize {
        let len = "prefix-abcdefghijklmnopqrstuvwxyz-".len()
            + i.to_string().len()
            + 1
            + i.to_string().len();
        total += len * 2;
    }
    assert_eq!(
        stdout,
        format!("total {total}\nbeta gamma\n0,4,8,12,16,\n")
    );
}

/// Uniform function value representation accepts non-boxable struct signatures on the static
/// typed path while a dynamic-any call traps cleanly (no UB / wrong ABI).
#[test]
fn struct_signature_is_typed_and_dynamic_call_is_guarded() {
    let ok_src = r#"# archx: dialect=native, version=1
struct Pair:
    a: int
    b: int

fn swap(p: Pair) -> Pair:
    return Pair(p.b, p.a)

fn main():
    let f: Fn[[Pair], Pair] = swap
    let r = f(Pair(1, 2))
    print(r.a, r.b)
"#;
    let (stdout, stderr, status) = build_and_run("struct_fn", ok_src);
    assert!(status.success(), "stdout={stdout} stderr={stderr}");
    assert_eq!(stderr, "");
    assert_eq!(stdout, "2 1\n");

    // Wrong arity through a `Fn` value is a compile-time diagnostic.
    expect_diag(
        "fn_arity",
        "# archx: dialect=native, version=1\nfn sq(x: int) -> int:\n    return x * x\nfn main():\n    let f: Fn[[int], int] = sq\n    print(f(1, 2))\n",
        &["E0402", "expects 1 argument, found 2"],
    );
    // Wrong argument type through a `Fn` value.
    expect_diag(
        "fn_arg_ty",
        "# archx: dialect=native, version=1\nfn sq(x: int) -> int:\n    return x * x\nfn main():\n    let f: Fn[[int], int] = sq\n    print(f(\"x\"))\n",
        &["E0402", "expects `int`, found `str`"],
    );
    // Wrong signature assignment.
    expect_diag(
        "fn_sig",
        "# archx: dialect=native, version=1\nfn sq(x: str) -> str:\n    return x\nfn main():\n    let f: Fn[[int], int] = sq\n    print(f(1))\n",
        &["E0402", "expected `Fn[[int], int]`, found `Fn[[str], str]`"],
    );
    // Calling a non-function variable / expression.
    expect_diag(
        "non_callable_var",
        "# archx: dialect=native, version=1\nfn main():\n    let x = 5\n    print(x(1))\n",
        &["is not callable", "type `int` is not a function"],
    );
    expect_diag(
        "non_callable_expr",
        "# archx: dialect=native, version=1\nfn main():\n    print((5)(2))\n",
        &["is not callable", "type `int` is not a function"],
    );
    // Extern "C" function pointers are not first-class.
    expect_diag(
        "extern_c_value",
        "# archx: dialect=native, version=1\n@archx.unsafe(\"probe\")\nextern \"C\" fn abs(x: int) -> int\nfn main():\n    let f = abs\n    print(f(1))\n",
        &["extern \"C\"", "not first-class"],
    );
}

/// Runtime guards for dynamic calls through `any`: wrong argument type or arity traps cleanly.
#[test]
fn dynamic_any_call_guards_trap() {
    let source = r#"# archx: dialect=compat, version=1
def apply(f, x):
    return f(x)
print(apply(lambda x: x + 1, "not-an-int"))
"#;
    let (stdout, stderr, status) = build_and_run("any_type_guard", source);
    assert!(
        !status.success(),
        "dynamic call with wrong argument type must fail"
    );
    let combined = format!("{stdout}{stderr}");
    assert!(
        combined.contains("expected `int` from dynamic `any` value")
            || combined.contains("runtime panic"),
        "unexpected output: {combined}"
    );

    let source2 = r#"# archx: dialect=compat, version=1
def call0(f):
    return f()
print(call0(lambda x: x + 1))
"#;
    let (stdout2, stderr2, status2) = build_and_run("any_arity_guard", source2);
    assert!(
        !status2.success(),
        "dynamic call with wrong arity must fail"
    );
    let combined2 = format!("{stdout2}{stderr2}");
    assert!(
        combined2.contains("function expects 1 argument") || combined2.contains("runtime panic"),
        "unexpected output: {combined2}"
    );
}

/// Native/compat stress compiled through clang -O1 catches LLVM IR verification and optimizer
/// miscompiles even when the host clang has no ASan runtime.
#[test]
fn closure_stress_passes_clang_o1() {
    let Some(clang) = clang_program() else {
        eprintln!("skipping closure_stress_passes_clang_o1: clang not found");
        return;
    };
    let dir = temp_dir("o1");
    let src = dir.join("stress.archx.lang");
    fs::write(
        &src,
        r#"# archx: dialect=compat, version=1
def make(prefix, n):
    return lambda x: prefix + str(n * x)
def apply(f, x):
    return f(x)
acc = 0
i = 0
while i < 80:
    pref = "p-" + str(i) + "-long-capture-padding"
    f = make(pref, i)
    g = f
    s = apply(g, 2)
    acc = acc + len(s)
    i = i + 1
print("ok", acc)
print(apply(lambda x: x + 1, 4))
print(list(map(lambda x: x * 2, [1, 2, 3])))
"#,
    )
    .unwrap();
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
        "clang failed to compile closure stress IR:\n{}",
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
        "clang failed to link closure stress:\n{}",
        norm(&linked.stderr)
    );
    let run = Command::new(&exe).output().unwrap();
    let stdout = norm(&run.stdout);
    let stderr = norm(&run.stderr);
    assert!(
        run.status.success(),
        "closure stress failed:\nstdout: {stdout}\nstderr: {stderr}"
    );
    let mut acc = 0usize;
    for i in 0..80usize {
        let s = format!("p-{i}-long-capture-padding{}", i * 2);
        acc += s.len();
    }
    assert_eq!(
        stdout,
        format!("ok {acc}\n5\n[2, 4, 6]\n")
    );
    let _ = fs::remove_dir_all(&dir);
}

/// ASan/LSan stress for closure capture/refcount/drop paths, skipped honestly when the host
/// clang lacks an ASan runtime (as the zig-clang wrapper used on this CI host does).
#[test]
fn closure_asan_stress_when_available() {
    let Some(clang) = clang_program() else {
        eprintln!("skipping closure_asan_stress_when_available: clang not found");
        return;
    };
    let dir = temp_dir("asan");
    if !asan_supported(&dir, &clang) {
        eprintln!("skipping closure_asan_stress_when_available: clang lacks an ASan runtime");
        let _ = fs::remove_dir_all(&dir);
        return;
    }
    let src = dir.join("stress.archx.lang");
    fs::write(
        &src,
        r#"# archx: dialect=compat, version=1
def make(prefix, n):
    return lambda x: prefix + str(n * x)
def apply(f, x):
    return f(x)
acc = 0
i = 0
while i < 120:
    pref = "p-" + str(i) + "-long-capture-padding"
    f = make(pref, i)
    g = f
    s = apply(g, 2)
    acc = acc + len(s)
    taken = 0
    if i % 2 == 0:
        taken = len(f(3))
    acc = acc + taken
    i = i + 1
print("ok", acc)
"#,
    )
    .unwrap();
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
        "clang failed to compile closure ASan stress:\n{}",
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
        "clang failed to link closure ASan stress:\n{}",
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
        "closure ASan stress failed:\nstdout: {stdout}\nstderr: {stderr}"
    );
    for bad in ["AddressSanitizer", "LeakSanitizer", "ERROR:"] {
        assert!(
            !stderr.contains(bad),
            "sanitizer reported `{bad}`:\n{stderr}"
        );
    }
    let _ = fs::remove_dir_all(&dir);
}
