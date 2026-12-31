# I/O Error Codes (AX-064)

`std.fs` and `std.io` share one portable error enum, `IoError`, exported from `std.fs`:

```text
NotFound              PermissionDenied      AlreadyExists
InvalidInput          InvalidHandle         NotADirectory
IsADirectory          DirectoryNotEmpty     ReadOnlyFilesystem
NoSpace               FileTooLarge          TooManyOpenFiles
FilenameTooLong       BrokenPipe            Interrupted
WouldBlock            TimedOut              Unsupported
OutOfMemory           Busy                  CrossesDevices
Other(code: int)
```

`Other(code)` preserves the host's raw errno when no portable category applies.

## API

The compatibility sentinel API is unchanged (`false` / `-1` / `0` / `""` plus `errno()` /
`strerror(code)`), so existing native and compat-dialect callers keep working.

Native code can use the `Result[T, IoError]` layer:

| Module | Functions |
|---|---|
| `std.fs` | `error_from_errno`, `last_error`, `try_exists`, `try_remove`, `try_read_text`, `try_write_text`, `try_append_text`, `try_open_read`, `try_open_write`, `try_open_append`, `try_close`, `try_write`, `try_read`, `try_flush`, `try_cwd`, `try_list_dir` |
| `std.io` | `errno`, `strerror`, `error_from_errno`, `last_error`, `try_write`, `try_writeln`, `try_flush`, `try_set_buffer`, `try_read`, `try_read_all`, `try_read_line_from`, `try_read_line` |

`std.io` imports `IoError`, `errno`, `strerror`, and `error_from_errno` from `std.fs`, so an
`Err(IoError)` returned by either module composes with `?` without conversion. Import
`IoError` from `std.fs` when naming/matching the type explicitly.

Reading a missing file:

```python
from std.fs import IoError, try_read_text

match try_read_text("missing.txt"):
    case Ok(body):
        print(len(body))
    case Err(IoError.NotFound):
        print("missing")
    case Err(_):
        print("other")
```

`try_read` / `try_read_all` / `try_read_line_from` return `Ok("")` for a clean end-of-file and
`Err(...)` for a host read failure or invalid handle. Negative counts return
`Err(InvalidInput)`; handle `0` returns `Err(InvalidHandle)`.

## Mapping and portability

The runtime emits a per-target `switch` from the host's raw errno number to a canonical kind
tag (`src/codegen/runtime_errno.rs`); the `std.fs` Archx mapping turns the tag into `IoError`.
The errno cell accessor is target-selected: `_errno` on Windows, `__error` on macOS, and
`__errno_location` on Linux. `ENAMETOOLONG` is likewise set to 38 (Windows), 63 (macOS), or
36 (Linux), and short writes/failures that leave errno at zero normalize to `EIO` (5).

Target-specific table differences include `EAGAIN`/`EWOULDBLOCK` (Linux 11, Windows 11/140,
macOS 35), `ETIMEDOUT` (Linux 110, Windows 138, macOS 60), `ENOTEMPTY` (Linux 39, Windows 41,
macOS 66), and `ENAMETOOLONG` (36/38/63).

## Compatibility and limitations

* `Result` and `?` are native-dialect features; compat callers continue to use the sentinel
  API (covered by `tests/io_errors.rs::compat_dialect_sentinel_apis_are_unchanged`).
* `std.fs.list_dir` / `try_list_dir` remain the documented empty-list stub on Windows
  (`try_list_dir` returns `Ok([])` there); POSIX returns the real entries or `Err(IoError)`.
* Kernel-reported categories are only as good as the host libc. `IoError.Other(code)` is the
  lossless fallback when a platform reports a code outside the table or a failure without an
  errno (normalized to `Other(5)` where detected).
