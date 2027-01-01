//! Milestone 9 (`v0.9.0`) — PEP 695 monomorphized generics and zero-heap stack closures.
//!
//! A deterministic AST-to-AST pass that runs before LLVM lowering:
//!
//! 1. **PEP 695 monomorphization.** `class Box[T]:` / `def ident[T](x: T) -> T:` are
//!    specialized per concrete type-argument list. Instantiation is discovered from
//!    explicit `Box[int](...)` / `ident[int](...)` syntax *and* from automatic argument
//!    unification at constructor/call sites. Every specialization becomes an ordinary,
//!    fully-typed `StructDef` / `Func` (`Box__i`), so the backend keeps its 1:1 layout
//!    story — `Box[int]` is a stack value of literally `{ i64 }` with no boxes, no
//!    vtables, and no dynamic dispatch.
//! 2. **First-class lambda lifting (AX-049).** A `lambda` becomes a private
//!    `__ArchxClosure_<id>` body function whose leading parameters are its captured values,
//!    and an `ExprKind::Closure` value expression. Codegen stores captures in a refcounted
//!    closure environment (or a static environment for captureless lambdas), so the same
//!    lambda can be named, passed, returned, stored in a list, or called through `Fn[...]`
//!    or dynamic `any`. Inline `key=lambda` / `map(lambda)` / `filter(lambda)` keep the
//!    zero-heap inlined fast paths.
//!
//! Lambdas used *inline* as `key=lambda ...` on `sorted` / `sort` / `min` / `max` are
//! intentionally left alone: those are lowered by inlining the body straight into the
//! generated loop/compare code (see `sort.rs`), which is strictly faster than a call.

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::ast::*;
use crate::diag::{Diagnostic, Result, Span};

use super::*;
use generics_util::*;

/// Prefix of every generated closure function.
pub(super) const CLOSURE_PREFIX: &str = "__ArchxClosure_";

fn params_contain(params: &[Param], name: &str) -> bool {
    params.iter().any(|p| p.name == name)
}

/// Whether `T` can round-trip through compat `%ArchxAny` (the shared cell for a mutable compat
/// capture uses `any` so later incompatible rebindings remain type-correct; non-boxable types
/// keep their static layout and stay by-value snapshots).
fn is_dynamic_boxable(ty: &Type) -> bool {
    match ty {
        Type::Struct(_)
        | Type::Enum(_)
        | Type::Result { .. }
        | Type::Ptr
        | Type::CStr
        | Type::GenericInst { .. } => false,
        Type::Array(inner)
        | Type::Set(inner)
        | Type::Optional(inner) => is_dynamic_boxable(inner),
        Type::Dict(k, v) => is_dynamic_boxable(k) && is_dynamic_boxable(v),
        Type::Tuple(items) => items.iter().all(is_dynamic_boxable),
        Type::Int
        | Type::BigInt
        | Type::Float
        | Type::Bool
        | Type::Str
        | Type::Void
        | Type::Any
        | Type::Exception
        | Type::Fn { .. } => true,
    }
}

/// Runs the `v0.9.0` generic + closure pipeline over a type-resolved program.
pub(super) fn expand_generics_and_lambdas(program: &Program) -> Result<Program> {
    let mut m = Monomorphizer::new(program);
    // Module-level constants are visible to every function, so lambdas may capture them.
    for c in &program.consts {
        let ty = match (&c.ty, &c.value.kind) {
            (Some(t), _) => t.clone(),
            (None, ExprKind::Int(_)) => Type::Int,
            (None, ExprKind::BigInt(_)) => Type::BigInt,
            (None, ExprKind::Float(_)) => Type::Float,
            (None, ExprKind::Bool(_)) => Type::Bool,
            (None, ExprKind::Str(_)) => Type::Str,
            _ => continue,
        };
        m.module_const_types.insert(c.name.clone(), ty);
    }
    let rewritten = m.rewrite_module(program)?;

    // Sorted, not hash order: the emitted module must be byte-identical between two compilations
    // (AX-012), and LLVM's output — down to symbol numbering and code layout — follows the order the
    // definitions appear in. A `HashMap` would make every build a little different for no gain, and
    // `BTreeMap` iteration is also cheaper here because the maps are drained once.
    let mut structs = rewritten.structs;
    structs.extend(m.inst_structs.into_values());

    let mut funcs = rewritten.funcs;
    funcs.extend(m.inst_funcs.into_values());
    funcs.extend(m.closures.into_values());

    Ok(Program {
        // Rewriting preserves the module's declared contract.
        dialect: rewritten.dialect,
        imports: rewritten.imports,
        structs,
        traits: rewritten.traits,
        enums: rewritten.enums,
        funcs,
        externs: rewritten.externs,
        consts: rewritten.consts,
    })
}

// ---------------------------------------------------------------------------
// State
// ---------------------------------------------------------------------------

struct Monomorphizer<'a> {
    generic_structs: HashMap<String, &'a StructDef>,
    generic_funcs: HashMap<String, &'a Func>,
    /// Keyed by instantiation name; `BTreeMap` so emission order is canonical (AX-012).
    inst_structs: BTreeMap<String, StructDef>,
    /// Keyed by instantiation name; `BTreeMap` so emission order is canonical (AX-012).
    inst_funcs: BTreeMap<String, Func>,
    /// Keyed by lifted-closure name; `BTreeMap` for canonical emission order (AX-012).
    closures: BTreeMap<String, Func>,
    struct_queue: Vec<(String, Vec<Type>, Span)>,
    func_queue: Vec<(String, Vec<Type>, Span)>,
    queued_structs: HashSet<String>,
    queued_funcs: HashSet<String>,
    /// Visible variable types, used to type closure captures and lambda parameters.
    env_types: HashMap<String, Type>,
    /// Types of module-level constants: visible inside every function body, so they must survive
    /// the per-function `env_types` reset and are re-seeded on entry.
    module_const_types: HashMap<String, Type>,
    /// Types of module-level functions when used as first-class values.
    top_func_types: HashMap<String, Type>,
    /// Non-generic struct/class names, so compat inference can type `P(...)` constructor calls.
    known_structs: HashSet<String>,
    /// Every top-level function name: calls inside a lambda to these stay direct and do not
    /// become captures.
    top_func_names: HashSet<String>,
    /// Soft builtins that may be named as values (`key=len`, `map(str, xs)`).
    soft_builtins: HashSet<String>,
    /// Every builtin callable name: calls to these inside a lambda stay direct calls instead of
    /// becoming captured local function values.
    builtin_names: HashSet<String>,
    /// Lambdas already lifted, keyed by source position.
    lifted_by_span: HashMap<(usize, usize), Lifted>,
    /// AX-050: spans of top-level nested `def`s in the current function that are used only
    /// through direct calls (safe zero-heap direct-call fast path).
    direct_candidates: HashSet<(usize, usize)>,
    /// AX-050: direct-call nested defs already lifted in the current function, by local name.
    direct_defs: HashMap<String, Lifted>,
    /// AX-050: every nested `def` name visible in the current function body, for diagnostics.
    local_def_names: HashSet<String>,
    /// AX-050 compat: locals of the current function that can change after closure creation
    /// (rebound, loop variables, in-place mutated containers). Captured through a heap cell.
    mutable_locals: HashSet<String>,
    /// Locals whose type was explicitly annotated (or non-`any` parameter type). A mutable
    /// capture of one of these keeps its static cell layout; unannotated compat locals use a
    /// dynamic `any` cell so incompatible rebindings stay CPython-correct.
    typed_vars: HashSet<String>,
    next_id: usize,
    /// The module contract, so cloned/synthesized nodes keep a correct origin tag (AX-013).
    dialect: crate::dialect::Dialect,
}

#[derive(Clone, Debug)]
struct Lifted {
    func: String,
    captures: Vec<String>,
    capture_types: Vec<Type>,
    capture_cells: Vec<bool>,
    params: Vec<Type>,
    ret: Type,
    /// AX-050: lifted body takes its own env pointer as the first leading parameter (self-recursion).
    self_param: bool,
}

