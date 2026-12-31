//! Subcommand implementations: `archx migrate`, `archx check`, `archx explain-perf`,
//! and the `--help` text. Types and shared helpers live in the crate root.
use std::env;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

use super::*;

pub(super) fn print_help() {
    println!("archx {VERSION} — a small readable language that compiles to LLVM IR");
    println!();
    println!("USAGE:");
    println!("    archx <file.archx.lang> [options]");
    println!();
    println!("FILE EXTENSIONS:");
    println!("    .archx.lang, .archx.lg, .ax.lang, .ax.lg");
    println!();
    println!("OPTIONS:");
    println!("    -o, --output <file>   output path (default depends on --crate-type)");
    println!("    --target <name>       cross-compile target (`archx target list` shows all four triples)");
    println!("    --sysroot <dir>       sysroot forwarded to clang for cross toolchains");
    println!("    --crate-type <bin|lib|staticlib|cdylib>  artifact kind (default `bin`; see docs/USAGE.md)");
    println!("                          `lib` -> .axlib archive with interfaces, `staticlib` -> C-linkable archive,");
    println!("                          `cdylib` -> shared library, with C-ABI wrappers and a .symbols.json map");
    println!("    -O <0|1|2|3|s>        clang optimisation level (default `-O2`, see docs/USAGE.md)");
    println!("    --profile <name>      built-in single-file profile: debug, release, hardened (default release/-O2)");
    println!("    --dialect <compat|native>  override the module's dialect directive");
    println!("    --message-format=json  emit diagnostics as one JSON object per line on stderr");
    println!("    --explain [CODE]      explain an error code, or list them all");
    println!("    explain [CODE]        same as --explain (documented subcommand spelling)");
    println!("    --dialect-matrix      print every compat/native divergence the compiler decides");
    println!("    --grammar             print the canonical formal EBNF grammar for both dialects");
    println!("    --grammar-selftest    run grammar contract and parser differential probes");
    println!("    --grammar-validate <file>...  verify the grammar accepts files and agrees with the parser");
    println!("    explain-perf [--min-tier=static|iterator|any|heap|unwind] <file>");
    println!("                          show what each expression costs and how to make it cheaper");
    println!("    check --against-python [--format=junit] [--output=FILE] <path>...");
    println!("                          run CPython on the same file and compare stdout (see docs/USAGE.md)");
    println!("    migrate --to=native [--output=FILE] <file>");
    println!("                          rewrite a compat module as native-dialect source (see docs/USAGE.md)");
    println!("    fmt [--check] [--dialect <compat|native>] [--stdout] [-o <file>] <path>...");
    println!("                          format Archx sources in place (4-space canonical style; --check exits 1 on drift)");
    println!("    build [--manifest-path <path>] [--profile <name>] [-O <0|1|2|3|s>] [--lto <thin|full|off>] [--offline]");
    println!("                          [--pgo <generate|use|off>] [--target <name>] [--sysroot <dir>]");
    println!("                          compile every target of the project described by `archx.toml`");
    println!("                          profiles: debug, release, hardened, pgo, bolt, ubsan, msan, tsan, hwasan, cfi, safe-stack, shadow-call-stack (default `dev`; manifest [profile.*])");
    println!("                          --pgo=generate/--pgo=use: instrumented IR-PGO pipeline, per-target profiles under pgo/<target>/");
    println!("    run [--manifest-path <path>] [--profile <name>] [--bin <name>] [--] [program args...]");
    println!("                          build and run a project binary (or `archx run <module> [options]` for one module)");
    println!("    test [--manifest-path <path>] [--profile <name>] [filter]");
    println!("                          discover and run tests under `tests/` (or test_*/*_test sources)");
    println!("    clean [--manifest-path <path>] [--profile <name>]");
    println!("                          remove project build artifacts (`target/`, `.archx-obj/` caches) only");
    println!("    target list           print the supported cross-compilation targets and clang triples");
    println!("    add [--manifest-path <path>] <name>[@<requirement>]...");
    println!("                          resolve packages from the local registry, vendor them, update `archx.lock`");
    println!("    --emit-ir             print the generated LLVM IR of the named module and exit");
    println!("                          (its imports appear as extern declarations — always one valid module)");
    println!("    --emit-interface      print the module's .axi interface file and exit");
    println!("    --lto <thin|full|off> link-time optimization across modules (default off; needs lld on Linux/Windows)");
    println!("    --pgo <generate|use|off>  instrumented IR PGO for project builds and single-file compiles");
    println!("                          (profiles stored per benchmark under `pgo/<stem>/`; use `llvm-profdata merge`)");
    println!("    --emit-opt-ir         with --lto=full (single module build): also write the post-LTO optimized IR to <output>.opt.ll");
    println!("    --sanitizer <name>    sanitizer/hardening profile for a single-module build (AX-098):");
    println!("                          ubsan, msan, tsan, hwasan, cfi, safe-stack, shadow-call-stack");
    println!("    sanitizer list        list sanitizer profiles, targets, flags and runtime requirements");
    println!("    sanitizer flags <name>  print machine-readable flags/env for scripts (ci/sanitizers.py)");
    println!("    archx run <module> [options]");
    println!("                          compile and run a module by source path or dotted module name");
    println!("                          (the root module's `__name__` is `\"__main__\"`)");
    println!("    --run                 compile, then run the resulting program (`-- args...` forwards arguments)");
    println!("    --dialect <name>      override the module's `# archx: dialect=…` (compat|native)");
    println!("    -h, --help            show this help");
    println!("    -V, --version         show the version");
}

