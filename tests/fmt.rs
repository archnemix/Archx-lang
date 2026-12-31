//! AX-102: end-to-end integration tests for `archx fmt` — fixtures, `--check`, stdin, directory
//! discovery, dialect/Python preservation, and whole-repo idempotence over a temporary copy.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

fn archx() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_archx"))
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn fixture_dir() -> PathBuf {
    repo_root().join("tests").join("fmt").join("fixtures")
}

fn fixture(name: &str) -> String {
    // Normalize checkout line endings (Windows can materialize text files as CRLF). The fixture
    // inputs are authored with LF line endings, and formatter output outside triple strings is LF.
    fs::read_to_string(fixture_dir().join(name))
        .unwrap_or_else(|e| panic!("read fixture {name}: {e}"))
        .replace("\r\n", "\n")
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("archx-fmt-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn path_string(path: &Path) -> String {
    path.to_string_lossy().to_string()
}

fn run_fmt(args: &[String]) -> Output {
    Command::new(archx())
        .arg("fmt")
        .args(args)
        .output()
        .expect("run archx fmt")
}

fn run_fmt_stdin(args: &[String], input: &str) -> Output {
    let mut child = Command::new(archx())
        .arg("fmt")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn archx fmt");
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn stdout_text(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n")
}

fn stderr_text(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).replace("\r\n", "\n")
}

fn assert_ok(output: &Output, what: &str) {
    assert!(
        output.status.success(),
        "{what} failed (status {:?})\nstdout:\n{}\nstderr:\n{}",
        output.status.code(),
        stdout_text(output),
        stderr_text(output)
    );
}

fn find_python() -> Option<String> {
    for candidate in ["python3", "python"] {
        if Command::new(candidate)
            .arg("--version")
            .output()
            .map(|out| out.status.success())
            .unwrap_or(false)
        {
            return Some(candidate.to_string());
        }
    }
    None
}

fn is_archx_source_name(name: &str) -> bool {
    [".archx.lang", ".archx.lg", ".ax.lang", ".ax.lg"]
        .iter()
        .any(|ext| name.len() > ext.len() && name.ends_with(ext))
}

fn collect_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("read_dir {}: {e}", dir.display()))
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .collect();
    entries.sort();
    for entry in entries {
        let meta = fs::symlink_metadata(&entry).unwrap();
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_dir() {
            let name = entry.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if !matches!(name, ".git" | "target" | ".archx-obj") {
                collect_files(&entry, out);
            }
        } else if meta.is_file() {
            out.push(entry);
        }
    }
}

#[test]
fn fixtures_format_to_expected_and_are_idempotent() {
    let dir = temp_dir("fixtures");
    let cases = [
        ("native_input.in", "native_expected.txt", "case.archx.lang"),
        ("compat_input.in", "compat_expected.txt", "case.py"),
        ("compat_plain_input.in", "compat_plain_expected.txt", "plain.py"),
        ("marker_input.in", "marker_expected.txt", "marker.py"),
    ];
    for (input, expected, name) in cases {
        let path = dir.join(name);
        let expected_text = fixture(expected);
        fs::write(&path, fixture(input)).unwrap();
        let path_arg = path_string(&path);

        let out = run_fmt(std::slice::from_ref(&path_arg));
        assert_ok(&out, "format fixture");
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            expected_text,
            "formatted {name} differs from expected"
        );
        let once = fs::read(&path).unwrap();

        let out = run_fmt(std::slice::from_ref(&path_arg));
        assert_ok(&out, "second format fixture");
        assert_eq!(fs::read(&path).unwrap(), once, "fmt is not idempotent on {name}");

        let out = run_fmt(&["--check".to_string(), path_arg.clone()]);
        assert_ok(&out, "check canonical fixture");
        assert_eq!(stdout_text(&out), "");

        let out = run_fmt(&["--stdout".to_string(), path_arg.clone()]);
        assert_ok(&out, "stdout fixture");
        assert_eq!(stdout_text(&out), expected_text);
        assert_eq!(fs::read(&path).unwrap(), once, "--stdout must not modify the file");
    }

    // `-o/--output` writes one input to another path without touching the input.
    let src = dir.join("plain.py");
    let dst = dir.join("out.py");
    let before = fs::read(&src).unwrap();
    let out = run_fmt(&["-o".to_string(), path_string(&dst), path_string(&src)]);
    assert_ok(&out, "format with --output");
    assert_eq!(fs::read(&dst).unwrap(), before);
}

