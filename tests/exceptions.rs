//! AX-047 acceptance tests: compat-dialect exceptions (`try`/`except`/`else`/`finally`,
//! `raise`, hierarchy, runtime failures, tracebacks, no-LLVM-EH lowering, and ASan/LSan clean
//! unwinding when the host clang provides an ASan runtime).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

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
    let dir = std::env::temp_dir().join(format!("archx-exc-{tag}-{}-{n}", std::process::id()));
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

fn compile_source(tag: &str, code: &str) -> (PathBuf, PathBuf) {
    let dir = temp_dir(tag);
    let src = dir.join(format!("{tag}.archx.lang"));
    fs::write(
        &src,
        format!("# archx: dialect=compat, version=1\n{code}"),
    )
    .unwrap();
    let exe = exe_path(&dir, tag);
    let build = Command::new(archx())
        .arg(&src)
        .arg("-o")
        .arg(&exe)
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "archx failed to build `{tag}`:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&build.stdout),
        String::from_utf8_lossy(&build.stderr)
    );
    (dir, exe)
}

fn run_source(tag: &str, code: &str) -> (Output, PathBuf) {
    let (dir, exe) = compile_source(tag, code);
    let out = Command::new(&exe).current_dir(&dir).output().unwrap();
    (out, dir)
}

fn python_is_315_or_later() -> bool {
    // Cheap parse of `python3 --version`: "Python 3.15.3" -> (3, 15).
    if let Some(cmd) = python_cmd() {
        if let Ok(o) = Command::new(&cmd).arg("--version").output() {
            let s = String::from_utf8_lossy(&o.stdout).to_string()
                + &String::from_utf8_lossy(&o.stderr);
            let v = s.split_whitespace().last().unwrap_or("");
            let mut it = v.split('.');
            if let (Some(maj), Some(min)) = (it.next(), it.next()) {
                if let (Ok(maj), Ok(min)) = (maj.parse::<u32>(), min.parse::<u32>()) {
                    return (maj, min) >= (3, 15);
                }
            }
        }
    }
    false
}

fn run_python(tag: &str, code: &str) -> Output {
    let python = python_cmd().expect("python not available");
    let dir = temp_dir(&format!("{tag}-py"));
    let py = dir.join(format!("{tag}.py"));
    fs::write(&py, format!("# archx: dialect=compat, version=1\n{code}")).unwrap();
    let out = Command::new(python)
        .arg(&py)
        .env("PYTHONIOENCODING", "utf-8")
        .env("PYTHONUTF8", "1")
        .output()
        .unwrap();
    let _ = fs::remove_dir_all(&dir);
    out
}

fn norm(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).replace("\r\n", "\n")
}

/// CPython 3.15 (the macOS runner's system python3: Python 3.15.3, run
/// 52986977448) unified all zero-divisor messages to "division by zero",
/// while 3.12/3.13 distinguish by operation ("integer division or modulo
/// by zero", "float modulo", ...). Archx emits the 3.11-3.13 texts per the
/// conformance matrix's pinned versions; on a 3.15 interpreter those four
/// lines are normalised to the unified wording before comparison.
fn normalize_zero_divisor_messages(s: &str) -> String {
    s.replace("zero integer division or modulo by zero", "zero division by zero")
        .replace("zero integer modulo by zero", "zero division by zero")
        .replace("zero float division by zero", "zero division by zero")
        .replace("zero float floor division by zero", "zero division by zero")
        .replace("zero float modulo by zero", "zero division by zero")
        .replace("zero float modulo", "zero division by zero")
}