impl<'a> Monomorphizer<'a> {
    fn new(program: &'a Program) -> Self {
        let mut generic_structs = HashMap::new();
        for s in &program.structs {
            if !s.type_params.is_empty() {
                generic_structs.insert(s.name.clone(), s);
            }
        }
        let mut generic_funcs = HashMap::new();
        let mut top_func_types = HashMap::new();
        let mut top_func_names = HashSet::new();
        for f in &program.funcs {
            top_func_names.insert(f.name.clone());
            if !f.type_params.is_empty() {
                generic_funcs.insert(f.name.clone(), f);
            } else if f.params.iter().all(|p| p.kind == ParamKind::Normal) {
                let ret = f.ret.clone().unwrap_or(Type::Void);
                top_func_types.insert(
                    f.name.clone(),
                    Type::Fn {
                        params: f.params.iter().map(|p| p.ty.clone()).collect(),
                        ret: Box::new(ret),
                    },
                );
            }
        }
        let known_structs: HashSet<String> = program
            .structs
            .iter()
            .filter(|s| s.type_params.is_empty())
            .map(|s| s.name.clone())
            .collect();
        let soft_builtins: HashSet<String> = [
            "str", "int", "float", "bool", "len", "abs", "ord", "chr", "sqrt", "type",
            "isinstance",
        ]
        .into_iter()
        .map(String::from)
        .collect();
        let builtin_names: HashSet<String> = [
            "print", "input", "len", "push", "pop", "int", "float", "str", "string", "bool",
            "abs", "divmod", "round", "hex", "oct", "bin", "min", "max", "sum", "any", "all",
            "sqrt", "ord",
            "chr", "type", "isinstance", "dict", "set", "list", "map", "filter", "sorted",
            "zip", "range", "enumerate", "slice", "reversed", "wrapping_add", "wrapping_sub",
            "wrapping_mul",
        ]
        .into_iter()
        .map(String::from)
        .collect();
        Self {
            generic_structs,
            generic_funcs,
            inst_structs: BTreeMap::new(),
            inst_funcs: BTreeMap::new(),
            closures: BTreeMap::new(),
            struct_queue: Vec::new(),
            func_queue: Vec::new(),
            queued_structs: HashSet::new(),
            queued_funcs: HashSet::new(),
            env_types: HashMap::new(),
            module_const_types: HashMap::new(),
            top_func_types,
            top_func_names,
            known_structs,
            soft_builtins,
            builtin_names,
            lifted_by_span: HashMap::new(),
            direct_candidates: HashSet::new(),
            direct_defs: HashMap::new(),
            local_def_names: HashSet::new(),
            mutable_locals: HashSet::new(),
            typed_vars: HashSet::new(),
            next_id: 0,
            dialect: program.dialect.dialect,
        }
    }

    // ---------------- Monomorphization ----------------

    fn specialize_struct(&mut self, name: &str, args: &[Type], span: Span) -> Result<String> {
        let Some(def) = self.generic_structs.get(name).copied() else {
            return Err(Diagnostic::new(
                format!("`{name}` is not a generic class/struct"),
                span,
            ));
        };
        if def.type_params.len() != args.len() {
            return Err(Diagnostic::new(
                format!(
                    "generic `{name}` expects {} type argument{}, found {}",
                    def.type_params.len(),
                    if def.type_params.len() == 1 { "" } else { "s" },
                    args.len()
                ),
                span,
            ));
        }
        if args.iter().any(|a| matches!(a, Type::Void)) {
            return Err(Diagnostic::new(
                format!("type argument for `{name}` cannot be `None`"),
                span,
            ));
        }
        let mangled = generic_inst_name(name, args);
        if self.queued_structs.insert(mangled.clone()) {
            self.struct_queue.push((name.to_string(), args.to_vec(), span));
        }
        Ok(mangled)
    }

    /// Resolves a generic function's type parameters from the *static types* of the supplied
    /// arguments: `add(3, 4)` -> `[int]`, `first(["a"])` -> `[str]`. Returns `None` when any type
    /// parameter is not pinned down by a direct argument, so the call falls through and reports
    /// the normal "undefined function" diagnostic instead of guessing.
    fn infer_type_args(&self, name: &str, args: &[Expr]) -> Option<Vec<Type>> {
        let def = self.generic_funcs.get(name)?;
        let mut found: Vec<Option<Type>> = vec![None; def.type_params.len()];
        for (param, arg) in def.params.iter().zip(args.iter()) {
            let Some(arg_ty) = infer_expr_ty(arg, &self.env_types) else {
                continue;
            };
            unify_param(&param.ty, &arg_ty, &def.type_params, &mut found);
        }
        found.into_iter().collect()
    }

    fn specialize_func(&mut self, name: &str, args: &[Type], span: Span) -> Result<String> {
        let Some(def) = self.generic_funcs.get(name).copied() else {
            return Err(Diagnostic::new(
                format!("`{name}` is not a generic function"),
                span,
            ));
        };
        if def.type_params.len() != args.len() {
            return Err(Diagnostic::new(
                format!(
                    "generic function `{name}` expects {} type argument{}, found {}",
                    def.type_params.len(),
                    if def.type_params.len() == 1 { "" } else { "s" },
                    args.len()
                ),
                span,
            ));
        }
        let mangled = generic_inst_name(name, args);
        if self.queued_funcs.insert(mangled.clone()) {
            self.func_queue.push((name.to_string(), args.to_vec(), span));
        }
        Ok(mangled)
    }

    fn build_struct(&self, def: &StructDef, args: &[Type]) -> StructDef {
        let mangled = generic_inst_name(&def.name, args);
        let mut subst: HashMap<String, Type> = def
            .type_params
            .iter()
            .cloned()
            .zip(args.iter().cloned())
            .collect();
        // Inside an instance, the template name denotes the instantiation: this is what turns
        // every method's `self: Box` into `self: Box__i`, and keeps a self-referential field
        // (`next: Box[T] | None`) pointing at the specialized layout.
        subst.insert(def.name.clone(), Type::Struct(mangled.clone()));
        StructDef {
            name: mangled.clone(),
            type_params: Vec::new(),
            is_pub: def.is_pub,
            bases: def.bases.clone(),
            is_class: def.is_class,
            fields: def
                .fields
                .iter()
                .map(|f| Param {
                    name: f.name.clone(),
                    ty: subst_ty(&f.ty, &subst),
                    default: None,
                    kind: ParamKind::Normal,
                })
                .collect(),
            methods: def
                .methods
                .iter()
                .map(|m| {
                    let mut sm = subst_func(m, &mangled, &subst);
                    // `subst_func` renames the *function* after the instantiated class; a
                    // method keeps its own name inside the specialized struct.
                    sm.name = m.name.clone();
                    sm
                })
                .collect(),
            span: def.span,
        }
    }

    fn build_func(&self, def: &Func, args: &[Type]) -> Func {
        let subst: HashMap<String, Type> = def
            .type_params
            .iter()
            .cloned()
            .zip(args.iter().cloned())
            .collect();
        subst_func(def, &generic_inst_name(&def.name, args), &subst)
    }

    fn drain_queues(&mut self) -> Result<()> {
        let mut guard = 0usize;
        while !self.struct_queue.is_empty() || !self.func_queue.is_empty() {
            guard += 1;
            if guard > 16_384 {
                return Err(Diagnostic::new(
                    "generic instantiation exceeded the monomorphization budget \
                     (a generic type that instantiates itself with a larger type?)",
                    Span::new(1, 1),
                ));
            }
            if let Some((name, args, _span)) = self.struct_queue.pop() {
                let def = self.generic_structs[&name];
                let inst = self.build_struct(def, &args);
                let key = inst.name.clone();
                let rewritten = self.rewrite_struct_body(&inst)?;
                self.inst_structs.insert(key, rewritten);
                continue;
            }
            let Some((name, args, _span)) = self.func_queue.pop() else {
                continue;
            };
            let def = self.generic_funcs[&name];
            let inst = self.build_func(def, &args);
            let key = inst.name.clone();
            let rewritten = self.rewrite_func(&inst)?;
            self.inst_funcs.insert(key, rewritten);
        }
        Ok(())
    }

    // ---------------- Declaration rewriting ----------------

    fn rewrite_module(&mut self, program: &Program) -> Result<Rewritten> {
        // Structures and functions are rewritten first so instantiation requests raised by
        // their bodies exist before the queue drains; instances discovered *inside* an
        // instance are drained in the same loop.
        let mut structs = Vec::with_capacity(program.structs.len());
        for sdef in &program.structs {
            if sdef.type_params.is_empty() {
                structs.push(self.rewrite_struct_body(sdef)?);
            }
        }
        let mut funcs = Vec::with_capacity(program.funcs.len());
        for f in &program.funcs {
            if f.type_params.is_empty() {
                funcs.push(self.rewrite_func(f)?);
            }
        }
        self.drain_queues()?;
        Ok(Rewritten {
            dialect: program.dialect,
            imports: program.imports.clone(),
            structs,
            traits: program.traits.clone(),
            enums: program.enums.clone(),
            funcs,
            externs: program.externs.clone(),
            consts: program.consts.clone(),
        })
    }

    /// Module-level constants are visible from any function, so they are re-seeded whenever a
    /// function or method body starts a fresh `env_types`.
    fn seed_module_consts(&mut self) {
        for (name, ty) in &self.module_const_types {
            self.env_types
                .entry(name.clone())
                .or_insert_with(|| ty.clone());
        }
    }

