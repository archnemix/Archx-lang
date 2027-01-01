//! `dict[K, V]` methods, index-assign, contains, and deletion lowering.
//!
//! Split out of `collections.rs`: this `impl Codegen` block carries the higher-level
//! dictionary/set operations built on the key-plane primitives in `collections.rs`.
use std::fmt::Write as _;

use crate::ast::*;
use crate::diag::{Diagnostic, Result, Span};

use super::soa_escape::*;
use super::*;

impl Codegen {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn gen_dict_method(
        &mut self,
        k_ty: &Type,
        v_ty: &Type,
        d_val: &str,
        method: &str,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        self.used_dict_rt = true;
        match method {
            "get" => {
                if args.is_empty() || args.len() > 2 {
                    return Err(Diagnostic::new(
                        format!("`dict.get` expects 1 or 2 arguments, found {}", args.len()),
                        span,
                    ));
                }
                let fam = Self::dict_family_suffix(k_ty);
                self.mark_dict_lookup(k_ty);
                let (kir, kval) = self.eval_key_for_dict(k_ty, &args[0], out)?;
                let didx = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {didx} = call fastcc i64 @archx_dict_lookup_{fam}(i64 {d_val}, {kir} {kval})"
                );
                let ok = self.next_tmp();
                let _ = writeln!(out, "  {ok} = icmp sge i64 {didx}, 0");

                if args.len() == 1 {
                    // 1-arg `d.get(k)` returns `any` (`None` when absent, boxed `V` when found) just like Python!
                    let hit_lbl = self.fresh_label("dget1.hit");
                    let hit_end = self.fresh_label("dget1.hit.end");
                    let miss_lbl = self.fresh_label("dget1.miss");
                    let merge_lbl = self.fresh_label("dget1.merge");
                    self.emit_cond_br(&ok, &hit_lbl, &miss_lbl, out);

                    self.start_block(&hit_lbl, out);
                    let loaded = self.emit_load_dict_val_at(v_ty, d_val, &didx, out);
                    let boxed = self.emit_box_any_owned(v_ty, &loaded, span, out)?;
                    self.emit_br(&hit_end, out);
                    self.start_block(&hit_end, out);
                    self.emit_br(&merge_lbl, out);

                    self.start_block(&miss_lbl, out);
                    self.mark_runtime_type(&Type::Any);
                    self.used_any_rt = true;
                    self.emit_br(&merge_lbl, out);

                    self.start_block(&merge_lbl, out);
                    let phi = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {phi} = phi %ArchxAny [ {boxed}, %{hit_end} ], [ zeroinitializer, %{miss_lbl} ]"
                    );
                    self.stmt_temps.push(TempDrop {
                        val: phi.clone(),
                        ty: Type::Any,
                    });
                    return Ok((Type::Any, phi));
                }

                // 2-arg `d.get(k, default)`: if `default` matches `v_ty`, stays Tier-1 `v_ty` (zero boxing!);
                // otherwise widens cleanly to `Type::Any`!
                let (def_ty, def_val) = if matches!(&args[1].kind, ExprKind::NoneLit) {
                    self.mark_runtime_type(&Type::Any);
                    self.used_any_rt = true;
                    (Type::Any, "zeroinitializer".to_string())
                } else {
                    self.eval_expr_typed(&args[1], Some(v_ty), out)?
                };
                let ret_ty = if def_ty == *v_ty {
                    v_ty.clone()
                } else {
                    Type::Any
                };

                let hit_lbl = self.fresh_label("dget2.hit");
                let hit_end = self.fresh_label("dget2.hit.end");
                let miss_lbl = self.fresh_label("dget2.miss");
                let miss_end = self.fresh_label("dget2.miss.end");
                let merge_lbl = self.fresh_label("dget2.merge");
                self.emit_cond_br(&ok, &hit_lbl, &miss_lbl, out);

                self.start_block(&hit_lbl, out);
                if self.type_needs_drop(&def_ty) && self.claim_stmt_temp(&def_val) {
                    self.emit_drop_value(&def_ty, &def_val, out);
                }
                let loaded = self.emit_load_dict_val_at(v_ty, d_val, &didx, out);
                let hv = if ret_ty == Type::Any && *v_ty != Type::Any {
                    self.emit_box_any_owned(v_ty, &loaded, span, out)?
                } else if self.type_needs_drop(&ret_ty) {
                    self.emit_clone_value(&ret_ty, &loaded, out)
                } else {
                    loaded
                };
                self.emit_br(&hit_end, out);
                self.start_block(&hit_end, out);
                self.emit_br(&merge_lbl, out);

                self.start_block(&miss_lbl, out);
                let mv = if ret_ty == Type::Any && def_ty != Type::Any {
                    self.emit_box_any_owned(&def_ty, &def_val, args[1].span, out)?
                } else if self.type_needs_drop(&ret_ty) {
                    if self.claim_stmt_temp(&def_val) {
                        def_val
                    } else {
                        self.emit_clone_value(&ret_ty, &def_val, out)
                    }
                } else {
                    def_val
                };
                self.emit_br(&miss_end, out);
                self.start_block(&miss_end, out);
                self.emit_br(&merge_lbl, out);

                self.start_block(&merge_lbl, out);
                let phi = self.next_tmp();
                let r_ir = ir_type(&ret_ty);
                let _ = writeln!(
                    out,
                    "  {phi} = phi {r_ir} [ {hv}, %{hit_end} ], [ {mv}, %{miss_end} ]"
                );
                if self.type_needs_drop(&ret_ty) {
                    self.stmt_temps.push(TempDrop {
                        val: phi.clone(),
                        ty: ret_ty.clone(),
                    });
                }
                Ok((ret_ty, phi))
            }

