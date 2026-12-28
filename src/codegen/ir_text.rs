//! IR text utilities: symbol mangling (module-qualified names for cross-module linking),
//! `Type` -> LLVM IR type/align strings, float rendering, and C-string global emission.
use std::fmt::Write as _;

use crate::ast::Type;

use super::*;

// ============================================================================
// LLVM IR formatting helpers
// ============================================================================

/// A function's ABI name: `@archx_fn_` followed by the module's dotted segments and the
/// function name, each length-prefixed — `@archx_fn_4_util_6_answer` is `util.answer`,
/// `@archx_fn_3_pkg_5_tools_3_run` is `pkg.tools.run` (AX-031). Length prefixes keep the
/// encoding unambiguous (`a_b.c` and `a.b_c` can never collide) and the symbol depends only on
/// the module path and the function name, so it is stable across rebuilds and machines (AX-012).
pub(super) fn mangle(module: &str, name: &str) -> String {
    let mut out = String::from("@archx_fn");
    for seg in module.split('.') {
        let seg = sanitize_symbol(seg);
        let _ = write!(out, "_{}_{}", seg.len(), seg);
    }
    let _ = write!(out, "_{}_{}", name.len(), name);
    out
}

/// A method's ABI name: the same scheme with the struct and method names as the final two
/// segments (the struct is always second-to-last, which is how `extract_struct_from_mangled`
/// recovers it).
/// The mangled symbol of a module's `pub fn` — what the graph driver seeds into an importer's
/// extern table (AX-033). Wraps the one mangling implementation so driver and codegen can never
/// disagree about a symbol.
pub fn mangle_public_fn(module: &str, name: &str) -> String {
    mangle(module, name)
}

/// The mangled symbol of a module's init entry point — what the graph driver lists for the
/// root's `main` to call (AX-033).
pub fn mangle_init_fn(module: &str) -> String {
    mangle_init(module)
}

/// A module-init symbol (`@archx_init_4_util`): the entry point of a script module's
/// synthesized `main` when the module is a dependency — its top-level statements are its
/// initialization, called by the root's `main` to run at startup (AX-033).
pub(super) fn mangle_init(module: &str) -> String {
    let mut out = String::from("@archx_init");
    for seg in module.split('.') {
        let seg = sanitize_symbol(seg);
        let _ = write!(out, "_{}_{}", seg.len(), seg);
    }
    out
}

pub(super) fn mangle_method(module: &str, struct_name: &str, method_name: &str) -> String {
    let mut out = String::from("@archx_method");
    for seg in module.split('.') {
        let seg = sanitize_symbol(seg);
        let _ = write!(out, "_{}_{}", seg.len(), seg);
    }
    let _ = write!(
        out,
        "_{}_{}_{}_{}",
        struct_name.len(),
        struct_name,
        method_name.len(),
        method_name
    );
    out
}

pub(super) fn format_llvm_double(v: f64) -> String {
    format!("0x{:016X}", v.to_bits())
}

pub(super) fn type_mangle_key(ty: &Type) -> String {
    match ty {
        Type::Int => "i".to_string(),
        Type::BigInt => "g".to_string(),
        Type::Float => "f".to_string(),
        Type::Bool => "b".to_string(),
        Type::Str => "s".to_string(),
        Type::Any => "y".to_string(),
        Type::Ptr => "p".to_string(),
        Type::CStr => "c".to_string(),
        Type::Exception => "x".to_string(),
        Type::Void => "v".to_string(),
        Type::Struct(name) => format!("S{}_{name}", name.len()),
        Type::Enum(name) => format!("U{}_{name}", name.len()),
        Type::Array(inner) => format!("A_{}", type_mangle_key(inner)),
        Type::Optional(inner) => format!("O_{}", type_mangle_key(inner)),
        Type::Result { ok, err } => {
            format!("R_{}_{}", type_mangle_key(ok), type_mangle_key(err))
        }
        Type::Tuple(items) => {
            let mut s = format!("T{}", items.len());
            for t in items {
                s.push('_');
                s.push_str(&type_mangle_key(t));
            }
            s
        }
        Type::Dict(k, v) => format!("D_{}_{}", type_mangle_key(k), type_mangle_key(v)),
        Type::Set(inner) => format!("E_{}", type_mangle_key(inner)),
        Type::GenericInst { name, args } => {
            let parts: Vec<String> = args.iter().map(type_mangle_key).collect();
            format!("G{}_{}_{}", name.len(), name, parts.join("_"))
        }
        Type::Fn { params, ret } => {
            let mut s = format!("F{}", params.len());
            for p in params {
                s.push('_');
                s.push_str(&type_mangle_key(p));
            }
            s.push_str("_R_");
            s.push_str(&type_mangle_key(ret));
            s
        }
    }
}

