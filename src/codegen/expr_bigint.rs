//! BigInt operand lowering for the compat dialect: i64->%ArchxBig packing and promotion,
//! operand coercion, div-by-zero and narrowing checks, shifts, arithmetic, and comparisons.
//! The runtime helper text lives in `runtime_bigint`; this file only emits the calls.
use std::fmt::Write as _;

use crate::ast::*;
use crate::diag::{Diagnostic, Result, Span};

use super::*;
use super::expr_binary::ipow_checked;

impl Codegen {
    // ---------------- Compat bigint helpers (AX-027) ----------------

    /// Packs an i64 SSA value (or literal) into the tagged `%ArchxBig` small form: `{ v, null }`.
    pub(super) fn emit_bigint_pack_i64(&mut self, v: &str, out: &mut String) -> String {
        let s0 = self.next_tmp();
        let _ = writeln!(out, "  {s0} = insertvalue %ArchxBig poison, i64 {v}, 0");
        let s1 = self.next_tmp();
        let _ = writeln!(out, "  {s1} = insertvalue %ArchxBig {s0}, ptr null, 1");
        s1
    }

    /// Widens an `int`/`big int` operand to `%ArchxBig`; anything else is a type error.
    pub(super) fn emit_bigint_operand(
        &mut self,
        ty: &Type,
        val: &str,
        span: Span,
        out: &mut String,
    ) -> Result<String> {
        match ty {
            Type::BigInt => Ok(val.to_string()),
            Type::Int => Ok(self.emit_bigint_pack_i64(val, out)),
            _ => Err(Diagnostic::new(
                format!(
                    "operator requires `int` operands, found `{}`",
                    ty.name()
                ),
                span,
            )),
        }
    }

    /// Widens an `int`/`float`/`big int` operand to `double`. A big int that does not fit traps
    /// OverflowError-style inside `@archx_bigint_to_f64`, matching CPython's `float(big)`.
    pub(super) fn emit_numeric_as_double(
        &mut self,
        ty: &Type,
        val: &str,
        span: Span,
        out: &mut String,
    ) -> Result<String> {
        match ty {
            Type::Float => Ok(val.to_string()),
            Type::Int => {
                let t = self.next_tmp();
                let _ = writeln!(out, "  {t} = sitofp i64 {val} to double");
                Ok(t)
            }
            Type::BigInt => Ok(self.emit_bigint_to_f64_checked(val, out)),
            _ => Err(Diagnostic::new(
                format!(
                    "operator requires `int` or `float` operands, found `{}`",
                    ty.name()
                ),
                span,
            )),
        }
    }

    /// AX-069: convert a big int to double and check overflow (the runtime helper returns +inf
    /// on overflow). Compat raises CPython's OverflowError; native traps.
    pub(super) fn emit_bigint_to_f64_checked(&mut self, val: &str, out: &mut String) -> String {
        self.used_bigint = true;
        let t = self.next_tmp();
        let _ = writeln!(
            out,
            "  {t} = call fastcc double @archx_bigint_to_f64(%ArchxBig {val})"
        );
        let b = self.next_tmp();
        let _ = writeln!(out, "  {b} = bitcast double {t} to i64");
        let a = self.next_tmp();
        let _ = writeln!(out, "  {a} = and i64 {b}, 9223372036854775807");
        let inf = self.next_tmp();
        let _ = writeln!(out, "  {inf} = icmp eq i64 {a}, 9218868437227405312");
        let bad_lbl = self.fresh_label("big.f64ovf");
        let ok_lbl = self.fresh_label("big.f64ok");
        self.emit_cond_br(&inf, &bad_lbl, &ok_lbl, out);
        self.start_block(&bad_lbl, out);
        if self.is_compat() {
            self.emit_raise_builtin(
                crate::exceptions::OVERFLOW_ERROR,
                "int too large to convert to float",
                out,
            );
        } else {
            let _ = writeln!(out, "  call void @archx_bigint_float_overflow_fail()");
            let _ = writeln!(out, "  unreachable");
            self.terminated = true;
        }
        self.start_block(&ok_lbl, out);
        t
    }

