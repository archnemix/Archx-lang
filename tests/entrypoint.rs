//! AX-067: the module entry-point model for multi-file programs.
//!
//! Covers the `__name__` value per module, skipping imported modules' `if __name__ ==
//! "__main__":` blocks, root entry selection (script vs explicit `main`), library module naming,
//! object-cache role separation, and `archx run <module>`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn archx() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_archx"))
}

fn has_clang() -> bool {
    if Command::new("clang")
        .arg("--version")
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
    {
        return true;
    }
    if cfg!(windows) {
        return Path::new(r"C:\Program Files\LLVM\bin\clang.exe").is_file();
    }
    false
}

fn temp_project(tag: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "archx-entrypoint-{tag}-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    for (name, body) in files {
        let path = dir.join(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, body).unwrap();
    }
    dir
}

fn exe_path(dir: &Path, stem: &str) -> PathBuf {
    let mut p = dir.join(stem);
    if cfg!(windows) {
        p.set_extension("exe");
    }
    p
}

fn build(archx: &Path, dir: &Path, source: &str, binary: &Path, extra: &[&str]) -> Output {
    let mut cmd = Command::new(archx);
    cmd.current_dir(dir)
        .arg(dir.join(source))
        .arg("-o")
        .arg(binary);
    for flag in extra {
        cmd.arg(flag);
    }
    cmd.output().unwrap()
}

fn run_binary(binary: &Path) -> (Option<i32>, String) {
    let out = Command::new(binary).output().unwrap();
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n"),
    )
}

fn run_capture(archx: &Path, dir: &Path, args: &[&str]) -> Output {
    let mut cmd = Command::new(archx);
    cmd.current_dir(dir).args(args);
    cmd.output().unwrap()
}

fn stdout_text(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n")
}

fn stderr_text(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).replace("\r\n", "\n")
}

#[test]
fn imported_module_skips_main_block_and_root_runs_it() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }
    let dir = temp_project(
        "compat-guard",
        &[
            (
                "util.archx.lang",
                r#"# archx: dialect=compat, version=1
print("util:init:" + __name__)
pub fn helper():
    return 42
pub fn tag():
    return f"{__name__}"
if __name__ == "__main__":
    print("util:main:SKIPPED")
"#,
            ),
            (
                "main.archx.lang",
                r#"# archx: dialect=compat, version=1
from util import helper, tag
print("main:name:" + __name__)
print("tag:" + tag())
if __name__ == "__main__":
    print("main:main:" + str(helper()))
"#,
            ),
        ],
    );
    let bin = exe_path(&dir, "main_bin");
    let built = build(&archx(), &dir, "main.archx.lang", &bin, &[]);
    assert!(
        built.status.success(),
        "compile failed: {}",
        stderr_text(&built)
    );
    let (code, out) = run_binary(&bin);
    assert_eq!(code, Some(0));
    assert_eq!(
        out,
        "util:init:util\nmain:name:__main__\ntag:util\nmain:main:42\n"
    );
    assert!(!out.contains("util:main:SKIPPED"), "imported __main__ ran: {out}");
}

#[test]
fn native_module_import_skips_main_block() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }
    let dir = temp_project(
        "native-guard",
        &[
            (
                "util.archx.lang",
                r#"# archx: dialect=native, version=1
print("nutil:init:" + __name__)
pub fn double(x: int) -> int:
    return x * 2
if __name__ == "__main__":
    print("nutil:main:SKIPPED")
"#,
            ),
            (
                "main.archx.lang",
                r#"# archx: dialect=native, version=1
from util import double
fn main():
    print("nmain:name:" + __name__)
    if __name__ == "__main__":
        print("nmain:main:" + str(double(21)))
"#,
            ),
        ],
    );
    let bin = exe_path(&dir, "nmain_bin");
    let built = build(&archx(), &dir, "main.archx.lang", &bin, &[]);
    assert!(
        built.status.success(),
        "compile failed: {}",
        stderr_text(&built)
    );
    let (code, out) = run_binary(&bin);
    assert_eq!(code, Some(0));
    assert_eq!(
        out,
        "nutil:init:util\nnmain:name:__main__\nnmain:main:42\n"
    );
}

#[test]
fn dependency_user_main_is_an_ordinary_callable_function() {
    // AX-067: a dependency's own `def main():` guarded by `if __name__ == "__main__":` is not
    // its init symbol and its guard is skipped; the function stays importable/callable and runs
    // exactly when the importer calls it.
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }
    let dir = temp_project(
        "dep-user-main",
        &[
            (
                "um.archx.lang",
                r#"# archx: dialect=compat, version=1
pub fn main():
    print("um-user-main")
if __name__ == "__main__":
    main()
"#,
            ),
            (
                "main.archx.lang",
                r#"# archx: dialect=compat, version=1
import um
print(__name__)
um.main()
"#,
            ),
        ],
    );
    let bin = exe_path(&dir, "um_bin");
    let built = build(&archx(), &dir, "main.archx.lang", &bin, &[]);
    assert!(
        built.status.success(),
        "compile failed: {}",
        stderr_text(&built)
    );
    let (code, out) = run_binary(&bin);
    assert_eq!(code, Some(0));
    assert_eq!(out, "__main__\num-user-main\n");
}