pub(super) fn ir_type(ty: &Type) -> String {
    match ty {
        Type::Int | Type::Dict(_, _) | Type::Set(_) => "i64".to_string(),
        Type::BigInt => "%ArchxBig".to_string(),
        Type::Float => "double".to_string(),
        Type::Bool => "i1".to_string(),
        Type::Str => "%ArchxStr".to_string(),
        Type::Ptr | Type::CStr | Type::Exception => "ptr".to_string(),
        Type::Any => "%ArchxAny".to_string(),
        Type::Array(_) => "%ArchxVec".to_string(),
        Type::Struct(name) => format!("%ArchxStruct_{name}"),
        Type::Enum(name) => format!("%ArchxEnum_{name}"),
        Type::Optional(inner) => format!("{{ i1, {} }}", ir_type(inner)),
        Type::Result { .. } => format!("%ArchxResult_{}", type_mangle_key(ty)),
        Type::Tuple(items) => {
            if items.is_empty() {
                "{ i8 }".to_string()
            } else {
                let parts: Vec<String> = items.iter().map(ir_type).collect();
                format!("{{ {} }}", parts.join(", "))
            }
        }
        Type::GenericInst { name, args } => {
            format!("%ArchxStruct_{}", generic_inst_name(name, args))
        }
        // AX-049: a function value is a pointer to a reference-counted closure environment
        // whose header carries the typed thunk, erased-Any thunk, destructor and signature id.
        Type::Fn { .. } => "ptr".to_string(),
        Type::Void => "void".to_string(),
    }
}

pub(super) fn ir_align(ty: &Type) -> u32 {
    match ty {
        Type::Bool => 1,
        Type::Tuple(items) if items.is_empty() => 1,
        Type::Tuple(items) => items.iter().map(ir_align).max().unwrap_or(1),
        Type::Optional(inner) => ir_align(inner).max(1),
        Type::Int
        | Type::Float
        | Type::Str
        | Type::Any
        | Type::BigInt
        | Type::Array(_)
        | Type::Dict(_, _)
        | Type::Set(_)
        | Type::Struct(_)
        | Type::Enum(_)
        | Type::Result { .. }
        | Type::Ptr
        | Type::CStr
        | Type::Exception
        | Type::Fn { .. }
        | Type::GenericInst { .. } => 8,
        Type::Void => 1,
    }
}

pub(super) fn elem_mem_ir_type(ty: &Type) -> String {
    match ty {
        Type::Bool => "i8".to_string(),
        other => ir_type(other),
    }
}

pub(super) fn ir_ret_type(ty: Option<&Type>) -> String {
    match ty {
        Some(Type::Void) | None => "void".to_string(),
        Some(t) => ir_type(t),
    }
}

/// AX-060: stable dynamic type id for a user struct/enum boxed as tag 11. FNV-1a over the
/// kind-prefixed name so separate modules agree on the id without a shared registry.
pub(super) fn any_user_type_id(is_enum: bool, name: &str) -> i64 {
    let mut h: u64 = 0xcbf29ce484222325;
    let prefix = if is_enum { "U:" } else { "S:" };
    for b in prefix.bytes().chain(name.bytes()) {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h as i64
}

pub(super) fn emit_cstr_global(out: &mut String, name: &str, value: &str) {
    emit_cstr_global_aligned(out, name, value, 1);
}

pub(super) fn emit_cstr_global_aligned(out: &mut String, name: &str, value: &str, align: u32) {
    let bytes = value.as_bytes();
    let len = bytes.len() + 1;
    let _ = write!(
        out,
        "{name} = private unnamed_addr constant [{len} x i8] c\""
    );
    for &b in bytes {
        if (0x20..=0x7E).contains(&b) && b != b'"' && b != b'\\' {
            out.push(b as char);
        } else {
            let _ = write!(out, "\\{b:02X}");
        }
    }
    let _ = writeln!(out, "\\00\", align {align}");
}

/// A quoted-free `[A-Za-z0-9_.]` spelling for a module-level symbol.
pub(super) fn sanitize_symbol(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}
