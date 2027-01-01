//! Conformance-edge tests for standalone `any`/`all`, `reversed()`, and `list * int`.
//!
//! Each program is compared byte-for-byte against CPython when an interpreter is
//! available and against a pinned transcript otherwise; this covers empty cases,
//! non-mutation, zero/negative repetition, and owned-element cloning beyond the
//! three conformance probes.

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
    Command::new("clang")
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn temp_dir(tag: &str) -> PathBuf {
    let n = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("archx-list-builtins-{tag}-{}-{n}", std::process::id()));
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

fn run_source(tag: &str, source: &str) -> String {
    let dir = temp_dir(tag);
    let src = dir.join(format!("{tag}.archx.lang"));
    let py_src = dir.join(format!("{tag}.py"));
    fs::write(&src, source).unwrap();
    fs::write(&py_src, source).unwrap();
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
    assert!(
        out.status.success(),
        "`{tag}` exited with {:?}: {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );
    let got = String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n");
    if let Ok(py) = Command::new("python3").arg(&py_src).output() {
        assert!(py.status.success(), "CPython failed on `{tag}`");
        let expected = String::from_utf8_lossy(&py.stdout).replace("\r\n", "\n");
        assert_eq!(got, expected, "`{tag}` diverged from CPython");
    }
    let _ = fs::remove_dir_all(&dir);
    got
}

fn run_compat(tag: &str, body: &str) -> String {
    run_source(tag, &format!("# archx: dialect=compat, version=1\n{body}"))
}

#[test]
fn any_all_empty_nested_and_str() {
    if !has_clang() {
        eprintln!("skipping: no clang");
        return;
    }
    let got = run_compat(
        "any_all",
        r#"print(any([]), all([]), any([0, 0]), all([1, 0]))
print(any([0, 2]), all([1, -3]), any([0.0, 1.5]), all([1.0, 0.0]))
print(any(["", "a"]), all(["a", ""]), any([""]), all([""]))
print(any([[], [0]]), all([[1], []]), any([[], []]), all([[1], [2]]))
print(any(""), all(""), any("a"), all("abc"))
"#,
    );
    assert_eq!(
        got,
        "False True False False\n\
         True True True False\n\
         True False False False\n\
         True False False True\n\
         False True True True\n"
    );
}

#[test]
fn reversed_non_mutating_and_list_repeat_edges() {
    if !has_clang() {
        eprintln!("skipping: no clang");
        return;
    }
    let got = run_compat(
        "rev_repeat",
        r#"def neg() -> int:
    return -3

xs = [1, 2, 3]
ys = list(reversed(xs))
print(xs, ys, list(reversed([])), list(reversed(["a", "b"])))
print([0] * 0, [0] * -3, [0] * neg(), [] * 5, [1, 2] * 3, 2 * ["a", "b"])
ss = ["a", "b"]
tt = ss * 2
tt[0] = "z"
print(ss, tt)
"#,
    );
    assert_eq!(
        got,
        "[1, 2, 3] [3, 2, 1] [] ['b', 'a']\n\
         [] [] [] [] [1, 2, 1, 2, 1, 2] ['a', 'b', 'a', 'b']\n\
         ['a', 'b'] ['z', 'b', 'a', 'b']\n"
    );
}

#[test]
fn array_repeat_runtime_negative_count_traps() {
    if !has_clang() {
        eprintln!("skipping: no clang");
        return;
    }
    // The explicit `[value; n]` constructor is checked native array allocation, not
    // Python's `list * int` operator. Keep its negative-count trap distinct from the
    // CPython-compatible empty-list result tested above.
    let dir = temp_dir("neg_repeat");
    let src = dir.join("neg_repeat.archx.lang");
    fs::write(
        &src,
        r"# archx: dialect=native, version=1
def neg() -> int:
    return -3

print([0; neg()])
",
    )
    .unwrap();
    let exe = exe_path(&dir, "neg_repeat");
    let build = Command::new(archx())
        .arg(&src)
        .arg("-o")
        .arg(&exe)
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "archx failed to build neg_repeat:\n{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let out = Command::new(&exe).current_dir(&dir).output().unwrap();
    assert_eq!(out.status.code(), Some(101), "expected native trap");
    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        combined.contains("invalid array/step size"),
        "unexpected output: {combined}"
    );
    let _ = fs::remove_dir_all(&dir);
}
