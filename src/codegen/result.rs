//! AX-048: `Result[T, E]` value lowering, `Ok`/`Err` construction, `?` propagation, and the
//! per-instantiation drop/clone helpers.
//!
//! Layout is a compact unboxed tagged union:
//!
//! ```llvm
//! %ArchxResult_R_i_s = type { i1, [2 x i64] }
//! ```
//!
//! Tag `true` is `Ok`, `false` is `Err`; the payload starts at field 1 (byte offset 8, align 8).
//! Only the active arm is ever loaded, cloned or dropped. `?` is ordinary control flow: a tag
//! branch on the success path and a normal `ret` (after the shared scope/temp/region cleanup) on
//! the error path. No unwind tables or landing pads are involved.

use std::fmt::Write as _;

use crate::ast::*;
use crate::diag::{Diagnostic, Result, Span};

use super::*;

impl Codegen {
    /// Conservative number of 8-byte words a value of `ty` occupies. Mirrors `type_slots` in
    /// `type_resolve.rs` (which sizes enum payloads before codegen exists).
    pub(super) fn type_slot_words(&self, ty: &Type) -> usize {
        match ty {
            Type::Void => 0,
            Type::Bool
            | Type::Int
            | Type::Float
            | Type::Dict(_, _)
            | Type::Set(_)
            | Type::Ptr
            | Type::CStr
            | Type::Exception
            | Type::GenericInst { .. } => 1,
            Type::Str | Type::BigInt => 2,
            Type::Array(_) | Type::Any => 3,
            Type::Fn { .. } => 1,
            Type::Optional(inner) => 1 + self.type_slot_words(inner),
            Type::Tuple(items) => {
                if items.is_empty() {
                    1
                } else {
                    items
                        .iter()
                        .map(|t| self.type_slot_words(t))
                        .sum::<usize>()
                        .max(1)
                }
            }
            Type::Struct(sname) => self
                .structs
                .get(sname)
                .map(|fs| {
                    fs.iter()
                        .map(|p| self.type_slot_words(&p.ty))
                        .sum::<usize>()
                        .max(1)
                })
                .unwrap_or(1),
            Type::Enum(ename) => 1 + self.enums.get(ename).map_or(0, |info| info.payload_words),
            Type::Result { ok, err } => {
                1 + self
                    .type_slot_words(ok)
                    .max(self.type_slot_words(err))
            }
        }
    }

    /// Record every `Result[T, E]` layout reachable from `ty` so the module preamble can declare
    /// `%ArchxResult_*` before the functions that name it.
    pub(super) fn note_result_type(&mut self, ty: &Type) {
        match ty {
            Type::Result { ok, err } => {
                self.note_result_type(ok);
                self.note_result_type(err);
                let words = self
                    .type_slot_words(ok)
                    .max(self.type_slot_words(err))
                    .max(1);
                let key = type_mangle_key(ty);
                self.result_layouts.insert(key, words);
            }
            Type::Optional(inner)
            | Type::Array(inner)
            | Type::Set(inner) => self.note_result_type(inner),
            Type::Fn { params, ret } => {
                for p in params {
                    self.note_result_type(p);
                }
                self.note_result_type(ret);
            }
            Type::Dict(k, v) => {
                self.note_result_type(k);
                self.note_result_type(v);
            }
            Type::Tuple(items) => {
                for t in items {
                    self.note_result_type(t);
                }
            }
            _ => {}
        }
    }

    fn result_payload_gep(&mut self, result_ir: &str, slot: &str, out: &mut String) -> String {
        let pay = self.next_tmp();
        let _ = writeln!(
            out,
            "  {pay} = getelementptr inbounds {result_ir}, ptr {slot}, i32 0, i32 1"
        );
        pay
    }

    fn build_result_value(
        &mut self,
        ty: &Type,
        is_ok: bool,
        payload_ty: &Type,
        payload_val: &str,
        out: &mut String,
    ) -> String {
        let result_ir = ir_type(ty);
        let slot = self.next_slot("result");
        let _ = writeln!(self.allocas, "  {slot} = alloca {result_ir}, align 8");
        let _ = writeln!(
            out,
            "  store {result_ir} zeroinitializer, ptr {slot}, align 8"
        );
        let tag = if is_ok { "true" } else { "false" };
        let _ = writeln!(out, "  store i1 {tag}, ptr {slot}, align 1");
        let pay = self.result_payload_gep(&result_ir, &slot, out);
        let _ = writeln!(
            out,
            "  store {} {payload_val}, ptr {pay}, align {}",
            ir_type(payload_ty),
            ir_align(payload_ty)
        );
        let res = self.next_tmp();
        let _ = writeln!(out, "  {res} = load {result_ir}, ptr {slot}, align 8");
        res
    }

