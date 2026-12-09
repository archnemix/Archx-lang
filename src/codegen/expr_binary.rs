//! Binary operators: comparison chains, `gen_binary` dispatch, `in`/`not in`, numeric
//! coercion, equality, string/list concatenation, float and checked-integer arithmetic
//! (including the unrolled i64 pow), and short-circuit `and`/`or`.
use std::fmt::Write as _;

use crate::ast::*;
use crate::diag::{Diagnostic, Result, Span};

use super::*;

impl Codegen {
    /// Emit a chained comparison (`a < b < c`, `a == b == c`).
    ///
    /// Python semantics: the links are evaluated left to right and evaluation stops at the first
    /// one that is false. Each link stores its result in a slot, so the join block needs no `phi`:
    ///
    /// ```text
    ///   store i1 <cmp0>, ptr %slot ; br i1 <cmp0>, %l1, %end
    /// l1: store i1 <cmp1>, ptr %slot ; br i1 <cmp1>, %l2, %end
    /// end: %res = load i1, ptr %slot
    /// ```
    ///
    /// Every link is compiled through `gen_binary`, so mixed `int`/`float`, `str` and `any`
    /// comparison rules stay in exactly one place. (Operands are re-evaluated per link, which is
    /// pure-but-redundant for calls such as `f() < g() < h()`; the values are identical because
    /// Archx has no `global`-mutable state at expression level.)
    pub(super) fn gen_compare_chain(
        &mut self,
        operands: &[(Box<Expr>, BinOp)],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        let result_slot = self.next_slot("chain.res");
        let _ = writeln!(self.allocas, "  {result_slot} = alloca i1, align 8");
        let end_lbl = self.fresh_label("chain.end");
        let n_links = operands.len() - 1;

        for i in 0..operands.len() - 1 {
            let lhs = &operands[i].0;
            let op = operands[i].1;
            let rhs = &operands[i + 1].0;
            let (ty, val) = self.gen_binary(op, lhs, rhs, span, out)?;
            if ty != Type::Bool {
                return Err(Diagnostic::new("comparison must produce a `bool`", span));
            }
            let _ = writeln!(out, "  store i1 {val}, ptr {result_slot}, align 8");
            if i + 1 == n_links {
                self.emit_br(&end_lbl, out);
            } else {
                let next_lbl = self.fresh_label("chain.next");
                self.emit_cond_br(&val, &next_lbl, &end_lbl, out);
                self.start_block(&next_lbl, out);
            }
        }

        self.start_block(&end_lbl, out);
        let res = self.next_tmp();
        let _ = writeln!(out, "  {res} = load i1, ptr {result_slot}, align 8");
        Ok((Type::Bool, res))
    }

    pub(super) fn gen_binary(
        &mut self,
        op: BinOp,
        lhs: &Expr,
        rhs: &Expr,
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if matches!(op, BinOp::And | BinOp::Or) {
            return self.gen_short_circuit(op, lhs, rhs, span, out);
        }

        if matches!(op, BinOp::In | BinOp::NotIn) {
            let (rhs_ty, rhs_val) = self.eval_expr(rhs, out)?;
            match &rhs_ty {
                Type::Dict(k_ty, _) | Type::Set(k_ty) => {
                    return self.eval_dict_or_set_contains(
                        k_ty,
                        &rhs_val,
                        lhs,
                        op == BinOp::NotIn,
                        out,
                    );
                }
                Type::Any => {
                    let la = self.eval_expr_as_any(lhs, out)?;
                    self.used_any_rt = true;
                    let fnd = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {fnd} = call fastcc i1 @archx_any_in(%ArchxAny {la}, %ArchxAny {rhs_val})"
                    );
                    if op == BinOp::In {
                        return Ok((Type::Bool, fnd));
                    }
                    let inv = self.next_tmp();
                    let _ = writeln!(out, "  {inv} = xor i1 {fnd}, true");
                    return Ok((Type::Bool, inv));
                }
                _ => {
                    let (lhs_ty, lhs_val) = self.eval_expr(lhs, out)?;
                    let found =
                        self.gen_in_operator(&lhs_ty, &lhs_val, &rhs_ty, &rhs_val, span, out)?;
                    if op == BinOp::In {
                        return Ok((Type::Bool, found));
                    }
                    let inv = self.next_tmp();
                    let _ = writeln!(out, "  {inv} = xor i1 {found}, true");
                    return Ok((Type::Bool, inv));
                }
            }
        }

        if matches!(&lhs.kind, ExprKind::NoneLit) && !matches!(&rhs.kind, ExprKind::NoneLit) {
            if let Some(res) = self.eval_optional_none_cmp(op, rhs, out)? {
                return Ok(res);
            }
        } else if matches!(&rhs.kind, ExprKind::NoneLit) && !matches!(&lhs.kind, ExprKind::NoneLit)
        {
            if let Some(res) = self.eval_optional_none_cmp(op, lhs, out)? {
                return Ok(res);
            }
        }
        if matches!(&lhs.kind, ExprKind::NoneLit) || matches!(&rhs.kind, ExprKind::NoneLit) {
            return self.eval_any_binary(op, lhs, rhs, out);
        }

        let (lhs_ty, lhs_val) = self.eval_expr(lhs, out)?;
        let (rhs_ty, rhs_val) = self.eval_expr(rhs, out)?;

        if lhs_ty == Type::Any || rhs_ty == Type::Any {
            let la = if lhs_ty == Type::Any {
                lhs_val
            } else {
                let b = self.emit_box_any_owned(&lhs_ty, &lhs_val, lhs.span, out)?;
                self.stmt_temps.push(TempDrop {
                    val: b.clone(),
                    ty: Type::Any,
                });
                b
            };
            let ra = if rhs_ty == Type::Any {
                rhs_val
            } else {
                let b = self.emit_box_any_owned(&rhs_ty, &rhs_val, rhs.span, out)?;
                self.stmt_temps.push(TempDrop {
                    val: b.clone(),
                    ty: Type::Any,
                });
                b
            };
            self.mark_runtime_type(&Type::Any);
            self.used_any_rt = true;
            return match op {
                // AX-023: comparisons and plain arithmetic get a guarded monomorphic fast path;
                // a tag miss deopts to the generic runtime helper, which defines the semantics.
                BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Gt | BinOp::Le | BinOp::Ge => Ok(self
                    .gen_any_cmp_guarded(op, &la, &ra, out)
                    .expect("comparison ops always have a guarded form")),
                _ => {
                    if let Some((ty, fast)) = self.gen_any_arith_guarded(op, &la, &ra, out) {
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
                    let res = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {res} = call fastcc %ArchxAny @archx_any_binop(%ArchxAny {la}, %ArchxAny {ra}, i64 {code}, ptr {rarg})"
                    );
                    self.stmt_temps.push(TempDrop {
                        val: res.clone(),
                        ty: Type::Any,
                    });
                    Ok((Type::Any, res))
                }
            };
        }

        match op {
            BinOp::Add if lhs_ty == Type::Str && rhs_ty == Type::Str => {
                let res = self.emit_str_concat_call(&lhs_val, &rhs_val, out);
                Ok((Type::Str, res))
            }

            // AX-027: `[2**100] + [2]` — the int side widens element-wise into the tagged
            // bigint form, so a grown-int list concatenates with a machine-int list.
            BinOp::Add
                if matches!(&lhs_ty, Type::Array(e) if **e == Type::BigInt)
                    && matches!(&rhs_ty, Type::Array(e) if **e == Type::Int) =>
            {
                let widened = self.emit_list_int_to_bigint(&rhs_val, out);
                let res = self.emit_list_concat(&Type::BigInt, &lhs_val, &widened, out);
                Ok((Type::Array(Box::new(Type::BigInt)), res))
            }

            BinOp::Add
                if matches!(&lhs_ty, Type::Array(e) if **e == Type::Int)
                    && matches!(&rhs_ty, Type::Array(e) if **e == Type::BigInt) =>
            {
                let widened = self.emit_list_int_to_bigint(&lhs_val, out);
                let res = self.emit_list_concat(&Type::BigInt, &widened, &rhs_val, out);
                Ok((Type::Array(Box::new(Type::BigInt)), res))
            }

            BinOp::Add if lhs_ty.is_array() && lhs_ty == rhs_ty => {
                let Type::Array(elem_ty) = lhs_ty else {
                    unreachable!()
                };
                let res = self.emit_list_concat(&elem_ty, &lhs_val, &rhs_val, out);
                Ok((Type::Array(elem_ty), res))
            }

            BinOp::Mul
                if (lhs_ty == Type::Str && rhs_ty == Type::Int)
                    || (lhs_ty == Type::Int && rhs_ty == Type::Str) =>
            {
                let (sval, nval) = if lhs_ty == Type::Str {
                    (&lhs_val, &rhs_val)
                } else {
                    (&rhs_val, &lhs_val)
                };
                self.used_str_repeat = true;
                let reg_arg = self.active_region_arg();
                let res = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {res} = call fastcc %ArchxStr @archx_str_repeat(%ArchxStr {sval}, i64 {nval}, ptr {reg_arg})"
                );
                self.stmt_temps.push(TempDrop {
                    val: res.clone(),
                    ty: Type::Str,
                });
                Ok((Type::Str, res))
            }

