//! AX-030: the module graph and import resolver.
//!
//! A module names another module with a top-level `import a.b` / `from a.b import f` declaration
//! (the AST is `crate::ast::ImportDecl`). This module turns those declarations into a *graph*:
//! it finds each imported file on disk, parses it (with its own dialect directive — a compat
//! module may import a native one), checks the bindings every import introduces, and produces a
//! deterministic topological order of the whole graph.
//!
//! Resolution rules (deliberately small and deterministic, AX-012):
//!
//! - `a.b` resolves relative to the **importing file's directory first**, then the **root
//!   module's directory**, trying `<base>/a/b.<ext>` for each source extension and then
//!   `<base>/a/b/__init__.<ext>` (a package). First existing candidate wins.
//! - The graph must be acyclic: a module that transitively imports itself is `E0508` with the
//!   full cycle and the location of every hop.
//! - An import that no candidate satisfies is `E0507`.
//! - Every name an import binds (`import a.b` binds `a`, `import a.b as x` binds `x`,
//!   `from m import f` binds `f`) must not collide with another binding in the same module —
//!   a collision is `E0505` — and `from m import f` requires `m` to actually define `f` at the
//!   top level and marked `pub` — a missing name is `E0504`, a private one is `E0510` (AX-031).
//!
//! What this module does NOT do yet: lower the graph into one binary. That is symbol mangling
//! and visibility (AX-031) and separate compilation (AX-033); a resolved graph is reported with
//! `E0509` at the compile driver until then, so no program can silently run with half its
//! modules missing.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::ast::{ImportDecl, Program};
use crate::diag::{Diagnostic, Span};
use crate::dialect::Dialect;
use crate::{dialect, lexer, parser, source_failure, DriverError, VALID_EXTENSIONS};

/// A source file read and parsed, with its dialect contract applied.
#[derive(Debug)]
pub(crate) struct ParsedModule {
    pub source: String,
    pub program: Program,
}

/// Reads, directive-checks, lexes and parses one module — the shared front half of compilation,
/// used by the driver for the root module and by the resolver for every module it discovers.
/// `require_dialect` is the AX-029 project pin (the dialect and the manifest that pinned it);
/// every module of a project must declare the same contract.
///
/// AX-067: this entry point parses a single-module program's root (`__name__` = `"__main__"`).
/// The driver uses [`parse_module_file_as`] when the role is different — an imported module or a
/// library crate root — and the resolver always parses dependencies with their dotted module
/// name and `is_program_entry = false`.
pub(crate) fn parse_module_file(
    path: &Path,
    dialect_override: Option<Dialect>,
    require_dialect: Option<&(Dialect, PathBuf)>,
    json: bool,
) -> Result<ParsedModule, DriverError> {
    parse_module_file_as(path, dialect_override, require_dialect, json, "__main__", true)
}

/// AX-067: as [`parse_module_file`], but with the module's statically-known `__name__` and
/// whether it is the root program entry (only a `bin` root is).
pub(crate) fn parse_module_file_as(
    path: &Path,
    dialect_override: Option<Dialect>,
    require_dialect: Option<&(Dialect, PathBuf)>,
    json: bool,
    module_name: &str,
    is_program_entry: bool,
) -> Result<ParsedModule, DriverError> {
    if !crate::has_valid_archx_extension(path) {
        return Err(DriverError::new(
            crate::error_codes::Code::UnknownOption,
            format!(
                "invalid source file extension for `{}` (expected `.archx.lang`, `.archx.lg`, `.ax.lang`, or `.ax.lg`)",
                path.display()
            ),
        ));
    }

    let source = fs::read_to_string(path).map_err(|error| {
        DriverError::new(
            crate::error_codes::Code::UnreadableInput,
            format!("cannot read `{}`: {error}", path.display()),
        )
    })?;

    // The dialect is a checked, per-module decision: a module without a directive is an error, and
    // `--dialect` can only override a directive that is present.
    let declared = match dialect::parse_directive(&source) {
        Ok(Some(spec)) => spec,
        Ok(None) => {
            return Err(source_failure(
                &source,
                path,
                &dialect::missing_directive_for(&source),
                json,
            ))
        }
        Err(diagnostic) => return Err(source_failure(&source, path, &diagnostic, json)),
    };
    let spec = match dialect_override {
        Some(over) if over != declared.dialect => dialect::DialectSpec {
            dialect: over,
            version: declared.version,
            source: dialect::DialectSource::Cli,
        },
        _ => declared,
    };

    // AX-029: under `archx build` the manifest pins one dialect for the whole project; a module
    // declaring another is rejected here — naming the manifest — rather than built against a
    // contract its project did not choose.
    if let Some((required, manifest_path)) = require_dialect {
        if spec.dialect != *required {
            let diagnostic = Diagnostic::new(
                format!(
                    "E0102: module declares `dialect={}` but the project manifest `{}` pins `dialect = \"{}\"` — a project builds against one contract",
                    spec.dialect.name(),
                    manifest_path.display(),
                    required.name()
                ),
                Span::new(1, 1),
            );
            return Err(source_failure(&source, path, &diagnostic, json));
        }
    }

    let tokens = lexer::Lexer::new(&source)
        .tokenize()
        .map_err(|diagnostic| source_failure(&source, path, &diagnostic, json))?;

    let mut module_parser = parser::Parser::for_module(
        tokens,
        spec.dialect,
        module_name,
        is_program_entry,
    );
    let mut program = module_parser
        .parse_program()
        .map_err(|diagnostic| source_failure(&source, path, &diagnostic, json))?;
    program.dialect = spec;

    Ok(ParsedModule { source, program })
}