fn assert_matches_cpython(tag: &str, code: &str) {
    let (out, dir) = run_source(tag, code);
    let _ = fs::remove_dir_all(&dir);
    let py = run_python(tag, code);
    let got_out = norm(&out.stdout);
    let want_out = norm(&py.stdout);
    let (got_out, want_out) = if python_is_315_or_later() {
        (
            normalize_zero_divisor_messages(&got_out),
            normalize_zero_divisor_messages(&want_out),
        )
    } else {
        (got_out, want_out)
    };
    assert_eq!(
        out.status.code(),
        py.status.code(),
        "`{tag}` exit code differs\narchx stdout: {got_out}\npython stdout: {want_out}\narchx stderr: {}\npython stderr: {}",
        norm(&out.stderr),
        norm(&py.stderr)
    );
    assert_eq!(
        got_out, want_out,
        "`{tag}` stdout differs (python: {})\narchx stderr: {}\npython stderr: {}",
        python_cmd()
            .map(|c| {
                let v = Command::new(&c).arg("--version").output().map(|o| {
                    let s = String::from_utf8_lossy(&o.stdout).to_string()
                        + &String::from_utf8_lossy(&o.stderr);
                    s.trim().to_string()
                }).unwrap_or_default();
                format!("{c} {v}")
            })
            .unwrap_or_else(|| "?".to_string()),
        norm(&out.stderr),
        norm(&py.stderr)
    );
}

fn expect_diag_code(code: &str, needle: &str) {
    let dir = temp_dir("diag");
    let src = dir.join("bad.archx.lang");
    fs::write(&src, code).unwrap();
    let out = Command::new(archx()).arg(&src).arg("--emit-ir").output().unwrap();
    let stderr = norm(&out.stderr);
    assert!(!out.status.success(), "expected failure for:\n{code}");
    assert!(stderr.contains(needle), "expected `{needle}` in:\n{stderr}");
    let _ = fs::remove_dir_all(&dir);
}

fn emit_ir(code: &str) -> String {
    let dir = temp_dir("ir");
    let src = dir.join("probe.archx.lang");
    fs::write(&src, code).unwrap();
    let out = Command::new(archx()).arg(&src).arg("--emit-ir").output().unwrap();
    assert!(
        out.status.success(),
        "emit-ir failed:\n{}",
        norm(&out.stderr)
    );
    let ir = norm(&out.stdout);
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
        .map(|o| o.status.success())
        .unwrap_or(false)
}

