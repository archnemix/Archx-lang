//! AX-045 acceptance tests: `--crate-type=lib|staticlib|cdylib|bin`, exported symbol maps,
//! `.axlib` archives with interfaces, an Archx static library linked by a C program, and a C
//! static library linked by an Archx program.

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

fn ar_program() -> Option<String> {
    if let Ok(ar) = std::env::var("ARCHX_AR") {
        if !ar.is_empty() {
            return Some(ar);
        }
    }
    for name in ["llvm-ar", "ar"] {
        if Command::new(name).arg("--version").output().is_ok() {
            return Some(name.to_string());
        }
    }
    if cfg!(windows) {
        for name in ["llvm-ar.exe", "ar.exe"] {
            let path = Path::new(r"C:\Program Files\LLVM\bin").join(name);
            if path.is_file() {
                return Some(path.display().to_string());
            }
        }
    }
    None
}

fn temp_dir(tag: &str) -> PathBuf {
    let n = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("archx-lib-{tag}-{}-{n}", std::process::id()));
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

fn run_binary(exe: &Path, args: &[&str]) -> (bool, String, String) {
    let output = Command::new(exe).args(args).output().unwrap();
    (
        output.status.success(),
        String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n"),
        String::from_utf8_lossy(&output.stderr).replace("\r\n", "\n"),
    )
}

fn compile_c(clang: &str, source: &Path, output: &Path, extra: &[&str]) {
    let result = Command::new(clang)
        .arg(source)
        .args(extra)
        .arg("-o")
        .arg(output)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "clang failed to compile `{}`:\n{}",
        source.display(),
        String::from_utf8_lossy(&result.stderr)
    );
}

fn symbol_map_for(output: &Path) -> PathBuf {
    let stem = output.file_stem().unwrap().to_string_lossy();
    output.with_file_name(format!("{stem}.symbols.json"))
}

fn ar_members(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
    assert!(bytes.starts_with(b"!<arch>\n"), "not an ar archive");
    let mut pos = 8usize;
    let mut members = Vec::new();
    let mut longnames: Option<Vec<u8>> = None;
    while pos + 60 <= bytes.len() {
        let header = &bytes[pos..pos + 60];
        let name_field = String::from_utf8_lossy(&header[0..16]).trim_end().to_string();
        let size: usize = String::from_utf8_lossy(&header[48..58])
            .trim()
            .parse()
            .unwrap_or(0);
        let data_start = pos + 60;
        if data_start + size > bytes.len() {
            break;
        }
        let data = &bytes[data_start..data_start + size];
        if name_field == "//" {
            longnames = Some(data.to_vec());
        } else if name_field != "/" && name_field != "/SYM64/" && !name_field.starts_with("__.SYMDEF") {
            // BSD-style long names (`#1/<len>`): name precedes payload, counted in size
            // (macos-15 archives; same gap fixed in tests/targets.rs).
            let name = if let Some(rest) = name_field.strip_prefix("#1/") {
                let nlen: usize = rest.trim().parse().unwrap_or(0);
                let name_end = (data_start + nlen).min(data_start + size);
                let raw = String::from_utf8_lossy(&bytes[data_start..name_end]).to_string();
                members.push((
                    raw.trim_end_matches('\0').trim_end_matches('/').to_string(),
                    bytes[name_end..data_start + size].to_vec(),
                ));
                pos = data_start + size;
                if pos % 2 == 1 {
                    pos += 1;
                }
                continue;
            } else if let Some(rest) = name_field.strip_prefix('/') {
                if let Ok(offset) = rest.parse::<usize>() {
                    let table = longnames.as_ref().expect("long-name table");
                    let tail = &table[offset..];
                    let end = tail
                        .iter()
                        .position(|&b| b == b'/' || b == b'\n')
                        .unwrap_or(tail.len());
                    String::from_utf8_lossy(&tail[..end]).to_string()
                } else {
                    name_field.clone()
                }
            } else {
                name_field.trim_end_matches('/').to_string()
            };
            members.push((name, data.to_vec()));
        }
        pos = data_start + size;
        if pos % 2 == 1 {
            pos += 1;
        }
    }
    members
}