/// One module in the resolved graph.
#[derive(Debug)]
pub(crate) struct ResolvedModule {
    /// The dotted path as first written (`a.b`); used in diagnostics and deterministic ordering.
    pub dotted: String,
    /// The file the module was loaded from.
    pub path: PathBuf,
    pub source: String,
    pub program: Program,
    /// For each import declaration (same index as `program.imports`), the target module's
    /// position in `Resolution::order` — the graph driver's wiring table for cross-module
    /// calls (AX-033).
    pub import_targets: Vec<usize>,
}

/// A fully resolved import graph.
#[derive(Debug)]
pub(crate) struct Resolution {
    /// Every module in the graph, dependencies before importers, root module last.
    /// Deterministic: children are visited in dotted-name order (AX-012).
    pub order: Vec<ResolvedModule>,
}

/// Resolves the import graph of the already-parsed root module (`root_path`, `root`).
///
/// `dialect_override` (`--dialect`) and `require_dialect` (the manifest pin) apply to every
/// module the graph pulls in, exactly as they apply to the root.
pub(crate) fn resolve(
    root_path: &Path,
    root: ParsedModule,
    dialect_override: Option<Dialect>,
    require_dialect: Option<&(Dialect, PathBuf)>,
    json: bool,
    extra_roots: &[PathBuf],
) -> Result<Resolution, DriverError> {
    let mut graph = Graph {
        root_dir: root_path
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from(".")),
        extra_roots: extra_roots.to_vec(),
        dialect_override,
        require_dialect,
        json,
        by_file: BTreeMap::new(),
        nodes: Vec::new(),
        state: Vec::new(),
        edges: BTreeMap::new(),
    };
    graph.push_node(root_path.to_path_buf(), dotted_of(root_path), root);

    // Depth-first load: each visit discovers and parses the module's imports. The stack carries
    // `(node, span of the import in the parent that led to it)` so a cycle prints its full chain.
    let mut stack: Vec<(usize, Span)> = vec![(0, Span::new(1, 1))];
    graph.visit(0, &mut stack)?;

    // The graph is acyclic here (a cycle is an error at discovery time), so a post-order walk
    // from the root is the topological order: dependencies before the modules that import them.
    let order_idx = graph.topological_order();
    // Node index -> position in the topological order, so import targets survive the reorder.
    let mut position_of = vec![0usize; graph.nodes.len()];
    for (position, idx) in order_idx.iter().enumerate() {
        position_of[*idx] = position;
    }
    // Take nodes out in topo order without cloning whole programs.
    let mut nodes: Vec<Option<ResolvedModule>> = graph.nodes.into_iter().map(Some).collect();
    let mut order = Vec::with_capacity(order_idx.len());
    for idx in order_idx {
        let Some(mut node) = nodes[idx].take() else {
            continue; // unreachable in an acyclic post-order, but never panic on a driver path
        };
        node.import_targets = graph
            .edges
            .get(&idx)
            .map(|targets| targets.iter().map(|t| position_of[*t]).collect())
            .unwrap_or_default();
        order.push(node);
    }
    Ok(Resolution { order })
}