    fn rewrite_struct_body(&mut self, sdef: &StructDef) -> Result<StructDef> {
        let saved_env = std::mem::take(&mut self.env_types);
        self.seed_module_consts();

        let mut out = StructDef {
            name: sdef.name.clone(),
            type_params: Vec::new(),
            is_pub: sdef.is_pub,
            bases: sdef.bases.clone(),
            is_class: sdef.is_class,
            fields: Vec::new(),
            methods: Vec::new(),
            span: sdef.span,
        };
        for f in &sdef.fields {
            let ty = self.rewrite_ty(&f.ty)?;
            self.env_types.insert(f.name.clone(), ty.clone());
            out.fields.push(Param {
                name: f.name.clone(),
                ty,
                default: None,
                kind: ParamKind::Normal,
            });
        }
        // PEP 695: inside a generic template every `self` *is* the instantiation, so the self
        // type is the template name carrying its own type parameters (`Box[T]`). This keeps
        // `self.field` typed as `T` while the body is being rewritten.
        let self_ty = if sdef.type_params.is_empty() {
            Type::Struct(sdef.name.clone())
        } else {
            Type::GenericInst {
                name: sdef.name.clone(),
                args: sdef.type_params.iter().map(|p| Type::Struct(p.clone())).collect(),
            }
        };
        self.env_types.insert("self".to_string(), self_ty);
        for m in &sdef.methods {
            out.methods.push(self.rewrite_func(m)?);
        }

        self.env_types = saved_env;
        Ok(out)
    }

    fn rewrite_func(&mut self, f: &Func) -> Result<Func> {
        let saved_env = std::mem::take(&mut self.env_types);
        self.seed_module_consts();

        let mut params = Vec::with_capacity(f.params.len());
        for p in &f.params {
            let ty = self.rewrite_ty(&p.ty)?;
            self.env_types.insert(p.name.clone(), ty.clone());
            // Defaults are rewritten too: they are evaluated at the call site, but they still
            // have to be concrete once the function is monomorphized.
            let default = match &p.default {
                Some(d) => Some(self.rewrite_expr(d)?),
                None => None,
            };
            params.push(Param {
                name: p.name.clone(),
                ty,
                default,
                kind: p.kind,
            });
        }
        let ret = match &f.ret {
            Some(t) => Some(self.rewrite_ty(t)?),
            None => None,
        };
        let saved_direct_candidates = std::mem::replace(
            &mut self.direct_candidates,
            direct_local_candidates(&params, &f.globals, &f.body),
        );
        let saved_direct_defs = std::mem::take(&mut self.direct_defs);
        let saved_local_def_names =
            std::mem::replace(&mut self.local_def_names, all_local_def_names(&f.body));
        let initial_typed: HashSet<String> = f
            .params
            .iter()
            .filter(|p| p.ty != Type::Any)
            .map(|p| p.name.clone())
            .collect();
        let saved_mutable_locals =
            std::mem::replace(&mut self.mutable_locals, mutable_locals_of(&params, &f.body));
        let saved_typed_vars = std::mem::replace(&mut self.typed_vars, initial_typed);
        let body = self.rewrite_scoped(&f.body)?;
        self.direct_candidates = saved_direct_candidates;
        self.direct_defs = saved_direct_defs;
        self.local_def_names = saved_local_def_names;
        self.mutable_locals = saved_mutable_locals;
        self.typed_vars = saved_typed_vars;

        self.env_types = saved_env;
        Ok(Func {
            name: f.name.clone(),
            type_params: Vec::new(),
            params,
            ret,
            body,
            globals: f.globals.clone(),
            abi: f.abi,
            is_pub: f.is_pub,
            is_script_main: f.is_script_main,
            safety: f.safety.clone(),
            span: f.span,
        })
    }

    fn rewrite_ty(&mut self, ty: &Type) -> Result<Type> {
        Ok(match ty {
            Type::GenericInst { name, args } => {
                let args: Vec<Type> = args
                    .iter()
                    .map(|a| self.rewrite_ty(a))
                    .collect::<Result<_>>()?;
                if self.generic_structs.contains_key(name) {
                    Type::Struct(self.specialize_struct(name, &args, Span::new(1, 1))?)
                } else {
                    Type::GenericInst {
                        name: name.clone(),
                        args,
                    }
                }
            }
            Type::Array(inner) => Type::Array(Box::new(self.rewrite_ty(inner)?)),
            Type::Optional(inner) => Type::Optional(Box::new(self.rewrite_ty(inner)?)),
            Type::Result { ok, err } => Type::Result {
                ok: Box::new(self.rewrite_ty(ok)?),
                err: Box::new(self.rewrite_ty(err)?),
            },
            Type::Tuple(items) => {
                Type::Tuple(items.iter().map(|t| self.rewrite_ty(t)).collect::<Result<_>>()?)
            }
            Type::Dict(k, v) => {
                Type::Dict(Box::new(self.rewrite_ty(k)?), Box::new(self.rewrite_ty(v)?))
            }
            Type::Set(inner) => Type::Set(Box::new(self.rewrite_ty(inner)?)),
            Type::Fn { params, ret } => Type::Fn {
                params: params
                    .iter()
                    .map(|t| self.rewrite_ty(t))
                    .collect::<Result<_>>()?,
                ret: Box::new(self.rewrite_ty(ret)?),
            },
            other => other.clone(),
        })
    }

    // ---------------- Statements ----------------

    /// Rewrites a nested block, letting lambda bindings escape into the enclosing walk
    /// (used for the top level of a body and for straight-line blocks).
    fn rewrite_scoped(&mut self, stmts: &[Stmt]) -> Result<Vec<Stmt>> {
        let mut out = Vec::with_capacity(stmts.len());
        for s in stmts {
            out.push(self.rewrite_stmt(s)?);
        }
        Ok(out)
    }

    /// Rewrites a nested block without leaking bindings out of it.
    fn rewrite_block(&mut self, stmts: &[Stmt]) -> Result<Vec<Stmt>> {
        self.rewrite_scoped(stmts)
    }

