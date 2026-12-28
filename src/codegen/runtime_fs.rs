//! AX-038 (`std.fs`): the file-I/O runtime behind `stdlib/fs.archx.lang`.
//!
//! This file owns the part of `std.fs` that cannot be expressed in Archx source — the language
//! has no raw-pointer type — namely the C `FILE*` handles and the libc calls that move bytes
//! (`fopen`/`fread`/`fwrite`/`fclose`/`remove`), plus the directory and path queries that read
//! process state (`getcwd`, `list_dir`). Everything is exposed to the stdlib wrappers as
//! `int` / `bool` / `str` / `list[str]`; the pointer work stays here, in compiler-emitted IR.
//!
//! ## Error model (AX-064)
//!
//! Two layers share the host's thread-local **errno cell**: the legacy sentinel API
//! (`false`/`-1`/`0`/`""` plus `fs.errno()`/`fs.strerror(code)`) and the native
//! `try_* -> Result[T, IoError]` API. `fs.error_from_errno(code)` maps a raw errno through the
//! target-specific kind mapper emitted by `runtime_errno.rs` into the public `IoError` enum,
//! preserving unrecognised numbers in `IoError.Other(code)`. Every fallible intrinsic refreshes
//! errno (clears before the libc call, stores `EIO` when a failure leaves it zero), so both
//! layers observe the same reason without changing the sentinel surface. The definitions appear
//! only in the module that *is* `std.fs` (the emitter gates on `self.module == "std.fs"`),
//! exactly like the `std.sys` runtime. The root program reaches them through the extern `pub fn`
//! declarations the graph driver seeds; no startup handshake is needed (unlike `std.sys`, there
//! is no `argc`/`argv` to capture), so `std.fs` has no `uses_*` flag or init call in the root's
//! `main`.

use super::*;