    /// `Ok(value)` / `Err(value)` construction. The full `Result[T, E]` type comes from the
    /// expected type or from explicit type arguments (`Ok[int, str](1)`); it is never guessed.
    pub(super) fn gen_result_construct(
        &mut self,
        is_ok: bool,
        args: &[Expr],
        expected: Option<&Type>,
        explicit_targs: Option<&[Type]>,
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        let ctor = if is_ok { "Ok" } else { "Err" };
        if args.len() != 1 {
            return Err(Diagnostic::new(
                format!(
                    "E0403: `{ctor}` expects exactly 1 argument, found {}",
                    args.len()
                ),
                span,
            ));
        }
        let ty = if let Some(targs) = explicit_targs {
            if targs.len() != 2 {
                return Err(Diagnostic::new(
                    format!(
                        "E0404: `{ctor}[T, E]` needs exactly two type arguments (the success and error types)"
                    ),
                    span,
                ));
            }
            let t = Type::Result {
                ok: Box::new(targs[0].clone()),
                err: Box::new(targs[1].clone()),
            };
            if targs[0] == Type::Void || targs[1] == Type::Void {
                return Err(Diagnostic::new(
                    "E0404: `Result[T, E]` cannot use `None` / `void` as its success or error type",
                    span,
                ));
            }
            validate_type(&t, &self.structs, &self.enums, span)?;
            t
        } else if let Some(t @ Type::Result { .. }) = expected {
            t.clone()
        } else {
            let missing = if is_ok { "error" } else { "success" };
            return Err(Diagnostic::new(
                format!(
                    "E0404: cannot infer the {missing} type of `{ctor}`; annotate the binding or return type as `Result[T, E]` or write `{ctor}[T, E](value)`"
                ),
                span,
            ));
        };
        let Type::Result { ok, err } = ty.clone() else {
            unreachable!()
        };
        let payload_ty = if is_ok { ok.as_ref() } else { err.as_ref() };
        self.mark_runtime_type(&ty);
        self.note_result_type(&ty);
        let payload = self.eval_owned_for_slot(payload_ty, &args[0], out)?;
        let val = self.build_result_value(&ty, is_ok, payload_ty, &payload, out);
        if self.type_needs_drop(&ty) {
            self.stmt_temps.push(TempDrop {
                val: val.clone(),
                ty: ty.clone(),
            });
        }
        Ok((ty, val))
    }

