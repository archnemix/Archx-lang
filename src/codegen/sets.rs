//! `set[T]` lowering: literal construction, method calls, and set algebra (union,
//! intersection, difference, symmetric difference) on the shared dict/set planar layout.
//! The dict side of that layout lives in `collections.rs`.
use std::fmt::Write as _;

use crate::ast::*;
use crate::diag::{Diagnostic, Result, Span};

use super::*;

impl Codegen {
    pub(super) fn eval_set_lit(
        &mut self,
        elems: &[Expr],
        expected: Option<&Type>,
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if let Some(Type::Set(exp_e)) = expected {
            validate_type(&Type::Set(exp_e.clone()), &self.structs, &self.enums, span)?;
            let s = self.emit_new_empty_dict_or_set(exp_e, None, out);
            let fam = Self::dict_family_suffix(exp_e);
            self.mark_dict_upsert(exp_e);
            for e in elems {
                let (kir, kval) = self.eval_key_for_dict(exp_e, e, out)?;
                let up = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {up} = call fastcc {{ i64, i1 }} @archx_dict_upsert_{fam}(i64 {s}, {kir} {kval})"
                );
            }
            let res_ty = Type::Set(exp_e.clone());
            self.stmt_temps.push(TempDrop {
                val: s.clone(),
                ty: res_ty.clone(),
            });
            return Ok((res_ty, s));
        }

        let mut eval_es = Vec::with_capacity(elems.len());
        for e in elems {
            let (et, ev) = self.eval_expr(e, out)?;
            if !et.is_hashable_key() {
                return Err(Diagnostic::new(
                    format!("set element of type `{}` is not hashable", et.name()),
                    e.span,
                ));
            }
            eval_es.push((et, ev, e.span));
        }
        let unified_e = if expected == Some(&Type::Any) || eval_es.is_empty() {
            Type::Any
        } else {
            let first = &eval_es[0].0;
            if *first != Type::Any && eval_es.iter().all(|(t, _, _)| t == first) {
                first.clone()
            } else {
                Type::Any
            }
        };

        let s = self.emit_new_empty_dict_or_set(&unified_e, None, out);
        let fam = Self::dict_family_suffix(&unified_e);
        self.mark_dict_upsert(&unified_e);
        let kstore = Self::dict_key_storage_ir(&unified_e);
        for (et, ev, espan) in eval_es {
            let (k_arg, drop_ka) = if unified_e == Type::Any {
                let ka = self.emit_box_any_owned(&et, &ev, espan, out)?;
                (ka, true)
            } else if unified_e == Type::Bool {
                let z = self.next_tmp();
                let _ = writeln!(out, "  {z} = zext i1 {ev} to i64");
                (z, false)
            } else {
                (ev, false)
            };
            let up = self.next_tmp();
            let _ = writeln!(
                out,
                "  {up} = call fastcc {{ i64, i1 }} @archx_dict_upsert_{fam}(i64 {s}, {kstore} {k_arg})"
            );
            if drop_ka {
                let _ = writeln!(out, "  call fastcc void @archx_any_drop(%ArchxAny {k_arg})");
            }
        }

        if expected == Some(&Type::Any) {
            let r = self.next_tmp();
            let _ = writeln!(
                out,
                "  {r} = insertvalue %ArchxAny {{ i64 7, i64 0, i64 0 }}, i64 {s}, 1"
            );
            self.stmt_temps.push(TempDrop {
                val: r.clone(),
                ty: Type::Any,
            });
            return Ok((Type::Any, r));
        }