/// The display name for the root module: its file stem (`main.ax.lang` -> `main`).
/// The codegen uses the same name to qualify the module's symbols (AX-031), so the two never
/// disagree about what module a file is.
pub(crate) fn dotted_of(path: &Path) -> String {
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("<root>");
    for ext in VALID_EXTENSIONS {
        if let Some(stem) = name.strip_suffix(ext) {
            return stem.to_string();
        }
    }
    name.to_string()
}

/// AX-037–AX-041: the bundled standard library, embedded in the compiler binary.
/// Keyed by dotted module path; `std.sys` is the process-environment module (`argv`, `exit`,
/// `getenv`, `platform`), `std.fs` the file-I/O module (`read_text`, `write_text`, `exists`,
/// `list_dir`), `std.math` the floating-point math module (`sqrt`, `pow`, `sin`, `fsum`, `pi`,
/// `inf`, `nan`), `std.time` the clock/sleep module (`monotonic_ns`, `time_ns`, `sleep`,
/// `strftime`), and `std.io` the standard-stream module (`stdin`, `stdout`, `stderr`, `write`,
/// `read_line`). Adding a module here makes `import std.<name>` resolve from any project.
const BUNDLED_STDLIB: &[(&str, &str)] = &[
    ("std.sys", include_str!("../stdlib/sys.archx.lang")),
    ("std.fs", include_str!("../stdlib/fs.archx.lang")),
    ("std.math", include_str!("../stdlib/math.archx.lang")),
    ("std.time", include_str!("../stdlib/time.archx.lang")),
    ("std.io", include_str!("../stdlib/io.archx.lang")),
    ("std.collections", include_str!("../stdlib/collections.archx.lang")),
    ("std.string", include_str!("../stdlib/string.archx.lang")),
    ("std.json", include_str!("../stdlib/json.archx.lang")),
    ("std.datetime", include_str!("../stdlib/datetime.archx.lang")),
];

/// The Python-style bare names the bundled modules also answer to: `from math import sqrt` is the
/// same module as `from std.math import sqrt`. Bare names exist so code written against Python's
/// module names ports unchanged; a real on-disk `math.archx.lang` still shadows the bundled copy
/// because the bundled fallback runs last in `find_module_file`.
///
/// Returns the *canonical* dotted name (`math` -> `std.math`), which becomes the module's
/// identity: the compiler emits the bundled module exactly once under that name no matter which
/// spelling imported it, so the `std.<name>`-gated runtime emission and the symbol mangling never
/// depend on the import spelling.
pub(crate) fn bundled_stdlib_canonical(path: &[String]) -> Option<&'static str> {
    let dotted = path.join(".");
    for (name, _) in BUNDLED_STDLIB {
        if *name == dotted {
            return Some(name);
        }
    }
    // Bare alias: `math` for `std.math`, `time` for `std.time`, etc. Only a single-segment path
    // aliases — `a.math` is a user's own package member, never the stdlib.
    if path.len() == 1 {
        for (name, _) in BUNDLED_STDLIB {
            if let Some(short) = name.strip_prefix("std.") {
                if short == dotted {
                    return Some(name);
                }
            }
        }
    }
    None
}

/// Materialises a bundled stdlib module to the compiler's cache directory and returns its path,
/// so the rest of the (file-path-keyed) resolver can load it like any on-disk module. Returns
/// `None` when `path` names no bundled module (neither `std.<name>` nor its bare alias `<name>`).
/// The write happens once per compiler version; a cached copy with the right bytes is reused.
///
/// The file is materialised under the *canonical* name (`std/math.archx.lang`) even when the
/// import wrote the bare alias (`from math import sqrt`), so both spellings share one on-disk
/// identity — and therefore one node in the graph, one object in the cache, one set of symbols.
fn bundled_stdlib_file(path: &[String]) -> Option<PathBuf> {
    let canonical = bundled_stdlib_canonical(path)?;
    let source = BUNDLED_STDLIB
        .iter()
        .find(|(name, _)| *name == canonical)
        .map(|(_, src)| *src)?;
    let dir = std::env::temp_dir()
        .join("archx-stdlib")
        .join(env!("CARGO_PKG_VERSION"));
    if std::fs::create_dir_all(&dir).is_err() {
        return None;
    }
    let file = dir.join(format!("{}.archx.lang", canonical.replace('.', "/")));
    if let Some(parent) = file.parent() {
        if std::fs::create_dir_all(parent).is_err() {
            return None;
        }
    }
    // Rewrite only when the bytes differ, so a warm cache keeps a stable path and mtime.
    // The rewrite is atomic (per-process temp file + rename): an in-place truncate/write
    // lets a concurrent compiler process read a half-written module (empty first line ->
    // a bogus E0100), which is exactly how parallel test runs flaked on macOS.
    let current = std::fs::read(&file).unwrap_or_default();
    if current != source.as_bytes() {
        let tmp = file.with_extension(format!("tmp{}", std::process::id()));
        if std::fs::write(&tmp, source).is_err() {
            return None;
        }
        if std::fs::rename(&tmp, &file).is_err() {
            // Windows cannot rename over an existing destination; another process may
            // also have landed the same bytes. Accept the file if it is correct now,
            // otherwise fall back to a direct write.
            let _ = std::fs::remove_file(&tmp);
            let now = std::fs::read(&file).unwrap_or_default();
            if now != source.as_bytes() && std::fs::write(&file, source).is_err() {
                return None;
            }
        }
    }
    Some(file)
}

