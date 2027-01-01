//! LLVM IR code generation orchestrator: program/type resolution, emission ordering, and the
//! runtime-helper reference fixpoint. The `Codegen` state struct and its scope/temp helpers live
//! in `state`; symbol mangling and Type→IR strings live in `ir_text`; each lowering pass
//! (expressions, statements, loops, collections, …) has its own module.

mod analysis;
mod adaptive_hints;
mod any;
mod assign;
mod builtins_scalar;
mod calls;
mod cells;
mod collections;
mod collections_methods;
mod comprehensions;
mod sets;
mod sort;
mod sort_engine;
mod slicing;
mod soa_escape;
mod expr;
mod exception;
mod expr_arith;
mod expr_bigint;
mod expr_binary;
mod escape;
mod ffi;
mod fn_values;
mod func;
mod generators;
mod generics;
mod generics_util;
mod hardening;
mod inheritance;
mod io;
mod infer;
mod loops;
mod list_methods;
mod memory;
mod methods;
mod module_flags;
pub mod proofs;
mod prune;
mod ownership;
mod pattern_match;
mod place;
mod promotion;
mod result;
mod runtime;
mod runtime_any_err;
mod runtime_any_ops;
mod runtime_bigint;
mod runtime_bigint_defs;
mod runtime_dict;
mod runtime_exc;
mod runtime_hash_any;
mod runtime_str_classify;
mod runtime_unicode;
mod unicode_case;
mod unicode_props;
mod runtime_py;
mod runtime_py_conv;
mod runtime_py_misc;
mod runtime_py_strmeth;
mod runtime_sys;
mod runtime_errno;
mod runtime_fs;
mod runtime_math;
mod runtime_time;
mod runtime_io;
mod runtime_slice;
mod sanitize_ir;
mod stmt;
mod str_methods;
mod tuples_enums;
mod type_resolve;
mod varargs;
mod zip_loops;
#[cfg(test)]
mod tests;
mod ir_text;
mod library_exports;
mod state;

pub use hardening::Hardening;
pub use ir_text::{mangle_init_fn, mangle_public_fn};
pub use proofs::{Proof, ProofRecord, ProofRegistry};
pub(in crate::codegen) use ir_text::*;
pub(in crate::codegen) use module_flags::*;
pub(in crate::codegen) use state::*;

use self::analysis::*;
use self::escape::*;
use self::generics::*;
use self::tuples_enums::*;
use self::type_resolve::*;
use crate::ast::{
    AssignTarget, EnumDef, Expr, ExprKind, Func, Param, ParamKind, Program, Stmt, StmtKind,
    StructDef, Type,
};
use crate::diag::{Diagnostic, Result, Span};
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;

pub(super) const BUILTINS: [&str; 5] = ["print", "input", "len", "push", "pop"];
pub(super) const PRIMITIVE_TYPES: [&str; 9] = [
    "int", "float", "bool", "string", "str", "void", "ptr", "cstr", "Result",
];
pub(super) const MAX_ARRAY_LEN: i64 = 1_i64 << 47;
pub(super) const MAX_STR_LEN: i64 = i32::MAX as i64;
pub(super) const MAX_NESTING: usize = 128;

/// AX-035: linkage visibility for a module's *exported* symbols (its `pub fn`s and the module
/// init the root calls). `Default` is the platform default (exported, interposable). `Hidden`
/// is the `-fvisibility=hidden` half of the LTO work order — and because clang's own
/// `-fvisibility` flag never reaches IR input, the compiler that writes the IR must say it.
/// Hidden symbols still resolve across modules at link time, but the LTO internalize pass may
/// then make them `internal` and, once every caller is inlined, discard the out-of-line copy
/// instead of shipping an exported symbol table entry per function.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SymbolVisibility {
    Default,
    Hidden,
}

/// Lowers an Archx program to textual LLVM IR:
/// - Hardened zero-UB integer & IEEE-754 `double` arithmetic + checked allocations
/// - Deterministic linear/RAII zero-leak ownership across scopes, temps, & early exits
/// - `fastcc` internal ABI + first-class `class`/`struct` methods + transparent local `SoA` splitting
/// - 16-byte inline-prefix SSO `%ArchxStr` (`<= 12` bytes in 2 registers, 0 heap allocs)
/// - Escape-checked `region:` / `with region:` bump-pointer arenas with slab reuse
///
/// Lowers a program and records `source_name` as the module's `source_filename`.
///
/// clang names the object's file symbol after the *input file it was handed*, which for Archx is a
/// temporary `.ll` with a fresh PID in it. That made every link produce a different binary and embedded
/// a sandbox path in shipped executables (AX-012). `source_filename` overrides it, so the compiled
/// object depends only on the source text.
#[cfg(test)]
pub fn lower_with_source(
    raw_program: &Program,
    module: &str,
    source_name: Option<&str>,
    visibility: SymbolVisibility,
) -> Result<String> {
    lower_graph_module_with_exports(
        raw_program,
        module,
        source_name,
        &GraphImports {
            require_main: true,
            is_root: true,
            ..GraphImports::default()
        },
        visibility,
    )
    .map(|lowered| lowered.ir)
}

/// A function another module exports and this module may call (AX-033): the local name the
/// import bound (`from util import answer as a` binds `a`), the fully mangled symbol of the
/// *defining* module, and the signature to check the call against.
pub struct ExternFn {
    pub local_name: String,
    pub symbol: String,
    pub params: Vec<Type>,
    pub param_names: Vec<String>,
    pub defaults: Vec<Option<Expr>>,
    /// AX-054: source parameter kinds aligned with `params` (`VarArgs`/`KwArgs` included).
    pub param_kinds: Vec<ParamKind>,
    /// AX-054: true when the defining module is compat, so the ABI packer can reject a
    /// cross-dialect variadic import instead of mismatching `any` vs `list[T]` arguments.
    pub defining_compat: bool,
    pub ret: Option<Type>,
    /// AX-051: the imported function is a generator; its physical symbol returns a raw coroutine
    /// frame handle (`ptr`) that call sites wrap in a tag-13 generator object.
    pub is_generator: bool,
}

/// A module constant another module exports (`pub X: int = 3`). Constants lower to SSA
/// immediates — there is no symbol to link — so the importer folds the literal into its own IR
/// exactly as if it were declared there (AX-033). Carried alongside `ExternFn` because both are
/// "what this import binds".
pub struct ExternConst {
    pub local_name: String,
    /// The declared annotation, if any (`None` infers from the literal, like a local const).
    pub ty: Option<Type>,
    pub value: Expr,
}

/// Everything a module needs from its import graph (AX-033/AX-034): the functions it calls by
/// symbol, the constants it folds, the type/template definitions grafted into its AST (already
/// renamed and dependency-closed by `src/graft.rs`), the module inits its `main` runs, and
/// whether it is the root (only the root must define `main`).
#[derive(Default)]
pub struct GraphImports {
    pub externs: Vec<ExternFn>,
    pub extern_consts: Vec<ExternConst>,
    pub structs: Vec<crate::ast::StructDef>,
    pub enums: Vec<crate::ast::EnumDef>,
    pub funcs: Vec<Func>,
    pub consts: Vec<crate::ast::GlobalConst>,
    pub inits: Vec<String>,
    /// AX-045: whether this module must define `main`. True for `bin` roots; false for a library
    /// crate root (`lib`/`staticlib`/`cdylib`) and for every dependency module.
    pub require_main: bool,
    /// Whether this module is the root of the compiled module graph (the `bin` root, the
    /// single-file program, or the library root). Shared linkonce state (the exception runtime
    /// slots) is *defined* only here; every other module carries a plain `external` declaration,
    /// so the linker sees exactly one definition instead of one COMDAT per object (LNK1227).
    pub is_root: bool,
    /// AX-045: root-module `pub fn` names to export when building a library crate type.
    pub export_names: Vec<String>,
    /// AX-045: emit `dllexport` on the C wrappers (Windows `cdylib` only).
    pub wrapper_dllexport: bool,
    /// AX-046: selected compilation target (host unless `--target` says otherwise).
    pub target: crate::target::Target,
    /// AX-037: whether `std.sys` is linked into this program. Only then does the root's `main`
    /// emit the `@__archx_sys_init(argc, argv)` call — the symbol is defined in the `std.sys`
    /// object, so emitting the call without linking that object would fail the link.
    pub uses_sys: bool,
    /// AX-098: sanitizer/stack-hardening profile selected for this compile; controls the
    /// IR-level instrumentation that Clang's frontend would otherwise emit for C/C++ input
    /// (UBSan checks, CFI type metadata/tests, safestack/shadowcallstack attributes).
    pub sanitizer: Option<crate::sanitizer::Sanitizer>,
    /// AX-097: IR-visible hardening properties (`hardened` profile). Default = inert.
    pub hardening: Hardening,
}

impl GraphImports {
    /// An empty import surface (a module with no imports at all).
    pub fn empty() -> Self {
        Self::default()
    }
}

/// The type a literal expression has when it stands alone (`Int(3)` -> `int`), or `None` for a
/// non-literal initializer (checked on the normal expression path instead).
/// Infers the type of a module-scope name that was emitted as a top-level statement in the
/// synthesized script `main` (AX-026: such a binding can also be written through `global`).
/// Multiple incompatible literal bindings promote the module slot to dynamic `any`.
fn module_script_binding_type(program: &Program, name: &str) -> Option<Type> {
    let mut declared: Option<Type> = None;
    let mut literal_types: Vec<Type> = Vec::new();
    for func in &program.funcs {
        if !func.is_script_main {
            continue;
        }
        for stmt in &func.body {
            match &stmt.kind {
                StmtKind::Let {
                    name: n,
                    ty,
                    value,
                } if n == name => {
                    if let Some(t) = ty {
                        declared = Some(t.clone());
                    }
                    if let Some(t) = module_binding_expr_type(&value.kind) {
                        literal_types.push(t);
                    }
                }
                StmtKind::Assign {
                    target: AssignTarget::Var(n),
                    op: None,
                    value,
                } if n == name => {
                    if let Some(t) = module_binding_expr_type(&value.kind) {
                        literal_types.push(t);
                    }
                }
                _ => {}
            }
        }
    }
    if let Some(t) = declared {
        return Some(t);
    }
    let first = literal_types.first()?.clone();
    if literal_types.iter().all(|t| *t == first) {
        Some(first)
    } else {
        Some(Type::Any)
    }
}

