//! CLI entry point and compiler driver: parses flags, runs frontend + LLVM IR codegen, and invokes `clang`.

mod archive;
#[deny(dead_code)] // AX-004: a stale AST variant is a lie about the language; fail the build instead.
mod ast;
mod codegen;
mod library;
mod diag;
mod diagnose;
mod dialect;
mod check;
mod dialect_rules;
mod explain_perf;
mod error_codes;
mod exceptions;
mod fmt;
mod grammar;
mod lexer;
mod manifest;
mod migrate;
mod registry;
mod parser;
mod pgo;
mod graft;
mod interface;
mod resolve;
mod target;
mod token;
mod cli_cmds;
mod sanitizer;
mod toolchain;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::AtomicU64;

use cli_cmds::*;
use sanitizer::Sanitizer;
use toolchain::*;

const VERSION: &str = env!("CARGO_PKG_VERSION");
pub(crate) const VALID_EXTENSIONS: [&str; 4] = [".archx.lang", ".archx.lg", ".ax.lang", ".ax.lg"];

/// The optimisation level `archx` compiles with unless `-O` says otherwise.
///
/// `-O2` rather than `-O3` is a measured choice, not a default inherited from habit: on the seven
/// benchmark suites `-O3` moved wall-clock time by under 2% and changed no stdout, while `-O3`'s
/// larger unrolling and vectorisation widen the surface where a miscompile could hide a safety check.
/// `-O` exists so this can be re-measured per program (`docs/Thinking.md`, AX-012) instead of assumed.
const DEFAULT_OPT_LEVEL: &str = "-O2";
static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// AX-035: link-time optimisation mode, selected by `--lto=thin|full|off`.
///
/// `Off` is the default and the historical behaviour: every module is codegen'd to a finished
/// object file and the linker is the only stage that sees more than one module. `Thin` and `Full`
/// instead compile each module to a *bitcode* object (`-flto=…` on the `-c` step) and pass the
/// same flag to the link, so the linker's LTO pipeline optimises across module boundaries —
/// cross-module inlining, then internalization of every symbol the entry point does not need
/// exported (exported Archx symbols are emitted `hidden` in the IR for exactly this pass; see
/// `codegen::SymbolVisibility`). `Thin` partitions the cross-module work so it parallelises;
/// `Full` optimises the merged module as one unit (more inlining context, more link time).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum LtoMode {
    Off,
    Thin,
    Full,
}

impl LtoMode {
    fn parse(text: &str) -> Option<Self> {
        match text {
            "off" => Some(Self::Off),
            "thin" => Some(Self::Thin),
            "full" => Some(Self::Full),
            _ => None,
        }
    }

    fn enabled(self) -> bool {
        self != Self::Off
    }

    /// The clang flag for both the bitcode compile (`-c`) and the LTO link; clang drives the
    /// linker's LTO plugin itself. Never called with `Off` (the caller branches first).
    fn clang_flag(self) -> &'static str {
        match self {
            Self::Off => "",
            Self::Thin => "-flto=thin",
            Self::Full => "-flto",
        }
    }

    /// Object-cache path component (AX-033): an LTO bitcode object and a finished object must
    /// never share a cache slot, so the mode joins the opt level in the key path.
    fn cache_suffix(self) -> &'static str {
        match self {
            Self::Off => "",
            Self::Thin => "-lto-thin",
            Self::Full => "-lto-full",
        }
    }
}

/// Parses a `--lto` mode value (shared by the single-file form and `archx build`).
fn parse_lto_mode(text: &str) -> DriverResult<LtoMode> {
    LtoMode::parse(text).ok_or_else(|| {
        DriverError::new(
            error_codes::Code::UnknownOption,
            format!("unknown lto mode `{text}` (expected `thin`, `full` or `off`)"),
        )
    })
}

struct Options {
    input: Option<PathBuf>,
    output: Option<PathBuf>,
    emit_ir: bool,
    emit_interface: bool,
    run: bool,
    /// `--dialect compat|native`. Overrides the module's own directive (the directive is still
    /// required, so a module cannot be silently compiled against a contract it never declared).
    dialect: Option<dialect::Dialect>,
    /// The `clang` optimisation level. Pinned at `-O2` by default: see `optimisation_level`.
    opt_level: String,
    /// AX-097: built-in profile for single-file builds (`debug`, `release`, `hardened`); project
    /// builds resolve `--profile` through `archx.toml` instead.
    profile: Option<String>,
    /// `--lto=thin|full|off` (AX-035). `off` unless the flag says otherwise.
    lto: LtoMode,
    /// `--emit-opt-ir` (AX-035): after a `--lto=full` build, also write the post-LTO optimized
    /// module as textual IR to `<output>.opt.ll`. Requires full LTO — ThinLTO has no single
    /// post-LTO module (see the `--emit-opt-ir` validation in `run`).
    emit_opt_ir: bool,
    /// AX-045: `--crate-type=bin|lib|staticlib|cdylib` (default `bin`).
    crate_type: library::CrateType,
    /// AX-046: `--target <triple>` (default: the host target).
    target: target::Target,
    /// AX-046: `--sysroot <dir>` forwarded to clang for cross toolchains.
    sysroot: Option<PathBuf>,
    /// AX-098: `--sanitizer <name>` selects a sanitizer/stack-hardening profile for this build.
    sanitizer: Option<Sanitizer>,
    /// AX-090: `--pgo=generate|use|off` instrumented PGO mode (default off).
    pgo: pgo::PgoMode,
}

/// A failure the driver reports itself (bad flags, I/O, toolchain), as opposed to a source diagnostic.
///
/// It carries a code for the same reason every other error does: a script that drives `archx` should
/// be able to tell "you passed a bad flag" (`E0001`) from "your program does not typecheck" (`E0402`)
/// without reading English.
#[derive(Debug)]
pub(crate) struct DriverError {
    code: error_codes::Code,
    message: String,
    /// Whether `message` is already the complete report (a rendered source snippet with its code and
    /// caret, or a JSON object), as opposed to a bare sentence that still needs its code prepended.
    rendered: bool,
}

impl DriverError {
    pub(crate) fn new(code: error_codes::Code, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            rendered: false,
        }
    }

    /// A failure whose message is already the finished text (see `rendered`).
    pub(crate) fn rendered(code: error_codes::Code, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            rendered: true,
        }
    }
}

impl std::fmt::Display for DriverError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code.as_str(), self.message)
    }
}

impl DriverError {
    /// The human line for a driver failure: `E0001: unknown option …`.
    fn render_human(&self) -> String {
        format!("{}: {}", self.code.as_str(), self.message)
    }
}

type DriverResult<T> = std::result::Result<T, DriverError>;

/// One diagnostic in the machine-readable format: a single JSON object per line.
///
/// Hand-rolled rather than serde: the compiler has no dependencies by design (a 14 KB binary is a
/// feature), and the shape is fixed. Strings are escaped by `json_escape`, which is tested against a
/// real JSON parser in `tests/cli.rs`.
fn diagnostic_json(
    code: error_codes::Code,
    severity: &str,
    message: &str,
    file: Option<&str>,
    span: Option<diag::Span>,
) -> String {
    let mut out = String::from("{");
    out.push_str(&format!("\"code\":\"{}\",", code.as_str()));
    out.push_str(&format!("\"severity\":\"{severity}\","));
    out.push_str(&format!("\"message\":\"{}\",", json_escape(message)));
    out.push_str(&format!(
        "\"summary\":\"{}\",",
        json_escape(code.summary())
    ));
    if let Some(file) = file {
        out.push_str(&format!("\"file\":\"{}\",", json_escape(file)));
    }
    match span {
        Some(span) => out.push_str(&format!(
            "\"line\":{},\"column\":{},",
            span.line, span.col
        )),
        None => out.push_str("\"line\":null,\"column\":null,"),
    }
    out.push_str(&format!("\"internal\":{}}}", code.is_internal()));
    out
}

/// Escapes a string for a JSON string literal, including the control characters a source file can
/// contain. Lone surrogates cannot occur in Rust `String`s, so UTF-8 passes through unchanged.
fn json_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// Stack reserved for the driver worker thread (see `main`).
///
/// Measured basis: the AX-060 10k fuzz program (a 22-branch `elif` chain inside
/// `try:` inside `for:`) overflowed the ~1MiB Windows main-thread stack in
/// debug builds (CI runs 52912017083/52912563279, `thread 'main' has overflowed
/// its stack`), i.e. the recursive AST walks cost tens of KiB of unoptimised
/// frame per Python nesting level there. The parser bounds nesting at 128
/// levels (`MAX_NESTING` in `src/parser/mod.rs`), so even at a pathological
/// 100KiB per level the deepest legal program needs ~13MiB; 64MiB covers that
/// with >4x margin while costing only virtual address space (committed pages
/// grow with actual use). This is a safety net for the remaining recursive
/// walks (escape analysis, codegen, AST drop): the proven hot spots — parser
/// `elif` chains and the generics/lambda rewrite — are iterative by design and
/// do not rely on it.
const DRIVER_STACK_BYTES: usize = 64 * 1024 * 1024;

fn main() {
    // Run the driver on a deliberately large-stack worker thread, named `main`
    // so panic and stack-overflow messages keep their traditional wording.
    // If the platform refuses the thread, run inline rather than failing the
    // build outright.
    match std::thread::Builder::new()
        .name("main".to_string())
        .stack_size(DRIVER_STACK_BYTES)
        .spawn(real_main)
    {
        Ok(handle) => {
            if let Err(payload) = handle.join() {
                std::panic::resume_unwind(payload);
            }
        }
        Err(_) => real_main(),
    }
}

fn real_main() {
    let args: Vec<String> = env::args().skip(1).collect();

    // `--message-format=json` is parsed before anything else, because it decides *how* every later
    // failure is reported, including a bad flag.
    let (args, json) = extract_message_format(&args);
    match run(&args, json) {
        Ok(code) => std::process::exit(code),
        Err(error) => {
            if json {
                // A JSON diagnostic is already a complete object when the failing stage produced one
                // (source diagnostics carry their span and file); driver errors are wrapped here.
                if error.rendered {
                    eprintln!("{}", error.message);
                } else {
                    eprintln!(
                        "{}",
                        diagnostic_json(error.code, "error", &error.message, None, None)
                    );
                }
            } else if error.rendered {
                // A source diagnostic renders itself, rustc-style: `error[E0402]: …` plus the snippet.
                eprint!("{}", error.message);
            } else {
                eprintln!("archx: error: {}", error.render_human());
            }
            std::process::exit(1);
        }
    }
}

/// Pulls `--message-format` out of the argument list, returning the remaining arguments.
///
/// Done first and unconditionally so that a *malformed* invocation can still be reported in the
/// requested format: a build tool that asked for JSON should not have to parse English just because
/// another flag was also wrong.
fn extract_message_format(args: &[String]) -> (Vec<String>, bool) {
    let mut kept = Vec::with_capacity(args.len());
    let mut json = false;
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        if arg == "--message-format=json" || arg == "--message-format" && args.get(i + 1).map(String::as_str) == Some("json") {
            json = true;
            if arg == "--message-format" {
                i += 1;
            }
        } else if arg == "--message-format=human" || arg == "--message-format" && args.get(i + 1).map(String::as_str) == Some("human") {
            if arg == "--message-format" {
                i += 1;
            }
        } else {
            kept.push(arg.clone());
        }
        i += 1;
    }
    (kept, json)
}

/// Validates a `-O` level and returns the clang flag for it.
fn opt_flag(level: &str) -> DriverResult<String> {
    Ok(match level {
        "0" => "-O0",
        "1" => "-O1",
        "2" => "-O2",
        "3" => "-O3",
        "s" => "-Os",
        other => {
            return Err(DriverError::new(
                error_codes::Code::MissingOptionValue,
                format!("unknown optimisation level `{other}` (expected 0, 1, 2, 3 or s)"),
            ))
        }
    }
    .to_string())
}

/// Shared by `-O3` and `-O 3`: validate the level text and store the clang flag for it.
fn args_i_split(options: &mut Options, level: &str) -> DriverResult<()> {
    options.opt_level = opt_flag(level)?;
    Ok(())
}

