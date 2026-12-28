//! Hybrid deterministic RAII ownership: statement temporary tracking, recursive drops,
//! deep value cloning, and `region:` return heap promotion.

use std::fmt::Write as _;

use crate::ast::*;

use super::*;

impl Codegen {
    // ---------------- Ownership, Drop, Clone & Heap Promotion ----------------

    pub(super) fn type_needs_drop(&self, ty: &Type) -> bool {
        match ty {
            Type::Int | Type::Float | Type::Bool | Type::Void | Type::Ptr | Type::CStr => false,
            Type::BigInt => true,
            Type::Str | Type::Any | Type::Array(_) | Type::Dict(_, _) | Type::Set(_) => true,
            Type::Fn { .. } => true,
            Type::Exception => true,
            Type::Optional(inner) => self.type_needs_drop(inner),
            Type::Result { ok, err } => self.type_needs_drop(ok) || self.type_needs_drop(err),
            Type::Tuple(items) => items.iter().any(|t| self.type_needs_drop(t)),
            Type::Struct(name) => {
                // AX-052: a boxed class/trait handle owns a reference-counted object even when
                // it has no droppable fields.
                if self.hierarchy.is_boxed(name) {
                    return true;
                }
                self.structs
                    .get(name)
                    .is_some_and(|fs| fs.iter().any(|f| self.type_needs_drop(&f.ty)))
            }
            Type::Enum(name) => self.enums.get(name).is_some_and(|info| {
                info.variants
                    .iter()
                    .any(|(_, fs, _)| fs.iter().any(|t| self.type_needs_drop(t)))
            }),
            // Monomorphized before codegen; a surviving instantiation is treated as owning.
            Type::GenericInst { .. } => true,
        }
    }

    pub(super) fn claim_stmt_temp(&mut self, val: &str) -> bool {

        if let Some(pos) = self.stmt_temps.iter().rposition(|t| t.val == val) {
            self.stmt_temps.remove(pos);
            true
        } else {
            false
        }
    }

    pub(super) fn flush_stmt_temps(&mut self, out: &mut String) {
        self.flush_stmt_temps_from(0, out);
    }

    pub(super) fn flush_stmt_temps_from(&mut self, mark: usize, out: &mut String) {
        if self.terminated || self.stmt_temps.len() <= mark {
            self.stmt_temps.truncate(mark);
            return;
        }
        let drained: Vec<TempDrop> = self.stmt_temps.drain(mark..).collect();
        for td in drained.into_iter().rev() {
            self.emit_drop_value(&td.ty, &td.val, out);
        }
    }

