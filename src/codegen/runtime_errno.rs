//! AX-064: shared errno plumbing and canonical I/O error-kind mapping for the `std.fs` and
//! `std.io` runtime IR.
//!
//! The host's raw `errno` numbers are not portable (for example `EAGAIN` is 11 on Linux/Windows
//! but 35 on macOS, and `ENAMETOOLONG` is 36/38/63). The runtime therefore keeps the raw errno
//! surface unchanged for the legacy sentinel APIs (`errno()` / `strerror()`) and adds a small
//! target-selected mapper from the host number to a stable canonical kind tag. `std.fs` and
//! `std.io` Archx wrappers translate that tag into the public `IoError` enum, preserving the raw
//! number in `IoError.Other(code)` when no portable category applies.
//!
//! The mapper is pure integer arithmetic (`switch`), emitted only in the module that owns the
//! runtime object. The helpers use the platform's thread-local errno accessor:
//! POSIX `__errno_location`, macOS `__error`, and Windows UCRT `_errno`.

use std::fmt::Write as _;

use super::*;

/// Canonical kind tags returned by `@__archx_*_error_kind(code)`. Keep in sync with
/// `stdlib/fs.archx.lang`'s `error_from_errno` mapping.
pub(super) const KIND_NOT_FOUND: i64 = 1;
pub(super) const KIND_PERMISSION_DENIED: i64 = 2;
pub(super) const KIND_ALREADY_EXISTS: i64 = 3;
pub(super) const KIND_INVALID_INPUT: i64 = 4;
pub(super) const KIND_INVALID_HANDLE: i64 = 5;
pub(super) const KIND_NOT_A_DIRECTORY: i64 = 6;
pub(super) const KIND_IS_A_DIRECTORY: i64 = 7;
pub(super) const KIND_DIRECTORY_NOT_EMPTY: i64 = 8;
pub(super) const KIND_READ_ONLY_FILESYSTEM: i64 = 9;
pub(super) const KIND_NO_SPACE: i64 = 10;
pub(super) const KIND_FILE_TOO_LARGE: i64 = 11;
pub(super) const KIND_TOO_MANY_OPEN_FILES: i64 = 12;
pub(super) const KIND_FILENAME_TOO_LONG: i64 = 13;
pub(super) const KIND_BROKEN_PIPE: i64 = 14;
pub(super) const KIND_INTERRUPTED: i64 = 15;
pub(super) const KIND_WOULD_BLOCK: i64 = 16;
pub(super) const KIND_TIMED_OUT: i64 = 17;
pub(super) const KIND_UNSUPPORTED: i64 = 18;
pub(super) const KIND_OUT_OF_MEMORY: i64 = 19;
pub(super) const KIND_BUSY: i64 = 20;
pub(super) const KIND_CROSSES_DEVICES: i64 = 21;

/// Generic I/O failure fallback (`EIO` is 5 on Linux, macOS, and Windows UCRT). Used only when a
/// libc call reports failure without setting errno.
pub(super) const ERRNO_EIO: i32 = 5;

impl Codegen {
    /// Name of the libc function returning a pointer to the thread-local errno cell for the
    /// selected target.
    pub(super) fn errno_accessor(&self) -> &'static str {
        if self.target.is_macos() {
            "__error"
        } else if self.target.is_windows() {
            "_errno"
        } else {
            "__errno_location"
        }
    }

    /// `ENAMETOOLONG` for the selected target (Linux 36, Windows UCRT 38, macOS 63).
    pub(super) fn errno_nametoolong(&self) -> i32 {
        if self.target.is_windows() {
            38
        } else if self.target.is_macos() {
            63
        } else {
            36
        }
    }

    /// Declare the platform's errno accessor. Safe to call once per module runtime object.
    pub(super) fn emit_errno_decl(&self, out: &mut String) {
        let accessor = self.errno_accessor();
        let _ = writeln!(out, "declare ptr @{accessor}() nounwind");
    }

    /// Emit the private `__archx_<prefix>_errno_*` helpers: `read`, `clear`, `set`, and `ensure`
    /// (which stores `EIO` only when errno is currently zero).
    pub(super) fn emit_errno_helpers(&self, out: &mut String, prefix: &str) {
        let accessor = self.errno_accessor();
        let _ = write!(
            out,
            r#"define private fastcc i32 @__archx_{prefix}_errno_read() {{
entry:
  %p = call ptr @{accessor}()
  %v = load i32, ptr %p, align 4
  ret i32 %v
}}