fn run(args: &[String], json: bool) -> DriverResult<i32> {
    // AX-102: `archx fmt` owns its arguments before the global `--` forwarding split below so
    // `archx fmt -- <paths>` can still name dash-prefixed paths.
    if args.first().map(String::as_str) == Some("fmt") {
        return fmt::format_command(&args[1..], json);
    }
    // AX-101: project test and clean commands live in `cli_cmds`.
    if args.first().map(String::as_str) == Some("test") {
        return cli_cmds::test_command(&args[1..], json);
    }
    if args.first().map(String::as_str) == Some("clean") {
        return cli_cmds::clean_command(&args[1..], json);
    }
    // AX-067: `archx run <module>` is the explicit subcommand spelling of `archx <file> --run`.
    // It accepts either a source path (existing form) or a dotted/plain module name resolved
    // against the working directory (and `<cwd>/src`). With no positional argument it is the
    // AX-101 project run command; with `-- <args>` the arguments are forwarded to the program.
    let run_subcommand = args.first().map(String::as_str) == Some("run");
    let args: &[String] = if run_subcommand { &args[1..] } else { args };
    // Everything after `--` belongs to the executed program, never to archx's own parser.
    let (has_separator, args, mut forward_args) = match args.iter().position(|arg| arg == "--") {
        Some(pos) => (true, &args[..pos], args[pos + 1..].to_vec()),
        None => (false, args, Vec::new()),
    };
    let mut options = Options {
        input: None,
        output: None,
        emit_ir: false,
        emit_interface: false,
        run: run_subcommand,
        dialect: None,
        opt_level: DEFAULT_OPT_LEVEL.to_string(),
        profile: None,
        lto: LtoMode::Off,
        emit_opt_ir: false,
        crate_type: library::CrateType::Bin,
        target: target::Target::host(),
        sysroot: None,
        sanitizer: None,
        pgo: pgo::PgoMode::Off,
    };
    let mut run_profile: Option<String> = None;
    let mut run_manifest_path: Option<PathBuf> = None;
    let mut run_offline = false;
    let mut run_bin: Option<String> = None;
    let mut opt_override: Option<String> = None;
    let mut lto_override: Option<LtoMode> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                print_help();
                return Ok(0);
            }
            "-V" | "--version" => {
                println!("archx {VERSION}");
                return Ok(0);
            }
            "explain-perf" => {
                return explain_perf_command(&args[i + 1..], json);
            }
            "check" => {
                return check_command(&args[i + 1..]);
            }
            "sanitizer" => {
                return sanitizer::sanitizer_command(&args[i + 1..]);
            }
            "migrate" => {
                return migrate_command(&args[i + 1..], json);
            }
            "build" => {
                return build_command(&args[i + 1..], json);
            }
            "add" => {
                return add_command(&args[i + 1..], json);
            }
            "target" => {
                return target_command(&args[i + 1..], json);
            }
            "--dialect-matrix" => {
                // The matrix the compiler actually obeys, for both humans and the docs generator.
                print!("{}", dialect_rules::render_matrix());
                return Ok(0);
            }
            "--grammar" => {
                // AX-113: canonical EBNF for both dialects, rendered from the compiler's grammar
                // table; `tools/grammar_gen.py` writes this to docs/GRAMMAR.md.
                print!("{}", grammar::render());
                return Ok(0);
            }
            "--grammar-selftest" => {
                match grammar::selftest() {
                    Ok(summary) => {
                        println!("{summary}");
                        return Ok(0);
                    }
                    Err(error) => {
                        eprintln!("{error}");
                        return Ok(1);
                    }
                }
            }
            "--grammar-validate" => {
                let paths: Vec<PathBuf> = args[i + 1..].iter().map(PathBuf::from).collect();
                match grammar::validate_files(&paths) {
                    Ok(summary) => {
                        println!("{summary}");
                        return Ok(0);
                    }
                    Err(errors) => {
                        for error in errors {
                            eprintln!("{error}");
                        }
                        return Ok(1);
                    }
                }
            }
            "--dump-registry" => {
                // The exact `docs/ERROR_CODES.md` listing block, byte for byte — the same
                // transformation `tools/gen_error_codes.py` applies to `--explain` (strip the
                // title and hint lines). The unit test in `error_codes.rs` pins the committed
                // document to this output, so the doc can never silently drift from the registry
                // even where the generator script cannot run.
                let listing = error_codes::explain(None);
                let kept: Vec<&str> = listing
                    .lines()
                    .filter(|line| {
                        !line.starts_with("Error codes") && !line.starts_with("Run `archx explain")
                    })
                    .collect();
                print!("{}", kept.join("\n").trim_matches('\n'));
                return Ok(0);
            }
            "explain" | "--explain" => {
                // `archx explain [CODE]` / `archx --explain [CODE]`: with no code list every code;
                // with a code print the entry.
                let code = args.get(i + 1).filter(|text| !text.starts_with('-'));
                match code {
                    Some(text) => match error_codes::Code::parse(text) {
                        Some(code) => print!("{}", error_codes::explain(Some(code))),
                        None => {
                            return Err(DriverError::new(
                                error_codes::Code::UnknownOption,
                                format!("unknown error code `{text}` (try `archx explain`)"),
                            ))
                        }
                    },
                    None => print!("{}", error_codes::explain(None)),
                }
                return Ok(0);
            }
            "--dialect" => {
                i += 1;
                if i >= args.len() {
                    return Err(DriverError::new(
                        error_codes::Code::MissingOptionValue,
                        "missing value after `--dialect`",
                    ));
                }
                options.dialect =
                    Some(dialect::Dialect::parse(&args[i]).ok_or_else(|| {
                        DriverError::new(
                            error_codes::Code::UnknownOption,
                            format!(
                                "unknown dialect `{}` (expected `compat` or `native`)",
                                args[i]
                            ),
                        )
                    })?);
            }
            "-O" | "--opt-level" => {
                i += 1;
                if i >= args.len() {
                    return Err(DriverError::new(
                        error_codes::Code::MissingOptionValue,
                        "missing value after `-O` (expected 0, 1, 2, 3 or s)",
                    ));
                }
                args_i_split(&mut options, &args[i])?;
                opt_override = Some(options.opt_level.clone());
            }
            "--profile" if run_subcommand => {
                i += 1;
                run_profile = Some(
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
            other if run_subcommand && other.starts_with("--profile=") => {
                run_profile = Some(other["--profile=".len()..].to_string());
            }
            "--profile" => {
                i += 1;
                options.profile = Some(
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
                options.profile = Some(other["--profile=".len()..].to_string());
            }
            "--manifest-path" if run_subcommand => {
                i += 1;
                run_manifest_path = Some(PathBuf::from(args.get(i).ok_or_else(|| {
                    DriverError::new(
                        error_codes::Code::MissingOptionValue,
                        "missing value after `--manifest-path`",
                    )
                })?));
            }
            other if run_subcommand && other.starts_with("--manifest-path=") => {
                run_manifest_path = Some(PathBuf::from(&other["--manifest-path=".len()..]));
            }
            "--offline" if run_subcommand => run_offline = true,
            "--bin" if run_subcommand => {
                i += 1;
                run_bin = Some(
                    args.get(i)
                        .ok_or_else(|| {
                            DriverError::new(
                                error_codes::Code::MissingOptionValue,
                                "missing value after `--bin`",
                            )
                        })?
                        .clone(),
                );
            }
            other if run_subcommand && other.starts_with("--bin=") => {
                run_bin = Some(other["--bin=".len()..].to_string());
            }
            "--emit-ir" => options.emit_ir = true,
            "--emit-interface" => options.emit_interface = true,
            "--emit-opt-ir" => options.emit_opt_ir = true,
            "--lto" => {
                i += 1;
                if i >= args.len() {
                    return Err(DriverError::new(
                        error_codes::Code::MissingOptionValue,
                        "missing value after `--lto` (expected thin, full or off)",
                    ));
                }
                options.lto = parse_lto_mode(&args[i])?;
                lto_override = Some(options.lto);
            }
            other if other.starts_with("--lto=") => {
                options.lto = parse_lto_mode(&other["--lto=".len()..])?;
                lto_override = Some(options.lto);
            }
            "--pgo" => {
                i += 1;
                let value = args.get(i).ok_or_else(|| {
                    DriverError::new(
                        error_codes::Code::MissingOptionValue,
                        "missing value after `--pgo` (expected `generate`, `use` or `off`)",
                    )
                })?;
                options.pgo = pgo::parse_mode(value)?;
            }
            other if other.starts_with("--pgo=") => {
                options.pgo = pgo::parse_mode(&other["--pgo=".len()..])?;
            }
            "--crate-type" => {
                i += 1;
                let value = args.get(i).ok_or_else(|| {
                    DriverError::new(
                        error_codes::Code::MissingOptionValue,
                        "missing value after `--crate-type` (expected bin, lib, staticlib or cdylib)",
                    )
                })?;
                options.crate_type = library::CrateType::parse(value).ok_or_else(|| {
                    DriverError::new(
                        error_codes::Code::UnknownOption,
                        format!(
                            "unknown crate type `{value}` (expected `bin`, `lib`, `staticlib` or `cdylib`)"
                        ),
                    )
                })?;
            }
            other if other.starts_with("--crate-type=") => {
                let value = &other["--crate-type=".len()..];
                options.crate_type = library::CrateType::parse(value).ok_or_else(|| {
                    DriverError::new(
                        error_codes::Code::UnknownOption,
                        format!(
                            "unknown crate type `{value}` (expected `bin`, `lib`, `staticlib` or `cdylib`)"
                        ),
                    )
                })?;
            }
            "--target" => {
                i += 1;
                let value = args.get(i).ok_or_else(|| {
                    DriverError::new(
                        error_codes::Code::MissingOptionValue,
                        "missing value after `--target` (expected a target name from `archx target list`)",
                    )
                })?;
                options.target = target::parse_target(value)
                    .map_err(|msg| DriverError::new(error_codes::Code::UnknownOption, msg))?;
            }
            other if other.starts_with("--target=") => {
                let value = &other["--target=".len()..];
                options.target = target::parse_target(value)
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
                options.sysroot = Some(PathBuf::from(value));
            }
            other if other.starts_with("--sysroot=") => {
                options.sysroot = Some(PathBuf::from(&other["--sysroot=".len()..]));
            }
            "--sanitizer" => {
                i += 1;
                let value = args.get(i).ok_or_else(|| {
                    DriverError::new(
                        error_codes::Code::MissingOptionValue,
                        "missing value after `--sanitizer` (expected ubsan, msan, tsan, hwasan, cfi, safe-stack or shadow-call-stack)",
                    )
                })?;
                options.sanitizer = Some(Sanitizer::parse(value).ok_or_else(|| {
                    DriverError::new(
                        error_codes::Code::UnknownOption,
                        format!(
                            "unknown sanitizer `{value}` (expected ubsan, msan, tsan, hwasan, cfi, safe-stack or shadow-call-stack)"
                        ),
                    )
                })?);
            }
            other if other.starts_with("--sanitizer=") => {
                let value = &other["--sanitizer=".len()..];
                options.sanitizer = Some(Sanitizer::parse(value).ok_or_else(|| {
                    DriverError::new(
                        error_codes::Code::UnknownOption,
                        format!(
                            "unknown sanitizer `{value}` (expected ubsan, msan, tsan, hwasan, cfi, safe-stack or shadow-call-stack)"
                        ),
                    )
                })?);
            }
            "--run" => options.run = true,
            "-o" | "--output" => {
                i += 1;
                if i >= args.len() {
                    return Err(DriverError::new(
                        error_codes::Code::MissingOptionValue,
                        "missing value after `-o`",
                    ));
                }
                options.output = Some(PathBuf::from(&args[i]));
            }
            // Accept the fused spelling too: `-O3` is what everyone types.
            other if other.len() > 2 && other.starts_with("-O") => {
                args_i_split(&mut options, &other[2..])?;
                opt_override = Some(options.opt_level.clone());
            }
            // AX-037: `archx run <module> --flag arg` forwards arguments after the module without
            // requiring an explicit `--` separator (unknown options/extra positionals belong to
            // the program). Known archx options are still parsed above.
            _other if run_subcommand && options.input.is_some() => {
                forward_args = args[i..].to_vec();
                break;
            }
            other if other.starts_with('-') => {
                return Err(DriverError::new(
                    error_codes::Code::UnknownOption,
                    format!("unknown option `{other}` (try `archx --help`)"),
                ));
            }
            path => {
                if options.input.is_some() {
                    if run_subcommand {
                        forward_args = args[i..].to_vec();
                        break;
                    }
                    return Err(DriverError::new(
                        error_codes::Code::MultipleInputs,
                        "only one input file is supported",
                    ));
                }
                options.input = Some(PathBuf::from(path));
            }
        }
        i += 1;
    }

    if has_separator && !run_subcommand && !options.run {
        return Err(DriverError::new(
            error_codes::Code::UnknownOption,
            "`--` argument forwarding is only valid with `--run` or `archx run`",
        ));
    }

    // AX-101: `archx run` without a module/source (or with project options, or a name matching a
    // manifest target) builds and runs a project binary. The AX-067 `archx run <module>` form
    // remains the fallback when no project target matches, so both spellings keep working.
    if run_subcommand {
        if run_bin.is_some() && options.input.is_some() {
            return Err(DriverError::new(
                error_codes::Code::MultipleInputs,
                "`archx run` takes one target selector (`--bin <name>` or a source/module name), not both",
            ));
        }
        let project_flags = run_profile.is_some()
            || run_manifest_path.is_some()
            || run_offline
            || run_bin.is_some();
        let input_spec = options
            .input
            .as_ref()
            .and_then(|path| path.to_str().map(str::to_string));
        // Single-module-only options keep the historical `archx run <module> [options]` path
        // even when the module happens to be listed in a nearby `archx.toml`.
        let single_file_only = options.dialect.is_some()
            || options.output.is_some()
            || options.emit_ir
            || options.emit_interface
            || options.emit_opt_ir
            || options.crate_type != library::CrateType::Bin;
        let mut project_mode: Option<(Project, Option<(PathBuf, String)>)> = None;
        if options.input.is_none() {
            let project = load_build_project(run_manifest_path.as_deref(), json, "run")?;
            let selected = select_project_target(&project.manifest, run_bin.as_deref(), run_bin.is_some())?;
            project_mode = Some((project, Some(selected)));
        } else if project_flags {
            let project = load_build_project(run_manifest_path.as_deref(), json, "run")?;
            let selector = run_bin.as_deref().or(input_spec.as_deref());
            let selected = select_project_target(&project.manifest, selector, run_bin.is_some())?;
            project_mode = Some((project, Some(selected)));
        } else if let Some(spec) = input_spec.as_deref() {
            // Preserve AX-067 whenever no project target answers to this name: only a matching
            // manifest target switches to project mode, so `archx run pkg.tools` and
            // `archx run app.archx.lang` keep their historical behaviour.
            if !single_file_only && Path::new(manifest::FILE_NAME).is_file() {
                let project = load_build_project(None, json, "run")?;
                let matches = matching_project_targets(&project.manifest, spec, false);
                if matches.len() == 1 {
                    project_mode = Some((project, Some(matches.into_iter().next().unwrap())));
                } else if matches.len() > 1 {
                    return Err(DriverError::new(
                        error_codes::Code::UnknownOption,
                        format!(
                            "`{spec}` matches more than one target ({}); use `archx run --bin <name>`",
                            target_names(&project.manifest)
                        ),
                    ));
                }
            }
        }
        if let Some((project, selected)) = project_mode {
            if single_file_only {
                return Err(DriverError::new(
                    error_codes::Code::UnknownOption,
                    "`--dialect`, `-o`, `--emit-ir`, `--emit-interface`, `--emit-opt-ir`, and `--crate-type` apply to single-module invocations, not project `archx run`",
                ));
            }
            let build_target = options.target;
            if build_target != target::Target::host() {
                return Err(DriverError::new(
                    error_codes::Code::UnknownOption,
                    format!(
                        "`archx run` can only execute host binaries; `--target {}` is not the host ({})",
                        build_target.name(),
                        target::Target::host().name()
                    ),
                ));
            }
            let profile_name = run_profile.clone().unwrap_or_else(|| "dev".to_string());
            let pgo_override = if options.pgo.active() {
                Some(options.pgo)
            } else {
                None
            };
            let profile = resolve_profile(
                &project,
                &profile_name,
                run_profile.is_some(),
                opt_override.clone(),
                lto_override,
                build_target,
                pgo_override,
            )?;
            let build = ProjectBuild::new(
                project,
                profile,
                run_offline,
                build_target,
                options.sysroot.clone(),
            )?;
            let (target_path, stem) = match selected {
                Some(selected) => selected,
                None => select_project_target(&build.project.manifest, None, false)?,
            };
            let pgo_plan = if build.profile.pgo_mode.active() {
                pgo::plan(&build.project.root, &stem, build.profile.pgo_mode)?
            } else {
                None
            };
            let output = exe_in(&build.out_dir, &stem, build.target);
            let compile_options = build.compile_options_with_pgo(
                output,
                library::CrateType::Bin,
                true,
                forward_args.clone(),
                false,
                pgo_plan,
            );
            return compile_module(&target_path, &compile_options, json);
        }
    }

    let mut input = options.input.ok_or_else(|| {
        DriverError::new(
            error_codes::Code::MissingOptionValue,
            "no input file (try `archx --help`)",
        )
    })?;
    let mut module_search_root: Option<PathBuf> = None;
    if run_subcommand && !input.exists() && is_module_spec(&input) {
        let spec = input.to_string_lossy().to_string();
        let (resolved, search_root) = resolve_run_module(&spec)?;
        input = resolved;
        module_search_root = Some(search_root);
    }

    if options.crate_type.is_library() && options.run {
        return Err(DriverError::new(
            error_codes::Code::UnknownOption,
            format!(
                "`--run` requires `--crate-type=bin`; a `{}` crate is not an executable",
                options.crate_type.name()
            ),
        ));
    }
    // AX-098: apply the selected sanitizer profile: force the LTO CFI needs, validate the
    // target/toolchain contract explicitly, and default to the profile's diagnostic opt level
    // unless the user passed `-O`.
    let mut sanitizer_compile_flags: Vec<String> = Vec::new();
    let mut sanitizer_link_flags: Vec<String> = Vec::new();
    if let Some(sanitizer) = options.sanitizer {
        if options.crate_type.is_library() {
            return Err(DriverError::new(
                error_codes::Code::UnknownOption,
                format!(
                    "`--sanitizer {}` is only supported for `--crate-type=bin` executables, not `{}`",
                    sanitizer.name(),
                    options.crate_type.name()
                ),
            ));
        }
        if sanitizer.requires_lto() && options.lto == LtoMode::Off {
            options.lto = LtoMode::Full;
        }
        sanitizer::validate_sanitizer_use(sanitizer, options.target, options.emit_ir)?;
        let spec = sanitizer.spec();
        if opt_override.is_none() {
            options.opt_level = spec.opt_level.to_string();
        }
        sanitizer_compile_flags = sanitizer::flags(spec.compile_flags);
        sanitizer_link_flags = sanitizer::flags(spec.link_flags);
    }
    if options.crate_type.is_library() && options.lto.enabled() {
        return Err(DriverError::new(
            error_codes::Code::UnknownOption,
            format!(
                "`--lto` is only supported with `--crate-type=bin`, not `{}`",
                options.crate_type.name()
            ),
        ));
    }
    if options.crate_type.is_library() && options.pgo.active() {
        return Err(DriverError::new(
            error_codes::Code::UnknownOption,
            format!(
                "`--pgo=generate|use` is only supported with `--crate-type=bin`, not `{}`",
                options.crate_type.name()
            ),
        ));
    }
    if options.emit_opt_ir && !options.lto.enabled() {
        return Err(DriverError::new(
            error_codes::Code::UnknownOption,
            "--emit-opt-ir requires --lto=full: the artifact it writes is the post-LTO module, \
             and without `--lto` there is no LTO pipeline to produce one",
        ));
    }
    if options.emit_opt_ir && options.lto == LtoMode::Thin {
        // ThinLTO splits the program into one module per partition, so there is no single
        // post-LTO module to write; on lld 19+ `--lto-emit-llvm` would additionally have every
        // backend partition racing to write the same bitcode path. `--lto=full` keeps the
        // artifact's documented meaning (`<output>.opt.ll` is the whole program).
        return Err(DriverError::new(
            error_codes::Code::UnknownOption,
            "--emit-opt-ir requires --lto=full, not --lto=thin: ThinLTO optimizes one module per \
             partition, so it has no single post-LTO module to write",
        ));
    }
    if options.emit_opt_ir && options.emit_ir {
        return Err(DriverError::new(
            error_codes::Code::UnknownOption,
            "--emit-opt-ir cannot be combined with --emit-ir (one prints the pre-optimization IR to stdout, the other writes the post-LTO IR next to the output)",
        ));
    }

    // AX-067: under `archx run <module>` the project root (cwd) is also a module search root
    // after the importer's/root module's directory, so `archx run pkg.tools` can resolve an
    // absolute `from pkg.util import ...` inside the package. Other invocations keep the exact
    // AX-030 search order.
    let mut extra_roots = Vec::new();
    if run_subcommand {
        let cwd = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        extra_roots.push(cwd);
        if let Some(root) = module_search_root {
            if !extra_roots.contains(&root) {
                extra_roots.push(root);
            }
        }
    }

    let pgo_plan = if options.pgo.active() && !options.emit_ir && !options.emit_interface {
        let root = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        pgo::plan(&root, &source_stem(&input), options.pgo)?
    } else {
        None
    };
    let mut compile_flags = Vec::new();
    let mut link_flags = Vec::new();
    let mut hardening = codegen::Hardening::default();
    if let Some(profile_name) = &options.profile {
        let builtin = toolchain::builtin_profile(profile_name, options.target).ok_or_else(|| {
            DriverError::new(
                error_codes::Code::UnknownOption,
                format!(
                    "unknown profile `{profile_name}` (built-in: debug, release, hardened, pgo, bolt; use `archx build --profile <name>` for project profiles)"
                ),
            )
        })?;
        if builtin.requires_pgo {
            return Err(DriverError::new(
                error_codes::Code::UnknownOption,
                "profile `pgo` needs a project with instrumented profile data; use `archx build --profile pgo` with an `archx.toml`",
            ));
        }
        if builtin.requires_bolt {
            return Err(DriverError::new(
                error_codes::Code::UnknownOption,
                "profile `bolt` needs a project and a BOLT profile; use `archx build --profile bolt` with an `archx.toml`",
            ));
        }
        // Same precedence as project builds: an explicit -O wins over the profile default.
        if opt_override.is_none() {
            options.opt_level = builtin.opt_level.to_string();
        }
        compile_flags = builtin.compile_flags;
        link_flags = builtin.link_flags;
        hardening = builtin.hardening;
    }
    if let Some(plan) = &pgo_plan {
        compile_flags.extend(plan.compile_flags.clone());
    }
    compile_flags.extend(sanitizer_compile_flags);
    link_flags.extend(sanitizer_link_flags);
    let compile = CompileOptions {
        output: options.output,
        emit_ir: options.emit_ir,
        emit_interface: options.emit_interface,
        run: options.run,
        dialect: options.dialect,
        opt_level: options.opt_level,
        require_dialect: None,
        lto: options.lto,
        emit_opt_ir: options.emit_opt_ir,
        extra_roots,
        link_libs: Vec::new(),
        link_dirs: Vec::new(),
        crate_type: options.crate_type,
        target: options.target,
        sysroot: options.sysroot,
        compile_flags,
        link_flags,
        hardening,
        bolt: None,
        sanitizer: options.sanitizer,
        pgo: pgo_plan,
        run_args: forward_args,
        quiet: false,
    };
    compile_module(&input, &compile, json)
}

