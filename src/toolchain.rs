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

/// AX-101: the five built-in build profiles, in `--help` order.
pub(super) const BUILTIN_PROFILES: [&str; 5] = ["debug", "release", "hardened", "pgo", "bolt"];

/// AX-101: whether `name` names one of the built-in profiles (plus AX-098 sanitizer profiles).
pub(super) fn is_builtin_profile(name: &str) -> bool {
    BUILTIN_PROFILES.contains(&name) || crate::sanitizer::Sanitizer::is_profile_name(name)
}

/// AX-101: the validated toolchain defaults a built-in profile contributes to a build.
///
/// Flags are chosen per target because a flag accepted by clang for one architecture is a hard
/// error on another (`-fcf-protection=full` is x86-only) and because the ELF link hardening
/// (`-pie`, RELRO) is meaningless or rejected on PE/Mach-O. Unsafe optimization flags
/// (`-ffast-math`, `-Ofast`, `-march=native`, ...) are deliberately absent.
pub(super) struct BuiltinProfile {
    /// Default optimisation level; a manifest `[profile.<name>] opt` or CLI `-O` may override it.
    pub opt_level: &'static str,
    /// Extra flags passed to every clang compile step (object, temp object, single-file).
    pub compile_flags: Vec<String>,
    /// Extra flags passed to every clang link step.
    pub link_flags: Vec<String>,
    /// Needs instrumented PGO profile data (resolved per target by `--pgo=use`, AX-090).
    pub requires_pgo: bool,
    /// Needs a post-link `llvm-bolt` pass (`-Wl,--emit-relocs` + BOLT).
    pub requires_bolt: bool,
    /// AX-097: IR-level hardening properties emitted by codegen (clang attributes/module flags).
    pub hardening: codegen::Hardening,
}

/// AX-101/AX-097: the default flag set for a built-in profile on `target`.
pub(super) fn builtin_profile(name: &str, target: target::Target) -> Option<BuiltinProfile> {
    match name {
        "debug" => Some(BuiltinProfile {
            opt_level: "-O0",
            // DWARF line info is only emitted once codegen carries debug metadata (AX-105);
            // passing `-g` now is still the right debug default for clang and never changes
            // observable program behaviour.
            compile_flags: vec!["-g".to_string()],
            link_flags: Vec::new(),
            requires_pgo: false,
            requires_bolt: false,
            hardening: codegen::Hardening::default(),
        }),
        "release" => Some(BuiltinProfile {
            // -O2 is the measured safe baseline (docs/OPTIMIZATION_AB.md); -O3 and LTO stay
            // explicit opt-ins (`-O3`, `--lto=thin|full`).
            opt_level: "-O2",
            compile_flags: Vec::new(),
            link_flags: Vec::new(),
            requires_pgo: false,
            requires_bolt: false,
            hardening: codegen::Hardening::default(),
        }),
        "hardened" => {
            // AX-097: the hardened profile is opt-in and target-aware. The IR-visible switches
            // (`sspstrong`, `cf-protection-*`, `probe-stack`, `hidden`, branch protection) are
            // emitted by codegen::Hardening from the same `target`; the clang flags below record
            // the intent in every compile/link command and keep the driver honest about which
            // mechanisms apply where.
            //
            // Deliberately absent:
            // * `-fsanitize=*` / `-fsanitize-minimal-runtime`: Clang's UBSan is a C/C++ frontend
            //   pass; on textual `.ll` input these flags instrument nothing (verified: identical
            //   output with and without them) and the minimal runtime is not available in every
            //   toolchain (the zig wrapper cannot link it on Windows). Archx already lowers every
            //   language `int` operation to trapping checks (AX-002); `Hardening::integer_traps`
            //   records that contract and the proof registry keeps any elided op proven.
            // * `-fstack-protector-strong` / `-fcf-protection=full` / `-fstack-clash-protection`
            //   are accepted on the targets below but do not reach `.ll` input; codegen emits the
            //   effective IR attributes/module flags. They stay on the command line for
            //   diagnostics/toolchain parity.
            // * `-fcf-protection=full` is x86-only and not used by macOS; `-fstack-clash-protection`
            //   is ELF/Linux-only (zig warns it is unused on Windows/macOS); `-mbranch-protection`
            //   is the AArch64 Linux equivalent; `-pie`/RELRO are ELF link properties; Windows PE
            //   defaults to ASLR/NX and macOS defaults to PIE.
            let hardening = codegen::Hardening::hardened(target);
            let mut compile_flags = Vec::new();
            let mut link_flags = Vec::new();
            if hardening.stack_protector {
                compile_flags.push("-fstack-protector-strong".to_string());
            }
            if hardening.cf_protection {
                compile_flags.push("-fcf-protection=full".to_string());
            }
            if hardening.branch_protection {
                compile_flags.push("-mbranch-protection=standard".to_string());
            }
            if hardening.stack_clash {
                compile_flags.push("-fstack-clash-protection".to_string());
            }
            if hardening.fortify_source {
                // C-header fortification is a no-op for hand-written IR (Archx has its own
                // bounds checks); kept where glibc defines it so linked C helpers/tooling share
                // the expected macro contract.
                compile_flags.push("-D_FORTIFY_SOURCE=2".to_string());
            }
            if hardening.hidden_visibility && target.os != crate::target::Os::Windows {
                // PE/COFF has no ELF-style default visibility; codegen's `hidden` linkage still
                // keeps Archx-internal symbols non-exported on every target.
                compile_flags.push("-fvisibility=hidden".to_string());
            }
            if hardening.pie {
                compile_flags.push("-fPIE".to_string());
                link_flags.push("-pie".to_string());
                link_flags.push("-Wl,-z,relro,-z,now".to_string());
            }
            Some(BuiltinProfile {
                opt_level: "-O2",
                compile_flags,
                link_flags,
                requires_pgo: false,
                requires_bolt: false,
                hardening,
            })
        }
        "pgo" => Some(BuiltinProfile {
            opt_level: "-O2",
            compile_flags: Vec::new(),
            link_flags: Vec::new(),
            requires_pgo: true,
            requires_bolt: false,
            hardening: codegen::Hardening::default(),
        }),
        "bolt" => Some(BuiltinProfile {
            opt_level: "-O2",
            compile_flags: Vec::new(),
            // BOLT rewrites a linked ELF and needs relocation entries preserved for the pass.
            link_flags: if target.os == crate::target::Os::Linux {
                vec!["-Wl,--emit-relocs".to_string()]
            } else {
                Vec::new()
            },
            requires_pgo: false,
            requires_bolt: true,
            hardening: codegen::Hardening::default(),
        }),
        _ => None,
    }
}

