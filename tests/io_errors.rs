//! AX-064 acceptance tests: the shared `IoError` enum, target-specific errno mapping, native
//! `Result[T, IoError]` APIs for every fallible `std.fs` / `std.io` operation, `?` composition
//! across the two modules, compatibility of the legacy sentinel API, and per-target runtime IR.

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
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
    let dir = std::env::temp_dir().join(format!("archx-ioerr-{tag}-{}-{n}", std::process::id()));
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

fn build_in(dir: &Path, tag: &str, source: &str) -> Option<PathBuf> {
    if clang_program().is_none() {
        eprintln!("skipping runtime I/O error test `{tag}`: clang not found");
        return None;
    }
    let src = dir.join(format!("{tag}.archx.lang"));
    fs::write(&src, source).unwrap();
    let exe = exe_path(dir, tag);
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
    Some(exe)
}

fn run_program(
    tag: &str,
    source: &str,
) -> Option<(String, String, std::process::ExitStatus)> {
    let dir = temp_dir(tag);
    let Some(exe) = build_in(&dir, tag, source) else {
        let _ = fs::remove_dir_all(&dir);
        return None;
    };
    let output = Command::new(&exe).current_dir(&dir).output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n");
    let stderr = String::from_utf8_lossy(&output.stderr).replace("\r\n", "\n");
    let status = output.status;
    let _ = fs::remove_dir_all(&dir);
    Some((stdout, stderr, status))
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
fn missing_file_returns_err_not_found_instead_of_aborting() {
    let source = r#"# archx: dialect=native, version=1
from std.fs import IoError, try_read_text, try_exists, try_remove, errno, strerror, last_error

fn read_checked(path: str) -> Result[str, IoError]:
    let body = try_read_text(path)?
    return Ok(body)

fn main():
    match read_checked("definitely_missing_ax064.txt"):
        case Ok(s):
            print("unexpected-ok", s)
        case Err(IoError.NotFound):
            print("missing: recovered")
        case Err(IoError.PermissionDenied):
            print("permission")
        case Err(_):
            print("other")
    match try_read_text("definitely_missing_ax064.txt"):
        case Ok(s):
            print("unexpected-direct", s)
        case Err(IoError.NotFound):
            print("direct: notfound")
        case Err(_):
            print("direct: other")
    match try_exists("definitely_missing_ax064.txt"):
        case Ok(flag):
            print("exists", flag)
        case Err(_):
            print("exists err")
    match try_remove("definitely_missing_ax064.txt"):
        case Ok(_):
            print("removed?")
        case Err(IoError.NotFound):
            print("remove: notfound")
        case Err(_):
            print("remove: other")
    print("errno-nonzero", errno() != 0)
    print("strerror-nonempty", len(strerror(errno())) > 0)
    match last_error():
        case IoError.NotFound:
            print("last: notfound")
        case _:
            print("last: other")
"#;
    let Some((stdout, stderr, status)) = run_program("missing", source) else {
        return;
    };
    assert!(status.success(), "program failed; stdout={stdout} stderr={stderr}");
    assert_eq!(stderr, "");
    assert_eq!(
        stdout,
        "missing: recovered\ndirect: notfound\nexists false\nremove: notfound\n\
         errno-nonzero true\nstrerror-nonempty true\nlast: notfound\n"
    );
    assert!(!stdout.contains("panic"));
}

#[test]
fn io_error_mapping_covers_portable_categories_and_raw_fallback() {
    let source = r#"# archx: dialect=native, version=1
from std.fs import IoError, error_from_errno, last_error

fn label(e: IoError) -> str:
    match e:
        case IoError.NotFound:
            return "NotFound"
        case IoError.PermissionDenied:
            return "PermissionDenied"
        case IoError.AlreadyExists:
            return "AlreadyExists"
        case IoError.InvalidInput:
            return "InvalidInput"
        case IoError.InvalidHandle:
            return "InvalidHandle"
        case IoError.NotADirectory:
            return "NotADirectory"
        case IoError.IsADirectory:
            return "IsADirectory"
        case IoError.DirectoryNotEmpty:
            return "DirectoryNotEmpty"
        case IoError.ReadOnlyFilesystem:
            return "ReadOnlyFilesystem"
        case IoError.NoSpace:
            return "NoSpace"
        case IoError.FileTooLarge:
            return "FileTooLarge"
        case IoError.TooManyOpenFiles:
            return "TooManyOpenFiles"
        case IoError.FilenameTooLong:
            return "FilenameTooLong"
        case IoError.BrokenPipe:
            return "BrokenPipe"
        case IoError.Interrupted:
            return "Interrupted"
        case IoError.WouldBlock:
            return "WouldBlock"
        case IoError.TimedOut:
            return "TimedOut"
        case IoError.Unsupported:
            return "Unsupported"
        case IoError.OutOfMemory:
            return "OutOfMemory"
        case IoError.Busy:
            return "Busy"
        case IoError.CrossesDevices:
            return "CrossesDevices"
        case IoError.Other(code):
            return "Other(" + str(code) + ")"

fn main():
    let codes = [1, 2, 4, 9, 12, 13, 16, 17, 18, 20, 21, 22, 23, 24, 27, 28, 30, 32, 5, 99999]
    for code in codes:
        print(code, label(error_from_errno(code)))
"#;
    let Some((stdout, stderr, status)) = run_program("mapping", source) else {
        return;
    };
    assert!(status.success(), "stdout={stdout} stderr={stderr}");
    assert_eq!(stderr, "");
    assert_eq!(
        stdout,
        "1 PermissionDenied\n\
         2 NotFound\n\
         4 Interrupted\n\
         9 InvalidHandle\n\
         12 OutOfMemory\n\
         13 PermissionDenied\n\
         16 Busy\n\
         17 AlreadyExists\n\
         18 CrossesDevices\n\
         20 NotADirectory\n\
         21 IsADirectory\n\
         22 InvalidInput\n\
         23 TooManyOpenFiles\n\
         24 TooManyOpenFiles\n\
         27 FileTooLarge\n\
         28 NoSpace\n\
         30 ReadOnlyFilesystem\n\
         32 BrokenPipe\n\
         5 Other(5)\n\
         99999 Other(99999)\n"
    );
}

#[test]
fn whole_file_handle_and_directory_io_return_results() {
    let long_path = "a".repeat(4200);
    let source = format!(
        r#"# archx: dialect=native, version=1
from std.fs import IoError, try_read_text, try_write_text, try_append_text, try_remove, try_exists, try_open_read, try_open_write, try_close, try_write, try_read, try_flush, try_cwd, try_list_dir, error_from_errno

fn read_all_chunks(path: str) -> Result[int, IoError]:
    let h = try_open_read(path)?
    let total = 0
    let more = true
    while more:
        let chunk = try_read(h, 4)?
        if len(chunk) == 0:
            more = false
        else:
            total = total + len(chunk)
    let closed = try_close(h)?
    if not closed:
        return Err(IoError.Other(99))
    return Ok(total)

fn write_through_handle(path: str, text: str) -> Result[int, IoError]:
    let h = try_open_write(path)?
    let n = try_write(h, text)?
    let flushed = try_flush(h)?
    let closed = try_close(h)?
    if not flushed or not closed:
        return Err(IoError.Other(98))
    return Ok(n)

fn main():
    match try_write_text("result.txt", "hello world"):
        case Ok(n):
            print("write", n)
        case Err(_):
            print("write err")
    match try_append_text("result.txt", "!"):
        case Ok(n):
            print("append", n)
        case Err(_):
            print("append err")
    match try_read_text("result.txt"):
        case Ok(body):
            print("text", body)
        case Err(_):
            print("read err")
    match try_exists("result.txt"):
        case Ok(flag):
            print("exists", flag)
        case Err(_):
            print("exists err")
    match read_all_chunks("result.txt"):
        case Ok(n):
            print("chunks", n)
        case Err(_):
            print("chunks err")
    match write_through_handle("handle.txt", "abcdef"):
        case Ok(n):
            print("handle-write", n)
        case Err(_):
            print("handle-write err")
    match read_all_chunks("handle.txt"):
        case Ok(n):
            print("handle-read", n)
        case Err(_):
            print("handle-read err")
    match write_through_handle("handle.txt", "xy"):
        case Ok(n):
            print("handle-truncate", n)
        case Err(_):
            print("handle-truncate err")
    match read_all_chunks("handle.txt"):
        case Ok(n):
            print("handle-read2", n)
        case Err(_):
            print("handle-read2 err")
    match try_write_text("missing_dir_ax064/file.txt", "x"):
        case Ok(_):
            print("bad-write?")
        case Err(IoError.NotFound):
            print("missing-parent: notfound")
        case Err(_):
            print("missing-parent: other")
    match try_read_text("{long_path}"):
        case Ok(_):
            print("long?")
        case Err(IoError.FilenameTooLong):
            print("long: name-toolong")
        case Err(_):
            print("long: other")
    match try_cwd():
        case Ok(d):
            print("cwd", len(d) > 0)
        case Err(_):
            print("cwd err")
    match try_list_dir("."):
        case Ok(names):
            print("list-ok")
        case Err(_):
            print("list-err")
    match try_remove("result.txt"):
        case Ok(flag):
            print("remove", flag)
        case Err(_):
            print("remove err")
    match try_exists("result.txt"):
        case Ok(flag):
            print("exists-after", flag)
        case Err(_):
            print("exists-after err")
    match try_remove("result.txt"):
        case Ok(_):
            print("remove-again?")
        case Err(IoError.NotFound):
            print("remove-again: notfound")
        case Err(_):
            print("remove-again: other")
"#
    );
    let Some((stdout, stderr, status)) = run_program("wholefile", &source) else {
        return;
    };
    assert!(status.success(), "program failed; stdout={stdout} stderr={stderr}");
    assert_eq!(stderr, "");
    assert_eq!(
        stdout,
        "write 11\nappend 1\ntext hello world!\nexists true\nchunks 12\n\
         handle-write 6\nhandle-read 6\nhandle-truncate 2\nhandle-read2 2\n\
         missing-parent: notfound\nlong: name-toolong\ncwd true\nlist-ok\n\
         remove true\nexists-after false\nremove-again: notfound\n"
    );
}

#[test]
fn invalid_handle_and_invalid_input_return_typed_errors() {
    let source = r#"# archx: dialect=native, version=1
from std.fs import IoError, try_open_read, try_close, try_write, try_read, try_flush, try_write_text, try_remove

fn main():
    match try_write(0, "x"):
        case Err(IoError.InvalidHandle):
            print("write-invalid")
        case _:
            print("write-other")
    match try_read(0, 4):
        case Err(IoError.InvalidHandle):
            print("read-invalid")
        case _:
            print("read-other")
    match try_flush(0):
        case Err(IoError.InvalidHandle):
            print("flush-invalid")
        case _:
            print("flush-other")
    match try_close(0):
        case Err(IoError.InvalidHandle):
            print("close-invalid")
        case _:
            print("close-other")
    match try_write_text("neg.txt", "abc"):
        case Ok(_):
            let h = try_open_read("neg.txt")
            match h:
                case Ok(handle):
                    match try_read(handle, -1):
                        case Err(IoError.InvalidInput):
                            print("read-negative")
                        case _:
                            print("read-negative-other")
                    match try_read(handle, 0):
                        case Ok(s):
                            print("read-zero", len(s))
                        case Err(_):
                            print("read-zero-err")
                    match try_read(handle, 10):
                        case Ok(s):
                            print("read-body", s)
                        case Err(_):
                            print("read-body-err")
                    match try_read(handle, 10):
                        case Ok(s):
                            print("read-eof", len(s))
                        case Err(_):
                            print("read-eof-err")
                    try_close(handle)
                case Err(_):
                    print("reopen-err")
            try_remove("neg.txt")
        case Err(_):
            print("write-err")
"#;
    let Some((stdout, stderr, status)) = run_program("invalid", source) else {
        return;
    };
    assert!(status.success(), "program failed; stdout={stdout} stderr={stderr}");
    assert_eq!(stderr, "");
    assert_eq!(
        stdout,
        "write-invalid\nread-invalid\nflush-invalid\nclose-invalid\n\
         read-negative\nread-zero 0\nread-body abc\nread-eof 0\n"
    );
}

#[test]
fn io_stream_results_distinguish_eof_errors_and_wrap_errno() {
    let source = r#"# archx: dialect=native, version=1
from std.io import stdout, stdin, try_write, try_writeln, try_flush, try_set_buffer, try_read, try_read_all, try_read_line, try_read_line_from, errno, strerror, error_from_errno, last_error
from std.fs import IoError

fn emit() -> Result[int, IoError]:
    let h = stdout()
    let a = try_write(h, "out-a\n")?
    let c = try_writeln(h, "out-b")?
    let d = try_flush(h)?
    if not d:
        return Err(IoError.Other(97))
    return Ok(a + c)

fn main():
    let buffered = try_set_buffer(stdout(), 1024)
    match buffered:
        case Ok(flag):
            print("buffer-ok", flag)
        case Err(_):
            print("buffer-err")
    match emit():
        case Ok(n):
            print("bytes", n)
        case Err(_):
            print("emit-err")
    match try_read_line():
        case Ok(line):
            print("line1", line)
        case Err(_):
            print("line1-err")
    match try_read_line_from(stdin()):
        case Ok(line):
            print("line2", line)
        case Err(_):
            print("line2-err")
    match try_read_all(stdin()):
        case Ok(rest):
            print("rest", rest)
        case Err(_):
            print("rest-err")
    match try_read_all(stdin()):
        case Ok(rest):
            print("eof-all", len(rest))
        case Err(_):
            print("eof-all-err")
    match try_read_line():
        case Ok(line):
            print("eof-line", len(line))
        case Err(_):
            print("eof-line-err")
    match try_write(0, "x"):
        case Err(IoError.InvalidHandle):
            print("stream-write-invalid")
        case _:
            print("stream-write-other")
    match try_writeln(0, "x"):
        case Err(IoError.InvalidHandle):
            print("stream-writeln-invalid")
        case _:
            print("stream-writeln-other")
    match try_flush(0):
        case Err(IoError.InvalidHandle):
            print("stream-flush-invalid")
        case _:
            print("stream-flush-other")
    match try_read(0, 4):
        case Err(IoError.InvalidHandle):
            print("stream-read-invalid")
        case _:
            print("stream-read-other")
    match try_read(stdin(), -1):
        case Err(IoError.InvalidInput):
            print("stream-read-negative")
        case _:
            print("stream-read-negative-other")
    match try_read(stdin(), 0):
        case Ok(s):
            print("stream-read-zero", len(s))
        case Err(_):
            print("stream-read-zero-err")
    match try_read_all(0):
        case Err(IoError.InvalidHandle):
            print("stream-readall-invalid")
        case _:
            print("stream-readall-other")
    match try_read_line_from(0):
        case Err(IoError.InvalidHandle):
            print("stream-readline-invalid")
        case _:
            print("stream-readline-other")
    match try_set_buffer(0, 16):
        case Err(IoError.InvalidHandle):
            print("stream-buffer-invalid-handle")
        case _:
            print("stream-buffer-invalid-handle-other")
    match try_set_buffer(stdout(), 0):
        case Err(IoError.InvalidInput):
            print("stream-buffer-invalid-size")
        case _:
            print("stream-buffer-invalid-size-other")
    match error_from_errno(13):
        case IoError.PermissionDenied:
            print("stream-map-perm")
        case _:
            print("stream-map-other")
    print("stream-strerror", len(strerror(2)) > 0)
"#;
    let dir = temp_dir("streams");
    let Some(exe) = build_in(&dir, "streams", source) else {
        let _ = fs::remove_dir_all(&dir);
        return;
    };
    let mut child = Command::new(&exe)
        .current_dir(&dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"alpha\r\nbeta\nrest")
        .unwrap();
    let out = child.wait_with_output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n");
    let stderr = String::from_utf8_lossy(&out.stderr).replace("\r\n", "\n");
    let _ = fs::remove_dir_all(&dir);
    assert!(out.status.success(), "stdout={stdout} stderr={stderr}");
    assert_eq!(stderr, "");
    assert_eq!(
        stdout,
        "buffer-ok true\nout-a\nout-b\nbytes 12\nline1 alpha\nline2 beta\nrest rest\n\
         eof-all 0\neof-line 0\nstream-write-invalid\nstream-writeln-invalid\n\
         stream-flush-invalid\nstream-read-invalid\nstream-read-negative\n\
         stream-read-zero 0\nstream-readall-invalid\nstream-readline-invalid\n\
         stream-buffer-invalid-handle\nstream-buffer-invalid-size\n\
         stream-map-perm\nstream-strerror true\n"
    );
}

#[test]
fn compat_dialect_sentinel_apis_are_unchanged() {
    let source = r#"# archx: dialect=compat, version=1
from std.fs import read_text, write_text, exists, remove, errno

def main():
    p = "compat_sentinel.txt"
    print(write_text(p, "ok"))
    print(read_text(p))
    print(len(read_text("definitely_missing_compat_ax064.txt")))
    print(errno() != 0)
    remove(p)

main()
"#;
    let Some((stdout, stderr, status)) = run_program("compat", source) else {
        return;
    };
    assert!(status.success(), "stdout={stdout} stderr={stderr}");
    assert_eq!(stderr, "");
    assert_eq!(stdout, "True\nok\n0\nTrue\n");
}

#[test]
fn result_ir_layout_and_target_errno_mappings() {
    let dir = temp_dir("ir");
    let src = dir.join("main.archx.lang");
    fs::write(
        &src,
        r#"# archx: dialect=native, version=1
from std.fs import IoError, try_read_text

fn load(path: str) -> Result[str, IoError]:
    let body = try_read_text(path)?
    return Ok(body)

fn main():
    match load("x"):
        case Ok(s):
            print(s)
        case Err(IoError.NotFound):
            print("missing")
        case Err(IoError.PermissionDenied):
            print("denied")
        case Err(_):
            print("other")
"#,
    )
    .unwrap();
    let host_ir = emit_ir(&src, &[]);
    assert!(
        host_ir.contains("%ArchxEnum_IoError = type { i64, [1 x i64] }"),
        "missing IoError enum layout:\n{host_ir}"
    );
    assert!(
        host_ir.contains("%ArchxResult_R_s_U7_IoError = type { i1, [2 x i64] }"),
        "missing str/IoError Result layout:\n{host_ir}"
    );
    for forbidden in ["landingpad", "invoke ", "personality", "uwtable", "resume "] {
        assert!(
            !host_ir.contains(forbidden),
            "Result-returning I/O must not use `{forbidden}`:\n{host_ir}"
        );
    }

    // Per-target runtime selection: errno accessor, portable kind tags, nametoolong constant,
    // and ferror plumbing in both the std.fs and std.io runtime objects.
    let fs_win = runtime_ir(&dir, "std.fs", "x86_64-windows");
    assert!(fs_win.contains("declare ptr @_errno()"), "{fs_win}");
    assert!(fs_win.contains("i64 2, label %kind_1"), "{fs_win}");
    assert!(fs_win.contains("i64 13, label %kind_2"), "{fs_win}");
    assert!(fs_win.contains("i64 17, label %kind_3"), "{fs_win}");
    assert!(fs_win.contains("i64 38, label %kind_13"), "{fs_win}");
    assert!(fs_win.contains("i64 140, label %kind_16"), "{fs_win}");
    assert!(fs_win.contains("i64 138, label %kind_17"), "{fs_win}");
    assert!(fs_win.contains("@__archx_fs_errno_set(i32 38)"), "{fs_win}");
    assert!(fs_win.contains("@__archx_fs_error_kind("), "{fs_win}");
    assert!(fs_win.contains("@__archx_fs_ferror("), "{fs_win}");
    assert!(fs_win.contains("declare i32 @ferror(ptr)"), "{fs_win}");

    let fs_linux = runtime_ir(&dir, "std.fs", "x86_64-linux");
    assert!(fs_linux.contains("declare ptr @__errno_location()"), "{fs_linux}");
    assert!(fs_linux.contains("@__archx_fs_error_kind("), "{fs_linux}");
    assert!(fs_linux.contains("@__archx_fs_ferror("), "{fs_linux}");
    assert!(fs_linux.contains("i64 2, label %kind_1"), "{fs_linux}");
    assert!(fs_linux.contains("i64 36, label %kind_13"), "{fs_linux}");
    assert!(fs_linux.contains("i64 11, label %kind_16"), "{fs_linux}");
    assert!(fs_linux.contains("i64 110, label %kind_17"), "{fs_linux}");
    assert!(fs_linux.contains("@__archx_fs_errno_set(i32 36)"), "{fs_linux}");

    let fs_linux_arm = runtime_ir(&dir, "std.fs", "aarch64-linux");
    assert!(
        fs_linux_arm.contains("declare ptr @__errno_location()"),
        "{fs_linux_arm}"
    );
    assert!(fs_linux_arm.contains("i64 36, label %kind_13"), "{fs_linux_arm}");
    assert!(fs_linux_arm.contains("i64 110, label %kind_17"), "{fs_linux_arm}");

    let fs_mac = runtime_ir(&dir, "std.fs", "arm64-macos");
    assert!(fs_mac.contains("declare ptr @__error()"), "{fs_mac}");
    assert!(fs_mac.contains("i64 2, label %kind_1"), "{fs_mac}");
    assert!(fs_mac.contains("i64 63, label %kind_13"), "{fs_mac}");
    assert!(fs_mac.contains("i64 35, label %kind_16"), "{fs_mac}");
    assert!(fs_mac.contains("i64 60, label %kind_17"), "{fs_mac}");
    assert!(fs_mac.contains("i64 102, label %kind_18"), "{fs_mac}");
    assert!(fs_mac.contains("@__archx_fs_errno_set(i32 63)"), "{fs_mac}");

    let io_win = runtime_ir(&dir, "std.io", "x86_64-windows");
    assert!(io_win.contains("declare ptr @_errno()"), "{io_win}");
    assert!(io_win.contains("declare i32 @ferror(ptr)"), "{io_win}");
    assert!(io_win.contains("@__archx_io_ferror("), "{io_win}");
    assert!(io_win.contains("@__archx_io_errno_clear("), "{io_win}");

    let io_linux = runtime_ir(&dir, "std.io", "x86_64-linux");
    assert!(io_linux.contains("declare ptr @__errno_location()"), "{io_linux}");
    assert!(io_linux.contains("@__archx_io_ferror("), "{io_linux}");

    let io_mac = runtime_ir(&dir, "std.io", "arm64-macos");
    assert!(io_mac.contains("declare ptr @__error()"), "{io_mac}");
    assert!(io_mac.contains("@__archx_io_ferror("), "{io_mac}");

    let _ = fs::remove_dir_all(&dir);
}
