//! AX-090: instrumented PGO pipeline for Archx's LLVM-IR input.
//!
//! Archx feeds textual LLVM IR to clang, so the only instrumentation that actually instruments
//! the program is LLVM's IR-level PGO (`-fprofile-generate` / `-fprofile-use`). Frontend
//! instrumentation (`-fprofile-instr-generate`) runs in Clang's AST-to-IR phase and is a no-op on
//! `.ll` input (verified with clang 22: the resulting binary has no counters and writes no raw
//! profile). The generated raw profiles are merged by `llvm-profdata merge` into indexed
//! `.profdata`, which the use build consumes.
//!
//! Profiles are stored per benchmark/target under `<root>/pgo/<stem>/` (raw files and
//! `default.profdata`), overridable with `ARCHX_PGO_DIR` / `ARCHX_PGO_PROFILE`. Each generate
//! build also writes a small freshness manifest next to the expected `.profdata` recording the
//! module IR hashes it was built from; a use build rejects a profile whose manifest does not
//! match the current IR, so a stale profile can never be applied silently. The profile file's
//! content hash also joins the object-cache salt, so merging a new profile invalidates cached
//! objects even when the profile path is unchanged.
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use super::*;
use super::toolchain;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum PgoMode {
    Off,
    Generate,
    Use,
}

impl PgoMode {
    pub(crate) fn parse(text: &str) -> Option<Self> {
        match text {
            "off" => Some(Self::Off),
            "generate" => Some(Self::Generate),
            "use" => Some(Self::Use),
            _ => None,
        }
    }

    pub(crate) fn active(self) -> bool {
        self != Self::Off
    }
}

/// Everything one compile invocation needs to know about PGO.
#[derive(Clone, Debug)]
pub(crate) struct PgoPlan {
    pub mode: PgoMode,
    /// Indexed profile consumed by a use build (also the expected merge destination in errors).
    pub profdata: Option<PathBuf>,
    /// Freshness manifest path (`<profdata>.manifest`) for a generate build.
    pub manifest_path: Option<PathBuf>,
    /// Raw profile output directory for a generate build.
    pub raw_dir: Option<PathBuf>,
    /// Parsed expected module IR hashes for a use build (None for external profiles without one).
    pub expected_manifest: Option<BTreeMap<String, String>>,
    /// Flags passed to every clang compile step (and to the single-file compile+link step).
    pub compile_flags: Vec<String>,
    /// Flag a separate link step passes so clang links the profile runtime (`generate`).
    pub generate_flag: Option<String>,
    /// Flag a separate LTO link step passes so the LTO optimizer can read the profile (`use`).
    pub use_flag: Option<String>,
    /// Optional explicit profile-runtime archive from `ARCHX_PGO_RUNTIME`.
    pub runtime_lib: Option<PathBuf>,
    /// Content-addressed object-cache salt (profile content hash for use builds).
    pub cache_salt: String,
}

/// Parses a `--pgo` value into a mode, with a consistent E0001 diagnostic.
pub(crate) fn parse_mode(text: &str) -> DriverResult<PgoMode> {
    PgoMode::parse(text).ok_or_else(|| {
        DriverError::new(
            error_codes::Code::UnknownOption,
            format!("unknown PGO mode `{text}` (expected `generate`, `use` or `off`)"),
        )
    })
}

fn safe_component(stem: &str) -> String {
    let cleaned: String = stem
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.') {
                c
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.is_empty() || cleaned.chars().all(|c| c == '.') {
        "default".to_string()
    } else {
        cleaned
    }
}

fn profile_base(root: &Path) -> PathBuf {
    match env::var("ARCHX_PGO_DIR") {
        Ok(value) if !value.is_empty() => PathBuf::from(value),
        _ => root.join("pgo"),
    }
}

fn profile_dir(root: &Path, stem: &str) -> PathBuf {
    profile_base(root).join(safe_component(stem))
}

