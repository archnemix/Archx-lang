//! Function calls, keyword-argument calls (`print(sep=..., end=...)`, `Point(x=1, y=2)`),
//! Python type conversions (`int`, `float`, `str`, `bool`), soft math/sequence builtins
//! (`abs`, `min`, `max`, `sum`, `sqrt`, `ord`, `chr`), and core `len`/`push`/`pop`.

use std::collections::HashSet;
use std::fmt::Write as _;

use crate::ast::*;
use crate::diag::{Diagnostic, Result, Span};

use super::varargs::*;
use super::*;

impl Codegen {
    pub(super) fn gen_call(
        &mut self,
        name: &str,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        // AX-054: flatten literal `*[...]`/`*(...)` arguments once; a remaining `Starred` is a
        // dynamic unpack handled by the call binder for user functions.
        let (expanded_args, _) = expand_call_literals(args, &[]);
        let args: &[Expr] = &expanded_args;
        // AX-051: parser-lowered `yield` / `yield from` pseudo-calls.
        if name == crate::ast::YIELD_CALL {
            return self.gen_yield_expr(args, span, out);
        }
        if name == crate::ast::YIELD_FROM_CALL {
            return self.gen_yield_from_expr(args, span, out);
        }
        // AX-049: a local variable holding a `Fn[...]` or dynamic `any` function value shadows
        // the builtin/function name for calls (`f = sq; f(4)`).
        if let Some(entry) = self.lookup_var(name).cloned() {
            if matches!(entry.ty, Type::Fn { .. } | Type::Any) {
                let origin = crate::ast::NodeOrigin::new(self.dialect, span);
                let callee = Expr {
                    kind: ExprKind::Var(name.to_string()),
                    origin,
                };
                let (cty, cval) = self.eval_expr(&callee, out)?;
                return self.emit_fn_call_value(
                    &cty,
                    &cval,
                    args,
                    span,
                    &format!("`{name}`"),
                    out,
                );
            }
            return Err(Diagnostic::new(
                format!(
                    "`{name}` is not callable: a value of type `{}` is not a function",
                    entry.ty.name()
                ),
                span,
            ));
        }
        // v0.9.0 — zero-allocation generator folds (`sum`/`any`/`all`/`len`/`min`/`max` over a
        // `GenExpr`) and inline `zip(...)` materialization, before any normal dispatch.
        if !self.sigs.contains_key(name) {
            if let Some(v) = self.try_gen_reduction(name, args, span, out)? {
                return Ok(v);
            }
            if name == "zip" {
                // AX-025/AX-066 audit fix: native keeps `for a, b in zip(...)` fused; materializing
                // zip in value position is compat-only like `range`/`enumerate`.
                if !self.dialect.first_class_iterables() {
                    return Err(Diagnostic::new(
                        "`zip(...)` as a value is a compat-dialect feature; native keeps `for a, b in zip(...)` fused - materialize with a comprehension such as `[(a[i], b[i]) for i in range(len(a))]`",
                        span,
                    ));
                }
                return self.eval_zip_value(args, None, span, out);
            }
            // AX-025: compat materializes `range`/`enumerate` values; native rejects them here
            // with a targeted diagnostic (the fused loop forms never reach this dispatch).
            if name == "range" {
                return self.eval_range_value(args, span, out);
            }
            if name == "enumerate" {
                return self.eval_enumerate_value(args, span, out);
            }
            if name == "sorted" {
                return self.gen_sorted(args, &[], span, out);
            }
        }
        // AX-054: `print(*xs)` with a dynamic iterable uses the runtime unpacking path.
        if name == "print" && args.iter().any(|a| matches!(a.kind, ExprKind::Starred(_))) {
            return self.emit_print_with_unpack(args, None, None, None, span, out);
        }
        match name {
            "print" => return self.gen_builtin_print(args, None, None, None, span, out),
            "input" => return self.gen_builtin_input(args, span, out),
            "len" => return self.gen_builtin_len(args, span, out),
            "push" => return self.gen_builtin_push(args, span, out),
            "pop" => return self.gen_builtin_pop(args, span, out),
            "int" => return self.gen_conv_int(args, span, out),
            "float" => return self.gen_conv_float(args, span, out),
            "str" | "string" => return self.gen_conv_str(args, span, out),
            "bool" => return self.gen_conv_bool(args, span, out),
            _ => {}
        }

        if self.is_compat() {
            if let Some(kind) = crate::exceptions::kind_from_name(name) {
                return self.gen_exc_construct(kind, args, span, out);
            }
        }

        if self.structs.contains_key(name) {
            if self.hierarchy.is_trait(name) {
                return Err(Diagnostic::new(
                    format!("trait `{name}` cannot be instantiated directly"),
                    span,
                ));
            }
            if self.hierarchy.is_boxed(name) {
                return self.gen_boxed_construct(name, args, &[], span, out);
            }
        }
        if let Some(fields) = self.structs.get(name).cloned() {
            if let Some(init_sig) = self
                .methods
                .get(&(name.to_string(), "__init__".to_string()))
                .cloned()
            {
                if args.len() != init_sig.params.len() {
                    return Err(Diagnostic::new(
                        format!(
                            "`{name}.__init__` expects {} argument(s), found {}",
                            init_sig.params.len(),
                            args.len()
                        ),
                        span,
                    ));
                }
                let mut arg_vals = Vec::with_capacity(args.len());
                for (i, arg) in args.iter().enumerate() {
                    let pty = &init_sig.params[i];
                    if *pty == Type::Any {
                        arg_vals.push((Type::Any, self.eval_expr_as_any(arg, out)?));
                    } else {
                        let (aty, raw_v) = self.eval_expr_typed(arg, Some(pty), out)?;
                        let fv = if aty == *pty {
                            raw_v
                        } else if aty == Type::Any {
                            self.emit_unbox_any(pty, &raw_v, arg.span, out)?
                        } else {
                            return Err(Diagnostic::new(
                                format!(
                                    "argument {} of `{name}` expects `{}`, found `{}`",
                                    i + 1,
                                    pty.name(),
                                    aty.name()
                                ),
                                arg.span,
                            ));
                        };
                        arg_vals.push((pty.clone(), fv));
                    }
                }
                let s_ir = format!("%ArchxStruct_{name}");
                let cslot = self.next_slot(&format!("init.{name}"));
                let _ = writeln!(self.allocas, "  {cslot} = alloca {s_ir}, align 8");
                let _ = writeln!(out, "  store {s_ir} zeroinitializer, ptr {cslot}, align 8");
                let mut call = format!("  call fastcc void {}(ptr {cslot}", init_sig.ir_name);
                for (pty, val) in &arg_vals {
                    let _ = write!(call, ", {} {}", ir_type(pty), val);
                }
                call.push_str(")\n");
                out.push_str(&call);
                self.emit_exc_check(span.line, out);
                let loaded = self.next_tmp();
                let _ = writeln!(out, "  {loaded} = load {s_ir}, ptr {cslot}, align 8");
                let sty = Type::Struct(name.to_string());
                if self.type_needs_drop(&sty) {
                    self.stmt_temps.push(TempDrop {
                        val: loaded.clone(),
                        ty: sty.clone(),
                    });
                }
                return Ok((sty, loaded));
            }

            if args.len() != fields.len() {
                return Err(Diagnostic::new(
                    format!(
                        "struct `{name}` expects {} field{}, but {} {} supplied",
                        fields.len(),
                        if fields.len() == 1 { "" } else { "s" },
                        args.len(),
                        if args.len() == 1 { "was" } else { "were" }
                    ),
                    span,
                ));
            }
            let mut agg = "poison".to_string();
            for (i, arg) in args.iter().enumerate() {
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
                let next_agg = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {next_agg} = insertvalue %ArchxStruct_{name} {agg}, {} {fval}, {i}",
                    ir_type(fty)
                );
                agg = next_agg;
            }
            let sty = Type::Struct(name.to_string());
            if self.type_needs_drop(&sty) {
                self.stmt_temps.push(TempDrop {
                    val: agg.clone(),
                    ty: sty.clone(),
                });
            }
            return Ok((sty, agg));
        }

