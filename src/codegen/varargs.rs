//! AX-054: Pythonic call binding for `*args`, `**kwargs`, `f(*xs)`, `f(**d)`, keyword-only
//! parameters and combined defaults/keywords.
//!
//! The fast fixed-arity path in `calls.rs` stays untouched for ordinary calls. This module handles
//! calls that either target a variadic/keyword-only signature or contain `*`/`**` unpacking:
//!
//! * **Static binding** (no dynamic unpacking after literal `*[...]` / `**{...}` expansion) maps
//!   positional and keyword arguments at compile time, fills defaults, packs `*args` into a
//!   compat dynamic tuple (tag 10) or a native `list[T]`, packs `**kwargs` into a
//!   `dict[str, any]`/`dict[str, T]`, and reports duplicate/unexpected/missing errors as
//!   compile-time diagnostics.
//! * **Runtime binding** (a list/tuple/`any` starred expression or a dict `**` expression whose
//!   keys are not literal) builds the packed argument values once and emits a small inline CFG
//!   binder with runtime duplicate/unexpected/missing `TypeError`s (compat) or type-fail panics
//!   (native).
//!
//! All owned packed containers and fixed runtime slots live in a dedicated scope whose RAII
//! ownership drops run immediately after the callee returns (and on every error edge through the
//! existing AX-047 pending-exception cleanup), so no packed argument can leak or dangle.

use std::collections::HashSet;
use std::fmt::Write as _;

use crate::ast::*;
use crate::diag::{Diagnostic, Result, Span};

use super::expr::pack_long_str_w0;
use super::*;

/// Synthetic keyword entry name used for `**expr` call unpacking.
pub(super) const KW_UNPACK: &str = "**";

/// Expands statically-known unpacking in a call argument list: `*[...]` / `*(...)` become
/// ordinary positional arguments and `**{...}` with all-string keys becomes ordinary keyword
/// entries. Returns the flattened lists; any remaining `Starred` / `"**"` entry is dynamic and
/// routed to the runtime binder.
pub(super) fn expand_call_literals(
    pos_args: &[Expr],
    kw_args: &[(String, Expr, Span)],
) -> (Vec<Expr>, Vec<(String, Expr, Span)>) {
    let mut pos = Vec::with_capacity(pos_args.len());
    for arg in pos_args {
        match &arg.kind {
            ExprKind::Starred(inner) => match &inner.kind {
                ExprKind::ArrayLit(items) | ExprKind::TupleLit(items) => {
                    pos.extend(items.iter().cloned());
                }
                _ => pos.push(arg.clone()),
            },
            _ => pos.push(arg.clone()),
        }
    }
    let mut kw = Vec::with_capacity(kw_args.len());
    for (name, val, span) in kw_args {
        if name == KW_UNPACK {
            if let ExprKind::DictLit(pairs) = &val.kind {
                let all_str = pairs
                    .iter()
                    .all(|(k, _)| matches!(&k.kind, ExprKind::Str(_)));
                if all_str {
                    for (k, v) in pairs {
                        if let ExprKind::Str(key) = &k.kind {
                            kw.push((key.clone(), v.clone(), *span));
                        }
                    }
                    continue;
                }
            }
        }
        kw.push((name.clone(), val.clone(), *span));
    }
    (pos, kw)
}

pub(super) fn has_dynamic_unpack(
    pos_args: &[Expr],
    kw_args: &[(String, Expr, Span)],
) -> bool {
    pos_args
        .iter()
        .any(|a| matches!(a.kind, ExprKind::Starred(_)))
        || kw_args.iter().any(|(k, _, _)| k == KW_UNPACK)
}

/// True when a call cannot use the fixed-arity fast path: variadic signature, keyword-only
/// parameters, or dynamic `*`/`**` unpacking.
pub(super) fn call_needs_binder(
    sig: &FuncSig,
    pos_args: &[Expr],
    kw_args: &[(String, Expr, Span)],
) -> bool {
    sig.is_variadic()
        || sig.param_kinds.contains(&ParamKind::KwOnly)
        || has_dynamic_unpack(pos_args, kw_args)
}

impl Codegen {
    /// Evaluate one argument expression for a fixed parameter `expected`, applying the same
    /// implicit conversions as the ordinary call path (Any boxing/unboxing, bigint narrowing).
    fn eval_param_arg(
        &mut self,
        func_name: &str,
        idx: usize,
        expected: &Type,
        expr: &Expr,
        out: &mut String,
    ) -> Result<String> {
        if *expected == Type::Any {
            return self.eval_expr_as_any(expr, out);
        }
        let (ty, val) = self.eval_expr_typed(expr, Some(expected), out)?;
        if ty == *expected {
            Ok(val)
        } else if ty == Type::Any {
            self.emit_unbox_any(expected, &val, expr.span, out)
        } else if *expected == Type::Int && ty == Type::BigInt {
            Ok(self.emit_bigint_narrow(&val, out))
        } else if *expected == Type::BigInt && ty == Type::Int {
            self.used_bigint = true;
            Ok(self.emit_bigint_pack_i64(&val, out))
        } else if *expected == Type::Float && ty == Type::BigInt {
            self.emit_numeric_as_double(&ty, &val, expr.span, out)
        } else {
            Err(Diagnostic::new(
                format!(
                    "argument {} of `{func_name}` expects `{}`, found `{}`",
                    idx + 1,
                    expected.name(),
                    ty.name()
                ),
                expr.span,
            ))
        }
    }

    /// Emits the physical `fastcc` call after all argument values (fixed, packed `*args`, packed
    /// `**kwargs`) have been evaluated. Returns the result value and registers an owned result
    /// temporary with the normal statement-temp machinery.
    fn emit_physical_user_call(
        &mut self,
        name: &str,
        sig: &FuncSig,
        args: &[(Type, String)],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if sig.c_abi {
            return Err(Diagnostic::new(
                format!(
                    "starred/keyword-variadic call binding is not supported for `extern \"C\"` function `{name}`"
                ),
                span,
            ));
        }
        let symbol = self
            .extern_symbols
            .get(name)
            .cloned()
            .unwrap_or_else(|| mangle(&self.module, name));
        if sig.is_generator {
            self.note_generator_runtime();
            let raw = self.next_tmp();
            let mut call = format!("  {raw} = call fastcc ptr {symbol}(");
            for (i, (ty, val)) in args.iter().enumerate() {
                if i > 0 {
                    call.push_str(", ");
                }
                let _ = write!(call, "{} {}", ir_type(ty), val);
            }
            call.push_str(")\n");
            out.push_str(&call);
            self.emit_exc_check(span.line, out);
            let wrapped = self.next_tmp();
            let _ = writeln!(
                out,
                "  {wrapped} = call fastcc %ArchxAny @archx_gen_wrap(ptr {raw})"
            );
            self.stmt_temps.push(TempDrop {
                val: wrapped.clone(),
                ty: Type::Any,
            });
            return Ok((Type::Any, wrapped));
        }
        if sig.ret.is_none() {
            let mut call = format!("  call fastcc void {symbol}(");
            for (i, (ty, val)) in args.iter().enumerate() {
                if i > 0 {
                    call.push_str(", ");
                }
                let _ = write!(call, "{} {}", ir_type(ty), val);
            }
            call.push_str(")\n");
            out.push_str(&call);
            self.emit_exc_check(span.line, out);
            return Ok((Type::Void, String::new()));
        }
        let reg = self.next_tmp();
        let ret_ir = ir_ret_type(sig.ret.as_ref());
        let mut call = format!("  {reg} = call fastcc {ret_ir} {symbol}(");
        for (i, (ty, val)) in args.iter().enumerate() {
            if i > 0 {
                call.push_str(", ");
            }
            let _ = write!(call, "{} {}", ir_type(ty), val);
        }
        call.push_str(")\n");
        out.push_str(&call);
        self.emit_exc_check(span.line, out);
        match &sig.ret {
            Some(ty) => {
                if self.type_needs_drop(ty) {
                    self.stmt_temps.push(TempDrop {
                        val: reg.clone(),
                        ty: ty.clone(),
                    });
                }
                Ok((ty.clone(), reg))
            }
            None => Ok((Type::Void, String::new())),
        }
    }