define private fastcc void @__archx_{prefix}_errno_clear() {{
entry:
  %p = call ptr @{accessor}()
  store i32 0, ptr %p, align 4
  ret void
}}

define private fastcc void @__archx_{prefix}_errno_set(i32 %v) {{
entry:
  %p = call ptr @{accessor}()
  store i32 %v, ptr %p, align 4
  ret void
}}

define private fastcc void @__archx_{prefix}_errno_ensure() {{
entry:
  %p = call ptr @{accessor}()
  %v = load i32, ptr %p, align 4
  %zero = icmp eq i32 %v, 0
  br i1 %zero, label %set, label %done
set:
  store i32 {ERRNO_EIO}, ptr %p, align 4
  br label %done
done:
  ret void
}}

"#
        );
    }

    /// Emit `@__archx_<prefix>_error_kind(code) -> i64`, a deterministic switch from the selected
    /// target's raw errno numbers to the canonical tags above. Unknown codes return 0 (`Other`).
    pub(super) fn emit_error_kind(&self, out: &mut String, prefix: &str) {
        let table = errno_kind_table(&self.target);
        let _ = writeln!(
            out,
            "define fastcc i64 @__archx_{prefix}_error_kind(i64 %code) {{"
        );
        out.push_str("entry:\n  switch i64 %code, label %other [\n");
        for (errno, kind) in table {
            let _ = writeln!(out, "    i64 {errno}, label %kind_{kind}");
        }
        out.push_str("  ]\nother:\n  ret i64 0\n");
        let mut kinds: Vec<i64> = table.iter().map(|(_, k)| *k).collect();
        kinds.sort_unstable();
        kinds.dedup();
        for kind in kinds {
            let _ = writeln!(out, "kind_{kind}:\n  ret i64 {kind}");
        }
        out.push_str("}\n\n");
    }
}

/// The portable errno categories for each target OS, sorted by raw errno. Values are taken from
/// the host C headers / target ABI (Linux asm-generic, Darwin errno.h, Windows UCRT errno.h).
fn errno_kind_table(target: &crate::target::Target) -> &'static [(i32, i64)] {
    if target.is_windows() {
        WINDOWS_ERRNO_KINDS
    } else if target.is_macos() {
        MACOS_ERRNO_KINDS
    } else {
        LINUX_ERRNO_KINDS
    }
}

const LINUX_ERRNO_KINDS: &[(i32, i64)] = &[
    (1, KIND_PERMISSION_DENIED),      // EPERM
    (2, KIND_NOT_FOUND),              // ENOENT
    (4, KIND_INTERRUPTED),            // EINTR
    (9, KIND_INVALID_HANDLE),         // EBADF
    (11, KIND_WOULD_BLOCK),           // EAGAIN / EWOULDBLOCK
    (12, KIND_OUT_OF_MEMORY),         // ENOMEM
    (13, KIND_PERMISSION_DENIED),     // EACCES
    (16, KIND_BUSY),                  // EBUSY
    (17, KIND_ALREADY_EXISTS),        // EEXIST
    (18, KIND_CROSSES_DEVICES),       // EXDEV
    (20, KIND_NOT_A_DIRECTORY),       // ENOTDIR
    (21, KIND_IS_A_DIRECTORY),        // EISDIR
    (22, KIND_INVALID_INPUT),         // EINVAL
    (23, KIND_TOO_MANY_OPEN_FILES),   // ENFILE
    (24, KIND_TOO_MANY_OPEN_FILES),   // EMFILE
    (27, KIND_FILE_TOO_LARGE),        // EFBIG
    (28, KIND_NO_SPACE),              // ENOSPC
    (30, KIND_READ_ONLY_FILESYSTEM),  // EROFS
    (32, KIND_BROKEN_PIPE),           // EPIPE
    (36, KIND_FILENAME_TOO_LONG),     // ENAMETOOLONG
    (38, KIND_UNSUPPORTED),           // ENOSYS
    (39, KIND_DIRECTORY_NOT_EMPTY),   // ENOTEMPTY
    (95, KIND_UNSUPPORTED),           // EOPNOTSUPP / ENOTSUP
    (110, KIND_TIMED_OUT),            // ETIMEDOUT
];

