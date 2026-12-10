//! Toolchain glue: clang discovery, object compilation, linking, LTO bitcode, temp IR
//! files, and running the compiled output. Types (`CompileOptions`, `DriverError`,
//! `DriverResult`, `LtoMode`) live in the crate root; this module is a child of it.
use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::Ordering;

use super::*;

/// Compiles one module's IR to an object file in the cache — or reuses the cached object when
/// the key (transitive-closure source hash + opt level) already has one (AX-012: a rebuild is
/// byte-stable, so a cache hit is safe). A failed compile never leaves a partial object behind.
pub(super) fn compile_object(
    module: &resolve::ResolvedModule,
    ir: &str,
    cache_key: &str,
    options: &CompileOptions,
) -> DriverResult<PathBuf> {
    let cache_dir = module
        .path
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".archx-obj")
        .join(module.dotted.replace('.', "/"))
        // AX-035: the LTO mode joins the opt level in the cache path — a bitcode object and a
        // finished object for the same source must never be mistaken for one another.
        .join(format!(
            "{}{}",
            options.opt_level.trim_start_matches('-'),
            options.lto.cache_suffix()
        ));
    fs::create_dir_all(&cache_dir).map_err(|error| {
        DriverError::new(
            error_codes::Code::TemporaryFileFailed,
            format!(
                "failed to create the object cache `{}`: {error}",
                cache_dir.display()
            ),
        )
    })?;
    let object = cache_dir.join(format!("{cache_key}.o"));
    if object.is_file() {
        return Ok(object); // AX-033: an unchanged module reuses its object byte-for-byte.
    }

    let clang = find_clang().ok_or_else(|| {
        DriverError::new(
            error_codes::Code::ToolchainFailed,
            "no `clang` found. Archx emits LLVM IR and uses clang to compile it.\n\
             Install clang (for example `apt install clang` or `brew install llvm`) and make sure it is on PATH,\n\
             or set ARCHX_CC=/path/to/clang.",
        )
    })?;
    let ir_path = write_exclusive_temp_ir(ir)
        .map_err(|message| DriverError::new(error_codes::Code::TemporaryFileFailed, message))?;
    let mut compile = Command::new(&clang);
    compile
        .arg(&ir_path)
        .arg(&options.opt_level)
        .arg("-ffp-contract=off")
        .arg("-Wno-override-module");
    if options.lto.enabled() {
        // AX-035: emit a bitcode object so the link step's LTO pipeline can see this module.
        compile.arg(options.lto.clang_flag());
    }
    let status = compile.arg("-c").arg("-o").arg(&object).status();
    let _ = fs::remove_file(&ir_path);
    match status {
        Ok(status) if status.success() => Ok(object),
        Ok(_) => {
            let _ = fs::remove_file(&object); // never cache a partial object
            Err(DriverError::new(
                error_codes::Code::ToolchainFailed,
                format!("clang failed to compile module `{}`", module.dotted),
            ))
        }
        Err(error) => Err(DriverError::new(
            error_codes::Code::ToolchainFailed,
            format!("failed to run `{}`: {error}", clang.display()),
        )),
    }
}

/// One link step for the graph's objects — the same flags the single-file path passes, with the
/// objects in topological order (AX-012). Under `--lto` (AX-035) the objects are bitcode and the
/// flag goes to the link too: clang then drives the linker through its LTO pipeline. That needs a
/// bitcode-aware linker — `lld` on ELF and COFF (`-fuse-ld=lld`); Apple's ld64 does LTO natively.
pub(super) fn link_objects(objects: &[PathBuf], output: &Path, options: &CompileOptions) -> Result<(), ()> {
    let clang = find_clang().ok_or(())?;
    let mut cmd = Command::new(&clang);
    for object in objects {
        cmd.arg(object);
    }
    cmd.arg(&options.opt_level)
        .arg("-ffp-contract=off")
        .arg("-Wno-override-module");
    if options.lto.enabled() {
        cmd.arg(options.lto.clang_flag());
        if !cfg!(target_os = "macos") {
            cmd.arg("-fuse-ld=lld");
        }
    }
    cmd.arg("-o").arg(output);
    if cfg!(windows) && clang_uses_msvc_target(&clang) {
        cmd.arg("-llegacy_stdio_definitions");
    } else if !cfg!(windows) {
        cmd.arg("-lm");
    }
    match cmd.status() {
        Ok(status) if status.success() => Ok(()),
        _ => Err(()),
    }
}