#[test]
fn check_mode_detects_drift_without_mutating() {
    let dir = temp_dir("check");
    let path = dir.join("messy.archx.lang");
    let source = fixture("native_input.in");
    fs::write(&path, &source).unwrap();
    let path_arg = path_string(&path);

    let out = run_fmt(&["--check".to_string(), path_arg.clone()]);
    assert_eq!(out.status.code(), Some(1), "drift must exit 1");
    let text = stdout_text(&out);
    assert!(text.contains("would reformat:"), "missing report:\n{text}");
    assert!(text.contains("messy.archx.lang"), "missing path:\n{text}");
    assert_eq!(fs::read_to_string(&path).unwrap(), source, "--check must not mutate");

    let out = run_fmt(std::slice::from_ref(&path_arg));
    assert_ok(&out, "format after check");
    assert_eq!(fs::read_to_string(&path).unwrap(), fixture("native_expected.txt"));

    let out = run_fmt(&["--check".to_string(), path_arg]);
    assert_ok(&out, "check after format");
    assert_eq!(stdout_text(&out), "");
}

#[test]
fn stdin_stdout_and_check_stdin() {
    let messy = fixture("compat_plain_input.in");
    let expected = fixture("compat_plain_expected.txt");
    let out = run_fmt_stdin(&["-".to_string()], &messy);
    assert_ok(&out, "format stdin");
    assert_eq!(stdout_text(&out), expected);

    let out = run_fmt_stdin(&["--check".to_string(), "-".to_string()], &messy);
    assert_eq!(out.status.code(), Some(1));
    assert!(stdout_text(&out).contains("would reformat: <stdin>"));

    let out = run_fmt_stdin(&["--check".to_string(), "-".to_string()], &expected);
    assert_ok(&out, "check stdin canonical");
    assert_eq!(stdout_text(&out), "");
}

#[test]
fn syntax_errors_fail_without_mutating_and_honor_json() {
    let dir = temp_dir("errors");
    let path = dir.join("broken.archx.lang");
    let broken = "# archx: dialect=compat, version=1\ndef broken(:\n    pass\n";
    fs::write(&path, broken).unwrap();
    let path_arg = path_string(&path);

    let out = run_fmt(std::slice::from_ref(&path_arg));
    assert!(!out.status.success(), "syntax error must fail");
    assert!(stderr_text(&out).contains("error["), "stderr:\n{}", stderr_text(&out));
    assert_eq!(fs::read_to_string(&path).unwrap(), broken, "file mutated on error");

    let out = run_fmt(&[
        "--message-format=json".to_string(),
        "--check".to_string(),
        path_arg.clone(),
    ]);
    assert!(!out.status.success());
    let err = stderr_text(&out);
    assert!(err.trim_start().starts_with('{'), "not JSON: {err}");
    assert!(err.contains("\"severity\":\"error\""), "{err}");
    assert_eq!(fs::read_to_string(&path).unwrap(), broken);

    let bad_marker = "# archx: dialect=bogus, version=1\nx=1\n";
    fs::write(&path, bad_marker).unwrap();
    let out = run_fmt(&[path_arg]);
    assert!(!out.status.success());
    assert!(stderr_text(&out).contains("E0101"), "{}", stderr_text(&out));
    assert_eq!(fs::read_to_string(&path).unwrap(), bad_marker);
}