fn legacy_profile(root: &Path) -> PathBuf {
    root.join("pgo").join("default.profdata")
}

fn expected_profdata(root: &Path, stem: &str) -> PathBuf {
    match env::var("ARCHX_PGO_PROFILE") {
        Ok(value) if !value.is_empty() => PathBuf::from(value),
        _ => profile_dir(root, stem).join("default.profdata"),
    }
}

fn absolute(path: &Path) -> PathBuf {
    let joined = if path.is_absolute() {
        path.to_path_buf()
    } else {
        env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(path)
    };
    // Lexically normalise `.` / `..` so diagnostics and embedded profile paths do not show
    // `project\.\pgo\...` when the project root is `.` (as `archx build` uses).
    let mut normalised = PathBuf::new();
    for component in joined.components() {
        match component {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                normalised.pop();
            }
            other => normalised.push(other.as_os_str()),
        }
    }
    normalised
}

fn manifest_for(profdata: &Path) -> PathBuf {
    let mut os = profdata.as_os_str().to_os_string();
    os.push(".manifest");
    PathBuf::from(os)
}

fn raw_files_in(dir: &Path) -> Vec<PathBuf> {
    let mut raw = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            let is_file = entry.file_type().map(|t| t.is_file()).unwrap_or(false);
            let is_raw = path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.eq_ignore_ascii_case("profraw"))
                .unwrap_or(false);
            if is_file && is_raw {
                raw.push(path);
            }
        }
    }
    raw.sort();
    raw
}

/// The module IR fingerprint recorded in the generate manifest.
pub(crate) fn ir_hash(ir: &str) -> String {
    format!("{:016x}", interface::fnv1a64(ir))
}

fn parse_manifest(path: &Path) -> DriverResult<BTreeMap<String, String>> {
    let text = fs::read_to_string(path).map_err(|error| {
        DriverError::new(
            error_codes::Code::UnreadableInput,
            format!("cannot read PGO freshness manifest `{}`: {error}", path.display()),
        )
    })?;
    let mut lines = text.lines();
    if lines.next() != Some("archx-pgo-manifest 1") {
        return Err(DriverError::new(
            error_codes::Code::UnreadableInput,
            format!(
                "PGO freshness manifest `{}` has an unknown format (expected `archx-pgo-manifest 1`)",
                path.display()
            ),
        ));
    }
    if lines.next() != Some("format ir-pgo") {
        return Err(DriverError::new(
            error_codes::Code::UnreadableInput,
            format!(
                "PGO freshness manifest `{}` was not produced by IR-level PGO (`format ir-pgo`)",
                path.display()
            ),
        ));
    }
    let mut modules = BTreeMap::new();
    for line in lines {
        if line.is_empty() {
            continue;
        }
        let Some(rest) = line.strip_prefix("module ") else {
            return Err(DriverError::new(
                error_codes::Code::UnreadableInput,
                format!(
                    "malformed line in PGO freshness manifest `{}`: `{line}`",
                    path.display()
                ),
            ));
        };
        let Some((hash, name)) = rest.split_once(' ') else {
            return Err(DriverError::new(
                error_codes::Code::UnreadableInput,
                format!(
                    "malformed module entry in PGO freshness manifest `{}`: `{line}`",
                    path.display()
                ),
            ));
        };
        let valid_hash = hash.len() == 16 && hash.chars().all(|c| c.is_ascii_hexdigit());
        if !valid_hash || name.is_empty() {
            return Err(DriverError::new(
                error_codes::Code::UnreadableInput,
                format!(
                    "malformed module entry in PGO freshness manifest `{}`: `{line}`",
                    path.display()
                ),
            ));
        }
        modules.insert(name.to_string(), hash.to_string());
    }
    if modules.is_empty() {
        return Err(DriverError::new(
            error_codes::Code::UnreadableInput,
            format!(
                "PGO freshness manifest `{}` lists no modules",
                path.display()
            ),
        ));
    }
    Ok(modules)
}