/// `archx migrate --to=native <file>`: the AX-019 source rewriter.
///
/// Parses a compat-dialect (or plain-Python) module and re-emits it as canonical native-dialect
/// source on stdout (or `--output`). A migration report on stderr lists the constructs whose
/// *semantics* change under the native contract. The input need not carry an archx directive and
/// may use any extension — `.py` files are the expected case.
pub(super) fn migrate_command(args: &[String], json: bool) -> Result<i32, DriverError> {
    let mut to: Option<String> = None;
    let mut output: Option<PathBuf> = None;
    let mut input: Option<PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        match arg {
            "--to" => {
                i += 1;
                to = Some(
                    args.get(i)
                        .ok_or_else(|| {
                            DriverError::new(
                                error_codes::Code::MissingOptionValue,
                                "missing value after `--to`",
                            )
                        })?
                        .clone(),
                );
            }
            "-o" | "--output" => {
                i += 1;
                output = Some(PathBuf::from(args.get(i).ok_or_else(|| {
                    DriverError::new(
                        error_codes::Code::MissingOptionValue,
                        "missing value after `--output`",
                    )
                })?));
            }
            other if other.starts_with("--to=") => {
                to = Some(other["--to=".len()..].to_string());
            }
            other if other.starts_with("--output=") => {
                output = Some(PathBuf::from(&other["--output=".len()..]));
            }
            other if other.starts_with('-') => {
                return Err(DriverError::new(
                    error_codes::Code::UnknownOption,
                    format!("unknown option `{other}` for `migrate`"),
                ));
            }
            other => {
                if input.is_some() {
                    return Err(DriverError::new(
                        error_codes::Code::MultipleInputs,
                        "`archx migrate` takes one input file",
                    ));
                }
                input = Some(PathBuf::from(other));
            }
        }
        i += 1;
    }

    match to.as_deref() {
        Some("native") => {}
        Some(other) => {
            return Err(DriverError::new(
                error_codes::Code::UnknownOption,
                format!("unknown migration target `{other}` (the only target today is `--to=native`)"),
            ))
        }
        None => {
            return Err(DriverError::new(
                error_codes::Code::MissingOptionValue,
                "`archx migrate` needs a target: `--to=native`",
            ))
        }
    }
    let input = input.ok_or_else(|| {
        DriverError::new(
            error_codes::Code::MissingOptionValue,
            "`archx migrate` needs an input file",
        )
    })?;
    let source = fs::read_to_string(&input).map_err(|error| {
        DriverError::new(
            error_codes::Code::UnreadableInput,
            format!("cannot read `{}`: {error}", input.display()),
        )
    })?;

    let migration = match migrate::migrate_to_native(&source) {
        Ok(migration) => migration,
        Err(diagnostic) => return Err(source_failure(&source, &input, &diagnostic, json)),
    };

    if !migration.notes.is_empty() {
        eprintln!("migration notes for `{}`:", input.display());
        for note in &migration.notes {
            eprintln!("  {}:{}: {}", note.line, note.col, note.message);
        }
    }
    if !migration.refusals.is_empty() {
        eprintln!("migration refused for `{}`:", input.display());
        for refusal in &migration.refusals {
            eprintln!("  {}:{}: {}", refusal.line, refusal.col, refusal.message);
        }
        eprintln!("  no output written; fix the refused constructs or keep the module compat");
        return Ok(1);
    }
    match output {
        Some(path) => {
            fs::write(&path, &migration.source).map_err(|error| {
                DriverError::new(
                    error_codes::Code::UnreadableInput,
                    format!("cannot write `{}`: {error}", path.display()),
                )
            })?;
            eprintln!("wrote `{}`", path.display());
        }
        None => print!("{}", migration.source),
    }
    Ok(0)
}