    /// Postfix `?`: evaluate `inner` as `Result[T, E]`; on `Ok(v)` continue with `T`, on `Err(e)`
    /// run the normal function-exit drops and return the error from the enclosing function.
    pub(super) fn gen_try_expr(
        &mut self,
        inner: &Expr,
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        let Some(ret_ty @ Type::Result { .. }) = self.current_ret.clone() else {
            let returns = self
                .current_ret
                .as_ref()
                .map(|t| t.name())
                .unwrap_or_else(|| "nothing".to_string());
            return Err(Diagnostic::new(
                format!(
                    "E0402: `?` requires the enclosing function to return `Result[T, E]`, but this function returns `{returns}`"
                ),
                span,
            ));
        };
        let (in_ty, val) = self.eval_expr(inner, out)?;
        let Type::Result {
            ok: in_ok,
            err: in_err,
        } = in_ty.clone()
        else {
            return Err(Diagnostic::new(
                format!(
                    "E0404: `?` expects a `Result[T, E]` value, found `{}`",
                    in_ty.name()
                ),
                inner.span,
            ));
        };
        let Type::Result {
            err: ret_err, ..
        } = ret_ty.clone()
        else {
            unreachable!()
        };
        if *in_err != *ret_err {
            return Err(Diagnostic::new(
                format!(
                    "E0402: cannot use `?` on `{}` in a function returning `{}`: error type `{}` does not match `{}`; convert the error explicitly",
                    in_ty.name(),
                    ret_ty.name(),
                    in_err.name(),
                    ret_err.name()
                ),
                span,
            ));
        }

        self.mark_runtime_type(&ret_ty);
        self.mark_runtime_type(&in_ty);
        self.note_result_type(&ret_ty);
        self.note_result_type(&in_ty);

        // Claiming the temporary transfers ownership of the active payload; otherwise the
        // source variable still owns its payload and we clone what we take out.
        let claimed = self.claim_stmt_temp(&val);
        let in_ir = ir_type(&in_ty);
        let slot = self.next_slot("try.res");
        let _ = writeln!(self.allocas, "  {slot} = alloca {in_ir}, align 8");
        let _ = writeln!(out, "  store {in_ir} {val}, ptr {slot}, align 8");
        let tag = self.next_tmp();
        let _ = writeln!(out, "  {tag} = extractvalue {in_ir} {val}, 0");
        let ok_lbl = self.fresh_label("try.ok");
        let err_lbl = self.fresh_label("try.err");
        self.emit_cond_br(&tag, &ok_lbl, &err_lbl, out);

        // Error path: take the error payload, promote it out of any active region, run every
        // scope/temp cleanup, then return a fresh Result with the same error type.
        self.start_block(&err_lbl, out);
        let err_ir = ir_type(&in_err);
        let err_align = ir_align(&in_err);
        let err_pay = self.result_payload_gep(&in_ir, &slot, out);
        let err_loaded = self.next_tmp();
        let _ = writeln!(
            out,
            "  {err_loaded} = load {err_ir}, ptr {err_pay}, align {err_align}"
        );
        let err_owned = if self.type_needs_drop(&in_err) && !claimed {
            self.emit_clone_value(&in_err, &err_loaded, out)
        } else {
            err_loaded
        };
        let err_final =
            self.emit_promote_return_value(&ret_err, &err_owned, Some(span), out);
        let ret_val = self.build_result_value(&ret_ty, false, &ret_err, &err_final, out);
        self.flush_stmt_temps(out);
        self.emit_func_exit_cleanup(None, out);
        let ret_ir = ir_type(&ret_ty);
        let _ = writeln!(out, "  ret {ret_ir} {ret_val}");
        self.terminated = true;

        // Success path: take the Ok payload and continue the surrounding expression.
        self.start_block(&ok_lbl, out);
        let ok_ir = ir_type(&in_ok);
        let ok_align = ir_align(&in_ok);
        let ok_pay = self.result_payload_gep(&in_ir, &slot, out);
        let ok_loaded = self.next_tmp();
        let _ = writeln!(
            out,
            "  {ok_loaded} = load {ok_ir}, ptr {ok_pay}, align {ok_align}"
        );
        let ok_owned = if self.type_needs_drop(&in_ok) && !claimed {
            self.emit_clone_value(&in_ok, &ok_loaded, out)
        } else {
            ok_loaded
        };
        if self.type_needs_drop(&in_ok) {
            self.stmt_temps.push(TempDrop {
                val: ok_owned.clone(),
                ty: in_ok.as_ref().clone(),
            });
        }
        Ok((in_ok.as_ref().clone(), ok_owned))
    }

    /// Per-`(T, E)` drop helper: branches on the `i1` tag and drops only the active arm.
    pub(super) fn ensure_result_drop_helper(&mut self, ty: &Type) -> String {
        let key = type_mangle_key(ty);
        let sym = format!("@archx_result_drop_{key}");
        if self.emitted_result_drops.contains(&key) {
            return sym;
        }
        self.emitted_result_drops.insert(key);
        let Type::Result { ok, err } = ty.clone() else {
            unreachable!()
        };
        let result_ir = ir_type(ty);
        let ok_needs_drop = self.type_needs_drop(&ok);
        let err_needs_drop = self.type_needs_drop(&err);

        let saved_tmp = self.next_tmp;
        let saved_lbl = self.next_label;
        let saved_term = self.terminated;
        self.next_tmp = 0;
        self.next_label = 0;
        self.terminated = false;

        let mut h = String::new();
        let _ = writeln!(
            h,
            "define private fastcc void {sym}({result_ir} %v) nounwind {{"
        );
        let _ = writeln!(h, "entry:");
        if !ok_needs_drop && !err_needs_drop {
            let _ = writeln!(h, "  ret void\n}}\n");
        } else {
            let _ = writeln!(h, "  %slot = alloca {result_ir}, align 8");
            let _ = writeln!(h, "  store {result_ir} %v, ptr %slot, align 8");
            let _ = writeln!(h, "  %tag = extractvalue {result_ir} %v, 0");
            let _ = writeln!(h, "  br i1 %tag, label %r.ok, label %r.err");
            let _ = writeln!(h, "r.ok:");
            if ok_needs_drop {
                let pay = self.result_payload_gep(&result_ir, "%slot", &mut h);
                let pv = self.next_tmp();
                let _ = writeln!(
                    h,
                    "  {pv} = load {}, ptr {pay}, align {}",
                    ir_type(&ok),
                    ir_align(&ok)
                );
                self.emit_drop_value(&ok, &pv, &mut h);
            }
            let _ = writeln!(h, "  br label %r.done");
            let _ = writeln!(h, "r.err:");
            if err_needs_drop {
                let pay = self.result_payload_gep(&result_ir, "%slot", &mut h);
                let pv = self.next_tmp();
                let _ = writeln!(
                    h,
                    "  {pv} = load {}, ptr {pay}, align {}",
                    ir_type(&err),
                    ir_align(&err)
                );
                self.emit_drop_value(&err, &pv, &mut h);
            }
            let _ = writeln!(h, "  br label %r.done");
            let _ = writeln!(h, "r.done:");
            let _ = writeln!(h, "  ret void\n}}\n");
        }
        self.extra_helpers.push_str(&h);
        self.next_tmp = saved_tmp;
        self.next_label = saved_lbl;
        self.terminated = saved_term;
        sym
    }

