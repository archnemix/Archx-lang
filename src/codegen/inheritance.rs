//! AX-052: class inheritance, trait/protocol interfaces, vtables and static devirtualization.
//!
//! Layout model (chosen after comparing value-prefix structs, boxed tagged unions, and
//! reference-counted objects with explicit vtables):
//!
//! * A declaration with no base list keeps the existing value layout `%ArchxStruct_X = { fields }`
//!   verbatim, so the native `struct` path and all benchmarks are unchanged. Compat modules
//!   box every `class` keyword declaration (Pythonic shared-reference object semantics); native
//!   declarations box only when they inherit or implement a trait.
//! * A class that inherits, implements a trait, or is itself a base of such a class becomes a
//!   reference-counted heap object:
//!   - `%ArchxStruct_X = type { ptr }` is the language-level handle (a thin wrapper around the
//!     object pointer, so the existing `ir_type(Type::Struct)` machinery works untouched);
//!   - `%ArchxObj_X = type { ptr, i64, <base fields...>, <own fields...> }` is the heap layout:
//!     slot 0 is the vtable pointer, slot 1 is the reference count, and fields follow in
//!     base-first order so a base-class field index is identical in every derived object;
//!   - every vtable is `[dtor, type_descriptor, method slots...]` where method slots are shared
//!     globally by method name. Calls on a leaf class or a method no subclass overrides are
//!     statically devirtualized to a direct `fastcc` call; otherwise the vtable slot is loaded
//!     and called indirectly.
//! * Traits are pure interfaces (method signatures only). Their handles use the same `{ ptr }`
//!   representation and dispatch through the same method slots after validating that every
//!   implementing class provides a signature-compatible implementation.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;

use crate::ast::*;
use crate::diag::{Diagnostic, Result, Span};

use super::*;

#[derive(Clone, Default)]
pub(super) struct Hierarchy {
    /// Immediate class base (non-trait base) for every declared struct.
    pub(super) base_of: HashMap<String, Option<String>>,
    /// Traits listed directly on a struct.
    pub(super) direct_traits: HashMap<String, Vec<String>>,
    /// Every trait a struct implements, including traits inherited from its class base and
    /// supertraits. Trait names also store their flattened supertrait list.
    pub(super) effective_traits: HashMap<String, Vec<String>>,
    /// Flattened required methods per trait (own + supertraits).
    pub(super) trait_methods: HashMap<String, Vec<TraitMethod>>,
    pub(super) trait_names: HashSet<String>,
    /// Types (classes and traits) using the boxed-handle representation.
    pub(super) boxed: HashSet<String>,
    /// Virtual method names in canonical slot order; slot index = 2 + position.
    pub(super) virtual_methods: Vec<String>,
    pub(super) virtual_slots: HashMap<String, usize>,
    pub(super) trait_bits: HashMap<String, u32>,
    /// `(receiver_type, method)` -> owner class whose implementation wins statically (leaf class
    /// or a method no descendant overrides / a trait with one implementation).
    pub(super) direct_methods: HashMap<(String, String), String>,
}

impl Hierarchy {
    pub(super) fn is_boxed(&self, name: &str) -> bool {
        self.boxed.contains(name)
    }

    pub(super) fn is_trait(&self, name: &str) -> bool {
        self.trait_names.contains(name)
    }

    pub(super) fn base_class(&self, name: &str) -> Option<&str> {
        self.base_of.get(name).and_then(|b| b.as_deref())
    }

    /// True when `actual` is `expected` or derives from / implements it.
    pub(super) fn is_subtype(&self, actual: &str, expected: &str) -> bool {
        if actual == expected {
            return true;
        }
        if self.trait_names.contains(expected) {
            if let Some(ts) = self.effective_traits.get(actual) {
                if ts.iter().any(|t| t == expected) {
                    return true;
                }
            }
            return false;
        }
        let mut cur = Some(actual);
        while let Some(name) = cur {
            if name == expected {
                return true;
            }
            cur = self.base_of.get(name).and_then(|b| b.as_deref());
        }
        false
    }

    /// Resolves the implementation owner for `method` on `class` walking the class chain.
    pub(super) fn method_owner(
        &self,
        class: &str,
        method: &str,
        program_structs: &[StructDef],
    ) -> Option<String> {
        let mut cur = Some(class.to_string());
        while let Some(name) = cur {
            if let Some(s) = program_structs.iter().find(|s| s.name == name) {
                if s.methods.iter().any(|m| m.name == method) {
                    return Some(name);
                }
            }
            cur = self.base_of.get(&name).and_then(|b| b.clone());
        }
        None
    }
}

fn sig_matches(base_params: &[Param], base_ret: &Option<Type>, m: &Func) -> bool {
    if m.params.len() != base_params.len() + 1 {
        return false;
    }
    for (i, p) in base_params.iter().enumerate() {
        if m.params[i + 1].ty != p.ty {
            return false;
        }
    }
    let norm = |r: &Option<Type>| match r {
        Some(Type::Void) | None => None,
        Some(t) => Some(t.clone()),
    };
    norm(&m.ret) == norm(base_ret)
}

fn method_sig_matches_trait(t: &TraitMethod, m: &Func) -> bool {
    if m.params.len() != t.params.len() + 1 {
        return false;
    }
    for (i, p) in t.params.iter().enumerate() {
        if m.params[i + 1].ty != p.ty {
            return false;
        }
    }
    let norm = |r: &Option<Type>| match r {
        Some(Type::Void) | None => None,
        Some(t) => Some(t.clone()),
    };
    norm(&m.ret) == norm(&t.ret)
}

fn primitive_reserved(name: &str) -> bool {
    matches!(
        name,
        "int" | "float" | "bool" | "str" | "string" | "void" | "None" | "list" | "dict"
            | "set" | "tuple" | "any" | "Any" | "ptr" | "cstr" | "Result" | "Fn" | "Callable"
            | "print" | "input" | "len" | "push" | "pop"
    )
}

