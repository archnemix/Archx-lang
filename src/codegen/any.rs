//! Adaptive Tier-2 `%ArchxAny` value boxing, runtime-checked unboxing, mixed-type binary/unary
//! operations, and compile-time/runtime `type(x)` & `isinstance(x, T)` introspection.

use std::fmt::Write as _;

use crate::ast::*;
use crate::diag::{Diagnostic, Result, Span};

use super::*;

impl Codegen {
    pub(super) fn eval_expr_as_any(&mut self, expr: &Expr, out: &mut String) -> Result<String> {
        if matches!(&expr.kind, ExprKind::NoneLit) {
            self.mark_runtime_type(&Type::Any);
            self.used_any_rt = true;
            return Ok("zeroinitializer".to_string());
        }
        let (ty, val) = self.eval_expr_typed(expr, Some(&Type::Any), out)?;
        if ty == Type::Any {
            return Ok(val);
        }
        let owned = self.emit_box_any_owned(&ty, &val, expr.span, out)?;
        self.stmt_temps.push(TempDrop {
            val: owned.clone(),
            ty: Type::Any,
        });
        Ok(owned)
    }

    pub(super) fn emit_box_any_owned(
        &mut self,
        ty: &Type,
        val: &str,
        span: Span,
        out: &mut String,
    ) -> Result<String> {
        self.mark_runtime_type(&Type::Any);
        self.used_any_rt = true;

        if *ty == Type::Any {
            if self.claim_stmt_temp(val) {
                return Ok(val.to_string());
            }
            return Ok(self.emit_clone_value(&Type::Any, val, out));
        }

        let owned_val = if self.type_needs_drop(ty) {
            if self.claim_stmt_temp(val) {
                val.to_string()
            } else {
                self.emit_clone_value(ty, val, out)
            }
        } else {
            val.to_string()
        };

        match ty {
            Type::Void => Ok("zeroinitializer".to_string()),
            Type::Bool => {
                let z = self.next_tmp();
                let _ = writeln!(out, "  {z} = zext i1 {owned_val} to i64");
                let r = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {r} = insertvalue %ArchxAny {{ i64 1, i64 0, i64 0 }}, i64 {z}, 1"
                );
                Ok(r)
            }
            Type::Int => {
                let r = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {r} = insertvalue %ArchxAny {{ i64 2, i64 0, i64 0 }}, i64 {owned_val}, 1"
                );
                Ok(r)
            }
            Type::Float => {
                let bits = self.next_tmp();
                let _ = writeln!(out, "  {bits} = bitcast double {owned_val} to i64");
                let r = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {r} = insertvalue %ArchxAny {{ i64 3, i64 0, i64 0 }}, i64 {bits}, 1"
                );
                Ok(r)
            }
            Type::Str => {
                let w0 = self.next_tmp();
                let _ = writeln!(out, "  {w0} = extractvalue %ArchxStr {owned_val}, 0");
                let w1 = self.next_tmp();
                let _ = writeln!(out, "  {w1} = extractvalue %ArchxStr {owned_val}, 1");
                let r0 = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {r0} = insertvalue %ArchxAny {{ i64 4, i64 0, i64 0 }}, i64 {w0}, 1"
                );
                let r1 = self.next_tmp();
                let _ = writeln!(out, "  {r1} = insertvalue %ArchxAny {r0}, i64 {w1}, 2");
                Ok(r1)
            }
            Type::Fn { params, ret } => {
                // AX-049: tag 9 carries the closure-environment pointer (`%ArchxFn` value is one
                // pointer). Box owns a reference; `emit_box_any_owned` already cloned it above.
                let _ = (params, ret);
                let env_int = self.next_tmp();
                let _ = writeln!(out, "  {env_int} = ptrtoint ptr {owned_val} to i64");
                let r = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {r} = insertvalue %ArchxAny {{ i64 9, i64 0, i64 0 }}, i64 {env_int}, 1"
                );
                Ok(r)
            }
            Type::Array(elem_ty) => {
                let any_vec = if **elem_ty == Type::Any {
                    owned_val
                } else {
                    self.emit_convert_typed_vec_to_any_vec(elem_ty, &owned_val, span, out)?
                };
                Ok(self.emit_wrap_any_vec_cell(&any_vec, out))
            }
            Type::Dict(k_ty, v_ty) => {
                let any_d = if **k_ty == Type::Any && **v_ty == Type::Any {
                    owned_val
                } else {
                    self.emit_convert_typed_dict_to_any(k_ty, Some(v_ty), &owned_val, span, out)?
                };
                let r = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {r} = insertvalue %ArchxAny {{ i64 6, i64 0, i64 0 }}, i64 {any_d}, 1"
                );
                Ok(r)
            }
            Type::Set(elem_ty) => {
                let any_s = if **elem_ty == Type::Any {
                    owned_val
                } else {
                    self.emit_convert_typed_dict_to_any(elem_ty, None, &owned_val, span, out)?
                };
                let r = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {r} = insertvalue %ArchxAny {{ i64 7, i64 0, i64 0 }}, i64 {any_s}, 1"
                );
                Ok(r)
            }
            Type::BigInt => {
                // AX-027: the small form boxes exactly like `int` (tag 2) so `d[2**3]` finds
                // `d[8]` and cross-numeric equality holds; only heap values take tag 8.
                self.used_bigint = true;
                let bw0 = self.next_tmp();
                let _ = writeln!(out, "  {bw0} = extractvalue %ArchxBig {owned_val}, 0");
                let bh = self.next_tmp();
                let _ = writeln!(out, "  {bh} = extractvalue %ArchxBig {owned_val}, 1");
                let bhn = self.next_tmp();
                let _ = writeln!(out, "  {bhn} = icmp eq ptr {bh}, null");
                let small_lbl = self.fresh_label("boxbig.small");
                let heap_lbl = self.fresh_label("boxbig.heap");
                let done_lbl = self.fresh_label("boxbig.done");
                self.emit_cond_br(&bhn, &small_lbl, &heap_lbl, out);
                self.start_block(&small_lbl, out);
                let rs = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {rs} = insertvalue %ArchxAny {{ i64 2, i64 0, i64 0 }}, i64 {bw0}, 1"
                );
                self.emit_br(&done_lbl, out);
                self.start_block(&heap_lbl, out);
                let bhi = self.next_tmp();
                let _ = writeln!(out, "  {bhi} = ptrtoint ptr {bh} to i64");
                let rh0 = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {rh0} = insertvalue %ArchxAny {{ i64 8, i64 0, i64 0 }}, i64 {bw0}, 1"
                );
                let rh1 = self.next_tmp();
                let _ = writeln!(out, "  {rh1} = insertvalue %ArchxAny {rh0}, i64 {bhi}, 2");
                self.emit_br(&done_lbl, out);
                self.start_block(&done_lbl, out);
                let r = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {r} = phi %ArchxAny [ {rs}, %{small_lbl} ], [ {rh1}, %{heap_lbl} ]"
                );
                Ok(r)
            }
            Type::Optional(inner) => {
                let opt_ir = ir_type(ty);
                let has = self.next_tmp();
                let _ = writeln!(out, "  {has} = extractvalue {opt_ir} {owned_val}, 0");
                let res_slot = self.next_slot("boxopt.res");
                let _ = writeln!(self.allocas, "  {res_slot} = alloca %ArchxAny, align 8");
                let _ = writeln!(
                    out,
                    "  store %ArchxAny zeroinitializer, ptr {res_slot}, align 8"
                );
                let some_lbl = self.fresh_label("boxopt.some");
                let done_lbl = self.fresh_label("boxopt.done");
                self.emit_cond_br(&has, &some_lbl, &done_lbl, out);

                self.start_block(&some_lbl, out);
                let iv = self.next_tmp();
                let _ = writeln!(out, "  {iv} = extractvalue {opt_ir} {owned_val}, 1");
                if self.type_needs_drop(inner) {
                    self.stmt_temps.push(TempDrop {
                        val: iv.clone(),
                        ty: (**inner).clone(),
                    });
                }
                let boxed = self.emit_box_any_owned(inner, &iv, span, out)?;
                let _ = writeln!(out, "  store %ArchxAny {boxed}, ptr {res_slot}, align 8");
                self.emit_br(&done_lbl, out);

                self.start_block(&done_lbl, out);
                let r = self.next_tmp();
                let _ = writeln!(out, "  {r} = load %ArchxAny, ptr {res_slot}, align 8");
                Ok(r)
            }
            Type::Tuple(items) => {
                let tup_ir = ir_type(ty);
                let count = items.len();
                if count == 0 {
                    let vec = self.build_vec_val("0", "0", "null", out);
                    return Ok(self.emit_wrap_any_tuple_cell(&vec, out));
                }
                let bytes = (count * 24).to_string();
                let dst = self.emit_checked_malloc(&bytes, out);
                for (i, item_ty) in items.iter().enumerate() {
                    let fv = self.next_tmp();
                    let _ = writeln!(out, "  {fv} = extractvalue {tup_ir} {owned_val}, {i}");
                    if self.type_needs_drop(item_ty) {
                        self.stmt_temps.push(TempDrop {
                            val: fv.clone(),
                            ty: item_ty.clone(),
                        });
                    }
                    let boxed = self.emit_box_any_owned(item_ty, &fv, span, out)?;
                    let dp = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {dp} = getelementptr inbounds %ArchxAny, ptr {dst}, i64 {i}"
                    );
                    let _ = writeln!(out, "  store %ArchxAny {boxed}, ptr {dp}, align 8");
                }
                let c_str = count.to_string();
                let vec = self.build_vec_val(&c_str, &c_str, &dst, out);
                Ok(self.emit_wrap_any_tuple_cell(&vec, out))
            }
            Type::Struct(sname) if self.hierarchy.is_boxed(sname) => {
                // AX-052: polymorphic class/trait handles box as tag 12 carrying the object
                // pointer cell in w1 and the dynamic type descriptor pointer in w2. The vtable
                // header gives the runtime class even when the static type is a base/trait.
                let obj = self.emit_handle_to_obj(sname, &owned_val, out);
                let desci = self.emit_obj_desc_i64(&obj, out);
                let (cell, alloc_tag) = if !self.region_stack.is_empty() {
                    let rslot = self.func_region_slot.clone().unwrap();
                    let p = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {p} = call fastcc nonnull align 16 ptr @archx_region_alloc(ptr {rslot}, i64 8)"
                    );
                    (p, 2_i64)
                } else {
                    let p = self.emit_checked_malloc("8", out);
                    (p, 1_i64)
                };
                let _ = writeln!(out, "  store ptr {obj}, ptr {cell}, align 8");
                let pi = self.next_tmp();
                let _ = writeln!(out, "  {pi} = ptrtoint ptr {cell} to i64");
                let tagged = self.next_tmp();
                let _ = writeln!(out, "  {tagged} = or i64 {pi}, {alloc_tag}");
                let r0 = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {r0} = insertvalue %ArchxAny {{ i64 12, i64 0, i64 0 }}, i64 {tagged}, 1"
                );
                let r1 = self.next_tmp();
                let _ = writeln!(out, "  {r1} = insertvalue %ArchxAny {r0}, i64 {desci}, 2");
                Ok(r1)
            }
            Type::Struct(sname) | Type::Enum(sname) => {
                // AX-060: user types box as tag 11 with a heap/region cell holding the aggregate
                // value inline and the stable type-id in word 2 (used by isinstance/type(x) and
                // the runtime drop/clone dispatchers).
                let is_enum = matches!(ty, Type::Enum(_));
                let tid = any_user_type_id(is_enum, sname);
                let ty_ir = ir_type(ty);
                let align = ir_align(ty);
                let szp = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {szp} = getelementptr inbounds {ty_ir}, ptr null, i32 1"
                );
                let sz = self.next_tmp();
                let _ = writeln!(out, "  {sz} = ptrtoint ptr {szp} to i64");
                let (cell, alloc_tag) = if !self.region_stack.is_empty() {
                    let rslot = self.func_region_slot.clone().unwrap();
                    let p = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {p} = call fastcc nonnull align 16 ptr @archx_region_alloc(ptr {rslot}, i64 {sz})"
                    );
                    (p, 2_i64)
                } else {
                    let p = self.emit_checked_malloc(&sz, out);
                    (p, 1_i64)
                };
                let _ = writeln!(
                    out,
                    "  store {ty_ir} {owned_val}, ptr {cell}, align {align}"
                );
                let pi = self.next_tmp();
                let _ = writeln!(out, "  {pi} = ptrtoint ptr {cell} to i64");
                let tagged = self.next_tmp();
                let _ = writeln!(out, "  {tagged} = or i64 {pi}, {alloc_tag}");
                let r0 = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {r0} = insertvalue %ArchxAny {{ i64 11, i64 0, i64 0 }}, i64 {tagged}, 1"
                );
                let r1 = self.next_tmp();
                let _ = writeln!(out, "  {r1} = insertvalue %ArchxAny {r0}, i64 {tid}, 2");
                Ok(r1)
            }
            Type::GenericInst { .. } => Err(Diagnostic::new(
                format!(
                    "cannot box `{}` into dynamic `any`; keep it statically typed",
                    ty.name()
                ),
                span,
            )),
            Type::Ptr | Type::CStr | Type::Exception => Err(Diagnostic::new(
                format!(
                    "cannot box `{}` into dynamic `any`; keep it statically typed",
                    ty.name()
                ),
                span,
            )),
            Type::Result { .. } => Err(Diagnostic::new(
                format!(
                    "cannot box `{}` into dynamic `any`; keep it statically typed and match on `Ok`/`Err`",
                    ty.name()
                ),
                span,
            )),
            Type::Any => unreachable!(),
        }
    }

    pub(super) fn emit_wrap_any_vec_cell(&mut self, any_vec: &str, out: &mut String) -> String {
        self.emit_wrap_any_cell_tag(any_vec, 5, out)
    }

    /// AX-054: wrap a `%ArchxVec` of `%ArchxAny` in the tag-10 dynamic tuple cell used by
    /// compat `*args`. The cell layout is identical to a boxed list; the tag distinguishes the
    /// Python `tuple` repr/index/len/iteration semantics.
    pub(super) fn emit_wrap_any_tuple_cell(&mut self, any_vec: &str, out: &mut String) -> String {
        self.emit_wrap_any_cell_tag(any_vec, 10, out)
    }

    fn emit_wrap_any_cell_tag(&mut self, any_vec: &str, tag: i64, out: &mut String) -> String {
        let (cell_ptr, alloc_tag) = if !self.region_stack.is_empty() {
            let rslot = self.func_region_slot.clone().unwrap();
            let p = self.next_tmp();
            let _ = writeln!(
                out,
                "  {p} = call fastcc nonnull align 16 ptr @archx_region_alloc(ptr {rslot}, i64 24)"
            );
            (p, 2_i64)
        } else {
            let p = self.emit_checked_malloc("24", out);
            (p, 1_i64)
        };
        let _ = writeln!(out, "  store %ArchxVec {any_vec}, ptr {cell_ptr}, align 8");
        let pi = self.next_tmp();
        let _ = writeln!(out, "  {pi} = ptrtoint ptr {cell_ptr} to i64");
        let tagged = self.next_tmp();
        let _ = writeln!(out, "  {tagged} = or i64 {pi}, {alloc_tag}");
        let r0 = self.next_tmp();
        let _ = writeln!(
            out,
            "  {r0} = insertvalue %ArchxAny {{ i64 {tag}, i64 0, i64 0 }}, i64 {tagged}, 1"
        );
        r0
    }

    fn emit_convert_typed_vec_to_any_vec(
        &mut self,
        elem_ty: &Type,
        vec_val: &str,
        span: Span,
        out: &mut String,
    ) -> Result<String> {
        let len = self.next_tmp();
        let _ = writeln!(out, "  {len} = extractvalue %ArchxVec {vec_val}, 0");
        let src_data = self.next_tmp();
        let _ = writeln!(out, "  {src_data} = extractvalue %ArchxVec {vec_val}, 2");

        let bytes = self.emit_elem_bytes_mul(&len, 24, out);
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

        let i_slot = self.next_slot("boxvec.i");
        let _ = writeln!(self.allocas, "  {i_slot} = alloca i64, align 8");
        let _ = writeln!(out, "  store i64 0, ptr {i_slot}, align 8");
        let cond_lbl = self.fresh_label("boxvec.cond");
        let body_lbl = self.fresh_label("boxvec.body");
        let done_lbl = self.fresh_label("boxvec.done");
        self.emit_br(&cond_lbl, out);

        self.start_block(&cond_lbl, out);
        let i = self.next_tmp();
        let _ = writeln!(out, "  {i} = load i64, ptr {i_slot}, align 8");
        let more = self.next_tmp();
        let _ = writeln!(out, "  {more} = icmp slt i64 {i}, {len}");
        self.emit_cond_br(&more, &body_lbl, &done_lbl, out);

        self.start_block(&body_lbl, out);
        let mem_ty = elem_mem_ir_type(elem_ty);
        let sp = self.next_tmp();
        let _ = writeln!(
            out,
            "  {sp} = getelementptr inbounds {mem_ty}, ptr {src_data}, i64 {i}"
        );
        let ev = self.emit_elem_load(elem_ty, &sp, out);
        let boxed = self.emit_box_any_owned(elem_ty, &ev, span, out)?;
        let dp = self.next_tmp();
        let _ = writeln!(
            out,
            "  {dp} = getelementptr inbounds %ArchxAny, ptr {dst_data}, i64 {i}"
        );
        let _ = writeln!(out, "  store %ArchxAny {boxed}, ptr {dp}, align 8");
        let inext = self.next_tmp();
        self.emit_proven_arith(
            out, &inext, "add", "nuw nsw", &i, "1",
            Proof::loop_bound("i", "len <= MAX_ARRAY_LEN"),
            "typed-to-any conversion loop index is guarded by i < len and len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64",
        );
        let _ = writeln!(out, "  store i64 {inext}, ptr {i_slot}, align 8");
        self.emit_br(&cond_lbl, out);

        self.start_block(&done_lbl, out);
        self.emit_drop_value(&Type::Array(Box::new(elem_ty.clone())), vec_val, out);
        Ok(self.build_vec_val(&len, &cap_val, &dst_data, out))
    }

    fn emit_convert_typed_dict_to_any(
        &mut self,
        k_ty: &Type,
        v_ty: Option<&Type>,
        d_val: &str,
        span: Span,
        out: &mut String,
    ) -> Result<String> {
        let meta = Self::dict_meta_word(&Type::Any, v_ty.map(|_| &Type::Any));
        let rarg = self.active_region_arg();
        let dst = self.next_tmp();
        let _ = writeln!(
            out,
            "  {dst} = call fastcc i64 @archx_dict_new(i64 {meta}, ptr {rarg})"
        );

        let raw = self.next_tmp();
        let _ = writeln!(out, "  {raw} = and i64 {d_val}, -4");
        let non_z = self.next_tmp();
        let _ = writeln!(out, "  {non_z} = icmp ne i64 {raw}, 0");
        let init_lbl = self.fresh_label("boxd.init");
        let cond_lbl = self.fresh_label("boxd.cond");
        let body_lbl = self.fresh_label("boxd.body");
        let done_lbl = self.fresh_label("boxd.done");
        self.emit_cond_br(&non_z, &init_lbl, &done_lbl, out);

        let i_slot = self.next_slot("boxd.i");
        let _ = writeln!(self.allocas, "  {i_slot} = alloca i64, align 8");
        let len_slot = self.next_slot("boxd.len");
        let _ = writeln!(self.allocas, "  {len_slot} = alloca i64, align 8");
        let kp_slot = self.next_slot("boxd.kp");
        let _ = writeln!(self.allocas, "  {kp_slot} = alloca ptr, align 8");
        let vp_slot = self.next_slot("boxd.vp");
        let _ = writeln!(self.allocas, "  {vp_slot} = alloca ptr, align 8");

        self.start_block(&init_lbl, out);
        let hdr = self.next_tmp();
        let _ = writeln!(out, "  {hdr} = inttoptr i64 {raw} to ptr");
        let len = self.next_tmp();
        let _ = writeln!(out, "  {len} = load i64, ptr {hdr}, align 8");
        let kgep = self.next_tmp();
        let _ = writeln!(
            out,
            "  {kgep} = getelementptr inbounds %ArchxDictHdr, ptr {hdr}, i32 0, i32 5"
        );
        let kptr = self.next_tmp();
        let _ = writeln!(out, "  {kptr} = load ptr, ptr {kgep}, align 8");
        let vgep = self.next_tmp();
        let _ = writeln!(
            out,
            "  {vgep} = getelementptr inbounds %ArchxDictHdr, ptr {hdr}, i32 0, i32 6"
        );
        let vptr = self.next_tmp();
        let _ = writeln!(out, "  {vptr} = load ptr, ptr {vgep}, align 8");
        let _ = writeln!(out, "  store i64 0, ptr {i_slot}, align 8");
        let _ = writeln!(out, "  store i64 {len}, ptr {len_slot}, align 8");
        let _ = writeln!(out, "  store ptr {kptr}, ptr {kp_slot}, align 8");
        let _ = writeln!(out, "  store ptr {vptr}, ptr {vp_slot}, align 8");
        self.emit_br(&cond_lbl, out);

        self.start_block(&cond_lbl, out);
        let i = self.next_tmp();
        let _ = writeln!(out, "  {i} = load i64, ptr {i_slot}, align 8");
        let lcur = self.next_tmp();
        let _ = writeln!(out, "  {lcur} = load i64, ptr {len_slot}, align 8");
        let more = self.next_tmp();
        let _ = writeln!(out, "  {more} = icmp slt i64 {i}, {lcur}");
        self.emit_cond_br(&more, &body_lbl, &done_lbl, out);

        self.start_block(&body_lbl, out);
        let kp_cur = self.next_tmp();
        let _ = writeln!(out, "  {kp_cur} = load ptr, ptr {kp_slot}, align 8");
        let key_store_ty = Self::dict_key_storage_ir(k_ty);
        let kep = self.next_tmp();
        let _ = writeln!(
            out,
            "  {kep} = getelementptr inbounds {key_store_ty}, ptr {kp_cur}, i64 {i}"
        );
        let kval = self.emit_load_dict_key(k_ty, &kep, out);
        let k_any = self.emit_box_any_owned(k_ty, &kval, span, out)?;
        let up = self.next_tmp();
        let _ = writeln!(
            out,
            "  {up} = call fastcc {{ i64, i1 }} @archx_dict_upsert_any(i64 {dst}, %ArchxAny {k_any})"
        );
        let _ = writeln!(out, "  call fastcc void @archx_any_drop(%ArchxAny {k_any})");
        if let Some(vt) = v_ty {
            let didx = self.next_tmp();
            let _ = writeln!(out, "  {didx} = extractvalue {{ i64, i1 }} {up}, 0");
            let vp_cur = self.next_tmp();
            let _ = writeln!(out, "  {vp_cur} = load ptr, ptr {vp_slot}, align 8");
            let vmem = elem_mem_ir_type(vt);
            let vep = self.next_tmp();
            let _ = writeln!(
                out,
                "  {vep} = getelementptr inbounds {vmem}, ptr {vp_cur}, i64 {i}"
            );
            let vval = self.emit_elem_load(vt, &vep, out);
            let v_any = self.emit_box_any_owned(vt, &vval, span, out)?;
            let draw = self.next_tmp();
            let _ = writeln!(out, "  {draw} = and i64 {dst}, -4");
            let dhdr = self.next_tmp();
            let _ = writeln!(out, "  {dhdr} = inttoptr i64 {draw} to ptr");
            let dvg = self.next_tmp();
            let _ = writeln!(
                out,
                "  {dvg} = getelementptr inbounds %ArchxDictHdr, ptr {dhdr}, i32 0, i32 6"
            );
            let dvp = self.next_tmp();
            let _ = writeln!(out, "  {dvp} = load ptr, ptr {dvg}, align 8");
            let dep = self.next_tmp();
            let _ = writeln!(
                out,
                "  {dep} = getelementptr inbounds %ArchxAny, ptr {dvp}, i64 {didx}"
            );
            let _ = writeln!(out, "  store %ArchxAny {v_any}, ptr {dep}, align 8");
        }
        let inext = self.next_tmp();
        self.emit_proven_arith(
            out, &inext, "add", "nuw nsw", &i, "1",
            Proof::loop_bound("i", "len <= MAX_ARRAY_LEN"),
            "typed-to-any conversion loop index is guarded by i < len and len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64",
        );
        let _ = writeln!(out, "  store i64 {inext}, ptr {i_slot}, align 8");
        self.emit_br(&cond_lbl, out);

        self.start_block(&done_lbl, out);
        let src_ty = match v_ty {
            Some(vt) => Type::Dict(Box::new(k_ty.clone()), Box::new(vt.clone())),
            None => Type::Set(Box::new(k_ty.clone())),
        };
        self.emit_drop_value(&src_ty, d_val, out);
        Ok(dst)
    }

    /// Runtime-checked unboxing from `%ArchxAny` into a statically typed value (`expected`).
    pub(super) fn emit_unbox_any(
        &mut self,
        expected: &Type,
        any_val: &str,
        span: Span,
        out: &mut String,
    ) -> Result<String> {
        self.mark_runtime_type(&Type::Any);
        self.used_any_rt = true;
        self.used_type_fail = true;

        let tag = self.next_tmp();
        let _ = writeln!(out, "  {tag} = extractvalue %ArchxAny {any_val}, 0");
        let w1 = self.next_tmp();
        let _ = writeln!(out, "  {w1} = extractvalue %ArchxAny {any_val}, 1");

        match expected {
            Type::Int => {
                let ok = self.next_tmp();
                let _ = writeln!(out, "  {ok} = icmp eq i64 {tag}, 2");
                self.emit_type_guard(&ok, "expected `int` from dynamic `any` value", span, out);
                Ok(w1)
            }
            Type::Bool => {
                let ok = self.next_tmp();
                let _ = writeln!(out, "  {ok} = icmp eq i64 {tag}, 1");
                self.emit_type_guard(&ok, "expected `bool` from dynamic `any` value", span, out);
                let b = self.next_tmp();
                let _ = writeln!(out, "  {b} = icmp ne i64 {w1}, 0");
                Ok(b)
            }
            Type::Float => {
                let is_f = self.next_tmp();
                let _ = writeln!(out, "  {is_f} = icmp eq i64 {tag}, 3");
                let is_i = self.next_tmp();
                let _ = writeln!(out, "  {is_i} = icmp eq i64 {tag}, 2");
                let ok = self.next_tmp();
                let _ = writeln!(out, "  {ok} = or i1 {is_f}, {is_i}");
                self.emit_type_guard(&ok, "expected `float` from dynamic `any` value", span, out);
                let df = self.next_tmp();
                let _ = writeln!(out, "  {df} = bitcast i64 {w1} to double");
                let di = self.next_tmp();
                let _ = writeln!(out, "  {di} = sitofp i64 {w1} to double");
                let r = self.next_tmp();
                let _ = writeln!(out, "  {r} = select i1 {is_f}, double {df}, double {di}");
                Ok(r)
            }
            Type::Str => {
                let ok = self.next_tmp();
                let _ = writeln!(out, "  {ok} = icmp eq i64 {tag}, 4");
                self.emit_type_guard(&ok, "expected `str` from dynamic `any` value", span, out);
                let w2 = self.next_tmp();
                let _ = writeln!(out, "  {w2} = extractvalue %ArchxAny {any_val}, 2");
                let s0 = self.next_tmp();
                let _ = writeln!(out, "  {s0} = insertvalue %ArchxStr poison, i64 {w1}, 0");
                let s1 = self.next_tmp();
                let _ = writeln!(out, "  {s1} = insertvalue %ArchxStr {s0}, i64 {w2}, 1");
                let cloned = self.emit_clone_value(&Type::Str, &s1, out);
                self.stmt_temps.push(TempDrop {
                    val: cloned.clone(),
                    ty: Type::Str,
                });
                Ok(cloned)
            }
            Type::Fn { params, ret } => {
                let expected_ty = Type::Fn {
                    params: params.clone(),
                    ret: ret.clone(),
                };
                let ok = self.next_tmp();
                let _ = writeln!(out, "  {ok} = icmp eq i64 {tag}, 9");
                self.emit_type_guard(
                    &ok,
                    &format!(
                        "expected `{}` from dynamic `any` value",
                        expected_ty.name()
                    ),
                    span,
                    out,
                );
                let envp = self.next_tmp();
                let _ = writeln!(out, "  {envp} = inttoptr i64 {w1} to ptr");
                // Signature check: closing over the signature id keeps an unboxed call safe.
                let sig_key = self.fn_sig_key(&expected_ty);
                let sigp = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {sigp} = getelementptr inbounds {{ i64, ptr, ptr, ptr, i64 }}, ptr {envp}, i32 0, i32 4"
                );
                let sigv = self.next_tmp();
                let _ = writeln!(out, "  {sigv} = load i64, ptr {sigp}, align 8");
                let sig_ok = self.next_tmp();
                let _ = writeln!(out, "  {sig_ok} = icmp eq i64 {sigv}, {sig_key}");
                self.emit_type_guard(
                    &sig_ok,
                    "dynamic `any` function has a different signature",
                    span,
                    out,
                );
                let cloned = self.emit_clone_value(&expected_ty, &envp, out);
                self.stmt_temps.push(TempDrop {
                    val: cloned.clone(),
                    ty: expected_ty,
                });
                Ok(cloned)
            }
            Type::Array(elem_ty) if **elem_ty == Type::Any => {
                let ok = self.next_tmp();
                let _ = writeln!(out, "  {ok} = icmp eq i64 {tag}, 5");
                self.emit_type_guard(&ok, "expected `list` from dynamic `any` value", span, out);
                let raw = self.next_tmp();
                let _ = writeln!(out, "  {raw} = and i64 {w1}, -4");
                let lp = self.next_tmp();
                let _ = writeln!(out, "  {lp} = inttoptr i64 {raw} to ptr");
                let vec = self.next_tmp();
                let _ = writeln!(out, "  {vec} = load %ArchxVec, ptr {lp}, align 8");
                let cloned = self.emit_clone_value(expected, &vec, out);
                self.stmt_temps.push(TempDrop {
                    val: cloned.clone(),
                    ty: expected.clone(),
                });
                Ok(cloned)
            }
            Type::Dict(k, v) if **k == Type::Any && **v == Type::Any => {
                let ok = self.next_tmp();
                let _ = writeln!(out, "  {ok} = icmp eq i64 {tag}, 6");
                self.emit_type_guard(&ok, "expected `dict` from dynamic `any` value", span, out);
                let cloned = self.emit_clone_value(expected, &w1, out);
                self.stmt_temps.push(TempDrop {
                    val: cloned.clone(),
                    ty: expected.clone(),
                });
                Ok(cloned)
            }
            Type::Set(e) if **e == Type::Any => {
                let ok = self.next_tmp();
                let _ = writeln!(out, "  {ok} = icmp eq i64 {tag}, 7");
                self.emit_type_guard(&ok, "expected `set` from dynamic `any` value", span, out);
                let cloned = self.emit_clone_value(expected, &w1, out);
                self.stmt_temps.push(TempDrop {
                    val: cloned.clone(),
                    ty: expected.clone(),
                });
                Ok(cloned)
            }
            Type::BigInt => {
                // Accept a boxed big int (tag 8) or a plain boxed `int` (tag 2): both are `int`.
                self.used_bigint = true;
                let is_b = self.next_tmp();
                let _ = writeln!(out, "  {is_b} = icmp eq i64 {tag}, 8");
                let is_i = self.next_tmp();
                let _ = writeln!(out, "  {is_i} = icmp eq i64 {tag}, 2");
                let ok = self.next_tmp();
                let _ = writeln!(out, "  {ok} = or i1 {is_b}, {is_i}");
                self.emit_type_guard(&ok, "expected `int` from dynamic `any` value", span, out);
                let w2 = self.next_tmp();
                let _ = writeln!(out, "  {w2} = extractvalue %ArchxAny {any_val}, 2");
                let hp = self.next_tmp();
                let _ = writeln!(out, "  {hp} = inttoptr i64 {w2} to ptr");
                let hp2 = self.next_tmp();
                let _ = writeln!(out, "  {hp2} = select i1 {is_b}, ptr {hp}, ptr null");
                let b0 = self.next_tmp();
                let _ = writeln!(out, "  {b0} = insertvalue %ArchxBig poison, i64 {w1}, 0");
                let b1 = self.next_tmp();
                let _ = writeln!(out, "  {b1} = insertvalue %ArchxBig {b0}, ptr {hp2}, 1");
                // The `any` keeps its own heap copy; hand out a clone so drops stay paired.
                let c = self.emit_clone_value(&Type::BigInt, &b1, out);
                self.stmt_temps.push(TempDrop {
                    val: c.clone(),
                    ty: Type::BigInt,
                });
                Ok(c)
            }
            Type::Struct(sname) if self.hierarchy.is_boxed(sname) => {
                // AX-052: unbox tag 12 when the dynamic class descriptor is the expected class,
                // a subclass, or implements the expected trait.
                let expected_names: Vec<String> = self
                    .structs
                    .keys()
                    .filter(|n| {
                        self.hierarchy.is_boxed(n)
                            && !self.hierarchy.is_trait(n)
                            && self.hierarchy.is_subtype(n, sname)
                    })
                    .cloned()
                    .collect();
                let ok = if expected_names.is_empty() {
                    "false".to_string()
                } else {
                    let w2 = self.next_tmp();
                    let _ = writeln!(out, "  {w2} = extractvalue %ArchxAny {any_val}, 2");
                    let is12 = self.next_tmp();
                    let _ = writeln!(out, "  {is12} = icmp eq i64 {tag}, 12");
                    let sub = self.emit_desc_is_subtype(&w2, sname, out);
                    let both = self.next_tmp();
                    let _ = writeln!(out, "  {both} = and i1 {is12}, {sub}");
                    both
                };
                self.emit_type_guard(
                    &ok,
                    &format!("expected `{sname}` from dynamic `any` value"),
                    span,
                    out,
                );
                let raw = self.next_tmp();
                let _ = writeln!(out, "  {raw} = and i64 {w1}, -4");
                let cell = self.next_tmp();
                let _ = writeln!(out, "  {cell} = inttoptr i64 {raw} to ptr");
                let obj = self.next_tmp();
                let _ = writeln!(out, "  {obj} = load ptr, ptr {cell}, align 8");
                let handle = self.emit_obj_to_handle(sname, &obj, out);
                let cloned = self.emit_handle_clone(sname, &handle, out);
                self.stmt_temps.push(TempDrop {
                    val: cloned.clone(),
                    ty: expected.clone(),
                });
                Ok(cloned)
            }
            Type::Struct(sname) | Type::Enum(sname) => {
                let is_enum = matches!(expected, Type::Enum(_));
                let tid = any_user_type_id(is_enum, sname);
                let w2 = self.next_tmp();
                let _ = writeln!(out, "  {w2} = extractvalue %ArchxAny {any_val}, 2");
                let is10 = self.next_tmp();
                let _ = writeln!(out, "  {is10} = icmp eq i64 {tag}, 11");
                let isid = self.next_tmp();
                let _ = writeln!(out, "  {isid} = icmp eq i64 {w2}, {tid}");
                let ok = self.next_tmp();
                let _ = writeln!(out, "  {ok} = and i1 {is10}, {isid}");
                self.emit_type_guard(
                    &ok,
                    &format!("expected `{sname}` from dynamic `any` value"),
                    span,
                    out,
                );
                let raw = self.next_tmp();
                let _ = writeln!(out, "  {raw} = and i64 {w1}, -4");
                let cp = self.next_tmp();
                let _ = writeln!(out, "  {cp} = inttoptr i64 {raw} to ptr");
                let ty_ir = ir_type(expected);
                let align = ir_align(expected);
                let tv = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {tv} = load {ty_ir}, ptr {cp}, align {align}"
                );
                let cloned = self.emit_clone_value(expected, &tv, out);
                self.stmt_temps.push(TempDrop {
                    val: cloned.clone(),
                    ty: expected.clone(),
                });
                Ok(cloned)
            }
            Type::Optional(inner) => {
                let opt_ir = ir_type(expected);
                let align = ir_align(expected);
                let res_slot = self.next_slot("unboxopt.res");
                let _ = writeln!(self.allocas, "  {res_slot} = alloca {opt_ir}, align {align}");
                let _ = writeln!(
                    out,
                    "  store {opt_ir} zeroinitializer, ptr {res_slot}, align {align}"
                );
                let is_none = self.next_tmp();
                let _ = writeln!(out, "  {is_none} = icmp eq i64 {tag}, 0");
                let some_lbl = self.fresh_label("unboxopt.some");
                let done_lbl = self.fresh_label("unboxopt.done");
                self.emit_cond_br(&is_none, &done_lbl, &some_lbl, out);

                self.start_block(&some_lbl, out);
                let unboxed = self.emit_unbox_any(inner, any_val, span, out)?;
                let _ = self.claim_stmt_temp(&unboxed);
                let s0 = self.next_tmp();
                let _ = writeln!(out, "  {s0} = insertvalue {opt_ir} undef, i1 1, 0");
                let s1 = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {s1} = insertvalue {opt_ir} {s0}, {} {unboxed}, 1",
                    ir_type(inner)
                );
                let _ = writeln!(out, "  store {opt_ir} {s1}, ptr {res_slot}, align {align}");
                self.emit_br(&done_lbl, out);

                self.start_block(&done_lbl, out);
                let loaded = self.next_tmp();
                let _ = writeln!(out, "  {loaded} = load {opt_ir}, ptr {res_slot}, align {align}");
                if self.type_needs_drop(expected) {
                    self.stmt_temps.push(TempDrop {
                        val: loaded.clone(),
                        ty: expected.clone(),
                    });
                }
                Ok(loaded)
            }
            _ => Err(Diagnostic::new(
                format!(
                    "cannot implicitly unbox dynamic `any` into static `{}`",
                    expected.name()
                ),
                span,
            )),
        }
    }

    /// Stores the packed source span (`line << 32 | col`) for native runtime traps. Compat
    /// failures carry their line through the exception traceback frame pushed at the call site and
    /// do not touch the slot, keeping the fast compat path free of extra stores.
    pub(super) fn emit_any_loc(&mut self, span: Span, out: &mut String) {
        if self.is_compat() {
            return;
        }
        let line = span.line.max(1) as i64;
        let col = (span.col.max(1) as i64) & 0xffff_ffff;
        let loc = (line << 32) | col;
        // The slot is defined whenever `used_any_rt` is set (see emit_hash_any_runtime_helpers);
        // guard definitions also call native failure helpers directly, so force the any runtime on.
        self.used_any_rt = true;
        let _ = writeln!(out, "  store i64 {loc}, ptr @__archx_any_loc, align 8");
    }

    /// AX-060: runtime type guard failure. Compat raises a catchable `TypeError` with a traceback
    /// frame at the failing expression's span; native traps with the same span (file:line:col)
    /// via the shared dynamic-failure helper instead of a location-less generic panic.
    /// Emits a terminating dynamic type failure: compat raises `TypeError` at `span` (catchable
    /// through the normal pending-exception cleanup); native stores the span and traps via
    /// `@archx_any_fail_static`. Callers must start a new block for the success edge.
    pub(super) fn emit_dynamic_type_fail(&mut self, msg: &str, span: Span, out: &mut String) {
        self.used_type_fail = true;
        if self.is_compat() {
            self.used_exception_rt = true;
            let line = span.line.max(1);
            let e = self.emit_exc_new_literal(crate::exceptions::TYPE_ERROR, msg, out);
            if self.in_runtime_thunk {
                // A runtime thunk returns `%ArchxAny`; publish the exception and let the dynamic
                // call site's `emit_exc_check` attach the call-site traceback frame + cleanup.
                let _ = writeln!(
                    out,
                    "  store ptr {e}, ptr @__archx_exc_pending, align 8"
                );
                let _ = writeln!(out, "  ret %ArchxAny zeroinitializer");
                return;
            }
            self.emit_exc_raise_ptr(&e, line, true, out);
        } else {
            self.emit_any_loc(span, out);
            let sym = self.strings.intern(msg);
            let len = msg.len();
            let _ = writeln!(
                out,
                "  call fastcc void @archx_any_fail_static(i64 {}, ptr {sym}, i64 {len})",
                super::runtime_any_err::KIND_TYPE
            );
            let _ = writeln!(out, "  unreachable");
        }
    }

    pub(super) fn emit_type_guard(&mut self, cond: &str, msg: &str, span: Span, out: &mut String) {
        let ok_lbl = self.fresh_label("any.guard.ok");
        let fail_lbl = self.fresh_label("any.guard.fail");
        self.emit_cond_br(cond, &ok_lbl, &fail_lbl, out);
        self.start_block(&fail_lbl, out);
        self.emit_dynamic_type_fail(msg, span, out);
        self.start_block(&ok_lbl, out);
    }

    /// Evaluates `cond` as an `i1` boolean: requires `bool` for static Tier-1 values,
    /// and uses Python truthiness (`@archx_any_truthy`) for Tier-2 `%ArchxAny` values.
    pub(super) fn eval_cond_bool(
        &mut self,
        cond: &Expr,
        ctx_name: &str,
        out: &mut String,
    ) -> Result<String> {
        let (cty, cval) = self.eval_expr(cond, out)?;
        match cty {
            Type::Bool => Ok(cval),
            Type::Any => {
                self.mark_runtime_type(&Type::Any);
                self.used_any_rt = true;
                let b = self.next_tmp();
                let _ = writeln!(out, "  {b} = call fastcc i1 @archx_any_truthy(%ArchxAny {cval})");
                Ok(b)
            }
            // Compat adopts CPython truthiness for every value type; native stays strict.
            _ if self.is_compat() => self.emit_truthy_value(&cty, &cval, cond.span, out),
            _ => Err(Diagnostic::new(
                format!("`{ctx_name}` condition must be `bool`, found `{}`", cty.name()),
                cond.span,
            )),
        }
    }

    /// AX-023: guarded specialization for `any` arithmetic (PEP 659 / Cinder model).
    ///
    /// Emits a monomorphic fast path guarded by the runtime tags: when both operands carry the
    /// specialized tag (int = 2, float = 3), the op is a single register instruction whose result
    /// is boxed inline — no runtime call, no allocation. A tag miss branches to the generic
    /// helper, which remains the semantics definition: the fast path is only emitted for ops
    /// where it computes the *identical* result (wrapping `add/sub/mul i64` and the masked
    /// shifts mirror `@archx_any_binop`'s `int_op` block instruction-for-instruction; the float
    /// path mirrors `flt_op`). `Div`/`FloorDiv`/`Mod`/`Pow` have trapping or looping semantics
    /// that are cheaper to keep in the runtime, so they return `None` and the caller emits the
    /// generic call. Homogeneous `any` loops (the common compat shape) therefore run at static
    /// speed, and heterogeneous input deopts to the generic path instead of miscompiling.
    pub(super) fn gen_any_arith_guarded(
        &mut self,
        op: BinOp,
        la: &str,
        ra: &str,
        span: Span,
        out: &mut String,
    ) -> Option<(Type, String)> {
        // Shift counts are masked (`& 63`) exactly like the generic path; everything else is the
        // plain wrapping instruction the generic `int_op` block uses.
        // AX-060: checked arithmetic ops keep a guarded fast path but promote/trap on overflow;
        // shifts, `/`, `//`, `%`, `**` are delegated to the semantics helper because Python
        // requires arbitrary-precision shift results and negative-count checks. Bitwise &/|/^ on
        // i64 cannot overflow and stay a single instruction.
        let (int_instr, ovf_intr) = match op {
            BinOp::Add => ("add", Some("sadd")),
            BinOp::Sub => ("sub", Some("ssub")),
            BinOp::Mul => ("mul", Some("smul")),
            BinOp::BitAnd => ("and", None),
            BinOp::BitOr => ("or", None),
            BinOp::BitXor => ("xor", None),
            _ => return None,
        };
        let float_instr = match op {
            BinOp::Add => Some("fadd"),
            BinOp::Sub => Some("fsub"),
            BinOp::Mul => Some("fmul"),
            _ => None,
        };
        let code = match op {
            BinOp::Add => 0,
            BinOp::Sub => 1,
            BinOp::Mul => 2,
            BinOp::BitAnd => 7,
            BinOp::BitOr => 8,
            BinOp::BitXor => 9,
            _ => unreachable!(),
        };
        self.used_any_rt = true;

        let slot = self.next_slot("any.spec");
        let _ = writeln!(self.allocas, "  {slot} = alloca %ArchxAny, align 8");

        let tl = self.next_tmp();
        let _ = writeln!(out, "  {tl} = extractvalue %ArchxAny {la}, 0");
        let tr = self.next_tmp();
        let _ = writeln!(out, "  {tr} = extractvalue %ArchxAny {ra}, 0");
        let li = self.next_tmp();
        let _ = writeln!(out, "  {li} = icmp eq i64 {tl}, 2");
        let ri = self.next_tmp();
        let _ = writeln!(out, "  {ri} = icmp eq i64 {tr}, 2");
        let both_i = self.next_tmp();
        let _ = writeln!(out, "  {both_i} = and i1 {li}, {ri}");

        let int_lbl = self.fresh_label("any.spec.int");
        let flt_chk_lbl = self.fresh_label("any.spec.fltchk");
        let flt_lbl = self.fresh_label("any.spec.flt");
        let slow_lbl = self.fresh_label("any.spec.slow");
        let merge_lbl = self.fresh_label("any.spec.merge");

        self.emit_cond_br(
            &both_i,
            &int_lbl,
            if float_instr.is_some() { &flt_chk_lbl } else { &slow_lbl },
            out,
        );

        if float_instr.is_some() {
            self.start_block(&flt_chk_lbl, out);
            let lf = self.next_tmp();
            let _ = writeln!(out, "  {lf} = icmp eq i64 {tl}, 3");
            let rf = self.next_tmp();
            let _ = writeln!(out, "  {rf} = icmp eq i64 {tr}, 3");
            let both_f = self.next_tmp();
            let _ = writeln!(out, "  {both_f} = and i1 {lf}, {rf}");
            self.emit_cond_br(&both_f, &flt_lbl, &slow_lbl, out);
        }

        self.start_block(&int_lbl, out);
        let il = self.next_tmp();
        let _ = writeln!(out, "  {il} = extractvalue %ArchxAny {la}, 1");
        let ir = self.next_tmp();
        let _ = writeln!(out, "  {ir} = extractvalue %ArchxAny {ra}, 1");
        let rv = self.next_tmp();
        if let Some(intr) = ovf_intr {
            self.used_int_overflow_fail = true;
            self.used_smul_ovf = true;
            let pair = self.next_tmp();
            let _ = writeln!(
                out,
                "  {pair} = call {{ i64, i1 }} @llvm.{intr}.with.overflow.i64(i64 {il}, i64 {ir})"
            );
            let _ = writeln!(out, "  {rv} = extractvalue {{ i64, i1 }} {pair}, 0");
            let ov = self.next_tmp();
            let _ = writeln!(out, "  {ov} = extractvalue {{ i64, i1 }} {pair}, 1");
            let ovf_lbl = self.fresh_label("any.spec.ovf");
            let ok_lbl = self.fresh_label("any.spec.intok");
            self.emit_cond_br(&ov, &ovf_lbl, &ok_lbl, out);
            self.start_block(&ok_lbl, out);
            let boxed = self.next_tmp();
            let _ = writeln!(
                out,
                "  {boxed} = insertvalue %ArchxAny {{ i64 2, i64 0, i64 0 }}, i64 {rv}, 1"
            );
            let _ = writeln!(out, "  store %ArchxAny {boxed}, ptr {slot}, align 8");
            self.emit_br(&merge_lbl, out);
            self.start_block(&ovf_lbl, out);
            self.emit_br(&slow_lbl, out);
        } else {
            let _ = writeln!(out, "  {rv} = {int_instr} i64 {il}, {ir}");
            let boxed = self.next_tmp();
            let _ = writeln!(
                out,
                "  {boxed} = insertvalue %ArchxAny {{ i64 2, i64 0, i64 0 }}, i64 {rv}, 1"
            );
            let _ = writeln!(out, "  store %ArchxAny {boxed}, ptr {slot}, align 8");
            self.emit_br(&merge_lbl, out);
        }

        if let Some(finstr) = float_instr {
            self.start_block(&flt_lbl, out);
            let dl0 = self.next_tmp();
            let _ = writeln!(out, "  {dl0} = extractvalue %ArchxAny {la}, 1");
            let dl = self.next_tmp();
            let _ = writeln!(out, "  {dl} = bitcast i64 {dl0} to double");
            let dr0 = self.next_tmp();
            let _ = writeln!(out, "  {dr0} = extractvalue %ArchxAny {ra}, 1");
            let dr = self.next_tmp();
            let _ = writeln!(out, "  {dr} = bitcast i64 {dr0} to double");
            let fr = self.next_tmp();
            let _ = writeln!(out, "  {fr} = {finstr} double {dl}, {dr}");
            let fb = self.next_tmp();
            let _ = writeln!(out, "  {fb} = bitcast double {fr} to i64");
            let fboxed = self.next_tmp();
            let _ = writeln!(
                out,
                "  {fboxed} = insertvalue %ArchxAny {{ i64 3, i64 0, i64 0 }}, i64 {fb}, 1"
            );
            let _ = writeln!(out, "  store %ArchxAny {fboxed}, ptr {slot}, align 8");
            self.emit_br(&merge_lbl, out);
        }

        self.start_block(&slow_lbl, out);
        let rarg = self.active_region_arg();
        self.emit_any_loc(span, out);
        let gs = self.next_tmp();
        let _ = writeln!(
            out,
            "  {gs} = call fastcc %ArchxAny @archx_any_binop(%ArchxAny {la}, %ArchxAny {ra}, i64 {code}, ptr {rarg})"
        );
        self.emit_exc_check(span.line, out);
        let _ = writeln!(out, "  store %ArchxAny {gs}, ptr {slot}, align 8");
        self.emit_br(&merge_lbl, out);

        self.start_block(&merge_lbl, out);
        let res = self.next_tmp();
        let _ = writeln!(out, "  {res} = load %ArchxAny, ptr {slot}, align 8");
        Some((Type::Any, res))
    }

    /// AX-023: guarded specialization for `any` comparisons. Same guard shape as
    /// [`Self::gen_any_arith_guarded`]: tag 2/2 is a single `icmp`, tag 3/3 a single `fcmp`
    /// (ordered predicates match the generic helper, including NaN); anything else deopts to
    /// `@archx_any_eq` / `@archx_any_cmp`, which also own cross-numeric and container semantics.
    pub(super) fn gen_any_cmp_guarded(
        &mut self,
        op: BinOp,
        la: &str,
        ra: &str,
        span: Span,
        out: &mut String,
    ) -> Option<(Type, String)> {
        let (int_pred, flt_pred) = match op {
            BinOp::Eq => ("eq", "oeq"),
            // IEEE `!=` must be true for NaN: `une` (unordered or not equal), not ordered `one`.
            BinOp::Ne => ("ne", "une"),
            BinOp::Lt => ("slt", "olt"),
            BinOp::Gt => ("sgt", "ogt"),
            BinOp::Le => ("sle", "ole"),
            BinOp::Ge => ("sge", "oge"),
            _ => return None,
        };
        self.used_any_rt = true;

        let slot = self.next_slot("any.cmp");
        let _ = writeln!(self.allocas, "  {slot} = alloca i1, align 1");

        let tl = self.next_tmp();
        let _ = writeln!(out, "  {tl} = extractvalue %ArchxAny {la}, 0");
        let tr = self.next_tmp();
        let _ = writeln!(out, "  {tr} = extractvalue %ArchxAny {ra}, 0");
        let li = self.next_tmp();
        let _ = writeln!(out, "  {li} = icmp eq i64 {tl}, 2");
        let ri = self.next_tmp();
        let _ = writeln!(out, "  {ri} = icmp eq i64 {tr}, 2");
        let both_i = self.next_tmp();
        let _ = writeln!(out, "  {both_i} = and i1 {li}, {ri}");

        let int_lbl = self.fresh_label("any.cmp.int");
        let flt_chk_lbl = self.fresh_label("any.cmp.fltchk");
        let flt_lbl = self.fresh_label("any.cmp.flt");
        let slow_lbl = self.fresh_label("any.cmp.slow");
        let merge_lbl = self.fresh_label("any.cmp.merge");

        self.emit_cond_br(&both_i, &int_lbl, &flt_chk_lbl, out);

        self.start_block(&flt_chk_lbl, out);
        let lf = self.next_tmp();
        let _ = writeln!(out, "  {lf} = icmp eq i64 {tl}, 3");
        let rf = self.next_tmp();
        let _ = writeln!(out, "  {rf} = icmp eq i64 {tr}, 3");
        let both_f = self.next_tmp();
        let _ = writeln!(out, "  {both_f} = and i1 {lf}, {rf}");
        self.emit_cond_br(&both_f, &flt_lbl, &slow_lbl, out);

        self.start_block(&int_lbl, out);
        let il = self.next_tmp();
        let _ = writeln!(out, "  {il} = extractvalue %ArchxAny {la}, 1");
        let ir = self.next_tmp();
        let _ = writeln!(out, "  {ir} = extractvalue %ArchxAny {ra}, 1");
        let iv = self.next_tmp();
        let _ = writeln!(out, "  {iv} = icmp {int_pred} i64 {il}, {ir}");
        let _ = writeln!(out, "  store i1 {iv}, ptr {slot}, align 1");
        self.emit_br(&merge_lbl, out);

        self.start_block(&flt_lbl, out);
        let dl0 = self.next_tmp();
        let _ = writeln!(out, "  {dl0} = extractvalue %ArchxAny {la}, 1");
        let dl = self.next_tmp();
        let _ = writeln!(out, "  {dl} = bitcast i64 {dl0} to double");
        let dr0 = self.next_tmp();
        let _ = writeln!(out, "  {dr0} = extractvalue %ArchxAny {ra}, 1");
        let dr = self.next_tmp();
        let _ = writeln!(out, "  {dr} = bitcast i64 {dr0} to double");
        let fv = self.next_tmp();
        let _ = writeln!(out, "  {fv} = fcmp {flt_pred} double {dl}, {dr}");
        let _ = writeln!(out, "  store i1 {fv}, ptr {slot}, align 1");
        self.emit_br(&merge_lbl, out);

        self.start_block(&slow_lbl, out);
        self.emit_any_loc(span, out);
        let sv = match op {
            BinOp::Eq | BinOp::Ne => {
                let eq = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {eq} = call fastcc i1 @archx_any_eq(%ArchxAny {la}, %ArchxAny {ra})"
                );
                self.emit_exc_check(span.line, out);
                if op == BinOp::Eq {
                    eq
                } else {
                    let ne = self.next_tmp();
                    let _ = writeln!(out, "  {ne} = xor i1 {eq}, true");
                    ne
                }
            }
            _ => {
                let code = match op {
                    BinOp::Lt => 0,
                    BinOp::Gt => 1,
                    BinOp::Le => 2,
                    BinOp::Ge => 3,
                    _ => unreachable!(),
                };
                let r = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {r} = call fastcc i1 @archx_any_cmp(%ArchxAny {la}, %ArchxAny {ra}, i64 {code})"
                );
                self.emit_exc_check(span.line, out);
                r
            }
        };
        let _ = writeln!(out, "  store i1 {sv}, ptr {slot}, align 1");
        self.emit_br(&merge_lbl, out);

        self.start_block(&merge_lbl, out);
        let res = self.next_tmp();
        let _ = writeln!(out, "  {res} = load i1, ptr {slot}, align 1");
        Some((Type::Bool, res))
    }

    /// AX-023: compound assignment on an `any` slot — guarded fast path when the op has one
    /// (`+=`/`-=`/`*=`), otherwise the generic `@archx_any_binop` call. `code` is the runtime
    /// opcode the caller already validated; the result's ownership is the caller's, exactly as
    /// with the plain generic call.
    pub(super) fn gen_any_aug_binop(
        &mut self,
        bin_op: BinOp,
        code: i64,
        old_val: &str,
        ra: &str,
        span: Span,
        out: &mut String,
    ) -> String {
        if let Some((_, fast)) = self.gen_any_arith_guarded(bin_op, old_val, ra, span, out) {
            return fast;
        }
        let rarg = self.active_region_arg();
        self.emit_any_loc(span, out);
        let nv = self.next_tmp();
        let _ = writeln!(
            out,
            "  {nv} = call fastcc %ArchxAny @archx_any_binop(%ArchxAny {old_val}, %ArchxAny {ra}, i64 {code}, ptr {rarg})"
        );
        self.emit_exc_check(span.line, out);
        nv
    }

    pub(super) fn eval_any_binary(
        &mut self,
        op: BinOp,
        lhs: &Expr,
        rhs: &Expr,
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        self.mark_runtime_type(&Type::Any);
        self.used_any_rt = true;

        match op {
            BinOp::And | BinOp::Or => {
                let lv = self.eval_cond_bool(lhs, op.symbol(), out)?;
                let rhs_lbl = self.fresh_label("any.logic.rhs");
                let short_lbl = self.fresh_label("any.logic.short");
                let merge_lbl = self.fresh_label("any.logic.merge");
                if op == BinOp::And {
                    self.emit_cond_br(&lv, &rhs_lbl, &short_lbl, out);
                } else {
                    self.emit_cond_br(&lv, &short_lbl, &rhs_lbl, out);
                }
                self.start_block(&short_lbl, out);
                let short_val = if op == BinOp::And { "false" } else { "true" };
                self.emit_br(&merge_lbl, out);

                self.start_block(&rhs_lbl, out);
                let rv = self.eval_cond_bool(rhs, op.symbol(), out)?;
                let rhs_end = self.fresh_label("any.logic.rhs.end");
                self.emit_br(&rhs_end, out);
                self.start_block(&rhs_end, out);
                self.emit_br(&merge_lbl, out);

                self.start_block(&merge_lbl, out);
                let phi = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {phi} = phi i1 [ {short_val}, %{short_lbl} ], [ {rv}, %{rhs_end} ]"
                );
                Ok((Type::Bool, phi))
            }
            BinOp::Eq | BinOp::Ne => {
                let la = self.eval_expr_as_any(lhs, out)?;
                let ra = self.eval_expr_as_any(rhs, out)?;
                Ok(self
                    .gen_any_cmp_guarded(op, &la, &ra, span, out)
                    .expect("comparison ops always have a guarded form"))
            }
            BinOp::Lt | BinOp::Gt | BinOp::Le | BinOp::Ge => {
                let la = self.eval_expr_as_any(lhs, out)?;
                let ra = self.eval_expr_as_any(rhs, out)?;
                Ok(self
                    .gen_any_cmp_guarded(op, &la, &ra, span, out)
                    .expect("comparison ops always have a guarded form"))
            }
            BinOp::In | BinOp::NotIn => {
                let la = self.eval_expr_as_any(lhs, out)?;
                let ra = self.eval_expr_as_any(rhs, out)?;
                self.emit_any_loc(span, out);
                let fnd = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {fnd} = call fastcc i1 @archx_any_in(%ArchxAny {la}, %ArchxAny {ra})"
                );
                self.emit_exc_check(span.line, out);
                if op == BinOp::In {
                    Ok((Type::Bool, fnd))
                } else {
                    let nf = self.next_tmp();
                    let _ = writeln!(out, "  {nf} = xor i1 {fnd}, true");
                    Ok((Type::Bool, nf))
                }
            }
            BinOp::Add
            | BinOp::Sub
            | BinOp::Mul
            | BinOp::Div
            | BinOp::FloorDiv
            | BinOp::Mod
            | BinOp::Pow
            | BinOp::BitAnd
            | BinOp::BitOr
            | BinOp::BitXor
            | BinOp::Shl
            | BinOp::Shr => {
                let la = self.eval_expr_as_any(lhs, out)?;
                let ra = self.eval_expr_as_any(rhs, out)?;
                // AX-023: guarded fast path first; Div/FloorDiv/Mod/Pow fall through to the
                // generic runtime call below (their trapping/looping semantics stay there).
                if let Some((ty, fast)) = self.gen_any_arith_guarded(op, &la, &ra, span, out) {
                    self.stmt_temps.push(TempDrop {
                        val: fast.clone(),
                        ty: Type::Any,
                    });
                    return Ok((ty, fast));
                }
                let code = match op {
                    BinOp::Add => 0,
                    BinOp::Sub => 1,
                    BinOp::Mul => 2,
                    BinOp::Div => 3,
                    BinOp::FloorDiv => 4,
                    BinOp::Mod => 5,
                    BinOp::Pow => 6,
                    BinOp::BitAnd => 7,
                    BinOp::BitOr => 8,
                    BinOp::BitXor => 9,
                    BinOp::Shl => 10,
                    BinOp::Shr => 11,
                    _ => unreachable!(),
                };
                let rarg = self.active_region_arg();
                self.emit_any_loc(span, out);
                let res = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {res} = call fastcc %ArchxAny @archx_any_binop(%ArchxAny {la}, %ArchxAny {ra}, i64 {code}, ptr {rarg})"
                );
                self.emit_exc_check(span.line, out);
                self.stmt_temps.push(TempDrop {
                    val: res.clone(),
                    ty: Type::Any,
                });
                Ok((Type::Any, res))
            }
        }
    }

    pub(super) fn gen_builtin_type(
        &mut self,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if args.len() != 1 {
            return Err(Diagnostic::new(
                format!("`type` expects 1 argument, found {}", args.len()),
                span,
            ));
        }
        let (ty, val) = self.eval_expr(&args[0], out)?;
        if ty == Type::Any {
            self.mark_runtime_type(&Type::Any);
            self.used_any_rt = true;
            let res = self.next_tmp();
            let _ = writeln!(
                out,
                "  {res} = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny {val})"
            );
            self.stmt_temps.push(TempDrop {
                val: res.clone(),
                ty: Type::Str,
            });
            return Ok((Type::Str, res));
        }
        if ty == Type::Exception {
            self.used_exception_rt = true;
            let res = self.next_tmp();
            let _ = writeln!(
                out,
                "  {res} = call fastcc %ArchxStr @archx_exc_type_name(ptr {val})"
            );
            self.stmt_temps.push(TempDrop {
                val: res.clone(),
                ty: Type::Str,
            });
            return Ok((Type::Str, res));
        }
        if let Type::Optional(inner) = &ty {
            let opt_ir = ir_type(&ty);
            let has = self.next_tmp();
            let _ = writeln!(out, "  {has} = extractvalue {opt_ir} {val}, 0");
            let inner_tname = match inner.as_ref() {
                Type::Int => "int",
                Type::BigInt => "int",
                Type::Float => "float",
                Type::Bool => "bool",
                Type::Str => "str",
                Type::Array(_) => "list",
                Type::Tuple(_) => "tuple",
                Type::Dict(_, _) => "dict",
                Type::Set(_) => "set",
                Type::Struct(s) | Type::Enum(s) => s.as_str(),
                Type::GenericInst { .. }
                | Type::Any
                | Type::Optional(_)
                | Type::Result { .. }
                | Type::Void
                | Type::Ptr
                | Type::CStr
                | Type::Fn { .. }
                | Type::Exception => "object",
            };
            let (_, s_some) = self.eval_str_lit(inner_tname);
            let (_, s_none) = self.eval_str_lit("NoneType");
            let sel = self.next_tmp();
            let _ = writeln!(
                out,
                "  {sel} = select i1 {has}, %ArchxStr {s_some}, %ArchxStr {s_none}"
            );
            return Ok((Type::Str, sel));
        }
        let tname = match &ty {
            Type::Struct(sname) if self.hierarchy.is_boxed(sname) => {
                let desci = self.emit_handle_desc_i64(sname, &val, out);
                let res = self.emit_type_name_from_desc(&desci, out);
                self.stmt_temps.push(TempDrop {
                    val: res.clone(),
                    ty: Type::Str,
                });
                return Ok((Type::Str, res));
            }
            Type::Int => "int",
            Type::BigInt => "int",
            Type::Float => "float",
            Type::Bool => "bool",
            Type::Str => "str",
            Type::Void => "NoneType",
            Type::Array(_) => "list",
            Type::Tuple(_) => "tuple",
            Type::Dict(_, _) => "dict",
            Type::Set(_) => "set",
            Type::Struct(sname) | Type::Enum(sname) => sname.as_str(),
            Type::GenericInst { .. } => "object",
            Type::Result { .. } => "Result",
            Type::Ptr => "ptr",
            Type::CStr => "cstr",
            Type::Exception => unreachable!(),
            Type::Fn { .. } => "function",
            Type::Optional(_) | Type::Any => unreachable!(),
        };
        Ok(self.eval_str_lit(tname))
    }

    pub(super) fn gen_builtin_isinstance(
        &mut self,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if args.len() != 2 {
            return Err(Diagnostic::new(
                format!("`isinstance` expects 2 arguments, found {}", args.len()),
                span,
            ));
        }
        let target_tname = match &args[1].kind {
            ExprKind::Var(n) => n.as_str(),
            ExprKind::NoneLit => "NoneType",
            _ => {
                return Err(Diagnostic::new(
                    "`isinstance` second argument must be a type name (`int`, `float`, `bool`, `str`, `list`, `dict`, `set`, or class name)",
                    args[1].span,
                ))
            }
        };
        let expected_tag: Option<i64> = match target_tname {
            "NoneType" => Some(0),
            "bool" => Some(1),
            "int" => Some(2),
            "float" => Some(3),
            "str" | "string" => Some(4),
            "list" => Some(5),
            "tuple" => Some(10),
            "dict" => Some(6),
            "set" => Some(7),
            name if self.structs.contains_key(name) || self.enums.contains_key(name) => None,
            other => {
                return Err(Diagnostic::new(
                    format!("unknown type `{other}` in `isinstance`"),
                    args[1].span,
                ))
            }
        };

        let (ty, val) = self.eval_expr(&args[0], out)?;
        // AX-052: polymorphic classes/traits use dynamic descriptor checks so a base reference
        // holding a derived object answers `isinstance` like CPython.
        if self.hierarchy.is_boxed(target_tname) {
            if ty == Type::Any {
                self.mark_runtime_type(&Type::Any);
                self.used_any_rt = true;
                let tag = self.next_tmp();
                let _ = writeln!(out, "  {tag} = extractvalue %ArchxAny {val}, 0");
                let w2 = self.next_tmp();
                let _ = writeln!(out, "  {w2} = extractvalue %ArchxAny {val}, 2");
                let is12 = self.next_tmp();
                let _ = writeln!(out, "  {is12} = icmp eq i64 {tag}, 12");
                let sub = self.emit_desc_is_subtype(&w2, target_tname, out);
                let both = self.next_tmp();
                let _ = writeln!(out, "  {both} = and i1 {is12}, {sub}");
                return Ok((Type::Bool, both));
            }
            if let Type::Struct(sname) = &ty {
                if self.hierarchy.is_boxed(sname) {
                    let desci = self.emit_handle_desc_i64(sname, &val, out);
                    let res = self.emit_desc_is_subtype(&desci, target_tname, out);
                    return Ok((Type::Bool, res));
                }
            }
            if let Type::Optional(inner) = &ty {
                if let Type::Struct(sname) = inner.as_ref() {
                    if self.hierarchy.is_boxed(sname) {
                        let opt_ir = ir_type(&ty);
                        let has = self.next_tmp();
                        let _ = writeln!(out, "  {has} = extractvalue {opt_ir} {val}, 0");
                        let iv = self.next_tmp();
                        let _ = writeln!(out, "  {iv} = extractvalue {opt_ir} {val}, 1");
                        let desci = self.emit_handle_desc_i64(sname, &iv, out);
                        let sub = self.emit_desc_is_subtype(&desci, target_tname, out);
                        let both = self.next_tmp();
                        let _ = writeln!(out, "  {both} = and i1 {has}, {sub}");
                        return Ok((Type::Bool, both));
                    }
                }
            }
            return Ok((Type::Bool, "false".to_string()));
        }
        let user_type_id = if self.structs.contains_key(target_tname) {
            Some(any_user_type_id(false, target_tname))
        } else if self.enums.contains_key(target_tname) {
            Some(any_user_type_id(true, target_tname))
        } else {
            None
        };
        if ty == Type::Any {
            if let Some(uid) = user_type_id {
                self.mark_runtime_type(&Type::Any);
                self.used_any_rt = true;
                let tag = self.next_tmp();
                let _ = writeln!(out, "  {tag} = extractvalue %ArchxAny {val}, 0");
                let w2 = self.next_tmp();
                let _ = writeln!(out, "  {w2} = extractvalue %ArchxAny {val}, 2");
                let m10 = self.next_tmp();
                let _ = writeln!(out, "  {m10} = icmp eq i64 {tag}, 11");
                let mid = self.next_tmp();
                let _ = writeln!(out, "  {mid} = icmp eq i64 {w2}, {uid}");
                let both = self.next_tmp();
                let _ = writeln!(out, "  {both} = and i1 {m10}, {mid}");
                return Ok((Type::Bool, both));
            }
            let Some(tag_id) = expected_tag else {
                return Ok((Type::Bool, "false".to_string()));
            };
            let tag = self.next_tmp();
            let _ = writeln!(out, "  {tag} = extractvalue %ArchxAny {val}, 0");
            let m = self.next_tmp();
            let _ = writeln!(out, "  {m} = icmp eq i64 {tag}, {tag_id}");
            let mut res = m.clone();
            if tag_id == 2 {
                // AX-027: a boxed big int is still an `int`. AX-060: Python's compat dynamic
                // model treats `bool` as an `int` subclass (`isinstance(True, int) is True`).
                let m8 = self.next_tmp();
                let _ = writeln!(out, "  {m8} = icmp eq i64 {tag}, 8");
                let both8 = self.next_tmp();
                let _ = writeln!(out, "  {both8} = or i1 {m}, {m8}");
                res = both8;
                if self.is_compat() {
                    let m1 = self.next_tmp();
                    let _ = writeln!(out, "  {m1} = icmp eq i64 {tag}, 1");
                    let both9 = self.next_tmp();
                    let _ = writeln!(out, "  {both9} = or i1 {res}, {m1}");
                    res = both9;
                }
            }
            return Ok((Type::Bool, res));
        }

        if let Type::Optional(inner) = &ty {
            let opt_ir = ir_type(&ty);
            let has = self.next_tmp();
            let _ = writeln!(out, "  {has} = extractvalue {opt_ir} {val}, 0");
            if target_tname == "NoneType" {
                let inv = self.next_tmp();
                let _ = writeln!(out, "  {inv} = xor i1 {has}, true");
                return Ok((Type::Bool, inv));
            }
            let inner_match = match (inner.as_ref(), target_tname) {
                (Type::Bool, "int") if self.is_compat() => true,
                (Type::Bool, "bool")
                | (Type::Int, "int")
                | (Type::Float, "float")
                | (Type::Str, "str" | "string")
                | (Type::Array(_), "list")
                | (Type::Tuple(_), "tuple")
                | (Type::Dict(_, _), "dict")
                | (Type::Set(_), "set") => true,
                (Type::Struct(s), cname) | (Type::Enum(s), cname) => s == cname,
                (Type::GenericInst { .. }, _) | (Type::Result { .. }, _) => false,
                _ => false,
            };
            return Ok((
                Type::Bool,
                if inner_match {
                    has
                } else {
                    "false".to_string()
                },
            ));
        }

        let static_match = match (&ty, target_tname) {
            (Type::Void, "NoneType") => true,
            (Type::Bool, "bool") => true,
            (Type::Bool, "int") if self.is_compat() => true,
            (Type::Int, "int") => true,
            (Type::BigInt, "int") => true,
            (Type::Float, "float") => true,
            (Type::Str, "str" | "string") => true,
            (Type::Array(_), "list") => true,
            (Type::Tuple(_), "tuple") => true,
            (Type::Dict(_, _), "dict") => true,
            (Type::Set(_), "set") => true,
            (Type::Struct(s), cname) | (Type::Enum(s), cname) => s == cname,
            (Type::GenericInst { .. }, _) => false,
            (Type::Result { .. }, "Result") => true,
            _ => false,
        };
        Ok((Type::Bool, if static_match { "true" } else { "false" }.to_string()))
    }
}
