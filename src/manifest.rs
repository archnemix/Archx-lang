//! AX-029: the `archx.toml` project manifest.
//!
//! `archx build` compiles a *project* — a directory with an `archx.toml` at its root — rather than
//! one file handed to the driver. The manifest declares the package identity, the dialect every
//! module builds against, the optimisation level, the source targets, and per-profile overrides:
//!
//! ```toml
//! [package]
//! name = "hello"                        # required; names the binary of a single-target project
//! version = "0.1.0"                     # optional, recorded (default "0.0.0")
//! dialect = "compat"                    # optional; every target must declare this dialect
//! opt = 2                               # optional; 0, 1, 2, 3 or "s" (default 2)
//! targets = ["src/main.archx.lang"]     # optional; default: discover `src/`, then the root
//! libs = ["m"]                          # optional; extra link libraries (`-l<name>`, AX-044)
//! lib_dirs = ["lib"]                    # optional; linker search dirs (`-L<dir>`, AX-045)
//!
//! [profile.release]
//! opt = 3                               # `archx build --profile release` uses this
//!
//! [dependencies]                        # recognised, but fetching lands with the package-manager
//!                                       # work order; a non-empty table is E0208 for now
//! ```
//!
//! The compiler has no crate dependencies by design, and the manifest grammar is small and stable,
//! so this is a hand-rolled parser for exactly that subset of TOML: bare keys, basic and literal
//! strings, integers, booleans, single-line arrays, and one level of dotted table header. Anything
//! outside the subset is an E0205 diagnostic with a span, never a silent misread; a key the schema
//! does not define is E0206, never silently ignored.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Component, Path, PathBuf};

use crate::diag::{Diagnostic, Span};
use crate::dialect::Dialect;

/// The file `archx build` looks for at a project root.
pub const FILE_NAME: &str = "archx.toml";

/// A `[profile.<name>]` table: per-build overrides selected with `--profile`.
#[derive(Debug, Clone, Default)]
pub struct Profile {
    /// Clang flag form (`-O2`); overrides `[package] opt` when the profile is selected.
    pub opt_level: Option<String>,
}

/// A manifest that parsed, validated, and resolved its target list.
#[derive(Debug)]
pub struct Manifest {
    pub name: String,
    pub version: String,
    /// The dialect every target module must declare, when the project pins one.
    pub dialect: Option<Dialect>,
    /// `[package] opt` as a clang flag, when set.
    pub opt_level: Option<String>,
    /// AX-044: `[package] libs`, extra libraries passed to the linker as `-l<name>`.
    pub link_libs: Vec<String>,
    /// AX-045: `[package] lib_dirs`, extra linker search directories passed as `-L<dir>`.
    pub lib_dirs: Vec<String>,
    /// `[profile.<name>]` tables, by name.
    pub profiles: BTreeMap<String, Profile>,
    /// `[dependencies]` entries: package name -> semver requirement string.
    pub dependencies: BTreeMap<String, String>,
    /// `[package] targets` was given explicitly (as opposed to auto-discovered).
    pub targets_explicit: bool,
    /// Every source the build compiles, in build order, joined to the project root.
    pub targets: Vec<PathBuf>,
}

/// One `key = value` line, after the subset parse.
#[derive(Debug)]
struct Entry {
    /// The enclosing table's path (`["package"]`, `["profile", "dev"]`); empty at the top level.
    table: Vec<String>,
    key: String,
    value: Value,
    /// Where the value starts, so the caret lands on the offending token rather than the line.
    span: Span,
}

/// The manifest value types: strings, integers, booleans, and single-line arrays of those.
#[derive(Debug, Clone, PartialEq)]
enum Value {
    Str(String),
    Int(i64),
    Bool(bool),
    Array(Vec<Value>),
}

