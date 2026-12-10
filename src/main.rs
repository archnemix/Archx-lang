//! CLI entry point and compiler driver: parses flags, runs frontend + LLVM IR codegen, and invokes `clang`.

#[deny(dead_code)] // AX-004: a stale AST variant is a lie about the language; fail the build instead.
mod ast;
mod codegen;
mod diag;
mod diagnose;
mod dialect;
mod check;
mod dialect_rules;
mod explain_perf;
mod error_codes;
mod lexer;
mod manifest;
mod migrate;
mod parser;
mod graft;
mod interface;
mod resolve;
mod token;
mod cli_cmds;
mod toolchain;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::AtomicU64;

use cli_cmds::*;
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
    /// `--lto=thin|full|off` (AX-035). `off` unless the flag says otherwise.
    lto: LtoMode,
    /// `--emit-opt-ir` (AX-035): after an LTO build, also write the post-LTO optimized module as
    /// textual IR to `<output>.opt.ll`.
    emit_opt_ir: bool,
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

fn main() {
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
    let mut options = Options {
        input: None,
        output: None,
        emit_ir: false,
        emit_interface: false,
        run: false,
        dialect: None,
        opt_level: DEFAULT_OPT_LEVEL.to_string(),
        lto: LtoMode::Off,
        emit_opt_ir: false,
    };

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
            "migrate" => {
                return migrate_command(&args[i + 1..], json);
            }
            "build" => {
                return build_command(&args[i + 1..], json);
            }
            "--dialect-matrix" => {
                // The matrix the compiler actually obeys, for both humans and the docs generator.
                print!("{}", dialect_rules::render_matrix());
                return Ok(0);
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
            "--explain" => {
                // `archx explain` with no code lists every code; with a code it prints the entry.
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
            }
            other if other.starts_with("--lto=") => {
                options.lto = parse_lto_mode(&other["--lto=".len()..])?;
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
            }
            other if other.starts_with('-') => {
                return Err(DriverError::new(
                    error_codes::Code::UnknownOption,
                    format!("unknown option `{other}` (try `archx --help`)"),
                ));
            }
            path => {
                if options.input.is_some() {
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

    let input = options.input.ok_or_else(|| {
        DriverError::new(
            error_codes::Code::MissingOptionValue,
            "no input file (try `archx --help`)",
        )
    })?;

    if options.emit_opt_ir && !options.lto.enabled() {
        return Err(DriverError::new(
            error_codes::Code::UnknownOption,
            "--emit-opt-ir requires --lto=thin or --lto=full: the artifact it writes is the post-LTO module",
        ));
    }
    if options.emit_opt_ir && options.emit_ir {
        return Err(DriverError::new(
            error_codes::Code::UnknownOption,
            "--emit-opt-ir cannot be combined with --emit-ir (one prints the pre-optimization IR to stdout, the other writes the post-LTO IR next to the output)",
        ));
    }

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
    };
    compile_module(&input, &compile, json)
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
}

/// AX-035: the visibility the module's exported symbols are emitted with — `hidden` exactly when
/// this build links with LTO, so the linker may internalize them (see `codegen::SymbolVisibility`).
fn emitted_visibility(options: &CompileOptions) -> codegen::SymbolVisibility {
    if options.lto.enabled() {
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

    // AX-034: a module's IR depends on its imports' sources (grafted definitions), so the
    // object-cache key covers the transitive import closure — editing a dependency recompiles
    // exactly its dependents, and touching one module still recompiles only its own closure.
    let mut cache_keys: Vec<String> = Vec::with_capacity(modules.len());
    for module in modules.iter() {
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
        cache_keys.push(format!("{:016x}", interface::fnv1a64(&material)));
    }

    let mut objects: Vec<PathBuf> = Vec::with_capacity(modules.len());
    for (index, module) in modules.iter().enumerate() {
        let is_root = index == modules.len() - 1;
        let mut inits: Vec<String> = Vec::new();
        if is_root {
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
        let uses_sys = is_root && modules.iter().any(|m| m.dotted == "std.sys");
        let imports = codegen::GraphImports {
            externs: prepared.extern_fns,
            extern_consts: prepared.extern_consts,
            inits,
            is_root,
            uses_sys,
            ..codegen::GraphImports::empty()
        };

        let ir = codegen::lower_graph_module(
            &prepared.program,
            &module.dotted,
            Some(&source_name_for_debug(&module.path)),
            &imports,
            emitted_visibility(options),
        )
        .map_err(|diagnostic| source_failure(&module.source, &module.path, &diagnostic, json))?;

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

    let output = options
        .output
        .clone()
        .unwrap_or_else(|| default_output(input));
    if paths_refer_to_same_file(input, &output) {
        return Err(DriverError::new(
            error_codes::Code::OutputWouldClobberSource,
            format!(
                "refusing to overwrite source file `{}` with `-o`",
                input.display()
            ),
        ))?;
    }
    if let Err(()) = link_objects(&objects, &output, options) {
        return Err(DriverError::new(
            error_codes::Code::ToolchainFailed,
            link_failure_message(options, "clang failed to link the module objects"),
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

    write_opt_out_manifest(&root.program, input, &output);
    run_compiled_output(input, &output, options.run)
}

/// Compiles one module — frontend, LLVM IR, clang — exactly as the single-file form always has;
/// `archx build` is this same pipeline applied per target.
fn compile_module(input: &Path, options: &CompileOptions, json: bool) -> DriverResult<i32> {
    let parsed = resolve::parse_module_file(
        input,
        options.dialect,
        options.require_dialect.as_ref(),
        json,
    )?;

    if options.emit_interface {
        let module = resolve::dotted_of(input);
        print!("{}", interface::render_interface(&parsed.program, &module));
        return Ok(0);
    }

    // AX-030 resolved imports into a module graph; AX-031 mangled every symbol with its module;
    // AX-033 lowers the graph itself: each module becomes its own object file (AX-012), the
    // imported functions join the importer's signature table as `declare`s, every dependency's
    // top-level statements become its `__archx_init_<module>` that the root's `main` runs first,
    // and one link step joins the objects into the binary.
    let module = resolve::dotted_of(input);
    if !parsed.program.imports.is_empty() {
        let resolution = resolve::resolve(
            input,
            parsed,
            options.dialect,
            options.require_dialect.as_ref(),
            json,
        )?;
        return compile_module_graph(resolution, input, options, json);
    }
    // Single-file path (the graph branch returned above): the bindings stay by-value so the
    // rest of this function reads exactly as it always has.
    let source = parsed.source;
    let program = parsed.program;
    let ir = codegen::lower_with_source(
        &program,
        &module,
        Some(&source_name_for_debug(input)),
        emitted_visibility(options),
    )
    .map_err(|diagnostic| source_failure(&source, input, &diagnostic, json))?;

    if options.emit_ir {
        print!("{ir}");
        return Ok(0);
    }

    let output = options
        .output
        .clone()
        .unwrap_or_else(|| default_output(input));

    if paths_refer_to_same_file(input, &output) {
        return Err(DriverError::new(
            error_codes::Code::OutputWouldClobberSource,
            format!(
                "refusing to overwrite source file `{}` with `-o`",
                input.display()
            ),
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
        if linked.is_err() {
            return Err(DriverError::new(
                error_codes::Code::ToolchainFailed,
                link_failure_message(options, "clang failed to link the bitcode object"),
            ));
        }
        if let Some(result) = opt_ir {
            result?;
        }
        write_opt_out_manifest(&program, input, &output);
        return run_compiled_output(input, &output, options.run);
    }

    let ir_path = write_exclusive_temp_ir(&ir).map_err(|message| {
        DriverError::new(error_codes::Code::TemporaryFileFailed, message)
    })?;

    let mut clang_cmd = Command::new(&clang);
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
        .arg("-Wno-override-module")
        .arg("-o")
        .arg(&output);
    if cfg!(windows) && clang_uses_msvc_target(&clang) {
        clang_cmd.arg("-llegacy_stdio_definitions");
    } else if !cfg!(windows) {
        clang_cmd.arg("-lm");
    }

    let clang_res = clang_cmd.status();

    let _ = fs::remove_file(&ir_path);

    let status = clang_res.map_err(|error| {
        DriverError::new(
            error_codes::Code::ToolchainFailed,
            format!("failed to run `{}`: {error}", clang.display()),
        )
    })?;

    if !status.success() {
        return Err(DriverError::new(
            error_codes::Code::ToolchainFailed,
            "clang failed to compile generated LLVM IR",
        ));
    }

    write_opt_out_manifest(&program, input, &output);

    if options.run {
        let run_path = if output.parent().map_or(true, |p| p.as_os_str().is_empty()) {
            PathBuf::from(".").join(&output)
        } else {
            output.clone()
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

    println!(
        "compiled `{}` -> `{}`",
        input.display(),
        output.display()
    );
    Ok(0)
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
    let mut lto = LtoMode::Off;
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
                lto = parse_lto_mode(mode)?;
            }
            other if other.starts_with("--lto=") => {
                lto = parse_lto_mode(&other["--lto=".len()..])?;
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
                    "no `archx.toml` in `{dir}` — `archx build` compiles a project; to compile one module, use `archx <file>`"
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
    if explicit_profile && !manifest.profiles.contains_key(&profile) {
        let known: Vec<&str> = manifest.profiles.keys().map(String::as_str).collect();
        let known = if known.is_empty() {
            "none".to_string()
        } else {
            known.join(", ")
        };
        return Err(DriverError::new(
            error_codes::Code::UnknownOption,
            format!("unknown profile `{profile}` (the manifest defines: {known}; `dev` is the default)"),
        ));
    }
    if manifest.targets.is_empty() {
        return Err(DriverError::new(
            error_codes::Code::NoTargets,
            format!(
                "no targets in `{}`: `[package] targets` is unset and no Archx sources were found under `src/` or the project root",
                manifest_path.display()
            ),
        ));
    }
    // Precedence: the command line beats the selected profile, which beats `[package] opt`.
    let opt_level = opt_override
        .or_else(|| {
            manifest
                .profiles
                .get(&profile)
                .and_then(|p| p.opt_level.clone())
        })
        .or_else(|| manifest.opt_level.clone())
        .unwrap_or_else(|| DEFAULT_OPT_LEVEL.to_string());
    let out_dir = root.join("target").join(&profile);
    fs::create_dir_all(&out_dir).map_err(|error| {
        DriverError::new(
            error_codes::Code::TemporaryFileFailed,
            format!("cannot create `{}`: {error}", out_dir.display()),
        )
    })?;
    // A single target produces a binary named after the package; with several, each keeps its
    // source stem, like a Cargo workspace's bins.
    let multiple = manifest.targets.len() > 1;
    for target in &manifest.targets {
        let stem = if multiple {
            source_stem(target)
        } else {
            manifest.name.clone()
        };
        let output = exe_in(&out_dir, &stem);
        let options = CompileOptions {
            output: Some(output),
            emit_ir: false,
            emit_interface: false,
            run: false,
            dialect: None,
            opt_level: opt_level.clone(),
            require_dialect: manifest.dialect.map(|d| (d, manifest_path.clone())),
            lto,
            emit_opt_ir: false,
        };
        compile_module(target, &options, json)?;
        // AX-032: every target also emits its hash-stamped interface file. Separate compilation
        // (AX-033) will compile dependents against these without re-reading the sources; a body
        // edit leaves the .axi byte-identical, which is what makes dependent rebuilds skippable.
        let parsed = resolve::parse_module_file(target, None, manifest.dialect.map(|d| (d, manifest_path.clone())).as_ref(), json)?;
        let module = resolve::dotted_of(target);
        let axi = interface::render_interface(&parsed.program, &module);
        let axi_path = out_dir.join(format!("{stem}.axi"));
        fs::write(&axi_path, axi).map_err(|e| {
            DriverError::new(
                error_codes::Code::InternalInvariant,
                format!("cannot write `{}`: {e}", axi_path.display()),
            )
        })?;
    }
    println!(
        "built `{}` v{} — {} target(s) -> `{}`",
        manifest.name,
        manifest.version,
        manifest.targets.len(),
        out_dir.display()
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

fn default_output(input: &Path) -> PathBuf {
    let mut output = PathBuf::from(source_stem(input));
    if cfg!(windows) {
        output.set_extension("exe");
    }
    output
}

/// `stem` as an executable path inside `dir` (`stem.exe` on Windows).
fn exe_in(dir: &Path, stem: &str) -> PathBuf {
    let mut path = dir.join(stem);
    if cfg!(windows) {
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
