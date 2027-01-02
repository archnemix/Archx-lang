//! Method definition & dispatch lowering: user `class`/`struct` methods (`def method(self, ...):`),
//! Python list methods (`.append()`, `.pop()`, `.clear()`), and SSO-aware string methods
//! (`.strip()`, `.split()`, `.startswith()`, `.endswith()`, `.upper()`, `.lower()`, `.find()`, `.replace()`).

use std::fmt::Write as _;

use crate::ast::*;
use crate::diag::{Diagnostic, Result, Span};

use super::analysis::*;
use super::adaptive_hints::*;
use super::*;

impl Codegen {
    pub(super) fn gen_method(
        &mut self,
        struct_name: &str,
        func: &Func,
        out: &mut String,
    ) -> Result<()> {
        let sig = self
            .methods
            .get(&(struct_name.to_string(), func.name.clone()))
            .cloned()
            .expect("method registered");

        self.scopes = vec![Scope::default()];
        self.stmt_temps.clear();
        self.adaptive_hints = compute_adaptive_hints(
            &func.params,
            &func.body,
            &self.structs,
            &self.enums,
            &self.sigs,
        );
        if self.is_compat() {
            for name in super::adaptive_hints::loop_float_promote_vars(&func.body) {
                self.adaptive_hints.dynamic_vars.insert(name);
            }
        }
        let mut mutated =
            collect_mutated_vars(&func.params, &func.body, &self.mutating_method_names);
        for dvar in &self.adaptive_hints.dynamic_vars {
            mutated.insert(dvar.clone());
        }
        self.deleted_vars = collect_deleted_vars(&func.body);
        for name in self.deleted_vars.clone() {
            mutated.remove(&name);
        }
        self.returned_vars = collect_returned_vars(&func.body);
        self.mutated_vars = mutated;
        self.escape_plan = analyze_escape(&func.params, &func.body, &self.mutating_method_names);
        self.loop_stack.clear();
        self.loop_bounds.clear();
        self.region_stack.clear();
        self.func_region_slot = None;
        self.promo_region_slot = None;
        self.promo_region_active = false;
        self.stack_list_request = false;
        self.promoted_vector_data.clear();
        self.function_has_promotion = false;
        self.promo_region_alloc_count = 0;
        self.break_count = 0;
        self.depth = 0;
        self.next_tmp = 0;
        self.next_label = 0;
        self.terminated = false;
        self.is_main = false;
        self.current_func_name = format!("{struct_name}.{}", func.name);
        let saved_class = self.current_class.clone();
        self.current_class = Some(struct_name.to_string());
        self.current_line = 0;
        self.exc_targets.clear();
        self.finally_stack.clear();
        self.exc_targets.push(ExcTarget {
            kind: ExcTargetKind::Function,
            scope_depth: 0,
            region_depth: 0,
            finally_depth: 0,
        });
        self.allocas.clear();
        self.sort_tmp_slot = None;
        self.sort_tmp_bytes = 0;
        self.declared_globals = func.globals.iter().cloned().collect();
        self.current_ret = sig.ret.clone();

        let ir_ret = ir_ret_type(sig.ret.as_ref());
        let mut header = format!("define internal fastcc {ir_ret} {}(", sig.ir_name);
        let self_ty = Type::Struct(struct_name.to_string());
        if sig.self_by_ptr {
            header.push_str("ptr %arg.self");
        } else {
            let _ = write!(header, "{} %arg.self", ir_type(&self_ty));
        }
        for param in &func.params[1..] {
            let _ = write!(header, ", {} %arg.{}", ir_type(&param.ty), param.name);
        }
        header.push_str(") {");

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

        let self_storage = if self.hierarchy.is_boxed(struct_name) {
            // AX-052: a boxed method receives the object payload pointer; expose `self` in the
            // body as the ordinary `{ ptr }` handle so field access and virtual calls work
            // uniformly. The slot is a borrow (not registered for drop: the receiver owns it).
            let hslot = self.next_slot(&format!("self.handle.{struct_name}"));
            let _ = writeln!(
                self.allocas,
                "  {hslot} = alloca %ArchxStruct_{struct_name}, align 8"
            );
            let hval = self.next_tmp();
            let _ = writeln!(
                body,
                "  {hval} = insertvalue %ArchxStruct_{struct_name} poison, ptr %arg.self, 0"
            );
            let _ = writeln!(
                body,
                "  store %ArchxStruct_{struct_name} {hval}, ptr {hslot}, align 8"
            );
            VarStorage::Slot(hslot)
        } else if sig.self_by_ptr {
            VarStorage::Slot("%arg.self".to_string())
        } else {
            VarStorage::Imm("%arg.self".to_string())
        };
        self.scopes[0].vars.insert(
            "self".to_string(),
            VarEntry {
                ty: self_ty,
                storage: self_storage,
                is_param: true,
                region_depth: 0,
            },
        );

        self.setup_cell_vars(&func.params[1..], &func.body, &mut body)?;

        for param in &func.params[1..] {
            if self.cell_vars.contains_key(&param.name) {
                continue;
            }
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

        self.gen_block(&func.body, &mut body)?;

        if !self.terminated {
            if self.current_ret.is_none() {
                self.emit_func_exit_cleanup(None, &mut body);
                body.push_str("  ret void\n");
            } else if self.current_ret == Some(Type::Any) {
                self.mark_runtime_type(&Type::Any);
                self.emit_func_exit_cleanup(None, &mut body);
                body.push_str("  ret %ArchxAny zeroinitializer\n");
            } else if let Some(Type::Optional(inner)) = &self.current_ret.clone() {
                let opt_ir = ir_type(&Type::Optional(inner.clone()));
                self.emit_func_exit_cleanup(None, &mut body);
                let _ = writeln!(body, "  ret {opt_ir} zeroinitializer");
            } else {
                return Err(Diagnostic::new(
                    format!(
                        "method `{struct_name}.{}` must return a value on every path",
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
        self.current_class = saved_class;
        Ok(())
    }

    pub(super) fn gen_method_call(
        &mut self,
        target: &Expr,
        method: &str,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        // `"{}-{}".format(a, b)`: expand the literal template into a concatenation. Doing it
        // here (rather than in `gen_str_method`) keeps the template text available.
        if method == "format" {
            if let ExprKind::Str(template) = &target.kind {
                return self.gen_str_format(template, args, span, out);
            }
        }

        // AX-052: `super().method(...)` / `super().__init__(...)` dispatches statically to the
        // current class's base implementation with the existing `self` object pointer.
        if let ExprKind::Call { name, args: sargs } = &target.kind {
            if name == "super" {
                if !sargs.is_empty() {
                    return Err(Diagnostic::new(
                        "`super()` takes no arguments in Archx (use `super().method(...)`)",
                        span,
                    ));
                }
                return self.gen_super_call(method, args, span, out);
            }
        }

        // 0. Algebraic enum payload construction (`Shape.Circle(3.0)`):
        if let ExprKind::Var(ename) = &target.kind {
            if self.lookup_var(ename).is_none() && self.enums.contains_key(ename) {
                return self.gen_enum_construct(ename, method, args, span, out);
            }
        }

        // 1. In-place list mutators (`xs.append(v)`, `xs.pop()`, `xs.clear()`) on a list variable:
        if let ExprKind::Var(vname) = &target.kind {
            if let Some(entry) = self.lookup_var(vname).cloned() {
                if let Type::Array(elem_ty) = &entry.ty {
                    return match method {
                        "sort" => self.gen_list_sort(target, args, &[], span, out),
                        "append" => {
                            if args.len() != 1 {
                                return Err(Diagnostic::new(
                                    "`list.append()` takes exactly 1 argument",
                                    span,
                                ));
                            }
                            self.emit_list_push_var(target, &args[0], "append", span, out)
                        }
                        "pop" => {
                            if !args.is_empty() {
                                return Err(Diagnostic::new(
                                    "`list.pop()` takes 0 arguments",
                                    span,
                                ));
                            }
                            self.emit_list_pop_var(target, "pop", span, out)
                        }
                        "clear" => {
                            if !args.is_empty() {
                                return Err(Diagnostic::new(
                                    "`list.clear()` takes 0 arguments",
                                    span,
                                ));
                            }
                            self.emit_list_clear_var(vname, &entry, elem_ty, span, out)
                        }
                        "reverse" => {
                            if !args.is_empty() {
                                return Err(Diagnostic::new(
                                    "`list.reverse()` takes 0 arguments",
                                    span,
                                ));
                            }
                            self.emit_list_reverse_var(vname, &entry, elem_ty, span, out)
                        }
                        "extend" => {
                            if args.len() != 1 {
                                return Err(Diagnostic::new(
                                    "`list.extend()` takes exactly 1 argument",
                                    span,
                                ));
                            }
                            self.emit_list_extend_var(vname, &entry, elem_ty, &args[0], span, out)
                        }
                        "insert" => {
                            if args.len() != 2 {
                                return Err(Diagnostic::new(
                                    "`list.insert()` takes exactly 2 arguments: `insert(index, value)`",
                                    span,
                                ));
                            }
                            self.emit_list_insert_var(vname, &entry, elem_ty, &args[0], &args[1], span, out)
                        }
                        "remove" => {
                            if args.len() != 1 {
                                return Err(Diagnostic::new(
                                    "`list.remove()` takes exactly 1 argument",
                                    span,
                                ));
                            }
                            self.emit_list_remove_var(vname, &entry, elem_ty, &args[0], span, out)
                        }
                        "index" => {
                            if args.len() != 1 {
                                return Err(Diagnostic::new(
                                    "`list.index()` takes exactly 1 argument",
                                    span,
                                ));
                            }
                            let found = self.emit_list_scan_var(&entry, elem_ty, &args[0], span, out, true)?;
                            Ok((Type::Int, found))
                        }
                        "count" => {
                            if args.len() != 1 {
                                return Err(Diagnostic::new(
                                    "`list.count()` takes exactly 1 argument",
                                    span,
                                ));
                            }
                            let found = self.emit_list_scan_var(&entry, elem_ty, &args[0], span, out, false)?;
                            Ok((Type::Int, found))
                        }
                        other => Err(Diagnostic::new(
                            format!("`{}` has no method `{other}`", entry.ty.name()),
                            span,
                        )),
                    };
                }
                if let Type::Struct(sname) = &entry.ty {
                    // Boxed classes / traits go through the general receiver path so virtual
                    // dispatch and inherited methods are handled uniformly.
                    if self.hierarchy.is_boxed(sname) {
                        // fall through
                    } else {
                        let sig = self
                            .methods
                            .get(&(sname.clone(), method.to_string()))
                            .cloned()
                            .ok_or_else(|| {
                                Diagnostic::new(
                                    format!("class/struct `{sname}` has no method `{method}`"),
                                    span,
                                )
                            })?;
                        if sig.self_by_ptr {
                            if let VarStorage::Slot(slot_ptr) = &entry.storage {
                                return self.emit_method_invoke(&sig, slot_ptr, args, span, out);
                            }
                        }
                    }
                }
            }
        }

        // 2. In-place `arr[idx].mutating_method(...)` on an AoS struct array element:
        if let ExprKind::Index {
            target: arr_expr,
            index: idx_expr,
        } = &target.kind
        {
            let maybe_elem_struct = match &arr_expr.kind {
                ExprKind::Var(aname) => self.lookup_var(aname).and_then(|e| match &e.ty {
                    Type::Array(inner) => match inner.as_ref() {
                        Type::Struct(s) => Some(s.clone()),
                        _ => None,
                    },
                    _ => None,
                }),
                _ => None,
            };
            if let Some(sname) = maybe_elem_struct {
                if self.hierarchy.is_boxed(&sname) {
                    // Boxed arrays store handles; fall through to the general receiver path.
                } else if let Some(sig) = self
                    .methods
                    .get(&(sname.clone(), method.to_string()))
                    .cloned()
                {
                    if sig.self_by_ptr {
                        let (_, vec_val) = self.eval_expr(arr_expr, out)?;
                        let (idx_ty, idx_val) = self.eval_expr(idx_expr, out)?;
                        if idx_ty != Type::Int {
                            return Err(Diagnostic::new(
                                format!("array index must be `int`, found `{}`", idx_ty.name()),
                                idx_expr.span,
                            ));
                        }
                        self.emit_bounds_check_if_needed(
                            arr_expr, idx_expr, &vec_val, &idx_val, out,
                        )?;
                        let data_ptr = self.next_tmp();
                        let _ = writeln!(out, "  {data_ptr} = extractvalue %ArchxVec {vec_val}, 2");
                        let elem_ptr = self.next_tmp();
                        let _ = writeln!(
                            out,
                            "  {elem_ptr} = getelementptr inbounds %ArchxStruct_{sname}, ptr {data_ptr}, i64 {idx_val}"
                        );
                        return self.emit_method_invoke(&sig, &elem_ptr, args, span, out);
                    }
                }
            }

            // In-place mutating method on a dictionary value (`hello["data"].append("fast")`):
            if matches!(method, "append" | "pop" | "add" | "remove" | "discard" | "clear") {
                if let ExprKind::Var(dname) = &arr_expr.kind {
                    if let Some(dentry) = self.lookup_var(dname).cloned() {
                        if let Type::Dict(k_ty, v_ty) = &dentry.ty {
                            if **v_ty == Type::Any {
                                let (_, d_val) = self.eval_expr(arr_expr, out)?;
                                self.used_dict_rt = true;
                                self.used_key_fail = true;
                                let fam = Self::dict_family_suffix(k_ty);
                                let (kir, kval) = self.eval_key_for_dict(k_ty, idx_expr, out)?;
                                let didx = self.next_tmp();
                                let _ = writeln!(
                                    out,
                                    "  {didx} = call fastcc i64 @archx_dict_lookup_{fam}(i64 {d_val}, {kir} {kval})"
                                );
                                let ok = self.next_tmp();
                                let _ = writeln!(out, "  {ok} = icmp sge i64 {didx}, 0");
                                let ok_lbl = self.fresh_label("dm.ok");
                                let miss_lbl = self.fresh_label("dm.miss");
                                self.emit_cond_br(&ok, &ok_lbl, &miss_lbl, out);
                                self.start_block(&miss_lbl, out);
                                if self.is_compat() {
                                    self.emit_raise_key_error(k_ty, &kval, out)?;
                                } else {
                                    let _ = writeln!(out, "  call void @archx_key_fail()");
                                    let _ = writeln!(out, "  unreachable");
                                }
                                self.start_block(&ok_lbl, out);
                                let borrowed = self.next_tmp();
                                let raw = self.next_tmp();
                                let _ = writeln!(out, "  {raw} = and i64 {d_val}, -4");
                                let hdr = self.next_tmp();
                                let _ = writeln!(out, "  {hdr} = inttoptr i64 {raw} to ptr");
                                let vg = self.next_tmp();
                                let _ = writeln!(
                                    out,
                                    "  {vg} = getelementptr inbounds %ArchxDictHdr, ptr {hdr}, i32 0, i32 6"
                                );
                                let vp = self.next_tmp();
                                let _ = writeln!(out, "  {vp} = load ptr, ptr {vg}, align 8");
                                let vep = self.next_tmp();
                                let _ = writeln!(
                                    out,
                                    "  {vep} = getelementptr inbounds %ArchxAny, ptr {vp}, i64 {didx}"
                                );
                                let _ = writeln!(
                                    out,
                                    "  {borrowed} = load %ArchxAny, ptr {vep}, align 8"
                                );
                                return self.gen_any_method(&borrowed, method, args, span, out);
                            }
                        }
                    }
                }
            }
        }

        // 2b. Mutating method on a nested place (`self.items.append(x)`, `groups[k].append(v)`):
        // value semantics require modifying an owned copy and writing it back to the parent.
        if self.method_target_needs_writeback(target, method) {
            return self.gen_lvalue_method_writeback(target, method, args, span, out);
        }

        // 3. Evaluate receiver by value:
        let (target_ty, target_val) = self.eval_expr(target, out)?;
        match &target_ty {
            Type::Str => self.gen_str_method(&target_val, method, args, span, out),
            Type::Dict(k_ty, v_ty) => {
                self.gen_dict_method(k_ty, v_ty, &target_val, method, args, span, out)
            }
            Type::Set(elem_ty) => {
                self.gen_set_method(elem_ty, &target_val, method, args, span, out)
            }
            Type::Any => self.gen_any_method(&target_val, method, args, span, out),
            Type::Struct(sname) if self.hierarchy.is_boxed(sname) => {
                self.gen_boxed_method_dispatch(sname, &target_val, method, args, span, out)
            }
            Type::Struct(sname) => {
                let sig = self
                    .methods
                    .get(&(sname.clone(), method.to_string()))
                    .cloned()
                    .ok_or_else(|| {
                        Diagnostic::new(
                            format!("class/struct `{sname}` has no method `{method}`"),
                            span,
                        )
                    })?;
                if sig.self_by_ptr {
                    let tslot = self.next_slot(&format!("tmp.self.{sname}"));
                    let ty_ir = ir_type(&target_ty);
                    let _ = writeln!(self.allocas, "  {tslot} = alloca {ty_ir}, align 8");
                    let _ = writeln!(out, "  store {ty_ir} {target_val}, ptr {tslot}, align 8");
                    self.emit_method_invoke(&sig, &tslot, args, span, out)
                } else {
                    self.emit_method_invoke(&sig, &target_val, args, span, out)
                }
            }
            Type::Array(_) => Err(Diagnostic::new(
                format!(
                    "list method `{method}` requires a local list variable (e.g. `xs.{method}(...)`)"
                ),
                span,
            )),
            other => Err(Diagnostic::new(
                format!("type `{}` has no method `{method}`", other.name()),
                span,
            )),
        }
    }

    /// AX-052: dispatch a method call on a boxed class handle or trait handle. Uses a direct
    /// `fastcc` call when the hierarchy proves a single implementation, otherwise loads the
    /// receiver object's vtable slot (the descriptor header travels with the object, so the
    /// dynamic class selects the override at runtime).
    fn gen_boxed_method_dispatch(
        &mut self,
        sname: &str,
        handle: &str,
        method: &str,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        let (owner, sig) = self.resolve_method_sig(sname, method).ok_or_else(|| {
            Diagnostic::new(
                format!("class/struct `{sname}` has no method `{method}`"),
                span,
            )
        })?;
        let padded = pad_method_args(&sig, args, span)?;
        let args: &[Expr] = &padded;
        if args.len() != sig.params.len() {
            return Err(Diagnostic::new(
                format!(
                    "method expects {} argument{}, but {} {} supplied",
                    sig.params.len(),
                    if sig.params.len() == 1 { "" } else { "s" },
                    args.len(),
                    if args.len() == 1 { "was" } else { "were" }
                ),
                span,
            ));
        }
        let arg_vals = self.eval_method_arg_values(&sig.params, args, out)?;
        let obj = self.emit_handle_to_obj(sname, handle, out);
        let direct = if method == "__init__" {
            Some(owner.clone())
        } else {
            self.hierarchy
                .direct_methods
                .get(&(sname.to_string(), method.to_string()))
                .cloned()
        };
        let callee = if let Some(owner) = &direct {
            mangle_method(&self.module, owner, method)
        } else {
            self.emit_vtable_load(&obj, method, out)
        };
        if sig.ret.is_none() {
            let mut call = format!("  call fastcc void {callee}(ptr {obj}");
            for (ty, val) in &arg_vals {
                let _ = write!(call, ", {} {}", ir_type(ty), val);
            }
            call.push_str(")\n");
            out.push_str(&call);
            self.emit_exc_check(span.line, out);
            return Ok((Type::Void, String::new()));
        }
        let reg = self.next_tmp();
        let ret_ir = ir_ret_type(sig.ret.as_ref());
        let mut call = format!("  {reg} = call fastcc {ret_ir} {callee}(ptr {obj}");
        for (ty, val) in &arg_vals {
            let _ = write!(call, ", {} {}", ir_type(ty), val);
        }
        call.push_str(")\n");
        out.push_str(&call);
        self.emit_exc_check(span.line, out);
        let ret_ty = sig.ret.clone().unwrap();
        if self.type_needs_drop(&ret_ty) {
            self.stmt_temps.push(TempDrop {
                val: reg.clone(),
                ty: ret_ty.clone(),
            });
        }
        Ok((ret_ty, reg))
    }

    /// AX-052: `super().method(...)` in the method of a derived class. Single inheritance means
    /// the next implementation is the one resolved from the immediate base class; the call is
    /// direct and passes the same object pointer (base fields share the object prefix).
    fn gen_super_call(
        &mut self,
        method: &str,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        let Some(cls) = self.current_class.clone() else {
            return Err(Diagnostic::new(
                "`super()` is only valid inside a class method",
                span,
            ));
        };
        let Some(base) = self.hierarchy.base_class(&cls).map(|s| s.to_string()) else {
            return Err(Diagnostic::new(
                format!("`super()` used in `{cls}`, which has no base class"),
                span,
            ));
        };
        let Some((owner, sig)) = self.resolve_method_sig(&base, method) else {
            return Err(Diagnostic::new(
                format!("base class `{base}` has no method `{method}`"),
                span,
            ));
        };
        let padded = pad_method_args(&sig, args, span)?;
        let args: &[Expr] = &padded;
        if args.len() != sig.params.len() {
            return Err(Diagnostic::new(
                format!(
                    "method expects {} argument{}, but {} {} supplied",
                    sig.params.len(),
                    if sig.params.len() == 1 { "" } else { "s" },
                    args.len(),
                    if args.len() == 1 { "was" } else { "were" }
                ),
                span,
            ));
        }
        let arg_vals = self.eval_method_arg_values(&sig.params, args, out)?;
        let entry = self.lookup_var("self").cloned().ok_or_else(|| {
            Diagnostic::new("`super()` requires an enclosing method with `self`", span)
        })?;
        let handle = match &entry.storage {
            VarStorage::Slot(ptr) => {
                let h = self.next_tmp();
                let _ = writeln!(out, "  {h} = load %ArchxStruct_{cls}, ptr {ptr}, align 8");
                h
            }
            VarStorage::Imm(v) => v.clone(),
            VarStorage::Soa { .. } => {
                return Err(Diagnostic::new(
                    "internal error: boxed `self` lost its handle storage",
                    span,
                ))
            }
        };
        let obj = self.emit_handle_to_obj(&cls, &handle, out);
        let callee = mangle_method(&self.module, &owner, method);
        if sig.ret.is_none() {
            let mut call = format!("  call fastcc void {callee}(ptr {obj}");
            for (ty, val) in &arg_vals {
                let _ = write!(call, ", {} {}", ir_type(ty), val);
            }
            call.push_str(")\n");
            out.push_str(&call);
            self.emit_exc_check(span.line, out);
            return Ok((Type::Void, String::new()));
        }
        let reg = self.next_tmp();
        let ret_ir = ir_ret_type(sig.ret.as_ref());
        let mut call = format!("  {reg} = call fastcc {ret_ir} {callee}(ptr {obj}");
        for (ty, val) in &arg_vals {
            let _ = write!(call, ", {} {}", ir_type(ty), val);
        }
        call.push_str(")\n");
        out.push_str(&call);
        self.emit_exc_check(span.line, out);
        let ret_ty = sig.ret.clone().unwrap();
        if self.type_needs_drop(&ret_ty) {
            self.stmt_temps.push(TempDrop {
                val: reg.clone(),
                ty: ret_ty.clone(),
            });
        }
        Ok((ret_ty, reg))
    }

    fn emit_method_invoke(
        &mut self,
        sig: &MethodSig,
        self_arg: &str,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        let padded = pad_method_args(sig, args, span)?;
        let args: &[Expr] = &padded;
        if args.len() != sig.params.len() {
            return Err(Diagnostic::new(
                format!(
                    "method expects {} argument{}, but {} {} supplied",
                    sig.params.len(),
                    if sig.params.len() == 1 { "" } else { "s" },
                    args.len(),
                    if args.len() == 1 { "was" } else { "were" }
                ),
                span,
            ));
        }

        let mut arg_vals = Vec::with_capacity(args.len());
        for (i, arg) in args.iter().enumerate() {
            if sig.params[i] == Type::Any {
                let aval = self.eval_expr_as_any(arg, out)?;
                arg_vals.push((Type::Any, aval));
                continue;
            }
            let (ty, val) = self.eval_expr_typed(arg, Some(&sig.params[i]), out)?;
            let coerced = if ty == sig.params[i] {
                val
            } else if ty == Type::Any {
                self.emit_unbox_any(&sig.params[i], &val, arg.span, out)?
            } else {
                return Err(Diagnostic::new(
                    format!(
                        "method argument {} expects `{}`, found `{}`",
                        i + 1,
                        sig.params[i].name(),
                        ty.name()
                    ),
                    arg.span,
                ));
            };
            arg_vals.push((sig.params[i].clone(), coerced));
        }

        let self_prefix = if sig.self_by_ptr {
            format!("ptr {self_arg}")
        } else {
            let sty = sig.ir_name.splitn(4, '_').collect::<Vec<_>>();
            let _ = sty;
            // Reconstruct struct IR type from caller context:
            let sname = extract_struct_from_mangled(&sig.ir_name);
            format!("%ArchxStruct_{sname} {self_arg}")
        };

        if sig.ret.is_none() {
            let mut call = format!("  call fastcc void {}({self_prefix}", sig.ir_name);
            for (ty, val) in &arg_vals {
                let _ = write!(call, ", {} {}", ir_type(ty), val);
            }
            call.push_str(")\n");
            out.push_str(&call);
            self.emit_exc_check(span.line, out);
            return Ok((Type::Void, String::new()));
        }

        let reg = self.next_tmp();
        let ret_ir = ir_ret_type(sig.ret.as_ref());
        let mut call = format!("  {reg} = call fastcc {ret_ir} {}({self_prefix}", sig.ir_name);
        for (ty, val) in &arg_vals {
            let _ = write!(call, ", {} {}", ir_type(ty), val);
        }
        call.push_str(")\n");
        out.push_str(&call);
        self.emit_exc_check(span.line, out);

        let ret_ty = sig.ret.clone().unwrap();
        if self.type_needs_drop(&ret_ty) {
            self.stmt_temps.push(TempDrop {
                val: reg.clone(),
                ty: ret_ty.clone(),
            });
        }
        Ok((ret_ty, reg))
    }

    /// `xs.m(k=...)` — method calls carrying keyword arguments (`xs.sort(key=..., reverse=...)`).
    pub(super) fn gen_method_call_kw(
        &mut self,
        target: &Expr,
        method: &str,
        pos_args: &[Expr],
        kw_args: &[(String, Expr, Span)],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        // AX-052: `super().method(k=...)` / `super().__init__(k=...)` uses the base method's
        // declared parameter names and defaults, then lowers through the positional direct call.
        if let ExprKind::Call { name, args } = &target.kind {
            if name == "super" && args.is_empty() {
                let Some(cls) = self.current_class.clone() else {
                    return Err(Diagnostic::new(
                        "`super()` is only valid inside a class method",
                        span,
                    ));
                };
                let Some(base) = self.hierarchy.base_class(&cls).map(|s| s.to_string()) else {
                    return Err(Diagnostic::new(
                        format!("`super()` used in `{cls}`, which has no base class"),
                        span,
                    ));
                };
                let Some((_owner, sig)) = self.resolve_method_sig(&base, method) else {
                    return Err(Diagnostic::new(
                        format!("base class `{base}` has no method `{method}`"),
                        span,
                    ));
                };
                let ordered = bind_method_args(&sig, pos_args, kw_args, span)?;
                return self.gen_super_call(method, &ordered, span, out);
            }
        }
        if let ExprKind::Var(vname) = &target.kind {
            if let Some(entry) = self.lookup_var(vname).cloned() {
                if let Type::Array(_) = &entry.ty {
                    return match method {
                        "sort" => self.gen_list_sort(target, pos_args, kw_args, span, out),
                        other => Err(Diagnostic::new(
                            format!(
                                "`{}` has no method `{other}` accepting keyword arguments",
                                entry.ty.name()
                            ),
                            span,
                        )),
                    };
                }
                if let Type::Struct(sname) = &entry.ty {
                    let (_, sig) = self.resolve_method_sig(sname, method).ok_or_else(|| {
                        Diagnostic::new(
                            format!("class/struct `{sname}` has no method `{method}`"),
                            span,
                        )
                    })?;
                    let ordered = bind_method_args(&sig, pos_args, kw_args, span)?;
                    return self.gen_method_call(target, method, &ordered, span, out);
                }
            }
        }
        Err(Diagnostic::new(
            format!("`{method}()` does not accept keyword arguments here"),
            span,
        ))
    }

    pub(super) fn gen_any_method(
        &mut self,
        any_val: &str,
        method: &str,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        // A user class method (boxed object, tag 12) may share a name with a built-in dynamic
        // method (`get`, `pop`, `append`, string methods, ...). When the program declares such a
        // method on a boxed class, dispatch on the runtime tag: tag 12 goes to the class method,
        // otherwise the built-in container/string method handles the value.
        const COLLIDING: &[&str] = &[
            "append", "get", "keys", "values", "pop", "add", "remove", "discard", "strip",
            "upper", "lower", "startswith", "endswith", "find", "replace", "split",
        ];
        let has_user_method = COLLIDING.contains(&method) && {
            let classes: Vec<String> = self
                .structs
                .keys()
                .filter(|n| self.hierarchy.is_boxed(n) && !self.hierarchy.is_trait(n))
                .cloned()
                .collect();
            classes
                .iter()
                .any(|c| self.resolve_method_sig(c, method).is_some())
        };
        if !has_user_method {
            return self.gen_any_method_builtin(any_val, method, args, span, out);
        }
        self.mark_runtime_type(&Type::Any);
        self.used_any_rt = true;
        let tag = self.next_tmp();
        let _ = writeln!(out, "  {tag} = extractvalue %ArchxAny {any_val}, 0");
        let w1 = self.next_tmp();
        let _ = writeln!(out, "  {w1} = extractvalue %ArchxAny {any_val}, 1");
        let is12 = self.next_tmp();
        let _ = writeln!(out, "  {is12} = icmp eq i64 {tag}, 12");
        let user_lbl = self.fresh_label("anym.user");
        let done_lbl = self.fresh_label("anym.done");
        let builtin_possible = match method {
            "get" => (1..=2).contains(&args.len()),
            "keys" | "values" | "upper" | "lower" => args.is_empty(),
            "append" | "add" | "remove" | "discard" => args.len() == 1,
            "pop" | "strip" => args.len() <= 1,
            "startswith" | "endswith" => (1..=2).contains(&args.len()),
            "find" => (1..=3).contains(&args.len()),
            "replace" => (2..=3).contains(&args.len()),
            "split" => args.len() <= 2,
            _ => true,
        };
        let slot = self.next_slot("anym.res");
        let _ = writeln!(self.allocas, "  {slot} = alloca %ArchxAny, align 8");
        let _ = writeln!(
            out,
            "  store %ArchxAny zeroinitializer, ptr {slot}, align 8"
        );
        if builtin_possible {
            let builtin_lbl = self.fresh_label("anym.builtin");
            self.emit_cond_br(&is12, &user_lbl, &builtin_lbl, out);
            self.start_block(&user_lbl, out);
            let (uty, uval) =
                self.gen_any_user_method(&tag, &w1, method, args, span, out)?;
            let unew = self.store_any_result_for_merge(&uty, &uval, span, out)?;
            let _ = writeln!(out, "  store %ArchxAny {unew}, ptr {slot}, align 8");
            self.emit_br(&done_lbl, out);
            self.start_block(&builtin_lbl, out);
            let (bty, bval) = self.gen_any_method_builtin(any_val, method, args, span, out)?;
            let bnew = self.store_any_result_for_merge(&bty, &bval, span, out)?;
            let _ = writeln!(out, "  store %ArchxAny {bnew}, ptr {slot}, align 8");
            self.emit_br(&done_lbl, out);
        } else {
            let fail_lbl = self.fresh_label("anym.fail");
            self.emit_cond_br(&is12, &user_lbl, &fail_lbl, out);
            self.start_block(&user_lbl, out);
            let (uty, uval) =
                self.gen_any_user_method(&tag, &w1, method, args, span, out)?;
            let unew = self.store_any_result_for_merge(&uty, &uval, span, out)?;
            let _ = writeln!(out, "  store %ArchxAny {unew}, ptr {slot}, align 8");
            self.emit_br(&done_lbl, out);
            self.start_block(&fail_lbl, out);
            self.emit_dynamic_type_fail(
                &format!("dynamic `any` value has no supported method `{method}`"),
                span,
                out,
            );
        }
        self.start_block(&done_lbl, out);
        let loaded = self.next_tmp();
        let _ = writeln!(out, "  {loaded} = load %ArchxAny, ptr {slot}, align 8");
        self.stmt_temps.push(TempDrop {
            val: loaded.clone(),
            ty: Type::Any,
        });
        Ok((Type::Any, loaded))
    }

    /// Moves/boxes a branch result into the `%ArchxAny` merge slot used by the tag-dispatched
    /// colliding-method path. `Void` becomes `None`; `Any` is claimed or cloned; concrete types
    /// are boxed with the normal owned-value path.
    fn store_any_result_for_merge(
        &mut self,
        ty: &Type,
        val: &str,
        span: Span,
        out: &mut String,
    ) -> Result<String> {
        if *ty == Type::Void {
            return Ok("zeroinitializer".to_string());
        }
        if *ty == Type::Any {
            if self.claim_stmt_temp(val) {
                return Ok(val.to_string());
            }
            return Ok(self.emit_clone_value(&Type::Any, val, out));
        }
        self.emit_box_any_owned(ty, val, span, out)
    }

    fn gen_any_method_builtin(
        &mut self,
        any_val: &str,
        method: &str,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        self.mark_runtime_type(&Type::Any);
        self.used_any_rt = true;
        let tag = self.next_tmp();
        let _ = writeln!(out, "  {tag} = extractvalue %ArchxAny {any_val}, 0");
        let w1 = self.next_tmp();
        let _ = writeln!(out, "  {w1} = extractvalue %ArchxAny {any_val}, 1");

        match method {
            "append" => {
                if args.len() != 1 {
                    return Err(Diagnostic::new(
                        "`list.append()` takes exactly 1 argument",
                        span,
                    ));
                }
                let ok = self.next_tmp();
                let _ = writeln!(out, "  {ok} = icmp eq i64 {tag}, 5");
                self.emit_type_guard(&ok, "`.append()` requires a `list` value", span, out);
                let item = self.eval_owned_for_slot(&Type::Any, &args[0], out)?;
                let raw = self.next_tmp();
                let _ = writeln!(out, "  {raw} = and i64 {w1}, -4");
                let cell = self.next_tmp();
                let _ = writeln!(out, "  {cell} = inttoptr i64 {raw} to ptr");
                let vec = self.next_tmp();
                let _ = writeln!(out, "  {vec} = load %ArchxVec, ptr {cell}, align 8");
                let len = self.next_tmp();
                let _ = writeln!(out, "  {len} = extractvalue %ArchxVec {vec}, 0");
                let cap = self.next_tmp();
                let _ = writeln!(out, "  {cap} = extractvalue %ArchxVec {vec}, 1");
                let data = self.next_tmp();
                let _ = writeln!(out, "  {data} = extractvalue %ArchxVec {vec}, 2");

                let is_reg = self.next_tmp();
                let _ = writeln!(out, "  {is_reg} = icmp slt i64 {cap}, 0");
                let neg_c = self.next_tmp();
                self.emit_proven_arith(
                    out, &neg_c, "sub", "nsw", "0", &cap,
                    Proof::range(-MAX_ARRAY_LEN, MAX_ARRAY_LEN),
                    "ArchxVec capacity is in [-MAX_ARRAY_LEN, MAX_ARRAY_LEN]; negating a region marker or heap capacity fits i64",
                );
                let eff_cap = self.next_tmp();
                let _ = writeln!(out, "  {eff_cap} = select i1 {is_reg}, i64 {neg_c}, i64 {cap}");
                let full = self.next_tmp();
                let _ = writeln!(out, "  {full} = icmp sge i64 {len}, {eff_cap}");
                let grow_lbl = self.fresh_label("aapp.grow");
                let store_lbl = self.fresh_label("aapp.store");
                let keep_lbl = self.fresh_label("aapp.keep");
                self.emit_cond_br(&full, &grow_lbl, &keep_lbl, out);

                self.start_block(&keep_lbl, out);
                self.emit_br(&store_lbl, out);

                self.start_block(&grow_lbl, out);
                let z = self.next_tmp();
                let _ = writeln!(out, "  {z} = icmp eq i64 {eff_cap}, 0");
                let dbl = self.next_tmp();
                let _ = writeln!(out, "  {dbl} = shl i64 {eff_cap}, 1");
                let ncap = self.next_tmp();
                let _ = writeln!(out, "  {ncap} = select i1 {z}, i64 4, i64 {dbl}");
                let nbytes = self.emit_elem_bytes_val_mul(&ncap, "24", out);
                let ndata = self.emit_checked_malloc(&nbytes, out);
                let has_old = self.next_tmp();
                let _ = writeln!(out, "  {has_old} = icmp sgt i64 {len}, 0");
                let cp_lbl = self.fresh_label("aapp.cp");
                let fr_lbl = self.fresh_label("aapp.fr");
                let gr_done = self.fresh_label("aapp.gdone");
                self.emit_cond_br(&has_old, &cp_lbl, &fr_lbl, out);
                self.start_block(&cp_lbl, out);
                let obytes = self.next_tmp();
                let _ = writeln!(out, "  {obytes} = mul i64 {len}, 24");
                self.used_memcpy = true;
                let _ = writeln!(
                    out,
                    "  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 8 {ndata}, ptr nonnull align 8 {data}, i64 {obytes}, i1 false)"
                );
                self.emit_br(&fr_lbl, out);
                self.start_block(&fr_lbl, out);
                let was_heap = self.next_tmp();
                let _ = writeln!(out, "  {was_heap} = icmp sgt i64 {cap}, 0");
                let do_fr = self.fresh_label("aapp.dofr");
                self.emit_cond_br(&was_heap, &do_fr, &gr_done, out);
                self.start_block(&do_fr, out);
                self.used_free = true;
                let _ = writeln!(out, "  call void @free(ptr {data})");
                self.emit_br(&gr_done, out);
                self.start_block(&gr_done, out);
                self.emit_br(&store_lbl, out);

                self.start_block(&store_lbl, out);
                let d_phi = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {d_phi} = phi ptr [ {data}, %{keep_lbl} ], [ {ndata}, %{gr_done} ]"
                );
                let c_phi = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {c_phi} = phi i64 [ {cap}, %{keep_lbl} ], [ {ncap}, %{gr_done} ]"
                );
                let ep = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {ep} = getelementptr inbounds %ArchxAny, ptr {d_phi}, i64 {len}"
                );
                let _ = writeln!(out, "  store %ArchxAny {item}, ptr {ep}, align 8");
                let nlen = self.next_tmp();
                self.emit_proven_arith(
                    out, &nlen, "add", "nuw nsw", &len, "1",
                    Proof::loop_bound("vec.len", "MAX_ARRAY_LEN"),
                    "live ArchxVec length is bounded by MAX_ARRAY_LEN (2^47); len + 1 is non-negative and fits i64",
                );
                let nvec = self.build_vec_val(&nlen, &c_phi, &d_phi, out);
                let _ = writeln!(out, "  store %ArchxVec {nvec}, ptr {cell}, align 8");
                Ok((Type::Void, String::new()))
            }
            "get" | "keys" | "values" => {
                let ok = self.next_tmp();
                let _ = writeln!(out, "  {ok} = icmp eq i64 {tag}, 6");
                self.emit_type_guard(&ok, "dict method called on non-dict dynamic value", span, out);
                self.gen_dict_method(&Type::Any, &Type::Any, &w1, method, args, span, out)
            }
            "pop" if !args.is_empty() => {
                let ok = self.next_tmp();
                let _ = writeln!(out, "  {ok} = icmp eq i64 {tag}, 6");
                self.emit_type_guard(&ok, "`dict.pop(k)` requires a `dict` value", span, out);
                self.gen_dict_method(&Type::Any, &Type::Any, &w1, "pop", args, span, out)
            }
            "pop" => {
                let ok = self.next_tmp();
                let _ = writeln!(out, "  {ok} = icmp eq i64 {tag}, 5");
                self.emit_type_guard(&ok, "`list.pop()` requires a `list` value", span, out);
                self.used_pop_empty_fail = true;
                let raw = self.next_tmp();
                let _ = writeln!(out, "  {raw} = and i64 {w1}, -4");
                let cell = self.next_tmp();
                let _ = writeln!(out, "  {cell} = inttoptr i64 {raw} to ptr");
                let vec = self.next_tmp();
                let _ = writeln!(out, "  {vec} = load %ArchxVec, ptr {cell}, align 8");
                let len = self.next_tmp();
                let _ = writeln!(out, "  {len} = extractvalue %ArchxVec {vec}, 0");
                let empty = self.next_tmp();
                let _ = writeln!(out, "  {empty} = icmp sle i64 {len}, 0");
                let fail_lbl = self.fresh_label("apop.empty");
                let ok_lbl = self.fresh_label("apop.ok");
                self.emit_cond_br(&empty, &fail_lbl, &ok_lbl, out);
                self.start_block(&fail_lbl, out);
                if self.is_compat() {
                    self.emit_raise_builtin(crate::exceptions::INDEX_ERROR, "pop from empty list", out);
                } else {
                    let _ = writeln!(out, "  call void @archx_pop_empty_fail()");
                    let _ = writeln!(out, "  unreachable");
                }
                self.start_block(&ok_lbl, out);
                let nlen = self.next_tmp();
                self.emit_proven_arith(
                    out, &nlen, "sub", "nsw", &len, "1",
                    Proof::range(1, MAX_ARRAY_LEN),
                    "any-list pop's empty-check branch guarantees len > 0 and live lengths are <= MAX_ARRAY_LEN; len - 1 fits i64",
                );
                let data = self.next_tmp();
                let _ = writeln!(out, "  {data} = extractvalue %ArchxVec {vec}, 2");
                let ep = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {ep} = getelementptr inbounds %ArchxAny, ptr {data}, i64 {nlen}"
                );
                let ev = self.next_tmp();
                let _ = writeln!(out, "  {ev} = load %ArchxAny, ptr {ep}, align 8");
                let vec2 = self.next_tmp();
                let _ = writeln!(out, "  {vec2} = insertvalue %ArchxVec {vec}, i64 {nlen}, 0");
                let _ = writeln!(out, "  store %ArchxVec {vec2}, ptr {cell}, align 8");
                self.stmt_temps.push(TempDrop {
                    val: ev.clone(),
                    ty: Type::Any,
                });
                Ok((Type::Any, ev))
            }
            "send" => {
                if args.len() != 1 {
                    return Err(Diagnostic::new(
                        "generator `.send()` takes exactly 1 argument",
                        span,
                    ));
                }
                let sent = self.eval_expr_as_any(&args[0], out)?;
                self.emit_gen_send_value(any_val, &sent, span, out)
            }
            "__next__" => {
                if !args.is_empty() {
                    return Err(Diagnostic::new(
                        "generator `.__next__()` takes no arguments",
                        span,
                    ));
                }
                self.emit_gen_next_value(any_val, None, span, out)
            }
            "add" | "remove" | "discard" => {
                let ok = self.next_tmp();
                let _ = writeln!(out, "  {ok} = icmp eq i64 {tag}, 7");
                self.emit_type_guard(&ok, "set method called on non-set dynamic value", span, out);
                self.gen_set_method(&Type::Any, &w1, method, args, span, out)
            }
            "strip" | "upper" | "lower" | "startswith" | "endswith" | "find" | "replace"
            | "split" => {
                let ok = self.next_tmp();
                let _ = writeln!(out, "  {ok} = icmp eq i64 {tag}, 4");
                self.emit_type_guard(&ok, "string method called on non-str dynamic value", span, out);
                let w2 = self.next_tmp();
                let _ = writeln!(out, "  {w2} = extractvalue %ArchxAny {any_val}, 2");
                let s0 = self.next_tmp();
                let _ = writeln!(out, "  {s0} = insertvalue %ArchxStr poison, i64 {w1}, 0");
                let s1 = self.next_tmp();
                let _ = writeln!(out, "  {s1} = insertvalue %ArchxStr {s0}, i64 {w2}, 1");
                self.gen_str_method(&s1, method, args, span, out)
            }
            other => self.gen_any_user_method(&tag, &w1, other, args, span, out),
        }
    }

    /// AX-052: dynamic dispatch of a user class method on a boxed `any` value (tag 12). Uses a
    /// direct call when every concrete boxed class resolves the method to the same owner;
    /// otherwise loads the receiver object's global virtual method slot. Argument/return types
    /// must be uniform across implementations (the trait/override ABI contract); `any`-typed
    /// compat methods satisfy that naturally.
    fn gen_any_user_method(
        &mut self,
        tag: &str,
        w1: &str,
        method: &str,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if !self.hierarchy.virtual_slots.contains_key(method) {
            return Err(Diagnostic::new(
                format!("dynamic `any` value has no supported method `{method}`"),
                span,
            ));
        }
        let mut boxed_classes: Vec<String> = self
            .structs
            .keys()
            .filter(|n| self.hierarchy.is_boxed(n) && !self.hierarchy.is_trait(n))
            .cloned()
            .collect();
        boxed_classes.sort();
        let mut ref_sig: Option<MethodSig> = None;
        let mut owners = std::collections::BTreeSet::new();
        let mut all_have = true;
        for c in &boxed_classes {
            match self.resolve_method_sig(c, method) {
                Some((owner, sig)) => {
                    match &ref_sig {
                        None => ref_sig = Some(sig),
                        Some(prev) => {
                            if prev.params != sig.params || prev.ret != sig.ret {
                                return Err(Diagnostic::new(
                                    format!(
                                        "dynamic call to `{method}` is ambiguous: classes with this method have incompatible signatures"
                                    ),
                                    span,
                                ));
                            }
                        }
                    }
                    owners.insert(owner);
                }
                None => {
                    all_have = false;
                }
            }
        }
        let Some(sig) = ref_sig else {
            return Err(Diagnostic::new(
                format!("dynamic `any` value has no supported method `{method}`"),
                span,
            ));
        };
        let padded = pad_method_args(&sig, args, span)?;
        let args: &[Expr] = &padded;
        if args.len() != sig.params.len() {
            return Err(Diagnostic::new(
                format!(
                    "method expects {} argument{}, but {} {} supplied",
                    sig.params.len(),
                    if sig.params.len() == 1 { "" } else { "s" },
                    args.len(),
                    if args.len() == 1 { "was" } else { "were" }
                ),
                span,
            ));
        }
        let is12 = self.next_tmp();
        let _ = writeln!(out, "  {is12} = icmp eq i64 {tag}, 12");
        self.emit_type_guard(
            &is12,
            &format!("dynamic `any` value has no supported method `{method}`"),
            span,
            out,
        );
        let raw = self.next_tmp();
        let _ = writeln!(out, "  {raw} = and i64 {w1}, -4");
        let cell = self.next_tmp();
        let _ = writeln!(out, "  {cell} = inttoptr i64 {raw} to ptr");
        let obj = self.next_tmp();
        let _ = writeln!(out, "  {obj} = load ptr, ptr {cell}, align 8");
        let arg_vals = self.eval_method_arg_values(&sig.params, args, out)?;
        let direct_owner = if all_have && owners.len() == 1 {
            owners.into_iter().next()
        } else {
            None
        };
        let indirect_fp = if direct_owner.is_none() {
            let fp = self.emit_vtable_load(&obj, method, out);
            let isnull = self.next_tmp();
            let _ = writeln!(out, "  {isnull} = icmp eq ptr {fp}, null");
            let ok = self.next_tmp();
            let _ = writeln!(out, "  {ok} = xor i1 {isnull}, true");
            self.emit_type_guard(
                &ok,
                &format!("dynamic `any` value has no supported method `{method}`"),
                span,
                out,
            );
            Some(fp)
        } else {
            None
        };
        let callee = if let Some(owner) = &direct_owner {
            mangle_method(&self.module, owner, method)
        } else {
            indirect_fp.clone().unwrap()
        };
        if sig.ret.is_none() {
            let mut call = format!("  call fastcc void {callee}(ptr {obj}");
            for (ty, val) in &arg_vals {
                let _ = write!(call, ", {} {}", ir_type(ty), val);
            }
            call.push_str(")\n");
            out.push_str(&call);
            self.emit_exc_check(span.line, out);
            return Ok((Type::Void, String::new()));
        }
        let reg = self.next_tmp();
        let ret_ir = ir_ret_type(sig.ret.as_ref());
        let mut call = format!("  {reg} = call fastcc {ret_ir} {callee}(ptr {obj}");
        for (ty, val) in &arg_vals {
            let _ = write!(call, ", {} {}", ir_type(ty), val);
        }
        call.push_str(")\n");
        out.push_str(&call);
        self.emit_exc_check(span.line, out);
        let ret_ty = sig.ret.clone().unwrap();
        if ret_ty == Type::Any {
            self.stmt_temps.push(TempDrop {
                val: reg.clone(),
                ty: Type::Any,
            });
            return Ok((Type::Any, reg));
        }
        if self.type_needs_drop(&ret_ty) {
            self.stmt_temps.push(TempDrop {
                val: reg.clone(),
                ty: ret_ty.clone(),
            });
        }
        let boxed = self.emit_box_any_owned(&ret_ty, &reg, span, out)?;
        self.stmt_temps.push(TempDrop {
            val: boxed.clone(),
            ty: Type::Any,
        });
        Ok((Type::Any, boxed))
    }
}

/// Pads omitted trailing method arguments from declared defaults before arity validation.
fn pad_method_args(sig: &MethodSig, args: &[Expr], _span: Span) -> Result<Vec<Expr>> {
    if args.len() >= sig.params.len() {
        return Ok(args.to_vec());
    }
    let mut out = args.to_vec();
    for i in args.len()..sig.params.len() {
        match sig.defaults.get(i).cloned().flatten() {
            Some(d) => out.push(d),
            None => break,
        }
    }
    Ok(out)
}

/// Binds positional + keyword arguments to a method signature's declared parameter names and
/// defaults, returning the positional expression list for the normal call path. (AX-052)
fn bind_method_args(
    sig: &MethodSig,
    pos_args: &[Expr],
    kw_args: &[(String, Expr, Span)],
    span: Span,
) -> Result<Vec<Expr>> {
    let mut slots: Vec<Option<Expr>> = vec![None; sig.params.len()];
    if pos_args.len() > sig.params.len() {
        return Err(Diagnostic::new(
            format!(
                "method expects {} argument(s), but {} were supplied",
                sig.params.len(),
                pos_args.len()
            ),
            span,
        ));
    }
    for (i, a) in pos_args.iter().enumerate() {
        slots[i] = Some(a.clone());
    }
    let mut seen = std::collections::HashSet::new();
    for (kw, val, kspan) in kw_args {
        if !seen.insert(kw.as_str()) {
            return Err(Diagnostic::new(
                format!("duplicate keyword argument `{kw}`"),
                *kspan,
            ));
        }
        let Some(idx) = sig.param_names.iter().position(|p| p == kw) else {
            return Err(Diagnostic::new(
                format!("method has no parameter named `{kw}`"),
                *kspan,
            ));
        };
        if slots[idx].is_some() {
            return Err(Diagnostic::new(
                format!("method got multiple values for parameter `{kw}`"),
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
                    format!("method is missing a value for parameter `{}`", sig.param_names[i]),
                    span,
                ))
            }
        }
    }
    Ok(ordered)
}

pub(super) fn extract_struct_from_mangled(ir_name: &str) -> &str {
    // Format: `@archx_method_{module...}_{len}_{StructName}_{len}_{MethodName}` with every
    // segment length-prefixed (AX-031), so the struct name is the second-to-last segment.
    let rest = ir_name
        .strip_prefix("@archx_method_")
        .expect("valid method symbol");
    let mut segments = Vec::new();
    let mut cursor = rest;
    while !cursor.is_empty() {
        let (len_str, after_len) = cursor.split_once('_').expect("length prefix");
        let len: usize = len_str.parse().expect("valid segment length");
        let (segment, tail) = after_len.split_at(len);
        segments.push(segment);
        cursor = tail.strip_prefix('_').unwrap_or("");
    }
    segments[segments.len() - 2]
}