/// AX-101: the external post-link optimizer and profile data a `bolt` build needs.
#[derive(Debug, Clone)]
pub(super) struct BoltConfig {
    pub tool: PathBuf,
    pub profile: PathBuf,
}

/// AX-101: finds `llvm-bolt` (`ARCHX_BOLT`, then PATH candidates).
pub(super) fn find_bolt() -> Option<PathBuf> {
    if let Ok(path) = env::var("ARCHX_BOLT") {
        if !path.is_empty() {
            return Some(PathBuf::from(path));
        }
    }
    for name in [
        "llvm-bolt",
        "llvm-bolt-21",
        "llvm-bolt-20",
        "llvm-bolt-19",
        "llvm-bolt-18",
        "llvm-bolt-17",
        "llvm-bolt-16",
        "llvm-bolt-15",
    ] {
        if let Ok(output) = Command::new(name).arg("--version").output() {
            if output.status.success() {
                return Some(PathBuf::from(name));
            }
        }
    }
    None
}

/// AX-101: runs the `bolt` post-link pass, replacing `output` atomically on success.
///
/// No shell is involved, every argument is a separate `Command` argument, ICF is never enabled,
/// and the temporary file is removed on failure so a failed pass never leaves a half-written
/// executable behind.
pub(super) fn apply_bolt(output: &Path, bolt: &BoltConfig) -> DriverResult<()> {
    let file_name = output
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| "archx-bolt".to_string());
    let temp = output.with_file_name(format!("{file_name}.bolt.tmp"));
    let _ = fs::remove_file(&temp);
    let status = Command::new(&bolt.tool)
        .arg(output)
        .arg("-o")
        .arg(&temp)
        .arg(format!("-data={}", bolt.profile.display()))
        .arg("-reorder-blocks=ext-tsp")
        .arg("-reorder-functions=hfsort+")
        .status();
    match status {
        Ok(status) if status.success() && temp.is_file() => {}
        Ok(status) if status.success() => {
            let _ = fs::remove_file(&temp);
            return Err(DriverError::new(
                error_codes::Code::ToolchainFailed,
                format!(
                    "`{}` reported success but wrote no BOLT output for `{}`",
                    bolt.tool.display(),
                    output.display()
                ),
            ));
        }
        Ok(_) => {
            let _ = fs::remove_file(&temp);
            return Err(DriverError::new(
                error_codes::Code::ToolchainFailed,
                format!(
                    "`{}` failed to optimize `{}` with profile `{}`",
                    bolt.tool.display(),
                    output.display(),
                    bolt.profile.display()
                ),
            ));
        }
        Err(error) => {
            let _ = fs::remove_file(&temp);
            return Err(DriverError::new(
                error_codes::Code::ToolchainFailed,
                format!("failed to run `{}`: {error}", bolt.tool.display()),
            ));
        }
    }
    #[cfg(unix)]
    if let Ok(metadata) = fs::metadata(output) {
        let _ = fs::set_permissions(&temp, metadata.permissions());
    }
    if let Err(error) = fs::rename(&temp, output) {
        let _ = fs::remove_file(&temp);
        return Err(DriverError::new(
            error_codes::Code::TemporaryFileFailed,
            format!(
                "cannot replace `{}` with the BOLT-optimized binary: {error}",
                output.display()
            ),
        ));
    }
    Ok(())
}

/// AX-101/AX-090: the object-cache component for profile/PGO flags, keeping e.g. a hardened
/// object, an instrumented PGO object, and a plain `-O2` object from sharing a cache slot. The
/// PGO profile content fingerprint is part of the salt, so re-merging a profile at the same path
/// invalidates cached objects. Empty for the default flag set so existing `O2`/`O2-lto-thin`
/// cache layout stays unchanged.
fn compile_flag_suffix(options: &CompileOptions) -> String {
    let pgo_salt = options
        .pgo
        .as_ref()
        .map(|plan| plan.cache_salt.as_str())
        .unwrap_or("");
    if options.compile_flags.is_empty() && !options.hardening.is_hardened() && pgo_salt.is_empty() {
        return String::new();
    }
    let joined = format!(
        "{}\0{}\0{pgo_salt}",
        options.compile_flags.join("\0"),
        options.hardening.summary()
    );
    format!("-p{:016x}", interface::fnv1a64(&joined))
}

/// Adds the profile's compile flags to a clang invocation.
fn add_compile_flags(cmd: &mut Command, options: &CompileOptions) {
    for flag in &options.compile_flags {
        cmd.arg(flag);
    }
}

/// Adds the profile's link flags to a clang invocation.
fn add_link_flags(cmd: &mut Command, options: &CompileOptions) {
    for flag in &options.link_flags {
        cmd.arg(flag);
    }
}

/// AX-097: prints the exact clang argv when `ARCHX_TRACE=1` so CI/users can audit which
/// hardening flags reached the toolchain (no shell, one argument per token).
fn trace_clang_command(cmd: &Command) {
    let enabled = matches!(
        env::var("ARCHX_TRACE").as_deref(),
        Ok("1") | Ok("true") | Ok("yes")
    );
    if !enabled {
        return;
    }
    let mut line = format!("[archx] clang: {}", cmd.get_program().to_string_lossy());
    for arg in cmd.get_args() {
        line.push(' ');
        line.push_str(&arg.to_string_lossy());
    }
    eprintln!("{line}");
}