/// Writes the freshness manifest for a successful generate build (no-op for use/off).
pub(crate) fn write_manifest(
    plan: Option<&PgoPlan>,
    entries: &[(String, String)],
) -> DriverResult<()> {
    let Some(plan) = plan else { return Ok(()) };
    if plan.mode != PgoMode::Generate {
        return Ok(());
    }
    let Some(path) = &plan.manifest_path else {
        return Ok(());
    };
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent).map_err(|error| {
            DriverError::new(
                error_codes::Code::TemporaryFileFailed,
                format!(
                    "cannot create PGO profile directory `{}`: {error}",
                    parent.display()
                ),
            )
        })?;
    }
    let mut sorted: BTreeMap<&str, &str> = BTreeMap::new();
    for (module, hash) in entries {
        sorted.insert(module.as_str(), hash.as_str());
    }
    let mut text = String::from("archx-pgo-manifest 1\nformat ir-pgo\n");
    for (module, hash) in sorted {
        text.push_str(&format!("module {hash} {module}\n"));
    }
    fs::write(path, text).map_err(|error| {
        DriverError::new(
            error_codes::Code::TemporaryFileFailed,
            format!(
                "cannot write PGO freshness manifest `{}`: {error}",
                path.display()
            ),
        )
    })
}

fn stale_profile_error(plan: &PgoPlan, module: &str, detail: &str) -> DriverError {
    let profile = plan
        .profdata
        .as_ref()
        .map(|p| format!("`{}`", p.display()))
        .unwrap_or_else(|| "profile".to_string());
    DriverError::new(
        error_codes::Code::UnreadableInput,
        format!(
            "stale PGO profile {profile}: {detail} (module `{module}`); \
             rebuild with `--pgo=generate`, run the training workload, merge the raw profiles with \
             `llvm-profdata merge`, then rebuild with `--pgo=use`"
        ),
    )
}

/// Verifies one lowered module's IR hash against the profile's freshness manifest, if present.
pub(crate) fn verify_module_ir(
    plan: Option<&PgoPlan>,
    module: &str,
    ir: &str,
) -> DriverResult<()> {
    let Some(plan) = plan else { return Ok(()) };
    if plan.mode != PgoMode::Use {
        return Ok(());
    }
    let Some(expected) = &plan.expected_manifest else {
        return Ok(());
    };
    let actual = ir_hash(ir);
    match expected.get(module) {
        Some(want) if want == &actual => Ok(()),
        Some(_) => Err(stale_profile_error(
            plan,
            module,
            "the module's generated IR differs from the IR the profile was generated from",
        )),
        None => Err(stale_profile_error(
            plan,
            module,
            "the profile was generated for a different module set",
        )),
    }
}

/// Verifies the manifest has no modules beyond the current build (catches removed modules).
pub(crate) fn verify_complete(plan: Option<&PgoPlan>, modules: &[String]) -> DriverResult<()> {
    let Some(plan) = plan else { return Ok(()) };
    if plan.mode != PgoMode::Use {
        return Ok(());
    }
    let Some(expected) = &plan.expected_manifest else {
        return Ok(());
    };
    if expected.len() == modules.len() && modules.iter().all(|m| expected.contains_key(m)) {
        return Ok(());
    }
    let mut extra: Vec<&str> = expected
        .keys()
        .map(String::as_str)
        .filter(|name| !modules.iter().any(|m| m == name))
        .collect();
    extra.sort_unstable();
    let detail = if extra.is_empty() {
        "the profile was generated for a different module set".to_string()
    } else {
        format!(
            "the profile references modules no longer present in this build: {}",
            extra.join(", ")
        )
    };
    Err(stale_profile_error(plan, "<module-set>", &detail))
}

