//! AX-041 (`std.io`): the standard-stream runtime behind `stdlib/io.archx.lang`.
//!
//! This file owns the parts of `std.io` that cannot be expressed in Archx source: the language
//! has no raw-pointer type, so the C `FILE*` handles for stdin/stdout/stderr and the libc stream
//! calls (`fwrite`/`fread`/`fflush`/`fgetc`/`feof`/`setvbuf`) live here, in compiler-emitted IR.
//! Everything is exposed to the stdlib wrappers as `int` / `bool` / `str`; the pointer work
//! stays in this module's object.
//!
//! ## Gating and platform model
//!
//! The definitions appear only in the module that *is* `std.io` (the emitter gates on
//! `self.module == "std.io"`), exactly like the `std.sys`/`std.fs`/`std.math` runtimes. The root
//! program reaches them through the extern `pub fn` declarations the graph driver seeds; there is
//! no startup handshake.
//!
//! On POSIX the three standard streams are the libc extern globals `@stdin`/`@stdout`/`@stderr`
//! — except Darwin, where libSystem exports `@__stdinp`/`@__stdoutp`/`@__stderrp` (the C headers
//! macro-map `stdin` to `__stdin`; raw IR bypasses the headers, so `@stderr` fails to link
//! on macOS). Each a `ptr` holding a `FILE*`, so each stream intrinsic loads the pointer and widens it to
//! `int` with `ptrtoint`. On Windows the UCRT does not export those globals; the portable accessor
//! is `__acrt_iob_func(0|1|2)`. After obtaining the stream, each Windows accessor also calls
//! `_setmode(fd, _O_BINARY)` so the CRT does not translate newline bytes or mangle binary data on
//! input/output. `_O_BINARY` is `0x8000` (32768) in the UCRT (`0x4000` / 16384 is `_O_TEXT`, the
//! opposite mode). The caller-visible handle stays an opaque nonzero `int`; `0` is reserved as the
//! invalid-handle sentinel.
//!
//! `setvbuf` is portable across glibc, libSystem, and the UCRT with `_IOFBF == 0`. Writes go
//! through `fwrite`, which takes a byte pointer and length rather than a NUL-terminated string, so
//! embedded NUL bytes survive. Reads use `fread`/`fgetc` for the same reason — never `fgets` or
//! `strlen`, which would stop at the first `0` byte inside an Archx string.
//!
//! ## Forward compatibility (AX-064)
//!
//! The intrinsics keep the sentinel contract (`-1` for an invalid handle, `0` on success,
//! `false` for a failed bool, and `""` for EOF/error/invalid); `std.io` wraps them in the
//! native `try_* -> Result[T, IoError]` surface on top. Each fallible stream call clears errno
//! before its libc call and normalizes short writes/failures to `EIO` if errno is zero; `ferror`
//! distinguishes a host read error from a clean EOF. `std.io` shares the `std.fs` `IoError` enum
//! and mapping, so callers written against the sentinel contract keep compiling.
//!
//! Memory helpers (`malloc`/`realloc`/`free`/`llvm.memcpy`), `@archx_str_from_slice`, and
//! `@archx_oom_fail` are declared/defined by the shared runtime when `std.io`'s forced flags are
//! set (see `runtime_py.rs`); this file only calls them, so it never emits duplicate declares.

use super::*;

impl Codegen {
    /// The IR global name for a C standard stream (`stdin`/`stdout`/`stderr`) on this target.
    /// Darwin's libSystem exports them as `__stdinp`/`__stdoutp`/`__stderrp` (SDK spelling;
    /// Mach-O symbols `___stderrp` etc. — verified against Apple `nm` behaviour and the
    /// libSystem `.tbd` names). Every other POSIX target exports the plain names. Raw IR must
    /// use the exported spelling — `@stderr` and `@__stderr` are both undefined symbols on
    /// macOS (CI runs 52895109267 and 52897806039, any_hardening link failures).
    pub(super) fn std_stream_global(&self, name: &str) -> String {
        if self.target.is_macos() {
            format!("__{name}p")
        } else {
            name.to_string()
        }
    }