impl Value {
    /// How a diagnostic describes this value's type ("found a string").
    fn kind(&self) -> &'static str {
        match self {
            Value::Str(_) => "a string",
            Value::Int(_) => "an integer",
            Value::Bool(_) => "a boolean",
            Value::Array(_) => "an array",
        }
    }
}

/// A syntax problem in the manifest's TOML subset.
fn malformed(line: usize, col: usize, message: impl Into<String>) -> Diagnostic {
    Diagnostic::new(format!("E0205: {}", message.into()), Span::new(line, col))
}

/// Parses, validates, and resolves the manifest in `source`; `root` is the directory the manifest
/// sits in, which target paths are relative to. Errors carry a span into `source`.
pub fn load(source: &str, root: &Path) -> Result<Manifest, Diagnostic> {
    let raw = validate(parse_entries(source)?)?;
    let (name, _) = match raw.name {
        Some(it) => it,
        None => {
            return Err(Diagnostic::new(
                "E0207: the manifest must set `name` in `[package]` (it names the project and its binary)",
                Span::new(1, 1),
            ))
        }
    };
    let (targets, targets_explicit) = match raw.targets {
        Some((list, span)) => (resolve_explicit(&list, span, root)?, true),
        None => (discover(root), false),
    };
    Ok(Manifest {
        name,
        version: raw.version.unwrap_or_else(|| "0.0.0".to_string()),
        dialect: raw.dialect.map(|(dialect, _)| dialect),
        opt_level: raw.opt_level,
        link_libs: raw.link_libs.unwrap_or_default(),
        lib_dirs: raw.lib_dirs.unwrap_or_default(),
        profiles: raw.profiles,
        dependencies: raw.dependencies,
        targets_explicit,
        targets,
    })
}

/// Removes a `#` comment, honouring quotes so a `#` inside a string is not one.
fn strip_comment(line: &str) -> &str {
    let bytes = line.as_bytes();
    let mut in_basic = false;
    let mut in_literal = false;
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            // An escape hides its next byte, so a `\"` never closes the string here.
            b'\\' if in_basic => {
                i += 2;
                continue;
            }
            b'"' if !in_literal => in_basic = !in_basic,
            b'\'' if !in_basic => in_literal = !in_literal,
            b'#' if !in_basic && !in_literal => return &line[..i],
            _ => {}
        }
        i += 1;
    }
    line
}