/// Static type of a simple module-level initializer (AX-026 module slots). Extends
/// [`literal_type`] to homogeneous container/tuple literals without needing a full inference
/// environment; anything non-literal returns `None` and falls back to the assignment scan.
fn module_binding_expr_type(kind: &ExprKind) -> Option<Type> {
    if let Some(t) = literal_type(kind) {
        return Some(t);
    }
    match kind {
        ExprKind::FString(_) => Some(Type::Str),
        ExprKind::ArrayLit(es) => {
            if es.is_empty() {
                return Some(Type::Array(Box::new(Type::Any)));
            }
            let tys: Vec<Type> = es
                .iter()
                .map(|e| module_binding_expr_type(&e.kind).unwrap_or(Type::Any))
                .collect();
            let first = tys[0].clone();
            if tys.iter().all(|t| *t == first) {
                Some(Type::Array(Box::new(first)))
            } else {
                Some(Type::Array(Box::new(Type::Any)))
            }
        }
        ExprKind::SetLit(es) => {
            if es.is_empty() {
                return Some(Type::Set(Box::new(Type::Any)));
            }
            let ty = module_binding_expr_type(&es[0].kind)?;
            if es
                .iter()
                .all(|e| module_binding_expr_type(&e.kind).as_ref() == Some(&ty))
            {
                Some(Type::Set(Box::new(ty)))
            } else {
                Some(Type::Set(Box::new(Type::Any)))
            }
        }
        ExprKind::DictLit(ps) => {
            if ps.is_empty() {
                return Some(Type::Dict(Box::new(Type::Any), Box::new(Type::Any)));
            }
            let kt = module_binding_expr_type(&ps[0].0.kind)?;
            let vt = module_binding_expr_type(&ps[0].1.kind)?;
            let uniform = ps.iter().all(|(k, v)| {
                module_binding_expr_type(&k.kind).as_ref() == Some(&kt)
                    && module_binding_expr_type(&v.kind).as_ref() == Some(&vt)
            });
            if uniform {
                Some(Type::Dict(Box::new(kt), Box::new(vt)))
            } else {
                Some(Type::Dict(Box::new(Type::Any), Box::new(Type::Any)))
            }
        }
        ExprKind::TupleLit(es) => {
            let mut ts = Vec::with_capacity(es.len());
            for e in es {
                ts.push(module_binding_expr_type(&e.kind)?);
            }
            Some(Type::Tuple(ts))
        }
        _ => None,
    }
}

fn literal_type(kind: &ExprKind) -> Option<Type> {
    match kind {
        ExprKind::Int(_) => Some(Type::Int),
        ExprKind::Float(_) => Some(Type::Float),
        ExprKind::Bool(_) => Some(Type::Bool),
        ExprKind::Str(_) => Some(Type::Str),
        ExprKind::NoneLit => Some(Type::Void),
        _ => None,
    }
}

/// Whether a `const X: T = <literal of type L>` is well-typed. Exact matches pass; `float` also
/// accepts an `int` literal (Pythonic widening, same rule the expression checker uses), and the
/// compat bigint literal is an `int` literal that happens to be big.
fn annotation_accepts_literal(declared: &Type, literal: &Type) -> bool {
    declared == literal || (*declared == Type::Float && *literal == Type::Int)
}

/// Lowers one module of a resolved import graph (AX-033/AX-034). `imports` carries everything
/// the graph gives this module: extern signatures (typechecked exactly like local calls, then
/// emitted to the defining module's symbol), foldable constants, grafted type/template
/// definitions (AX-034), the module-init symbols the root's `main` runs first, and whether this
/// module is the root (a dependency is a library: no `main` required).
pub struct LoweredModule {
    pub ir: String,
    /// AX-045: the root module's public export table (empty for `bin` and dependency modules).
    pub exports: Vec<crate::library::ExportSymbol>,
    /// AX-068: every compile-time proof recorded while lowering this module.
    pub proofs: Vec<ProofRecord>,
}

/// AX-045: lowers one module and returns both its IR and the C-ABI export descriptors so the
/// driver can write the symbol map and export list.
pub fn lower_graph_module_with_exports(
    raw_program: &Program,
    module: &str,
    source_name: Option<&str>,
    imports: &GraphImports,
    visibility: SymbolVisibility,
) -> Result<LoweredModule> {
    let (mut ir, exports, proofs) = lower_module(raw_program, module, source_name, imports, visibility)?;
    if let Some(name) = source_name {
        // Inserted after the header comment so `--emit-ir` output stays readable.
        let header_end = ir
            .find('\n')
            .map(|i| i + 1)
            .unwrap_or(0);
        let line = format!("source_filename = {}\n", quote_ir_string(name));
        ir.insert_str(header_end, &line);
    }
    Ok(LoweredModule { ir, exports, proofs })
}

/// AX-068: best-effort proof extraction for `archx explain-perf`.
///
/// `explain-perf` is a front-end cost report and must keep working on source that does not
/// compile yet; if lowering fails for a semantic reason, the caller simply gets no proof
/// section (the tier notes still render). On a lowerable module this returns the exact same
/// proof records the compiler attached to the emitted IR values/metadata.
pub fn collect_proofs(raw_program: &Program) -> Vec<ProofRecord> {
    let imports = GraphImports {
        require_main: false,
        target: crate::target::Target::host(),
        ..GraphImports::empty()
    };
    match lower_graph_module_with_exports(
        raw_program,
        "perf",
        None,
        &imports,
        SymbolVisibility::Default,
    ) {
        Ok(lowered) => lowered.proofs,
        Err(_) => Vec::new(),
    }
}

/// Escapes a Rust string for an LLVM IR string literal (`c"..."` / `source_filename = "..."`).
fn quote_ir_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for byte in text.bytes() {
        match byte {
            b'"' => out.push_str("\\22"),
            b'\\' => out.push_str("\\5C"),
            0x20..=0x7E => out.push(byte as char),
            other => out.push_str(&format!("\\{:02X}", other)),
        }
    }
    out.push('"');
    out
}