    fn rewrite_stmt(&mut self, stmt: &Stmt) -> Result<Stmt> {
        let span = stmt.span;
        let kind = match &stmt.kind {
            StmtKind::Let { name, ty, value } => {
                let declared = match ty {
                    Some(t) => Some(self.rewrite_ty(t)?),
                    None => None,
                };
                // Track the binding's type so a later lambda can capture it / type its calls.
                let rewritten = self.rewrite_expr(value)?;
                if let Some(t) = declared.clone() {
                    self.typed_vars.insert(name.clone());
                    let _ = &t;
                }
                let bound_ty = declared
                    .clone()
                    .or_else(|| self.infer_ty(&rewritten))
                    .unwrap_or({
                        if matches!(self.dialect, crate::dialect::Dialect::Compat) {
                            Type::Any
                        } else {
                            Type::Int
                        }
                    });
                self.env_types.insert(name.clone(), bound_ty);
                StmtKind::Let {
                    name: name.clone(),
                    ty: declared,
                    value: rewritten,
                }
            }
            StmtKind::LocalFunc(def) => {
                // AX-050: lift the nested function to a closure body with leading capture
                // parameters. A def used only through direct calls becomes a plain direct
                // `fastcc` function with zero heap environment; anything that escapes becomes a
                // first-class `Fn` binding backed by the refcounted closure environment.
                let span_key = (stmt.span.line, stmt.span.col);
                let direct = self.direct_candidates.contains(&span_key);
                let lifted = self.lift_local_func(def, direct)?;
                let fn_ty = Type::Fn {
                    params: lifted.params.clone(),
                    ret: Box::new(lifted.ret.clone()),
                };
                if direct {
                    self.direct_defs.insert(def.name.clone(), lifted);
                    self.env_types.insert(def.name.clone(), fn_ty);
                    StmtKind::Pass
                } else {
                    let was_local = self.env_types.contains_key(&def.name);
                    let closure = self.closure_value_expr(&lifted, stmt.span);
                    self.env_types.insert(def.name.clone(), fn_ty.clone());
                    if was_local {
                        StmtKind::Assign {
                            target: AssignTarget::Var(def.name.clone()),
                            op: None,
                            value: closure,
                        }
                    } else {
                        StmtKind::Let {
                            name: def.name.clone(),
                            ty: Some(fn_ty),
                            value: closure,
                        }
                    }
                }
            }
            StmtKind::Assign { target, op, value } => {
                let rewritten = self.rewrite_expr(value)?;
                // Keep the type environment in sync with plain `name = value` assignments so a
                // later lambda / nested def can capture the variable and its static type. In
                // compat an expression whose type cannot be inferred statically is dynamic `any`,
                // not "unknown": the variable is still a valid lexical capture.
                if let (AssignTarget::Var(name), None) = (target, op) {
                    if self.typed_vars.contains(name) {
                        // Explicitly typed locals keep their declared static type; an incompatible
                        // rebinding is reported by codegen against that type, and closures keep
                        // matching the shared cell's static layout.
                    } else if let Some(t) = self.infer_ty(&rewritten) {
                        self.env_types.insert(name.clone(), t);
                    } else if matches!(self.dialect, crate::dialect::Dialect::Compat) {
                        self.env_types.insert(name.clone(), Type::Any);
                    }
                }
                StmtKind::Assign {
                    target: self.rewrite_target(target)?,
                    op: *op,
                    value: rewritten,
                }
            }
            StmtKind::Return(v) => StmtKind::Return(match v {
                Some(e) => Some(self.rewrite_expr(e)?),
                None => None,
            }),
            StmtKind::Expr(e) => StmtKind::Expr(self.rewrite_expr(e)?),
            StmtKind::If {
                cond,
                then_body,
                else_body,
            } => {
                // Iterative `elif` rewrite. The parser nests each `elif` as a
                // lone `If` in `else_body`; recursing one `rewrite_stmt` frame
                // (a very large match function) per branch overflowed the
                // ~1MiB Windows main-thread stack on a 22-branch chain in
                // debug builds. Walk the chain by reference, rewrite each
                // branch in source order (preserving every `env_types` side
                // effect order), then fold the rewritten branches back into
                // the nested shape bottom-up on the heap.
                let mut branches: Vec<(NodeOrigin, Expr, Vec<Stmt>)> = Vec::new();
                let mut cur_cond: &Expr = cond;
                let mut cur_then: &[Stmt] = then_body;
                let mut cur_else: &Option<Vec<Stmt>> = else_body;
                // Match the wrapper below (`NodeOrigin::new(dialect, span)`)
                // so inner branches keep exactly the origin the recursive
                // rewrite produced for them.
                let mut cur_span = span;
                let rewritten_else: Option<Vec<Stmt>>;
                loop {
                    branches.push((
                        NodeOrigin::new(self.dialect, cur_span),
                        self.rewrite_expr(cur_cond)?,
                        self.rewrite_block(cur_then)?,
                    ));
                    match cur_else {
                        Some(body) if body.len() == 1 => {
                            match &body[0].kind {
                                StmtKind::If {
                                    cond: next_cond,
                                    then_body: next_then,
                                    else_body: next_else,
                                } => {
                                    cur_span = body[0].span;
                                    cur_cond = next_cond;
                                    cur_then = next_then;
                                    cur_else = next_else;
                                    continue;
                                }
                                _ => {
                                    rewritten_else = Some(self.rewrite_block(body)?);
                                    break;
                                }
                            }
                        }
                        Some(body) => {
                            rewritten_else = Some(self.rewrite_block(body)?);
                            break;
                        }
                        None => {
                            rewritten_else = None;
                            break;
                        }
                    }
                }
                let mut folded = rewritten_else;
                for (origin, bcond, bthen) in branches.into_iter().rev() {
                    folded = Some(vec![Stmt {
                        kind: StmtKind::If {
                            cond: bcond,
                            then_body: bthen,
                            else_body: folded,
                        },
                        origin,
                    }]);
                }
                folded
                    .and_then(|mut v| v.pop())
                    .map(|s| s.kind)
                    .expect("elif fold yields the outermost If")
            }
            StmtKind::While {
                cond,
                body,
                else_body,
            } => StmtKind::While {
                cond: self.rewrite_expr(cond)?,
                body: self.rewrite_block(body)?,
                else_body: match else_body {
                    Some(eb) => Some(self.rewrite_block(eb)?),
                    None => None,
                },
            },
            StmtKind::For {
                var,
                start,
                end,
                step,
                body,
                else_body,
            } => {
                let start = self.rewrite_expr(start)?;
                let end = self.rewrite_expr(end)?;
                let step = match step {
                    Some(s) => Some(self.rewrite_expr(s)?),
                    None => None,
                };
                let saved_env = self.env_types.insert(var.clone(), Type::Int);
                let body = self.rewrite_block(body)?;
                let else_body = match else_body {
                    Some(eb) => Some(self.rewrite_block(eb)?),
                    None => None,
                };
                restore_env(&mut self.env_types, var, saved_env);
                StmtKind::For {
                    var: var.clone(),
                    start,
                    end,
                    step,
                    body,
                    else_body,
                }
            }
            StmtKind::ForEach {
                var,
                iter,
                body,
                else_body,
            } => {
                let iter = self.rewrite_expr(iter)?;
                let saved_env = match self.infer_iter_elem(&iter) {
                    Some(t) => self.env_types.insert(var.clone(), t),
                    None => None,
                };
                let body = self.rewrite_block(body)?;
                restore_env(&mut self.env_types, var, saved_env);
                let else_body = match else_body {
                    Some(eb) => Some(self.rewrite_block(eb)?),
                    None => None,
                };
                StmtKind::ForEach {
                    var: var.clone(),
                    iter,
                    body,
                    else_body,
                }
            }
            StmtKind::ForEnumerate {
                idx_var,
                elem_var,
                iter,
                start,
                body,
                else_body,
            } => {
                let iter = self.rewrite_expr(iter)?;
                let start = match start {
                    Some(s) => Some(self.rewrite_expr(s)?),
                    None => None,
                };
                let s1 = self.env_types.insert(idx_var.clone(), Type::Int);
                let s2 = match self.infer_iter_elem(&iter) {
                    Some(t) => self.env_types.insert(elem_var.clone(), t),
                    None => None,
                };
                let body = self.rewrite_block(body)?;
                restore_env(&mut self.env_types, elem_var, s2);
                restore_env(&mut self.env_types, idx_var, s1);
                let else_body = match else_body {
                    Some(eb) => Some(self.rewrite_block(eb)?),
                    None => None,
                };
                StmtKind::ForEnumerate {
                    idx_var: idx_var.clone(),
                    elem_var: elem_var.clone(),
                    iter,
                    start,
                    body,
                    else_body,
                }
            }
            StmtKind::ForDictItems {
                key_var,
                val_var,
                dict,
                body,
                else_body,
            } => {
                let dict = self.rewrite_expr(dict)?;
                let body = self.rewrite_block(body)?;
                let else_body = match else_body {
                    Some(eb) => Some(self.rewrite_block(eb)?),
                    None => None,
                };
                StmtKind::ForDictItems {
                    key_var: key_var.clone(),
                    val_var: val_var.clone(),
                    dict,
                    body,
                    else_body,
                }
            }
            StmtKind::ForZip {
                vars,
                iters,
                body,
                else_body,
            } => {
                let iters: Vec<Expr> = iters
                    .iter()
                    .map(|i| self.rewrite_expr(i))
                    .collect::<Result<_>>()?;
                let mut saved = Vec::with_capacity(vars.len());
                for (v, it) in vars.iter().zip(iters.iter()) {
                    let prev = match self.infer_iter_elem(it) {
                        Some(t) => self.env_types.insert(v.clone(), t),
                        None => None,
                    };
                    saved.push((v.clone(), prev));
                }
                let body = self.rewrite_block(body)?;
                for (v, prev) in saved.into_iter().rev() {
                    restore_env(&mut self.env_types, &v, prev);
                }
                let else_body = match else_body {
                    Some(eb) => Some(self.rewrite_block(eb)?),
                    None => None,
                };
                StmtKind::ForZip {
                    vars: vars.clone(),
                    iters,
                    body,
                    else_body,
                }
            }
            StmtKind::ForTupleUnpack {
                vars,
                iter,
                body,
                else_body,
            } => {
                let iter = self.rewrite_expr(iter)?;
                let body = self.rewrite_block(body)?;
                let else_body = match else_body {
                    Some(eb) => Some(self.rewrite_block(eb)?),
                    None => None,
                };
                StmtKind::ForTupleUnpack {
                    vars: vars.clone(),
                    iter,
                    body,
                    else_body,
                }
            }
            StmtKind::TupleAssign { targets, value } => StmtKind::TupleAssign {
                targets: targets.clone(),
                value: self.rewrite_expr(value)?,
            },
            StmtKind::Match { subject, cases } => {
                let subject = self.rewrite_expr(subject)?;
                let mut new_cases = Vec::with_capacity(cases.len());
                for c in cases {
                    let guard = match &c.guard {
                        Some(g) => Some(self.rewrite_expr(g)?),
                        None => None,
                    };
                    let body = self.rewrite_scoped(&c.body)?;
                    new_cases.push(MatchCase {
                        pattern: c.pattern.clone(),
                        guard,
                        body,
                        span: c.span,
                    });
                }
                StmtKind::Match {
                    subject,
                    cases: new_cases,
                }
            }
            StmtKind::Region { body } => StmtKind::Region {
                body: self.rewrite_block(body)?,
            },
            StmtKind::Raise { exc } => StmtKind::Raise {
                exc: match exc {
                    Some(e) => Some(self.rewrite_expr(e)?),
                    None => None,
                },
            },
            StmtKind::Try {
                body,
                handlers,
                else_body,
                finally_body,
            } => {
                let body = self.rewrite_block(body)?;
                let mut new_handlers = Vec::with_capacity(handlers.len());
                for h in handlers {
                    let saved_env = h
                        .name
                        .as_ref()
                        .and_then(|n| self.env_types.insert(n.clone(), Type::Any));
                    let hbody = self.rewrite_scoped(&h.body)?;
                    if let Some(n) = &h.name {
                        restore_env(&mut self.env_types, n, saved_env);
                    }
                    new_handlers.push(ExceptHandler {
                        types: h.types.clone(),
                        name: h.name.clone(),
                        body: hbody,
                        span: h.span,
                    });
                }
                let else_body = match else_body {
                    Some(b) => Some(self.rewrite_block(b)?),
                    None => None,
                };
                let finally_body = match finally_body {
                    Some(b) => Some(self.rewrite_block(b)?),
                    None => None,
                };
                StmtKind::Try {
                    body,
                    handlers: new_handlers,
                    else_body,
                    finally_body,
                }
            }
            StmtKind::Assert { cond, msg } => StmtKind::Assert {
                cond: self.rewrite_expr(cond)?,
                msg: match msg {
                    Some(m) => Some(self.rewrite_expr(m)?),
                    None => None,
                },
            },
            StmtKind::Del { name } => StmtKind::Del { name: name.clone() },
            StmtKind::DelIndex { target, index } => StmtKind::DelIndex {
                target: Box::new(self.rewrite_expr(target)?),
                index: Box::new(self.rewrite_expr(index)?),
            },
            StmtKind::Global { names } => StmtKind::Global {
                names: names.clone(),
            },
            StmtKind::Pass => StmtKind::Pass,
            StmtKind::Break => StmtKind::Break,
            StmtKind::Continue => StmtKind::Continue,
        };
        Ok(Stmt { kind, origin: crate::ast::NodeOrigin::new(self.dialect, span) })
    }

