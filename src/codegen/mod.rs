//! LLVM IR code generation orchestrator: program/type resolution, emission ordering, and the
//! runtime-helper reference fixpoint. The `Codegen` state struct and its scope/temp helpers live
//! in `state`; symbol mangling and Type→IR strings live in `ir_text`; each lowering pass
//! (expressions, statements, loops, collections, …) has its own module.

mod analysis;
mod any;
mod assign;
mod builtins_scalar;
mod calls;
mod collections;
mod comprehensions;
mod sets;
mod sort;
mod slicing;
mod expr;
mod expr_bigint;
mod expr_binary;
mod generics;
mod io;
mod infer;
mod loops;
mod list_methods;
mod memory;
mod methods;
mod ownership;
mod pattern_match;
mod runtime;
mod runtime_bigint;
mod runtime_dict;
mod runtime_hash_any;
mod runtime_unicode;
mod unicode_case;
mod runtime_py;
mod runtime_py_conv;
mod runtime_py_misc;
mod runtime_py_strmeth;
mod runtime_sys;
mod runtime_fs;
mod runtime_math;
mod runtime_slice;
mod stmt;
mod str_methods;
mod tuples_enums;
mod zip_loops;
#[cfg(test)]
mod tests;
mod ir_text;
mod state;

pub use ir_text::{mangle_init_fn, mangle_public_fn};
pub(in crate::codegen) use ir_text::*;
pub(in crate::codegen) use state::*;

use self::analysis::*;
use self::generics::*;
use self::tuples_enums::*;
use crate::ast::{
    AssignTarget, EnumDef, Expr, ExprKind, Func, Param, Program, Stmt, StmtKind, StructDef, Type,
};
use crate::diag::{Diagnostic, Result, Span};
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;

pub(super) const BUILTINS: [&str; 5] = ["print", "input", "len", "push", "pop"];
pub(super) const PRIMITIVE_TYPES: [&str; 6] = ["int", "float", "bool", "string", "str", "void"];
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
/// Lowers a program and records `source_name` as the module's `source_filename`.
///
/// clang names the object's file symbol after the *input file it was handed*, which for Archx is a
/// temporary `.ll` with a fresh PID in it. That made every link produce a different binary and embedded
/// a sandbox path in shipped executables (AX-012). `source_filename` overrides it, so the compiled
/// object depends only on the source text.
pub fn lower_with_source(
    raw_program: &Program,
    module: &str,
    source_name: Option<&str>,
    visibility: SymbolVisibility,
) -> Result<String> {
    lower_graph_module(
        raw_program,
        module,
        source_name,
        &GraphImports {
            is_root: true,
            ..GraphImports::default()
        },
        visibility,
    )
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
    pub ret: Option<Type>,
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
    pub is_root: bool,
    /// AX-037: whether `std.sys` is linked into this program. Only then does the root's `main`
    /// emit the `@__archx_sys_init(argc, argv)` call — the symbol is defined in the `std.sys`
    /// object, so emitting the call without linking that object would fail the link.
    pub uses_sys: bool,
}

impl GraphImports {
    /// An empty import surface (a module with no imports at all).
    pub fn empty() -> Self {
        Self::default()
    }
}