fn lower_module(
    raw_program: &Program,
    module: &str,
    source_name: Option<&str>,
    imports: &GraphImports,
    visibility: SymbolVisibility,
) -> Result<(String, Vec<crate::library::ExportSymbol>, Vec<ProofRecord>)> {
    let externs = &imports.externs;
    let extern_consts = &imports.extern_consts;
    let inits = &imports.inits;
    let require_main = imports.require_main;
    let target = imports.target;
    let uses_sys = imports.uses_sys;
    let sanitizer = imports.sanitizer;
    let hardening = imports.hardening;
    // AX-034: grafted definitions (imported types/templates and their private dependencies)
    // join the program as private members before any analysis runs, so the monomorphizer and
    // method tables treat them exactly like definitions written in this module.
    let grafted;
    let raw_program = if imports.structs.is_empty()
        && imports.enums.is_empty()
        && imports.funcs.is_empty()
        && imports.consts.is_empty()
    {
        raw_program
    } else {
        let mut p = raw_program.clone();
        p.structs.extend(imports.structs.iter().cloned());
        p.enums.extend(imports.enums.iter().cloned());
        p.funcs.extend(imports.funcs.iter().cloned());
        p.consts.extend(imports.consts.iter().cloned());
        grafted = p;
        &grafted
    };
    let enum_names: HashSet<String> = raw_program.enums.iter().map(|e| e.name.clone()).collect();
    let resolved = resolve_program_types(raw_program, &enum_names);
    // `v0.9.0`: PEP 695 monomorphization + zero-heap closure lifting run as one
    // deterministic AST pass so the rest of the backend only ever sees concrete types.
    let program = expand_generics_and_lambdas(&resolved)?;

    let mut struct_map: HashMap<String, Vec<Param>> = HashMap::new();
    let mut struct_spans: HashMap<String, Span> = HashMap::new();

    // PEP 695: generic declarations exist only as templates. `expand_generics_and_lambdas`
    // already emitted a concrete, type-substituted copy for every *used* instantiation, so the
    // templates themselves are absent from the layout tables and must not be validated against
    // them (their fields are spelled with type parameters like `T`).
    let program: Program = Program {
        dialect: program.dialect,
        imports: program.imports,
        structs: program
            .structs
            .iter()
            .filter(|s| s.type_params.is_empty())
            .cloned()
            .collect(),
        traits: program.traits.clone(),
        enums: program.enums.clone(),
        funcs: program
            .funcs
            .iter()
            .filter(|f| f.type_params.is_empty())
            .cloned()
            .collect(),
        externs: program.externs.clone(),
        consts: program.consts.clone(),
    };

    for sdef in &program.structs {
        if BUILTINS.contains(&sdef.name.as_str()) || PRIMITIVE_TYPES.contains(&sdef.name.as_str()) {
            return Err(Diagnostic::new(
                format!("`{}` is a reserved name and cannot be a class/struct", sdef.name),
                sdef.span,
            ));
        }
        if enum_names.contains(&sdef.name) {
            return Err(Diagnostic::new(
                format!("type `{}` is defined more than once", sdef.name),
                sdef.span,
            ));
        }
        let mut seen_fields = HashSet::new();
        for f in &sdef.fields {
            if f.ty == Type::Void {
                return Err(Diagnostic::new(
                    format!("field `{}` of `{}` cannot have type `void`", f.name, sdef.name),
                    sdef.span,
                ));
            }
            if !seen_fields.insert(f.name.as_str()) {
                return Err(Diagnostic::new(
                    format!("duplicate field `{}` in struct `{}`", f.name, sdef.name),
                    sdef.span,
                ));
            }
        }
        struct_spans.insert(sdef.name.clone(), sdef.span);
    }

    let mut enum_defs_map: HashMap<String, EnumDef> = HashMap::new();
    for edef in &program.enums {
        if BUILTINS.contains(&edef.name.as_str()) || PRIMITIVE_TYPES.contains(&edef.name.as_str()) {
            return Err(Diagnostic::new(
                format!("`{}` is a reserved name and cannot be an enum", edef.name),
                edef.span,
            ));
        }
        if enum_defs_map.contains_key(&edef.name) {
            return Err(Diagnostic::new(
                format!("enum `{}` is defined more than once", edef.name),
                edef.span,
            ));
        }
        let mut seen_variants = HashSet::new();
        for v in &edef.variants {
            if !seen_variants.insert(v.name.as_str()) {
                return Err(Diagnostic::new(
                    format!("duplicate variant `{}` in enum `{}`", v.name, edef.name),
                    v.span,
                ));
            }
        }
        enum_defs_map.insert(edef.name.clone(), edef.clone());
    }

    // AX-052: resolve class inheritance / trait implementations, effective field layouts, and
    // the boxed set. Traits enter `struct_map` with an empty field list so type validation
    // accepts a trait name in type position uniformly with class names.
    let compat_module = program.dialect.dialect == crate::dialect::Dialect::Compat;
    let (hierarchy, effective_fields) = inheritance::resolve_hierarchy(
        &program.structs,
        &program.traits,
        &enum_names,
        compat_module,
    )?;
    for sdef in &program.structs {
        if struct_map
            .insert(sdef.name.clone(), effective_fields[&sdef.name].clone())
            .is_some()
        {
            return Err(Diagnostic::new(
                format!("type `{}` is defined more than once", sdef.name),
                sdef.span,
            ));
        }
    }
    for t in &program.traits {
        struct_map.insert(t.name.clone(), Vec::new());
    }

    for sdef in &program.structs {
        for f in &sdef.fields {
            validate_type(&f.ty, &struct_map, &enum_defs_map, sdef.span)?;
        }
    }
    for t in &program.traits {
        for m in &t.methods {
            for p in &m.params {
                if p.ty == Type::Void {
                    return Err(Diagnostic::new(
                        "a trait method parameter cannot have type `void`",
                        m.span,
                    ));
                }
                validate_type(&p.ty, &struct_map, &enum_defs_map, m.span)?;
            }
            if let Some(rt) = &m.ret {
                validate_type(rt, &struct_map, &enum_defs_map, m.span)?;
            }
        }
    }
    for edef in &program.enums {
        for v in &edef.variants {
            for fty in &v.fields {
                validate_type(fty, &struct_map, &enum_defs_map, v.span)?;
            }
        }
    }

    let ordered_structs = topo_sort_structs(&program.structs, &struct_map, &struct_spans)?;
    let enum_layouts = compute_enum_layouts(&program.enums, &struct_map, &enum_defs_map)?;

    let mut sigs = HashMap::new();
    let mut methods: HashMap<(String, String), MethodSig> = HashMap::new();
    let mut mutating_method_names: HashSet<String> =
        ["append", "pop", "clear", "sort", "reverse", "extend", "insert", "remove"]
        .into_iter()
        .map(String::from)
        .collect();
    let mut any_sig_uses_vec = false;
    let mut any_sig_uses_str = false;
    let mut any_sig_uses_dict = false;
    let mut any_sig_uses_any = false;

    // First pass over struct methods to register signatures and detect `self` mutators.
    for sdef in &program.structs {
        for m in &sdef.methods {
            let key = (sdef.name.clone(), m.name.clone());
            if methods.contains_key(&key) {
                return Err(Diagnostic::new(
                    format!("method `{}` in `{}` is defined more than once", m.name, sdef.name),
                    m.span,
                ));
            }
            let mut seen_params = HashSet::new();
            for param in &m.params {
                if param.ty == Type::Void {
                    return Err(Diagnostic::new(
                        "a parameter cannot have type `void`",
                        m.span,
                    ));
                }
                validate_type(&param.ty, &struct_map, &enum_defs_map, m.span)?;
                mark_type_usage(
                    &param.ty,
                    &mut any_sig_uses_vec,
                    &mut any_sig_uses_str,
                    &mut any_sig_uses_dict,
                    &mut any_sig_uses_any,
                );
                if !seen_params.insert(param.name.as_str()) {
                    return Err(Diagnostic::new(
                        format!("duplicate parameter `{}`", param.name),
                        m.span,
                    ));
                }
            }
            let ret = match &m.ret {
                Some(Type::Void) | None => None,
                Some(ty) => {
                    validate_type(ty, &struct_map, &enum_defs_map, m.span)?;
                    mark_type_usage(
                        ty,
                        &mut any_sig_uses_vec,
                        &mut any_sig_uses_str,
                        &mut any_sig_uses_dict,
                        &mut any_sig_uses_any,
                    );
                    Some(ty.clone())
                }
            };
            let self_by_ptr = hierarchy.is_boxed(&sdef.name)
                || m.name == "__init__"
                || method_mutates_self(&m.params, &m.body);
            if self_by_ptr {
                mutating_method_names.insert(m.name.clone());
            }
            methods.insert(
                key,
                MethodSig {
                    ir_name: mangle_method(module, &sdef.name, &m.name),
                    self_by_ptr,
                    params: m.params[1..].iter().map(|p| p.ty.clone()).collect(),
                    param_names: m.params[1..].iter().map(|p| p.name.clone()).collect(),
                    defaults: m.params[1..].iter().map(|p| p.default.clone()).collect(),
                    ret,
                },
            );
        }
    }

    // Trait method signatures join the same table under `(trait, method)` so trait receivers
    // typecheck and lower like ordinary methods; dispatch later loads the vtable slot.
    for t in &program.traits {
        for tm in &hierarchy.trait_methods.get(&t.name).cloned().unwrap_or_default() {
            let ret = match &tm.ret {
                Some(Type::Void) | None => None,
                Some(ty) => Some(ty.clone()),
            };
            methods.insert(
                (t.name.clone(), tm.name.clone()),
                MethodSig {
                    ir_name: String::new(),
                    self_by_ptr: true,
                    params: tm.params.iter().map(|p| p.ty.clone()).collect(),
                    param_names: tm.params.iter().map(|p| p.name.clone()).collect(),
                    defaults: vec![None; tm.params.len()],
                    ret,
                },
            );
        }
    }

    // Fixed-point propagation if a method calls another mutating method on `self`:
    loop {
        let mut changed = false;
        for sdef in &program.structs {
            for m in &sdef.methods {
                let key = (sdef.name.clone(), m.name.clone());
                let sig = methods.get(&key).unwrap();
                if !sig.self_by_ptr
                    && collect_mutated_vars(&m.params, &m.body, &mutating_method_names)
                        .contains("self")
                {
                    methods.get_mut(&key).unwrap().self_by_ptr = true;
                    mutating_method_names.insert(m.name.clone());
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }

    for func in &program.funcs {
        if BUILTINS.contains(&func.name.as_str()) || PRIMITIVE_TYPES.contains(&func.name.as_str()) {
            return Err(Diagnostic::new(
                format!("`{}` is a builtin/type and cannot be redefined", func.name),
                func.span,
            ));
        }
        if struct_map.contains_key(&func.name) || enum_defs_map.contains_key(&func.name) {
            return Err(Diagnostic::new(
                format!(
                    "function `{}` conflicts with type `{}` of the same name",
                    func.name, func.name
                ),
                func.span,
            ));
        }
        if sigs.contains_key(&func.name) {
            return Err(Diagnostic::new(
                format!("function `{}` is defined more than once", func.name),
                func.span,
            ));
        }

        let mut seen_params = HashSet::new();
        for param in &func.params {
            if param.ty == Type::Void {
                return Err(Diagnostic::new(
                    "a parameter cannot have type `void`",
                    func.span,
                ));
            }
            validate_type(&param.ty, &struct_map, &enum_defs_map, func.span)?;
            mark_type_usage(
                &param.ty,
                &mut any_sig_uses_vec,
                &mut any_sig_uses_str,
                &mut any_sig_uses_dict,
                &mut any_sig_uses_any,
            );
            if !seen_params.insert(param.name.as_str()) {
                return Err(Diagnostic::new(
                    format!("duplicate parameter `{}`", param.name),
                    func.span,
                ));
            }
        }

        let ret = match &func.ret {
            Some(Type::Void) | None => None,
            Some(ty) => {
                validate_type(ty, &struct_map, &enum_defs_map, func.span)?;
                mark_type_usage(
                    ty,
                    &mut any_sig_uses_vec,
                    &mut any_sig_uses_str,
                    &mut any_sig_uses_dict,
                    &mut any_sig_uses_any,
                );
                Some(ty.clone())
            }
        };

        if func.name == "main" {
            if !func.params.is_empty() {
                return Err(Diagnostic::new("`main` cannot take parameters", func.span));
            }
            if let Some(ty) = &ret {
                if *ty != Type::Int {
                    return Err(Diagnostic::new(
                        "`main` must return `int` or nothing",
                        func.span,
                    ));
                }
            }
        }

        let mut fixed_params = Vec::new();
        let mut fixed_names = Vec::new();
        let mut fixed_defaults = Vec::new();
        let mut fixed_kinds = Vec::new();
        let mut vararg_elem = None;
        let mut kwarg_val = None;
        for param in &func.params {
            match param.kind {
                ParamKind::Normal | ParamKind::KwOnly => {
                    fixed_params.push(param.ty.clone());
                    fixed_names.push(param.name.clone());
                    fixed_defaults.push(param.default.clone());
                    fixed_kinds.push(param.kind);
                }
                ParamKind::VarArgs => vararg_elem = Some(param.ty.clone()),
                ParamKind::KwArgs => kwarg_val = Some(param.ty.clone()),
            }
        }
        // Physical `*args`/`**kwargs` container types also count as used (native `list[T]` /
        // `dict[str, T]`; compat `any`/`dict[str, any]`) so their IR type declarations are emitted.
        let compat_local = program.dialect.dialect == crate::dialect::Dialect::Compat;
        let mut container_marks = Vec::new();
        if let Some(v) = &vararg_elem {
            container_marks.push(if compat_local {
                Type::Any
            } else {
                Type::Array(Box::new(v.clone()))
            });
        }
        if let Some(v) = &kwarg_val {
            container_marks.push(Type::Dict(
                Box::new(Type::Str),
                Box::new(if compat_local { Type::Any } else { v.clone() }),
            ));
        }
        for p in &container_marks {
            mark_type_usage(
                p,
                &mut any_sig_uses_vec,
                &mut any_sig_uses_str,
                &mut any_sig_uses_dict,
                &mut any_sig_uses_any,
            );
        }
        sigs.insert(
            func.name.clone(),
            FuncSig {
                params: fixed_params,
                param_names: fixed_names,
                defaults: fixed_defaults,
                param_kinds: fixed_kinds,
                vararg_elem,
                kwarg_val,
                ret,
                c_abi: false,
                param_owned: Vec::new(),
                is_generator: crate::ast::stmts_contain_yield(&func.body),
            },
        );
    }

    // Imported functions join the signature table under their local bound names, so a call to
    // one typechecks exactly like a local call (AX-033); the *emission* uses the defining
    // module's mangled symbol, which `extern_symbols` on the Codegen carries.
    for e in externs {
        // The resolver (E0505) already rejects an import that binds a name twice; a local
        // function of the same name is exactly that collision, so this is unreachable — refuse
        // loudly rather than silently reroute the local's calls to another module's symbol.
        if sigs.contains_key(&e.local_name) {
            return Err(Diagnostic::new(
                format!(
                    "internal error: import binding `{}` collides with a local function (the resolver should have reported E0505)",
                    e.local_name
                ),
                Span::new(1, 1),
            ));
        }
        // AX-064: imported signatures come from the defining module's pre-resolution AST, where an
        // imported enum name is still `Type::Struct`. Resolve it against the grafted enum set
        // just like local signatures, so `Result[T, IoError]` returned by stdlib I/O compares
        // equal to the caller's `Result[T, IoError]` (and `?` accepts it).
        let params: Vec<Type> = e
            .params
            .iter()
            .map(|t| resolve_ty(t, &enum_names))
            .collect();
        let ret = match &e.ret {
            Some(Type::Void) | None => None,
            Some(other) => Some(resolve_ty(other, &enum_names)),
        };
        let mut fixed_params = Vec::new();
        let mut fixed_names = Vec::new();
        let mut fixed_defaults = Vec::new();
        let mut fixed_kinds = Vec::new();
        let mut vararg_elem = None;
        let mut kwarg_val = None;
        for (i, param) in params.iter().enumerate() {
            let kind = e.param_kinds.get(i).copied().unwrap_or(ParamKind::Normal);
            match kind {
                ParamKind::Normal | ParamKind::KwOnly => {
                    fixed_params.push(param.clone());
                    fixed_names.push(e.param_names.get(i).cloned().unwrap_or_else(|| format!("a{i}")));
                    fixed_defaults.push(e.defaults.get(i).cloned().flatten());
                    fixed_kinds.push(kind);
                }
                ParamKind::VarArgs => vararg_elem = Some(param.clone()),
                ParamKind::KwArgs => kwarg_val = Some(param.clone()),
            }
        }
        // Mark the lowered container types too (native `list[T]`/`dict[str,T]` runtime flags).
        let compat_mod = program.dialect.dialect == crate::dialect::Dialect::Compat;
        if (vararg_elem.is_some() || kwarg_val.is_some()) && e.defining_compat != compat_mod {
            return Err(Diagnostic::new(
                format!(
                    "cross-dialect import of variadic function `{}`: the defining module and this module must use the same dialect for `*args`/`**kwargs` ABI compatibility",
                    e.local_name
                ),
                Span::new(1, 1),
            ));
        }
        let mut container_marks = Vec::new();
        if let Some(v) = &vararg_elem {
            container_marks.push(if compat_mod {
                Type::Any
            } else {
                Type::Array(Box::new(v.clone()))
            });
        }
        if let Some(v) = &kwarg_val {
            container_marks.push(Type::Dict(
                Box::new(Type::Str),
                Box::new(if compat_mod { Type::Any } else { v.clone() }),
            ));
        }
        sigs.insert(
            e.local_name.clone(),
            FuncSig {
                params: fixed_params,
                param_names: fixed_names,
                defaults: fixed_defaults,
                param_kinds: fixed_kinds,
                vararg_elem,
                kwarg_val,
                // `-> void` is the absence of a value: normalize to `None` exactly as the local
                // `fn`/method tables do above, so the call emitter takes the void path (no result
                // name on a `call void`). The graft plan carries `Some(Void)` verbatim, so an
                // imported `-> void` function would otherwise emit `%t = call void ...`.
                ret: ret.clone(),
                c_abi: false,
                param_owned: Vec::new(),
                is_generator: e.is_generator,
            },
        );
        for p in &container_marks {
            mark_type_usage(
                p,
                &mut any_sig_uses_vec,
                &mut any_sig_uses_str,
                &mut any_sig_uses_dict,
                &mut any_sig_uses_any,
            );
        }
        // AX-037: an imported signature's types are emitted into this module's `declare` lines
        // (the AX-033 extern-declare loop names `%ArchxStr`/`%ArchxVec`/... for them), so they
        // count as *used* here even when the caller never materializes the value in a way that
        // would otherwise flip the flag. Without this, `from std.sys import getenv` followed by
        // only scalar use emits `declare fastcc %ArchxStr ...` with no `%ArchxStr = type`.
        for p in &params {
            mark_type_usage(
                p,
                &mut any_sig_uses_vec,
                &mut any_sig_uses_str,
                &mut any_sig_uses_dict,
                &mut any_sig_uses_any,
            );
        }
        if let Some(ret) = &ret {
            mark_type_usage(
                ret,
                &mut any_sig_uses_vec,
                &mut any_sig_uses_str,
                &mut any_sig_uses_dict,
                &mut any_sig_uses_any,
            );
        }
    }

    // AX-044: `extern "C"` declarations enter the same signature table so calls typecheck and
    // lower like ordinary calls, with the C ABI recorded on the signature. Registered after the
    // imported functions so a name collision reports E0505 instead of the internal import check.
    for ext in &program.externs {
        if BUILTINS.contains(&ext.name.as_str()) || PRIMITIVE_TYPES.contains(&ext.name.as_str()) {
            return Err(Diagnostic::new(
                format!("`{}` is a builtin/type and cannot be redefined", ext.name),
                ext.span,
            ));
        }
        if struct_map.contains_key(&ext.name) || enum_defs_map.contains_key(&ext.name) {
            return Err(Diagnostic::new(
                format!(
                    "function `{}` conflicts with type `{}` of the same name",
                    ext.name, ext.name
                ),
                ext.span,
            ));
        }
        if ext.name == "main" {
            return Err(Diagnostic::new(
                "E0301: an `extern \"C\"` declaration cannot be named `main`",
                ext.span,
            ));
        }
        if sigs.contains_key(&ext.name) {
            return Err(Diagnostic::new(
                format!("function `{}` is defined more than once", ext.name),
                ext.span,
            ));
        }
        let mut seen_params = HashSet::new();
        for param in &ext.params {
            if param.ty == Type::Void {
                return Err(Diagnostic::new(
                    "a parameter cannot have type `void`",
                    ext.span,
                ));
            }
            validate_type(&param.ty, &struct_map, &enum_defs_map, ext.span)?;
            if let Type::Struct(n) = &param.ty {
                if hierarchy.is_boxed(n) {
                    return Err(Diagnostic::new(
                        format!(
                            "polymorphic class/trait `{n}` cannot cross the C ABI; pass plain `struct` values or scalar fields"
                        ),
                        ext.span,
                    ));
                }
            }
            ffi::validate_extern_type(&param.ty, &struct_map, ext.span, target)?;
            if !seen_params.insert(param.name.as_str()) {
                return Err(Diagnostic::new(
                    format!("duplicate parameter `{}`", param.name),
                    ext.span,
                ));
            }
        }
        let ret = match &ext.ret {
            Some(Type::Void) | None => None,
            Some(ty) => {
                validate_type(ty, &struct_map, &enum_defs_map, ext.span)?;
                if let Type::Struct(n) = ty {
                    if hierarchy.is_boxed(n) {
                        return Err(Diagnostic::new(
                            format!(
                                "polymorphic class/trait `{n}` cannot cross the C ABI; return a plain `struct` or scalar"
                            ),
                            ext.span,
                        ));
                    }
                }
                ffi::validate_extern_type(ty, &struct_map, ext.span, target)?;
                Some(ty.clone())
            }
        };
        let mut param_owned = ext.param_owned.clone();
        param_owned.resize(ext.params.len(), false);
        sigs.insert(
            ext.name.clone(),
            FuncSig {
                params: ext.params.iter().map(|p| p.ty.clone()).collect(),
                param_names: ext.params.iter().map(|p| p.name.clone()).collect(),
                defaults: vec![None; ext.params.len()],
                param_kinds: vec![ParamKind::Normal; ext.params.len()],
                vararg_elem: None,
                kwarg_val: None,
                ret,
                c_abi: true,
                param_owned,
                is_generator: false,
            },
        );
    }

    if require_main && !program.funcs.iter().any(|f| f.name == "main") {
        return Err(Diagnostic::new(
            "no `main` function found: define `fn main()` / `def main()` or add top-level script statements (or an `if __name__ == \"__main__\":` block) to this entry module",
            Span::new(1, 1),
        ));
    }

    // AX-045: plan the library export table and emit C-ABI wrapper definitions for the root
    // module's C-representable `pub fn`s. Empty for `bin` builds.
    let (exports, wrapper_ir) = if imports.export_names.is_empty() {
        (Vec::new(), String::new())
    } else {
        library_exports::plan_and_emit(
            &program,
            &imports.export_names,
            &struct_map,
            &hierarchy,
            module,
            target,
            imports.wrapper_dllexport,
        )
    };

    for fields in struct_map.values() {
        for f in fields {
            mark_type_usage(
                &f.ty,
                &mut any_sig_uses_vec,
                &mut any_sig_uses_str,
                &mut any_sig_uses_dict,
                &mut any_sig_uses_any,
            );
        }
    }

    for edef in &program.enums {
        for v in &edef.variants {
            for fty in &v.fields {
                mark_type_usage(
                    fty,
                    &mut any_sig_uses_vec,
                    &mut any_sig_uses_str,
                    &mut any_sig_uses_dict,
                    &mut any_sig_uses_any,
                );
            }
        }
    }

    let mut const_map: HashMap<String, (Type, Expr)> = HashMap::new();
    for c in &program.consts {
        // The annotation is checked against the literal: `X: int = "s"` must be a type error,
        // not trusted and folded into an int slot (that emitted invalid IR — a soundness hole).
        if let (Some(t), Some(lt)) = (&c.ty, literal_type(&c.value.kind)) {
            if !annotation_accepts_literal(t, &lt) {
                return Err(Diagnostic::new(
                    format!(
                        "E0402: type mismatch: `const {}` is declared `{}` but initialized with `{}`",
                        c.name,
                        t.name(),
                        lt.name()
                    ),
                    c.span,
                ));
            }
        }
        let inferred = match (&c.ty, &c.value.kind) {
            (Some(t), _) => Some(t.clone()),
            (None, ExprKind::Int(_)) => Some(Type::Int),
            (None, ExprKind::Float(_)) => Some(Type::Float),
            (None, ExprKind::Bool(_)) => Some(Type::Bool),
            (None, ExprKind::Str(_)) => Some(Type::Str),
            (None, ExprKind::NoneLit) => Some(Type::Void),
            _ => None,
        };
        let Some(ty) = inferred else {
            return Err(Diagnostic::new(
                format!(
                    "module-level `{}` must be initialized with a literal or a `let` annotation",
                    c.name
                ),
                c.span,
            ));
        };
        // A later literal re-binding wins, matching module execution order.
        const_map.insert(c.name.clone(), (ty, c.value.clone()));
    }
    // AX-033: an imported `pub` constant folds in under its local bound name exactly like a
    // local one — it has no symbol, so the importer materializes the literal itself.
    for c in extern_consts {
        let inferred = match (&c.ty, &c.value.kind) {
            (Some(t), _) => Some(t.clone()),
            (None, ExprKind::Int(_)) => Some(Type::Int),
            (None, ExprKind::Float(_)) => Some(Type::Float),
            (None, ExprKind::Bool(_)) => Some(Type::Bool),
            (None, ExprKind::Str(_)) => Some(Type::Str),
            (None, ExprKind::NoneLit) => Some(Type::Void),
            _ => None,
        };
        let Some(ty) = inferred else {
            // The exporter's own compile already rejects a non-literal `pub` const (E0301), so
            // an importer can only meet one through a stale `.axi`; the message says which.
            return Err(Diagnostic::new(
                format!(
                    "E0301: imported constant `{}` must be initialized with a literal in its defining module",
                    c.local_name
                ),
                Span::new(1, 1),
            ));
        };
        const_map.insert(c.local_name.clone(), (ty, c.value.clone()));
    }

    // Module-level `global` bindings: a constant whose value is *assigned* inside a function gains
    // a zero-initialized module slot. The assignments are replayed in module order from a
    // synthesized `init` function that `main` runs first, so plain reads see the value regardless
    // of which function ran first (Python's module-execution order).
    let mut global_assigns: Vec<(String, Expr, Option<Type>)> = Vec::new();
    fn find_global_assigns(stmts: &[Stmt], globals: &[String], out: &mut Vec<(String, Expr, Option<Type>)>) {
        for s in stmts {
            match &s.kind {
                // Plain and augmented assignment both need a module slot: an augmented op
                // reads the (zero-initialized) slot and writes it back in place (AX-026).
                StmtKind::Assign {
                    target: AssignTarget::Var(name),
                    op: None,
                    value,
                } if globals.contains(name) => out.push((name.clone(), value.clone(), None)),
                StmtKind::Assign {
                    target: AssignTarget::Var(name),
                    op: Some(_),
                    ..
                } if globals.contains(name) => out.push((
                    name.clone(),
                    Expr {
                        kind: ExprKind::Int(0),
                        origin: s.origin,
                    },
                    None,
                )),
                StmtKind::If {
                    then_body,
                    else_body,
                    ..
                } => {
                    find_global_assigns(then_body, globals, out);
                    if let Some(eb) = else_body {
                        find_global_assigns(eb, globals, out);
                    }
                }
                StmtKind::While { body, .. }
                | StmtKind::For { body, .. }
                | StmtKind::ForEach { body, .. }
                | StmtKind::ForEnumerate { body, .. }
                | StmtKind::ForDictItems { body, .. }
                | StmtKind::ForZip { body, .. }
                | StmtKind::ForTupleUnpack { body, .. }
                | StmtKind::Region { body } => {
                    find_global_assigns(body, globals, out);
                }
                StmtKind::Match { cases, .. } => {
                    for c in cases {
                        find_global_assigns(&c.body, globals, out);
                    }
                }
                _ => {}
            }
        }
    }
    let mut globals_assigned: Vec<String> = Vec::new();
    for func in &program.funcs {
        let mut found = Vec::new();
        find_global_assigns(&func.body, &func.globals, &mut found);
        for (name, value, ty) in found {
            if !globals_assigned.contains(&name) {
                globals_assigned.push(name.clone());
            }
            global_assigns.push((name, value, ty));
        }
    }

    let mut extern_symbol_seed: std::collections::BTreeMap<String, String> = externs
        .iter()
        .map(|e| (e.local_name.clone(), e.symbol.clone()))
        .collect();
    // AX-044: an `extern "C"` declaration calls the C symbol verbatim (`@puts`), not a mangled
    // Archx name.
    for ext in &program.externs {
        extern_symbol_seed.insert(ext.name.clone(), format!("@{}", ext.name));
    }

    // AX-037 (`std.sys`): the stdlib module's wrappers call compiler-emitted intrinsics
    // (`__archx_sys_*`) that have no Archx source body — the process boundary cannot be expressed
    // in the language (there is no raw-pointer type). Inject their signatures and identity symbols
    // here, in the module that *is* `std.sys`, so the wrappers typecheck and emit like any other
    // extern call while the definitions come from `emit_sys_runtime`. Symbols are unmangled
    // (`@__archx_sys_*`, not `@archx_fn_3_sys_...`) so the runtime IR and the call sites agree.
    if module == "std.sys" {
        inject_sys_intrinsics(&mut sigs, &mut extern_symbol_seed);
    }
    // AX-038 (`std.fs`): same mechanism for the file-I/O intrinsics (`__archx_fs_*`).
    if module == "std.fs" {
        inject_fs_intrinsics(&mut sigs, &mut extern_symbol_seed);
    }
    // AX-039 (`std.math`): same mechanism for the libm intrinsics (`__archx_math_*`).
    if module == "std.math" {
        inject_math_intrinsics(&mut sigs, &mut extern_symbol_seed);
    }
    // AX-040 (`std.time`): same mechanism for the clock/sleep/strftime intrinsics
    // (`__archx_time_*`).
    if module == "std.time" {
        inject_time_intrinsics(&mut sigs, &mut extern_symbol_seed);
    }
    // AX-041 (`std.io`): same mechanism for the standard-stream intrinsics (`__archx_io_*`).
    if module == "std.io" {
        inject_io_intrinsics(&mut sigs, &mut extern_symbol_seed);
    }

    let mut cg = Codegen {
        extern_symbols: extern_symbol_seed,
        graph_inits: inits.to_vec(),
        requires_main: require_main,
        is_root: imports.is_root,
        uses_sys,
        sanitizer,
        module: module.to_string(),
        dialect: program.dialect.dialect,
        target,
        visibility,
        strings: StringTable::new(),
        structs: struct_map,
        hierarchy,
        current_class: None,
        enums: enum_layouts,
        sigs,
        methods,
        mutating_method_names,
        adaptive_hints: AdaptiveHints::default(),
        scopes: Vec::new(),
        stmt_temps: Vec::new(),
        mutated_vars: HashSet::new(),
        returned_vars: HashSet::new(),
        loop_stack: Vec::new(),
        loop_bounds: Vec::new(),
        region_stack: Vec::new(),
        func_region_slot: None,
        promo_region_slot: None,
        promo_region_active: false,
        stack_list_request: false,
        promoted_vector_data: HashSet::new(),
        escape_plan: EscapePlan::default(),
        function_has_promotion: false,
        promo_region_alloc_count: 0,
        break_count: 0,
        depth: 0,
        next_tmp: 0,
        next_label: 0,
        terminated: false,
        current_ret: None,
        is_main: false,
        is_script_main: false,
        allocas: String::new(),
        extra_helpers: String::new(),
        emitted_vec_drops: HashSet::new(),
        emitted_vec_clones: HashSet::new(),
        emitted_dict_drops: HashSet::new(),
        emitted_dict_clones: HashSet::new(),
        emitted_enum_drops: HashSet::new(),
        emitted_enum_clones: HashSet::new(),
        emitted_struct_drops: HashSet::new(),
        emitted_struct_clones: HashSet::new(),
        result_layouts: std::collections::BTreeMap::new(),
        emitted_result_drops: HashSet::new(),
        emitted_result_clones: HashSet::new(),
        used_vec_type: any_sig_uses_vec,
        used_str_type: any_sig_uses_str,
        used_dict_type: any_sig_uses_dict,
        used_any_type: any_sig_uses_any,
        referenced_helpers: std::collections::BTreeSet::new(),
        helper_preamble: String::new(),
        used_dict_rt: false,
        used_dict_i64_upsert: false,
        used_dict_i64_lookup: false,
        used_dict_i64_find: false,
        used_dict_str_upsert: false,
        used_dict_str_lookup: false,
        used_dict_str_find: false,
        used_dict_erase: false,
        used_str_print_repr: false,
        used_str_repr: false,
        used_str_from_slice: false,
        used_str_slice: false,
        used_putchar: false,
        used_any_rt: false,
        used_slice_rt: false,
        used_key_fail: false,
        used_type_fail: false,
        used_region: false,
        used_malloc: false,
        used_calloc: false,
        used_realloc: false,
        used_free: false,
        used_memset: false,
        used_memcpy: false,
        used_memmove: false,
        used_smul_ovf: false,
        used_array_print: false,
        used_print_inline: false,
        used_print_float: false,
        used_round_f64: false,
        used_cmp_i64_f64: false,
        used_int_div_exact: false,
        used_str_eq: false,
        used_str_concat: false,
        used_str_print: false,
        used_file_print: false,
        used_str_drop: false,
        used_str_clone: false,
        used_str_promote: false,
        used_str_from_int: false,
        used_str_from_float: false,
        used_int_from_str: false,
        used_float_from_str: false,
        used_input: false,
        used_str_repeat: false,
        used_str_find: false,
        used_str_count: false,
        used_str_starts_ends: false,
        used_str_strip: false,
        used_str_strip_chars: false,
        used_str_case: false,
        used_str_split_ws: false,
        used_str_split_sep: false,
        used_str_replace: false,
        used_str_byte_at: false,
        used_str_cmp: false,
        consts: const_map.clone(),
        declared_globals: HashSet::new(),
        global_slots: HashMap::new(),
        module_global_seeds: Vec::new(),
        deleted_vars: HashSet::new(),
        sort_tmp_slot: None,
        sort_tmp_bytes: 0,
        used_pow_f64: false,
        used_floor_f64: false,
        used_fabs_f64: false,
        used_sqrt_f64: false,
        used_fptosi_sat: false,
        used_bounds_fail: false,
        used_neg_len_fail: false,
        used_pop_empty_fail: false,
        used_div_zero_fail: false,
        used_int_overflow_fail: false,
        used_wrapping: false,
        cur_safety: crate::ast::SafetyOptOuts::default(),
        exc_targets: Vec::new(),
        finally_stack: Vec::new(),
        used_exception_rt: false,
        used_fn_clone_helper: false,
        used_fn_drop_helper: false,
        emitted_fn_any_thunks: HashSet::new(),
        emitted_fn_static_envs: HashSet::new(),
        emitted_closures: HashSet::new(),
        cell_vars: HashMap::new(),
        cell_slots: HashMap::new(),
        emitted_cell_drops: HashSet::new(),
        next_finally_id: 0,
        current_func_name: String::new(),
        in_runtime_thunk: false,
        current_line: 0,
        source_file: source_name.unwrap_or(module).to_string(),
        used_neg_exp_fail: false,
        used_zero_step_fail: false,
        used_parse_fail: false,
        used_value_missing_fail: false,
        used_copysign_f64: false,
        used_rint_f64: false,
        pending_break_flag: None,
        used_sprintf_fmt: false,
        used_int_to_base_raw: false,
        used_str_percent_suffix: false,
        used_str_pad: false,
        used_int_to_base_str: false,
        used_assert_fail: false,
        used_oom_fail: false,
        used_bigint: false,
        used_bigint_narrow_fail: false,
        used_str_cp: false,
        used_str_ucase: false,
        used_str_title: false,
        used_str_pad_cp: false,
        used_str_classify: false,
        used_cstr_from_str: false,
        used_str_from_cstr: false,
        proofs: ProofRegistry::default(),
        gen_ctx: None,
        used_generator: false,
    };

    // AX-048: pre-register every `Result[T, E]` layout reachable from a signature, method,
    // struct field, enum payload or module constant so the module preamble declares each
    // `%ArchxResult_*` before any function names it.
    {
        let mut seed_types: Vec<Type> = Vec::new();
        for sig in cg.sigs.values() {
            seed_types.extend(sig.params.iter().cloned());
            if let Some(r) = &sig.ret {
                seed_types.push(r.clone());
            }
        }
        for sig in cg.methods.values() {
            seed_types.extend(sig.params.iter().cloned());
            if let Some(r) = &sig.ret {
                seed_types.push(r.clone());
            }
        }
        for fields in cg.structs.values() {
            seed_types.extend(fields.iter().map(|p| p.ty.clone()));
        }
        for edef in &program.enums {
            for v in &edef.variants {
                seed_types.extend(v.fields.iter().cloned());
            }
        }
        for (ty, _) in cg.consts.values() {
            seed_types.push(ty.clone());
        }
        for t in seed_types {
            cg.note_result_type(&t);
        }
    }

    let loop_promote_vars: std::collections::HashSet<String> =
        if program.dialect.dialect == crate::dialect::Dialect::Compat {
            let mut found = std::collections::HashSet::new();
            for func in &program.funcs {
                for name in adaptive_hints::loop_float_promote_vars(&func.body) {
                    found.insert(name);
                }
            }
            found
        } else {
            std::collections::HashSet::new()
        };

    let mut bodies = String::new();
    for sdef in &program.structs {
        for m in &sdef.methods {
            cg.gen_method(&sdef.name, m, &mut bodies)?;
        }
    }
    for name in &globals_assigned {
        let ty = const_map
            .get(name)
            .map(|(ty, _)| ty.clone())
            .or_else(|| module_script_binding_type(&program, name))
            .or_else(|| {
                global_assigns
                    .iter()
                    .rev()
                    .find(|(n, _, _)| n == name)
                    .and_then(|(_, value, ty)| {
                        ty.clone()
                            .or_else(|| module_binding_expr_type(&value.kind))
                    })
            })
            .map(|ty| if ty == Type::Void { Type::Any } else { ty })
            .unwrap_or(Type::Int);
        // A8: a module-level `int` promoted inside a loop needs a dynamic slot so each
        // iteration can widen independently instead of failing at compile time.
        let ty = if loop_promote_vars.contains(name) {
            Type::Any
        } else {
            ty
        };
        let sym = format!("@g.{}", sanitize_symbol(name));
        cg.global_slots.insert(name.clone(), (ty, sym));
        if let Some((_, value)) = const_map.get(name) {
            cg.module_global_seeds.push((name.clone(), value.clone()));
        }
    }
    // `del`-free module storage: each slot is defined once below.
    let mut global_slot_defs = String::new();
    for (name, (ty, sym)) in cg.global_slots.iter().map(|(n, v)| (n.clone(), v.clone())) {
        let _ = name;
        let _ = writeln!(global_slot_defs, "{sym} = global {} zeroinitializer", ir_type(&ty));
    }

    // `main` seeds the slots from their module-level literal (see `gen_module_globals_init`).
    for func in &program.funcs {
        cg.gen_func(func, &mut bodies)?;
    }
    // AX-052: vtable/descriptor globals and per-class destructors.
    let mut hierarchy_ir = String::new();
    cg.emit_class_hierarchy_ir(&program, &mut hierarchy_ir)?;
    // AX-060: when dynamic `any` can hold user structs/enums (tag 10), pre-emit per-type
    // drop/clone helpers so the runtime dispatchers can call them without mutable codegen state.
    cg.prepare_any_user_helpers();

    cg.referenced_helpers = collect_referenced_helpers(&[
        &bodies,
        &hierarchy_ir,
        &cg.extra_helpers,
        &global_slot_defs,
    ]);
    cg.propagate_any_rt_flags();
    // AX-020: helpers reference helpers, and `finalize_hash_any_runtime_flags` both reads
    // `referenced_helpers` (to derive the support-runtime flags) and appends per-type clone/drop
    // helpers to `extra_helpers` (adding new references). Everything here is monotonic and the
    // `ensure_*` calls are idempotent, so loop to a fixpoint: the gates and the emitted helper
    // text are then consistent by construction.
    loop {
        let before = cg.referenced_helpers.len();
        cg.collect_helper_references();
        cg.finalize_hash_any_runtime_flags();
        for name in collect_referenced_helpers(&[&cg.extra_helpers]) {
            cg.referenced_helpers.insert(name);
        }
        if cg.referenced_helpers.len() == before {
            break;
        }
    }
    cg.collect_helper_references();
    cg.finalize_runtime_flags();

    if cg.used_str_eq
        || cg.used_str_concat
        || cg.used_str_print
        || cg.used_file_print
        || cg.used_str_drop
        || cg.used_str_clone
        || cg.used_str_from_slice
        || cg.used_str_promote
        || cg.used_str_from_int
        || cg.used_str_from_float
        || cg.used_int_from_str
        || cg.used_float_from_str
        || cg.used_input
        || cg.used_str_repeat
        || cg.used_str_find
        || cg.used_str_count
        || cg.used_str_starts_ends
        || cg.used_str_strip
        || cg.used_str_strip_chars
        || cg.used_str_case
        || cg.used_str_title
        || cg.used_str_split_ws
        || cg.used_str_split_sep
        || cg.used_str_replace
        || cg.used_str_byte_at
        || cg.used_str_cmp
        || cg.used_assert_fail
    {
        cg.used_str_type = true;
    }
    if cg.used_str_split_ws || cg.used_str_split_sep {
        cg.used_vec_type = true;
    }
    if cg.used_str_concat {
        cg.used_str_clone = true;
    }

    let mut out = String::new();
    out.push_str("; Archx LLVM IR module\n");
    out.push_str(&dialect_flag(&program.dialect));
    out.push('\n');

    if cg.used_vec_type {
        out.push_str("%ArchxVec = type { i64, i64, ptr }\n");
    }
    if cg.used_str_type || cg.dialect == crate::dialect::Dialect::Compat {
        out.push_str("%ArchxStr = type { i64, i64 }\n");
    }
    if cg.used_bigint {
        out.push_str("%ArchxBig = type { i64, ptr }\n");
    }
    if cg.used_dict_type {
        out.push_str("%ArchxDictHdr = type { i64, i64, i64, ptr, ptr, ptr, ptr, i64 }\n");
    }
    if cg.used_any_type {
        out.push_str("%ArchxAny = type { i64, i64, i64 }\n");
    }
    if cg.used_region {
        out.push_str("%ArchxRegion = type { ptr, ptr, ptr, ptr }\n");
    }
    if cg.dialect == crate::dialect::Dialect::Compat {
        out.push_str("%ArchxExc = type { i64, i64, %ArchxStr, ptr }\n");
        out.push_str("%ArchxExcFrame = type { ptr, ptr, i64, ptr }\n");
    }
    for edef in &program.enums {
        let info = &cg.enums[&edef.name];
        if info.payload_words == 0 {
            let _ = writeln!(out, "%ArchxEnum_{} = type {{ i64 }}", edef.name);
        } else {
            let _ = writeln!(
                out,
                "%ArchxEnum_{} = type {{ i64, [{} x i64] }}",
                edef.name, info.payload_words
            );
        }
    }
    for (key, words) in &cg.result_layouts {
        let _ = writeln!(out, "%ArchxResult_{key} = type {{ i1, [{words} x i64] }}");
    }
    for sname in &ordered_structs {
        if cg.hierarchy.is_boxed(sname) {
            // AX-052: boxed classes expose a one-pointer handle as `%ArchxStruct_X`; the heap
            // payload is `%ArchxObj_X = { vtable, refcount, <base fields>, <own fields> }`.
            let _ = writeln!(out, "%ArchxStruct_{sname} = type {{ ptr }}");
            let fields = &cg.structs[sname];
            let _ = write!(out, "%ArchxObj_{sname} = type {{ ptr, i64");
            for f in fields.iter() {
                out.push_str(", ");
                out.push_str(&ir_type(&f.ty));
            }
            out.push_str(" }\n");
            continue;
        }
        let fields = &cg.structs[sname];
        let _ = write!(out, "%ArchxStruct_{sname} = type {{ ");
        for (i, f) in fields.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            out.push_str(&ir_type(&f.ty));
        }
        out.push_str(" }\n");
    }
    let mut trait_names: Vec<&String> = cg.hierarchy.trait_names.iter().collect();
    trait_names.sort();
    for tname in trait_names {
        let _ = writeln!(out, "%ArchxStruct_{tname} = type {{ ptr }}");
    }

    // AX-033: every imported function this module may call is declared here (sorted by symbol
    // via the BTreeMap, AX-012) and defined in the dependency's own object. The declares sit
    // after the type declarations so their signatures can name %Archx* types. Unused declares
    // are legal and free.
    let mut declared: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
    for (local, symbol) in &cg.extern_symbols {
        if !declared.insert(symbol.as_str()) {
            continue; // two local names may alias one defining-module symbol
        }
        // AX-037: the `__archx_sys_*` intrinsics are *defined* in this module's own runtime
        // (`emit_sys_runtime`), not in another object. A `declare` here would collide with that
        // `define` — LLVM forbids declare+define of one function in one module — so the std.sys
        // module skips the declare and lets the forward reference resolve to the definition.
        // AX-038: the same holds for the `__archx_fs_*` intrinsics in the `std.fs` module.
        if module == "std.sys" && symbol.starts_with("@__archx_sys_") {
            continue;
        }
        if module == "std.fs" && symbol.starts_with("@__archx_fs_") {
            continue;
        }
        // AX-039: the same holds for the `__archx_math_*` intrinsics in the `std.math` module.
        if module == "std.math" && symbol.starts_with("@__archx_math_") {
            continue;
        }
        // AX-040: and for the `__archx_time_*` intrinsics in the `std.time` module.
        if module == "std.time" && symbol.starts_with("@__archx_time_") {
            continue;
        }
        // AX-041: and for the `__archx_io_*` intrinsics in the `std.io` module.
        if module == "std.io" && symbol.starts_with("@__archx_io_") {
            continue;
        }
        let sig = &cg.sigs[local];
        if sig.c_abi {
            // AX-044: `extern "C"` declarations use the C ABI (default calling convention,
            // `i32` for `int`, `double` for `float`, `ptr` for `ptr`/`cstr`, and target-specific
            // struct coercion matching clang).
            let (ret_decl, sret) = ffi::c_abi_return(sig.ret.as_ref(), &cg.structs, cg.target);
            let mut param_decls: Vec<String> = Vec::new();
            if let Some(sret_param) = sret {
                param_decls.push(sret_param);
            }
            for p in &sig.params {
                param_decls.extend(ffi::c_abi_param_decls(p, &cg.structs, cg.target));
            }
            let _ = writeln!(
                out,
                "declare {ret_decl} {symbol}({})",
                param_decls.join(", ")
            );
            continue;
        }
        let ret_ir = if sig.is_generator {
            "ptr".to_string()
        } else {
            ir_ret_type(sig.ret.as_ref())
        };
        let params = sig
            .params
            .iter()
            .map(ir_type)
            .collect::<Vec<_>>()
            .join(", ");
        let _ = writeln!(out, "declare fastcc {ret_ir} {symbol}({params})");
    }
    // AX-033: the root's `main` calls each dependency's module init; declare them so the call
    // sites resolve. (A dependency's own init *definition* is its script-`main` body.)
    for init in &cg.graph_inits {
        if declared.insert(init.as_str()) {
            let _ = writeln!(out, "declare fastcc void {init}()");
        }
    }
    // AX-037: the root's `main` also seeds `std.sys` with `argc`/`argv`; the definition lives in
    // the `std.sys` object's compiler-emitted runtime, so the declare is emitted only when that
    // module is linked in.
    if require_main && cg.uses_sys {
        out.push_str("declare fastcc void @__archx_sys_init(i64, ptr)\n");
    }
    if cg.used_vec_type
        || cg.used_str_type
        || cg.used_dict_type
        || cg.used_any_type
        || cg.used_region
        || !program.enums.is_empty()
        || !ordered_structs.is_empty()
    {
        out.push('\n');
    }

    emit_cstr_global(&mut out, "@.fmt.str", "%s\n");
    emit_cstr_global(&mut out, "@.fmt.int", "%lld\n");
    // The compat contract prints `repr()`: `True`/`False`, exactly as CPython does (AX-007).
    let (true_word, false_word) = program.dialect.dialect.bool_words();
    emit_cstr_global(&mut out, "@.str.true", true_word);
    emit_cstr_global(&mut out, "@.str.false", false_word);
    // A container's elements are rendered with `repr()` in compat, so a `list[str]` prints `['a']`.
    if program.dialect.dialect.container_repr() {
        emit_cstr_global(&mut out, "@.fmt.str.repr", "'%s'");
    } else {
        emit_cstr_global(&mut out, "@.fmt.str.repr", "%s");
    }
    if cg.used_print_inline || cg.used_array_print {
        emit_cstr_global(&mut out, "@.fmt.int.elem", "%lld");
        emit_cstr_global(&mut out, "@.fmt.str.elem", "%s");
        emit_cstr_global(&mut out, "@.str.none", "None");
    }
    if cg.used_array_print {
        emit_cstr_global(&mut out, "@.fmt.lbrack", "[");
        emit_cstr_global(&mut out, "@.fmt.sep", ", ");
        emit_cstr_global(&mut out, "@.fmt.rbrack", "]\n");
        emit_cstr_global(&mut out, "@.fmt.rbrack.inline", "]");
    }
    if cg.used_print_float || cg.used_str_from_float {
        // AX-069: shortest round-trip decimal is found by widening the precision from 1 to 17
        // (CPython's repr uses the minimal number of significant digits, e.g. 5e-324).
        emit_cstr_global(&mut out, "@.fmt.gprec", "%.*g");
    }
    if cg.used_round_f64 {
        emit_cstr_global(&mut out, "@.fmt.precf", "%.*f");
        emit_cstr_global(&mut out, "@.fmt.f30", "%.30f");
    }
    for (i, value) in cg.strings.values.iter().enumerate() {
        // `align 4` guarantees low 2 tag bits == 00 (`STATIC` tag) on all targets.
        emit_cstr_global_aligned(&mut out, &format!("@.str.{i}"), value, 4);
    }
    out.push('\n');
    out.push_str(&hierarchy_ir);
    out.push_str(&global_slot_defs);
    if !cg.global_slots.is_empty() {
        out.push('\n');
    }

    out.push_str(&bodies);
    out.push_str(&wrapper_ir);
    out.push_str(&cg.extra_helpers);
    cg.emit_runtime_helpers(&mut out);
    cg.emit_exception_runtime(&mut out);
    cg.emit_pythonic_runtime_helpers(&mut out);
    cg.emit_hash_any_runtime_helpers(&mut out);
    // (bigint defines ride in `helper_preamble` — emitted per-helper by the fixpoint above.)
    cg.emit_unicode_runtime(&mut out);

    out.push_str(&dialect_flag_defs(
        &program.dialect,
        cg.used_wrapping,
        &module_safety_opt_outs(&program),
        &hardening,
    ));
    // AX-098: apply the selected sanitizer profile's IR-side instrumentation (UBSan checks,
    // CFI !type metadata, safestack/shadowcallstack function attributes). No-op for None and
    // for ASan/MSan/TSan/HWASan, whose passes run inside clang on emitted IR.
    let out = sanitize_ir::apply(&out, cg.sanitizer)?;
    // AX-097: the hardened profile's effective switches live in the IR (clang's
    // `-fstack-protector-strong` / `-fcf-protection` flags are frontend-only and ignored on
    // `.ll` input): add `sspstrong` / stack-clash / branch-protection function attributes.
    let out = hardening.apply_function_attributes(&out);
    // AX-068: enforce the proof invariant on the finished module and attach the machine-
    // readable `!archx.proofs` registry (`nsw`/`nuw` without a compatible proof is an
    // internal error, never silently emitted).
    // AX-020: first drop any private runtime helper definitions no emitted code reaches (flags
    // can be conservative for compat exception paths and helper families), so dead runtime
    // helpers never reach the artifact.
    let out = prune::prune_dead_private_helpers(&out);
    let out = proofs::attach_and_audit_proofs(&out)?;
    Ok((out, exports, cg.proofs.take()))
}

/// Every `@archx_*` helper name referenced by already-emitted IR chunks (AX-020).
pub(super) fn collect_referenced_helpers(chunks: &[&str]) -> std::collections::BTreeSet<String> {
    let mut set = std::collections::BTreeSet::new();
    for chunk in chunks {
        let mut rest = *chunk;
        while let Some(at) = rest.find('@') {
            rest = &rest[at + 1..];
            let name: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            if name.starts_with("archx_") {
                set.insert(name);
            }
        }
    }
    set
}

/// Emits a runtime block kept as one source string *per helper* (AX-020 pattern): the block is
/// split at `define` boundaries and only the segments whose `@archx_*` name is in `referenced`
/// survive. Helper→helper references are resolved by the caller's fixpoint loop
/// (`collect_helper_references`), so a segment may freely call a sibling emitted in a later
/// round. The comment preamble is emitted only when at least one helper is, and trailing
/// `declare` lines (LLVM intrinsics — prototypes, never dead code) are re-attached at the end.
pub(super) fn emit_referenced_segments(
    out: &mut String,
    block: &str,
    referenced: &std::collections::BTreeSet<String>,
) {
    // Detach trailing `declare` lines so they survive independently of which define is last.
    let (defs, declares) = match block.find("\ndeclare ") {
        Some(p) => (&block[..p], &block[p..]),
        None => (block, ""),
    };
    let mut marks = Vec::new();
    let mut from = 0;
    while let Some(p) = defs[from..].find("\ndefine ") {
        marks.push(from + p + 1);
        from += p + 1;
    }
    if marks.is_empty() {
        return;
    }
    let mut emitted = false;
    for (i, &m) in marks.iter().enumerate() {
        let end = if i + 1 < marks.len() { marks[i + 1] } else { defs.len() };
        let seg = &defs[m..end];
        let Some(at) = seg.find('@') else { continue };
        let name_end = seg[at..].find('(').map(|e| at + e).unwrap_or(seg.len());
        if referenced.contains(&seg[at + 1..name_end]) {
            if !emitted {
                out.push_str(&defs[..marks[0]]); // the comment preamble, once
                emitted = true;
            }
            out.push_str(seg);
        }
    }
    if emitted {
        out.push_str(declares);
    }
}

pub(super) fn validate_type<V>(
    ty: &Type,
    structs: &HashMap<String, Vec<Param>>,
    enums: &HashMap<String, V>,
    span: Span,
) -> Result<()> {
    match ty {
        Type::Int
        | Type::Float
        | Type::Bool
        | Type::Str
        | Type::Any
        | Type::Void
        | Type::BigInt
        | Type::Ptr
        | Type::CStr
        | Type::Exception => Ok(()),
        Type::Array(inner) | Type::Optional(inner) => validate_type(inner, structs, enums, span),
        Type::Fn { params, ret } => {
            for p in params {
                if *p == Type::Void {
                    return Err(Diagnostic::new(
                        "a function parameter cannot have type `void` / `None`",
                        span,
                    ));
                }
                validate_type(p, structs, enums, span)?;
            }
            validate_type(ret, structs, enums, span)
        }
        Type::Result { ok, err } => {
            if *ok.as_ref() == Type::Void || *err.as_ref() == Type::Void {
                return Err(Diagnostic::new(
                    "E0404: `Result[T, E]` cannot use `None` / `void` as its success or error type",
                    span,
                ));
            }
            validate_type(ok, structs, enums, span)?;
            validate_type(err, structs, enums, span)
        }
        Type::Tuple(items) => {
            for t in items {
                validate_type(t, structs, enums, span)?;
            }
            Ok(())
        }
        Type::Dict(k, v) => {
            if !k.is_hashable_key() {
                return Err(Diagnostic::new(
                    format!("dict key type `{}` is not hashable", k.name()),
                    span,
                ));
            }
            validate_type(k, structs, enums, span)?;
            validate_type(v, structs, enums, span)
        }
        Type::Set(inner) => {
            if !inner.is_hashable_key() {
                return Err(Diagnostic::new(
                    format!("set element type `{}` is not hashable", inner.name()),
                    span,
                ));
            }
            validate_type(inner, structs, enums, span)
        }
        Type::Struct(name) => {
            if structs.contains_key(name) {
                Ok(())
            } else {
                Err(Diagnostic::new(format!("unknown type `{name}`"), span))
            }
        }
        Type::Enum(name) => {
            if enums.contains_key(name) {
                Ok(())
            } else {
                Err(Diagnostic::new(format!("unknown enum `{name}`"), span))
            }
        }
        Type::GenericInst { name, args } => {
            for a in args {
                validate_type(a, structs, enums, span)?;
            }
            if structs.contains_key(name) || structs.contains_key(&generic_inst_name(name, args)) {
                Ok(())
            } else {
                Err(Diagnostic::new(
                    format!(
                        "generic type `{}` is not defined (define `class {}[...]:`)",
                        ty.name(),
                        name
                    ),
                    span,
                ))
            }
        }
    }
}

/// Canonical monomorphized name of a generic instantiation (`Box[int]` -> `Box__i`).
pub(super) fn generic_inst_name(name: &str, args: &[Type]) -> String {
    let keys: Vec<String> = args.iter().map(type_mangle_key).collect();
    format!("{name}__{}", keys.join("_"))
}

pub(super) fn mark_type_usage(
    ty: &Type,
    used_vec: &mut bool,
    used_str: &mut bool,
    used_dict: &mut bool,
    used_any: &mut bool,
) {
    match ty {
        Type::Array(inner) => {
            *used_vec = true;
            mark_type_usage(inner, used_vec, used_str, used_dict, used_any);
        }
        Type::Optional(inner) => {
            mark_type_usage(inner, used_vec, used_str, used_dict, used_any);
        }
        Type::Fn { params, ret } => {
            for p in params {
                mark_type_usage(p, used_vec, used_str, used_dict, used_any);
            }
            mark_type_usage(ret, used_vec, used_str, used_dict, used_any);
        }
        Type::Result { ok, err } => {
            mark_type_usage(ok, used_vec, used_str, used_dict, used_any);
            mark_type_usage(err, used_vec, used_str, used_dict, used_any);
        }
        Type::Tuple(items) => {
            for t in items {
                mark_type_usage(t, used_vec, used_str, used_dict, used_any);
            }
        }
        Type::Dict(k, v) => {
            *used_dict = true;
            mark_type_usage(k, used_vec, used_str, used_dict, used_any);
            mark_type_usage(v, used_vec, used_str, used_dict, used_any);
        }
        Type::Set(inner) => {
            *used_dict = true;
            mark_type_usage(inner, used_vec, used_str, used_dict, used_any);
        }
        Type::GenericInst { args, .. } => {
            for a in args {
                mark_type_usage(a, used_vec, used_str, used_dict, used_any);
            }
        }
        Type::Any => {
            *used_any = true;
            *used_str = true;
            *used_vec = true;
            *used_dict = true;
        }
        Type::Str => *used_str = true,
        _ => {}
    }
}

fn collect_struct_deps(ty: &Type, out: &mut Vec<String>) {
    match ty {
        Type::Struct(dep) => out.push(dep.clone()),
        Type::GenericInst { name, args } => {
            out.push(generic_inst_name(name, args));
            for t in args {
                collect_struct_deps(t, out);
            }
        }
        Type::Optional(inner) => collect_struct_deps(inner, out),
        Type::Fn { params, ret } => {
            for p in params {
                collect_struct_deps(p, out);
            }
            collect_struct_deps(ret, out);
        }
        Type::Result { ok, err } => {
            collect_struct_deps(ok, out);
            collect_struct_deps(err, out);
        }
        Type::Tuple(items) => {
            for t in items {
                collect_struct_deps(t, out);
            }
        }
        _ => {}
    }
}

pub(super) fn topo_sort_structs(
    defs: &[StructDef],
    map: &HashMap<String, Vec<Param>>,
    spans: &HashMap<String, Span>,
) -> Result<Vec<String>> {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum State {
        Visiting,
        Visited,
    }
    let mut state: HashMap<String, State> = HashMap::new();
    let mut ordered = Vec::new();

    pub(super) fn dfs(
        name: &str,
        map: &HashMap<String, Vec<Param>>,
        spans: &HashMap<String, Span>,
        state: &mut HashMap<String, State>,
        ordered: &mut Vec<String>,
    ) -> Result<()> {
        match state.get(name).copied() {
            Some(State::Visited) => return Ok(()),
            Some(State::Visiting) => {
                return Err(Diagnostic::new(
                    format!("recursive struct `{name}` has infinite size"),
                    spans[name],
                ));
            }
            None => {}
        }
        state.insert(name.to_string(), State::Visiting);
        let mut deps = Vec::new();
        for f in &map[name] {
            collect_struct_deps(&f.ty, &mut deps);
        }
        for dep in deps {
            dfs(&dep, map, spans, state, ordered)?;
        }
        state.insert(name.to_string(), State::Visited);
        ordered.push(name.to_string());
        Ok(())
    }

    for d in defs {
        dfs(&d.name, map, spans, &mut state, &mut ordered)?;
    }
    Ok(ordered)
}