/// Bare keys and table segments: letters, digits, `_`, `-` (the TOML bare-key alphabet).
fn is_bare_key(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// Bytes of leading whitespace in `text`.
fn skip_ws(text: &str) -> usize {
    text.len() - text.trim_start().len()
}

/// The subset parser: one pass over the lines, producing `key = value` entries with their tables.
fn parse_entries(source: &str) -> Result<Vec<Entry>, Diagnostic> {
    let mut entries = Vec::new();
    let mut table: Vec<String> = Vec::new();
    let mut seen_tables: Vec<Vec<String>> = Vec::new();
    let mut seen_keys: Vec<(Vec<String>, String)> = Vec::new();
    for (index, raw) in source.lines().enumerate() {
        let line_no = index + 1;
        let no_comment = strip_comment(raw);
        let lead = skip_ws(no_comment);
        let trimmed = no_comment.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(header) = trimmed.strip_prefix('[') {
            table = parse_header(header, line_no)?;
            if seen_tables.contains(&table) {
                return Err(malformed(
                    line_no,
                    lead + 1,
                    format!("table `[{}]` is defined twice", table.join(".")),
                ));
            }
            seen_tables.push(table.clone());
            continue;
        }

        // A key/value line. The key is bare (no quotes), so the first `=` is the separator.
        let Some(eq) = trimmed.find('=') else {
            return Err(malformed(
                line_no,
                lead + 1,
                "expected `key = value` or a `[table]` header",
            ));
        };
        let key = trimmed[..eq].trim();
        if !is_bare_key(key) {
            return Err(malformed(
                line_no,
                lead + 1,
                format!("invalid key `{key}` (keys use letters, digits, `_`, `-`)"),
            ));
        }
        if table.is_empty() {
            return Err(Diagnostic::new(
                format!(
                    "E0206: key `{key}` must live inside a table (`[package]`, `[profile.<name>]`, or `[dependencies]`)"
                ),
                Span::new(line_no, lead + 1),
            ));
        }
        let after_eq = &trimmed[eq + 1..];
        let value_text = after_eq.trim_start();
        let value_col = lead + eq + 1 + (after_eq.len() - value_text.len()) + 1;
        if value_text.is_empty() {
            return Err(malformed(
                line_no,
                value_col,
                format!("expected a value after `=` for key `{key}`"),
            ));
        }
        let (value, used) = parse_value(value_text, line_no, value_col)?;
        if !value_text[used..].trim().is_empty() {
            return Err(malformed(
                line_no,
                value_col + used,
                "unexpected text after the value (one value per line; arrays must fit on one line)",
            ));
        }
        if seen_keys.iter().any(|(t, k)| *t == table && *k == key) {
            return Err(malformed(
                line_no,
                lead + 1,
                format!("key `{key}` is set twice in `[{}]`", table.join(".")),
            ));
        }
        seen_keys.push((table.clone(), key.to_string()));
        entries.push(Entry {
            table: table.clone(),
            key: key.to_string(),
            value,
            span: Span::new(line_no, value_col),
        });
    }
    Ok(entries)
}

/// A `[table]` header, one level of dot allowed: `[package]`, `[profile.dev]`.
fn parse_header(after_bracket: &str, line: usize) -> Result<Vec<String>, Diagnostic> {
    let Some(inner) = after_bracket.strip_suffix(']') else {
        return Err(malformed(
            line,
            1,
            "malformed table header (expected `[name]` or `[table.name]`)",
        ));
    };
    let mut parts = Vec::new();
    for segment in inner.trim().split('.') {
        let segment = segment.trim();
        if !is_bare_key(segment) {
            return Err(malformed(
                line,
                1,
                format!("invalid table name `{segment}` (bare identifier expected)"),
            ));
        }
        parts.push(segment.to_string());
    }
    Ok(parts)
}

/// Parses one value at the start of `text`, returning it and how many bytes it occupied.
fn parse_value(text: &str, line: usize, col: usize) -> Result<(Value, usize), Diagnostic> {
    match text.as_bytes()[0] {
        b'"' => parse_basic_string(text, line, col),
        b'\'' => parse_literal_string(text, line, col),
        b'[' => parse_array(text, line, col),
        b'-' | b'0'..=b'9' => parse_integer(text, line, col),
        b't' | b'f' => parse_bool(text, line, col),
        _ => Err(malformed(
            line,
            col,
            "unsupported value (expected a string, integer, boolean, or `[array]`)",
        )),
    }
}

/// A `"…"` string with the TOML escapes (`\n`, `\t`, `\r`, `\0`, `\\`, `\"`, `\uXXXX`, `\UXXXXXXXX`).
fn parse_basic_string(text: &str, line: usize, col: usize) -> Result<(Value, usize), Diagnostic> {
    let mut out = String::new();
    let mut chars = text.chars();
    let _ = chars.next(); // the opening quote
    let mut used = 1;
    loop {
        let Some(c) = chars.next() else {
            return Err(malformed(line, col, "unterminated string (missing closing `\"`)"));
        };
        used += c.len_utf8();
        match c {
            '"' => return Ok((Value::Str(out), used)),
            '\\' => {
                let Some(esc) = chars.next() else {
                    return Err(malformed(line, col, "unterminated string escape"));
                };
                used += esc.len_utf8();
                match esc {
                    '"' => out.push('"'),
                    '\\' => out.push('\\'),
                    'n' => out.push('\n'),
                    't' => out.push('\t'),
                    'r' => out.push('\r'),
                    '0' => out.push('\0'),
                    'u' | 'U' => {
                        let digits = if esc == 'u' { 4 } else { 8 };
                        let mut code = 0u32;
                        for _ in 0..digits {
                            let Some(h) = chars.next() else {
                                return Err(malformed(line, col, "unterminated `\\u` escape"));
                            };
                            used += h.len_utf8();
                            let Some(digit) = h.to_digit(16) else {
                                return Err(malformed(
                                    line,
                                    col,
                                    format!("invalid `\\{esc}` escape (expected {digits} hex digits)"),
                                ));
                            };
                            code = code * 16 + digit;
                        }
                        let Some(c) = char::from_u32(code) else {
                            return Err(malformed(
                                line,
                                col,
                                format!("`\\u{code:04X}` is not a valid Unicode scalar value"),
                            ));
                        };
                        out.push(c);
                    }
                    other => {
                        return Err(malformed(
                            line,
                            col,
                            format!("unsupported escape `\\{other}` (supported escapes: \\n, \\t, \\r, \\0, \\\\, \\\", \\uXXXX)"),
                        ))
                    }
                }
            }
            // Any other byte is ordinary string content.
            other => out.push(other),
        }
    }
}

/// A `'…'` literal string: no escapes, so the value is exactly the bytes between the quotes.
fn parse_literal_string(text: &str, line: usize, col: usize) -> Result<(Value, usize), Diagnostic> {
    let inner = &text[1..];
    let Some(close) = inner.find('\'') else {
        return Err(malformed(line, col, "unterminated string (missing closing `\'`)"));
    };
    Ok((Value::Str(inner[..close].to_string()), close + 2))
}

/// A single-line `[a, b, c]` array (a trailing comma is allowed, as in TOML).
fn parse_array(text: &str, line: usize, col: usize) -> Result<(Value, usize), Diagnostic> {
    let mut items = Vec::new();
    let mut offset = 1;
    let mut closed = false;
    while offset < text.len() {
        let ws = text[offset..].len() - text[offset..].trim_start().len();
        offset += ws;
        let rest = &text[offset..];
        if rest.starts_with(']') {
            closed = true;
            offset += 1;
            break;
        }
        let (item, used) = parse_value(rest, line, col + offset)?;
        items.push(item);
        offset += used;
        let ws = text[offset..].len() - text[offset..].trim_start().len();
        offset += ws;
        if let Some(',') = text[offset..].chars().next() { offset += 1 }
    }
    if !closed {
        return Err(malformed(line, col, "unterminated array (missing closing `]`)"));
    }
    Ok((Value::Array(items), offset))
}

/// An integer: `-?` digits, with `_` separators allowed (TOML style). Base-prefixed forms
/// (`0x…`) are not in the subset.
fn parse_integer(text: &str, line: usize, col: usize) -> Result<(Value, usize), Diagnostic> {
    let bytes = text.as_bytes();
    let mut used = 0;
    if bytes.first() == Some(&b'-') {
        used += 1;
    }
    let digits_start = used;
    while used < bytes.len() && (bytes[used].is_ascii_digit() || bytes[used] == b'_') {
        used += 1;
    }
    if used == digits_start {
        return Err(malformed(
            line,
            col,
            "expected digits after `-` (integers look like `42`, `1_000`, `-3`)",
        ));
    }
    let digits: String = text[..used].chars().filter(|c| *c != '_').collect();
    match digits.parse::<i64>() {
        Ok(n) => Ok((Value::Int(n), used)),
        Err(_) => Err(malformed(
            line,
            col,
            format!("integer `{digits}` does not fit in 64 bits"),
        )),
    }
}

/// `true` or `false`, terminated by a non-identifier byte.
fn parse_bool(text: &str, line: usize, col: usize) -> Result<(Value, usize), Diagnostic> {
    for (word, value) in [("true", true), ("false", false)] {
        if let Some(rest) = text.strip_prefix(word) {
            let boundary = rest
                .chars()
                .next()
                .is_none_or(|c| !c.is_ascii_alphanumeric() && c != '_' && c != '-');
            if boundary {
                return Ok((Value::Bool(value), word.len()));
            }
        }
    }
    Err(malformed(
        line,
        col,
        "unsupported value (did you mean `true` or `false`?)",
    ))
}

/// The schema-validated manifest before target resolution.
#[derive(Debug)]
struct Raw {
    name: Option<(String, Span)>,
    version: Option<String>,
    dialect: Option<(Dialect, Span)>,
    opt_level: Option<String>,
    targets: Option<(Vec<String>, Span)>,
    /// AX-044: `[package] libs`, raw until `load` moves them onto `Manifest`.
    link_libs: Option<Vec<String>>,
    /// AX-045: `[package] lib_dirs`.
    lib_dirs: Option<Vec<String>>,
    profiles: BTreeMap<String, Profile>,
    dependencies: BTreeMap<String, String>,
}

/// Schema validation: every entry lands in a known table under a known key with the right type.
fn validate(entries: Vec<Entry>) -> Result<Raw, Diagnostic> {
    let mut raw = Raw {
        name: None,
        version: None,
        dialect: None,
        opt_level: None,
        targets: None,
        link_libs: None,
        lib_dirs: None,
        profiles: BTreeMap::new(),
        dependencies: BTreeMap::new(),
    };
    for entry in entries {
        // Destructured, so the `&str` view used for matching borrows a local and the payload can
        // move into the per-table validators.
        let Entry {
            table,
            key,
            value,
            span,
        } = entry;
        let path: Vec<&str> = table.iter().map(String::as_str).collect();
        match path.as_slice() {
            ["package"] => validate_package(&mut raw, key, value, span)?,
            ["dependencies"] => {
                if let Err(msg) = crate::registry::validate_package_name(&key) {
                    return Err(Diagnostic::new(
                        format!("E0207: `[dependencies]`: {msg}"),
                        span,
                    ));
                }
                let req = expect_string(&value, span, &format!("dependency `{key}`"))?;
                raw.dependencies.insert(key, req);
            }
            ["profile", name] => validate_profile(&mut raw, name, key, value, span)?,
            ["profile"] => {
                return Err(Diagnostic::new(
                    "E0206: `[profile]` needs a name — write `[profile.dev]` or `[profile.release]`",
                    span,
                ));
            }
            other => {
                return Err(Diagnostic::new(
                    format!(
                        "E0206: unknown table `[{}]` (expected `[package]`, `[profile.<name>]`, or `[dependencies]`)",
                        other.join(".")
                    ),
                    span,
                ));
            }
        }
    }
    Ok(raw)
}

/// A `[package]` entry: `name`, `version`, `dialect`, `opt`, or `targets`.
fn validate_package(raw: &mut Raw, key: String, value: Value, span: Span) -> Result<(), Diagnostic> {
    match key.as_str() {
        "name" => {
            let name = expect_string(&value, span, "`package.name`")?;
            validate_name(&name, span)?;
            raw.name = Some((name, span));
        }
        "version" => raw.version = Some(expect_string(&value, span, "`package.version`")?),
        "dialect" => {
            let text = expect_string(&value, span, "`package.dialect`")?;
            let dialect = Dialect::parse(&text).ok_or_else(|| {
                Diagnostic::new(
                    format!("E0207: `package.dialect` must be `\"compat\"` or `\"native\"`, found `{text}`"),
                    span,
                )
            })?;
            raw.dialect = Some((dialect, span));
        }
        "opt" => raw.opt_level = Some(parse_opt(&value, span)?),
        "targets" => {
            raw.targets = Some((expect_string_array(&value, span, "`package.targets`")?, span));
        }
        "libs" => {
            let libs = expect_string_array(&value, span, "`package.libs`")?;
            for lib in &libs {
                if lib.is_empty() || lib.chars().any(|c| c.is_whitespace()) {
                    return Err(Diagnostic::new(
                        format!(
                            "E0207: `package.libs` entries must be non-empty library names without whitespace, found `{lib}`"
                        ),
                        span,
                    ));
                }
            }
            raw.link_libs = Some(libs);
        }
        "lib_dirs" => {
            let dirs = expect_string_array(&value, span, "`package.lib_dirs`")?;
            for dir in &dirs {
                if dir.is_empty() {
                    return Err(Diagnostic::new(
                        "E0207: `package.lib_dirs` entries must be non-empty directory paths",
                        span,
                    ));
                }
            }
            raw.lib_dirs = Some(dirs);
        }
        other => {
            return Err(Diagnostic::new(
                format!(
                    "E0206: unknown key `{other}` in `[package]` (expected `name`, `version`, `dialect`, `opt`, `targets`, `libs`, or `lib_dirs`)"
                ),
                span,
            ));
        }
    }
    Ok(())
}

/// A `[profile.<name>]` entry: `opt` only.
fn validate_profile(
    raw: &mut Raw,
    name: &str,
    key: String,
    value: Value,
    span: Span,
) -> Result<(), Diagnostic> {
    match key.as_str() {
        "opt" => {
            raw.profiles
                .entry(name.to_string())
                .or_default()
                .opt_level = Some(parse_opt(&value, span)?);
        }
        other => {
            return Err(Diagnostic::new(
                format!("E0206: unknown key `{other}` in `[profile.{name}]` (expected `opt`)"),
                span,
            ));
        }
    }
    Ok(())
}

/// A string value, or the E0207 naming what was found instead.
fn expect_string(value: &Value, span: Span, what: &str) -> Result<String, Diagnostic> {
    match value {
        Value::Str(text) => Ok(text.clone()),
        other => Err(Diagnostic::new(
            format!("E0207: {what} must be a string, found {}", other.kind()),
            span,
        )),
    }
}

/// An array of strings, or the E0207 naming what was found instead.
fn expect_string_array(value: &Value, span: Span, what: &str) -> Result<Vec<String>, Diagnostic> {
    match value {
        Value::Array(items) => {
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                match item {
                    Value::Str(text) => out.push(text.clone()),
                    other => {
                        return Err(Diagnostic::new(
                            format!(
                                "E0207: {what} must be an array of strings, but one element is {}",
                                other.kind()
                            ),
                            span,
                        ))
                    }
                }
            }
            Ok(out)
        }
        other => Err(Diagnostic::new(
            format!("E0207: {what} must be an array of strings, found {}", other.kind()),
            span,
        )),
    }
}