/// AX-097: runs a clang command while capturing stderr, forwarding it to the user, and turning a
/// failure into a profile/target-aware diagnostic instead of a bare "clang failed".
///
/// This is what makes an unsupported hardening flag diagnose honestly: the user sees clang's
/// own error plus which profile flags/target were requested and the supported fallback
/// (`--profile release`), rather than a silent no-op or an unexplained E0007.
pub(super) fn run_clang_command(
    cmd: &mut Command,
    options: &CompileOptions,
    what: &str,
) -> Result<(), String> {
    trace_clang_command(cmd);
    let program = cmd.get_program().to_string_lossy().to_string();
    let output = cmd.output().map_err(|error| {
        let mut msg = format!("failed to run `{program}`: {error}");
        if options.hardening.is_hardened() {
            msg.push_str("; the `hardened` profile needs a working clang/LLVM (or use `--profile release`)");
        }
        msg
    })?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !stdout.is_empty() {
        print!("{stdout}");
    }
    if !stderr.is_empty() {
        eprint!("{stderr}");
        if !stderr.ends_with('\n') {
            eprintln!();
        }
    }
    if output.status.success() {
        return Ok(());
    }
    let mut msg = format!("{what} failed for target `{}`", options.target.name());
    let mut flags: Vec<&str> = options.compile_flags.iter().map(String::as_str).collect();
    flags.extend(options.link_flags.iter().map(String::as_str));
    if !flags.is_empty() {
        msg.push_str(&format!(" with profile flags [{}]", flags.join(" ")));
    }
    if options.hardening.is_hardened() {
        msg.push_str(
            "; the `hardened` profile needs a clang/LLVM that accepts its hardening flags and \
             IR attributes (sspstrong, CET/BTI/probe-stack module flags, PIE). If this toolchain \
             cannot apply them, build with `--profile release` instead",
        );
    }
    let tail = stderr
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .unwrap_or("")
        .trim();
    if !tail.is_empty() {
        let short: String = tail.chars().take(240).collect();
        msg.push_str(&format!(" — clang: {short}"));
    }
    Err(msg)
}

/// AX-090: adds the PGO link-step arguments (runtime linking for generate, LTO profile use,
/// and the optional explicit `ARCHX_PGO_RUNTIME` archive) to a separate link command.
fn add_pgo_link_args(cmd: &mut Command, options: &CompileOptions) {
    let Some(plan) = &options.pgo else {
        return;
    };
    if let Some(flag) = &plan.generate_flag {
        // clang's driver adds compiler-rt's profile runtime when linking with the generate flag.
        cmd.arg(flag);
    } else if options.lto.enabled() {
        if let Some(flag) = &plan.use_flag {
            cmd.arg(flag);
        }
    }
    if let Some(runtime) = &plan.runtime_lib {
        cmd.arg(runtime);
    }
}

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
            "{}{}{}{}{}",
            options.opt_level.trim_start_matches('-'),
            options.lto.cache_suffix(),
            if options.crate_type == library::CrateType::Cdylib {
                "-pic"
            } else {
                ""
            },
            if options.target != crate::target::Target::host() {
                format!("-{}", options.target.name())
            } else {
                String::new()
            },
            compile_flag_suffix(options)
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
    for arg in crate::target::clang_target_args(options.target, options.sysroot.as_ref()) {
        compile.arg(arg);
    }
    compile
        .arg(&ir_path)
        .arg(&options.opt_level)
        .arg("-ffp-contract=off")
        .arg("-Wno-override-module");
    add_compile_flags(&mut compile, options);
    if options.lto.enabled() {
        // AX-035: emit a bitcode object so the link step's LTO pipeline can see this module.
        compile.arg(options.lto.clang_flag());
    }
    if options.crate_type == library::CrateType::Cdylib && !options.target.is_windows() {
        // AX-045: a shared-library object must be position independent on ELF/Mach-O.
        compile.arg("-fPIC");
    }
    let status = run_clang_command(
        compile.arg("-c").arg("-o").arg(&object),
        options,
        &format!("clang failed to compile module `{}`", module.dotted),
    );
    let _ = fs::remove_file(&ir_path);
    match status {
        Ok(()) => Ok(object),
        Err(detail) => {
            let _ = fs::remove_file(&object); // never cache a partial object
            Err(DriverError::new(
                error_codes::Code::ToolchainFailed,
                format!(
                    "{detail}{}",
                    pgo::compile_failure_hint(options.pgo.as_ref())
                ),
            ))
        }
    }
}

/// AX-012: normalises the non-deterministic fields of a linked PE/COFF image.
///
/// LLVM/zig's COFF pipeline stamps the PE header with a hash derived from the input/output paths
/// and writes a `.buildid` section holding the CodeView RSDS record (GUID + PDB path + repeated
/// timestamp). Two identical builds from different temp/IR paths or output names therefore differ
/// even though every instruction and datum is identical. Zeroing the header timestamp and the
/// `.buildid` payload (and clearing its debug-directory entry) makes the artifact byte-stable; the
/// compiler does not emit source-level debug metadata yet (AX-105), so no useful debugger payload
/// is lost. On MSVC-targeted hosts `-Wl,/Brepro` makes the linker do the same natively; this pass
/// also covers the zig-clang/MinGW linkers that ignore that switch.
pub(super) fn normalize_windows_pe(path: &Path) -> std::io::Result<()> {
    let mut data = fs::read(path)?;
    if data.len() < 0x40 || &data[..2] != b"MZ" {
        return Ok(());
    }
    let e_lfanew = u32::from_le_bytes([data[0x3c], data[0x3d], data[0x3e], data[0x3f]]) as usize;
    if e_lfanew + 24 > data.len() || &data[e_lfanew..e_lfanew + 4] != b"PE\0\0" {
        return Ok(());
    }
    let mut changed = false;
    // COFF TimeDateStamp.
    if data[e_lfanew + 8..e_lfanew + 12] != [0, 0, 0, 0] {
        data[e_lfanew + 8..e_lfanew + 12].copy_from_slice(&[0, 0, 0, 0]);
        changed = true;
    }
    let nsec = u16::from_le_bytes([data[e_lfanew + 6], data[e_lfanew + 7]]) as usize;
    let opt_size = u16::from_le_bytes([data[e_lfanew + 20], data[e_lfanew + 21]]) as usize;
    let opt_start = e_lfanew + 24;
    let sec_start = opt_start + opt_size;
    if sec_start + nsec * 40 > data.len() || opt_size < 2 {
        fs::write(path, &data)?;
        return Ok(());
    }
    let magic = u16::from_le_bytes([data[opt_start], data[opt_start + 1]]);
    let data_dir_off = match magic {
        0x20b => opt_start + 112, // PE32+
        0x10b => opt_start + 96,  // PE32
        _ => usize::MAX,
    };
    let mut zeroed_buildid = false;
    for i in 0..nsec {
        let off = sec_start + i * 40;
        let name = &data[off..off + 8];
        if name.starts_with(b".buildid") {
            let vsize = u32::from_le_bytes([data[off + 8], data[off + 9], data[off + 10], data[off + 11]]);
            let raw_size = u32::from_le_bytes([data[off + 16], data[off + 17], data[off + 18], data[off + 19]]) as usize;
            let raw_ptr = u32::from_le_bytes([data[off + 20], data[off + 21], data[off + 22], data[off + 23]]) as usize;
            if raw_ptr.saturating_add(raw_size) <= data.len() && raw_size > 0 {
                if data[raw_ptr..raw_ptr + raw_size].iter().any(|b| *b != 0) {
                    data[raw_ptr..raw_ptr + raw_size].fill(0);
                    changed = true;
                }
                // The original VirtualSize also encodes the output/PDB path length; pin it to
                // the fixed raw section size so differing output names produce identical headers.
                let pinned = raw_size as u32;
                if vsize != pinned {
                    data[off + 8..off + 12].copy_from_slice(&pinned.to_le_bytes());
                    changed = true;
                }
                zeroed_buildid = true;
            }
        }
    }
    // Clear the debug data directory entry only when its target section was normalized.
    if zeroed_buildid && data_dir_off + 7 * 8 <= e_lfanew + 24 + opt_size {
        let debug_rva_off = data_dir_off + 6 * 8;
        if data[debug_rva_off..debug_rva_off + 8] != [0; 8] {
            data[debug_rva_off..debug_rva_off + 8].fill(0);
            changed = true;
        }
    }
    if changed {
        fs::write(path, &data)?;
    }
    Ok(())
}