/// Extra diagnostic appended to compile/link failures when PGO is active.
pub(crate) fn failure_hint(plan: Option<&PgoPlan>) -> String {
    let Some(plan) = plan else {
        return String::new();
    };
    match plan.mode {
        PgoMode::Generate => format!(
            " — the instrumented PGO build needs LLVM's profile runtime (`libclang_rt.profile`); \
             install clang's compiler-rt/profile runtime, or set \
             ARCHX_PGO_RUNTIME=/path/to/libclang_rt.profile.a if your wrapper clang does not ship it \
             (raw profiles are written to `{}` at run time)",
            plan.raw_dir
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "the profile directory".to_string())
        ),
        PgoMode::Use => format!(
            " — check the PGO profile `{}` (it may be missing, empty, corrupt, or built by an \
             incompatible LLVM version)",
            plan.profdata
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "<unknown>".to_string())
        ),
        PgoMode::Off => String::new(),
    }
}

/// Extra diagnostic for failures while compiling individual modules: only a use build has a
/// profile whose corruption/incompatibility should be named; generate compile failures are
/// ordinary clang diagnostics (the link step adds the runtime hint).
pub(crate) fn compile_failure_hint(plan: Option<&PgoPlan>) -> String {
    match plan {
        Some(plan) if plan.mode == PgoMode::Use => failure_hint(Some(plan)),
        _ => String::new(),
    }
}

fn validate_profile(path: &Path) -> DriverResult<Vec<u8>> {
    let metadata = fs::metadata(path).map_err(|error| {
        DriverError::new(
            error_codes::Code::UnreadableInput,
            format!("cannot read PGO profile `{}`: {error}", path.display()),
        )
    })?;
    if !metadata.is_file() {
        return Err(DriverError::new(
            error_codes::Code::UnreadableInput,
            format!("PGO profile `{}` is not a file", path.display()),
        ));
    }
    if metadata.len() == 0 {
        return Err(DriverError::new(
            error_codes::Code::UnreadableInput,
            format!(
                "PGO profile `{}` is empty; merge the raw profiles first with `llvm-profdata merge`",
                path.display()
            ),
        ));
    }
    fs::read(path).map_err(|error| {
        DriverError::new(
            error_codes::Code::UnreadableInput,
            format!("cannot read PGO profile `{}`: {error}", path.display()),
        )
    })
}

fn pgo_runtime_lib() -> DriverResult<Option<PathBuf>> {
    let Ok(value) = env::var("ARCHX_PGO_RUNTIME") else {
        return Ok(None);
    };
    if value.is_empty() {
        return Ok(None);
    }
    let path = PathBuf::from(value);
    if !path.is_file() {
        return Err(DriverError::new(
            error_codes::Code::UnreadableInput,
            format!(
                "ARCHX_PGO_RUNTIME points to `{}`, which is not a file (point it at a compiler-rt \
                 profile runtime archive such as libclang_rt.profile.a)",
                path.display()
            ),
        ));
    }
    Ok(Some(absolute(&path)))
}

/// Major version of the selected clang, cached for the process (used only to decide whether
/// LLVM's compressed-profile-names toggle exists: raw format v10 / LLVM 22+).
fn clang_major() -> Option<u32> {
    static MAJOR: OnceLock<Option<u32>> = OnceLock::new();
    *MAJOR.get_or_init(|| {
        let clang = toolchain::find_clang()?;
        let output = Command::new(clang).arg("--version").output().ok()?;
        let text = String::from_utf8_lossy(&output.stdout);
        let line = text.lines().find(|line| line.contains("clang version"))?;
        let rest = line.split("version").nth(1)?.trim();
        rest.split('.').next()?.parse::<u32>().ok()
    })
}

fn version_major_of_tool(tool: &Path) -> Option<u32> {
    let output = Command::new(tool).arg("--version").output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let line = text.lines().find(|line| line.contains("LLVM version"))?;
    let rest = line.split("version").nth(1)?.trim();
    rest.split('.').next()?.parse::<u32>().ok()
}

fn command_works(path: &Path) -> bool {
    Command::new(path)
        .arg("--version")
        .output()
        .map(|out| out.status.success())
        .unwrap_or(false)
}