            BinOp::In | BinOp::NotIn => {
                let found = self.gen_in_operator(&lhs_ty, &lhs_val, &rhs_ty, &rhs_val, span, out)?;
                if op == BinOp::In {
                    Ok((Type::Bool, found))
                } else {
                    let inv = self.next_tmp();
                    let _ = writeln!(out, "  {inv} = xor i1 {found}, true");
                    Ok((Type::Bool, inv))
                }
            }

            BinOp::Add
            | BinOp::Sub
            | BinOp::Mul
            | BinOp::Div
            | BinOp::FloorDiv
            | BinOp::Pow
            | BinOp::Mod => {
                if lhs_ty == Type::Float && rhs_ty == Type::Float {
                    let val = self.emit_float_arith(op, &lhs_val, &rhs_val, out);
                    return Ok((Type::Float, val));
                }
                // Set algebra: `a | b`, `a & b`, `a - b`, `a ^ b` build a fresh set.
                if let (Type::Set(ea), Type::Set(eb)) = (&lhs_ty, &rhs_ty) {
                    if ea != eb {
                        return Err(Diagnostic::new(
                            format!(
                                "set operator `{}` requires matching element types, found `{}` and `{}`",
                                op.symbol(),
                                lhs_ty.name(),
                                rhs_ty.name()
                            ),
                            span,
                        ));
                    }
                    let method = match op {
                        BinOp::BitOr => "union",
                        BinOp::BitAnd => "intersection",
                        BinOp::Sub => "difference",
                        BinOp::BitXor => "symmetric_difference",
                        _ => {
                            return Err(Diagnostic::new(
                                format!(
                                    "operator `{}` is not defined for sets (use `+` to concatenate lists)",
                                    op.symbol()
                                ),
                                span,
                            ))
                        }
                    };
                    let ea = ea.clone();
                    return self.emit_set_algebra(&ea, &lhs_val, &rhs_val, method, out);
                }

                // `x ** -k` parses as `x ** (-k)`: a unary negation is its own expression, so the
                // literal check has to look at the AST node, not at the folded SSA name.
                let rhs_is_neg_lit = match &rhs.kind {
                    ExprKind::Unary {
                        op: UnOp::Neg,
                        expr: inner,
                    } => matches!(inner.kind, ExprKind::Int(_)),
                    _ => self.neg_int_literal(&rhs_val),
                };
                if op == BinOp::Pow
                    && lhs_ty == Type::Int
                    && rhs_ty == Type::Int
                    && rhs_is_neg_lit
                {
                    // `int ** negative int` is a float in Python (`2 ** -1 == 0.5`).
                    let lb = self.next_tmp();
                    let _ = writeln!(out, "  {lb} = sitofp i64 {lhs_val} to double");
                    self.used_pow_f64 = true;
                    let ex = self.next_tmp();
                    let _ = writeln!(out, "  {ex} = sitofp i64 {rhs_val} to double");
                    let r = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {r} = call double @llvm.pow.f64(double {lb}, double {ex})"
                    );
                    return Ok((Type::Float, r));
                }
                // Compat bigint growth (AX-027): a `big int` operand — or `int ** int` under the
                // BigIntGrowth rule — evaluates in the arbitrary-precision domain. The negative
                // literal exponent case above already selected the float path, matching CPython.
                let bigint_pow_growth = op == BinOp::Pow
                    && lhs_ty == Type::Int
                    && rhs_ty == Type::Int
                    && self.dialect.bigint_growth();
                if lhs_ty == Type::BigInt || rhs_ty == Type::BigInt || bigint_pow_growth {
                    return self.emit_bigint_arith(
                        op, &lhs_ty, &lhs_val, &rhs_ty, &rhs_val, span, out,
                    );
                }
                // Python's `/` is *true* division: `7 / 2` is `3.5`, never `3`. `//` is the
                // truncating/flooring operator, so `int / int` widens to `float` here.
                if op == BinOp::Div && lhs_ty == Type::Int && rhs_ty == Type::Int {
                    let val = self.emit_int_true_div(&lhs_val, &rhs_val, out);
                    return Ok((Type::Float, val));
                }
                // Mixed `int`/`float`: Python widens the integer operand and yields a float.
                if let Some((l, r)) =
                    self.coerce_numeric_pair(&lhs_ty, &rhs_ty, &lhs_val, &rhs_val, out)
                {
                    let val = self.emit_float_arith(op, &l, &r, out);
                    return Ok((Type::Float, val));
                }
                if op == BinOp::Sub {
                    if let (Type::Set(ea), Type::Set(eb)) = (&lhs_ty, &rhs_ty) {
                        if ea == eb {
                            let ea = ea.clone();
                            return self.emit_set_algebra(
                                &ea, &lhs_val, &rhs_val, "difference", out,
                            );
                        }
                    }
                }
                if lhs_ty != Type::Int || rhs_ty != Type::Int {
                    return Err(Diagnostic::new(
                        format!(
                            "operator `{}` requires matching `int` or `float` operands, found `{}` and `{}`",
                            op.symbol(),
                            lhs_ty.name(),
                            rhs_ty.name()
                        ),
                        span,
                    ));
                }

                // Safe overflow elision: when both operands have a *proven* compile-time range
                // (a literal, or a `for` induction variable with a constant upper bound) and the
                // result of `+`/`-`/`*` provably fits in `i64`, the trapping check is dead code —
                // LLVM cannot remove the `*.with.overflow` branch on its own, so emit the plain
                // `nsw` op here. `nsw` is sound because the proof is computed by
                // `prove_int_arith_no_overflow`, right here at the emission point; without a proof
                // this falls through to the normal checked intrinsic. This is what removes the
                // per-iteration overflow branch from scalar loops such as `sum_squares` / primes.
                if matches!(op, BinOp::Add | BinOp::Sub | BinOp::Mul)
                    && self.cur_safety.overflow_assume.is_none()
                    && self.prove_int_arith_no_overflow(op, lhs, rhs)
                {
                    let instr = match op {
                        BinOp::Add => "add",
                        BinOp::Sub => "sub",
                        BinOp::Mul => "mul",
                        _ => unreachable!(),
                    };
                    let res = self.next_tmp();
                    let _ = writeln!(out, "  {res} = {instr} nsw i64 {lhs_val}, {rhs_val}");
                    return Ok((Type::Int, res));
                }

