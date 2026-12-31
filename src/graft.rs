//! AX-034: cross-module types and generic templates by AST grafting.
//!
//! The resolver (AX-030) proves every import binding exists and is exported; AX-033 links
//! functions and constants across object files. This module handles the rest of an import's
//! surface — `class`/`enum` definitions and generic templates — by *grafting* the definition
//! into the importing module's AST as a private definition before lowering. The existing
//! monomorphizer then specializes templates in the importer exactly as if they were written
//! there, methods emit with the method table's usual `internal` linkage, and struct/enum
//! layouts are re-declared per module (LLVM struct types are structural at the object level,
//! so two modules' `%ArchxStruct_Point` with the same fields are ABI-compatible).
//!
//! Grafting is transitively closed: a template that calls its defining module's private helper
//! brings the helper along, so a grafted body never rebinds a name against the importer's
//! namespace. References to *public* functions become extern calls (the AX-033 `declare` path)
//! instead of copies, so a `pub fn` still has exactly one definition in the linked binary.
//!
//! One honest limit: grafted bodies refer to their defining module's items by the names those
//! items have there, and those names must be free in the importer. A collision — the importer
//! defines `helper` and an imported template's private dependency is also called `helper` — is
//! a precise E0511, not a silent rebind. (Aliased imports of the item itself are fine: the
//! graft is renamed, including `self` types and recursive calls.) When the importer already
//! has a same-named type with an identical layout, that type serves — same fields, same order,
//! same ABI.

use std::collections::{BTreeMap, BTreeSet};

use crate::ast::{EnumDef, Func, GlobalConst, ImportDecl, ImportName, Program, StructDef};
use crate::codegen::{mangle_public_fn, ExternConst, ExternFn};
use crate::diag::{Diagnostic, Span};
use crate::resolve::ResolvedModule;
use crate::{source_failure, DriverError};

mod graft_walk;

use graft_walk::*;

/// Everything one module needs from the modules it imports, ready for codegen.
#[derive(Default)]
pub(crate) struct GraftPlan {
    /// Private definitions to append to the importer's program before lowering: imported types
    /// and templates plus every private dependency they reference, transitively.
    pub structs: Vec<StructDef>,
    pub enums: Vec<EnumDef>,
    pub funcs: Vec<Func>,
    pub consts: Vec<GlobalConst>,
    /// `pub fn`s the importer calls by symbol (AX-033): explicitly imported, or referenced by a
    /// grafted body.
    pub extern_fns: Vec<ExternFn>,
    /// `pub` constants fold into the importer as immediates — they have no symbol.
    pub extern_consts: Vec<ExternConst>,
}