#[test]
fn package_module_name_is_dotted_and_archx_run_resolves_it() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }
    let dir = temp_project(
        "package-run",
        &[
            (
                "pkg/util.archx.lang",
                r#"# archx: dialect=compat, version=1
pub fn answer():
    return 7
pub fn module_name():
    return __name__
if __name__ == "__main__":
    print("pkg.util:main:SKIPPED")
"#,
            ),
            (
                "pkg/tools.archx.lang",
                r#"# archx: dialect=compat, version=1
from pkg.util import answer, module_name
print("tools:name:" + __name__)
if __name__ == "__main__":
    print("ans:" + str(answer()))
    print("util:name:" + module_name())
"#,
            ),
        ],
    );
    let out = run_capture(&archx(), &dir, &["run", "pkg.tools"]);
    assert!(
        out.status.success(),
        "archx run pkg.tools failed: {}",
        stderr_text(&out)
    );
    assert_eq!(
        stdout_text(&out),
        "tools:name:__main__\nans:7\nutil:name:pkg.util\n"
    );
}

#[test]
fn archx_run_accepts_a_source_path_and_preserves_dash_run() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }
    let dir = temp_project(
        "run-cli",
        &[(
            "app.archx.lang",
            r#"# archx: dialect=native, version=1
print("run-ok:" + __name__)
"#,
        )],
    );
    let out = run_capture(&archx(), &dir, &["run", "app.archx.lang"]);
    assert!(
        out.status.success(),
        "archx run app.archx.lang failed: {}",
        stderr_text(&out)
    );
    assert_eq!(stdout_text(&out), "run-ok:__main__\n");

    let out = run_capture(&archx(), &dir, &["app.archx.lang", "--run"]);
    assert!(
        out.status.success(),
        "archx app.archx.lang --run failed: {}",
        stderr_text(&out)
    );
    assert_eq!(stdout_text(&out), "run-ok:__main__\n");
}

#[test]
fn archx_run_reports_a_missing_module_cleanly() {
    let dir = temp_project("run-missing", &[]);
    let out = run_capture(&archx(), &dir, &["run", "no_such_module_ax067"]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr_text(&out);
    assert!(err.contains("E0003"), "{err}");
    assert!(err.contains("no_such_module_ax067"), "{err}");
    assert!(err.contains("not found"), "{err}");
}

#[test]
fn object_cache_separates_root_and_dependency_variants_of_one_file() {
    // The same `util.archx.lang` is first the root of a graph (so `__name__ == "__main__"` and
    // it gets the C entry) and then an imported dependency (so `__name__ == "util"` and it gets
    // an init symbol). Their shared `.archx-obj/util/...` cache slot must not collide.
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }
    let dir = temp_project(
        "cache-role",
        &[
            (
                "dep.archx.lang",
                r#"# archx: dialect=compat, version=1
pub fn value():
    return 5
"#,
            ),
            (
                "util.archx.lang",
                r#"# archx: dialect=compat, version=1
from dep import value
print("util:name:" + __name__)
if __name__ == "__main__":
    print("util:main:" + str(value()))
pub fn get():
    return value()
"#,
            ),
            (
                "main.archx.lang",
                r#"# archx: dialect=compat, version=1
from util import get
print("main:name:" + __name__)
print("main:get:" + str(get()))
"#,
            ),
        ],
    );
    let util_bin = exe_path(&dir, "util_bin");
    let built = build(&archx(), &dir, "util.archx.lang", &util_bin, &[]);
    assert!(
        built.status.success(),
        "root compile failed: {}",
        stderr_text(&built)
    );
    let (code, out) = run_binary(&util_bin);
    assert_eq!(code, Some(0));
    assert_eq!(out, "util:name:__main__\nutil:main:5\n");

    let main_bin = exe_path(&dir, "main_bin");
    let built = build(&archx(), &dir, "main.archx.lang", &main_bin, &[]);
    assert!(
        built.status.success(),
        "importer compile failed: {}",
        stderr_text(&built)
    );
    let (code, out) = run_binary(&main_bin);
    assert_eq!(code, Some(0));
    assert_eq!(out, "util:name:util\nmain:name:__main__\nmain:get:5\n");
}