    /// Entry point for every user/imported-function call that needs AX-054 binding.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn emit_user_call_bound(
        &mut self,
        name: &str,
        sig: &FuncSig,
        pos_args: &[Expr],
        kw_args: &[(String, Expr, Span)],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if has_dynamic_unpack(pos_args, kw_args) {
            return self.emit_runtime_bound_call(name, sig, pos_args, kw_args, span, out);
        }
        self.emit_static_bound_call(name, sig, pos_args, kw_args, span, out)
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_static_bound_call(
        &mut self,
        name: &str,
        sig: &FuncSig,
        pos_args: &[Expr],
        kw_args: &[(String, Expr, Span)],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        let fixed = sig.params.len();
        let normal_count = sig.positional_count();
        let mut slots: Vec<Option<Expr>> = vec![None; fixed];
        let mut extra_pos: Vec<Expr> = Vec::new();
        for (i, arg) in pos_args.iter().enumerate() {
            if i < normal_count {
                slots[i] = Some(arg.clone());
            } else if sig.vararg_elem.is_some() {
                extra_pos.push(arg.clone());
            } else {
                let max = normal_count;
                return Err(Diagnostic::new(
                    format!(
                        "function `{name}` expects {max} argument{}, but {} {} supplied",
                        if max == 1 { "" } else { "s" },
                        pos_args.len(),
                        if pos_args.len() == 1 { "was" } else { "were" }
                    ),
                    span,
                ));
            }
        }
        let mut extra_kw: Vec<(String, Expr, Span)> = Vec::new();
        let mut seen_kw: HashSet<String> = HashSet::new();
        for (kw, val, kw_span) in kw_args {
            if kw == KW_UNPACK {
                return Err(Diagnostic::new(
                    "internal error: dynamic `**` reached static call binder",
                    *kw_span,
                ));
            }
            if !seen_kw.insert(kw.clone()) {
                return Err(Diagnostic::new(
                    format!("function `{name}` got multiple values for parameter `{kw}`"),
                    *kw_span,
                ));
            }
            if let Some(idx) = sig.param_names.iter().position(|p| p == kw) {
                if slots[idx].is_some() {
                    return Err(Diagnostic::new(
                        format!("function `{name}` got multiple values for parameter `{kw}`"),
                        *kw_span,
                    ));
                }
                slots[idx] = Some(val.clone());
            } else if sig.kwarg_val.is_some() {
                extra_kw.push((kw.clone(), val.clone(), *kw_span));
            } else {
                return Err(Diagnostic::new(
                    format!("function `{name}` has no parameter named `{kw}`"),
                    *kw_span,
                ));
            }
        }
        for (i, slot) in slots.iter_mut().enumerate() {
            if slot.is_none() {
                match &sig.defaults[i] {
                    Some(default) => *slot = Some(default.clone()),
                    None => {
                        return Err(Diagnostic::new(
                            format!(
                                "function `{name}` is missing a value for parameter `{}`",
                                sig.param_names[i]
                            ),
                            span,
                        ))
                    }
                }
            }
        }

        // Validate parameter types before allocating or emitting (so a diagnostic never leaves
        // partially-emitted IR in the module).
        let mut fixed_vals: Vec<(Type, String)> = Vec::with_capacity(fixed);
        for i in 0..fixed {
            let expr = slots[i].as_ref().expect("slot filled");
            let expected = sig.params[i].clone();
            let ev = self.eval_param_arg(name, i, &expected, expr, out)?;
            fixed_vals.push((expected, ev));
        }

        // A dedicated scope owns packed containers and drops them right after the call (and on
        // error edges through `emit_exception_transfer`).
        self.push_scope();
        let result = self.build_static_packed_args_and_call(
            name,
            sig,
            fixed_vals,
            &extra_pos,
            &extra_kw,
            span,
            out,
        );
        if let Ok((_, ref val)) = result {
            // The callee has returned; packed argument containers are no longer borrowed.
            let _ = val;
            self.pop_scope_with_drops(out);
        }
        if result.is_err() {
            self.scopes.pop();
        }
        result
    }

    #[allow(clippy::too_many_arguments)]
    fn build_static_packed_args_and_call(
        &mut self,
        name: &str,
        sig: &FuncSig,
        mut fixed_vals: Vec<(Type, String)>,
        extra_pos: &[Expr],
        extra_kw: &[(String, Expr, Span)],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if let Some(elem_ty) = &sig.vararg_elem {
            let container_ty = self.lowered_param_type(ParamKind::VarArgs, elem_ty);
            if self.is_compat() {
                // The builder slot is scope-owned while arguments are packed (so an exception
                // during a later argument drops the partial vector); `finish` transfers the
                // vector into the tag-10 tuple cell by zeroing the builder slot first.
                let builder = self.alloc_owned_slot(
                    "vararg.vec",
                    &Type::Array(Box::new(Type::Any)),
                    out,
                );
                for expr in extra_pos {
                    let av = self.eval_owned_for_slot(&Type::Any, expr, out)?;
                    self.emit_list_push_raw(&builder, &Type::Any, &av, out)?;
                }
                let cslot = self.finish_compat_vararg_builder(&builder, out)?;
                let tuple = self.next_tmp();
                let _ = writeln!(out, "  {tuple} = load %ArchxAny, ptr {cslot}, align 8");
                fixed_vals.push((container_ty, tuple));
            } else {
                let slot = self.alloc_owned_slot("vararg.vec", &container_ty, out);
                for expr in extra_pos {
                    let v = self.eval_owned_for_slot(elem_ty, expr, out)?;
                    self.emit_list_push_raw(&slot, elem_ty, &v, out)?;
                }
                let vec = self.next_tmp();
                let _ = writeln!(out, "  {vec} = load %ArchxVec, ptr {slot}, align 8");
                fixed_vals.push((container_ty, vec));
            }
        } else if !extra_pos.is_empty() {
            return Err(Diagnostic::new(
                format!(
                    "function `{name}` expects {} argument(s), but {} were supplied",
                    sig.positional_count(),
                    extra_pos.len()
                ),
                span,
            ));
        }

        if let Some(val_ty) = &sig.kwarg_val {
            let container_ty = self.lowered_param_type(ParamKind::KwArgs, val_ty);
            let pairs: Vec<(Expr, Expr)> = extra_kw
                .iter()
                .map(|(k, v, _)| {
                    let origin = v.origin;
                    (
                        Expr {
                            kind: ExprKind::Str(k.clone()),
                            origin,
                        },
                        v.clone(),
                    )
                })
                .collect();
            let (_, dict) = self.eval_dict_lit(&pairs, Some(&container_ty), span, out)?;
            fixed_vals.push((container_ty, dict));
        } else if !extra_kw.is_empty() {
            return Err(Diagnostic::new(
                format!(
                    "function `{name}` has no parameter named `{}`",
                    extra_kw[0].0
                ),
                extra_kw[0].2,
            ));
        }

        self.emit_physical_user_call(name, sig, &fixed_vals, span, out)
    }

    /// Compile-time constant `%ArchxStr` value (SSO for <=12 bytes, static global otherwise).
    pub(super) fn emit_const_str_value(&mut self, text: &str, out: &mut String) -> String {
        self.used_str_type = true;
        let bytes = text.as_bytes();
        if bytes.len() <= 12 {
            self.eval_str_lit(text).1
        } else {
            let sym = self.strings.intern(text);
            let w0 = pack_long_str_w0(bytes);
            let p_int = self.next_tmp();
            let _ = writeln!(out, "  {p_int} = ptrtoint ptr {sym} to i64");
            let s0 = self.next_tmp();
            let _ = writeln!(out, "  {s0} = insertvalue %ArchxStr poison, i64 {w0}, 0");
            let s1 = self.next_tmp();
            let _ = writeln!(out, "  {s1} = insertvalue %ArchxStr {s0}, i64 {p_int}, 1");
            s1
        }
    }