struct Graph<'a> {
    root_dir: PathBuf,
    /// AX-043: vendored package roots from `archx.lock` (`vendor/<pkg>/<ver>` and its `src/`),
    /// appended after the importer and root directories so project sources shadow vendored ones.
    extra_roots: Vec<PathBuf>,
    dialect_override: Option<Dialect>,
    require_dialect: Option<&'a (Dialect, PathBuf)>,
    json: bool,
    /// Loaded file path -> node index (a module is loaded once, however many times it is imported).
    by_file: BTreeMap<PathBuf, usize>,
    nodes: Vec<ResolvedModule>,
    /// Per node: 0 = unvisited, 1 = on the DFS stack, 2 = fully explored.
    state: Vec<u8>,
    /// Node index -> per-import-declaration target node index, filled in by `visit`.
    edges: BTreeMap<usize, Vec<usize>>,
}

impl Graph<'_> {
    fn push_node(&mut self, path: PathBuf, dotted: String, module: ParsedModule) -> usize {
        let idx = self.nodes.len();
        self.by_file.insert(path.clone(), idx);
        self.nodes.push(ResolvedModule {
            dotted,
            path,
            source: module.source,
            program: module.program,
            // Filled in once the topological order is known (targets are stored as positions).
            import_targets: Vec::new(),
        });
        self.state.push(0);
        idx
    }

    /// Visits one node: resolves every import it declares, checks the bindings those imports
    /// introduce, and recurses. `stack` holds the live `(node, import-span)` chain for cycles.
    fn visit(&mut self, idx: usize, stack: &mut Vec<(usize, Span)>) -> Result<(), DriverError> {
        self.state[idx] = 1;
        // Clone the import list so the walk can mutate `self` while iterating.
        let imports: Vec<ImportDecl> = self.nodes[idx].program.imports.clone();
        for (decl_index, decl) in imports.iter().enumerate() {
            let Some((file, bundled_name)) = self.find_module_file(idx, &decl.path) else {
                let node = &self.nodes[idx];
                return Err(source_failure(
                    &node.source,
                    &node.path,
                    &Diagnostic::new(
                        format!(
                            "E0507: module `{}` not found (looked for `{}` next to `{}`, in the project root `{}`, and in vendored package roots; the bundled standard library provides `math`, `fs`, `sys`, `time`, `io`, `collections`, `string`, `json`, and `datetime` — also spelled `std.math`, `std.fs`, `std.sys`, `std.time`, `std.io`, `std.collections`, `std.string`, `std.json`, `std.datetime`)",
                            decl.path.join("."),
                            decl.path.join("/"),
                            node.path
                                .parent()
                                .map(|p| p.display().to_string())
                                .unwrap_or_else(|| ".".to_string()),
                            self.root_dir.display()
                        ),
                        decl.span,
                    ),
                    self.json,
                ));
            };

            // Cycle: the target file is already on the live stack. The chain is the stack slice
            // from the target's frame to the top, plus this closing import.
            if let Some(cycle_start) = stack
                .iter()
                .position(|(n, _)| self.nodes[*n].path == file)
            {
                let start_node = stack[cycle_start].0;
                let mut chain: Vec<String> = Vec::new();
                for k in cycle_start..stack.len() {
                    chain.push(format!("`{}`", self.nodes[stack[k].0].dotted));
                }
                chain.push(format!("`{}`", self.nodes[start_node].dotted));
                // Hops: frame k+1's span is the import in frame k's module that led onward.
                let mut hops: Vec<String> = Vec::new();
                for k in cycle_start..stack.len() - 1 {
                    let (from, _) = stack[k];
                    let (to, span) = stack[k + 1];
                    hops.push(format!(
                        "`{}` imports `{}` at {}:{}:{}",
                        self.nodes[from].dotted,
                        self.nodes[to].dotted,
                        self.nodes[from].path.display(),
                        span.line,
                        span.col
                    ));
                }
                hops.push(format!(
                    "`{}` imports `{}` at {}:{}:{}",
                    self.nodes[idx].dotted,
                    self.nodes[start_node].dotted,
                    self.nodes[idx].path.display(),
                    decl.span.line,
                    decl.span.col
                ));
                let node = &self.nodes[idx];
                return Err(source_failure(
                    &node.source,
                    &node.path,
                    &Diagnostic::new(
                        format!(
                            "E0508: import cycle: {} — a module cannot import itself, even transitively ({})",
                            chain.join(" -> "),
                            hops.join("; ")
                        ),
                        decl.span,
                    ),
                    self.json,
                ));
            }

            // Load the target once, then check this import's bindings against it.
            let target_idx = match self.by_file.get(&file) {
                Some(target) => *target,
                None => {
                    // A bundled-stdlib import names its module canonically (`std.math`) even when
                    // written with the bare alias (`math`), so the module's symbols, its object
                    // cache key, and the `std.<name>`-gated runtime emission never depend on the
                    // import spelling.
                    let dotted = match bundled_name {
                        Some(canonical) => canonical.to_string(),
                        None => decl.path.join("."),
                    };
                    // AX-067: an imported module's `__name__` is its canonical dotted module name
                    // (not `"__main__"`), and its `if __name__ == "__main__":` guard is false.
                    let parsed = parse_module_file_as(
                        &file,
                        self.dialect_override,
                        self.require_dialect,
                        self.json,
                        &dotted,
                        false,
                    )?;
                    self.push_node(file.clone(), dotted, parsed)
                }
            };
            self.check_bindings(idx, target_idx, decl, decl_index)?;
            self.edges.entry(idx).or_default().push(target_idx);

            if self.state[target_idx] == 0 {
                stack.push((target_idx, decl.span));
                self.visit(target_idx, stack)?;
                stack.pop();
            }
        }
        self.state[idx] = 2;
        Ok(())
    }

    /// The file for dotted path `a.b`, importer directory first, then the root directory;
    /// `<base>/a/b.<ext>` before `<base>/a/b/__init__.<ext>`. First existing candidate wins.
    ///
    /// AX-037: a `std.*` path that no on-disk candidate satisfies falls back to the compiler's
    /// bundled standard library (embedded via `include_str!`, materialised to a cache directory).
    /// A real `std/` next to the importer or in the project root therefore *shadows* the bundled
    /// module — the search order is unchanged, the bundled copy is only the last resort.
    ///
    /// Returns the file plus the canonical dotted name when the bundled fallback answered (e.g.
    /// `Some("std.math")` for both `std.math` and the bare alias `math`), so the caller can name
    /// the module canonically; `None` for the name means an ordinary on-disk module.
    fn find_module_file(&self, importer: usize, path: &[String]) -> Option<(PathBuf, Option<&'static str>)> {
        let rel: PathBuf = path.iter().map(|s| s.as_str()).collect();
        let importer_dir = self.nodes[importer]
            .path
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."));
        let mut bases: Vec<PathBuf> = vec![importer_dir];
        if !bases.contains(&self.root_dir) {
            bases.push(self.root_dir.clone());
        }
        for extra in &self.extra_roots {
            if !bases.contains(extra) {
                bases.push(extra.clone());
            }
        }
        for base in &bases {
            let dir = base.join(&rel);
            for ext in VALID_EXTENSIONS {
                // The module names are dot-free identifiers, so `with_extension` only ever
                // appends: `a/b` + `.archx.lang` -> `a/b.archx.lang`.
                let candidate = dir.with_extension(ext.trim_start_matches('.'));
                if candidate.is_file() {
                    return Some((candidate, None));
                }
            }
            for ext in VALID_EXTENSIONS {
                let candidate = dir.join(format!("__init__{ext}"));
                if candidate.is_file() {
                    return Some((candidate, None));
                }
            }
        }
        bundled_stdlib_file(path).map(|file| {
            (
                file,
                Some(bundled_stdlib_canonical(path).expect("bundled file implies canonical name")),
            )
        })
    }

    /// The names one import introduces into the importing module, and their consistency: a
    /// `from m import f` name must exist at `m`'s top level (`E0504`), and no binding may
    /// collide with a top-level definition or an earlier import in the same module (`E0505`).
    /// `decl_index` is the declaration's position in the module's import list, so "earlier"
    /// imports are exactly `imports[..decl_index]`.
    fn check_bindings(
        &self,
        importer: usize,
        target: usize,
        decl: &ImportDecl,
        decl_index: usize,
    ) -> Result<(), DriverError> {
        // The names this declaration binds.
        let bound: Vec<(String, Span)> = bindings_of(decl);

        // `from m import f`: `f` must be a *pub* top-level definition of `m`. A private
        // definition answers E0510 (it exists — the exporter just did not publish it), a name
        // that does not exist at all answers E0504.
        if let Some(names) = &decl.names {
            let exports = self.nodes[target].exports();
            for import_name in names {
                if exports.contains(&import_name.name.as_str()) {
                    continue;
                }
                let node = &self.nodes[importer];
                if let Some(def_span) = self.nodes[target].definition_span(&import_name.name) {
                    return Err(source_failure(
                        &node.source,
                        &node.path,
                        &Diagnostic::new(
                            format!(
                                "E0510: module `{}` defines `{}` but does not export it — add `pub` to the definition at {}:{}:{}",
                                self.nodes[target].dotted,
                                import_name.name,
                                self.nodes[target].path.display(),
                                def_span.line,
                                def_span.col
                            ),
                            import_name.span,
                        ),
                        self.json,
                    ));
                }
                return Err(source_failure(
                    &node.source,
                    &node.path,
                    &Diagnostic::new(
                        format!(
                            "E0504: module `{}` has no top-level definition `{}` to import",
                            self.nodes[target].dotted, import_name.name
                        ),
                        import_name.span,
                    ),
                    self.json,
                ));
            }
        }

        // Collisions: against the module's own top-level definitions, then against the names
        // earlier imports bound. The diagnostic sits on the second binding and names the first.
        let module = &self.nodes[importer];
        let mut taken: BTreeMap<String, String> = BTreeMap::new();
        for f in &module.program.funcs {
            taken.insert(
                f.name.clone(),
                format!("defined as a function at {}:{}", f.span.line, f.span.col),
            );
        }
        for s in &module.program.structs {
            taken.insert(
                s.name.clone(),
                format!("defined as a struct at {}:{}", s.span.line, s.span.col),
            );
        }
        for e in &module.program.enums {
            taken.insert(
                e.name.clone(),
                format!("defined as an enum at {}:{}", e.span.line, e.span.col),
            );
        }
        for c in &module.program.consts {
            taken.insert(
                c.name.clone(),
                format!("defined as a constant at {}:{}", c.span.line, c.span.col),
            );
        }
        for other in module.program.imports[..decl_index].iter() {
            for (name, span) in bindings_of(other) {
                taken
                    .entry(name)
                    .or_insert_with(|| format!("imported at {}:{}", span.line, span.col));
            }
        }

        for (name, span) in bound {
            if let Some(first) = taken.get(&name) {
                let node = &self.nodes[importer];
                return Err(source_failure(
                    &node.source,
                    &node.path,
                    &Diagnostic::new(
                        format!("E0505: `{name}` is bound twice — first {first}, then imported here"),
                        span,
                    ),
                    self.json,
                ));
            }
        }
        Ok(())
    }

    /// Post-order DFS from the root (node 0), children in dotted-name order: dependencies before
    /// importers, deterministic across filesystems (AX-012). Requires an acyclic graph.
    fn topological_order(&self) -> Vec<usize> {
        let mut order: Vec<usize> = Vec::with_capacity(self.nodes.len());
        let mut done = vec![false; self.nodes.len()];
        // Iterative post-order so deep graphs cannot overflow the call stack.
        let mut stack: Vec<(usize, bool)> = vec![(0, false)];
        while let Some((idx, expanded)) = stack.pop() {
            if expanded {
                order.push(idx);
                continue;
            }
            if done[idx] {
                continue;
            }
            done[idx] = true;
            stack.push((idx, true));
            let mut children: Vec<usize> = self.nodes[idx]
                .program
                .imports
                .iter()
                .filter_map(|decl| {
                    self.find_module_file(idx, &decl.path)
                        .and_then(|(file, _)| self.by_file.get(&file).copied())
                })
                .collect();
            children.sort_by(|a, b| self.nodes[*a].dotted.cmp(&self.nodes[*b].dotted));
            children.dedup();
            // Pushed in reverse so the smallest dotted name pops first.
            for child in children.into_iter().rev() {
                if !done[child] {
                    stack.push((child, false));
                }
            }
        }
        order
    }
}