    /// Zero-divisor guard for `int`/`big int` divisors (CPython raises ZeroDivisionError).
    pub(super) fn emit_bigint_divzero_check(&mut self, ty: &Type, val: &str, out: &mut String) {
        if !self.is_compat() { self.used_div_zero_fail = true; }
        let isz = self.next_tmp();
        match ty {
            Type::BigInt => {
                let c = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {c} = call fastcc i64 @archx_bigint_cmp(%ArchxBig {val}, %ArchxBig {{ i64 0, ptr null }})"
                );
                let _ = writeln!(out, "  {isz} = icmp eq i64 {c}, 0");
            }
            _ => {
                let _ = writeln!(out, "  {isz} = icmp eq i64 {val}, 0");
            }
        }
        let dz_lbl = self.fresh_label("bigdiv.zero");
        let ok_lbl = self.fresh_label("bigdiv.ok");
        self.emit_cond_br(&isz, &dz_lbl, &ok_lbl, out);
        self.start_block(&dz_lbl, out);
        if self.is_compat() {
            self.emit_raise_builtin(
                crate::exceptions::ZERO_DIVISION_ERROR,
                "division by zero",
                out,
            );
        } else {
            let _ = writeln!(out, "  call void @archx_div_zero_fail()");
            let _ = writeln!(out, "  unreachable");
            self.terminated = true;
        }
        self.start_block(&ok_lbl, out);
    }

    /// The AX-027 narrowing boundary: a big int that must become a machine word (index, range
    /// bound, `int` coercion) traps OverflowError-style when it does not fit.
    pub(super) fn emit_bigint_narrow(&mut self, val: &str, out: &mut String) -> String {
        self.used_bigint = true;
        self.used_bigint_narrow_fail = true;
        let r = self.next_tmp();
        let _ = writeln!(
            out,
            "  {r} = call fastcc i64 @archx_bigint_narrow(%ArchxBig {val})"
        );
        r
    }

    /// Compat `<<` / `>>`: the shift count narrows to i64 (negative counts trap like a negative
    /// exponent), then the value is multiplied / floor-divided by 2^count.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn emit_bigint_shift(
        &mut self,
        op: BinOp,
        lhs_ty: &Type,
        lhs_val: &str,
        rhs_ty: &Type,
        rhs_val: &str,
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        self.used_bigint = true;
        let exp = if *rhs_ty == Type::BigInt {
            self.emit_bigint_narrow(rhs_val, out)
        } else if *rhs_ty == Type::Int {
            rhs_val.to_string()
        } else {
            return Err(Diagnostic::new(
                format!(
                    "operator `{}` requires `int` operands, found `{}` and `{}`",
                    op.symbol(),
                    lhs_ty.name(),
                    rhs_ty.name()
                ),
                span,
            ));
        };
        let two = self.emit_bigint_pack_i64("2", out);
        let p = self.next_tmp();
        let _ = writeln!(
            out,
            "  {p} = call fastcc %ArchxBig @archx_bigint_pow(%ArchxBig {two}, i64 {exp})"
        );
        self.stmt_temps.push(TempDrop {
            val: p.clone(),
            ty: Type::BigInt,
        });
        let lb = self.emit_bigint_operand(lhs_ty, lhs_val, span, out)?;
        let fn_name = if op == BinOp::Shl {
            "@archx_bigint_mul"
        } else {
            "@archx_bigint_floordiv"
        };
        let r = self.next_tmp();
        let _ = writeln!(
            out,
            "  {r} = call fastcc %ArchxBig {fn_name}(%ArchxBig {lb}, %ArchxBig {p})"
        );
        self.stmt_temps.push(TempDrop {
            val: r.clone(),
            ty: Type::BigInt,
        });
        Ok((Type::BigInt, r))
    }

    /// Compat bigint arithmetic: at least one operand is a big int, or this is `int ** int`
    /// under the BigIntGrowth rule. A float operand (or `/`) moves the pair into the double
    /// domain like CPython's numeric tower; everything else stays arbitrary-precision.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn emit_bigint_arith(
        &mut self,
        op: BinOp,
        lhs_ty: &Type,
        lhs_val: &str,
        rhs_ty: &Type,
        rhs_val: &str,
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        self.used_bigint = true;
        let l_float = *lhs_ty == Type::Float;
        let r_float = *rhs_ty == Type::Float;
        if l_float || r_float || op == BinOp::Div {
            if op == BinOp::Div && !l_float && !r_float {
                self.emit_bigint_divzero_check(rhs_ty, rhs_val, out);
            }
            let l = self.emit_numeric_as_double(lhs_ty, lhs_val, span, out)?;
            let r = self.emit_numeric_as_double(rhs_ty, rhs_val, span, out)?;
            let val = self.emit_float_arith(op, &l, &r, out);
            return Ok((Type::Float, val));
        }
        let lb = self.emit_bigint_operand(lhs_ty, lhs_val, span, out)?;
        let (fn_name, rhs_ir) = match op {
            BinOp::Add => ("@archx_bigint_add", None),
            BinOp::Sub => ("@archx_bigint_sub", None),
            BinOp::Mul => ("@archx_bigint_mul", None),
            BinOp::FloorDiv => ("@archx_bigint_floordiv", None),
            BinOp::Mod => ("@archx_bigint_mod", None),
            BinOp::Pow => {
                // Both-literal `a ** b` that fits the i64 contract folds to the small form.
                if let (Ok(a), Ok(b)) = (lhs_val.parse::<i64>(), rhs_val.parse::<i64>()) {
                    if (0..=62).contains(&b) {
                        if let Some(v) = ipow_checked(a, b as u64) {
                            let c = self.emit_bigint_pack_i64(&v.to_string(), out);
                            return Ok((Type::BigInt, c));
                        }
                    }
                }
                // A big-int exponent must fit a machine word to drive the squaring loop;
                // anything larger traps OverflowError-style (the value would be astronomical).
                let exp = if *rhs_ty == Type::BigInt {
                    self.used_bigint_narrow_fail = true;
                    let e = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {e} = call fastcc i64 @archx_bigint_narrow(%ArchxBig {rhs_val})"
                    );
                    e
                } else {
                    rhs_val.to_string()
                };
                ("@archx_bigint_pow", Some(exp))
            }
            _ => {
                return Err(Diagnostic::new(
                    format!("operator `{}` is not defined for big int operands", op.symbol()),
                    span,
                ))
            }
        };
        let rhs_ir = match rhs_ir {
            Some(e) => format!("i64 {e}"),
            None => {
                let rb = self.emit_bigint_operand(rhs_ty, rhs_val, span, out)?;
                format!("%ArchxBig {rb}")
            }
        };
        let r = self.next_tmp();
        let _ = writeln!(
            out,
            "  {r} = call fastcc %ArchxBig {fn_name}(%ArchxBig {lb}, {rhs_ir})"
        );
        self.stmt_temps.push(TempDrop {
            val: r.clone(),
            ty: Type::BigInt,
        });
        Ok((Type::BigInt, r))
    }

    /// Big-int equality: value comparison via `@archx_bigint_cmp`; a float side widens to double.
    pub(super) fn emit_bigint_eq(
        &mut self,
        lhs_ty: &Type,
        lhs_val: &str,
        rhs_ty: &Type,
        rhs_val: &str,
        span: Span,
        out: &mut String,
    ) -> Result<String> {
        self.used_bigint = true;
        if *lhs_ty == Type::Float || *rhs_ty == Type::Float {
            // AX-069: exact bigint-vs-double comparison. CPython never rounds the integer to a
            // double here (`10**30 == 1e30` is False and `10**400 > float('inf')` is False).
            let (big_val, f_val) = if *lhs_ty == Type::BigInt {
                (lhs_val, rhs_val)
            } else {
                (rhs_val, lhs_val)
            };
            let c = self.emit_bigint_f64_cmp(big_val, f_val, out);
            let eq = self.next_tmp();
            let _ = writeln!(out, "  {eq} = icmp eq i64 {c}, 0");
            return Ok(eq);
        }
        let lb = self.emit_bigint_operand(lhs_ty, lhs_val, span, out)?;
        let rb = self.emit_bigint_operand(rhs_ty, rhs_val, span, out)?;
        let c = self.next_tmp();
        let _ = writeln!(
            out,
            "  {c} = call fastcc i64 @archx_bigint_cmp(%ArchxBig {lb}, %ArchxBig {rb})"
        );
        let eq = self.next_tmp();
        let _ = writeln!(out, "  {eq} = icmp eq i64 {c}, 0");
        Ok(eq)
    }

    /// Big-int ordering comparison, same promotion rules as equality.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn emit_bigint_order(
        &mut self,
        op: BinOp,
        lhs_ty: &Type,
        lhs_val: &str,
        rhs_ty: &Type,
        rhs_val: &str,
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        self.used_bigint = true;
        if *lhs_ty == Type::Float || *rhs_ty == Type::Float {
            let (big_val, f_val, int_on_left) = if *lhs_ty == Type::BigInt {
                (lhs_val, rhs_val, true)
            } else {
                (rhs_val, lhs_val, false)
            };
            let c = self.emit_bigint_f64_cmp(big_val, f_val, out);
            let pred = self.emit_cmp_pred(op, &c, int_on_left, out);
            return Ok((Type::Bool, pred));
        }
        let lb = self.emit_bigint_operand(lhs_ty, lhs_val, span, out)?;
        let rb = self.emit_bigint_operand(rhs_ty, rhs_val, span, out)?;
        let c = self.next_tmp();
        let _ = writeln!(
            out,
            "  {c} = call fastcc i64 @archx_bigint_cmp(%ArchxBig {lb}, %ArchxBig {rb})"
        );
        let pred = match op {
            BinOp::Lt => "slt",
            BinOp::Gt => "sgt",
            BinOp::Le => "sle",
            BinOp::Ge => "sge",
            _ => unreachable!(),
        };
        let reg = self.next_tmp();
        let _ = writeln!(out, "  {reg} = icmp {pred} i64 {c}, 0");
        Ok((Type::Bool, reg))
    }

}
