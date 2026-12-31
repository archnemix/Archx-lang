//! Planar SIMD `dict[K, V]` and `set[T]` lowering: key-plane sizing and storage, literal
//! construction, indexing, methods, set algebra, and deletion. Slicing (`xs[a:b:c]`) lives in
//! `slicing.rs`.
use std::fmt::Write as _;

use crate::ast::*;
use crate::diag::{Diagnostic, Result, Span};

use super::*;

impl Codegen {
    pub(super) fn dict_key_kind_and_size(k_ty: &Type) -> (u8, i64) {
        match k_ty {
            Type::Int | Type::Bool => (0, 8),
            Type::Str => (1, 16),
            Type::Any => (2, 24),
            // AX-027: arbitrary-precision keys get their own family (%ArchxBig key storage).
            Type::BigInt => (3, 16),
            _ => unreachable!("unhashable dict key type: {:?}", k_ty),
        }
    }

    /// Record that the module emits a dict/set probe for this key type, so the runtime emits exactly
    /// the typed families that are called and nothing more (AX-020). The `any` family stays gated on
    /// `used_any_rt` wholesale: a module dynamic enough for `any` keys pays for the whole family.
    pub(super) fn mark_dict_upsert(&mut self, k_ty: &Type) {
        match Self::dict_family_suffix(k_ty) {
            "i64" => self.used_dict_i64_upsert = true,
            "str" => self.used_dict_str_upsert = true,
            "big" => self.used_bigint = true,
            _ => {}
        }
    }

    pub(super) fn mark_dict_lookup(&mut self, k_ty: &Type) {
        match Self::dict_family_suffix(k_ty) {
            "i64" => self.used_dict_i64_lookup = true,
            "str" => self.used_dict_str_lookup = true,
            "big" => self.used_bigint = true,
            _ => {}
        }
    }

    pub(super) fn mark_dict_find(&mut self, k_ty: &Type) {
        match Self::dict_family_suffix(k_ty) {
            "i64" => self.used_dict_i64_find = true,
            "str" => self.used_dict_str_find = true,
            "big" => self.used_bigint = true,
            _ => {}
        }
    }

