//! AX-048 acceptance tests: native `Result[T, E]` layout, `Ok`/`Err` construction, `?` error
//! propagation with RAII cleanup, exhaustive matching, generics, diagnostics, FFI rejection and an
//! AddressSanitizer/LeakSanitizer stress run when the host clang supports it.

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
    let dir = std::env::temp_dir().join(format!("archx-result-{tag}-{}-{n}", std::process::id()));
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
        String::from_utf8_lossy(&build.stderr)
    );
    let output = Command::new(&exe).current_dir(&dir).output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n");
    let stderr = String::from_utf8_lossy(&output.stderr).replace("\r\n", "\n");
    let _ = fs::remove_dir_all(&dir);
    (stdout, stderr, output.status)
}

fn emit_ir(src: &Path) -> String {
    let output = Command::new(archx())
        .arg(src)
        .arg("--emit-ir")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "archx --emit-ir failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).to_string()
}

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

/// The body of one `define ... @symbol(...) { ... }` function in the emitted IR.
fn function_chunk<'a>(ir: &'a str, symbol: &str) -> &'a str {
    let needle = format!("{symbol}(");
    let start = ir
        .find("define ")
        .and_then(|_| {
            ir.match_indices("define ")
                .find(|(i, _)| {
                    ir[*i..]
                        .lines()
                        .next()
                        .map(|line| line.contains(&needle))
                        .unwrap_or(false)
                })
                .map(|(i, _)| i)
        })
        .unwrap_or_else(|| panic!("function `{symbol}` not found in IR"));
    let rest = &ir[start..];
    let end = rest.find("\n}\n").map(|e| e + 3).unwrap_or(rest.len());
    &rest[..end]
}

/// Whether this clang can build and link a trivial ASan binary (some hosts, such as a zig cc
/// wrapper, ship no ASan runtime; the test then skips honestly instead of pretending to check).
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

#[test]
fn result_recovers_from_missing_file_and_reads_existing() {
    let source = r#"# archx: dialect=native, version=1
from std.fs import exists, read_text, write_text, errno

enum IoError:
    NotFound
    Other(int)

fn read_checked(path: str) -> Result[str, IoError]:
    if not exists(path):
        return Err(IoError.NotFound)
    let body = read_text(path)
    let e = errno()
    if e != 0:
        return Err(IoError.Other(e))
    return Ok(body)

fn first_len(path: str) -> Result[int, IoError]:
    let body = read_checked(path)?
    return Ok(len(body))

fn main():
    match first_len("definitely-missing-input-xyz.txt"):
        case Ok(n):
            print("ok", n)
        case Err(IoError.NotFound):
            print("missing: recovered")
        case Err(_):
            print("other")
    let wrote = write_text("present-input.txt", "hello result")
    print("wrote", wrote)
    match first_len("present-input.txt"):
        case Ok(n):
            print("len", n)
        case Err(_):
            print("error")
"#;
    let (stdout, stderr, status) = build_and_run("fs_result", source);
    assert!(status.success(), "program failed; stdout={stdout} stderr={stderr}");
    assert_eq!(stderr, "");
    assert_eq!(stdout, "missing: recovered\nwrote true\nlen 12\n");
    assert!(!stdout.contains("archx runtime panic"));
}

#[test]
fn result_propagates_with_question_mark_and_owned_payloads() {
    let source = r#"# archx: dialect=native, version=1
fn make_fail() -> Result[str, str]:
    return Err("bad-" + "news-long-enough-to-heap-allocate")

fn make_ok() -> Result[str, str]:
    return Ok("hello-" + "world-long-enough-to-heap-allocate")

fn propagate(r: Result[str, str]) -> Result[str, str]:
    let v = r?
    return Ok(v + "!")

fn short(ok: bool) -> Result[str, str]:
    if ok:
        let v = make_ok()?
        return Ok(v)
    let e = make_fail()?
    return Ok(e)

fn main():
    match short(true):
        case Ok(v):
            print(v)
        case Err(e):
            print("err", e)
    match short(false):
        case Ok(v):
            print("unexpected-ok", v)
        case Err(e):
            print("short-err", e)
    let r: Result[str, str] = Ok("direct-string-long-enough-to-heap-allocate")
    match propagate(r):
        case Ok(v):
            print("pass", v)
        case Err(e):
            print("pass-err", e)
    let r2 = make_fail()
    match propagate(r2):
        case Ok(v):
            print(v)
        case Err(e):
            print("pass-err", e)
    let explicit: Result[int, str] = Ok[int, str](7)
    match explicit:
        case Result.Ok(v):
            print("explicit", v)
        case Result.Err(e):
            print(e)
"#;
    let (stdout, stderr, status) = build_and_run("propagate", source);
    assert!(status.success(), "stdout={stdout} stderr={stderr}");
    assert_eq!(stderr, "");
    assert_eq!(
        stdout,
        "hello-world-long-enough-to-heap-allocate\n\
         short-err bad-news-long-enough-to-heap-allocate\n\
         pass direct-string-long-enough-to-heap-allocate!\n\
         pass-err bad-news-long-enough-to-heap-allocate\n\
         explicit 7\n"
    );
}

