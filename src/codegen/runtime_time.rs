//! AX-040 (`std.time`): the clock/sleep runtime behind `stdlib/time.archx.lang`.
//!
//! This file owns the part of `std.time` that cannot be expressed in Archx source — the language
//! has no raw-pointer type — namely the host clock reads, the OS sleep call, and the `time_t` /
//! `struct tm` plumbing for UTC `strftime`. The public surface is plain `int` / `float` / `str`;
//! every pointer stays inside the compiler-emitted IR.
//!
//! ## Platforms
//!
//! * **POSIX (Linux/macOS)**: `clock_gettime(CLOCK_MONOTONIC / CLOCK_REALTIME)` for the clocks,
//!   `nanosleep` for sleeping, and `gmtime` + `strftime` for formatting. `CLOCK_MONOTONIC` is 1 on
//!   Linux and 6 on macOS; `CLOCK_REALTIME` is 0 on both. The `timespec` is `[2 x i64]` on every
//!   64-bit POSIX target we emit for.
//! * **Windows**: `QueryPerformanceCounter`/`QueryPerformanceFrequency` for the monotonic clock,
//!   `GetSystemTimeAsFileTime` (100 ns ticks since 1601) for the wall clock, `Sleep` for sleeping,
//!   and the UCRT `gmtime`/`strftime` for formatting. The QPC conversion splits ticks into whole
//!   seconds and a remainder before scaling, so `ticks * 1e9` can never overflow `i64`.
//!
//! ## Allocations and flags
//!
//! `strftime` is the only intrinsic that returns an `ArchxStr`: the format is copied into a
//! NUL-terminated heap buffer, formatted into a 256-byte stack buffer, and the result is built with
//! `@archx_str_from_slice`; the heap format buffer is always freed. `runtime_py.rs` therefore
//! forces the slice constructor, the string type, and the malloc/free/memcpy/OOM flags for the
//! `std.time` module. `malloc`, `free`, and `llvm.memcpy` are declared once in `runtime.rs`; this
//! file declares only the OS-specific symbols it calls.
//!
//! The definitions appear only in the module that *is* `std.time` (the emitter gates on
//! `self.module == "std.time"`), exactly like the `std.sys`/`std.fs`/`std.math` runtimes. Return
//! types match the injected signatures in `inject_time_intrinsics` exactly (`i64` for `int`,
//! `%ArchxStr` for `str`, `void` for `void`).

use super::*;

impl Codegen {
    /// Emits the `__archx_time_*` intrinsics that back `stdlib/time.archx.lang`: the clock reads
    /// (`monotonic_ns`, `realtime_ns`), the sleep primitive, and UTC `strftime`.
    pub(super) fn emit_time_runtime(&self, out: &mut String) {
        // `gmtime`/`strftime` are shared by the POSIX libc and the Windows UCRT, so their declares
        // are emitted once for both paths.
        out.push_str("declare ptr @gmtime(ptr) nounwind\n");
        out.push_str("declare i64 @strftime(ptr, i64, ptr, ptr) nounwind\n");

        if self.target.is_windows() {
            self.emit_time_windows_clocks(out);
        } else {
            self.emit_time_posix_clocks(out);
        }

        // Materialise an ArchxStr as a NUL-terminated C string in a fresh heap block. Short strings
        // (<= 12 bytes) are unpacked into a stack scratch buffer that only lives for this call;
        // the result buffer is heap-allocated so the caller can free it after `strftime`. The
        // 4096-byte cap rejects an oversized format (returning null, which the caller maps to the
        // empty string) rather than truncating it.
        out.push_str(
            r#"define private fastcc ptr @__archx_time_cstr(%ArchxStr %s) {
entry:
  %tmp = alloca [16 x i8], align 8
  %w0 = extractvalue %ArchxStr %s, 0
  %w1 = extractvalue %ArchxStr %s, 1
  %len = and i64 %w0, 4294967295
  %short = icmp ule i64 %len, 12
  br i1 %short, label %short_path, label %long_path
short_path:
  store i64 %w0, ptr %tmp, align 8
  %t8 = getelementptr inbounds i8, ptr %tmp, i64 8
  store i64 %w1, ptr %t8, align 8
  %sdata = getelementptr inbounds i8, ptr %tmp, i64 4
  br label %have
long_path:
  %raw = and i64 %w1, -4
  %lptr = inttoptr i64 %raw to ptr
  br label %have
have:
  %src = phi ptr [ %sdata, %short_path ], [ %lptr, %long_path ]
  %fits = icmp ult i64 %len, 4096
  br i1 %fits, label %copy, label %bad
copy:
  %cap = add i64 %len, 1
  %buf = call noalias ptr @malloc(i64 %cap)
  call void @llvm.memcpy.p0.p0.i64(ptr %buf, ptr %src, i64 %len, i1 false)
  %nul = getelementptr inbounds i8, ptr %buf, i64 %len
  store i8 0, ptr %nul, align 1
  ret ptr %buf
bad:
  ret ptr null
}

"#,
        );