#[test]
fn script_body_and_explicit_main_selection_is_defined() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }
    let dir = temp_project(
        "selection",
        &[
            (
                "explicit.archx.lang",
                r#"# archx: dialect=compat, version=1
def main():
    print("explicit-main")
"#,
            ),
            (
                "both.archx.lang",
                r#"# archx: dialect=compat, version=1
def main():
    print("explicit-main")
print("script-body")
main()
"#,
            ),
            (
                "script_only.archx.lang",
                r#"# archx: dialect=compat, version=1
def main():
    print("explicit-main")
print("script-body")
"#,
            ),
        ],
    );
    for (source, expected) in [
        ("explicit.archx.lang", "explicit-main\n"),
        ("both.archx.lang", "script-body\nexplicit-main\n"),
        ("script_only.archx.lang", "script-body\n"),
    ] {
        // `exe_path` takes a stem: passing the full source name made `-o` target the
        // source itself on Unix (E0005) — Windows passed by accident via `.exe`.
        let bin = exe_path(&dir, source.strip_suffix(".archx.lang").unwrap_or(source));
        let built = build(&archx(), &dir, source, &bin, &[]);
        assert!(
            built.status.success(),
            "{source} compile failed: {}",
            stderr_text(&built)
        );
        let (code, out) = run_binary(&bin);
        assert_eq!(code, Some(0));
        assert_eq!(out, expected, "{source}");
    }
}

#[test]
fn missing_entry_point_points_at_the_entry_rules() {
    let dir = temp_project(
        "missing-main",
        &[(
            "libonly.archx.lang",
            r#"# archx: dialect=compat, version=1
pub fn helper():
    return 1
"#,
        )],
    );
    let out = run_capture(&archx(), &dir, &["libonly.archx.lang", "--emit-ir"]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr_text(&out);
    assert!(err.contains("no `main` function found"), "{err}");
    assert!(err.contains("if __name__"), "hint should name the guard: {err}");
}

#[test]
fn library_root_uses_its_module_name_and_skips_the_main_guard() {
    // A library crate root is not a program entry: `__name__` is `mathlib`, so its
    // `if __name__ == "__main__":` demo block is dead and elided, and the library emits no C
    // main. Non-guard top-level statements remain rejected by the existing E0304 rule.
    let dir = temp_project(
        "lib-name",
        &[
            (
                "mathlib.archx.lang",
                r#"# archx: dialect=native, version=1
pub fn which() -> int:
    if __name__ == "mathlib":
        return 1
    return 0
if __name__ == "__main__":
    print("library-demo-SKIPPED")
"#,
            ),
            (
                "toplevel.archx.lang",
                r#"# archx: dialect=native, version=1
print("toplevel-SKIPPED")
"#,
            ),
        ],
    );
    let out = run_capture(
        &archx(),
        &dir,
        &[
            "mathlib.archx.lang",
            "--crate-type=staticlib",
            "--emit-ir",
        ],
    );
    assert!(
        out.status.success(),
        "library emit-ir failed: {}",
        stderr_text(&out)
    );
    let ir = stdout_text(&out);
    assert!(
        !ir.contains("define i32 @main("),
        "library IR must not define a C main:\n{ir}"
    );
    assert!(
        !ir.contains("library-demo-SKIPPED"),
        "library __main__ guard must be dead:\n{ir}"
    );

    let rejected = run_capture(
        &archx(),
        &dir,
        &[
            "toplevel.archx.lang",
            "--crate-type=staticlib",
            "--emit-ir",
        ],
    );
    assert_eq!(rejected.status.code(), Some(1));
    assert!(
        stderr_text(&rejected).contains("E0304"),
        "{}",
        stderr_text(&rejected)
    );
}

#[test]
fn package_build_skips_imported_main_blocks() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }
    let dir = temp_project(
        "pkg-build",
        &[
            (
                "archx.toml",
                "[package]\nname = \"app\"\nversion = \"0.1.0\"\ntargets = [\"src/main.ax.lang\"]\n",
            ),
            (
                "src/util.ax.lang",
                r#"# archx: dialect=compat, version=1
print("build-util:" + __name__)
pub fn twice(x: int) -> int:
    return x * 2
if __name__ == "__main__":
    print("build-util:main:SKIPPED")
"#,
            ),
            (
                "src/main.ax.lang",
                r#"# archx: dialect=compat, version=1
from util import twice
if __name__ == "__main__":
    print("build-main:" + __name__)
    print(twice(21))
"#,
            ),
        ],
    );
    let out = Command::new(archx())
        .current_dir(&dir)
        .args(["build", "--manifest-path"])
        .arg(&dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "archx build failed: {}",
        stderr_text(&out)
    );
    let bin = exe_path(&dir.join("target").join("dev"), "app");
    let (code, text) = run_binary(&bin);
    assert_eq!(code, Some(0));
    assert_eq!(text, "build-util:util\nbuild-main:__main__\n42\n");
}
