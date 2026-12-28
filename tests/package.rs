//! End-to-end tests for AX-043: local package registry, `archx add`, `archx.lock`, vendoring,
//! offline builds, checksum verification, and the dependency-resolution diagnostics.
//!
//! Each test builds a throwaway project + registry under the system temp directory and points the
//! compiler at it with `ARCHX_REGISTRY`, so nothing depends on the user's home directory.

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

fn temp_root(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("archx-pkg-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn write(path: &Path, text: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, text).unwrap();
}

/// Creates `<root>/registry/<name>/<version>/` with a manifest, optional `[dependencies]`, and a
/// source module at `src/<module>.ax.lang` exporting `pub fn answer() -> int = <value>`.
fn publish(
    registry: &Path,
    name: &str,
    version: &str,
    deps: &[(&str, &str)],
    module: &str,
    answer: i32,
) {
    let dir = registry.join(name).join(version);
    let mut manifest = format!("[package]\nname = \"{name}\"\nversion = \"{version}\"\n");
    if !deps.is_empty() {
        manifest.push_str("\n[dependencies]\n");
        for (dep, req) in deps {
            manifest.push_str(&format!("{dep} = \"{req}\"\n"));
        }
    }
    write(&dir.join("archx.toml"), &manifest);
    write(
        &dir.join("src").join(format!("{module}.ax.lang")),
        &format!(
            "# archx: dialect=compat, version=1\npub fn answer() -> int:\n    return {answer}\n"
        ),
    );
}

/// Creates a project with `src/main.ax.lang` importing `module` and printing `answer() * 2`.
fn project(root: &Path, main: &str) {
    write(
        &root.join("archx.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\ntargets = [\"src/main.ax.lang\"]\n",
    );
    write(&root.join("src").join("main.ax.lang"), main);
}

/// Creates a project (with sources) and a local registry in sibling directories.
fn fixture(tag: &str) -> (PathBuf, PathBuf, PathBuf, PathBuf) {
    let root = temp_root(tag);
    let project_dir = root.join("app");
    let registry = root.join("registry");
    fs::create_dir_all(&project_dir).unwrap();
    fs::create_dir_all(&registry).unwrap();
    let main = "# archx: dialect=compat, version=1\nfrom util import answer\nprint(answer() * 2)\n";
    project(&project_dir, main);
    let app = project_dir.clone();
    (root, project_dir, registry, app)
}

fn run_in(dir: &Path, registry: Option<&Path>, args: &[&str]) -> Output {
    let mut cmd = Command::new(archx());
    cmd.current_dir(dir).args(args);
    if let Some(registry) = registry {
        cmd.env("ARCHX_REGISTRY", registry);
    } else {
        cmd.env_remove("ARCHX_REGISTRY");
    }
    cmd.output().unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).replace("\r\n", "\n")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n")
}

// ============================================================================
// `archx add`, lockfile, vendoring, and the offline build path.
// ============================================================================

#[test]
fn add_resolves_highest_compatible_version_and_vendors() {
    let (_root, project_dir, registry, _) = fixture("add-basic");
    publish(&registry, "util", "1.2.0", &[], "util", 10);
    publish(&registry, "util", "1.3.0", &[], "util", 20);
    publish(&registry, "util", "2.0.0", &[], "util", 30);

    let add = run_in(&project_dir, Some(&registry), &["add", "util@^1.2"]);
    assert!(add.status.success(), "add failed: {}", stderr(&add));
    assert!(stdout(&add).contains("added `util` v1.3.0"), "{}", stdout(&add));

    let manifest = fs::read_to_string(project_dir.join("archx.toml")).unwrap();
    assert!(
        manifest.contains("util = \"^1.2\""),
        "manifest missing dependency: {manifest}"
    );
    let lock_path = project_dir.join("archx.lock");
    assert!(lock_path.is_file(), "archx.lock was not written");
    let lock = fs::read_to_string(&lock_path).unwrap();
    assert!(lock.contains("name = \"util\""));
    assert!(lock.contains("version = \"1.3.0\""));
    assert!(lock.contains("source = \"registry\""));
    assert!(lock.contains("checksum = \""));

    let vendored = project_dir.join("vendor").join("util").join("1.3.0");
    assert!(vendored.join("archx.toml").is_file());
    assert!(vendored.join("src").join("util.ax.lang").is_file());
    assert!(!project_dir.join("vendor").join("util").join("1.2.0").exists());

    // `archx add` is idempotent: a second run keeps the same requirement and rewrites the lock
    // byte-for-byte.
    let again = run_in(&project_dir, Some(&registry), &["add", "util@^1.2"]);
    assert!(again.status.success(), "second add failed: {}", stderr(&again));
    assert_eq!(fs::read_to_string(&lock_path).unwrap(), lock);
}

#[test]
fn add_records_transitive_dependencies_and_deterministic_lock() {
    let (_root, project_dir, registry, _) = fixture("transitive");
    publish(&registry, "util", "1.5.0", &[], "util", 5);
    publish(&registry, "fmt", "0.4.2", &[("util", "^1.5")], "fmt", 7);

    let add = run_in(&project_dir, Some(&registry), &["add", "fmt@^0.4"]);
    assert!(add.status.success(), "add failed: {}", stderr(&add));
    let lock = fs::read_to_string(project_dir.join("archx.lock")).unwrap();
    assert!(lock.contains("name = \"fmt\""), "{lock}");
    assert!(lock.contains("name = \"util\""), "{lock}");
    assert!(
        lock.contains("dependencies = [\"util\"]"),
        "transitive edge missing: {lock}"
    );
    let manifest = fs::read_to_string(project_dir.join("archx.toml")).unwrap();
    assert!(manifest.contains("fmt = \"^0.4\""), "{manifest}");
    assert!(
        !manifest.contains("util ="),
        "transitive dependencies must not be added to the root manifest: {manifest}"
    );
    assert!(project_dir.join("vendor/fmt/0.4.2/archx.toml").is_file());
    assert!(project_dir.join("vendor/util/1.5.0/archx.toml").is_file());
}

#[test]
fn build_compiles_vendored_package_offline_and_runs() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }
    let (root, project_dir, registry, _) = fixture("offline");
    publish(&registry, "util", "1.3.0", &[], "util", 21);

    let add = run_in(&project_dir, Some(&registry), &["add", "util@^1.2"]);
    assert!(add.status.success(), "add failed: {}", stderr(&add));

    // Remove the registry entirely: `archx build` must never touch it, and `--offline` must work
    // from `archx.toml` + `archx.lock` + `vendor/` alone.
    fs::remove_dir_all(&registry).unwrap();
    let _ = root;
    let build = run_in(&project_dir, None, &["build", "--offline"]);
    assert!(
        build.status.success(),
        "offline build failed: {}\n{}",
        stderr(&build),
        stdout(&build)
    );
    assert!(
        stdout(&build).contains("built `app` v0.1.0"),
        "{}",
        stdout(&build)
    );
    let bin = project_dir.join("target").join("dev").join(if cfg!(windows) {
        "app.exe"
    } else {
        "app"
    });
    assert!(bin.is_file(), "binary missing at {}", bin.display());
    let run = Command::new(&bin).output().unwrap();
    assert!(run.status.success());
    assert_eq!(stdout(&run).trim(), "42");
}