const MATHLIB_SOURCE: &str = r#"# archx: dialect=native, version=1
pub class Point:
    x: int
    y: int

pub fn add(a: int, b: int) -> int:
    return a + b

pub fn make_point(a: int, b: int) -> Point:
    return Point(a * 10, b + 1)

pub fn norm(p: Point) -> int:
    return p.x * p.x + p.y * p.y

pub fn half(x: float) -> float:
    return x / 2.0

pub fn is_zero(x: int) -> bool:
    return x == 0

pub fn greet(name: str) -> str:
    return "hi " + name
"#;

#[test]
fn staticlib_is_linked_by_a_c_program() {
    let (Some(clang), Some(_ar)) = (clang_program(), ar_program()) else {
        eprintln!("skipping staticlib_is_linked_by_a_c_program: clang/ar not found");
        return;
    };
    let dir = temp_dir("staticlib");
    let src = dir.join("mathlib.archx.lang");
    fs::write(&src, MATHLIB_SOURCE).unwrap();
    let out = if cfg!(windows) {
        dir.join("mathlib.lib")
    } else {
        dir.join("libmathlib.a")
    };
    let build = Command::new(archx())
        .arg(&src)
        .args(["--crate-type=staticlib", "-o"])
        .arg(&out)
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "archx staticlib failed:\n{}",
        String::from_utf8_lossy(&build.stderr)
    );
    assert!(out.is_file(), "static library `{}` missing", out.display());

    let map_path = symbol_map_for(&out);
    let map = fs::read_to_string(&map_path).unwrap_or_else(|e| {
        panic!("symbol map `{}` missing: {e}", map_path.display())
    });
    assert!(
        map.contains("\"c_symbol\": \"archx_export_mathlib_add\""),
        "symbol map missing add wrapper:\n{map}"
    );
    assert!(
        map.contains("\"c_symbol\": \"archx_export_mathlib_make_point\""),
        "symbol map missing make_point wrapper:\n{map}"
    );
    assert!(
        map.contains("\"c_symbol\": \"archx_export_mathlib_norm\""),
        "symbol map missing norm wrapper:\n{map}"
    );
    assert!(
        map.contains("\"abi\": \"archx\"") && map.contains("\"name\": \"greet\""),
        "symbol map should mark the `str`-taking function as Archx-only:\n{map}"
    );

    let c_main = dir.join("main.c");
    fs::write(
        &c_main,
        r#"#include <stdio.h>
#include <stdint.h>
#include <stdbool.h>
typedef struct { int64_t x; int64_t y; } Point;
extern int archx_export_mathlib_add(int a, int b);
extern Point archx_export_mathlib_make_point(int a, int b);
extern int archx_export_mathlib_norm(Point p);
extern double archx_export_mathlib_half(double x);
extern bool archx_export_mathlib_is_zero(int x);
int main(void) {
    Point p = archx_export_mathlib_make_point(7, 2);
    printf("%d %d\n", archx_export_mathlib_add(20, 22), archx_export_mathlib_norm(p));
    printf("%lld %lld\n", (long long)p.x, (long long)p.y);
    printf("%.1f %d %d\n", archx_export_mathlib_half(5.0),
           (int)archx_export_mathlib_is_zero(0), (int)archx_export_mathlib_is_zero(1));
    return 0;
}
"#,
    )
    .unwrap();
    let exe = exe_path(&dir, "c_static_user");
    compile_c(&clang, &c_main, &exe, &[out.to_str().unwrap()]);
    let (ok, out_text, err) = run_binary(&exe, &[]);
    assert!(ok, "C program linked against the Archx static lib failed: {err}");
    assert_eq!(out_text, "42 4909\n70 3\n2.5 1 0\n");
    let _ = fs::remove_dir_all(&dir);
}