/// Validates and resolves the hierarchy from the module's declarations. Returns the metadata plus
/// the effective (base-first) field list for every struct and trait.
pub(super) fn resolve_hierarchy(
    structs: &[StructDef],
    traits: &[TraitDef],
    enum_names: &HashSet<String>,
    compat_module: bool,
) -> Result<(Hierarchy, HashMap<String, Vec<Param>>)> {
    let mut h = Hierarchy::default();
    let mut trait_defs: HashMap<String, &TraitDef> = HashMap::new();
    for t in traits {
        if primitive_reserved(&t.name) {
            return Err(Diagnostic::new(
                format!("`{}` is a reserved name and cannot be a trait", t.name),
                t.span,
            ));
        }
        if trait_defs.contains_key(&t.name)
            || structs.iter().any(|s| s.name == t.name)
            || enum_names.contains(&t.name)
        {
            return Err(Diagnostic::new(
                format!("type `{}` is defined more than once", t.name),
                t.span,
            ));
        }
        trait_defs.insert(t.name.clone(), t);
        h.trait_names.insert(t.name.clone());
        h.boxed.insert(t.name.clone());
    }

    // Flatten trait methods and supertraits.
    fn flatten_trait(
        name: &str,
        defs: &HashMap<String, &TraitDef>,
        visiting: &mut HashSet<String>,
        done: &mut HashMap<String, Vec<TraitMethod>>,
        parents: &mut HashMap<String, Vec<String>>,
    ) -> Result<Vec<TraitMethod>> {
        if let Some(methods) = done.get(name) {
            return Ok(methods.clone());
        }
        if !visiting.insert(name.to_string()) {
            return Err(Diagnostic::new(
                format!("trait `{name}` has a cyclic inheritance relation"),
                defs[name].span,
            ));
        }
        let def = defs[name];
        let mut all: Vec<TraitMethod> = Vec::new();
        let mut ancestors: Vec<String> = Vec::new();
        for b in &def.bases {
            if !defs.contains_key(b.as_str()) {
                return Err(Diagnostic::new(
                    format!("trait `{name}` extends unknown trait `{b}`"),
                    def.span,
                ));
            }
            let inherited = flatten_trait(b, defs, visiting, done, parents)?;
            for m in inherited {
                if let Some(existing) = all.iter().find(|x| x.name == m.name) {
                    if existing.params.len() != m.params.len()
                        || existing
                            .params
                            .iter()
                            .zip(m.params.iter())
                            .any(|(a, b)| a.ty != b.ty)
                        || existing.ret != m.ret
                    {
                        return Err(Diagnostic::new(
                            format!(
                                "trait `{name}` inherits conflicting signatures for method `{}`",
                                m.name
                            ),
                            def.span,
                        ));
                    }
                    continue;
                }
                all.push(m);
            }
            if !ancestors.contains(b) {
                ancestors.push(b.clone());
            }
            if let Some(ps) = parents.get(b) {
                for p in ps {
                    if !ancestors.contains(p) {
                        ancestors.push(p.clone());
                    }
                }
            }
        }
        for m in &def.methods {
            if let Some(existing) = all.iter().find(|x| x.name == m.name) {
                if existing.params.len() != m.params.len()
                    || existing
                        .params
                        .iter()
                        .zip(m.params.iter())
                        .any(|(a, b)| a.ty != b.ty)
                    || existing.ret != m.ret
                {
                    return Err(Diagnostic::new(
                        format!(
                            "trait `{name}` redeclares method `{}` with an incompatible signature",
                            m.name
                        ),
                        m.span,
                    ));
                }
                continue;
            }
            all.push(m.clone());
        }
        visiting.remove(name);
        done.insert(name.to_string(), all.clone());
        parents.insert(name.to_string(), ancestors);
        Ok(all)
    }

    let mut flat_traits: HashMap<String, Vec<TraitMethod>> = HashMap::new();
    let mut trait_parents: HashMap<String, Vec<String>> = HashMap::new();
    for t in traits {
        let mut visiting = HashSet::new();
        flatten_trait(
            &t.name,
            &trait_defs,
            &mut visiting,
            &mut flat_traits,
            &mut trait_parents,
        )?;
    }
    h.trait_methods = flat_traits;
    for (t, parents) in &trait_parents {
        h.effective_traits.insert(t.clone(), parents.clone());
    }

    // Resolve base lists.
    let struct_names: HashSet<String> = structs.iter().map(|s| s.name.clone()).collect();
    for s in structs {
        let mut class_base: Option<String> = None;
        let mut direct_traits = Vec::new();
        for b in &s.bases {
            if h.trait_names.contains(b) {
                direct_traits.push(b.clone());
            } else if struct_names.contains(b) {
                if let Some(prev) = &class_base {
                    return Err(Diagnostic::new(
                        format!(
                            "multiple class inheritance (`{}` inherits `{prev}` and `{b}`) is not supported; use a single base class plus traits",
                            s.name
                        ),
                        s.span,
                    ));
                }
                if *b == s.name {
                    return Err(Diagnostic::new(
                        format!("class `{}` cannot inherit from itself", s.name),
                        s.span,
                    ));
                }
                class_base = Some(b.clone());
            } else {
                return Err(Diagnostic::new(
                    format!("`{}` has unknown base `{b}` (no such class or trait)", s.name),
                    s.span,
                ));
            }
        }
        h.base_of.insert(s.name.clone(), class_base);
        h.direct_traits.insert(s.name.clone(), direct_traits);
    }

    // Class-base cycles.
    for s in structs {
        let mut seen = HashSet::new();
        let mut cur = Some(s.name.clone());
        while let Some(name) = cur {
            if !seen.insert(name.clone()) {
                return Err(Diagnostic::new(
                    format!("class inheritance cycle involving `{name}`"),
                    s.span,
                ));
            }
            cur = h.base_of.get(&name).and_then(|b| b.clone());
        }
    }

    // Effective traits (own direct traits + supertraits + base's traits) and effective fields.
    let mut effective_fields: HashMap<String, Vec<Param>> = HashMap::new();
    fn resolve_struct_meta(
        name: &str,
        structs: &[StructDef],
        h: &Hierarchy,
        fields_out: &mut HashMap<String, Vec<Param>>,
        traits_out: &mut HashMap<String, Vec<String>>,
        visiting: &mut HashSet<String>,
    ) -> Result<()> {
        if fields_out.contains_key(name) && traits_out.contains_key(name) {
            return Ok(());
        }
        if !visiting.insert(name.to_string()) {
            return Err(Diagnostic::new(
                format!("class inheritance cycle involving `{name}`"),
                structs
                    .iter()
                    .find(|s| s.name == name)
                    .map(|s| s.span)
                    .unwrap_or(Span::new(1, 1)),
            ));
        }
        let def = structs.iter().find(|s| s.name == name).unwrap();
        let mut fields = Vec::new();
        let mut traits_list = Vec::new();
        if let Some(Some(base)) = h.base_of.get(name) {
            resolve_struct_meta(base, structs, h, fields_out, traits_out, visiting)?;
            fields = fields_out[base].clone();
            traits_list = traits_out[base].clone();
        }
        for t in h.direct_traits.get(name).map(|v| v.as_slice()).unwrap_or(&[]) {
            if !traits_list.contains(t) {
                traits_list.push(t.clone());
            }
            for p in h.effective_traits.get(t).map(|v| v.as_slice()).unwrap_or(&[]) {
                if !traits_list.contains(p) {
                    traits_list.push(p.clone());
                }
            }
        }
        for f in &def.fields {
            if fields.iter().any(|x| x.name == f.name) {
                return Err(Diagnostic::new(
                    format!("field `{}` of `{name}` conflicts with an inherited field", f.name),
                    def.span,
                ));
            }
            fields.push(f.clone());
        }
        visiting.remove(name);
        fields_out.insert(name.to_string(), fields);
        traits_out.insert(name.to_string(), traits_list);
        Ok(())
    }
    let mut eff_traits: HashMap<String, Vec<String>> = h.effective_traits.clone();
    for s in structs {
        let mut visiting = HashSet::new();
        resolve_struct_meta(
            &s.name,
            structs,
            &h,
            &mut effective_fields,
            &mut eff_traits,
            &mut visiting,
        )?;
    }
    h.effective_traits = eff_traits;

    // Validate overrides, trait implementations, and compute the boxed set.
    fn find_method<'a>(
        structs: &'a [StructDef],
        h: &Hierarchy,
        class: &str,
        method: &str,
    ) -> Option<(&'a StructDef, &'a Func)> {
        let mut cur = Some(class.to_string());
        while let Some(name) = cur {
            let s = structs.iter().find(|s| s.name == name)?;
            if let Some(m) = s.methods.iter().find(|m| m.name == method) {
                return Some((s, m));
            }
            cur = h.base_of.get(&name).and_then(|b| b.clone());
        }
        None
    }
    for s in structs {
        let mut cur = h.base_of.get(&s.name).and_then(|b| b.clone());
        while let Some(base) = cur {
            let base_def = structs.iter().find(|x| x.name == base).unwrap();
            for m in &s.methods {
                if m.name == "__init__" {
                    continue;
                }
                if let Some(bm) = base_def.methods.iter().find(|bm| bm.name == m.name) {
                    if !sig_matches(&bm.params[1..], &bm.ret, m) {
                        return Err(Diagnostic::new(
                            format!(
                                "method `{}.{}` does not match the signature of inherited `{}.{}`",
                                s.name, m.name, base, bm.name
                            ),
                            m.span,
                        ));
                    }
                }
            }
            cur = h.base_of.get(&base).and_then(|b| b.clone());
        }
        if let Some(ts) = h.effective_traits.get(&s.name) {
            for t in ts {
                let required = h.trait_methods.get(t).cloned().unwrap_or_default();
                for tm in required {
                    let Some((_owner, m)) = find_method(structs, &h, &s.name, &tm.name) else {
                        return Err(Diagnostic::new(
                            format!(
                                "`{}` implements trait `{t}` but has no method `{}`",
                                s.name, tm.name
                            ),
                            s.span,
                        ));
                    };
                    if !method_sig_matches_trait(&tm, m) {
                        return Err(Diagnostic::new(
                            format!(
                                "method `{}.{}` does not match trait `{t}`'s signature for `{}`",
                                s.name, tm.name, tm.name
                            ),
                            m.span,
                        ));
                    }
                }
            }
        }
    }

    // Boxed set: declarations with bases plus every ancestor base class (a base class must use
    // the same reference representation so a base reference can hold a derived object). In a
    // compat module, every `class` keyword declaration is a Pythonic reference object; native
    // `struct`/base-less `class` declarations keep the fixed value layout.
    for s in structs {
        let has_base = h.base_of.get(&s.name).and_then(|b| b.as_ref()).is_some();
        let has_traits = !h.direct_traits.get(&s.name).map(|v| v.is_empty()).unwrap_or(true);
        if has_base || has_traits || (compat_module && s.is_class) {
            h.boxed.insert(s.name.clone());
            let mut cur = h.base_of.get(&s.name).and_then(|b| b.clone());
            while let Some(base) = cur {
                h.boxed.insert(base.clone());
                cur = h.base_of.get(&base).and_then(|b| b.clone());
            }
        }
    }

    // Virtual method table slots: all non-constructor methods on boxed classes and traits.
    let mut methods_set: BTreeSet<String> = BTreeSet::new();
    for s in structs {
        if h.boxed.contains(&s.name) {
            for m in &s.methods {
                if m.name != "__init__" {
                    methods_set.insert(m.name.clone());
                }
            }
        }
    }
    for methods in h.trait_methods.values() {
        for m in methods {
            methods_set.insert(m.name.clone());
        }
    }
    h.virtual_methods = methods_set.into_iter().collect();
    for (i, name) in h.virtual_methods.iter().enumerate() {
        h.virtual_slots.insert(name.clone(), i + 2);
    }

    // Static-devirtualization table: dispatch is provably direct when every concrete class that
    // can inhabit a receiver of static type R resolves the method to the same single owner.
    let boxed_concrete: Vec<String> = structs
        .iter()
        .filter(|s| h.boxed.contains(&s.name))
        .map(|s| s.name.clone())
        .collect();
    let mut receivers: Vec<String> = boxed_concrete.clone();
    receivers.extend(h.trait_names.iter().cloned());
    receivers.sort();
    receivers.dedup();
    for recv in &receivers {
        for mname in &h.virtual_methods {
            let mut owners = BTreeSet::new();
            let mut all_have = true;
            for holder in &boxed_concrete {
                if !h.is_subtype(holder, recv) {
                    continue;
                }
                match h.method_owner(holder, mname, structs) {
                    Some(owner) => {
                        owners.insert(owner);
                    }
                    None => {
                        all_have = false;
                        break;
                    }
                }
            }
            if all_have && owners.len() == 1 {
                h.direct_methods.insert(
                    (recv.clone(), mname.clone()),
                    owners.into_iter().next().unwrap(),
                );
            }
        }
    }

    // Trait bit positions for descriptor masks.
    let mut trait_names: Vec<String> = h.trait_names.iter().cloned().collect();
    trait_names.sort();
    if trait_names.len() > 64 {
        return Err(Diagnostic::new(
            "more than 64 traits in one module cannot be encoded in a type descriptor mask",
            Span::new(1, 1),
        ));
    }
    for (i, name) in trait_names.into_iter().enumerate() {
        h.trait_bits.insert(name, i as u32);
    }

    for t in traits {
        effective_fields.entry(t.name.clone()).or_default();
    }

    Ok((h, effective_fields))
}