#[test]
fn build_links_cross_package_imports() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }
    let (_root, project_dir, registry, _) = fixture("cross-package");
    publish(&registry, "util", "1.3.0", &[], "util", 21);
    let fmt_dir = registry.join("fmt").join("0.2.0");
    write(
        &fmt_dir.join("archx.toml"),
        "[package]\nname = \"fmt\"\nversion = \"0.2.0\"\n\n[dependencies]\nutil = \"^1.3\"\n",
    );
    write(
        &fmt_dir.join("src").join("fmt.ax.lang"),
        "# archx: dialect=compat, version=1\nfrom util import answer\npub fn doubled() -> int:\n    return answer() * 2\n",
    );
    write(
        &project_dir.join("src").join("main.ax.lang"),
        "# archx: dialect=compat, version=1\nfrom fmt import doubled\nprint(doubled())\n",
    );

    let add = run_in(&project_dir, Some(&registry), &["add", "fmt@^0.2"]);
    assert!(add.status.success(), "add failed: {}", stderr(&add));
    let build = run_in(&project_dir, None, &["build", "--offline"]);
    assert!(build.status.success(), "build failed: {}", stderr(&build));
    let bin = project_dir.join("target").join("dev").join(if cfg!(windows) {
        "app.exe"
    } else {
        "app"
    });
    let run = Command::new(&bin).output().unwrap();
    assert!(run.status.success());
    assert_eq!(stdout(&run).trim(), "42");
}