/// The message for a failed link, with the one remedy a missing-LTO-linker failure needs (AX-035).
pub(super) fn link_failure_message(options: &CompileOptions, base: &str) -> String {
    if options.lto.enabled() {
        format!(
            "{base} — an LTO link needs a bitcode-aware linker: install `lld` (Linux) or LLVM's `lld-link` (Windows), or build with --lto=off"
        )
    } else {
        base.to_string()
    }
}

/// A fresh, almost-certainly-unique temp path with the given extension (the extension matters:
/// clang decides that a `.bc` input is LLVM bitcode from the name). The counterpart of
/// `write_exclusive_temp_ir` for files clang *writes* rather than reads.
pub(super) fn fresh_temp_path(extension: &str) -> PathBuf {
    let pid = std::process::id();
    let seq = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    env::temp_dir().join(format!("archx-{pid}-{seq}.{extension}"))
}

/// AX-035: compiles one module's IR to a temporary *bitcode* object (the `--lto` single-file
/// path), returning the object path; the caller deletes it after the link. The graph path's
/// equivalent is `compile_object`, which caches; a single-file build has nothing to cache against.
pub(super) fn compile_ir_to_temp_lto_object(
    clang: &Path,
    ir: &str,
    options: &CompileOptions,
) -> DriverResult<PathBuf> {
    let ir_path = write_exclusive_temp_ir(ir)
        .map_err(|message| DriverError::new(error_codes::Code::TemporaryFileFailed, message))?;
    let object = fresh_temp_path("o");
    let status = Command::new(clang)
        .arg(&ir_path)
        .arg(&options.opt_level)
        .arg(options.lto.clang_flag())
        .arg("-ffp-contract=off")
        .arg("-Wno-override-module")
        .arg("-c")
        .arg("-o")
        .arg(&object)
        .status();
    let _ = fs::remove_file(&ir_path);
    match status {
        Ok(status) if status.success() => Ok(object),
        Ok(_) => {
            let _ = fs::remove_file(&object);
            Err(DriverError::new(
                error_codes::Code::ToolchainFailed,
                "clang failed to compile generated LLVM IR",
            ))
        }
        Err(error) => Err(DriverError::new(
            error_codes::Code::ToolchainFailed,
            format!("failed to run `{}`: {error}", clang.display()),
        )),
    }
}

/// AX-035 acceptance artifact: writes the post-LTO optimized module as textual IR to
/// `<output>.opt.ll`.
///
/// Mechanism: a second link of the same bitcode objects with lld's "emit the LTO result as IR
/// instead of a finished binary" switch (`--lto-emit-llvm`), then `clang -S -emit-llvm`
/// disassembles that bitcode — the same way CI's `ci/out/*.opt.ll` files are produced.
///
/// Platform honesty: only ld.lld (ELF) implements the switch — Apple's ld64 has no equivalent,
/// and lld-link *ignores* `--lto-emit-llvm` (verified on the CI runner: it warns "ignoring
/// unknown argument" and links a normal PE, which the disassembler then rightly rejects). On
/// both the flag fails with an explicit toolchain error instead of silently skipping the
/// artifact; the `--lto` build itself works on all three OSes.
pub(super) fn write_opt_ll(
    clang: &Path,
    objects: &[PathBuf],
    output: &Path,
    options: &CompileOptions,
) -> DriverResult<()> {
    if cfg!(target_os = "macos") || cfg!(windows) {
        return Err(DriverError::new(
            error_codes::Code::ToolchainFailed,
            "--emit-opt-ir needs ld.lld to emit the post-LTO module (`--lto-emit-llvm`); Apple's \
             ld64 has no equivalent and lld-link ignores the switch. The --lto build itself works \
             here — build with --emit-opt-ir on Linux for the .opt.ll artifact",
        ));
    }
    let bitcode = fresh_temp_path("bc");
    let mut cmd = Command::new(clang);
    for object in objects {
        cmd.arg(object);
    }
    cmd.arg(options.lto.clang_flag())
        .arg("-Wno-override-module")
        .arg("-Wl,--lto-emit-llvm")
        .arg("-o")
        .arg(&bitcode);
    // The macOS early-return above makes this unconditional: the emit-LLVM switch only exists on
    // lld, so the link must use it (ld.lld on ELF, lld-link on COFF).
    cmd.arg("-fuse-ld=lld");
    let linked = cmd.status();
    if !matches!(linked, Ok(status) if status.success()) {
        let _ = fs::remove_file(&bitcode);
        return Err(DriverError::new(
            error_codes::Code::ToolchainFailed,
            "the linker refused to emit the post-LTO module (the emit-LLVM switch requires lld; \
             check that `ld.lld` is installed)",
        ));
    }
    let mut opt_ll = output.to_path_buf();
    opt_ll.set_extension("opt.ll"); // `app` or `app.exe` -> `app.opt.ll`
    let disassembled = Command::new(clang)
        .arg("-S")
        .arg("-emit-llvm")
        .arg(&bitcode)
        .arg("-o")
        .arg(&opt_ll)
        .status();
    let _ = fs::remove_file(&bitcode);
    match disassembled {
        Ok(status) if status.success() => {
            println!("wrote `{}`", opt_ll.display());
            Ok(())
        }
        _ => Err(DriverError::new(
            error_codes::Code::ToolchainFailed,
            "clang failed to disassemble the post-LTO bitcode",
        )),
    }
}