/// AX-067: whether a `archx run` argument names a module (`app`, `pkg.tools`) rather than a
/// source path. Path-like or already-extension-bearing arguments are left for the compiler so
/// its normal unreadable-input diagnostic wins.
fn is_module_spec(path: &Path) -> bool {
    let Some(text) = path.to_str() else {
        return false;
    };
    if text.is_empty()
        || text.starts_with('.')
        || text.ends_with('.')
        || text.contains('/')
        || text.contains('\\')
        || text.contains(':')
    {
        return false;
    }
    if VALID_EXTENSIONS.iter().any(|ext| text.ends_with(ext)) {
        return false;
    }
    !text.split('.').any(|seg| seg.is_empty())
}

/// AX-067: resolves `archx run <module>` against the working directory and `<cwd>/src`, using
/// the resolver's `<a>/<b>.<ext>` then `<a>/<b>/__init__.<ext>` candidate order. Returns the
/// source file and the base directory that matched (installed as an extra search root).
fn resolve_run_module(spec: &str) -> DriverResult<(PathBuf, PathBuf)> {
    let cwd = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let mut bases = vec![cwd.clone()];
    let src_dir = cwd.join("src");
    if src_dir.is_dir() {
        bases.push(src_dir.clone());
    }
    let rel: PathBuf = spec.split('.').collect();
    for base in &bases {
        let target = base.join(&rel);
        for ext in VALID_EXTENSIONS {
            let candidate = target.with_extension(ext.trim_start_matches('.'));
            if candidate.is_file() {
                return Ok((candidate, base.clone()));
            }
        }
        for ext in VALID_EXTENSIONS {
            let candidate = target.join(format!("__init__{ext}"));
            if candidate.is_file() {
                return Ok((candidate, base.clone()));
            }
        }
    }
    let names = VALID_EXTENSIONS.join(", ");
    Err(DriverError::new(
        error_codes::Code::UnreadableInput,
        format!(
            "module `{spec}` not found: looked for `{}` (and `<module>/__init__.*`) under `{}` and `{}` with extensions {names}",
            rel.display(),
            cwd.display(),
            src_dir.display()
        ),
    ))
}