    pub(super) fn dict_family_suffix(k_ty: &Type) -> &'static str {
        match k_ty {
            Type::Int | Type::Bool => "i64",
            Type::Str => "str",
            Type::Any => "any",
            Type::BigInt => "big",
            _ => unreachable!(),
        }
    }

    pub(super) fn dict_key_storage_ir(k_ty: &Type) -> &'static str {
        match k_ty {
            Type::Int | Type::Bool => "i64",
            Type::Str => "%ArchxStr",
            Type::Any => "%ArchxAny",
            Type::BigInt => "%ArchxBig",
            _ => unreachable!(),
        }
    }

    pub(super) fn dict_meta_word(k_ty: &Type, v_ty: Option<&Type>) -> i64 {
        let (kind, ksz) = Self::dict_key_kind_and_size(k_ty);
        let vsz: i64 = match v_ty {
            None => 0,
            Some(Type::Bool) => 1,
            Some(Type::Int | Type::Float | Type::Dict(_, _) | Type::Set(_)) => 8,
            Some(Type::Str | Type::BigInt) => 16,
            Some(Type::Array(_) | Type::Any) => 24,
            Some(_) => 0,
        };
        (kind as i64) | (ksz << 8) | (vsz << 32)
    }

    pub(super) fn emit_dict_meta_ssa(
        &mut self,
        k_ty: &Type,
        v_ty: Option<&Type>,
        out: &mut String,
    ) -> String {
        let (kind, ksz) = Self::dict_key_kind_and_size(k_ty);
        let low = (kind as i64) | (ksz << 8);
        let Some(vt) = v_ty else {
            return low.to_string();
        };
        let vsz = self.emit_elem_sizeof(vt, out);
        if let Ok(c_vsz) = vsz.parse::<i64>() {
            return (low | (c_vsz << 32)).to_string();
        }
        let sh = self.next_tmp();
        let _ = writeln!(out, "  {sh} = shl i64 {vsz}, 32");
        let m = self.next_tmp();
        let _ = writeln!(out, "  {m} = or i64 {sh}, {low}");
        m
    }

    pub(super) fn emit_load_dict_key(
        &mut self,
        k_ty: &Type,
        ptr_ssa: &str,
        out: &mut String,
    ) -> String {
        let store_ty = Self::dict_key_storage_ir(k_ty);
        let raw = self.next_tmp();
        let _ = writeln!(out, "  {raw} = load {store_ty}, ptr {ptr_ssa}, align 8");
        if *k_ty == Type::Bool {
            let b = self.next_tmp();
            let _ = writeln!(out, "  {b} = trunc i64 {raw} to i1");
            b
        } else {
            raw
        }
    }

    pub(super) fn eval_key_for_dict(
        &mut self,
        k_ty: &Type,
        key_expr: &Expr,
        out: &mut String,
    ) -> Result<(String, String)> {
        if *k_ty == Type::Any {
            let ka = self.eval_expr_as_any(key_expr, out)?;
            return Ok(("%ArchxAny".to_string(), ka));
        }
        let (actual_ty, val) = self.eval_expr_typed(key_expr, Some(k_ty), out)?;
        let coerced = if actual_ty == *k_ty {
            val
        } else if actual_ty == Type::Any {
            self.emit_unbox_any(k_ty, &val, key_expr.span, out)?
        } else if *k_ty == Type::Int && actual_ty == Type::BigInt {
            // AX-027: dict keys narrow like indices (a key that outgrows i64 traps
            // OverflowError-style; CPython would keep it big — documented gap).
            self.emit_bigint_narrow(&val, out)
        } else if *k_ty == Type::BigInt && actual_ty == Type::Int {
            // `d[8]` on a `dict[BigInt, V]`: widen the machine integer key into %ArchxBig.
            self.used_bigint = true;
            self.emit_bigint_pack_i64(&val, out)
        } else {
            return Err(Diagnostic::new(
                format!(
                    "key type mismatch: expected `{}`, found `{}`",
                    k_ty.name(),
                    actual_ty.name()
                ),
                key_expr.span,
            ));
        };
        if *k_ty == Type::Bool {
            let z = self.next_tmp();
            let _ = writeln!(out, "  {z} = zext i1 {coerced} to i64");
            Ok(("i64".to_string(), z))
        } else {
            Ok((Self::dict_key_storage_ir(k_ty).to_string(), coerced))
        }
    }

    pub(super) fn emit_new_empty_dict_or_set(
        &mut self,
        k_ty: &Type,
        v_ty: Option<&Type>,
        out: &mut String,
    ) -> String {
        self.used_dict_rt = true;
        self.mark_runtime_type(k_ty);
        if *k_ty == Type::BigInt || v_ty == Some(&Type::BigInt) {
            self.used_bigint = true;
        }
        if let Some(vt) = v_ty {
            self.mark_runtime_type(vt);
        }
        self.used_dict_type = true;
        if *k_ty == Type::Any || v_ty == Some(&Type::Any) {
            self.used_any_rt = true;
        }
        let meta = self.emit_dict_meta_ssa(k_ty, v_ty, out);
        let rarg = self.active_region_arg();
        let d = self.next_tmp();
        let _ = writeln!(
            out,
            "  {d} = call fastcc i64 @archx_dict_new(i64 {meta}, ptr {rarg})"
        );
        d
    }

    pub(super) fn emit_dict_len(&mut self, d_val: &str, out: &mut String) -> String {
        self.used_dict_type = true;
        let raw = self.next_tmp();
        let _ = writeln!(out, "  {raw} = and i64 {d_val}, -4");
        let is_z = self.next_tmp();
        let _ = writeln!(out, "  {is_z} = icmp eq i64 {raw}, 0");
        let z_lbl = self.fresh_label("dlen.zero");
        let ld_lbl = self.fresh_label("dlen.load");
        let done_lbl = self.fresh_label("dlen.done");
        self.emit_cond_br(&is_z, &z_lbl, &ld_lbl, out);
        self.start_block(&z_lbl, out);
        self.emit_br(&done_lbl, out);
        self.start_block(&ld_lbl, out);
        let hp = self.next_tmp();
        let _ = writeln!(out, "  {hp} = inttoptr i64 {raw} to ptr");
        let lv = self.next_tmp();
        let _ = writeln!(out, "  {lv} = load i64, ptr {hp}, align 8");
        self.emit_br(&done_lbl, out);
        self.start_block(&done_lbl, out);
        let phi = self.next_tmp();
        let _ = writeln!(
            out,
            "  {phi} = phi i64 [ 0, %{z_lbl} ], [ {lv}, %{ld_lbl} ]"
        );
        phi
    }

    // ---------------- Monomorphized RAII Drop & Clone ------------------------

    pub(super) fn ensure_dict_drop_helper(&mut self, k_ty: &Type, v_ty: Option<&Type>) -> String {
        self.used_dict_rt = true;
        self.used_dict_type = true;
        self.mark_runtime_type(k_ty);
        if let Some(vt) = v_ty {
            self.mark_runtime_type(vt);
        }
        let mkey = match v_ty {
            Some(vt) => format!("dict_{}_{}", type_mangle_key(k_ty), type_mangle_key(vt)),
            None => format!("set_{}", type_mangle_key(k_ty)),
        };
        let fn_sym = match v_ty {
            Some(vt) => format!(
                "@archx_dict_drop_{}_{}",
                type_mangle_key(k_ty),
                type_mangle_key(vt)
            ),
            None => format!("@archx_set_drop_{}", type_mangle_key(k_ty)),
        };
        if !self.emitted_dict_drops.insert(mkey) {
            return fn_sym;
        }

        let saved_tmp = self.next_tmp;
        let saved_lbl = self.next_label;
        let saved_term = self.terminated;
        self.next_tmp = 0;
        self.next_label = 0;
        self.terminated = false;

        let mut h = String::new();
        let _ = writeln!(h, "define private fastcc void {fn_sym}(i64 %d) {{");
        let _ = writeln!(h, "entry:");
        let _ = writeln!(h, "  %raw = and i64 %d, -4");
        let _ = writeln!(h, "  %is_z = icmp eq i64 %raw, 0");
        let _ = writeln!(h, "  br i1 %is_z, label %done, label %body");
        let _ = writeln!(h, "body:");
        let _ = writeln!(h, "  %hdr = inttoptr i64 %raw to ptr");
        let _ = writeln!(h, "  %len = load i64, ptr %hdr, align 8");
        let _ = writeln!(
            h,
            "  %ctrl_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 4"
        );
        let _ = writeln!(
            h,
            "  %keys_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 5"
        );
        let _ = writeln!(
            h,
            "  %vals_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 6"
        );
        let _ = writeln!(h, "  %ctrl = load ptr, ptr %ctrl_p, align 8");
        let _ = writeln!(h, "  %keys = load ptr, ptr %keys_p, align 8");
        let _ = writeln!(h, "  %vals = load ptr, ptr %vals_p, align 8");

        let k_drop = self.type_needs_drop(k_ty);
        let v_drop = v_ty.is_some_and(|vt| self.type_needs_drop(vt));
        if k_drop || v_drop {
            let _ = writeln!(h, "  %i_slot = alloca i64, align 8");
            let _ = writeln!(h, "  store i64 0, ptr %i_slot, align 8");
            let _ = writeln!(h, "  br label %d_cond");
            let _ = writeln!(h, "d_cond:");
            let _ = writeln!(h, "  %i = load i64, ptr %i_slot, align 8");
            let _ = writeln!(h, "  %more = icmp slt i64 %i, %len");
            let _ = writeln!(h, "  br i1 %more, label %d_elem, label %free_hdr");
            let _ = writeln!(h, "d_elem:");
            self.terminated = false;
            if k_drop {
                let kstore = Self::dict_key_storage_ir(k_ty);
                let kp = self.next_tmp();
                let _ = writeln!(
                    h,
                    "  {kp} = getelementptr inbounds {kstore}, ptr %keys, i64 %i"
                );
                let kv = self.emit_load_dict_key(k_ty, &kp, &mut h);
                self.emit_drop_value(k_ty, &kv, &mut h);
            }
            if let Some(vt) = v_ty {
                if v_drop {
                    let vmem = elem_mem_ir_type(vt);
                    let vp = self.next_tmp();
                    let _ = writeln!(
                        h,
                        "  {vp} = getelementptr inbounds {vmem}, ptr %vals, i64 %i"
                    );
                    let vv = self.emit_elem_load(vt, &vp, &mut h);
                    self.emit_drop_value(vt, &vv, &mut h);
                }
            }
            let _ = writeln!(h, "  %inext = add nuw nsw i64 %i, 1 ; archx.proof kind=loop-bound value=%inext site=loop-step detail=dict helper loop index is guarded by i < len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64");
            let _ = writeln!(h, "  store i64 %inext, ptr %i_slot, align 8");
            let _ = writeln!(h, "  br label %d_cond");
        } else {
            let _ = writeln!(h, "  br label %free_hdr");
        }

        let _ = writeln!(h, "free_hdr:");
        let _ = writeln!(h, "  %tag = and i64 %d, 3");
        let _ = writeln!(h, "  %is_heap = icmp eq i64 %tag, 1");
        let _ = writeln!(h, "  br i1 %is_heap, label %do_free, label %done");
        let _ = writeln!(h, "do_free:");
        let _ = writeln!(h, "  call void @free(ptr %ctrl)");
        let _ = writeln!(h, "  call void @free(ptr %keys)");
        let _ = writeln!(h, "  call void @free(ptr %vals)");
        let _ = writeln!(h, "  call void @free(ptr %hdr)");
        let _ = writeln!(h, "  br label %done");
        let _ = writeln!(h, "done:");
        let _ = writeln!(h, "  ret void");
        let _ = writeln!(h, "}}\n");

        self.next_tmp = saved_tmp;
        self.next_label = saved_lbl;
        self.terminated = saved_term;
        self.extra_helpers.push_str(&h);
        fn_sym
    }

    pub(super) fn ensure_dict_clone_helper(&mut self, k_ty: &Type, v_ty: Option<&Type>) -> String {
        self.used_dict_rt = true;
        self.used_dict_type = true;
        self.mark_runtime_type(k_ty);
        if let Some(vt) = v_ty {
            self.mark_runtime_type(vt);
        }
        let mkey = match v_ty {
            Some(vt) => format!("dict_{}_{}", type_mangle_key(k_ty), type_mangle_key(vt)),
            None => format!("set_{}", type_mangle_key(k_ty)),
        };
        let fn_sym = match v_ty {
            Some(vt) => format!(
                "@archx_dict_clone_{}_{}",
                type_mangle_key(k_ty),
                type_mangle_key(vt)
            ),
            None => format!("@archx_set_clone_{}", type_mangle_key(k_ty)),
        };
        if !self.emitted_dict_clones.insert(mkey) {
            return fn_sym;
        }

        let saved_tmp = self.next_tmp;
        let saved_lbl = self.next_label;
        let saved_term = self.terminated;
        let saved_regs = self.region_stack.clone();
        self.next_tmp = 0;
        self.next_label = 0;
        self.terminated = false;
        self.region_stack.clear();

        let mut h = String::new();
        let _ = writeln!(h, "define private fastcc i64 {fn_sym}(i64 %d) {{");
        let _ = writeln!(h, "entry:");
        let meta = self.emit_dict_meta_ssa(k_ty, v_ty, &mut h);
        let _ = writeln!(
            h,
            "  %dst = call fastcc i64 @archx_dict_new(i64 {meta}, ptr null)"
        );
        let _ = writeln!(h, "  %raw = and i64 %d, -4");
        let _ = writeln!(h, "  %is_z = icmp eq i64 %raw, 0");
        let _ = writeln!(h, "  br i1 %is_z, label %done, label %init");
        let _ = writeln!(h, "init:");
        let _ = writeln!(h, "  %hdr = inttoptr i64 %raw to ptr");
        let _ = writeln!(h, "  %len = load i64, ptr %hdr, align 8");
        let _ = writeln!(
            h,
            "  %keys_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 5"
        );
        let _ = writeln!(
            h,
            "  %vals_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 6"
        );
        let _ = writeln!(h, "  %keys = load ptr, ptr %keys_p, align 8");
        let _ = writeln!(h, "  %vals = load ptr, ptr %vals_p, align 8");
        let _ = writeln!(h, "  %i_slot = alloca i64, align 8");
        let _ = writeln!(h, "  store i64 0, ptr %i_slot, align 8");
        let _ = writeln!(h, "  br label %c_cond");
        let _ = writeln!(h, "c_cond:");
        let _ = writeln!(h, "  %i = load i64, ptr %i_slot, align 8");
        let _ = writeln!(h, "  %more = icmp slt i64 %i, %len");
        let _ = writeln!(h, "  br i1 %more, label %c_body, label %done");
        let _ = writeln!(h, "c_body:");
        self.terminated = false;

        let kstore = Self::dict_key_storage_ir(k_ty);
        let fam = Self::dict_family_suffix(k_ty);
        self.mark_dict_upsert(k_ty);
        let kp = self.next_tmp();
        let _ = writeln!(
            h,
            "  {kp} = getelementptr inbounds {kstore}, ptr %keys, i64 %i"
        );
        let kraw = self.next_tmp();
        let _ = writeln!(h, "  {kraw} = load {kstore}, ptr {kp}, align 8");
        let up = self.next_tmp();
        let _ = writeln!(
            h,
            "  {up} = call fastcc {{ i64, i1 }} @archx_dict_upsert_{fam}(i64 %dst, {kstore} {kraw})"
        );
        if let Some(vt) = v_ty {
            let didx = self.next_tmp();
            let _ = writeln!(h, "  {didx} = extractvalue {{ i64, i1 }} {up}, 0");
            let vmem = elem_mem_ir_type(vt);
            let svp = self.next_tmp();
            let _ = writeln!(
                h,
                "  {svp} = getelementptr inbounds {vmem}, ptr %vals, i64 %i"
            );
            let sv = self.emit_elem_load(vt, &svp, &mut h);
            let cv = if self.type_needs_drop(vt) {
                self.emit_clone_value(vt, &sv, &mut h)
            } else {
                sv
            };
            let draw = self.next_tmp();
            let _ = writeln!(h, "  {draw} = and i64 %dst, -4");
            let dhdr = self.next_tmp();
            let _ = writeln!(h, "  {dhdr} = inttoptr i64 {draw} to ptr");
            let dvg = self.next_tmp();
            let _ = writeln!(
                h,
                "  {dvg} = getelementptr inbounds %ArchxDictHdr, ptr {dhdr}, i32 0, i32 6"
            );
            let dvp = self.next_tmp();
            let _ = writeln!(h, "  {dvp} = load ptr, ptr {dvg}, align 8");
            let dep = self.next_tmp();
            let _ = writeln!(
                h,
                "  {dep} = getelementptr inbounds {vmem}, ptr {dvp}, i64 {didx}"
            );
            self.emit_elem_store(vt, &cv, &dep, &mut h);
        }
        let _ = writeln!(h, "  %inext = add nuw nsw i64 %i, 1 ; archx.proof kind=loop-bound value=%inext site=loop-step detail=dict helper loop index is guarded by i < len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64");
        let _ = writeln!(h, "  store i64 %inext, ptr %i_slot, align 8");
        let _ = writeln!(h, "  br label %c_cond");
        let _ = writeln!(h, "done:");
        let _ = writeln!(h, "  ret i64 %dst");
        let _ = writeln!(h, "}}\n");

        self.next_tmp = saved_tmp;
        self.next_label = saved_lbl;
        self.terminated = saved_term;
        self.region_stack = saved_regs;
        self.extra_helpers.push_str(&h);
        fn_sym
    }

    // ---------------- Literals & Builtin Constructors ------------------------

    pub(super) fn eval_dict_lit(
        &mut self,
        pairs: &[(Expr, Expr)],
        expected: Option<&Type>,
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if pairs.is_empty() {
            let (kt, vt) = match expected {
                Some(Type::Dict(k, v)) => ((**k).clone(), (**v).clone()),
                _ => (Type::Any, Type::Any),
            };
            validate_type(&Type::Dict(Box::new(kt.clone()), Box::new(vt.clone())), &self.structs, &self.enums, span)?;
            let d = self.emit_new_empty_dict_or_set(&kt, Some(&vt), out);
            let res_ty = Type::Dict(Box::new(kt), Box::new(vt));
            self.stmt_temps.push(TempDrop {
                val: d.clone(),
                ty: res_ty.clone(),
            });
            return Ok((res_ty, d));
        }

        if let Some(Type::Dict(exp_k, exp_v)) = expected {
            validate_type(
                &Type::Dict(exp_k.clone(), exp_v.clone()),
                &self.structs,
                &self.enums,
                span,
            )?;
            let d = self.emit_new_empty_dict_or_set(exp_k, Some(exp_v), out);
            for (ke, ve) in pairs {
                self.emit_dict_insert_expr(exp_k, exp_v, &d, ke, ve, out)?;
            }
            let res_ty = Type::Dict(exp_k.clone(), exp_v.clone());
            self.stmt_temps.push(TempDrop {
                val: d.clone(),
                ty: res_ty.clone(),
            });
            return Ok((res_ty, d));
        }

        if expected == Some(&Type::Any) {
            let d = self.emit_new_empty_dict_or_set(&Type::Any, Some(&Type::Any), out);
            for (ke, ve) in pairs {
                self.emit_dict_insert_expr(&Type::Any, &Type::Any, &d, ke, ve, out)?;
            }
            let r = self.next_tmp();
            let _ = writeln!(
                out,
                "  {r} = insertvalue %ArchxAny {{ i64 6, i64 0, i64 0 }}, i64 {d}, 1"
            );
            self.stmt_temps.push(TempDrop {
                val: r.clone(),
                ty: Type::Any,
            });
            return Ok((Type::Any, r));
        }

        // Evaluate all pairs and adaptively specialize:
        // - Homogeneous K & V -> Tier-1 `dict[K, V]`
        // - Homogeneous K, mixed V (e.g. `{"data": ["Archx", 18], "age": 18}`) -> `dict[K, any]`
        // - Mixed K -> `dict[any, any]`
        let mut eval_ks = Vec::with_capacity(pairs.len());
        let mut eval_vs = Vec::with_capacity(pairs.len());
        for (ke, ve) in pairs {
            let kt_val = if matches!(&ke.kind, ExprKind::NoneLit) {
                self.mark_runtime_type(&Type::Any);
                self.used_any_rt = true;
                (Type::Any, "zeroinitializer".to_string(), ke.span)
            } else {
                let (kt, kv) = self.eval_expr(ke, out)?;
                if !kt.is_hashable_key() {
                    return Err(Diagnostic::new(
                        format!("dict key of type `{}` is not hashable", kt.name()),
                        ke.span,
                    ));
                }
                (kt, kv, ke.span)
            };
            let vt_val = if matches!(&ve.kind, ExprKind::NoneLit) {
                self.mark_runtime_type(&Type::Any);
                self.used_any_rt = true;
                (Type::Any, "zeroinitializer".to_string(), ve.span)
            } else {
                let (vt, vv) = self.eval_expr(ve, out)?;
                (vt, vv, ve.span)
            };
            eval_ks.push(kt_val);
            eval_vs.push(vt_val);
        }

        let unified_k = {
            let first = &eval_ks[0].0;
            if *first != Type::Any && eval_ks.iter().all(|(t, _, _)| t == first) {
                first.clone()
            } else {
                Type::Any
            }
        };
        let unified_v = {
            let first = &eval_vs[0].0;
            if *first != Type::Any
                && *first != Type::Void
                && eval_vs.iter().all(|(t, _, _)| t == first)
            {
                first.clone()
            } else {
                Type::Any
            }
        };

        let d = self.emit_new_empty_dict_or_set(&unified_k, Some(&unified_v), out);
        let fam = Self::dict_family_suffix(&unified_k);
        self.mark_dict_upsert(&unified_k);
        let kstore = Self::dict_key_storage_ir(&unified_k);
        let vmem = elem_mem_ir_type(&unified_v);

        for ((kt, kv, kspan), (vt, vv, vspan)) in eval_ks.into_iter().zip(eval_vs) {
            let (k_arg, drop_temp_k_any) = if unified_k == Type::Any {
                let ka = self.emit_box_any_owned(&kt, &kv, kspan, out)?;
                (ka, true)
            } else if unified_k == Type::Bool {
                let z = self.next_tmp();
                let _ = writeln!(out, "  {z} = zext i1 {kv} to i64");
                (z, false)
            } else {
                (kv, false)
            };

            let owned_v = if unified_v == Type::Any {
                self.emit_box_any_owned(&vt, &vv, vspan, out)?
            } else if self.type_needs_drop(&vt) {
                if self.claim_stmt_temp(&vv) {
                    vv
                } else {
                    self.emit_clone_value(&vt, &vv, out)
                }
            } else {
                vv
            };

            let up = self.next_tmp();
            let _ = writeln!(
                out,
                "  {up} = call fastcc {{ i64, i1 }} @archx_dict_upsert_{fam}(i64 {d}, {kstore} {k_arg})"
            );
            if drop_temp_k_any {
                let _ = writeln!(out, "  call fastcc void @archx_any_drop(%ArchxAny {k_arg})");
            }
            let didx = self.next_tmp();
            let _ = writeln!(out, "  {didx} = extractvalue {{ i64, i1 }} {up}, 0");
            let existed = self.next_tmp();
            let _ = writeln!(out, "  {existed} = extractvalue {{ i64, i1 }} {up}, 1");

            let raw = self.next_tmp();
            let _ = writeln!(out, "  {raw} = and i64 {d}, -4");
            let hdr = self.next_tmp();
            let _ = writeln!(out, "  {hdr} = inttoptr i64 {raw} to ptr");
            let vg = self.next_tmp();
            let _ = writeln!(
                out,
                "  {vg} = getelementptr inbounds %ArchxDictHdr, ptr {hdr}, i32 0, i32 6"
            );
            let vptr = self.next_tmp();
            let _ = writeln!(out, "  {vptr} = load ptr, ptr {vg}, align 8");
            let vep = self.next_tmp();
            let _ = writeln!(
                out,
                "  {vep} = getelementptr inbounds {vmem}, ptr {vptr}, i64 {didx}"
            );
            if self.type_needs_drop(&unified_v) {
                let drop_lbl = self.fresh_label("dlit.dropold");
                let store_lbl = self.fresh_label("dlit.store");
                self.emit_cond_br(&existed, &drop_lbl, &store_lbl, out);
                self.start_block(&drop_lbl, out);
                let old_v = self.emit_elem_load(&unified_v, &vep, out);
                self.emit_drop_value(&unified_v, &old_v, out);
                self.emit_br(&store_lbl, out);
                self.start_block(&store_lbl, out);
            }
            self.emit_elem_store(&unified_v, &owned_v, &vep, out);
        }

        let res_ty = Type::Dict(Box::new(unified_k), Box::new(unified_v));
        self.stmt_temps.push(TempDrop {
            val: d.clone(),
            ty: res_ty.clone(),
        });
        Ok((res_ty, d))
    }

    fn emit_dict_insert_expr(
        &mut self,
        k_ty: &Type,
        v_ty: &Type,
        d_val: &str,
        key_expr: &Expr,
        val_expr: &Expr,
        out: &mut String,
    ) -> Result<()> {
        let fam = Self::dict_family_suffix(k_ty);
        self.mark_dict_upsert(k_ty);
        let (kir, kval) = self.eval_key_for_dict(k_ty, key_expr, out)?;
        let owned_v = self.eval_owned_for_slot(v_ty, val_expr, out)?;
        let up = self.next_tmp();
        let _ = writeln!(
            out,
            "  {up} = call fastcc {{ i64, i1 }} @archx_dict_upsert_{fam}(i64 {d_val}, {kir} {kval})"
        );
        let didx = self.next_tmp();
        let _ = writeln!(out, "  {didx} = extractvalue {{ i64, i1 }} {up}, 0");
        let existed = self.next_tmp();
        let _ = writeln!(out, "  {existed} = extractvalue {{ i64, i1 }} {up}, 1");

        let raw = self.next_tmp();
        let _ = writeln!(out, "  {raw} = and i64 {d_val}, -4");
        let hdr = self.next_tmp();
        let _ = writeln!(out, "  {hdr} = inttoptr i64 {raw} to ptr");
        let vg = self.next_tmp();
        let _ = writeln!(
            out,
            "  {vg} = getelementptr inbounds %ArchxDictHdr, ptr {hdr}, i32 0, i32 6"
        );
        let vptr = self.next_tmp();
        let _ = writeln!(out, "  {vptr} = load ptr, ptr {vg}, align 8");
        let vmem = elem_mem_ir_type(v_ty);
        let vep = self.next_tmp();
        let _ = writeln!(
            out,
            "  {vep} = getelementptr inbounds {vmem}, ptr {vptr}, i64 {didx}"
        );
        if self.type_needs_drop(v_ty) {
            let drop_lbl = self.fresh_label("dins.dropold");
            let store_lbl = self.fresh_label("dins.store");
            self.emit_cond_br(&existed, &drop_lbl, &store_lbl, out);
            self.start_block(&drop_lbl, out);
            let old_v = self.emit_elem_load(v_ty, &vep, out);
            self.emit_drop_value(v_ty, &old_v, out);
            self.emit_br(&store_lbl, out);
            self.start_block(&store_lbl, out);
        }
        self.emit_elem_store(v_ty, &owned_v, &vep, out);
        Ok(())
    }

    pub(super) fn eval_owned_for_slot(
        &mut self,
        expected: &Type,
        expr: &Expr,
        out: &mut String,
    ) -> Result<String> {
        if *expected == Type::Any {
            if matches!(&expr.kind, ExprKind::NoneLit) {
                self.mark_runtime_type(&Type::Any);
                self.used_any_rt = true;
                return Ok("zeroinitializer".to_string());
            }
            let (ty, val) = self.eval_expr_typed(expr, Some(&Type::Any), out)?;
            return self.emit_box_any_owned(&ty, &val, expr.span, out);
        }
        let (ty, val) = self.eval_expr_typed(expr, Some(expected), out)?;
        let coerced = if ty == *expected {
            val
        } else if ty == Type::Any {
            self.emit_unbox_any(expected, &val, expr.span, out)?
        } else if *expected == Type::Int && ty == Type::BigInt {
            // AX-027: an `int` annotation re-narrows a big int (OverflowError-style trap).
            self.emit_bigint_narrow(&val, out)
        } else if *expected == Type::BigInt && ty == Type::Int {
            self.used_bigint = true;
            self.emit_bigint_pack_i64(&val, out)
        } else if *expected == Type::Float && ty == Type::BigInt {
            self.emit_numeric_as_double(&ty, &val, expr.span, out)?
        } else {
            return Err(Diagnostic::new(
                format!(
                    "type mismatch: expected `{}`, found `{}`",
                    expected.name(),
                    ty.name()
                ),
                expr.span,
            ));
        };
        if self.type_needs_drop(expected) {
            if self.claim_stmt_temp(&coerced) {
                Ok(coerced)
            } else {
                Ok(self.emit_clone_value(expected, &coerced, out))
            }
        } else {
            Ok(coerced)
        }
    }

    // ---------------- Indexing, Contains, Assignment & Methods ---------------

    pub(super) fn eval_dict_index(
        &mut self,
        k_ty: &Type,
        v_ty: &Type,
        d_val: &str,
        idx_expr: &Expr,
        out: &mut String,
    ) -> Result<(Type, String)> {
        self.used_dict_rt = true;
        self.used_key_fail = true;
        let fam = Self::dict_family_suffix(k_ty);
        self.mark_dict_lookup(k_ty);
        let (kir, kval) = self.eval_key_for_dict(k_ty, idx_expr, out)?;
        let didx = self.next_tmp();
        let _ = writeln!(
            out,
            "  {didx} = call fastcc i64 @archx_dict_lookup_{fam}(i64 {d_val}, {kir} {kval})"
        );
        let ok = self.next_tmp();
        let _ = writeln!(out, "  {ok} = icmp sge i64 {didx}, 0");
        let ok_lbl = self.fresh_label("dget.ok");
        let miss_lbl = self.fresh_label("dget.miss");
        self.emit_cond_br(&ok, &ok_lbl, &miss_lbl, out);

        self.start_block(&miss_lbl, out);
        if self.is_compat() {
            self.emit_raise_key_error(k_ty, &kval, out)?;
        } else {
            let _ = writeln!(out, "  call void @archx_key_fail()");
            let _ = writeln!(out, "  unreachable");
        }

        self.start_block(&ok_lbl, out);
        let raw = self.next_tmp();
        let _ = writeln!(out, "  {raw} = and i64 {d_val}, -4");
        let hdr = self.next_tmp();
        let _ = writeln!(out, "  {hdr} = inttoptr i64 {raw} to ptr");
        let vg = self.next_tmp();
        let _ = writeln!(
            out,
            "  {vg} = getelementptr inbounds %ArchxDictHdr, ptr {hdr}, i32 0, i32 6"
        );
        let vptr = self.next_tmp();
        let _ = writeln!(out, "  {vptr} = load ptr, ptr {vg}, align 8");
        let vmem = elem_mem_ir_type(v_ty);
        let vep = self.next_tmp();
        let _ = writeln!(
            out,
            "  {vep} = getelementptr inbounds {vmem}, ptr {vptr}, i64 {didx}"
        );
        let loaded = self.emit_elem_load(v_ty, &vep, out);
        let out_val = if self.type_needs_drop(v_ty) {
            let c = self.emit_clone_value(v_ty, &loaded, out);
            self.stmt_temps.push(TempDrop {
                val: c.clone(),
                ty: v_ty.clone(),
            });
            c
        } else {
            loaded
        };
        Ok((v_ty.clone(), out_val))
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn gen_dict_index_assign(
        &mut self,
        k_ty: &Type,
        v_ty: &Type,
        d_val: &str,
        idx_expr: &Expr,
        op: Option<BinOp>,
        value: &Expr,
        span: Span,
        out: &mut String,
    ) -> Result<()> {
        self.used_dict_rt = true;
        if let Some(bin_op) = op {
            self.used_key_fail = true;
            let fam = Self::dict_family_suffix(k_ty);
            self.mark_dict_lookup(k_ty);
            let (kir, kval) = self.eval_key_for_dict(k_ty, idx_expr, out)?;
            let didx = self.next_tmp();
            let _ = writeln!(
                out,
                "  {didx} = call fastcc i64 @archx_dict_lookup_{fam}(i64 {d_val}, {kir} {kval})"
            );
            let ok = self.next_tmp();
            let _ = writeln!(out, "  {ok} = icmp sge i64 {didx}, 0");
            let ok_lbl = self.fresh_label("dupd.ok");
            let miss_lbl = self.fresh_label("dupd.miss");
            self.emit_cond_br(&ok, &ok_lbl, &miss_lbl, out);
            self.start_block(&miss_lbl, out);
            if self.is_compat() {
                self.emit_raise_key_error(k_ty, &kval, out)?;
            } else {
                let _ = writeln!(out, "  call void @archx_key_fail()");
                let _ = writeln!(out, "  unreachable");
            }
            self.start_block(&ok_lbl, out);

            let raw = self.next_tmp();
            let _ = writeln!(out, "  {raw} = and i64 {d_val}, -4");
            let hdr = self.next_tmp();
            let _ = writeln!(out, "  {hdr} = inttoptr i64 {raw} to ptr");
            let vg = self.next_tmp();
            let _ = writeln!(
                out,
                "  {vg} = getelementptr inbounds %ArchxDictHdr, ptr {hdr}, i32 0, i32 6"
            );
            let vptr = self.next_tmp();
            let _ = writeln!(out, "  {vptr} = load ptr, ptr {vg}, align 8");
            let vmem = elem_mem_ir_type(v_ty);
            let vep = self.next_tmp();
            let _ = writeln!(
                out,
                "  {vep} = getelementptr inbounds {vmem}, ptr {vptr}, i64 {didx}"
            );
            let old_val = self.emit_elem_load(v_ty, &vep, out);
            match v_ty {
                Type::Int => {
                    let (rty, rval) = self.eval_expr(value, out)?;
                    if rty != Type::Int {
                        return Err(Diagnostic::new(
                            format!(
                                "operator `{}=` requires `int` right-hand side, found `{}`",
                                bin_op.symbol(),
                                rty.name()
                            ),
                            value.span,
                        ));
                    }
                    let nv = self.emit_int_arith(bin_op, &old_val, &rval, out);
                    let _ = writeln!(out, "  store i64 {nv}, ptr {vep}, align 8");
                }
                Type::Float => {
                    let (rty, rval) = self.eval_expr_typed(value, Some(&Type::Float), out)?;
                    let rflt = if rty == Type::Float {
                        rval
                    } else if rty == Type::Int {
                        let cv = self.next_tmp();
                        let _ = writeln!(out, "  {cv} = sitofp i64 {rval} to double");
                        cv
                    } else {
                        return Err(Diagnostic::new(
                            format!(
                                "operator `{}=` requires numeric right-hand side, found `{}`",
                                bin_op.symbol(),
                                rty.name()
                            ),
                            value.span,
                        ));
                    };
                    let nv = self.emit_float_arith(bin_op, &old_val, &rflt, out);
                    let _ = writeln!(out, "  store double {nv}, ptr {vep}, align 8");
                }
                Type::Str if bin_op == BinOp::Add => {
                    let (rty, rval) = self.eval_expr(value, out)?;
                    if rty != Type::Str {
                        return Err(Diagnostic::new(
                            format!("`+=` on `str` requires `str`, found `{}`", rty.name()),
                            value.span,
                        ));
                    }
                    let nv = self.emit_str_concat_call(&old_val, &rval, out);
                    let _ = self.claim_stmt_temp(&nv);
                    let nv_heap = if !self.region_stack.is_empty() {
                        self.emit_promote_to_heap(&Type::Str, &nv, out)
                    } else {
                        nv
                    };
                    self.emit_drop_value(&Type::Str, &old_val, out);
                    let _ = writeln!(out, "  store %ArchxStr {nv_heap}, ptr {vep}, align 8");
                }
                Type::Any => {
                    let code = match bin_op {
                        BinOp::Add => 0,
                        BinOp::Sub => 1,
                        BinOp::Mul => 2,
                        BinOp::Div => 3,
                        BinOp::FloorDiv => 4,
                        BinOp::Mod => 5,
                        BinOp::Pow => 6,
                        _ => {
                            return Err(Diagnostic::new(
                                format!("unsupported compound assignment `{}=`", bin_op.symbol()),
                                span,
                            ))
                        }
                    };
                    let ra = self.eval_expr_as_any(value, out)?;
                    let nv = self.gen_any_aug_binop(bin_op, code, &old_val, &ra, span, out);
                    self.emit_drop_value(&Type::Any, &old_val, out);
                    let _ = writeln!(out, "  store %ArchxAny {nv}, ptr {vep}, align 8");
                }
                _ => {
                    return Err(Diagnostic::new(
                        format!(
                            "operator `{}=` is not supported on dict value type `{}`",
                            bin_op.symbol(),
                            v_ty.name()
                        ),
                        span,
                    ))
                }
            }
            return Ok(());
        }

        self.emit_dict_insert_expr(k_ty, v_ty, d_val, idx_expr, value, out)
    }

    pub(super) fn eval_dict_or_set_contains(
        &mut self,
        k_ty: &Type,
        d_val: &str,
        needle_expr: &Expr,
        negated: bool,
        out: &mut String,
    ) -> Result<(Type, String)> {
        self.used_dict_rt = true;
        let fam = Self::dict_family_suffix(k_ty);
        self.mark_dict_lookup(k_ty);
        let (kir, kval) = self.eval_key_for_dict(k_ty, needle_expr, out)?;
        let didx = self.next_tmp();
        let _ = writeln!(
            out,
            "  {didx} = call fastcc i64 @archx_dict_lookup_{fam}(i64 {d_val}, {kir} {kval})"
        );
        let cmp = if negated { "slt" } else { "sge" };
        let res = self.next_tmp();
        let _ = writeln!(out, "  {res} = icmp {cmp} i64 {didx}, 0");
        Ok((Type::Bool, res))
    }
}