/// `opt` accepts the same levels as `-O`: `0`, `1`, `2`, `3`, or `"s"` (the string form lets a
/// manifest say `opt = "s"`, since TOML integers cannot).
fn parse_opt(value: &Value, span: Span) -> Result<String, Diagnostic> {
    let level = match value {
        Value::Int(n) => n.to_string(),
        Value::Str(s) => s.clone(),
        other => {
            return Err(Diagnostic::new(
                format!(
                    "E0207: `opt` must be 0, 1, 2, 3 or `\"s\"`, found {}",
                    other.kind()
                ),
                span,
            ))
        }
    };
    match level.as_str() {
        "0" => Ok("-O0".to_string()),
        "1" => Ok("-O1".to_string()),
        "2" => Ok("-O2".to_string()),
        "3" => Ok("-O3".to_string()),
        "s" => Ok("-Os".to_string()),
        _ => Err(Diagnostic::new(
            format!("E0207: `opt` must be 0, 1, 2, 3 or `\"s\"`, found `{level}`"),
            span,
        )),
    }
}

/// `package.name` becomes the binary's file name, so path separators and tricks are rejected.
fn validate_name(name: &str, span: Span) -> Result<(), Diagnostic> {
    let ok = !name.is_empty()
        && name != "."
        && name != ".."
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));
    if ok {
        Ok(())
    } else {
        Err(Diagnostic::new(
            format!(
                "E0207: `package.name` `{name}` is not a usable binary name (use letters, digits, `.`, `_`, `-`)"
            ),
            span,
        ))
    }
}

