//! AX-046 acceptance tests: target triples, `archx target list`, target-selected runtime IR,
//! target-aware C-ABI lowering, and cross-compilation of all four supported triples.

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
    let dir = std::env::temp_dir().join(format!("archx-target-{tag}-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn emit_ir(src: &Path, args: &[&str]) -> String {
    let out = Command::new(archx())
        .arg(src)
        .arg("--emit-ir")
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "archx --emit-ir failed for {:?}:\n{}",
        args,
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).to_string()
}

#[test]
fn target_list_and_unknown_target_diagnostics() {
    let out = Command::new(archx())
        .args(["target", "list"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    for name in ["x86_64-linux", "aarch64-linux", "x86_64-windows", "arm64-macos"] {
        assert!(text.contains(name), "target list missing `{name}`:\n{text}");
    }
    assert!(text.contains("(host)"), "target list should mark the host:\n{text}");
    assert!(text.contains("sysroot"), "target list should explain sysroot:\n{text}");

    let dir = temp_dir("diag");
    let src = dir.join("t.archx.lang");
    fs::write(&src, "# archx: dialect=native, version=1\nfn main():\n    print(1)\n").unwrap();
    let bad = Command::new(archx())
        .arg(&src)
        .args(["--target=sparc-linux", "--emit-ir"])
        .output()
        .unwrap();
    assert!(!bad.status.success());
    let stderr = String::from_utf8_lossy(&bad.stderr);
    assert!(stderr.contains("E0001") && stderr.contains("unknown target"), "{stderr}");

    let missing = Command::new(archx())
        .arg(&src)
        .arg("--target")
        .output()
        .unwrap();
    assert!(!missing.status.success());
    let stderr = String::from_utf8_lossy(&missing.stderr);
    assert!(stderr.contains("E0002"), "{stderr}");

    let no_sub = Command::new(archx()).arg("target").output().unwrap();
    assert!(!no_sub.status.success());
    assert!(String::from_utf8_lossy(&no_sub.stderr).contains("E0002"));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn target_selects_c_abi_struct_lowering_in_ir() {
    let dir = temp_dir("abi");
    let src = dir.join("abi.archx.lang");
    fs::write(
        &src,
        r#"# archx: dialect=native, version=1
class Point:
    x: int
    y: int
@archx.unsafe("C helper takes Point by value")
extern "C" fn norm(p: Point) -> int
pub fn make(a: int, b: int) -> Point:
    return Point(a, b)
"#,
    )
    .unwrap();

    let linux = emit_ir(&src, &["--target=x86_64-linux", "--crate-type=staticlib"]);
    assert!(linux.contains("declare i32 @norm(i64, i64)"), "{linux}");
    assert!(
        linux.contains("define { i64, i64 } @archx_export_abi_make(i32 %c0, i32 %c1)"),
        "{linux}"
    );

    let linux_arm = emit_ir(&src, &["--target=aarch64-linux", "--crate-type=staticlib"]);
    assert!(linux_arm.contains("declare i32 @norm([2 x i64])"), "{linux_arm}");
    assert!(
        linux_arm.contains("define [2 x i64] @archx_export_abi_make(i32 %c0, i32 %c1)"),
        "{linux_arm}"
    );

    let windows = emit_ir(&src, &["--target=x86_64-windows", "--crate-type=staticlib"]);
    assert!(windows.contains("declare i32 @norm(ptr)"), "{windows}");
    assert!(
        windows.contains(
            "define void @archx_export_abi_make(ptr sret(%ArchxStruct_Point) align 8 %c0, i32 %c1, i32 %c2)"
        ),
        "{windows}"
    );

    let macos = emit_ir(&src, &["--target=arm64-macos", "--crate-type=staticlib"]);
    assert!(macos.contains("declare i32 @norm([2 x i64])"), "{macos}");
    assert!(
        macos.contains("define [2 x i64] @archx_export_abi_make(i32 %c0, i32 %c1)"),
        "{macos}"
    );

    // `dllexport` on cdylib wrappers follows the selected target, not the compiler host.
    let win_dll = emit_ir(&src, &["--target=x86_64-windows", "--crate-type=cdylib"]);
    assert!(win_dll.contains("define dllexport"), "{win_dll}");
    let linux_dll = emit_ir(&src, &["--target=x86_64-linux", "--crate-type=cdylib"]);
    assert!(!linux_dll.contains("define dllexport"), "{linux_dll}");
    let _ = fs::remove_dir_all(&dir);
}

/// Runtime modules are selected by file stem; naming a temp module `std.<name>.archx.lang`
/// makes its lowering take the `module == "std.<name>"` runtime-emission branch.
fn runtime_ir(dir: &Path, module: &str, target: &str) -> String {
    let src = dir.join(format!("{module}.archx.lang"));
    fs::write(
        &src,
        "# archx: dialect=native, version=1\npub fn dummy() -> int:\n    return 0\n",
    )
    .unwrap();
    let ir = emit_ir(&src, &[&format!("--target={target}"), "--crate-type=staticlib"]);
    let _ = fs::remove_file(&src);
    ir
}

#[test]
fn target_selects_platform_runtime_ir() {
    let dir = temp_dir("runtime");

    let fs_win = runtime_ir(&dir, "std.fs", "x86_64-windows");
    assert!(fs_win.contains("declare ptr @_errno()"), "{fs_win}");
    assert!(fs_win.contains("declare ptr @_getcwd(ptr, i32)"), "{fs_win}");
    assert!(!fs_win.contains("@opendir"), "{fs_win}");
    let fs_linux = runtime_ir(&dir, "std.fs", "x86_64-linux");
    assert!(fs_linux.contains("declare ptr @__errno_location()"), "{fs_linux}");
    assert!(fs_linux.contains("declare ptr @getcwd(ptr, i64)"), "{fs_linux}");
    assert!(fs_linux.contains("declare ptr @opendir"), "{fs_linux}");
    let fs_mac = runtime_ir(&dir, "std.fs", "arm64-macos");
    assert!(fs_mac.contains("declare ptr @__error()"), "{fs_mac}");
    assert!(fs_mac.contains("declare ptr @opendir"), "{fs_mac}");

    let io_win = runtime_ir(&dir, "std.io", "x86_64-windows");
    assert!(io_win.contains("declare ptr @__acrt_iob_func(i32)"), "{io_win}");
    assert!(io_win.contains("declare i32 @_setmode(i32, i32)"), "{io_win}");
    let io_linux = runtime_ir(&dir, "std.io", "x86_64-linux");
    assert!(io_linux.contains("@stdin = external global ptr"), "{io_linux}");
    assert!(!io_linux.contains("@__acrt_iob_func"), "{io_linux}");
    // Darwin exports the streams as __stdinp/__stdoutp/__stderrp; plain
    // @stderr/@__stderr are undefined symbols there (CI runs 52895109267,
    // 52897806039 link failures).
    let io_mac = runtime_ir(&dir, "std.io", "arm64-macos");
    assert!(io_mac.contains("@__stdinp = external global ptr"), "{io_mac}");
    assert!(io_mac.contains("@__stdoutp = external global ptr"), "{io_mac}");
    assert!(io_mac.contains("@__stderrp = external global ptr"), "{io_mac}");
    assert!(!io_mac.contains("@stdin = external global ptr"), "{io_mac}");
    assert!(!io_mac.contains("@stderr = external global ptr"), "{io_mac}");

    let sys_win = runtime_ir(&dir, "std.sys", "x86_64-windows");
    assert!(sys_win.contains("declare i32 @_putenv_s"), "{sys_win}");
    assert!(sys_win.contains("c\"windows\""), "{sys_win}");
    let sys_linux = runtime_ir(&dir, "std.sys", "x86_64-linux");
    assert!(sys_linux.contains("declare i32 @setenv"), "{sys_linux}");
    assert!(sys_linux.contains("c\"linux\""), "{sys_linux}");
    let sys_mac = runtime_ir(&dir, "std.sys", "arm64-macos");
    assert!(sys_mac.contains("declare i32 @setenv"), "{sys_mac}");
    assert!(sys_mac.contains("c\"macos\""), "{sys_mac}");

    let time_win = runtime_ir(&dir, "std.time", "x86_64-windows");
    assert!(time_win.contains("QueryPerformanceCounter"), "{time_win}");
    assert!(!time_win.contains("@clock_gettime"), "{time_win}");
    let time_linux = runtime_ir(&dir, "std.time", "x86_64-linux");
    assert!(time_linux.contains("@clock_gettime(i32 1, ptr %ts)"), "{time_linux}");
    assert!(time_linux.contains("@nanosleep"), "{time_linux}");
    let time_mac = runtime_ir(&dir, "std.time", "arm64-macos");
    assert!(time_mac.contains("@clock_gettime(i32 6, ptr %ts)"), "{time_mac}");

    // AX-097: the hardened profile's effective switches are target-aware IR attributes/module
    // flags. clang's C-style flags do not reach textual IR, so this is what proves the profile
    // applies the right mechanism per target.
    let hard_src = dir.join("hard_probe.archx.lang");
    fs::write(
        &hard_src,
        "# archx: dialect=native, version=1\npub fn probe(x: int) -> int:\n    return x + 1\nfn main():\n    print(probe(1))\n",
    )
    .unwrap();
    let linux = emit_ir(&hard_src, &["--target=x86_64-linux", "--profile", "hardened"]);
    assert!(linux.contains("define hidden fastcc"), "{linux}");
    assert!(linux.contains("sspstrong"), "{linux}");
    assert!(linux.contains("\"probe-stack\"=\"inline-asm\""), "{linux}");
    assert!(linux.contains("cf-protection-branch"), "{linux}");
    assert!(linux.contains("fortify-source=2"), "{linux}");
    assert!(linux.contains("pie"), "{linux}");
    let arm = emit_ir(&hard_src, &["--target=aarch64-linux", "--profile", "hardened"]);
    assert!(arm.contains("branch-target-enforcement"), "{arm}");
    assert!(arm.contains("sign-return-address"), "{arm}");
    assert!(!arm.contains("cf-protection-branch"), "{arm}");
    let win = emit_ir(&hard_src, &["--target=x86_64-windows", "--profile", "hardened"]);
    assert!(win.contains("cf-protection-branch"), "{win}");
    assert!(!win.contains("probe-stack"), "{win}");
    assert!(!win.contains("fortify-source=2"), "{win}");
    let mac = emit_ir(&hard_src, &["--target=arm64-macos", "--profile", "hardened"]);
    assert!(mac.contains("sspstrong"), "{mac}");
    assert!(!mac.contains("cf-protection-branch"), "{mac}");
    assert!(!mac.contains("probe-stack"), "{mac}");
    let default_linux = emit_ir(&hard_src, &["--target=x86_64-linux"]);
    assert!(!default_linux.contains("sspstrong"), "{default_linux}");
    assert!(!default_linux.contains("archx.hardened"), "{default_linux}");
    assert!(default_linux.contains("define fastcc"), "{default_linux}");
    let _ = fs::remove_dir_all(&dir);
}

const CROSS_SOURCE: &str = r#"# archx: dialect=native, version=1
from std.sys import platform
from std.fs import cwd
from std.io import stdout
from std.time import monotonic_ns

pub fn probe() -> int:
    let p = platform()
    let d = cwd()
    let t = monotonic_ns()
    let h = stdout()
    return len(p) + len(d) + t + h
"#;

/// Small ar member reader for checking the target object magic inside the cross staticlib.
fn ar_objects(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
    assert!(bytes.starts_with(b"!<arch>\n"));
    let mut pos = 8usize;
    let mut out = Vec::new();
    while pos + 60 <= bytes.len() {
        let header = &bytes[pos..pos + 60];
        let name = String::from_utf8_lossy(&header[0..16]).trim_end().to_string();
        let size: usize = String::from_utf8_lossy(&header[48..58])
            .trim()
            .parse()
            .unwrap_or(0);
        let start = pos + 60;
        if start + size > bytes.len() {
            break;
        }
        // BSD-style long names (`#1/<len>`): the real name precedes the payload and is
        // counted in `size` (Darwin-flavoured archives, e.g. arm64-macos: run 52981235876
        // showed six `#1/12` members and zero parseable `.o` names).
        let (name, data) = if let Some(rest) = name.strip_prefix("#1/") {
            let nlen: usize = rest.trim().parse().unwrap_or(0);
            let name_end = (start + nlen).min(start + size);
            (
                String::from_utf8_lossy(&bytes[start..name_end]).to_string(),
                bytes[name_end..start + size].to_vec(),
            )
        } else {
            (name, bytes[start..start + size].to_vec())
        };
        if name != "/" && name != "/SYM64/" && name != "//" && !name.starts_with("__.SYMDEF") {
            // Darwin-flavoured writers NUL-pad the BSD name area (`probe.o\0\0\0\0\0`).
            let clean = name.trim_end_matches('\0').trim_end_matches('/');
            out.push((clean.to_string(), data));
        }
        pos = start + size;
        if pos % 2 == 1 {
            pos += 1;
        }
    }
    out
}

#[test]
fn cross_staticlib_compiles_for_all_four_targets() {
    let (Some(_clang), Some(_ar)) = (clang_program(), ar_program()) else {
        eprintln!("skipping cross_staticlib_compiles_for_all_four_targets: clang/ar not found");
        return;
    };
    let dir = temp_dir("cross");
    let src = dir.join("probe.archx.lang");
    fs::write(&src, CROSS_SOURCE).unwrap();
    let targets = [
        ("x86_64-linux", "elf", 62u32),
        ("aarch64-linux", "elf", 183u32),
        ("x86_64-windows", "coff", 0x8664u32),
        ("arm64-macos", "macho", 0x0100_000cu32),
    ];
    for (target, format, machine) in targets {
        let out = dir.join(format!("libprobe-{target}.a"));
        let build = Command::new(archx())
            .arg(&src)
            .arg(format!("--target={target}"))
            .args(["--crate-type=staticlib", "-o"])
            .arg(&out)
            .output()
            .unwrap();
        assert!(
            build.status.success(),
            "cross build for {target} failed:\n{}{}",
            String::from_utf8_lossy(&build.stdout),
            String::from_utf8_lossy(&build.stderr)
        );
        let archive = fs::read(&out).unwrap();
        let members = ar_objects(&archive);
        assert!(
            members.iter().any(|(n, _)| n.ends_with(".o")),
            "no object member in archive for {target}; members: {:?}",
            members.iter().map(|(n, d)| (n.clone(), d.len())).collect::<Vec<_>>()
        );
        let root_obj = members
            .iter()
            .find(|(n, _)| n == "probe.o")
            .map(|(_, d)| d)
            .unwrap_or(&members[0].1);
        match format {
            "elf" => {
                assert_eq!(&root_obj[0..4], b"\x7fELF", "expected ELF object for {target}");
                let em = u16::from_le_bytes([root_obj[18], root_obj[19]]) as u32;
                assert_eq!(em, machine, "wrong ELF machine for {target}");
            }
            "coff" => {
                let m = u16::from_le_bytes([root_obj[0], root_obj[1]]) as u32;
                assert_eq!(m, machine, "expected AMD64 COFF object for {target}");
            }
            "macho" => {
                assert_eq!(
                    &root_obj[0..4],
                    &[0xcf, 0xfa, 0xed, 0xfe],
                    "expected 64-bit Mach-O object for {target}"
                );
                let cpu = u32::from_le_bytes([root_obj[4], root_obj[5], root_obj[6], root_obj[7]]);
                assert_eq!(cpu, machine, "expected arm64 Mach-O object for {target}");
            }
            _ => unreachable!(),
        }
    }
    let _ = fs::remove_dir_all(&dir);
}
