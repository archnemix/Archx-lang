//! Binary operators: comparison chains, `gen_binary` dispatch, `in`/`not in`, numeric
//! coercion, equality, string/list concatenation, float and checked-integer arithmetic
//! (including the unrolled i64 pow), and short-circuit `and`/`or`.
use std::fmt::Write as _;

use crate::ast::*;
use crate::diag::{Diagnostic, Result, Span};

use super::*;

/// E1: exact IEEE-754 bit pattern of `2.0 ** n` for an integer exponent `n`, matching the
/// platform libm `pow` semantics that CPython observes:
/// - normal range `[-1022, 1023]`: `(n + 1023) << 52` (exact).
/// - subnormal range `[-1074, -1023]`: mantissa `1 << (n + 1074)` (exact).
/// - `n == -1075`: the underflow edge — MSVC's CRT `pow` returns the smallest subnormal
///   (`5e-324`, matching Windows CPython), while glibc/Darwin libm return `0.0`.
/// - `n <= -1076`: underflow to `+0.0`.
/// - `n >= 1024`: overflow to `+inf` (the compat guard turns this into OverflowError).
fn pow2_int_bits(n: i64) -> u64 {
    if n >= 1024 {
        0x7FF0_0000_0000_0000
    } else if n >= -1022 {
        ((n + 1023) as u64) << 52
    } else if n >= -1074 {
        1u64 << (n + 1074) as u32
    } else if n == -1075 {
        1
    } else {
        0
    }
}