/// One link step for the graph's objects — the same flags the single-file path passes, with the
/// objects in topological order (AX-012). Under `--lto` (AX-035) the objects are bitcode and the
/// flag goes to the link too: clang then drives the linker through its LTO pipeline. That needs a
/// bitcode-aware linker — `lld` on ELF and COFF (`-fuse-ld=lld`); Apple's ld64 does LTO natively.
pub(super) fn link_objects(objects: &[PathBuf], output: &Path, options: &CompileOptions) -> Result<(), String> {
    let clang = find_clang().ok_or_else(|| {
        "no `clang` found to link the objects (install clang or set ARCHX_CC)".to_string()
    })?;
    let mut cmd = Command::new(&clang);
    for arg in crate::target::clang_target_args(options.target, options.sysroot.as_ref()) {
        cmd.arg(arg);
    }
    for object in objects {
        cmd.arg(object);
    }
    cmd.arg(&options.opt_level)
        .arg("-ffp-contract=off")
        .arg("-Wno-override-module");
    add_link_flags(&mut cmd, options);
    add_pgo_link_args(&mut cmd, options);
    if options.lto.enabled() {
        cmd.arg(options.lto.clang_flag());
        if !options.target.is_macos() {
            cmd.arg("-fuse-ld=lld");
        }
    }
    cmd.arg("-o").arg(output);
    if options.target.is_windows() && clang_uses_msvc_target(&clang) {
        cmd.arg("-Wl,/Brepro");
        cmd.arg("-llegacy_stdio_definitions");
    } else if !options.target.is_windows() {
        cmd.arg("-lm");
    }
    // AX-045: manifest `[package] lib_dirs` search paths precede the `-l` flags.
    for dir in &options.link_dirs {
        cmd.arg(format!("-L{dir}"));
    }
    // AX-044: manifest `[package] libs` link flags.
    for lib in &options.link_libs {
        cmd.arg(format!("-l{lib}"));
    }
    if let Err(detail) = run_clang_command(&mut cmd, options, "clang failed to link the module objects") {
        // TEMPORARY DIAGNOSTIC (errors.md Task 1): the Windows graft links die with exit 1227 and a
        // silent linker. Re-run the link dropping the MSVC-specific flags one at a time to identify
        // which argv element this runner's linker rejects, and report object sizes plus separate
        // stdout/stderr for each variant. Removed once the cause is fixed.
        if options.target.is_windows() {
            diagnose_link_failure(&cmd, objects, &detail);
        }
        return Err(detail);
    }
    if options.target.is_windows() {
        normalize_windows_pe(output).map_err(|error| {
            format!(
                "failed to normalise the Windows PE output `{}` for reproducibility: {error}",
                output.display()
            )
        })?;
    }
    Ok(())
}

/// TEMPORARY DIAGNOSTIC (errors.md Task 1): on a Windows link failure, re-runs the link with the
/// MSVC-specific flags (`-Wl,/Brepro`, `-llegacy_stdio_definitions`) dropped one at a time and
/// prints, for each variant, the exit code and stdout/stderr captured separately, plus the size of
/// every object file. This identifies which argv element the runner's linker rejects. The output
/// goes to stderr so the test that triggered the failure reports it in its own failure message.
fn diagnose_link_failure(cmd: &Command, objects: &[PathBuf], detail: &str) {
    let program = cmd.get_program().to_string_lossy().to_string();
    let args: Vec<String> = cmd
        .get_args()
        .map(|a| a.to_string_lossy().to_string())
        .collect();
    eprintln!("=== archx Windows link diagnostic ===");
    eprintln!("base message: {detail}");
    eprintln!("argv: {program} {}", args.join(" "));
    for object in objects {
        match fs::metadata(object) {
            Ok(meta) => eprintln!("object {} size={} bytes", object.display(), meta.len()),
            Err(error) => eprintln!("object {} metadata error: {error}", object.display()),
        }
    }
    let drops: [(&str, &[&str]); 4] = [
        ("original", &[]),
        ("without -Wl,/Brepro", &["-Wl,/Brepro"]),
        ("without -llegacy_stdio_definitions", &["-llegacy_stdio_definitions"]),
        ("without both", &["-Wl,/Brepro", "-llegacy_stdio_definitions"]),
    ];
    for (label, drop) in drops {
        let filtered: Vec<&String> = args
            .iter()
            .filter(|a| !drop.iter().any(|d| a.as_str() == *d))
            .collect();
        let mut variant = Command::new(&program);
        for arg in &filtered {
            variant.arg(arg);
        }
        match variant.output() {
            Ok(out) => {
                eprintln!(
                    "[{label}] exit={:?}\n  stdout={}\n  stderr={}",
                    out.status.code(),
                    String::from_utf8_lossy(&out.stdout).trim(),
                    String::from_utf8_lossy(&out.stderr).trim()
                );
            }
            Err(error) => eprintln!("[{label}] failed to run: {error}"),
        }
    }
    eprintln!("=== end archx Windows link diagnostic ===");
}