                let val = self.emit_int_arith(op, &lhs_val, &rhs_val, out);
                Ok((Type::Int, val))
            }

            // Bitwise operators are integer-only in Python (`1.0 & 1` is a TypeError), except
            // that `set` overloads `| & ^ -` for its algebra.
            BinOp::BitAnd | BinOp::BitOr | BinOp::BitXor | BinOp::Shl | BinOp::Shr => {
                if let (Type::Set(ea), Type::Set(eb)) = (&lhs_ty, &rhs_ty) {
                    if ea != eb {
                        return Err(Diagnostic::new(
                            format!(
                                "set operator `{}` requires matching element types, found `{}` and `{}`",
                                op.symbol(),
                                lhs_ty.name(),
                                rhs_ty.name()
                            ),
                            span,
                        ));
                    }
                    let method = match op {
                        BinOp::BitOr => "union",
                        BinOp::BitAnd => "intersection",
                        BinOp::BitXor => "symmetric_difference",
                        _ => {
                            return Err(Diagnostic::new(
                                format!("operator `{}` is not defined for sets", op.symbol()),
                                span,
                            ))
                        }
                    };
                    let ea = ea.clone();
                    return self.emit_set_algebra(&ea, &lhs_val, &rhs_val, method, out);
                }
                // Compat bigint shifts (AX-027): `1 << 64` is 2^64, not a wrapped i64 — the
                // DIALECTS.md example. The count narrows like every machine-word boundary.
                if matches!(op, BinOp::Shl | BinOp::Shr)
                    && self.dialect.bigint_growth()
                    && matches!(lhs_ty, Type::Int | Type::BigInt)
                    && matches!(rhs_ty, Type::Int | Type::BigInt)
                {
                    return self.emit_bigint_shift(
                        op, &lhs_ty, &lhs_val, &rhs_ty, &rhs_val, span, out,
                    );
                }
                if lhs_ty != Type::Int || rhs_ty != Type::Int {
                    return Err(Diagnostic::new(
                        format!(
                            "operator `{}` requires `int` operands, found `{}` and `{}`",
                            op.symbol(),
                            lhs_ty.name(),
                            rhs_ty.name()
                        ),
                        span,
                    ));
                }
                let instr = match op {
                    BinOp::BitAnd => "and",
                    BinOp::BitOr => "or",
                    BinOp::BitXor => "xor",
                    BinOp::Shl => "shl",
                    BinOp::Shr => "ashr",
                    _ => unreachable!(),
                };
                let val = self.next_tmp();
                if matches!(op, BinOp::Shl | BinOp::Shr) {
                    // Shift counts are masked to 0..63; Python raises on negative counts, but a
                    // masked shift is the established Archx behaviour for `<<`/`>>`.
                    let masked = self.next_tmp();
                    let _ = writeln!(out, "  {masked} = and i64 {rhs_val}, 63");
                    let _ = writeln!(out, "  {val} = {instr} i64 {lhs_val}, {masked}");
                } else {
                    let _ = writeln!(out, "  {val} = {instr} i64 {lhs_val}, {rhs_val}");
                }
                Ok((Type::Int, val))
            }

            BinOp::Eq | BinOp::Ne => {
                let eq_val = self.emit_equality(&lhs_ty, &lhs_val, &rhs_ty, &rhs_val, span, out)?;
                if op == BinOp::Eq {
                    Ok((Type::Bool, eq_val))
                } else {
                    let inv = self.next_tmp();
                    let _ = writeln!(out, "  {inv} = xor i1 {eq_val}, true");
                    Ok((Type::Bool, inv))
                }
            }

            BinOp::Lt | BinOp::Gt | BinOp::Le | BinOp::Ge => {
                // Python compares `str` lexicographically by code unit.
                if lhs_ty == Type::Str && rhs_ty == Type::Str {
                    self.used_str_cmp = true;
                    let c = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {c} = call fastcc i32 @archx_str_cmp(%ArchxStr {lhs_val}, %ArchxStr {rhs_val})"
                    );
                    let reg = self.next_tmp();
                    let pred = match op {
                        BinOp::Lt => "slt",
                        BinOp::Gt => "sgt",
                        BinOp::Le => "sle",
                        BinOp::Ge => "sge",
                        _ => unreachable!(),
                    };
                    let _ = writeln!(out, "  {reg} = icmp {pred} i32 {c}, 0");
                    return Ok((Type::Bool, reg));
                }
                if lhs_ty == Type::Float && rhs_ty == Type::Float {
                    let reg = self.next_tmp();
                    let pred = match op {
                        BinOp::Lt => "olt",
                        BinOp::Gt => "ogt",
                        BinOp::Le => "ole",
                        BinOp::Ge => "oge",
                        _ => unreachable!(),
                    };
                    let _ = writeln!(out, "  {reg} = fcmp {pred} double {lhs_val}, {rhs_val}");
                    return Ok((Type::Bool, reg));
                }
                // Mixed `int`/`float` comparison: widen the integer side.
                if let Some((l, r)) =
                    self.coerce_numeric_pair(&lhs_ty, &rhs_ty, &lhs_val, &rhs_val, out)
                {
                    let pred = match op {
                        BinOp::Lt => "olt",
                        BinOp::Gt => "ogt",
                        BinOp::Le => "ole",
                        BinOp::Ge => "oge",
                        _ => unreachable!(),
                    };
                    let reg = self.next_tmp();
                    let _ = writeln!(out, "  {reg} = fcmp {pred} double {l}, {r}");
                    return Ok((Type::Bool, reg));
                }
                if lhs_ty == Type::BigInt || rhs_ty == Type::BigInt {
                    return self.emit_bigint_order(op, &lhs_ty, &lhs_val, &rhs_ty, &rhs_val, span, out);
                }
                if lhs_ty != Type::Int || rhs_ty != Type::Int {
                    return Err(Diagnostic::new(
                        format!(
                            "operator `{}` requires matching `int` or `float` operands, found `{}` and `{}`",
                            op.symbol(),
                            lhs_ty.name(),
                            rhs_ty.name()
                        ),
                        span,
                    ));
                }

                let reg = self.next_tmp();
                let pred = match op {
                    BinOp::Lt => "slt",
                    BinOp::Gt => "sgt",
                    BinOp::Le => "sle",
                    BinOp::Ge => "sge",
                    _ => unreachable!(),
                };
                let _ = writeln!(out, "  {reg} = icmp {pred} i64 {lhs_val}, {rhs_val}");
                Ok((Type::Bool, reg))
            }

            BinOp::And | BinOp::Or => unreachable!(),
        }
    }

    pub(super) fn gen_in_operator(
        &mut self,
        lhs_ty: &Type,
        lhs_val: &str,
        rhs_ty: &Type,
        rhs_val: &str,
        span: Span,
        out: &mut String,
    ) -> Result<String> {
        if *lhs_ty == Type::Str && *rhs_ty == Type::Str {
            self.used_str_find = true;
            let pos = self.next_tmp();
            let _ = writeln!(
                out,
                "  {pos} = call fastcc i64 @archx_str_find(%ArchxStr {rhs_val}, %ArchxStr {lhs_val})"
            );
            let ok = self.next_tmp();
            let _ = writeln!(out, "  {ok} = icmp sge i64 {pos}, 0");
            return Ok(ok);
        }
        if let Type::Array(elem_ty) = rhs_ty {
            if lhs_ty != elem_ty.as_ref() {
                return Err(Diagnostic::new(
                    format!(
                        "`in` element type `{}` does not match list element type `{}`",
                        lhs_ty.name(),
                        elem_ty.name()
                    ),
                    span,
                ));
            }
            let len_v = self.next_tmp();
            let _ = writeln!(out, "  {len_v} = extractvalue %ArchxVec {rhs_val}, 0");
            let data_p = self.next_tmp();
            let _ = writeln!(out, "  {data_p} = extractvalue %ArchxVec {rhs_val}, 2");

            let islot = self.next_slot("in.idx");
            let rslot = self.next_slot("in.res");
            let _ = writeln!(self.allocas, "  {islot} = alloca i64, align 8");
            let _ = writeln!(self.allocas, "  {rslot} = alloca i1, align 1");
            let _ = writeln!(out, "  store i64 0, ptr {islot}, align 8");
            let _ = writeln!(out, "  store i1 false, ptr {rslot}, align 1");

            let cond_lbl = self.fresh_label("in.cond");
            let body_lbl = self.fresh_label("in.body");
            let hit_lbl = self.fresh_label("in.hit");
            let step_lbl = self.fresh_label("in.step");
            let end_lbl = self.fresh_label("in.end");

            self.emit_br(&cond_lbl, out);
            self.start_block(&cond_lbl, out);
            let cur = self.next_tmp();
            let _ = writeln!(out, "  {cur} = load i64, ptr {islot}, align 8");
            let more = self.next_tmp();
            let _ = writeln!(out, "  {more} = icmp slt i64 {cur}, {len_v}");
            self.emit_cond_br(&more, &body_lbl, &end_lbl, out);

            self.start_block(&body_lbl, out);
            let mem_ty = elem_mem_ir_type(elem_ty);
            let ep = self.next_tmp();
            let _ = writeln!(
                out,
                "  {ep} = getelementptr inbounds {mem_ty}, ptr {data_p}, i64 {cur}"
            );
            let ev = self.emit_elem_load(elem_ty, &ep, out);
            let eq = self.emit_equality(lhs_ty, lhs_val, elem_ty, &ev, span, out)?;
            self.emit_cond_br(&eq, &hit_lbl, &step_lbl, out);

            self.start_block(&hit_lbl, out);
            let _ = writeln!(out, "  store i1 true, ptr {rslot}, align 1");
            self.emit_br(&end_lbl, out);

            self.start_block(&step_lbl, out);
            // The counter is bounded by the list length checked on entry, so it cannot overflow — but
            // no attribute is emitted anyway: `nsw` on a loop exit comparison is exactly the kind of
            // assumed fact that costs correctness when a future change widens the bound (AX-002:
            // never claim a proof that is not written down next to the check that makes it true).
            let nxt = self.next_tmp();
            let _ = writeln!(out, "  {nxt} = add i64 {cur}, 1");
            let _ = writeln!(out, "  store i64 {nxt}, ptr {islot}, align 8");
            self.emit_br(&cond_lbl, out);

            self.start_block(&end_lbl, out);
            let found = self.next_tmp();
            let _ = writeln!(out, "  {found} = load i1, ptr {rslot}, align 1");
            return Ok(found);
        }
        Err(Diagnostic::new(
            format!(
                "`in` requires `str in str` or `elem in list[elem]`, found `{}` and `{}`",
                lhs_ty.name(),
                rhs_ty.name()
            ),
            span,
        ))
    }

    /// Widens a `list[int]` to `list[bigint]`, packing each machine int into the tagged small
    /// form — for `[bigint] + [int]` concatenation (CPython has one `int` type).
    pub(super) fn emit_list_int_to_bigint(&mut self, vec_val: &str, out: &mut String) -> String {
        self.used_bigint = true;
        self.used_vec_type = true;
        self.mark_runtime_type(&Type::BigInt);
        let len = self.next_tmp();
        let _ = writeln!(out, "  {len} = extractvalue %ArchxVec {vec_val}, 0");
        let src = self.next_tmp();
        let _ = writeln!(out, "  {src} = extractvalue %ArchxVec {vec_val}, 2");
        let bytes = self.next_tmp();
        let _ = writeln!(out, "  {bytes} = mul i64 {len}, 16");
        let dst = self.emit_checked_malloc(&bytes, out);
        let i_slot = self.next_slot("widen.i");
        let _ = writeln!(self.allocas, "  {i_slot} = alloca i64, align 8");
        let _ = writeln!(out, "  store i64 0, ptr {i_slot}, align 8");
        let cond = self.fresh_label("widen.cond");
        let body = self.fresh_label("widen.body");
        let done = self.fresh_label("widen.done");
        self.emit_br(&cond, out);
        self.start_block(&cond, out);
        let i0 = self.next_tmp();
        let _ = writeln!(out, "  {i0} = load i64, ptr {i_slot}, align 8");
        let more = self.next_tmp();
        let _ = writeln!(out, "  {more} = icmp slt i64 {i0}, {len}");
        self.emit_cond_br(&more, &body, &done, out);
        self.start_block(&body, out);
        let sp = self.next_tmp();
        let _ = writeln!(out, "  {sp} = getelementptr inbounds i64, ptr {src}, i64 {i0}");
        let v = self.next_tmp();
        let _ = writeln!(out, "  {v} = load i64, ptr {sp}, align 8");
        let packed = self.emit_bigint_pack_i64(&v, out);
        let dp = self.next_tmp();
        let _ = writeln!(out, "  {dp} = getelementptr inbounds %ArchxBig, ptr {dst}, i64 {i0}");
        let _ = writeln!(out, "  store %ArchxBig {packed}, ptr {dp}, align 8");
        let i1 = self.next_tmp();
        let _ = writeln!(out, "  {i1} = add i64 {i0}, 1");
        let _ = writeln!(out, "  store i64 {i1}, ptr {i_slot}, align 8");
        self.emit_br(&cond, out);
        self.start_block(&done, out);
        let vec = self.build_vec_val(&len, &len, &dst, out);
        // The widened copy is an intermediate: the statement teardown frees it after the concat.
        self.stmt_temps.push(TempDrop {
            val: vec.clone(),
            ty: Type::Array(Box::new(Type::BigInt)),
        });
        vec
    }

    /// `base ** exp` for a non-negative `exp`, or `None` when the exact result does not fit in an
    /// `i64`. Wrapping here would let constant folding disagree with the trapping runtime.
    pub(super) fn emit_list_concat(
        &mut self,
        elem_ty: &Type,
        lhs_val: &str,
        rhs_val: &str,
        out: &mut String,
    ) -> String {
        self.used_vec_type = true;
        let len_a = self.next_tmp();
        let _ = writeln!(out, "  {len_a} = extractvalue %ArchxVec {lhs_val}, 0");
        let ptr_a = self.next_tmp();
        let _ = writeln!(out, "  {ptr_a} = extractvalue %ArchxVec {lhs_val}, 2");
        let len_b = self.next_tmp();
        let _ = writeln!(out, "  {len_b} = extractvalue %ArchxVec {rhs_val}, 0");
        let ptr_b = self.next_tmp();
        let _ = writeln!(out, "  {ptr_b} = extractvalue %ArchxVec {rhs_val}, 2");

        let total = self.next_tmp();
        let _ = writeln!(out, "  {total} = add i64 {len_a}, {len_b}");
        self.used_oom_fail = true;
        let bad = self.next_tmp();
        let _ = writeln!(out, "  {bad} = icmp ugt i64 {total}, {MAX_ARRAY_LEN}");
        let bad_lbl = self.fresh_label("lcat.oom");
        let ok_lbl = self.fresh_label("lcat.ok");
        self.emit_cond_br(&bad, &bad_lbl, &ok_lbl, out);
        self.start_block(&bad_lbl, out);
        let _ = writeln!(out, "  call void @archx_oom_fail()");
        let _ = writeln!(out, "  unreachable");
        self.terminated = true;
        self.start_block(&ok_lbl, out);

        let elem_sz = self.emit_elem_sizeof(elem_ty, out);
        let bytes = self.emit_elem_bytes_val_mul(&total, &elem_sz, out);
        let dst = self.emit_checked_malloc(&bytes, out);
        let mem_ty = elem_mem_ir_type(elem_ty);
        let needs_drop = self.type_needs_drop(elem_ty);

        for (src_ptr, src_len, dst_off) in [
            (ptr_a, len_a.clone(), "0".to_string()),
            (ptr_b, len_b, len_a),
        ] {
            let islot = self.next_slot("lcat.i");
            let _ = writeln!(self.allocas, "  {islot} = alloca i64, align 8");
            let _ = writeln!(out, "  store i64 0, ptr {islot}, align 8");
            let cl = self.fresh_label("lcat.cond");
            let bl = self.fresh_label("lcat.body");
            let el = self.fresh_label("lcat.end");
            self.emit_br(&cl, out);
            self.start_block(&cl, out);
            let ci = self.next_tmp();
            let _ = writeln!(out, "  {ci} = load i64, ptr {islot}, align 8");
            let mc = self.next_tmp();
            let _ = writeln!(out, "  {mc} = icmp slt i64 {ci}, {src_len}");
            self.emit_cond_br(&mc, &bl, &el, out);
            self.start_block(&bl, out);
            let sp = self.next_tmp();
            let _ = writeln!(
                out,
                "  {sp} = getelementptr inbounds {mem_ty}, ptr {src_ptr}, i64 {ci}"
            );
            let raw_v = self.emit_elem_load(elem_ty, &sp, out);
            let v = if needs_drop {
                self.emit_clone_value(elem_ty, &raw_v, out)
            } else {
                raw_v
            };
            let di = if dst_off == "0" {
                ci.clone()
            } else {
                let d = self.next_tmp();
                let _ = writeln!(out, "  {d} = add i64 {dst_off}, {ci}");
                d
            };
            let dp = self.next_tmp();
            let _ = writeln!(
                out,
                "  {dp} = getelementptr inbounds {mem_ty}, ptr {dst}, i64 {di}"
            );
            self.emit_elem_store(elem_ty, &v, &dp, out);
            let ni = self.next_tmp();
            let _ = writeln!(out, "  {ni} = add i64 {ci}, 1");
            let _ = writeln!(out, "  store i64 {ni}, ptr {islot}, align 8");
            self.emit_br(&cl, out);
            self.start_block(&el, out);
        }

        let vec = self.build_vec_val(&total, &total, &dst, out);
        let arr_ty = Type::Array(Box::new(elem_ty.clone()));
        self.stmt_temps.push(TempDrop {
            val: vec.clone(),
            ty: arr_ty,
        });
        vec
    }

    /// Python numeric promotion: `int` and `float` mix freely (`1 + 1.5`, `2 < 2.5`, `1 == 1.0`).
    /// Returns the two operands widened to `double` when the pair is `int`/`float`; `None` when
    /// the operands are not a numeric mix and the caller should keep its own diagnostics.
    pub(super) fn coerce_numeric_pair(
        &mut self,
        lhs_ty: &Type,
        rhs_ty: &Type,
        lhs_val: &str,
        rhs_val: &str,
        out: &mut String,
    ) -> Option<(String, String)> {
        let as_double = |cg: &mut Self, ty: &Type, val: &str, out: &mut String| match ty {
            Type::Float => Some(val.to_string()),
            Type::Int => {
                let t = cg.next_tmp();
                let _ = writeln!(out, "  {t} = sitofp i64 {val} to double");
                Some(t)
            }
            _ => None,
        };
        if *lhs_ty == *rhs_ty || (!matches!(lhs_ty, Type::Int | Type::Float))
            || (!matches!(rhs_ty, Type::Int | Type::Float))
        {
            return None;
        }
        let l = as_double(self, lhs_ty, lhs_val, out)?;
        let r = as_double(self, rhs_ty, rhs_val, out)?;
        Some((l, r))
    }

    pub(super) fn emit_equality(
        &mut self,
        lhs_ty: &Type,
        lhs_val: &str,
        rhs_ty: &Type,
        rhs_val: &str,
        span: Span,
        out: &mut String,
    ) -> Result<String> {
        if let Type::Optional(inner) = lhs_ty {
            if **inner == *rhs_ty {
                let (_, wrapped_r) = self.wrap_optional_some(rhs_ty, rhs_val, out);
                return self.emit_structural_eq(lhs_ty, lhs_val, &wrapped_r, span, out);
            }
        }
        if let Type::Optional(inner) = rhs_ty {
            if **inner == *lhs_ty {
                let (_, wrapped_l) = self.wrap_optional_some(lhs_ty, lhs_val, out);
                return self.emit_structural_eq(rhs_ty, &wrapped_l, rhs_val, span, out);
            }
        }
        // `1 == 1.0` is legal Python: the int operand is widened to float first.
        if let Some((pl, pr)) = self.coerce_numeric_pair(lhs_ty, rhs_ty, lhs_val, rhs_val, out) {
            let eq = self.next_tmp();
            let _ = writeln!(out, "  {eq} = fcmp oeq double {pl}, {pr}");
            return Ok(eq);
        }
        // Compat bigint equality (AX-027): compare in the bigint domain; a float side widens
        // both operands to double like CPython's numeric tower.
        if matches!(lhs_ty, Type::BigInt) || matches!(rhs_ty, Type::BigInt) {
            return self.emit_bigint_eq(lhs_ty, lhs_val, rhs_ty, rhs_val, span, out);
        }
        if lhs_ty != rhs_ty {
            return Err(Diagnostic::new(
                format!("cannot compare `{}` and `{}`", lhs_ty.name(), rhs_ty.name()),
                span,
            ));
        }
        match lhs_ty {
            Type::Tuple(_) | Type::Optional(_) | Type::Enum(_) => {
                self.emit_structural_eq(lhs_ty, lhs_val, rhs_val, span, out)
            }
            // Intercepted by the emit_bigint_eq hook above (either side big int).
            Type::BigInt => unreachable!("bigint equality is handled before the same-type dispatch"),
            Type::Int => {
                let reg = self.next_tmp();
                let _ = writeln!(out, "  {reg} = icmp eq i64 {lhs_val}, {rhs_val}");
                Ok(reg)
            }
            Type::Float => {
                let reg = self.next_tmp();
                let _ = writeln!(out, "  {reg} = fcmp oeq double {lhs_val}, {rhs_val}");
                Ok(reg)
            }
            Type::Bool => {
                let reg = self.next_tmp();
                let _ = writeln!(out, "  {reg} = icmp eq i1 {lhs_val}, {rhs_val}");
                Ok(reg)
            }
            Type::Void => Ok("true".to_string()),
            Type::Str => {
                self.used_str_eq = true;
                let reg = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {reg} = call fastcc i1 @archx_str_eq(%ArchxStr {lhs_val}, %ArchxStr {rhs_val})"
                );
                Ok(reg)
            }
            Type::Any => {
                self.mark_runtime_type(&Type::Any);
                self.used_any_rt = true;
                let reg = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {reg} = call fastcc i1 @archx_any_eq(%ArchxAny {lhs_val}, %ArchxAny {rhs_val})"
                );
                Ok(reg)
            }
            Type::Array(_) | Type::Dict(_, _) | Type::Set(_) => {
                let la = self.emit_box_any_owned(lhs_ty, lhs_val, span, out)?;
                let ra = self.emit_box_any_owned(rhs_ty, rhs_val, span, out)?;
                let reg = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {reg} = call fastcc i1 @archx_any_eq(%ArchxAny {la}, %ArchxAny {ra})"
                );
                let _ = writeln!(out, "  call fastcc void @archx_any_drop(%ArchxAny {la})");
                let _ = writeln!(out, "  call fastcc void @archx_any_drop(%ArchxAny {ra})");
                Ok(reg)
            }
            Type::Struct(sname) => {
                let fields = self.structs[sname].clone();
                let mut acc: Option<String> = None;
                for (i, f) in fields.iter().enumerate() {
                    let lf = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {lf} = extractvalue %ArchxStruct_{sname} {lhs_val}, {i}"
                    );
                    let rf = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {rf} = extractvalue %ArchxStruct_{sname} {rhs_val}, {i}"
                    );
                    let feq = self.emit_equality(&f.ty, &lf, &f.ty, &rf, span, out)?;
                    acc = Some(match acc {
                        None => feq,
                        Some(prev) => {
                            let both = self.next_tmp();
                            let _ = writeln!(out, "  {both} = and i1 {prev}, {feq}");
                            both
                        }
                    });
                }
                Ok(acc.unwrap_or_else(|| "true".to_string()))
            }
            Type::GenericInst { .. } => Err(Diagnostic::new(
                format!(
                    "cannot compare generic value of type `{}` (it must be monomorphized)",
                    lhs_ty.name()
                ),
                span,
            )),
        }
    }

    pub(super) fn emit_str_concat_call(&mut self, lhs_val: &str, rhs_val: &str, out: &mut String) -> String {
        self.used_str_concat = true;
        let reg_arg = if !self.region_stack.is_empty() {
            self.func_region_slot.clone().unwrap()
        } else {
            "null".to_string()
        };
        let res = self.next_tmp();
        let _ = writeln!(
            out,
            "  {res} = call fastcc %ArchxStr @archx_str_concat(%ArchxStr {lhs_val}, %ArchxStr {rhs_val}, ptr {reg_arg})"
        );
        self.stmt_temps.push(TempDrop {
            val: res.clone(),
            ty: Type::Str,
        });
        res
    }

    pub(super) fn emit_float_arith(
        &mut self,
        op: BinOp,
        lhs_val: &str,
        rhs_val: &str,
        out: &mut String,
    ) -> String {
        match op {
            BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Mod => {
                if op == BinOp::Mod && self.dialect == crate::dialect::Dialect::Compat {
                    // CPython's float `%` is floor-mod (`-7.0 % 3.0 == 2.0`): correct `frem`
                    // by adding the divisor back when the signs differ and the remainder is
                    // non-zero. (Native keeps plain IEEE `frem` — the documented divergence.)
                    let r0 = self.next_tmp();
                    let _ = writeln!(out, "  {r0} = frem double {lhs_val}, {rhs_val}");
                    let nz = self.next_tmp();
                    let _ = writeln!(out, "  {nz} = fcmp one double {r0}, 0.0");
                    let rsign = self.next_tmp();
                    let _ = writeln!(out, "  {rsign} = fcmp olt double {r0}, 0.0");
                    let bsign = self.next_tmp();
                    let _ = writeln!(out, "  {bsign} = fcmp olt double {rhs_val}, 0.0");
                    let differ = self.next_tmp();
                    let _ = writeln!(out, "  {differ} = xor i1 {rsign}, {bsign}");
                    let need = self.next_tmp();
                    let _ = writeln!(out, "  {need} = and i1 {nz}, {differ}");
                    let adj = self.next_tmp();
                    let _ = writeln!(out, "  {adj} = select i1 {need}, double {rhs_val}, double 0.0");
                    let res = self.next_tmp();
                    let _ = writeln!(out, "  {res} = fadd double {r0}, {adj}");
                    return res;
                }
                let instr = match op {
                    BinOp::Add => "fadd",
                    BinOp::Sub => "fsub",
                    BinOp::Mul => "fmul",
                    BinOp::Div => "fdiv",
                    BinOp::Mod => "frem",
                    _ => unreachable!(),
                };
                let reg = self.next_tmp();
                let _ = writeln!(out, "  {reg} = {instr} double {lhs_val}, {rhs_val}");
                reg
            }
            BinOp::FloorDiv => {
                self.used_floor_f64 = true;
                let q = self.next_tmp();
                let _ = writeln!(out, "  {q} = fdiv double {lhs_val}, {rhs_val}");
                let fl = self.next_tmp();
                let _ = writeln!(out, "  {fl} = call double @llvm.floor.f64(double {q})");
                fl
            }
            BinOp::Pow => {
                self.used_pow_f64 = true;
                let r = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {r} = call double @llvm.pow.f64(double {lhs_val}, double {rhs_val})"
                );
                r
            }
            _ => unreachable!(),
        }
    }

    /// Python `int / int` -> `float` (true division). `sitofp` + `fdiv` is the fast path and is
    /// correctly rounded for magnitudes below 2^53; above that the `sitofp` round-trip loses bits
    /// before the divide sees them, so the remainder is folded back in (`a/b == q + r/b` with
    /// `q = a sdiv b` exact), which is the classic "two-step correctly rounded division".
    pub(super) fn emit_int_true_div(&mut self, lhs_val: &str, rhs_val: &str, out: &mut String) -> String {
        self.used_div_zero_fail = true;
        let dz = self.next_tmp();
        let _ = writeln!(out, "  {dz} = icmp eq i64 {rhs_val}, 0");
        let dz_lbl = self.fresh_label("tdiv.zero");
        let ok_lbl = self.fresh_label("tdiv.ok");
        self.emit_cond_br(&dz, &dz_lbl, &ok_lbl, out);

        self.start_block(&dz_lbl, out);
        let _ = writeln!(out, "  call void @archx_div_zero_fail()");
        let _ = writeln!(out, "  unreachable");
        self.terminated = true;

        self.start_block(&ok_lbl, out);

        // sdiv overflows only for i64::MIN / -1, which is exactly 2^63 — representable as a float.
        let is_min = self.next_tmp();
        let _ = writeln!(out, "  {is_min} = icmp eq i64 {lhs_val}, {}", i64::MIN);
        let is_neg1 = self.next_tmp();
        let _ = writeln!(out, "  {is_neg1} = icmp eq i64 {rhs_val}, -1");
        let ovf = self.next_tmp();
        let _ = writeln!(out, "  {ovf} = and i1 {is_min}, {is_neg1}");
        let safe_rhs = self.next_tmp();
        let _ = writeln!(out, "  {safe_rhs} = select i1 {ovf}, i64 1, i64 {rhs_val}");
        let q = self.next_tmp();
        let _ = writeln!(out, "  {q} = sdiv i64 {lhs_val}, {safe_rhs}");
        let r = self.next_tmp();
        let _ = writeln!(out, "  {r} = srem i64 {lhs_val}, {safe_rhs}");

        let fast = self.next_tmp();
        let _ = writeln!(out, "  {fast} = sitofp i64 {q} to double");
        let fr = self.next_tmp();
        let _ = writeln!(out, "  {fr} = sitofp i64 {r} to double");
        let fd = self.next_tmp();
        let _ = writeln!(out, "  {fd} = sitofp i64 {safe_rhs} to double");
        let frac = self.next_tmp();
        let _ = writeln!(out, "  {frac} = fdiv double {fr}, {fd}");
        let slow = self.next_tmp();
        let _ = writeln!(out, "  {slow} = fadd double {fast}, {frac}");

        // Small magnitudes (both |a| < 2^53) need no correction; use the plain `a / b` there so
        // the common case stays a single `sitofp` pair plus one `fdiv`.
        let cast_l = self.next_tmp();
        let _ = writeln!(out, "  {cast_l} = sitofp i64 {lhs_val} to double");
        let cast_r = self.next_tmp();
        let _ = writeln!(out, "  {cast_r} = sitofp i64 {safe_rhs} to double");
        let plain = self.next_tmp();
        let _ = writeln!(out, "  {plain} = fdiv double {cast_l}, {cast_r}");

        // "Is |value| > 2^53?" decides whether the correction term is needed, but computing |x| by
        // negating is unsafe: `x = i64::MIN` has no positive counterpart, so `sub nsw i64 0, x` is
        // poison — and poison is exactly what LLVM may exploit by deleting the branch that reads it,
        // which would be the wrong answer (`i64::MIN / 3` would lose its correction term). The test
        // below is total instead: it splits on sign and compares against +2^53 and -2^53, so no
        // negation is ever formed and no `nsw` is needed.
        let limit: i64 = 1 << 53;
        let neg_limit: i64 = -limit;
        let lhs_big = self.exceeds_2_53(lhs_val, limit, neg_limit, out);
        let rhs_big = self.exceeds_2_53(&safe_rhs, limit, neg_limit, out);
        let big = self.next_tmp();
        let _ = writeln!(out, "  {big} = or i1 {lhs_big}, {rhs_big}");
        let res = self.next_tmp();
        let _ = writeln!(out, "  {res} = select i1 {big}, double {slow}, double {plain}");
        // i64::MIN / -1 takes the fold above with safe_rhs = 1, where every path reads -2^63;
        // the true quotient is exactly +2^63 (representable as a double), so select it last.
        // 0x43E0000000000000 is the exact double bit pattern of 2^63.
        let fixed = self.next_tmp();
        let _ = writeln!(
            out,
            "  {fixed} = select i1 {ovf}, double 0x43E0000000000000, double {res}"
        );
        fixed
    }

    /// True when an already-emitted integer operand is a negative literal (so its SSA name is
    /// either `-N` or a constant-folded negative).
    fn neg_int_literal(&self, val: &str) -> bool {
        match val.trim().parse::<i64>() {
            Ok(v) => v < 0,
            Err(_) => false,
        }
    }

    /// `true` when the `i64` value in `val` has magnitude greater than `limit` (2^53).
    ///
    /// Written as a pure comparison on purpose: the obvious `|x| > limit` needs a negation, and
    /// negating `i64::MIN` overflows. Emitting that negation with `nsw` would be undefined behaviour
    /// the optimiser is entitled to exploit, so the sign is tested instead of removed.
    fn exceeds_2_53(&mut self, val: &str, limit: i64, neg_limit: i64, out: &mut String) -> String {
        let above = self.next_tmp();
        let _ = writeln!(out, "  {above} = icmp sgt i64 {val}, {limit}");
        let below = self.next_tmp();
        let _ = writeln!(out, "  {below} = icmp slt i64 {val}, {neg_limit}");
        let big = self.next_tmp();
        let _ = writeln!(out, "  {big} = or i1 {above}, {below}");
        big
    }

    pub(super) fn emit_int_arith(&mut self, op: BinOp, lhs_val: &str, rhs_val: &str, out: &mut String) -> String {
        if let (Ok(a), Ok(b)) = (lhs_val.parse::<i64>(), rhs_val.parse::<i64>()) {
            // Constant folding must obey the same trapping contract as emitted code: folding
            // `MAX + 1` to a wrapped value would hand the program a wrong answer at compile time
            // that the runtime check could never see. A fold that overflows leaves the expression
            // unfolded, and the emitted `*.with.overflow` pair traps at run time.
            let folded = match op {
                BinOp::Add => a.checked_add(b),
                BinOp::Sub => a.checked_sub(b),
                BinOp::Mul => a.checked_mul(b),
                // `int / int` is true division and produces a `float`; folding it to an
                // integer here would silently truncate (`7 / 2` -> `3`).
                BinOp::Div => None,
                // `i64::MIN // -1` is 2^63, which no i64 holds: the runtime traps it as an
                // overflow, so folding it here (to the wrapped `MIN`) would disagree. Leave it
                // unfolded and let the trap fire.
                BinOp::FloorDiv if b != 0 && !(a == i64::MIN && b == -1) => {
                    let q = a.wrapping_div(b);
                    let r = a.wrapping_rem(b);
                    Some(if r != 0 && (a ^ b) < 0 {
                        q.wrapping_sub(1)
                    } else {
                        q
                    })
                }
                BinOp::Pow if (0..=62).contains(&b) => ipow_checked(a, b as u64),
                BinOp::Mod if b != 0 => Some(a.wrapping_rem(b)),
                _ => None,
            };
            if let Some(res) = folded {
                return res.to_string();
            }
        }

        if op == BinOp::Pow {
            // A *non-constant* exponent that turns out negative cannot change the expression's
            // type at runtime, so it is reported instead of silently returning an int.
            // (`2 ** -1` with a literal exponent is routed to the float path by `emit_binary`.)
            self.used_neg_exp_fail = true;
            let neg = self.next_tmp();
            let _ = writeln!(out, "  {neg} = icmp slt i64 {rhs_val}, 0");
            let bad_lbl = self.fresh_label("pow.neg");
            let pre_lbl = self.fresh_label("pow.pre");
            self.emit_cond_br(&neg, &bad_lbl, &pre_lbl, out);

            self.start_block(&bad_lbl, out);
            let _ = writeln!(out, "  call void @archx_neg_exp_fail()");
            let _ = writeln!(out, "  unreachable");
            self.terminated = true;

            self.start_block(&pre_lbl, out);
            let acc_slot = self.next_slot("pow.acc");
            let base_slot = self.next_slot("pow.base");
            let exp_slot = self.next_slot("pow.exp");
            let _ = writeln!(self.allocas, "  {acc_slot} = alloca i64, align 8");
            let _ = writeln!(self.allocas, "  {base_slot} = alloca i64, align 8");
            let _ = writeln!(self.allocas, "  {exp_slot} = alloca i64, align 8");
            let _ = writeln!(out, "  store i64 1, ptr {acc_slot}, align 8");
            let _ = writeln!(out, "  store i64 {lhs_val}, ptr {base_slot}, align 8");
            let _ = writeln!(out, "  store i64 {rhs_val}, ptr {exp_slot}, align 8");

            let cond_lbl = self.fresh_label("pow.cond");
            let body_lbl = self.fresh_label("pow.body");
            let done_lbl = self.fresh_label("pow.done");
            self.emit_br(&cond_lbl, out);

            self.start_block(&cond_lbl, out);
            let e = self.next_tmp();
            let _ = writeln!(out, "  {e} = load i64, ptr {exp_slot}, align 8");
            let gt = self.next_tmp();
            let _ = writeln!(out, "  {gt} = icmp sgt i64 {e}, 0");
            self.emit_cond_br(&gt, &body_lbl, &done_lbl, out);

            self.start_block(&body_lbl, out);
            let b = self.next_tmp();
            let _ = writeln!(out, "  {b} = load i64, ptr {base_slot}, align 8");
            let acc = self.next_tmp();
            let _ = writeln!(out, "  {acc} = load i64, ptr {acc_slot}, align 8");
            let bit = self.next_tmp();
            let _ = writeln!(out, "  {bit} = and i64 {e}, 1");
            let odd = self.next_tmp();
            let _ = writeln!(out, "  {odd} = icmp ne i64 {bit}, 0");
            // Both multiplies are checked, for the same reason every other `int` op is (AX-002):
            // `2 ** 63` used to multiply with a plain `mul` and print `-9223372036854775808`. The
            // squaring step has to be checked as well, otherwise a base that overflows on a bit the
            // exponent never uses would trap for an answer that is perfectly representable.
            // AX-022: with `@archx.overflow(assume)` these are plain wrapping multiplies — no
            // trap and no `nsw`, so a violated assumption wraps (defined) instead of becoming
            // poison the optimizer could exploit.
            let assume = self.cur_safety.overflow_assume.is_some();
            if !assume {
                self.used_int_overflow_fail = true;
                self.used_smul_ovf = true;
            }
            let (prod, acc_ovf) = if assume {
                let prod = self.next_tmp();
                let _ = writeln!(out, "  {prod} = mul i64 {acc}, {b}");
                (prod, String::new())
            } else {
                let acc_pair = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {acc_pair} = call {{ i64, i1 }} @llvm.smul.with.overflow.i64(i64 {acc}, i64 {b})"
                );
                let prod = self.next_tmp();
                let _ = writeln!(out, "  {prod} = extractvalue {{ i64, i1 }} {acc_pair}, 0");
                let acc_ovf = self.next_tmp();
                let _ = writeln!(out, "  {acc_ovf} = extractvalue {{ i64, i1 }} {acc_pair}, 1");
                (prod, acc_ovf)
            };
            let (b2, base_ovf) = if assume {
                let b2 = self.next_tmp();
                let _ = writeln!(out, "  {b2} = mul i64 {b}, {b}");
                (b2, String::new())
            } else {
                let base_pair = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {base_pair} = call {{ i64, i1 }} @llvm.smul.with.overflow.i64(i64 {b}, i64 {b})"
                );
                let b2 = self.next_tmp();
                let _ = writeln!(out, "  {b2} = extractvalue {{ i64, i1 }} {base_pair}, 0");
                let base_ovf = self.next_tmp();
                let _ = writeln!(out, "  {base_ovf} = extractvalue {{ i64, i1 }} {base_pair}, 1");
                (b2, base_ovf)
            };
            let next_acc = self.next_tmp();
            let _ = writeln!(out, "  {next_acc} = select i1 {odd}, i64 {prod}, i64 {acc}");
            let _ = writeln!(out, "  store i64 {next_acc}, ptr {acc_slot}, align 8");
            let _ = writeln!(out, "  store i64 {b2}, ptr {base_slot}, align 8");
            let e2 = self.next_tmp();
            let _ = writeln!(out, "  {e2} = lshr i64 {e}, 1");
            // A flag only matters if the value it protects is actually used. The product is used only
            // on an odd bit of the exponent, and the squared base only if another iteration follows:
            // without this, `(2 ** 40) ** 2` would trap on a dead square instead of answering, and
            // `2 ** 40` (base squared past the top bit, never read again) would trap on a correct
            // result. Being conservative here would make the check *wrong*, not just slower.
            if !assume {
                let again = self.next_tmp();
                let _ = writeln!(out, "  {again} = icmp ne i64 {e2}, 0");
                let use_acc = self.next_tmp();
                let _ = writeln!(out, "  {use_acc} = and i1 {odd}, {acc_ovf}");
                let use_base = self.next_tmp();
                let _ = writeln!(out, "  {use_base} = and i1 {again}, {base_ovf}");
                let ovf = self.next_tmp();
                let _ = writeln!(out, "  {ovf} = or i1 {use_acc}, {use_base}");
                let ovf_lbl = self.fresh_label("pow.overflow");
                let step_lbl = self.fresh_label("pow.step");
                self.emit_cond_br(&ovf, &ovf_lbl, &step_lbl, out);
                self.start_block(&ovf_lbl, out);
                let _ = writeln!(out, "  call void @archx_int_overflow_fail()");
                let _ = writeln!(out, "  unreachable");
                self.terminated = true;
                self.start_block(&step_lbl, out);
            }
            let _ = writeln!(out, "  store i64 {e2}, ptr {exp_slot}, align 8");
            self.emit_br(&cond_lbl, out);

            self.start_block(&done_lbl, out);
            let res = self.next_tmp();
            let _ = writeln!(out, "  {res} = load i64, ptr {acc_slot}, align 8");
            return res;
        }

        if op == BinOp::FloorDiv {
            self.used_div_zero_fail = true;
            let dz = self.next_tmp();
            let _ = writeln!(out, "  {dz} = icmp eq i64 {rhs_val}, 0");
            let dz_lbl = self.fresh_label("fdiv.zero");
            let ok_lbl = self.fresh_label("fdiv.ok");
            self.emit_cond_br(&dz, &dz_lbl, &ok_lbl, out);

            self.start_block(&dz_lbl, out);
            let _ = writeln!(out, "  call void @archx_div_zero_fail()");
            let _ = writeln!(out, "  unreachable");
            self.terminated = true;

            self.start_block(&ok_lbl, out);
            let is_min = self.next_tmp();
            let _ = writeln!(out, "  {is_min} = icmp eq i64 {lhs_val}, {}", i64::MIN);
            let is_neg1 = self.next_tmp();
            let _ = writeln!(out, "  {is_neg1} = icmp eq i64 {rhs_val}, -1");
            let ovf = self.next_tmp();
            let _ = writeln!(out, "  {ovf} = and i1 {is_min}, {is_neg1}");
            let safe_rhs = self.next_tmp();
            let _ = writeln!(out, "  {safe_rhs} = select i1 {ovf}, i64 1, i64 {rhs_val}");
            // `i64::MIN // -1` is exactly 2^63, which no i64 can hold: under the trapping-int
            // contract that is an overflow, not a wrap (the old `0 - MIN` fold wrapped to MIN).
            let ovf_lbl = self.fresh_label("fdiv.overflow");
            let noovf_lbl = self.fresh_label("fdiv.noovf");
            self.emit_cond_br(&ovf, &ovf_lbl, &noovf_lbl, out);
            self.start_block(&ovf_lbl, out);
            self.used_int_overflow_fail = true;
            let _ = writeln!(out, "  call void @archx_int_overflow_fail()");
            let _ = writeln!(out, "  unreachable");
            self.terminated = true;
            self.start_block(&noovf_lbl, out);
            let raw_q = self.next_tmp();
            let _ = writeln!(out, "  {raw_q} = sdiv i64 {lhs_val}, {safe_rhs}");
            let q = raw_q;
            let rem = self.next_tmp();
            let _ = writeln!(out, "  {rem} = srem i64 {lhs_val}, {safe_rhs}");
            let has_rem = self.next_tmp();
            let _ = writeln!(out, "  {has_rem} = icmp ne i64 {rem}, 0");
            let xored = self.next_tmp();
            let _ = writeln!(out, "  {xored} = xor i64 {lhs_val}, {rhs_val}");
            let diff_sign = self.next_tmp();
            let _ = writeln!(out, "  {diff_sign} = icmp slt i64 {xored}, 0");
            let need_adj = self.next_tmp();
            let _ = writeln!(out, "  {need_adj} = and i1 {has_rem}, {diff_sign}");
            let adj = self.next_tmp();
            let _ = writeln!(out, "  {adj} = zext i1 {need_adj} to i64");
            let res = self.next_tmp();
            let _ = writeln!(out, "  {res} = sub i64 {q}, {adj}");
            return res;
        }

        if op == BinOp::Mod {
            // Python's `%` is the *floor* modulus: the result takes the sign of the divisor
            // (`-7 % 3 == 2`, `7 % -3 == -2`), unlike LLVM's truncating `srem`.
            self.used_div_zero_fail = true;
            let dz = self.next_tmp();
            let _ = writeln!(out, "  {dz} = icmp eq i64 {rhs_val}, 0");
            let dz_lbl = self.fresh_label("mod.zero");
            let ok_lbl = self.fresh_label("mod.ok");
            self.emit_cond_br(&dz, &dz_lbl, &ok_lbl, out);

            self.start_block(&dz_lbl, out);
            let _ = writeln!(out, "  call void @archx_div_zero_fail()");
            let _ = writeln!(out, "  unreachable");
            self.terminated = true;

            self.start_block(&ok_lbl, out);
            // `i64::MIN % -1` traps in `srem`, but its true remainder is 0.
            let is_min = self.next_tmp();
            let _ = writeln!(out, "  {is_min} = icmp eq i64 {lhs_val}, {}", i64::MIN);
            let is_neg1 = self.next_tmp();
            let _ = writeln!(out, "  {is_neg1} = icmp eq i64 {rhs_val}, -1");
            let ovf = self.next_tmp();
            let _ = writeln!(out, "  {ovf} = and i1 {is_min}, {is_neg1}");
            let safe_rhs = self.next_tmp();
            let _ = writeln!(out, "  {safe_rhs} = select i1 {ovf}, i64 1, i64 {rhs_val}");
            let raw = self.next_tmp();
            let _ = writeln!(out, "  {raw} = srem i64 {lhs_val}, {safe_rhs}");
            let nz = self.next_tmp();
            let _ = writeln!(out, "  {nz} = icmp ne i64 {raw}, 0");
            let rsign = self.next_tmp();
            let _ = writeln!(out, "  {rsign} = icmp slt i64 {raw}, 0");
            let bsign = self.next_tmp();
            let _ = writeln!(out, "  {bsign} = icmp slt i64 {safe_rhs}, 0");
            let differ = self.next_tmp();
            let _ = writeln!(out, "  {differ} = xor i1 {rsign}, {bsign}");
            let need = self.next_tmp();
            let _ = writeln!(out, "  {need} = and i1 {nz}, {differ}");
            let adj = self.next_tmp();
            let _ = writeln!(out, "  {adj} = select i1 {need}, i64 {safe_rhs}, i64 0");
            let res = self.next_tmp();
            let _ = writeln!(out, "  {res} = add i64 {raw}, {adj}");
            return res;
        }

        if op == BinOp::Div {
            let instr = "sdiv";
            if let Ok(b) = rhs_val.parse::<i64>() {
                if b == 0 {
                    self.used_div_zero_fail = true;
                    let ok_lbl = self.fresh_label("div.after");
                    let _ = writeln!(out, "  call void @archx_div_zero_fail()");
                    let _ = writeln!(out, "  unreachable");
                    self.terminated = true;
                    self.start_block(&ok_lbl, out);
                    return "0".to_string();
                }
                if b == -1 {
                    let neg = self.next_tmp();
                    let _ = writeln!(out, "  {neg} = sub i64 0, {lhs_val}");
                    return neg;
                }
                let reg = self.next_tmp();
                let _ = writeln!(out, "  {reg} = {instr} i64 {lhs_val}, {rhs_val}");
                return reg;
            }

            self.used_div_zero_fail = true;
            let dz = self.next_tmp();
            let _ = writeln!(out, "  {dz} = icmp eq i64 {rhs_val}, 0");
            let dz_lbl = self.fresh_label("div.zero");
            let ok_lbl = self.fresh_label("div.ok");
            self.emit_cond_br(&dz, &dz_lbl, &ok_lbl, out);

            self.start_block(&dz_lbl, out);
            let _ = writeln!(out, "  call void @archx_div_zero_fail()");
            let _ = writeln!(out, "  unreachable");
            self.terminated = true;

            self.start_block(&ok_lbl, out);
            let is_min = self.next_tmp();
            let _ = writeln!(out, "  {is_min} = icmp eq i64 {lhs_val}, {}", i64::MIN);
            let is_neg1 = self.next_tmp();
            let _ = writeln!(out, "  {is_neg1} = icmp eq i64 {rhs_val}, -1");
            let ovf = self.next_tmp();
            let _ = writeln!(out, "  {ovf} = and i1 {is_min}, {is_neg1}");
            let safe_rhs = self.next_tmp();
            let _ = writeln!(out, "  {safe_rhs} = select i1 {ovf}, i64 1, i64 {rhs_val}");
            let reg = self.next_tmp();
            let _ = writeln!(out, "  {reg} = {instr} i64 {lhs_val}, {safe_rhs}");
            return reg;
        }

        // The native dialect's `int` is a trapping `i64`: it never wraps. Python's `int` is
        // arbitrary precision, so wrapping would hand the program a *wrong answer* with no signal,
        // which is the worst possible outcome. Overflow traps instead, before the value is used.
        //
        // The check is immediate on purpose. Deferring it to the end of the basic block batches the
        // branches (which is tempting: each `br` inhibits vectorisation of the surrounding loop),
        // but it makes the wrapped value observable — `print(MAX + 1)` would print
        // `-9223372036854775808` and *then* panic. A trapping language must not expose that value at
        // all. The cost this buys is measured and recorded in `docs/Change.md`.
        // AX-022: `@archx.overflow(assume)` signs away the trap. The ops are emitted WITHOUT
        // `nsw`: a violated assumption then wraps two's-complement (fully defined at the machine
        // level) instead of producing poison the optimizer could exploit — the safe form of
        // "assume" (see docs/Research.json `safety_opt_outs_ax022`). Allocation sizes and the
        // `abs` corner guard stay checked regardless; this only covers `+` / `-` / `*` / `**`.
        if self.cur_safety.overflow_assume.is_some() {
            let instr = match op {
                BinOp::Add => "add",
                BinOp::Sub => "sub",
                BinOp::Mul => "mul",
                _ => unreachable!(),
            };
            let res = self.next_tmp();
            let _ = writeln!(out, "  {res} = {instr} i64 {lhs_val}, {rhs_val}");
            return res;
        }
        let (intr, name) = match op {
            BinOp::Add => ("sadd.with.overflow", "overflow.add"),
            BinOp::Sub => ("ssub.with.overflow", "overflow.sub"),
            BinOp::Mul => ("smul.with.overflow", "overflow.mul"),
            _ => unreachable!(),
        };
        self.used_int_overflow_fail = true;
        let pair = self.next_tmp();
        let _ = writeln!(
            out,
            "  {pair} = call {{ i64, i1 }} @llvm.{intr}.i64(i64 {lhs_val}, i64 {rhs_val})"
        );
        let res = self.next_tmp();
        let _ = writeln!(out, "  {res} = extractvalue {{ i64, i1 }} {pair}, 0");
        let ovf = self.next_tmp();
        let _ = writeln!(out, "  {ovf} = extractvalue {{ i64, i1 }} {pair}, 1");
        let bad_lbl = self.fresh_label(name);
        let ok_lbl = self.fresh_label("overflow.ok");
        self.emit_cond_br(&ovf, &bad_lbl, &ok_lbl, out);

        self.start_block(&bad_lbl, out);
        let _ = writeln!(out, "  call void @archx_int_overflow_fail()");
        let _ = writeln!(out, "  unreachable");
        self.terminated = true;

        self.start_block(&ok_lbl, out);
        res
    }

    pub(super) fn gen_short_circuit(
        &mut self,
        op: BinOp,
        lhs: &Expr,
        rhs: &Expr,
        _span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        let mark = self.stmt_temps.len();
        let lhs_val = self.eval_cond_bool(lhs, op.symbol(), out)?;
        self.flush_stmt_temps_from(mark, out);

        let slot = self.next_slot("bool.result");
        let _ = writeln!(self.allocas, "  {slot} = alloca i1, align 1");

        let initial = if op == BinOp::And { "false" } else { "true" };
        let _ = writeln!(out, "  store i1 {initial}, ptr {slot}, align 1");

        let rhs_label = self.fresh_label("bool.rhs");
        let merge_label = self.fresh_label("bool.merge");

        if op == BinOp::And {
            self.emit_cond_br(&lhs_val, &rhs_label, &merge_label, out);
        } else {
            self.emit_cond_br(&lhs_val, &merge_label, &rhs_label, out);
        }

        self.start_block(&rhs_label, out);
        let mark_rhs = self.stmt_temps.len();
        let rhs_val = self.eval_cond_bool(rhs, op.symbol(), out)?;
        self.flush_stmt_temps_from(mark_rhs, out);
        let _ = writeln!(out, "  store i1 {rhs_val}, ptr {slot}, align 1");
        self.emit_br(&merge_label, out);

        self.start_block(&merge_label, out);
        let result = self.next_tmp();
        let _ = writeln!(out, "  {result} = load i1, ptr {slot}, align 1");
        Ok((Type::Bool, result))
    }

}

/// `base ** exp` for a non-negative `exp`, or `None` when the exact result does not fit in an
/// `i64`. Wrapping here would let constant folding disagree with the trapping runtime.
pub(super) fn ipow_checked(mut base: i64, mut exp: u64) -> Option<i64> {
    let mut acc: i64 = 1;
    while exp > 0 {
        if exp & 1 == 1 {
            acc = acc.checked_mul(base)?;
        }
        exp >>= 1;
        if exp > 0 {
            base = base.checked_mul(base)?;
        }
    }
    Some(acc)
}