impl Codegen {
    /// Emits the `__archx_fs_*` intrinsics that back `stdlib/fs.archx.lang`: the libc declares,
    /// the errno cell, and every definition (path materialisation, handle open/read/write/close,
    /// whole-file read/write, exists/remove, getcwd, and directory listing). Destructuring
    /// `ArchxStr` here keeps the packed-string layout in the compiler instead of re-deriving it
    /// in source — the same reason `std.sys` owns `str_parts`.
    pub(super) fn emit_fs_runtime(&self, out: &mut String) {
        // The libc declares only the fs runtime needs. `llvm.memcpy`, `malloc`, `free` and
        // `archx_oom_fail` are already emitted for any module that uses `str`/`list` (std.fs
        // forces those flags in runtime_py.rs), so only the fs-specific externs are declared here.
        out.push_str("declare ptr @fopen(ptr nocapture, ptr nocapture) nounwind\n");
        out.push_str("declare i64 @strlen(ptr nocapture) nounwind readonly\n");
        out.push_str("declare i64 @fread(ptr nocapture, i64, i64, ptr) nounwind\n");
        out.push_str("declare i64 @fwrite(ptr nocapture, i64, i64, ptr) nounwind\n");
        out.push_str("declare i32 @fclose(ptr) nounwind\n");
        out.push_str("declare i32 @fseek(ptr, i64, i32) nounwind\n");
        out.push_str("declare i64 @ftell(ptr) nounwind\n");
        out.push_str("declare i32 @fflush(ptr) nounwind\n");
        out.push_str("declare i32 @ferror(ptr) nounwind\n");
        out.push_str("declare i32 @remove(ptr nocapture) nounwind\n");
        out.push_str("declare ptr @strerror(i32) nounwind\n");

        // AX-064: errno helpers live in runtime_errno.rs and are shared with `std.io`. The
        // target-specific error-kind mapper is emitted only here; `std.io` calls the public
        // `std.fs.error_from_errno` wrapper rather than duplicating the table.
        self.emit_errno_decl(out);

        // getcwd: POSIX `getcwd(buf, size)`; Windows `_getcwd`. The buffer is a fixed 4 KiB
        // stack slot, matching the longest path the wrapper will materialise.
        if self.target.is_windows() {
            out.push_str("declare ptr @_getcwd(ptr, i32) nounwind\n");
        } else {
            out.push_str("declare ptr @getcwd(ptr, i64) nounwind\n");
        }

        // Directory listing: POSIX `opendir`/`readdir`/`closedir` with a `struct dirent` whose
        // `d_name` offset is platform-specific; Windows has no dirent, so `list_dir` is a precise
        // stub there (see `__archx_fs_list_dir`). The `d_name` byte offset differs between Linux
        // (19: d_ino, d_off, d_reclen, d_type precede it) and macOS (21: the inode is 64-bit and
        // the seek offset is 32-bit, so the layout shifts by two bytes).
        if self.target.is_windows() {
            // No dirent declares; the listing intrinsic is a stub below.
        } else {
            out.push_str("declare ptr @opendir(ptr nocapture) nounwind\n");
            out.push_str("declare ptr @readdir(ptr) nounwind\n");
            out.push_str("declare i32 @closedir(ptr) nounwind\n");
        }

        // The errno cell helpers (`read`/`clear`/`set`/`ensure`) plus the portable error-kind
        // mapper. Reading errno is a load through the thread-local pointer; clearing it before an
        // operation gives a clean baseline, and `ensure` stores EIO only when a failing libc call
        // left errno at zero.
        self.emit_errno_helpers(out, "fs");
        self.emit_error_kind(out, "fs");

        // Destructure a packed ArchxStr into (data ptr, len). Identical contract to the std.sys
        // version: the pointer escapes into the immediately-following libc call, so it must
        // outlive this frame — the short-string copy goes to a tiny heap scratch block, never a
        // stack `alloca` (which the optimiser is entitled to discard once the pointer escapes,
        // the bug that made `std.sys.getenv` read as empty at -O1+).
        out.push_str(
            r#"define private fastcc { ptr, i64 } @__archx_fs_str_parts(%ArchxStr %s, ptr %scratch) {
entry:
  %w0 = extractvalue %ArchxStr %s, 0
  %w1 = extractvalue %ArchxStr %s, 1
  %len = and i64 %w0, 4294967295
  %short = icmp ule i64 %len, 12
  br i1 %short, label %mat_s, label %mat_l
mat_s:
  store i64 %w0, ptr %scratch, align 8
  %t8 = getelementptr inbounds i8, ptr %scratch, i64 8
  store i64 %w1, ptr %t8, align 8
  %data4 = getelementptr inbounds i8, ptr %scratch, i64 4
  br label %done
mat_l:
  %raw = and i64 %w1, -4
  %lp = inttoptr i64 %raw to ptr
  br label %done
done:
  %data = phi ptr [ %data4, %mat_s ], [ %lp, %mat_l ]
  %r0 = insertvalue { ptr, i64 } undef, ptr %data, 0
  %r1 = insertvalue { ptr, i64 } %r0, i64 %len, 1
  ret { ptr, i64 } %r1
}

"#,
        );

        // Materialise an ArchxStr as a NUL-terminated C string in a fresh heap block. The result
        // is the buffer (or null when the path exceeds the cap); the caller passes it to one libc
        // call and then frees it. A path longer than the cap is rejected (the operation fails and
        // errno is set to ENAMETOOLONG) rather than risk a truncated or non-terminated lookup.
        // The block is `nl + 1` bytes so the trailing NUL fits.
        out.push_str(&format!(
            r#"define private fastcc ptr @__archx_fs_cstr(%ArchxStr %s) {{
entry:
  %sp = alloca [16 x i8], align 8
  %parts = call fastcc {{ ptr, i64 }} @__archx_fs_str_parts(%ArchxStr %s, ptr %sp)
  %np = extractvalue {{ ptr, i64 }} %parts, 0
  %nl = extractvalue {{ ptr, i64 }} %parts, 1
  %fits = icmp ult i64 %nl, 4096
  br i1 %fits, label %copy, label %bad
copy:
  %cap = add nuw nsw i64 %nl, 1 ; archx.proof kind=range value=%cap site=runtime detail=nl < 4096 branch dominates cap = nl + 1; fits i64
  %buf = call noalias ptr @malloc(i64 %cap)
  call void @llvm.memcpy.p0.p0.i64(ptr %buf, ptr %np, i64 %nl, i1 false)
  %nul = getelementptr inbounds i8, ptr %buf, i64 %nl
  store i8 0, ptr %nul, align 1
  ret ptr %buf
bad:
  call fastcc void @__archx_fs_errno_set(i32 {too_long})
  ret ptr null
}}

"#,
            too_long = self.errno_nametoolong()
        ));

        // errno surface.
        out.push_str(
            r#"define fastcc i64 @__archx_fs_errno() {
entry:
  %v = call fastcc i32 @__archx_fs_errno_read()
  %w = sext i32 %v to i64
  ret i64 %w
}