/// AX-045: compiles textual IR to a temporary finished object (used by single-file library builds).
pub(super) fn compile_ir_to_temp_object(
    clang: &Path,
    ir: &str,
    options: &CompileOptions,
) -> DriverResult<PathBuf> {
    let ir_path = write_exclusive_temp_ir(ir)
        .map_err(|message| DriverError::new(error_codes::Code::TemporaryFileFailed, message))?;
    let object = fresh_temp_path("o");
    let mut compile = Command::new(clang);
    for arg in crate::target::clang_target_args(options.target, options.sysroot.as_ref()) {
        compile.arg(arg);
    }
    compile
        .arg(&ir_path)
        .arg(&options.opt_level)
        .arg("-ffp-contract=off")
        .arg("-Wno-override-module");
    add_compile_flags(&mut compile, options);
    if options.crate_type == library::CrateType::Cdylib && !options.target.is_windows() {
        compile.arg("-fPIC");
    }
    let status = run_clang_command(
        compile.arg("-c").arg("-o").arg(&object),
        options,
        "clang failed to compile generated LLVM IR",
    );
    let _ = fs::remove_file(&ir_path);
    match status {
        Ok(()) => Ok(object),
        Err(detail) => {
            let _ = fs::remove_file(&object);
            Err(DriverError::new(
                error_codes::Code::ToolchainFailed,
                format!(
                    "{detail}{}",
                    pgo::compile_failure_hint(options.pgo.as_ref())
                ),
            ))
        }
    }
}

/// AX-045: links object files into a shared library (`cdylib`). On ELF and Mach-O an export
/// list restricts the dynamic symbol table to the C-ABI wrapper symbols; on Windows the wrappers
/// carry `dllexport` themselves.
pub(super) fn link_shared(
    objects: &[PathBuf],
    output: &Path,
    options: &CompileOptions,
    export_symbols: &[String],
) -> Result<(), String> {
    let clang = find_clang().ok_or_else(|| {
        "no `clang` found to link the shared library (install clang or set ARCHX_CC)".to_string()
    })?;
    let mut cmd = Command::new(&clang);
    for arg in crate::target::clang_target_args(options.target, options.sysroot.as_ref()) {
        cmd.arg(arg);
    }
    for object in objects {
        cmd.arg(object);
    }
    cmd.arg(&options.opt_level)
        .arg("-ffp-contract=off")
        .arg("-Wno-override-module");
    add_link_flags(&mut cmd, options);
    add_pgo_link_args(&mut cmd, options);
    if options.target.is_macos() {
        cmd.arg("-dynamiclib");
    } else {
        cmd.arg("-shared");
    }
    cmd.arg("-o").arg(output);
    if options.target.is_windows() && clang_uses_msvc_target(&clang) {
        cmd.arg("-Wl,/Brepro");
        cmd.arg("-llegacy_stdio_definitions");
    } else if !options.target.is_windows() {
        cmd.arg("-lm");
    }
    for dir in &options.link_dirs {
        cmd.arg(format!("-L{dir}"));
    }
    for lib in &options.link_libs {
        cmd.arg(format!("-l{lib}"));
    }
    let export_file = if !options.target.is_windows() && !export_symbols.is_empty() {
        let path = fresh_temp_path(if options.target.is_macos() { "exp" } else { "map" });
        let contents = if options.target.is_macos() {
            export_symbols
                .iter()
                .map(|sym| format!("_{sym}\n"))
                .collect::<String>()
        } else {
            let mut text = String::from("{\n  global:\n");
            for sym in export_symbols {
                text.push_str(&format!("    {sym};\n"));
            }
            text.push_str("  local:\n    *;\n};\n");
            text
        };
        if fs::write(&path, contents).is_err() {
            return Err("cannot write the shared-library symbol export file".to_string());
        }
        if options.target.is_macos() {
            cmd.arg(format!("-Wl,-exported_symbols_list,{}", path.display()));
        } else {
            cmd.arg(format!("-Wl,--version-script={}", path.display()));
        }
        Some(path)
    } else {
        None
    };
    let status = run_clang_command(&mut cmd, options, "clang failed to link the shared library");
    if let Some(path) = export_file {
        let _ = fs::remove_file(path);
    }
    status?;
    if options.target.is_windows() {
        normalize_windows_pe(output).map_err(|error| {
            format!(
                "failed to normalise the Windows PE output `{}` for reproducibility: {error}",
                output.display()
            )
        })?;
    }
    Ok(())
}

/// The message for a failed link, with the one remedy a missing-LTO-linker failure needs (AX-035)
/// and the runtime/profile remedy an active PGO build needs (AX-090).
pub(super) fn link_failure_message(options: &CompileOptions, base: &str) -> String {
    let mut message = if options.lto.enabled() {
        format!(
            "{base} — an LTO link needs a bitcode-aware linker: install `lld` (Linux) or LLVM's `lld-link` (Windows), or build with --lto=off"
        )
    } else {
        base.to_string()
    };
    message.push_str(&pgo::failure_hint(options.pgo.as_ref()));
    message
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
    let mut compile = Command::new(clang);
    for arg in crate::target::clang_target_args(options.target, options.sysroot.as_ref()) {
        compile.arg(arg);
    }
    add_compile_flags(&mut compile, options);
    let status = run_clang_command(
        compile
            .arg(&ir_path)
            .arg(&options.opt_level)
            .arg(options.lto.clang_flag())
            .arg("-ffp-contract=off")
            .arg("-Wno-override-module")
            .arg("-c")
            .arg("-o")
            .arg(&object),
        options,
        "clang failed to compile generated LLVM IR",
    );
    let _ = fs::remove_file(&ir_path);
    match status {
        Ok(()) => Ok(object),
        Err(detail) => {
            let _ = fs::remove_file(&object);
            Err(DriverError::new(
                error_codes::Code::ToolchainFailed,
                format!(
                    "{detail}{}",
                    pgo::compile_failure_hint(options.pgo.as_ref())
                ),
            ))
        }
    }
}