/// `archx check --against-python <path>...`: the compat gate (AX-017).
///
/// Compiles every file, runs it next to CPython on the same bytes, and compares stdout. Exits 0 only
/// when everything that ran agreed; 2 when nothing could be compared, so a machine without `python3`
/// cannot silently pass.
pub(super) fn check_command(args: &[String]) -> Result<i32, DriverError> {
    let mut files: Vec<PathBuf> = Vec::new();
    let mut format = check::Format::Human;
    let mut output: Option<PathBuf> = None;
    let mut against_python = false;
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        match arg {
            "--against-python" => against_python = true,
            "--format" => {
                i += 1;
                let name = args.get(i).ok_or_else(|| {
                    DriverError::new(
                        error_codes::Code::MissingOptionValue,
                        "missing value after `--format`",
                    )
                })?;
                format = check::Format::parse(name).ok_or_else(|| {
                    DriverError::new(
                        error_codes::Code::UnknownOption,
                        format!("unknown format `{name}` (expected `human` or `junit`)"),
                    )
                })?;
            }
            "--output" => {
                i += 1;
                let path = args.get(i).ok_or_else(|| {
                    DriverError::new(
                        error_codes::Code::MissingOptionValue,
                        "missing value after `--output`",
                    )
                })?;
                output = Some(PathBuf::from(path));
            }
            other if other.starts_with("--format=") => {
                let name = &other["--format=".len()..];
                format = check::Format::parse(name).ok_or_else(|| {
                    DriverError::new(
                        error_codes::Code::UnknownOption,
                        format!("unknown format `{name}` (expected `human` or `junit`)"),
                    )
                })?;
            }
            other if other.starts_with("--output=") => {
                output = Some(PathBuf::from(&other["--output=".len()..]));
            }
            other if other.starts_with('-') => {
                return Err(DriverError::new(
                    error_codes::Code::UnknownOption,
                    format!("unknown option `{other}` for `check`"),
                ));
            }
            other => files.push(PathBuf::from(other)),
        }
        i += 1;
    }

    if !against_python {
        return Err(DriverError::new(
            error_codes::Code::UnknownOption,
            "`archx check` needs a reference implementation: `--against-python`",
        ));
    }
    if files.is_empty() {
        return Err(DriverError::new(
            error_codes::Code::MissingOptionValue,
            "`archx check` needs at least one file or directory",
        ));
    }

    let files = check::collect(&files).map_err(|error| {
        DriverError::new(error_codes::Code::UnreadableInput, format!("{error}"))
    })?;

    // The compiler under test is this binary, so the gate can never test a different build than the
    // one the user invoked.
    let self_path = env::current_exe().map_err(|error| {
        DriverError::new(
            error_codes::Code::UnreadableInput,
            format!("cannot locate this compiler: {error}"),
        )
    })?;
    let work_dir = env::temp_dir().join(format!("archx-check-{}", std::process::id()));
    let (exit, text) = check::run(&self_path, &files, &work_dir, format);
    let _ = std::fs::remove_dir_all(&work_dir);

    match output {
        Some(path) => {
            std::fs::write(&path, text).map_err(|error| {
                DriverError::new(
                    error_codes::Code::UnreadableInput,
                    format!("cannot write `{}`: {error}", path.display()),
                )
            })?;
            println!("wrote {} (exit code {exit})", path.display());
        }
        None => print!("{text}"),
    }
    Ok(exit)
}

