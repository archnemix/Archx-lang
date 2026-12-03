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

use crate::ast::{
    AssignTarget, CompClause, EnumDef, Expr, ExprKind, FStrPart, Func, GlobalConst, MatchCase,
    Param, Pattern, Stmt, StmtKind, StructDef, Type,
};
use crate::codegen::{mangle_public_fn, ExternConst, ExternFn};
use crate::diag::{Diagnostic, Span};
use crate::resolve::ResolvedModule;
use crate::{source_failure, DriverError};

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
                            ret: f.ret.clone(),
                        });
                        self.enqueue(owner, deps, item.span);
                    }
                    Item::Fn(f) => {
                        // A generic template: graft it so the monomorphizer specializes it here.
                        // Claim first so the rewrite map renames recursive calls too.
                        self.claim(local.clone(), owner, &orig, item.span)?;
                        let alias = self.alias_map_for(owner);
                        let mut g = f.clone();
                        g.name = local;
                        g.is_pub = false; // grafts never re-export from the importer's object
                        let mut deps = BTreeSet::new();
                        walk_func(&mut g, &alias, &mut deps);
                        self.plan.funcs.push(g);
                        self.enqueue(owner, deps, item.span);
                    }
                    Item::Struct(s) => {
                        self.claim(local.clone(), owner, &orig, item.span)?;
                        let (g, deps) = self.graft_struct(owner, s, &local);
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
                        ret: f.ret.clone(),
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
                    walk_func(&mut g, &alias, &mut deps);
                    self.claim(written.clone(), owner, &orig, span)?;
                    self.plan.funcs.push(g);
                    self.enqueue(owner, deps, span);
                }
                Item::Struct(s) => {
                    let (g, deps) = self.graft_struct(owner, s, &written);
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
                    walk_expr(&mut g.value, &alias, &mut deps, &BTreeSet::new());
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
            walk_func(method, &alias, &mut deps);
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

// ---------------------------------------------------------------------------
// The fused walker: rewrites aliased references in place and collects the
// top-level names a grafted body still depends on.
// ---------------------------------------------------------------------------

type Alias = BTreeMap<String, String>;

fn walk_func(f: &mut Func, alias: &Alias, deps: &mut BTreeSet<String>) {
    let locals = collect_locals(f);
    for param in &mut f.params {
        walk_type(&mut param.ty, alias, deps);
        if let Some(d) = &mut param.default {
            walk_expr(d, alias, deps, &locals);
        }
    }
    if let Some(ret) = &mut f.ret {
        walk_type(ret, alias, deps);
    }
    for name in &mut f.globals {
        if let Some(new) = alias.get(name) {
            *name = new.clone();
        }
        deps.insert(name.clone());
    }
    walk_stmts(&mut f.body, alias, deps, &locals);
}

fn walk_stmts(
    stmts: &mut [Stmt],
    alias: &Alias,
    deps: &mut BTreeSet<String>,
    locals: &BTreeSet<String>,
) {
    for stmt in stmts {
        walk_stmt(stmt, alias, deps, locals);
    }
}

fn walk_stmt(
    stmt: &mut Stmt,
    alias: &Alias,
    deps: &mut BTreeSet<String>,
    locals: &BTreeSet<String>,
) {
    match &mut stmt.kind {
        StmtKind::Let { ty, value, .. } => {
            if let Some(ty) = ty {
                walk_type(ty, alias, deps);
            }
            walk_expr(value, alias, deps, locals);
        }
        StmtKind::Assign { target, value, .. } => {
            walk_target(target, alias, deps, locals);
            walk_expr(value, alias, deps, locals);
        }
        StmtKind::Return(value) => {
            if let Some(value) = value {
                walk_expr(value, alias, deps, locals);
            }
        }
        StmtKind::Expr(e) => walk_expr(e, alias, deps, locals),
        StmtKind::If {
            cond,
            then_body,
            else_body,
        } => {
            walk_expr(cond, alias, deps, locals);
            walk_stmts(then_body, alias, deps, locals);
            if let Some(body) = else_body {
                walk_stmts(body, alias, deps, locals);
            }
        }
        StmtKind::While {
            cond,
            body,
            else_body,
        } => {
            walk_expr(cond, alias, deps, locals);
            walk_stmts(body, alias, deps, locals);
            if let Some(body) = else_body {
                walk_stmts(body, alias, deps, locals);
            }
        }
        StmtKind::For {
            start,
            end,
            step,
            body,
            else_body,
            ..
        } => {
            walk_expr(start, alias, deps, locals);
            walk_expr(end, alias, deps, locals);
            if let Some(step) = step {
                walk_expr(step, alias, deps, locals);
            }
            walk_stmts(body, alias, deps, locals);
            if let Some(body) = else_body {
                walk_stmts(body, alias, deps, locals);
            }
        }
        StmtKind::ForEach {
            iter,
            body,
            else_body,
            ..
        } => {
            walk_expr(iter, alias, deps, locals);
            walk_stmts(body, alias, deps, locals);
            if let Some(body) = else_body {
                walk_stmts(body, alias, deps, locals);
            }
        }
        StmtKind::ForEnumerate {
            iter, start, body, ..
        } => {
            walk_expr(iter, alias, deps, locals);
            if let Some(start) = start {
                walk_expr(start, alias, deps, locals);
            }
            walk_stmts(body, alias, deps, locals);
        }
        StmtKind::ForDictItems { dict, body, .. } => {
            walk_expr(dict, alias, deps, locals);
            walk_stmts(body, alias, deps, locals);
        }
        StmtKind::ForZip { iters, body, .. } => {
            for iter in iters {
                walk_expr(iter, alias, deps, locals);
            }
            walk_stmts(body, alias, deps, locals);
        }
        StmtKind::ForTupleUnpack { iter, body, .. } => {
            walk_expr(iter, alias, deps, locals);
            walk_stmts(body, alias, deps, locals);
        }
        StmtKind::TupleAssign { value, .. } => walk_expr(value, alias, deps, locals),
        StmtKind::Match { subject, cases } => {
            walk_expr(subject, alias, deps, locals);
            for MatchCase {
                pattern,
                guard,
                body,
                ..
            } in cases
            {
                walk_pattern(pattern, alias, deps);
                if let Some(guard) = guard {
                    walk_expr(guard, alias, deps, locals);
                }
                walk_stmts(body, alias, deps, locals);
            }
        }
        StmtKind::Region { body } => walk_stmts(body, alias, deps, locals),
        StmtKind::Assert { cond, msg } => {
            walk_expr(cond, alias, deps, locals);
            if let Some(msg) = msg {
                walk_expr(msg, alias, deps, locals);
            }
        }
        StmtKind::Del { .. } => {}
        StmtKind::DelIndex { target, index } => {
            walk_expr(target, alias, deps, locals);
            walk_expr(index, alias, deps, locals);
        }
        // `global NAME` is exactly a module-constant reference: rewrite and record it.
        StmtKind::Global { names } => {
            for name in names {
                if let Some(new) = alias.get(name) {
                    *name = new.clone();
                }
                deps.insert(name.clone());
            }
        }
        StmtKind::Pass | StmtKind::Break | StmtKind::Continue => {}
    }
}

fn walk_target(
    target: &mut AssignTarget,
    alias: &Alias,
    deps: &mut BTreeSet<String>,
    locals: &BTreeSet<String>,
) {
    match target {
        AssignTarget::Var(_) => {}
        AssignTarget::Index { target, index } => {
            walk_expr(target, alias, deps, locals);
            walk_expr(index, alias, deps, locals);
        }
        AssignTarget::Field { target, .. } => walk_expr(target, alias, deps, locals),
        AssignTarget::Slice {
            target,
            start,
            stop,
            step,
        } => {
            walk_expr(target, alias, deps, locals);
            for part in [start, stop, step].into_iter().flatten() {
                walk_expr(part, alias, deps, locals);
            }
        }
    }
}

fn walk_pattern(pattern: &mut Pattern, alias: &Alias, deps: &mut BTreeSet<String>) {
    match pattern {
        Pattern::EnumVariant {
            enum_name, args, ..
        } => {
            if let Some(new) = alias.get(enum_name) {
                *enum_name = new.clone();
            }
            deps.insert(enum_name.clone());
            for arg in args {
                walk_pattern(arg, alias, deps);
            }
        }
        Pattern::Tuple(parts, _) | Pattern::Or(parts, _) => {
            for part in parts {
                walk_pattern(part, alias, deps);
            }
        }
        _ => {}
    }
}

/// A `Target.Something` access may name an enum type (construction/match), not a value: when
/// the target is a bare non-local name, rewrite it through the alias map and record it.
fn walk_access_target(
    target: &mut Expr,
    alias: &Alias,
    deps: &mut BTreeSet<String>,
    locals: &BTreeSet<String>,
) {
    if let ExprKind::Var(name) = &mut target.kind {
        if !locals.contains(name.as_str()) {
            if let Some(new) = alias.get(name) {
                *name = new.clone();
            }
            deps.insert(name.clone());
        }
    }
    walk_expr(target, alias, deps, locals);
}

fn walk_expr(
    expr: &mut Expr,
    alias: &Alias,
    deps: &mut BTreeSet<String>,
    locals: &BTreeSet<String>,
) {
    match &mut expr.kind {
        ExprKind::Int(_)
        | ExprKind::BigInt(_)
        | ExprKind::Float(_)
        | ExprKind::Bool(_)
        | ExprKind::NoneLit
        | ExprKind::Str(_) => {}
        ExprKind::FString(parts) => {
            for part in parts {
                match part {
                    FStrPart::Lit(_) => {}
                    FStrPart::Expr(e) => walk_expr(e, alias, deps, locals),
                    FStrPart::Spec { expr, .. } => walk_expr(expr, alias, deps, locals),
                }
            }
        }
        ExprKind::Var(name) => {
            // A local is none of the definer's business; anything else may be a module constant
            // (or, in a value position, a function reference).
            if !locals.contains(name.as_str()) {
                if let Some(new) = alias.get(name) {
                    *name = new.clone();
                }
                deps.insert(name.clone());
            }
        }
        ExprKind::ArrayLit(items) | ExprKind::SetLit(items) | ExprKind::TupleLit(items) => {
            for item in items {
                walk_expr(item, alias, deps, locals);
            }
        }
        ExprKind::ArrayRepeat { value, count } => {
            walk_expr(value, alias, deps, locals);
            walk_expr(count, alias, deps, locals);
        }
        ExprKind::DictLit(pairs) => {
            for (k, v) in pairs {
                walk_expr(k, alias, deps, locals);
                walk_expr(v, alias, deps, locals);
            }
        }
        ExprKind::ListComp { elt, clauses }
        | ExprKind::SetComp { elt, clauses }
        | ExprKind::GenExpr { elt, clauses } => {
            walk_expr(elt, alias, deps, locals);
            walk_clauses(clauses, alias, deps, locals);
        }
        ExprKind::DictComp { key, val, clauses } => {
            walk_expr(key, alias, deps, locals);
            walk_expr(val, alias, deps, locals);
            walk_clauses(clauses, alias, deps, locals);
        }
        ExprKind::Lambda { params, body } => {
            for param in params {
                walk_type(&mut param.ty, alias, deps);
                if let Some(d) = &mut param.default {
                    walk_expr(d, alias, deps, locals);
                }
            }
            walk_expr(body, alias, deps, locals);
        }
        ExprKind::CompareChain(parts) => {
            for (operand, _) in parts {
                walk_expr(operand, alias, deps, locals);
            }
        }
        ExprKind::PercentFormat { args, .. } => walk_expr(args, alias, deps, locals),
        ExprKind::Index { target, index } => {
            walk_expr(target, alias, deps, locals);
            walk_expr(index, alias, deps, locals);
        }
        ExprKind::Slice {
            target,
            start,
            stop,
            step,
        } => {
            walk_expr(target, alias, deps, locals);
            for part in [start, stop, step].into_iter().flatten() {
                walk_expr(part, alias, deps, locals);
            }
        }
        ExprKind::Field { target, .. } => {
            walk_access_target(target, alias, deps, locals);
        }
        ExprKind::MethodCall { target, args, .. } => {
            walk_access_target(target, alias, deps, locals);
            for arg in args {
                walk_expr(arg, alias, deps, locals);
            }
        }
        ExprKind::MethodCallKw {
            target,
            pos_args,
            kw_args,
            ..
        } => {
            walk_access_target(target, alias, deps, locals);
            for arg in pos_args {
                walk_expr(arg, alias, deps, locals);
            }
            for (_, arg, _) in kw_args {
                walk_expr(arg, alias, deps, locals);
            }
        }
        ExprKind::Call { name, args } => {
            if let Some(new) = alias.get(name) {
                *name = new.clone();
            }
            deps.insert(name.clone());
            for arg in args {
                walk_expr(arg, alias, deps, locals);
            }
        }
        ExprKind::CallKw {
            name,
            pos_args,
            kw_args,
        } => {
            if let Some(new) = alias.get(name) {
                *name = new.clone();
            }
            deps.insert(name.clone());
            for arg in pos_args {
                walk_expr(arg, alias, deps, locals);
            }
            for (_, arg, _) in kw_args {
                walk_expr(arg, alias, deps, locals);
            }
        }
        ExprKind::CallGeneric {
            name,
            type_args,
            pos_args,
            kw_args,
        } => {
            if let Some(new) = alias.get(name) {
                *name = new.clone();
            }
            deps.insert(name.clone());
            for ty in type_args {
                walk_type(ty, alias, deps);
            }
            for arg in pos_args {
                walk_expr(arg, alias, deps, locals);
            }
            for (_, arg, _) in kw_args {
                walk_expr(arg, alias, deps, locals);
            }
        }
        ExprKind::CallExpr { callee, args } => {
            walk_expr(callee, alias, deps, locals);
            for arg in args {
                walk_expr(arg, alias, deps, locals);
            }
        }
        ExprKind::IfExpr {
            then_expr,
            cond,
            else_expr,
        } => {
            walk_expr(then_expr, alias, deps, locals);
            walk_expr(cond, alias, deps, locals);
            walk_expr(else_expr, alias, deps, locals);
        }
        ExprKind::Binary { lhs, rhs, .. } => {
            walk_expr(lhs, alias, deps, locals);
            walk_expr(rhs, alias, deps, locals);
        }
        ExprKind::Unary { expr, .. } => walk_expr(expr, alias, deps, locals),
    }
}

fn walk_clauses(
    clauses: &mut [CompClause],
    alias: &Alias,
    deps: &mut BTreeSet<String>,
    locals: &BTreeSet<String>,
) {
    for clause in clauses {
        walk_expr(&mut clause.iter, alias, deps, locals);
        for cond in &mut clause.conds {
            walk_expr(cond, alias, deps, locals);
        }
    }
}

/// Rewrites aliased type references and records every named type a grafted definition uses, so
/// the layouts of field/parameter/return types are grafted along.
fn walk_type(ty: &mut Type, alias: &Alias, deps: &mut BTreeSet<String>) {
    match ty {
        Type::Struct(name) | Type::Enum(name) => {
            if let Some(new) = alias.get(name) {
                *name = new.clone();
            }
            deps.insert(name.clone());
        }
        Type::GenericInst { name, args } => {
            if let Some(new) = alias.get(name) {
                *name = new.clone();
            }
            deps.insert(name.clone());
            for arg in args {
                walk_type(arg, alias, deps);
            }
        }
        Type::Array(inner) | Type::Set(inner) | Type::Optional(inner) => {
            walk_type(inner, alias, deps)
        }
        Type::Dict(k, v) => {
            walk_type(k, alias, deps);
            walk_type(v, alias, deps);
        }
        Type::Tuple(parts) => {
            for part in parts {
                walk_type(part, alias, deps);
            }
        }
        _ => {}
    }
}

/// Every named type inside `ty` — the layout dependencies of an imported function's signature.
fn collect_type_names(ty: &Type, out: &mut BTreeSet<String>) {
    match ty {
        Type::Struct(name) | Type::Enum(name) => {
            out.insert(name.clone());
        }
        Type::GenericInst { name, args } => {
            out.insert(name.clone());
            for arg in args {
                collect_type_names(arg, out);
            }
        }
        Type::Array(inner) | Type::Set(inner) | Type::Optional(inner) => {
            collect_type_names(inner, out)
        }
        Type::Dict(k, v) => {
            collect_type_names(k, out);
            collect_type_names(v, out);
        }
        Type::Tuple(parts) => {
            for part in parts {
                collect_type_names(part, out);
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// Locals: the names a function body binds, so `Var` references can be told
// apart from module-constant references.
// ---------------------------------------------------------------------------

fn collect_locals(f: &Func) -> BTreeSet<String> {
    let mut locals: BTreeSet<String> = f.params.iter().map(|p| p.name.clone()).collect();
    collect_locals_stmts(&f.body, &mut locals);
    // `global NAME` reverses the binding: the name denotes the module constant again.
    for name in &f.globals {
        locals.remove(name);
    }
    locals
}

fn collect_locals_stmts(stmts: &[Stmt], locals: &mut BTreeSet<String>) {
    for stmt in stmts {
        match &stmt.kind {
            StmtKind::Let { name, .. } => {
                locals.insert(name.clone());
            }
            StmtKind::Assign { target, .. } => {
                if let AssignTarget::Var(name) = target {
                    locals.insert(name.clone());
                }
            }
            StmtKind::If {
                then_body,
                else_body,
                ..
            } => {
                collect_locals_stmts(then_body, locals);
                if let Some(body) = else_body {
                    collect_locals_stmts(body, locals);
                }
            }
            StmtKind::While {
                body, else_body, ..
            } => {
                collect_locals_stmts(body, locals);
                if let Some(body) = else_body {
                    collect_locals_stmts(body, locals);
                }
            }
            StmtKind::For {
                var,
                body,
                else_body,
                ..
            } => {
                locals.insert(var.clone());
                collect_locals_stmts(body, locals);
                if let Some(body) = else_body {
                    collect_locals_stmts(body, locals);
                }
            }
            StmtKind::ForEach {
                var,
                body,
                else_body,
                ..
            } => {
                locals.insert(var.clone());
                collect_locals_stmts(body, locals);
                if let Some(body) = else_body {
                    collect_locals_stmts(body, locals);
                }
            }
            StmtKind::ForEnumerate {
                idx_var,
                elem_var,
                body,
                ..
            } => {
                locals.insert(idx_var.clone());
                locals.insert(elem_var.clone());
                collect_locals_stmts(body, locals);
            }
            StmtKind::ForDictItems {
                key_var,
                val_var,
                body,
                ..
            } => {
                locals.insert(key_var.clone());
                locals.insert(val_var.clone());
                collect_locals_stmts(body, locals);
            }
            StmtKind::ForZip { vars, body, .. } | StmtKind::ForTupleUnpack { vars, body, .. } => {
                for var in vars {
                    locals.insert(var.clone());
                }
                collect_locals_stmts(body, locals);
            }
            StmtKind::TupleAssign { targets, .. } => {
                for target in targets {
                    locals.insert(target.clone());
                }
            }
            StmtKind::Match { cases, .. } => {
                for case in cases {
                    collect_pattern_binds(&case.pattern, locals);
                    collect_locals_stmts(&case.body, locals);
                }
            }
            StmtKind::Region { body } => collect_locals_stmts(body, locals),
            _ => {}
        }
        for expr in stmt_exprs(stmt) {
            collect_locals_expr(expr, locals);
        }
    }
}

/// Comprehension variables and lambda parameters also bind; they live inside expressions.
fn collect_locals_expr(expr: &Expr, locals: &mut BTreeSet<String>) {
    match &expr.kind {
        ExprKind::Lambda { params, body } => {
            for param in params {
                locals.insert(param.name.clone());
            }
            collect_locals_expr(body, locals);
        }
        ExprKind::ListComp { clauses, .. }
        | ExprKind::SetComp { clauses, .. }
        | ExprKind::GenExpr { clauses, .. }
        | ExprKind::DictComp { clauses, .. } => {
            for clause in clauses {
                for var in &clause.vars {
                    locals.insert(var.clone());
                }
            }
        }
        _ => {}
    }
    for child in child_exprs(expr) {
        collect_locals_expr(child, locals);
    }
}

/// The direct child expressions of `expr`, for the locals walk (the fused dependency walk does
/// its own precise recursion; this only needs to find binding forms).
fn child_exprs(expr: &Expr) -> Vec<&Expr> {
    match &expr.kind {
        ExprKind::FString(parts) => parts
            .iter()
            .filter_map(|p| match p {
                FStrPart::Lit(_) => None,
                FStrPart::Expr(e) => Some(e),
                FStrPart::Spec { expr, .. } => Some(expr),
            })
            .collect(),
        ExprKind::ArrayLit(items) | ExprKind::SetLit(items) | ExprKind::TupleLit(items) => {
            items.iter().collect()
        }
        ExprKind::ArrayRepeat { value, count } => vec![value, count],
        ExprKind::DictLit(pairs) => pairs.iter().flat_map(|(k, v)| [k, v]).collect(),
        ExprKind::ListComp { elt, clauses }
        | ExprKind::SetComp { elt, clauses }
        | ExprKind::GenExpr { elt, clauses } => {
            let mut out = vec![&**elt];
            for c in clauses {
                out.push(&c.iter);
                out.extend(c.conds.iter());
            }
            out
        }
        ExprKind::DictComp { key, val, clauses } => {
            let mut out = vec![&**key, &**val];
            for c in clauses {
                out.push(&c.iter);
                out.extend(c.conds.iter());
            }
            out
        }
        ExprKind::Lambda { body, .. } => vec![body],
        ExprKind::CompareChain(parts) => parts.iter().map(|(e, _)| &**e).collect(),
        ExprKind::PercentFormat { args, .. } => vec![args],
        ExprKind::Index { target, index } => vec![target, index],
        ExprKind::Slice {
            target,
            start,
            stop,
            step,
        } => {
            let mut out = vec![&**target];
            for part in [start, stop, step].into_iter().flatten() {
                out.push(&**part);
            }
            out
        }
        ExprKind::Field { target, .. } => vec![target],
        ExprKind::MethodCall { target, args, .. } => {
            let mut out = vec![&**target];
            out.extend(args.iter());
            out
        }
        ExprKind::MethodCallKw {
            target,
            pos_args,
            kw_args,
            ..
        } => {
            let mut out = vec![&**target];
            out.extend(pos_args.iter());
            out.extend(kw_args.iter().map(|(_, e, _)| e));
            out
        }
        ExprKind::Call { args, .. } => args.iter().collect(),
        ExprKind::CallKw {
            pos_args, kw_args, ..
        } => {
            let mut out: Vec<&Expr> = pos_args.iter().collect();
            out.extend(kw_args.iter().map(|(_, e, _)| e));
            out
        }
        ExprKind::CallGeneric {
            pos_args, kw_args, ..
        } => {
            let mut out: Vec<&Expr> = pos_args.iter().collect();
            out.extend(kw_args.iter().map(|(_, e, _)| e));
            out
        }
        ExprKind::CallExpr { callee, args } => {
            let mut out = vec![&**callee];
            out.extend(args.iter());
            out
        }
        ExprKind::IfExpr {
            then_expr,
            cond,
            else_expr,
        } => vec![then_expr, cond, else_expr],
        ExprKind::Binary { lhs, rhs, .. } => vec![lhs, rhs],
        ExprKind::Unary { expr, .. } => vec![expr],
        _ => Vec::new(),
    }
}

fn stmt_exprs(stmt: &Stmt) -> Vec<&Expr> {
    match &stmt.kind {
        StmtKind::Let { value, .. } => vec![value],
        StmtKind::Assign { target, value, .. } => {
            let mut out = vec![value];
            match target {
                AssignTarget::Index { target, index } => {
                    out.push(target);
                    out.push(index);
                }
                AssignTarget::Field { target, .. } => out.push(target),
                AssignTarget::Slice {
                    target,
                    start,
                    stop,
                    step,
                } => {
                    out.push(target);
                    for part in [start, stop, step].into_iter().flatten() {
                        out.push(&**part);
                    }
                }
                AssignTarget::Var(_) => {}
            }
            out
        }
        StmtKind::Return(value) => value.iter().collect(),
        StmtKind::Expr(e) => vec![e],
        StmtKind::If {
            cond,
            then_body,
            else_body,
        } => {
            let mut out = vec![cond];
            for s in then_body.iter().chain(else_body.iter().flatten()) {
                out.extend(stmt_exprs(s));
            }
            out
        }
        StmtKind::While {
            cond,
            body,
            else_body,
        } => {
            let mut out = vec![cond];
            for s in body.iter().chain(else_body.iter().flatten()) {
                out.extend(stmt_exprs(s));
            }
            out
        }
        StmtKind::For {
            start,
            end,
            step,
            body,
            else_body,
            ..
        } => {
            let mut out = vec![start, end];
            if let Some(step) = step {
                out.push(step);
            }
            for s in body.iter().chain(else_body.iter().flatten()) {
                out.extend(stmt_exprs(s));
            }
            out
        }
        StmtKind::ForEach {
            iter,
            body,
            else_body,
            ..
        } => {
            let mut out = vec![iter];
            for s in body.iter().chain(else_body.iter().flatten()) {
                out.extend(stmt_exprs(s));
            }
            out
        }
        StmtKind::ForEnumerate {
            iter, start, body, ..
        } => {
            let mut out = vec![iter];
            if let Some(start) = start {
                out.push(start);
            }
            for s in body {
                out.extend(stmt_exprs(s));
            }
            out
        }
        StmtKind::ForDictItems { dict, body, .. } => {
            let mut out = vec![dict];
            for s in body {
                out.extend(stmt_exprs(s));
            }
            out
        }
        StmtKind::ForZip { iters, body, .. } => {
            let mut out: Vec<&Expr> = iters.iter().collect();
            for s in body {
                out.extend(stmt_exprs(s));
            }
            out
        }
        StmtKind::ForTupleUnpack { iter, body, .. } => {
            let mut out = vec![iter];
            for s in body {
                out.extend(stmt_exprs(s));
            }
            out
        }
        StmtKind::TupleAssign { value, .. } => vec![value],
        StmtKind::Match { subject, cases } => {
            let mut out = vec![subject];
            for case in cases {
                if let Some(guard) = &case.guard {
                    out.push(guard);
                }
                for s in &case.body {
                    out.extend(stmt_exprs(s));
                }
            }
            out
        }
        StmtKind::Region { body } => body.iter().flat_map(stmt_exprs).collect(),
        StmtKind::Assert { cond, msg } => {
            let mut out = vec![cond];
            out.extend(msg.iter());
            out
        }
        StmtKind::DelIndex { target, index } => vec![target, index],
        _ => Vec::new(),
    }
}

fn collect_pattern_binds(pattern: &Pattern, locals: &mut BTreeSet<String>) {
    match pattern {
        Pattern::Bind(name, _) => {
            locals.insert(name.clone());
        }
        Pattern::Tuple(parts, _) | Pattern::Or(parts, _) => {
            for part in parts {
                collect_pattern_binds(part, locals);
            }
        }
        Pattern::EnumVariant { args, .. } => {
            for arg in args {
                collect_pattern_binds(arg, locals);
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// Layout equality for the signature-type conflict check. `Type` carries no
// `PartialEq` (float-typed AST siblings make derive awkward), so compare the
// Debug spellings — they are total and deterministic.
// ---------------------------------------------------------------------------

fn type_eq(a: &Type, b: &Type) -> bool {
    format!("{a:?}") == format!("{b:?}")
}

fn params_layout_eq(a: &[Param], b: &[Param]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b.iter())
            .all(|(x, y)| x.name == y.name && type_eq(&x.ty, &y.ty))
}

/// Same fields in the same order with the same types: the same `%ArchxStruct_*` layout.
fn struct_layout_eq(a: &StructDef, b: &StructDef) -> bool {
    a.type_params == b.type_params && params_layout_eq(&a.fields, &b.fields)
}

fn enum_layout_eq(a: &EnumDef, b: &EnumDef) -> bool {
    a.variants.len() == b.variants.len()
        && a.variants
            .iter()
            .zip(b.variants.iter())
            .all(|(x, y)| {
                x.name == y.name
                    && x.fields.len() == y.fields.len()
                    && x.fields.iter().zip(y.fields.iter()).all(|(t, u)| type_eq(t, u))
            })
}