/// Major version of the selected clang (`Ubuntu clang version 18.1.3 ...` -> 18). Used *only* to
/// name Debian/Ubuntu's version-suffixed LLVM tool binaries; no behaviour decision is made from a
/// version string, because vendor builds report whatever they like.
fn clang_major_version(clang: &Path) -> Option<u32> {
    let output = Command::new(clang).arg("--version").output().ok()?;
    let text = String::from_utf8_lossy(&output.stdout);
    let line = text.lines().find(|line| line.contains("clang version"))?;
    let rest = line.split("version").nth(1)?.trim();
    rest.split('.').next()?.parse::<u32>().ok()
}

/// The `bin` sibling of an LLVM resource directory: `clang -print-resource-dir` ends in
/// `<llvm>/lib/clang/<version>`, and the LLVM tools live in `<llvm>/bin` (Debian/Ubuntu ship
/// `/usr/lib/llvm-18/bin/llvm-dis` there even when no unversioned name is on PATH).
fn resource_dir_to_bin_dir(resource_dir: &Path) -> Option<PathBuf> {
    let llvm_root = resource_dir.parent()?.parent()?.parent()?;
    Some(llvm_root.join("bin"))
}

/// The resource directory `clang` was built with, as an `llvm/bin` directory.
fn llvm_bin_dir(clang: &Path) -> Option<PathBuf> {
    let output = Command::new(clang).arg("-print-resource-dir").output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let line = text.lines().map(str::trim).find(|line| !line.is_empty())?;
    resource_dir_to_bin_dir(Path::new(line))
}

/// Candidate paths for an LLVM helper tool (`llvm-dis`, `opt`) from the *same* installation as
/// `clang`, so the bitcode-to-text step never mixes LLVM releases. Ordered by how likely a given
/// packaging is to provide the name.
fn llvm_tool_candidates(clang: &Path, tool: &str) -> Vec<PathBuf> {
    let mut candidates = vec![PathBuf::from(tool)];
    if let Some(major) = clang_major_version(clang) {
        candidates.push(PathBuf::from(format!("{tool}-{major}")));
    }
    if let Some(bin) = clang.parent().filter(|bin| !bin.as_os_str().is_empty()) {
        candidates.push(bin.join(tool));
    }
    if let Some(bin) = llvm_bin_dir(clang) {
        candidates.push(bin.join(tool));
    }
    candidates
}

/// The last non-empty stderr line of a failed toolchain command — the linker's own words, which
/// are the only useful part of the diagnostic.
fn toolchain_failure_line(output: &std::process::Output) -> String {
    let stderr = String::from_utf8_lossy(&output.stderr);
    let tail = stderr
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .unwrap_or("")
        .trim();
    if !tail.is_empty() {
        return tail.chars().take(240).collect();
    }
    match output.status.code() {
        Some(code) => format!("the tool exited with code {code} and wrote no message"),
        None => "the tool terminated without an exit code".to_string(),
    }
}

/// A fresh private temporary *directory* — the counterpart of `fresh_temp_path` for tools that
/// write several files, so they can be found and removed as a set.
fn fresh_temp_dir(suffix: &str) -> Result<PathBuf, String> {
    let pid = std::process::id();
    for _ in 0..1024u64 {
        let seq = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let candidate = env::temp_dir().join(format!("archx-{pid}-{seq}-{suffix}"));
        match fs::create_dir(&candidate) {
            Ok(()) => return Ok(candidate),
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(err) => {
                return Err(format!(
                    "cannot create temporary directory `{}`: {err}",
                    candidate.display()
                ))
            }
        }
    }
    Err("failed to allocate a unique temporary directory".to_string())
}

/// The clang link command for the post-LTO emit step: the real link's flags, so the module handed
/// back is the module the program was actually built from, minus the emit switch and `-o`.
fn post_lto_emit_command(
    clang: &Path,
    objects: &[PathBuf],
    options: &CompileOptions,
) -> Command {
    let mut cmd = Command::new(clang);
    for arg in crate::target::clang_target_args(options.target, options.sysroot.as_ref()) {
        cmd.arg(arg);
    }
    for object in objects {
        cmd.arg(object);
    }
    cmd.arg(&options.opt_level)
        .arg("-ffp-contract=off")
        .arg("-Wno-override-module")
        .arg(options.lto.clang_flag())
        // Both emit switches are lld switches; the `--lto` link already requires lld (AX-035).
        .arg("-fuse-ld=lld");
    add_link_flags(&mut cmd, options);
    add_pgo_link_args(&mut cmd, options);
    if !options.target.is_windows() {
        cmd.arg("-lm");
    }
    for dir in &options.link_dirs {
        cmd.arg(format!("-L{dir}"));
    }
    for lib in &options.link_libs {
        cmd.arg(format!("-l{lib}"));
    }
    cmd
}

/// Emit mechanism 1 — `-Wl,--lto-emit-llvm` (added in lld 19, `lld/ELF/Options.td:lto_emit_llvm`).
/// From LLVM 19 on the switch hooks `lto::Config::PreCodeGenModuleHook`, so lld writes the module
/// *after* internalization, function import and the LTO optimization pipeline as bitcode to `-o`,
/// then stops before codegen — no executable is produced, which is why this is a separate link.
fn emit_bitcode_with_lto_emit_llvm(
    clang: &Path,
    objects: &[PathBuf],
    bitcode: &Path,
    options: &CompileOptions,
) -> Result<(), String> {
    let mut cmd = post_lto_emit_command(clang, objects, options);
    cmd.arg("-Wl,--lto-emit-llvm").arg("-o").arg(bitcode);
    trace_clang_command(&cmd);
    let output = cmd
        .output()
        .map_err(|error| format!("failed to run `{}`: {error}", clang.display()))?;
    if !output.status.success() {
        return Err(toolchain_failure_line(&output));
    }
    if !bitcode.is_file() {
        return Err("the linker reported success but wrote no bitcode".to_string());
    }
    Ok(())
}

/// True for the temp file lld names after the pre-codegen LTO stage (`<output>.0.5.precodegen.bc`).
fn is_precodegen_temp(name: &str) -> bool {
    name.ends_with(".precodegen.bc")
}

/// The pre-codegen temps lld wrote in `dir`, sorted so the result does not depend on readdir order.
fn precodegen_temps(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut temps: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| {
            path.file_name()
                .map(|name| is_precodegen_temp(&name.to_string_lossy()))
                .unwrap_or(false)
        })
        .collect();
    temps.sort();
    temps
}