define fastcc %ArchxStr @__archx_fs_strerror(i64 %code) {
entry:
  %c32 = trunc i64 %code to i32
  %p = call ptr @strerror(i32 %c32)
  %isnull = icmp eq ptr %p, null
  br i1 %isnull, label %empty, label %have
have:
  %len = call i64 @strlen(ptr %p)
  %s = call fastcc %ArchxStr @archx_str_from_slice(ptr %p, i64 %len, ptr null)
  ret %ArchxStr %s
empty:
  ret %ArchxStr zeroinitializer
}

"#,
        );

        // ---- handle operations -------------------------------------------------------
        self.emit_fs_open(out);
        self.emit_fs_read_write(out);

        // ---- whole-file helpers ------------------------------------------------------
        self.emit_fs_read_all(out);
        self.emit_fs_write_all(out);

        // ---- existence / removal -----------------------------------------------------
        self.emit_fs_exists_remove(out);

        // ---- cwd + directory listing -------------------------------------------------
        self.emit_fs_getcwd(out);
        self.emit_fs_list_dir(out);
    }

    /// `__archx_fs_open(path, mode) -> int`: the `FILE*` as an opaque int (0 = failed, errno set).
    /// Mode is a tiny enum the wrapper maps: 0=read, 1=write (truncate), 2=append, 3=read+write.
    fn emit_fs_open(&self, out: &mut String) {
        // The libc mode strings, selected by the mode tag. Binary mode ("b") is used uniformly so
        // the bytes are identical on every OS — there is no text-mode translation to surprise a
        // byte-for-byte acceptance test.
        out.push_str(
            r#"@__archx_fs_mode_r = private constant [3 x i8] c"rb\00"
@__archx_fs_mode_w = private constant [3 x i8] c"wb\00"
@__archx_fs_mode_a = private constant [3 x i8] c"ab\00"
@__archx_fs_mode_rp = private constant [4 x i8] c"r+b\00"

define fastcc i64 @__archx_fs_open(%ArchxStr %path, i64 %mode) {
entry:
  %p = call fastcc ptr @__archx_fs_cstr(%ArchxStr %path)
  %isnull = icmp eq ptr %p, null
  br i1 %isnull, label %fail, label %go
go:
  call fastcc void @__archx_fs_errno_clear()
  %is_w = icmp eq i64 %mode, 1
  %is_a = icmp eq i64 %mode, 2
  %is_rp = icmp eq i64 %mode, 3
  %m_w = select i1 %is_w, ptr @__archx_fs_mode_w, ptr @__archx_fs_mode_r
  %m_a = select i1 %is_a, ptr @__archx_fs_mode_a, ptr %m_w
  %m = select i1 %is_rp, ptr @__archx_fs_mode_rp, ptr %m_a
  %f = call ptr @fopen(ptr %p, ptr %m)
  call void @free(ptr %p)
  %ok = icmp ne ptr %f, null
  br i1 %ok, label %good, label %fail
good:
  %h = ptrtoint ptr %f to i64
  ret i64 %h
fail:
  call fastcc void @__archx_fs_errno_ensure()
  ret i64 0
}

"#,
        );
    }

    /// read/write/close/flush on an opaque handle.
    fn emit_fs_read_write(&self, out: &mut String) {
        out.push_str(
            r#"define fastcc i64 @__archx_fs_close(i64 %h) {
entry:
  %isnull = icmp eq i64 %h, 0
  br i1 %isnull, label %bad, label %go
go:
  %f = inttoptr i64 %h to ptr
  call fastcc void @__archx_fs_errno_clear()
  %rc = call i32 @fclose(ptr %f)
  %ok = icmp eq i32 %rc, 0
  br i1 %ok, label %good, label %fail
good:
  ret i64 0
fail:
  call fastcc void @__archx_fs_errno_ensure()
  %rc64 = sext i32 %rc to i64
  ret i64 %rc64
bad:
  ret i64 -1
}

define fastcc i64 @__archx_fs_flush(i64 %h) {
entry:
  %isnull = icmp eq i64 %h, 0
  br i1 %isnull, label %bad, label %go
go:
  %f = inttoptr i64 %h to ptr
  call fastcc void @__archx_fs_errno_clear()
  %rc = call i32 @fflush(ptr %f)
  %ok = icmp eq i32 %rc, 0
  br i1 %ok, label %good, label %fail
good:
  ret i64 0
fail:
  call fastcc void @__archx_fs_errno_ensure()
  %rc64 = sext i32 %rc to i64
  ret i64 %rc64
bad:
  ret i64 -1
}

define fastcc i1 @__archx_fs_ferror(i64 %h) {
entry:
  %isnull = icmp eq i64 %h, 0
  br i1 %isnull, label %no, label %go
go:
  %f = inttoptr i64 %h to ptr
  %rc = call i32 @ferror(ptr %f)
  %r = icmp ne i32 %rc, 0
  ret i1 %r
no:
  ret i1 false
}

"#,
        );

        // write(handle, data) -> int (bytes written, -1 on error). The data pointer must outlive
        // the call, so it is copied to a heap block first (the std.sys str_parts lesson).
        out.push_str(
            r#"define fastcc i64 @__archx_fs_write(i64 %h, %ArchxStr %data) {
entry:
  %sp = alloca [16 x i8], align 8
  %isnull = icmp eq i64 %h, 0
  br i1 %isnull, label %bad, label %go
go:
  %f = inttoptr i64 %h to ptr
  %parts = call fastcc { ptr, i64 } @__archx_fs_str_parts(%ArchxStr %data, ptr %sp)
  %dp = extractvalue { ptr, i64 } %parts, 0
  %dl = extractvalue { ptr, i64 } %parts, 1
  call fastcc void @__archx_fs_errno_clear()
  %n = call i64 @fwrite(ptr %dp, i64 1, i64 %dl, ptr %f)
  %short = icmp ult i64 %n, %dl
  br i1 %short, label %short_fail, label %done
short_fail:
  call fastcc void @__archx_fs_errno_ensure()
  ret i64 %n
done:
  ret i64 %n
bad:
  ret i64 -1
}