    pub(super) fn emit_drop_value(&mut self, ty: &Type, val: &str, out: &mut String) {
        if !self.type_needs_drop(ty) {
            return;
        }
        match ty {
            Type::Str => {
                if val.starts_with("{ i64 ") {
                    return;
                }
                self.used_str_drop = true;
                let _ = writeln!(out, "  call fastcc void @archx_str_drop(%ArchxStr {val})");
            }
            Type::Any => {
                if val == "zeroinitializer" {
                    return;
                }
                self.mark_runtime_type(&Type::Any);
                self.used_any_rt = true;
                // AX-023: scalar tags (None/bool/int/float = 0..3) are drop no-ops — guard
                // inline and only call the runtime for heap tags, mirroring @archx_any_drop's
                // own `icmp ult tag, 4` gate. In a homogeneous scalar loop this removes the
                // per-element call entirely (LLVM folds the guard when the tag is static).
                let tag = self.next_tmp();
                let _ = writeln!(out, "  {tag} = extractvalue %ArchxAny {val}, 0");
                let heap = self.next_tmp();
                let _ = writeln!(out, "  {heap} = icmp ugt i64 {tag}, 3");
                let do_lbl = self.fresh_label("any.drop.heap");
                let done_lbl = self.fresh_label("any.drop.done");
                self.emit_cond_br(&heap, &do_lbl, &done_lbl, out);
                self.start_block(&do_lbl, out);
                let _ = writeln!(out, "  call fastcc void @archx_any_drop(%ArchxAny {val})");
                self.emit_br(&done_lbl, out);
                self.start_block(&done_lbl, out);
            }
            Type::BigInt => {
                self.used_bigint = true;
                let _ = writeln!(out, "  call fastcc void @archx_bigint_drop(%ArchxBig {val})");
            }
            Type::Dict(k, v) => {
                let fn_sym = self.ensure_dict_drop_helper(k, Some(v));
                let _ = writeln!(out, "  call fastcc void {fn_sym}(i64 {val})");
            }
            Type::Set(inner) => {
                let fn_sym = self.ensure_dict_drop_helper(inner, None);
                let _ = writeln!(out, "  call fastcc void {fn_sym}(i64 {val})");
            }
            Type::Array(elem_ty) => {
                if !self.type_needs_drop(elem_ty) {
                    self.used_free = true;
                    let cap = self.next_tmp();
                    let _ = writeln!(out, "  {cap} = extractvalue %ArchxVec {val}, 1");
                    let heap = self.next_tmp();
                    let _ = writeln!(out, "  {heap} = icmp sgt i64 {cap}, 0");
                    let do_lbl = self.fresh_label("drop.vec.free");
                    let done_lbl = self.fresh_label("drop.vec.done");
                    self.emit_cond_br(&heap, &do_lbl, &done_lbl, out);
                    self.start_block(&do_lbl, out);
                    let dp = self.next_tmp();
                    let _ = writeln!(out, "  {dp} = extractvalue %ArchxVec {val}, 2");
                    let _ = writeln!(out, "  call void @free(ptr {dp})");
                    self.emit_br(&done_lbl, out);
                    self.start_block(&done_lbl, out);
                } else {
                    let fn_sym = self.ensure_vec_drop_helper(elem_ty);
                    let _ = writeln!(out, "  call fastcc void {fn_sym}(%ArchxVec {val})");
                }
            }
            Type::Struct(sname) => {
                if self.hierarchy.is_boxed(sname) {
                    self.emit_handle_drop(sname, val, out);
                    return;
                }
                let fields = self.structs[sname].clone();
                for (i, f) in fields.iter().enumerate() {
                    if self.type_needs_drop(&f.ty) {
                        let fv = self.next_tmp();
                        let _ = writeln!(
                            out,
                            "  {fv} = extractvalue %ArchxStruct_{sname} {val}, {i}"
                        );
                        self.emit_drop_value(&f.ty, &fv, out);
                    }
                }
            }
            Type::Tuple(items) => {
                let tup_ir = ir_type(ty);
                for (i, t) in items.iter().enumerate() {
                    if self.type_needs_drop(t) {
                        let fv = self.next_tmp();
                        let _ = writeln!(out, "  {fv} = extractvalue {tup_ir} {val}, {i}");
                        self.emit_drop_value(t, &fv, out);
                    }
                }
            }
            Type::Optional(inner) => {
                if val == "zeroinitializer" {
                    return;
                }
                let opt_ir = ir_type(ty);
                let has = self.next_tmp();
                let _ = writeln!(out, "  {has} = extractvalue {opt_ir} {val}, 0");
                let some_lbl = self.fresh_label("drop.opt.some");
                let done_lbl = self.fresh_label("drop.opt.done");
                self.emit_cond_br(&has, &some_lbl, &done_lbl, out);
                self.start_block(&some_lbl, out);
                let iv = self.next_tmp();
                let _ = writeln!(out, "  {iv} = extractvalue {opt_ir} {val}, 1");
                self.emit_drop_value(inner, &iv, out);
                self.emit_br(&done_lbl, out);
                self.start_block(&done_lbl, out);
            }
            Type::Enum(ename) => {
                let fn_sym = self.ensure_enum_drop_helper(ename);
                let _ = writeln!(out, "  call fastcc void {fn_sym}(%ArchxEnum_{ename} {val})");
            }
            Type::Result { .. } => {
                let fn_sym = self.ensure_result_drop_helper(ty);
                let _ = writeln!(
                    out,
                    "  call fastcc void {fn_sym}({} {val})",
                    ir_type(ty)
                );
            }
            Type::Exception => {
                self.used_exception_rt = true;
                let _ = writeln!(out, "  call fastcc void @archx_exc_drop(ptr {val})");
            }
            Type::Fn { .. } => {
                self.ensure_fn_drop_helper();
                let _ = writeln!(out, "  call fastcc void @archx_fn_drop(ptr {val})");
            }
            _ => {}
        }
    }