        let res_ty = Type::Set(Box::new(unified_e));
        self.stmt_temps.push(TempDrop {
            val: s.clone(),
            ty: res_ty.clone(),
        });
        Ok((res_ty, s))
    }

    pub(super) fn gen_set_method(
        &mut self,
        elem_ty: &Type,
        s_val: &str,
        method: &str,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        self.used_dict_rt = true;
        let fam = Self::dict_family_suffix(elem_ty);
        match method {
            "add" => {
                if args.len() != 1 {
                    return Err(Diagnostic::new(
                        format!("`set.add` expects 1 argument, found {}", args.len()),
                        span,
                    ));
                }
                let (kir, kval) = self.eval_key_for_dict(elem_ty, &args[0], out)?;
                let up = self.next_tmp();
                self.mark_dict_upsert(elem_ty);
                let _ = writeln!(
                    out,
                    "  {up} = call fastcc {{ i64, i1 }} @archx_dict_upsert_{fam}(i64 {s_val}, {kir} {kval})"
                );
                Ok((Type::Void, String::new()))
            }
            "pop" => {
                if !args.is_empty() {
                    return Err(Diagnostic::new(
                        format!("`set.pop` expects 0 arguments, found {}", args.len()),
                        span,
                    ));
                }
                // Python leaves the chosen element arbitrary; we deterministically pop the oldest
                // dense entry (index 0), which is CPython's result for common small-int sets and
                // keeps the compacted dense arrays in insertion order after erase.
                let len = self.emit_dict_len(s_val, out);
                let empty = self.next_tmp();
                let _ = writeln!(out, "  {empty} = icmp sle i64 {len}, 0");
                let bad_lbl = self.fresh_label("spop.empty");
                let ok_lbl = self.fresh_label("spop.ok");
                self.emit_cond_br(&empty, &bad_lbl, &ok_lbl, out);
                self.start_block(&bad_lbl, out);
                if self.is_compat() {
                    self.emit_raise_builtin(
                        crate::exceptions::KEY_ERROR,
                        "'pop from an empty set'",
                        out,
                    );
                } else {
                    self.used_key_fail = true;
                    let _ = writeln!(out, "  call void @archx_key_fail()");
                    let _ = writeln!(out, "  unreachable");
                }
                self.start_block(&ok_lbl, out);
                let kstore = Self::dict_key_storage_ir(elem_ty);
                let raw = self.next_tmp();
                let _ = writeln!(out, "  {raw} = and i64 {s_val}, -4");
                let hdr = self.next_tmp();
                let _ = writeln!(out, "  {hdr} = inttoptr i64 {raw} to ptr");
                let kg = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {kg} = getelementptr inbounds %ArchxDictHdr, ptr {hdr}, i32 0, i32 5"
                );
                let kp = self.next_tmp();
                let _ = writeln!(out, "  {kp} = load ptr, ptr {kg}, align 8");
                let kep = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {kep} = getelementptr inbounds {kstore}, ptr {kp}, i64 0"
                );
                let kraw = self.next_tmp();
                let _ = writeln!(out, "  {kraw} = load {kstore}, ptr {kep}, align 8");
                let pair = self.next_tmp();
                self.mark_dict_find(elem_ty);
                let _ = writeln!(
                    out,
                    "  {pair} = call fastcc {{ i64, i64 }} @archx_dict_find_{fam}(i64 {s_val}, {kstore} {kraw})"
                );
                let sp_slot = self.next_tmp();
                let _ = writeln!(out, "  {sp_slot} = extractvalue {{ i64, i64 }} {pair}, 1");
                self.used_dict_erase = true;
                let _ = writeln!(
                    out,
                    "  call fastcc void @archx_dict_erase_slot(ptr {hdr}, i64 {sp_slot})"
                );
                let popped = if *elem_ty == Type::Bool {
                    let b = self.next_tmp();
                    let _ = writeln!(out, "  {b} = trunc i64 {kraw} to i1");
                    b
                } else {
                    kraw
                };
                if self.type_needs_drop(elem_ty) {
                    self.stmt_temps.push(TempDrop {
                        val: popped.clone(),
                        ty: elem_ty.clone(),
                    });
                }
                Ok((elem_ty.clone(), popped))
            }
            "remove" | "discard" => {
                if args.len() != 1 {
                    return Err(Diagnostic::new(
                        format!("`set.{method}` expects 1 argument, found {}", args.len()),
                        span,
                    ));
                }
                let (kir, kval) = self.eval_key_for_dict(elem_ty, &args[0], out)?;
                let pair = self.next_tmp();
                self.mark_dict_find(elem_ty);
                let _ = writeln!(
                    out,
                    "  {pair} = call fastcc {{ i64, i64 }} @archx_dict_find_{fam}(i64 {s_val}, {kir} {kval})"
                );
                let didx = self.next_tmp();
                let _ = writeln!(out, "  {didx} = extractvalue {{ i64, i64 }} {pair}, 0");
                let sp_slot = self.next_tmp();
                let _ = writeln!(out, "  {sp_slot} = extractvalue {{ i64, i64 }} {pair}, 1");
                let ok = self.next_tmp();
                let _ = writeln!(out, "  {ok} = icmp sge i64 {didx}, 0");
                let hit_lbl = self.fresh_label("srem.hit");
                let miss_lbl = self.fresh_label("srem.miss");
                let done_lbl = self.fresh_label("srem.done");
                self.emit_cond_br(&ok, &hit_lbl, &miss_lbl, out);

                self.start_block(&miss_lbl, out);
                if method == "remove" {
                    if self.is_compat() {
                        self.emit_raise_key_error(elem_ty, &kval, out)?;
                    } else {
                        self.used_key_fail = true;
                        let _ = writeln!(out, "  call void @archx_key_fail()");
                        let _ = writeln!(out, "  unreachable");
                    }
                } else {
                    self.emit_br(&done_lbl, out);
                }

                self.start_block(&hit_lbl, out);
                let raw = self.next_tmp();
                let _ = writeln!(out, "  {raw} = and i64 {s_val}, -4");
                let hdr = self.next_tmp();
                let _ = writeln!(out, "  {hdr} = inttoptr i64 {raw} to ptr");
                if self.type_needs_drop(elem_ty) {
                    let kg = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {kg} = getelementptr inbounds %ArchxDictHdr, ptr {hdr}, i32 0, i32 5"
                    );
                    let kp = self.next_tmp();
                    let _ = writeln!(out, "  {kp} = load ptr, ptr {kg}, align 8");
                    let kstore = Self::dict_key_storage_ir(elem_ty);
                    let kep = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {kep} = getelementptr inbounds {kstore}, ptr {kp}, i64 {didx}"
                    );
                    let old_k = self.emit_load_dict_key(elem_ty, &kep, out);
                    self.emit_drop_value(elem_ty, &old_k, out);
                }
                    self.used_dict_erase = true;
                let _ = writeln!(
                    out,
                    "  call fastcc void @archx_dict_erase_slot(ptr {hdr}, i64 {sp_slot})"
                );
                self.emit_br(&done_lbl, out);
                self.start_block(&done_lbl, out);
                Ok((Type::Void, String::new()))
            }
            "clear" => {
                if !args.is_empty() {
                    return Err(Diagnostic::new(
                        format!("`set.clear` expects 0 arguments, found {}", args.len()),
                        span,
                    ));
                }
                self.emit_clear_dict_or_set(elem_ty, None, s_val, out);
                Ok((Type::Void, String::new()))
            }
            "union" | "intersection" | "difference" | "symmetric_difference" => {
                if args.len() != 1 {
                    return Err(Diagnostic::new(
                        format!("`set.{method}` expects exactly 1 argument"),
                        span,
                    ));
                }
                let (oty, oval) = self.eval_expr(&args[0], out)?;
                let Type::Set(oelem) = &oty else {
                    return Err(Diagnostic::new(
                        format!(
                            "`set.{method}` expects another `set`, found `{}`",
                            oty.name()
                        ),
                        args[0].span,
                    ));
                };
                if **oelem != *elem_ty {
                    return Err(Diagnostic::new(
                        format!(
                            "`set.{method}` requires matching element types, found `{}` and `{}`",
                            Type::Set(Box::new(elem_ty.clone())).name(),
                            oty.name()
                        ),
                        args[0].span,
                    ));
                }
                self.emit_set_algebra(elem_ty, s_val, &oval, method, out)
            }
            _ => Err(Diagnostic::new(
                format!(
                    "`{}` has no method `{method}` (supported: `add`, `pop`, `remove`, `discard`, `clear`, `union`, `intersection`, `difference`, `symmetric_difference`)",
                    Type::Set(Box::new(elem_ty.clone())).name()
                ),
                span,
            )),
        }
    }

    /// `a | b`, `a & b`, `a - b`, `a ^ b` for sets: build a fresh set and fold the operands in.
    ///
    /// `op` is `union`, `intersection`, `difference`, or `symmetric_difference`.
    pub(super) fn emit_set_algebra(
        &mut self,
        elem_ty: &Type,
        a_val: &str,
        b_val: &str,
        op: &str,
        out: &mut String,
    ) -> Result<(Type, String)> {
        self.used_dict_rt = true;
        let set_ty = Type::Set(Box::new(elem_ty.clone()));
        let res = self.emit_new_empty_dict_or_set(elem_ty, None, out);
        let fam = Self::dict_family_suffix(elem_ty);
        let kstore = Self::dict_key_storage_ir(elem_ty);

        // Load an element from `set` at `idx` through the keys plane.
        let load_key = |cg: &mut Self,
                        set_val: &str,
                        idx: &str,
                        _packed_ty: &str,
                        out: &mut String|
         -> (String, String) {
            let raw = cg.next_tmp();
            let _ = writeln!(out, "  {raw} = and i64 {set_val}, -4");
            let hdr = cg.next_tmp();
            let _ = writeln!(out, "  {hdr} = inttoptr i64 {raw} to ptr");
            let kg = cg.next_tmp();
            let _ = writeln!(
                out,
                "  {kg} = getelementptr inbounds %ArchxDictHdr, ptr {hdr}, i32 0, i32 5"
            );
            let kp = cg.next_tmp();
            let _ = writeln!(out, "  {kp} = load ptr, ptr {kg}, align 8");
            let kep = cg.next_tmp();
            let _ = writeln!(
                out,
                "  {kep} = getelementptr inbounds {kstore}, ptr {kp}, i64 {idx}"
            );
            let k = cg.emit_load_dict_key(elem_ty, &kep, out);
            (hdr.to_string(), k)
        };

        let packed_ty = Self::dict_pack_ty(elem_ty);

        // Iterate the *dense* side: keys and values are stored 0..len, and the control plane only
        // maps buckets to those dense indices, so every index below `len` is live.
        let iterate_operand = |cg: &mut Self,
                                   src: &str,
                                   body: &dyn Fn(&mut Self, &str, &str, &mut String),
                                   out: &mut String| {
            let raw = cg.next_tmp();
            let _ = writeln!(out, "  {raw} = and i64 {src}, -4");
            let hdr = cg.next_tmp();
            let _ = writeln!(out, "  {hdr} = inttoptr i64 {raw} to ptr");
            let len = cg.next_tmp();
            let _ = writeln!(out, "  {len} = load i64, ptr {hdr}, align 8");
            let i_slot = cg.next_slot("setalg.i");
            let _ = writeln!(cg.allocas, "  {i_slot} = alloca i64, align 8");
            let _ = writeln!(out, "  store i64 0, ptr {i_slot}, align 8");
            let cond = cg.fresh_label("setalg.cond");
            let body_lbl = cg.fresh_label("setalg.body");
            let step = cg.fresh_label("setalg.step");
            let done = cg.fresh_label("setalg.done");
            cg.emit_br(&cond, out);
            cg.start_block(&cond, out);
            let i = cg.next_tmp();
            let _ = writeln!(out, "  {i} = load i64, ptr {i_slot}, align 8");
            let more = cg.next_tmp();
            let _ = writeln!(out, "  {more} = icmp slt i64 {i}, {len}");
            cg.emit_cond_br(&more, &body_lbl, &done, out);
            cg.start_block(&body_lbl, out);
            let (_hdr, key) = load_key(cg, src, &i, &packed_ty, out);
            body(cg, src, &key, out);
            cg.emit_br(&step, out);
            cg.start_block(&step, out);
            let ni = cg.next_tmp();
            cg.emit_proven_arith(
                out, &ni, "add", "nuw nsw", &i, "1",
                Proof::loop_bound("set.index", "len <= MAX_ARRAY_LEN"),
                "set-algebra dense loop index is guarded by i < len and dict/set dense lengths are <= MAX_ARRAY_LEN (2^47); i + 1 fits i64",
            );
            let _ = writeln!(out, "  store i64 {ni}, ptr {i_slot}, align 8");
            cg.emit_br(&cond, out);
            cg.start_block(&done, out);
        };

        let insert_into_res = |cg: &mut Self, key: &str, out: &mut String| -> String {
            let up = cg.next_tmp();
            cg.mark_dict_upsert(elem_ty);
            let _ = writeln!(
                out,
                "  {up} = call fastcc {{ i64, i1 }} @archx_dict_upsert_{fam}(i64 {res}, {kstore} {key})"
            );
            up
        };

        match op {
            "union" => {
                let r = res.clone();
                iterate_operand(self, a_val, &|cg, _s, k, out| {
                    insert_into_res(cg, k, out);
                }, out);
                let _ = r;
                iterate_operand(self, b_val, &|cg, _s, k, out| {
                    insert_into_res(cg, k, out);
                }, out);
            }
            "intersection" => {
                iterate_operand(self, a_val, &|cg, _s, k, out| {
                    let (kir, kval) = cg.emit_unpack_dict_key(elem_ty, &packed_ty, k, out);
                    let pair = cg.next_tmp();
                    cg.mark_dict_find(elem_ty);
                    let _ = writeln!(
                        out,
                        "  {pair} = call fastcc {{ i64, i64 }} @archx_dict_find_{fam}(i64 {b_val}, {kir} {kval})"
                    );
                    let didx = cg.next_tmp();
                    let _ = writeln!(out, "  {didx} = extractvalue {{ i64, i64 }} {pair}, 0");
                    let has = cg.next_tmp();
                    let _ = writeln!(out, "  {has} = icmp sge i64 {didx}, 0");
                    let yes = cg.fresh_label("iset.yes");
                    let no = cg.fresh_label("iset.no");
                    cg.emit_cond_br(&has, &yes, &no, out);
                    cg.start_block(&no, out);
                    let skip = cg.fresh_label("iset.skip");
                    cg.emit_br(&skip, out);
                    cg.start_block(&yes, out);
                    insert_into_res(cg, k, out);
                    let after = cg.fresh_label("iset.after");
                    cg.emit_br(&after, out);
                    cg.start_block(&skip, out);
                    cg.emit_br(&after, out);
                    cg.start_block(&after, out);
                }, out);
            }
            "difference" => {
                iterate_operand(self, a_val, &|cg, _s, k, out| {
                    let (kir, kval) = cg.emit_unpack_dict_key(elem_ty, &packed_ty, k, out);
                    let pair = cg.next_tmp();
                    cg.mark_dict_find(elem_ty);
                    let _ = writeln!(
                        out,
                        "  {pair} = call fastcc {{ i64, i64 }} @archx_dict_find_{fam}(i64 {b_val}, {kir} {kval})"
                    );
                    let didx = cg.next_tmp();
                    let _ = writeln!(out, "  {didx} = extractvalue {{ i64, i64 }} {pair}, 0");
                    let has = cg.next_tmp();
                    let _ = writeln!(out, "  {has} = icmp slt i64 {didx}, 0");
                    let yes = cg.fresh_label("dset.yes");
                    let no = cg.fresh_label("dset.no");
                    cg.emit_cond_br(&has, &yes, &no, out);
                    cg.start_block(&no, out);
                    let skip = cg.fresh_label("dset.skip");
                    cg.emit_br(&skip, out);
                    cg.start_block(&yes, out);
                    insert_into_res(cg, k, out);
                    let after = cg.fresh_label("dset.after");
                    cg.emit_br(&after, out);
                    cg.start_block(&skip, out);
                    cg.emit_br(&after, out);
                    cg.start_block(&after, out);
                }, out);
            }
            _ => {
                // symmetric_difference: (a - b) | (b - a)
                iterate_operand(self, a_val, &|cg, _s, k, out| {
                    let (kir, kval) = cg.emit_unpack_dict_key(elem_ty, &packed_ty, k, out);
                    let pair = cg.next_tmp();
                    cg.mark_dict_find(elem_ty);
                    let _ = writeln!(
                        out,
                        "  {pair} = call fastcc {{ i64, i64 }} @archx_dict_find_{fam}(i64 {b_val}, {kir} {kval})"
                    );
                    let didx = cg.next_tmp();
                    let _ = writeln!(out, "  {didx} = extractvalue {{ i64, i64 }} {pair}, 0");
                    let has = cg.next_tmp();
                    let _ = writeln!(out, "  {has} = icmp slt i64 {didx}, 0");
                    let yes = cg.fresh_label("xset.yes");
                    let after = cg.fresh_label("xset.after");
                    cg.emit_cond_br(&has, &yes, &after, out);
                    cg.start_block(&yes, out);
                    insert_into_res(cg, k, out);
                    cg.emit_br(&after, out);
                    cg.start_block(&after, out);
                }, out);
                iterate_operand(self, b_val, &|cg, _s, k, out| {
                    let (kir, kval) = cg.emit_unpack_dict_key(elem_ty, &packed_ty, k, out);
                    let pair = cg.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {pair} = call fastcc {{ i64, i64 }} @archx_dict_find_{fam}(i64 {a_val}, {kir} {kval})"
                    );
                    let didx = cg.next_tmp();
                    let _ = writeln!(out, "  {didx} = extractvalue {{ i64, i64 }} {pair}, 0");
                    let has = cg.next_tmp();
                    let _ = writeln!(out, "  {has} = icmp slt i64 {didx}, 0");
                    let yes = cg.fresh_label("yset.yes");
                    let after = cg.fresh_label("yset.after");
                    cg.emit_cond_br(&has, &yes, &after, out);
                    cg.start_block(&yes, out);
                    insert_into_res(cg, k, out);
                    cg.emit_br(&after, out);
                    cg.start_block(&after, out);
                }, out);
            }
        }

        self.stmt_temps.push(TempDrop {
            val: res.clone(),
            ty: set_ty.clone(),
        });
        Ok((set_ty, res))
    }

}