const MACOS_ERRNO_KINDS: &[(i32, i64)] = &[
    (1, KIND_PERMISSION_DENIED),      // EPERM
    (2, KIND_NOT_FOUND),              // ENOENT
    (4, KIND_INTERRUPTED),            // EINTR
    (9, KIND_INVALID_HANDLE),         // EBADF
    (12, KIND_OUT_OF_MEMORY),         // ENOMEM
    (13, KIND_PERMISSION_DENIED),     // EACCES
    (16, KIND_BUSY),                  // EBUSY
    (17, KIND_ALREADY_EXISTS),        // EEXIST
    (18, KIND_CROSSES_DEVICES),       // EXDEV
    (20, KIND_NOT_A_DIRECTORY),       // ENOTDIR
    (21, KIND_IS_A_DIRECTORY),        // EISDIR
    (22, KIND_INVALID_INPUT),         // EINVAL
    (23, KIND_TOO_MANY_OPEN_FILES),   // ENFILE
    (24, KIND_TOO_MANY_OPEN_FILES),   // EMFILE
    (27, KIND_FILE_TOO_LARGE),        // EFBIG
    (28, KIND_NO_SPACE),              // ENOSPC
    (30, KIND_READ_ONLY_FILESYSTEM),  // EROFS
    (32, KIND_BROKEN_PIPE),           // EPIPE
    (35, KIND_WOULD_BLOCK),           // EAGAIN / EWOULDBLOCK
    (45, KIND_UNSUPPORTED),           // ENOTSUP
    (60, KIND_TIMED_OUT),             // ETIMEDOUT
    (63, KIND_FILENAME_TOO_LONG),     // ENAMETOOLONG
    (66, KIND_DIRECTORY_NOT_EMPTY),   // ENOTEMPTY
    (78, KIND_UNSUPPORTED),           // ENOSYS
    (102, KIND_UNSUPPORTED),          // EOPNOTSUPP
];

const WINDOWS_ERRNO_KINDS: &[(i32, i64)] = &[
    (1, KIND_PERMISSION_DENIED),      // EPERM
    (2, KIND_NOT_FOUND),              // ENOENT
    (4, KIND_INTERRUPTED),            // EINTR
    (9, KIND_INVALID_HANDLE),         // EBADF
    (11, KIND_WOULD_BLOCK),           // EAGAIN
    (12, KIND_OUT_OF_MEMORY),         // ENOMEM
    (13, KIND_PERMISSION_DENIED),     // EACCES
    (16, KIND_BUSY),                  // EBUSY
    (17, KIND_ALREADY_EXISTS),        // EEXIST
    (18, KIND_CROSSES_DEVICES),       // EXDEV
    (20, KIND_NOT_A_DIRECTORY),       // ENOTDIR
    (21, KIND_IS_A_DIRECTORY),        // EISDIR
    (22, KIND_INVALID_INPUT),         // EINVAL
    (23, KIND_TOO_MANY_OPEN_FILES),   // ENFILE
    (24, KIND_TOO_MANY_OPEN_FILES),   // EMFILE
    (27, KIND_FILE_TOO_LARGE),        // EFBIG
    (28, KIND_NO_SPACE),              // ENOSPC
    (30, KIND_READ_ONLY_FILESYSTEM),  // EROFS
    (32, KIND_BROKEN_PIPE),           // EPIPE
    (38, KIND_FILENAME_TOO_LONG),     // ENAMETOOLONG
    (40, KIND_UNSUPPORTED),           // ENOSYS
    (41, KIND_DIRECTORY_NOT_EMPTY),   // ENOTEMPTY
    (129, KIND_UNSUPPORTED),          // ENOTSUP
    (130, KIND_UNSUPPORTED),          // EOPNOTSUPP
    (138, KIND_TIMED_OUT),            // ETIMEDOUT
    (140, KIND_WOULD_BLOCK),          // EWOULDBLOCK
];