        // UTC formatting: `gmtime` fills a static `struct tm` (we only read it through `strftime`
        // immediately, and Archx programs are single-threaded), then `strftime` writes at most 256
        // bytes into the stack buffer. A 0 return from `strftime` (empty format, output too long,
        // or unrepresentable epoch) yields the empty ArchxStr. `cfmt` is freed on every path that
        // allocated it.
        out.push_str(
            r#"define fastcc %ArchxStr @__archx_time_strftime(%ArchxStr %fmt, i64 %epoch) {
entry:
  %tt = alloca i64, align 8
  %buf = alloca [256 x i8], align 1
  %cfmt = call fastcc ptr @__archx_time_cstr(%ArchxStr %fmt)
  %isnull = icmp eq ptr %cfmt, null
  br i1 %isnull, label %empty, label %go
go:
  store i64 %epoch, ptr %tt, align 8
  %tm = call ptr @gmtime(ptr %tt)
  %tmnull = icmp eq ptr %tm, null
  br i1 %tmnull, label %free_empty, label %have_tm
have_tm:
  %n = call i64 @strftime(ptr %buf, i64 256, ptr %cfmt, ptr %tm)
  call void @free(ptr %cfmt)
  %zero = icmp eq i64 %n, 0
  br i1 %zero, label %empty, label %build
build:
  %s = call fastcc %ArchxStr @archx_str_from_slice(ptr %buf, i64 %n, ptr null)
  ret %ArchxStr %s
free_empty:
  call void @free(ptr %cfmt)
  br label %empty
empty:
  ret %ArchxStr zeroinitializer
}

"#,
        );
    }

    /// POSIX clocks: `clock_gettime` into a stack `timespec`, plus `nanosleep`.
    fn emit_time_posix_clocks(&self, out: &mut String) {
        out.push_str("declare i32 @clock_gettime(i32, ptr) nounwind\n");
        out.push_str("declare i32 @nanosleep(ptr, ptr) nounwind\n");

        // CLOCK_REALTIME is 0 on both Linux and macOS; CLOCK_MONOTONIC is 1 on Linux and 6 on
        // macOS (Darwin's historical numbering).
        let monotonic_clock = if self.target.is_macos() { 6 } else { 1 };
        let realtime_clock = 0;

        // Each clock read: seconds * 1e9 + nanoseconds. `clock_gettime` fails only for an invalid
        // clock id, so the failure branch is a defensive 0.
        for (name, clock) in [
            ("__archx_time_monotonic_ns", monotonic_clock),
            ("__archx_time_realtime_ns", realtime_clock),
        ] {
            out.push_str(&format!(
                r#"define fastcc i64 @{name}() {{
entry:
  %ts = alloca [2 x i64], align 8
  %rc = call i32 @clock_gettime(i32 {clock}, ptr %ts)
  %ok = icmp eq i32 %rc, 0
  br i1 %ok, label %have, label %fail
have:
  %secp = getelementptr inbounds [2 x i64], ptr %ts, i64 0, i64 0
  %nsecp = getelementptr inbounds [2 x i64], ptr %ts, i64 0, i64 1
  %sec = load i64, ptr %secp, align 8
  %nsec = load i64, ptr %nsecp, align 8
  %sec_ns = mul i64 %sec, 1000000000
  %ns = add i64 %sec_ns, %nsec
  ret i64 %ns
fail:
  ret i64 0
}}

"#
            ));
        }

        // Sleep: a non-positive request is a no-op; otherwise split into whole seconds and the
        // sub-second remainder for `nanosleep`. The remainder argument is null (no interrupted
        // remainder reported), matching a plain uninterruptible sleep.
        out.push_str(
            r#"define fastcc void @__archx_time_sleep_ns(i64 %ns) {
entry:
  %ts = alloca [2 x i64], align 8
  %pos = icmp sgt i64 %ns, 0
  br i1 %pos, label %go, label %done
go:
  %sec = sdiv i64 %ns, 1000000000
  %nsec = srem i64 %ns, 1000000000
  %secp = getelementptr inbounds [2 x i64], ptr %ts, i64 0, i64 0
  %nsecp = getelementptr inbounds [2 x i64], ptr %ts, i64 0, i64 1
  store i64 %sec, ptr %secp, align 8
  store i64 %nsec, ptr %nsecp, align 8
  %rc = call i32 @nanosleep(ptr %ts, ptr null)
  br label %done
done:
  ret void
}