    /// Allocates a zero-initialized owned spill slot in the current scope; RAII cleanup drops it
    /// after the call or on any exception edge.
    fn alloc_owned_slot(&mut self, hint: &str, ty: &Type, out: &mut String) -> String {
        let ptr = self.next_slot(hint);
        let _ = writeln!(
            self.allocas,
            "  {ptr} = alloca {}, align {}",
            ir_type(ty),
            ir_align(ty)
        );
        let _ = writeln!(
            out,
            "  store {} zeroinitializer, ptr {ptr}, align {}",
            ir_type(ty),
            ir_align(ty)
        );
        if self.type_needs_drop(ty) {
            self.scopes
                .last_mut()
                .expect("runtime binder scope")
                .owned_buffers
                .push(DropTarget::TypedSlot {
                    ptr: ptr.clone(),
                    ty: ty.clone(),
                });
        }
        ptr
    }

    fn store_owned_slot(&mut self, ptr: &str, ty: &Type, val: &str, out: &mut String) {
        let _ = writeln!(
            out,
            "  store {} {val}, ptr {ptr}, align {}",
            ir_type(ty),
            ir_align(ty)
        );
    }

    /// Converts a borrowed/owned raw value from `src_ty` to `dst_ty`, returning an **owned,
    /// unregistered** value (the caller transfers it into a slot or container). Any value with an
    /// owned type is cloned/boxed/unbox-owned so it can outlive the source container.
    fn coerce_owned_unregistered(
        &mut self,
        src_ty: &Type,
        raw: &str,
        dst_ty: &Type,
        span: Span,
        out: &mut String,
    ) -> Result<String> {
        if src_ty == dst_ty {
            if self.type_needs_drop(dst_ty) {
                return Ok(self.emit_clone_value(dst_ty, raw, out));
            }
            return Ok(raw.to_string());
        }
        if *dst_ty == Type::Any {
            // `emit_box_any_owned` returns an owned unregistered `%ArchxAny` (it claims a source
            // temp or clones when the input is borrowed).
            return self.emit_box_any_owned(src_ty, raw, span, out);
        }
        if *src_ty == Type::Any {
            let v = self.emit_unbox_any(dst_ty, raw, span, out)?;
            if self.type_needs_drop(dst_ty) {
                // `emit_unbox_any` registers a cloned owned value in `stmt_temps` for heap types;
                // claim it so the caller owns it directly (and no end-of-statement double drop).
                let _ = self.claim_stmt_temp(&v);
            }
            return Ok(v);
        }
        if *dst_ty == Type::Int && *src_ty == Type::BigInt {
            return Ok(self.emit_bigint_narrow(raw, out));
        }
        if *dst_ty == Type::BigInt && *src_ty == Type::Int {
            self.used_bigint = true;
            return Ok(self.emit_bigint_pack_i64(raw, out));
        }
        if *dst_ty == Type::Float && *src_ty == Type::BigInt {
            return self.emit_numeric_as_double(src_ty, raw, span, out);
        }
        Err(Diagnostic::new(
            format!(
                "argument expects `{}`, found `{}`",
                dst_ty.name(),
                src_ty.name()
            ),
            span,
        ))
    }

    /// Runtime argument-binding failure: compat raises a catchable `TypeError`; native traps
    /// through the existing type-fail helper. Either way the current block terminates and the
    /// caller starts the continuation block explicitly.
    fn emit_call_runtime_fail(&mut self, msg: &str, span: Span, out: &mut String) {
        if self.is_compat() {
            self.emit_raise_builtin(crate::exceptions::TYPE_ERROR, msg, out);
            self.terminated = true;
        } else {
            self.used_type_fail = true;
            let sym = self.strings.intern(msg);
            let _ = writeln!(out, "  call void @archx_type_fail(ptr {sym})");
            let _ = writeln!(out, "  unreachable");
            self.terminated = true;
        }
        let _ = span;
    }

    /// Trailing comma + parentheses closing helper for a compat dynamic tuple cell built from a
    /// `%ArchxVec` builder slot. Transfers vector ownership out of the builder slot (zeroing it
    /// so scope cleanup does not double-free) and stores the tagged `%ArchxAny` in a fresh owned
    /// container slot.
    fn finish_compat_vararg_builder(
        &mut self,
        builder_slot: &str,
        out: &mut String,
    ) -> Result<String> {
        let vec = self.next_tmp();
        let _ = writeln!(out, "  {vec} = load %ArchxVec, ptr {builder_slot}, align 8");
        let _ = writeln!(
            out,
            "  store %ArchxVec zeroinitializer, ptr {builder_slot}, align 8"
        );
        let tuple = self.emit_wrap_any_tuple_cell(&vec, out);
        let cslot = self.alloc_owned_slot("bind.vararg", &Type::Any, out);
        self.store_owned_slot(&cslot, &Type::Any, &tuple, out);
        Ok(cslot)
    }