    fn rewrite_target(&mut self, target: &AssignTarget) -> Result<AssignTarget> {
        Ok(match target {
            AssignTarget::Var(n) => AssignTarget::Var(n.clone()),
            AssignTarget::Index { target, index } => AssignTarget::Index {
                target: Box::new(self.rewrite_expr(target)?),
                index: Box::new(self.rewrite_expr(index)?),
            },
            AssignTarget::Field { target, field } => AssignTarget::Field {
                target: Box::new(self.rewrite_expr(target)?),
                field: field.clone(),
            },            AssignTarget::Slice {
                target,
                start,
                stop,
                step,
            } => AssignTarget::Slice {
                target: Box::new(self.rewrite_expr(target)?),
                start: start
                    .as_ref()
                    .map(|e| self.rewrite_expr(e).map(Box::new))
                    .transpose()?,
                stop: stop
                    .as_ref()
                    .map(|e| self.rewrite_expr(e).map(Box::new))
                    .transpose()?,
                step: step
                    .as_ref()
                    .map(|e| self.rewrite_expr(e).map(Box::new))
                    .transpose()?,
            },
        })
    }

    fn infer_iter_elem(&self, iter: &Expr) -> Option<Type> {
        match &iter.kind {
            ExprKind::Var(n) => match self.env_types.get(n) {
                Some(Type::Array(t)) | Some(Type::Set(t)) => Some((**t).clone()),
                Some(Type::Dict(k, _)) => Some((**k).clone()),
                Some(Type::Str) => Some(Type::Str),
                _ => None,
            },
            ExprKind::Call { name, .. } if name == "range" => Some(Type::Int),
            _ => None,
        }
    }

    // ---------------- Closures ----------------

    /// Static type inference that also knows about top-level functions used as values.
    fn infer_ty(&self, expr: &Expr) -> Option<Type> {
        match &expr.kind {
            ExprKind::Var(n) => self
                .env_types
                .get(n)
                .cloned()
                .or_else(|| self.top_func_types.get(n).cloned()),
            ExprKind::Closure { params, ret, .. } => Some(Type::Fn {
                params: params.clone(),
                ret: Box::new(ret.clone()),
            }),
            ExprKind::CallExpr { callee, .. } => match self.infer_ty(callee)? {
                Type::Fn { ret, .. } => Some(*ret),
                Type::Any => Some(Type::Any),
                _ => None,
            },
            ExprKind::Call { name, .. } => match self.env_types.get(name) {
                Some(Type::Fn { ret, .. }) => Some((**ret).clone()),
                Some(Type::Any) => Some(Type::Any),
                Some(t @ (Type::Struct(_) | Type::Enum(_) | Type::GenericInst { .. })) => {
                    Some(t.clone())
                }
                _ => {
                    if self.known_structs.contains(name) {
                        Some(Type::Struct(name.clone()))
                    } else {
                        infer_expr_ty(expr, &self.env_types)
                    }
                }
            },
            _ => infer_expr_ty(expr, &self.env_types),
        }
    }

    fn lift_lambda(&mut self, expr: &Expr) -> Result<Lifted> {
        let ExprKind::Lambda { params, body } = &expr.kind else {
            unreachable!("lift_lambda on a non-lambda")
        };
        let key = (expr.span.line, expr.span.col);
        if let Some(l) = self.lifted_by_span.get(&key) {
            return Ok(l.clone());
        }

        let free = free_vars_of(body);
        let mut captures: Vec<(String, Type)> = Vec::new();
        for name in free {
            if params.iter().any(|p| p.name == name) {
                continue;
            }
            // A local variable (including a local function value parameter) shadows a top-level
            // function/builtin with the same name and must be captured; top-level functions and
            // builtins are called directly by name inside the body and are not captured.
            match self.env_types.get(&name).cloned() {
                Some(ty) => {
                    if !captures.iter().any(|(n, _)| *n == name) {
                        let is_cell = matches!(self.dialect, crate::dialect::Dialect::Compat)
                            && name != "self"
                            && self.mutable_locals.contains(&name)
                            && is_dynamic_boxable(&ty);
                        let dynamic_cell = is_cell && !self.typed_vars.contains(&name);
                        let cap_ty = if dynamic_cell { Type::Any } else { ty };
                        captures.push((name, cap_ty));
                    }
                }
                None => {
                    if self.top_func_names.contains(&name) || self.builtin_names.contains(&name) {
                        continue;
                    }
                    return Err(Diagnostic::new(
                        format!(
                            "`lambda` captures `{name}`, which is not a local variable of the \
                             enclosing function"
                        ),
                        expr.span,
                    ));
                }
            }
        }

        // Parameter types: explicit Archx Speed annotations win, otherwise infer from the body
        // and finally default to `int` in native (monomorphic, unboxed) or `any` in compat
        // (dynamic Pythonic semantics for first-class lambdas).
        let mut lam_params = Vec::with_capacity(params.len());
        for p in params {
            let ty = if p.ty != Type::Any {
                p.ty.clone()
            } else if let Some(t) = infer_param_ty(&p.name, body, &self.env_types) {
                t
            } else if matches!(self.dialect, crate::dialect::Dialect::Compat) {
                Type::Any
            } else {
                Type::Int
            };
            lam_params.push(Param {
                name: p.name.clone(),
                ty,
                default: None,
                kind: ParamKind::Normal,
            });
        }

        let fname = format!("{CLOSURE_PREFIX}{}", self.next_id);
        self.next_id += 1;

        let mut fn_params: Vec<Param> = captures
            .iter()
            .map(|(n, t)| Param {
                name: n.clone(),
                ty: t.clone(),
                default: None,
                kind: ParamKind::Normal,
            })
            .collect();
        fn_params.extend(lam_params.iter().cloned());

        let saved_env = self.env_types.clone();
        for p in &fn_params {
            self.env_types.insert(p.name.clone(), p.ty.clone());
        }
        let new_body = {
            // A lambda body cannot refer to an enclosing direct-call-only nested def: the direct
            // candidate scanner marks any such use as escaping, so clear the map while rewriting.
            let saved_defs = std::mem::take(&mut self.direct_defs);
            let rewritten = self.rewrite_expr(body)?;
            self.direct_defs = saved_defs;
            rewritten
        };
        let ret = if matches!(new_body.kind, ExprKind::NoneLit) {
            Type::Void
        } else {
            self.infer_ty(&new_body).unwrap_or({
                if matches!(self.dialect, crate::dialect::Dialect::Compat) {
                    Type::Any
                } else {
                    Type::Int
                }
            })
        };
        self.env_types = saved_env;

        let body_stmt = if ret == Type::Void {
            Stmt {
                kind: StmtKind::Expr(new_body),
                origin: crate::ast::NodeOrigin::new(self.dialect, expr.span),
            }
        } else {
            Stmt {
                kind: StmtKind::Return(Some(new_body)),
                origin: crate::ast::NodeOrigin::new(self.dialect, expr.span),
            }
        };
        self.closures.insert(
            fname.clone(),
            Func {
                name: fname.clone(),
                type_params: Vec::new(),
                params: fn_params,
                ret: Some(ret.clone()),
                body: vec![body_stmt],
                globals: Vec::new(),
                abi: match self.dialect {
                    crate::dialect::Dialect::Compat => crate::ast::FuncAbi::Compat,
                    crate::dialect::Dialect::Native => crate::ast::FuncAbi::Native,
                },
                // A lifted closure is a compiler artifact, not a name any module can import.
                is_pub: false,
                is_script_main: false,
                safety: crate::ast::SafetyOptOuts::default(),
                span: expr.span,
            },
        );

        let capture_cells: Vec<bool> = captures
            .iter()
            .map(|(name, _)| {
                matches!(self.dialect, crate::dialect::Dialect::Compat)
                    && name != "self"
                    && self.mutable_locals.contains(name)
            })
            .collect();
        let lifted = Lifted {
            func: fname,
            captures: captures.iter().map(|(n, _)| n.clone()).collect(),
            capture_types: captures.iter().map(|(_, t)| t.clone()).collect(),
            capture_cells,
            params: lam_params.iter().map(|p| p.ty.clone()).collect(),
            ret,
            self_param: false,
        };
        self.lifted_by_span.insert(key, lifted.clone());
        Ok(lifted)
    }