/// The names one import declaration binds (shared by the collision check).
fn bindings_of(decl: &ImportDecl) -> Vec<(String, Span)> {
    match (&decl.alias, &decl.names) {
        (Some(alias), None) => vec![(alias.clone(), decl.span)],
        (None, None) => vec![(decl.path[0].clone(), decl.span)],
        (None, Some(names)) => names
            .iter()
            .map(|n| (n.alias.clone().unwrap_or_else(|| n.name.clone()), n.span))
            .collect(),
        (Some(_), Some(_)) => Vec::new(),
    }
}

impl ResolvedModule {
    /// The names this module exports: top-level definitions declared `pub` (AX-031).
    /// Private-by-default is the language rule — a module's interface is exactly the names it
    /// opted in, so an importer can never couple itself to an implementation detail by accident.
    fn exports(&self) -> Vec<&str> {
        let mut out: Vec<&str> = Vec::new();
        for f in &self.program.funcs {
            if f.is_pub {
                out.push(f.name.as_str());
            }
        }
        for s in &self.program.structs {
            if s.is_pub {
                out.push(s.name.as_str());
            }
        }
        for e in &self.program.enums {
            if e.is_pub {
                out.push(e.name.as_str());
            }
        }
        for c in &self.program.consts {
            if c.is_pub {
                out.push(c.name.as_str());
            }
        }
        out
    }

