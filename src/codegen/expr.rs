//! Expression lowering: the `eval_expr` dispatcher, literals, variables, indexing, struct
//! fields, if-expressions, percent-formatting, and 16-byte German/Umbra prefix-SSO packing.
//! Binary operators and numeric coercion live in `expr_binary`; bigint operand lowering in
//! `expr_bigint`.
use std::fmt::Write as _;

use crate::ast::*;
use crate::diag::{Diagnostic, Result, Span};

use super::*;

impl Codegen {
    // ---------------- Expressions --------------------------------------------

    pub(super) fn eval_str_lit(&mut self, value: &str) -> (Type, String) {
        self.used_str_type = true;
        let bytes = value.as_bytes();
        let (w0, w1) = pack_sso_str_words(bytes);
        (Type::Str, format!("{{ i64 {w0}, i64 {w1} }}"))
    }

    pub(super) fn eval_array_lit(
        &mut self,
        elems: &[Expr],
        expected: Option<&Type>,
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        // AX-094: consume a pending stack-promotion request at this list literal only; nested
        // literals evaluate elements on the ordinary heap/region path.
        let stack_req = if std::mem::replace(&mut self.stack_list_request, false) {
            Some(span)
        } else {
            None
        };
        self.used_vec_type = true;
        if elems.is_empty() {
            if expected == Some(&Type::Any) {
                self.mark_runtime_type(&Type::Any);
                self.used_any_rt = true;
                let vec = self.build_vec_val("0", "0", "null", out);
                let cell = self.emit_wrap_any_vec_cell(&vec, out);
                self.stmt_temps.push(TempDrop {
                    val: cell.clone(),
                    ty: Type::Any,
                });
                return Ok((Type::Any, cell));
            }
            let elem_ty = match expected {
                Some(Type::Array(inner)) => (**inner).clone(),
                _ => Type::Any,
            };
            self.mark_runtime_type(&elem_ty);
            let vec = self.build_vec_val("0", "0", "null", out);
            return Ok((Type::Array(Box::new(elem_ty)), vec));
        }

        // Strict static expected `[T]` where `T != any`:
        if let Some(Type::Array(exp_inner)) = expected {
            if **exp_inner != Type::Any {
                let target_t = (**exp_inner).clone();
                let elem_drops = self.type_needs_drop(&target_t);
                let mut vals = Vec::with_capacity(elems.len());
                for item in elems {
                    let (ty, raw_v) = self.eval_expr_typed(item, Some(&target_t), out)?;
                    let coerced = if ty == target_t {
                        raw_v
                    } else if ty == Type::Any {
                        self.emit_unbox_any(&target_t, &raw_v, item.span, out)?
                    } else if target_t == Type::BigInt && ty == Type::Int {
                        self.used_bigint = true;
                        self.emit_bigint_pack_i64(&raw_v, out)
                    } else if target_t == Type::Int && ty == Type::BigInt {
                        self.emit_bigint_narrow(&raw_v, out)
                    } else {
                        return Err(Diagnostic::new(
                            format!(
                                "array element type mismatch: expected `{}`, found `{}`",
                                target_t.name(),
                                ty.name()
                            ),
                            item.span,
                        ));
                    };
                    let owned_v = if elem_drops {
                        if self.claim_stmt_temp(&coerced) {
                            coerced
                        } else {
                            self.emit_clone_value(&target_t, &coerced, out)
                        }
                    } else {
                        coerced
                    };
                    vals.push(owned_v);
                }
                return Ok(self.finish_array_lit_from_vals(target_t, vals, stack_req, span, out));
            }
        }

        // Adaptive evaluation: Tier-1 homogeneous `[T]` when all elements match,
        // automatic fallback to Tier-2 `list[any]` on mixed types (`["Archx", 18, "legal"]`) or `expected == any`!
        let mut raw_items = Vec::with_capacity(elems.len());
        for item in elems {
            if matches!(&item.kind, ExprKind::NoneLit) {
                self.mark_runtime_type(&Type::Any);
                self.used_any_rt = true;
                raw_items.push((Type::Any, "zeroinitializer".to_string(), item.span));
            } else {
                let hint = if expected == Some(&Type::Any) {
                    Some(&Type::Any)
                } else {
                    None
                };
                let (ty, val) = self.eval_expr_typed(item, hint, out)?;
                if ty == Type::Void {
                    return Err(Diagnostic::new(
                        "array elements cannot have type `void`",
                        item.span,
                    ));
                }
                raw_items.push((ty, val, item.span));
            }
        }

        let force_any = expected == Some(&Type::Any)
            || matches!(expected, Some(Type::Array(inner)) if **inner == Type::Any);
        let first_t = &raw_items[0].0;
        let all_same = !force_any
            && *first_t != Type::Any
            && raw_items.iter().all(|(t, _, _)| t == first_t);

        if all_same {
            let elem_t = first_t.clone();
            let elem_drops = self.type_needs_drop(&elem_t);
            let mut vals = Vec::with_capacity(raw_items.len());
            for (_, v, _) in raw_items {
                let owned = if elem_drops {
                    if self.claim_stmt_temp(&v) {
                        v
                    } else {
                        self.emit_clone_value(&elem_t, &v, out)
                    }
                } else {
                    v
                };
                vals.push(owned);
            }
            return Ok(self.finish_array_lit_from_vals(elem_t, vals, stack_req, span, out));
        }

        // AX-027: `[1, 2**100]` is a homogeneous `list` of big ints — CPython has one `int`
        // type, so mixing machine and grown ints must not fall back to `list[any]`.
        let mixed_int_bigint = !force_any
            && raw_items.iter().any(|(t, _, _)| *t == Type::BigInt)
            && raw_items
                .iter()
                .all(|(t, _, _)| matches!(t, Type::Int | Type::BigInt));
        if mixed_int_bigint {
            self.used_bigint = true;
            let mut vals = Vec::with_capacity(raw_items.len());
            for (t, v, _) in raw_items {
                let owned = if t == Type::Int {
                    self.emit_bigint_pack_i64(&v, out)
                } else if self.claim_stmt_temp(&v) {
                    v
                } else {
                    self.emit_clone_value(&Type::BigInt, &v, out)
                };
                vals.push(owned);
            }
            return Ok(self.finish_array_lit_from_vals(Type::BigInt, vals, stack_req, span, out));
        }

        let _ = span;
        self.mark_runtime_type(&Type::Any);
        self.used_any_rt = true;
        let mut any_vals = Vec::with_capacity(raw_items.len());
        for (ty, v, ispan) in raw_items {
            any_vals.push(self.emit_box_any_owned(&ty, &v, ispan, out)?);
        }
        let (_, vec) = self.finish_array_lit_from_vals(Type::Any, any_vals, stack_req, span, out);
        if expected == Some(&Type::Any) {
            let _ = self.claim_stmt_temp(&vec);
            let cell = self.emit_wrap_any_vec_cell(&vec, out);
            self.stmt_temps.push(TempDrop {
                val: cell.clone(),
                ty: Type::Any,
            });
            return Ok((Type::Any, cell));
        }
        Ok((Type::Array(Box::new(Type::Any)), vec))
    }