impl Codegen {
    /// Emits `%ArchxObj_X` / descriptor / vtable constants and per-class destructors.
    pub(super) fn emit_class_hierarchy_ir(
        &mut self,
        program: &Program,
        out: &mut String,
    ) -> Result<()> {
        if self.hierarchy.boxed.is_empty() {
            return Ok(());
        }
        self.used_malloc = true;
        self.used_free = true;
        let mut class_names: Vec<String> = program
            .structs
            .iter()
            .filter(|s| self.hierarchy.boxed.contains(&s.name))
            .map(|s| s.name.clone())
            .collect();
        class_names.sort();

        for name in &class_names {
            let desc = format!("@archx_desc_{name}");
            let vtable = format!("@archx_vtable_{name}");
            let dtor = format!("@archx_dtor_{name}");
            let parent = match self.hierarchy.base_class(name) {
                Some(b) => format!("ptr @archx_desc_{b}"),
                None => "ptr null".to_string(),
            };
            let name_sym = self.strings.intern(name);
            let name_len = name.len();
            let tid = any_user_type_id(false, name);
            let mut mask: u64 = 0;
            if let Some(ts) = self.hierarchy.effective_traits.get(name) {
                for t in ts {
                    if let Some(bit) = self.hierarchy.trait_bits.get(t) {
                        mask |= 1u64 << bit;
                    }
                }
            }
            let _ = writeln!(
                out,
                "{desc} = private constant {{ ptr, ptr, i64, i64, i64 }} {{ {parent}, ptr {name_sym}, i64 {name_len}, i64 {tid}, i64 {mask} }}"
            );
            let mut entries: Vec<String> =
                vec![format!("ptr {dtor}"), format!("ptr {desc}")];
            for mname in &self.hierarchy.virtual_methods {
                if let Some(owner) =
                    self.hierarchy.method_owner(name, mname, &program.structs)
                {
                    let sym = mangle_method(&self.module, &owner, mname);
                    entries.push(format!("ptr {sym}"));
                } else {
                    entries.push("ptr null".to_string());
                }
            }
            let _ = writeln!(
                out,
                "{vtable} = private constant [{} x ptr] [{}]",
                entries.len(),
                entries.join(", ")
            );
        }

        let mut dtor_ir = String::new();
        for name in &class_names {
            self.emit_class_destructor(name, &mut dtor_ir)?;
        }
        out.push_str(&dtor_ir);
        Ok(())
    }