    /// Every top-level definition, exported or not — used to tell `from m import f` apart:
    /// a name that does not exist at all is E0504, one that exists but is not `pub` is E0510
    /// (with the definition's own span, so the diagnostic can point at the missing modifier).
    fn definition_span(&self, name: &str) -> Option<Span> {
        for f in &self.program.funcs {
            if f.name == name {
                return Some(f.span);
            }
        }
        for s in &self.program.structs {
            if s.name == name {
                return Some(s.span);
            }
        }
        for e in &self.program.enums {
            if e.name == name {
                return Some(e.span);
            }
        }
        for c in &self.program.consts {
            if c.name == name {
                return Some(c.span);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Writes a tiny project into a fresh temp directory and returns its root path.
    /// Every file gets the compat directive so parsing cannot fail on dialect grounds.
    fn write_project(tag: &str, files: &[(&str, &str)]) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "archx_resolve_test_{}_{}",
            std::process::id(),
            tag
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        for (name, body) in files {
            let path = dir.join(name);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).unwrap();
            }
            fs::write(path, body).unwrap();
        }
        dir
    }

    fn resolve_root(dir: &Path, entry: &str) -> Result<Resolution, DriverError> {
        let root_path = dir.join(entry);
        let parsed = parse_module_file(&root_path, None, None, false).unwrap();
        resolve(&root_path, parsed, None, None, false, &[])
    }