#[test]
fn twelve_exception_programs_match_cpython() {
    if python_cmd().is_none() {
        eprintln!("skipping twelve_exception_programs_match_cpython: python not found");
        return;
    }
    let programs: &[(&str, &str)] = &[
        (
            "basic",
            r#"
try:
    print("before")
    raise ValueError("boom")
except ValueError as e:
    print("caught", e)
else:
    print("else")
finally:
    print("finally")
print("after")
"#,
        ),
        (
            "hierarchy",
            r#"
try:
    raise KeyError("k")
except LookupError as e:
    print("lookup", e)
try:
    raise ValueError("v")
except (TypeError, ValueError) as e:
    print("tuple", e)
try:
    raise IndexError("i")
except Exception as e:
    print("exc", e)
try:
    raise ValueError("x")
except ValueError as e:
    print("first", e)
except Exception:
    print("wrong")
except:
    print("bare")
try:
    raise TypeError("t")
except ValueError:
    print("wrong")
except:
    print("bare2", "ok")
"#,
        ),
        (
            "raise_catch_functions",
            r#"
def g(n):
    if n == 0:
        raise ValueError("zero")
    return 10 // n

def f(n):
    try:
        return g(n)
    except ValueError as e:
        print("handler", e)
        return -1

print(f(2))
print(f(0))

def risky(i):
    s = "payload-" + str(i) + "-long-enough-to-heap-allocate"
    xs = [i, i + 1, i + 2]
    if i == 3:
        raise ValueError("bad-" + s)
    return s

for i in range(4):
    try:
        s = risky(i)
        print("ok", i, len(s))
    except ValueError as e:
        print("err", i, len(str(e)))
"#,
        ),
        (
            "zero_division",
            r#"
for which in [0, 1, 2, 3]:
    try:
        if which == 0:
            print(1 / 0)
        elif which == 1:
            print(1 // 0)
        elif which == 2:
            print(1 % 0)
        else:
            print(1.0 / 0.0)
    except ZeroDivisionError as e:
        print("zero", e)
"#,
        ),
        (
            "index_errors",
            r#"
xs = [1]
i = 5
try:
    print(xs[i])
except IndexError as e:
    print("list", e)
try:
    s = "ab"
    print(s[i])
except IndexError as e:
    print("str", e)
try:
    t = (1, 2)
    j = 9
    print(t[j])
except IndexError as e:
    print("tuple", e)
"#,
        ),
        (
            "key_errors",
            r#"
d = {"a": 1}
try:
    print(d["missing"])
except KeyError as e:
    print("get", e)
try:
    print(d.pop("nope"))
except KeyError as e:
    print("pop", e)
try:
    del d["gone"]
except KeyError as e:
    print("del", e)
try:
    print({}[42])
except KeyError as e:
    print("intkey", e)
"#,
        ),
        (
            "value_and_type_errors",
            r#"
try:
    int("x")
except ValueError as e:
    print("int", e)
try:
    float("x")
except ValueError as e:
    print("float", e)
try:
    chr(1114112)
except ValueError as e:
    print("chr", e)
try:
    ord("ab")
except TypeError as e:
    print("ord", e)
try:
    [1, 2][::0]
except ValueError as e:
    print("slice", e)
try:
    "a".split("")
except ValueError as e:
    print("split", e)
try:
    assert False, "bad"
except AssertionError as e:
    print("assert", e)
try:
    assert False
except AssertionError as e:
    print("assert-empty", len(str(e)))
try:
    ys = [1, 2]
    ys.remove(9)
except ValueError as e:
    print("remove", e)
"#,
        ),
        (
            "finally_breaks_continues",
            r#"
for i in range(5):
    try:
        if i == 1:
            continue
        if i == 3:
            break
        print("body", i)
    finally:
        print("fin", i)
print("end", i)
"#,
        ),
        (
            "finally_returns_and_overrides",
            r#"
def a():
    try:
        return "one"
    finally:
        print("a-fin")

def b():
    try:
        return "old"
    finally:
        return "new"

def c():
    try:
        raise ValueError("swallowed")
    finally:
        return "caught-by-fin"

def d():
    try:
        return "discarded"
    finally:
        raise RuntimeError("replaced")

print(a())
print(b())
print(c())
try:
    print(d())
except RuntimeError as e:
    print("runtime", e)
"#,
        ),
        (
            "nested_try_and_else",
            r#"
def f(x):
    try:
        if x == 1:
            raise ValueError("v")
        if x == 2:
            return "early"
        print("body")
    except ValueError:
        print("handler")
        raise KeyError("from-handler")
    else:
        print("else")
    finally:
        print("finally")
    return "normal"

try:
    print("r0", f(0))
except Exception as e:
    print("bad0", e)
try:
    print("r1", f(1))
except KeyError as e:
    print("outer", e)
print("r2", f(2))
"#,
        ),
        (
            "bare_reraise_active",
            r#"
def reraise():
    raise

try:
    try:
        raise ValueError("inner")
    except ValueError:
        try:
            raise KeyError("key")
        except KeyError as k:
            print("nested", k)
        reraise()
except ValueError as e:
    print("outer", e)

def raiser():
    raise ValueError("again")

try:
    try:
        raiser()
    except ValueError as e:
        print("caught", e)
        raise e
except ValueError as e:
    print("reraised", e)
"#,
        ),
        (
            "loop_else_and_cleanup",
            r#"
for i in range(4):
    try:
        if i == 2:
            raise ValueError("v")
        print("body", i)
    except ValueError:
        print("handler", i)
    finally:
        print("fin", i)
else:
    print("for-else")

for i in range(4):
    try:
        if i == 1:
            raise ValueError("v")
    finally:
        if i == 1:
            print("suppress")
            break
else:
    print("not-else")
print("done", i)
"#,
        ),
    ];
    assert_eq!(programs.len(), 12, "AX-047 requires 12 differential programs");
    for (name, code) in programs {
        assert_matches_cpython(name, code);
    }
}

#[test]
fn uncaught_exception_traceback_and_exit_code() {
    let code = r#"
def g():
    raise ValueError("boom")

def f():
    g()

print("before")
f()
print("never")
"#;
    let (out, dir) = run_source("uncaught", code);
    let _ = fs::remove_dir_all(&dir);
    let stdout = norm(&out.stdout);
    let stderr = norm(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "stderr:\n{stderr}");
    assert_eq!(stdout, "before\n");
    assert!(stderr.starts_with("Traceback (most recent call last):\n"));
    assert!(stderr.contains("  File \"uncaught.archx.lang\", line 10, in <module>"));
    assert!(stderr.contains("  File \"uncaught.archx.lang\", line 7, in f"));
    assert!(stderr.contains("  File \"uncaught.archx.lang\", line 4, in g"));
    assert!(stderr.ends_with("ValueError: boom\n"), "stderr:\n{stderr}");
    assert!(!stdout.contains("archx runtime panic"));

    // Compare the normalized frame lines and final class/message line with CPython (CPython's
    // 3.11+ source/caret excerpts are not available from line/column spans, so those lines are
    // filtered out of the comparison).
    if python_cmd().is_some() {
        let py = run_python("uncaught-py", code);
        assert_eq!(py.status.code(), Some(1));
        let py_err = norm(&py.stderr);
        let normalize_frame = |l: &str| -> String {
            if let Some(rest) = l.strip_prefix("  File \"") {
                if let Some((_path, tail)) = rest.split_once('"') {
                    return format!("  File \"<file>\"{tail}");
                }
            }
            l.to_string()
        };
        let py_frames: Vec<String> = py_err
            .lines()
            .filter(|l| l.starts_with("  File \"") || l == &"Traceback (most recent call last):")
            .map(&normalize_frame)
            .collect();
        let ax_frames: Vec<String> = stderr
            .lines()
            .filter(|l| l.starts_with("  File \"") || l == &"Traceback (most recent call last):")
            .map(normalize_frame)
            .collect();
        assert_eq!(ax_frames, py_frames, "traceback frames differ\narchx:\n{stderr}\npython:\n{py_err}");
        let py_final = py_err.lines().last().unwrap_or("");
        let ax_final = stderr.lines().last().unwrap_or("");
        assert_eq!(ax_final, py_final);
    }
}

#[test]
fn exception_ir_uses_pending_slot_not_llvm_eh() {
    let ir = emit_ir(
        "# archx: dialect=compat, version=1\n\
         def f():\n\
         \x20   try:\n\
         \x20       raise ValueError(\"x\")\n\
         \x20   finally:\n\
         \x20       print(\"f\")\n\
         f()\n",
    );
    assert!(
        ir.contains("@__archx_exc_pending = global ptr null, align 8"),
        "missing shared pending slot"
    );
    assert!(ir.contains("@__archx_exc_active = global ptr null, align 8"));
    assert!(ir.contains("@archx_exc_new"));
    assert!(ir.contains("@archx_exc_print_uncaught"));
    for forbidden in [
        "landingpad",
        "personality",
        "uwtable",
        "setjmp",
        "longjmp",
        "invoke ",
        "resume ",
        "catchswitch",
        "cleanuppad",
    ] {
        assert!(
            !ir.contains(forbidden),
            "compat exception IR must not contain `{forbidden}`:\n{ir}"
        );
    }
}

#[test]
fn exception_diagnostics_are_coded() {
    expect_diag_code(
        "# archx: dialect=native, version=1\nfn main():\n    try:\n        pass\n    except:\n        pass\n",
        "E0801",
    );
    expect_diag_code(
        "# archx: dialect=native, version=1\nfn main():\n    raise ValueError(\"x\")\n",
        "E0801",
    );
    expect_diag_code(
        "# archx: dialect=compat, version=1\ntry:\n    pass\nexcept ValueError:\n    pass\nexcept:\n    pass\nexcept TypeError:\n    pass\n",
        "E0301",
    );
    expect_diag_code(
        "# archx: dialect=compat, version=1\ntry:\n    pass\nexcept ():\n    pass\n",
        "E0301",
    );
    expect_diag_code(
        "# archx: dialect=compat, version=1\ntry:\n    pass\nexcept NotAnException:\n    pass\n",
        "E0503",
    );
    expect_diag_code(
        "# archx: dialect=compat, version=1\ntry:\n    raise ValueError(\"a\") from KeyError(\"b\")\nexcept ValueError:\n    pass\n",
        "E0301",
    );
    expect_diag_code(
        "# archx: dialect=compat, version=1\ntry:\n    pass\n",
        "E0301",
    );
}

#[test]
fn native_runtime_failures_still_trap() {
    let dir = temp_dir("native-trap");
    let src = dir.join("trap.archx.lang");
    fs::write(
        &src,
        "# archx: dialect=native, version=1\nfn main():\n    let x = 1 // 0\n    print(x)\n",
    )
    .unwrap();
    let exe = exe_path(&dir, "trap");
    let build = Command::new(archx())
        .arg(&src)
        .arg("-o")
        .arg(&exe)
        .output()
        .unwrap();
    assert!(build.status.success(), "build failed:\n{}", norm(&build.stderr));
    let out = Command::new(&exe).output().unwrap();
    let text = norm(&out.stdout);
    assert_eq!(out.status.code(), Some(101), "stdout: {text}");
    assert!(text.contains("archx runtime panic: division by zero"), "stdout: {text}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn asan_exception_unwind_is_clean_when_available() {
    let Some(clang) = clang_program() else {
        eprintln!("skipping asan_exception_unwind_is_clean_when_available: clang not found");
        return;
    };
    let dir = temp_dir("asan");
    if !asan_supported(&dir, &clang) {
        eprintln!("skipping asan_exception_unwind_is_clean_when_available: clang lacks ASan runtime");
        let _ = fs::remove_dir_all(&dir);
        return;
    }
    // No directive here: `compile_source` prepends one (a second would be E0101).
    let code = r#"def risky(i):
    s = "payload-" + str(i) + "-long-enough-to-heap-allocate"
    xs = [i, i + 1, i + 2]
    if i % 3 == 0:
        raise ValueError("bad-" + s)
    return s

def outer():
    out = 0
    i = 0
    while i < 120:
        try:
            s = risky(i)
            out = out + len(s)
        except ValueError as e:
            out = out + len(str(e))
            try:
                raise RuntimeError("again-" + str(i))
            except RuntimeError as e2:
                out = out + len(str(e2))
        finally:
            xs = [i, i + 1]
            out = out + len(xs)
        i = i + 1
    return out

def fin_loop():
    n = 0
    for i in range(30):
        try:
            if i % 2 == 0:
                continue
            if i == 21:
                break
            n = n + i
        finally:
            n = n + 1
    return n

def fin_return():
    try:
        return "return-" + "x" * 20
    finally:
        pass

print(outer())
print(fin_loop())
print(len(fin_return()))
"#;
    let (build_dir, exe) = compile_source("asan", code);
    let src = build_dir.join("asan.archx.lang");
    let ir_out = Command::new(archx())
        .arg(&src)
        .arg("--emit-ir")
        .output()
        .unwrap();
    assert!(ir_out.status.success());
    let ll = build_dir.join("asan.ll");
    fs::write(&ll, &ir_out.stdout).unwrap();
    let obj = build_dir.join("asan.o");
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
        "clang failed to compile exception stress IR:\n{}",
        norm(&compile.stderr)
    );
    let mut link = Command::new(&clang);
    link.arg("-fsanitize=address");
    link.arg(&obj).arg("-o").arg(&exe);
    if !cfg!(windows) {
        link.arg("-lm");
    } else {
        // E4 root cause: the IR calls `sprintf`, which the UCRT only exports through
        // legacy_stdio_definitions.lib (its <stdio.h> version is inline). src/toolchain.rs
        // adds the same flag to every MSVC-target archx link.
        link.arg("-llegacy_stdio_definitions");
    }
    let linked = link.output().unwrap();
    if !linked.status.success() {
        // E4 diagnostics: the MSVC linker (driven by clang on Windows) writes its LNK* lines
        // (unresolved externals, missing libraries) to stdout, so capture both streams plus a
        // `-v` re-run that shows the exact linker invocation.
        let mut verbose = Command::new(&clang);
        verbose.arg("-v").arg("-fsanitize=address");
        verbose.arg(&obj).arg("-o").arg(&exe);
        if !cfg!(windows) {
            verbose.arg("-lm");
        } else {
            verbose.arg("-llegacy_stdio_definitions");
        }
        let vout = verbose.output().unwrap();
        panic!(
            "clang failed to link exception stress test (status {:?}):\nstdout: {}\nstderr: {}\n\
             --- verbose re-run (status {:?}) stdout: {}\n--- verbose stderr: {}",
            linked.status.code(),
            norm(&linked.stdout),
            norm(&linked.stderr),
            vout.status.code(),
            norm(&vout.stdout),
            norm(&vout.stderr),
        );
    }
    // LeakSanitizer is unsupported on macOS (its runtime aborts on detect_leaks=1) and on
    // Windows (E4 evidence, run 53259361906: "AddressSanitizer: detect_leaks is not supported
    // on this platform", exit 1). The unwind-cleanliness checks below still run there.
    let asan_options = if cfg!(any(target_os = "macos", windows)) {
        "detect_leaks=0:halt_on_error=1"
    } else {
        "detect_leaks=1:halt_on_error=1"
    };
    // E4 root cause: on Windows the ASan-instrumented exe links clang_rt.asan_dynamic-x86_64.dll,
    // which the LLVM installer ships in <resource-dir>/lib/windows and does not put on PATH.
    // The loader then fails before main with STATUS_DLL_NOT_FOUND (0xC0000135 = exit 3221225781,
    // run 53258270708), so nothing is printed. Add that directory to PATH for this run only.
    let mut run_cmd = Command::new(&exe);
    run_cmd.env("ASAN_OPTIONS", asan_options);
    if cfg!(windows) {
        let resource = Command::new(&clang)
            .arg("-print-resource-dir")
            .output()
            .map(|o| norm(&o.stdout).trim().to_string())
            .unwrap_or_default();
        let dll_dir = Path::new(&resource).join("lib").join("windows");
        let mut path = dll_dir.as_os_str().to_owned();
        path.push(";");
        path.push(std::env::var_os("PATH").unwrap_or_default());
        run_cmd.env("PATH", path);
    }
    let run = run_cmd.output().unwrap();
    let stdout = norm(&run.stdout);
    let stderr = norm(&run.stderr);
    if !run.status.success() {
        // E4 diagnostics: an exit with no stdout/stderr usually means the loader rejected the
        // exe before `main` (e.g. STATUS_DLL_NOT_FOUND 0xC0000135). Record the raw status and
        // which ASan runtime files the host clang ships next to its resource dir.
        let resource = Command::new(&clang)
            .arg("-print-resource-dir")
            .output()
            .map(|o| norm(&o.stdout).trim().to_string())
            .unwrap_or_default();
        let asan_files: Vec<String> = fs::read_dir(Path::new(&resource).join("lib").join("windows"))
            .map(|rd| {
                rd.filter_map(|e| e.ok())
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .filter(|n| n.contains("asan"))
                    .collect()
            })
            .unwrap_or_default();
        panic!(
            "exception stress failed under ASan (status {:?}):\nstdout: {stdout}\nstderr: {stderr}\n\
             resource dir: {resource}\nasan runtime files in lib/windows: {asan_files:?}",
            run.status
        );
    }
    for bad in ["AddressSanitizer", "LeakSanitizer", "ERROR:"] {
        assert!(!stderr.contains(bad), "sanitizer reported `{bad}`:\n{stderr}");
    }
    assert_eq!(stdout.lines().count(), 3, "stdout: {stdout}");
    assert!(!stdout.contains("archx runtime panic"), "stdout: {stdout}");
    let _ = fs::remove_dir_all(&build_dir);
    let _ = fs::remove_dir_all(&dir);
}