/// Everything compiling one module needs besides the source itself.
struct CompileOptions {
    output: Option<PathBuf>,
    emit_ir: bool,
    emit_interface: bool,
    run: bool,
    /// `--dialect compat|native` (single-file form only).
    dialect: Option<dialect::Dialect>,
    opt_level: String,
    /// AX-029: the manifest's `[package] dialect`, when the compile is part of a project build; a
    /// module declaring another dialect is rejected with E0102 naming the manifest.
    require_dialect: Option<(dialect::Dialect, PathBuf)>,
    /// AX-035: LTO mode (`--lto`) and the post-LTO IR artifact (`--emit-opt-ir`).
    lto: LtoMode,
    emit_opt_ir: bool,
    /// AX-043: vendored package roots from `archx.lock`; searched after the importer and root.
    extra_roots: Vec<PathBuf>,
    /// AX-044: extra libraries from `[package] libs`, passed to the linker as `-l<name>`.
    link_libs: Vec<String>,
    /// AX-045: link search directories from `[package] lib_dirs`, passed as `-L<dir>`.
    link_dirs: Vec<String>,
    /// AX-045: what artifact to produce.
    crate_type: library::CrateType,
    /// AX-046: the target the IR/runtime and clang invocation are built for.
    target: target::Target,
    /// AX-046: optional `--sysroot` directory forwarded to clang.
    sysroot: Option<PathBuf>,
    /// AX-101: extra compile flags from the selected profile (debugging, hardening, PGO).
    compile_flags: Vec<String>,
    /// AX-101: extra link flags from the selected profile (PIE/RELRO, BOLT relocations).
    link_flags: Vec<String>,
    /// AX-097: IR-level hardening configuration for the hardened profile.
    hardening: codegen::Hardening,
    /// AX-101: post-link `llvm-bolt` pass for the `bolt` profile.
    bolt: Option<toolchain::BoltConfig>,
    /// AX-098: sanitizer/stack-hardening profile active for this compile.
    sanitizer: Option<Sanitizer>,
    /// AX-090: instrumented PGO plan for this target (generate/use), if any.
    pgo: Option<pgo::PgoPlan>,
    /// Arguments forwarded to the compiled program by `archx run ... -- <args>`.
    run_args: Vec<String>,
    /// Suppress the `compiled ...` line (used by `archx test`).
    quiet: bool,
}

/// AX-035: the visibility the module's exported symbols are emitted with — `hidden` exactly when
/// this build links with LTO, so the linker may internalize them (see `codegen::SymbolVisibility`).
fn emitted_visibility(options: &CompileOptions) -> codegen::SymbolVisibility {
    // AX-045: library crates hide every Archx-internal symbol in the object; only their C-ABI
    // wrapper symbols (and, for `bin`, nothing beyond `main`) reach the final link.
    // AX-097: hardened builds apply the same hidden linkage to exported Archx symbols (clang's
    // `-fvisibility=hidden` does not reach textual IR input, so codegen emits `hidden` itself).
    if options.lto.enabled()
        || options.crate_type.is_library()
        || options.hardening.hidden_visibility
    {
        codegen::SymbolVisibility::Hidden
    } else {
        codegen::SymbolVisibility::Default
    }
}

/// AX-033: compiles a resolved import graph — one object file per module, one link step.
///
/// Each module lowers independently: its own IR, its own object (AX-012 determinism keeps the
/// bytes stable), cached in `<root dir>/.archx-obj/<dotted>/<opt>/<source-hash>.o` so a recompile
/// of one target skips unchanged dependencies. The root gets the objects in topological order
/// and links them with the same clang invocation flags as the single-file path.
fn compile_module_graph(
    resolution: resolve::Resolution,
    input: &Path,
    options: &CompileOptions,
    json: bool,
) -> DriverResult<i32> {
    let modules = &resolution.order;
    let Some(root) = modules.last() else {
        return Err(DriverError::new(
            error_codes::Code::InternalInvariant,
            "internal error: empty module graph after a successful resolution",
        ));
    };
    let crate_type = options.crate_type;
    if options.pgo.is_some() && crate_type.is_library() {
        return Err(DriverError::new(
            error_codes::Code::UnknownOption,
            "`--pgo=generate|use` is only supported for `bin` builds, not libraries",
        ));
    }
    // AX-045: a library crate has no process entry point and no script body to run at load.
    let root_export_names = if crate_type.is_library() {
        validate_library_module(&root.program, &root.source, &root.path, json, true)?;
        for dep in modules.iter().take(modules.len() - 1) {
            validate_library_module(&dep.program, &dep.source, &dep.path, json, false)?;
        }
        library::root_export_names(&root.program)
    } else {
        Vec::new()
    };
    let mut root_exports: Vec<library::ExportSymbol> = Vec::new();

    // AX-034: a module's IR depends on its imports' sources (grafted definitions), so the
    // object-cache key covers the transitive import closure — editing a dependency recompiles
    // exactly its dependents, and touching one module still recompiles only its own closure.
    let mut cache_keys: Vec<String> = Vec::with_capacity(modules.len());
    for (index, module) in modules.iter().enumerate() {
        let is_root = index == modules.len() - 1;
        let mut closure: std::collections::BTreeSet<usize> = std::collections::BTreeSet::new();
        let mut stack: Vec<usize> = module.import_targets.clone();
        while let Some(t) = stack.pop() {
            if closure.insert(t) {
                stack.extend(modules[t].import_targets.iter().copied());
            }
        }
        let mut material = module.source.clone();
        for d in closure {
            material.push_str(&modules[d].source);
        }
        // AX-067: the same file's object differs by role — a `bin` root gets `__name__ =
        // "__main__"` and the C `main`, while the same file imported by another program gets its
        // dotted module name and an init symbol. Mix the role, module identity, crate type, and
        // effective `__name__` into the cache key so those variants can never reuse each other's
        // cached object in a shared `.archx-obj/` directory.
        let effective_name = if is_root && crate_type == library::CrateType::Bin {
            "__main__"
        } else {
            module.dotted.as_str()
        };
        material.push_str(&format!(
            "\0archx-cache-role:module={};name={effective_name};crate={};root={is_root}\0",
            module.dotted,
            crate_type.name()
        ));
        cache_keys.push(format!("{:016x}", interface::fnv1a64(&material)));
    }

    let mut objects: Vec<PathBuf> = Vec::with_capacity(modules.len());
    let mut manifest_entries: Vec<(String, String)> = Vec::with_capacity(modules.len());
    for (index, module) in modules.iter().enumerate() {
        let is_root = index == modules.len() - 1;
        let require_main = is_root && crate_type == library::CrateType::Bin;
        let mut inits: Vec<String> = Vec::new();
        if require_main {
            // The root runs every dependency's module init, dependencies first — Python's
            // import-execution order. Only a *script* module has one (a library module that is
            // all definitions synthesizes no init); walk the topological order so a transitive
            // dependency initializes before the module that imported it.
            for dep in modules.iter().take(modules.len() - 1) {
                if dep.program.funcs.iter().any(|f| f.is_script_main) {
                    inits.push(codegen::mangle_init_fn(&dep.dotted));
                }
            }
        }
        // AX-034 (+ whole-module namespaces): rewrite `ns.member` accesses, then plan
        // everything this import binds — extern calls, foldable constants, and grafted
        // type/template definitions with their transitive private dependencies.
        let prepared = graft::prepare(module, modules, json)?;
        // AX-037: `std.sys` is linked in iff it appears in the resolved graph (the root imports
        // it, directly or transitively). Only then does the root's `main` seed it with argv.
        let uses_sys =
            require_main && modules.iter().any(|m| m.dotted == "std.sys");
        let imports = codegen::GraphImports {
            externs: prepared.extern_fns,
            extern_consts: prepared.extern_consts,
            inits,
            require_main,
            is_root,
            export_names: if is_root {
                root_export_names.clone()
            } else {
                Vec::new()
            },
            wrapper_dllexport: is_root
                && crate_type == library::CrateType::Cdylib
                && options.target.is_windows(),
            target: options.target,
            uses_sys,
            sanitizer: options.sanitizer,
            hardening: options.hardening,
            ..codegen::GraphImports::empty()
        };

        let lowered = codegen::lower_graph_module_with_exports(
            &prepared.program,
            &module.dotted,
            Some(&source_name_for_debug(&module.path)),
            &imports,
            emitted_visibility(options),
        )
        .map_err(|diagnostic| source_failure(&module.source, &module.path, &diagnostic, json))?;
        if is_root {
            root_exports = lowered.exports;
        }
        let ir = lowered.ir;
        if !options.emit_ir {
            pgo::verify_module_ir(options.pgo.as_ref(), &module.dotted, &ir)?;
            manifest_entries.push((module.dotted.clone(), pgo::ir_hash(&ir)));
        }

        if options.emit_ir {
            // One .ll stream must be ONE valid LLVM module. Concatenating every graph module's
            // IR textually is not (the second module's `source_filename`, `!llvm.module.flags`,
            // metadata numbers, type definitions, and `declare`s collide with the first's —
            // clang rejects it with "expected top-level entity" at the second module's header).
            // So `--emit-ir` prints the root module: self-contained valid IR in which every
            // import appears as the extern `declare` the linker will resolve. (Single-module
            // programs are unaffected — the root is the only module either way.)
            if is_root {
                print!("{ir}");
            }
        } else {
            objects.push(compile_object(module, &ir, &cache_keys[index], options)?);
        }
    }

    if options.emit_ir {
        return Ok(0);
    }
    let module_names: Vec<String> = modules.iter().map(|m| m.dotted.clone()).collect();
    pgo::verify_complete(options.pgo.as_ref(), &module_names)?;

    let output = options
        .output
        .clone()
        .unwrap_or_else(|| default_output_for(input, crate_type, options.target));
    if paths_refer_to_same_file(input, &output) {
        Err(DriverError::new(
            error_codes::Code::OutputWouldClobberSource,
            format!(
                "refusing to overwrite source file `{}` with `-o`",
                input.display()
            ),
        ))?;
    }
    if crate_type.is_library() {
        let interfaces: Vec<String> = if crate_type == library::CrateType::Lib {
            modules
                .iter()
                .map(|m| interface::render_interface(&m.program, &m.dotted))
                .collect()
        } else {
            Vec::new()
        };
        let module_names: Vec<String> = modules.iter().map(|m| m.dotted.clone()).collect();
        finish_library_build(&objects, &module_names, &interfaces, &output, options, &root_exports)?;
        write_opt_out_manifest(&root.program, input, &output);
        return run_compiled_output(input, &output, false, &[], options.quiet);
    }
    if let Err(detail) = link_objects(&objects, &output, options) {
        return Err(DriverError::new(
            error_codes::Code::ToolchainFailed,
            link_failure_message(options, &detail),
        ));
    }

    // AX-035: `--emit-opt-ir` adds the acceptance artifact — the post-LTO merged module as
    // textual IR — next to the binary.
    if options.emit_opt_ir {
        let clang = find_clang().ok_or_else(|| {
            DriverError::new(
                error_codes::Code::ToolchainFailed,
                "no `clang` found for the post-LTO IR step",
            )
        })?;
        write_opt_ll(&clang, &objects, &output, options)?;
    }

    // AX-101: the `bolt` profile runs its post-link optimizer before the binary is reported/run.
    if let Some(bolt) = &options.bolt {
        apply_bolt(&output, bolt)?;
    }

    pgo::write_manifest(options.pgo.as_ref(), &manifest_entries)?;
    write_opt_out_manifest(&root.program, input, &output);
    run_compiled_output(input, &output, options.run, &options.run_args, options.quiet)
}