    fn emit_class_destructor(&mut self, name: &str, out: &mut String) -> Result<()> {
        let fields = self.structs.get(name).cloned().unwrap_or_default();
        let saved_tmp = self.next_tmp;
        let saved_lbl = self.next_label;
        let saved_term = self.terminated;
        let saved_ret = self.current_ret.clone();
        self.next_tmp = 0;
        self.next_label = 0;
        self.terminated = false;
        self.current_ret = None;
        let mut h = String::new();
        let _ = writeln!(
            h,
            "define private fastcc void @archx_dtor_{name}(ptr %obj) nounwind {{"
        );
        let _ = writeln!(h, "entry:");
        for (i, f) in fields.iter().enumerate() {
            if self.type_needs_drop(&f.ty) {
                let fptr = self.next_tmp();
                let _ = writeln!(
                    h,
                    "  {fptr} = getelementptr inbounds %ArchxObj_{name}, ptr %obj, i32 0, i32 {}",
                    i + 2
                );
                let fv = self.next_tmp();
                let _ = writeln!(
                    h,
                    "  {fv} = load {}, ptr {fptr}, align {}",
                    ir_type(&f.ty),
                    ir_align(&f.ty)
                );
                self.emit_drop_value(&f.ty, &fv, &mut h);
            }
        }
        self.used_free = true;
        let _ = writeln!(h, "  call void @free(ptr %obj)");
        let _ = writeln!(h, "  ret void");
        let _ = writeln!(h, "}}\n");
        out.push_str(&h);
        self.next_tmp = saved_tmp;
        self.next_label = saved_lbl;
        self.terminated = saved_term;
        self.current_ret = saved_ret;
        Ok(())
    }