/// The type a literal expression has when it stands alone (`Int(3)` -> `int`), or `None` for a
/// non-literal initializer (checked on the normal expression path instead).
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
pub fn lower_graph_module(
    raw_program: &Program,
    module: &str,
    source_name: Option<&str>,
    imports: &GraphImports,
    visibility: SymbolVisibility,
) -> Result<String> {
    let mut ir = lower_module(raw_program, module, imports, visibility)?;
    if let Some(name) = source_name {
        // Inserted after the header comment so `--emit-ir` output stays readable.
        let header_end = ir
            .find('\n')
            .map(|i| i + 1)
            .unwrap_or(0);
        let line = format!("source_filename = {}\n", quote_ir_string(name));
        ir.insert_str(header_end, &line);
    }
    Ok(ir)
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
    imports: &GraphImports,
    visibility: SymbolVisibility,
) -> Result<String> {
    let externs = &imports.externs;
    let extern_consts = &imports.extern_consts;
    let inits = &imports.inits;
    let is_root = imports.is_root;
    let uses_sys = imports.uses_sys;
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
        enums: program.enums.clone(),
        funcs: program
            .funcs
            .iter()
            .filter(|f| f.type_params.is_empty())
            .cloned()
            .collect(),
        consts: program.consts.clone(),
    };

    for sdef in &program.structs {
        if BUILTINS.contains(&sdef.name.as_str()) || PRIMITIVE_TYPES.contains(&sdef.name.as_str()) {
            return Err(Diagnostic::new(
                format!("`{}` is a reserved name and cannot be a class/struct", sdef.name),
                sdef.span,
            ));
        }
        if struct_map.contains_key(&sdef.name) || enum_names.contains(&sdef.name) {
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
        struct_map.insert(sdef.name.clone(), sdef.fields.clone());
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

    for sdef in &program.structs {
        for f in &sdef.fields {
            validate_type(&f.ty, &struct_map, &enum_defs_map, sdef.span)?;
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
    let mut mutating_method_names: HashSet<String> = ["append", "pop", "clear", "sort", "reverse", "extend"]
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
            let self_by_ptr = m.name == "__init__" || method_mutates_self(&m.params, &m.body);
            if self_by_ptr {
                mutating_method_names.insert(m.name.clone());
            }
            methods.insert(
                key,
                MethodSig {
                    ir_name: mangle_method(module, &sdef.name, &m.name),
                    self_by_ptr,
                    params: m.params[1..].iter().map(|p| p.ty.clone()).collect(),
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

        sigs.insert(
            func.name.clone(),
            FuncSig {
                params: func.params.iter().map(|p| p.ty.clone()).collect(),
                param_names: func.params.iter().map(|p| p.name.clone()).collect(),
                defaults: func.params.iter().map(|p| p.default.clone()).collect(),
                ret,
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
        sigs.insert(
            e.local_name.clone(),
            FuncSig {
                params: e.params.clone(),
                param_names: e.param_names.clone(),
                defaults: e.defaults.clone(),
                // `-> void` is the absence of a value: normalize to `None` exactly as the local
                // `fn`/method tables do above, so the call emitter takes the void path (no result
                // name on a `call void`). The graft plan carries `Some(Void)` verbatim, so an
                // imported `-> void` function would otherwise emit `%t = call void ...`.
                ret: match &e.ret {
                    Some(Type::Void) | None => None,
                    other => other.clone(),
                },
            },
        );
        // AX-037: an imported signature's types are emitted into this module's `declare` lines
        // (the AX-033 extern-declare loop names `%ArchxStr`/`%ArchxVec`/... for them), so they
        // count as *used* here even when the caller never materializes the value in a way that
        // would otherwise flip the flag. Without this, `from std.sys import getenv` followed by
        // only scalar use emits `declare fastcc %ArchxStr ...` with no `%ArchxStr = type`.
        for p in &e.params {
            mark_type_usage(
                p,
                &mut any_sig_uses_vec,
                &mut any_sig_uses_str,
                &mut any_sig_uses_dict,
                &mut any_sig_uses_any,
            );
        }
        if let Some(ret) = &e.ret {
            mark_type_usage(
                ret,
                &mut any_sig_uses_vec,
                &mut any_sig_uses_str,
                &mut any_sig_uses_dict,
                &mut any_sig_uses_any,
            );
        }
    }

    if is_root && !sigs.contains_key("main") {
        return Err(Diagnostic::new("no `main` function found", Span::new(1, 1)));
    }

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
        if let (Some(t), lit_ty) = (&c.ty, literal_type(&c.value.kind)) {
            if let Some(lt) = lit_ty {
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
                        origin: s.origin.clone(),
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

    let mut cg = Codegen {
        extern_symbols: extern_symbol_seed,
        graph_inits: inits.to_vec(),
        requires_main: is_root,
        uses_sys,
        module: module.to_string(),
        dialect: program.dialect.dialect,
        visibility,
        strings: StringTable::new(),
        structs: struct_map,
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
        break_count: 0,
        depth: 0,
        next_tmp: 0,
        next_label: 0,
        terminated: false,
        current_ret: None,
        is_main: false,
        allocas: String::new(),
        extra_helpers: String::new(),
        emitted_vec_drops: HashSet::new(),
        emitted_vec_clones: HashSet::new(),
        emitted_dict_drops: HashSet::new(),
        emitted_dict_clones: HashSet::new(),
        emitted_enum_drops: HashSet::new(),
        emitted_enum_clones: HashSet::new(),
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
        used_str_eq: false,
        used_str_concat: false,
        used_str_print: false,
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
        used_str_starts_ends: false,
        used_str_strip: false,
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
        used_str_pad_cp: false,
    };

    let mut bodies = String::new();
    for sdef in &program.structs {
        for m in &sdef.methods {
            cg.gen_method(&sdef.name, m, &mut bodies)?;
        }
    }
    for name in &globals_assigned {
        let ty = match const_map.get(name) {
            Some((ty, _)) => ty.clone(),
            None => Type::Int,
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

    cg.referenced_helpers = collect_referenced_helpers(&[&bodies, &cg.extra_helpers, &global_slot_defs]);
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
        || cg.used_str_starts_ends
        || cg.used_str_strip
        || cg.used_str_case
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
    if cg.used_str_type {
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
    for sname in &ordered_structs {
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
        let sig = &cg.sigs[local];
        let ret_ir = ir_ret_type(sig.ret.as_ref());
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
    if is_root && cg.uses_sys {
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
        emit_cstr_global(&mut out, "@.fmt.g15", "%.15g");
        emit_cstr_global(&mut out, "@.fmt.g16", "%.16g");
        emit_cstr_global(&mut out, "@.fmt.g17", "%.17g");
    }
    for (i, value) in cg.strings.values.iter().enumerate() {
        // `align 4` guarantees low 2 tag bits == 00 (`STATIC` tag) on all targets.
        emit_cstr_global_aligned(&mut out, &format!("@.str.{i}"), value, 4);
    }
    out.push('\n');
    out.push_str(&global_slot_defs);
    if !cg.global_slots.is_empty() {
        out.push('\n');
    }

    out.push_str(&bodies);
    out.push_str(&cg.extra_helpers);
    cg.emit_runtime_helpers(&mut out);
    cg.emit_pythonic_runtime_helpers(&mut out);
    cg.emit_hash_any_runtime_helpers(&mut out);
    // (bigint defines ride in `helper_preamble` — emitted per-helper by the fixpoint above.)
    cg.emit_unicode_runtime(&mut out);

    out.push_str(&dialect_flag_defs(
        &program.dialect,
        cg.used_wrapping,
        &module_safety_opt_outs(&program),
    ));
    Ok(out)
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

/// The module flag that records which contract this IR was lowered against (AX-013).
///
/// It is carried as a comment *and* as LLVM named metadata, so the flag survives in the `.ll` file:
/// anyone holding only the IR can tell compat from native without reparsing the source, and two
/// dialect builds of one module never produce byte-identical IR.
fn dialect_flag(spec: &crate::dialect::DialectSpec) -> String {
    let source = match spec.source {
        crate::dialect::DialectSource::Directive => "directive",
        crate::dialect::DialectSource::Cli => "cli",
    };
    format!(
        "; archx.dialect={} version={} source={source}\n",
        spec.dialect.name(),
        spec.version
    )
}

/// The same flag for a machine reader, as an `llvm.module.flags` metadata pair.
///
/// Module flags are the only place LLVM lets a frontend record a module-level property that
/// survives `llvm-as`/`opt`/`clang` without being attached to a declaration. Behaviour bit 1 means
/// `Error`: a linker that sees two modules claiming different dialects fails instead of silently
/// picking one — exactly the mistake this flag exists to prevent.
fn dialect_flag_defs(
    spec: &crate::dialect::DialectSpec,
    wrapping: bool,
    safety_opt_outs: &[&str],
) -> String {
    // `archx.wrapping` records that this module deliberately uses modular arithmetic through
    // `wrapping_*`. It is part of the artifact, so a binary that opted out of trapping `int`
    // arithmetic is identifiable from its IR alone — the opt-out cannot be a silent property of a
    // source file nobody kept (AX-002).
    // `archx.safety_optouts` names every safety check a function in this module opted out of
    // through `@archx.*` decorators (AX-022): like `archx.wrapping`, the trade must be visible in
    // the artifact, not just in source nobody kept.
    let opt_outs = if safety_opt_outs.is_empty() {
        "none".to_string()
    } else {
        safety_opt_outs.join(",")
    };
    format!(
        "\n!llvm.module.flags = !{{!0, !1, !2, !3}}\n\
         !0 = !{{i32 1, !\"archx.dialect\", !\"{}\"}}\n\
         !1 = !{{i32 1, !\"archx.directive_version\", !\"{}\"}}\n\
         !2 = !{{i32 1, !\"archx.wrapping\", !\"{}\"}}\n\
         !3 = !{{i32 1, !\"archx.safety_optouts\", !\"{}\"}}\n",
        spec.dialect.name(),
        spec.version,
        if wrapping { "true" } else { "false" },
        opt_outs
    )
}

/// The sorted, de-duplicated names of the safety checks any function in this module opted out of
/// (AX-022) — the value recorded in the `archx.safety_optouts` module flag.
pub(crate) fn module_safety_opt_outs(program: &crate::ast::Program) -> Vec<&'static str> {
    let mut names: Vec<&'static str> = Vec::new();
    let mut collect = |f: &crate::ast::Func| {
        if f.safety.boundscheck_off.is_some() {
            names.push("boundscheck");
        }
        if f.safety.negative_index_off.is_some() {
            names.push("negative_index");
        }
        if f.safety.overflow_assume.is_some() {
            names.push("overflow_assume");
        }
    };
    for f in &program.funcs {
        collect(f);
    }
    for s in &program.structs {
        for m in &s.methods {
            collect(m);
        }
    }
    names.sort_unstable();
    names.dedup();
    names
}

pub(super) fn validate_type<V>(
    ty: &Type,
    structs: &HashMap<String, Vec<Param>>,
    enums: &HashMap<String, V>,
    span: Span,
) -> Result<()> {
    match ty {
        Type::Int | Type::Float | Type::Bool | Type::Str | Type::Any | Type::Void | Type::BigInt => Ok(()),
        Type::Array(inner) | Type::Optional(inner) => validate_type(inner, structs, enums, span),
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

impl Codegen {
    pub(super) fn gen_func(&mut self, func: &Func, out: &mut String) -> Result<()> {
        self.cur_safety = func.safety.clone();
        self.scopes = vec![Scope::default()];
        self.stmt_temps.clear();
        self.adaptive_hints = compute_adaptive_hints(
            &func.params,
            &func.body,
            &self.structs,
            &self.enums,
            &self.sigs,
        );
        let mut mutated =
            collect_mutated_vars(&func.params, &func.body, &self.mutating_method_names);
        for dvar in &self.adaptive_hints.dynamic_vars {
            mutated.insert(dvar.clone());
        }
        // A name that is ever `del`-ed cannot keep a typed slot: `del x` then `x = "s"` would
        // have to store a `str` into a `list[int]` slot. Such names stay immediates and `del`
        // only forgets the binding, which `gen_del` handles.
        self.deleted_vars = collect_deleted_vars(&func.body);
        for name in self.deleted_vars.clone() {
            mutated.remove(&name);
        }
        self.returned_vars = collect_returned_vars(&func.body);
        self.mutated_vars = mutated;
        self.loop_stack.clear();
        self.loop_bounds.clear();
        self.region_stack.clear();
        self.func_region_slot = None;
        self.break_count = 0;
        self.depth = 0;
        self.next_tmp = 0;
        self.next_label = 0;
        self.terminated = false;
        self.is_main = func.name == "main";
        self.declared_globals = func.globals.iter().cloned().collect();
        self.allocas.clear();
        // The 16-byte sort scratch slot is per function (it lives in `allocas`).
        self.sort_tmp_slot = None;
        self.sort_tmp_bytes = 0;

        let ir_ret = if self.is_main && self.requires_main {
            "i32".to_string()
        } else if self.is_main {
            "void".to_string() // a dependency's script-`main` is `__archx_init_<module>` (AX-033)
        } else {
            ir_ret_type(func.ret.as_ref())
        };

        self.current_ret = if self.is_main && self.requires_main {
            Some(Type::Int)
        } else if self.is_main {
            None
        } else {
            match &func.ret {
                Some(Type::Void) => None,
                other => other.clone(),
            }
        };

        let mut header = String::new();
        // AX-037: the root's C `main` takes `argc`/`argv` so `std.sys` can be initialised with the
        // real command line before any user code runs. The signature is complete here (the user
        // `main` never declares parameters), so the params loop and trailing `) {` are skipped.
        let main_takes_argv = self.is_main && self.requires_main;
        if main_takes_argv {
            let _ = write!(header, "define i32 @main(i32 %argc, ptr %argv) {{");
        } else if self.is_main {
            // A dependency module's script-`main` is its initialization: the entry point is the
            // root's `main`, and this body runs from it (AX-033). External so the root can call.
            let hidden = match self.visibility {
                SymbolVisibility::Hidden => "hidden ",
                SymbolVisibility::Default => "",
            };
            let _ = write!(header, "define {hidden}{} {}(", ir_ret, mangle_init(&self.module));
        } else {
            // AX-031: `pub fn` is the module's interface — external linkage and a stable,
            // module-qualified ABI name. A private function stays `internal`: it cannot be
            // referenced from another object, and the linker may discard it outright.
            // AX-035: under `--lto` the exported name is `hidden`, so the LTO link may
            // internalize the definition once every cross-module caller is inlined.
            let linkage = match (func.is_pub, self.visibility) {
                (true, SymbolVisibility::Hidden) => "define hidden fastcc",
                (true, SymbolVisibility::Default) => "define fastcc",
                (false, _) => "define internal fastcc",
            };
            let _ = write!(
                header,
                "{linkage} {ir_ret} {}(",
                mangle(&self.module, &func.name)
            );
        }
        if !main_takes_argv {
            for (i, param) in func.params.iter().enumerate() {
                if i > 0 {
                    header.push_str(", ");
                }
                let _ = write!(header, "{} %arg.{}", ir_type(&param.ty), param.name);
            }
            header.push_str(") {");
        }

        let mut body = String::new();
        if stmts_use_region(&func.body) {
            self.used_region = true;
            let rslot = "%func.region".to_string();
            let _ = writeln!(self.allocas, "  {rslot} = alloca %ArchxRegion, align 8");
            let _ = writeln!(
                body,
                "  store %ArchxRegion zeroinitializer, ptr {rslot}, align 8"
            );
            self.func_region_slot = Some(rslot);
        }

        for param in &func.params {
            let arg_ssa = format!("%arg.{}", param.name);
            let is_mut = self.mutated_vars.contains(&param.name);
            let storage = if is_mut {
                let ty_ir = ir_type(&param.ty);
                let align = ir_align(&param.ty);
                let ptr = self.next_slot(&format!("param.{}", param.name));
                let _ = writeln!(self.allocas, "  {ptr} = alloca {ty_ir}, align {align}");
                let init_val = if self.type_needs_drop(&param.ty) {
                    self.emit_clone_value(&param.ty, &arg_ssa, &mut body)
                } else {
                    arg_ssa
                };
                let _ = writeln!(body, "  store {ty_ir} {init_val}, ptr {ptr}, align {align}");
                if self.type_needs_drop(&param.ty) {
                    self.scopes[0].owned_buffers.push(DropTarget::TypedSlot {
                        ptr: ptr.clone(),
                        ty: param.ty.clone(),
                    });
                }
                VarStorage::Slot(ptr)
            } else {
                VarStorage::Imm(arg_ssa)
            };

            self.scopes[0].vars.insert(
                param.name.clone(),
                VarEntry {
                    ty: param.ty.clone(),
                    storage,
                    is_param: !is_mut,
                    region_depth: 0,
                },
            );
        }

        // `main` is the module entry point, so module-level `global` assignments run here first,
        // in source order, before any user statement (Python's module-execution order).
        if self.is_main {
            // AX-037: hand the real command line to `std.sys` before anything else. The symbol is
            // defined only in the `std.sys` object's runtime, so the call is emitted only when the
            // program actually links that module (see `uses_sys`); the matching `declare` is seeded
            // alongside the dependency-init declares.
            if self.requires_main && self.uses_sys {
                body.push_str(
                    "  %argc64 = sext i32 %argc to i64\n  call fastcc void @__archx_sys_init(i64 %argc64, ptr %argv)\n",
                );
            }
            self.gen_module_globals_init(&mut body)?;
            // AX-033: a dependency's top-level statements are its initialization. The root's
            // `main` runs every imported module's `__archx_init_*` once, dependencies first —
            // Python's import-execution order.
            for init in &self.graph_inits {
                let _ = writeln!(body, "  call fastcc void {init}()");
            }
        }

        self.gen_block(&func.body, &mut body)?;

        if !self.terminated {
            if self.is_main && self.requires_main {
                self.emit_func_exit_cleanup(None, &mut body);
                body.push_str("  ret i32 0\n");
            } else if self.is_main {
                // A dependency's script-`main` is `__archx_init_<module>`: `void` returning.
                self.emit_func_exit_cleanup(None, &mut body);
                body.push_str("  ret void\n");
            } else if self.current_ret.is_none() {
                self.emit_func_exit_cleanup(None, &mut body);
                body.push_str("  ret void\n");
            } else if self.current_ret == Some(Type::Any) {
                self.used_any_type = true;
                self.emit_func_exit_cleanup(None, &mut body);
                body.push_str("  ret %ArchxAny zeroinitializer\n");
            } else if let Some(Type::Optional(inner)) = &self.current_ret.clone() {
                let opt_ir = ir_type(&Type::Optional(inner.clone()));
                self.emit_func_exit_cleanup(None, &mut body);
                let _ = writeln!(body, "  ret {opt_ir} zeroinitializer");
            } else {
                return Err(Diagnostic::new(
                    format!(
                        "function `{}` must return a value on every path",
                        func.name
                    ),
                    func.span,
                ));
            }
        }

        let _ = writeln!(out, "{header}");
        let _ = writeln!(out, "entry:");
        out.push_str(&self.allocas);
        out.push_str(&body);
        let _ = writeln!(out, "}}\n");
        Ok(())
    }

    /// Emits the module-level `global` assignments at the top of `main`'s body. They are compiled
    /// as a throwaway "function" so the expression evaluator sees a clean scope.
    /// Seeds every module-level `global` slot from its declaration's literal, in declaration order,
    /// at the top of `main`. Later assignments happen where they are written, so a `bump()` before
    /// any assignment still sees the declared value.
    fn gen_module_globals_init(&mut self, out: &mut String) -> Result<()> {
        let seeds = std::mem::take(&mut self.module_global_seeds);
        for (name, value) in &seeds {
            let Some((ty, sym)) = self.global_slots.get(name).cloned() else {
                continue;
            };
            let (_, val) = self.eval_expr(value, out)?;
            let _ = writeln!(
                out,
                "  store {} {val}, ptr {sym}, align {}",
                ir_type(&ty),
                ir_align(&ty)
            );
        }
        self.module_global_seeds = seeds;
        Ok(())
    }

    pub(super) fn emit_func_exit_cleanup(&mut self, skip_slot: Option<&str>, out: &mut String) {
        self.emit_drops_down_to(0, skip_slot, out);
        if let Some(rslot) = self.func_region_slot.clone() {
            let head_gep = self.next_tmp();
            let _ = writeln!(
                out,
                "  {head_gep} = getelementptr inbounds %ArchxRegion, ptr {rslot}, i32 0, i32 2"
            );
            let head = self.next_tmp();
            let _ = writeln!(out, "  {head} = load ptr, ptr {head_gep}, align 8");
            let _ = writeln!(
                out,
                "  call fastcc void @archx_region_release_from(ptr {head})"
            );
        }
    }

}
/// AX-037: the `__archx_sys_*` intrinsics that back `stdlib/sys.archx.lang`, injected into the
/// `std.sys` module's signature table and extern-symbol map so its source wrappers typecheck and
/// emit exactly like cross-module calls. The definitions are compiler-emitted (`emit_sys_runtime`)
/// under the same unmangled `@__archx_sys_*` names. Archx has no raw-pointer type, so the whole
/// surface is expressed in `int` / `bool` / `str` / `list[str]`; the pointer work stays in IR.
fn inject_sys_intrinsics(
    sigs: &mut HashMap<String, FuncSig>,
    extern_symbols: &mut std::collections::BTreeMap<String, String>,
) {
    use Type::*;
    let list_str = || Array(Box::new(Str));
    // (name, params, ret). `None` ret lowers to `void`. Parameter names are unused (no defaults,
    // no keyword calls into intrinsics), so a single conventional name per slot is enough.
    let table: &[(&str, Vec<Type>, Option<Type>)] = &[
        ("__archx_sys_argc", vec![], Some(Int)),
        ("__archx_sys_argv_list", vec![], Some(list_str())),
        ("__archx_sys_arg_str", vec![Int], Some(Str)),
        ("__archx_sys_env_get", vec![Str], Some(Str)),
        ("__archx_sys_env_has", vec![Str], Some(Bool)),
        ("__archx_sys_env_set", vec![Str, Str, Bool], Some(Int)),
        ("__archx_sys_env_unset", vec![Str], Some(Int)),
        ("__archx_sys_exit", vec![Int], None),
        ("__archx_sys_abort", vec![], None),
        ("__archx_sys_platform", vec![], Some(Str)),
    ];
    for (name, params, ret) in table {
        let param_names = (0..params.len()).map(|i| format!("a{i}")).collect();
        sigs.insert(
            name.to_string(),
            FuncSig {
                params: params.clone(),
                param_names,
                defaults: vec![None; params.len()],
                ret: ret.clone(),
            },
        );
        extern_symbols.insert(name.to_string(), format!("@{name}"));
    }
}

/// AX-038: the `__archx_fs_*` intrinsics that back `stdlib/fs.archx.lang`, injected exactly like
/// the `std.sys` ones. The whole surface is `int` / `bool` / `str` / `list[str]` (Archx has no
/// raw-pointer type); `FILE*` handles cross the boundary as opaque `int`s (0 = failed) and the
/// failure reason is read back through `__archx_fs_errno` (the AX-064 interim error model — see
/// the `runtime_fs.rs` module doc). When AX-048 lands the wrappers grow a `Result` shape on top of
/// these unchanged intrinsics.
fn inject_fs_intrinsics(
    sigs: &mut HashMap<String, FuncSig>,
    extern_symbols: &mut std::collections::BTreeMap<String, String>,
) {
    use Type::*;
    let list_str = || Array(Box::new(Str));
    let table: &[(&str, Vec<Type>, Option<Type>)] = &[
        ("__archx_fs_errno", vec![], Some(Int)),
        ("__archx_fs_strerror", vec![Int], Some(Str)),
        ("__archx_fs_open", vec![Str, Int], Some(Int)),
        ("__archx_fs_close", vec![Int], Some(Int)),
        ("__archx_fs_flush", vec![Int], Some(Int)),
        ("__archx_fs_write", vec![Int, Str], Some(Int)),
        ("__archx_fs_read", vec![Int, Int], Some(Str)),
        ("__archx_fs_read_all", vec![Str], Some(Str)),
        ("__archx_fs_write_all", vec![Str, Str, Bool], Some(Int)),
        ("__archx_fs_exists", vec![Str], Some(Bool)),
        ("__archx_fs_remove", vec![Str], Some(Int)),
        ("__archx_fs_getcwd", vec![], Some(Str)),
        ("__archx_fs_list_dir", vec![Str], Some(list_str())),
    ];
    for (name, params, ret) in table {
        let param_names = (0..params.len()).map(|i| format!("a{i}")).collect();
        sigs.insert(
            name.to_string(),
            FuncSig {
                params: params.clone(),
                param_names,
                defaults: vec![None; params.len()],
                ret: ret.clone(),
            },
        );
        extern_symbols.insert(name.to_string(), format!("@{name}"));
    }
}

/// AX-039: the `__archx_math_*` intrinsics that back `stdlib/math.archx.lang`, injected exactly
/// like the `std.sys`/`std.fs` ones. The surface is pure `float` in / `float` out, plus three
/// `bool` classification predicates — Archx has no `extern "C"` declaration yet (AX-044), so the
/// libm calls are emitted by `runtime_math.rs` as one typed passthrough each. Calling the
/// platform libm directly is what makes the results byte-identical to CPython's `math` module,
/// which wraps the same libm (see the `runtime_math.rs` module doc). Return types match the
/// injected signatures exactly (`double` for the functions, `i1` for the predicates) — see the
/// `std.fs` note in `runtime_fs.rs` for why declare/define types must agree.
fn inject_math_intrinsics(
    sigs: &mut HashMap<String, FuncSig>,
    extern_symbols: &mut std::collections::BTreeMap<String, String>,
) {
    use Type::*;
    let unary = [
        "cbrt", "sin", "cos", "tan", "asin", "acos", "atan", "sinh", "cosh", "tanh", "log",
        "log2", "log10", "log1p", "exp", "expm1", "sqrt", "floor", "ceil", "trunc", "fabs",
    ];
    let binary = ["pow", "fmod", "atan2", "hypot", "copysign"];
    let mut table: Vec<(&str, Vec<Type>, Option<Type>)> = Vec::new();
    for f in unary {
        table.push((f, vec![Float], Some(Float)));
    }
    for f in binary {
        table.push((f, vec![Float, Float], Some(Float)));
    }
    // Zero-arg and ternary functions plus the classification predicates.
    table.push(("fma", vec![Float, Float, Float], Some(Float)));
    table.push(("inf", vec![], Some(Float)));
    table.push(("nan", vec![], Some(Float)));
    table.push(("isnan", vec![Float], Some(Bool)));
    table.push(("isinf", vec![Float], Some(Bool)));
    table.push(("isfinite", vec![Float], Some(Bool)));

    for (name, params, ret) in table {
        let name = format!("__archx_math_{name}");
        let arity = params.len();
        let param_names = (0..arity).map(|i| format!("a{i}")).collect();
        sigs.insert(
            name.clone(),
            FuncSig {
                params,
                param_names,
                defaults: vec![None; arity],
                ret,
            },
        );
        extern_symbols.insert(name.clone(), format!("@{name}"));
    }
}

