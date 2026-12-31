//! AX-037 (`std.sys`): the process-boundary runtime behind `stdlib/sys.archx.lang`.
//!
//! This file owns everything the standard-library `std.sys` module needs that cannot be expressed
//! in Archx source (the language has no raw-pointer type): the C `argc`/`argv` pair captured by the
//! root's generated `main`, the environment via libc `getenv`/`setenv`/`unsetenv`, process exit via
//! libc `exit`, and the packed-`ArchxStr`/vector plumbing that turns C strings into Archx values.
//! Keeping it beside the other per-subsystem runtimes (`runtime_py`, `runtime_hash_any`, …) rather
//! than in `runtime.rs` mirrors how the rest of the backend is organised: one file, one concern.
//!
//! These definitions appear only in the module that *is* `std.sys` (the emitter gates on
//! `self.module == "std.sys"`); a user program reaches them through the extern `pub fn`
//! declarations the graph driver seeds, exactly like any other cross-module call. The `@exit`
//! declaration itself stays in `runtime.rs` (shared with the panic/abort paths); every other libc
//! declaration the sys runtime needs is emitted here so no other module carries dead declares.

use super::*;

impl Codegen {
    /// Emits the `__archx_sys_*` intrinsics that back `stdlib/sys.archx.lang`: the libc declares,
    /// the `argc`/`argv` globals, and every definition (argv list building, env access, exit,
    /// platform). Building argv strings and destructuring `ArchxStr` here keeps the packed-string
    /// layout in the compiler instead of re-deriving it in source.
    pub(super) fn emit_sys_runtime(&self, out: &mut String) {
        // The libc declares only the sys runtime needs. `@exit` is intentionally *not* declared
        // here: it is shared with the panic/abort paths, so `runtime.rs` declares it (the
        // `needs_abort_io || module == "std.sys"` condition) — declaring it twice is a hard
        // "invalid redefinition" error from clang.
        out.push_str("declare i64 @strlen(ptr nocapture) nounwind readonly\n");
        out.push_str("declare ptr @getenv(ptr nocapture) nounwind\n");
        // `setenv`/`unsetenv` are POSIX; the MSVC/MinGW CRT has neither, so on Windows the
        // runtime routes through `_putenv_s` (set) and `_putenv("NAME=")` (unset) instead.
        if self.target.is_windows() {
            out.push_str("declare i32 @_putenv_s(ptr nocapture, ptr nocapture) nounwind\n");
            out.push_str("declare i32 @_putenv(ptr nocapture) nounwind\n");
        } else {
            out.push_str("declare i32 @setenv(ptr nocapture, ptr nocapture, i32) nounwind\n");
            out.push_str("declare i32 @unsetenv(ptr nocapture) nounwind\n");
        }

        // Process state: the argv vector and its length, captured once at startup.
        out.push_str(
            r#"@__archx_sys_argc_cell = global i64 0
@__archx_sys_argv_cell = global ptr null

"#,
        );

        // Called first from the root's generated `main`, before any module init or user code.
        // `argv` is `char**`; both words are widened to the Archx `int`/`ptr` model.
        out.push_str(
            r#"define fastcc void @__archx_sys_init(i64 %argc, ptr %argv) {
entry:
  store i64 %argc, ptr @__archx_sys_argc_cell, align 8
  store ptr %argv, ptr @__archx_sys_argv_cell, align 8
  ret void
}

define fastcc i64 @__archx_sys_argc() {
entry:
  %n = load i64, ptr @__archx_sys_argc_cell, align 8
  ret i64 %n
}

"#,
        );