/// The manifest's explicit target list, joined to the project root and checked to exist.
fn resolve_explicit(list: &[String], span: Span, root: &Path) -> Result<Vec<PathBuf>, Diagnostic> {
    if list.is_empty() {
        return Err(Diagnostic::new(
            "E0207: `targets` is empty — list at least one source file, or remove the key to auto-discover `src/`",
            span,
        ));
    }
    let mut out: Vec<PathBuf> = Vec::with_capacity(list.len());
    for target in list {
        if target.is_empty() {
            return Err(Diagnostic::new("E0207: a `targets` entry must not be empty", span));
        }
        if !crate::has_valid_archx_extension(Path::new(target)) {
            return Err(Diagnostic::new(
                format!(
                    "E0205: target `{target}` is not an Archx source (expected one of `.archx.lang`, `.archx.lg`, `.ax.lang`, `.ax.lg`)"
                ),
                span,
            ));
        }
        let rel = Path::new(target);
        if rel.components().any(|c| matches!(c, Component::ParentDir)) {
            return Err(Diagnostic::new(
                format!("E0205: target `{target}` escapes the project root (`..` is not allowed)"),
                span,
            ));
        }
        let joined = root.join(rel);
        if out.contains(&joined) {
            return Err(Diagnostic::new(
                format!("E0205: target `{target}` is listed twice"),
                span,
            ));
        }
        if !joined.is_file() {
            return Err(Diagnostic::new(
                format!("E0003: target `{}` does not exist", joined.display()),
                span,
            ));
        }
        out.push(joined);
    }
    Ok(out)
}