/// AX-101: `archx test` — discovers project test programs, compiles each with the selected
/// profile, and runs it; exit code 0 means every test exited 0.
///
/// Test discovery:
/// 1. If `<root>/tests/` exists, every Archx source below it (recursively, sorted) is a test.
/// 2. Otherwise `test.archx.lang`, `test_*.archx.lang`, and `*_test.archx.lang` sources at the
///    project root or under `src/` are discovered.
///
/// Each test is an ordinary Archx binary whose entry is its top-level script/`main`; project
/// sources (`<root>` and `<root>/src`) are added as module search roots after the test's own
/// directory so `tests/test_x.archx.lang` can `from util import ...`.
pub(super) fn test_command(args: &[String], json: bool) -> DriverResult<i32> {
    let mut manifest_path: Option<PathBuf> = None;
    let mut profile = String::from("dev");
    let mut explicit_profile = false;
    let mut opt_override: Option<String> = None;
    let mut lto_override: Option<LtoMode> = None;
    let mut offline = false;
    let mut build_target = target::Target::host();
    let mut sysroot: Option<PathBuf> = None;
    let mut filter: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        match arg {
            "-h" | "--help" => {
                println!("usage: archx test [--manifest-path <path>] [--profile <name>] [-O <0|1|2|3|s>]");
                println!("                  [--lto <thin|full|off>] [--offline] [--target <name>] [--sysroot <dir>] [filter]");
                println!("  discovers and runs Archx test programs under `tests/` (or `test_*`/`*_test` sources)");
                return Ok(0);
            }
            "--offline" => offline = true,
            "--manifest-path" => {
                i += 1;
                manifest_path = Some(PathBuf::from(args.get(i).ok_or_else(|| {
                    DriverError::new(
                        error_codes::Code::MissingOptionValue,
                        "missing value after `--manifest-path`",
                    )
                })?));
            }
            other if other.starts_with("--manifest-path=") => {
                manifest_path = Some(PathBuf::from(&other["--manifest-path=".len()..]));
            }
            "--profile" => {
                i += 1;
                profile = args
                    .get(i)
                    .ok_or_else(|| {
                        DriverError::new(
                            error_codes::Code::MissingOptionValue,
                            "missing value after `--profile`",
                        )
                    })?
                    .clone();
                explicit_profile = true;
            }
            other if other.starts_with("--profile=") => {
                profile = other["--profile=".len()..].to_string();
                explicit_profile = true;
            }
            "-O" | "--opt-level" => {
                i += 1;
                let level = args.get(i).ok_or_else(|| {
                    DriverError::new(
                        error_codes::Code::MissingOptionValue,
                        "missing value after `-O` (expected 0, 1, 2, 3 or s)",
                    )
                })?;
                opt_override = Some(opt_flag(level)?);
            }
            "--lto" => {
                i += 1;
                let mode = args.get(i).ok_or_else(|| {
                    DriverError::new(
                        error_codes::Code::MissingOptionValue,
                        "missing value after `--lto` (expected thin, full or off)",
                    )
                })?;
                lto_override = Some(parse_lto_mode(mode)?);
            }
            other if other.starts_with("--lto=") => {
                lto_override = Some(parse_lto_mode(&other["--lto=".len()..])?);
            }
            "--target" => {
                i += 1;
                let value = args.get(i).ok_or_else(|| {
                    DriverError::new(
                        error_codes::Code::MissingOptionValue,
                        "missing value after `--target` (expected a target name from `archx target list`)",
                    )
                })?;
                build_target = target::parse_target(value)
                    .map_err(|msg| DriverError::new(error_codes::Code::UnknownOption, msg))?;
            }
            other if other.starts_with("--target=") => {
                build_target = target::parse_target(&other["--target=".len()..])
                    .map_err(|msg| DriverError::new(error_codes::Code::UnknownOption, msg))?;
            }
            "--sysroot" => {
                i += 1;
                let value = args.get(i).ok_or_else(|| {
                    DriverError::new(
                        error_codes::Code::MissingOptionValue,
                        "missing value after `--sysroot`",
                    )
                })?;
                sysroot = Some(PathBuf::from(value));
            }
            other if other.starts_with("--sysroot=") => {
                sysroot = Some(PathBuf::from(&other["--sysroot=".len()..]));
            }
            other if other.len() > 2 && other.starts_with("-O") => {
                opt_override = Some(opt_flag(&other[2..])?);
            }
            other if other.starts_with('-') => {
                return Err(DriverError::new(
                    error_codes::Code::UnknownOption,
                    format!("unknown option `{other}` for `test` (try `archx --help`)"),
                ));
            }
            other => {
                if filter.is_some() {
                    return Err(DriverError::new(
                        error_codes::Code::MultipleInputs,
                        "`archx test` takes at most one test-name filter",
                    ));
                }
                filter = Some(other.to_string());
            }
        }
        i += 1;
    }

    let project = load_build_project(manifest_path.as_deref(), json, "test")?;
    let profile = resolve_profile(
        &project,
        &profile,
        explicit_profile,
        opt_override,
        lto_override,
        build_target,
        None,
    )?;
    if build_target != target::Target::host() {
        return Err(DriverError::new(
            error_codes::Code::UnknownOption,
            format!(
                "`archx test` runs test binaries on the host and cannot test `--target {}` (host is {})",
                build_target.name(),
                target::Target::host().name()
            ),
        ));
    }
    let build = ProjectBuild::new(project, profile, offline, build_target, sysroot)?;
    let discovered = discover_tests(&build.project.root);
    let tests: Vec<PathBuf> = discovered
        .into_iter()
        .filter(|path| match &filter {
            Some(needle) => test_display_name(&build.project.root, path).contains(needle),
            None => true,
        })
        .collect();
    let test_dir = build.out_dir.join("tests");
    fs::create_dir_all(&test_dir).map_err(|error| {
        DriverError::new(
            error_codes::Code::TemporaryFileFailed,
            format!("cannot create `{}`: {error}", test_dir.display()),
        )
    })?;
    println!(
        "running {} test(s) with profile `{}`",
        tests.len(),
        build.profile.name
    );
    let mut used_names: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut passed = 0usize;
    let mut failed = 0usize;
    let mut failures: Vec<(String, Option<i32>, String, String)> = Vec::new();
    for test_path in &tests {
        let name = test_display_name(&build.project.root, test_path);
        let base_stem = test_binary_stem(&build.project.root, test_path);
        let mut stem = base_stem.clone();
        let mut suffix = 2usize;
        while !used_names.insert(stem.clone()) {
            stem = format!("{base_stem}-{suffix}");
            suffix += 1;
        }
        let output = exe_in(&test_dir, &stem, build.target);
        let pgo_plan = if build.profile.pgo_mode.active() {
            pgo::plan(&build.project.root, &stem, build.profile.pgo_mode)?
        } else {
            None
        };
        let mut options = build.compile_options_with_pgo(
            output.clone(),
            library::CrateType::Bin,
            false,
            Vec::new(),
            true,
            pgo_plan,
        );
        // Tests live outside `src/`, so make the project root and its `src/` explicit search roots.
        // Project sources still shadow vendored packages, matching `archx build`.
        let mut roots = vec![build.project.root.clone(), build.project.root.join("src")];
        for extra in &options.extra_roots {
            if !roots.contains(extra) {
                roots.push(extra.clone());
            }
        }
        options.extra_roots = roots;
        compile_module(test_path, &options, json)?;
        let run = Command::new(&output)
            .current_dir(&build.project.root)
            .output();
        match run {
            Ok(out) if out.status.success() => {
                passed += 1;
                println!("test {name} ... ok");
            }
            Ok(out) => {
                failed += 1;
                println!("test {name} ... FAILED");
                failures.push((
                    name,
                    out.status.code(),
                    String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n"),
                    String::from_utf8_lossy(&out.stderr).replace("\r\n", "\n"),
                ));
            }
            Err(error) => {
                failed += 1;
                println!("test {name} ... FAILED");
                failures.push((
                    name,
                    None,
                    String::new(),
                    format!("failed to run test binary `{}`: {error}", output.display()),
                ));
            }
        }
    }
    if failed > 0 {
        println!();
        for (name, code, stdout, stderr) in &failures {
            println!("---- {name} ----");
            match code {
                Some(code) => println!("exit code: {code}"),
                None => println!("exit code: none (terminated by signal)"),
            }
            if !stdout.is_empty() {
                println!("stdout:\n{}", stdout.trim_end_matches('\n'));
            }
            if !stderr.is_empty() {
                println!("stderr:\n{}", stderr.trim_end_matches('\n'));
            }
        }
        println!("test result: FAILED. {passed} passed; {failed} failed");
        return Ok(1);
    }
    println!("test result: ok. {passed} passed; 0 failed");
    Ok(0)
}