    /// Pushes the elements of one `*iterable` expression into a `list[any]` builder, cloning or
    /// boxing each element into an owned unregistered `%ArchxAny`.
    fn emit_star_iter_into_any_list(
        &mut self,
        inner: &Expr,
        dest_slot: &str,
        out: &mut String,
    ) -> Result<()> {
        let (ity, ival) = self.eval_expr(inner, out)?;
        match &ity {
            Type::Array(elem_ty) => {
                let len = self.next_tmp();
                let _ = writeln!(out, "  {len} = extractvalue %ArchxVec {ival}, 0");
                let data = self.next_tmp();
                let _ = writeln!(out, "  {data} = extractvalue %ArchxVec {ival}, 2");
                let idx_slot = self.next_slot("bind.star.idx");
                let _ = writeln!(self.allocas, "  {idx_slot} = alloca i64, align 8");
                let _ = writeln!(out, "  store i64 0, ptr {idx_slot}, align 8");
                let cond = self.fresh_label("bind.star.cond");
                let body = self.fresh_label("bind.star.body");
                let step = self.fresh_label("bind.star.step");
                let end = self.fresh_label("bind.star.end");
                self.emit_br(&cond, out);
                self.start_block(&cond, out);
                let i = self.next_tmp();
                let _ = writeln!(out, "  {i} = load i64, ptr {idx_slot}, align 8");
                let more = self.next_tmp();
                let _ = writeln!(out, "  {more} = icmp slt i64 {i}, {len}");
                self.emit_cond_br(&more, &body, &end, out);
                self.start_block(&body, out);
                let mark = self.stmt_temps.len();
                let mem_ty = elem_mem_ir_type(elem_ty);
                let ep = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {ep} = getelementptr inbounds {mem_ty}, ptr {data}, i64 {i}"
                );
                let ev = self.emit_elem_load(elem_ty, &ep, out);
                let av = if **elem_ty == Type::Any {
                    self.emit_clone_value(&Type::Any, &ev, out)
                } else {
                    self.emit_box_any_owned(elem_ty, &ev, inner.span, out)?
                };
                self.emit_list_push_raw(dest_slot, &Type::Any, &av, out)?;
                self.flush_stmt_temps_from(mark, out);
                self.emit_br(&step, out);
                self.start_block(&step, out);
                let i2 = self.next_tmp();
                let _ = writeln!(out, "  {i2} = load i64, ptr {idx_slot}, align 8");
                let next = self.next_tmp();
                let _ = writeln!(out, "  {next} = add nuw nsw i64 {i2}, 1 ; archx.proof kind=loop-bound value=%{next} site=runtime detail=starred bind loop index is guarded by i < container len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64");
                let _ = writeln!(out, "  store i64 {next}, ptr {idx_slot}, align 8");
                self.emit_br(&cond, out);
                self.start_block(&end, out);
            }
            Type::Tuple(items) => {
                let tup_ir = ir_type(&ity);
                for (i, item_ty) in items.iter().enumerate() {
                    let mark = self.stmt_temps.len();
                    let fv = self.next_tmp();
                    let _ = writeln!(out, "  {fv} = extractvalue {tup_ir} {ival}, {i}");
                    let av = if *item_ty == Type::Any {
                        self.emit_clone_value(&Type::Any, &fv, out)
                    } else {
                        self.emit_box_any_owned(item_ty, &fv, inner.span, out)?
                    };
                    self.emit_list_push_raw(dest_slot, &Type::Any, &av, out)?;
                    self.flush_stmt_temps_from(mark, out);
                }
            }
            Type::Any => {
                self.mark_runtime_type(&Type::Any);
                self.used_any_rt = true;
                let len = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {len} = call fastcc i64 @archx_any_len(%ArchxAny {ival})"
                );
                let idx_slot = self.next_slot("bind.star.any.idx");
                let _ = writeln!(self.allocas, "  {idx_slot} = alloca i64, align 8");
                let _ = writeln!(out, "  store i64 0, ptr {idx_slot}, align 8");
                let cond = self.fresh_label("bind.star.any.cond");
                let body = self.fresh_label("bind.star.any.body");
                let step = self.fresh_label("bind.star.any.step");
                let end = self.fresh_label("bind.star.any.end");
                self.emit_br(&cond, out);
                self.start_block(&cond, out);
                let i = self.next_tmp();
                let _ = writeln!(out, "  {i} = load i64, ptr {idx_slot}, align 8");
                let more = self.next_tmp();
                let _ = writeln!(out, "  {more} = icmp slt i64 {i}, {len}");
                self.emit_cond_br(&more, &body, &end, out);
                self.start_block(&body, out);
                let mark = self.stmt_temps.len();
                let idx_any = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {idx_any} = insertvalue %ArchxAny {{ i64 2, i64 0, i64 0 }}, i64 {i}, 1"
                );
                let lv = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {lv} = call fastcc %ArchxAny @archx_any_get_idx(%ArchxAny {ival}, %ArchxAny {idx_any})"
                );
                self.emit_list_push_raw(dest_slot, &Type::Any, &lv, out)?;
                self.flush_stmt_temps_from(mark, out);
                self.emit_br(&step, out);
                self.start_block(&step, out);
                let i2 = self.next_tmp();
                let _ = writeln!(out, "  {i2} = load i64, ptr {idx_slot}, align 8");
                let next = self.next_tmp();
                let _ = writeln!(out, "  {next} = add nuw nsw i64 {i2}, 1 ; archx.proof kind=loop-bound value=%{next} site=runtime detail=starred dynamic bind loop index is guarded by i < any len <= MAX_ARRAY_LEN / 2^32; i + 1 fits i64");
                let _ = writeln!(out, "  store i64 {next}, ptr {idx_slot}, align 8");
                self.emit_br(&cond, out);
                self.start_block(&end, out);
            }
            _ => {
                return Err(Diagnostic::new(
                    format!(
                        "argument after `*` must be a list, tuple, or dynamic iterable, found `{}`",
                        ity.name()
                    ),
                    inner.span,
                ))
            }
        }
        Ok(())
    }

    /// Builds the runtime positional argument vector (`list[any]`) from mixed explicit/`*`
    /// arguments inside the current binder scope. Returns the spill slot holding the `%ArchxVec`.
    fn emit_dynamic_pos_builder(
        &mut self,
        pos_args: &[Expr],
        out: &mut String,
    ) -> Result<String> {
        let pos_slot =
            self.alloc_owned_slot("bind.pos", &Type::Array(Box::new(Type::Any)), out);
        for arg in pos_args {
            match &arg.kind {
                ExprKind::Starred(inner) => {
                    self.emit_star_iter_into_any_list(inner, &pos_slot, out)?;
                }
                _ => {
                    let av = self.eval_owned_for_slot(&Type::Any, arg, out)?;
                    self.emit_list_push_raw(&pos_slot, &Type::Any, &av, out)?;
                }
            }
        }
        Ok(pos_slot)
    }

    /// AX-054: `print(*xs, sep=..., end=...)` with a dynamic iterable. The arguments are
    /// materialized once into a `list[any]` and printed through `@archx_any_print` (container
    /// repr disabled at the top level) with Python's sep/end semantics.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn emit_print_with_unpack(
        &mut self,
        pos_args: &[Expr],
        sep_expr: Option<&Expr>,
        end_expr: Option<&Expr>,
        file_expr: Option<&Expr>,
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if let Some(fe) = file_expr {
            let _ = fe;
            return Err(Diagnostic::new(
                "`print(*args, file=...)` with dynamic `*` unpacking is not supported yet",
                span,
            ));
        }
        self.push_scope();
        let pos_slot = self.emit_dynamic_pos_builder(pos_args, out)?;
        let sep_val = if let Some(se) = sep_expr {
            let (sty, sv) = self.eval_expr(se, out)?;
            if sty != Type::Str {
                self.scopes.pop();
                return Err(Diagnostic::new(
                    format!("`sep` must be `str`, found `{}`", sty.name()),
                    se.span,
                ));
            }
            Some(sv)
        } else {
            None
        };
        let end_val = if let Some(ee) = end_expr {
            let (ety, ev) = self.eval_expr(ee, out)?;
            if ety != Type::Str {
                self.scopes.pop();
                return Err(Diagnostic::new(
                    format!("`end` must be `str`, found `{}`", ety.name()),
                    ee.span,
                ));
            }
            Some(ev)
        } else {
            None
        };
        let vec = self.next_tmp();
        let _ = writeln!(out, "  {vec} = load %ArchxVec, ptr {pos_slot}, align 8");
        let len = self.next_tmp();
        let _ = writeln!(out, "  {len} = extractvalue %ArchxVec {vec}, 0");
        let data = self.next_tmp();
        let _ = writeln!(out, "  {data} = extractvalue %ArchxVec {vec}, 2");
        let idx_slot = self.next_slot("prstar.idx");
        let _ = writeln!(self.allocas, "  {idx_slot} = alloca i64, align 8");
        let _ = writeln!(out, "  store i64 0, ptr {idx_slot}, align 8");
        let cond = self.fresh_label("prstar.cond");
        let body = self.fresh_label("prstar.body");
        let sep_lbl = self.fresh_label("prstar.sep");
        let elem_lbl = self.fresh_label("prstar.elem");
        let step = self.fresh_label("prstar.step");
        let end = self.fresh_label("prstar.end");
        self.emit_br(&cond, out);
        self.start_block(&cond, out);
        let i = self.next_tmp();
        let _ = writeln!(out, "  {i} = load i64, ptr {idx_slot}, align 8");
        let more = self.next_tmp();
        let _ = writeln!(out, "  {more} = icmp slt i64 {i}, {len}");
        self.emit_cond_br(&more, &body, &end, out);
        self.start_block(&body, out);
        let gt0 = self.next_tmp();
        let _ = writeln!(out, "  {gt0} = icmp sgt i64 {i}, 0");
        self.emit_cond_br(&gt0, &sep_lbl, &elem_lbl, out);
        self.start_block(&sep_lbl, out);
        if let Some(sv) = &sep_val {
            self.used_str_print = true;
            let _ = writeln!(
                out,
                "  call fastcc void @archx_str_print(%ArchxStr {sv}, i1 false)"
            );
        } else {
            self.used_putchar = true;
            let sp = self.next_tmp();
            let _ = writeln!(out, "  {sp} = call i32 @putchar(i32 32)");
        }
        self.emit_br(&elem_lbl, out);
        self.start_block(&elem_lbl, out);
        let ep = self.next_tmp();
        let _ = writeln!(
            out,
            "  {ep} = getelementptr inbounds %ArchxAny, ptr {data}, i64 {i}"
        );
        let ev = self.next_tmp();
        let _ = writeln!(out, "  {ev} = load %ArchxAny, ptr {ep}, align 8");
        self.mark_runtime_type(&Type::Any);
        self.used_any_rt = true;
        let _ = writeln!(
            out,
            "  call fastcc void @archx_any_print(%ArchxAny {ev}, i1 false, i1 false)"
        );
        self.emit_br(&step, out);
        self.start_block(&step, out);
        let i2 = self.next_tmp();
        let _ = writeln!(out, "  {i2} = load i64, ptr {idx_slot}, align 8");
        let next = self.next_tmp();
        let _ = writeln!(out, "  {next} = add nuw nsw i64 {i2}, 1 ; archx.proof kind=loop-bound value=%{next} site=runtime detail=print(*args) loop index is guarded by i < pos_len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64");
        let _ = writeln!(out, "  store i64 {next}, ptr {idx_slot}, align 8");
        self.emit_br(&cond, out);
        self.start_block(&end, out);
        if let Some(ev) = &end_val {
            self.used_str_print = true;
            let _ = writeln!(
                out,
                "  call fastcc void @archx_str_print(%ArchxStr {ev}, i1 false)"
            );
        } else {
            self.used_putchar = true;
            let nl = self.next_tmp();
            let _ = writeln!(out, "  {nl} = call i32 @putchar(i32 10)");
        }
        self.pop_scope_with_drops(out);
        Ok((Type::Void, String::new()))
    }

    fn emit_dict_lookup_str_exists(
        &mut self,
        dict: &str,
        key: &str,
        out: &mut String,
    ) -> String {
        self.mark_dict_lookup(&Type::Str);
        self.used_dict_rt = true;
        self.used_dict_type = true;
        self.used_str_type = true;
        let idx = self.next_tmp();
        let _ = writeln!(
            out,
            "  {idx} = call fastcc i64 @archx_dict_lookup_str(i64 {dict}, %ArchxStr {key})"
        );
        let found = self.next_tmp();
        let _ = writeln!(out, "  {found} = icmp sge i64 {idx}, 0");
        found
    }

    /// Inserts an already-owned value under a string key (the key clone is owned by the dict).
    fn emit_dict_insert_str_owned(
        &mut self,
        dict: &str,
        val_ty: &Type,
        key: &str,
        owned_val: &str,
        out: &mut String,
    ) {
        self.used_dict_rt = true;
        self.used_dict_type = true;
        self.used_str_type = true;
        self.mark_runtime_type(val_ty);
        self.mark_dict_upsert(&Type::Str);
        let up = self.next_tmp();
        let _ = writeln!(
            out,
            "  {up} = call fastcc {{ i64, i1 }} @archx_dict_upsert_str(i64 {dict}, %ArchxStr {key})"
        );
        let didx = self.next_tmp();
        let _ = writeln!(out, "  {didx} = extractvalue {{ i64, i1 }} {up}, 0");
        let existed = self.next_tmp();
        let _ = writeln!(out, "  {existed} = extractvalue {{ i64, i1 }} {up}, 1");
        let raw = self.next_tmp();
        let _ = writeln!(out, "  {raw} = and i64 {dict}, -4");
        let hdr = self.next_tmp();
        let _ = writeln!(out, "  {hdr} = inttoptr i64 {raw} to ptr");
        let vg = self.next_tmp();
        let _ = writeln!(
            out,
            "  {vg} = getelementptr inbounds %ArchxDictHdr, ptr {hdr}, i32 0, i32 6"
        );
        let vp = self.next_tmp();
        let _ = writeln!(out, "  {vp} = load ptr, ptr {vg}, align 8");
        let vmem = elem_mem_ir_type(val_ty);
        let vep = self.next_tmp();
        let _ = writeln!(
            out,
            "  {vep} = getelementptr inbounds {vmem}, ptr {vp}, i64 {didx}"
        );
        if self.type_needs_drop(val_ty) {
            let drop_lbl = self.fresh_label("bind.dins.drop");
            let store_lbl = self.fresh_label("bind.dins.store");
            self.emit_cond_br(&existed, &drop_lbl, &store_lbl, out);
            self.start_block(&drop_lbl, out);
            let old = self.emit_elem_load(val_ty, &vep, out);
            self.emit_drop_value(val_ty, &old, out);
            self.emit_br(&store_lbl, out);
            self.start_block(&store_lbl, out);
        }
        self.emit_elem_store(val_ty, owned_val, &vep, out);
    }

    /// Packs a suffix of a `list[any]` positional builder into the function's `*args` container
    /// (`tag-10 tuple` in compat, `list[T]` in native). Returns the spill slot holding the
    /// finished container value.
    fn pack_vararg_from_any_slice(
        &mut self,
        elem_ty: &Type,
        pos_data: &str,
        pos_len: &str,
        normal_count: usize,
        span: Span,
        out: &mut String,
    ) -> Result<(String, Type)> {
        let container_ty = self.lowered_param_type(ParamKind::VarArgs, elem_ty);
        if self.is_compat() {
            let builder = self.alloc_owned_slot(
                "bind.vbuild",
                &Type::Array(Box::new(Type::Any)),
                out,
            );
            let idx_slot = self.next_slot("bind.vs.idx");
            let _ = writeln!(self.allocas, "  {idx_slot} = alloca i64, align 8");
            let _ = writeln!(out, "  store i64 {normal_count}, ptr {idx_slot}, align 8");
            let cond = self.fresh_label("bind.vs.cond");
            let body = self.fresh_label("bind.vs.body");
            let step = self.fresh_label("bind.vs.step");
            let end = self.fresh_label("bind.vs.end");
            self.emit_br(&cond, out);
            self.start_block(&cond, out);
            let i = self.next_tmp();
            let _ = writeln!(out, "  {i} = load i64, ptr {idx_slot}, align 8");
            let more = self.next_tmp();
            let _ = writeln!(out, "  {more} = icmp slt i64 {i}, {pos_len}");
            self.emit_cond_br(&more, &body, &end, out);
            self.start_block(&body, out);
            let mark = self.stmt_temps.len();
            let ep = self.next_tmp();
            let _ = writeln!(
                out,
                "  {ep} = getelementptr inbounds %ArchxAny, ptr {pos_data}, i64 {i}"
            );
            let raw = self.next_tmp();
            let _ = writeln!(out, "  {raw} = load %ArchxAny, ptr {ep}, align 8");
            let cloned = self.emit_clone_value(&Type::Any, &raw, out);
            self.emit_list_push_raw(&builder, &Type::Any, &cloned, out)?;
            self.flush_stmt_temps_from(mark, out);
            self.emit_br(&step, out);
            self.start_block(&step, out);
            let i2 = self.next_tmp();
            let _ = writeln!(out, "  {i2} = load i64, ptr {idx_slot}, align 8");
            let next = self.next_tmp();
            let _ = writeln!(out, "  {next} = add nuw nsw i64 {i2}, 1 ; archx.proof kind=loop-bound value=%{next} site=runtime detail=compat vararg pack loop index is guarded by i < pos_len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64");
            let _ = writeln!(out, "  store i64 {next}, ptr {idx_slot}, align 8");
            self.emit_br(&cond, out);
            self.start_block(&end, out);
            let cslot = self.finish_compat_vararg_builder(&builder, out)?;
            Ok((cslot, container_ty))
        } else {
            let slot = self.alloc_owned_slot("bind.vararg", &container_ty, out);
            let idx_slot = self.next_slot("bind.vs.idx");
            let _ = writeln!(self.allocas, "  {idx_slot} = alloca i64, align 8");
            let _ = writeln!(out, "  store i64 {normal_count}, ptr {idx_slot}, align 8");
            let cond = self.fresh_label("bind.vs.cond");
            let body = self.fresh_label("bind.vs.body");
            let step = self.fresh_label("bind.vs.step");
            let end = self.fresh_label("bind.vs.end");
            self.emit_br(&cond, out);
            self.start_block(&cond, out);
            let i = self.next_tmp();
            let _ = writeln!(out, "  {i} = load i64, ptr {idx_slot}, align 8");
            let more = self.next_tmp();
            let _ = writeln!(out, "  {more} = icmp slt i64 {i}, {pos_len}");
            self.emit_cond_br(&more, &body, &end, out);
            self.start_block(&body, out);
            let mark = self.stmt_temps.len();
            let ep = self.next_tmp();
            let _ = writeln!(
                out,
                "  {ep} = getelementptr inbounds %ArchxAny, ptr {pos_data}, i64 {i}"
            );
            let raw = self.next_tmp();
            let _ = writeln!(out, "  {raw} = load %ArchxAny, ptr {ep}, align 8");
            let owned =
                self.coerce_owned_unregistered(&Type::Any, &raw, elem_ty, span, out)?;
            self.emit_list_push_raw(&slot, elem_ty, &owned, out)?;
            self.flush_stmt_temps_from(mark, out);
            self.emit_br(&step, out);
            self.start_block(&step, out);
            let i2 = self.next_tmp();
            let _ = writeln!(out, "  {i2} = load i64, ptr {idx_slot}, align 8");
            let next = self.next_tmp();
            let _ = writeln!(out, "  {next} = add nuw nsw i64 {i2}, 1 ; archx.proof kind=loop-bound value=%{next} site=runtime detail=native vararg pack loop index is guarded by i < pos_len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64");
            let _ = writeln!(out, "  store i64 {next}, ptr {idx_slot}, align 8");
            self.emit_br(&cond, out);
            self.start_block(&end, out);
            Ok((slot, container_ty))
        }
    }

    fn pack_static_vararg_exprs(
        &mut self,
        elem_ty: &Type,
        exprs: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(String, Type)> {
        let container_ty = self.lowered_param_type(ParamKind::VarArgs, elem_ty);
        if self.is_compat() {
            let builder = self.alloc_owned_slot(
                "bind.vbuild",
                &Type::Array(Box::new(Type::Any)),
                out,
            );
            for expr in exprs {
                let av = self.eval_owned_for_slot(&Type::Any, expr, out)?;
                self.emit_list_push_raw(&builder, &Type::Any, &av, out)?;
            }
            let cslot = self.finish_compat_vararg_builder(&builder, out)?;
            Ok((cslot, container_ty))
        } else {
            let slot = self.alloc_owned_slot("bind.vararg", &container_ty, out);
            for expr in exprs {
                let v = self.eval_owned_for_slot(elem_ty, expr, out)?;
                self.emit_list_push_raw(&slot, elem_ty, &v, out)?;
            }
            let _ = span;
            Ok((slot, container_ty))
        }
    }

    /// Processes one dynamic `**expr` keyword-unpack argument inside the runtime binder.
    #[allow(clippy::too_many_arguments)]
    fn emit_runtime_kw_unpack(
        &mut self,
        name: &str,
        sig: &FuncSig,
        d_expr: &Expr,
        slot_ptrs: &[String],
        flag_ptrs: &[String],
        kw_state: &mut Option<(String, Type)>,
        span: Span,
        out: &mut String,
    ) -> Result<()> {
        let fixed = sig.params.len();
        let (d_ty, d_val) = self.eval_expr(d_expr, out)?;
        let (handle, key_ty, val_ty) = match &d_ty {
            Type::Dict(k, v) => {
                if **k == Type::Str {
                    (d_val.clone(), Type::Str, (**v).clone())
                } else if **k == Type::Any {
                    (d_val.clone(), Type::Any, (**v).clone())
                } else {
                    // Statically non-string keys: Python rejects any non-empty mapping.
                    let len = self.emit_dict_len(&d_val, out);
                    let nz = self.next_tmp();
                    let _ = writeln!(out, "  {nz} = icmp sgt i64 {len}, 0");
                    let ok = self.fresh_label("bind.kw.nonstr.ok");
                    let bad = self.fresh_label("bind.kw.nonstr.bad");
                    self.emit_cond_br(&nz, &bad, &ok, out);
                    self.start_block(&bad, out);
                    self.emit_call_runtime_fail("keywords must be strings", span, out);
                    self.start_block(&ok, out);
                    return Ok(());
                }
            }
            Type::Any => {
                self.mark_runtime_type(&Type::Any);
                self.used_any_rt = true;
                let tag = self.next_tmp();
                let _ = writeln!(out, "  {tag} = extractvalue %ArchxAny {d_val}, 0");
                let okc = self.next_tmp();
                let _ = writeln!(out, "  {okc} = icmp eq i64 {tag}, 6");
                let ok = self.fresh_label("bind.kw.map.ok");
                let bad = self.fresh_label("bind.kw.map.bad");
                self.emit_cond_br(&okc, &ok, &bad, out);
                self.start_block(&bad, out);
                self.emit_call_runtime_fail(
                    "argument after ** must be a mapping",
                    span,
                    out,
                );
                self.start_block(&ok, out);
                let w1 = self.next_tmp();
                let _ = writeln!(out, "  {w1} = extractvalue %ArchxAny {d_val}, 1");
                (w1, Type::Any, Type::Any)
            }
            other => {
                return Err(Diagnostic::new(
                    format!(
                        "argument after `**` must be a mapping (dict), found `{}`",
                        other.name()
                    ),
                    d_expr.span,
                ))
            }
        };

        // Static parameter-name strings dominate the loop.
        let pnames: Vec<String> = sig
            .param_names
            .iter()
            .map(|n| self.emit_const_str_value(n, out))
            .collect();

        let len = self.emit_dict_len(&handle, out);
        let raw_h = self.next_tmp();
        let _ = writeln!(out, "  {raw_h} = and i64 {handle}, -4");
        let hdr = self.next_tmp();
        let _ = writeln!(out, "  {hdr} = inttoptr i64 {raw_h} to ptr");
        let kg = self.next_tmp();
        let _ = writeln!(
            out,
            "  {kg} = getelementptr inbounds %ArchxDictHdr, ptr {hdr}, i32 0, i32 5"
        );
        let keys_p = self.next_tmp();
        let _ = writeln!(out, "  {keys_p} = load ptr, ptr {kg}, align 8");
        let vg = self.next_tmp();
        let _ = writeln!(
            out,
            "  {vg} = getelementptr inbounds %ArchxDictHdr, ptr {hdr}, i32 0, i32 6"
        );
        let vals_p = self.next_tmp();
        let _ = writeln!(out, "  {vals_p} = load ptr, ptr {vg}, align 8");

        let idx_slot = self.next_slot("bind.kw.idx");
        let _ = writeln!(self.allocas, "  {idx_slot} = alloca i64, align 8");
        let _ = writeln!(out, "  store i64 0, ptr {idx_slot}, align 8");
        let cond = self.fresh_label("bind.kw.cond");
        let body = self.fresh_label("bind.kw.body");
        let end = self.fresh_label("bind.kw.end");
        self.emit_br(&cond, out);
        self.start_block(&cond, out);
        let i = self.next_tmp();
        let _ = writeln!(out, "  {i} = load i64, ptr {idx_slot}, align 8");
        let more = self.next_tmp();
        let _ = writeln!(out, "  {more} = icmp slt i64 {i}, {len}");
        self.emit_cond_br(&more, &body, &end, out);

        self.start_block(&body, out);
        let body_mark = self.stmt_temps.len();
        let kstore = Self::dict_key_storage_ir(&key_ty);
        let kp = self.next_tmp();
        let _ = writeln!(
            out,
            "  {kp} = getelementptr inbounds {kstore}, ptr {keys_p}, i64 {i}"
        );
        let key_raw = self.emit_load_dict_key(&key_ty, &kp, out);
        let key_str = if key_ty == Type::Str {
            key_raw
        } else {
            let ktag = self.next_tmp();
            let _ = writeln!(out, "  {ktag} = extractvalue %ArchxAny {key_raw}, 0");
            let is_str = self.next_tmp();
            let _ = writeln!(out, "  {is_str} = icmp eq i64 {ktag}, 4");
            let ok = self.fresh_label("bind.kw.kstr.ok");
            let bad = self.fresh_label("bind.kw.kstr.bad");
            self.emit_cond_br(&is_str, &ok, &bad, out);
            self.start_block(&bad, out);
            self.emit_call_runtime_fail("keywords must be strings", span, out);
            self.start_block(&ok, out);
            let kw1 = self.next_tmp();
            let _ = writeln!(out, "  {kw1} = extractvalue %ArchxAny {key_raw}, 1");
            let kw2 = self.next_tmp();
            let _ = writeln!(out, "  {kw2} = extractvalue %ArchxAny {key_raw}, 2");
            let s0 = self.next_tmp();
            let _ = writeln!(out, "  {s0} = insertvalue %ArchxStr poison, i64 {kw1}, 0");
            let s1 = self.next_tmp();
            let _ = writeln!(out, "  {s1} = insertvalue %ArchxStr {s0}, i64 {kw2}, 1");
            s1
        };
        let vmem = elem_mem_ir_type(&val_ty);
        let vp = self.next_tmp();
        let _ = writeln!(
            out,
            "  {vp} = getelementptr inbounds {vmem}, ptr {vals_p}, i64 {i}"
        );
        let val_raw = self.emit_elem_load(&val_ty, &vp, out);

        let entry_done = self.fresh_label("bind.kw.entry.done");
        for fi in 0..fixed {
            self.used_str_eq = true;
            self.used_str_type = true;
            let eq = self.next_tmp();
            let _ = writeln!(
                out,
                "  {eq} = call fastcc i1 @archx_str_eq(%ArchxStr {key_str}, %ArchxStr {})",
                pnames[fi]
            );
            let match_lbl = self.fresh_label("bind.kw.match");
            let next_lbl = self.fresh_label("bind.kw.next");
            self.emit_cond_br(&eq, &match_lbl, &next_lbl, out);
            self.start_block(&match_lbl, out);
            let flag = self.next_tmp();
            let _ = writeln!(out, "  {flag} = load i64, ptr {}", flag_ptrs[fi]);
            let dup = self.next_tmp();
            let _ = writeln!(out, "  {dup} = icmp ne i64 {flag}, 0");
            let dup_lbl = self.fresh_label("bind.kw.dup");
            let ok_lbl = self.fresh_label("bind.kw.match.ok");
            self.emit_cond_br(&dup, &dup_lbl, &ok_lbl, out);
            self.start_block(&dup_lbl, out);
            let msg = format!(
                "{name}() got multiple values for argument '{}'",
                sig.param_names[fi]
            );
            self.emit_call_runtime_fail(&msg, span, out);
            self.start_block(&ok_lbl, out);
            let mark = self.stmt_temps.len();
            let expected = sig.params[fi].clone();
            match self.coerce_owned_unregistered(&val_ty, &val_raw, &expected, span, out) {
                Ok(owned) => {
                    self.store_owned_slot(&slot_ptrs[fi], &expected, &owned, out);
                    let _ = writeln!(
                        out,
                        "  store i64 1, ptr {}, align 8",
                        flag_ptrs[fi]
                    );
                    self.flush_stmt_temps_from(mark, out);
                    self.emit_br(&entry_done, out);
                }
                Err(_) => {
                    let msg = format!(
                        "{name}() argument '{}' expects `{}`, found a value of type `{}`",
                        sig.param_names[fi],
                        expected.name(),
                        val_ty.name()
                    );
                    self.emit_call_runtime_fail(&msg, span, out);
                }
            }
            self.start_block(&next_lbl, out);
        }

        if let Some((dict_handle, kw_val_ty)) = kw_state.clone() {
            let found = self.emit_dict_lookup_str_exists(&dict_handle, &key_str, out);
            let dup_lbl = self.fresh_label("bind.kw.vdup");
            let ok_lbl = self.fresh_label("bind.kw.vok");
            self.emit_cond_br(&found, &dup_lbl, &ok_lbl, out);
            self.start_block(&dup_lbl, out);
            let msg = format!("{name}() got multiple values for a keyword argument");
            self.emit_call_runtime_fail(&msg, span, out);
            self.start_block(&ok_lbl, out);
            let mark = self.stmt_temps.len();
            match self.coerce_owned_unregistered(&val_ty, &val_raw, &kw_val_ty, span, out) {
                Ok(owned) => {
                    self.emit_dict_insert_str_owned(
                        &dict_handle,
                        &kw_val_ty,
                        &key_str,
                        &owned,
                        out,
                    );
                    self.flush_stmt_temps_from(mark, out);
                    self.emit_br(&entry_done, out);
                }
                Err(_) => {
                    let msg = format!(
                        "{name}() keyword value expects `{}`, found a value of type `{}`",
                        kw_val_ty.name(),
                        val_ty.name()
                    );
                    self.emit_call_runtime_fail(&msg, span, out);
                }
            }
        } else {
            let msg = format!("{name}() got an unexpected keyword argument");
            self.emit_call_runtime_fail(&msg, span, out);
        }

        self.start_block(&entry_done, out);
        self.flush_stmt_temps_from(body_mark, out);
        let i2 = self.next_tmp();
        let _ = writeln!(out, "  {i2} = load i64, ptr {idx_slot}, align 8");
        let next = self.next_tmp();
        let _ = writeln!(out, "  {next} = add nuw nsw i64 {i2}, 1 ; archx.proof kind=loop-bound value=%{next} site=runtime detail=keyword unpack loop index is guarded by i < dict len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64");
        let _ = writeln!(out, "  store i64 {next}, ptr {idx_slot}, align 8");
        self.emit_br(&cond, out);
        self.start_block(&end, out);
        Ok(())
    }

    // ---- runtime binder -------------------------------------------------------------------
    #[allow(clippy::too_many_arguments)]
    fn emit_runtime_bound_call(
        &mut self,
        name: &str,
        sig: &FuncSig,
        pos_args: &[Expr],
        kw_args: &[(String, Expr, Span)],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if sig.c_abi {
            return Err(Diagnostic::new(
                format!(
                    "starred/keyword-variadic call binding is not supported for `extern \"C\"` function `{name}`"
                ),
                span,
            ));
        }
        let fixed = sig.params.len();
        let normal_count = sig.positional_count();
        self.push_scope();
        let mut slot_ptrs: Vec<String> = Vec::with_capacity(fixed);
        let mut flag_ptrs: Vec<String> = Vec::with_capacity(fixed);
        let mut guaranteed = vec![false; fixed];
        for (i, ty) in sig.params.iter().cloned().enumerate() {
            let slot = self.alloc_owned_slot(&format!("bind.slot{i}"), &ty, out);
            let flag = self.next_slot(&format!("bind.flag{i}"));
            let _ = writeln!(self.allocas, "  {flag} = alloca i64, align 8");
            let _ = writeln!(out, "  store i64 0, ptr {flag}, align 8");
            slot_ptrs.push(slot);
            flag_ptrs.push(flag);
        }

        // `**kwargs` container is allocated up front so `**d` stages can append to it in source
        // order. `eval_dict_lit` gives us a normal temp; claim it into a scope-owned slot.
        let mut kw_state: Option<(String, Type)> = None;
        if let Some(vt) = &sig.kwarg_val {
            let container_ty = self.lowered_param_type(ParamKind::KwArgs, vt);
            let val_ty = if self.is_compat() {
                Type::Any
            } else {
                vt.clone()
            };
            let (_, d) = self.eval_dict_lit(&[], Some(&container_ty), span, out)?;
            let _ = self.claim_stmt_temp(&d);
            let kslot = self.alloc_owned_slot("bind.kw", &container_ty, out);
            self.store_owned_slot(&kslot, &container_ty, &d, out);
            kw_state = Some((d, val_ty));
        }

        let mut vararg_slot: Option<(String, Type)> = None;
        let dynamic_pos = pos_args
            .iter()
            .any(|a| matches!(a.kind, ExprKind::Starred(_)));
        if dynamic_pos {
            let pos_slot =
                self.alloc_owned_slot("bind.pos", &Type::Array(Box::new(Type::Any)), out);
            for arg in pos_args {
                match &arg.kind {
                    ExprKind::Starred(inner) => {
                        self.emit_star_iter_into_any_list(inner, &pos_slot, out)?;
                    }
                    _ => {
                        let av = self.eval_owned_for_slot(&Type::Any, arg, out)?;
                        self.emit_list_push_raw(&pos_slot, &Type::Any, &av, out)?;
                    }
                }
            }
            let pos_vec = self.next_tmp();
            let _ = writeln!(out, "  {pos_vec} = load %ArchxVec, ptr {pos_slot}, align 8");
            let pos_len = self.next_tmp();
            let _ = writeln!(out, "  {pos_len} = extractvalue %ArchxVec {pos_vec}, 0");
            let pos_data = self.next_tmp();
            let _ = writeln!(out, "  {pos_data} = extractvalue %ArchxVec {pos_vec}, 2");

            for j in 0..normal_count {
                let ty = sig.params[j].clone();
                let more = self.next_tmp();
                let _ = writeln!(out, "  {more} = icmp sgt i64 {pos_len}, {j}");
                let prov = self.fresh_label("bind.pprov");
                let skip = self.fresh_label("bind.pskip");
                let join = self.fresh_label("bind.pjoin");
                self.emit_cond_br(&more, &prov, &skip, out);
                self.start_block(&prov, out);
                let mark = self.stmt_temps.len();
                let ep = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {ep} = getelementptr inbounds %ArchxAny, ptr {pos_data}, i64 {j}"
                );
                let raw = self.next_tmp();
                let _ = writeln!(out, "  {raw} = load %ArchxAny, ptr {ep}, align 8");
                match self.coerce_owned_unregistered(&Type::Any, &raw, &ty, span, out) {
                    Ok(owned) => {
                        self.store_owned_slot(&slot_ptrs[j], &ty, &owned, out);
                        let _ = writeln!(
                            out,
                            "  store i64 1, ptr {}, align 8",
                            flag_ptrs[j]
                        );
                        self.flush_stmt_temps_from(mark, out);
                        self.emit_br(&join, out);
                    }
                    Err(_) => {
                        let msg = format!(
                            "{name}() argument '{}' expects `{}`, found an incompatible dynamic value",
                            sig.param_names[j],
                            ty.name()
                        );
                        self.emit_call_runtime_fail(&msg, span, out);
                    }
                }
                self.start_block(&skip, out);
                self.emit_br(&join, out);
                self.start_block(&join, out);
            }

            if let Some(elem_ty) = &sig.vararg_elem {
                let (vslot, vty) = self.pack_vararg_from_any_slice(
                    elem_ty,
                    &pos_data,
                    &pos_len,
                    normal_count,
                    span,
                    out,
                )?;
                vararg_slot = Some((vslot, vty));
            } else {
                let too_many = self.next_tmp();
                let _ = writeln!(out, "  {too_many} = icmp sgt i64 {pos_len}, {normal_count}");
                let bad = self.fresh_label("bind.pmany.bad");
                let ok = self.fresh_label("bind.pmany.ok");
                self.emit_cond_br(&too_many, &bad, &ok, out);
                self.start_block(&bad, out);
                let msg = format!(
                    "{name}() takes {normal_count} positional argument{}",
                    if normal_count == 1 { "" } else { "s" }
                );
                self.emit_call_runtime_fail(&msg, span, out);
                self.start_block(&ok, out);
            }
        } else {
            let mut extra_pos: Vec<Expr> = Vec::new();
            for (i, arg) in pos_args.iter().enumerate() {
                if i < normal_count {
                    let ty = sig.params[i].clone();
                    let owned = self.eval_owned_for_slot(&ty, arg, out)?;
                    self.store_owned_slot(&slot_ptrs[i], &ty, &owned, out);
                    let _ = writeln!(
                        out,
                        "  store i64 1, ptr {}, align 8",
                        flag_ptrs[i]
                    );
                    guaranteed[i] = true;
                } else if sig.vararg_elem.is_some() {
                    extra_pos.push(arg.clone());
                } else {
                    let max = normal_count;
                    return Err(Diagnostic::new(
                        format!(
                            "function `{name}` expects {max} argument{}, but {} {} supplied",
                            if max == 1 { "" } else { "s" },
                            pos_args.len(),
                            if pos_args.len() == 1 { "was" } else { "were" }
                        ),
                        span,
                    ));
                }
            }
            if let Some(elem_ty) = &sig.vararg_elem {
                let (vslot, vty) =
                    self.pack_static_vararg_exprs(elem_ty, &extra_pos, span, out)?;
                vararg_slot = Some((vslot, vty));
            }
        }

        // Keywords and `**` dictionaries.
        for (kw, val, kw_span) in kw_args {
            if kw == KW_UNPACK {
                self.emit_runtime_kw_unpack(
                    name,
                    sig,
                    val,
                    &slot_ptrs,
                    &flag_ptrs,
                    &mut kw_state,
                    span,
                    out,
                )?;
                continue;
            }
            if let Some(idx) = sig.param_names.iter().position(|p| p == kw) {
                let ty = sig.params[idx].clone();
                let owned = self.eval_owned_for_slot(&ty, val, out)?;
                let registered = self.type_needs_drop(&ty);
                if registered {
                    self.stmt_temps.push(TempDrop {
                        val: owned.clone(),
                        ty: ty.clone(),
                    });
                }
                let flag = self.next_tmp();
                let _ = writeln!(out, "  {flag} = load i64, ptr {}", flag_ptrs[idx]);
                let dup = self.next_tmp();
                let _ = writeln!(out, "  {dup} = icmp ne i64 {flag}, 0");
                let bad = self.fresh_label("bind.kwd.dup");
                let ok = self.fresh_label("bind.kwd.ok");
                self.emit_cond_br(&dup, &bad, &ok, out);
                self.start_block(&bad, out);
                let msg = format!(
                    "{name}() got multiple values for argument '{kw}'"
                );
                self.emit_call_runtime_fail(&msg, span, out);
                self.start_block(&ok, out);
                if registered {
                    let _ = self.claim_stmt_temp(&owned);
                }
                self.store_owned_slot(&slot_ptrs[idx], &ty, &owned, out);
                let _ = writeln!(
                    out,
                    "  store i64 1, ptr {}, align 8",
                    flag_ptrs[idx]
                );
            } else if let Some((dict_handle, val_ty)) = kw_state.clone() {
                let key_str = self.emit_const_str_value(kw, out);
                let found = self.emit_dict_lookup_str_exists(&dict_handle, &key_str, out);
                let bad = self.fresh_label("bind.kwx.dup");
                let ok = self.fresh_label("bind.kwx.ok");
                self.emit_cond_br(&found, &bad, &ok, out);
                self.start_block(&bad, out);
                let msg = format!(
                    "{name}() got multiple values for keyword argument '{kw}'"
                );
                self.emit_call_runtime_fail(&msg, *kw_span, out);
                self.start_block(&ok, out);
                let mark = self.stmt_temps.len();
                let owned = self.eval_owned_for_slot(&val_ty, val, out)?;
                self.emit_dict_insert_str_owned(
                    &dict_handle,
                    &val_ty,
                    &key_str,
                    &owned,
                    out,
                );
                self.flush_stmt_temps_from(mark, out);
            } else {
                return Err(Diagnostic::new(
                    format!("function `{name}` has no parameter named `{kw}`"),
                    *kw_span,
                ));
            }
        }

        // Fill missing fixed parameters from defaults, or fail at runtime.
        for i in 0..fixed {
            if guaranteed[i] {
                continue;
            }
            let flag = self.next_tmp();
            let _ = writeln!(out, "  {flag} = load i64, ptr {}", flag_ptrs[i]);
            let is_set = self.next_tmp();
            let _ = writeln!(out, "  {is_set} = icmp ne i64 {flag}, 0");
            let set_lbl = self.fresh_label("bind.miss.set");
            let miss_lbl = self.fresh_label("bind.miss.miss");
            let done = self.fresh_label("bind.miss.done");
            self.emit_cond_br(&is_set, &set_lbl, &miss_lbl, out);
            self.start_block(&set_lbl, out);
            self.emit_br(&done, out);
            self.start_block(&miss_lbl, out);
            if let Some(default) = &sig.defaults[i] {
                let mark = self.stmt_temps.len();
                let ty = sig.params[i].clone();
                let owned = self.eval_owned_for_slot(&ty, default, out)?;
                self.store_owned_slot(&slot_ptrs[i], &ty, &owned, out);
                let _ = writeln!(
                    out,
                    "  store i64 1, ptr {}, align 8",
                    flag_ptrs[i]
                );
                self.flush_stmt_temps_from(mark, out);
                self.emit_br(&done, out);
            } else {
                let msg = format!(
                    "{name}() missing required argument: '{}'",
                    sig.param_names[i]
                );
                self.emit_call_runtime_fail(&msg, span, out);
            }
            self.start_block(&done, out);
        }

        let mut arg_vals: Vec<(Type, String)> = Vec::with_capacity(fixed + 2);
        for i in 0..fixed {
            let ty = sig.params[i].clone();
            let v = self.next_tmp();
            let _ = writeln!(
                out,
                "  {v} = load {}, ptr {}, align {}",
                ir_type(&ty),
                slot_ptrs[i],
                ir_align(&ty)
            );
            arg_vals.push((ty, v));
        }
        if let Some((vslot, vty)) = &vararg_slot {
            let v = self.next_tmp();
            let _ = writeln!(
                out,
                "  {v} = load {}, ptr {vslot}, align {}",
                ir_type(vty),
                ir_align(vty)
            );
            arg_vals.push((vty.clone(), v));
        }
        if let Some((dict_handle, _)) = &kw_state {
            let container_ty = self.lowered_param_type(
                ParamKind::KwArgs,
                sig.kwarg_val.as_ref().expect("kwarg state implies kwarg"),
            );
            arg_vals.push((container_ty, dict_handle.clone()));
        }
        let result = self.emit_physical_user_call(name, sig, &arg_vals, span, out);
        if result.is_ok() {
            self.pop_scope_with_drops(out);
        } else {
            self.scopes.pop();
        }
        result
    }
}