        // Build an owned ArchxStr from raw argument bytes (SSO for <= 12 bytes, else heap).
        out.push_str(
            r#"define fastcc %ArchxStr @__archx_sys_arg_str(i64 %i) {
entry:
  %base = load ptr, ptr @__archx_sys_argv_cell, align 8
  %slot = getelementptr inbounds ptr, ptr %base, i64 %i
  %raw = load ptr, ptr %slot, align 8
  %len = call i64 @strlen(ptr %raw)
  %s = call fastcc %ArchxStr @archx_str_from_slice(ptr %raw, i64 %len, ptr null)
  ret %ArchxStr %s
}

"#,
        );

        // The whole command line as a fresh `list[str]`, built here so the Archx wrapper is a
        // one-line intrinsic call (and so the packed-string + vector growth idioms stay in the
        // compiler). Element type is ArchxStr (16 bytes), matching the list ABI `{len,cap,ptr}`.
        out.push_str(
            r#"define fastcc %ArchxVec @__archx_sys_argv_list() {
entry:
  %n = load i64, ptr @__archx_sys_argc_cell, align 8
  %base = load ptr, ptr @__archx_sys_argv_cell, align 8
  br label %loop
loop:
  %i = phi i64 [ 0, %entry ], [ %inext, %store ]
  %vptr = phi ptr [ null, %entry ], [ %vptr_next, %store ]
  %vlen = phi i64 [ 0, %entry ], [ %vlen_next, %store ]
  %vcap = phi i64 [ 0, %entry ], [ %vcap_next, %store ]
  %more = icmp ult i64 %i, %n
  br i1 %more, label %emit, label %done
emit:
  %slot = getelementptr inbounds ptr, ptr %base, i64 %i
  %raw = load ptr, ptr %slot, align 8
  %alen = call i64 @strlen(ptr %raw)
  %elem = call fastcc %ArchxStr @archx_str_from_slice(ptr %raw, i64 %alen, ptr null)
  %full = icmp sge i64 %vlen, %vcap
  br i1 %full, label %grow, label %store
grow:
  %zc = icmp eq i64 %vcap, 0
  %dc = shl i64 %vcap, 1
  %ncap = select i1 %zc, i64 4, i64 %dc
  %bytes = shl i64 %ncap, 4
  %was_null = icmp eq ptr %vptr, null
  br i1 %was_null, label %gmalloc, label %grealloc
gmalloc:
  %mp = call noalias align 16 ptr @malloc(i64 %bytes)
  %mn = icmp eq ptr %mp, null
  br i1 %mn, label %oom, label %store
grealloc:
  %rp = call align 16 ptr @realloc(ptr %vptr, i64 %bytes)
  %rn = icmp eq ptr %rp, null
  br i1 %rn, label %oom, label %store
oom:
  call void @archx_oom_fail()
  unreachable
store:
  %vptr_next = phi ptr [ %vptr, %emit ], [ %mp, %gmalloc ], [ %rp, %grealloc ]
  %vcap_next = phi i64 [ %vcap, %emit ], [ %ncap, %gmalloc ], [ %ncap, %grealloc ]
  %ep = getelementptr inbounds %ArchxStr, ptr %vptr_next, i64 %vlen
  store %ArchxStr %elem, ptr %ep, align 8
  %vlen_next = add nuw nsw i64 %vlen, 1 ; archx.proof kind=loop-bound value=%vlen_next site=runtime detail=argv loop index i < argc and result length vlen under live allocation; increments fit i64
  %inext = add nuw nsw i64 %i, 1 ; archx.proof kind=loop-bound value=%inext site=runtime detail=argv loop index i < argc and result length vlen under live allocation; increments fit i64
  br label %loop
done:
  %r0 = insertvalue %ArchxVec undef, i64 %vlen, 0
  %r1 = insertvalue %ArchxVec %r0, i64 %vcap, 1
  %r2 = insertvalue %ArchxVec %r1, ptr %vptr, 2
  ret %ArchxVec %r2
}