/// AX-101: project-relative test name with forward slashes (for display and filters).
fn test_display_name(root: &Path, path: &Path) -> String {
    let relative = path.strip_prefix(root).unwrap_or(path);
    let text = relative.to_string_lossy().replace('\\', "/");
    text.trim_start_matches("./").to_string()
}

/// AX-101: whether a source stem follows the fallback test naming convention.
fn is_test_stem(stem: &str) -> bool {
    stem == "test" || stem == "tests" || stem.starts_with("test_") || stem.ends_with("_test")
}

/// AX-101: deterministic test discovery (see `test_command`).
fn discover_tests(root: &Path) -> Vec<PathBuf> {
    fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(read) = fs::read_dir(dir) else {
            return;
        };
        let mut entries: Vec<PathBuf> = read.filter_map(|entry| entry.ok().map(|e| e.path())).collect();
        entries.sort();
        for entry in entries {
            let Ok(meta) = fs::symlink_metadata(&entry) else {
                continue;
            };
            let file_type = meta.file_type();
            if file_type.is_symlink() {
                continue;
            }
            if file_type.is_dir() {
                let name = entry.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if matches!(name, "target" | ".archx-obj" | ".git") {
                    continue;
                }
                collect(&entry, out);
            } else if file_type.is_file() && has_valid_archx_extension(&entry) {
                out.push(entry);
            }
        }
    }

    let tests_dir = root.join("tests");
    if tests_dir.is_dir() {
        let mut found = Vec::new();
        collect(&tests_dir, &mut found);
        return found;
    }

    let mut found = Vec::new();
    let src = root.join("src");
    if src.is_dir() {
        collect(&src, &mut found);
    }
    if let Ok(read) = fs::read_dir(root) {
        for entry in read.filter_map(|entry| entry.ok().map(|e| e.path())) {
            if let Ok(meta) = fs::symlink_metadata(&entry) {
                if meta.file_type().is_file() && has_valid_archx_extension(&entry) {
                    found.push(entry);
                }
            }
        }
    }
    found.retain(|path| is_test_stem(&source_stem(path)));
    found.sort();
    found.dedup();
    found
}