    pub(super) fn emit_clone_value(&mut self, ty: &Type, val: &str, out: &mut String) -> String {
        if !self.type_needs_drop(ty) {
            return val.to_string();
        }
        match ty {
            Type::Str => {
                if val.starts_with("{ i64 ") {
                    return val.to_string();
                }
                self.used_str_clone = true;
                let res = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {res} = call fastcc %ArchxStr @archx_str_clone(%ArchxStr {val})"
                );
                res
            }
            Type::Any => {
                if val == "zeroinitializer" {
                    return val.to_string();
                }
                self.mark_runtime_type(&Type::Any);
                self.used_any_rt = true;
                // AX-023: scalar tags clone to themselves — guard inline, call the runtime only
                // for heap tags (mirrors @archx_any_clone's own tag gate). The merge is a phi,
                // not an alloca: emit_clone_value is also called while emitting *runtime helper*
                // functions, where `self.allocas` does not belong to the function under
                // construction.
                let guard_lbl = self.fresh_label("any.clone.guard");
                let call_lbl = self.fresh_label("any.clone.heap");
                let done_lbl = self.fresh_label("any.clone.done");
                self.emit_br(&guard_lbl, out);
                self.start_block(&guard_lbl, out);
                let tag = self.next_tmp();
                let _ = writeln!(out, "  {tag} = extractvalue %ArchxAny {val}, 0");
                let heap = self.next_tmp();
                let _ = writeln!(out, "  {heap} = icmp ugt i64 {tag}, 3");
                self.emit_cond_br(&heap, &call_lbl, &done_lbl, out);
                self.start_block(&call_lbl, out);
                let cloned = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {cloned} = call fastcc %ArchxAny @archx_any_clone(%ArchxAny {val})"
                );
                self.emit_br(&done_lbl, out);
                self.start_block(&done_lbl, out);
                let res = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {res} = phi %ArchxAny [ {val}, %{guard_lbl} ], [ {cloned}, %{call_lbl} ]"
                );
                res
            }
            Type::BigInt => {
                self.used_bigint = true;
                let res = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {res} = call fastcc %ArchxBig @archx_bigint_clone(%ArchxBig {val})"
                );
                res
            }
            Type::Dict(k, v) => {
                let fn_sym = self.ensure_dict_clone_helper(k, Some(v));
                let res = self.next_tmp();
                let _ = writeln!(out, "  {res} = call fastcc i64 {fn_sym}(i64 {val})");
                res
            }
            Type::Set(inner) => {
                let fn_sym = self.ensure_dict_clone_helper(inner, None);
                let res = self.next_tmp();
                let _ = writeln!(out, "  {res} = call fastcc i64 {fn_sym}(i64 {val})");
                res
            }
            Type::Array(elem_ty) => {
                let fn_sym = self.ensure_vec_clone_helper(elem_ty);
                let res = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {res} = call fastcc %ArchxVec {fn_sym}(%ArchxVec {val})"
                );
                res
            }
            Type::Struct(sname) => {
                if self.hierarchy.is_boxed(sname) {
                    return self.emit_handle_clone(sname, val, out);
                }
                let fields = self.structs[sname].clone();
                let mut agg = val.to_string();
                for (i, f) in fields.iter().enumerate() {
                    if self.type_needs_drop(&f.ty) {
                        let fv = self.next_tmp();
                        let _ = writeln!(
                            out,
                            "  {fv} = extractvalue %ArchxStruct_{sname} {val}, {i}"
                        );
                        let cv = self.emit_clone_value(&f.ty, &fv, out);
                        let next_agg = self.next_tmp();
                        let _ = writeln!(
                            out,
                            "  {next_agg} = insertvalue %ArchxStruct_{sname} {agg}, {} {cv}, {i}",
                            ir_type(&f.ty)
                        );
                        agg = next_agg;
                    }
                }
                agg
            }
            Type::Tuple(items) => {
                let tup_ir = ir_type(ty);
                let mut agg = val.to_string();
                for (i, t) in items.iter().enumerate() {
                    if self.type_needs_drop(t) {
                        let fv = self.next_tmp();
                        let _ = writeln!(out, "  {fv} = extractvalue {tup_ir} {val}, {i}");
                        let cv = self.emit_clone_value(t, &fv, out);
                        let next_agg = self.next_tmp();
                        let _ = writeln!(
                            out,
                            "  {next_agg} = insertvalue {tup_ir} {agg}, {} {cv}, {i}",
                            ir_type(t)
                        );
                        agg = next_agg;
                    }
                }
                agg
            }
            Type::Optional(inner) => {
                if val == "zeroinitializer" {
                    return val.to_string();
                }
                let opt_ir = ir_type(ty);
                let inner_ir = ir_type(inner);
                let has = self.next_tmp();
                let _ = writeln!(out, "  {has} = extractvalue {opt_ir} {val}, 0");
                let some_lbl = self.fresh_label("clone.opt.some");
                let some_end_lbl = self.fresh_label("clone.opt.some.end");
                let none_lbl = self.fresh_label("clone.opt.none");
                let done_lbl = self.fresh_label("clone.opt.done");
                self.emit_cond_br(&has, &some_lbl, &none_lbl, out);

                self.start_block(&none_lbl, out);
                self.emit_br(&done_lbl, out);

                self.start_block(&some_lbl, out);
                let iv = self.next_tmp();
                let _ = writeln!(out, "  {iv} = extractvalue {opt_ir} {val}, 1");
                let cv = self.emit_clone_value(inner, &iv, out);
                let s0 = self.next_tmp();
                let _ = writeln!(out, "  {s0} = insertvalue {opt_ir} undef, i1 1, 0");
                let s1 = self.next_tmp();
                let _ = writeln!(out, "  {s1} = insertvalue {opt_ir} {s0}, {inner_ir} {cv}, 1");
                self.emit_br(&some_end_lbl, out);

                self.start_block(&some_end_lbl, out);
                self.emit_br(&done_lbl, out);

                self.start_block(&done_lbl, out);
                let phi = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {phi} = phi {opt_ir} [ zeroinitializer, %{none_lbl} ], [ {s1}, %{some_end_lbl} ]"
                );
                phi
            }
            Type::Enum(ename) => {
                let fn_sym = self.ensure_enum_clone_helper(ename);
                let res = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {res} = call fastcc %ArchxEnum_{ename} {fn_sym}(%ArchxEnum_{ename} {val})"
                );
                res
            }
            Type::Result { .. } => {
                let fn_sym = self.ensure_result_clone_helper(ty);
                let res = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {res} = call fastcc {} {fn_sym}({} {val})",
                    ir_type(ty),
                    ir_type(ty)
                );
                res
            }
            Type::Exception => {
                self.used_exception_rt = true;
                let res = self.next_tmp();
                let _ = writeln!(out, "  {res} = call fastcc ptr @archx_exc_clone(ptr {val})");
                res
            }
            Type::Fn { .. } => {
                self.ensure_fn_clone_helper();
                let res = self.next_tmp();
                let _ = writeln!(out, "  {res} = call fastcc ptr @archx_fn_clone(ptr {val})");
                res
            }
            _ => val.to_string(),
        }
    }

    pub(super) fn emit_promote_to_heap(&mut self, ty: &Type, val: &str, out: &mut String) -> String {
        if !self.type_needs_drop(ty) {
            return val.to_string();
        }
        match ty {
            Type::Str => {
                if val.starts_with("{ i64 ") {
                    return val.to_string();
                }
                self.used_str_promote = true;
                let res = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {res} = call fastcc %ArchxStr @archx_str_promote(%ArchxStr {val})"
                );
                res
            }
            Type::Fn { .. } => val.to_string(),
            Type::Any
            | Type::Dict(_, _)
            | Type::Set(_)
            | Type::Optional(_)
            | Type::Enum(_)
            | Type::Result { .. }
            | Type::Exception => {
                let cloned = self.emit_clone_value(ty, val, out);
                self.emit_drop_value(ty, val, out);
                cloned
            }
            Type::Array(elem_ty) => {
                if !self.type_needs_drop(elem_ty) {
                    let cap = self.next_tmp();
                    let _ = writeln!(out, "  {cap} = extractvalue %ArchxVec {val}, 1");
                    let is_reg = self.next_tmp();
                    let _ = writeln!(out, "  {is_reg} = icmp slt i64 {cap}, 0");
                    let clone_lbl = self.fresh_label("prom.vec.clone");
                    let done_lbl = self.fresh_label("prom.vec.done");
                    let orig_lbl = self.fresh_label("prom.vec.orig");
                    self.emit_cond_br(&is_reg, &clone_lbl, &orig_lbl, out);

                    self.start_block(&orig_lbl, out);
                    self.emit_br(&done_lbl, out);

                    self.start_block(&clone_lbl, out);
                    let cloned = self.emit_clone_value(ty, val, out);
                    self.emit_br(&done_lbl, out);

                    self.start_block(&done_lbl, out);
                    let phi = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {phi} = phi %ArchxVec [ {val}, %{orig_lbl} ], [ {cloned}, %{clone_lbl} ]"
                    );
                    phi
                } else {
                    // Even when the outer list header is heap-owned (positive capacity), its
                    // elements may be region-backed (e.g. inside `region:` with drop-needing
                    // element types). Deep-clone elements to heap and drop the originals so the
                    // returned list cannot alias the reclaimed region slab.
                    let cloned = self.emit_clone_value(ty, val, out);
                    self.emit_drop_value(ty, val, out);
                    cloned
                }
            }
            Type::Struct(sname) => {
                if self.hierarchy.is_boxed(sname) {
                    let cloned = self.emit_handle_clone(sname, val, out);
                    self.emit_handle_drop(sname, val, out);
                    return cloned;
                }
                let fields = self.structs[sname].clone();
                let mut agg = val.to_string();
                for (i, f) in fields.iter().enumerate() {
                    if self.type_needs_drop(&f.ty) {
                        let fv = self.next_tmp();
                        let _ = writeln!(
                            out,
                            "  {fv} = extractvalue %ArchxStruct_{sname} {val}, {i}"
                        );
                        let pv = self.emit_promote_to_heap(&f.ty, &fv, out);
                        let next_agg = self.next_tmp();
                        let _ = writeln!(
                            out,
                            "  {next_agg} = insertvalue %ArchxStruct_{sname} {agg}, {} {pv}, {i}",
                            ir_type(&f.ty)
                        );
                        agg = next_agg;
                    }
                }
                agg
            }
            Type::Tuple(items) => {
                let tup_ir = ir_type(ty);
                let mut agg = val.to_string();
                for (i, t) in items.iter().enumerate() {
                    if self.type_needs_drop(t) {
                        let fv = self.next_tmp();
                        let _ = writeln!(out, "  {fv} = extractvalue {tup_ir} {val}, {i}");
                        let pv = self.emit_promote_to_heap(t, &fv, out);
                        let next_agg = self.next_tmp();
                        let _ = writeln!(
                            out,
                            "  {next_agg} = insertvalue {tup_ir} {agg}, {} {pv}, {i}",
                            ir_type(t)
                        );
                        agg = next_agg;
                    }
                }
                agg
            }
            _ => val.to_string(),
        }
    }

    /// AX-060: pre-emits per-user-type drop/clone helpers for dynamic tag-11 `any` values.
    pub(super) fn prepare_any_user_helpers(&mut self) {
        if !self.used_any_rt {
            return;
        }
        let mut structs: Vec<String> = self.structs.keys().cloned().collect();
        structs.sort();
        for s in &structs {
            self.ensure_struct_drop_helper(s);
            self.ensure_struct_clone_helper(s);
        }
        let mut enums: Vec<String> = self.enums.keys().cloned().collect();
        enums.sort();
        for e in &enums {
            self.ensure_enum_drop_helper(e);
            self.ensure_enum_clone_helper(e);
        }
    }

    pub(super) fn ensure_struct_drop_helper(&mut self, sname: &str) -> String {
        let sym = format!("@archx_struct_drop_{sname}");
        if self.emitted_struct_drops.contains(sname) {
            return sym;
        }
        self.emitted_struct_drops.insert(sname.to_string());
        let sty = format!("%ArchxStruct_{sname}");
        let saved_tmp = self.next_tmp;
        let saved_lbl = self.next_label;
        let saved_term = self.terminated;
        self.next_tmp = 0;
        self.next_label = 0;
        self.terminated = false;
        let mut h = String::new();
        let _ = writeln!(h, "define private fastcc void {sym}({sty} %v) nounwind {{");
        let _ = writeln!(h, "entry:");
        if self.hierarchy.is_boxed(sname) {
            self.emit_drop_value(&Type::Struct(sname.to_string()), "%v", &mut h);
            let _ = writeln!(h, "  ret void\n}}\n");
            self.extra_helpers.push_str(&h);
            self.next_tmp = saved_tmp;
            self.next_label = saved_lbl;
            self.terminated = saved_term;
            return sym;
        }
        let fields = self.structs[sname].clone();
        for (i, f) in fields.iter().enumerate() {
            if self.type_needs_drop(&f.ty) {
                let fv = self.next_tmp();
                let _ = writeln!(h, "  {fv} = extractvalue {sty} %v, {i}");
                self.emit_drop_value(&f.ty, &fv, &mut h);
            }
        }
        let _ = writeln!(h, "  ret void\n}}\n");
        self.extra_helpers.push_str(&h);
        self.next_tmp = saved_tmp;
        self.next_label = saved_lbl;
        self.terminated = saved_term;
        sym
    }

    pub(super) fn ensure_struct_clone_helper(&mut self, sname: &str) -> String {
        let sym = format!("@archx_struct_clone_{sname}");
        if self.emitted_struct_clones.contains(sname) {
            return sym;
        }
        self.emitted_struct_clones.insert(sname.to_string());
        let sty = format!("%ArchxStruct_{sname}");
        let saved_tmp = self.next_tmp;
        let saved_lbl = self.next_label;
        let saved_term = self.terminated;
        self.next_tmp = 0;
        self.next_label = 0;
        self.terminated = false;
        let mut h = String::new();
        let _ = writeln!(h, "define private fastcc {sty} {sym}({sty} %v) {{");
        let _ = writeln!(h, "entry:");
        if self.hierarchy.is_boxed(sname) {
            let cloned = self.emit_handle_clone(sname, "%v", &mut h);
            let _ = writeln!(h, "  ret {sty} {cloned}\n}}\n");
            self.extra_helpers.push_str(&h);
            self.next_tmp = saved_tmp;
            self.next_label = saved_lbl;
            self.terminated = saved_term;
            return sym;
        }
        let fields = self.structs[sname].clone();
        let mut agg = "%v".to_string();
        for (i, f) in fields.iter().enumerate() {
            if self.type_needs_drop(&f.ty) {
                let fv = self.next_tmp();
                let _ = writeln!(h, "  {fv} = extractvalue {sty} %v, {i}");
                let cv = self.emit_clone_value(&f.ty, &fv, &mut h);
                let next = self.next_tmp();
                let _ = writeln!(
                    h,
                    "  {next} = insertvalue {sty} {agg}, {} {cv}, {i}",
                    ir_type(&f.ty)
                );
                agg = next;
            }
        }
        let _ = writeln!(h, "  ret {sty} {agg}\n}}\n");
        self.extra_helpers.push_str(&h);
        self.next_tmp = saved_tmp;
        self.next_label = saved_lbl;
        self.terminated = saved_term;
        sym
    }

    pub(super) fn ensure_vec_drop_helper(&mut self, elem_ty: &Type) -> String {
        let key = type_mangle_key(elem_ty);
        let sym = format!("@archx_vec_drop_{key}");
        if self.emitted_vec_drops.contains(&key) {
            return sym;
        }
        self.emitted_vec_drops.insert(key);
        self.used_vec_type = true;
        self.used_free = true;

        let saved_tmp = self.next_tmp;
        let saved_lbl = self.next_label;
        let saved_term = self.terminated;
        self.next_tmp = 0;
        self.next_label = 0;
        self.terminated = false;

        let mut h = String::new();
        let _ = writeln!(h, "define private fastcc void {sym}(%ArchxVec %v) nounwind {{");
        let _ = writeln!(h, "entry:");
        let _ = writeln!(h, "  %len = extractvalue %ArchxVec %v, 0");
        let _ = writeln!(h, "  %cap = extractvalue %ArchxVec %v, 1");
        let _ = writeln!(h, "  %data = extractvalue %ArchxVec %v, 2");
        let _ = writeln!(h, "  %has_elems = icmp sgt i64 %len, 0");
        let _ = writeln!(h, "  br i1 %has_elems, label %loop.pre, label %check.free");
        let _ = writeln!(h, "loop.pre:");
        let _ = writeln!(h, "  br label %loop");
        let _ = writeln!(h, "loop:");
        let _ = writeln!(h, "  %i = phi i64 [ 0, %loop.pre ], [ %inext, %loop.latch ]");
        let mem_ty = elem_mem_ir_type(elem_ty);
        let _ = writeln!(h, "  %ep = getelementptr inbounds {mem_ty}, ptr %data, i64 %i");
        let ev = self.emit_elem_load(elem_ty, "%ep", &mut h);
        self.emit_drop_value(elem_ty, &ev, &mut h);
        let _ = writeln!(h, "  br label %loop.latch");
        let _ = writeln!(h, "loop.latch:");
        let _ = writeln!(h, "  %inext = add nuw nsw i64 %i, 1 ; archx.proof kind=loop-bound value=%inext site=loop-step detail=ownership helper loop index is guarded by i < len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64");
        let _ = writeln!(h, "  %more = icmp slt i64 %inext, %len");
        let _ = writeln!(h, "  br i1 %more, label %loop, label %check.free");
        let _ = writeln!(h, "check.free:");
        let _ = writeln!(h, "  %is_heap = icmp sgt i64 %cap, 0");
        let _ = writeln!(h, "  br i1 %is_heap, label %do.free, label %done");
        let _ = writeln!(h, "do.free:");
        let _ = writeln!(h, "  call void @free(ptr %data)");
        let _ = writeln!(h, "  br label %done");
        let _ = writeln!(h, "done:");
        let _ = writeln!(h, "  ret void");
        let _ = writeln!(h, "}}\n");

        self.extra_helpers.push_str(&h);
        self.next_tmp = saved_tmp;
        self.next_label = saved_lbl;
        self.terminated = saved_term;
        sym
    }

    pub(super) fn ensure_vec_clone_helper(&mut self, elem_ty: &Type) -> String {
        let key = type_mangle_key(elem_ty);
        let sym = format!("@archx_vec_clone_{key}");
        if self.emitted_vec_clones.contains(&key) {
            return sym;
        }
        self.emitted_vec_clones.insert(key);
        self.used_vec_type = true;
        self.used_malloc = true;
        self.used_oom_fail = true;

        let saved_tmp = self.next_tmp;
        let saved_lbl = self.next_label;
        let saved_term = self.terminated;
        self.next_tmp = 0;
        self.next_label = 0;
        self.terminated = false;

        let mut h = String::new();
        let _ = writeln!(h, "define private fastcc %ArchxVec {sym}(%ArchxVec %v) {{");
        let _ = writeln!(h, "entry:");
        let _ = writeln!(h, "  %len = extractvalue %ArchxVec %v, 0");
        let _ = writeln!(h, "  %src = extractvalue %ArchxVec %v, 2");
        let _ = writeln!(h, "  %empty = icmp sle i64 %len, 0");
        let _ = writeln!(h, "  br i1 %empty, label %ret.empty, label %alloc");
        let _ = writeln!(h, "ret.empty:");
        let _ = writeln!(h, "  ret %ArchxVec zeroinitializer");
        let _ = writeln!(h, "alloc:");
        let esz = self.emit_elem_sizeof(elem_ty, &mut h);
        let bytes = self.emit_elem_bytes_val_mul("%len", &esz, &mut h);
        let dst = self.emit_checked_malloc(&bytes, &mut h);
        if !self.type_needs_drop(elem_ty) {
            self.used_memcpy = true;
            let _ = writeln!(
                h,
                "  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 {dst}, ptr nonnull align 1 %src, i64 {bytes}, i1 false)"
            );
            let _ = writeln!(h, "  br label %finish");
        } else {
            let mem_ty = elem_mem_ir_type(elem_ty);
            let _ = writeln!(h, "  br label %loop.pre");
            let _ = writeln!(h, "loop.pre:");
            let _ = writeln!(h, "  br label %loop");
            let _ = writeln!(h, "loop:");
            let _ = writeln!(h, "  %i = phi i64 [ 0, %loop.pre ], [ %inext, %loop.latch ]");
            let _ = writeln!(h, "  %sp = getelementptr inbounds {mem_ty}, ptr %src, i64 %i");
            let _ = writeln!(h, "  %dp = getelementptr inbounds {mem_ty}, ptr {dst}, i64 %i");
            let sv = self.emit_elem_load(elem_ty, "%sp", &mut h);
            let cv = self.emit_clone_value(elem_ty, &sv, &mut h);
            self.emit_elem_store(elem_ty, &cv, "%dp", &mut h);
            let _ = writeln!(h, "  br label %loop.latch");
            let _ = writeln!(h, "loop.latch:");
            let _ = writeln!(h, "  %inext = add nuw nsw i64 %i, 1 ; archx.proof kind=loop-bound value=%inext site=loop-step detail=ownership helper loop index is guarded by i < len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64");
            let _ = writeln!(h, "  %more = icmp slt i64 %inext, %len");
            let _ = writeln!(h, "  br i1 %more, label %loop, label %finish");
        }
        let _ = writeln!(h, "finish:");
        let out_vec = self.build_vec_val("%len", "%len", &dst, &mut h);
        let _ = writeln!(h, "  ret %ArchxVec {out_vec}");
        let _ = writeln!(h, "}}\n");

        self.extra_helpers.push_str(&h);
        self.next_tmp = saved_tmp;
        self.next_label = saved_lbl;
        self.terminated = saved_term;
        sym
    }


    // ---------------- Scopes, RAII Drops & SSA Helpers -----------------------

    pub(super) fn push_scope(&mut self) {
        self.scopes.push(Scope::default());
    }

    pub(super) fn pop_scope_with_drops(&mut self, out: &mut String) {
        let scope = self.scopes.pop().expect("scope stack underflow");
        if !self.terminated {
            self.emit_scope_cleanup(&scope, None, out);
        }
    }

    /// Drop one lexical scope's owned targets (reverse order) and then run its cleanup action
    /// (AX-047 handler/finally active-exception restore). The restore is emitted even if the
    /// scope owns nothing; it is a no-op for ordinary scopes.
    pub(super) fn emit_scope_cleanup(
        &mut self,
        scope: &Scope,
        skip_slot: Option<&str>,
        out: &mut String,
    ) {
        self.emit_drops_for_targets(&scope.owned_buffers, skip_slot, out);
        if let Some(saved) = &scope.active_restore {
            let val = self.next_tmp();
            let _ = writeln!(out, "  {val} = load ptr, ptr {saved}, align 8");
            let _ = writeln!(out, "  store ptr {val}, ptr @__archx_exc_active, align 8");
        }
    }

    pub(super) fn emit_drops_down_to(&mut self, target_depth: usize, skip_slot: Option<&str>, out: &mut String) {
        let scopes: Vec<Scope> = self.scopes[target_depth..]
            .iter()
            .rev()
            .map(|s| Scope {
                vars: HashMap::new(),
                known_lens: HashMap::new(),
                bounded_vars: HashSet::new(),
                narrowed_optionals: HashSet::new(),
                owned_buffers: s.owned_buffers.clone(),
                active_restore: s.active_restore.clone(),
            })
            .collect();
        for scope in &scopes {
            self.emit_scope_cleanup(scope, skip_slot, out);
        }
    }

    pub(super) fn emit_drops_for_targets(
        &mut self,
        targets: &[DropTarget],
        skip_slot: Option<&str>,
        out: &mut String,
    ) {
        for target in targets {
            match target {
                DropTarget::DataPtr(data_ptr) => {
                    self.used_free = true;
                    let _ = writeln!(out, "  call void @free(ptr {data_ptr})");
                }
                DropTarget::DataPtrSlot { ptr_slot } => {
                    self.used_free = true;
                    let val = self.next_tmp();
                    let _ = writeln!(out, "  {val} = load ptr, ptr {ptr_slot}, align 8");
                    let isnull = self.next_tmp();
                    let _ = writeln!(out, "  {isnull} = icmp eq ptr {val}, null");
                    let drop_lbl = self.fresh_label("dataptr.drop");
                    let done_lbl = self.fresh_label("dataptr.done");
                    self.emit_cond_br(&isnull, &done_lbl, &drop_lbl, out);
                    self.start_block(&drop_lbl, out);
                    let _ = writeln!(out, "  call void @free(ptr {val})");
                    let _ = writeln!(out, "  store ptr null, ptr {ptr_slot}, align 8");
                    self.emit_br(&done_lbl, out);
                    self.start_block(&done_lbl, out);
                }
                DropTarget::TypedSlot { ptr, ty } => {
                    if skip_slot == Some(ptr.as_str()) {
                        continue;
                    }
                    let val = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {val} = load {}, ptr {ptr}, align {}",
                        ir_type(ty),
                        ir_align(ty)
                    );
                    self.emit_drop_value(ty, &val, out);
                    // AX-047: clear the slot after dropping. In compat, a `try` inside a loop can
                    // jump to the handler/merge after a previous iteration already dropped the
                    // value; dropping a zero slot is a no-op instead of a double free.
                    if self.is_compat() {
                        let _ = writeln!(
                            out,
                            "  store {} zeroinitializer, ptr {ptr}, align {}",
                            ir_type(ty),
                            ir_align(ty)
                        );
                    }
                }
                DropTarget::CellRef { cell, ty } => {
                    let cell = cell.clone();
                    let ty = ty.clone();
                    self.emit_cell_release(&ty, &cell, out);
                }
                DropTarget::ExcSlot { ptr } => {
                    self.used_exception_rt = true;
                    let val = self.next_tmp();
                    let _ = writeln!(out, "  {val} = load ptr, ptr {ptr}, align 8");
                    let isnull = self.next_tmp();
                    let _ = writeln!(out, "  {isnull} = icmp eq ptr {val}, null");
                    let drop_lbl = self.fresh_label("exc.slot.drop");
                    let done_lbl = self.fresh_label("exc.slot.done");
                    self.emit_cond_br(&isnull, &done_lbl, &drop_lbl, out);
                    self.start_block(&drop_lbl, out);
                    let _ = writeln!(out, "  call fastcc void @archx_exc_drop(ptr {val})");
                    let _ = writeln!(out, "  store ptr null, ptr {ptr}, align 8");
                    self.emit_br(&done_lbl, out);
                    self.start_block(&done_lbl, out);
                }
            }
        }
    }

}