    /// Per-`(T, E)` clone helper: deep-clones only the active arm into a fresh Result value.
    pub(super) fn ensure_result_clone_helper(&mut self, ty: &Type) -> String {
        let key = type_mangle_key(ty);
        let sym = format!("@archx_result_clone_{key}");
        if self.emitted_result_clones.contains(&key) {
            return sym;
        }
        self.emitted_result_clones.insert(key);
        let Type::Result { ok, err } = ty.clone() else {
            unreachable!()
        };
        let result_ir = ir_type(ty);
        let ok_needs_drop = self.type_needs_drop(&ok);
        let err_needs_drop = self.type_needs_drop(&err);

        let saved_tmp = self.next_tmp;
        let saved_lbl = self.next_label;
        let saved_term = self.terminated;
        self.next_tmp = 0;
        self.next_label = 0;
        self.terminated = false;

        let mut h = String::new();
        let _ = writeln!(
            h,
            "define private fastcc {result_ir} {sym}({result_ir} %v) nounwind {{"
        );
        let _ = writeln!(h, "entry:");
        if !ok_needs_drop && !err_needs_drop {
            let _ = writeln!(h, "  ret {result_ir} %v\n}}\n");
        } else {
            let _ = writeln!(h, "  %src = alloca {result_ir}, align 8");
            let _ = writeln!(h, "  %dst = alloca {result_ir}, align 8");
            let _ = writeln!(h, "  store {result_ir} %v, ptr %src, align 8");
            let _ = writeln!(h, "  store {result_ir} zeroinitializer, ptr %dst, align 8");
            let _ = writeln!(h, "  %tag = extractvalue {result_ir} %v, 0");
            let _ = writeln!(h, "  store i1 %tag, ptr %dst, align 1");
            let _ = writeln!(h, "  br i1 %tag, label %r.ok, label %r.err");

            let _ = writeln!(h, "r.ok:");
            {
                let sp = self.result_payload_gep(&result_ir, "%src", &mut h);
                let sv = self.next_tmp();
                let _ = writeln!(
                    h,
                    "  {sv} = load {}, ptr {sp}, align {}",
                    ir_type(&ok),
                    ir_align(&ok)
                );
                let cv = if ok_needs_drop {
                    self.emit_clone_value(&ok, &sv, &mut h)
                } else {
                    sv
                };
                let dp = self.result_payload_gep(&result_ir, "%dst", &mut h);
                let _ = writeln!(
                    h,
                    "  store {} {cv}, ptr {dp}, align {}",
                    ir_type(&ok),
                    ir_align(&ok)
                );
            }
            let _ = writeln!(h, "  br label %r.done");

            let _ = writeln!(h, "r.err:");
            {
                let sp = self.result_payload_gep(&result_ir, "%src", &mut h);
                let sv = self.next_tmp();
                let _ = writeln!(
                    h,
                    "  {sv} = load {}, ptr {sp}, align {}",
                    ir_type(&err),
                    ir_align(&err)
                );
                let cv = if err_needs_drop {
                    self.emit_clone_value(&err, &sv, &mut h)
                } else {
                    sv
                };
                let dp = self.result_payload_gep(&result_ir, "%dst", &mut h);
                let _ = writeln!(
                    h,
                    "  store {} {cv}, ptr {dp}, align {}",
                    ir_type(&err),
                    ir_align(&err)
                );
            }
            let _ = writeln!(h, "  br label %r.done");
            let _ = writeln!(h, "r.done:");
            let _ = writeln!(h, "  %res = load {result_ir}, ptr %dst, align 8");
            let _ = writeln!(h, "  ret {result_ir} %res\n}}\n");
        }
        self.extra_helpers.push_str(&h);
        self.next_tmp = saved_tmp;
        self.next_label = saved_lbl;
        self.terminated = saved_term;
        sym
    }
}