    fn finish_array_lit_from_vals(
        &mut self,
        elem_ty: Type,
        vals: Vec<String>,
        stack_req: Option<Span>,
        span: Span,
        out: &mut String,
    ) -> (Type, String) {
        self.mark_runtime_type(&elem_ty);
        let elem_drops = self.type_needs_drop(&elem_ty);
        let count = vals.len() as i64;
        let count_str = count.to_string();
        let mut promoted = false;
        let (data_ptr, cap_str) = if let Some(sp) = stack_req {
            if let Some(p) = self.try_emit_stack_list_alloc(&elem_ty, count, sp, out) {
                promoted = true;
                (p, format!("-{count}"))
            } else if self.alloc_region_active() && !elem_drops {
                let bytes = self.emit_type_bytes_const_mul(&elem_ty, count, out);
                let p = self.emit_promoted_region_alloc(
                    &bytes,
                    &format!("non-escaping list[{}] literal with {count} elements", elem_ty.name()),
                    Some(sp),
                    out,
                );
                promoted = true;
                (p, format!("-{count}"))
            } else {
                let bytes = self.emit_type_bytes_const_mul(&elem_ty, count, out);
                let p = self.emit_checked_malloc(&bytes, out);
                (p, count_str.clone())
            }
        } else if self.alloc_region_active() && !elem_drops {
            let bytes = self.emit_type_bytes_const_mul(&elem_ty, count, out);
            let p = self.emit_promoted_region_alloc(
                &bytes,
                &format!("non-escaping list[{}] literal with {count} elements", elem_ty.name()),
                Some(span),
                out,
            );
            promoted = true;
            (p, format!("-{count}"))
        } else {
            let bytes = self.emit_type_bytes_const_mul(&elem_ty, count, out);
            let p = self.emit_checked_malloc(&bytes, out);
            (p, count_str.clone())
        };

        let mem_ty = elem_mem_ir_type(&elem_ty);
        for (i, val) in vals.iter().enumerate() {
            let ep = self.next_tmp();
            let _ = writeln!(
                out,
                "  {ep} = getelementptr inbounds {mem_ty}, ptr {data_ptr}, i64 {i}"
            );
            self.emit_elem_store(&elem_ty, val, &ep, out);
        }

        let vec = self.build_vec_val(&count_str, &cap_str, &data_ptr, out);
        if promoted {
            self.record_promoted_vector(&vec);
        }
        let arr_ty = Type::Array(Box::new(elem_ty));
        self.stmt_temps.push(TempDrop {
            val: vec.clone(),
            ty: arr_ty.clone(),
        });
        (arr_ty, vec)
    }

    pub(super) fn eval_expr(&mut self, expr: &Expr, out: &mut String) -> Result<(Type, String)> {
        self.eval_expr_typed(expr, None, out)
    }

    pub(super) fn eval_expr_typed(
        &mut self,
        expr: &Expr,
        expected: Option<&Type>,
        out: &mut String,
    ) -> Result<(Type, String)> {
        self.enter_depth(expr.span)?;
        let res = self.eval_expr_typed_inner(expr, expected, out);
        self.depth -= 1;
        let (ty, val) = res?;
        // AX-052: implicit widening from a derived class to a base class or trait, and from a
        // trait to its supertrait, at every context that supplies an expected type.
        let coerce_to = |cg: &mut Codegen, ty: &Type, target: &Type, out: &mut String| {
            if let (Type::Struct(a), Type::Struct(b)) = (ty, target) {
                if a != b && cg.hierarchy.is_boxed(a) && cg.hierarchy.is_subtype(a, b) {
                    return Some(cg.emit_subtype_coerce(a, b, &val, out));
                }
            }
            None
        };
        if let Some(Type::Optional(inner)) = expected {
            if ty == Type::Void && matches!(&expr.kind, ExprKind::NoneLit) {
                return Ok((
                    Type::Optional(inner.clone()),
                    "zeroinitializer".to_string(),
                ));
            }
            if let Some(conv) = coerce_to(self, &ty, inner, out) {
                return Ok(self.wrap_optional_some(inner, &conv, out));
            }
            if ty == **inner {
                return Ok(self.wrap_optional_some(inner, &val, out));
            }
        }
        if let Some(target) = expected {
            if let Some(conv) = coerce_to(self, &ty, target, out) {
                return Ok((target.clone(), conv));
            }
        }
        Ok((ty, val))
    }