    /// Emits the `__archx_io_*` intrinsics that back `stdlib/io.archx.lang`: the libc stream
    /// declares, the platform stream accessors, and the write/flush/read/eof/set_buffer bodies.
    pub(super) fn emit_io_runtime(&self, out: &mut String) {
        // The libc declares only the stream runtime needs. `malloc`, `realloc`, `free`,
        // `llvm.memcpy`, `archx_str_from_slice`, and `archx_oom_fail` come from the shared
        // runtime flags (`std.io` forces them in `runtime_py.rs`), so only stdio-specific externs
        // are declared here.
        out.push_str("declare i64 @fwrite(ptr nocapture, i64, i64, ptr) nounwind\n");
        out.push_str("declare i64 @fread(ptr nocapture, i64, i64, ptr) nounwind\n");
        out.push_str("declare i32 @fflush(ptr) nounwind\n");
        out.push_str("declare i32 @fgetc(ptr) nounwind\n");
        out.push_str("declare i32 @feof(ptr) nounwind\n");
        out.push_str("declare i32 @ferror(ptr) nounwind\n");
        out.push_str("declare i32 @setvbuf(ptr nocapture, ptr, i32, i64) nounwind\n");

        // AX-064: errno plumbing for the Result-returning stream API. The mapping from raw errno
        // to `IoError` is owned by `std.fs` (`error_from_errno`); `std.io` shares the host cell
        // and uses this object's clear/ensure helpers around its libc calls.
        self.emit_errno_decl(out);
        self.emit_errno_helpers(out, "io");

        // Standard streams. POSIX exposes `@stdin`/`@stdout`/`@stderr` as extern globals holding
        // the `FILE*` (Darwin: `@__stdinp`/`@__stdoutp`/`@__stderrp` — see module docs); Windows gets
        // them through `__acrt_iob_func` and switches each descriptor to binary mode so no CRLF
        // translation happens.
        if self.target.is_windows() {
            out.push_str("declare ptr @__acrt_iob_func(i32) nounwind\n");
            out.push_str("declare i32 @_setmode(i32, i32) nounwind\n");
        } else {
            for name in ["stdin", "stdout", "stderr"] {
                let global = self.std_stream_global(name);
                out.push_str(&format!("@{global} = external global ptr\n"));
            }
        }
        out.push('\n');

        self.emit_io_streams(out);
        self.emit_io_write_flush(out);
        self.emit_io_read(out);
        self.emit_io_read_all(out);
        self.emit_io_read_line(out);
        self.emit_io_eof_and_buffer(out);
    }