/// Emit mechanism 2 — `-Wl,--save-temps=precodegen` (lld 15..18; still accepted by newer lld).
/// `--lto-emit-llvm` does not exist before lld 19, but the same `PreCodeGenModuleHook` stage is
/// already reachable through lld's `-save-temps` stage filter (`lld/ELF/Driver.cpp:saveTempsValues`
/// -> `"precodegen"`), which writes the post-optimization module as `<output>.0.5.precodegen.bc`
/// beside a *normal* link. The driver links into a private directory, takes that one bitcode file,
/// and removes the throwaway binary and every temp with it.
fn emit_bitcode_with_save_temps(
    clang: &Path,
    objects: &[PathBuf],
    options: &CompileOptions,
) -> Result<PathBuf, String> {
    let dir = fresh_temp_dir("ltoemit")?;
    let staged = dir.join("post-lto.bin");
    let locate = || -> Result<PathBuf, String> {
        let mut cmd = post_lto_emit_command(clang, objects, options);
        cmd.arg("-Wl,--save-temps=precodegen").arg("-o").arg(&staged);
        trace_clang_command(&cmd);
        let output = cmd
            .output()
            .map_err(|error| format!("failed to run `{}`: {error}", clang.display()))?;
        if !output.status.success() {
            return Err(toolchain_failure_line(&output));
        }
        match precodegen_temps(&dir).as_slice() {
            [only] => Ok(only.clone()),
            [] => Err("the linker wrote no `.precodegen.bc` temp file".to_string()),
            many => Err(format!(
                "the linker split the LTO unit into {} pre-codegen modules (`--lto-partitions`); \
                 --emit-opt-ir needs one whole-program module",
                many.len()
            )),
        }
    };
    let located = locate();
    let copied = located.and_then(|temp| {
        let bitcode = fresh_temp_path("bc");
        fs::copy(&temp, &bitcode)
            .map(|_| bitcode)
            .map_err(|error| {
                format!(
                    "cannot read the post-LTO bitcode `{}`: {error}",
                    temp.display()
                )
            })
    });
    let _ = fs::remove_dir_all(&dir);
    copied
}

/// One bitcode-to-text candidate. Success means the tool exited 0 *and* left a file at `out`;
/// otherwise `out` is cleaned up and the reason recorded for the final diagnostic.
fn try_bitcode_to_text(
    cmd: &mut Command,
    label: &str,
    out: &Path,
    failures: &mut Vec<String>,
) -> bool {
    trace_clang_command(cmd);
    let refusal = match cmd.output() {
        Ok(output) if output.status.success() && out.is_file() => return true,
        Ok(output) => toolchain_failure_line(&output),
        Err(error) => error.to_string(),
    };
    // Nothing usable came out of it: drop whatever the tool left behind and keep its own words for
    // the diagnostic the caller eventually reports.
    let _ = fs::remove_file(out);
    failures.push(format!("{label}: {refusal}"));
    false
}

/// Renders the post-LTO bitcode as textual IR at `out`.
///
/// Three spellings, because which helper a given LLVM installation ships is not something a
/// zero-dependency driver may assume: `clang -S -emit-llvm` on a bitcode input runs cc1's LLVM-IR
/// output (the form CI's `ci/out/*.opt.ll` files use), and `llvm-dis` / `opt -S` from the *same*
/// installation are the dedicated tools. Nothing is installed and nothing is downloaded.
fn bitcode_to_text(clang: &Path, bitcode: &Path, out: &Path) -> Result<(), String> {
    let mut failures: Vec<String> = Vec::new();

    let mut via_clang = Command::new(clang);
    via_clang
        .arg("-S")
        .arg("-emit-llvm")
        .arg("-Wno-override-module")
        .arg(bitcode)
        .arg("-o")
        .arg(out);
    if try_bitcode_to_text(&mut via_clang, "`clang -S -emit-llvm`", out, &mut failures) {
        return Ok(());
    }

    for tool in llvm_tool_candidates(clang, "llvm-dis") {
        if tool.is_absolute() && !tool.exists() {
            continue;
        }
        let mut cmd = Command::new(&tool);
        cmd.arg("-o").arg(out).arg(bitcode);
        if try_bitcode_to_text(
            &mut cmd,
            &format!("`{}`", tool.display()),
            out,
            &mut failures,
        ) {
            return Ok(());
        }
    }

    for tool in llvm_tool_candidates(clang, "opt") {
        if tool.is_absolute() && !tool.exists() {
            continue;
        }
        let mut cmd = Command::new(&tool);
        cmd.arg("-S").arg("-o").arg(out).arg(bitcode);
        if try_bitcode_to_text(
            &mut cmd,
            &format!("`{} -S`", tool.display()),
            out,
            &mut failures,
        ) {
            return Ok(());
        }
    }

    Err(format!(
        "no available tool could render the bitcode as textual IR: {}",
        failures.join("; ")
    ))
}