/// AX-101: a collision-free output stem for a test source.
fn test_binary_stem(root: &Path, path: &Path) -> String {
    let relative = path.strip_prefix(root).unwrap_or(path);
    let mut parts: Vec<String> = relative
        .components()
        .filter_map(|component| match component {
            Component::Normal(part) => Some(part.to_string_lossy().to_string()),
            _ => None,
        })
        .collect();
    let file = parts.pop().unwrap_or_else(|| "test.archx.lang".to_string());
    parts.push(source_stem(Path::new(&file)));
    let mut safe: String = parts
        .join("-")
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.') {
                c
            } else {
                '_'
            }
        })
        .collect();
    if safe.is_empty() {
        safe = "test".to_string();
    }
    safe
}

/// AX-101: `archx clean` — remove project build artifacts only (`target/` and `.archx-obj/`
/// caches). Never touches sources, manifests, lockfiles, or vendored package files, refuses to
/// follow symlinks, and with `--profile <name>` removes only `target/<profile>/`.
pub(super) fn clean_command(args: &[String], json: bool) -> DriverResult<i32> {
    let mut manifest_path: Option<PathBuf> = None;
    let mut profile: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        match arg {
            "-h" | "--help" => {
                println!("usage: archx clean [--manifest-path <path>] [--profile <name>]");
                println!("  removes <root>/target and .archx-obj object caches (with --profile, only target/<profile>)");
                return Ok(0);
            }
            "--manifest-path" => {
                i += 1;
                manifest_path = Some(PathBuf::from(args.get(i).ok_or_else(|| {
                    DriverError::new(
                        error_codes::Code::MissingOptionValue,
                        "missing value after `--manifest-path`",
                    )
                })?));
            }
            other if other.starts_with("--manifest-path=") => {
                manifest_path = Some(PathBuf::from(&other["--manifest-path=".len()..]));
            }
            "--profile" => {
                i += 1;
                profile = Some(
                    args.get(i)
                        .ok_or_else(|| {
                            DriverError::new(
                                error_codes::Code::MissingOptionValue,
                                "missing value after `--profile`",
                            )
                        })?
                        .clone(),
                );
            }
            other if other.starts_with("--profile=") => {
                profile = Some(other["--profile=".len()..].to_string());
            }
            other if other.starts_with('-') => {
                return Err(DriverError::new(
                    error_codes::Code::UnknownOption,
                    format!("unknown option `{other}` for `clean` (try `archx --help`)"),
                ));
            }
            other => {
                return Err(DriverError::new(
                    error_codes::Code::UnknownOption,
                    format!("unexpected argument `{other}` for `clean` (try `archx --help`)"),
                ));
            }
        }
        i += 1;
    }
    // Note: clean deliberately uses the unfiltered `load_project` and never parses sources.
    let project = load_project(manifest_path.as_deref(), json, "clean")?;
    if let Some(name) = &profile {
        validate_profile_selection(&project.manifest, name, true)?;
        if name.contains('/') || name.contains('\\') || name == "." || name == ".." {
            return Err(DriverError::new(
                error_codes::Code::UnknownOption,
                format!("invalid profile name `{name}` for `clean`"),
            ));
        }
    }
    // Canonicalize the project root before touching anything so every deletion target is proven
    // to be inside it; only fixed artifact names (`target`, `.archx-obj`) are ever removed.
    let root = fs::canonicalize(&project.root).map_err(|error| {
        DriverError::new(
            error_codes::Code::UnreadableInput,
            format!("cannot resolve project root `{}`: {error}", project.root.display()),
        )
    })?;
    let mut removed_any = false;
    if let Some(name) = &profile {
        let target_root = root.join("target");
        match fs::symlink_metadata(&target_root) {
            Ok(meta) if meta.file_type().is_symlink() => {
                // Never traverse through a symlinked `target/` to reach `target/<profile>/`.
                // Unlink the link itself; its destination is outside clean's authority.
                if remove_build_artifact(&target_root)? {
                    println!("removed `{}`", project.root.join("target").display());
                    removed_any = true;
                }
            }
            Ok(meta) if !meta.file_type().is_dir() => {
                return Err(DriverError::new(
                    error_codes::Code::UnreadableInput,
                    format!(
                        "refusing to remove `{}`: expected a build-artifact directory, found a file",
                        project.root.join("target").display()
                    ),
                ));
            }
            Ok(_) => {
                let target = target_root.join(name);
                if remove_build_artifact(&target)? {
                    println!("removed `{}`", project.root.join("target").join(name).display());
                    removed_any = true;
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(DriverError::new(
                    error_codes::Code::TemporaryFileFailed,
                    format!("cannot inspect `{}`: {error}", target_root.display()),
                ))
            }
        }
    } else {
        let target = root.join("target");
        if remove_build_artifact(&target)? {
            println!("removed `{}`", project.root.join("target").display());
            removed_any = true;
        }
        let mut caches = Vec::new();
        collect_cache_dirs(&root, &mut caches, 0);
        for cache in caches {
            if remove_build_artifact(&cache)? {
                let relative = cache.strip_prefix(&root).unwrap_or(&cache);
                println!("removed `{}`", project.root.join(relative).display());
                removed_any = true;
            }
        }
    }
    if !removed_any {
        println!("nothing to clean");
    }
    Ok(0)
}