    /// AX-041 (`print(file=...)`): a private stream-write helper for the current module, emitted on
    /// demand by `runtime.rs` whenever `used_file_print` is set. It takes the opaque `FILE*` handle
    /// and an `%ArchxStr`, unpacks the SSO/long representation without allocating, and calls
    /// `fwrite`. Module-local (`private`) so redirecting print to a `std.fs` handle works without
    /// importing `std.io` and without any cross-object dependency beyond libc.
    pub(super) fn emit_file_print_helper(&self, out: &mut String) {
        // `std.io`'s own runtime already declares `@fwrite`; any other module supplies its own.
        if self.module != "std.io" {
            out.push_str("declare i64 @fwrite(ptr nocapture, i64, i64, ptr) nounwind\n");
        }
        out.push_str(
            r#"define private fastcc i64 @__archx_print_to_stream(i64 %h, %ArchxStr %data) {
entry:
  %sbuf = alloca [16 x i8], align 8
  %isnull = icmp eq i64 %h, 0
  br i1 %isnull, label %bad, label %go
go:
  %f = inttoptr i64 %h to ptr
  %w0 = extractvalue %ArchxStr %data, 0
  %w1 = extractvalue %ArchxStr %data, 1
  %len = and i64 %w0, 4294967295
  %short = icmp ule i64 %len, 12
  br i1 %short, label %mat_s, label %mat_l
mat_s:
  store i64 %w0, ptr %sbuf, align 8
  %s8 = getelementptr inbounds i8, ptr %sbuf, i64 8
  store i64 %w1, ptr %s8, align 8
  %data4 = getelementptr inbounds i8, ptr %sbuf, i64 4
  br label %do_write
mat_l:
  %raw = and i64 %w1, -4
  %lp = inttoptr i64 %raw to ptr
  br label %do_write
do_write:
  %dp = phi ptr [ %data4, %mat_s ], [ %lp, %mat_l ]
  %n = call i64 @fwrite(ptr %dp, i64 1, i64 %len, ptr %f)
  ret i64 %n
bad:
  ret i64 -1
}

"#,
        );
    }

    /// `__archx_io_stdin/stdout/stderr() -> int`: the opaque `FILE*` handle for each standard
    /// stream. On Windows the descriptor is switched to binary mode (`_O_BINARY` = 32768).
    fn emit_io_streams(&self, out: &mut String) {
        if self.target.is_windows() {
            for (name, fd) in [("stdin", 0), ("stdout", 1), ("stderr", 2)] {
                let _ = writeln!(
                    out,
                    "define fastcc i64 @__archx_io_{name}() {{\nentry:\n  %f = call ptr @__acrt_iob_func(i32 {fd})\n  %m = call i32 @_setmode(i32 {fd}, i32 32768)\n  %h = ptrtoint ptr %f to i64\n  ret i64 %h\n}}\n"
                );
            }
        } else {
            for name in ["stdin", "stdout", "stderr"] {
                let global = self.std_stream_global(name);
                let _ = writeln!(
                    out,
                    "define fastcc i64 @__archx_io_{name}() {{\nentry:\n  %p = load ptr, ptr @{global}, align 8\n  %h = ptrtoint ptr %p to i64\n  ret i64 %h\n}}\n"
                );
            }
        }
        out.push('\n');
    }

    /// `__archx_io_write(handle, data) -> int` and `__archx_io_flush(handle) -> int`.
    fn emit_io_write_flush(&self, out: &mut String) {
        // Destructure the packed ArchxStr inline, with no heap allocation per write. For an SSO
        // string (<= 12 bytes) the words are stored into a stack slot and the data pointer is
        // slot + 4; a long string already carries its heap pointer in `w1 & -4`. `fwrite` is
        // `nocapture` and synchronous, so a pointer into this frame is safe for the call — the
        // alloca lives in `entry:` and dominates the whole function.
        out.push_str(
            r#"define fastcc i64 @__archx_io_write(i64 %h, %ArchxStr %data) {
entry:
  %sbuf = alloca [16 x i8], align 8
  %isnull = icmp eq i64 %h, 0
  br i1 %isnull, label %bad, label %go
go:
  %f = inttoptr i64 %h to ptr
  %w0 = extractvalue %ArchxStr %data, 0
  %w1 = extractvalue %ArchxStr %data, 1
  %len = and i64 %w0, 4294967295
  %short = icmp ule i64 %len, 12
  br i1 %short, label %mat_s, label %mat_l
mat_s:
  store i64 %w0, ptr %sbuf, align 8
  %s8 = getelementptr inbounds i8, ptr %sbuf, i64 8
  store i64 %w1, ptr %s8, align 8
  %data4 = getelementptr inbounds i8, ptr %sbuf, i64 4
  br label %do_write
mat_l:
  %raw = and i64 %w1, -4
  %lp = inttoptr i64 %raw to ptr
  br label %do_write
do_write:
  %dp = phi ptr [ %data4, %mat_s ], [ %lp, %mat_l ]
  call fastcc void @__archx_io_errno_clear()
  %n = call i64 @fwrite(ptr %dp, i64 1, i64 %len, ptr %f)
  %wshort = icmp ult i64 %n, %len
  br i1 %wshort, label %short_fail, label %done
short_fail:
  call fastcc void @__archx_io_errno_ensure()
  ret i64 %n
done:
  ret i64 %n
bad:
  ret i64 -1
}

define fastcc i64 @__archx_io_flush(i64 %h) {
entry:
  %isnull = icmp eq i64 %h, 0
  br i1 %isnull, label %bad, label %go
go:
  %f = inttoptr i64 %h to ptr
  call fastcc void @__archx_io_errno_clear()
  %rc = call i32 @fflush(ptr %f)
  %ok = icmp eq i32 %rc, 0
  br i1 %ok, label %good, label %fail
good:
  ret i64 0
fail:
  call fastcc void @__archx_io_errno_ensure()
  %rc64 = sext i32 %rc to i64
  ret i64 %rc64
bad:
  ret i64 -1
}

"#,
        );
    }

    /// `__archx_io_read(handle, max) -> str`: up to `max` bytes, empty on EOF/error/invalid.
    fn emit_io_read(&self, out: &mut String) {
        // Same contract as `__archx_fs_read`: `max` is passed straight to `malloc`/`fread` with no
        // extra cap; a 0-byte read (EOF) returns the empty string. The heap buffer is freed after
        // the ArchxStr copies the bytes.
        out.push_str(
            r#"define fastcc %ArchxStr @__archx_io_read(i64 %h, i64 %max) {
entry:
  %isnull = icmp eq i64 %h, 0
  %nomax = icmp sle i64 %max, 0
  %bad = or i1 %isnull, %nomax
  br i1 %bad, label %empty, label %go
go:
  %f = inttoptr i64 %h to ptr
  %buf = call noalias ptr @malloc(i64 %max)
  call fastcc void @__archx_io_errno_clear()
  %n = call i64 @fread(ptr %buf, i64 1, i64 %max, ptr %f)
  %zero = icmp eq i64 %n, 0
  br i1 %zero, label %cleanup_empty, label %have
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

    /// `__archx_io_read_all(handle) -> str`: read to EOF in chunks into a growing heap buffer.
    /// Works on pipes and other unseekable streams — there is no `fseek`/`ftell` probe. The
    /// buffer grows to at least `len + 65536` before each read, and OOM routes to the shared
    /// `@archx_oom_fail`.
    fn emit_io_read_all(&self, out: &mut String) {
        out.push_str(
            r#"define fastcc %ArchxStr @__archx_io_read_all(i64 %h) {
entry:
  %isnull = icmp eq i64 %h, 0
  br i1 %isnull, label %empty, label %go
go:
  call fastcc void @__archx_io_errno_clear()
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
  %mn = icmp eq ptr %mp, null
  br i1 %mn, label %oom, label %grown
gr:
  %rp = call ptr @realloc(ptr %ptr, i64 %ncap)
  %rn = icmp eq ptr %rp, null
  br i1 %rn, label %oom, label %grown
oom:
  call void @archx_oom_fail()
  unreachable
grown:
  %ptr_g = phi ptr [ %mp, %gm ], [ %rp, %gr ]
  %cap_g = phi i64 [ %ncap, %gm ], [ %ncap, %gr ]
  %len_g = phi i64 [ %len, %gm ], [ %len, %gr ]
  br label %ensure
do_read:
  %dst = getelementptr i8, ptr %ptr, i64 %len
  %space = sub i64 %cap, %len
  %n = call i64 @fread(ptr %dst, i64 1, i64 %space, ptr %f)
  %done = icmp eq i64 %n, 0
  br i1 %done, label %fin, label %from_read
from_read:
  %len_c = add i64 %len, %n
  br label %ensure
fin:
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

    /// `__archx_io_read_line(handle) -> str`: one line from `handle`, stripping the trailing
    /// newline (10) and one trailing carriage return (13), empty at EOF/invalid. Mirrors
    /// `input()`'s loop (`runtime_py_conv.rs`), but reads from the passed `FILE*` via `fgetc`
    /// instead of `getchar`. Buffers start on the stack and switch to `malloc`/`realloc` on
    /// growth, capped at 1 GiB before the OOM panic.
    fn emit_io_read_line(&self, out: &mut String) {
        out.push_str(
            r#"define fastcc %ArchxStr @__archx_io_read_line(i64 %h) {
entry:
  %sbuf = alloca [64 x i8], align 8
  %isnull = icmp eq i64 %h, 0
  br i1 %isnull, label %empty, label %go
go:
  call fastcc void @__archx_io_errno_clear()
  %f = inttoptr i64 %h to ptr
  br label %read_loop
read_loop:
  %buf = phi ptr [ %sbuf, %go ], [ %buf_next, %store_ch ]
  %cap = phi i64 [ 64, %go ], [ %cap_next, %store_ch ]
  %len = phi i64 [ 0, %go ], [ %len_next, %store_ch ]
  %heap = phi i1 [ false, %go ], [ %heap_next, %store_ch ]
  %ch = call i32 @fgetc(ptr %f)
  %is_eof = icmp eq i32 %ch, -1
  %is_nl = icmp eq i32 %ch, 10
  %stop = or i1 %is_eof, %is_nl
  br i1 %stop, label %strip_cr, label %chk_cap
chk_cap:
  %full = icmp sge i64 %len, %cap
  br i1 %full, label %grow, label %no_grow
no_grow:
  br label %store_ch
grow:
  %big = icmp sge i64 %cap, 1073741824
  br i1 %big, label %oom, label %do_grow
oom:
  call void @archx_oom_fail()
  unreachable
do_grow:
  %ncap = shl i64 %cap, 1
  br i1 %heap, label %grow_realloc, label %grow_malloc
grow_malloc:
  %mp = call noalias ptr @malloc(i64 %ncap)
  %mn = icmp eq ptr %mp, null
  br i1 %mn, label %oom, label %copy_stack
copy_stack:
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %mp, ptr nonnull align 8 %sbuf, i64 %len, i1 false)
  br label %store_ch
grow_realloc:
  %rp = call ptr @realloc(ptr %buf, i64 %ncap)
  %rn = icmp eq ptr %rp, null
  br i1 %rn, label %oom, label %store_ch
store_ch:
  %buf_next = phi ptr [ %buf, %no_grow ], [ %mp, %copy_stack ], [ %rp, %grow_realloc ]
  %cap_next = phi i64 [ %cap, %no_grow ], [ %ncap, %copy_stack ], [ %ncap, %grow_realloc ]
  %heap_next = phi i1 [ %heap, %no_grow ], [ true, %copy_stack ], [ true, %grow_realloc ]
  %ch8 = trunc i32 %ch to i8
  %wp = getelementptr inbounds i8, ptr %buf_next, i64 %len
  store i8 %ch8, ptr %wp, align 1
  %len_next = add i64 %len, 1
  br label %read_loop
strip_cr:
  %has_len = icmp sgt i64 %len, 0
  br i1 %has_len, label %chk_cr, label %finish
chk_cr:
  %lm1 = sub i64 %len, 1
  %lp = getelementptr inbounds i8, ptr %buf, i64 %lm1
  %last = load i8, ptr %lp, align 1
  %is_cr = icmp eq i8 %last, 13
  %flen = select i1 %is_cr, i64 %lm1, i64 %len
  br label %finish
finish:
  %out_len = phi i64 [ 0, %strip_cr ], [ %flen, %chk_cr ]
  %res = call fastcc %ArchxStr @archx_str_from_slice(ptr %buf, i64 %out_len, ptr null)
  br i1 %heap, label %free_tmp, label %done
free_tmp:
  call void @free(ptr %buf)
  br label %done
done:
  ret %ArchxStr %res
empty:
  ret %ArchxStr zeroinitializer
}

"#,
        );
    }

    /// `__archx_io_eof(handle) -> bool` and `__archx_io_set_buffer(handle, size) -> int`.
    fn emit_io_eof_and_buffer(&self, out: &mut String) {
        // `eof` returns i1 to match the injected `bool` signature (AX-039 hygiene: define/declare
        // types must agree). `set_buffer` passes `_IOFBF` = 0 portably and lets the host reject
        // calls after I/O with a nonzero (error) return, which the wrapper maps to `false`.
        out.push_str(
            r#"define fastcc i1 @__archx_io_eof(i64 %h) {
entry:
  %isnull = icmp eq i64 %h, 0
  br i1 %isnull, label %no, label %go
go:
  %f = inttoptr i64 %h to ptr
  %rc = call i32 @feof(ptr %f)
  %r = icmp ne i32 %rc, 0
  ret i1 %r
no:
  ret i1 false
}

define fastcc i64 @__archx_io_set_buffer(i64 %h, i64 %size) {
entry:
  %isnull = icmp eq i64 %h, 0
  %nopos = icmp sle i64 %size, 0
  %bad = or i1 %isnull, %nopos
  br i1 %bad, label %fail, label %go
go:
  %f = inttoptr i64 %h to ptr
  call fastcc void @__archx_io_errno_clear()
  %rc = call i32 @setvbuf(ptr %f, ptr null, i32 0, i64 %size)
  %rc64 = sext i32 %rc to i64
  ret i64 %rc64
fail:
  ret i64 -1
}

define fastcc i1 @__archx_io_ferror(i64 %h) {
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
    }
}
