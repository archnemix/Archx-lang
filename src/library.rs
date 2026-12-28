//! AX-045: library crate types and their exported symbol map.
//!
//! `--crate-type=bin|lib|staticlib|cdylib` selects what a compilation produces:
//!
//! * `bin` (default): the executable with a C `main`, unchanged.
//! * `staticlib`: an archive of the module graph's object files (`.a`/`.lib`) linkable from C.
//! * `cdylib`: a shared library (`.so`/`.dylib`/`.dll`) linkable/loadable from C.
//! * `lib`: a `.axlib` archive carrying each module's object file, its `.axi` interface, a
//!   `manifest.json`, and the symbol map.
//!
//! Every `pub fn` of the root module whose signature is representable in the C ABI gets a
//! default-convention wrapper symbol (`archx_export_<module>_<name>`) that converts at the same
//! boundary AX-044 defines; the map written next to the library records both the C symbol and the
//! internal mangled Archx symbol, along with any `pub fn` that is Archx-only (not C-ABI safe).

use std::path::{Path, PathBuf};

use crate::ast::{Program, Type};

/// The artifact kind selected by `--crate-type`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CrateType {
    Bin,
    Lib,
    Staticlib,
    Cdylib,
}

impl CrateType {
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "bin" => Some(Self::Bin),
            "lib" => Some(Self::Lib),
            "staticlib" => Some(Self::Staticlib),
            "cdylib" => Some(Self::Cdylib),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Bin => "bin",
            Self::Lib => "lib",
            Self::Staticlib => "staticlib",
            Self::Cdylib => "cdylib",
        }
    }

    pub fn is_library(self) -> bool {
        self != Self::Bin
    }
}

/// One root-module `pub fn` as seen by the library export layer.
#[derive(Clone, Debug)]
pub struct ExportSymbol {
    /// The Archx source name (`add`).
    pub name: String,
    /// The exported C symbol (`archx_export_mathlib_add`), when the signature crosses the C ABI.
    pub c_symbol: Option<String>,
    /// The internal Archx symbol (`@archx_fn_...`), always present.
    pub archx_symbol: String,
    /// Whether a C-ABI wrapper was generated for this function.
    pub c_abi: bool,
    /// Why no C wrapper exists (only when `c_abi` is false).
    pub reason: Option<String>,
    pub params: Vec<Type>,
    pub ret: Option<Type>,
}

/// A deterministic C-identifier spelling for a module or function name. Non-identifier bytes
/// become `_`; a leading digit gets a `_` prefix.
pub fn sanitize_ident(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 1);
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            out.push(ch);
        } else {
            out.push('_');
        }
    }
    if out.is_empty() {
        out.push('_');
    }
    if out.as_bytes()[0].is_ascii_digit() {
        out.insert(0, '_');
    }
    out
}

/// Stable archive-member identifier for a dotted module name (`pkg.util` -> `pkg_util`).
pub fn member_ident(module: &str) -> String {
    sanitize_ident(&module.replace('.', "_"))
}

/// The default file name (relative to the working directory) of a crate type for a source stem
/// on the selected target (AX-046: a cross-compiled Windows binary gets `.exe` even on Linux).
pub fn default_artifact_name(
    stem: &str,
    crate_type: CrateType,
    target: crate::target::Target,
) -> String {
    match crate_type {
        CrateType::Bin => {
            if target.is_windows() {
                format!("{stem}.exe")
            } else {
                stem.to_string()
            }
        }
        CrateType::Lib => format!("lib{stem}.axlib"),
        CrateType::Staticlib => {
            if target.is_windows() {
                format!("{stem}.lib")
            } else {
                format!("lib{stem}.a")
            }
        }
        CrateType::Cdylib => {
            if target.is_windows() {
                format!("{stem}.dll")
            } else if target.is_macos() {
                format!("lib{stem}.dylib")
            } else {
                format!("lib{stem}.so")
            }
        }
    }
}

