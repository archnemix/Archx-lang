//! Subcommand implementations: `archx migrate`, `archx check`, `archx explain-perf`,
//! and the `--help` text. Types and shared helpers live in the crate root.
use std::env;
use std::fs;
use std::path::PathBuf;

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
    println!("    -o, --output <file>   output executable (default: input name without extension)");
    println!("    -O <0|1|2|3|s>        clang optimisation level (default `-O2`, see docs/USAGE.md)");
    println!("    --dialect <compat|native>  override the module's dialect directive");
    println!("    --message-format=json  emit diagnostics as one JSON object per line on stderr");
    println!("    --explain [CODE]      explain an error code, or list them all");
    println!("    --dialect-matrix      print every compat/native divergence the compiler decides");
    println!("    explain-perf [--min-tier=static|iterator|any|heap|unwind] <file>");
    println!("                          show what each expression costs and how to make it cheaper");
    println!("    check --against-python [--format=junit] [--output=FILE] <path>...");
    println!("                          run CPython on the same file and compare stdout (see docs/USAGE.md)");
    println!("    migrate --to=native [--output=FILE] <file>");
    println!("                          rewrite a compat module as native-dialect source (see docs/USAGE.md)");
    println!("    build [--manifest-path <path>] [--profile <name>] [-O <0|1|2|3|s>] [--lto <thin|full|off>]");
    println!("                          compile every target of the project described by `archx.toml`");
    println!("    --emit-ir             print the generated LLVM IR of the named module and exit");
    println!("                          (its imports appear as extern declarations — always one valid module)");
    println!("    --emit-interface      print the module's .axi interface file and exit");
    println!("    --lto <thin|full|off> link-time optimization across modules (default off; needs lld on Linux/Windows)");
    println!("    --emit-opt-ir         with --lto: also write the post-LTO optimized IR to <output>.opt.ll");
    println!("    --run                 compile, then run the resulting program");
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
                input.display(),
                note.line,
                note.col,
                json_escape(&note.construct),
                json_escape(&note.why),
                json_escape(&note.fix)
            );
        }
    } else {
        print!("{}", explain_perf::render(&report, min_tier));
    }
    Ok(0)
}