/// The default target set: every Archx source under `src/` (recursive, sorted), or — when there is
/// no `src/` tree — the sources at the project root. Sorted, so build order never depends on the
/// filesystem's enumeration order (AX-012).
fn discover(root: &Path) -> Vec<PathBuf> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(read) = fs::read_dir(dir) else {
            return;
        };
        let mut entries: Vec<PathBuf> = read.filter_map(|entry| entry.ok().map(|e| e.path())).collect();
        entries.sort();
        for entry in entries {
            if entry.is_dir() {
                walk(&entry, out);
            } else if crate::has_valid_archx_extension(&entry) {
                out.push(entry);
            }
        }
    }

    let mut found = Vec::new();
    let src = root.join("src");
    if src.is_dir() {
        walk(&src, &mut found);
    }
    if found.is_empty() {
        let Ok(read) = fs::read_dir(root) else {
            return found;
        };
        let mut entries: Vec<PathBuf> = read.filter_map(|entry| entry.ok().map(|e| e.path())).collect();
        entries.sort();
        for entry in entries {
            if entry.is_file() && crate::has_valid_archx_extension(&entry) {
                found.push(entry);
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error_codes::Code;

    #[test]
    fn parses_a_full_manifest() {
        let text = "# a comment\n[package]\nname = \"demo\"\nversion = \"1.2.3\"\ndialect = \"compat\"\nopt = 2\ntargets = [\"src/main.archx.lang\", 'src/tool.ax.lang',]\n\n[profile.release]\nopt = 3\n";
        let raw = validate(parse_entries(text).unwrap()).unwrap();
        assert_eq!(raw.name.unwrap().0, "demo");
        assert_eq!(raw.version.as_deref(), Some("1.2.3"));
        assert_eq!(raw.dialect.unwrap().0, Dialect::Compat);
        assert_eq!(raw.opt_level.as_deref(), Some("-O2"));
        assert_eq!(
            raw.targets.unwrap().0,
            vec![
                "src/main.archx.lang".to_string(),
                "src/tool.ax.lang".to_string()
            ]
        );
        assert_eq!(
            raw.profiles["release"].opt_level.as_deref(),
            Some("-O3")
        );
    }

    #[test]
    fn syntax_errors_carry_a_span_and_the_manifest_code() {
        let err = parse_entries("[package]\nname = \n").unwrap_err();
        assert_eq!(err.code, Some(Code::MalformedManifest));
        assert_eq!(err.span, Span::new(2, 7));

        let err = parse_entries("[package\nname = \"x\"\n").unwrap_err();
        assert_eq!(err.code, Some(Code::MalformedManifest));

        let err = parse_entries("[package]\nname = \"x\"\nname = \"y\"\n").unwrap_err();
        assert_eq!(err.code, Some(Code::MalformedManifest));
    }

    #[test]
    fn schema_errors_distinguish_unknown_keys_from_wrong_types() {
        let err = validate(parse_entries("[package]\nname = \"x\"\nbogus = 1\n").unwrap()).unwrap_err();
        assert_eq!(err.code, Some(Code::UnknownManifestKey));

        let err = validate(parse_entries("[package]\nname = \"x\"\nversion = 3\n").unwrap()).unwrap_err();
        assert_eq!(err.code, Some(Code::ManifestTypeMismatch));

        let err = parse_entries("name = \"x\"\n").unwrap_err();
        assert_eq!(err.code, Some(Code::UnknownManifestKey));
    }

    #[test]
    fn dependencies_are_parsed_and_type_checked() {
        let raw = validate(
            parse_entries("[package]\nname = \"x\"\n[dependencies]\nfoo = \"1.0\"\nbar = \"^2.1\"\n")
                .unwrap(),
        )
        .unwrap();
        assert_eq!(raw.dependencies.get("foo").map(String::as_str), Some("1.0"));
        assert_eq!(raw.dependencies.get("bar").map(String::as_str), Some("^2.1"));

        let err =
            validate(parse_entries("[package]\nname = \"x\"\n[dependencies]\nfoo = 1\n").unwrap())
                .unwrap_err();
        assert_eq!(err.code, Some(Code::ManifestTypeMismatch));

        let err = validate(parse_entries("[package]\nname = \"x\"\n[profile]\nopt = 3\n").unwrap())
            .unwrap_err();
        assert_eq!(err.code, Some(Code::UnknownManifestKey));
    }

    #[test]
    fn package_libs_are_parsed_and_validated() {
        let raw = validate(
            parse_entries("[package]\nname = \"x\"\nlibs = [\"m\", \"helper\"]\n").unwrap(),
        )
        .unwrap();
        assert_eq!(
            raw.link_libs,
            Some(vec!["m".to_string(), "helper".to_string()])
        );

        let raw = validate(
            parse_entries("[package]\nname = \"x\"\nlib_dirs = [\"lib\", \"vendor/out\"]\n").unwrap(),
        )
        .unwrap();
        assert_eq!(
            raw.lib_dirs,
            Some(vec!["lib".to_string(), "vendor/out".to_string()])
        );
        let err =
            validate(parse_entries("[package]\nname = \"x\"\nlib_dirs = [\"\"]\n").unwrap())
                .unwrap_err();
        assert_eq!(err.code, Some(Code::ManifestTypeMismatch));
        assert!(err.message.contains("non-empty"));

        let err = validate(
            parse_entries("[package]\nname = \"x\"\nlibs = [\"bad lib\"]\n").unwrap(),
        )
        .unwrap_err();
        assert_eq!(err.code, Some(Code::ManifestTypeMismatch));
        assert!(err.message.contains("without whitespace"));

        let err =
            validate(parse_entries("[package]\nname = \"x\"\nlibs = \"m\"\n").unwrap()).unwrap_err();
        assert_eq!(err.code, Some(Code::ManifestTypeMismatch));
    }
}