#[test]
fn dialect_directive_tokens_and_cpython_validity() {
    let dir = temp_dir("compat-python");
    let cases = [
        ("compat_input.in", "compat_expected.txt", "compat.py"),
        ("marker_input.in", "marker_expected.txt", "marker.py"),
        ("compat_plain_input.in", "compat_plain_expected.txt", "plain.py"),
    ];
    let mut py_files: Vec<PathBuf> = Vec::new();
    for (input, expected, name) in cases {
        let path = dir.join(name);
        fs::write(&path, fixture(input)).unwrap();
        let out = run_fmt(&[path_string(&path)]);
        assert_ok(&out, "format compat fixture");
        let formatted = fs::read_to_string(&path).unwrap();
        assert_eq!(formatted, fixture(expected));
        py_files.push(path);
    }

    // Dialect-preserving surface: compat spellings/quotes/f-string debug text stamped unchanged.
    let compat = fixture("compat_expected.txt");
    assert_eq!(compat.lines().next(), Some("# archx: dialect=compat, version=1"));
    assert!(compat.contains("class Accumulator:"));
    assert!(compat.contains("def compute("));
    assert!(!compat.contains("\nfunc "));
    assert!(compat.contains("text = 'single quoted # hash'"));
    assert!(compat.contains("f'{acc.total=}'"));
    assert!(compat.contains("big = 123456789012345678901234567890"));

    let native = fixture("native_expected.txt");
    assert_eq!(native.lines().next(), Some("# archx: dialect=native, version=1"));
    assert!(native.contains("fn add(a: int, b: int) -> int:"));
    assert!(native.contains("let value = maybe()?"));
    assert!(native.contains("Result[int, str]"));
    assert!(!native.contains("def add("));
    assert!(fixture("marker_expected.txt").starts_with("#archx:version=1,dialect=compat\n"));

    let Some(python) = find_python() else {
        eprintln!("skipping py_compile: no python/python3 on PATH");
        return;
    };
    let out = Command::new(&python)
        .arg("-m")
        .arg("py_compile")
        .args(&py_files)
        .output()
        .expect("run python -m py_compile");
    assert!(
        out.status.success(),
        "formatted compat files are not valid CPython:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn directory_discovery_recursive_check_and_skips() {
    let dir = temp_dir("dirs");
    let nested = dir.join("sub");
    fs::create_dir_all(&nested).unwrap();
    fs::create_dir_all(dir.join("target")).unwrap();

    let archx_file = nested.join("b.archx.lang");
    fs::write(&archx_file, "# archx: dialect=native, version=1\nlet x=1\n").unwrap();
    let py_probe = nested.join("pyprobe.py");
    fs::write(&py_probe, "# archx: dialect=compat, version=1\nx=1\n").unwrap();
    let plain_py = dir.join("plain.py");
    fs::write(&plain_py, "x=1\n").unwrap();
    let ignored = dir.join("target").join("ignored.archx.lang");
    fs::write(&ignored, "not even valid (\n").unwrap();

    let out = run_fmt(&["--check".to_string(), path_string(&dir)]);
    assert_eq!(out.status.code(), Some(1));
    let text = stdout_text(&out);
    assert!(text.contains("b.archx.lang"), "{text}");
    assert!(text.contains("pyprobe.py"), "{text}");
    assert!(!text.contains("plain.py"), "{text}");
    assert!(!text.contains("ignored.archx.lang"), "{text}");
    assert_eq!(
        fs::read_to_string(&archx_file).unwrap(),
        "# archx: dialect=native, version=1\nlet x=1\n"
    );
    assert_eq!(
        fs::read_to_string(&py_probe).unwrap(),
        "# archx: dialect=compat, version=1\nx=1\n"
    );

    let out = run_fmt(&[path_string(&dir)]);
    assert_ok(&out, "format directory");
    assert_eq!(
        fs::read_to_string(&archx_file).unwrap(),
        "# archx: dialect=native, version=1\nlet x = 1\n"
    );
    assert_eq!(
        fs::read_to_string(&py_probe).unwrap(),
        "# archx: dialect=compat, version=1\nx = 1\n"
    );
    assert_eq!(fs::read_to_string(&plain_py).unwrap(), "x=1\n");
    assert_eq!(fs::read_to_string(&ignored).unwrap(), "not even valid (\n");

    let out = run_fmt(&["--check".to_string(), path_string(&dir)]);
    assert_ok(&out, "check formatted directory");
    assert_eq!(stdout_text(&out), "");
}

#[test]
fn help_and_version_docs_are_consistent() {
    let out = Command::new(archx()).arg("--help").output().unwrap();
    assert_ok(&out, "--help");
    let help = stdout_text(&out);
    assert!(help.contains("fmt [--check]"), "{help}");
    assert!(help.contains("4-space canonical style"), "{help}");

    let out = Command::new(archx()).arg("fmt").arg("--help").output().unwrap();
    assert_ok(&out, "fmt --help");
    let fmt_help = stdout_text(&out);
    for needle in ["usage: archx fmt", "--check", "--stdout", "--dialect", "--output"] {
        assert!(fmt_help.contains(needle), "missing {needle:?}:\n{fmt_help}");
    }

    let out = Command::new(archx()).arg("--version").output().unwrap();
    assert_ok(&out, "--version");
    assert_eq!(
        stdout_text(&out).trim(),
        format!("archx {}", env!("CARGO_PKG_VERSION"))
    );

    let out = run_fmt(&["--nonsense".to_string()]);
    assert!(!out.status.success());
    assert!(stderr_text(&out).contains("unknown option"), "{}", stderr_text(&out));

    let dir = temp_dir("conflicts");
    let file = dir.join("x.archx.lang");
    fs::write(&file, "# archx: dialect=native, version=1\n").unwrap();
    let out = run_fmt(&[
        "--check".to_string(),
        "--stdout".to_string(),
        path_string(&file),
    ]);
    assert!(!out.status.success());
    assert!(stderr_text(&out).contains("cannot be combined"));
    let out = run_fmt(&[
        "--stdout".to_string(),
        "--output".to_string(),
        path_string(&dir.join("out.archx.lang")),
        path_string(&file),
    ]);
    assert!(!out.status.success());
    assert!(stderr_text(&out).contains("cannot be combined"));
}

#[test]
fn whole_repo_corpus_is_idempotent_and_check_clean() {
    let root = repo_root();
    let mut corpus: Vec<PathBuf> = Vec::new();
    for sub in ["examples", "stdlib", "benchmarks", "tests/conformance"] {
        collect_files(&root.join(sub), &mut corpus);
    }
    corpus.retain(|path| {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if is_archx_source_name(name) {
            return true;
        }
        if path.extension().is_some_and(|ext| ext == "py") {
            if path.starts_with(root.join("tests").join("conformance")) {
                return true;
            }
            // Python reference files under examples/benchmarks are legal compat input too.
            return path.starts_with(root.join("examples")) || path.starts_with(root.join("benchmarks"));
        }
        false
    });
    assert!(corpus.len() > 150, "unexpected corpus size {}", corpus.len());

    let work = temp_dir("whole-repo");
    let mut original: BTreeMap<PathBuf, Vec<u8>> = BTreeMap::new();
    let mut copied: Vec<PathBuf> = Vec::new();
    let mut explicit_py: Vec<PathBuf> = Vec::new();
    for src in &corpus {
        let rel = src.strip_prefix(&root).unwrap().to_path_buf();
        let dst = work.join(&rel);
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        let bytes = fs::read(src).unwrap();
        fs::write(&dst, &bytes).unwrap();
        let text = String::from_utf8(bytes.clone()).unwrap();
        if dst.extension().is_some_and(|ext| ext == "py")
            && !text.lines().next().unwrap_or("").trim_start().starts_with("# archx:")
        {
            explicit_py.push(dst.clone());
        }
        original.insert(rel, bytes);
        copied.push(dst);
    }
    assert!(!explicit_py.is_empty(), "expected no-directive Python reference files");

    let run_pass = || {
        let mut args = vec![path_string(&work)];
        args.extend(explicit_py.iter().map(|p| path_string(p)));
        let out = run_fmt(&args);
        assert_ok(&out, "format whole-repo copy");
    };

    run_pass();
    let mut first: BTreeMap<PathBuf, Vec<u8>> = BTreeMap::new();
    for dst in &copied {
        let rel = dst.strip_prefix(&work).unwrap().to_path_buf();
        let bytes = fs::read(dst).unwrap();
        let original_bytes = original.get(&rel).unwrap();
        // On a CRLF checkout the formatter canonically normalizes code line endings to LF; the
        // byte-equality check is meaningful for LF-clean checkouts (as CI runs on Linux).
        if !original_bytes.windows(2).any(|pair| pair == b"\r\n") {
            assert_eq!(
                bytes, *original_bytes,
                "checked-in corpus file `{}` is not in canonical form",
                rel.display()
            );
        }
        first.insert(rel, bytes);
    }

    run_pass();
    let mut second: BTreeMap<PathBuf, Vec<u8>> = BTreeMap::new();
    for dst in &copied {
        let rel = dst.strip_prefix(&work).unwrap().to_path_buf();
        second.insert(rel, fs::read(dst).unwrap());
    }
    assert_eq!(first, second, "fmt(fmt(x)) != fmt(x) on the whole-repo corpus");

    let mut check_args = vec!["--check".to_string(), path_string(&work)];
    check_args.extend(explicit_py.iter().map(|p| path_string(p)));
    let out = run_fmt(&check_args);
    assert_ok(&out, "check whole-repo copy");
    assert_eq!(stdout_text(&out), "");
}

#[test]
fn compat_repo_corpus_stays_valid_cpython() {
    let Some(python) = find_python() else {
        eprintln!("skipping py_compile: no python/python3 on PATH");
        return;
    };
    let root = repo_root();
    let mut corpus: Vec<PathBuf> = Vec::new();
    for sub in ["examples", "stdlib", "benchmarks", "tests/conformance"] {
        collect_files(&root.join(sub), &mut corpus);
    }
    let mut compat_sources: Vec<String> = Vec::new();
    for path in corpus {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let is_source = is_archx_source_name(name)
            || (path.extension().is_some_and(|ext| ext == "py")
                && path.starts_with(root.join("tests").join("conformance")))
            || (path.extension().is_some_and(|ext| ext == "py")
                && (path.starts_with(root.join("examples"))
                    || path.starts_with(root.join("benchmarks"))));
        if !is_source {
            continue;
        }
        let Ok(source) = fs::read_to_string(&path) else {
            continue;
        };
        let first = source.lines().next().unwrap_or("");
        let compat = first.contains("dialect=compat")
            || (path.extension().is_some_and(|ext| ext == "py")
                && !first.trim_start().starts_with("# archx:"));
        if compat {
            compat_sources.push(source);
        }
    }
    assert!(compat_sources.len() > 100, "unexpected compat corpus size {}", compat_sources.len());

    let dir = temp_dir("compat-corpus");
    let mut files: Vec<PathBuf> = Vec::new();
    for (index, source) in compat_sources.iter().enumerate() {
        let path = dir.join(format!("compat_{index:04}.py"));
        fs::write(&path, source).unwrap();
        files.push(path);
    }
    let out = run_fmt(&files.iter().map(|p| path_string(p)).collect::<Vec<_>>());
    assert_ok(&out, "format compat corpus copy");

    // Verify with `python -m py_compile` in bounded batches (Windows command-line limit).
    for chunk in files.chunks(32) {
        let out = Command::new(&python)
            .arg("-m")
            .arg("py_compile")
            .args(chunk)
            .output()
            .expect("run python -m py_compile");
        assert!(
            out.status.success(),
            "formatted compat corpus is not valid CPython:\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}