        if name == "main" {
            return Err(Diagnostic::new("`main` cannot be called directly", span));
        }

        if let Some(sig) = self.sigs.get(name).cloned() {
            if args.iter().any(|a| matches!(a.kind, ExprKind::Starred(_)))
                || sig.is_variadic()
                || sig.param_kinds.contains(&ParamKind::KwOnly)
            {
                return self.emit_user_call_bound(name, &sig, args, &[], span, out);
            }
            return self.emit_user_fn_call(name, &sig, args, span, out);
        }

        // Python soft builtins (shadowable by user `def`):
        match name {
            "abs" => return self.gen_builtin_abs(args, span, out),
            "divmod" => return self.gen_builtin_divmod(args, span, out),
            "round" => return self.gen_builtin_round(args, span, out),
            "hex" => return self.gen_builtin_base_str(args, 16, span, out),
            "oct" => return self.gen_builtin_base_str(args, 8, span, out),
            "bin" => return self.gen_builtin_base_str(args, 2, span, out),
            "min" => return self.gen_builtin_minmax(args, true, span, out),
            "max" => return self.gen_builtin_minmax(args, false, span, out),
            "sum" => return self.gen_builtin_sum(args, span, out),
            "any" => return self.gen_builtin_any_all(args, true, span, out),
            "all" => return self.gen_builtin_any_all(args, false, span, out),
            "reversed" => return self.gen_builtin_reversed(args, span, out),
            "next" => return self.gen_builtin_next(args, span, out),
            "send" => return self.gen_builtin_send(args, span, out),
            "sqrt" => return self.gen_builtin_sqrt(args, span, out),
            "ord" => return self.gen_builtin_ord(args, span, out),
            "chr" => return self.gen_builtin_chr(args, span, out),
            "type" => return self.gen_builtin_type(args, span, out),
            "isinstance" => return self.gen_builtin_isinstance(args, span, out),
            "dict" => return self.gen_builtin_dict_ctor(args, span, out),
            "set" => return self.gen_builtin_set_ctor(args, span, out),
            "list" => return self.gen_builtin_list_ctor(args, span, out),
            "wrapping_add" | "wrapping_sub" | "wrapping_mul" => {
                return self.gen_builtin_wrapping(name, args, span, out)
            }
            "map" | "filter" => return self.eval_map_filter(name, args, span, out),
            _ => {}
        }