#[test]
fn tampered_vendor_tree_fails_checksum_with_e0214() {
    let (_root, project_dir, registry, _) = fixture("tamper");
    publish(&registry, "util", "1.3.0", &[], "util", 21);
    let add = run_in(&project_dir, Some(&registry), &["add", "util@^1.2"]);
    assert!(add.status.success(), "add failed: {}", stderr(&add));

    let vendored_src = project_dir
        .join("vendor")
        .join("util")
        .join("1.3.0")
        .join("src")
        .join("util.ax.lang");
    let mut text = fs::read_to_string(&vendored_src).unwrap();
    text.push_str("\n# tampered\n");
    fs::write(&vendored_src, text).unwrap();

    let build = run_in(&project_dir, None, &["build", "--offline"]);
    assert!(!build.status.success(), "tampered vendor tree must fail");
    let err = stderr(&build);
    assert!(err.contains("E0214"), "expected E0214, got: {err}");
    assert!(err.contains("checksum"), "expected checksum wording: {err}");

    // Deleting the vendored tree is also caught as a checksum/vendor error.
    fs::remove_dir_all(project_dir.join("vendor")).unwrap();
    let build = run_in(&project_dir, None, &["build", "--offline"]);
    assert!(!build.status.success());
    assert!(
        stderr(&build).contains("E0214"),
        "missing vendor tree should be E0214: {}",
        stderr(&build)
    );
}

#[test]
fn stale_or_missing_lockfile_is_e0213() {
    let (_root, project_dir, registry, _) = fixture("stale-lock");
    publish(&registry, "util", "1.3.0", &[], "util", 21);
    publish(&registry, "fmt", "0.2.0", &[], "fmt", 1);

    // Manifest declares a dependency, but no lockfile exists.
    let mut manifest = fs::read_to_string(project_dir.join("archx.toml")).unwrap();
    manifest.push_str("\n[dependencies]\nutil = \"^1.2\"\n");
    fs::write(project_dir.join("archx.toml"), &manifest).unwrap();
    let build = run_in(&project_dir, None, &["build", "--offline"]);
    assert!(!build.status.success());
    let err = stderr(&build);
    assert!(err.contains("E0213"), "expected E0213, got: {err}");
    assert!(err.contains("archx.lock"), "{err}");

    // Now add correctly, then change the requirement so the lock pins a non-matching version.
    let add = run_in(&project_dir, Some(&registry), &["add", "util@^1.2"]);
    assert!(add.status.success(), "add failed: {}", stderr(&add));
    let mut manifest = fs::read_to_string(project_dir.join("archx.toml")).unwrap();
    manifest = manifest.replace("util = \"^1.2\"", "util = \"^1.9\"");
    fs::write(project_dir.join("archx.toml"), &manifest).unwrap();
    let build = run_in(&project_dir, None, &["build", "--offline"]);
    assert!(!build.status.success());
    assert!(
        stderr(&build).contains("E0213"),
        "stale requirement must be E0213: {}",
        stderr(&build)
    );

    // Restore, then add a second dependency to the manifest without re-locking: the old lockfile
    // no longer covers the manifest.
    let add = run_in(&project_dir, Some(&registry), &["add", "util@^1.2"]);
    assert!(add.status.success(), "re-add failed: {}", stderr(&add));
    let mut manifest = fs::read_to_string(project_dir.join("archx.toml")).unwrap();
    manifest.push_str("fmt = \"^0.2\"\n");
    fs::write(project_dir.join("archx.toml"), &manifest).unwrap();
    let build = run_in(&project_dir, None, &["build", "--offline"]);
    assert!(!build.status.success());
    assert!(
        stderr(&build).contains("E0213"),
        "extra manifest dependency must be E0213: {}",
        stderr(&build)
    );
}