/// Compiles one module — frontend, LLVM IR, clang — exactly as the single-file form always has;
/// `archx build` is this same pipeline applied per target.
fn compile_module(input: &Path, options: &CompileOptions, json: bool) -> DriverResult<i32> {
    let module = resolve::dotted_of(input);
    // AX-067: only the root module of a `bin` build is the program entry (`__name__ ==
    // "__main__"`). A library crate root is not runnable — its `__name__` is its module name —
    // and every imported module parsed by the resolver gets its canonical dotted name.
    let is_program_entry = !options.crate_type.is_library();
    let entry_name = if is_program_entry {
        "__main__"
    } else {
        module.as_str()
    };
    let parsed = resolve::parse_module_file_as(
        input,
        options.dialect,
        options.require_dialect.as_ref(),
        json,
        entry_name,
        is_program_entry,
    )?;
    if options.emit_interface {
        print!("{}", interface::render_interface(&parsed.program, &module));
        return Ok(0);
    }

    // AX-030 resolved imports into a module graph; AX-031 mangled every symbol with its module;
    // AX-033 lowers the graph itself: each module becomes its own object file (AX-012), the
    // imported functions join the importer's signature table as `declare`s, every dependency's
    // top-level statements become its `__archx_init_<module>` that the root's `main` runs first,
    // and one link step joins the objects into the binary.
    if !parsed.program.imports.is_empty() {
        let resolution = resolve::resolve(
            input,
            parsed,
            options.dialect,
            options.require_dialect.as_ref(),
            json,
            &options.extra_roots,
        )?;
        return compile_module_graph(resolution, input, options, json);
    }
    // Single-file path (the graph branch returned above): the bindings stay by-value so the
    // rest of this function reads exactly as it always has.
    let source = parsed.source;
    let program = parsed.program;
    let crate_type = options.crate_type;
    let is_library = crate_type.is_library();
    if is_library {
        validate_library_module(&program, &source, input, json, true)?;
    }
    let imports = codegen::GraphImports {
        require_main: !is_library,
        is_root: true,
        export_names: if is_library {
            library::root_export_names(&program)
        } else {
            Vec::new()
        },
        wrapper_dllexport: is_library
            && crate_type == library::CrateType::Cdylib
            && options.target.is_windows(),
        target: options.target,
        sanitizer: options.sanitizer,
        hardening: options.hardening,
        ..codegen::GraphImports::empty()
    };
    let lowered = codegen::lower_graph_module_with_exports(
        &program,
        &module,
        Some(&source_name_for_debug(input)),
        &imports,
        emitted_visibility(options),
    )
    .map_err(|diagnostic| source_failure(&source, input, &diagnostic, json))?;
    let exports: Vec<library::ExportSymbol> = lowered.exports;
    let ir = lowered.ir;

    if options.emit_ir {
        print!("{ir}");
        return Ok(0);
    }
    pgo::verify_module_ir(options.pgo.as_ref(), &module, &ir)?;
    pgo::verify_complete(options.pgo.as_ref(), std::slice::from_ref(&module))?;
    let manifest_entries = vec![(module.clone(), pgo::ir_hash(&ir))];

    let output = options
        .output
        .clone()
        .unwrap_or_else(|| default_output_for(input, crate_type, options.target));

    if paths_refer_to_same_file(input, &output) {
        return Err(DriverError::new(
            error_codes::Code::OutputWouldClobberSource,
            format!(
                "refusing to overwrite source file `{}` with `-o`",
                input.display()
            ),
        ));
    }
    if options.bolt.is_some() && crate_type != library::CrateType::Bin {
        return Err(DriverError::new(
            error_codes::Code::UnknownOption,
            "profile `bolt` is only supported for `bin` builds, not libraries",
        ));
    }
    if options.pgo.is_some() && crate_type != library::CrateType::Bin {
        return Err(DriverError::new(
            error_codes::Code::UnknownOption,
            "`--pgo=generate|use` is only supported for `bin` builds, not libraries",
        ));
    }

    let clang = find_clang().ok_or_else(|| {
        DriverError::new(
            error_codes::Code::ToolchainFailed,
            "no `clang` found. Archx emits LLVM IR and uses clang to compile it.\n\
             Install clang (for example `apt install clang` or `brew install llvm`) and make sure it is on PATH,\n\
             or set ARCHX_CC=/path/to/clang.",
        )
    })?;

    if crate_type.is_library() {
        // AX-045: compile to an object, then assemble the crate-type artifact. LTO was rejected
        // for library crate types at CLI validation, so no bitcode path is needed here.
        let object = compile_ir_to_temp_object(&clang, &ir, options)?;
        let interfaces: Vec<String> = if crate_type == library::CrateType::Lib {
            vec![interface::render_interface(&program, &module)]
        } else {
            Vec::new()
        };
        let result = finish_library_build(
            std::slice::from_ref(&object),
            std::slice::from_ref(&module),
            &interfaces,
            &output,
            options,
            &exports,
        );
        let _ = fs::remove_file(&object);
        result?;
        write_opt_out_manifest(&program, input, &output);
        return run_compiled_output(input, &output, false, &[], options.quiet);
    }

    if options.lto.enabled() {
        // AX-035: two steps — a bitcode object, then an LTO link — instead of the single
        // compile-and-link below. One module still gains the internalize pass and a second
        // optimization wave; the cross-module win is exercised through `compile_module_graph`.
        let object = compile_ir_to_temp_lto_object(&clang, &ir, options)?;
        let linked = link_objects(std::slice::from_ref(&object), &output, options);
        let opt_ir = if linked.is_ok() && options.emit_opt_ir {
            Some(write_opt_ll(&clang, std::slice::from_ref(&object), &output, options))
        } else {
            None
        };
        let _ = fs::remove_file(&object);
        if let Err(detail) = linked {
            return Err(DriverError::new(
                error_codes::Code::ToolchainFailed,
                link_failure_message(options, &detail),
            ));
        }
        if let Some(result) = opt_ir {
            result?;
        }
        if let Some(bolt) = &options.bolt {
            apply_bolt(&output, bolt)?;
        }
        pgo::write_manifest(options.pgo.as_ref(), &manifest_entries)?;
        write_opt_out_manifest(&program, input, &output);
        return run_compiled_output(
            input,
            &output,
            options.run,
            &options.run_args,
            options.quiet,
        );
    }

    let ir_path = write_exclusive_temp_ir(&ir).map_err(|message| {
        DriverError::new(error_codes::Code::TemporaryFileFailed, message)
    })?;

    let mut clang_cmd = Command::new(&clang);
    for arg in target::clang_target_args(options.target, options.sysroot.as_ref()) {
        clang_cmd.arg(arg);
    }
    clang_cmd
        .arg(&ir_path)
        // The module carries the *source* name (`codegen::lower_with_source`), not the temp path:
        // clang names the object's file symbol after its input, which would otherwise make every
        // binary different (a fresh PID in the temp name) and embed a sandbox path in a shipped
        // executable. See AX-012 and `ci/reproducibility.sh`.
        .arg(&options.opt_level)
        // One IEEE-754 operation per source operation. Recent clang makes contraction
        // (`a*b+c` -> `fma`) the default even at `-O2`, which changes the *last bits* of any
        // floating-point result versus Python, Rust, and the interpreter-style evaluation this
        // language promises. Pinning it off keeps every edition bit-identical.
        .arg("-ffp-contract=off")
        .arg("-Wno-override-module");
    for flag in &options.compile_flags {
        clang_cmd.arg(flag);
    }
    for flag in &options.link_flags {
        clang_cmd.arg(flag);
    }
    if let Some(plan) = &options.pgo {
        if let Some(runtime) = &plan.runtime_lib {
            clang_cmd.arg(runtime);
        }
    }
    clang_cmd.arg("-o").arg(&output);
    if options.target.is_windows() && clang_uses_msvc_target(&clang) {
        // AX-012: MSVC-targeted links get /Brepro; zig/MinGW links are normalised below.
        clang_cmd.arg("-Wl,/Brepro");
        clang_cmd.arg("-llegacy_stdio_definitions");
    } else if !options.target.is_windows() {
        clang_cmd.arg("-lm");
    }
    // AX-045: manifest `[package] lib_dirs` search paths precede the `-l` flags.
    for dir in &options.link_dirs {
        clang_cmd.arg(format!("-L{dir}"));
    }
    // AX-044: manifest `[package] libs` link flags.
    for lib in &options.link_libs {
        clang_cmd.arg(format!("-l{lib}"));
    }

    let clang_res = run_clang_command(
        &mut clang_cmd,
        options,
        "clang failed to compile generated LLVM IR",
    );

    let _ = fs::remove_file(&ir_path);

    clang_res.map_err(|detail| {
        DriverError::new(
            error_codes::Code::ToolchainFailed,
            link_failure_message(options, &detail),
        )
    })?;

    if options.target.is_windows() {
        normalize_windows_pe(&output).map_err(|error| {
            DriverError::new(
                error_codes::Code::ToolchainFailed,
                format!(
                    "failed to normalise the Windows PE output `{}` for reproducibility: {error}",
                    output.display()
                ),
            )
        })?;
    }

    if let Some(bolt) = &options.bolt {
        apply_bolt(&output, bolt)?;
    }

    pgo::write_manifest(options.pgo.as_ref(), &manifest_entries)?;
    write_opt_out_manifest(&program, input, &output);

    if options.run {
        let run_path = if output.parent().is_none_or(|p| p.as_os_str().is_empty()) {
            PathBuf::from(".").join(&output)
        } else {
            output.clone()
        };
        let status = Command::new(&run_path)
            .args(&options.run_args)
            .status()
            .map_err(|error| {
                DriverError::new(
                    error_codes::Code::ToolchainFailed,
                    format!("failed to run `{}`: {error}", run_path.display()),
                )
            })?;
        return Ok(status.code().unwrap_or(0));
    }

    if !options.quiet {
        println!(
            "compiled `{}` -> `{}`",
            input.display(),
            output.display()
        );
    }
    Ok(0)
}


/// AX-101: the loaded `archx.toml` plus the directory its paths are relative to.
struct Project {
    manifest_path: PathBuf,
    root: PathBuf,
    manifest: manifest::Manifest,
}

/// AX-101: `load_project` plus auto-discovery pruning for project commands that execute targets.
///
/// Auto-discovery (no `[package] targets`) sees every source under `src/`, including library-only
/// helper modules imported by an entry module. Building every helper as its own binary would fail
/// with "no `main` function found", so auto-discovered candidates whose module has no `main` are
/// dropped; explicit `targets` lists are never filtered (a missing entry there stays an error).
fn load_build_project(
    manifest_path: Option<&Path>,
    json: bool,
    command: &str,
) -> DriverResult<Project> {
    let mut project = load_project(manifest_path, json, command)?;
    let manifest = &project.manifest;
    if manifest.targets_explicit || manifest.targets.len() <= 1 {
        return Ok(project);
    }
    let dialect_pin = manifest.dialect.map(|d| (d, project.manifest_path.clone()));
    let candidates = manifest.targets.clone();
    let mut kept = Vec::new();
    for path in candidates {
        let parsed = resolve::parse_module_file(&path, None, dialect_pin.as_ref(), json)?;
        if parsed.program.funcs.iter().any(|func| func.name == "main") {
            kept.push(path);
        }
    }
    if !kept.is_empty() {
        project.manifest.targets = kept;
    }
    Ok(project)
}

/// AX-101: reads and validates the project manifest for `archx build|run|test|clean`.
fn load_project(
    manifest_path: Option<&Path>,
    json: bool,
    command: &str,
) -> DriverResult<Project> {
    let manifest_path = match manifest_path {
        Some(path) if path.is_dir() => path.join(manifest::FILE_NAME),
        Some(path) => path.to_path_buf(),
        None => PathBuf::from(manifest::FILE_NAME),
    };
    let text = fs::read_to_string(&manifest_path).map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            let dir = manifest_path
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| ".".to_string());
            let hint = match command {
                "build" => {
                    "`archx build` compiles a project; to compile one module, use `archx <file>`".to_string()
                }
                "run" => {
                    "`archx run` runs a project binary; pass a module or source path to run one module"
                        .to_string()
                }
                "test" => {
                    "`archx test` runs a project's tests; create an `archx.toml` at the project root"
                        .to_string()
                }
                "clean" => {
                    "`archx clean` removes a project's build artifacts; create an `archx.toml` at the project root"
                        .to_string()
                }
                other => format!("`archx {other}` works on a project with an `archx.toml`"),
            };
            DriverError::new(
                error_codes::Code::NoManifest,
                format!("no `archx.toml` in `{dir}` — {hint}"),
            )
        } else {
            DriverError::new(
                error_codes::Code::UnreadableInput,
                format!("cannot read `{}`: {error}", manifest_path.display()),
            )
        }
    })?;
    let root = manifest_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    let manifest = manifest::load(&text, &root)
        .map_err(|diagnostic| source_failure(&text, &manifest_path, &diagnostic, json))?;
    Ok(Project {
        manifest_path,
        root,
        manifest,
    })
}