const CDYLIB_LOADER_C: &str = r#"#include <stdio.h>
#ifdef _WIN32
#include <windows.h>
int main(int argc, char **argv) {
    if (argc < 2) return 4;
    HMODULE h = LoadLibraryA(argv[1]);
    if (!h) { fprintf(stderr, "load failed\n"); return 2; }
    int (*fn)(int, int) = (int (*)(int, int))GetProcAddress(h, "archx_export_cdylib_math_add");
    if (!fn) { fprintf(stderr, "symbol missing\n"); return 3; }
    printf("%d\n", fn(20, 22));
    return 0;
}
#else
#include <dlfcn.h>
int main(int argc, char **argv) {
    if (argc < 2) return 4;
    void *h = dlopen(argv[1], RTLD_NOW);
    if (!h) { fprintf(stderr, "%s\n", dlerror()); return 2; }
    int (*fn)(int, int) = (int (*)(int, int))dlsym(h, "archx_export_cdylib_math_add");
    if (!fn) { fprintf(stderr, "symbol missing\n"); return 3; }
    printf("%d\n", fn(20, 22));
    return 0;
}
#endif
"#;

#[test]
fn cdylib_is_built_and_loadable() {
    let Some(clang) = clang_program() else {
        eprintln!("skipping cdylib_is_built_and_loadable: clang not found");
        return;
    };
    let dir = temp_dir("cdylib");
    let src = dir.join("cdylib_math.archx.lang");
    fs::write(
        &src,
        r#"# archx: dialect=native, version=1
pub fn add(a: int, b: int) -> int:
    return a + b
"#,
    )
    .unwrap();
    let out = if cfg!(windows) {
        dir.join("cdylib_math.dll")
    } else if cfg!(target_os = "macos") {
        dir.join("libcdylib_math.dylib")
    } else {
        dir.join("libcdylib_math.so")
    };
    let build = Command::new(archx())
        .arg(&src)
        .args(["--crate-type=cdylib", "-o"])
        .arg(&out)
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "archx cdylib failed:\n{}",
        String::from_utf8_lossy(&build.stderr)
    );
    assert!(out.is_file(), "shared library `{}` missing", out.display());
    let map = fs::read_to_string(symbol_map_for(&out)).unwrap();
    assert!(
        map.contains("\"crate_type\": \"cdylib\"")
            && map.contains("\"c_symbol\": \"archx_export_cdylib_math_add\""),
        "unexpected symbol map:\n{map}"
    );

    let loader = dir.join("loader.c");
    fs::write(&loader, CDYLIB_LOADER_C).unwrap();
    let exe = exe_path(&dir, "loader");
    let mut extra: Vec<&str> = Vec::new();
    if cfg!(target_os = "linux") {
        extra.push("-ldl");
    }
    compile_c(&clang, &loader, &exe, &extra);
    let (ok, out_text, err) = run_binary(&exe, &[out.to_str().unwrap()]);
    assert!(ok, "could not load/call the Archx cdylib: {err}");
    assert_eq!(out_text, "42\n");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn lib_crate_produces_axlib_archive_with_interfaces() {
    let (Some(_clang), Some(_ar)) = (clang_program(), ar_program()) else {
        eprintln!("skipping lib_crate_produces_axlib_archive_with_interfaces: clang/ar not found");
        return;
    };
    let dir = temp_dir("axlib");
    fs::write(
        dir.join("util.archx.lang"),
        "# archx: dialect=native, version=1\npub fn twice(x: int) -> int:\n    return x * 2\n",
    )
    .unwrap();
    fs::write(
        dir.join("libroot.archx.lang"),
        "# archx: dialect=native, version=1\nfrom util import twice\npub fn quad(x: int) -> int:\n    return twice(twice(x))\n",
    )
    .unwrap();
    let out = dir.join("libroot.axlib");
    let build = Command::new(archx())
        .arg(dir.join("libroot.archx.lang"))
        .args(["--crate-type=lib", "-o"])
        .arg(&out)
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "archx lib failed:\n{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let bytes = fs::read(&out).unwrap();
    let members = ar_members(&bytes);
    let names: Vec<&str> = members.iter().map(|(n, _)| n.as_str()).collect();
    for expected in [
        "util.o",
        "libroot.o",
        "util.axi",
        "libroot.axi",
        "manifest.json",
        "symbols.json",
    ] {
        assert!(names.contains(&expected), "missing member `{expected}` in {names:?}");
    }
    let util_axi = String::from_utf8(members.iter().find(|(n, _)| n == "util.axi").unwrap().1.clone()).unwrap();
    assert!(util_axi.contains("# archx interface v1"));
    assert!(util_axi.contains("# module: util"));
    assert!(util_axi.contains("pub fn twice(x: int) -> int"));
    let root_axi = String::from_utf8(members.iter().find(|(n, _)| n == "libroot.axi").unwrap().1.clone()).unwrap();
    assert!(root_axi.contains("# module: libroot"));
    assert!(root_axi.contains("pub fn quad(x: int) -> int"));
    let manifest = String::from_utf8(members.iter().find(|(n, _)| n == "manifest.json").unwrap().1.clone()).unwrap();
    assert!(manifest.contains("\"archive\": \"axlib\""));
    assert!(manifest.contains("\"module\": \"libroot\""));
    assert!(manifest.contains("\"name\": \"util\""));
    let symbols = String::from_utf8(members.iter().find(|(n, _)| n == "symbols.json").unwrap().1.clone()).unwrap();
    assert!(symbols.contains("\"c_symbol\": \"archx_export_libroot_quad\""), "{symbols}");
    assert!(fs::read_to_string(symbol_map_for(&out)).unwrap().contains("archx_export_libroot_quad"));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn c_staticlib_is_linked_by_an_archx_program() {
    let (Some(clang), Some(ar)) = (clang_program(), ar_program()) else {
        eprintln!("skipping c_staticlib_is_linked_by_an_archx_program: clang/ar not found");
        return;
    };
    let dir = temp_dir("c-to-archx");
    fs::create_dir_all(dir.join("lib")).unwrap();
    let helper_c = dir.join("helper.c");
    fs::write(&helper_c, "int c_add(int a, int b) { return a + b; }\n").unwrap();
    let helper_o = dir.join("helper.o");
    let compile = Command::new(&clang)
        .args(["-O2", "-c"])
        .arg(&helper_c)
        .arg("-o")
        .arg(&helper_o)
        .output()
        .unwrap();
    assert!(compile.status.success(), "{}", String::from_utf8_lossy(&compile.stderr));
    let archive_path = dir.join("lib").join("libhelper.a");
    let mut ar_cmd = Command::new(&ar);
    ar_cmd.current_dir(&dir).arg("rcsD").arg(&archive_path).arg("helper.o");
    let status = ar_cmd.output().unwrap();
    if !status.status.success() {
        let retry = Command::new(&ar)
            .current_dir(&dir)
            .arg("rcs")
            .arg(&archive_path)
            .arg("helper.o")
            .output()
            .unwrap();
        assert!(retry.status.success(), "{}", String::from_utf8_lossy(&retry.stderr));
    }
    if cfg!(windows) {
        // MSVC-target clang searches `<name>.lib` while MinGW searches `lib<name>.a`.
        let _ = fs::copy(&archive_path, dir.join("lib").join("helper.lib"));
    }
    fs::write(
        dir.join("main.archx.lang"),
        r#"# archx: dialect=native, version=1
@archx.unsafe("c_add comes from the linked C static library")
extern "C" fn c_add(a: int, b: int) -> int

fn main():
    print(c_add(20, 22))
"#,
    )
    .unwrap();
    let libs_name = "helper";
    fs::write(
        dir.join("archx.toml"),
        format!(
            "[package]\nname = \"capp\"\ntargets = [\"main.archx.lang\"]\nlibs = [\"{libs_name}\"]\nlib_dirs = [\"lib\"]\n"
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
        "archx build with C static lib failed:\n{}{}",
        String::from_utf8_lossy(&build.stdout),
        String::from_utf8_lossy(&build.stderr)
    );
    let exe = dir.join("target").join("dev").join(if cfg!(windows) { "capp.exe" } else { "capp" });
    let (ok, out, err) = run_binary(&exe, &[]);
    assert!(ok, "linked program failed: {err}");
    assert_eq!(out, "42\n");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn crate_type_diagnostics_and_emit_ir() {
    let dir = temp_dir("cli");
    let src = dir.join("plain.archx.lang");
    fs::write(&src, "# archx: dialect=native, version=1\nfn main():\n    print(1)\n").unwrap();
    let bad = Command::new(archx())
        .arg(&src)
        .arg("--crate-type=bogus")
        .output()
        .unwrap();
    assert!(!bad.status.success());
    let stderr = String::from_utf8_lossy(&bad.stderr);
    assert!(stderr.contains("E0001") && stderr.contains("unknown crate type"), "{stderr}");

    let lto = Command::new(archx())
        .arg(&src)
        .args(["--crate-type=lib", "--lto=thin"])
        .output()
        .unwrap();
    assert!(!lto.status.success());
    let stderr = String::from_utf8_lossy(&lto.stderr);
    assert!(stderr.contains("E0001") && stderr.contains("--lto"), "{stderr}");

    let run = Command::new(archx())
        .arg(&src)
        .args(["--crate-type=staticlib", "--run"])
        .output()
        .unwrap();
    assert!(!run.status.success());
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert!(stderr.contains("E0001") && stderr.contains("--run"), "{stderr}");

    let top = dir.join("top.archx.lang");
    fs::write(&top, "# archx: dialect=native, version=1\nprint(1)\n").unwrap();
    let out = Command::new(archx())
        .arg(&top)
        .args(["--crate-type=lib", "--emit-ir"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("E0304") && stderr.contains("top-level statements"), "{stderr}");

    let has_main = dir.join("hasmain.archx.lang");
    fs::write(
        &has_main,
        "# archx: dialect=native, version=1\nfn main():\n    print(1)\n",
    )
    .unwrap();
    let out = Command::new(archx())
        .arg(&has_main)
        .args(["--crate-type=lib", "--emit-ir"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("E0304") && stderr.contains("cannot define `main`"), "{stderr}");

    let libsrc = dir.join("wraps.archx.lang");
    fs::write(
        &libsrc,
        "# archx: dialect=native, version=1\npub fn add(a: int, b: int) -> int:\n    return a + b\n",
    )
    .unwrap();
    let ir = Command::new(archx())
        .arg(&libsrc)
        .args(["--crate-type=staticlib", "--emit-ir"])
        .output()
        .unwrap();
    assert!(
        ir.status.success(),
        "{}",
        String::from_utf8_lossy(&ir.stderr)
    );
    let text = String::from_utf8_lossy(&ir.stdout);
    assert!(text.contains("define i32 @archx_export_wraps_add(i32 %c0, i32 %c1)"), "{text}");
    assert!(!text.contains("define i32 @main("), "library IR must not define a C main");

    let cdylib_ir = Command::new(archx())
        .arg(&libsrc)
        .args(["--crate-type=cdylib", "--emit-ir"])
        .output()
        .unwrap();
    assert!(cdylib_ir.status.success());
    let cd_text = String::from_utf8_lossy(&cdylib_ir.stdout);
    if cfg!(windows) {
        assert!(cd_text.contains("define dllexport i32 @archx_export_wraps_add"), "{cd_text}");
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn default_artifact_names_follow_the_crate_type() {
    let (Some(_clang), Some(_ar)) = (clang_program(), ar_program()) else {
        eprintln!("skipping default_artifact_names_follow_the_crate_type: clang/ar not found");
        return;
    };
    let dir = temp_dir("defaults");
    let src = dir.join("foolib.archx.lang");
    fs::write(
        &src,
        "# archx: dialect=native, version=1\npub fn forty_two() -> int:\n    return 42\n",
    )
    .unwrap();
    let build = Command::new(archx())
        .arg(&src)
        .args(["--crate-type=lib"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(build.status.success(), "{}", String::from_utf8_lossy(&build.stderr));
    assert!(dir.join("libfoolib.axlib").is_file());
    let build = Command::new(archx())
        .arg(&src)
        .args(["--crate-type=staticlib"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(build.status.success(), "{}", String::from_utf8_lossy(&build.stderr));
    let static_name = if cfg!(windows) { "foolib.lib" } else { "libfoolib.a" };
    assert!(dir.join(static_name).is_file(), "missing default static lib `{static_name}`");
    let _ = fs::remove_dir_all(&dir);
}