#[test]
fn result_generics_and_match_exhaustiveness() {
    let source = r#"# archx: dialect=native, version=1
fn pass_err[T](r: Result[T, str]) -> Result[T, str]:
    let v = r?
    return Ok(v)

fn main():
    let r: Result[int, str] = Ok(5)
    match pass_err(r):
        case Ok(v):
            print(v)
        case Err(e):
            print("err", e)
    let r2: Result[int, str] = Err("bad")
    match pass_err(r2):
        case Ok(v):
            print(v)
        case Err(e):
            print("err", e)
    let a: Result[int, str] = Result.Ok(9)
    match a:
        case Result.Ok(v):
            print("explicit", v)
        case Result.Err(e):
            print(e)
"#;
    let (stdout, stderr, status) = build_and_run("generics", source);
    assert!(status.success(), "stdout={stdout} stderr={stderr}");
    assert_eq!(stderr, "");
    assert_eq!(stdout, "5\nerr bad\nexplicit 9\n");

    expect_code(
        "# archx: dialect=native, version=1\nfn f() -> Result[int, str]:\n    return Ok(1)\nfn main():\n    match f():\n        case Ok(v):\n            print(v)\n",
        "E0703",
        "missing variant(s) `Result.Err`",
    );
}

#[test]
fn result_diagnostics_are_coded() {
    // `?` needs a Result-returning enclosing function.
    expect_code(
        "# archx: dialect=native, version=1\nfn main():\n    let r: Result[int, str] = Ok(1)\n    let v = r?\n",
        "E0402",
        "requires the enclosing function to return",
    );
    // `?` on a non-Result value.
    expect_code(
        "# archx: dialect=native, version=1\nfn f(x: int) -> Result[int, str]:\n    return Ok(x?)\nfn main():\n    pass\n",
        "E0404",
        "`?` expects a `Result[T, E]` value",
    );
    // The error type must match exactly; no implicit conversion.
    expect_code(
        "# archx: dialect=native, version=1\nfn f() -> Result[int, int]:\n    let r: Result[int, str] = Err(\"x\")\n    let v = r?\n    return Ok(v)\nfn main():\n    pass\n",
        "E0402",
        "does not match",
    );
    // `Ok` / `Err` need an expected Result type or explicit type arguments.
    expect_code(
        "# archx: dialect=native, version=1\nfn main():\n    let x = Ok(1)\n",
        "E0404",
        "cannot infer the error type of `Ok`",
    );
    expect_code(
        "# archx: dialect=native, version=1\nfn main():\n    let x: Result[int, str] = Ok()\n",
        "E0403",
        "expects exactly 1 argument",
    );
    // Unsupported formatting / equality / dynamic boxing are explicit diagnostics.
    expect_code(
        "# archx: dialect=native, version=1\nfn f() -> Result[int, str]:\n    return Ok(3)\nfn main():\n    print(f())\n",
        "E0402",
        "does not format `Result[int, str]`",
    );
    expect_code(
        "# archx: dialect=native, version=1\nfn main():\n    let a: Result[int, str] = Ok(1)\n    if a == a:\n        pass\n",
        "E0401",
        "not supported for `Result[int, str]`",
    );
    expect_code(
        "# archx: dialect=native, version=1\nfn main():\n    let x: any = Ok[int, str](1)\n",
        "E0402",
        "cannot box `Result[int, str]`",
    );
    // Dialect gates.
    expect_code(
        "# archx: dialect=compat, version=1\ndef f() -> Result[int, str]:\n    return 1\n",
        "E0802",
        "native-only",
    );
    expect_code(
        "# archx: dialect=compat, version=1\nx = 1\ny = x?\n",
        "E0802",
        "native-only",
    );
    // C ABI boundary.
    expect_code(
        "# archx: dialect=native, version=1\n@archx.unsafe(\"lib\")\nextern \"C\" fn f(r: Result[int, int]) -> int\nfn main():\n    pass\n",
        "E0301",
        "not representable across the C ABI",
    );
}