    /// AX-050: lifts a nested `def`/`fn` statement. The synthesized body function has leading
    /// parameters for the lexical captures (and, unless this is a direct-call-only function or
    /// non-recursive, a leading self parameter carrying its own closure env pointer). Returns the
    /// metadata needed to either bind a closure value or rewrite direct calls.
    fn lift_local_func(&mut self, def: &Func, direct: bool) -> Result<Lifted> {
        let mut user_params = Vec::with_capacity(def.params.len());
        for p in &def.params {
            let ty = self.rewrite_ty(&p.ty)?;
            let default = match &p.default {
                Some(d) => Some(self.rewrite_expr(d)?),
                None => None,
            };
            user_params.push(Param {
                name: p.name.clone(),
                ty,
                default,
                kind: ParamKind::Normal,
            });
        }
        let ret = match &def.ret {
            Some(t) => self.rewrite_ty(t)?,
            None => Type::Void,
        };

        let free = free_vars_of_func(def);
        let mut self_ref = false;
        let mut captures: Vec<(String, Type)> = Vec::new();
        for name in free {
            if name == def.name {
                self_ref = true;
                continue;
            }
            if params_contain(&user_params, &name) {
                continue;
            }
            if let Some(ty) = self.env_types.get(&name).cloned() {
                if !captures.iter().any(|(n, _)| *n == name) {
                    let is_cell = matches!(self.dialect, crate::dialect::Dialect::Compat)
                        && name != "self"
                        && self.mutable_locals.contains(&name)
                        && is_dynamic_boxable(&ty);
                    let dynamic_cell = is_cell && !self.typed_vars.contains(&name);
                    let cap_ty = if dynamic_cell { Type::Any } else { ty };
                    captures.push((name, cap_ty));
                }
                continue;
            }
            if self.top_func_names.contains(&name) || self.builtin_names.contains(&name) {
                continue;
            }
            if self.local_def_names.contains(&name) {
                return Err(Diagnostic::new(
                    format!(
                        "nested function `{}` refers to `{}` before its definition; mutually \
                         recursive nested functions are not supported yet (define helper \
                         functions at module scope)",
                        def.name, name
                    ),
                    def.span,
                ));
            }
            return Err(Diagnostic::new(
                format!(
                    "nested function `{}` captures `{}`, which is not a local variable of the \
                     enclosing function",
                    def.name, name
                ),
                def.span,
            ));
        }

        let user_param_types: Vec<Type> =
            user_params.iter().map(|p| p.ty.clone()).collect();
        let fn_ty = Type::Fn {
            params: user_param_types.clone(),
            ret: Box::new(ret.clone()),
        };
        let self_param = self_ref && !direct;
        let fname = format!("{CLOSURE_PREFIX}{}", self.next_id);
        self.next_id += 1;
        let capture_cells: Vec<bool> = captures
            .iter()
            .map(|(name, _)| {
                matches!(self.dialect, crate::dialect::Dialect::Compat)
                    && name != "self"
                    && self.mutable_locals.contains(name)
            })
            .collect();

        let mut fn_params: Vec<Param> = Vec::new();
        if self_param {
            fn_params.push(Param {
                name: def.name.clone(),
                ty: fn_ty.clone(),
                default: None,
                kind: ParamKind::Normal,
            });
        }
        for (name, ty) in &captures {
            fn_params.push(Param {
                name: name.clone(),
                ty: ty.clone(),
                default: None,
                kind: ParamKind::Normal,
            });
        }
        fn_params.extend(user_params.iter().cloned());

        let lifted = Lifted {
            func: fname.clone(),
            captures: captures.iter().map(|(n, _)| n.clone()).collect(),
            capture_types: captures.iter().map(|(_, t)| t.clone()).collect(),
            capture_cells,
            params: user_param_types,
            ret: ret.clone(),
            self_param,
        };

        let saved_env = self.env_types.clone();
        let saved_direct_candidates = std::mem::replace(
            &mut self.direct_candidates,
            direct_local_candidates(&fn_params, &def.globals, &def.body),
        );
        let saved_direct_defs = std::mem::take(&mut self.direct_defs);
        let saved_local_def_names =
            std::mem::replace(&mut self.local_def_names, all_local_def_names(&def.body));
        let saved_mutable_locals = std::mem::replace(
            &mut self.mutable_locals,
            mutable_locals_of(&fn_params, &def.body),
        );
        let inner_typed: HashSet<String> = fn_params
            .iter()
            .filter(|p| p.ty != Type::Any)
            .map(|p| p.name.clone())
            .collect();
        let saved_typed_vars = std::mem::replace(&mut self.typed_vars, inner_typed);
        for p in &fn_params {
            self.env_types.insert(p.name.clone(), p.ty.clone());
        }
        if direct {
            self.direct_defs.insert(def.name.clone(), lifted.clone());
        }
        let body = self.rewrite_scoped(&def.body)?;
        self.env_types = saved_env;
        self.direct_candidates = saved_direct_candidates;
        self.direct_defs = saved_direct_defs;
        self.local_def_names = saved_local_def_names;
        self.mutable_locals = saved_mutable_locals;
        self.typed_vars = saved_typed_vars;

        self.closures.insert(
            fname.clone(),
            Func {
                name: fname,
                type_params: Vec::new(),
                params: fn_params,
                ret: Some(ret),
                body,
                globals: def.globals.clone(),
                abi: match self.dialect {
                    crate::dialect::Dialect::Compat => crate::ast::FuncAbi::Compat,
                    crate::dialect::Dialect::Native => crate::ast::FuncAbi::Native,
                },
                is_pub: false,
                is_script_main: false,
                safety: def.safety.clone(),
                span: def.span,
            },
        );
        Ok(lifted)
    }

    fn closure_value_expr(&self, lifted: &Lifted, span: Span) -> Expr {
        let origin = crate::ast::NodeOrigin::new(self.dialect, span);
        let captures = lifted
            .captures
            .iter()
            .map(|n| Expr {
                kind: ExprKind::Var(n.clone()),
                origin,
            })
            .collect();
        Expr {
            kind: ExprKind::Closure {
                func: lifted.func.clone(),
                captures,
                capture_types: lifted.capture_types.clone(),
                capture_cells: lifted.capture_cells.clone(),
                params: lifted.params.clone(),
                ret: lifted.ret.clone(),
                self_param: lifted.self_param,
            },
            origin,
        }
    }