/// AX-101: validates a `--profile` selection and rejects path-like or unknown names.
///
/// The accepted set is the five built-ins (`debug`, `release`, `hardened`, `pgo`, `bolt`), any
/// `[profile.<name>]` table in the manifest, and the legacy default `dev`. Names are restricted
/// to the manifest's safe bare-key alphabet so a profile can never escape `target/<profile>/`.
fn validate_profile_selection(
    manifest: &manifest::Manifest,
    name: &str,
    explicit: bool,
) -> DriverResult<()> {
    let safe_name = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'));
    let builtin = toolchain::is_builtin_profile(name);
    let custom = manifest.profiles.contains_key(name);
    let legacy_default = name == "dev";
    if !safe_name || (explicit && !builtin && !custom && !legacy_default) {
        let mut manifest_names: Vec<&str> = manifest
            .profiles
            .keys()
            .map(String::as_str)
            .filter(|n| !toolchain::is_builtin_profile(n) && *n != "dev")
            .collect();
        manifest_names.sort_unstable();
        let manifest_list = if manifest_names.is_empty() {
            "none".to_string()
        } else {
            manifest_names.join(", ")
        };
        return Err(DriverError::new(
            error_codes::Code::UnknownOption,
            format!(
                "unknown profile `{name}` (built-in: debug, release, hardened, pgo, bolt; sanitizer profiles: ubsan, msan, tsan, hwasan, cfi, safe-stack, shadow-call-stack; manifest profiles: {manifest_list}; `dev` is the default)"
            ),
        ));
    }
    Ok(())
}

/// AX-101: the fully resolved toolchain settings for one command invocation.
struct EffectiveProfile {
    name: String,
    opt_level: String,
    lto: LtoMode,
    compile_flags: Vec<String>,
    link_flags: Vec<String>,
    hardening: codegen::Hardening,
    bolt: Option<toolchain::BoltConfig>,
    /// AX-098: sanitizer/stack-hardening profile selected by name (`--profile ubsan`, ...).
    sanitizer: Option<Sanitizer>,
    /// AX-090: PGO mode selected by `--pgo` or the built-in `pgo` profile.
    pgo_mode: pgo::PgoMode,
}

/// AX-101: where BOLT profile data comes from (`ARCHX_BOLT_PROFILE`, else `<root>/pgo/bolt.fdata`).
fn bolt_profile_path(root: &Path) -> PathBuf {
    match env::var("ARCHX_BOLT_PROFILE") {
        Ok(value) if !value.is_empty() => PathBuf::from(value),
        _ => root.join("pgo").join("bolt.fdata"),
    }
}

/// AX-101 resolves the selected profile and merges overrides in the documented precedence:
/// CLI `-O` beats manifest `[profile.<name>] opt`, which beats the built-in profile default,
/// then manifest `[package] opt`, then `-O2`. AX-090 layers `--pgo=generate|use|off` on top:
/// the built-in `pgo` profile means `--pgo=use`; explicit `--pgo` is validated against it here,
/// while the per-benchmark profile file/manifest is resolved once the target stem is known.
fn resolve_profile(
    project: &Project,
    name: &str,
    explicit: bool,
    opt_override: Option<String>,
    lto_override: Option<LtoMode>,
    target: target::Target,
    pgo_override: Option<pgo::PgoMode>,
) -> DriverResult<EffectiveProfile> {
    validate_profile_selection(&project.manifest, name, explicit)?;
    let builtin = toolchain::builtin_profile(name, target);
    let sanitizer_kind = Sanitizer::parse_profile(name);
    let mut lto = lto_override.unwrap_or(LtoMode::Off);
    if sanitizer_kind.map(Sanitizer::requires_lto).unwrap_or(false) && lto == LtoMode::Off {
        lto = LtoMode::Full;
    }
    let manifest_opt = project
        .manifest
        .profiles
        .get(name)
        .and_then(|profile| profile.opt_level.clone());
    let builtin_opt = builtin
        .as_ref()
        .map(|profile| profile.opt_level.to_string())
        .or_else(|| sanitizer_kind.map(|s| s.spec().opt_level.to_string()));
    let opt_level = opt_override
        .or(manifest_opt)
        .or(builtin_opt)
        .or_else(|| project.manifest.opt_level.clone())
        .unwrap_or_else(|| DEFAULT_OPT_LEVEL.to_string());
    let mut compile_flags = builtin
        .as_ref()
        .map(|profile| profile.compile_flags.clone())
        .unwrap_or_default();
    let mut link_flags = builtin
        .as_ref()
        .map(|profile| profile.link_flags.clone())
        .unwrap_or_default();
    if let Some(sanitizer) = sanitizer_kind {
        sanitizer::validate_sanitizer_use(sanitizer, target, false)?;
        let spec = sanitizer.spec();
        compile_flags = sanitizer::flags(spec.compile_flags);
        link_flags = sanitizer::flags(spec.link_flags);
    }
    let hardening = builtin
        .as_ref()
        .map(|profile| profile.hardening)
        .unwrap_or_default();
    let builtin_requires_pgo = builtin
        .as_ref()
        .map(|profile| profile.requires_pgo)
        .unwrap_or(false);
    let pgo_mode = if builtin_requires_pgo {
        match pgo_override {
            Some(pgo::PgoMode::Generate) => {
                return Err(DriverError::new(
                    error_codes::Code::UnknownOption,
                    "profile `pgo` consumes existing profile data; use `--pgo=use` (or omit `--profile pgo` for `--pgo=generate`)",
                ))
            }
            Some(pgo::PgoMode::Off) => {
                return Err(DriverError::new(
                    error_codes::Code::UnknownOption,
                    "profile `pgo` requires PGO; use `--pgo=use` or select a non-PGO profile instead of `--pgo=off`",
                ))
            }
            Some(mode) => mode,
            None => pgo::PgoMode::Use,
        }
    } else {
        pgo_override.unwrap_or(pgo::PgoMode::Off)
    };
    let mut bolt = None;
    if let Some(builtin) = &builtin {
        if builtin.requires_bolt {
            if !cfg!(target_os = "linux")
                || target.os != crate::target::Os::Linux
                || target.arch != crate::target::Arch::X86_64
            {
                return Err(DriverError::new(
                    error_codes::Code::UnknownOption,
                    format!(
                        "profile `bolt` is only supported for Linux x86_64 ELF builds (this command targets {} on {}; BOLT is a Linux post-link optimizer)",
                        target.name(),
                        env::consts::OS
                    ),
                ));
            }
            let profile = bolt_profile_path(&project.root);
            if !profile.is_file() {
                return Err(DriverError::new(
                    error_codes::Code::UnreadableInput,
                    format!(
                        "profile `bolt` needs BOLT profile data at `{}` (or set ARCHX_BOLT_PROFILE)",
                        profile.display()
                    ),
                ));
            }
            let tool = find_bolt().ok_or_else(|| {
                DriverError::new(
                    error_codes::Code::ToolchainFailed,
                    "profile `bolt` needs `llvm-bolt` on PATH or set ARCHX_BOLT=/path/to/llvm-bolt",
                )
            })?;
            let absolute = fs::canonicalize(&profile).unwrap_or(profile);
            bolt = Some(toolchain::BoltConfig {
                tool,
                profile: absolute,
            });
        }
    }
    Ok(EffectiveProfile {
        name: name.to_string(),
        opt_level,
        lto,
        compile_flags,
        link_flags,
        hardening,
        bolt,
        sanitizer: sanitizer_kind,
        pgo_mode,
    })
}

/// AX-101: a project prepared for a build/run/test invocation.
struct ProjectBuild {
    project: Project,
    profile: EffectiveProfile,
    out_dir: PathBuf,
    extra_roots: Vec<PathBuf>,
    link_dirs: Vec<String>,
    target: target::Target,
    sysroot: Option<PathBuf>,
}

impl ProjectBuild {
    fn new(
        project: Project,
        profile: EffectiveProfile,
        offline: bool,
        target: target::Target,
        sysroot: Option<PathBuf>,
    ) -> DriverResult<Self> {
        let out_dir = project.root.join("target").join(&profile.name);
        fs::create_dir_all(&out_dir).map_err(|error| {
            DriverError::new(
                error_codes::Code::TemporaryFileFailed,
                format!("cannot create `{}`: {error}", out_dir.display()),
            )
        })?;
        // AX-043: verify `archx.lock` against `archx.toml`, check every vendored tree's checksum,
        // and expose the vendored package roots to the module resolver. This never reads the
        // registry, so `--offline` builds work on a machine with only the project tree.
        let extra_roots = registry::prepare_build(&project.root, &project.manifest.dependencies, offline)?;
        // AX-045: `[package] lib_dirs` are relative to the project root (absolute paths stay as-is).
        let link_dirs: Vec<String> = project
            .manifest
            .lib_dirs
            .iter()
            .map(|dir| {
                let path = Path::new(dir);
                if path.is_absolute() {
                    dir.clone()
                } else {
                    project.root.join(path).display().to_string()
                }
            })
            .collect();
        Ok(Self {
            project,
            profile,
            out_dir,
            extra_roots,
            link_dirs,
            target,
            sysroot,
        })
    }

    fn compile_options_with_pgo(
        &self,
        output: PathBuf,
        crate_type: library::CrateType,
        run: bool,
        run_args: Vec<String>,
        quiet: bool,
        pgo_plan: Option<pgo::PgoPlan>,
    ) -> CompileOptions {
        let mut compile_flags = self.profile.compile_flags.clone();
        if let Some(plan) = &pgo_plan {
            compile_flags.extend(plan.compile_flags.clone());
        }
        CompileOptions {
            output: Some(output),
            emit_ir: false,
            emit_interface: false,
            run,
            dialect: None,
            opt_level: self.profile.opt_level.clone(),
            require_dialect: self
                .project
                .manifest
                .dialect
                .map(|dialect| (dialect, self.project.manifest_path.clone())),
            lto: self.profile.lto,
            emit_opt_ir: false,
            extra_roots: self.extra_roots.clone(),
            link_libs: self.project.manifest.link_libs.clone(),
            link_dirs: self.link_dirs.clone(),
            crate_type,
            target: self.target,
            sysroot: self.sysroot.clone(),
            compile_flags,
            link_flags: self.profile.link_flags.clone(),
            hardening: self.profile.hardening,
            bolt: self.profile.bolt.clone(),
            sanitizer: self.profile.sanitizer,
            pgo: pgo_plan,
            run_args,
            quiet,
        }
    }
}

/// AX-101: the binary stem a manifest target produces (package name for a single target, source
/// stem when a project has several).
fn target_stem(manifest: &manifest::Manifest, target_path: &Path) -> String {
    if manifest.targets.len() > 1 {
        source_stem(target_path)
    } else {
        manifest.name.clone()
    }
}

/// AX-101: targets matching `selector`, matching binary names and (unless `bin_only`) source
/// stems, file names, relative paths, and package name. Used by `archx run` target selection.
fn matching_project_targets(
    manifest: &manifest::Manifest,
    selector: &str,
    bin_only: bool,
) -> Vec<(PathBuf, String)> {
    let normalized_selector = selector.replace('\\', "/");
    manifest
        .targets
        .iter()
        .filter_map(|path| {
            let bin = target_stem(manifest, path);
            let source = source_stem(path);
            let file_name = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("");
            let relative = path
                .to_string_lossy()
                .replace('\\', "/")
                .trim_start_matches("./")
                .to_string();
            let matches_bin = bin == selector;
            let matches_source = !bin_only
                && (source == selector
                    || file_name == selector
                    || path == Path::new(selector)
                    || relative == normalized_selector
                    || relative.ends_with(&format!("/{normalized_selector}")));
            if matches_bin || matches_source {
                Some((path.clone(), bin))
            } else {
                None
            }
        })
        .collect()
}

/// AX-101: a compact list of target binaries for error messages.
fn target_names(manifest: &manifest::Manifest) -> String {
    manifest
        .targets
        .iter()
        .map(|path| target_stem(manifest, path))
        .collect::<Vec<_>>()
        .join(", ")
}