/// AX-101: deletes one known build-artifact path. Symlinks are unlinked, never followed; a
/// non-directory file at a build-artifact location is refused rather than deleted.
fn remove_build_artifact(path: &Path) -> DriverResult<bool> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => {
            return Err(DriverError::new(
                error_codes::Code::TemporaryFileFailed,
                format!("cannot inspect `{}`: {error}", path.display()),
            ))
        }
    };
    let file_type = metadata.file_type();
    if file_type.is_symlink() {
        // Unlink only the symlink itself; never traverse into its target.
        if let Err(first) = fs::remove_file(path) {
            fs::remove_dir(path).map_err(|second| {
                DriverError::new(
                    error_codes::Code::TemporaryFileFailed,
                    format!(
                        "cannot remove symlink `{}`: {first} / {second}",
                        path.display()
                    ),
                )
            })?;
        }
        return Ok(true);
    }
    if file_type.is_dir() {
        fs::remove_dir_all(path).map_err(|error| {
            DriverError::new(
                error_codes::Code::TemporaryFileFailed,
                format!("cannot remove `{}`: {error}", path.display()),
            )
        })?;
        return Ok(true);
    }
    Err(DriverError::new(
        error_codes::Code::UnreadableInput,
        format!(
            "refusing to remove `{}`: expected a build-artifact directory, found a file",
            path.display()
        ),
    ))
}

/// AX-101: finds `.archx-obj` cache directories under the project without following symlinks.
fn collect_cache_dirs(dir: &Path, out: &mut Vec<PathBuf>, depth: usize) {
    if depth > 64 {
        return;
    }
    let Ok(read) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<PathBuf> = read.filter_map(|entry| entry.ok().map(|e| e.path())).collect();
    entries.sort();
    for entry in entries {
        let Ok(metadata) = fs::symlink_metadata(&entry) else {
            continue;
        };
        let file_type = metadata.file_type();
        if file_type.is_symlink() || !file_type.is_dir() {
            continue;
        }
        let name = entry.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if name == ".archx-obj" {
            out.push(entry);
            continue;
        }
        if matches!(name, "target" | ".git") {
            continue;
        }
        collect_cache_dirs(&entry, out, depth + 1);
    }
}