    /// `sorted(xs, key=lambda ...)` / `xs.sort(key=lambda ...)`: the `key=` lambda is
    /// **inlined** by the sort engine in `sort.rs` (one key evaluation per element, folded
    /// straight into the scratch record), so it is not lifted into a standalone function and
    /// is simply carried through untouched.
    fn rewrite_sort_key(&mut self, expr: &Expr) -> Result<Expr> {
        if is_sort_key_lambda(expr) {
            return Ok(expr.clone());
        }
        // AX-049: `key=f` where f is a named function, a local function value, or a soft
        // builtin. Wrap it in a synthetic 1-parameter lambda so the sort engine still inlines
        // the key evaluation (a direct call for named/builtin functions, an indirect call for a
        // local `Fn` value).
        if let ExprKind::Var(f) = &expr.kind {
            let origin = crate::ast::NodeOrigin::new(self.dialect, expr.span);
            let pname = "__ax_sort_arg".to_string();
            let arg = Expr {
                kind: ExprKind::Var(pname.clone()),
                origin,
            };
            let body = match self.env_types.get(f) {
                Some(Type::Fn { .. }) | Some(Type::Any) => Expr {
                    kind: ExprKind::CallExpr {
                        callee: Box::new(Expr {
                            kind: ExprKind::Var(f.clone()),
                            origin,
                        }),
                        args: vec![arg],
                    },
                    origin,
                },
                Some(_) => {
                    return Err(Diagnostic::new(
                        format!("`key={f}` is not a function value"),
                        expr.span,
                    ))
                }
                None => {
                    if self.top_func_types.contains_key(f) || self.soft_builtins.contains(f) {
                        Expr {
                            kind: ExprKind::Call {
                                name: f.clone(),
                                args: vec![arg],
                            },
                            origin,
                        }
                    } else {
                        return Err(Diagnostic::new(
                            format!(
                                "`key={f}` is not a known function; pass a `lambda` or a function value"
                            ),
                            expr.span,
                        ));
                    }
                }
            };
            return Ok(Expr {
                kind: ExprKind::Lambda {
                    params: vec![Param {
                        name: pname,
                        ty: Type::Any,
                        default: None,
                        kind: ParamKind::Normal,
                    }],
                    body: Box::new(body),
                },
                origin,
            });
        }
        Err(Diagnostic::new(
            "`key=` must be a `lambda` or a function value (e.g. `key=len` or `key=f`)",
            expr.span,
        ))
    }

    /// Rewrites a keyword-argument list. Only a sort callee (`sorted(...)` /
    /// `xs.sort(...)`) gets the `key=` treatment: any other call's `key` kwarg
    /// is an ordinary argument (a user `**kw` function must accept `key=<str>`
    /// — applying the sort rewrite there rejected `pack(key=s)` and silently
    /// wrapped function values in synthetic lambdas).
    fn rewrite_kw_args(
        &mut self,
        kw_args: &[(String, Expr, Span)],
        is_sort: bool,
    ) -> Result<Vec<(String, Expr, Span)>> {
        let mut out = Vec::with_capacity(kw_args.len());
        for (name, val, sp) in kw_args {
            let v = if is_sort && name == "key" {
                self.rewrite_sort_key(val)?
            } else {
                self.rewrite_expr(val)?
            };
            out.push((name.clone(), v, *sp));
        }
        Ok(out)
    }

    // ---------------- Expressions ----------------