fn rustup_profdata_candidates() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    for var in ["RUSTUP_HOME", "USERPROFILE", "HOME"] {
        if let Ok(base) = env::var(var) {
            if base.is_empty() {
                continue;
            }
            let rustup = if var == "RUSTUP_HOME" {
                PathBuf::from(&base)
            } else {
                PathBuf::from(&base).join(".rustup")
            };
            roots.push(rustup.join("toolchains"));
        }
    }
    let mut found = Vec::new();
    for toolchains in roots {
        let Ok(entries) = fs::read_dir(&toolchains) else {
            continue;
        };
        for entry in entries.flatten() {
            let toolchain = entry.path();
            let lib = toolchain.join("lib").join("rustlib");
            let Ok(targets) = fs::read_dir(&lib) else {
                continue;
            };
            for target in targets.flatten() {
                let bin = target.path().join("bin");
                for name in ["llvm-profdata", "llvm-profdata.exe"] {
                    let candidate = bin.join(name);
                    if candidate.is_file() {
                        found.push(candidate);
                    }
                }
            }
        }
    }
    found
}

/// Finds `llvm-profdata` (used only to print an exact merge command in diagnostics; the build
/// itself never invokes it). Order: `ARCHX_LLVM_PROFDATA`, PATH, clang's sibling directory,
/// common LLVM install paths, then rustup's `llvm-tools` components (preferring the LLVM version
/// matching the active clang).
pub(crate) fn find_llvm_profdata() -> Option<PathBuf> {
    if let Ok(value) = env::var("ARCHX_LLVM_PROFDATA") {
        if !value.is_empty() {
            let path = PathBuf::from(value);
            if command_works(&path) {
                return Some(path);
            }
        }
    }
    for name in [
        "llvm-profdata",
        "llvm-profdata-22",
        "llvm-profdata-21",
        "llvm-profdata-20",
        "llvm-profdata-19",
        "llvm-profdata-18",
        "llvm-profdata-17",
        "llvm-profdata-16",
        "llvm-profdata-15",
    ] {
        let candidate = PathBuf::from(name);
        if command_works(&candidate) {
            return Some(candidate);
        }
    }
    let mut files = Vec::new();
    if let Some(clang) = toolchain::find_clang() {
        if let Some(dir) = clang.parent() {
            for name in ["llvm-profdata", "llvm-profdata.exe"] {
                let candidate = dir.join(name);
                if candidate.is_file() {
                    files.push(candidate);
                }
            }
        }
    }
    for dir in [
        "/usr/lib/llvm-22/bin",
        "/usr/lib/llvm-21/bin",
        "/usr/lib/llvm-20/bin",
        "/usr/lib/llvm-19/bin",
        "/usr/lib/llvm-18/bin",
        "/usr/lib/llvm-17/bin",
        "/usr/lib/llvm-16/bin",
        "/usr/lib/llvm-15/bin",
        "/usr/local/opt/llvm/bin",
        r"C:\Program Files\LLVM\bin",
    ] {
        for name in ["llvm-profdata", "llvm-profdata.exe"] {
            let candidate = Path::new(dir).join(name);
            if candidate.is_file() {
                files.push(candidate);
            }
        }
    }
    files.extend(rustup_profdata_candidates());
    let active = clang_major();
    if let Some(active) = active {
        for candidate in &files {
            if version_major_of_tool(candidate) == Some(active) && command_works(candidate) {
                return Some(candidate.clone());
            }
        }
    }
    files.into_iter().find(|candidate| command_works(candidate))
}