"#,
        );
    }

    /// Windows clocks: QPC for monotonic time, FILETIME for the wall clock, `Sleep` for sleeping.
    fn emit_time_windows_clocks(&self, out: &mut String) {
        out.push_str("declare i32 @QueryPerformanceCounter(ptr) nounwind\n");
        out.push_str("declare i32 @QueryPerformanceFrequency(ptr) nounwind\n");
        out.push_str("declare void @GetSystemTimeAsFileTime(ptr) nounwind\n");
        out.push_str("declare void @Sleep(i32) nounwind\n");

        // QPC: seconds = ticks / freq, remainder = ticks % freq; nanoseconds = seconds * 1e9 +
        // (remainder * 1e9) / freq. Splitting before scaling keeps `ticks * 1e9` from overflowing
        // i64; the remainder is below `freq` (typically 10 MHz), so `remainder * 1e9` is safe.
        out.push_str(
            r#"define fastcc i64 @__archx_time_monotonic_ns() {
entry:
  %cnt = alloca i64, align 8
  %freq = alloca i64, align 8
  %rc1 = call i32 @QueryPerformanceCounter(ptr %cnt)
  %rc2 = call i32 @QueryPerformanceFrequency(ptr %freq)
  %ticks = load i64, ptr %cnt, align 8
  %f = load i64, ptr %freq, align 8
  %bad = icmp sle i64 %f, 0
  br i1 %bad, label %fail, label %ok
ok:
  %sec = sdiv i64 %ticks, %f
  %rem = srem i64 %ticks, %f
  %sec_ns = mul i64 %sec, 1000000000
  %rem_wide = mul i64 %rem, 1000000000
  %rem_ns = sdiv i64 %rem_wide, %f
  %ns = add i64 %sec_ns, %rem_ns
  ret i64 %ns
fail:
  ret i64 0
}

"#,
        );

        // FILETIME counts 100 ns intervals since 1601-01-01; subtract the Unix-epoch offset
        // (11644473600 seconds = 116444736000000000 ticks) and scale by 100 to get nanoseconds
        // since 1970.
        out.push_str(
            r#"define fastcc i64 @__archx_time_realtime_ns() {
entry:
  %ft = alloca i64, align 8
  call void @GetSystemTimeAsFileTime(ptr %ft)
  %v = load i64, ptr %ft, align 8
  %since_1601 = sub i64 %v, 116444736000000000
  %ns = mul i64 %since_1601, 100
  ret i64 %ns
}

"#,
        );

        // Sleep takes whole milliseconds. A positive sub-millisecond request sleeps for 1 ms (not
        // 0, which would not yield); the millisecond count is clamped to i32::MAX so it can never
        // become the sentinel INFINITE (0xFFFFFFFF).
        out.push_str(
            r#"define fastcc void @__archx_time_sleep_ns(i64 %ns) {
entry:
  %pos = icmp sgt i64 %ns, 0
  br i1 %pos, label %calc, label %done
calc:
  %ms0 = sdiv i64 %ns, 1000000
  %zero = icmp eq i64 %ms0, 0
  %ms1 = select i1 %zero, i64 1, i64 %ms0
  %big = icmp sgt i64 %ms1, 2147483647
  %ms2 = select i1 %big, i64 2147483647, i64 %ms1
  %ms32 = trunc i64 %ms2 to i32
  call void @Sleep(i32 %ms32)
  br label %done
done:
  ret void
}

"#,
        );
    }
}