// ============================================================================
// Resolution diagnostics: E0209 / E0210 / E0211 / E0212.
// ============================================================================

#[test]
fn missing_package_and_bad_requirement_are_coded() {
    let (_root, project_dir, registry, _) = fixture("errors-basic");

    let missing = run_in(&project_dir, Some(&registry), &["add", "nope@^1.0"]);
    assert!(!missing.status.success());
    assert!(
        stderr(&missing).contains("E0209"),
        "missing package must be E0209: {}",
        stderr(&missing)
    );

    let bad_req = run_in(&project_dir, Some(&registry), &["add", "util@not-a-version"]);
    assert!(!bad_req.status.success());
    assert!(
        stderr(&bad_req).contains("E0210"),
        "invalid requirement must be E0210: {}",
        stderr(&bad_req)
    );

    let bad_name = run_in(&project_dir, Some(&registry), &["add", "bad/name@1.0"]);
    assert!(!bad_name.status.success());
    assert!(
        stderr(&bad_name).contains("E0210"),
        "invalid package name must be E0210: {}",
        stderr(&bad_name)
    );
}

#[test]
fn conflicting_requirements_are_e0211() {
    let (_root, project_dir, registry, _) = fixture("conflict");
    // `a` needs util 1.x, `b` needs util 2.x; both are root dependencies so no single version of
    // util satisfies the graph.
    publish(&registry, "util", "1.0.0", &[], "util", 1);
    publish(&registry, "util", "2.0.0", &[], "util", 2);
    publish(&registry, "a", "1.0.0", &[("util", "^1.0")], "a", 1);
    publish(&registry, "b", "1.0.0", &[("util", "^2.0")], "b", 2);

    let add = run_in(&project_dir, Some(&registry), &["add", "a@^1.0", "b@^1.0"]);
    assert!(!add.status.success(), "conflict must fail");
    let err = stderr(&add);
    assert!(err.contains("E0211"), "expected E0211, got: {err}");
}

#[test]
fn dependency_cycles_are_e0212() {
    let (_root, project_dir, registry, _) = fixture("cycle");
    publish(&registry, "cyc-a", "1.0.0", &[("cyc-b", "^1.0")], "cyc_a", 1);
    publish(&registry, "cyc-b", "1.0.0", &[("cyc-a", "^1.0")], "cyc_b", 2);

    let add = run_in(&project_dir, Some(&registry), &["add", "cyc-a@^1.0"]);
    assert!(!add.status.success(), "cycle must fail");
    let err = stderr(&add);
    assert!(err.contains("E0212"), "expected E0212, got: {err}");
}

#[test]
fn add_reports_missing_manifest_as_e0008() {
    let root = temp_root("no-manifest");
    let out = run_in(&root, None, &["add", "util@^1.0"]);
    assert!(!out.status.success());
    assert!(
        stderr(&out).contains("E0008"),
        "no manifest must be E0008: {}",
        stderr(&out)
    );
}