fn missing_profile_error(
    root: &Path,
    stem: &str,
    explicit: Option<&Path>,
    checked: &[PathBuf],
) -> DriverError {
    let dir = profile_dir(root, stem);
    let destination = expected_profdata(root, stem);
    let raw = raw_files_in(&dir);
    let tool = find_llvm_profdata();
    let merge_tool = tool
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "llvm-profdata".to_string());
    let merge_hint = if raw.is_empty() {
        format!(
            "no raw profiles exist in `{}` yet: run the instrumented binary once to train it",
            absolute(&dir).display()
        )
    } else {
        format!(
            "{} raw profile(s) exist in `{}`; merge them first with:\n  `{merge_tool}` merge -o `{}` `{}/*.profraw`",
            raw.len(),
            absolute(&dir).display(),
            absolute(&destination).display(),
            absolute(&dir).display()
        )
    };
    let tool_hint = if tool.is_none() {
        "\n  (`llvm-profdata` was not found on PATH or in common LLVM locations; install LLVM tools or set ARCHX_LLVM_PROFDATA=/path/to/llvm-profdata)"
    } else {
        ""
    };
    let checked_list = checked
        .iter()
        .map(|p| format!("`{}`", p.display()))
        .collect::<Vec<_>>()
        .join(", ");
    let checked_text = match explicit {
        Some(path) => format!(
            "ARCHX_PGO_PROFILE points to `{}`, which does not exist",
            path.display()
        ),
        None => format!(
            "looked for {checked_list} (per-benchmark `pgo/<target>/default.profdata`, flat `pgo/<target>.profdata`, and legacy `pgo/default.profdata`)"
        ),
    };
    let expected_display = absolute(&destination).display().to_string();
    DriverError::new(
        error_codes::Code::UnreadableInput,
        format!(
            "profile `pgo` needs instrumented profile data at `{expected_display}` (or set ARCHX_PGO_PROFILE); --pgo=use resolves per-benchmark profiles: {checked_text}\n  generate with `--pgo=generate` (or `--profile pgo` on a pre-generated profile), run the training workload, then merge with `llvm-profdata merge`; {merge_hint}{tool_hint}"
        ),
    )
}

fn plan_generate(root: &Path, stem: &str) -> DriverResult<PgoPlan> {
    let dir = profile_dir(root, stem);
    fs::create_dir_all(&dir).map_err(|error| {
        DriverError::new(
            error_codes::Code::TemporaryFileFailed,
            format!(
                "cannot create PGO profile directory `{}`: {error}",
                absolute(&dir).display()
            ),
        )
    })?;
    let abs_dir = absolute(&dir);
    let stale = raw_files_in(&abs_dir);
    for path in &stale {
        fs::remove_file(path).map_err(|error| {
            DriverError::new(
                error_codes::Code::TemporaryFileFailed,
                format!(
                    "cannot clear stale raw PGO profile `{}`: {error}",
                    path.display()
                ),
            )
        })?;
    }
    if !stale.is_empty() {
        println!(
            "pgo: cleared {} stale raw profile file(s) from `{}`",
            stale.len(),
            abs_dir.display()
        );
    }
    let runtime_lib = pgo_runtime_lib()?;
    let mut compile_flags = vec![format!("-fprofile-generate={}", abs_dir.display())];
    // LLVM 22's raw profile format v10 compresses the function-name section with zlib by
    // default. Disabling that toggle keeps the raw profiles readable by llvm-profdata builds
    // without zlib (e.g. rustup's llvm-tools); older LLVM has no such toggle and does not
    // compress names. The option is only emitted when the active clang is LLVM 22+.
    if clang_major().is_some_and(|major| major >= 22) {
        compile_flags.push("-mllvm".to_string());
        compile_flags.push("-enable-name-compression=false".to_string());
    }
    let generate_flag = format!("-fprofile-generate={}", abs_dir.display());
    let profdata = absolute(&expected_profdata(root, stem));
    let manifest_path = manifest_for(&profdata);
    println!(
        "pgo: instrumented build -> raw profiles in `{}`; after training merge with `llvm-profdata merge -o {} {}/*.profraw`",
        abs_dir.display(),
        profdata.display(),
        abs_dir.display()
    );
    Ok(PgoPlan {
        mode: PgoMode::Generate,
        profdata: Some(profdata),
        manifest_path: Some(manifest_path),
        raw_dir: Some(abs_dir),
        expected_manifest: None,
        compile_flags,
        generate_flag: Some(generate_flag),
        use_flag: None,
        runtime_lib,
        cache_salt: "pgo-generate".to_string(),
    })
}