    /// Reads the dynamic type descriptor pointer (as i64) from a boxed handle's object header.
    pub(super) fn emit_handle_desc_i64(
        &mut self,
        sname: &str,
        handle: &str,
        out: &mut String,
    ) -> String {
        let obj = self.emit_handle_to_obj(sname, handle, out);
        self.emit_obj_desc_i64(&obj, out)
    }

    /// Reads the dynamic type descriptor (as i64) from an object pointer.
    pub(super) fn emit_obj_desc_i64(&mut self, obj: &str, out: &mut String) -> String {
        let vtp = self.next_tmp();
        let _ = writeln!(out, "  {vtp} = load ptr, ptr {obj}, align 8");
        let dp = self.next_tmp();
        let _ = writeln!(out, "  {dp} = getelementptr inbounds ptr, ptr {vtp}, i64 1");
        let descp = self.next_tmp();
        let _ = writeln!(out, "  {descp} = load ptr, ptr {dp}, align 8");
        let desci = self.next_tmp();
        let _ = writeln!(out, "  {desci} = ptrtoint ptr {descp} to i64");
        desci
    }

    /// Builds an i1 SSA value: does `desc_i64` name a concrete boxed class that is `target`
    /// (or a subclass / trait implementer of `target`)? Compares against the module's finite set
    /// of concrete class descriptors so no runtime loop/table is needed.
    pub(super) fn emit_desc_is_subtype(
        &mut self,
        desc_i64: &str,
        target: &str,
        out: &mut String,
    ) -> String {
        let mut candidates: Vec<String> = self
            .structs
            .keys()
            .filter(|n| {
                self.hierarchy.is_boxed(n)
                    && !self.hierarchy.is_trait(n)
                    && self.hierarchy.is_subtype(n, target)
            })
            .cloned()
            .collect();
        candidates.sort();
        if candidates.is_empty() {
            return "false".to_string();
        }
        let mut acc: Option<String> = None;
        for c in candidates {
            let di = self.next_tmp();
            let _ = writeln!(out, "  {di} = ptrtoint ptr @archx_desc_{c} to i64");
            let cmp = self.next_tmp();
            let _ = writeln!(out, "  {cmp} = icmp eq i64 {desc_i64}, {di}");
            acc = Some(match acc {
                None => cmp,
                Some(prev) => {
                    let or = self.next_tmp();
                    let _ = writeln!(out, "  {or} = or i1 {prev}, {cmp}");
                    or
                }
            });
        }
        acc.unwrap()
    }

    /// Builds a `%ArchxStr` from the name stored in a boxed type descriptor `{desc}` (i64).
    pub(super) fn emit_type_name_from_desc(&mut self, desc_i64: &str, out: &mut String) -> String {
        self.used_str_from_slice = true;
        let desci = self.next_tmp();
        let _ = writeln!(out, "  {desci} = inttoptr i64 {desc_i64} to ptr");
        let namep_slot = self.next_tmp();
        let _ = writeln!(
            out,
            "  {namep_slot} = getelementptr inbounds {{ ptr, ptr, i64, i64, i64 }}, ptr {desci}, i32 0, i32 1"
        );
        let namep = self.next_tmp();
        let _ = writeln!(out, "  {namep} = load ptr, ptr {namep_slot}, align 8");
        let namel_slot = self.next_tmp();
        let _ = writeln!(
            out,
            "  {namel_slot} = getelementptr inbounds {{ ptr, ptr, i64, i64, i64 }}, ptr {desci}, i32 0, i32 2"
        );
        let namel = self.next_tmp();
        let _ = writeln!(out, "  {namel} = load i64, ptr {namel_slot}, align 8");
        let res = self.next_tmp();
        let _ = writeln!(
            out,
            "  {res} = call fastcc %ArchxStr @archx_str_from_slice(ptr {namep}, i64 {namel}, ptr null)"
        );
        res
    }