/// AX-035 acceptance artifact: writes the post-LTO optimized module as textual IR to
/// `<output>.opt.ll`.
///
/// The whole-program module exists only inside the linker's LTO pipeline, so the artifact comes
/// from a second link of the same bitcode objects. Two linker mechanisms are tried in order —
/// by *running* them, because what a linker accepts is the only capability test that cannot go
/// stale against a vendor build (the comparison, including the options rejected, is recorded in
/// `docs/Research.json` under `post_lto_llvm_emit_ax035`):
///
/// 1. `-Wl,--lto-emit-llvm` — ld.lld's documented switch, added in lld 19.
/// 2. `-Wl,--save-temps=precodegen` — the same pre-codegen module through lld's `-save-temps`
///    stage filter, which lld 15..18 already implements. This is the path the CI-pinned
///    clang/lld 18.1.3 takes: 18 rejects `--lto-emit-llvm` with `unknown argument`.
///
/// Deliberately unused: lld's older `--plugin-opt=emit-llvm`. On lld 18 and earlier it hooks
/// `PostInternalizeModuleHook` — the module *before* import and inlining — so the artifact would be
/// sold as the post-LTO module while still containing every un-inlined callee; it cannot satisfy
/// `lto_opt_ll_proves_cross_module_inlining` and would be a lie in `--lto=full` builds.
///
/// The driver never assumes a linker version: it attempts 1, and only if that fails attempts 2, so
/// a supported toolchain (lld 15 or newer on ELF) always gets the artifact. `--lto=full` is a
/// precondition (`src/main.rs`): ThinLTO has no single post-LTO module, and on lld 19+ the switch
/// would race every backend partition into writing the same bitcode path.
///
/// Platform honesty: only ld.lld's ELF driver implements either switch — Apple's ld64 has no
/// equivalent, and lld-link *ignores* `--lto-emit-llvm` (verified on the CI runner: it warns
/// "ignoring unknown argument" and links a normal PE). On both the flag fails with an explicit
/// toolchain error instead of silently skipping the artifact; the `--lto` build itself works on all
/// three OSes.
pub(super) fn write_opt_ll(
    clang: &Path,
    objects: &[PathBuf],
    output: &Path,
    options: &CompileOptions,
) -> DriverResult<()> {
    if cfg!(target_os = "macos") || cfg!(windows) {
        return Err(DriverError::new(
            error_codes::Code::ToolchainFailed,
            "--emit-opt-ir needs ld.lld's ELF emit switch (`--lto-emit-llvm` on lld 19+, or \
             `--save-temps=precodegen` on lld 15..18); Apple's ld64 has no equivalent and lld-link \
             ignores the switch. The --lto build itself works here — build with --emit-opt-ir on \
             Linux for the .opt.ll artifact",
        ));
    }
    let mut opt_ll = output.to_path_buf();
    opt_ll.set_extension("opt.ll"); // `app` or `app.exe` -> `app.opt.ll`

    let direct = fresh_temp_path("bc");
    let mut attempts: Vec<String> = Vec::new();
    let produced = match emit_bitcode_with_lto_emit_llvm(clang, objects, &direct, options) {
        Ok(()) => Some(direct),
        Err(detail) => {
            let _ = fs::remove_file(&direct);
            attempts.push(format!(
                "`-Wl,--lto-emit-llvm` (needs lld 19 or newer): {detail}"
            ));
            match emit_bitcode_with_save_temps(clang, objects, options) {
                Ok(bitcode) => Some(bitcode),
                Err(detail) => {
                    attempts.push(format!(
                        "`-Wl,--save-temps=precodegen` (needs lld 15..18): {detail}"
                    ));
                    None
                }
            }
        }
    };
    let Some(bitcode) = produced else {
        let _ = fs::remove_file(&opt_ll);
        return Err(DriverError::new(
            error_codes::Code::ToolchainFailed,
            format!(
                "the linker refused to emit the post-LTO module: {} — the emit step needs \
                 `ld.lld` (install `lld`); the --lto link itself succeeded, so building without \
                 --emit-opt-ir still works",
                attempts.join("; ")
            ),
        ));
    };
    let rendered = bitcode_to_text(clang, &bitcode, &opt_ll);
    let _ = fs::remove_file(&bitcode);
    match rendered {
        Ok(()) => {
            println!("wrote `{}`", opt_ll.display());
            Ok(())
        }
        Err(detail) => {
            let _ = fs::remove_file(&opt_ll);
            Err(DriverError::new(
                error_codes::Code::ToolchainFailed,
                format!(
                    "--emit-opt-ir obtained the post-LTO module but could not render it as \
                     textual IR: {detail} — install the LLVM tools (`llvm-dis`) that match clang, \
                     or build without --emit-opt-ir"
                ),
            ))
        }
    }
}

/// Runs a freshly compiled binary (`--run`), forwarding any program arguments after `--`.
pub(super) fn run_compiled_output(
    input: &Path,
    output: &Path,
    run: bool,
    run_args: &[String],
    quiet: bool,
) -> DriverResult<i32> {
    if run {
        let run_path = if output.parent().is_none_or(|p| p.as_os_str().is_empty()) {
            PathBuf::from(".").join(output)
        } else {
            output.to_path_buf()
        };
        let status = Command::new(&run_path)
            .args(run_args)
            .status()
            .map_err(|error| {
                DriverError::new(
                    error_codes::Code::ToolchainFailed,
                    format!("failed to run `{}`: {error}", run_path.display()),
                )
            })?;
        return Ok(status.code().unwrap_or(0));
    }
    if !quiet {
        println!("compiled `{}` -> `{}`", input.display(), output.display());
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn llvm_bin_dir_is_the_sibling_of_the_resource_dir() {
        // Debian/Ubuntu layout: the resource dir is <llvm>/lib/clang/<version>.
        assert_eq!(
            resource_dir_to_bin_dir(Path::new("/usr/lib/llvm-18/lib/clang/18")),
            Some(PathBuf::from("/usr/lib/llvm-18/bin"))
        );
        // A macOS/Xcode-style layout resolves the same way.
        assert_eq!(
            resource_dir_to_bin_dir(Path::new(
                "/Applications/Xcode.app/Contents/Developer/Toolchains/XcodeDefault.xctoolchain/usr/lib/clang/16"
            )),
            Some(PathBuf::from(
                "/Applications/Xcode.app/Contents/Developer/Toolchains/XcodeDefault.xctoolchain/usr/bin"
            ))
        );
        // A path too short to have a `<llvm>` level yields no candidate rather than `/bin`.
        assert_eq!(resource_dir_to_bin_dir(Path::new("clang/18")), None);
    }

    #[test]
    fn precodegen_temp_names_are_recognised() {
        // lld's stage file: <output> + "." + <task> + ".5.precodegen.bc".
        assert!(is_precodegen_temp("post-lto.bin.0.5.precodegen.bc"));
        // The other stages and the finished object must never be picked up.
        assert!(!is_precodegen_temp("post-lto.bin.0.2.internalize.bc"));
        assert!(!is_precodegen_temp("post-lto.bin.0.4.opt.bc"));
        assert!(!is_precodegen_temp("post-lto.bin"));
        assert!(!is_precodegen_temp("precodegen.bc"));
    }

    #[test]
    fn missing_temp_directory_yields_no_temps() {
        // The `--save-temps` probe reads a directory the linker may not have created; that is an
        // empty result (then an honest diagnostic), never a panic.
        let absent = env::temp_dir().join("archx-test-no-such-ltoemit-dir");
        assert!(precodegen_temps(&absent).is_empty());
    }
}