/// AX-101: selects the single target `archx run` should execute.
///
/// A one-target project uses its package binary; a multi-target project defaults to a unique
/// `main` target, otherwise `--bin <name>` (or an explicit name) is required.
fn select_project_target(
    manifest: &manifest::Manifest,
    selector: Option<&str>,
    bin_flag: bool,
) -> DriverResult<(PathBuf, String)> {
    if manifest.targets.is_empty() {
        return Err(DriverError::new(
            error_codes::Code::NoTargets,
            format!(
                "no targets in `{}`: `[package] targets` is unset and no Archx sources were found under `src/` or the project root",
                manifest.name
            ),
        ));
    }
    if let Some(selector) = selector {
        let matches = matching_project_targets(manifest, selector, bin_flag);
        if matches.len() == 1 {
            return Ok(matches.into_iter().next().unwrap());
        }
        if matches.is_empty() {
            return Err(DriverError::new(
                error_codes::Code::UnknownOption,
                format!(
                    "no target `{selector}` in `{}` (targets: {})",
                    manifest.name,
                    target_names(manifest)
                ),
            ));
        }
        return Err(DriverError::new(
            error_codes::Code::UnknownOption,
            format!(
                "`{selector}` matches more than one target in `{}` (targets: {}); use `--bin <name>`",
                manifest.name,
                target_names(manifest)
            ),
        ));
    }
    if manifest.targets.len() == 1 {
        let path = manifest.targets[0].clone();
        let stem = target_stem(manifest, &path);
        return Ok((path, stem));
    }
    let main_targets: Vec<(PathBuf, String)> = manifest
        .targets
        .iter()
        .filter(|path| source_stem(path) == "main")
        .map(|path| (path.clone(), target_stem(manifest, path)))
        .collect();
    if main_targets.len() == 1 {
        return Ok(main_targets.into_iter().next().unwrap());
    }
    Err(DriverError::new(
        error_codes::Code::UnknownOption,
        format!(
            "`{}` has {} targets ({}); choose one with `archx run --bin <name>` or `archx run <source>`",
            manifest.name,
            manifest.targets.len(),
            target_names(manifest)
        ),
    ))
}

/// `archx build`: compile every target of the project described by `archx.toml` (AX-029).
///
/// The single-file form (`archx <file>`) stays the way to compile one module; `build` is the
/// project form. It reads the manifest, compiles each target in order into
/// `<root>/target/<profile>/`, and stops at the first module that fails, so output order is
/// deterministic and the error shown is always the first one.
fn build_command(args: &[String], json: bool) -> DriverResult<i32> {
    let mut manifest_path: Option<PathBuf> = None;
    let mut profile = String::from("dev");
    let mut explicit_profile = false;
    let mut opt_override: Option<String> = None;
    let mut lto_override: Option<LtoMode> = None;
    let mut offline = false;
    let mut build_target = target::Target::host();
    let mut sysroot: Option<PathBuf> = None;
    let mut pgo_override: Option<pgo::PgoMode> = None;
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        match arg {
            "-h" | "--help" => {
                println!("usage: archx build [--manifest-path <path>] [--profile <name>] [-O <0|1|2|3|s>]");
                println!("                   [--lto <thin|full|off>] [--pgo <generate|use|off>] [--offline] [--target <name>] [--sysroot <dir>]");
                println!("  profiles: debug, release, hardened, pgo, bolt, ubsan, msan, tsan, hwasan, cfi, safe-stack, shadow-call-stack (default `dev`; manifest [profile.*])");
                println!("  --pgo=generate builds an instrumented binary writing raw profiles to pgo/<target>/;");
                println!("  --pgo=use compiles with pgo/<target>/default.profdata (or ARCHX_PGO_PROFILE)");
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
            "--pgo" => {
                i += 1;
                let value = args.get(i).ok_or_else(|| {
                    DriverError::new(
                        error_codes::Code::MissingOptionValue,
                        "missing value after `--pgo` (expected `generate`, `use` or `off`)",
                    )
                })?;
                pgo_override = Some(pgo::parse_mode(value)?);
            }
            other if other.starts_with("--pgo=") => {
                pgo_override = Some(pgo::parse_mode(&other["--pgo=".len()..])?);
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
            other if other.starts_with("--manifest-path=") => {
                manifest_path = Some(PathBuf::from(&other["--manifest-path=".len()..]));
            }
            other if other.starts_with("--profile=") => {
                profile = other["--profile=".len()..].to_string();
                explicit_profile = true;
            }
            // The fused spelling, matching the single-file form: `-O3`.
            other if other.len() > 2 && other.starts_with("-O") => {
                opt_override = Some(opt_flag(&other[2..])?);
            }
            other if other.starts_with('-') => {
                return Err(DriverError::new(
                    error_codes::Code::UnknownOption,
                    format!("unknown option `{other}` for `build` (try `archx --help`)"),
                ));
            }
            other => {
                return Err(DriverError::new(
                    error_codes::Code::UnknownOption,
                    format!(
                        "unexpected argument `{other}` — `archx build` reads `archx.toml`; to compile one module, use `archx <file>`"
                    ),
                ));
            }
        }
        i += 1;
    }

    let project = load_build_project(manifest_path.as_deref(), json, "build")?;
    let profile = resolve_profile(
        &project,
        &profile,
        explicit_profile,
        opt_override,
        lto_override,
        build_target,
        pgo_override,
    )?;
    if project.manifest.targets.is_empty() {
        return Err(DriverError::new(
            error_codes::Code::NoTargets,
            format!(
                "no targets in `{}`: `[package] targets` is unset and no Archx sources were found under `src/` or the project root",
                project.manifest_path.display()
            ),
        ));
    }
    let build = ProjectBuild::new(project, profile, offline, build_target, sysroot)?;
    // A single target produces a binary named after the package; with several, each keeps its
    // source stem, like a Cargo workspace's bins.
    for target_path in &build.project.manifest.targets {
        let stem = target_stem(&build.project.manifest, target_path);
        let pgo_plan = if build.profile.pgo_mode.active() {
            pgo::plan(&build.project.root, &stem, build.profile.pgo_mode)?
        } else {
            None
        };
        let output = exe_in(&build.out_dir, &stem, build.target);
        let options = build.compile_options_with_pgo(
            output,
            library::CrateType::Bin,
            false,
            Vec::new(),
            false,
            pgo_plan,
        );
        compile_module(target_path, &options, json)?;
        // AX-032: every target also emits its hash-stamped interface file. Separate compilation
        // (AX-033) will compile dependents against these without re-reading the sources; a body
        // edit leaves the .axi byte-identical, which is what makes dependent rebuilds skippable.
        let parsed = resolve::parse_module_file(
            target_path,
            None,
            build
                .project
                .manifest
                .dialect
                .map(|d| (d, build.project.manifest_path.clone()))
                .as_ref(),
            json,
        )?;
        let module = resolve::dotted_of(target_path);
        let axi = interface::render_interface(&parsed.program, &module);
        let axi_path = build.out_dir.join(format!("{stem}.axi"));
        fs::write(&axi_path, axi).map_err(|e| {
            DriverError::new(
                error_codes::Code::InternalInvariant,
                format!("cannot write `{}`: {e}", axi_path.display()),
            )
        })?;
    }
    println!(
        "built `{}` v{} — {} target(s) -> `{}`",
        build.project.manifest.name,
        build.project.manifest.version,
        build.project.manifest.targets.len(),
        build.out_dir.display()
    );
    Ok(0)
}

/// AX-046: `archx target list` prints the supported cross-compilation targets.
fn target_command(args: &[String], _json: bool) -> DriverResult<i32> {
    match args {
        [cmd] if cmd == "list" => {
            print!("{}", target::render_target_list());
            Ok(0)
        }
        [] => Err(DriverError::new(
            error_codes::Code::MissingOptionValue,
            "`archx target` needs a subcommand: `archx target list`",
        )),
        [other, ..] => Err(DriverError::new(
            error_codes::Code::UnknownOption,
            format!("unknown target subcommand `{other}` (expected `list`)"),
        )),
    }
}

/// AX-043: `archx add [--manifest-path <path>] <name>[@<requirement>]...`.
///
/// Resolves the manifest's full dependency graph against the local registry, vendors every
/// selected package under `vendor/<name>/<version>/`, writes the deterministic `archx.lock`
/// with SHA-256 tree checksums, and updates `[dependencies]` in `archx.toml`.
fn add_command(args: &[String], json: bool) -> DriverResult<i32> {
    let mut manifest_path: Option<PathBuf> = None;
    let mut specs: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        match arg {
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
            "-h" | "--help" => {
                println!("usage: archx add [--manifest-path <path>] <name>[@<requirement>]...");
                println!("  resolves packages from the local registry, vendors them under vendor/,");
                println!("  writes archx.lock, and records them in [dependencies] of archx.toml");
                return Ok(0);
            }
            other if other.starts_with('-') => {
                return Err(DriverError::new(
                    error_codes::Code::UnknownOption,
                    format!("unknown option `{other}` for `add`"),
                ));
            }
            other => specs.push(other.to_string()),
        }
        i += 1;
    }
    if specs.is_empty() {
        return Err(DriverError::new(
            error_codes::Code::MissingOptionValue,
            "`archx add` needs at least one package, for example `archx add util@^1.2`",
        ));
    }
    let manifest_path = match manifest_path {
        Some(path) if path.is_dir() => path.join(manifest::FILE_NAME),
        Some(path) => path,
        None => PathBuf::from(manifest::FILE_NAME),
    };
    let text = fs::read_to_string(&manifest_path).map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            let dir = manifest_path
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| ".".to_string());
            DriverError::new(
                error_codes::Code::NoManifest,
                format!(
                    "no `archx.toml` in `{dir}` - `archx add` edits a project manifest"
                ),
            )
        } else {
            DriverError::new(
                error_codes::Code::UnreadableInput,
                format!("cannot read `{}`: {error}", manifest_path.display()),
            )
        }
    })?;
    let root = manifest_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    let manifest = manifest::load(&text, &root)
        .map_err(|diagnostic| source_failure(&text, &manifest_path, &diagnostic, json))?;
    let mut dependencies = manifest.dependencies.clone();
    let mut updates: Vec<(String, String)> = Vec::new();
    for spec in &specs {
        let (name, explicit_req) = match spec.split_once('@') {
            Some((name, req)) => (name.to_string(), Some(req.to_string())),
            None => (spec.clone(), None),
        };
        registry::validate_package_name(&name)
            .map_err(|msg| DriverError::new(error_codes::Code::InvalidRequirement, msg))?;
        let req = match explicit_req {
            Some(req) => req,
            None => dependencies
                .get(&name)
                .cloned()
                .unwrap_or_else(|| "*".to_string()),
        };
        if req.trim().is_empty() {
            return Err(DriverError::new(
                error_codes::Code::InvalidRequirement,
                format!("missing requirement after `@` in `{spec}`"),
            ));
        }
        registry::Requirement::parse(&req).map_err(|msg| {
            DriverError::new(
                error_codes::Code::InvalidRequirement,
                format!("invalid requirement `{req}` for `{name}`: {msg}"),
            )
        })?;
        dependencies.insert(name.clone(), req.clone());
        updates.push((name, req));
    }
    let registry_root = registry::registry_dir(&root);
    let resolved = registry::resolve_graph(&registry_root, &dependencies)?;
    let locked = registry::vendor_packages(&root, &registry_root, &resolved)?;
    let lock_path = root.join(registry::LOCK_FILE);
    fs::write(&lock_path, registry::render_lock(&locked)).map_err(|error| {
        DriverError::new(
            error_codes::Code::TemporaryFileFailed,
            format!("cannot write `{}`: {error}", lock_path.display()),
        )
    })?;
    let mut manifest_text = text;
    for (name, req) in &updates {
        manifest_text = registry::set_manifest_dependency(&manifest_text, name, req);
    }
    fs::write(&manifest_path, manifest_text).map_err(|error| {
        DriverError::new(
            error_codes::Code::TemporaryFileFailed,
            format!("cannot write `{}`: {error}", manifest_path.display()),
        )
    })?;
    for pkg in &resolved {
        println!("added `{}` v{}", pkg.name, pkg.version);
    }
    println!(
        "wrote `{}` and vendored {} package(s) under `{}`",
        lock_path.display(),
        resolved.len(),
        root.join(registry::VENDOR_DIR).display()
    );
    Ok(0)
}

fn has_valid_archx_extension(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
        return false;
    };
    VALID_EXTENSIONS
        .iter()
        .any(|ext| name.len() > ext.len() && name.ends_with(ext))
}

fn paths_refer_to_same_file(a: &Path, b: &Path) -> bool {
    if a == b {
        return true;
    }
    if let (Ok(ca), Ok(cb)) = (fs::canonicalize(a), fs::canonicalize(b)) {
        return ca == cb;
    }
    false
}

/// The binary name a source file compiles to: its stem with the Archx extension(s) stripped.
fn source_stem(input: &Path) -> String {
    let file_name = input
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| "a.out".to_string());

    VALID_EXTENSIONS
        .iter()
        .find_map(|ext| file_name.strip_suffix(ext))
        .map(|s| s.to_string())
        .unwrap_or_else(|| {
            Path::new(&file_name)
                .file_stem()
                .map(|stem| stem.to_string_lossy().to_string())
                .unwrap_or_else(|| "a.out".to_string())
        })
}

