//! Numeric coercion, equality, string/list concatenation, float and checked-integer
//! arithmetic, and short-circuit `and`/`or` emission.
//!
//! Split out of `expr_binary.rs`: these `impl Codegen` helpers are the leaf emitters the
//! `gen_binary` dispatcher calls once it has classified the operand pair.

use std::fmt::Write as _;

use crate::ast::*;
use crate::diag::{Diagnostic, Result, Span};

use super::expr_binary::ipow_checked;
use super::*;

impl Codegen {
    /// Mixed `int`/`float` arithmetic promotion, decided by the dialect matrix row
    /// `MixedNumericArithmetic` (AX-016): compat widens (`1 + 1.5 == 2.5`, Python semantics);
    /// native requires matching operands and the caller falls through to the `E0401`
    /// matching-operands diagnostic (explicit `float(x)` conversion, the Rust/Go/Swift
    /// precedent). Integrator audit #2 (2026-12-31) changed native from widening to
    /// rejecting: `sitofp` widening is silently lossy for `|int| > 2^53`
    /// (`9007199254740993 + 0.0` rounds), which violates native's safety-first priority
    /// and contradicted the decided row (hence its old `enforced: false`). Mixed
    /// *comparisons* are unaffected: they use the exact `emit_i64_f64_cmp` helper in
    /// both dialects (AX-069) and never widen.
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
        // Matrix row: native RequireMatching rejects the mix here (caller diagnoses
        // E0401); compat Widens. See the doc comment above for the audit reason.
        if crate::dialect_rules::value(
            crate::dialect_rules::Rule::MixedNumericArithmetic,
            self.dialect,
        ) == crate::dialect_rules::RuleValue::RequireMatching
        {
            return None;
        }
        let l = as_double(self, lhs_ty, lhs_val, out)?;
        let r = as_double(self, rhs_ty, rhs_val, out)?;
        Some((l, r))
    }

    /// AX-069: exact `int` vs `float` comparison code (see `@archx_cmp_i64_f64`). Returns the
    /// runtime helper's i64: -1 (int<f), 0 (=), 1 (int>f), 2 (unordered/NaN).
    pub(super) fn emit_i64_f64_cmp(&mut self, int_val: &str, f_val: &str, out: &mut String) -> String {
        self.used_cmp_i64_f64 = true;
        let c = self.next_tmp();
        let _ = writeln!(
            out,
            "  {c} = call fastcc i64 @archx_cmp_i64_f64(i64 {int_val}, double {f_val})"
        );
        c
    }

    /// AX-069: exact `big int` vs `float` comparison code (same result encoding as above).
    pub(super) fn emit_bigint_f64_cmp(&mut self, big_val: &str, f_val: &str, out: &mut String) -> String {
        self.used_bigint = true;
        self.used_cmp_i64_f64 = true;
        let c = self.next_tmp();
        let _ = writeln!(
            out,
            "  {c} = call fastcc i64 @archx_bigint_cmp_f64(%ArchxBig {big_val}, double {f_val})"
        );
        c
    }

    /// Turns the comparison code into a boolean predicate. `int_on_left` is true when the helper
    /// compared `int <op> float` directly; false when the code was computed as `float <op> int`
    /// (inverted). Unordered (code 2) is never equal to -1/0/1, so only `==`/`!=` are true for NaN.
    pub(super) fn emit_cmp_pred(
        &mut self,
        op: BinOp,
        c: &str,
        int_on_left: bool,
        out: &mut String,
    ) -> String {
        let (lt_code, gt_code) = if int_on_left { ("-1", "1") } else { ("1", "-1") };
        match op {
            BinOp::Eq => {
                let r = self.next_tmp();
                let _ = writeln!(out, "  {r} = icmp eq i64 {c}, 0");
                r
            }
            BinOp::Ne => {
                let r = self.next_tmp();
                let _ = writeln!(out, "  {r} = icmp ne i64 {c}, 0");
                r
            }
            BinOp::Lt | BinOp::Gt => {
                let target = if matches!(op, BinOp::Lt) { lt_code } else { gt_code };
                let r = self.next_tmp();
                let _ = writeln!(out, "  {r} = icmp eq i64 {c}, {target}");
                r
            }
            BinOp::Le | BinOp::Ge => {
                let target = if matches!(op, BinOp::Le) { lt_code } else { gt_code };
                let a = self.next_tmp();
                let _ = writeln!(out, "  {a} = icmp eq i64 {c}, {target}");
                let b = self.next_tmp();
                let _ = writeln!(out, "  {b} = icmp eq i64 {c}, 0");
                let r = self.next_tmp();
                let _ = writeln!(out, "  {r} = or i1 {a}, {b}");
                r
            }
            _ => unreachable!("comparison helper called for non-comparison op"),
        }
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
        // AX-069: `1 == 1.0` compares the exact mathematical values. Widening the int to double
        // would make `2**53 + 1 == float(2**53)` true, which CPython says is false.
        if *lhs_ty == Type::Int && *rhs_ty == Type::Float {
            let c = self.emit_i64_f64_cmp(lhs_val, rhs_val, out);
            let eq = self.next_tmp();
            let _ = writeln!(out, "  {eq} = icmp eq i64 {c}, 0");
            return Ok(eq);
        }
        if *lhs_ty == Type::Float && *rhs_ty == Type::Int {
            let c = self.emit_i64_f64_cmp(rhs_val, lhs_val, out);
            let eq = self.next_tmp();
            let _ = writeln!(out, "  {eq} = icmp eq i64 {c}, 0");
            return Ok(eq);
        }
        // Compat bigint equality (AX-027/AX-069): compare in the bigint domain; a float side
        // compares exactly via `@archx_bigint_cmp_f64` (never by rounding the bigint to double).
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
            Type::Exception | Type::Fn { .. } => {
                let reg = self.next_tmp();
                let _ = writeln!(out, "  {reg} = icmp eq ptr {lhs_val}, {rhs_val}");
                Ok(reg)
            }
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
                if self.hierarchy.is_boxed(sname) {
                    let lp = self.emit_handle_to_obj(sname, lhs_val, out);
                    let rp = self.emit_handle_to_obj(sname, rhs_val, out);
                    let reg = self.next_tmp();
                    let _ = writeln!(out, "  {reg} = icmp eq ptr {lp}, {rp}");
                    return Ok(reg);
                }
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
            Type::Ptr | Type::CStr => {
                let reg = self.next_tmp();
                let _ = writeln!(out, "  {reg} = icmp eq ptr {lhs_val}, {rhs_val}");
                Ok(reg)
            }
            Type::Result { .. } => Err(Diagnostic::new(
                format!(
                    "equality `==` / `!=` is not supported for `{}`; match on `Ok`/`Err` instead",
                    lhs_ty.name()
                ),
                span,
            )),
        }
    }

    pub(super) fn emit_str_concat_call(&mut self, lhs_val: &str, rhs_val: &str, out: &mut String) -> String {
        self.used_str_concat = true;
        let reg_arg = self.alloc_region_arg();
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
        if self.is_compat()
            && matches!(op, BinOp::Div | BinOp::Mod | BinOp::FloorDiv)
        {
            let z = self.next_tmp();
            let _ = writeln!(out, "  {z} = fcmp oeq double {rhs_val}, 0.0");
            let bad_lbl = self.fresh_label("fdivzero.bad");
            let ok_lbl = self.fresh_label("fdivzero.ok");
            self.emit_cond_br(&z, &bad_lbl, &ok_lbl, out);
            self.start_block(&bad_lbl, out);
            // CPython distinguishes the float zero-divisor messages per operation.
            let msg = match op {
                BinOp::FloorDiv => "float floor division by zero",
                BinOp::Mod => "float modulo",
                _ => "float division by zero",
            };
            self.emit_raise_builtin(crate::exceptions::ZERO_DIVISION_ERROR, msg, out);
            self.start_block(&ok_lbl, out);
        }
        if self.is_compat() && op == BinOp::Pow {
            // AX-069: CPython raises ZeroDivisionError for `0.0 ** negative` (including -0.0);
            // the libm pow would return infinite. Native keeps the IEEE result (`inf`).
            let z = self.next_tmp();
            let _ = writeln!(out, "  {z} = fcmp oeq double {lhs_val}, 0.0");
            let n = self.next_tmp();
            let _ = writeln!(out, "  {n} = fcmp olt double {rhs_val}, 0.0");
            let zneg = self.next_tmp();
            let _ = writeln!(out, "  {zneg} = and i1 {z}, {n}");
            let bad_lbl = self.fresh_label("fpow.zero");
            let ok_lbl = self.fresh_label("fpow.ok");
            self.emit_cond_br(&zneg, &bad_lbl, &ok_lbl, out);
            self.start_block(&bad_lbl, out);
            self.emit_raise_builtin(
                crate::exceptions::ZERO_DIVISION_ERROR,
                "zero to a negative power",
                out,
            );
            self.start_block(&ok_lbl, out);
        }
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
                    // CPython's remainder zero has the divisor's sign (`6.0 % -3.0 == -0.0`),
                    // while fmod's zero has the dividend's sign; a NaN remainder stays NaN.
                    let iszero = self.next_tmp();
                    let _ = writeln!(out, "  {iszero} = fcmp oeq double {r0}, 0.0");
                    let bbits = self.next_tmp();
                    let _ = writeln!(out, "  {bbits} = bitcast double {rhs_val} to i64");
                    let bsignb = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {bsignb} = and i64 {bbits}, -9223372036854775808"
                    );
                    let zsign = self.next_tmp();
                    let _ = writeln!(out, "  {zsign} = bitcast i64 {bsignb} to double");
                    let fres = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {fres} = select i1 {iszero}, double {zsign}, double {res}"
                    );
                    return fres;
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
                if self.is_compat() {
                    // AX-069: CPython computes `a // b` through float_divmod: take fmod, fix
                    // its sign, derive `div = (a - mod)/b` (minus 1 if mod wrapped), floor it,
                    // and correct a quotient within 0.5 of the next integer. This differs from
                    // naive `floor(a/b)` for underflowing tiny ratios and infinite divisors.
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
                    let diff = self.next_tmp();
                    let _ = writeln!(out, "  {diff} = fsub double {lhs_val}, {r0}");
                    let divraw = self.next_tmp();
                    let _ = writeln!(out, "  {divraw} = fdiv double {diff}, {rhs_val}");
                    let divm1 = self.next_tmp();
                    let _ = writeln!(out, "  {divm1} = fsub double {divraw}, 1.0");
                    let div = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {div} = select i1 {need}, double {divm1}, double {divraw}"
                    );
                    let fl = self.next_tmp();
                    let _ = writeln!(out, "  {fl} = call double @llvm.floor.f64(double {div})");
                    let frac = self.next_tmp();
                    let _ = writeln!(out, "  {frac} = fsub double {div}, {fl}");
                    let nearup = self.next_tmp();
                    let _ = writeln!(out, "  {nearup} = fcmp ogt double {frac}, 0.5");
                    let fl1 = self.next_tmp();
                    let _ = writeln!(out, "  {fl1} = fadd double {fl}, 1.0");
                    let fladj = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {fladj} = select i1 {nearup}, double {fl1}, double {fl}"
                    );
                    let divzero = self.next_tmp();
                    let _ = writeln!(out, "  {divzero} = fcmp oeq double {div}, 0.0");
                    let lb = self.next_tmp();
                    let _ = writeln!(out, "  {lb} = bitcast double {lhs_val} to i64");
                    let rb = self.next_tmp();
                    let _ = writeln!(out, "  {rb} = bitcast double {rhs_val} to i64");
                    let sbits = self.next_tmp();
                    let _ = writeln!(out, "  {sbits} = xor i64 {lb}, {rb}");
                    let sz = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {sz} = and i64 {sbits}, -9223372036854775808"
                    );
                    let qzero = self.next_tmp();
                    let _ = writeln!(out, "  {qzero} = bitcast i64 {sz} to double");
                    let res = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {res} = select i1 {divzero}, double {qzero}, double {fladj}"
                    );
                    return res;
                }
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
                if self.is_compat() {
                    // AX-069: CPython raises OverflowError when finite operands overflow the
                    // double range; libm pow returns +-inf instead. inf/nan operands keep their
                    // IEEE results (inf ** 2 is inf, 2 ** inf is inf).
                    let lb = self.next_tmp();
                    let _ = writeln!(out, "  {lb} = bitcast double {lhs_val} to i64");
                    let la = self.next_tmp();
                    let _ = writeln!(out, "  {la} = and i64 {lb}, 9223372036854775807");
                    let lf = self.next_tmp();
                    let _ = writeln!(out, "  {lf} = icmp ult i64 {la}, 9218868437227405312");
                    let rb = self.next_tmp();
                    let _ = writeln!(out, "  {rb} = bitcast double {rhs_val} to i64");
                    let ra = self.next_tmp();
                    let _ = writeln!(out, "  {ra} = and i64 {rb}, 9223372036854775807");
                    let rf = self.next_tmp();
                    let _ = writeln!(out, "  {rf} = icmp ult i64 {ra}, 9218868437227405312");
                    let resb = self.next_tmp();
                    let _ = writeln!(out, "  {resb} = bitcast double {r} to i64");
                    let resa = self.next_tmp();
                    let _ = writeln!(out, "  {resa} = and i64 {resb}, 9223372036854775807");
                    let rinf = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {rinf} = icmp eq i64 {resa}, 9218868437227405312"
                    );
                    let fin = self.next_tmp();
                    let _ = writeln!(out, "  {fin} = and i1 {lf}, {rf}");
                    let bad = self.next_tmp();
                    let _ = writeln!(out, "  {bad} = and i1 {rinf}, {fin}");
                    let bad_lbl = self.fresh_label("fpow.ovf");
                    let ok_lbl = self.fresh_label("fpow.result");
                    self.emit_cond_br(&bad, &bad_lbl, &ok_lbl, out);
                    self.start_block(&bad_lbl, out);
                    self.emit_raise_builtin(
                        crate::exceptions::OVERFLOW_ERROR,
                        "Result too large",
                        out,
                    );
                    self.start_block(&ok_lbl, out);
                }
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
        if !self.is_compat() { self.used_div_zero_fail = true; }
        let dz = self.next_tmp();
        let _ = writeln!(out, "  {dz} = icmp eq i64 {rhs_val}, 0");
        let dz_lbl = self.fresh_label("tdiv.zero");
        let ok_lbl = self.fresh_label("tdiv.ok");
        self.emit_cond_br(&dz, &dz_lbl, &ok_lbl, out);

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

        // Fast path: when both operands are exact in double (|x| <= 2^53), one correctly
        // rounded `fdiv` is already CPython's answer. Above that the old two-step `q + r/b`
        // could double-round, so the big path calls `@archx_i64_div_to_f64`, which computes
        // the 53-bit quotient and guard/sticky from an exact 64-bit long division.
        let cast_l = self.next_tmp();
        let _ = writeln!(out, "  {cast_l} = sitofp i64 {lhs_val} to double");
        let cast_r = self.next_tmp();
        let _ = writeln!(out, "  {cast_r} = sitofp i64 {rhs_val} to double");
        let plain = self.next_tmp();
        let _ = writeln!(out, "  {plain} = fdiv double {cast_l}, {cast_r}");

        let limit: i64 = 1 << 53;
        let neg_limit: i64 = -limit;
        let lhs_big = self.exceeds_2_53(lhs_val, limit, neg_limit, out);
        let rhs_big = self.exceeds_2_53(rhs_val, limit, neg_limit, out);
        let big = self.next_tmp();
        let _ = writeln!(out, "  {big} = or i1 {lhs_big}, {rhs_big}");
        self.used_int_div_exact = true;
        let slow = self.next_tmp();
        let _ = writeln!(
            out,
            "  {slow} = call fastcc double @archx_i64_div_to_f64(i64 {lhs_val}, i64 {rhs_val})"
        );
        let res = self.next_tmp();
        let _ = writeln!(out, "  {res} = select i1 {big}, double {slow}, double {plain}");
        res
    }

    /// True when an already-emitted integer operand is a negative literal (so its SSA name is
    /// either `-N` or a constant-folded negative).
    pub(super) fn neg_int_literal(&self, val: &str) -> bool {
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
                BinOp::Mod if b != 0 => {
                    // Floor modulus, not truncating `srem`: the sign follows the divisor
                    // (`-7 % 3 == 2`, `7 % -3 == -2`). `wrapping_rem` handles MIN % -1 as 0.
                    let r = a.wrapping_rem(b);
                    Some(if r != 0 && (a ^ b) < 0 {
                        r.wrapping_add(b)
                    } else {
                        r
                    })
                }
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
            if self.is_compat() {
                self.emit_raise_builtin(
                    crate::exceptions::VALUE_ERROR,
                    "negative exponent in integer `**`",
                    out,
                );
            } else {
                let _ = writeln!(out, "  call void @archx_neg_exp_fail()");
                let _ = writeln!(out, "  unreachable");
                self.terminated = true;
            }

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
                if self.is_compat() {
                    self.emit_raise_builtin(crate::exceptions::OVERFLOW_ERROR, "integer overflow", out);
                } else {
                    let _ = writeln!(out, "  call void @archx_int_overflow_fail()");
                    let _ = writeln!(out, "  unreachable");
                    self.terminated = true;
                }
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
            if !self.is_compat() { self.used_div_zero_fail = true; }
            let dz = self.next_tmp();
            let _ = writeln!(out, "  {dz} = icmp eq i64 {rhs_val}, 0");
            let dz_lbl = self.fresh_label("fdiv.zero");
            let ok_lbl = self.fresh_label("fdiv.ok");
            self.emit_cond_br(&dz, &dz_lbl, &ok_lbl, out);

            self.start_block(&dz_lbl, out);
            if self.is_compat() {
                self.emit_raise_builtin(
                    crate::exceptions::ZERO_DIVISION_ERROR,
                    "integer division or modulo by zero",
                    out,
                );
            } else {
                let _ = writeln!(out, "  call void @archx_div_zero_fail()");
                let _ = writeln!(out, "  unreachable");
                self.terminated = true;
            }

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
            if self.is_compat() {
                self.emit_raise_builtin(crate::exceptions::OVERFLOW_ERROR, "integer division result too large for a 64-bit integer", out);
            } else {
                self.used_int_overflow_fail = true;
                let _ = writeln!(out, "  call void @archx_int_overflow_fail()");
                let _ = writeln!(out, "  unreachable");
                self.terminated = true;
            }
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
            if !self.is_compat() { self.used_div_zero_fail = true; }
            let dz = self.next_tmp();
            let _ = writeln!(out, "  {dz} = icmp eq i64 {rhs_val}, 0");
            let dz_lbl = self.fresh_label("mod.zero");
            let ok_lbl = self.fresh_label("mod.ok");
            self.emit_cond_br(&dz, &dz_lbl, &ok_lbl, out);

            self.start_block(&dz_lbl, out);
            if self.is_compat() {
                self.emit_raise_builtin(
                    crate::exceptions::ZERO_DIVISION_ERROR,
                    "integer modulo by zero",
                    out,
                );
            } else {
                let _ = writeln!(out, "  call void @archx_div_zero_fail()");
                let _ = writeln!(out, "  unreachable");
                self.terminated = true;
            }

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
                    let ok_lbl = self.fresh_label("div.after");
                    if self.is_compat() {
                        self.emit_raise_builtin(
                            crate::exceptions::ZERO_DIVISION_ERROR,
                            "division by zero",
                            out,
                        );
                    } else {
                        if !self.is_compat() { self.used_div_zero_fail = true; }
                        let _ = writeln!(out, "  call void @archx_div_zero_fail()");
                        let _ = writeln!(out, "  unreachable");
                        self.terminated = true;
                    }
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

            if !self.is_compat() { self.used_div_zero_fail = true; }
            let dz = self.next_tmp();
            let _ = writeln!(out, "  {dz} = icmp eq i64 {rhs_val}, 0");
            let dz_lbl = self.fresh_label("div.zero");
            let ok_lbl = self.fresh_label("div.ok");
            self.emit_cond_br(&dz, &dz_lbl, &ok_lbl, out);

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
        if self.is_compat() {
            self.emit_raise_builtin(crate::exceptions::OVERFLOW_ERROR, "integer overflow", out);
        } else {
            let _ = writeln!(out, "  call void @archx_int_overflow_fail()");
            let _ = writeln!(out, "  unreachable");
            self.terminated = true;
        }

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