    pub(super) fn eval_expr_typed_inner(
        &mut self,
        expr: &Expr,
        expected: Option<&Type>,
        out: &mut String,
    ) -> Result<(Type, String)> {
        match &expr.kind {
            ExprKind::Int(value) => Ok((Type::Int, value.to_string())),

            ExprKind::BigInt(digits) => {
                self.used_bigint = true;
                if let Ok(v) = digits.parse::<i64>() {
                    // Fits the machine word: the small form is just the tagged pair, no heap.
                    let packed = self.emit_bigint_pack_i64(&v.to_string(), out);
                    Ok((Type::BigInt, packed))
                } else {
                    let sym = self.strings.intern(digits);
                    let r = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {r} = call fastcc %ArchxBig @archx_bigint_from_decimal(ptr {sym}, i64 {})",
                        digits.len()
                    );
                    self.stmt_temps.push(TempDrop {
                        val: r.clone(),
                        ty: Type::BigInt,
                    });
                    Ok((Type::BigInt, r))
                }
            }

            ExprKind::Float(value) => Ok((Type::Float, format_llvm_double(*value))),

            ExprKind::Bool(value) => Ok((Type::Bool, value.to_string())),

            ExprKind::NoneLit => Ok((Type::Void, String::new())),

            ExprKind::FString(parts) => self.gen_fstring(parts, out),

            ExprKind::Try { expr: inner } => self.gen_try_expr(inner, expr.span, out),

            // AX-048: `Result.Ok(v)` / `Result.Err(e)` constructors.
            ExprKind::MethodCall {
                target,
                method,
                args,
            } if matches!(method.as_str(), "Ok" | "Err")
                && matches!(&target.kind, ExprKind::Var(n) if n == "Result") =>
            {
                self.gen_result_construct(method == "Ok", args, expected, None, expr.span, out)
            }

            ExprKind::MethodCall {
                target,
                method,
                args,
            } => self.gen_method_call(target, method, args, expr.span, out),

            ExprKind::CallKw {
                name,
                pos_args,
                kw_args,
            } => self.gen_call_kw(name, pos_args, kw_args, expr.span, out),

            ExprKind::IfExpr {
                then_expr,
                cond,
                else_expr,
            } => self.gen_if_expr(then_expr, cond, else_expr, expected, expr.span, out),

            ExprKind::ListComp { elt, clauses } => {
                self.eval_list_comp(elt, clauses, expected, expr.span, out)
            }

            ExprKind::SetComp { elt, clauses } => {
                self.eval_set_comp(elt, clauses, expected, expr.span, out)
            }

            ExprKind::DictComp { key, val, clauses } => {
                self.eval_dict_comp(key, val, clauses, expected, expr.span, out)
            }

            ExprKind::GenExpr { elt, clauses } => {
                self.eval_gen_expr(elt, clauses, expected, expr.span, out)
            }

            ExprKind::Closure {
                func,
                captures,
                capture_types,
                capture_cells,
                params,
                ret,
                self_param,
            } => self.gen_closure_value(
                func,
                captures,
                capture_types,
                capture_cells,
                params,
                ret,
                *self_param,
                expr.span,
                out,
            ),
            ExprKind::Lambda { .. } => Err(Diagnostic::new(
                "a `lambda` must be bound to a name (`f = lambda x: ...`) or used as \
                 `key=lambda ...`",
                expr.span,
            )),
            ExprKind::Starred(_) => Err(Diagnostic::new(
                "`*` unpacking is only valid directly inside a function call argument list",
                expr.span,
            )),

            ExprKind::MethodCallKw {
                target,
                method,
                pos_args,
                kw_args,
            } => self.gen_method_call_kw(target, method, pos_args, kw_args, expr.span, out),

            ExprKind::CallGeneric {
                name,
                type_args,
                pos_args,
                kw_args,
            } => {
                if matches!(name.as_str(), "Ok" | "Err")
                    && kw_args.is_empty()
                    && self.lookup_var(name).is_none()
                    && !self.sigs.contains_key(name)
                {
                    return self.gen_result_construct(
                        name == "Ok",
                        pos_args,
                        expected,
                        Some(type_args),
                        expr.span,
                        out,
                    );
                }
                self.gen_call_kw(name, pos_args, kw_args, expr.span, out)
            }

            ExprKind::CallExpr { callee, args } => {
                let (cty, cval) = self.eval_expr(callee, out)?;
                self.emit_fn_call_value(&cty, &cval, args, expr.span, "callee", out)
            }

            ExprKind::DictLit(pairs) => self.eval_dict_lit(pairs, expected, expr.span, out),

            ExprKind::SetLit(elems) => self.eval_set_lit(elems, expected, expr.span, out),

            ExprKind::TupleLit(elems) => self.eval_tuple_lit(elems, expected, expr.span, out),

            ExprKind::Slice {
                target,
                start,
                stop,
                step,
            } => self.eval_slice_expr(
                target,
                start.as_deref(),
                stop.as_deref(),
                step.as_deref(),
                expr.span,
                out,
            ),

            ExprKind::Str(value) => {
                self.used_str_type = true;
                let bytes = value.as_bytes();
                if bytes.len() as i64 > MAX_STR_LEN {
                    return Err(Diagnostic::new(
                        "string literal exceeds maximum 2 GB length",
                        expr.span,
                    ));
                }
                if bytes.len() <= 12 {
                    let (w0, w1) = pack_sso_str_words(bytes);
                    Ok((Type::Str, format!("{{ i64 {w0}, i64 {w1} }}")))
                } else {
                    let sym = self.strings.intern(value);
                    let w0 = pack_long_str_w0(bytes);
                    let p_int = self.next_tmp();
                    let _ = writeln!(out, "  {p_int} = ptrtoint ptr {sym} to i64");
                    let s0 = self.next_tmp();
                    let _ = writeln!(out, "  {s0} = insertvalue %ArchxStr poison, i64 {w0}, 0");
                    let s1 = self.next_tmp();
                    let _ = writeln!(out, "  {s1} = insertvalue %ArchxStr {s0}, i64 {p_int}, 1");
                    Ok((Type::Str, s1))
                }
            }

            ExprKind::Var(name) => {
                // A `global` name resolves to a module-level constant and compiles to the same
                // literal immediate the declaration produced.
                let entry = match self.lookup_var(name).cloned() {
                    Some(e) => e,
                    // A module-level constant is visible from every function without a
                    // declaration, exactly like Python's module scope (only *assignment* needs
                    // `global`).
                    None => match self.global_slots.get(name).cloned() {
                        Some((ty, sym)) => {
                            let reg = self.next_tmp();
                            let _ = writeln!(
                                out,
                                "  {reg} = load {}, ptr {sym}, align {}",
                                ir_type(&ty),
                                ir_align(&ty)
                            );
                            VarEntry {
                                ty,
                                storage: VarStorage::Imm(reg),
                                is_param: false,
                                region_depth: 0,
                            }
                        }
                        None => match self.consts.get(name).cloned() {
                            Some((ty, value)) => {
                                let (_, val) = self.eval_expr(&value, out)?;
                                VarEntry {
                                    ty,
                                    storage: VarStorage::Imm(val),
                                    is_param: false,
                                    region_depth: 0,
                                }
                            }
                            None => {
                                // AX-049: a top-level function name in value position is a
                                // first-class function value (static closure environment).
                                if self.sigs.contains_key(name) {
                                    return self.gen_named_fn_value(name, expr.span, out);
                                }
                                return Err(Diagnostic::new(
                                    format!("undefined variable `{name}`"),
                                    expr.span,
                                ));
                            }
                        },
                    },
                };
                let (raw_ty, raw_val) = match entry.storage {
                    VarStorage::Imm(val) => (entry.ty, val),
                    VarStorage::Slot(ptr) => {
                        let reg = self.next_tmp();
                        let _ = writeln!(
                            out,
                            "  {reg} = load {}, ptr {ptr}, align {}",
                            ir_type(&entry.ty),
                            ir_align(&entry.ty)
                        );
                        (entry.ty, reg)
                    }
                    VarStorage::Soa { .. } => {
                        return Err(Diagnostic::new(
                            format!(
                                "array `{name}` uses local SoA layout and cannot be copied as a whole"
                            ),
                            expr.span,
                        ));
                    }
                };
                if let Type::Optional(inner) = &raw_ty {
                    if self.is_narrowed_optional(name) {
                        let opt_ir = ir_type(&raw_ty);
                        let unwrapped = self.next_tmp();
                        let _ = writeln!(out, "  {unwrapped} = extractvalue {opt_ir} {raw_val}, 1");
                        return Ok(((**inner).clone(), unwrapped));
                    }
                }
                Ok((raw_ty, raw_val))
            }

            ExprKind::Field { target, field } => {
                if let ExprKind::Var(ename) = &target.kind {
                    if self.lookup_var(ename).is_none() && self.enums.contains_key(ename) {
                        return self.gen_enum_unit(ename, field, expr.span, out);
                    }
                }
                if let ExprKind::Index {
                    target: arr_e,
                    index: idx_e,
                } = &target.kind
                {
                    if let ExprKind::Var(aname) = &arr_e.kind {
                        if let Some(entry) = self.lookup_var(aname).cloned() {
                            if let VarStorage::Soa {
                                struct_name,
                                len_val,
                                planes,
                            } = entry.storage
                            {
                                let (fidx, fty) =
                                    self.lookup_struct_field(&struct_name, field, expr.span)?;
                                let (idx_ty, idx_val) = self.eval_expr(idx_e, out)?;
                                if idx_ty != Type::Int {
                                    return Err(Diagnostic::new(
                                        format!("array index must be `int`, found `{}`", idx_ty.name()),
                                        idx_e.span,
                                    ));
                                }
                                self.emit_raw_len_bounds_check(
                                    arr_e, idx_e, &len_val, &idx_val, out,
                                )?;
                                let plane_ptr = &planes[fidx].1;
                                let mem_ty = elem_mem_ir_type(&fty);
                                let ep = self.next_tmp();
                                let _ = writeln!(
                                    out,
                                    "  {ep} = getelementptr inbounds {mem_ty}, ptr {plane_ptr}, i64 {idx_val}"
                                );
                                let val = self.emit_elem_load(&fty, &ep, out);
                                return Ok((fty, val));
                            }
                        }
                    }
                }

                let (base_ty, base_val) = self.eval_expr(target, out)?;
                if base_ty == Type::Any {
                    let (fty, fptr) =
                        self.emit_any_field_ptr(&base_val, field, expr.span, out)?;
                    let loaded = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {loaded} = load {}, ptr {fptr}, align {}",
                        ir_type(&fty),
                        ir_align(&fty)
                    );
                    if self.type_needs_drop(&fty) {
                        let cloned = self.emit_clone_value(&fty, &loaded, out);
                        self.stmt_temps.push(TempDrop {
                            val: cloned.clone(),
                            ty: fty.clone(),
                        });
                        return Ok((fty, cloned));
                    }
                    return Ok((fty, loaded));
                }
                let Type::Struct(sname) = base_ty else {
                    return Err(Diagnostic::new(
                        format!("cannot access field `{field}` on `{}`", base_ty.name()),
                        expr.span,
                    ));
                };
                let (fidx, fty) = self.lookup_struct_field(&sname, field, expr.span)?;
                if self.hierarchy.is_boxed(&sname) {
                    let obj = self.emit_handle_to_obj(&sname, &base_val, out);
                    let fptr = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {fptr} = getelementptr inbounds %ArchxObj_{sname}, ptr {obj}, i32 0, i32 {}",
                        fidx + 2
                    );
                    let loaded = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {loaded} = load {}, ptr {fptr}, align {}",
                        ir_type(&fty),
                        ir_align(&fty)
                    );
                    if self.type_needs_drop(&fty) {
                        let cloned = self.emit_clone_value(&fty, &loaded, out);
                        self.stmt_temps.push(TempDrop {
                            val: cloned.clone(),
                            ty: fty.clone(),
                        });
                        return Ok((fty, cloned));
                    }
                    return Ok((fty, loaded));
                }
                let extracted = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {extracted} = extractvalue %ArchxStruct_{sname} {base_val}, {fidx}"
                );
                if self.type_needs_drop(&fty)
                    && self.stmt_temps.iter().any(|t| t.val == base_val)
                {
                    let cloned = self.emit_clone_value(&fty, &extracted, out);
                    self.stmt_temps.push(TempDrop {
                        val: cloned.clone(),
                        ty: fty.clone(),
                    });
                    return Ok((fty, cloned));
                }
                Ok((fty, extracted))
            }

            ExprKind::ArrayLit(elems) => self.eval_array_lit(elems, expected, expr.span, out),

            ExprKind::ArrayRepeat {
                value,
                count,
                python_repetition,
            } => {
                // AX-094: consume a stack request for this repeat expression.
                let stack_req = if std::mem::replace(&mut self.stack_list_request, false) {
                    Some(expr.span)
                } else {
                    None
                };
                self.used_vec_type = true;
                let elem_hint = match expected {
                    Some(Type::Array(inner)) => Some(inner.as_ref()),
                    _ => None,
                };
                let (elem_ty, raw_init) = self.eval_expr_typed(value, elem_hint, out)?;
                if elem_ty == Type::Void {
                    return Err(Diagnostic::new(
                        "array elements cannot have type `void`",
                        value.span,
                    ));
                }
                let (count_ty, count_val) = self.eval_expr(count, out)?;
                if count_ty != Type::Int {
                    return Err(Diagnostic::new(
                        format!(
                            "array repeat count must be `int`, found `{}`",
                            count_ty.name()
                        ),
                        count.span,
                    ));
                }

                let count_val =
                    self.emit_repeat_count_check(count, &count_val, out, *python_repetition)?;

                let elem_drops = self.type_needs_drop(&elem_ty);
                let const_count = analysis::eval_const_int(count).filter(|c| *c >= 0);
                let stack_data = match (stack_req, const_count) {
                    (Some(sp), Some(n)) => self.try_emit_stack_list_alloc(&elem_ty, n, sp, out),
                    _ => None,
                };
                let stack_promoted = stack_data.is_some();
                let use_region = !stack_promoted && self.alloc_region_active() && !elem_drops;
                let is_zero_fill = !stack_promoted
                    && !use_region
                    && ((elem_ty == Type::Int && raw_init == "0")
                        || (elem_ty == Type::Float && raw_init == "0x0000000000000000")
                        || (elem_ty == Type::Bool && raw_init == "false"));

                let (data_ptr, cap_val) = if let Some(p) = stack_data {
                    let cap = format!("-{}", const_count.unwrap_or(0));
                    self.emit_general_fill_loop(&elem_ty, &raw_init, &p, &count_val, out);
                    (p, cap)
                } else if is_zero_fill {
                    let elem_sz = if elem_ty == Type::Bool { 1 } else { 8 };
                    let p = self.emit_checked_calloc(&count_val, elem_sz, out);
                    (p, count_val.clone())
                } else {
                    let elem_sz_val = self.emit_elem_sizeof(&elem_ty, out);
                    let bytes = self.emit_elem_bytes_val_mul(&count_val, &elem_sz_val, out);
                    let (p, cval) = if use_region {
                        let pr = self.emit_promoted_region_alloc(
                            &bytes,
                            &format!(
                                "non-escaping list[{}] repeat with dynamic count",
                                elem_ty.name()
                            ),
                            Some(count.span),
                            out,
                        );
                        // `nsw` is sound here because `emit_repeat_count_check` (just above) already
                        // trapped unless `0 <= count <= MAX_ARRAY_LEN`, so the negation cannot
                        // overflow. It is written next to that check for that reason: an `nsw`
                        // separated from its proof is exactly the kind of claim that rots (AX-002).
                        let neg_c = self.next_tmp();
                        let detail = "emit_repeat_count_check guarantees 0 <= count <= MAX_ARRAY_LEN (2^47), so -count fits i64".to_string();
                        self.emit_proven_binop(
                            out,
                            &neg_c,
                            "sub",
                            "nsw",
                            "0",
                            &count_val,
                            Proof::range(0, MAX_ARRAY_LEN),
                            "arithmetic",
                            &detail,
                            Some(count.span),
                        );
                        (pr, neg_c)
                    } else {
                        (self.emit_checked_malloc(&bytes, out), count_val.clone())
                    };
                    self.emit_general_fill_loop(&elem_ty, &raw_init, &p, &count_val, out);
                    (p, cval)
                };

                let vec = self.build_vec_val(&count_val, &cap_val, &data_ptr, out);
                if stack_promoted || use_region {
                    self.record_promoted_vector(&vec);
                }
                let arr_ty = Type::Array(Box::new(elem_ty));
                self.stmt_temps.push(TempDrop {
                    val: vec.clone(),
                    ty: arr_ty.clone(),
                });
                Ok((arr_ty, vec))
            }

            ExprKind::Index { target, index } => {
                if let ExprKind::Var(aname) = &target.kind {
                    if let Some(entry) = self.lookup_var(aname).cloned() {
                        if let VarStorage::Soa {
                            struct_name,
                            len_val,
                            planes,
                        } = entry.storage
                        {
                            let (idx_ty, raw_idx) = self.eval_expr(index, out)?;
                            if idx_ty == Type::BigInt {
                                let n = self.emit_bigint_narrow(&raw_idx, out);
                                self.emit_raw_len_bounds_check(target, index, &len_val, &n, out)?;
                                let sval =
                                    self.load_soa_struct_at(&struct_name, &planes, &n, out);
                                return Ok((Type::Struct(struct_name), sval));
                            }
                            let idx_val = raw_idx;
                            if idx_ty != Type::Int {
                                return Err(Diagnostic::new(
                                    format!("array index must be `int`, found `{}`", idx_ty.name()),
                                    index.span,
                                ));
                            }
                            self.emit_raw_len_bounds_check(target, index, &len_val, &idx_val, out)?;
                            let sval =
                                self.load_soa_struct_at(&struct_name, &planes, &idx_val, out);
                            return Ok((Type::Struct(struct_name), sval));
                        }
                    }
                }

                let (arr_ty, vec_val) = self.eval_expr(target, out)?;
                if let Type::Tuple(items) = arr_ty {
                    return self.eval_tuple_index(&items, &vec_val, index, expr.span, out);
                }
                if let Type::Dict(k_ty, v_ty) = arr_ty {
                    return self.eval_dict_index(&k_ty, &v_ty, &vec_val, index, out);
                }
                if arr_ty == Type::Any {
                    self.mark_runtime_type(&Type::Any);
                    self.used_any_rt = true;
                    let idx_any = self.eval_expr_as_any(index, out)?;
                    self.emit_any_loc(expr.span, out);
                    let res = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {res} = call fastcc %ArchxAny @archx_any_get_idx(%ArchxAny {vec_val}, %ArchxAny {idx_any})"
                    );
                    self.emit_exc_check(expr.span.line, out);
                    self.stmt_temps.push(TempDrop {
                        val: res.clone(),
                        ty: Type::Any,
                    });
                    return Ok((Type::Any, res));
                }
                if arr_ty == Type::Str {
                    let (idx_ty, idx_val) = self.eval_expr(index, out)?;
                    let idx_val = if idx_ty == Type::Any {
                        self.emit_unbox_any(&Type::Int, &idx_val, index.span, out)?
                    } else if idx_ty == Type::BigInt {
                        self.emit_bigint_narrow(&idx_val, out)
                    } else if idx_ty == Type::Int {
                        idx_val
                    } else {
                        return Err(Diagnostic::new(
                            format!("string index must be `int`, found `{}`", idx_ty.name()),
                            index.span,
                        ));
                    };
                    // AX-028: compat indexes by code point (negative handling and the bounds
                    // trap, in cp units, live inside @archx_str_cp_at).
                    if self.dialect.str_code_points() {
                        self.used_str_cp = true;
                        if self.is_compat() {
                            let n = self.next_tmp();
                            let _ = writeln!(
                                out,
                                "  {n} = call fastcc i64 @archx_str_cp_len(%ArchxStr {vec_val})"
                            );
                            let neg = self.next_tmp();
                            let _ = writeln!(out, "  {neg} = icmp slt i64 {idx_val}, 0");
                            let adj = self.next_tmp();
                            let _ = writeln!(out, "  {adj} = add i64 {idx_val}, {n}");
                            let ei = self.next_tmp();
                            let _ = writeln!(out, "  {ei} = select i1 {neg}, i64 {adj}, i64 {idx_val}");
                            let oob = self.next_tmp();
                            let _ = writeln!(out, "  {oob} = icmp uge i64 {ei}, {n}");
                            let ok_lbl = self.fresh_label("sidx.cp.ok");
                            let bad_lbl = self.fresh_label("sidx.cp.bad");
                            self.emit_cond_br(&oob, &bad_lbl, &ok_lbl, out);
                            self.start_block(&bad_lbl, out);
                            self.emit_raise_builtin(
                                crate::exceptions::INDEX_ERROR,
                                "string index out of range",
                                out,
                            );
                            self.start_block(&ok_lbl, out);
                        }
                        let ch = self.next_tmp();
                        let _ = writeln!(
                            out,
                            "  {ch} = call fastcc %ArchxStr @archx_str_cp_at(%ArchxStr {vec_val}, i64 {idx_val})"
                        );
                        return Ok((Type::Str, ch));
                    }
                    self.used_str_byte_at = true;
                    let eff_idx = if analysis::eval_const_int(index).is_some_and(|c| c < 0) {
                        self.used_bounds_fail = true;
                        let w0 = self.next_tmp();
                        let _ = writeln!(out, "  {w0} = extractvalue %ArchxStr {vec_val}, 0");
                        let slen = self.next_tmp();
                        let _ = writeln!(out, "  {slen} = and i64 {w0}, 4294967295");
                        let adj = self.next_tmp();
                        let _ = writeln!(out, "  {adj} = add i64 {slen}, {idx_val}");
                        let oob = self.next_tmp();
                        let _ = writeln!(out, "  {oob} = icmp uge i64 {adj}, {slen}");
                        let oob_lbl = self.fresh_label("sidx.oob");
                        let ok_lbl = self.fresh_label("sidx.ok");
                        self.emit_cond_br(&oob, &oob_lbl, &ok_lbl, out);
                        self.start_block(&oob_lbl, out);
                        let _ = writeln!(out, "  call void @archx_bounds_fail(i64 {idx_val}, i64 {slen})");
                        let _ = writeln!(out, "  unreachable");
                        self.start_block(&ok_lbl, out);
                        adj
                    } else {
                        idx_val
                    };
                    let ch = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {ch} = call fastcc %ArchxStr @archx_str_byte_at(%ArchxStr {vec_val}, i64 {eff_idx})"
                    );
                    return Ok((Type::Str, ch));
                }
                let Type::Array(elem_ty) = arr_ty else {
                    return Err(Diagnostic::new(
                        format!("cannot index into value of type `{}`", arr_ty.name()),
                        target.span,
                    ));
                };
                let (idx_ty, raw_idx_val) = self.eval_expr(index, out)?;
                let idx_val = if idx_ty == Type::Any {
                    self.emit_unbox_any(&Type::Int, &raw_idx_val, index.span, out)?
                } else if idx_ty == Type::BigInt {
                    self.emit_bigint_narrow(&raw_idx_val, out)
                } else if idx_ty == Type::Int {
                    raw_idx_val
                } else {
                    return Err(Diagnostic::new(
                        format!("array index must be `int`, found `{}`", idx_ty.name()),
                        index.span,
                    ));
                };

                let eff_idx = if *elem_ty == Type::Any {
                    // AX-022: the two decorators apply independently here — `negative_index(False)`
                    // drops the wraparound select, `boundscheck(False)` drops the compare+branch.
                    self.used_bounds_fail = true;
                    let len = self.next_tmp();
                    let _ = writeln!(out, "  {len} = extractvalue %ArchxVec {vec_val}, 0");
                    let eff = if self.cur_safety.negative_index_off.is_some() {
                        idx_val.clone()
                    } else {
                        let neg = self.next_tmp();
                        let _ = writeln!(out, "  {neg} = icmp slt i64 {idx_val}, 0");
                        let adj = self.next_tmp();
                        let _ = writeln!(out, "  {adj} = add i64 {idx_val}, {len}");
                        let eff = self.next_tmp();
                        let _ =
                            writeln!(out, "  {eff} = select i1 {neg}, i64 {adj}, i64 {idx_val}");
                        eff
                    };
                    if self.cur_safety.boundscheck_off.is_none() {
                        let oob = self.next_tmp();
                        let _ = writeln!(out, "  {oob} = icmp uge i64 {eff}, {len}");
                        let oob_lbl = self.fresh_label("aidx.oob");
                        let ok_lbl = self.fresh_label("aidx.ok");
                        self.emit_cond_br(&oob, &oob_lbl, &ok_lbl, out);
                        self.start_block(&oob_lbl, out);
                        if self.is_compat() {
                            self.emit_raise_builtin(crate::exceptions::INDEX_ERROR, "list index out of range", out);
                        } else {
                            let _ = writeln!(out, "  call void @archx_bounds_fail(i64 {idx_val}, i64 {len})");
                            let _ = writeln!(out, "  unreachable");
                        }
                        self.start_block(&ok_lbl, out);
                    } else {
                        self.emit_safety_opt_out_comment(out, "boundscheck", "read-any-index");
                    }
                    eff
                } else {
                    let const_neg = analysis::eval_const_int(index).is_some_and(|c| c < 0);
                    if const_neg && self.cur_safety.negative_index_off.is_none() {
                        self.used_bounds_fail = true;
                        let len = self.next_tmp();
                        let _ = writeln!(out, "  {len} = extractvalue %ArchxVec {vec_val}, 0");
                        let eff = self.next_tmp();
                        let _ = writeln!(out, "  {eff} = add i64 {len}, {idx_val}");
                        let oob = self.next_tmp();
                        let _ = writeln!(out, "  {oob} = icmp uge i64 {eff}, {len}");
                        let oob_lbl = self.fresh_label("nidx.oob");
                        let ok_lbl = self.fresh_label("nidx.ok");
                        self.emit_cond_br(&oob, &oob_lbl, &ok_lbl, out);
                        self.start_block(&oob_lbl, out);
                        if self.is_compat() {
                            self.emit_raise_builtin(crate::exceptions::INDEX_ERROR, "list index out of range", out);
                        } else {
                            let _ = writeln!(out, "  call void @archx_bounds_fail(i64 {idx_val}, i64 {len})");
                            let _ = writeln!(out, "  unreachable");
                        }
                        self.start_block(&ok_lbl, out);
                        eff
                    } else if const_neg {
                        // Wraparound is disabled and a statically-negative index is rejected by
                        // the ordinary constant bounds check.
                        self.emit_bounds_check_if_needed(target, index, &vec_val, &idx_val, out)?;
                        idx_val
                    } else if analysis::eval_const_int(index).is_some() {
                        // A statically-known non-negative index keeps the compile-time bound
                        // error/proof path (and never needs the dynamic wraparound select).
                        if self.cur_safety.negative_index_off.is_some() {
                            self.emit_safety_opt_out_comment(out, "negative_index", "read-index");
                        }
                        self.emit_bounds_check_if_needed(target, index, &vec_val, &idx_val, out)?;
                        idx_val
                    } else if self.bounds_elision_proof(target, index).is_some() {
                        // A proven loop induction variable is non-negative and in range, so no
                        // wraparound select is needed; the check helper records the proof.
                        if self.cur_safety.negative_index_off.is_some() {
                            self.emit_safety_opt_out_comment(out, "negative_index", "read-index");
                        }
                        self.emit_bounds_check_if_needed(target, index, &vec_val, &idx_val, out)?;
                        idx_val
                    } else if self.cur_safety.negative_index_off.is_some() {
                        self.emit_safety_opt_out_comment(out, "negative_index", "read-index");
                        self.emit_bounds_check_if_needed(target, index, &vec_val, &idx_val, out)?;
                        idx_val
                    } else {
                        // Python semantics for a dynamic index on a typed list: a negative index
                        // wraps once by adding the current length before the bounds check.
                        let len = self.next_tmp();
                        let _ = writeln!(out, "  {len} = extractvalue %ArchxVec {vec_val}, 0");
                        let neg = self.next_tmp();
                        let _ = writeln!(out, "  {neg} = icmp slt i64 {idx_val}, 0");
                        let adj = self.next_tmp();
                        let _ = writeln!(out, "  {adj} = add i64 {idx_val}, {len}");
                        let eff = self.next_tmp();
                        let _ = writeln!(out, "  {eff} = select i1 {neg}, i64 {adj}, i64 {idx_val}");
                        if self.cur_safety.boundscheck_off.is_none() {
                            self.used_bounds_fail = true;
                            let oob = self.next_tmp();
                            let _ = writeln!(out, "  {oob} = icmp uge i64 {eff}, {len}");
                            let oob_lbl = self.fresh_label("nidx.oob");
                            let ok_lbl = self.fresh_label("nidx.ok");
                            self.emit_cond_br(&oob, &oob_lbl, &ok_lbl, out);
                            self.start_block(&oob_lbl, out);
                            if self.is_compat() {
                                self.emit_raise_builtin(crate::exceptions::INDEX_ERROR, "list index out of range", out);
                            } else {
                                let _ = writeln!(out, "  call void @archx_bounds_fail(i64 {idx_val}, i64 {len})");
                                let _ = writeln!(out, "  unreachable");
                            }
                            self.start_block(&ok_lbl, out);
                        } else {
                            self.emit_safety_opt_out_comment(out, "boundscheck", "read-typed-index");
                        }
                        eff
                    }
                };

                let data_ptr = self.next_tmp();
                let _ = writeln!(out, "  {data_ptr} = extractvalue %ArchxVec {vec_val}, 2");
                let elem_ptr = self.next_tmp();
                let mem_ty = elem_mem_ir_type(&elem_ty);
                let _ = writeln!(
                    out,
                    "  {elem_ptr} = getelementptr inbounds {mem_ty}, ptr {data_ptr}, i64 {eff_idx}"
                );
                let loaded = self.emit_elem_load(&elem_ty, &elem_ptr, out);
                let safe_loaded = if self.type_needs_drop(&elem_ty)
                    && (*elem_ty == Type::Any
                        || self.stmt_temps.iter().any(|t| t.val == vec_val))
                {
                    let cloned = self.emit_clone_value(&elem_ty, &loaded, out);
                    self.stmt_temps.push(TempDrop {
                        val: cloned.clone(),
                        ty: (*elem_ty).clone(),
                    });
                    cloned
                } else {
                    loaded
                };
                Ok((*elem_ty, safe_loaded))
            }

            ExprKind::Unary { op, expr: inner } => {
                let (ty, val) = self.eval_expr(inner, out)?;
                match op {
                    UnOp::Neg => {
                        if ty == Type::Any {
                            self.mark_runtime_type(&Type::Any);
                            self.used_any_rt = true;
                            self.emit_any_loc(expr.span, out);
                            let reg = self.next_tmp();
                            let _ = writeln!(
                                out,
                                "  {reg} = call fastcc %ArchxAny @archx_any_neg(%ArchxAny {val})"
                            );
                            self.emit_exc_check(expr.span.line, out);
                            self.stmt_temps.push(TempDrop {
                                val: reg.clone(),
                                ty: Type::Any,
                            });
                            return Ok((Type::Any, reg));
                        }
                        if ty == Type::Float {
                            let reg = self.next_tmp();
                            let _ = writeln!(out, "  {reg} = fneg double {val}");
                            return Ok((Type::Float, reg));
                        }
                        if ty == Type::BigInt {
                            self.used_bigint = true;
                            let reg = self.next_tmp();
                            let _ = writeln!(
                                out,
                                "  {reg} = call fastcc %ArchxBig @archx_bigint_neg(%ArchxBig {val})"
                            );
                            self.stmt_temps.push(TempDrop {
                                val: reg.clone(),
                                ty: Type::BigInt,
                            });
                            return Ok((Type::BigInt, reg));
                        }
                        if ty != Type::Int {
                            return Err(Diagnostic::new(
                                "unary `-` requires an `int` or `float` operand",
                                expr.span,
                            ));
                        }
                        // `-x` overflows for exactly one input: `x = i64::MIN`. Route through
                        // `ssub.with.overflow(0, x)` so it traps like every other overflow
                        // instead of silently wrapping to `i64::MIN` again.
                        self.used_int_overflow_fail = true;
                        let pair = self.next_tmp();
                        let _ = writeln!(
                            out,
                            "  {pair} = call {{ i64, i1 }} @llvm.ssub.with.overflow.i64(i64 0, i64 {val})"
                        );
                        let reg = self.next_tmp();
                        let _ = writeln!(out, "  {reg} = extractvalue {{ i64, i1 }} {pair}, 0");
                        let ovf = self.next_tmp();
                        let _ = writeln!(out, "  {ovf} = extractvalue {{ i64, i1 }} {pair}, 1");
                        let bad_lbl = self.fresh_label("overflow.neg");
                        let ok_lbl = self.fresh_label("overflow.ok");
                        self.emit_cond_br(&ovf, &bad_lbl, &ok_lbl, out);
                        self.start_block(&bad_lbl, out);
                        if self.is_compat() {
                            self.emit_raise_builtin(crate::exceptions::OVERFLOW_ERROR, "integer overflow", out);
                        } else {
                            let _ = writeln!(out, "  call void @archx_int_overflow_fail()");
                            let _ = writeln!(out, "  unreachable");
                            self.terminated = true;
                        }
                        self.start_block(&ok_lbl, out);
                        Ok((Type::Int, reg))
                    }
                    UnOp::BitNot => {
                        if ty == Type::Any {
                            self.mark_runtime_type(&Type::Any);
                            self.used_any_rt = true;
                            self.emit_any_loc(expr.span, out);
                            let reg = self.next_tmp();
                            let _ = writeln!(
                                out,
                                "  {reg} = call fastcc %ArchxAny @archx_any_bitnot(%ArchxAny {val})"
                            );
                            self.emit_exc_check(expr.span.line, out);
                            self.stmt_temps.push(TempDrop {
                                val: reg.clone(),
                                ty: Type::Any,
                            });
                            return Ok((Type::Any, reg));
                        }
                        if ty != Type::Int {
                            return Err(Diagnostic::new(
                                "unary `~` requires an `int` operand",
                                expr.span,
                            ));
                        }
                        let reg = self.next_tmp();
                        let _ = writeln!(out, "  {reg} = xor i64 {val}, -1");
                        Ok((Type::Int, reg))
                    }
                    UnOp::Not => {
                        if ty == Type::Any {
                            self.mark_runtime_type(&Type::Any);
                            self.used_any_rt = true;
                            let tv = self.next_tmp();
                            let _ = writeln!(
                                out,
                                "  {tv} = call fastcc i1 @archx_any_truthy(%ArchxAny {val})"
                            );
                            let reg = self.next_tmp();
                            let _ = writeln!(out, "  {reg} = xor i1 {tv}, true");
                            return Ok((Type::Bool, reg));
                        }
                        if ty != Type::Bool {
                            return Err(Diagnostic::new(
                                "`not` requires a `bool` operand",
                                expr.span,
                            ));
                        }
                        let reg = self.next_tmp();
                        let _ = writeln!(out, "  {reg} = xor i1 {val}, true");
                        Ok((Type::Bool, reg))
                    }
                }
            }

            ExprKind::Binary { op, lhs, rhs } => self.gen_binary(*op, lhs, rhs, expr.span, out),

            // `a < b < c`: evaluate `b` once, and short-circuit on the first false comparison.
            // The last entry of the vector is `(last_operand, placeholder_op)`.
            ExprKind::CompareChain(operands) => {
                self.gen_compare_chain(operands, expr.span, out)
            }

            ExprKind::PercentFormat { template, args } => {
                self.gen_percent_format(template, args, expr.span, out)
            }

            ExprKind::Call { name, args } => {
                // AX-048: `Ok(v)` / `Err(e)` read their full `Result[T, E]` type from context.
                if matches!(name.as_str(), "Ok" | "Err")
                    && self.lookup_var(name).is_none()
                    && !self.sigs.contains_key(name)
                {
                    return self.gen_result_construct(
                        name == "Ok",
                        args,
                        expected,
                        None,
                        expr.span,
                        out,
                    );
                }
                if args.is_empty()
                    && self.lookup_var(name).is_none()
                    && !self.sigs.contains_key(name)
                {
                    match name.as_str() {
                        "set" => return self.eval_set_lit(&[], expected, expr.span, out),
                        "dict" => return self.eval_dict_lit(&[], expected, expr.span, out),
                        "list" => return self.eval_array_lit(&[], expected, expr.span, out),
                        "tuple" => return self.eval_tuple_lit(&[], expected, expr.span, out),
                        _ => {}
                    }
                }
                self.gen_call(name, args, expr.span, out)
            }
        }
    }

    pub(super) fn load_soa_struct_at(
        &mut self,
        struct_name: &str,
        planes: &[(Type, String)],
        idx_val: &str,
        out: &mut String,
    ) -> String {
        let mut agg = "poison".to_string();
        for (k, (fty, p_ptr)) in planes.iter().enumerate() {
            let mem_ty = elem_mem_ir_type(fty);
            let ep = self.next_tmp();
            let _ = writeln!(
                out,
                "  {ep} = getelementptr inbounds {mem_ty}, ptr {p_ptr}, i64 {idx_val}"
            );
            let fv = self.emit_elem_load(fty, &ep, out);
            let next_agg = self.next_tmp();
            let _ = writeln!(
                out,
                "  {next_agg} = insertvalue %ArchxStruct_{struct_name} {agg}, {} {fv}, {k}",
                ir_type(fty)
            );
            agg = next_agg;
        }
        agg
    }

    pub(super) fn gen_if_expr(
        &mut self,
        then_expr: &Expr,
        cond: &Expr,
        else_expr: &Expr,
        expected: Option<&Type>,
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        let narrowing = self.detect_optional_narrowing(cond);
        let mark = self.stmt_temps.len();
        let cond_val = self.eval_cond_bool(cond, "conditional expression", out)?;
        self.flush_stmt_temps_from(mark, out);

        let then_lbl = self.fresh_label("ifexpr.then");
        let else_lbl = self.fresh_label("ifexpr.else");
        let merge_lbl = self.fresh_label("ifexpr.merge");

        // Promote `x if cond else None` / `None if cond else x` to stack `Type::Optional(T)`:
        let promote_to_opt = expected.is_none()
            && (matches!(&then_expr.kind, ExprKind::NoneLit)
                ^ matches!(&else_expr.kind, ExprKind::NoneLit));

        self.emit_cond_br(&cond_val, &then_lbl, &else_lbl, out);

        if promote_to_opt && matches!(&then_expr.kind, ExprKind::NoneLit) {
            self.start_block(&else_lbl, out);
            let mark_e = self.stmt_temps.len();
            let (else_ty, raw_else) = self.eval_expr(else_expr, out)?;
            if else_ty == Type::Void {
                return Err(Diagnostic::new(
                    "conditional expression branches must produce a value",
                    else_expr.span,
                ));
            }
            let res_ty = match &else_ty {
                Type::Optional(_) | Type::Any => else_ty.clone(),
                other => Type::Optional(Box::new(other.clone())),
            };
            let needs_drop = self.type_needs_drop(&res_ty);
            let else_wrapped = if res_ty == else_ty {
                raw_else
            } else {
                self.wrap_optional_some(&else_ty, &raw_else, out).1
            };
            let else_owned = if needs_drop {
                if self.claim_stmt_temp(&else_wrapped) {
                    else_wrapped
                } else {
                    self.emit_clone_value(&res_ty, &else_wrapped, out)
                }
            } else {
                else_wrapped
            };
            self.flush_stmt_temps_from(mark_e, out);
            let slot = self.next_slot("ifexpr.res");
            let ty_ir = ir_type(&res_ty);
            let align = ir_align(&res_ty);
            let _ = writeln!(self.allocas, "  {slot} = alloca {ty_ir}, align {align}");
            let _ = writeln!(out, "  store {ty_ir} {else_owned}, ptr {slot}, align {align}");
            self.emit_br(&merge_lbl, out);

            self.start_block(&then_lbl, out);
            let _ = writeln!(out, "  store {ty_ir} zeroinitializer, ptr {slot}, align {align}");
            self.emit_br(&merge_lbl, out);

            self.start_block(&merge_lbl, out);
            let res = self.next_tmp();
            let _ = writeln!(out, "  {res} = load {ty_ir}, ptr {slot}, align {align}");
            if needs_drop {
                self.stmt_temps.push(TempDrop {
                    val: res.clone(),
                    ty: res_ty.clone(),
                });
            }
            return Ok((res_ty, res));
        }

        self.start_block(&then_lbl, out);
        self.push_scope();
        if let Some((ref nvar, NarrowingKind::SomeInThen)) = narrowing {
            self.scopes
                .last_mut()
                .unwrap()
                .narrowed_optionals
                .insert(nvar.clone());
        }
        let mark_t = self.stmt_temps.len();
        let res_then = self.eval_expr_typed(then_expr, expected, out);
        self.pop_scope_with_drops(out);
        let (raw_then_ty, mut raw_then) = res_then?;
        if raw_then_ty == Type::Void {
            return Err(Diagnostic::new(
                "conditional expression branches must produce a value",
                then_expr.span,
            ));
        }
        let then_ty = if promote_to_opt
            && matches!(&else_expr.kind, ExprKind::NoneLit)
            && !matches!(&raw_then_ty, Type::Optional(_) | Type::Any)
        {
            let (oty, oval) = self.wrap_optional_some(&raw_then_ty, &raw_then, out);
            raw_then = oval;
            oty
        } else {
            raw_then_ty
        };
        let needs_drop = self.type_needs_drop(&then_ty);
        let then_owned = if needs_drop {
            if self.claim_stmt_temp(&raw_then) {
                raw_then
            } else {
                self.emit_clone_value(&then_ty, &raw_then, out)
            }
        } else {
            raw_then
        };
        self.flush_stmt_temps_from(mark_t, out);
        let slot = self.next_slot("ifexpr.res");
        let ty_ir = ir_type(&then_ty);
        let align = ir_align(&then_ty);
        let _ = writeln!(self.allocas, "  {slot} = alloca {ty_ir}, align {align}");
        let _ = writeln!(out, "  store {ty_ir} {then_owned}, ptr {slot}, align {align}");
        self.emit_br(&merge_lbl, out);

        self.start_block(&else_lbl, out);
        self.push_scope();
        if let Some((ref nvar, NarrowingKind::NoneInThen)) = narrowing {
            self.scopes
                .last_mut()
                .unwrap()
                .narrowed_optionals
                .insert(nvar.clone());
        }
        let mark_e = self.stmt_temps.len();
        let res_else = self.eval_expr_typed(else_expr, Some(&then_ty), out);
        self.pop_scope_with_drops(out);
        let (else_ty, raw_else) = res_else?;
        if else_ty != then_ty {
            return Err(Diagnostic::new(
                format!(
                    "conditional expression branches have incompatible types `{}` and `{}`",
                    then_ty.name(),
                    else_ty.name()
                ),
                span,
            ));
        }
        let else_owned = if needs_drop {
            if self.claim_stmt_temp(&raw_else) {
                raw_else
            } else {
                self.emit_clone_value(&then_ty, &raw_else, out)
            }
        } else {
            raw_else
        };
        self.flush_stmt_temps_from(mark_e, out);
        let _ = writeln!(out, "  store {ty_ir} {else_owned}, ptr {slot}, align {align}");
        self.emit_br(&merge_lbl, out);

        self.start_block(&merge_lbl, out);
        let res = self.next_tmp();
        let _ = writeln!(out, "  {res} = load {ty_ir}, ptr {slot}, align {align}");
        if needs_drop {
            self.stmt_temps.push(TempDrop {
                val: res.clone(),
                ty: then_ty.clone(),
            });
        }
        Ok((then_ty, res))
    }

    /// `"%d items" % n` / `"%s=%d" % (name, n)` — Python's printf-style formatting.
    ///
    /// The template must be a literal, so each conversion lowers to the same
    /// `emit_value_to_str_spec` path an f-string uses. Supported: `%s %d %i %f %F %e %E %g %G
    /// %x %X %o %b %%`, with an optional `-`/`0` flag, width and `.precision`.
    fn gen_percent_format(
        &mut self,
        template: &str,
        args: &Expr,
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        // Either a single value or a tuple of values, one per conversion.
        let arg_exprs: Vec<Expr> = match &args.kind {
            ExprKind::TupleLit(es) => es.clone(),
            _ => vec![args.clone()],
        };

        // 1. Split the template into an ordered list of literal and conversion segments.
        enum Seg {
            Lit(String),
            Val(Expr, String),
        }
        let mut segs: Vec<Seg> = Vec::new();
        let mut literal = String::new();
        let chars: Vec<char> = template.chars().collect();
        let mut i = 0usize;
        let mut next = 0usize;

        while i < chars.len() {
            if chars[i] != '%' {
                literal.push(chars[i]);
                i += 1;
                continue;
            }
            if chars.get(i + 1) == Some(&'%') {
                literal.push('%');
                i += 2;
                continue;
            }
            i += 1;
            let (mut minus, mut zero) = (false, false);
            while i < chars.len() && matches!(chars[i], '-' | '0' | '+' | ' ') {
                match chars[i] {
                    '-' => minus = true,
                    '0' => zero = true,
                    _ => {}
                }
                i += 1;
            }
            let mut width_s = String::new();
            while i < chars.len() && chars[i].is_ascii_digit() {
                width_s.push(chars[i]);
                i += 1;
            }
            let mut prec: Option<i64> = None;
            if chars.get(i) == Some(&'.') {
                i += 1;
                let mut p = String::new();
                while i < chars.len() && chars[i].is_ascii_digit() {
                    p.push(chars[i]);
                    i += 1;
                }
                prec = p.parse::<i64>().ok();
            }
            let Some(&conv) = chars.get(i) else {
                return Err(Diagnostic::new("`%` format ends with a dangling `%`", span));
            };
            i += 1;
            let conv_ty = match conv {
                's' | 'r' => None,
                'd' | 'i' => Some('d'),
                'f' | 'F' | 'e' | 'E' | 'g' | 'G' | 'x' | 'X' | 'o' | 'b' => Some(conv),
                other => {
                    return Err(Diagnostic::new(
                        format!("unsupported `%` conversion `%{other}`"),
                        span,
                    ))
                }
            };
            if next >= arg_exprs.len() {
                return Err(Diagnostic::new(
                    format!(
                        "`%` format has more conversions than arguments ({} given)",
                        arg_exprs.len()
                    ),
                    span,
                ));
            }
            let arg = arg_exprs[next].clone();
            next += 1;

            let mut spec = String::new();
            if let Some(w) = width_s.parse::<i64>().ok().filter(|w| *w > 0) {
                spec.push(if minus {
                    '<'
                } else if zero {
                    '0'
                } else {
                    '>'
                });
                spec.push_str(&w.to_string());
            }
            if let Some(p) = prec {
                spec.push('.');
                spec.push_str(&p.to_string());
            }
            if let Some(c) = conv_ty {
                spec.push(c);
            }
            if !literal.is_empty() {
                segs.push(Seg::Lit(std::mem::take(&mut literal)));
            }
            segs.push(Seg::Val(arg, spec));
        }
        if !literal.is_empty() {
            segs.push(Seg::Lit(literal));
        }

        // 2. Evaluate in document order and concatenate.
        let mut acc: Option<String> = None;
        for seg in segs {
            let piece = match seg {
                Seg::Lit(text) => {
                    let lit_expr = Expr {
                        kind: ExprKind::Str(text),
                        origin: crate::ast::NodeOrigin::new(self.dialect, span),
                    };
                    self.eval_expr(&lit_expr, out)?.1
                }
                Seg::Val(arg, spec) => {
                    let (aty, aval) = self.eval_expr(&arg, out)?;
                    if spec.is_empty() {
                        self.emit_value_to_str(&aty, &aval, arg.span, out)?
                    } else {
                        self.emit_value_to_str_spec(&aty, &aval, &spec, arg.span, out)?
                    }
                }
            };
            acc = Some(match acc.take() {
                None => piece,
                Some(prev) => self.emit_str_concat_call(&prev, &piece, out),
            });
        }

        let raw = acc.unwrap_or_else(|| "{ i64 0, i64 0 }".to_string());
        self.used_str_concat = true;
        let reg = self.alloc_region_arg();
        let res = self.next_tmp();
        let _ = writeln!(
            out,
            "  {res} = call fastcc %ArchxStr @archx_str_concat(%ArchxStr {{ i64 0, i64 0 }}, %ArchxStr {raw}, ptr {reg})"
        );
        self.stmt_temps.push(TempDrop {
            val: res.clone(),
            ty: Type::Str,
        });
        Ok((Type::Str, res))
    }

}

pub(super) fn pack_sso_str_words(bytes: &[u8]) -> (i64, i64) {
    debug_assert!(bytes.len() <= 12);
    let mut buf = [0u8; 16];
    let len32 = (bytes.len() as u32).to_le_bytes();
    buf[0..4].copy_from_slice(&len32);
    buf[4..4 + bytes.len()].copy_from_slice(bytes);
    let w0 = i64::from_le_bytes(buf[0..8].try_into().unwrap());
    let w1 = i64::from_le_bytes(buf[8..16].try_into().unwrap());
    (w0, w1)
}

pub(super) fn pack_long_str_w0(bytes: &[u8]) -> i64 {
    debug_assert!(bytes.len() > 12);
    let mut buf = [0u8; 8];
    let len32 = (bytes.len() as u32).to_le_bytes();
    buf[0..4].copy_from_slice(&len32);
    buf[4..8].copy_from_slice(&bytes[0..4]);
    i64::from_le_bytes(buf)
}