#[test]
fn result_ir_layout_and_no_unwinding() {
    let dir = temp_dir("ir");
    let scalar_src = dir.join("scalar.archx.lang");
    fs::write(
        &scalar_src,
        r#"# archx: dialect=native, version=1
fn f(x: int) -> Result[int, int]:
    if x < 0:
        return Err(0 - x)
    return Ok(x)

fn g(x: int) -> Result[int, int]:
    let v = f(x)?
    return Ok(v + 1)

fn main():
    let r: Result[int, int] = g(2)
"#,
    )
    .unwrap();
    let scalar_ir = emit_ir(&scalar_src);
    assert!(
        scalar_ir.contains("%ArchxResult_R_i_i = type { i1, [1 x i64] }"),
        "missing compact scalar Result layout:\n{scalar_ir}"
    );
    for forbidden in ["landingpad", "invoke ", "personality", "uwtable", "resume "] {
        assert!(
            !scalar_ir.contains(forbidden),
            "Result lowering must not use `{forbidden}`:\n{scalar_ir}"
        );
    }
    assert!(!scalar_ir.contains("%ArchxAny"), "native Result must not use any boxing");
    assert!(
        !scalar_ir.contains("archx_result_drop_R_i_i"),
        "Result[int, int] needs no drop helper"
    );
    let g_chunk = function_chunk(&scalar_ir, "_6_scalar_1_g");
    assert!(
        g_chunk.contains("try.ok.") && g_chunk.contains("try.err."),
        "`?` must lower to normal branches:\n{g_chunk}"
    );
    assert!(
        g_chunk.contains("ret %ArchxResult_R_i_i"),
        "`?` error path must return normally:\n{g_chunk}"
    );
    assert!(
        !g_chunk.contains("@malloc") && !g_chunk.contains("@free"),
        "scalar Result success path must not allocate:\n{g_chunk}"
    );

    let string_src = dir.join("strings.archx.lang");
    fs::write(
        &string_src,
        r#"# archx: dialect=native, version=1
fn f(ok: bool) -> Result[str, str]:
    if ok:
        return Ok("hello-" + "world-long-enough-to-heap-allocate")
    return Err("bad-" + "news-long-enough-to-heap-allocate")

fn main():
    let r: Result[str, str] = f(true)
    match r:
        case Ok(s):
            print(s)
        case Err(e):
            print(e)
"#,
    )
    .unwrap();
    let string_ir = emit_ir(&string_src);
    assert!(
        string_ir.contains("%ArchxResult_R_s_s = type { i1, [2 x i64] }"),
        "missing string Result layout:\n{string_ir}"
    );
    assert!(
        string_ir.contains("@archx_result_drop_R_s_s"),
        "owned Result[str, str] needs a per-type drop helper:\n{string_ir}"
    );
    let drop_chunk = function_chunk(&string_ir, "@archx_result_drop_R_s_s");
    assert!(drop_chunk.contains("nounwind"));
    assert!(drop_chunk.contains("br i1 %tag, label %r.ok, label %r.err"));
    assert!(
        string_ir.contains("@archx_result_clone_R_s_s"),
        "copying an owned Result value needs the clone helper:\n{string_ir}"
    );
    let clone_chunk = function_chunk(&string_ir, "@archx_result_clone_R_s_s");
    assert!(clone_chunk.contains("nounwind"));
    for forbidden in ["landingpad", "invoke ", "personality", "uwtable", "resume "] {
        assert!(
            !string_ir.contains(forbidden),
            "String Result lowering must not use `{forbidden}`"
        );
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn result_region_error_payload_is_promoted() {
    let source = r#"# archx: dialect=native, version=1
fn fail_in_region() -> Result[int, str]:
    with region:
        let msg = "region-payload-" + "allocated-in-the-arena-buffer"
        return Err(msg)

fn main():
    match fail_in_region():
        case Ok(v):
            print("ok", v)
        case Err(e):
            print(e)
"#;
    let (stdout, stderr, status) = build_and_run("region_result", source);
    assert!(status.success(), "stdout={stdout} stderr={stderr}");
    assert_eq!(stderr, "");
    if stdout != "region-payload-allocated-in-the-arena-buffer\n" {
        // Keep the IR in the failure log: the promotion/clone chain is codegen-internal
        // and the garbled bytes alone do not say which copy went wrong.
        let dir = temp_dir("region_result_ir");
        let src = dir.join("region_result.archx.lang");
        fs::write(&src, source).unwrap();
        let ir = emit_ir(&src);
        // Replay matrix: the driver build (-O2) garbles but an -O1 ASan build did not
        // (run 52964539736), so isolate the optimisation level and sanitizer effect.
        let mut asan_report = String::from("(clang unavailable)");
        if let Some(clang) = clang_program() {
            let ll = dir.join("region_result.ll");
            let _ = fs::write(&ll, &ir);
            let mut report = String::new();
            for (label, extra) in [
                ("O0", vec!["-O0"]),
                ("O2", vec!["-O2"]),
                ("O2-fno-inline", vec!["-O2", "-fno-inline"]),
                ("O2-fno-builtin", vec!["-O2", "-fno-builtin"]),
                ("O2-fno-vectorize", vec!["-O2", "-fno-vectorize-loops", "-fno-vectorize-slp", "-fno-slp-vectorize"]),
                ("O1", vec!["-O1"]),
                ("O2-asan", vec!["-O2", "-fsanitize=address", "-fno-omit-frame-pointer"]),
            ] {
                let obj = dir.join(format!("rr_{label}.o"));
                let exe = exe_path(&dir, &format!("rr_{label}"));
                let mut cargs: Vec<String> = extra.iter().map(|s| s.to_string()).collect();
                cargs.extend(["-g".into(), "-Wno-override-module".into(), "-c".into(), ll.to_string_lossy().into_owned(), "-o".into(), obj.to_string_lossy().into_owned()]);
                let compiled = Command::new(&clang).args(&cargs).output();
                let built = match compiled {
                    Ok(o) if o.status.success() => {
                        let mut largs: Vec<String> = extra.iter().map(|s| s.to_string()).collect();
                        largs.extend([obj.to_string_lossy().into_owned(), "-o".into(), exe.to_string_lossy().into_owned()]);
                        Command::new(&clang).args(&largs).output()
                    }
                    Ok(o) => { report.push_str(&format!("{label}: COMPILE FAILED\n{}\n", String::from_utf8_lossy(&o.stderr))); continue; }
                    Err(e) => { report.push_str(&format!("{label}: SPAWN FAILED {e}\n")); continue; }
                };
                match built {
                    Ok(o) if o.status.success() => {
                        let run = Command::new(&exe).env("ASAN_OPTIONS", "detect_leaks=0:halt_on_error=1").output().unwrap();
                        report.push_str(&format!("{label}: exit={:?} stdout={:?} stderr_prefix={:.400}\n", run.status.code(), String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr)));
                    }
                    Ok(o) => report.push_str(&format!("{label}: LINK FAILED\n{}\n", String::from_utf8_lossy(&o.stderr))),
                    Err(e) => report.push_str(&format!("{label}: SPAWN FAILED {e}\n")),
                }
            }
            asan_report = report;
        }
        // Feature bisect: drop one ingredient at a time (region / concat / Result / match).
        let variants: [(&str, &str); 4] = [
            ("V1-noregion", "# archx: dialect=native, version=1\nfn fail_in_region() -> Result[int, str]:\n    let msg = \"region-payload-\" + \"allocated-in-the-arena-buffer\"\n    return Err(msg)\n\nfn main():\n    match fail_in_region():\n        case Ok(v):\n            print(\"ok\", v)\n        case Err(e):\n            print(e)\n"),
            ("V2-noconcat", "# archx: dialect=native, version=1\nfn fail_in_region() -> Result[int, str]:\n    with region:\n        let msg = \"region-payload-allocated-in-the-arena-buffer\"\n        return Err(msg)\n\nfn main():\n    match fail_in_region():\n        case Ok(v):\n            print(\"ok\", v)\n        case Err(e):\n            print(e)\n"),
            ("V3-noresult", "# archx: dialect=native, version=1\nfn fail_in_region() -> str:\n    with region:\n        let msg = \"region-payload-\" + \"allocated-in-the-arena-buffer\"\n        return msg\n\nfn main():\n    print(fail_in_region())\n"),
            ("V4-inregion-print", "# archx: dialect=native, version=1\nfn main():\n    with region:\n        let msg = \"region-payload-\" + \"allocated-in-the-arena-buffer\"\n        print(msg)\n"),
        ];
        let mut bisect_report = String::new();
        for (label, code) in variants {
            let vdir = temp_dir(&format!("rr_{label}"));
            let vsrc = vdir.join(format!("{label}.archx.lang"));
            let _ = fs::write(&vsrc, code);
            let vexe = exe_path(&vdir, &format!("rr_{label}"));
            let built = Command::new(archx()).arg(&vsrc).arg("-o").arg(&vexe).output();
            match built {
                Ok(b) if b.status.success() => {
                    let run = Command::new(&vexe).output().unwrap();
                    bisect_report.push_str(&format!("{label}: stdout={:?} stderr={:.200}\n", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr)));
                }
                Ok(b) => bisect_report.push_str(&format!("{label}: BUILD FAILED {:.300}\n", String::from_utf8_lossy(&b.stderr))),
                Err(e) => bisect_report.push_str(&format!("{label}: SPAWN FAILED {e}\n")),
            }
            let _ = fs::remove_dir_all(&vdir);
        }
        // Optimised-IR dump of the helpers on the fault path (-O1 transform vs the -O0 IR below).
        let mut opt_report = String::new();
        if let Some(clang) = clang_program() {
            let ll = dir.join("region_result.ll");
            let _ = fs::write(&ll, &ir);
            match Command::new(&clang).args(["-O1", "-S", "-emit-llvm", ll.to_string_lossy().as_ref(), "-o", "-"]).output() {
                Ok(o) if o.status.success() => {
                    let text = String::from_utf8_lossy(&o.stdout);
                    for fname in ["archx_str_concat", "archx_str_clone", "archx_result_clone_R_i_s", "archx_region_alloc_slow", "archx_region_alloc_fallback", "fail_in_region"] {
                        if let Some(start) = text.find(&format!("@{fname}(")) {
                            let dstart = text[..start].rfind("define ").unwrap_or(start);
                            let dend = text[start..].find("\n}\n").map(|e| start + e + 3).unwrap_or(text.len());
                            opt_report.push_str(&format!("--- {fname} (O1) ---\n{}\n", &text[dstart..dend]));
                        }
                    }
                }
                Ok(o) => opt_report = format!("O1 IR emit failed: {}", String::from_utf8_lossy(&o.stderr)),
                Err(e) => opt_report = format!("spawn failed: {e}"),
            }
        }
        let _ = fs::remove_dir_all(&dir);
        panic!("stdout garbled: {stdout:?}\n--- BISECT ---\n{bisect_report}\n--- ASAN ---\n{asan_report}\n--- OPTIR ---\n{opt_report}\n--- IR ---\n{ir}");
    }
}