"#,
        );

        // read(handle, max) -> str: up to `max` bytes. A 0-byte read is the empty string (EOF),
        // so the wrapper can loop until it gets "". Reads into a heap buffer that is freed after
        // the ArchxStr is built.
        out.push_str(
            r#"define fastcc %ArchxStr @__archx_fs_read(i64 %h, i64 %max) {
entry:
  %isnull = icmp eq i64 %h, 0
  %nomax = icmp sle i64 %max, 0
  %bad = or i1 %isnull, %nomax
  br i1 %bad, label %empty, label %go
go:
  %f = inttoptr i64 %h to ptr
  %buf = call noalias ptr @malloc(i64 %max)
  call fastcc void @__archx_fs_errno_clear()
  %n = call i64 @fread(ptr %buf, i64 1, i64 %max, ptr %f)
  %empty_read = icmp eq i64 %n, 0
  br i1 %empty_read, label %cleanup_empty, label %have
have:
  %s = call fastcc %ArchxStr @archx_str_from_slice(ptr %buf, i64 %n, ptr null)
  call void @free(ptr %buf)
  ret %ArchxStr %s
cleanup_empty:
  call void @free(ptr %buf)
  ret %ArchxStr zeroinitializer
empty:
  ret %ArchxStr zeroinitializer
}