    /// AX-052: resolves a field pointer on a dynamic `any` value holding a boxed object
    /// (tag 12). The dynamic descriptor selects the concrete class layout; all classes with the
    /// field must agree on its type so the static result type is well-defined.
    pub(super) fn emit_any_field_ptr(
        &mut self,
        any_val: &str,
        field: &str,
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        self.mark_runtime_type(&Type::Any);
        self.used_any_rt = true;
        let mut cands: Vec<(String, usize, Type)> = Vec::new();
        let mut names: Vec<String> = self
            .structs
            .keys()
            .filter(|n| self.hierarchy.is_boxed(n) && !self.hierarchy.is_trait(n))
            .cloned()
            .collect();
        names.sort();
        for cname in names {
            if let Some(fields) = self.structs.get(&cname) {
                if let Some((idx, f)) = fields
                    .iter()
                    .enumerate()
                    .find(|(_, f)| f.name == field)
                {
                    cands.push((cname, idx, f.ty.clone()));
                }
            }
        }
        if cands.is_empty() {
            return Err(Diagnostic::new(
                format!("cannot access field `{field}` on `any` (no boxed class has that field)"),
                span,
            ));
        }
        let fty = cands[0].2.clone();
        if cands.iter().any(|(_, _, t)| *t != fty) {
            return Err(Diagnostic::new(
                format!("field `{field}` has incompatible types across dynamic classes"),
                span,
            ));
        }
        let tag = self.next_tmp();
        let _ = writeln!(out, "  {tag} = extractvalue %ArchxAny {any_val}, 0");
        let w1 = self.next_tmp();
        let _ = writeln!(out, "  {w1} = extractvalue %ArchxAny {any_val}, 1");
        let w2 = self.next_tmp();
        let _ = writeln!(out, "  {w2} = extractvalue %ArchxAny {any_val}, 2");
        let ok0 = self.next_tmp();
        let _ = writeln!(out, "  {ok0} = icmp eq i64 {tag}, 12");
        let mut ok = ok0;
        for (cname, _, _) in &cands {
            let di = self.next_tmp();
            let _ = writeln!(out, "  {di} = ptrtoint ptr @archx_desc_{cname} to i64");
            let cmp = self.next_tmp();
            let _ = writeln!(out, "  {cmp} = icmp eq i64 {w2}, {di}");
            let or = self.next_tmp();
            let _ = writeln!(out, "  {or} = or i1 {ok}, {cmp}");
            ok = or;
        }
        self.emit_type_guard(
            &ok,
            &format!("dynamic `any` value has no field `{field}`"),
            span,
            out,
        );
        let raw = self.next_tmp();
        let _ = writeln!(out, "  {raw} = and i64 {w1}, -4");
        let cell = self.next_tmp();
        let _ = writeln!(out, "  {cell} = inttoptr i64 {raw} to ptr");
        let obj = self.next_tmp();
        let _ = writeln!(out, "  {obj} = load ptr, ptr {cell}, align 8");
        let slot = self.next_slot("any.field.ptr");
        let _ = writeln!(self.allocas, "  {slot} = alloca ptr, align 8");
        let done = self.fresh_label("any.field.done");
        for (i, (cname, idx, _)) in cands.iter().enumerate() {
            let fp = self.next_tmp();
            let _ = writeln!(
                out,
                "  {fp} = getelementptr inbounds %ArchxObj_{cname}, ptr {obj}, i32 0, i32 {}",
                idx + 2
            );
            if i + 1 < cands.len() {
                let di = self.next_tmp();
                let _ = writeln!(out, "  {di} = ptrtoint ptr @archx_desc_{cname} to i64");
                let cond = self.next_tmp();
                let _ = writeln!(out, "  {cond} = icmp eq i64 {w2}, {di}");
                let hit = self.fresh_label("any.field.hit");
                let next = self.fresh_label("any.field.next");
                self.emit_cond_br(&cond, &hit, &next, out);
                self.start_block(&hit, out);
                let _ = writeln!(out, "  store ptr {fp}, ptr {slot}, align 8");
                self.emit_br(&done, out);
                self.start_block(&next, out);
            } else {
                let _ = writeln!(out, "  store ptr {fp}, ptr {slot}, align 8");
                self.emit_br(&done, out);
            }
        }
        self.start_block(&done, out);
        let res = self.next_tmp();
        let _ = writeln!(out, "  {res} = load ptr, ptr {slot}, align 8");
        Ok((fty, res))
    }

    /// Re-wraps a boxed handle of dynamic/static type `actual` as a handle of its base class or
    /// implemented trait `expected`. Both wrappers are `{ ptr }` around the same object pointer;
    /// no reference count changes because the handle ownership moves.
    pub(super) fn emit_subtype_coerce(
        &mut self,
        actual: &str,
        expected: &str,
        val: &str,
        out: &mut String,
    ) -> String {
        let obj = self.emit_handle_to_obj(actual, val, out);
        self.emit_obj_to_handle(expected, &obj, out)
    }

    /// Extracts the object pointer from a boxed handle value `%ArchxStruct_X`.
    pub(super) fn emit_handle_to_obj(
        &mut self,
        sname: &str,
        handle_val: &str,
        out: &mut String,
    ) -> String {
        let p = self.next_tmp();
        let _ = writeln!(
            out,
            "  {p} = extractvalue %ArchxStruct_{sname} {handle_val}, 0"
        );
        p
    }

    /// Wraps an object pointer into a boxed handle `%ArchxStruct_X`.
    pub(super) fn emit_obj_to_handle(
        &mut self,
        sname: &str,
        obj_ptr: &str,
        out: &mut String,
    ) -> String {
        let h = self.next_tmp();
        let _ = writeln!(
            out,
            "  {h} = insertvalue %ArchxStruct_{sname} poison, ptr {obj_ptr}, 0"
        );
        h
    }

    /// Increments the reference count of a boxed handle (null-safe) and returns the handle.
    pub(super) fn emit_handle_clone(
        &mut self,
        sname: &str,
        handle_val: &str,
        out: &mut String,
    ) -> String {
        let obj = self.emit_handle_to_obj(sname, handle_val, out);
        let isnull = self.next_tmp();
        let _ = writeln!(out, "  {isnull} = icmp eq ptr {obj}, null");
        let inc_lbl = self.fresh_label("rc.inc");
        let done_lbl = self.fresh_label("rc.inc.done");
        self.emit_cond_br(&isnull, &done_lbl, &inc_lbl, out);
        self.start_block(&inc_lbl, out);
        let rcp = self.next_tmp();
        let _ = writeln!(out, "  {rcp} = getelementptr inbounds i64, ptr {obj}, i64 1");
        let rc = self.next_tmp();
        let _ = writeln!(out, "  {rc} = load i64, ptr {rcp}, align 8");
        let nrc = self.next_tmp();
        let _ = writeln!(out, "  {nrc} = add i64 {rc}, 1");
        let _ = writeln!(out, "  store i64 {nrc}, ptr {rcp}, align 8");
        self.emit_br(&done_lbl, out);
        self.start_block(&done_lbl, out);
        handle_val.to_string()
    }

