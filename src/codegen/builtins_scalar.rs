//! Scalar builtins: Python type conversions (`int`, `float`, `bool`) and the soft
//! math/value builtins (`abs`, `min`, `max`, `sum`, `round`, `divmod`, `sqrt`, `ord`,
//! `chr`, `bin`/`hex`/`oct`, wrapping arithmetic). Call dispatch (`gen_call`) and the
//! collection builtins stay in `calls.rs`.
use std::fmt::Write as _;

use crate::ast::*;
use crate::diag::{Diagnostic, Result, Span};

use super::*;

impl Codegen {
    pub(super) fn gen_conv_int(&mut self, args: &[Expr], span: Span, out: &mut String) -> Result<(Type, String)> {
        if args.is_empty() {
            return Ok((Type::Int, "0".to_string()));
        }
        if args.len() != 1 {
            return Err(Diagnostic::new("`int()` takes at most 1 argument", span));
        }
        let (ty, val) = self.eval_expr(&args[0], out)?;
        match ty {
            Type::Int => Ok((Type::Int, val)),
            Type::Float => {
                self.used_fptosi_sat = true;
                let r = self.next_tmp();
                let _ = writeln!(out, "  {r} = call i64 @llvm.fptosi.sat.i64.f64(double {val})");
                Ok((Type::Int, r))
            }
            Type::Bool => {
                let r = self.next_tmp();
                let _ = writeln!(out, "  {r} = zext i1 {val} to i64");
                Ok((Type::Int, r))
            }
            Type::Str => {
                self.used_int_from_str = true;
                let r = self.next_tmp();
                let _ = writeln!(out, "  {r} = call fastcc i64 @archx_int_from_str(%ArchxStr {val})");
                Ok((Type::Int, r))
            }
            Type::BigInt => {
                // CPython `int(big)` is the identity; Archx `int` is a machine word, so this is
                // the AX-027 narrowing boundary (OverflowError-style trap when it does not fit).
                let r = self.emit_bigint_narrow(&val, out);
                Ok((Type::Int, r))
            }
            Type::Any => {
                let u = self.emit_unbox_any(&Type::Int, &val, args[0].span, out)?;
                Ok((Type::Int, u))
            }
            other => Err(Diagnostic::new(
                format!("`int()` cannot convert `{}`", other.name()),
                args[0].span,
            )),
        }
    }