/// `<stem>.symbols.json` next to the library artifact (`libfoo.a` -> `libfoo.symbols.json`).
pub fn symbol_map_path(output: &Path) -> PathBuf {
    let stem = output
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "out".to_string());
    let mut path = output.to_path_buf();
    path.set_file_name(format!("{stem}.symbols.json"));
    path
}

/// Renders the deterministic exported-symbol map written next to every library artifact.
pub fn render_symbol_map(
    crate_type: CrateType,
    module: &str,
    exports: &[ExportSymbol],
) -> String {
    let mut out = String::new();
    out.push_str("{\n");
    out.push_str(&format!("  \"module\": \"{}\",\n", crate::json_escape(module)));
    out.push_str(&format!(
        "  \"crate_type\": \"{}\",\n",
        crate_type.name()
    ));
    out.push_str("  \"exports\": [");
    if !exports.is_empty() {
        out.push('\n');
    }
    for (i, e) in exports.iter().enumerate() {
        let mut fields: Vec<String> = Vec::new();
        fields.push(format!("\"name\": \"{}\"", crate::json_escape(&e.name)));
        fields.push(format!(
            "\"abi\": \"{}\"",
            if e.c_abi { "C" } else { "archx" }
        ));
        fields.push(match &e.c_symbol {
            Some(sym) => format!("\"c_symbol\": \"{}\"", crate::json_escape(sym)),
            None => "\"c_symbol\": null".to_string(),
        });
        fields.push(format!(
            "\"archx_symbol\": \"{}\"",
            crate::json_escape(&e.archx_symbol)
        ));
        let params: Vec<String> = e
            .params
            .iter()
            .map(|t| format!("\"{}\"", crate::json_escape(&t.name())))
            .collect();
        fields.push(format!("\"params\": [{}]", params.join(", ")));
        fields.push(match &e.ret {
            Some(ty) => format!("\"returns\": \"{}\"", crate::json_escape(&ty.name())),
            None => "\"returns\": null".to_string(),
        });
        if let Some(reason) = &e.reason {
            fields.push(format!("\"reason\": \"{}\"", crate::json_escape(reason)));
        }
        out.push_str("    {\n");
        for (j, field) in fields.iter().enumerate() {
            out.push_str("      ");
            out.push_str(field);
            if j + 1 < fields.len() {
                out.push(',');
            }
            out.push('\n');
        }
        out.push_str("    }");
        if i + 1 < exports.len() {
            out.push(',');
        }
        out.push('\n');
    }
    if !exports.is_empty() {
        out.push_str("  ");
    }
    out.push_str("]\n}\n");
    out
}

/// `(name, object, interface)` entries for the `.axlib` manifest.
pub fn render_axlib_manifest(module: &str, modules: &[(String, String)]) -> String {
    let mut out = String::new();
    out.push_str("{\n");
    out.push_str("  \"archive\": \"axlib\",\n");
    out.push_str("  \"version\": 1,\n");
    out.push_str(&format!(
        "  \"module\": \"{}\",\n",
        crate::json_escape(module)
    ));
    out.push_str("  \"symbols\": \"symbols.json\",\n");
    out.push_str("  \"modules\": [\n");
    for (i, (name, ident)) in modules.iter().enumerate() {
        out.push_str(&format!(
            "    {{\"name\": \"{}\", \"object\": \"{}.o\", \"interface\": \"{}.axi\"}}",
            crate::json_escape(name),
            ident,
            ident
        ));
        if i + 1 < modules.len() {
            out.push(',');
        }
        out.push('\n');
    }
    out.push_str("  ]\n}\n");
    out
}

/// Collects the root module's non-generic public function names for the export plan.
pub fn root_export_names(program: &Program) -> Vec<String> {
    program
        .funcs
        .iter()
        .filter(|f| f.is_pub && f.type_params.is_empty())
        .map(|f| f.name.clone())
        .collect()
}