    /// Decrements the reference count and runs the dynamic destructor at zero.
    pub(super) fn emit_handle_drop(
        &mut self,
        sname: &str,
        handle_val: &str,
        out: &mut String,
    ) {
        let obj = self.emit_handle_to_obj(sname, handle_val, out);
        let isnull = self.next_tmp();
        let _ = writeln!(out, "  {isnull} = icmp eq ptr {obj}, null");
        let dec_lbl = self.fresh_label("rc.dec");
        let done_lbl = self.fresh_label("rc.done");
        self.emit_cond_br(&isnull, &done_lbl, &dec_lbl, out);
        self.start_block(&dec_lbl, out);
        let rcp = self.next_tmp();
        let _ = writeln!(out, "  {rcp} = getelementptr inbounds i64, ptr {obj}, i64 1");
        let rc = self.next_tmp();
        let _ = writeln!(out, "  {rc} = load i64, ptr {rcp}, align 8");
        let nrc = self.next_tmp();
        let _ = writeln!(out, "  {nrc} = sub i64 {rc}, 1");
        let _ = writeln!(out, "  store i64 {nrc}, ptr {rcp}, align 8");
        let zero = self.next_tmp();
        let _ = writeln!(out, "  {zero} = icmp eq i64 {nrc}, 0");
        let dtor_lbl = self.fresh_label("rc.dtor");
        self.emit_cond_br(&zero, &dtor_lbl, &done_lbl, out);
        self.start_block(&dtor_lbl, out);
        let vtp = self.next_tmp();
        let _ = writeln!(out, "  {vtp} = load ptr, ptr {obj}, align 8");
        let dtor = self.next_tmp();
        let _ = writeln!(out, "  {dtor} = load ptr, ptr {vtp}, align 8");
        let _ = writeln!(out, "  call fastcc void {dtor}(ptr {obj})");
        self.emit_br(&done_lbl, out);
        self.start_block(&done_lbl, out);
    }

    /// Loads a virtual method slot pointer from an object pointer. Returns the function pointer.
    pub(super) fn emit_vtable_load(
        &mut self,
        obj_ptr: &str,
        method: &str,
        out: &mut String,
    ) -> String {
        let slot = *self
            .hierarchy
            .virtual_slots
            .get(method)
            .expect("virtual method slot registered");
        let vtp = self.next_tmp();
        let _ = writeln!(out, "  {vtp} = load ptr, ptr {obj_ptr}, align 8");
        let slotp = self.next_tmp();
        let _ = writeln!(
            out,
            "  {slotp} = getelementptr inbounds ptr, ptr {vtp}, i64 {slot}"
        );
        let fp = self.next_tmp();
        let _ = writeln!(out, "  {fp} = load ptr, ptr {slotp}, align 8");
        fp
    }

    /// Resolves `(owner_class, signature)` for `method` starting at `class` and walking the
    /// class base chain. Trait types resolve against their flattened trait signature table.
    pub(super) fn resolve_method_sig(
        &self,
        class: &str,
        method: &str,
    ) -> Option<(String, MethodSig)> {
        if self.hierarchy.is_trait(class) {
            let sig = self
                .methods
                .get(&(class.to_string(), method.to_string()))?
                .clone();
            return Some((class.to_string(), sig));
        }
        let mut cur = Some(class.to_string());
        while let Some(name) = cur {
            if let Some(sig) = self.methods.get(&(name.clone(), method.to_string())) {
                return Some((name, sig.clone()));
            }
            cur = self.hierarchy.base_of.get(&name).and_then(|b| b.clone());
        }
        None
    }

    pub(super) fn resolve_init_sig(&self, class: &str) -> Option<(String, MethodSig)> {
        self.resolve_method_sig(class, "__init__")
    }

    /// Evaluates method/constructor arguments against declared parameter types with the normal
    /// Any-unbox and class-subtype coercions. Callers check arity first.
    pub(super) fn eval_method_arg_values(
        &mut self,
        params: &[Type],
        args: &[Expr],
        out: &mut String,
    ) -> Result<Vec<(Type, String)>> {
        let mut arg_vals = Vec::with_capacity(args.len());
        for (i, arg) in args.iter().enumerate() {
            if params[i] == Type::Any {
                let aval = self.eval_expr_as_any(arg, out)?;
                arg_vals.push((Type::Any, aval));
                continue;
            }
            let (ty, val) = self.eval_expr_typed(arg, Some(&params[i]), out)?;
            let coerced = if ty == params[i] {
                val
            } else if ty == Type::Any {
                self.emit_unbox_any(&params[i], &val, arg.span, out)?
            } else {
                return Err(Diagnostic::new(
                    format!(
                        "method argument {} expects `{}`, found `{}`",
                        i + 1,
                        params[i].name(),
                        ty.name()
                    ),
                    arg.span,
                ));
            };
            arg_vals.push((params[i].clone(), coerced));
        }
        Ok(arg_vals)
    }

    fn emit_alloc_boxed_object(&mut self, name: &str, out: &mut String) -> String {
        let obj_ir = format!("%ArchxObj_{name}");
        let szp = self.next_tmp();
        let _ = writeln!(out, "  {szp} = getelementptr inbounds {obj_ir}, ptr null, i32 1");
        let sz = self.next_tmp();
        let _ = writeln!(out, "  {sz} = ptrtoint ptr {szp} to i64");
        let obj = self.emit_checked_malloc(&sz, out);
        let _ = writeln!(out, "  store {obj_ir} zeroinitializer, ptr {obj}, align 8");
        let _ = writeln!(out, "  store ptr @archx_vtable_{name}, ptr {obj}, align 8");
        let rcp = self.next_tmp();
        let _ = writeln!(out, "  {rcp} = getelementptr inbounds i64, ptr {obj}, i64 1");
        let _ = writeln!(out, "  store i64 1, ptr {rcp}, align 8");
        obj
    }