"#,
        );
    }

    /// `__archx_fs_read_all(path) -> str`: the whole file, or "" when it cannot be opened. Reads
    /// in chunks into a growing heap buffer — this handles seekable files and unseekable streams
    /// (pipes) uniformly, so there is no fseek/ftell special case to get wrong. The buffer is
    /// grown to at least `vlen + 65536` before each read, so `fread` always has space; the loop
    /// ends when a read returns 0 (EOF).
    fn emit_fs_read_all(&self, out: &mut String) {
        out.push_str(
            r#"define fastcc %ArchxStr @__archx_fs_read_all(%ArchxStr %path) {
entry:
  %h = call fastcc i64 @__archx_fs_open(%ArchxStr %path, i64 0)
  %isnull = icmp eq i64 %h, 0
  br i1 %isnull, label %empty, label %go
go:
  call fastcc void @__archx_fs_errno_clear()
  %f = inttoptr i64 %h to ptr
  br label %ensure
ensure:
  %ptr = phi ptr [ null, %go ], [ %ptr, %from_read ], [ %ptr_g, %grown ]
  %len = phi i64 [ 0, %go ], [ %len_c, %from_read ], [ %len_g, %grown ]
  %cap = phi i64 [ 0, %go ], [ %cap, %from_read ], [ %cap_g, %grown ]
  %need = add i64 %len, 65536
  %ok = icmp ugt i64 %cap, %need
  br i1 %ok, label %do_read, label %grow
grow:
  %dc = shl i64 %cap, 1
  %nz = icmp eq i64 %dc, 0
  %cand = select i1 %nz, i64 65536, i64 %dc
  %big = icmp ugt i64 %cand, %need
  %ncap = select i1 %big, i64 %cand, i64 %need
  %was_null = icmp eq ptr %ptr, null
  br i1 %was_null, label %gm, label %gr
gm:
  %mp = call noalias ptr @malloc(i64 %ncap)
  br label %grown
gr:
  %rp = call ptr @realloc(ptr %ptr, i64 %ncap)
  br label %grown
grown:
  %ptr_g = phi ptr [ %mp, %gm ], [ %rp, %gr ]
  %cap_g = phi i64 [ %ncap, %gm ], [ %ncap, %gr ]
  %len_g = phi i64 [ %len, %gm ], [ %len, %gr ]
  br label %ensure
do_read:
  %dst = getelementptr inbounds i8, ptr %ptr, i64 %len
  %space = sub i64 %cap, %len
  %n = call i64 @fread(ptr %dst, i64 1, i64 %space, ptr %f)
  %done = icmp eq i64 %n, 0
  br i1 %done, label %fin, label %from_read
from_read:
  %len_c = add i64 %len, %n
  br label %ensure
fin:
  %c = call i32 @fclose(ptr %f)
  %isempty = icmp eq i64 %len, 0
  br i1 %isempty, label %free_empty, label %build
build:
  %s = call fastcc %ArchxStr @archx_str_from_slice(ptr %ptr, i64 %len, ptr null)
  call void @free(ptr %ptr)
  ret %ArchxStr %s
free_empty:
  %hadbuf = icmp ne ptr %ptr, null
  br i1 %hadbuf, label %dofree, label %empty
dofree:
  call void @free(ptr %ptr)
  ret %ArchxStr zeroinitializer
empty:
  ret %ArchxStr zeroinitializer
}

"#,
        );
    }

    /// `__archx_fs_write_all(path, data, append) -> int`: bytes written, or -1. Opens, writes,
    /// closes.
    fn emit_fs_write_all(&self, out: &mut String) {
        out.push_str(
            r#"define fastcc i64 @__archx_fs_write_all(%ArchxStr %path, %ArchxStr %data, i1 %append) {
entry:
  %sp = alloca [16 x i8], align 8
  %mode = select i1 %append, i64 2, i64 1
  %h = call fastcc i64 @__archx_fs_open(%ArchxStr %path, i64 %mode)
  %isnull = icmp eq i64 %h, 0
  br i1 %isnull, label %bad, label %have_h
have_h:
  %f = inttoptr i64 %h to ptr
  %parts = call fastcc { ptr, i64 } @__archx_fs_str_parts(%ArchxStr %data, ptr %sp)
  %dp = extractvalue { ptr, i64 } %parts, 0
  %dl = extractvalue { ptr, i64 } %parts, 1
  call fastcc void @__archx_fs_errno_clear()
  %n = call i64 @fwrite(ptr %dp, i64 1, i64 %dl, ptr %f)
  %short = icmp ult i64 %n, %dl
  br i1 %short, label %short_fail, label %do_close
short_fail:
  call fastcc void @__archx_fs_errno_ensure()
  %c1 = call i32 @fclose(ptr %f)
  ret i64 -1
do_close:
  %c = call i32 @fclose(ptr %f)
  %cok = icmp eq i32 %c, 0
  br i1 %cok, label %ok, label %close_fail
ok:
  ret i64 %n
close_fail:
  call fastcc void @__archx_fs_errno_ensure()
  ret i64 -1
bad:
  call fastcc void @__archx_fs_errno_ensure()
  ret i64 -1
}

"#,
        );
    }

    /// exists / remove.
    fn emit_fs_exists_remove(&self, out: &mut String) {
        out.push_str(
            // AX-039 hygiene: the injected signature declares this `bool` (i1), so the definition
            // returns i1 too — returning i64 happened to work by ABI luck (0/1 in the low bits)
            // but the define/declare types must agree.
            r#"define fastcc i1 @__archx_fs_exists(%ArchxStr %path) {
entry:
  %h = call fastcc i64 @__archx_fs_open(%ArchxStr %path, i64 0)
  %isnull = icmp eq i64 %h, 0
  br i1 %isnull, label %no, label %yes
yes:
  %f = inttoptr i64 %h to ptr
  %c = call i32 @fclose(ptr %f)
  ret i1 true
no:
  ret i1 false
}

define fastcc i64 @__archx_fs_remove(%ArchxStr %path) {
entry:
  %p = call fastcc ptr @__archx_fs_cstr(%ArchxStr %path)
  %isnull = icmp eq ptr %p, null
  br i1 %isnull, label %bad, label %go
go:
  call fastcc void @__archx_fs_errno_clear()
  %rc = call i32 @remove(ptr %p)
  call void @free(ptr %p)
  %ok = icmp eq i32 %rc, 0
  br i1 %ok, label %good, label %fail
good:
  ret i64 0
fail:
  call fastcc void @__archx_fs_errno_ensure()
  %rc64 = sext i32 %rc to i64
  ret i64 %rc64
bad:
  call fastcc void @__archx_fs_errno_ensure()
  ret i64 -1
}

"#,
        );
    }

    /// getcwd.
    fn emit_fs_getcwd(&self, out: &mut String) {
        if self.target.is_windows() {
            out.push_str(
                r#"define fastcc %ArchxStr @__archx_fs_getcwd() {
entry:
  %buf = alloca [4096 x i8], align 1
  call fastcc void @__archx_fs_errno_clear()
  %p = call ptr @_getcwd(ptr %buf, i32 4096)
  %isnull = icmp eq ptr %p, null
  br i1 %isnull, label %empty, label %have
have:
  %len = call i64 @strlen(ptr %buf)
  %s = call fastcc %ArchxStr @archx_str_from_slice(ptr %buf, i64 %len, ptr null)
  ret %ArchxStr %s
empty:
  call fastcc void @__archx_fs_errno_ensure()
  ret %ArchxStr zeroinitializer
}

"#,
            );
        } else {
            out.push_str(
                r#"define fastcc %ArchxStr @__archx_fs_getcwd() {
entry:
  %buf = alloca [4096 x i8], align 1
  call fastcc void @__archx_fs_errno_clear()
  %p = call ptr @getcwd(ptr %buf, i64 4096)
  %isnull = icmp eq ptr %p, null
  br i1 %isnull, label %empty, label %have
have:
  %len = call i64 @strlen(ptr %buf)
  %s = call fastcc %ArchxStr @archx_str_from_slice(ptr %buf, i64 %len, ptr null)
  ret %ArchxStr %s
empty:
  call fastcc void @__archx_fs_errno_ensure()
  ret %ArchxStr zeroinitializer
}

"#,
            );
        }
    }

    /// list_dir: POSIX opendir/readdir/closedir; Windows stub (returns an empty list — the
    /// wrapper documents the v1 limitation). Skips "." and "..".
    fn emit_fs_list_dir(&self, out: &mut String) {
        if self.target.is_windows() {
            // The MSVC CRT has no `dirent`; a `_findfirst`/`_findnext` port is follow-up work
            // (tracked against AX-038). Return an empty list so the API is callable everywhere.
            out.push_str(
                r#"define fastcc %ArchxVec @__archx_fs_list_dir(%ArchxStr %path) {
entry:
  call fastcc void @__archx_fs_errno_clear()
  ret %ArchxVec zeroinitializer
}

"#,
            );
        } else {
            let d_name_off = if self.target.is_macos() { 21 } else { 19 };
            out.push_str(&format!(
                r#"define fastcc %ArchxVec @__archx_fs_list_dir(%ArchxStr %path) {{
entry:
  %p = call fastcc ptr @__archx_fs_cstr(%ArchxStr %path)
  %isnull = icmp eq ptr %p, null
  br i1 %isnull, label %empty, label %go
go:
  call fastcc void @__archx_fs_errno_clear()
  %dir = call ptr @opendir(ptr %p)
  call void @free(ptr %p)
  %dnull = icmp eq ptr %dir, null
  br i1 %dnull, label %empty, label %loop
loop:
  %vptr = phi ptr [ null, %go ], [ %vptr_c, %next ]
  %vlen = phi i64 [ 0, %go ], [ %vlen_c, %next ]
  %vcap = phi i64 [ 0, %go ], [ %vcap_c, %next ]
  %ent = call ptr @readdir(ptr %dir)
  %isend = icmp eq ptr %ent, null
  br i1 %isend, label %fin, label %entry_name
entry_name:
  %nmp = getelementptr inbounds i8, ptr %ent, i64 {d_name_off}
  %c0 = load i8, ptr %nmp, align 1
  %isdot = icmp eq i8 %c0, 46
  br i1 %isdot, label %maybe_skip, label %push
maybe_skip:
  ; skip "." and "..": a leading '.' followed by NUL or by a second '.' then NUL
  %p1 = getelementptr inbounds i8, ptr %nmp, i64 1
  %c1 = load i8, ptr %p1, align 1
  %dot_only = icmp eq i8 %c1, 0
  br i1 %dot_only, label %next, label %chk_dotdot
chk_dotdot:
  %c1dot = icmp eq i8 %c1, 46
  br i1 %c1dot, label %chk_dotdot_end, label %push
chk_dotdot_end:
  %p2 = getelementptr inbounds i8, ptr %nmp, i64 2
  %c2 = load i8, ptr %p2, align 1
  %dotdot = icmp eq i8 %c2, 0
  br i1 %dotdot, label %next, label %push
push:
  %nlen = call i64 @strlen(ptr %nmp)
  %elem = call fastcc %ArchxStr @archx_str_from_slice(ptr %nmp, i64 %nlen, ptr null)
  %full = icmp sge i64 %vlen, %vcap
  br i1 %full, label %grow, label %store
grow:
  %zc = icmp eq i64 %vcap, 0
  %dc = shl i64 %vcap, 1
  %ncap = select i1 %zc, i64 8, i64 %dc
  %bytes = shl i64 %ncap, 4
  %was_null = icmp eq ptr %vptr, null
  br i1 %was_null, label %gmalloc, label %grealloc
gmalloc:
  %mp = call noalias align 16 ptr @malloc(i64 %bytes)
  br label %store
grealloc:
  %rp = call align 16 ptr @realloc(ptr %vptr, i64 %bytes)
  br label %store
store:
  %vptr_s = phi ptr [ %vptr, %push ], [ %mp, %gmalloc ], [ %rp, %grealloc ]
  %vcap_s = phi i64 [ %vcap, %push ], [ %ncap, %gmalloc ], [ %ncap, %grealloc ]
  %ep = getelementptr inbounds %ArchxStr, ptr %vptr_s, i64 %vlen
  store %ArchxStr %elem, ptr %ep, align 8
  %vlen_s = add i64 %vlen, 1
  br label %next
next:
  %vptr_c = phi ptr [ %vptr, %maybe_skip ], [ %vptr, %chk_dotdot_end ], [ %vptr_s, %store ]
  %vlen_c = phi i64 [ %vlen, %maybe_skip ], [ %vlen, %chk_dotdot_end ], [ %vlen_s, %store ]
  %vcap_c = phi i64 [ %vcap, %maybe_skip ], [ %vcap, %chk_dotdot_end ], [ %vcap_s, %store ]
  br label %loop
fin:
  %cd = call i32 @closedir(ptr %dir)
  %r0 = insertvalue %ArchxVec undef, i64 %vlen, 0
  %r1 = insertvalue %ArchxVec %r0, i64 %vcap, 1
  %r2 = insertvalue %ArchxVec %r1, ptr %vptr, 2
  ret %ArchxVec %r2
empty:
  call fastcc void @__archx_fs_errno_ensure()
  ret %ArchxVec zeroinitializer
}}

"#
            ));
        }
    }
}