/// `archx explain-perf <file>`: tier annotation with a concrete fix per note (AX-018).
///
/// Runs the front end only — no clang, no linking — so it is fast enough to use as a save hook, and it
/// works on a module that does not build yet (the point is to show what *would* be slow).
pub(super) fn explain_perf_command(args: &[String], json: bool) -> Result<i32, DriverError> {
    let mut files: Vec<PathBuf> = Vec::new();
    let mut min_tier: Option<explain_perf::Tier> = None;
    for arg in args {
        if let Some(name) = arg.strip_prefix("--min-tier=") {
            min_tier = Some(explain_perf::Tier::parse(name).ok_or_else(|| {
                DriverError::new(
                    error_codes::Code::UnknownOption,
                    format!(
                        "unknown tier `{name}` (expected `static`, `iterator`, `any`, `heap`, or `unwind`)"
                    ),
                )
            })?);
        } else if arg == "--min-tier" {
            return Err(DriverError::new(
                error_codes::Code::MissingOptionValue,
                "`--min-tier` needs a value, for example `--min-tier=any`",
            ));
        } else if arg.starts_with('-') {
            return Err(DriverError::new(
                error_codes::Code::UnknownOption,
                format!("unknown option `{arg}` for `explain-perf`"),
            ));
        } else {
            files.push(PathBuf::from(arg));
        }
    }
    let input = match files.as_slice() {
        [one] => one.clone(),
        [] => {
            return Err(DriverError::new(
                error_codes::Code::UnreadableInput,
                "`explain-perf` needs a source file",
            ))
        }
        _ => {
            return Err(DriverError::new(
                error_codes::Code::MultipleInputs,
                "`explain-perf` takes one source file at a time",
            ))
        }
    };
    if !has_valid_archx_extension(&input) {
        return Err(DriverError::new(
            error_codes::Code::UnreadableInput,
            format!(
                "invalid source file extension for `{}` (expected `.archx.lang`, `.archx.lg`, `.ax.lang`, or `.ax.lg`)",
                input.display()
            ),
        ));
    }

    let source = std::fs::read_to_string(&input).map_err(|error| {
        DriverError::new(
            error_codes::Code::UnreadableInput,
            format!("cannot read `{}`: {error}", input.display()),
        )
    })?;

    // A module without a directive would be rejected by the compiler; for a cost report we only need the
    // syntax, so the dialect is taken from the directive when present and assumed `native` otherwise.
    // `native` is the right assumption: the command exists to suggest native fixes.
    let spec = match dialect::parse_directive(&source) {
        Ok(Some(spec)) => spec,
        _ => dialect::DialectSpec {
            dialect: dialect::Dialect::Native,
            version: 1,
            source: dialect::DialectSource::Cli,
        },
    };

    let tokens = lexer::Lexer::new(&source)
        .tokenize()
        .map_err(|diagnostic| source_failure(&source, &input, &diagnostic, json))?;
    let mut parser = parser::Parser::new(tokens, spec.dialect);
    let mut program = parser
        .parse_program()
        .map_err(|diagnostic| source_failure(&source, &input, &diagnostic, json))?;
    program.dialect = spec;

    let report = explain_perf::analyze(&program, &source);
    if json {
        // One object per note, the same shape as `--message-format=json`, so an editor treats a cost note
        // exactly like a diagnostic.
        for note in report.filtered(min_tier) {
            println!(
                "{{\"severity\":\"note\",\"tier\":\"{}\",\"file\":\"{}\",\"line\":{},\"column\":{},\"message\":\"{}\",\"why\":\"{}\",\"fix\":\"{}\"}}",
                note.tier.label(),
                json_escape(&input.display().to_string()),
                note.line,
                note.col,
                json_escape(&note.construct),
                json_escape(&note.why),
                json_escape(&note.fix)
            );
        }
        // AX-068: proof records are emitted after the tier notes, in the same one-object-per-
        // line shape, so an editor/CI consumer can audit what checks were proven away.
        for proof in &report.proofs {
            println!(
                "{{\"severity\":\"proof\",\"kind\":\"{}\",\"value\":\"{}\",\"site\":\"{}\",\"function\":\"{}\",\"file\":\"{}\",\"line\":{},\"column\":{},\"detail\":\"{}\"}}",
                proof.proof.kind(),
                json_escape(&proof.value),
                json_escape(&proof.site),
                json_escape(&proof.function),
                json_escape(&input.display().to_string()),
                proof.line,
                proof.col,
                json_escape(&proof.detail)
            );
        }
    } else {
        print!("{}", explain_perf::render(&report, min_tier));
    }
    Ok(0)
}