"#,
        );

        // Destructure a packed ArchxStr into (data ptr, len). The pointer escapes into the
        // immediately-following libc call, so it must outlive this function's frame: a stack
        // `alloca` is invalid the moment `str_parts` returns (at `-O1` and above the optimiser
        // is entitled to — and does — treat the returned pointer as dead, which read back as
        // zero-length garbage). The short-string copy therefore goes to a tiny heap scratch
        // block; long strings already expose their heap data pointer.
        out.push_str(
            r#"define fastcc { ptr, i64 } @__archx_sys_str_parts(%ArchxStr %s, ptr %scratch) {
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

        // Environment. `getenv` wants a NUL-terminated name; Archx strings are not, so copy into
        // a scratch buffer. A name longer than the buffer is rejected (treated as unset) rather
        // than risk a non-terminated or truncated lookup. `env_get` returns an owned ArchxStr
        // (empty when unset); `env_has` reports presence so callers can tell "unset" from "".
        out.push_str(
            r#"define fastcc %ArchxStr @__archx_sys_env_get(%ArchxStr %name) {
entry:
  %buf = alloca [4096 x i8], align 1
  %sp = alloca [16 x i8], align 8
  %parts = call fastcc { ptr, i64 } @__archx_sys_str_parts(%ArchxStr %name, ptr %sp)
  %np = extractvalue { ptr, i64 } %parts, 0
  %nl = extractvalue { ptr, i64 } %parts, 1
  %fits = icmp ult i64 %nl, 4096
  br i1 %fits, label %copy, label %empty
copy:
  call void @llvm.memcpy.p0.p0.i64(ptr %buf, ptr %np, i64 %nl, i1 false)
  %nul = getelementptr inbounds i8, ptr %buf, i64 %nl
  store i8 0, ptr %nul, align 1
  %v = call ptr @getenv(ptr %buf)
  %isnull = icmp eq ptr %v, null
  br i1 %isnull, label %empty, label %have
have:
  %vlen = call i64 @strlen(ptr %v)
  %s = call fastcc %ArchxStr @archx_str_from_slice(ptr %v, i64 %vlen, ptr null)
  ret %ArchxStr %s
empty:
  ; The empty string, directly: `%ArchxStr zeroinitializer` is exactly what
  ; `str_from_slice(_, 0, _)` returns, but without reading the uninitialized `%buf`.
  ret %ArchxStr zeroinitializer
}

define fastcc i64 @__archx_sys_env_has(%ArchxStr %name) {
entry:
  %buf = alloca [4096 x i8], align 1
  %sp = alloca [16 x i8], align 8
  %parts = call fastcc { ptr, i64 } @__archx_sys_str_parts(%ArchxStr %name, ptr %sp)
  %np = extractvalue { ptr, i64 } %parts, 0
  %nl = extractvalue { ptr, i64 } %parts, 1
  %fits = icmp ult i64 %nl, 4096
  br i1 %fits, label %copy, label %no
copy:
  call void @llvm.memcpy.p0.p0.i64(ptr %buf, ptr %np, i64 %nl, i1 false)
  %nul = getelementptr inbounds i8, ptr %buf, i64 %nl
  store i8 0, ptr %nul, align 1
  %v = call ptr @getenv(ptr %buf)
  %isnull = icmp eq ptr %v, null
  %r = select i1 %isnull, i64 0, i64 1
  ret i64 %r
no:
  ret i64 0
}

"#,
        );

        // set/unset. Both names and values are copied into NUL-terminated scratch buffers. On
        // POSIX, `setenv`/`unsetenv` carry an explicit overwrite flag and a distinct unset; on
        // Windows the CRT only offers `_putenv_s` (set) and `_putenv("NAME=")` (remove), so the
        // overwrite flag is dropped (the wrapper always passes `true`) and unset builds the
        // `NAME=` form by appending `=\0` to the name buffer. Documented Windows divergence
        // (AX-037): `_putenv_s(name, "")` removes the variable rather than storing an empty
        // value, so `std.sys.setenv(name, "")` unsets `name` on Windows (POSIX keeps it set,
        // empty). The stdlib docstring states this; a non-empty sentinel is required to
        // distinguish set-empty from unset portably.
        if self.target.is_windows() {
            out.push_str(
                r#"define fastcc i64 @__archx_sys_env_set(%ArchxStr %name, %ArchxStr %value, i1 %overwrite) {
entry:
  %nbuf = alloca [4096 x i8], align 1
  %vbuf = alloca [8192 x i8], align 1
  %nsp = alloca [16 x i8], align 8
  %vsp = alloca [16 x i8], align 8
  %nparts = call fastcc { ptr, i64 } @__archx_sys_str_parts(%ArchxStr %name, ptr %nsp)
  %np = extractvalue { ptr, i64 } %nparts, 0
  %nl = extractvalue { ptr, i64 } %nparts, 1
  %vparts = call fastcc { ptr, i64 } @__archx_sys_str_parts(%ArchxStr %value, ptr %vsp)
  %vp = extractvalue { ptr, i64 } %vparts, 0
  %vl = extractvalue { ptr, i64 } %vparts, 1
  %nok = icmp ult i64 %nl, 4096
  %vok = icmp ult i64 %vl, 8192
  %ok = and i1 %nok, %vok
  br i1 %ok, label %copy, label %fail
copy:
  call void @llvm.memcpy.p0.p0.i64(ptr %nbuf, ptr %np, i64 %nl, i1 false)
  %nnul = getelementptr inbounds i8, ptr %nbuf, i64 %nl
  store i8 0, ptr %nnul, align 1
  call void @llvm.memcpy.p0.p0.i64(ptr %vbuf, ptr %vp, i64 %vl, i1 false)
  %vnul = getelementptr inbounds i8, ptr %vbuf, i64 %vl
  store i8 0, ptr %vnul, align 1
  %rc = call i32 @_putenv_s(ptr %nbuf, ptr %vbuf)
  %rc64 = sext i32 %rc to i64
  ret i64 %rc64
fail:
  ret i64 -1
}

define fastcc i64 @__archx_sys_env_unset(%ArchxStr %name) {
entry:
  %nbuf = alloca [4097 x i8], align 1
  %nsp = alloca [16 x i8], align 8
  %nparts = call fastcc { ptr, i64 } @__archx_sys_str_parts(%ArchxStr %name, ptr %nsp)
  %np = extractvalue { ptr, i64 } %nparts, 0
  %nl = extractvalue { ptr, i64 } %nparts, 1
  %nok = icmp ult i64 %nl, 4096
  br i1 %nok, label %copy, label %fail
copy:
  call void @llvm.memcpy.p0.p0.i64(ptr %nbuf, ptr %np, i64 %nl, i1 false)
  ; `_putenv("NAME=")` removes `NAME` on Windows: append `=\0`.
  %eq = getelementptr inbounds i8, ptr %nbuf, i64 %nl
  store i8 61, ptr %eq, align 1
  %nnul = getelementptr inbounds i8, ptr %nbuf, i64 %nl
  %nnul1 = getelementptr inbounds i8, ptr %nnul, i64 1
  store i8 0, ptr %nnul1, align 1
  %rc = call i32 @_putenv(ptr %nbuf)
  %rc64 = sext i32 %rc to i64
  ret i64 %rc64
fail:
  ret i64 -1
}

"#,
            );
        } else {
            out.push_str(
                r#"define fastcc i64 @__archx_sys_env_set(%ArchxStr %name, %ArchxStr %value, i1 %overwrite) {
entry:
  %nbuf = alloca [4096 x i8], align 1
  %vbuf = alloca [8192 x i8], align 1
  %nsp = alloca [16 x i8], align 8
  %vsp = alloca [16 x i8], align 8
  %nparts = call fastcc { ptr, i64 } @__archx_sys_str_parts(%ArchxStr %name, ptr %nsp)
  %np = extractvalue { ptr, i64 } %nparts, 0
  %nl = extractvalue { ptr, i64 } %nparts, 1
  %vparts = call fastcc { ptr, i64 } @__archx_sys_str_parts(%ArchxStr %value, ptr %vsp)
  %vp = extractvalue { ptr, i64 } %vparts, 0
  %vl = extractvalue { ptr, i64 } %vparts, 1
  %nok = icmp ult i64 %nl, 4096
  %vok = icmp ult i64 %vl, 8192
  %ok = and i1 %nok, %vok
  br i1 %ok, label %copy, label %fail
copy:
  call void @llvm.memcpy.p0.p0.i64(ptr %nbuf, ptr %np, i64 %nl, i1 false)
  %nnul = getelementptr inbounds i8, ptr %nbuf, i64 %nl
  store i8 0, ptr %nnul, align 1
  call void @llvm.memcpy.p0.p0.i64(ptr %vbuf, ptr %vp, i64 %vl, i1 false)
  %vnul = getelementptr inbounds i8, ptr %vbuf, i64 %vl
  store i8 0, ptr %vnul, align 1
  %o32 = zext i1 %overwrite to i32
  %rc = call i32 @setenv(ptr %nbuf, ptr %vbuf, i32 %o32)
  %rc64 = sext i32 %rc to i64
  ret i64 %rc64
fail:
  ret i64 -1
}

define fastcc i64 @__archx_sys_env_unset(%ArchxStr %name) {
entry:
  %nbuf = alloca [4096 x i8], align 1
  %nsp = alloca [16 x i8], align 8
  %nparts = call fastcc { ptr, i64 } @__archx_sys_str_parts(%ArchxStr %name, ptr %nsp)
  %np = extractvalue { ptr, i64 } %nparts, 0
  %nl = extractvalue { ptr, i64 } %nparts, 1
  %nok = icmp ult i64 %nl, 4096
  br i1 %nok, label %copy, label %fail
copy:
  call void @llvm.memcpy.p0.p0.i64(ptr %nbuf, ptr %np, i64 %nl, i1 false)
  %nnul = getelementptr inbounds i8, ptr %nbuf, i64 %nl
  store i8 0, ptr %nnul, align 1
  %rc = call i32 @unsetenv(ptr %nbuf)
  %rc64 = sext i32 %rc to i64
  ret i64 %rc64
fail:
  ret i64 -1
}

"#,
            );
        }

        // Process exit. `exit` runs atexit handlers and flushes stdio; `abort` does not. The abort
        // code is 134 (128 + SIGABRT) so a shell sees the conventional signal-derived status.
        out.push_str(
            r#"define fastcc void @__archx_sys_exit(i64 %code) {
entry:
  %c32 = trunc i64 %code to i32
  call void @exit(i32 %c32)
  unreachable
}

define fastcc void @__archx_sys_abort() {
entry:
  call void @exit(i32 134)
  unreachable
}

"#,
        );

        // Platform, chosen by the selected `--target` so a cross-compiled module reports its
        // target consistently. Emitted as a global constant the wrapper reads.
        let platform = self.target.platform_name();
        let plen = platform.len();
        out.push_str(&format!(
            "@__archx_sys_platform_bytes = private constant [{plen} x i8] c\"{platform}\"\n\n"
        ));
        out.push_str(
            r#"define fastcc %ArchxStr @__archx_sys_platform() {
entry:
  %s = call fastcc %ArchxStr @archx_str_from_slice(ptr @__archx_sys_platform_bytes, i64 "#,
        );
        out.push_str(&format!("{plen}"));
        out.push_str(
            r#", ptr null)
  ret %ArchxStr %s
}

"#,
        );
    }
}