/// A top-level definition somewhere in the graph.
enum Item<'a> {
    Fn(&'a Func),
    Struct(&'a StructDef),
    Enum(&'a EnumDef),
    Const(&'a GlobalConst),
}

impl<'a> Item<'a> {
    fn orig_name(&self) -> String {
        match self {
            Item::Fn(f) => f.name.clone(),
            Item::Struct(s) => s.name.clone(),
            Item::Enum(e) => e.name.clone(),
            Item::Const(c) => c.name.clone(),
        }
    }
}

/// The module as codegen will see it: its own program with namespace member accesses resolved
/// (`import util` + `util.answer()` becomes a call to a bound name), grafted definitions
/// appended, and the extern tables for the AX-033 declare path.
pub(crate) struct Prepared {
    pub program: Program,
    pub extern_fns: Vec<ExternFn>,
    pub extern_consts: Vec<ExternConst>,
}

/// Plans and applies one module's imports (AX-033/AX-034 + whole-module namespaces).
///
/// Whole-module member access is planned by *desugaring*: `util.answer()` rewrites to a call of
/// the bound name `util__answer`, and a synthetic `from util import answer as util__answer`
/// flows through the ordinary planner — so extern seeding, grafting, aliasing and the E0511
/// collision rules all apply uniformly. Only single-segment imports (`import util`) get member
/// access; `import a.b` binds `a` as a name whose submodule member access is not rewritten yet.
pub(crate) fn prepare(
    module: &ResolvedModule,
    modules: &[ResolvedModule],
    json: bool,
) -> Result<Prepared, DriverError> {
    let bindings = ns_bindings(module);
    let mut program = module.program.clone();
    let mut import_targets = module.import_targets.clone();

    if !bindings.is_empty() {
        // Rewrite every member access through a namespace, in the module's own functions and
        // methods, and collect the members used: `(namespace, member)` -> first use span.
        let mut members: BTreeMap<(String, String), Span> = BTreeMap::new();
        for f in &mut program.funcs {
            let mut sink = BTreeSet::new();
            let mut mode = NsMode::Rewrite {
                bindings: &bindings,
                members: &mut members,
            };
            walk_func(f, &BTreeMap::new(), &mut sink, &mut mode);
        }
        for sdef in &mut program.structs {
            for m in &mut sdef.methods {
                let mut sink = BTreeSet::new();
                let mut mode = NsMode::Rewrite {
                    bindings: &bindings,
                    members: &mut members,
                };
                walk_func(m, &BTreeMap::new(), &mut sink, &mut mode);
            }
        }
        // Validate each used member against the target's exports, then add one synthetic
        // `from <ns> import <member> as <ns>__<member>` per namespace.
        let mut by_ns: BTreeMap<String, Vec<(String, Span)>> = BTreeMap::new();
        for ((ns, member), span) in members {
            by_ns.entry(ns).or_default().push((member, span));
        }
        for (ns, used) in by_ns {
            let (target, decl_span, path) = bindings[&ns].clone();
            let mut names: Vec<ImportName> = Vec::new();
            for (member, span) in used {
                check_namespace_member(module, modules, target, &ns, &member, span, json)?;
                names.push(ImportName {
                    alias: Some(ns_member_alias(&ns, &member)),
                    name: member,
                    span,
                });
            }
            let _ = decl_span;
            program.imports.push(ImportDecl {
                path,
                alias: None,
                names: Some(names),
                span: decl_span,
            });
            import_targets.push(target);
        }
    }

    let planned_module = ResolvedModule {
        dotted: module.dotted.clone(),
        path: module.path.clone(),
        source: module.source.clone(),
        program,
        import_targets,
    };
    let plan = plan_imports(&planned_module, modules, json)?;
    let mut program = planned_module.program;
    program.structs.extend(plan.structs);
    program.enums.extend(plan.enums);
    program.funcs.extend(plan.funcs);
    program.consts.extend(plan.consts);
    Ok(Prepared {
        program,
        extern_fns: plan.extern_fns,
        extern_consts: plan.extern_consts,
    })
}

/// Whole-module namespace bindings: `import util` binds `util`; `import pkg.util as pu` binds
/// `pu`; unaliased `import pkg.util` binds the dotted path `pkg.util` so `pkg.util.f()` can be
/// rewritten to a synthetic member import.
fn ns_bindings(module: &ResolvedModule) -> BTreeMap<String, (usize, Span, Vec<String>)> {
    let mut out = BTreeMap::new();
    for (decl_index, decl) in module.program.imports.iter().enumerate() {
        if decl.names.is_some() {
            continue;
        }
        let local = match &decl.alias {
            Some(alias) => alias.clone(),
            None if decl.path.len() == 1 => decl.path[0].clone(),
            None => decl.path.join("."),
        };
        if let Some(&target) = module.import_targets.get(decl_index) {
            out.insert(local, (target, decl.span, decl.path.clone()));
        }
    }
    out
}

/// `import util` + `util.answer()` must mean a *pub* member of `util`: a private one is E0510
/// (same contract as the explicit `from` form), a missing one is E0504.
fn check_namespace_member(
    module: &ResolvedModule,
    modules: &[ResolvedModule],
    target: usize,
    ns: &str,
    member: &str,
    span: Span,
    json: bool,
) -> Result<(), DriverError> {
    let tmod = &modules[target];
    let tprog = &tmod.program;
    let is_pub_fn = tprog.funcs.iter().any(|f| f.is_pub && f.name == member);
    let is_pub_struct = tprog.structs.iter().any(|s| s.is_pub && s.name == member);
    let is_pub_enum = tprog.enums.iter().any(|e| e.is_pub && e.name == member);
    let is_pub_const = tprog.consts.iter().any(|c| c.is_pub && c.name == member);
    if is_pub_fn || is_pub_struct || is_pub_enum || is_pub_const {
        return Ok(());
    }
    let defined_span = tprog
        .funcs
        .iter()
        .find(|f| f.name == member)
        .map(|f| f.span)
        .or_else(|| tprog.structs.iter().find(|s| s.name == member).map(|s| s.span))
        .or_else(|| tprog.enums.iter().find(|e| e.name == member).map(|e| e.span))
        .or_else(|| tprog.consts.iter().find(|c| c.name == member).map(|c| c.span));
    if let Some(def_span) = defined_span {
        return Err(source_failure(
            &module.source,
            &module.path,
            &Diagnostic::new(
                format!(
                    "E0510: module `{ns}` defines `{member}` but does not export it — add `pub` to the definition at {}:{}:{}",
                    tmod.path.display(),
                    def_span.line,
                    def_span.col
                ),
                span,
            ),
            json,
        ));
    }
    Err(source_failure(
        &module.source,
        &module.path,
        &Diagnostic::new(
            format!("E0504: module `{ns}` has no top-level definition `{member}` to import"),
            span,
        ),
        json,
    ))
}

/// Plans the imports of one module against the whole resolved graph.
///
/// `module` is the importer; `modules` is the graph in topological order (the module's
/// `import_targets` index into it). The plan is deterministic (AX-012): every walk is over
/// sorted sets, and codegen keys its extern tables by local name.
pub(crate) fn plan_imports(
    module: &ResolvedModule,
    modules: &[ResolvedModule],
    json: bool,
) -> Result<GraftPlan, DriverError> {
    Planner::new(module, modules, json).run()
}

struct Planner<'a> {
    module: &'a ResolvedModule,
    modules: &'a [ResolvedModule],
    json: bool,
    plan: GraftPlan,
    /// `(defining module, original name)` -> local name in the importer, for everything already
    /// planned (explicit or transitive). Doubles as the rewrite map for grafted bodies.
    planned: BTreeMap<(usize, String), String>,
    /// Local name -> `(defining module, original name)`: the inverse of `planned`, used to tell
    /// "same item again" (dedupe) apart from a true collision (E0511).
    planned_locals: BTreeMap<String, (usize, String)>,
    /// Names the importer itself occupies: its own top-level definitions plus every namespace
    /// its whole-module imports bind.
    taken: BTreeMap<String, String>,
    /// Transitive references still to process: `(module the name was written against, the name
    /// as written, span of the import that brought the chain in)`.
    worklist: Vec<(usize, String, Span)>,
}

impl<'a> Planner<'a> {
    fn new(module: &'a ResolvedModule, modules: &'a [ResolvedModule], json: bool) -> Self {
        let mut taken: BTreeMap<String, String> = BTreeMap::new();
        for f in &module.program.funcs {
            taken.insert(f.name.clone(), "a function defined here".to_string());
        }
        for s in &module.program.structs {
            taken.insert(s.name.clone(), "a class defined here".to_string());
        }
        for e in &module.program.enums {
            taken.insert(e.name.clone(), "an enum defined here".to_string());
        }
        for c in &module.program.consts {
            taken.insert(c.name.clone(), "a constant defined here".to_string());
        }
        // Whole-module imports bind the namespace name; nothing grafted may take it over.
        for decl in &module.program.imports {
            if decl.names.is_none() {
                let bound = decl.alias.clone().unwrap_or_else(|| decl.path[0].clone());
                taken.insert(bound.clone(), format!("the module namespace `{bound}`"));
            }
        }
        Self {
            module,
            modules,
            json,
            plan: GraftPlan::default(),
            planned: BTreeMap::new(),
            planned_locals: BTreeMap::new(),
            taken,
            worklist: Vec::new(),
        }
    }

    fn run(mut self) -> Result<GraftPlan, DriverError> {
        self.plan_explicit_imports()?;
        self.drain_worklist()?;
        Ok(self.plan)
    }

    // ---------------- Phase A: the import declarations themselves ----------------

    fn plan_explicit_imports(&mut self) -> Result<(), DriverError> {
        // Hoist the shared references so the loop can call `&mut self` methods: reading through
        // a `&'a` field gives items the graph's lifetime, not `self`'s borrow.
        let module = self.module;
        for (decl_index, decl) in module.program.imports.iter().enumerate() {
            let Some(&target) = module.import_targets.get(decl_index) else {
                continue; // the resolver reported the real error; never mask it here
            };
            let Some(items) = &decl.names else {
                continue; // whole-module namespace — member calls wire up with AX-035
            };
            for item in items {
                let local = item.alias.clone().unwrap_or_else(|| item.name.clone());
                let Some((owner, found)) = self.resolve_item(target, &item.name) else {
                    continue; // E0504/E0510 fired in the resolver already
                };
                let orig = found.orig_name();
                match found {
                    Item::Const(c) => {
                        // Constants fold into the importer as immediates (AX-033): no symbol.
                        self.claim(local.clone(), owner, &orig, item.span)?;
                        self.plan.extern_consts.push(ExternConst {
                            local_name: local,
                            ty: c.ty.clone(),
                            value: c.value.clone(),
                        });
                    }
                    Item::Fn(f) if f.type_params.is_empty() => {
                        // The AX-033 path: call the defining module's exported symbol. The
                        // signature's types are layout dependencies — enqueue them.
                        self.claim(local.clone(), owner, &orig, item.span)?;
                        let mut deps = BTreeSet::new();
                        for ty in f.params.iter().map(|p| &p.ty).chain(f.ret.iter()) {
                            collect_type_names(ty, &mut deps);
                        }
                        self.plan.extern_fns.push(ExternFn {
                            local_name: local,
                            symbol: mangle_public_fn(&self.modules[owner].dotted, &orig),
                            params: f.params.iter().map(|p| p.ty.clone()).collect(),
                            param_names: f.params.iter().map(|p| p.name.clone()).collect(),
                            defaults: f.params.iter().map(|p| p.default.clone()).collect(),
                            param_kinds: f.params.iter().map(|p| p.kind).collect(),
                            defining_compat: matches!(
                                self.modules[owner].program.dialect.dialect,
                                crate::dialect::Dialect::Compat
                            ),
                            ret: f.ret.clone(),
                            is_generator: crate::ast::stmts_contain_yield(&f.body),
                        });
                        self.enqueue(owner, deps, item.span);
                    }
                    Item::Fn(f) => {
                        // A generic template: graft it so the monomorphizer specializes it here.
                        // Claim first so the rewrite map renames recursive calls too.
                        self.claim(local.clone(), owner, &orig, item.span)?;
                        let alias = self.alias_map_for(owner);
                        let mut g = f.clone();
                        g.name = local.clone();
                        g.is_pub = false; // grafts never re-export from the importer's object
                        let mut deps = BTreeSet::new();
                        let mut ns_names = BTreeSet::new();
                        let mut blocked = BTreeSet::new();
                        {
                            let mut mode = self.detect_ns(owner, &mut ns_names, &mut blocked);
                            walk_func(&mut g, &alias, &mut deps, &mut mode);
                        }
                        if let Some(ns) = blocked.iter().next() {
                            return Err(self.ns_in_graft(&local, ns, owner, item.span));
                        }
                        self.plan.funcs.push(g);
                        self.enqueue(owner, deps, item.span);
                    }
                    Item::Struct(s) => {
                        self.claim(local.clone(), owner, &orig, item.span)?;
                        let mut ns_names = BTreeSet::new();
                        let mut blocked = BTreeSet::new();
                        let (g, deps) = {
                            let mut mode = self.detect_ns(owner, &mut ns_names, &mut blocked);
                            self.graft_struct(owner, s, &local, &mut mode)
                        };
                        if let Some(ns) = blocked.iter().next() {
                            return Err(self.ns_in_graft(&local, ns, owner, item.span));
                        }
                        self.plan.structs.push(g);
                        self.enqueue(owner, deps, item.span);
                    }
                    Item::Enum(e) => {
                        self.claim(local.clone(), owner, &orig, item.span)?;
                        let (g, deps) = self.graft_enum(owner, e, &local);
                        self.plan.enums.push(g);
                        self.enqueue(owner, deps, item.span);
                    }
                }
            }
        }
        Ok(())
    }

    // ---------------- Phase B: the transitive closure ----------------

    fn enqueue(&mut self, definer: usize, names: BTreeSet<String>, span: Span) {
        for name in names {
            self.worklist.push((definer, name, span));
        }
    }

    fn drain_worklist(&mut self) -> Result<(), DriverError> {
        let module = self.module;
        while let Some((definer, written, span)) = self.worklist.pop() {
            let Some((owner, found)) = self.resolve_item(definer, &written) else {
                continue; // a builtin (`print`, `len`, ...) or a runtime value, not a module item
            };
            let orig = found.orig_name();
            // Already planned under some local name: the reference resolves there.
            if self.planned.contains_key(&(owner, orig.clone())) {
                continue;
            }
            // A same-named type the importer defines itself serves as the layout when — and only
            // when — the layouts agree; two different `Point`s is an E0511, never a silent
            // ABI mismatch.
            match &found {
                Item::Struct(s) => {
                    if let Some(own) = module.program.structs.iter().find(|x| x.name == written) {
                        if struct_layout_eq(own, s) {
                            self.planned.insert((owner, orig), written);
                            continue;
                        }
                        return Err(self.collision(
                            &written,
                            owner,
                            "a class defined here with a different layout",
                            span,
                        ));
                    }
                }
                Item::Enum(e) => {
                    if let Some(own) = module.program.enums.iter().find(|x| x.name == written) {
                        if enum_layout_eq(own, e) {
                            self.planned.insert((owner, orig), written);
                            continue;
                        }
                        return Err(self.collision(
                            &written,
                            owner,
                            "an enum defined here with a different layout",
                            span,
                        ));
                    }
                }
                _ => {}
            }
            // The name a grafted body uses must be free in the importer — a graft under a taken
            // name would silently rebind the body's references.
            if let Some(why) = self.taken.get(&written).cloned() {
                return Err(self.collision(&written, owner, &why, span));
            }
            if let Some((other_owner, other_orig)) = self.planned_locals.get(&written).cloned() {
                if other_owner != owner || other_orig != orig {
                    return Err(self.collision(
                        &written,
                        owner,
                        &format!(
                            "`{}` imported from `{}`",
                            other_orig, self.modules[other_owner].dotted
                        ),
                        span,
                    ));
                }
                continue; // the same item under the same name
            }
            match found {
                Item::Fn(f) if f.is_pub && f.type_params.is_empty() => {
                    // Public and concrete: one definition in the binary, called by symbol.
                    let mut deps = BTreeSet::new();
                    for ty in f.params.iter().map(|p| &p.ty).chain(f.ret.iter()) {
                        collect_type_names(ty, &mut deps);
                    }
                    self.plan.extern_fns.push(ExternFn {
                        local_name: written.clone(),
                        symbol: mangle_public_fn(&self.modules[owner].dotted, &orig),
                        params: f.params.iter().map(|p| p.ty.clone()).collect(),
                        param_names: f.params.iter().map(|p| p.name.clone()).collect(),
                        defaults: f.params.iter().map(|p| p.default.clone()).collect(),
                        param_kinds: f.params.iter().map(|p| p.kind).collect(),
                        defining_compat: matches!(
                            self.modules[owner].program.dialect.dialect,
                            crate::dialect::Dialect::Compat
                        ),
                        ret: f.ret.clone(),
                        is_generator: crate::ast::stmts_contain_yield(&f.body),
                    });
                    self.claim(written, owner, &orig, span)?;
                    self.enqueue(owner, deps, span);
                }
                Item::Fn(f) => {
                    // Private or generic: graft a copy (private fns have `internal` linkage in
                    // their own object — they cannot be called across the boundary).
                    let alias = self.alias_map_for(owner);
                    let mut g = f.clone();
                    g.is_pub = false;
                    let mut deps = BTreeSet::new();
                    let mut ns_names = BTreeSet::new();
                    let mut blocked = BTreeSet::new();
                    {
                        let mut mode = self.detect_ns(owner, &mut ns_names, &mut blocked);
                        walk_func(&mut g, &alias, &mut deps, &mut mode);
                    }
                    if let Some(ns) = blocked.iter().next() {
                        return Err(self.ns_in_graft(&written, ns, owner, span));
                    }
                    self.claim(written.clone(), owner, &orig, span)?;
                    self.plan.funcs.push(g);
                    self.enqueue(owner, deps, span);
                }
                Item::Struct(s) => {
                    let mut ns_names = BTreeSet::new();
                    let mut blocked = BTreeSet::new();
                    let (g, deps) = {
                        let mut mode = self.detect_ns(owner, &mut ns_names, &mut blocked);
                        self.graft_struct(owner, s, &written, &mut mode)
                    };
                    if let Some(ns) = blocked.iter().next() {
                        return Err(self.ns_in_graft(&written, ns, owner, span));
                    }
                    self.claim(written.clone(), owner, &orig, span)?;
                    self.plan.structs.push(g);
                    self.enqueue(owner, deps, span);
                }
                Item::Enum(e) => {
                    let (g, deps) = self.graft_enum(owner, e, &written);
                    self.claim(written.clone(), owner, &orig, span)?;
                    self.plan.enums.push(g);
                    self.enqueue(owner, deps, span);
                }
                Item::Const(c) => {
                    // A private constant referenced by a grafted body folds in like a local one.
                    let alias = self.alias_map_for(owner);
                    let mut g = c.clone();
                    g.is_pub = false;
                    let mut deps = BTreeSet::new();
                    let mut ns_names = BTreeSet::new();
                    let mut blocked = BTreeSet::new();
                    {
                        let mut mode = self.detect_ns(owner, &mut ns_names, &mut blocked);
                        walk_expr(&mut g.value, &alias, &mut deps, &BTreeSet::new(), &mut mode);
                    }
                    if let Some(ns) = blocked.iter().next() {
                        return Err(self.ns_in_graft(&written, ns, owner, span));
                    }
                    self.claim(written.clone(), owner, &orig, span)?;
                    self.plan.consts.push(g);
                    self.enqueue(owner, deps, span);
                }
            }
        }
        Ok(())
    }

    // ---------------- Shared machinery ----------------

    /// Grafts a struct/class under `local`: a contained rename of the type inside its own
    /// definition (`self` parameter types, field types, method bodies naming the type), then
    /// the fused alias-rewrite + dependency-collection walk over fields and methods.
    fn graft_struct(
        &self,
        owner: usize,
        s: &StructDef,
        local: &str,
        ns: &mut NsMode,
    ) -> (StructDef, BTreeSet<String>) {
        let mut alias = self.alias_map_for(owner);
        if local != s.name {
            alias.insert(s.name.clone(), local.to_string());
        }
        let mut g = s.clone();
        g.name = local.to_string();
        g.is_pub = false;
        let mut deps = BTreeSet::new();
        for field in &mut g.fields {
            walk_type(&mut field.ty, &alias, &mut deps);
        }
        for method in &mut g.methods {
            walk_func(method, &alias, &mut deps, ns);
        }
        (g, deps)
    }

    fn graft_enum(&self, owner: usize, e: &EnumDef, local: &str) -> (EnumDef, BTreeSet<String>) {
        let mut alias = self.alias_map_for(owner);
        if local != e.name {
            alias.insert(e.name.clone(), local.to_string());
        }
        let mut g = e.clone();
        g.name = local.to_string();
        g.is_pub = false;
        let mut deps = BTreeSet::new();
        for variant in &mut g.variants {
            for ty in &mut variant.fields {
                walk_type(ty, &alias, &mut deps);
            }
        }
        (g, deps)
    }

    /// Resolves `name` as seen from module `from`: its own top-level definitions first, then
    /// the names its `from ... import` declarations bound (following the chain to the defining
    /// module). `None` means "not a module item" — a builtin or runtime value.
    fn resolve_item(&self, from: usize, name: &str) -> Option<(usize, Item<'a>)> {
        let modules = self.modules;
        let module = &modules[from];
        if let Some(f) = module.program.funcs.iter().find(|f| f.name == name) {
            return Some((from, Item::Fn(f)));
        }
        if let Some(s) = module.program.structs.iter().find(|s| s.name == name) {
            return Some((from, Item::Struct(s)));
        }
        if let Some(e) = module.program.enums.iter().find(|e| e.name == name) {
            return Some((from, Item::Enum(e)));
        }
        if let Some(c) = module.program.consts.iter().find(|c| c.name == name) {
            return Some((from, Item::Const(c)));
        }
        // A name the module itself imported: follow the binding to the defining module.
        for (decl_index, decl) in module.program.imports.iter().enumerate() {
            let Some(items) = &decl.names else { continue };
            for item in items {
                let local = item.alias.as_ref().unwrap_or(&item.name);
                if local == name {
                    let target = *module.import_targets.get(decl_index)?;
                    return self.resolve_item(target, &item.name);
                }
            }
        }
        None
    }

    /// A Detect-mode namespace context for grafts out of `owner`: any use of the owner's own
    /// whole-module import namespaces inside a grafted body is collected in `blocked`.
    fn detect_ns<'m>(
        &self,
        owner: usize,
        names: &'m mut BTreeSet<String>,
        blocked: &'m mut BTreeSet<String>,
    ) -> NsMode<'m> {
        *names = ns_binding_names(&self.modules[owner]);
        NsMode::Detect {
            bindings: names,
            blocked,
        }
    }

    /// The rewrite map for bodies defined in `definer`: names the importer bound under an alias
    /// (`from a import f as g` rewrites `f` to `g` inside anything grafted out of `a`).
    fn alias_map_for(&self, definer: usize) -> BTreeMap<String, String> {
        self.planned
            .iter()
            .filter(|((d, _), _)| *d == definer)
            .map(|((_, orig), local)| (orig.clone(), local.clone()))
            .collect()
    }

    /// Records `local` as taken by `(owner, orig)`; errors with E0511 when `local` is taken by
    /// something else. Returns Ok without claiming when this exact item is already planned.
    fn claim(
        &mut self,
        local: String,
        owner: usize,
        orig: &str,
        span: Span,
    ) -> Result<(), DriverError> {
        if let Some((o, n)) = self.planned_locals.get(&local) {
            if *o == owner && n == orig {
                return Ok(()); // the same item under the same name — already planned
            }
            return Err(self.collision(
                &local,
                owner,
                &format!("`{}` imported from `{}`", n, self.modules[*o].dotted),
                span,
            ));
        }
        if let Some(why) = self.taken.get(&local).cloned() {
            return Err(self.collision(&local, owner, &why, span));
        }
        self.planned.insert((owner, orig.to_string()), local.clone());
        self.planned_locals.insert(local, (owner, orig.to_string()));
        Ok(())
    }

    /// A grafted definition used its own module's whole-module namespace (`import c` in the
    /// definer; the body calls `c.f()`): the namespace does not exist in the importer, and
    /// silently dropping the qualifier would be a miscompile — E0511 with the fix.
    fn ns_in_graft(&self, item: &str, ns: &str, owner: usize, span: Span) -> DriverError {
        source_failure(
            &self.module.source,
            &self.module.path,
            &Diagnostic::new(
                format!(
                    "E0511: `{item}` from module `{}` uses `{ns}.…` — a whole-module namespace of its own module; namespaces are not re-exported, so in `{}` write `from {ns} import …` instead",
                    self.modules[owner].dotted,
                    self.modules[owner].dotted
                ),
                span,
            ),
            self.json,
        )
    }

    fn collision(&self, name: &str, owner: usize, why: &str, span: Span) -> DriverError {
        source_failure(
            &self.module.source,
            &self.module.path,
            &Diagnostic::new(
                format!(
                    "E0511: `{name}` — needed by an import from module `{}` — collides with {why} in this module; cross-module imports share the importing module's namespace, so rename one of them",
                    self.modules[owner].dotted
                ),
                span,
            ),
            self.json,
        )
    }
}