#[test]
fn result_asan_stress_when_available() {
    let Some(clang) = clang_program() else {
        eprintln!("skipping result_asan_stress_when_available: clang not found");
        return;
    };
    let dir = temp_dir("asan");
    if !asan_supported(&dir, &clang) {
        eprintln!("skipping result_asan_stress_when_available: clang lacks an ASan runtime");
        let _ = fs::remove_dir_all(&dir);
        return;
    }
    let src = dir.join("stress.archx.lang");
    fs::write(
        &src,
        r#"# archx: dialect=native, version=1
fn make(ok: bool, i: int) -> Result[str, list[int]]:
    if ok:
        return Ok("value-" + str(i) + "-padding-to-heap-allocate")
    let xs = [i, i + 1, i + 2]
    return Err(xs)

fn step(ok: bool, i: int) -> Result[str, list[int]]:
    let v = make(ok, i)?
    return Ok(v + "!")

fn main():
    let i = 0
    let count = 0
    while i < 200:
        match step(i % 2 == 0, i):
            case Ok(s):
                count = count + len(s)
            case Err(xs):
                count = count + len(xs)
        i = i + 1
    print("done", count)
    with region:
        let r: Result[str, list[int]] = make(false, 7)
        match r:
            case Ok(s):
                print(s)
            case Err(xs):
                print("err-len", len(xs))
"#,
    )
    .unwrap();
    let ir = emit_ir(&src);
    let ll = dir.join("stress.ll");
    fs::write(&ll, &ir).unwrap();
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
        "clang failed to compile Result stress IR:\n{}",
        String::from_utf8_lossy(&compile.stderr)
    );
    let mut link = Command::new(&clang);
    link.arg("-fsanitize=address");
    link.arg(&obj).arg("-o").arg(&exe);
    if !cfg!(windows) {
        link.arg("-lm");
    }
    let linked = link.output().unwrap();
    assert!(
        linked.status.success(),
        "clang failed to link Result stress test:\n{}",
        String::from_utf8_lossy(&linked.stderr)
    );
    let run = Command::new(&exe)
        .env("ASAN_OPTIONS", "detect_leaks=1:halt_on_error=1")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&run.stdout);
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert!(
        run.status.success(),
        "Result stress test failed under ASan:\nstdout: {stdout}\nstderr: {stderr}"
    );
    assert!(stdout.contains("done "), "stdout was: {stdout}");
    assert!(stdout.contains("err-len 3"), "stdout was: {stdout}");
    for bad in ["AddressSanitizer", "LeakSanitizer", "ERROR:"] {
        assert!(
            !stderr.contains(bad),
            "sanitizer reported `{bad}`:\n{stderr}"
        );
    }
    let _ = fs::remove_dir_all(&dir);
}