    pub(super) fn gen_conv_float(
        &mut self,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if args.is_empty() {
            return Ok((Type::Float, format_llvm_double(0.0)));
        }
        if args.len() != 1 {
            return Err(Diagnostic::new("`float()` takes at most 1 argument", span));
        }
        let (ty, val) = self.eval_expr(&args[0], out)?;
        match ty {
            Type::Float => Ok((Type::Float, val)),
            Type::Int => {
                let r = self.next_tmp();
                let _ = writeln!(out, "  {r} = sitofp i64 {val} to double");
                Ok((Type::Float, r))
            }
            Type::Bool => {
                let r = self.next_tmp();
                let _ = writeln!(out, "  {r} = uitofp i1 {val} to double");
                Ok((Type::Float, r))
            }
            Type::BigInt => {
                // CPython `float(big)`: OverflowError when the magnitude does not fit a double.
                self.used_bigint = true;
                let r = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {r} = call fastcc double @archx_bigint_to_f64(%ArchxBig {val})"
                );
                Ok((Type::Float, r))
            }
            Type::Str => {
                self.used_float_from_str = true;
                let r = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {r} = call fastcc double @archx_float_from_str(%ArchxStr {val})"
                );
                Ok((Type::Float, r))
            }
            Type::Any => {
                let u = self.emit_unbox_any(&Type::Float, &val, args[0].span, out)?;
                Ok((Type::Float, u))
            }
            other => Err(Diagnostic::new(
                format!("`float()` cannot convert `{}`", other.name()),
                args[0].span,
            )),
        }
    }

    pub(super) fn gen_conv_bool(
        &mut self,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if args.is_empty() {
            return Ok((Type::Bool, "false".to_string()));
        }
        if args.len() != 1 {
            return Err(Diagnostic::new("`bool()` takes at most 1 argument", span));
        }
        let (ty, val) = self.eval_expr(&args[0], out)?;
        match ty {
            Type::Bool => Ok((Type::Bool, val)),
            Type::Void => Ok((Type::Bool, "false".to_string())),
            Type::Int => {
                let r = self.next_tmp();
                let _ = writeln!(out, "  {r} = icmp ne i64 {val}, 0");
                Ok((Type::Bool, r))
            }
            Type::Float => {
                let r = self.next_tmp();
                let _ = writeln!(out, "  {r} = fcmp une double {val}, 0x0000000000000000");
                Ok((Type::Bool, r))
            }
            Type::Str => {
                let w0 = self.next_tmp();
                let _ = writeln!(out, "  {w0} = extractvalue %ArchxStr {val}, 0");
                let l = self.next_tmp();
                let _ = writeln!(out, "  {l} = and i64 {w0}, 4294967295");
                let r = self.next_tmp();
                let _ = writeln!(out, "  {r} = icmp ne i64 {l}, 0");
                Ok((Type::Bool, r))
            }
            Type::Array(_) => {
                let l = self.next_tmp();
                let _ = writeln!(out, "  {l} = extractvalue %ArchxVec {val}, 0");
                let r = self.next_tmp();
                let _ = writeln!(out, "  {r} = icmp sgt i64 {l}, 0");
                Ok((Type::Bool, r))
            }
            Type::Tuple(items) => Ok((Type::Bool, (!items.is_empty()).to_string())),
            Type::Dict(_, _) | Type::Set(_) => {
                let l = self.emit_dict_len(&val, out);
                let r = self.next_tmp();
                let _ = writeln!(out, "  {r} = icmp sgt i64 {l}, 0");
                Ok((Type::Bool, r))
            }
            Type::Any => {
                self.mark_runtime_type(&Type::Any);
                self.used_any_rt = true;
                let r = self.next_tmp();
                let _ = writeln!(out, "  {r} = call fastcc i1 @archx_any_truthy(%ArchxAny {val})");
                Ok((Type::Bool, r))
            }
            other => Err(Diagnostic::new(
                format!("`bool()` cannot convert `{}`", other.name()),
                args[0].span,
            )),
        }
    }

    /// `round(x)` / `round(x, ndigits)`. Python rounds half to even; this shifts by a
    /// sign-aware half, floors, then undoes the shift, which is exact for the common cases.
    pub(super) fn gen_builtin_round(
        &mut self,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if args.is_empty() || args.len() > 2 {
            return Err(Diagnostic::new(
                "`round()` takes 1 or 2 arguments: `round(x)` or `round(x, ndigits)`",
                span,
            ));
        }
        let (ty, val) = self.eval_expr(&args[0], out)?;
        let ndigits: Option<i64> = if args.len() == 2 {
            match self.eval_expr(&args[1], out)? {
                (Type::Int, v) => v.parse::<i64>().ok(),
                (t, _) => {
                    return Err(Diagnostic::new(
                        format!("`round()` ndigits must be `int`, found `{}`", t.name()),
                        args[1].span,
                    ))
                }
            }
        } else {
            None
        };
        match ty {
            Type::Int => match ndigits {
                None => Ok((Type::Int, val)),
                Some(d) if d >= 0 => Ok((Type::Int, val)),
                _ => {
                    let f = self.next_tmp();
                    let _ = writeln!(out, "  {f} = sitofp i64 {val} to double");
                    let r = self.emit_round_digits(&f, ndigits, out);
                    let back = self.next_tmp();
                    let _ = writeln!(out, "  {back} = fptosi double {r} to i64");
                    Ok((Type::Int, back))
                }
            },
            Type::Float => {
                let r = self.emit_round_digits(&val, ndigits, out);
                if ndigits.is_none() {
                    let back = self.next_tmp();
                    let _ = writeln!(out, "  {back} = fptosi double {r} to i64");
                    Ok((Type::Int, back))
                } else {
                    Ok((Type::Float, r))
                }
            }
            other => Err(Diagnostic::new(
                format!("`round()` expects `int` or `float`, found `{}`", other.name()),
                args[0].span,
            )),
        }
    }

    /// Round-half-away-from-zero at `ndigits` decimal places (then `floor` corrects the scale).
    pub(super) fn emit_round_digits(&mut self, x: &str, ndigits: Option<i64>, out: &mut String) -> String {
        let scale = match ndigits {
            None => "1.0".to_string(),
            Some(d) => {
                let e = self.next_tmp();
                let _ = writeln!(out, "  {e} = sitofp i64 {d} to double");
                self.used_pow_f64 = true;
                let p = self.next_tmp();
                let _ = writeln!(out, "  {p} = call double @llvm.pow.f64(double 1.0e1, double {e})");
                p
            }
        };
        let scaled = self.next_tmp();
        let _ = writeln!(out, "  {scaled} = fmul double {x}, {scale}");
        // `llvm.rint.f64` is round-half-to-even in the default FP environment, which is exactly
        // CPython's `round()` tie rule (`round(2.5) == 2`, `round(3.5) == 4`, `round(-2.5) == -2`).
        self.used_rint_f64 = true;
        let rounded = self.next_tmp();
        let _ = writeln!(out, "  {rounded} = call double @llvm.rint.f64(double {scaled})");
        let back = self.next_tmp();
        let _ = writeln!(out, "  {back} = fdiv double {rounded}, {scale}");
        back
    }

    /// `hex(n)`, `oct(n)`, `bin(n)` — Python's prefixed two's-complement representation.
    pub(super) fn gen_builtin_base_str(
        &mut self,
        args: &[Expr],
        base: u32,
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        let name = match base {
            16 => "hex",
            8 => "oct",
            _ => "bin",
        };
        if args.len() != 1 {
            return Err(Diagnostic::new(
                format!("`{name}()` takes exactly 1 argument"),
                span,
            ));
        }
        let (ty, val) = self.eval_expr(&args[0], out)?;
        if ty != Type::Int {
            return Err(Diagnostic::new(
                format!("`{name}()` expects an `int`, found `{}`", ty.name()),
                args[0].span,
            ));
        }
        self.used_int_to_base_str = true;
        let reg_arg = self.active_region_arg();
        let r = self.next_tmp();
        let _ = writeln!(
            out,
            "  {r} = call fastcc %ArchxStr @archx_int_to_base_str(i64 {val}, i32 {base}, ptr {reg_arg})"
        );
        self.stmt_temps.push(TempDrop {
            val: r.clone(),
            ty: Type::Str,
        });
        Ok((Type::Str, r))
    }

    /// `divmod(a, b)` — Python's floored quotient/remainder pair.
    pub(super) fn gen_builtin_divmod(
        &mut self,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if args.len() != 2 {
            return Err(Diagnostic::new("`divmod()` takes exactly 2 arguments", span));
        }
        let (aty, av) = self.eval_expr(&args[0], out)?;
        let (bty, bv) = self.eval_expr(&args[1], out)?;
        if aty != Type::Int || bty != Type::Int {
            return Err(Diagnostic::new(
                format!(
                    "`divmod()` expects two `int`s, found `{}` and `{}`",
                    aty.name(),
                    bty.name()
                ),
                span,
            ));
        }
        // Reuse the operator implementations so the semantics stay in exactly one place.
        let qv = self.emit_int_arith(BinOp::FloorDiv, &av, &bv, out);
        self.used_vec_type = true;
        let tuple_ty = Type::Tuple(vec![Type::Int, Type::Int]);
        self.mark_runtime_type(&tuple_ty);
        let rv = self.emit_int_arith(BinOp::Mod, &av, &bv, out);
        let tir = ir_type(&tuple_ty);
        let raw = self.next_tmp();
        let _ = writeln!(out, "  {raw} = insertvalue {tir} undef, i64 {qv}, 0");
        let full = self.next_tmp();
        let _ = writeln!(out, "  {full} = insertvalue {tir} {raw}, i64 {rv}, 1");
        Ok((tuple_ty, full))
    }

    pub(super) fn gen_builtin_abs(
        &mut self,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if args.len() != 1 {
            return Err(Diagnostic::new("`abs()` takes exactly 1 argument", span));
        }
        let (ty, val) = self.eval_expr(&args[0], out)?;
        match ty {
            Type::Int => {
                // `abs(i64::MIN)` has no representable result, and the naive `0 - val` wraps to
                // itself, so it would return a *negative* number (AX-002: a trapping language must
                // never answer with the wrong value). The negation goes through the checked
                // intrinsic, so the one input that cannot be represented raises instead.
                self.used_int_overflow_fail = true;
                let pair = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {pair} = call {{ i64, i1 }} @llvm.ssub.with.overflow.i64(i64 0, i64 {val})"
                );
                let sub = self.next_tmp();
                let _ = writeln!(out, "  {sub} = extractvalue {{ i64, i1 }} {pair}, 0");
                let ovf = self.next_tmp();
                let _ = writeln!(out, "  {ovf} = extractvalue {{ i64, i1 }} {pair}, 1");
                let neg = self.next_tmp();
                let _ = writeln!(out, "  {neg} = icmp slt i64 {val}, 0");
                let r = self.next_tmp();
                let _ = writeln!(out, "  {r} = select i1 {neg}, i64 {sub}, i64 {val}");
                let bad_lbl = self.fresh_label("abs.overflow");
                let ok_lbl = self.fresh_label("abs.ok");
                self.emit_cond_br(&ovf, &bad_lbl, &ok_lbl, out);
                self.start_block(&bad_lbl, out);
                let _ = writeln!(out, "  call void @archx_int_overflow_fail()");
                let _ = writeln!(out, "  unreachable");
                self.terminated = true;
                self.start_block(&ok_lbl, out);
                Ok((Type::Int, r))
            }
            Type::BigInt => {
                self.used_bigint = true;
                let r = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {r} = call fastcc %ArchxBig @archx_bigint_abs(%ArchxBig {val})"
                );
                self.stmt_temps.push(TempDrop {
                    val: r.clone(),
                    ty: Type::BigInt,
                });
                Ok((Type::BigInt, r))
            }
            Type::Float => {
                self.used_fabs_f64 = true;
                let r = self.next_tmp();
                let _ = writeln!(out, "  {r} = call double @llvm.fabs.f64(double {val})");
                Ok((Type::Float, r))
            }
            other => Err(Diagnostic::new(
                format!("`abs()` expects `int` or `float`, found `{}`", other.name()),
                args[0].span,
            )),
        }
    }

    pub(super) fn gen_builtin_sqrt(
        &mut self,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if args.len() != 1 {
            return Err(Diagnostic::new("`sqrt()` takes exactly 1 argument", span));
        }
        let (ty, val) = self.eval_expr(&args[0], out)?;
        let fval = match ty {
            Type::Float => val,
            Type::Int => {
                let c = self.next_tmp();
                let _ = writeln!(out, "  {c} = sitofp i64 {val} to double");
                c
            }
            other => {
                return Err(Diagnostic::new(
                    format!("`sqrt()` expects `float` or `int`, found `{}`", other.name()),
                    args[0].span,
                ));
            }
        };
        self.used_sqrt_f64 = true;
        let r = self.next_tmp();
        let _ = writeln!(out, "  {r} = call double @llvm.sqrt.f64(double {fval})");
        Ok((Type::Float, r))
    }

    pub(super) fn gen_builtin_minmax(
        &mut self,
        args: &[Expr],
        is_min: bool,
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        let fn_name = if is_min { "min" } else { "max" };
        if args.is_empty() {
            return Err(Diagnostic::new(
                format!("`{fn_name}()` expects at least 1 argument"),
                span,
            ));
        }
        if args.len() == 1 {
            let (ty, vec_val) = self.eval_expr(&args[0], out)?;
            let Type::Array(elem_ty) = ty else {
                return Err(Diagnostic::new(
                    format!(
                        "single-argument `{fn_name}(seq)` requires `list[int]` or `list[float]`"
                    ),
                    args[0].span,
                ));
            };
            if !matches!(*elem_ty, Type::Int | Type::Float) {
                return Err(Diagnostic::new(
                    format!(
                        "`{fn_name}()` requires `int` or `float` elements, found `{}`",
                        elem_ty.name()
                    ),
                    args[0].span,
                ));
            }
            self.used_pop_empty_fail = true;
            let len_v = self.next_tmp();
            let _ = writeln!(out, "  {len_v} = extractvalue %ArchxVec {vec_val}, 0");
            let empty = self.next_tmp();
            let _ = writeln!(out, "  {empty} = icmp sle i64 {len_v}, 0");
            let bad_lbl = self.fresh_label("mm.empty");
            let ok_lbl = self.fresh_label("mm.ok");
            self.emit_cond_br(&empty, &bad_lbl, &ok_lbl, out);
            self.start_block(&bad_lbl, out);
            let _ = writeln!(out, "  call void @archx_pop_empty_fail()");
            let _ = writeln!(out, "  unreachable");
            self.terminated = true;

            self.start_block(&ok_lbl, out);
            let data_p = self.next_tmp();
            let _ = writeln!(out, "  {data_p} = extractvalue %ArchxVec {vec_val}, 2");
            let ty_ir = ir_type(&elem_ty);
            let first = self.next_tmp();
            let _ = writeln!(out, "  {first} = load {ty_ir}, ptr {data_p}, align 8");
            let aslot = self.next_slot("mm.acc");
            let islot = self.next_slot("mm.idx");
            let _ = writeln!(self.allocas, "  {aslot} = alloca {ty_ir}, align 8");
            let _ = writeln!(self.allocas, "  {islot} = alloca i64, align 8");
            let _ = writeln!(out, "  store {ty_ir} {first}, ptr {aslot}, align 8");
            let _ = writeln!(out, "  store i64 1, ptr {islot}, align 8");

            let cl = self.fresh_label("mm.cond");
            let bl = self.fresh_label("mm.body");
            let el = self.fresh_label("mm.end");
            self.emit_br(&cl, out);
            self.start_block(&cl, out);
            let ci = self.next_tmp();
            let _ = writeln!(out, "  {ci} = load i64, ptr {islot}, align 8");
            let mc = self.next_tmp();
            let _ = writeln!(out, "  {mc} = icmp slt i64 {ci}, {len_v}");
            self.emit_cond_br(&mc, &bl, &el, out);

            self.start_block(&bl, out);
            let ep = self.next_tmp();
            let _ = writeln!(
                out,
                "  {ep} = getelementptr inbounds {ty_ir}, ptr {data_p}, i64 {ci}"
            );
            let cur = self.next_tmp();
            let _ = writeln!(out, "  {cur} = load {ty_ir}, ptr {ep}, align 8");
            let prev = self.next_tmp();
            let _ = writeln!(out, "  {prev} = load {ty_ir}, ptr {aslot}, align 8");
            let take = self.next_tmp();
            if *elem_ty == Type::Int {
                let pred = if is_min { "slt" } else { "sgt" };
                let _ = writeln!(out, "  {take} = icmp {pred} i64 {cur}, {prev}");
            } else {
                let pred = if is_min { "olt" } else { "ogt" };
                let _ = writeln!(out, "  {take} = fcmp {pred} double {cur}, {prev}");
            }
            let sel = self.next_tmp();
            let _ = writeln!(
                out,
                "  {sel} = select i1 {take}, {ty_ir} {cur}, {ty_ir} {prev}"
            );
            let _ = writeln!(out, "  store {ty_ir} {sel}, ptr {aslot}, align 8");
            let ni = self.next_tmp();
            let _ = writeln!(out, "  {ni} = add nuw nsw i64 {ci}, 1");
            let _ = writeln!(out, "  store i64 {ni}, ptr {islot}, align 8");
            self.emit_br(&cl, out);

            self.start_block(&el, out);
            let res = self.next_tmp();
            let _ = writeln!(out, "  {res} = load {ty_ir}, ptr {aslot}, align 8");
            return Ok((*elem_ty, res));
        }

        let (first_ty, mut acc) = self.eval_expr(&args[0], out)?;
        if !matches!(first_ty, Type::Int | Type::Float) {
            return Err(Diagnostic::new(
                format!(
                    "`{fn_name}()` expects `int` or `float`, found `{}`",
                    first_ty.name()
                ),
                args[0].span,
            ));
        }
        let ty_ir = ir_type(&first_ty);
        for arg in &args[1..] {
            let (ty, v) = self.eval_expr(arg, out)?;
            if ty != first_ty {
                return Err(Diagnostic::new(
                    format!(
                        "`{fn_name}()` arguments must have matching types (`{}` vs `{}`)",
                        first_ty.name(),
                        ty.name()
                    ),
                    arg.span,
                ));
            }
            let take = self.next_tmp();
            if first_ty == Type::Int {
                let pred = if is_min { "slt" } else { "sgt" };
                let _ = writeln!(out, "  {take} = icmp {pred} i64 {v}, {acc}");
            } else {
                let pred = if is_min { "olt" } else { "ogt" };
                let _ = writeln!(out, "  {take} = fcmp {pred} double {v}, {acc}");
            }
            let next_acc = self.next_tmp();
            let _ = writeln!(
                out,
                "  {next_acc} = select i1 {take}, {ty_ir} {v}, {ty_ir} {acc}"
            );
            acc = next_acc;
        }
        Ok((first_ty, acc))
    }

    pub(super) fn gen_builtin_sum(
        &mut self,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if args.is_empty() || args.len() > 2 {
            return Err(Diagnostic::new(
                "`sum()` expects 1 or 2 arguments (`sum(seq[, start])`)",
                span,
            ));
        }
        let (seq_ty, vec_val) = self.eval_expr(&args[0], out)?;
        let Type::Array(elem_ty) = seq_ty else {
            return Err(Diagnostic::new(
                format!(
                    "`sum()` expects `list[int]` or `list[float]`, found `{}`",
                    seq_ty.name()
                ),
                args[0].span,
            ));
        };
        if !matches!(*elem_ty, Type::Int | Type::Float) {
            return Err(Diagnostic::new(
                format!(
                    "`sum()` requires `int` or `float` elements, found `{}`",
                    elem_ty.name()
                ),
                args[0].span,
            ));
        }
        let init_val = if args.len() == 2 {
            let (sty, sv) = self.eval_expr(&args[1], out)?;
            if sty != *elem_ty {
                return Err(Diagnostic::new(
                    format!(
                        "`sum()` start value must match element type `{}`, found `{}`",
                        elem_ty.name(),
                        sty.name()
                    ),
                    args[1].span,
                ));
            }
            sv
        } else if *elem_ty == Type::Int {
            "0".to_string()
        } else {
            format_llvm_double(0.0)
        };

        let len_v = self.next_tmp();
        let _ = writeln!(out, "  {len_v} = extractvalue %ArchxVec {vec_val}, 0");
        let data_p = self.next_tmp();
        let _ = writeln!(out, "  {data_p} = extractvalue %ArchxVec {vec_val}, 2");
        let ty_ir = ir_type(&elem_ty);
        let aslot = self.next_slot("sum.acc");
        let islot = self.next_slot("sum.idx");
        let _ = writeln!(self.allocas, "  {aslot} = alloca {ty_ir}, align 8");
        let _ = writeln!(self.allocas, "  {islot} = alloca i64, align 8");
        let _ = writeln!(out, "  store {ty_ir} {init_val}, ptr {aslot}, align 8");
        let _ = writeln!(out, "  store i64 0, ptr {islot}, align 8");

        let cl = self.fresh_label("sum.cond");
        let bl = self.fresh_label("sum.body");
        let el = self.fresh_label("sum.end");
        self.emit_br(&cl, out);
        self.start_block(&cl, out);
        let ci = self.next_tmp();
        let _ = writeln!(out, "  {ci} = load i64, ptr {islot}, align 8");
        let mc = self.next_tmp();
        let _ = writeln!(out, "  {mc} = icmp slt i64 {ci}, {len_v}");
        self.emit_cond_br(&mc, &bl, &el, out);

        self.start_block(&bl, out);
        let ep = self.next_tmp();
        let _ = writeln!(
            out,
            "  {ep} = getelementptr inbounds {ty_ir}, ptr {data_p}, i64 {ci}"
        );
        let cur = self.next_tmp();
        let _ = writeln!(out, "  {cur} = load {ty_ir}, ptr {ep}, align 8");
        let prev = self.next_tmp();
        let _ = writeln!(out, "  {prev} = load {ty_ir}, ptr {aslot}, align 8");
        let nxt = self.next_tmp();
        if *elem_ty == Type::Int {
            let _ = writeln!(out, "  {nxt} = add i64 {prev}, {cur}");
        } else {
            let _ = writeln!(out, "  {nxt} = fadd double {prev}, {cur}");
        }
        let _ = writeln!(out, "  store {ty_ir} {nxt}, ptr {aslot}, align 8");
        let ni = self.next_tmp();
        let _ = writeln!(out, "  {ni} = add nuw nsw i64 {ci}, 1");
        let _ = writeln!(out, "  store i64 {ni}, ptr {islot}, align 8");
        self.emit_br(&cl, out);

        self.start_block(&el, out);
        let res = self.next_tmp();
        let _ = writeln!(out, "  {res} = load {ty_ir}, ptr {aslot}, align 8");
        Ok((*elem_ty, res))
    }

    /// `wrapping_add/sub/mul(a, b)` — explicit modular `i64` arithmetic (AX-002).
    ///
    /// The default contract is that `int` traps rather than wrapping, because a wrapped value is a
    /// *wrong answer* with no signal. That contract is right for almost every program, but it leaves
    /// none for the programs that genuinely mean modular arithmetic: hashing, PRNGs, checksums,
    /// bit-mixing. Those programs previously had no legal way to say so, so they either avoided the
    /// language or reached for a different bit width.
    ///
    /// This is the way to say so. It is deliberately explicit and deliberately loud:
    ///
    /// * **native dialect only.** A compat module promises CPython's arbitrary-precision `int`, where
    ///   `2**63` is `9223372036854775808`; wrapping to a negative number would be a wrong answer in
    ///   that contract, so the name is rejected there with an explanation rather than quietly doing
    ///   something the module never agreed to.
    /// * **the artifact records it.** Emitting `wrapping_add` sets `archx.wrapping` in the module
    ///   flags, so a binary that depends on modular arithmetic is identifiable without the source.
    ///
    /// Two constant operands are folded with `wrapping_*` at compile time, so `wrapping_add(MAX, 1)`
    /// is a literal and costs nothing.
    pub(super) fn gen_builtin_wrapping(
        &mut self,
        name: &str,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        // The table decides (AX-016); this is not a special case local to the builtin.
        if !matches!(
            crate::dialect_rules::value(
                crate::dialect_rules::Rule::WrappingOptOut,
                self.dialect
            ),
            crate::dialect_rules::RuleValue::Allowed
        ) {
            return Err(Diagnostic::new(
                format!(
                    "`{name}()` is native-only: a `compat` module promises CPython's arbitrary-precision \
                     `int`, where wrapping would be a wrong answer. Change the directive to \
                     `dialect=native`, or keep the trapping arithmetic"
                ),
                span,
            ));
        }
        if args.len() != 2 {
            return Err(Diagnostic::new(
                format!("`{name}()` takes exactly 2 arguments"),
                span,
            ));
        }
        let (lt, lv) = self.eval_expr(&args[0], out)?;
        let (rt, rv) = self.eval_expr(&args[1], out)?;
        for (ty, expr, which) in [(&lt, &args[0], "first"), (&rt, &args[1], "second")] {
            if *ty != Type::Int {
                return Err(Diagnostic::new(
                    format!("`{name}()` {which} argument must be `int`, found `{}`", ty.name()),
                    expr.span,
                ));
            }
        }

        // Set before folding: the flag records that the *source* opted out, and a fold that removes
        // the instruction entirely must not erase that fact from the artifact.
        self.used_wrapping = true;
        let folded = match (lv.parse::<i64>(), rv.parse::<i64>()) {
            (Ok(a), Ok(b)) => Some(match name {
                "wrapping_add" => a.wrapping_add(b),
                "wrapping_sub" => a.wrapping_sub(b),
                _ => a.wrapping_mul(b),
            }),
            _ => None,
        };
        if let Some(value) = folded {
            return Ok((Type::Int, value.to_string()));
        }

        // The plain instruction is exactly LLVM's modular arithmetic; no `nsw`/`nuw` attribute may
        // appear, since either would let the backend assume the wrap cannot happen.
        let instr = match name {
            "wrapping_add" => "add",
            "wrapping_sub" => "sub",
            _ => "mul",
        };
        let dst = self.next_tmp();
        let _ = writeln!(out, "  {dst} = {instr} i64 {lv}, {rv}");
        Ok((Type::Int, dst))
    }

    pub(super) fn gen_builtin_ord(
        &mut self,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if args.len() != 1 {
            return Err(Diagnostic::new("`ord()` takes exactly 1 argument", span));
        }
        let (ty, val) = self.eval_expr(&args[0], out)?;
        if ty != Type::Str {
            return Err(Diagnostic::new(
                format!("`ord()` expects a 1-character `str`, found `{}`", ty.name()),
                args[0].span,
            ));
        }
        // AX-028: compat `ord` returns the code point (a 1-code-point string may be 1-4 bytes).
        if self.dialect.str_code_points() {
            self.used_str_cp = true;
            let r = self.next_tmp();
            let _ = writeln!(out, "  {r} = call fastcc i64 @archx_str_ord(%ArchxStr {val})");
            return Ok((Type::Int, r));
        }
        self.used_parse_fail = true;
        let w0 = self.next_tmp();
        let _ = writeln!(out, "  {w0} = extractvalue %ArchxStr {val}, 0");
        let l = self.next_tmp();
        let _ = writeln!(out, "  {l} = and i64 {w0}, 4294967295");
        let ok = self.next_tmp();
        let _ = writeln!(out, "  {ok} = icmp eq i64 {l}, 1");
        let ok_lbl = self.fresh_label("ord.ok");
        let bad_lbl = self.fresh_label("ord.bad");
        self.emit_cond_br(&ok, &ok_lbl, &bad_lbl, out);
        self.start_block(&bad_lbl, out);
        let _ = writeln!(out, "  call void @archx_parse_fail()");
        let _ = writeln!(out, "  unreachable");
        self.terminated = true;
        self.start_block(&ok_lbl, out);
        let sh = self.next_tmp();
        let _ = writeln!(out, "  {sh} = lshr i64 {w0}, 32");
        let ch = self.next_tmp();
        let _ = writeln!(out, "  {ch} = and i64 {sh}, 255");
        Ok((Type::Int, ch))
    }

    pub(super) fn gen_builtin_chr(
        &mut self,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if args.len() != 1 {
            return Err(Diagnostic::new("`chr()` takes exactly 1 argument", span));
        }
        let (ty, val) = self.eval_expr(&args[0], out)?;
        let val = if ty == Type::BigInt {
            self.emit_bigint_narrow(&val, out)
        } else {
            val
        };
        if ty != Type::Int && ty != Type::BigInt {
            return Err(Diagnostic::new(
                format!("`chr()` expects `int`, found `{}`", ty.name()),
                args[0].span,
            ));
        }
        // AX-028: compat `chr` encodes a Unicode scalar value as UTF-8 (native keeps bytes).
        if self.dialect.str_code_points() {
            self.used_str_cp = true;
            self.used_str_type = true;
            let r = self.next_tmp();
            let _ = writeln!(out, "  {r} = call fastcc %ArchxStr @archx_str_chr(i64 {val})");
            return Ok((Type::Str, r));
        }
        self.used_str_type = true;
        self.used_parse_fail = true;
        let bad = self.next_tmp();
        let _ = writeln!(out, "  {bad} = icmp ugt i64 {val}, 255");
        let bad_lbl = self.fresh_label("chr.bad");
        let ok_lbl = self.fresh_label("chr.ok");
        self.emit_cond_br(&bad, &bad_lbl, &ok_lbl, out);
        self.start_block(&bad_lbl, out);
        let _ = writeln!(out, "  call void @archx_parse_fail()");
        let _ = writeln!(out, "  unreachable");
        self.terminated = true;
        self.start_block(&ok_lbl, out);
        let sh = self.next_tmp();
        let _ = writeln!(out, "  {sh} = shl nuw i64 {val}, 32");
        let w0 = self.next_tmp();
        let _ = writeln!(out, "  {w0} = or i64 {sh}, 1");
        let s0 = self.next_tmp();
        let _ = writeln!(out, "  {s0} = insertvalue %ArchxStr poison, i64 {w0}, 0");
        let s1 = self.next_tmp();
        let _ = writeln!(out, "  {s1} = insertvalue %ArchxStr {s0}, i64 0, 1");
        Ok((Type::Str, s1))
    }

    // ---------------- Core `len` / `push` / `pop` ----------------------------

}