            "pop" => {
                if args.is_empty() || args.len() > 2 {
                    return Err(Diagnostic::new(
                        format!("`dict.pop` expects 1 or 2 arguments, found {}", args.len()),
                        span,
                    ));
                }
                let fam = Self::dict_family_suffix(k_ty);
                self.mark_dict_find(k_ty);
                let (kir, kval) = self.eval_key_for_dict(k_ty, &args[0], out)?;
                let pair = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {pair} = call fastcc {{ i64, i64 }} @archx_dict_find_{fam}(i64 {d_val}, {kir} {kval})"
                );
                let didx = self.next_tmp();
                let _ = writeln!(out, "  {didx} = extractvalue {{ i64, i64 }} {pair}, 0");
                let sp_slot = self.next_tmp();
                let _ = writeln!(out, "  {sp_slot} = extractvalue {{ i64, i64 }} {pair}, 1");
                let ok = self.next_tmp();
                let _ = writeln!(out, "  {ok} = icmp sge i64 {didx}, 0");

                if args.len() == 1 {
                    self.used_key_fail = true;
                    let hit_lbl = self.fresh_label("dpop.hit");
                    let miss_lbl = self.fresh_label("dpop.miss");
                    self.emit_cond_br(&ok, &hit_lbl, &miss_lbl, out);
                    self.start_block(&miss_lbl, out);
                    if self.is_compat() {
                        self.emit_raise_key_error(k_ty, &kval, out)?;
                    } else {
                        let _ = writeln!(out, "  call void @archx_key_fail()");
                        let _ = writeln!(out, "  unreachable");
                    }
                    self.start_block(&hit_lbl, out);
                    let popped_v = self.emit_pop_dict_entry_at(k_ty, v_ty, d_val, &didx, &sp_slot, out);
                    if self.type_needs_drop(v_ty) {
                        self.stmt_temps.push(TempDrop {
                            val: popped_v.clone(),
                            ty: v_ty.clone(),
                        });
                    }
                    return Ok((v_ty.clone(), popped_v));
                }

                let def_owned = self.eval_owned_for_slot(v_ty, &args[1], out)?;
                let hit_lbl = self.fresh_label("dpop2.hit");
                let hit_end = self.fresh_label("dpop2.hit.end");
                let miss_lbl = self.fresh_label("dpop2.miss");
                let merge_lbl = self.fresh_label("dpop2.merge");
                self.emit_cond_br(&ok, &hit_lbl, &miss_lbl, out);

                self.start_block(&hit_lbl, out);
                self.emit_drop_value(v_ty, &def_owned, out);
                let popped_v = self.emit_pop_dict_entry_at(k_ty, v_ty, d_val, &didx, &sp_slot, out);
                self.emit_br(&hit_end, out);
                self.start_block(&hit_end, out);
                self.emit_br(&merge_lbl, out);

                self.start_block(&miss_lbl, out);
                self.emit_br(&merge_lbl, out);