/// Runs a freshly compiled binary (`--run`), exactly like the single-file path.
pub(super) fn run_compiled_output(input: &Path, output: &Path, run: bool) -> DriverResult<i32> {
    if run {
        let run_path = if output.parent().map_or(true, |p| p.as_os_str().is_empty()) {
            PathBuf::from(".").join(output)
        } else {
            output.to_path_buf()
        };
        let status = Command::new(&run_path)
            .status()
            .map_err(|error| {
                DriverError::new(
                    error_codes::Code::ToolchainFailed,
                    format!("failed to run `{}`: {error}", run_path.display()),
                )
            })?;
        return Ok(status.code().unwrap_or(0));
    }
    println!("compiled `{}` -> `{}`", input.display(), output.display());
    Ok(0)
}

pub(super) fn write_exclusive_temp_ir(ir: &str) -> Result<PathBuf, String> {
    let dir = env::temp_dir();
    let pid = std::process::id();
    for attempt in 0..1024u64 {
        let seq = TMP_COUNTER.fetch_add(1, Ordering::Relaxed) + attempt;
        let candidate = dir.join(format!("archx-{pid}-{seq}.ll"));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(mut file) => {
                if let Err(err) = file.write_all(ir.as_bytes()) {
                    let _ = fs::remove_file(&candidate);
                    return Err(format!(
                        "cannot write temporary IR `{}`: {err}",
                        candidate.display()
                    ));
                }
                return Ok(candidate);
            }
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(err) => {
                return Err(format!(
                    "cannot create temporary IR `{}`: {err}",
                    candidate.display()
                ));
            }
        }
    }
    Err("failed to allocate unique temporary `.ll` file".to_string())
}

pub(super) fn find_clang() -> Option<PathBuf> {
    if let Ok(path) = env::var("ARCHX_CC") {
        if !path.is_empty() {
            return Some(PathBuf::from(path));
        }
    }

    for name in [
        "clang",
        "clang-21",
        "clang-20",
        "clang-19",
        "clang-18",
        "clang-17",
        "clang-16",
        "clang-15",
    ] {
        if let Ok(output) = Command::new(name).arg("--version").output() {
            if output.status.success() {
                return Some(PathBuf::from(name));
            }
        }
    }

    if cfg!(windows) {
        let win_llvm = PathBuf::from(r"C:\Program Files\LLVM\bin\clang.exe");
        if win_llvm.is_file() {
            return Some(win_llvm);
        }
    }

    None
}

pub(super) fn clang_uses_msvc_target(clang: &Path) -> bool {
    Command::new(clang)
        .arg("--version")
        .output()
        .map(|out| String::from_utf8_lossy(&out.stdout).contains("windows-msvc"))
        .unwrap_or(false)
}