        Err(Diagnostic::new(format!("undefined function `{name}`"), span))
    }

    pub(super) fn gen_call_kw(
        &mut self,
        name: &str,
        pos_args: &[Expr],
        kw_args: &[(String, Expr, Span)],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        // AX-054: expand literal `*[...]` / `**{...}` call unpacking before any target dispatch.
        let (expanded_pos, expanded_kw) = expand_call_literals(pos_args, kw_args);
        let pos_args: &[Expr] = &expanded_pos;
        let kw_args: &[(String, Expr, Span)] = &expanded_kw;
        if name == "print" {
            let mut sep_expr: Option<&Expr> = None;
            let mut end_expr: Option<&Expr> = None;
            let mut file_expr: Option<&Expr> = None;
            for (kw, val, kw_span) in kw_args {
                match kw.as_str() {
                    "sep" => {
                        if sep_expr.is_some() {
                            return Err(Diagnostic::new(
                                "duplicate keyword argument `sep` in `print()`",
                                *kw_span,
                            ));
                        }
                        sep_expr = Some(val);
                    }
                    "end" => {
                        if end_expr.is_some() {
                            return Err(Diagnostic::new(
                                "duplicate keyword argument `end` in `print()`",
                                *kw_span,
                            ));
                        }
                        end_expr = Some(val);
                    }
                    "file" => {
                        if file_expr.is_some() {
                            return Err(Diagnostic::new(
                                "duplicate keyword argument `file` in `print()`",
                                *kw_span,
                            ));
                        }
                        file_expr = Some(val);
                    }
                    other => {
                        return Err(Diagnostic::new(
                            format!("`print()` got an unexpected keyword argument `{other}`"),
                            *kw_span,
                        ));
                    }
                }
            }
            if pos_args.iter().any(|a| matches!(a.kind, ExprKind::Starred(_))) {
                return self.emit_print_with_unpack(
                    pos_args,
                    sep_expr,
                    end_expr,
                    file_expr,
                    span,
                    out,
                );
            }
            return self.gen_builtin_print(pos_args, sep_expr, end_expr, file_expr, span, out);
        }

        if self.structs.contains_key(name) {
            if self.hierarchy.is_trait(name) {
                return Err(Diagnostic::new(
                    format!("trait `{name}` cannot be instantiated directly"),
                    span,
                ));
            }
            if self.hierarchy.is_boxed(name) {
                return self.gen_boxed_construct(name, pos_args, kw_args, span, out);
            }
        }
        if let Some(fields) = self.structs.get(name).cloned() {
            let total_supplied = pos_args.len() + kw_args.len();
            if total_supplied != fields.len() {
                return Err(Diagnostic::new(
                    format!(
                        "class/struct `{name}` expects {} field{}, but {} {} supplied",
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
            for (kw, val_expr, kw_span) in kw_args {
                if !seen_kw.insert(kw.as_str()) {
                    return Err(Diagnostic::new(
                        format!("duplicate keyword argument `{kw}` for `{name}`"),
                        *kw_span,
                    ));
                }
                let Some(fidx) = fields.iter().position(|f| f.name == *kw) else {
                    return Err(Diagnostic::new(
                        format!("`{name}` has no field `{kw}`"),
                        *kw_span,
                    ));
                };
                if evaluated[fidx].is_some() {
                    return Err(Diagnostic::new(
                        format!("`{name}` got multiple values for field `{kw}`"),
                        *kw_span,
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

            let mut agg = "poison".to_string();
            for (i, f) in fields.iter().enumerate() {
                let fval = evaluated[i].as_ref().unwrap();
                let next_agg = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {next_agg} = insertvalue %ArchxStruct_{name} {agg}, {} {fval}, {i}",
                    ir_type(&f.ty)
                );
                agg = next_agg;
            }
            let sty = Type::Struct(name.to_string());
            if self.type_needs_drop(&sty) {
                self.stmt_temps.push(TempDrop {
                    val: agg.clone(),
                    ty: sty.clone(),
                });
            }
            return Ok((sty, agg));
        }

        // v0.9.0 — inline monomorphized `sorted(list, key=..., reverse=...)`.
        if !self.sigs.contains_key(name) && name == "sorted" {
            return self.gen_sorted(pos_args, kw_args, span, out);
        }

        // User functions: match keywords to declared parameter names, then fill any remaining
        // slots from `def f(a: int, b: int = 3)` defaults (Python's call semantics).
        if let Some(sig) = self.sigs.get(name).cloned() {
            if call_needs_binder(&sig, pos_args, kw_args) {
                return self.emit_user_call_bound(name, &sig, pos_args, kw_args, span, out);
            }
            if kw_args.is_empty() {
                return self.emit_user_fn_call(name, &sig, pos_args, span, out);
            }
            let mut slots: Vec<Option<Expr>> = vec![None; sig.params.len()];
            if pos_args.len() > sig.params.len() {
                return Err(Diagnostic::new(
                    format!(
                        "function `{name}` expects {} argument(s), but {} were supplied",
                        sig.params.len(),
                        pos_args.len()
                    ),
                    span,
                ));
            }
            for (i, arg) in pos_args.iter().enumerate() {
                slots[i] = Some(arg.clone());
            }
            for (kw, val, kw_span) in kw_args {
                let Some(idx) = sig.param_names.iter().position(|p| p == kw) else {
                    return Err(Diagnostic::new(
                        format!("function `{name}` has no parameter named `{kw}`"),
                        *kw_span,
                    ));
                };
                if slots[idx].is_some() {
                    return Err(Diagnostic::new(
                        format!("function `{name}` got multiple values for parameter `{kw}`"),
                        *kw_span,
                    ));
                }
                slots[idx] = Some(val.clone());
            }
            let mut ordered = Vec::with_capacity(sig.params.len());
            for (i, slot) in slots.into_iter().enumerate() {
                match slot.or_else(|| sig.defaults[i].clone()) {
                    Some(e) => ordered.push(e),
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
            return self.emit_user_fn_call(name, &sig, &ordered, span, out);
        }

        Err(Diagnostic::new(
            format!("keyword arguments are supported on `print()` and class/struct constructors, not `{name}()`"),
            span,
        ))
    }

    fn emit_user_fn_call(
        &mut self,
        name: &str,
        sig: &FuncSig,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        // Fill omitted trailing arguments from their declared defaults (`def f(a, b=3)`).
        let mut padded: Vec<Expr> = args.to_vec();
        if padded.len() < sig.params.len() {
            for d in &sig.defaults[padded.len()..] {
                match d {
                    Some(d) => padded.push(d.clone()),
                    None => {
                        return Err(Diagnostic::new(
                            format!(
                                "function `{name}` expects {} argument{}, but {} {} supplied",
                                sig.params.len(),
                                if sig.params.len() == 1 { "" } else { "s" },
                                args.len(),
                                if args.len() == 1 { "was" } else { "were" }
                            ),
                            span,
                        ))
                    }
                }
            }
        }
        let args: &[Expr] = &padded;
        if args.len() != sig.params.len() {
            return Err(Diagnostic::new(
                format!(
                    "function `{name}` expects {} argument{}, but {} {} supplied",
                    sig.params.len(),
                    if sig.params.len() == 1 { "" } else { "s" },
                    args.len(),
                    if args.len() == 1 { "was" } else { "were" }
                ),
                span,
            ));
        }

        // AX-044: `extern "C"` declarations cross the C ABI boundary, not the Archx `fastcc` one.
        if sig.c_abi {
            return self.emit_c_abi_call(name, sig, args, span, out);
        }

        let mut arg_vals = Vec::new();
        for (i, arg) in args.iter().enumerate() {
            if sig.params[i] == Type::Any {
                let aval = self.eval_expr_as_any(arg, out)?;
                arg_vals.push((Type::Any, aval));
                continue;
            }
            let (ty, val) = self.eval_expr_typed(arg, Some(&sig.params[i]), out)?;
            let final_val = if ty == sig.params[i] {
                val
            } else if ty == Type::Any {
                self.emit_unbox_any(&sig.params[i], &val, arg.span, out)?
            } else if sig.params[i] == Type::Int && ty == Type::BigInt {
                // AX-027 narrowing boundary at the call edge.
                self.emit_bigint_narrow(&val, out)
            } else if sig.params[i] == Type::BigInt && ty == Type::Int {
                self.used_bigint = true;
                self.emit_bigint_pack_i64(&val, out)
            } else {
                return Err(Diagnostic::new(
                    format!(
                        "argument {} of `{name}` expects `{}`, found `{}`",
                        i + 1,
                        sig.params[i].name(),
                        ty.name()
                    ),
                    arg.span,
                ));
            };
            arg_vals.push((sig.params[i].clone(), final_val));
        }

        // AX-033: an imported function calls the *defining* module's symbol (declared at the
        // top of this module's IR); a local one mangles with our own module.
        let symbol = self
            .extern_symbols
            .get(name)
            .cloned()
            .unwrap_or_else(|| mangle(&self.module, name));
        if sig.is_generator {
            self.note_generator_runtime();
            let raw = self.next_tmp();
            let mut call = format!("  {raw} = call fastcc ptr {symbol}(");
            for (i, (ty, val)) in arg_vals.iter().enumerate() {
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
            for (i, (ty, val)) in arg_vals.iter().enumerate() {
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
        for (i, (ty, val)) in arg_vals.iter().enumerate() {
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

    // ---------------- Python Type Conversions & Soft Builtins ----------------

    pub(super) fn gen_builtin_len(
        &mut self,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if args.len() != 1 {
            return Err(Diagnostic::new("`len` takes exactly one argument", span));
        }

        if let ExprKind::Str(lit) = &args[0].kind {
            // AX-028: compat `len` counts code points (UTF-8 bytes stay the storage).
            let n = if self.dialect.str_code_points() {
                lit.chars().count()
            } else {
                lit.len()
            };
            return Ok((Type::Int, (n as i64).to_string()));
        }

        if let ExprKind::Var(name) = &args[0].kind {
            if let Some(&KnownLen::Const(c)) = self.lookup_known_len(name) {
                if let Some(entry) = self.lookup_var(name) {
                    if entry.ty.is_array() {
                        return Ok((Type::Int, c.to_string()));
                    }
                }
            }
            if let Some(entry) = self.lookup_var(name).cloned() {
                if let VarStorage::Soa { len_val, .. } = entry.storage {
                    return Ok((Type::Int, len_val));
                }
            }
        }

        let (ty, val) = self.eval_expr(&args[0], out)?;
        match ty {
            Type::Array(_) => {
                let reg = self.next_tmp();
                let _ = writeln!(out, "  {reg} = extractvalue %ArchxVec {val}, 0");
                Ok((Type::Int, reg))
            }
            Type::Str => {
                if self.dialect.str_code_points() {
                    self.used_str_cp = true;
                    let reg = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {reg} = call fastcc i64 @archx_str_cp_len(%ArchxStr {val})"
                    );
                    return Ok((Type::Int, reg));
                }
                let w0 = self.next_tmp();
                let _ = writeln!(out, "  {w0} = extractvalue %ArchxStr {val}, 0");
                let reg = self.next_tmp();
                let _ = writeln!(out, "  {reg} = and i64 {w0}, 4294967295");
                Ok((Type::Int, reg))
            }
            Type::Dict(_, _) | Type::Set(_) => {
                let reg = self.emit_dict_len(&val, out);
                Ok((Type::Int, reg))
            }
            Type::Tuple(items) => Ok((Type::Int, (items.len() as i64).to_string())),
            Type::Any => {
                self.mark_runtime_type(&Type::Any);
                self.used_any_rt = true;
                self.emit_any_loc(span, out);
                let reg = self.next_tmp();
                let _ = writeln!(out, "  {reg} = call fastcc i64 @archx_any_len(%ArchxAny {val})");
                self.emit_exc_check(span.line, out);
                Ok((Type::Int, reg))
            }
            other => Err(Diagnostic::new(
                format!(
                    "`len` expects a `list`, `tuple`, `dict`, `set`, or `str`, found `{}`",
                    other.name()
                ),
                args[0].span,
            )),
        }
    }

    pub(super) fn gen_builtin_push(
        &mut self,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if args.len() != 2 {
            return Err(Diagnostic::new(
                "`push` takes exactly 2 arguments: `push(array, value)`",
                span,
            ));
        }
        self.emit_list_push_var(&args[0], &args[1], "push", span, out)
    }

    pub(super) fn emit_list_push_var(
        &mut self,
        target_expr: &Expr,
        val_expr: &Expr,
        op_name: &str,
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        let ExprKind::Var(arr_name) = &target_expr.kind else {
            return Err(Diagnostic::new(
                format!("target of `{op_name}` must be a list variable"),
                target_expr.span,
            ));
        };

        let entry = self.lookup_var(arr_name).cloned().ok_or_else(|| {
            Diagnostic::new(format!("undefined variable `{arr_name}`"), target_expr.span)
        })?;
        if entry.is_param {
            return Err(Diagnostic::new(
                format!(
                    "cannot `{op_name}` onto borrowed parameter `{arr_name}`; assign to a local list first"
                ),
                target_expr.span,
            ));
        }
        let Type::Array(elem_ty) = entry.ty.clone() else {
            return Err(Diagnostic::new(
                format!("`{op_name}` expects a `list`, found `{}`", entry.ty.name()),
                target_expr.span,
            ));
        };
        self.check_region_escape_target(arr_name, &elem_ty, span)?;

        let VarStorage::Slot(slot_ptr) = entry.storage else {
            return Err(Diagnostic::new(
                format!("internal error: pushed list `{arr_name}` lacked a slot"),
                span,
            ));
        };

        let val = self.eval_owned_for_slot(&elem_ty, val_expr, out)?;
        self.emit_list_push_raw(&slot_ptr, &elem_ty, &val, out)?;
        Ok((Type::Void, String::new()))
    }

    /// Append an already-evaluated, already-owned value to `arr_name`'s buffer.
    /// Shared by `append`/`push`, `extend`, and `insert`.
    pub(super) fn emit_list_push_raw(
        &mut self,
        slot_ptr: &str,
        elem_ty: &Type,
        val: &str,
        out: &mut String,
    ) -> Result<()> {
        let val = val.to_string();
        let vec = self.next_tmp();
        let _ = writeln!(out, "  {vec} = load %ArchxVec, ptr {slot_ptr}, align 8");
        let len = self.next_tmp();
        let _ = writeln!(out, "  {len} = extractvalue %ArchxVec {vec}, 0");
        let cap = self.next_tmp();
        let _ = writeln!(out, "  {cap} = extractvalue %ArchxVec {vec}, 1");
        let data = self.next_tmp();
        let _ = writeln!(out, "  {data} = extractvalue %ArchxVec {vec}, 2");

        let is_reg = self.next_tmp();
        let _ = writeln!(out, "  {is_reg} = icmp slt i64 {cap}, 0");
        let neg_cap = self.next_tmp();
        self.emit_proven_arith(
            out, &neg_cap, "sub", "nsw", "0", &cap,
            Proof::range(-MAX_ARRAY_LEN, MAX_ARRAY_LEN),
            "ArchxVec capacity is in [-MAX_ARRAY_LEN, MAX_ARRAY_LEN] (heap capacity or negative region marker); negation fits i64",
        );
        let eff_cap = self.next_tmp();
        let _ = writeln!(
            out,
            "  {eff_cap} = select i1 {is_reg}, i64 {neg_cap}, i64 {cap}"
        );

        let full = self.next_tmp();
        let _ = writeln!(out, "  {full} = icmp sge i64 {len}, {eff_cap}");
        let grow_lbl = self.fresh_label("push.grow");
        let store_lbl = self.fresh_label("push.store");
        self.emit_cond_br(&full, &grow_lbl, &store_lbl, out);

        self.start_block(&grow_lbl, out);
        let lim = self.next_tmp();
        let _ = writeln!(out, "  {lim} = icmp sge i64 {len}, {MAX_ARRAY_LEN}");
        self.used_oom_fail = true;
        let oom_lbl = self.fresh_label("push.oom");
        let calc_lbl = self.fresh_label("push.calc");
        self.emit_cond_br(&lim, &oom_lbl, &calc_lbl, out);

        self.start_block(&oom_lbl, out);
        let _ = writeln!(out, "  call void @archx_oom_fail()");
        let _ = writeln!(out, "  unreachable");
        self.terminated = true;

        self.start_block(&calc_lbl, out);
        let zero_cap = self.next_tmp();
        let _ = writeln!(out, "  {zero_cap} = icmp eq i64 {eff_cap}, 0");
        let doubled = self.next_tmp();
        let _ = writeln!(out, "  {doubled} = shl i64 {eff_cap}, 1");
        let cand_cap = self.next_tmp();
        let _ = writeln!(
            out,
            "  {cand_cap} = select i1 {zero_cap}, i64 4, i64 {doubled}"
        );
        let over_max = self.next_tmp();
        let _ = writeln!(out, "  {over_max} = icmp sgt i64 {cand_cap}, {MAX_ARRAY_LEN}");
        let new_cap = self.next_tmp();
        let _ = writeln!(
            out,
            "  {new_cap} = select i1 {over_max}, i64 {MAX_ARRAY_LEN}, i64 {cand_cap}"
        );

        let elem_sz_val = self.emit_elem_sizeof(elem_ty, out);
        let bytes = self.emit_elem_bytes_val_mul(&new_cap, &elem_sz_val, out);

        let was_reg_lbl = self.fresh_label("push.grow.from_reg");
        let was_heap_lbl = self.fresh_label("push.grow.from_heap");
        self.emit_cond_br(&is_reg, &was_reg_lbl, &was_heap_lbl, out);

        self.start_block(&was_reg_lbl, out);
        let old_bytes = self.emit_elem_bytes_val_mul(&len, &elem_sz_val, out);
        let (reg_new_ptr, reg_new_cap) =
            if !self.region_stack.is_empty() && !self.type_needs_drop(elem_ty) {
                let rslot = self.func_region_slot.clone().unwrap();
                let rp = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {rp} = call fastcc nonnull align 16 ptr @archx_region_alloc(ptr {rslot}, i64 {bytes})"
                );
                let nc = self.next_tmp();
                self.emit_proven_arith(
                    out, &nc, "sub", "nsw", "0", &new_cap,
                    Proof::range(0, MAX_ARRAY_LEN),
                    "new_cap is clamped to [0, MAX_ARRAY_LEN] (2^47); -new_cap fits i64",
                );
                (rp, nc)
            } else {
                let hp = self.emit_checked_malloc(&bytes, out);
                (hp, new_cap.clone())
            };
        self.used_memcpy = true;
        let has_old = self.next_tmp();
        let _ = writeln!(out, "  {has_old} = icmp sgt i64 {old_bytes}, 0");
        let cp_lbl = self.fresh_label("push.reg.copy");
        let cp_done_lbl = self.fresh_label("push.reg.copied");
        self.emit_cond_br(&has_old, &cp_lbl, &cp_done_lbl, out);
        self.start_block(&cp_lbl, out);
        let _ = writeln!(
            out,
            "  call void @llvm.memcpy.p0.p0.i64(ptr align 8 {reg_new_ptr}, ptr align 8 {data}, i64 {old_bytes}, i1 false)"
        );
        self.emit_br(&cp_done_lbl, out);
        self.start_block(&cp_done_lbl, out);
        let gvec_reg = self.build_vec_val(&len, &reg_new_cap, &reg_new_ptr, out);
        let _ = writeln!(out, "  store %ArchxVec {gvec_reg}, ptr {slot_ptr}, align 8");
        self.emit_br(&store_lbl, out);

        self.start_block(&was_heap_lbl, out);
        let grown_ptr = self.emit_checked_realloc(&data, &bytes, out);
        let gvec_heap = self.build_vec_val(&len, &new_cap, &grown_ptr, out);
        let _ = writeln!(out, "  store %ArchxVec {gvec_heap}, ptr {slot_ptr}, align 8");
        self.emit_br(&store_lbl, out);

        self.start_block(&store_lbl, out);
        let vec2 = self.next_tmp();
        let _ = writeln!(out, "  {vec2} = load %ArchxVec, ptr {slot_ptr}, align 8");
        let data2 = self.next_tmp();
        let _ = writeln!(out, "  {data2} = extractvalue %ArchxVec {vec2}, 2");
        let mem_ty = elem_mem_ir_type(elem_ty);
        let ep = self.next_tmp();
        let _ = writeln!(
            out,
            "  {ep} = getelementptr inbounds {mem_ty}, ptr {data2}, i64 {len}"
        );
        self.emit_elem_store(elem_ty, &val, &ep, out);
        let next_len = self.next_tmp();
        self.emit_proven_arith(
            out, &next_len, "add", "nsw", &len, "1",
            Proof::loop_bound("vec.len", "MAX_ARRAY_LEN"),
            "live ArchxVec length is bounded by MAX_ARRAY_LEN (2^47); len + 1 fits i64",
        );
        let vec3 = self.next_tmp();
        let _ = writeln!(
            out,
            "  {vec3} = insertvalue %ArchxVec {vec2}, i64 {next_len}, 0"
        );
        let _ = writeln!(out, "  store %ArchxVec {vec3}, ptr {slot_ptr}, align 8");
        Ok(())
    }

    pub(super) fn gen_builtin_pop(
        &mut self,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if args.len() != 1 {
            return Err(Diagnostic::new(
                "`pop` takes exactly 1 argument: `pop(array)`",
                span,
            ));
        }
        self.emit_list_pop_var(&args[0], "pop", span, out)
    }

    pub(super) fn emit_list_pop_var(
        &mut self,
        target_expr: &Expr,
        op_name: &str,
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        let ExprKind::Var(arr_name) = &target_expr.kind else {
            return Err(Diagnostic::new(
                format!("target of `{op_name}` must be a list variable"),
                target_expr.span,
            ));
        };

        let entry = self.lookup_var(arr_name).cloned().ok_or_else(|| {
            Diagnostic::new(format!("undefined variable `{arr_name}`"), target_expr.span)
        })?;
        if entry.is_param {
            return Err(Diagnostic::new(
                format!(
                    "cannot `{op_name}` from borrowed parameter `{arr_name}`; assign to a local list first"
                ),
                target_expr.span,
            ));
        }
        let Type::Array(elem_ty) = entry.ty else {
            return Err(Diagnostic::new(
                format!("`{op_name}` expects a `list`, found `{}`", entry.ty.name()),
                target_expr.span,
            ));
        };
        let VarStorage::Slot(slot_ptr) = entry.storage else {
            return Err(Diagnostic::new(
                format!("internal error: popped list `{arr_name}` lacked a slot"),
                span,
            ));
        };

        self.used_pop_empty_fail = true;
        let vec = self.next_tmp();
        let _ = writeln!(out, "  {vec} = load %ArchxVec, ptr {slot_ptr}, align 8");
        let len = self.next_tmp();
        let _ = writeln!(out, "  {len} = extractvalue %ArchxVec {vec}, 0");
        let empty = self.next_tmp();
        let _ = writeln!(out, "  {empty} = icmp sle i64 {len}, 0");
        let ok_lbl = self.fresh_label("pop.ok");
        let fail_lbl = self.fresh_label("pop.empty");
        self.emit_cond_br(&empty, &fail_lbl, &ok_lbl, out);

        self.start_block(&fail_lbl, out);
        if self.is_compat() {
            self.emit_raise_builtin(
                crate::exceptions::INDEX_ERROR,
                "pop from empty list",
                out,
            );
        } else {
            let _ = writeln!(out, "  call void @archx_pop_empty_fail()");
            let _ = writeln!(out, "  unreachable");
            self.terminated = true;
        }

        self.start_block(&ok_lbl, out);
        let next_len = self.next_tmp();
        self.emit_proven_arith(
            out, &next_len, "sub", "nsw", &len, "1",
            Proof::range(1, MAX_ARRAY_LEN),
            "pop's empty-check branch guarantees len > 0 and live lengths are <= MAX_ARRAY_LEN; len - 1 fits i64",
        );
        let data = self.next_tmp();
        let _ = writeln!(out, "  {data} = extractvalue %ArchxVec {vec}, 2");
        let mem_ty = elem_mem_ir_type(&elem_ty);
        let ep = self.next_tmp();
        let _ = writeln!(
            out,
            "  {ep} = getelementptr inbounds {mem_ty}, ptr {data}, i64 {next_len}"
        );
        let elem = self.emit_elem_load(&elem_ty, &ep, out);
        let vec2 = self.next_tmp();
        let _ = writeln!(
            out,
            "  {vec2} = insertvalue %ArchxVec {vec}, i64 {next_len}, 0"
        );
        let _ = writeln!(out, "  store %ArchxVec {vec2}, ptr {slot_ptr}, align 8");

        if self.type_needs_drop(&elem_ty) {
            self.stmt_temps.push(TempDrop {
                val: elem.clone(),
                ty: (*elem_ty).clone(),
            });
        }
        Ok((*elem_ty, elem))
    }

    fn gen_builtin_dict_ctor(
        &mut self,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if args.is_empty() {
            return self.eval_dict_lit(&[], None, span, out);
        }
        if args.len() == 1 {
            let (ty, val) = self.eval_expr(&args[0], out)?;
            if let Type::Dict(_, _) = &ty {
                let c = if self.claim_stmt_temp(&val) {
                    val
                } else {
                    self.emit_clone_value(&ty, &val, out)
                };
                self.stmt_temps.push(TempDrop {
                    val: c.clone(),
                    ty: ty.clone(),
                });
                return Ok((ty, c));
            }
        }
        Err(Diagnostic::new(
            "`dict()` expects 0 arguments or an existing `dict`",
            span,
        ))
    }

    fn gen_builtin_set_ctor(
        &mut self,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if args.is_empty() {
            let s = self.emit_new_empty_dict_or_set(&Type::Any, None, out);
            let res_ty = Type::Set(Box::new(Type::Any));
            self.stmt_temps.push(TempDrop {
                val: s.clone(),
                ty: res_ty.clone(),
            });
            return Ok((res_ty, s));
        }
        if args.len() != 1 {
            return Err(Diagnostic::new(
                format!("`set()` expects at most 1 argument, found {}", args.len()),
                span,
            ));
        }
        let (ty, val) = self.eval_expr(&args[0], out)?;
        match ty {
            Type::Set(_) => {
                let c = if self.claim_stmt_temp(&val) {
                    val
                } else {
                    self.emit_clone_value(&ty, &val, out)
                };
                self.stmt_temps.push(TempDrop {
                    val: c.clone(),
                    ty: ty.clone(),
                });
                Ok((ty, c))
            }
            Type::Array(elem_ty) => {
                if !elem_ty.is_hashable_key() {
                    return Err(Diagnostic::new(
                        format!("`set()` elements of type `{}` are not hashable", elem_ty.name()),
                        args[0].span,
                    ));
                }
                let s = self.emit_new_empty_dict_or_set(&elem_ty, None, out);
                let fam = Self::dict_family_suffix(&elem_ty);
                self.mark_dict_upsert(&elem_ty);
                let kstore = Self::dict_key_storage_ir(&elem_ty);
                let len = self.next_tmp();
                let _ = writeln!(out, "  {len} = extractvalue %ArchxVec {val}, 0");
                let data = self.next_tmp();
                let _ = writeln!(out, "  {data} = extractvalue %ArchxVec {val}, 2");
                let i_slot = self.next_slot("setctor.i");
                let _ = writeln!(self.allocas, "  {i_slot} = alloca i64, align 8");
                let _ = writeln!(out, "  store i64 0, ptr {i_slot}, align 8");
                let cond_lbl = self.fresh_label("setctor.cond");
                let body_lbl = self.fresh_label("setctor.body");
                let done_lbl = self.fresh_label("setctor.done");
                self.emit_br(&cond_lbl, out);

                self.start_block(&cond_lbl, out);
                let i = self.next_tmp();
                let _ = writeln!(out, "  {i} = load i64, ptr {i_slot}, align 8");
                let more = self.next_tmp();
                let _ = writeln!(out, "  {more} = icmp slt i64 {i}, {len}");
                self.emit_cond_br(&more, &body_lbl, &done_lbl, out);

                self.start_block(&body_lbl, out);
                let mem_ty = elem_mem_ir_type(&elem_ty);
                let ep = self.next_tmp();
                let _ = writeln!(out, "  {ep} = getelementptr inbounds {mem_ty}, ptr {data}, i64 {i}");
                let ev = self.emit_elem_load(&elem_ty, &ep, out);
                let karg = if *elem_ty == Type::Bool {
                    let z = self.next_tmp();
                    let _ = writeln!(out, "  {z} = zext i1 {ev} to i64");
                    z
                } else {
                    ev
                };
                let up = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {up} = call fastcc {{ i64, i1 }} @archx_dict_upsert_{fam}(i64 {s}, {kstore} {karg})"
                );
                let inext = self.next_tmp();
                self.emit_proven_arith(
                    out, &inext, "add", "nuw nsw", &i, "1",
                    Proof::loop_bound("i", "len <= MAX_ARRAY_LEN"),
                    "set-constructor loop index is guarded by i < len and len <= MAX_ARRAY_LEN (2^47); i + 1 is non-negative and fits i64",
                );
                let _ = writeln!(out, "  store i64 {inext}, ptr {i_slot}, align 8");
                self.emit_br(&cond_lbl, out);

                self.start_block(&done_lbl, out);
                let res_ty = Type::Set(elem_ty);
                self.stmt_temps.push(TempDrop {
                    val: s.clone(),
                    ty: res_ty.clone(),
                });
                Ok((res_ty, s))
            }
            other => Err(Diagnostic::new(
                format!("`set()` expects a `list` or `set`, found `{}`", other.name()),
                args[0].span,
            )),
        }
    }

    fn gen_builtin_list_ctor(
        &mut self,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if args.is_empty() {
            return self.eval_array_lit(&[], None, span, out);
        }
        if args.len() == 1 {
            let (ty, val) = self.eval_expr(&args[0], out)?;
            if ty == Type::Any {
                let vec = self.emit_dyn_iter_to_any_list(&val, span, out)?;
                let res_ty = Type::Array(Box::new(Type::Any));
                self.stmt_temps.push(TempDrop {
                    val: vec.clone(),
                    ty: res_ty.clone(),
                });
                return Ok((res_ty, vec));
            }
            match ty {
                Type::Array(_) => {
                    let c = if self.claim_stmt_temp(&val) {
                        val
                    } else {
                        self.emit_clone_value(&ty, &val, out)
                    };
                    self.stmt_temps.push(TempDrop {
                        val: c.clone(),
                        ty: ty.clone(),
                    });
                    return Ok((ty, c));
                }
                Type::Set(elem_ty) | Type::Dict(elem_ty, _) => {
                    return self.gen_dict_method(&elem_ty, &Type::Int, &val, "keys", &[], span, out);
                }
                _ => {}
            }
        }
        Err(Diagnostic::new(
            "`list()` expects 0 arguments or a `list`/`set`/`dict`",
            span,
        ))
    }
}