                self.start_block(&merge_lbl, out);
                let phi = self.next_tmp();
                let vir = ir_type(v_ty);
                let _ = writeln!(
                    out,
                    "  {phi} = phi {vir} [ {popped_v}, %{hit_end} ], [ {def_owned}, %{miss_lbl} ]"
                );
                if self.type_needs_drop(v_ty) {
                    self.stmt_temps.push(TempDrop {
                        val: phi.clone(),
                        ty: v_ty.clone(),
                    });
                }
                Ok((v_ty.clone(), phi))
            }

            "keys" => {
                if !args.is_empty() {
                    return Err(Diagnostic::new(
                        format!("`dict.keys` expects 0 arguments, found {}", args.len()),
                        span,
                    ));
                }
                self.emit_extract_dict_plane(k_ty, d_val, true, out)
            }

            "values" => {
                if !args.is_empty() {
                    return Err(Diagnostic::new(
                        format!("`dict.values` expects 0 arguments, found {}", args.len()),
                        span,
                    ));
                }
                self.emit_extract_dict_plane(v_ty, d_val, false, out)
            }

            "items" => {
                if !args.is_empty() {
                    return Err(Diagnostic::new(
                        format!("`dict.items` expects 0 arguments, found {}", args.len()),
                        span,
                    ));
                }
                self.emit_extract_dict_items(k_ty, v_ty, d_val, out)
            }

            "clear" => {
                if !args.is_empty() {
                    return Err(Diagnostic::new(
                        format!("`dict.clear` expects 0 arguments, found {}", args.len()),
                        span,
                    ));
                }
                self.emit_clear_dict_or_set(k_ty, Some(v_ty), d_val, out);
                Ok((Type::Void, String::new()))
            }

            _ => Err(Diagnostic::new(
                format!(
                    "`{}` has no method `{method}` (supported: `get`, `pop`, `keys`, `values`, `items`, `clear`)",
                    Type::Dict(Box::new(k_ty.clone()), Box::new(v_ty.clone())).name()
                ),
                span,
            )),
        }
    }

    /// The IR spelling of the `{ key, present }` pair the dict entry points take.
    pub(super) fn dict_pack_ty(k_ty: &Type) -> String {
        format!("{{ {}, i1 }}", Self::dict_key_storage_ir(k_ty))
    }

    /// Unwrap a `{ key, present }` pair loaded straight out of the keys plane.
    /// A value loaded straight out of the keys plane is already the raw key: no unpacking needed.
    pub(super) fn emit_unpack_dict_key(
        &mut self,
        k_ty: &Type,
        _packed_ty: &str,
        val: &str,
        _out: &mut String,
    ) -> (String, String) {
        (Self::dict_key_storage_ir(k_ty).to_string(), val.to_string())
    }

    fn emit_load_dict_val_at(
        &mut self,
        v_ty: &Type,
        d_val: &str,
        didx: &str,
        out: &mut String,
    ) -> String {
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
        self.emit_elem_load(v_ty, &vep, out)
    }

    fn emit_pop_dict_entry_at(
        &mut self,
        k_ty: &Type,
        v_ty: &Type,
        d_val: &str,
        didx: &str,
        sp_slot: &str,
        out: &mut String,
    ) -> String {
        let raw = self.next_tmp();
        let _ = writeln!(out, "  {raw} = and i64 {d_val}, -4");
        let hdr = self.next_tmp();
        let _ = writeln!(out, "  {hdr} = inttoptr i64 {raw} to ptr");
        if self.type_needs_drop(k_ty) {
            let kg = self.next_tmp();
            let _ = writeln!(
                out,
                "  {kg} = getelementptr inbounds %ArchxDictHdr, ptr {hdr}, i32 0, i32 5"
            );
            let kp = self.next_tmp();
            let _ = writeln!(out, "  {kp} = load ptr, ptr {kg}, align 8");
            let kstore = Self::dict_key_storage_ir(k_ty);
            let kep = self.next_tmp();
            let _ = writeln!(
                out,
                "  {kep} = getelementptr inbounds {kstore}, ptr {kp}, i64 {didx}"
            );
            let old_k = self.emit_load_dict_key(k_ty, &kep, out);
            self.emit_drop_value(k_ty, &old_k, out);
        }
        let popped_v = self.emit_load_dict_val_at(v_ty, d_val, didx, out);
        let _ = writeln!(
            out,
            "  call fastcc void @archx_dict_erase_slot(ptr {hdr}, i64 {sp_slot})"
        );
        popped_v
    }

    /// `del xs[i]` / `del d[k]` (AX-026): remove one element with Python semantics —
    /// negative index wraps, out of range raises the same failure the index-read path uses,
    /// a missing dict key is a `KeyError`.
    pub(super) fn gen_del_index(
        &mut self,
        target: &Expr,
        index: &Expr,
        span: Span,
        out: &mut String,
    ) -> Result<()> {
        if !matches!(&target.kind, ExprKind::Var(_)) {
            return Err(Diagnostic::new(
                "`del` on a nested element is not supported; bind it to a variable first",
                span,
            ));
        }
        let Some(root) = root_var_of_expr(target) else {
            return Err(Diagnostic::new("`del` target must be a variable's element", span));
        };
        let Some(entry) = self.lookup_var(root).cloned() else {
            return Err(Diagnostic::new(
                format!("undefined variable `{root}`"),
                target.span,
            ));
        };
        match entry.ty.clone() {
            Type::Array(elem_ty) => {
                let (idx_ty, raw_idx) = self.eval_expr(index, out)?;
                let idx_val = match idx_ty {
                    Type::Int => raw_idx,
                    Type::Any => self.emit_unbox_any(&Type::Int, &raw_idx, index.span, out)?,
                    other => {
                        return Err(Diagnostic::new(
                            format!("array index must be `int`, found `{}`", other.name()),
                            index.span,
                        ))
                    }
                };
                let VarStorage::Slot(slot_ptr) = entry.storage.clone() else {
                    return Err(Diagnostic::new(
                        format!("internal error: `del` list `{root}` lacked a slot"),
                        span,
                    ));
                };
                let vec = self.next_tmp();
                let _ = writeln!(out, "  {vec} = load %ArchxVec, ptr {slot_ptr}, align 8");
                let len = self.next_tmp();
                let _ = writeln!(out, "  {len} = extractvalue %ArchxVec {vec}, 0");
                let data = self.next_tmp();
                let _ = writeln!(out, "  {data} = extractvalue %ArchxVec {vec}, 2");
                // Negative index wraps (CPython), then the usual bounds test.
                let neg = self.next_tmp();
                let _ = writeln!(out, "  {neg} = icmp slt i64 {idx_val}, 0");
                let wrapped = self.next_tmp();
                let _ = writeln!(out, "  {wrapped} = add i64 {len}, {idx_val}");
                let eff = self.next_tmp();
                let _ = writeln!(out, "  {eff} = select i1 {neg}, i64 {wrapped}, i64 {idx_val}");
                self.used_bounds_fail = true;
                let lo = self.next_tmp();
                let _ = writeln!(out, "  {lo} = icmp slt i64 {eff}, 0");
                let hi = self.next_tmp();
                let _ = writeln!(out, "  {hi} = icmp sge i64 {eff}, {len}");
                let bad = self.next_tmp();
                let _ = writeln!(out, "  {bad} = or i1 {lo}, {hi}");
                let ok_lbl = self.fresh_label("deli.ok");
                let bad_lbl = self.fresh_label("deli.bad");
                self.emit_cond_br(&bad, &bad_lbl, &ok_lbl, out);
                self.start_block(&bad_lbl, out);
                if self.is_compat() {
                    self.emit_raise_builtin(crate::exceptions::INDEX_ERROR, "list index out of range", out);
                } else {
                    let _ = writeln!(out, "  call void @archx_bounds_fail(i64 {idx_val}, i64 {len})");
                    let _ = writeln!(out, "  unreachable");
                }
                self.terminated = true;
                self.start_block(&ok_lbl, out);

                // Free the removed element before it is overwritten.
                let mem_ty = elem_mem_ir_type(&elem_ty);
                if self.type_needs_drop(&elem_ty) {
                    let ep0 = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {ep0} = getelementptr inbounds {mem_ty}, ptr {data}, i64 {eff}"
                    );
                    let old = self.emit_elem_load(&elem_ty, &ep0, out);
                    self.emit_drop_value(&elem_ty, &old, out);
                }
                // Shift the tail left by one: data[i] = data[i+1] for i in eff..len-1.
                let idx_slot = self.next_slot("deli.idx");
                let _ = writeln!(self.allocas, "  {idx_slot} = alloca i64, align 8");
                let _ = writeln!(out, "  store i64 {eff}, ptr {idx_slot}, align 8");
                let last = self.next_tmp();
                let _ = writeln!(out, "  {last} = sub i64 {len}, 1");
                let cond_lbl = self.fresh_label("deli.cond");
                let body_lbl = self.fresh_label("deli.body");
                let end_lbl = self.fresh_label("deli.end");
                self.emit_br(&cond_lbl, out);
                self.start_block(&cond_lbl, out);
                let i = self.next_tmp();
                let _ = writeln!(out, "  {i} = load i64, ptr {idx_slot}, align 8");
                let more = self.next_tmp();
                let _ = writeln!(out, "  {more} = icmp slt i64 {i}, {last}");
                self.emit_cond_br(&more, &body_lbl, &end_lbl, out);
                self.start_block(&body_lbl, out);
                let ip1 = self.next_tmp();
                let _ = writeln!(out, "  {ip1} = add i64 {i}, 1");
                let sp = self.next_tmp();
                let _ = writeln!(out, "  {sp} = getelementptr inbounds {mem_ty}, ptr {data}, i64 {ip1}");
                let sv = self.emit_elem_load(&elem_ty, &sp, out);
                let dp = self.next_tmp();
                let _ = writeln!(out, "  {dp} = getelementptr inbounds {mem_ty}, ptr {data}, i64 {i}");
                self.emit_elem_store(&elem_ty, &sv, &dp, out);
                let _ = writeln!(out, "  store i64 {ip1}, ptr {idx_slot}, align 8");
                self.emit_br(&cond_lbl, out);
                self.start_block(&end_lbl, out);
                let new_len = self.next_tmp();
                let _ = writeln!(out, "  {new_len} = sub i64 {len}, 1");
                let vec2 = self.next_tmp();
                let _ = writeln!(out, "  {vec2} = insertvalue %ArchxVec {vec}, i64 {new_len}, 0");
                let _ = writeln!(out, "  store %ArchxVec {vec2}, ptr {slot_ptr}, align 8");
                Ok(())
            }
            Type::Dict(k_ty, v_ty) => {
                let d_val = match &entry.storage {
                    VarStorage::Slot(p) => {
                        let r = self.next_tmp();
                        let _ = writeln!(out, "  {r} = load i64, ptr {p}, align 8");
                        r
                    }
                    VarStorage::Imm(v) => v.clone(),
                    _ => {
                        return Err(Diagnostic::new(
                            format!("internal error: `del` dict `{root}` lacked storage"),
                            span,
                        ))
                    }
                };
                self.used_dict_type = true;
                let fam = Self::dict_family_suffix(&k_ty);
                self.mark_dict_find(&k_ty);
                let (kir, kval) = self.eval_key_for_dict(&k_ty, index, out)?;
                let pair = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {pair} = call fastcc {{ i64, i64 }} @archx_dict_find_{fam}(i64 {d_val}, {kir} {kval})"
                );
                let didx = self.next_tmp();
                let _ = writeln!(out, "  {didx} = extractvalue {{ i64, i64 }} {pair}, 0");
                let sp_slot = self.next_tmp();
                let _ = writeln!(out, "  {sp_slot} = extractvalue {{ i64, i64 }} {pair}, 1");
                let ok = self.next_tmp();
                let _ = writeln!(out, "  {ok} = icmp sge i64 {didx}, 0");
                self.used_key_fail = true;
                let hit_lbl = self.fresh_label("deld.hit");
                let miss_lbl = self.fresh_label("deld.miss");
                self.emit_cond_br(&ok, &hit_lbl, &miss_lbl, out);
                self.start_block(&miss_lbl, out);
                if self.is_compat() {
                    self.emit_raise_key_error(&k_ty, &kval, out)?;
                } else {
                    let _ = writeln!(out, "  call void @archx_key_fail()");
                    let _ = writeln!(out, "  unreachable");
                    self.terminated = true;
                }
                self.start_block(&hit_lbl, out);
                let popped_v = self.emit_pop_dict_entry_at(&k_ty, &v_ty, &d_val, &didx, &sp_slot, out);
                if self.type_needs_drop(&v_ty) {
                    self.emit_drop_value(&v_ty, &popped_v, out);
                }
                Ok(())
            }
            other => Err(Diagnostic::new(
                format!("`del` on `{}` is only supported for list elements and dict keys", other.name()),
                target.span,
            )),
        }
    }


    /// `xs[a:b] = ys` (AX-026): Python's slice assignment for step-1 slices — the replaced
    /// span and the source may differ in length. Extended slices (step != 1) are rejected at
    /// compile time rather than silently misbehaving.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn emit_extract_dict_plane(
        &mut self,
        elem_ty: &Type,
        d_val: &str,
        is_keys: bool,
        out: &mut String,
    ) -> Result<(Type, String)> {
        self.used_vec_type = true;
        self.mark_runtime_type(elem_ty);
        let len = self.emit_dict_len(d_val, out);
        let esz = self.emit_elem_sizeof(elem_ty, out);
        let bytes = self.emit_elem_bytes_val_mul(&len, &esz, out);
        let (dst_data, cap_val) = if !self.region_stack.is_empty() {
            let rslot = self.func_region_slot.clone().unwrap();
            let p = self.next_tmp();
            let _ = writeln!(
                out,
                "  {p} = call fastcc nonnull align 16 ptr @archx_region_alloc(ptr {rslot}, i64 {bytes})"
            );
            (p, "-1".to_string())
        } else {
            let p = self.emit_checked_malloc(&bytes, out);
            let z = self.next_tmp();
            let _ = writeln!(out, "  {z} = icmp eq i64 {len}, 0");
            let c = self.next_tmp();
            let _ = writeln!(out, "  {c} = select i1 {z}, i64 1, i64 {len}");
            (p, c)
        };

        let non_empty = self.next_tmp();
        let _ = writeln!(out, "  {non_empty} = icmp sgt i64 {len}, 0");
        let copy_lbl = self.fresh_label("dplane.copy");
        let cond_lbl = self.fresh_label("dplane.cond");
        let body_lbl = self.fresh_label("dplane.body");
        let done_lbl = self.fresh_label("dplane.done");
        self.emit_cond_br(&non_empty, &copy_lbl, &done_lbl, out);

        let i_slot = self.next_slot("dplane.i");
        let _ = writeln!(self.allocas, "  {i_slot} = alloca i64, align 8");
        let src_slot = self.next_slot("dplane.src");
        let _ = writeln!(self.allocas, "  {src_slot} = alloca ptr, align 8");

        self.start_block(&copy_lbl, out);
        let raw = self.next_tmp();
        let _ = writeln!(out, "  {raw} = and i64 {d_val}, -4");
        let hdr = self.next_tmp();
        let _ = writeln!(out, "  {hdr} = inttoptr i64 {raw} to ptr");
        let field_idx = if is_keys { 5 } else { 6 };
        let pg = self.next_tmp();
        let _ = writeln!(
            out,
            "  {pg} = getelementptr inbounds %ArchxDictHdr, ptr {hdr}, i32 0, i32 {field_idx}"
        );
        let sptr = self.next_tmp();
        let _ = writeln!(out, "  {sptr} = load ptr, ptr {pg}, align 8");
        let _ = writeln!(out, "  store i64 0, ptr {i_slot}, align 8");
        let _ = writeln!(out, "  store ptr {sptr}, ptr {src_slot}, align 8");
        self.emit_br(&cond_lbl, out);

        self.start_block(&cond_lbl, out);
        let i = self.next_tmp();
        let _ = writeln!(out, "  {i} = load i64, ptr {i_slot}, align 8");
        let more = self.next_tmp();
        let _ = writeln!(out, "  {more} = icmp slt i64 {i}, {len}");
        self.emit_cond_br(&more, &body_lbl, &done_lbl, out);

        self.start_block(&body_lbl, out);
        let sp_base = self.next_tmp();
        let _ = writeln!(out, "  {sp_base} = load ptr, ptr {src_slot}, align 8");
        let ev = if is_keys {
            let kstore = Self::dict_key_storage_ir(elem_ty);
            let kp = self.next_tmp();
            let _ = writeln!(
                out,
                "  {kp} = getelementptr inbounds {kstore}, ptr {sp_base}, i64 {i}"
            );
            self.emit_load_dict_key(elem_ty, &kp, out)
        } else {
            let vmem = elem_mem_ir_type(elem_ty);
            let vp = self.next_tmp();
            let _ = writeln!(
                out,
                "  {vp} = getelementptr inbounds {vmem}, ptr {sp_base}, i64 {i}"
            );
            self.emit_elem_load(elem_ty, &vp, out)
        };
        let cloned = if self.type_needs_drop(elem_ty) {
            self.emit_clone_value(elem_ty, &ev, out)
        } else {
            ev
        };
        let dmem = elem_mem_ir_type(elem_ty);
        let dp = self.next_tmp();
        let _ = writeln!(
            out,
            "  {dp} = getelementptr inbounds {dmem}, ptr {dst_data}, i64 {i}"
        );
        self.emit_elem_store(elem_ty, &cloned, &dp, out);
        let inext = self.next_tmp();
        self.emit_proven_arith(
            out, &inext, "add", "nuw nsw", &i, "1",
            Proof::loop_bound("i", "len <= MAX_ARRAY_LEN"),
            "collection conversion loop index is guarded by i < len and len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64",
        );
        let _ = writeln!(out, "  store i64 {inext}, ptr {i_slot}, align 8");
        self.emit_br(&cond_lbl, out);

        self.start_block(&done_lbl, out);
        let vec = self.build_vec_val(&len, &cap_val, &dst_data, out);
        let res_ty = Type::Array(Box::new(elem_ty.clone()));
        self.stmt_temps.push(TempDrop {
            val: vec.clone(),
            ty: res_ty.clone(),
        });
        Ok((res_ty, vec))
    }

    /// `d.items()` — materialise the dictionary as a `list[tuple[K, V]]` in insertion order.
    ///
    /// This is the Python view `dict.items()` collapsed to a list, which is what the stdlib needs
    /// to iterate a dictionary without a heap-allocated iterator object: the key plane and the
    /// value plane are walked together, each entry is cloned into a fresh tuple, and the tuples
    /// are written into one pre-sized vector. Insertion order is the plane order, so the result
    /// matches CPython's ordering exactly.
    fn emit_extract_dict_items(
        &mut self,
        k_ty: &Type,
        v_ty: &Type,
        d_val: &str,
        out: &mut String,
    ) -> Result<(Type, String)> {
        self.used_vec_type = true;
        self.mark_runtime_type(k_ty);
        self.mark_runtime_type(v_ty);
        let pair_ty = Type::Tuple(vec![k_ty.clone(), v_ty.clone()]);
        let pair_ir = ir_type(&pair_ty);
        let len = self.emit_dict_len(d_val, out);
        let esz = self.emit_elem_sizeof(&pair_ty, out);
        let bytes = self.emit_elem_bytes_val_mul(&len, &esz, out);
        let (dst_data, cap_val) = if !self.region_stack.is_empty() {
            let rslot = self.func_region_slot.clone().unwrap();
            let p = self.next_tmp();
            let _ = writeln!(
                out,
                "  {p} = call fastcc nonnull align 16 ptr @archx_region_alloc(ptr {rslot}, i64 {bytes})"
            );
            (p, "-1".to_string())
        } else {
            let p = self.emit_checked_malloc(&bytes, out);
            let z = self.next_tmp();
            let _ = writeln!(out, "  {z} = icmp eq i64 {len}, 0");
            let c = self.next_tmp();
            let _ = writeln!(out, "  {c} = select i1 {z}, i64 1, i64 {len}");
            (p, c)
        };

        let non_empty = self.next_tmp();
        let _ = writeln!(out, "  {non_empty} = icmp sgt i64 {len}, 0");
        let copy_lbl = self.fresh_label("ditems.copy");
        let cond_lbl = self.fresh_label("ditems.cond");
        let body_lbl = self.fresh_label("ditems.body");
        let done_lbl = self.fresh_label("ditems.done");
        self.emit_cond_br(&non_empty, &copy_lbl, &done_lbl, out);

        let i_slot = self.next_slot("ditems.i");
        let _ = writeln!(self.allocas, "  {i_slot} = alloca i64, align 8");
        let ksrc_slot = self.next_slot("ditems.ksrc");
        let _ = writeln!(self.allocas, "  {ksrc_slot} = alloca ptr, align 8");
        let vsrc_slot = self.next_slot("ditems.vsrc");
        let _ = writeln!(self.allocas, "  {vsrc_slot} = alloca ptr, align 8");

        self.start_block(&copy_lbl, out);
        let raw = self.next_tmp();
        let _ = writeln!(out, "  {raw} = and i64 {d_val}, -4");
        let hdr = self.next_tmp();
        let _ = writeln!(out, "  {hdr} = inttoptr i64 {raw} to ptr");
        let kg = self.next_tmp();
        let _ = writeln!(
            out,
            "  {kg} = getelementptr inbounds %ArchxDictHdr, ptr {hdr}, i32 0, i32 5"
        );
        let kp = self.next_tmp();
        let _ = writeln!(out, "  {kp} = load ptr, ptr {kg}, align 8");
        let vg = self.next_tmp();
        let _ = writeln!(
            out,
            "  {vg} = getelementptr inbounds %ArchxDictHdr, ptr {hdr}, i32 0, i32 6"
        );
        let vp = self.next_tmp();
        let _ = writeln!(out, "  {vp} = load ptr, ptr {vg}, align 8");
        let _ = writeln!(out, "  store i64 0, ptr {i_slot}, align 8");
        let _ = writeln!(out, "  store ptr {kp}, ptr {ksrc_slot}, align 8");
        let _ = writeln!(out, "  store ptr {vp}, ptr {vsrc_slot}, align 8");
        self.emit_br(&cond_lbl, out);

        self.start_block(&cond_lbl, out);
        let i = self.next_tmp();
        let _ = writeln!(out, "  {i} = load i64, ptr {i_slot}, align 8");
        let more = self.next_tmp();
        let _ = writeln!(out, "  {more} = icmp slt i64 {i}, {len}");
        self.emit_cond_br(&more, &body_lbl, &done_lbl, out);

        self.start_block(&body_lbl, out);
        let kbase = self.next_tmp();
        let _ = writeln!(out, "  {kbase} = load ptr, ptr {ksrc_slot}, align 8");
        let kstore = Self::dict_key_storage_ir(k_ty);
        let kep = self.next_tmp();
        let _ = writeln!(
            out,
            "  {kep} = getelementptr inbounds {kstore}, ptr {kbase}, i64 {i}"
        );
        let kv = self.emit_load_dict_key(k_ty, &kep, out);
        let kv = if self.type_needs_drop(k_ty) {
            self.emit_clone_value(k_ty, &kv, out)
        } else {
            kv
        };
        let vbase = self.next_tmp();
        let _ = writeln!(out, "  {vbase} = load ptr, ptr {vsrc_slot}, align 8");
        let vmem = elem_mem_ir_type(v_ty);
        let vep = self.next_tmp();
        let _ = writeln!(
            out,
            "  {vep} = getelementptr inbounds {vmem}, ptr {vbase}, i64 {i}"
        );
        let vv = self.emit_elem_load(v_ty, &vep, out);
        let vv = if self.type_needs_drop(v_ty) {
            self.emit_clone_value(v_ty, &vv, out)
        } else {
            vv
        };

        let pair0 = self.next_tmp();
        let _ = writeln!(out, "  {pair0} = insertvalue {pair_ir} undef, {} {kv}, 0", ir_type(k_ty));
        let pair = self.next_tmp();
        let _ = writeln!(out, "  {pair} = insertvalue {pair_ir} {pair0}, {} {vv}, 1", ir_type(v_ty));

        let dmem = elem_mem_ir_type(&pair_ty);
        let dp = self.next_tmp();
        let _ = writeln!(
            out,
            "  {dp} = getelementptr inbounds {dmem}, ptr {dst_data}, i64 {i}"
        );
        self.emit_elem_store(&pair_ty, &pair, &dp, out);
        let inext = self.next_tmp();
        self.emit_proven_arith(
            out, &inext, "add", "nuw nsw", &i, "1",
            Proof::loop_bound("i", "len <= MAX_ARRAY_LEN"),
            "collection conversion loop index is guarded by i < len and len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64",
        );
        let _ = writeln!(out, "  store i64 {inext}, ptr {i_slot}, align 8");
        self.emit_br(&cond_lbl, out);

        self.start_block(&done_lbl, out);
        let vec = self.build_vec_val(&len, &cap_val, &dst_data, out);
        let res_ty = Type::Array(Box::new(pair_ty));
        self.stmt_temps.push(TempDrop {
            val: vec.clone(),
            ty: res_ty.clone(),
        });
        Ok((res_ty, vec))
    }

    pub(super) fn emit_clear_dict_or_set(
        &mut self,
        k_ty: &Type,
        v_ty: Option<&Type>,
        d_val: &str,
        out: &mut String,
    ) {
        self.used_memset = true;
        let raw = self.next_tmp();
        let _ = writeln!(out, "  {raw} = and i64 {d_val}, -4");
        let nz = self.next_tmp();
        let _ = writeln!(out, "  {nz} = icmp ne i64 {raw}, 0");
        let init_lbl = self.fresh_label("dclr.init");
        let cond_lbl = self.fresh_label("dclr.cond");
        let body_lbl = self.fresh_label("dclr.body");
        let reset_lbl = self.fresh_label("dclr.reset");
        let done_lbl = self.fresh_label("dclr.done");
        self.emit_cond_br(&nz, &init_lbl, &done_lbl, out);

        let i_slot = self.next_slot("dclr.i");
        let _ = writeln!(self.allocas, "  {i_slot} = alloca i64, align 8");

        self.start_block(&init_lbl, out);
        let hdr = self.next_tmp();
        let _ = writeln!(out, "  {hdr} = inttoptr i64 {raw} to ptr");
        let len = self.next_tmp();
        let _ = writeln!(out, "  {len} = load i64, ptr {hdr}, align 8");
        let kg = self.next_tmp();
        let _ = writeln!(
            out,
            "  {kg} = getelementptr inbounds %ArchxDictHdr, ptr {hdr}, i32 0, i32 5"
        );
        let kp = self.next_tmp();
        let _ = writeln!(out, "  {kp} = load ptr, ptr {kg}, align 8");
        let vg = self.next_tmp();
        let _ = writeln!(
            out,
            "  {vg} = getelementptr inbounds %ArchxDictHdr, ptr {hdr}, i32 0, i32 6"
        );
        let vp = self.next_tmp();
        let _ = writeln!(out, "  {vp} = load ptr, ptr {vg}, align 8");
        let _ = writeln!(out, "  store i64 0, ptr {i_slot}, align 8");
        if self.type_needs_drop(k_ty) || v_ty.is_some_and(|vt| self.type_needs_drop(vt)) {
            self.emit_br(&cond_lbl, out);
            self.start_block(&cond_lbl, out);
            let i = self.next_tmp();
            let _ = writeln!(out, "  {i} = load i64, ptr {i_slot}, align 8");
            let more = self.next_tmp();
            let _ = writeln!(out, "  {more} = icmp slt i64 {i}, {len}");
            self.emit_cond_br(&more, &body_lbl, &reset_lbl, out);

            self.start_block(&body_lbl, out);
            if self.type_needs_drop(k_ty) {
                let kstore = Self::dict_key_storage_ir(k_ty);
                let kep = self.next_tmp();
                let _ = writeln!(out, "  {kep} = getelementptr inbounds {kstore}, ptr {kp}, i64 {i}");
                let kv = self.emit_load_dict_key(k_ty, &kep, out);
                self.emit_drop_value(k_ty, &kv, out);
            }
            if let Some(vt) = v_ty {
                if self.type_needs_drop(vt) {
                    let vmem = elem_mem_ir_type(vt);
                    let vep = self.next_tmp();
                    let _ = writeln!(out, "  {vep} = getelementptr inbounds {vmem}, ptr {vp}, i64 {i}");
                    let vv = self.emit_elem_load(vt, &vep, out);
                    self.emit_drop_value(vt, &vv, out);
                }
            }
            let inext = self.next_tmp();
            self.emit_proven_arith(
                out, &inext, "add", "nuw nsw", &i, "1",
                Proof::loop_bound("i", "len <= MAX_ARRAY_LEN"),
                "collection reset loop index is guarded by i < len and len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64",
            );
            let _ = writeln!(out, "  store i64 {inext}, ptr {i_slot}, align 8");
            self.emit_br(&cond_lbl, out);
        } else {
            self.emit_br(&reset_lbl, out);
        }

        self.start_block(&reset_lbl, out);
        let _ = writeln!(out, "  store i64 0, ptr {hdr}, align 8");
        let ug = self.next_tmp();
        let _ = writeln!(
            out,
            "  {ug} = getelementptr inbounds %ArchxDictHdr, ptr {hdr}, i32 0, i32 1"
        );
        let _ = writeln!(out, "  store i64 0, ptr {ug}, align 8");
        let cg = self.next_tmp();
        let _ = writeln!(
            out,
            "  {cg} = getelementptr inbounds %ArchxDictHdr, ptr {hdr}, i32 0, i32 4"
        );
        let ctrl = self.next_tmp();
        let _ = writeln!(out, "  {ctrl} = load ptr, ptr {cg}, align 8");
        let has_c = self.next_tmp();
        let _ = writeln!(out, "  {has_c} = icmp ne ptr {ctrl}, null");
        let mset_lbl = self.fresh_label("dclr.mset");
        self.emit_cond_br(&has_c, &mset_lbl, &done_lbl, out);
        self.start_block(&mset_lbl, out);
        let mg = self.next_tmp();
        let _ = writeln!(
            out,
            "  {mg} = getelementptr inbounds %ArchxDictHdr, ptr {hdr}, i32 0, i32 2"
        );
        let mask = self.next_tmp();
        let _ = writeln!(out, "  {mask} = load i64, ptr {mg}, align 8");
        let clen = self.next_tmp();
        let _ = writeln!(out, "  {clen} = add i64 {mask}, 17");
        let _ = writeln!(
            out,
            "  call void @llvm.memset.p0.i64(ptr nonnull align 1 {ctrl}, i8 -128, i64 {clen}, i1 false)"
        );
        self.emit_br(&done_lbl, out);
        self.start_block(&done_lbl, out);
    }

}