    /// AX-052: constructs a boxed class object. An inherited or own `__init__` is resolved first
    /// (so `class Dog(Animal)` with no own `__init__` still runs `Animal.__init__`); otherwise the
    /// effective field list is filled positionally/keyword-wise.
    pub(super) fn gen_boxed_construct(
        &mut self,
        name: &str,
        pos_args: &[Expr],
        kw_args: &[(String, Expr, Span)],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        let sty = Type::Struct(name.to_string());
        if let Some((_owner, sig)) = self.resolve_init_sig(name) {
            let mut slots: Vec<Option<Expr>> = vec![None; sig.params.len()];
            let total_supplied = pos_args.len() + kw_args.len();
            if pos_args.len() > sig.params.len() {
                return Err(Diagnostic::new(
                    format!(
                        "`{name}.__init__` expects {} argument(s), found {}",
                        sig.params.len(),
                        pos_args.len()
                    ),
                    span,
                ));
            }
            for (i, a) in pos_args.iter().enumerate() {
                slots[i] = Some(a.clone());
            }
            let mut seen_kw = HashSet::new();
            for (kw, val, kspan) in kw_args {
                if !seen_kw.insert(kw.as_str()) {
                    return Err(Diagnostic::new(
                        format!("duplicate keyword argument `{kw}` for `{name}`"),
                        *kspan,
                    ));
                }
                let Some(idx) = sig.param_names.iter().position(|p| p == kw) else {
                    return Err(Diagnostic::new(
                        format!("`{name}.__init__` has no parameter named `{kw}`"),
                        *kspan,
                    ));
                };
                if slots[idx].is_some() {
                    return Err(Diagnostic::new(
                        format!("`{name}` got multiple values for parameter `{kw}`"),
                        *kspan,
                    ));
                }
                slots[idx] = Some(val.clone());
            }
            let mut ordered = Vec::with_capacity(sig.params.len());
            for (i, slot) in slots.into_iter().enumerate() {
                match slot.or_else(|| sig.defaults.get(i).cloned().flatten()) {
                    Some(e) => ordered.push(e),
                    None => {
                        return Err(Diagnostic::new(
                            format!(
                                "`{name}.__init__` expects {} argument(s), found {total_supplied}",
                                sig.params.len()
                            ),
                            span,
                        ))
                    }
                }
            }
            let arg_vals = self.eval_method_arg_values(&sig.params, &ordered, out)?;
            let obj = self.emit_alloc_boxed_object(name, out);
            let ret_ir = ir_ret_type(sig.ret.as_ref());
            let mut call = if sig.ret.is_none() {
                format!("  call fastcc void {}(ptr {obj}", sig.ir_name)
            } else {
                format!("  call fastcc {ret_ir} {}(ptr {obj}", sig.ir_name)
            };
            for (ty, val) in &arg_vals {
                let _ = write!(call, ", {} {}", ir_type(ty), val);
            }
            call.push_str(")\n");
            out.push_str(&call);
            self.emit_exc_check(span.line, out);
            let handle = self.emit_obj_to_handle(name, &obj, out);
            if self.type_needs_drop(&sty) {
                self.stmt_temps.push(TempDrop {
                    val: handle.clone(),
                    ty: sty.clone(),
                });
            }
            return Ok((sty, handle));
        }

        // No __init__ anywhere in the chain: direct effective-field construction.
        let fields = self.structs.get(name).cloned().unwrap_or_default();
        let total_supplied = pos_args.len() + kw_args.len();
        if total_supplied != fields.len() {
            return Err(Diagnostic::new(
                format!(
                    "class `{name}` expects {} field{}, but {} {} supplied",
                    fields.len(),
                    if fields.len() == 1 { "" } else { "s" },
                    total_supplied,
                    if total_supplied == 1 { "was" } else { "were" }
                ),
                span,
            ));
        }
        let mut evaluated: Vec<Option<String>> = vec![None; fields.len()];
        for (i, arg) in pos_args.iter().enumerate() {
            let fty = &fields[i].ty;
            let (aty, raw_val) = self.eval_expr_typed(arg, Some(fty), out)?;
            if aty != *fty {
                return Err(Diagnostic::new(
                    format!(
                        "field `{}` of `{name}` expects `{}`, found `{}`",
                        fields[i].name,
                        fty.name(),
                        aty.name()
                    ),
                    arg.span,
                ));
            }
            let fval = if self.type_needs_drop(fty) {
                if self.claim_stmt_temp(&raw_val) {
                    raw_val
                } else {
                    self.emit_clone_value(fty, &raw_val, out)
                }
            } else {
                raw_val
            };
            evaluated[i] = Some(fval);
        }
        let mut seen_kw = HashSet::new();
        for (kw, val_expr, kspan) in kw_args {
            if !seen_kw.insert(kw.as_str()) {
                return Err(Diagnostic::new(
                    format!("duplicate keyword argument `{kw}` for `{name}`"),
                    *kspan,
                ));
            }
            let Some(fidx) = fields.iter().position(|f| f.name == *kw) else {
                return Err(Diagnostic::new(
                    format!("`{name}` has no field `{kw}`"),
                    *kspan,
                ));
            };
            if evaluated[fidx].is_some() {
                return Err(Diagnostic::new(
                    format!("`{name}` got multiple values for field `{kw}`"),
                    *kspan,
                ));
            }
            let fty = &fields[fidx].ty;
            let (aty, raw_val) = self.eval_expr_typed(val_expr, Some(fty), out)?;
            if aty != *fty {
                return Err(Diagnostic::new(
                    format!(
                        "field `{kw}` of `{name}` expects `{}`, found `{}`",
                        fty.name(),
                        aty.name()
                    ),
                    val_expr.span,
                ));
            }
            let fval = if self.type_needs_drop(fty) {
                if self.claim_stmt_temp(&raw_val) {
                    raw_val
                } else {
                    self.emit_clone_value(fty, &raw_val, out)
                }
            } else {
                raw_val
            };
            evaluated[fidx] = Some(fval);
        }
        let obj = self.emit_alloc_boxed_object(name, out);
        for (i, f) in fields.iter().enumerate() {
            let fval = evaluated[i].as_ref().unwrap();
            let fptr = self.next_tmp();
            let _ = writeln!(
                out,
                "  {fptr} = getelementptr inbounds %ArchxObj_{name}, ptr {obj}, i32 0, i32 {}",
                i + 2
            );
            let _ = writeln!(
                out,
                "  store {} {fval}, ptr {fptr}, align {}",
                ir_type(&f.ty),
                ir_align(&f.ty)
            );
        }
        let handle = self.emit_obj_to_handle(name, &obj, out);
        if self.type_needs_drop(&sty) {
            self.stmt_temps.push(TempDrop {
                val: handle.clone(),
                ty: sty.clone(),
            });
        }
        Ok((sty, handle))
    }
}