impl Codegen {
    /// E1: the exact `2.0 ** n` fold is safe for every target in the normal and subnormal
    /// ranges (`n >= -1074`). Below that edge CPython's `float_pow` delegates to platform C
    /// `pow`, which returns `5e-324` at `n == -1075` on Windows/MSVC but `0.0` on
    /// Linux/glibc and macOS/Darwin. Only fold across that edge on Windows so every target
    /// matches its own CPython byte-for-byte.
    fn pow2_int_fold_allowed(&self, n: i64) -> bool {
        n >= -1074 || self.target.is_windows()
    }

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
                    self.emit_any_loc(span, out);
                    let fnd = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {fnd} = call fastcc i1 @archx_any_in(%ArchxAny {la}, %ArchxAny {rhs_val})"
                    );
                    self.emit_exc_check(span.line, out);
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
            return self.eval_any_binary(op, lhs, rhs, span, out);
        }

        let (mut lhs_ty, mut lhs_val) = self.eval_expr(lhs, out)?;
        let (mut rhs_ty, mut rhs_val) = self.eval_expr(rhs, out)?;

        // AX-041 / CPython: `bool` is a subtype of `int` in compat, so `True + 1` is `2`
        // (`i1` zero-extended to `i64`), while native keeps the strict `bool`/`int` split.
        if self.is_compat() {
            if lhs_ty == Type::Bool {
                let v = self.next_tmp();
                let _ = writeln!(out, "  {v} = zext i1 {lhs_val} to i64");
                lhs_ty = Type::Int;
                lhs_val = v;
            }
            if rhs_ty == Type::Bool {
                let v = self.next_tmp();
                let _ = writeln!(out, "  {v} = zext i1 {rhs_val} to i64");
                rhs_ty = Type::Int;
                rhs_val = v;
            }
        }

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
                    .gen_any_cmp_guarded(op, &la, &ra, span, out)
                    .expect("comparison ops always have a guarded form")),
                _ => {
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
                if (matches!(lhs_ty, Type::Array(_)) && rhs_ty == Type::Int)
                    || (lhs_ty == Type::Int && matches!(rhs_ty, Type::Array(_))) =>
            {
                let (list_ty, list_val, count_val) = if matches!(lhs_ty, Type::Array(_)) {
                    (lhs_ty.clone(), lhs_val.clone(), rhs_val.clone())
                } else {
                    (rhs_ty.clone(), rhs_val.clone(), lhs_val.clone())
                };
                let Type::Array(elem_ty) = list_ty else {
                    unreachable!()
                };
                let res = self.emit_list_repeat(&elem_ty, &list_val, &count_val, out);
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
                let reg_arg = self.alloc_region_arg();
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
                    && matches!(lhs_ty, Type::Int | Type::BigInt)
                    && rhs_ty == Type::Int
                    && rhs_is_neg_lit
                {
                    // E1: `2 ** <neg int>` (int base) — same exact power-of-two fold as the
                    // float-base case, so the subnormal underflow edge matches CPython on every
                    // target without a runtime `@pow` call.
                    if lhs_ty == Type::Int && lhs_val == "2" {
                        let exponent = match &rhs.kind {
                            ExprKind::Int(n) => Some(*n),
                            ExprKind::Unary {
                                op: UnOp::Neg,
                                expr: inner,
                            } => match &inner.kind {
                                ExprKind::Int(m) => Some(-*m),
                                _ => None,
                            },
                            _ => None,
                        };
                        if let Some(n) = exponent.filter(|&n| self.pow2_int_fold_allowed(n)) {
                            let bits = pow2_int_bits(n);
                            let res = format_llvm_double(f64::from_bits(bits));
                            if self.is_compat() {
                                let ex = self.next_tmp();
                                let _ = writeln!(out, "  {ex} = sitofp i64 {rhs_val} to double");
                                self.emit_float_pow_overflow_check(
                                    "0x4000000000000000",
                                    &ex,
                                    &res,
                                    out,
                                );
                            }
                            return Ok((Type::Float, res));
                        }
                    }
                    // `int ** negative int` is a float in Python (`2 ** -1 == 0.5`,
                    // `(10**30) ** -1` converts the base to double first). Route through the
                    // float path so the compat zero-base and overflow guards apply uniformly.
                    let lb = self.emit_numeric_as_double(&lhs_ty, &lhs_val, span, out)?;
                    let ex = self.next_tmp();
                    let _ = writeln!(out, "  {ex} = sitofp i64 {rhs_val} to double");
                    let r = self.emit_float_arith(BinOp::Pow, &lb, &ex, out);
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
                // E1: `2.0 ** <int>` is an exact power of two. libm `pow` resolves the subnormal
                // underflow edge (`2.0 ** -1075` -> smallest subnormal `5e-324`) platform-
                // dependently, and clang's -O2 constant-folds the `@pow` call to `0.0` on Windows
                // (the MSVC APFloat model flushes subnormals), diverging from Windows CPython.
                // Compute the exact IEEE-754 result from the exponent here, at codegen time, on
                // the Windows side of that edge. CPython's `float_pow` delegates to the platform C
                // `pow`: MSVC returns `5e-324` at `2**-1075` while glibc/Darwin libm return `0.0`,
                // so non-Windows targets keep the `@pow` call to match their own CPython.
                if op == BinOp::Pow
                    && lhs_ty == Type::Float
                    && rhs_ty == Type::Int
                    && lhs_val == "0x4000000000000000"
                {
                    let exponent = match &rhs.kind {
                        ExprKind::Int(n) => Some(*n),
                        ExprKind::Unary {
                            op: UnOp::Neg,
                            expr: inner,
                        } => match &inner.kind {
                            ExprKind::Int(m) => Some(-*m),
                            _ => None,
                        },
                        _ => None,
                    };
                    if let Some(n) = exponent.filter(|&n| self.pow2_int_fold_allowed(n)) {
                        let bits = pow2_int_bits(n);
                        let res = format_llvm_double(f64::from_bits(bits));
                        if self.is_compat() {
                            // AX-069 overflow guard: finite operands overflowing to +-inf raise
                            // OverflowError. The exponent is widened to double for the check.
                            let ex = self.next_tmp();
                            let _ = writeln!(out, "  {ex} = sitofp i64 {rhs_val} to double");
                            self.emit_float_pow_overflow_check(&lhs_val, &ex, &res, out);
                        }
                        return Ok((Type::Float, res));
                    }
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
                {
                    if let Some(proof) = self.prove_int_arith_no_overflow(op, lhs, rhs) {
                        let instr = match op {
                            BinOp::Add => "add",
                            BinOp::Sub => "sub",
                            BinOp::Mul => "mul",
                            _ => unreachable!(),
                        };
                        let res = self.next_tmp();
                        let detail = format!(
                            "{}: [{}, {}] {} [{}, {}] => [{}, {}] fits i64",
                            op.symbol(),
                            proof.lhs.0,
                            proof.lhs.1,
                            op.symbol(),
                            proof.rhs.0,
                            proof.rhs.1,
                            proof.result.0,
                            proof.result.1
                        );
                        self.emit_proven_inst(
                            out,
                            &res,
                            &format!("{res} = {instr} nsw i64 {lhs_val}, {rhs_val}"),
                            Proof::NoOverflow,
                            "arithmetic",
                            &detail,
                            Some(lhs.span),
                        );
                        return Ok((Type::Int, res));
                    }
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
                // AX-069: mixed `int`/`float` ordering compares the exact mathematical values
                // (no lossy widening: `2**53 + 1 > float(2**53)` must be true).
                if lhs_ty == Type::Int && rhs_ty == Type::Float {
                    let c = self.emit_i64_f64_cmp(&lhs_val, &rhs_val, out);
                    let pred = self.emit_cmp_pred(op, &c, true, out);
                    return Ok((Type::Bool, pred));
                }
                if lhs_ty == Type::Float && rhs_ty == Type::Int {
                    let c = self.emit_i64_f64_cmp(&rhs_val, &lhs_val, out);
                    let pred = self.emit_cmp_pred(op, &c, false, out);
                    return Ok((Type::Bool, pred));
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

    /// `list * int` (and `int * list`) — a fresh repeated copy of `src`, CPython-exact.
    ///
    /// LLVM lowering options considered: (1) `memcpy`/geometric doubling is fastest for
    /// trivially-copyable elements but shallow-copies owned elements (Str/Array/Any/BigInt)
    /// into double-free aliasing; (2) `memset` zero-fill only works for zero-constant
    /// scalars; (3) materialising a comprehension adds a temporary; (4) the fused nested
    /// load/clone/store loop below is safe for every element type, needs no division
    /// (inner index `i`, outer repetition `k`, destination `k * len + i`), and never
    /// mutates or aliases `src`. Same lowering in native and compat dialects.
    pub(super) fn emit_list_repeat(
        &mut self,
        elem_ty: &Type,
        src_val: &str,
        count: &str,
        out: &mut String,
    ) -> String {
        self.used_vec_type = true;
        let len = self.next_tmp();
        let _ = writeln!(out, "  {len} = extractvalue %ArchxVec {src_val}, 0");
        let src_p = self.next_tmp();
        let _ = writeln!(out, "  {src_p} = extractvalue %ArchxVec {src_val}, 2");
        // CPython: `n <= 0` (or an empty source) yields `[]`; no source elements are read.
        let pos = self.next_tmp();
        let _ = writeln!(out, "  {pos} = icmp sgt i64 {count}, 0");
        let eff = self.next_tmp();
        let _ = writeln!(out, "  {eff} = select i1 {pos}, i64 {count}, i64 0");
        let divisor = self.next_tmp();
        let _ = writeln!(out, "  {divisor} = select i1 {pos}, i64 {count}, i64 1");
        let limit = self.next_tmp();
        let _ = writeln!(out, "  {limit} = udiv i64 {MAX_ARRAY_LEN}, {divisor}");
        let bad = self.next_tmp();
        let _ = writeln!(out, "  {bad} = icmp ugt i64 {len}, {limit}");
        self.used_oom_fail = true;
        let bad_lbl = self.fresh_label("lrep.oom");
        let ok_lbl = self.fresh_label("lrep.ok");
        self.emit_cond_br(&bad, &bad_lbl, &ok_lbl, out);
        self.start_block(&bad_lbl, out);
        let _ = writeln!(out, "  call void @archx_oom_fail()");
        let _ = writeln!(out, "  unreachable");
        self.terminated = true;
        self.start_block(&ok_lbl, out);

        let total = self.next_tmp();
        self.emit_proven_binop(
            out,
            &total,
            "mul",
            "nuw nsw",
            &len,
            &eff,
            Proof::NoOverflow,
            "allocation",
            "the guarded check len <= MAX_ARRAY_LEN / eff (or eff = 0) proves len * eff <= MAX_ARRAY_LEN (2^47), so it fits i64",
            None,
        );
        let elem_sz = self.emit_elem_sizeof(elem_ty, out);
        let bytes = self.emit_elem_bytes_val_mul(&total, &elem_sz, out);
        let dst = self.emit_checked_malloc(&bytes, out);
        let mem_ty = elem_mem_ir_type(elem_ty);
        let needs_drop = self.type_needs_drop(elem_ty);

        // Outer loop over repetitions; skip entirely when len == 0 (an empty source
        // repeated any positive number of times is still `[]`, including huge counts).
        let kslot = self.next_slot("lrep.k");
        let _ = writeln!(self.allocas, "  {kslot} = alloca i64, align 8");
        let _ = writeln!(out, "  store i64 0, ptr {kslot}, align 8");
        let ocl = self.fresh_label("lrep.outer.cond");
        let obl = self.fresh_label("lrep.outer.body");
        let oel = self.fresh_label("lrep.outer.end");
        self.emit_br(&ocl, out);
        self.start_block(&ocl, out);
        let ck = self.next_tmp();
        let _ = writeln!(out, "  {ck} = load i64, ptr {kslot}, align 8");
        let kl = self.next_tmp();
        let _ = writeln!(out, "  {kl} = icmp slt i64 {ck}, {eff}");
        let nonempty = self.next_tmp();
        let _ = writeln!(out, "  {nonempty} = icmp ne i64 {len}, 0");
        let ogo = self.next_tmp();
        let _ = writeln!(out, "  {ogo} = and i1 {kl}, {nonempty}");
        self.emit_cond_br(&ogo, &obl, &oel, out);

        self.start_block(&obl, out);
        let islot = self.next_slot("lrep.i");
        let _ = writeln!(self.allocas, "  {islot} = alloca i64, align 8");
        let _ = writeln!(out, "  store i64 0, ptr {islot}, align 8");
        let icl = self.fresh_label("lrep.inner.cond");
        let ibl = self.fresh_label("lrep.inner.body");
        let iel = self.fresh_label("lrep.inner.end");
        self.emit_br(&icl, out);
        self.start_block(&icl, out);
        let ci = self.next_tmp();
        let _ = writeln!(out, "  {ci} = load i64, ptr {islot}, align 8");
        let il = self.next_tmp();
        let _ = writeln!(out, "  {il} = icmp slt i64 {ci}, {len}");
        self.emit_cond_br(&il, &ibl, &iel, out);

        self.start_block(&ibl, out);
        let sp = self.next_tmp();
        let _ = writeln!(
            out,
            "  {sp} = getelementptr inbounds {mem_ty}, ptr {src_p}, i64 {ci}"
        );
        let raw_v = self.emit_elem_load(elem_ty, &sp, out);
        let v = if needs_drop {
            self.emit_clone_value(elem_ty, &raw_v, out)
        } else {
            raw_v
        };
        let base = self.next_tmp();
        let _ = writeln!(out, "  {base} = mul i64 {ck}, {len}");
        let di = self.next_tmp();
        let _ = writeln!(out, "  {di} = add i64 {base}, {ci}");
        let dp = self.next_tmp();
        let _ = writeln!(
            out,
            "  {dp} = getelementptr inbounds {mem_ty}, ptr {dst}, i64 {di}"
        );
        self.emit_elem_store(elem_ty, &v, &dp, out);
        let ni = self.next_tmp();
        self.emit_proven_arith(
            out,
            &ni,
            "add",
            "nuw nsw",
            &ci,
            "1",
            Proof::loop_bound("list repeat inner index", "len <= MAX_ARRAY_LEN"),
            "inner index is guarded by i < len and live lengths are <= MAX_ARRAY_LEN (2^47); i + 1 fits i64",
        );
        let _ = writeln!(out, "  store i64 {ni}, ptr {islot}, align 8");
        self.emit_br(&icl, out);
        self.start_block(&iel, out);

        let nk = self.next_tmp();
        self.emit_proven_arith(
            out,
            &nk,
            "add",
            "nuw nsw",
            &ck,
            "1",
            Proof::loop_bound("list repeat outer index", "eff <= MAX_ARRAY_LEN"),
            "outer loop runs only when len != 0 and k < eff; len * eff <= MAX_ARRAY_LEN (2^47) proves eff <= MAX_ARRAY_LEN, so k + 1 fits i64",
        );
        let _ = writeln!(out, "  store i64 {nk}, ptr {kslot}, align 8");
        self.emit_br(&ocl, out);
        self.start_block(&oel, out);

        let vec = self.build_vec_val(&total, &total, &dst, out);
        let arr_ty = Type::Array(Box::new(elem_ty.clone()));
        self.stmt_temps.push(TempDrop {
            val: vec.clone(),
            ty: arr_ty,
        });
        vec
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