fn plan_use(root: &Path, stem: &str) -> DriverResult<PgoPlan> {
    let mut checked: Vec<PathBuf> = Vec::new();
    let explicit = env::var("ARCHX_PGO_PROFILE").ok().filter(|v| !v.is_empty());
    let path = if let Some(value) = &explicit {
        let path = PathBuf::from(value);
        if !path.is_file() {
            return Err(missing_profile_error(
                root,
                stem,
                Some(&path),
                std::slice::from_ref(&path),
            ));
        }
        path
    } else {
        let base = profile_base(root);
        let candidates = [
            profile_dir(root, stem).join("default.profdata"),
            base.join(format!("{}.profdata", safe_component(stem))),
            legacy_profile(root),
        ];
        let found = candidates.iter().find(|c| c.is_file()).cloned();
        checked.extend(candidates.iter().cloned());
        match found {
            Some(path) => path,
            None => {
                return Err(missing_profile_error(root, stem, None, &checked));
            }
        }
    };
    let bytes = validate_profile(&path)?;
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in &bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    let abs_path = absolute(&path);
    let manifest_path = manifest_for(&abs_path);
    let expected_manifest = if manifest_path.is_file() {
        Some(parse_manifest(&manifest_path)?)
    } else {
        None
    };
    let flag = format!("-fprofile-use={}", abs_path.display());
    let compile_flags = vec![
        flag.clone(),
        "-mllvm".to_string(),
        "-pgo-warn-missing-function".to_string(),
    ];
    println!("pgo: using profile `{}`", abs_path.display());
    Ok(PgoPlan {
        mode: PgoMode::Use,
        profdata: Some(abs_path),
        manifest_path: Some(manifest_path),
        raw_dir: None,
        expected_manifest,
        compile_flags,
        generate_flag: None,
        use_flag: Some(flag),
        runtime_lib: None,
        cache_salt: format!("pgo-use:{:016x}:{}", hash, bytes.len()),
    })
}

/// Resolves the per-benchmark profile plan for one compile/build target.
pub(crate) fn plan(root: &Path, stem: &str, mode: PgoMode) -> DriverResult<Option<PgoPlan>> {
    match mode {
        PgoMode::Off => Ok(None),
        PgoMode::Generate => Ok(Some(plan_generate(root, stem)?)),
        PgoMode::Use => Ok(Some(plan_use(root, stem)?)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_modes_and_rejects_unknown() {
        assert_eq!(PgoMode::parse("off"), Some(PgoMode::Off));
        assert_eq!(PgoMode::parse("generate"), Some(PgoMode::Generate));
        assert_eq!(PgoMode::parse("use"), Some(PgoMode::Use));
        assert_eq!(PgoMode::parse("auto"), None);
        assert!(parse_mode("bogus").is_err());
    }

    #[test]
    fn sanitises_profile_components() {
        assert_eq!(safe_component("full_tour_speed"), "full_tour_speed");
        assert_eq!(safe_component("../evil"), ".._evil");
        assert_eq!(safe_component(".."), "default");
        assert_eq!(safe_component(""), "default");
        assert_eq!(safe_component("a/b\\c"), "a_b_c");
    }

    #[test]
    fn manifest_path_is_a_sibling_of_the_profile() {
        assert_eq!(
            manifest_for(Path::new("pgo/full_tour/default.profdata")),
            PathBuf::from("pgo/full_tour/default.profdata.manifest")
        );
    }

    #[test]
    fn ir_hash_is_stable_and_hash_sensitive() {
        assert_eq!(ir_hash("define i32 @main() { ret i32 0 }"), ir_hash("define i32 @main() { ret i32 0 }"));
        assert_ne!(ir_hash("a"), ir_hash("b"));
    }
}