    fn rewrite_expr(&mut self, expr: &Expr) -> Result<Expr> {
        let span = expr.span;
        let kind = match &expr.kind {
            ExprKind::Lambda { .. } => {
                let lifted = self.lift_lambda(expr)?;
                return Ok(self.closure_value_expr(&lifted, span));
            }
            ExprKind::Closure {
                func,
                captures,
                capture_types,
                capture_cells,
                params,
                ret,
                self_param,
            } => ExprKind::Closure {
                func: func.clone(),
                captures: captures
                    .iter()
                    .map(|c| self.rewrite_expr(c))
                    .collect::<Result<_>>()?,
                capture_types: capture_types.clone(),
                capture_cells: capture_cells.clone(),
                params: params.clone(),
                ret: ret.clone(),
                self_param: *self_param,
            },
            ExprKind::PercentFormat { template, args } => ExprKind::PercentFormat {
                template: template.clone(),
                args: Box::new(self.rewrite_expr(args)?),
            },
            ExprKind::CompareChain(operands) => {
                // Rebuild the chain with each operand rewritten, so monomorphization reaches them.
                let mut rebuilt = Vec::with_capacity(operands.len());
                for (e, op) in operands {
                    let rewritten = self.rewrite_expr(e)?;
                    rebuilt.push((Box::new(rewritten), *op));
                }
                ExprKind::CompareChain(rebuilt)
            }
            ExprKind::Try { expr: inner } => ExprKind::Try {
                expr: Box::new(self.rewrite_expr(inner)?),
            },
            ExprKind::Starred(inner) => ExprKind::Starred(Box::new(self.rewrite_expr(inner)?)),
            ExprKind::Int(v) => ExprKind::Int(*v),
            ExprKind::BigInt(v) => ExprKind::BigInt(v.clone()),
            ExprKind::Float(v) => ExprKind::Float(*v),
            ExprKind::Bool(v) => ExprKind::Bool(*v),
            ExprKind::NoneLit => ExprKind::NoneLit,
            ExprKind::Str(s) => ExprKind::Str(s.clone()),
            ExprKind::Var(n) => ExprKind::Var(n.clone()),
            ExprKind::FString(parts) => {
                let mut out = Vec::with_capacity(parts.len());
                for p in parts {
                    out.push(match p {
                        FStrPart::Lit(s) => FStrPart::Lit(s.clone()),
                        FStrPart::Expr(e) => FStrPart::Expr(self.rewrite_expr(e)?),
                        FStrPart::Formatted {
                            expr,
                            conversion,
                            spec,
                            debug,
                        } => FStrPart::Formatted {
                            expr: self.rewrite_expr(expr)?,
                            conversion: *conversion,
                            spec: match spec {
                                None => None,
                                Some(parts) => {
                                    let mut out = Vec::with_capacity(parts.len());
                                    for sp in parts {
                                        out.push(match sp {
                                            FStrSpecPart::Lit(text) => {
                                                FStrSpecPart::Lit(text.clone())
                                            }
                                            FStrSpecPart::Expr(e) => FStrSpecPart::Expr(
                                                self.rewrite_expr(e)?,
                                            ),
                                        });
                                    }
                                    Some(out)
                                }
                            },
                            debug: debug.clone(),
                        },
                    });
                }
                ExprKind::FString(out)
            }
            ExprKind::ArrayLit(es) => ExprKind::ArrayLit(
                es.iter().map(|e| self.rewrite_expr(e)).collect::<Result<_>>()?,
            ),
            ExprKind::SetLit(es) => ExprKind::SetLit(
                es.iter().map(|e| self.rewrite_expr(e)).collect::<Result<_>>()?,
            ),
            ExprKind::TupleLit(es) => ExprKind::TupleLit(
                es.iter().map(|e| self.rewrite_expr(e)).collect::<Result<_>>()?,
            ),
            ExprKind::ArrayRepeat {
                value,
                count,
                python_repetition,
            } => ExprKind::ArrayRepeat {
                value: Box::new(self.rewrite_expr(value)?),
                count: Box::new(self.rewrite_expr(count)?),
                python_repetition: *python_repetition,
            },
            ExprKind::DictLit(ps) => {
                let mut out = Vec::with_capacity(ps.len());
                for (k, v) in ps {
                    out.push((self.rewrite_expr(k)?, self.rewrite_expr(v)?));
                }
                ExprKind::DictLit(out)
            }
            ExprKind::ListComp { elt, clauses } => ExprKind::ListComp {
                elt: Box::new(self.rewrite_expr(elt)?),
                clauses: self.rewrite_clauses(clauses)?,
            },
            ExprKind::SetComp { elt, clauses } => ExprKind::SetComp {
                elt: Box::new(self.rewrite_expr(elt)?),
                clauses: self.rewrite_clauses(clauses)?,
            },
            ExprKind::GenExpr { elt, clauses } => ExprKind::GenExpr {
                elt: Box::new(self.rewrite_expr(elt)?),
                clauses: self.rewrite_clauses(clauses)?,
            },
            ExprKind::DictComp { key, val, clauses } => ExprKind::DictComp {
                key: Box::new(self.rewrite_expr(key)?),
                val: Box::new(self.rewrite_expr(val)?),
                clauses: self.rewrite_clauses(clauses)?,
            },
            ExprKind::Index { target, index } => ExprKind::Index {
                target: Box::new(self.rewrite_expr(target)?),
                index: Box::new(self.rewrite_expr(index)?),
            },
            ExprKind::Slice {
                target,
                start,
                stop,
                step,
            } => ExprKind::Slice {
                target: Box::new(self.rewrite_expr(target)?),
                start: match start {
                    Some(s) => Some(Box::new(self.rewrite_expr(s)?)),
                    None => None,
                },
                stop: match stop {
                    Some(s) => Some(Box::new(self.rewrite_expr(s)?)),
                    None => None,
                },
                step: match step {
                    Some(s) => Some(Box::new(self.rewrite_expr(s)?)),
                    None => None,
                },
            },
            ExprKind::Field { target, field } => ExprKind::Field {
                target: Box::new(self.rewrite_expr(target)?),
                field: field.clone(),
            },
            ExprKind::MethodCall {
                target,
                method,
                args,
            } => ExprKind::MethodCall {
                target: Box::new(self.rewrite_expr(target)?),
                method: method.clone(),
                args: args
                    .iter()
                    .map(|a| self.rewrite_expr(a))
                    .collect::<Result<_>>()?,
            },
            ExprKind::MethodCallKw {
                target,
                method,
                pos_args,
                kw_args,
            } => ExprKind::MethodCallKw {
                target: Box::new(self.rewrite_expr(target)?),
                method: method.clone(),
                pos_args: pos_args
                    .iter()
                    .map(|a| self.rewrite_expr(a))
                    .collect::<Result<_>>()?,
                kw_args: self.rewrite_kw_args(kw_args, method == "sort")?,
            },
            ExprKind::Call { name, args } => {
                // `map(lambda x: ..., xs)` / `filter(lambda x: ..., xs)` are inlined by the
                // caller (see `eval_map_filter`), so the lambda travels untouched.
                if (name == "map" || name == "filter")
                    && args.len() == 2
                    && matches!(args[0].kind, ExprKind::Lambda { .. })
                {
                    let iter = self.rewrite_expr(&args[1])?;
                    return Ok(Expr {
                        kind: ExprKind::Call {
                            name: name.clone(),
                            args: vec![args[0].clone(), iter],
                        },
                        origin: crate::ast::NodeOrigin::new(self.dialect, span),
                    });
                }
                let args: Vec<Expr> = args
                    .iter()
                    .map(|a| self.rewrite_expr(a))
                    .collect::<Result<_>>()?;
                // AX-050: a direct-call-only nested `def` is lowered to a plain `fastcc` call
                // of its lifted body with the captures passed as leading arguments. This is the
                // zero-heap path for the common `def inner(): return x + 1; return inner()` shape.
                if let Some(lifted) = self.direct_defs.get(name).cloned() {
                    let origin = crate::ast::NodeOrigin::new(self.dialect, span);
                    let mut call_args: Vec<Expr> = lifted
                        .captures
                        .iter()
                        .map(|cap| Expr {
                            kind: ExprKind::Var(cap.clone()),
                            origin,
                        })
                        .collect();
                    call_args.extend(args);
                    return Ok(Expr {
                        kind: ExprKind::Call {
                            name: lifted.func,
                            args: call_args,
                        },
                        origin,
                    });
                }
                if self.local_def_names.contains(name) && !self.env_types.contains_key(name) {
                    return Err(Diagnostic::new(
                        format!("nested function `{name}` is called before its definition"),
                        span,
                    ));
                }
                // Implicit PEP 695 instantiation: an unannotated `add(3, 4)` call resolves the
                // type arguments from the displayed argument types, so the caller never has to
                // spell `add[int](...)` for the common monomorphic case.
                if self.generic_funcs.contains_key(name) {
                    if let Some(targs) = self.infer_type_args(name, &args) {
                        let mangled = self.specialize_func(name, &targs, span)?;
                        return Ok(Expr {
                            kind: ExprKind::Call {
                                name: mangled,
                                args,
                            },
                            origin: crate::ast::NodeOrigin::new(self.dialect, span),
                        });
                    }
                }
                ExprKind::Call {
                    name: name.clone(),
                    args,
                }
            }
            ExprKind::CallKw {
                name,
                pos_args,
                kw_args,
            } => {
                let pos_args: Vec<Expr> = pos_args
                    .iter()
                    .map(|a| self.rewrite_expr(a))
                    .collect::<Result<_>>()?;
                let kw_args = self.rewrite_kw_args(kw_args, name == "sorted")?;
                if let Some(lifted) = self.direct_defs.get(name).cloned() {
                    let origin = crate::ast::NodeOrigin::new(self.dialect, span);
                    let mut call_args: Vec<Expr> = lifted
                        .captures
                        .iter()
                        .map(|cap| Expr {
                            kind: ExprKind::Var(cap.clone()),
                            origin,
                        })
                        .collect();
                    call_args.extend(pos_args);
                    return Ok(Expr {
                        kind: ExprKind::CallKw {
                            name: lifted.func,
                            pos_args: call_args,
                            kw_args,
                        },
                        origin,
                    });
                }
                if self.local_def_names.contains(name) && !self.env_types.contains_key(name) {
                    return Err(Diagnostic::new(
                        format!("nested function `{name}` is called before its definition"),
                        span,
                    ));
                }
                ExprKind::CallKw {
                    name: name.clone(),
                    pos_args,
                    kw_args,
                }
            }
            ExprKind::CallGeneric {
                name,
                type_args,
                pos_args,
                kw_args,
            } => {
                let mut targs = Vec::with_capacity(type_args.len());
                for t in type_args {
                    targs.push(self.rewrite_ty(t)?);
                }
                let pos_args: Vec<Expr> = pos_args
                    .iter()
                    .map(|a| self.rewrite_expr(a))
                    .collect::<Result<_>>()?;
                let kw_args = kw_args
                    .iter()
                    .map(|(k, v, s)| Ok((k.clone(), self.rewrite_expr(v)?, *s)))
                    .collect::<Result<Vec<_>>>()?;
                if self.generic_structs.contains_key(name) {
                    let mangled = self.specialize_struct(name, &targs, span)?;
                    ExprKind::Call {
                        name: mangled,
                        args: pos_args,
                    }
                } else if self.generic_funcs.contains_key(name) {
                    let mangled = self.specialize_func(name, &targs, span)?;
                    ExprKind::Call {
                        name: mangled,
                        args: pos_args,
                    }
                } else {
                    ExprKind::CallGeneric {
                        name: name.clone(),
                        type_args: targs,
                        pos_args,
                        kw_args,
                    }
                }
            }
            ExprKind::CallExpr { callee, args } => ExprKind::CallExpr {
                callee: Box::new(self.rewrite_expr(callee)?),
                args: args
                    .iter()
                    .map(|a| self.rewrite_expr(a))
                    .collect::<Result<_>>()?,
            },
            ExprKind::IfExpr {
                then_expr,
                cond,
                else_expr,
            } => ExprKind::IfExpr {
                then_expr: Box::new(self.rewrite_expr(then_expr)?),
                cond: Box::new(self.rewrite_expr(cond)?),
                else_expr: Box::new(self.rewrite_expr(else_expr)?),
            },
            ExprKind::Binary { op, lhs, rhs } => ExprKind::Binary {
                op: *op,
                lhs: Box::new(self.rewrite_expr(lhs)?),
                rhs: Box::new(self.rewrite_expr(rhs)?),
            },
            ExprKind::Unary { op, expr: inner } => ExprKind::Unary {
                op: *op,
                expr: Box::new(self.rewrite_expr(inner)?),
            },
        };
        Ok(Expr { kind, origin: crate::ast::NodeOrigin::new(self.dialect, span) })
    }

    fn rewrite_clauses(&mut self, clauses: &[CompClause]) -> Result<Vec<CompClause>> {
        let mut out = Vec::with_capacity(clauses.len());
        let mut added: Vec<(String, Option<Type>)> = Vec::new();
        for c in clauses {
            let iter = self.rewrite_expr(&c.iter)?;
            if c.vars.len() == 1 {
                if let Some(t) = self.infer_iter_elem(&iter) {
                    added.push((c.vars[0].clone(), self.env_types.insert(c.vars[0].clone(), t)));
                }
            }
            let mut conds = Vec::with_capacity(c.conds.len());
            for cond in &c.conds {
                conds.push(self.rewrite_expr(cond)?);
            }
            out.push(CompClause {
                vars: c.vars.clone(),
                iter,
                conds,
                span: c.span,
            });
        }
        for (v, prev) in added.into_iter().rev() {
            restore_env(&mut self.env_types, &v, prev);
        }
        Ok(out)
    }
}

struct Rewritten {
    /// Carried through unchanged: monomorphization never changes the module's contract.
    dialect: crate::dialect::DialectSpec,
    /// Import declarations pass through untouched: monomorphization never adds or drops a module.
    imports: Vec<ImportDecl>,
    structs: Vec<StructDef>,
    traits: Vec<TraitDef>,
    enums: Vec<EnumDef>,
    funcs: Vec<Func>,
    externs: Vec<ExternDecl>,
    consts: Vec<GlobalConst>,
}

// ---------------------------------------------------------------------------
// Type substitution
// ---------------------------------------------------------------------------