#[cfg(test)]
fn default_output(input: &Path) -> PathBuf {
    let mut output = PathBuf::from(source_stem(input));
    if cfg!(windows) {
        output.set_extension("exe");
    }
    output
}

/// AX-045/046: default artifact path for a crate type on the selected target.
fn default_output_for(
    input: &Path,
    crate_type: library::CrateType,
    target: target::Target,
) -> PathBuf {
    match crate_type {
        library::CrateType::Bin => {
            let mut output = PathBuf::from(source_stem(input));
            if target.is_windows() {
                output.set_extension("exe");
            }
            output
        }
        other => PathBuf::from(library::default_artifact_name(
            &source_stem(input),
            other,
            target,
        )),
    }
}

/// AX-045: a library crate has no C `main`, no script top-level statements, and no script
/// dependency to initialize at process startup. Reject those cases with a source diagnostic
/// instead of silently dropping code or emitting a bogus entry point.
fn validate_library_module(
    program: &ast::Program,
    source: &str,
    path: &Path,
    json: bool,
    is_root: bool,
) -> DriverResult<()> {
    for func in &program.funcs {
        if func.is_script_main {
            let message = if is_root {
                "E0304: a library crate cannot have top-level statements; move them into functions or build a `bin` crate"
            } else {
                "E0304: a library crate cannot import a module with top-level statements; move them into functions"
            };
            return Err(source_failure(
                source,
                path,
                &diag::Diagnostic::new(message, func.span),
                json,
            ));
        }
        if is_root && func.name == "main" {
            return Err(source_failure(
                source,
                path,
                &diag::Diagnostic::new(
                    "E0304: a library crate cannot define `main`; export functions with `pub fn`",
                    func.span,
                ),
                json,
            ));
        }
    }
    Ok(())
}

/// AX-045: writes the artifact for `lib` (`.axlib` with interfaces), `staticlib` (object archive)
/// or `cdylib` (shared library), plus the `[stem].symbols.json` export map next to it.
fn finish_library_build(
    objects: &[PathBuf],
    module_names: &[String],
    interfaces: &[String],
    output: &Path,
    options: &CompileOptions,
    exports: &[library::ExportSymbol],
) -> DriverResult<()> {
    let root_module = module_names.last().cloned().unwrap_or_default();
    let mut used = std::collections::HashSet::new();
    let mut ids: Vec<String> = Vec::with_capacity(module_names.len());
    for name in module_names {
        let base = library::member_ident(name);
        let mut id = base.clone();
        let mut suffix = 2usize;
        while !used.insert(id.clone()) {
            id = format!("{base}_{suffix}");
            suffix += 1;
        }
        ids.push(id);
    }
    match options.crate_type {
        library::CrateType::Staticlib => {
            let members: Vec<archive::ArchiveMember> = objects
                .iter()
                .enumerate()
                .map(|(i, path)| archive::ArchiveMember {
                    name: format!("{}.o", ids[i]),
                    source: archive::MemberSource::Path(path.clone()),
                })
                .collect();
            archive::create_archive(output, &members).map_err(|message| {
                DriverError::new(error_codes::Code::ToolchainFailed, message)
            })?;
        }
        library::CrateType::Cdylib => {
            let symbols: Vec<String> = exports
                .iter()
                .filter(|e| e.c_abi)
                .filter_map(|e| e.c_symbol.clone())
                .collect();
            link_shared(objects, output, options, &symbols).map_err(|detail| {
                DriverError::new(
                    error_codes::Code::ToolchainFailed,
                    link_failure_message(options, &detail),
                )
            })?;
        }
        library::CrateType::Lib => {
            let mut members: Vec<archive::ArchiveMember> = Vec::new();
            for (i, path) in objects.iter().enumerate() {
                members.push(archive::ArchiveMember {
                    name: format!("{}.o", ids[i]),
                    source: archive::MemberSource::Path(path.clone()),
                });
            }
            for (i, id) in ids.iter().enumerate() {
                if let Some(text) = interfaces.get(i) {
                    members.push(archive::ArchiveMember {
                        name: format!("{id}.axi"),
                        source: archive::MemberSource::Bytes(text.clone().into_bytes()),
                    });
                }
            }
            let manifest_modules: Vec<(String, String)> = module_names
                .iter()
                .cloned()
                .zip(ids.iter().cloned())
                .collect();
            members.push(archive::ArchiveMember {
                name: "manifest.json".to_string(),
                source: archive::MemberSource::Bytes(
                    library::render_axlib_manifest(&root_module, &manifest_modules).into_bytes(),
                ),
            });
            members.push(archive::ArchiveMember {
                name: "symbols.json".to_string(),
                source: archive::MemberSource::Bytes(
                    library::render_symbol_map(options.crate_type, &root_module, exports)
                        .into_bytes(),
                ),
            });
            archive::create_archive(output, &members).map_err(|message| {
                DriverError::new(error_codes::Code::ToolchainFailed, message)
            })?;
        }
        library::CrateType::Bin => {
            unreachable!("finish_library_build called for a bin crate")
        }
    }
    let map_path = library::symbol_map_path(output);
    let map = library::render_symbol_map(options.crate_type, &root_module, exports);
    fs::write(&map_path, map).map_err(|error| {
        DriverError::new(
            error_codes::Code::TemporaryFileFailed,
            format!("cannot write `{}`: {error}", map_path.display()),
        )
    })?;
    Ok(())
}

/// `stem` as an executable path inside `dir` (`stem.exe` when the target is Windows).
fn exe_in(dir: &Path, stem: &str, target: target::Target) -> PathBuf {
    let mut path = dir.join(stem);
    if target.is_windows() {
        path.set_extension("exe");
    }
    path
}

/// The name recorded in the object as the module's file, so build output does not depend on where the
/// intermediate `.ll` happened to live.
fn source_name_for_debug(input: &Path) -> String {
    input
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| "archx-module".to_string())
}

/// AX-022: every safety opt-out a function declared is recorded in `<output>.opt-outs.json`, so
/// the trade is auditable from the build output alone (the IR also carries the summary in the
/// `archx.safety_optouts` module flag). No opt-outs, no manifest.
fn write_opt_out_manifest(program: &ast::Program, input: &Path, output: &Path) {
    fn json_escape(text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        for c in text.chars() {
            match c {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
                c => out.push(c),
            }
        }
        out
    }

    let mut entries: Vec<String> = Vec::new();
    let collect = |f: &ast::Func, entries: &mut Vec<String>| {
        let proof = f
            .safety
            .unsafe_proof
            .as_ref()
            .map(|(p, _)| p.as_str())
            .unwrap_or("");
        for (rule, at) in [
            ("boundscheck", f.safety.boundscheck_off),
            ("negative_index", f.safety.negative_index_off),
            ("overflow_assume", f.safety.overflow_assume),
        ] {
            if let Some(span) = at {
                entries.push(format!(
                    "    {{\"function\": \"{}\", \"rule\": \"{}\", \"line\": {}, \"proof\": \"{}\"}}",
                    json_escape(&f.name),
                    rule,
                    span.line,
                    json_escape(proof)
                ));
            }
        }
    };
    for f in &program.funcs {
        collect(f, &mut entries);
    }
    for s in &program.structs {
        for m in &s.methods {
            collect(m, &mut entries);
        }
    }
    // AX-044: an `extern "C"` declaration carries an `@archx.unsafe("reason")` proof obligation;
    // record it alongside the disabled-check opt-outs so every unsafe opt-out is auditable.
    for ext in &program.externs {
        if let Some((proof, _)) = &ext.safety.unsafe_proof {
            entries.push(format!(
                "    {{\"function\": \"{}\", \"rule\": \"extern_c\", \"line\": {}, \"proof\": \"{}\"}}",
                json_escape(&ext.name),
                ext.span.line,
                json_escape(proof)
            ));
        }
    }
    if entries.is_empty() {
        return;
    }
    let manifest = format!(
        "{{\n  \"module\": \"{}\",\n  \"opt_outs\": [\n{}\n  ]\n}}\n",
        json_escape(&input.display().to_string()),
        entries.join(",\n")
    );
    let path = output.with_extension("opt-outs.json");
    let _ = fs::write(&path, manifest);
}

/// Turns a source diagnostic into the driver's error type.
///
/// In human format the rendered snippet is the message, so the text a user sees is unchanged. In JSON
/// format a single object carries the code, span and file instead, because a multi-line snippet is
/// useless to a tool.
pub(crate) fn source_failure(
    source: &str,
    input: &Path,
    diagnostic: &diag::Diagnostic,
    json: bool,
) -> DriverError {
    let code = diagnostic.code.unwrap_or(error_codes::Code::InternalInvariant);
    if json {
        DriverError::rendered(
            code,
            diagnostic_json(
                code,
                "error",
                &diagnostic.message,
                Some(&input.display().to_string()),
                Some(diagnostic.span),
            ),
        )
    } else {
        DriverError::rendered(code, render_error(source, diagnostic))
    }
}

fn render_error(source: &str, diagnostic: &diag::Diagnostic) -> String {
    let line = source
        .lines()
        .nth(diagnostic.span.line.saturating_sub(1))
        .unwrap_or("");

    let mut out = String::new();
    // The code leads, because it is what users search for and what `--message-format=json` reports.
    // A message that already begins with its code (the dialect layer) is not prefixed twice.
    if diagnostic.message.starts_with(diagnostic.code_str()) {
        out.push_str(&format!("error: {}\n", diagnostic.message));
    } else {
        out.push_str(&format!(
            "error[{}]: {}\n",
            diagnostic.code_str(),
            diagnostic.message
        ));
    }
    out.push_str(&format!(
        "  --> {}:{}\n",
        diagnostic.span.line, diagnostic.span.col
    ));
    out.push_str("   |\n");
    out.push_str(&format!("{:3} | {}\n", diagnostic.span.line, line));
    out.push_str(&format!(
        "   | {}^\n",
        " ".repeat(diagnostic.span.col.saturating_sub(1))
    ));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_output_strips_archx_extensions() {
        let expected = |stem: &str| {
            let mut path = PathBuf::from(stem);
            if cfg!(windows) {
                path.set_extension("exe");
            }
            path
        };

        assert_eq!(default_output(Path::new("hello.archx.lang")), expected("hello"));
        assert_eq!(default_output(Path::new("dir/hello.archx.lg")), expected("hello"));
        assert_eq!(default_output(Path::new("hello.ax.lang")), expected("hello"));
        assert_eq!(default_output(Path::new("hello.ax.lg")), expected("hello"));
        assert!(has_valid_archx_extension(Path::new("hello.archx.lang")));
        assert!(!has_valid_archx_extension(Path::new("hello.archx")));
        assert!(!has_valid_archx_extension(Path::new(".archx.lang")));
    }

    #[test]
    fn lto_mode_parses_exactly_the_three_modes() {
        assert_eq!(LtoMode::parse("off"), Some(LtoMode::Off));
        assert_eq!(LtoMode::parse("thin"), Some(LtoMode::Thin));
        assert_eq!(LtoMode::parse("full"), Some(LtoMode::Full));
        for bad in ["", "LTO", "thinn", "0", "on"] {
            assert_eq!(LtoMode::parse(bad), None, "`{bad}` must be rejected");
        }
        assert!(!LtoMode::Off.enabled());
        assert!(LtoMode::Thin.enabled() && LtoMode::Full.enabled());
        // The cache component keeps a bitcode object and a finished object apart (AX-033/AX-035).
        assert_ne!(LtoMode::Thin.cache_suffix(), LtoMode::Off.cache_suffix());
        assert_ne!(LtoMode::Full.cache_suffix(), LtoMode::Thin.cache_suffix());
    }

    #[test]
    fn lto_mode_maps_to_the_clang_flags() {
        assert_eq!(LtoMode::Thin.clang_flag(), "-flto=thin");
        assert_eq!(LtoMode::Full.clang_flag(), "-flto");
        // `Off` never reaches a clang invocation; its flag is empty and `enabled()` guards it.
        assert!(!LtoMode::Off.enabled());
    }

    #[test]
    fn opt_ll_path_replaces_any_executable_extension() {
        // The artifact is `<output>.opt.ll` — for `app` and for `app.exe` alike (Windows).
        let mut p = PathBuf::from("app");
        p.set_extension("opt.ll");
        assert_eq!(p, PathBuf::from("app.opt.ll"));
        let mut p = PathBuf::from("dir/app.exe");
        p.set_extension("opt.ll");
        assert_eq!(p, PathBuf::from("dir/app.opt.ll"));
    }
}