    #[test]
    fn topological_order_is_deterministic_and_dependencies_first() {
        let dir = write_project(
            "topo",
            &[
                ("main.ax.lang", "# archx: dialect=compat, version=1\nimport util\nimport lib\nprint('ok')\n"),
                ("util.ax.lang", "# archx: dialect=compat, version=1\nimport lib\nprint('util')\n"),
                ("lib.ax.lang", "# archx: dialect=compat, version=1\nprint('lib')\n"),
            ],
        );
        let resolution = resolve_root(&dir, "main.ax.lang").unwrap();
        let names: Vec<&str> = resolution.order.iter().map(|m| m.dotted.as_str()).collect();
        assert_eq!(names, vec!["lib", "util", "main"]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn import_cycle_reports_the_full_chain() {
        let dir = write_project(
            "cycle",
            &[
                ("a.ax.lang", "# archx: dialect=compat, version=1\nimport b\nprint('a')\n"),
                ("b.ax.lang", "# archx: dialect=compat, version=1\nimport a\nprint('b')\n"),
            ],
        );
        let err = resolve_root(&dir, "a.ax.lang").unwrap_err();
        let text = format!("{err}");
        assert!(text.contains("E0508"), "{text}");
        assert!(text.contains("`a`"), "{text}");
        assert!(text.contains("`b`"), "{text}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_module_is_e0507() {
        let dir = write_project(
            "missing",
            &[("main.ax.lang", "# archx: dialect=compat, version=1\nimport absent\nprint('x')\n")],
        );
        let err = resolve_root(&dir, "main.ax.lang").unwrap_err();
        assert!(format!("{err}").contains("E0507"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn duplicate_import_binding_is_e0505() {
        let dir = write_project(
            "dup",
            &[
                (
                    "main.ax.lang",
                    "# archx: dialect=compat, version=1\nimport one\nimport two\nfrom two import one\nprint('x')\n",
                ),
                ("one.ax.lang", "# archx: dialect=compat, version=1\nprint('1')\n"),
                ("two.ax.lang", "# archx: dialect=compat, version=1\npub one: int = 1\n"),
            ],
        );
        let err = resolve_root(&dir, "main.ax.lang").unwrap_err();
        assert!(format!("{err}").contains("E0505"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn from_import_of_unknown_member_is_e0504() {
        let dir = write_project(
            "unknown_member",
            &[
                (
                    "main.ax.lang",
                    "# archx: dialect=compat, version=1\nfrom util import missing\nprint('x')\n",
                ),
                ("util.ax.lang", "# archx: dialect=compat, version=1\ndef present():\n    print('p')\n"),
            ],
        );
        let err = resolve_root(&dir, "main.ax.lang").unwrap_err();
        assert!(format!("{err}").contains("E0504"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn packages_resolve_through_init_and_aliases_bind() {
        let dir = write_project(
            "pkg",
            &[
                (
                    "main.ax.lang",
                    "# archx: dialect=compat, version=1\nimport pkg as p\nfrom pkg import answer\nprint('x')\n",
                ),
                ("pkg/__init__.ax.lang", "# archx: dialect=compat, version=1\npub answer: int = 42\n"),
            ],
        );
        let resolution = resolve_root(&dir, "main.ax.lang").unwrap();
        let names: Vec<&str> = resolution.order.iter().map(|m| m.dotted.as_str()).collect();
        assert_eq!(names, vec!["pkg", "main"]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn from_import_of_private_member_is_e0510_with_the_fix() {
        let dir = write_project(
            "private_member",
            &[
                (
                    "main.ax.lang",
                    "# archx: dialect=compat, version=1\nfrom util import hidden\nprint('x')\n",
                ),
                ("util.ax.lang", "# archx: dialect=compat, version=1\ndef hidden():\n    print('h')\n"),
            ],
        );
        let err = resolve_root(&dir, "main.ax.lang").unwrap_err();
        let text = format!("{err}");
        assert!(text.contains("E0510"), "{text}");
        assert!(text.contains("`hidden`"), "{text}");
        assert!(text.contains("pub"), "{text}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn private_structs_enums_and_consts_are_not_exported_either() {
        let dir = write_project(
            "private_types",
            &[
                (
                    "main.ax.lang",
                    "# archx: dialect=compat, version=1\nfrom util import Point\nprint('x')\n",
                ),
                (
                    "util.ax.lang",
                    "# archx: dialect=compat, version=1\nclass Point:\n    x: int\n",
                ),
            ],
        );
        let err = resolve_root(&dir, "main.ax.lang").unwrap_err();
        assert!(format!("{err}").contains("E0510"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn pub_definitions_are_importable() {
        let dir = write_project(
            "pub_defs",
            &[
                (
                    "main.ax.lang",
                    "# archx: dialect=compat, version=1\nfrom util import answer, Point, Color\nprint('x')\n",
                ),
                (
                    "util.ax.lang",
                    concat!(
                        "# archx: dialect=compat, version=1\n",
                        "pub answer: int = 42\n",
                        "pub class Point:\n    x: int\n",
                        "pub enum Color:\n    Red\n",
                    ),
                ),
            ],
        );
        let resolution = resolve_root(&dir, "main.ax.lang").unwrap();
        let names: Vec<&str> = resolution.order.iter().map(|m| m.dotted.as_str()).collect();
        assert_eq!(names, vec!["util", "main"]);
        let _ = fs::remove_dir_all(&dir);
    }
}
