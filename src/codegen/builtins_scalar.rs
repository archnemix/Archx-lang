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
        if args.len() == 2 {
            let (ty, val) = self.eval_expr(&args[0], out)?;
            if ty != Type::Str {
                return Err(Diagnostic::new(
                    format!("`int(x, base)` expects `str`, found `{}`", ty.name()),
                    args[0].span,
                ));
            }
            let (bty, bval) = self.eval_expr(&args[1], out)?;
            if bty != Type::Int {
                return Err(Diagnostic::new(
                    format!("`int(x, base)` expects `int` base, found `{}`", bty.name()),
                    args[1].span,
                ));
            }
            self.used_int_from_str = true;
            let r = self.next_tmp();
            let _ = writeln!(
                out,
                "  {r} = call fastcc i64 @archx_int_from_str(%ArchxStr {val}, i64 {bval})"
            );
            self.emit_exc_check(span.line, out);
            return Ok((Type::Int, r));
        }
        if args.len() != 1 {
            return Err(Diagnostic::new("`int()` takes at most 1 argument", span));
        }
        let (ty, val) = self.eval_expr(&args[0], out)?;
        match ty {
            Type::Int => Ok((Type::Int, val)),
            Type::Float => {
                // AX-069: CPython `int(float)` truncates toward zero and raises ValueError for
                // NaN / OverflowError when out of i64 range; the old saturating fptosi silently
                // returned i64::MAX/MIN or 0 for NaN. Native traps (exit 101) instead.
                let r = self.emit_float_to_i64_checked(&val, out);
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
                let _ = writeln!(out, "  {r} = call fastcc i64 @archx_int_from_str(%ArchxStr {val}, i64 10)");
                self.emit_exc_check(span.line, out);
                Ok((Type::Int, r))
            }
            Type::BigInt => {
                // CPython `int(big)` is the identity; Archx `int` is a machine word, so this is
                // the AX-027 narrowing boundary (OverflowError-style trap when it does not fit).
                let r = self.emit_bigint_narrow(&val, out);
                Ok((Type::Int, r))
            }
            Type::Any => {
                let u = self.emit_conv_int_from_any(&val, span, out);
                Ok((Type::Int, u))
            }
            other => Err(Diagnostic::new(
                format!("`int()` cannot convert `{}`", other.name()),
                args[0].span,
            )),
        }
    }

    /// Dynamic `int(any)`: dispatches on the `%ArchxAny` tag instead of requiring the value to
    /// already be an `int`. Mirroring Python, bool/float/str/bigint inputs convert (with the
    /// same checked conversion and exception semantics as their static counterparts); containers,
    /// None and functions raise `TypeError` (native traps) instead of the old bogus unbox.
    fn emit_conv_int_from_any(&mut self, val: &str, span: Span, out: &mut String) -> String {
        self.mark_runtime_type(&Type::Any);
        self.used_any_rt = true;
        self.used_str_type = true;
        let tag = self.next_tmp();
        let _ = writeln!(out, "  {tag} = extractvalue %ArchxAny {val}, 0");
        let w1 = self.next_tmp();
        let _ = writeln!(out, "  {w1} = extractvalue %ArchxAny {val}, 1");
        let slot = self.next_slot("any.intconv.slot");
        let _ = writeln!(self.allocas, "  {slot} = alloca i64, align 8");
        let _ = writeln!(out, "  store i64 0, ptr {slot}, align 8");
        let done = self.fresh_label("any.intconv.done");

        let check_int = self.next_tmp();
        let _ = writeln!(out, "  {check_int} = icmp eq i64 {tag}, 2");
        let int_blk = self.fresh_label("any.intconv.int");
        let c1 = self.fresh_label("any.intconv.c1");
        self.emit_cond_br(&check_int, &int_blk, &c1, out);
        self.start_block(&int_blk, out);
        let _ = writeln!(out, "  store i64 {w1}, ptr {slot}, align 8");
        self.emit_br(&done, out);

        self.start_block(&c1, out);
        let check_bool = self.next_tmp();
        let _ = writeln!(out, "  {check_bool} = icmp eq i64 {tag}, 1");
        let bool_blk = self.fresh_label("any.intconv.bool");
        let c2 = self.fresh_label("any.intconv.c2");
        self.emit_cond_br(&check_bool, &bool_blk, &c2, out);
        self.start_block(&bool_blk, out);
        let bval = self.next_tmp();
        let _ = writeln!(out, "  {bval} = and i64 {w1}, 1");
        let _ = writeln!(out, "  store i64 {bval}, ptr {slot}, align 8");
        self.emit_br(&done, out);

        self.start_block(&c2, out);
        let check_float = self.next_tmp();
        let _ = writeln!(out, "  {check_float} = icmp eq i64 {tag}, 3");
        let float_blk = self.fresh_label("any.intconv.float");
        let c3 = self.fresh_label("any.intconv.c3");
        self.emit_cond_br(&check_float, &float_blk, &c3, out);
        self.start_block(&float_blk, out);
        let fv = self.next_tmp();
        let _ = writeln!(out, "  {fv} = bitcast i64 {w1} to double");
        let iv = self.emit_float_to_i64_checked(&fv, out);
        let _ = writeln!(out, "  store i64 {iv}, ptr {slot}, align 8");
        self.emit_br(&done, out);

        self.start_block(&c3, out);
        let check_str = self.next_tmp();
        let _ = writeln!(out, "  {check_str} = icmp eq i64 {tag}, 4");
        let str_blk = self.fresh_label("any.intconv.str");
        let c4 = self.fresh_label("any.intconv.c4");
        self.emit_cond_br(&check_str, &str_blk, &c4, out);
        self.start_block(&str_blk, out);
        let w2 = self.next_tmp();
        let _ = writeln!(out, "  {w2} = extractvalue %ArchxAny {val}, 2");
        let s0 = self.next_tmp();
        let _ = writeln!(out, "  {s0} = insertvalue %ArchxStr poison, i64 {w1}, 0");
        let s1 = self.next_tmp();
        let _ = writeln!(out, "  {s1} = insertvalue %ArchxStr {s0}, i64 {w2}, 1");
        self.used_int_from_str = true;
        let parsed = self.next_tmp();
        let _ = writeln!(
            out,
            "  {parsed} = call fastcc i64 @archx_int_from_str(%ArchxStr {s1}, i64 10)"
        );
        self.emit_exc_check(span.line, out);
        let _ = writeln!(out, "  store i64 {parsed}, ptr {slot}, align 8");
        self.emit_br(&done, out);

        self.start_block(&c4, out);
        let check_big = self.next_tmp();
        let _ = writeln!(out, "  {check_big} = icmp eq i64 {tag}, 8");
        let big_blk = self.fresh_label("any.intconv.big");
        let fail_blk = self.fresh_label("any.intconv.fail");
        self.emit_cond_br(&check_big, &big_blk, &fail_blk, out);
        self.start_block(&big_blk, out);
        self.used_bigint = true;
        let w2b = self.next_tmp();
        let _ = writeln!(out, "  {w2b} = extractvalue %ArchxAny {val}, 2");
        let hp = self.next_tmp();
        let _ = writeln!(out, "  {hp} = inttoptr i64 {w2b} to ptr");
        let b0 = self.next_tmp();
        let _ = writeln!(out, "  {b0} = insertvalue %ArchxBig poison, i64 {w1}, 0");
        let b1 = self.next_tmp();
        let _ = writeln!(out, "  {b1} = insertvalue %ArchxBig {b0}, ptr {hp}, 1");
        let narrowed = self.emit_bigint_narrow(&b1, out);
        let _ = writeln!(out, "  store i64 {narrowed}, ptr {slot}, align 8");
        self.emit_br(&done, out);

        self.start_block(&fail_blk, out);
        self.emit_dynamic_type_fail(
            "int() argument must be a string or a real number, not an unsupported value",
            span,
            out,
        );
        self.terminated = true;

        self.start_block(&done, out);
        let result = self.next_tmp();
        let _ = writeln!(out, "  {result} = load i64, ptr {slot}, align 8");
        result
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
                // CPython `float(big)`: correctly rounded, OverflowError when out of double range.
                let r = self.emit_bigint_to_f64_checked(&val, out);
                Ok((Type::Float, r))
            }
            Type::Str => {
                self.used_float_from_str = true;
                let r = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {r} = call fastcc double @archx_float_from_str(%ArchxStr {val})"
                );
                self.emit_exc_check(span.line, out);
                Ok((Type::Float, r))
            }
            Type::Any => {
                let u = self.emit_conv_float_from_any(&val, span, out);
                Ok((Type::Float, u))
            }
            other => Err(Diagnostic::new(
                format!("`float()` cannot convert `{}`", other.name()),
                args[0].span,
            )),
        }
    }

    /// Dynamic `float(any)`: dispatches on the `%ArchxAny` tag, converting bool/int/str/bigint
    /// and returning a stored float unchanged; other tags raise `TypeError` (native traps).
    fn emit_conv_float_from_any(&mut self, val: &str, span: Span, out: &mut String) -> String {
        self.mark_runtime_type(&Type::Any);
        self.used_any_rt = true;
        self.used_str_type = true;
        let tag = self.next_tmp();
        let _ = writeln!(out, "  {tag} = extractvalue %ArchxAny {val}, 0");
        let w1 = self.next_tmp();
        let _ = writeln!(out, "  {w1} = extractvalue %ArchxAny {val}, 1");
        let slot = self.next_slot("any.fltconv.slot");
        let _ = writeln!(self.allocas, "  {slot} = alloca double, align 8");
        let _ = writeln!(
            out,
            "  store double 0x0000000000000000, ptr {slot}, align 8"
        );
        let done = self.fresh_label("any.fltconv.done");

        let check_flt = self.next_tmp();
        let _ = writeln!(out, "  {check_flt} = icmp eq i64 {tag}, 3");
        let flt_blk = self.fresh_label("any.fltconv.flt");
        let c1 = self.fresh_label("any.fltconv.c1");
        self.emit_cond_br(&check_flt, &flt_blk, &c1, out);
        self.start_block(&flt_blk, out);
        let fv = self.next_tmp();
        let _ = writeln!(out, "  {fv} = bitcast i64 {w1} to double");
        let _ = writeln!(out, "  store double {fv}, ptr {slot}, align 8");
        self.emit_br(&done, out);

        self.start_block(&c1, out);
        let check_int = self.next_tmp();
        let _ = writeln!(out, "  {check_int} = icmp eq i64 {tag}, 2");
        let int_blk = self.fresh_label("any.fltconv.int");
        let c2 = self.fresh_label("any.fltconv.c2");
        self.emit_cond_br(&check_int, &int_blk, &c2, out);
        self.start_block(&int_blk, out);
        let iv = self.next_tmp();
        let _ = writeln!(out, "  {iv} = sitofp i64 {w1} to double");
        let _ = writeln!(out, "  store double {iv}, ptr {slot}, align 8");
        self.emit_br(&done, out);

        self.start_block(&c2, out);
        let check_bool = self.next_tmp();
        let _ = writeln!(out, "  {check_bool} = icmp eq i64 {tag}, 1");
        let bool_blk = self.fresh_label("any.fltconv.bool");
        let c3 = self.fresh_label("any.fltconv.c3");
        self.emit_cond_br(&check_bool, &bool_blk, &c3, out);
        self.start_block(&bool_blk, out);
        let bv = self.next_tmp();
        let _ = writeln!(out, "  {bv} = sitofp i64 {w1} to double");
        let _ = writeln!(out, "  store double {bv}, ptr {slot}, align 8");
        self.emit_br(&done, out);

        self.start_block(&c3, out);
        let check_str = self.next_tmp();
        let _ = writeln!(out, "  {check_str} = icmp eq i64 {tag}, 4");
        let str_blk = self.fresh_label("any.fltconv.str");
        let c4 = self.fresh_label("any.fltconv.c4");
        self.emit_cond_br(&check_str, &str_blk, &c4, out);
        self.start_block(&str_blk, out);
        let w2 = self.next_tmp();
        let _ = writeln!(out, "  {w2} = extractvalue %ArchxAny {val}, 2");
        let s0 = self.next_tmp();
        let _ = writeln!(out, "  {s0} = insertvalue %ArchxStr poison, i64 {w1}, 0");
        let s1 = self.next_tmp();
        let _ = writeln!(out, "  {s1} = insertvalue %ArchxStr {s0}, i64 {w2}, 1");
        self.used_float_from_str = true;
        let parsed = self.next_tmp();
        let _ = writeln!(
            out,
            "  {parsed} = call fastcc double @archx_float_from_str(%ArchxStr {s1})"
        );
        self.emit_exc_check(span.line, out);
        let _ = writeln!(out, "  store double {parsed}, ptr {slot}, align 8");
        self.emit_br(&done, out);

        self.start_block(&c4, out);
        let check_big = self.next_tmp();
        let _ = writeln!(out, "  {check_big} = icmp eq i64 {tag}, 8");
        let big_blk = self.fresh_label("any.fltconv.big");
        let fail_blk = self.fresh_label("any.fltconv.fail");
        self.emit_cond_br(&check_big, &big_blk, &fail_blk, out);
        self.start_block(&big_blk, out);
        self.used_bigint = true;
        let w2b = self.next_tmp();
        let _ = writeln!(out, "  {w2b} = extractvalue %ArchxAny {val}, 2");
        let hp = self.next_tmp();
        let _ = writeln!(out, "  {hp} = inttoptr i64 {w2b} to ptr");
        let b0 = self.next_tmp();
        let _ = writeln!(out, "  {b0} = insertvalue %ArchxBig poison, i64 {w1}, 0");
        let b1 = self.next_tmp();
        let _ = writeln!(out, "  {b1} = insertvalue %ArchxBig {b0}, ptr {hp}, 1");
        let converted = self.emit_bigint_to_f64_checked(&b1, out);
        let _ = writeln!(out, "  store double {converted}, ptr {slot}, align 8");
        self.emit_br(&done, out);

        self.start_block(&fail_blk, out);
        self.emit_dynamic_type_fail(
            "float() argument must be a string or a real number, not an unsupported value",
            span,
            out,
        );
        self.terminated = true;

        self.start_block(&done, out);
        let result = self.next_tmp();
        let _ = writeln!(out, "  {result} = load double, ptr {slot}, align 8");
        result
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
        Ok((Type::Bool, self.emit_truthy_value(&ty, &val, args[0].span, out)?))
    }

    /// CPython truthiness for a static value, shared by `bool(x)` and (in compat) `if`/`while`
    /// and short-circuit conditions. Native dialect keeps conditions strictly `bool`.
    pub(super) fn emit_truthy_value(
        &mut self,
        ty: &Type,
        val: &str,
        span: Span,
        out: &mut String,
    ) -> Result<String> {
        Ok(match ty {
            Type::Bool => val.to_string(),
            Type::Void => "false".to_string(),
            Type::Int => {
                let r = self.next_tmp();
                let _ = writeln!(out, "  {r} = icmp ne i64 {val}, 0");
                r
            }
            Type::Float => {
                let r = self.next_tmp();
                let _ = writeln!(out, "  {r} = fcmp une double {val}, 0x0000000000000000");
                r
            }
            Type::Str => {
                let w0 = self.next_tmp();
                let _ = writeln!(out, "  {w0} = extractvalue %ArchxStr {val}, 0");
                let l = self.next_tmp();
                let _ = writeln!(out, "  {l} = and i64 {w0}, 4294967295");
                let r = self.next_tmp();
                let _ = writeln!(out, "  {r} = icmp ne i64 {l}, 0");
                r
            }
            Type::Array(_) => {
                let l = self.next_tmp();
                let _ = writeln!(out, "  {l} = extractvalue %ArchxVec {val}, 0");
                let r = self.next_tmp();
                let _ = writeln!(out, "  {r} = icmp sgt i64 {l}, 0");
                r
            }
            Type::Tuple(items) => (!items.is_empty()).to_string(),
            Type::Dict(_, _) | Type::Set(_) => {
                let l = self.emit_dict_len(val, out);
                let r = self.next_tmp();
                let _ = writeln!(out, "  {r} = icmp sgt i64 {l}, 0");
                r
            }
            Type::Any => {
                self.mark_runtime_type(&Type::Any);
                self.used_any_rt = true;
                let r = self.next_tmp();
                let _ = writeln!(out, "  {r} = call fastcc i1 @archx_any_truthy(%ArchxAny {val})");
                r
            }
            other => {
                return Err(Diagnostic::new(
                    format!("`bool()` cannot convert `{}`", other.name()),
                    span,
                ))
            }
        })
    }

    /// AX-069: checked float -> i64 conversion shared by `int(x)` and `round(x)`.
    /// In compat, NaN raises ValueError and out-of-range/infinity raises OverflowError (CPython's
    /// behavior); in native the same conditions trap with exit 101. The actual `fptosi` only runs
    /// after the range check, so it is never UB and never silently saturates.
    pub(super) fn emit_float_to_i64_checked(&mut self, val: &str, out: &mut String) -> String {
        // Keep the declaration available: the `%ArchxAny` hash helper still names the intrinsic.
        self.used_fptosi_sat = true;
        let nan = self.next_tmp();
        let _ = writeln!(out, "  {nan} = fcmp uno double {val}, {val}");
        let nan_lbl = self.fresh_label("ftoi.nan");
        let range_lbl = self.fresh_label("ftoi.range");
        self.emit_cond_br(&nan, &nan_lbl, &range_lbl, out);
        self.start_block(&nan_lbl, out);
        if self.is_compat() {
            self.emit_raise_builtin(
                crate::exceptions::VALUE_ERROR,
                "cannot convert float NaN to integer",
                out,
            );
        } else {
            self.used_int_overflow_fail = true;
            let _ = writeln!(out, "  call void @archx_int_overflow_fail()");
            let _ = writeln!(out, "  unreachable");
            self.terminated = true;
        }
        self.start_block(&range_lbl, out);
        let hi = self.next_tmp();
        let _ = writeln!(out, "  {hi} = fcmp oge double {val}, 0x43E0000000000000");
        let lo = self.next_tmp();
        let _ = writeln!(out, "  {lo} = fcmp olt double {val}, 0xC3E0000000000000");
        let bad = self.next_tmp();
        let _ = writeln!(out, "  {bad} = or i1 {hi}, {lo}");
        let bad_lbl = self.fresh_label("ftoi.ovf");
        let ok_lbl = self.fresh_label("ftoi.ok");
        self.emit_cond_br(&bad, &bad_lbl, &ok_lbl, out);
        self.start_block(&bad_lbl, out);
        if self.is_compat() {
            self.emit_raise_builtin(
                crate::exceptions::OVERFLOW_ERROR,
                "cannot convert float infinity to integer",
                out,
            );
        } else {
            self.used_int_overflow_fail = true;
            let _ = writeln!(out, "  call void @archx_int_overflow_fail()");
            let _ = writeln!(out, "  unreachable");
            self.terminated = true;
        }
        self.start_block(&ok_lbl, out);
        let r = self.next_tmp();
        let _ = writeln!(out, "  {r} = fptosi double {val} to i64");
        r
    }

    /// AX-069: `round(x, ndigits)` / `round(x)`.
    ///
    /// * `round(int)` and `round(int, ndigits >= 0)` are exact identities.
    /// * `round(float, ndigits)` uses the decimal-exact runtime helper (`snprintf %.*f` +
    ///   `strtod`) so ties and large magnitudes match CPython (`round(2.675, 2) == 2.67`).
    /// * `round(float)` rounds to an integer via ties-to-even `rint`, then performs the checked
    ///   conversion (ValueError for NaN, OverflowError for infinity / out-of-i64-range).
    /// * `round(int, ndigits < 0)` rounds in integer arithmetic with half-to-even ties, never by
    ///   converting through `double` (which lost bits above 2^53 and mis-handled negative digits).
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
        if args.len() == 1 {
            return match ty {
                Type::Int => Ok((Type::Int, val)),
                Type::Float => {
                    self.used_rint_f64 = true;
                    let rounded = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {rounded} = call double @llvm.rint.f64(double {val})"
                    );
                    let back = self.emit_float_to_i64_checked(&rounded, out);
                    Ok((Type::Int, back))
                }
                other => Err(Diagnostic::new(
                    format!("`round()` expects `int` or `float`, found `{}`", other.name()),
                    args[0].span,
                )),
            };
        }
        let (dty, dval) = self.eval_expr(&args[1], out)?;
        if dty != Type::Int {
            return Err(Diagnostic::new(
                format!("`round()` ndigits must be `int`, found `{}`", dty.name()),
                args[1].span,
            ));
        }
        match ty {
            Type::Int => {
                let r = self.emit_round_i64_ndigits(&val, &dval, out);
                Ok((Type::Int, r))
            }
            Type::Float => {
                self.used_round_f64 = true;
                self.used_pow_f64 = true;
                let r = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {r} = call fastcc double @archx_round_f64_ndigits(double {val}, i64 {dval})"
                );
                Ok((Type::Float, r))
            }
            other => Err(Diagnostic::new(
                format!("`round()` expects `int` or `float`, found `{}`", other.name()),
                args[0].span,
            )),
        }
    }

    /// AX-069: integer `round(x, ndigits)` for `ndigits < 0` (and runtime `ndigits`):
    /// nearest multiple of `10**k` with ties to the even quotient, computed purely in `i64`
    /// arithmetic with a checked final multiply. `k >= 20` always rounds to 0 (i64 magnitude is
    /// below 5*10^19); `k == 19` can only round to 0 or overflow to 10^19.
    pub(super) fn emit_round_i64_ndigits(&mut self, val: &str, nd: &str, out: &mut String) -> String {
        self.used_smul_ovf = true;
        let slot = self.next_slot("round.i.slot");
        let _ = writeln!(self.allocas, "  {slot} = alloca i64, align 8");
        let _ = writeln!(out, "  store i64 {val}, ptr {slot}, align 8");
        let done_lbl = self.fresh_label("round.i.done");
        let neg = self.next_tmp();
        let _ = writeln!(out, "  {neg} = icmp slt i64 {nd}, 0");
        let neg_lbl = self.fresh_label("round.i.neg");
        self.emit_cond_br(&neg, &neg_lbl, &done_lbl, out);

        self.start_block(&neg_lbl, out);
        let k = self.next_tmp();
        let _ = writeln!(out, "  {k} = sub i64 0, {nd}");
        let ge20 = self.next_tmp();
        let _ = writeln!(out, "  {ge20} = icmp sge i64 {k}, 20");
        let zero_lbl = self.fresh_label("round.i.zero20");
        let chk19_lbl = self.fresh_label("round.i.chk19");
        self.emit_cond_br(&ge20, &zero_lbl, &chk19_lbl, out);

        self.start_block(&chk19_lbl, out);
        let is19 = self.next_tmp();
        let _ = writeln!(out, "  {is19} = icmp eq i64 {k}, 19");
        let k19_lbl = self.fresh_label("round.i.k19");
        let loop_pre_lbl = self.fresh_label("round.i.pre");
        self.emit_cond_br(&is19, &k19_lbl, &loop_pre_lbl, out);

        self.start_block(&k19_lbl, out);
        let gt = self.next_tmp();
        let _ = writeln!(out, "  {gt} = icmp sgt i64 {val}, 5000000000000000000");
        let lt = self.next_tmp();
        let _ = writeln!(out, "  {lt} = icmp slt i64 {val}, -5000000000000000000");
        let ovf = self.next_tmp();
        let _ = writeln!(out, "  {ovf} = or i1 {gt}, {lt}");
        let k19_ovf_lbl = self.fresh_label("round.i.k19ovf");
        let k19_ok_lbl = self.fresh_label("round.i.k19ok");
        self.emit_cond_br(&ovf, &k19_ovf_lbl, &k19_ok_lbl, out);
        self.start_block(&k19_ovf_lbl, out);
        if self.is_compat() {
            self.emit_raise_builtin(crate::exceptions::OVERFLOW_ERROR, "integer overflow", out);
        } else {
            self.used_int_overflow_fail = true;
            let _ = writeln!(out, "  call void @archx_int_overflow_fail()");
            let _ = writeln!(out, "  unreachable");
            self.terminated = true;
        }
        self.start_block(&k19_ok_lbl, out);
        let _ = writeln!(out, "  store i64 0, ptr {slot}, align 8");
        self.emit_br(&done_lbl, out);

        self.start_block(&loop_pre_lbl, out);
        let p_slot = self.next_slot("round.i.p");
        let c_slot = self.next_slot("round.i.c");
        let _ = writeln!(self.allocas, "  {p_slot} = alloca i64, align 8");
        let _ = writeln!(self.allocas, "  {c_slot} = alloca i64, align 8");
        let _ = writeln!(out, "  store i64 1, ptr {p_slot}, align 8");
        let _ = writeln!(out, "  store i64 0, ptr {c_slot}, align 8");
        let ploop_lbl = self.fresh_label("round.i.ploop");
        let pbody_lbl = self.fresh_label("round.i.pbody");
        let pdone_lbl = self.fresh_label("round.i.pdone");
        self.emit_br(&ploop_lbl, out);
        self.start_block(&ploop_lbl, out);
        let cv = self.next_tmp();
        let _ = writeln!(out, "  {cv} = load i64, ptr {c_slot}, align 8");
        let cmore = self.next_tmp();
        let _ = writeln!(out, "  {cmore} = icmp slt i64 {cv}, {k}");
        self.emit_cond_br(&cmore, &pbody_lbl, &pdone_lbl, out);
        self.start_block(&pbody_lbl, out);
        let pv = self.next_tmp();
        let _ = writeln!(out, "  {pv} = load i64, ptr {p_slot}, align 8");
        let pnew = self.next_tmp();
        let _ = writeln!(out, "  {pnew} = mul i64 {pv}, 10");
        let _ = writeln!(out, "  store i64 {pnew}, ptr {p_slot}, align 8");
        let cv1 = self.next_tmp();
        let _ = writeln!(out, "  {cv1} = add i64 {cv}, 1");
        let _ = writeln!(out, "  store i64 {cv1}, ptr {c_slot}, align 8");
        self.emit_br(&ploop_lbl, out);

        self.start_block(&pdone_lbl, out);
        let p = self.next_tmp();
        let _ = writeln!(out, "  {p} = load i64, ptr {p_slot}, align 8");
        let q = self.next_tmp();
        let _ = writeln!(out, "  {q} = sdiv i64 {val}, {p}");
        let r = self.next_tmp();
        let _ = writeln!(out, "  {r} = srem i64 {val}, {p}");
        let rneg = self.next_tmp();
        let _ = writeln!(out, "  {rneg} = icmp slt i64 {r}, 0");
        let rnegv = self.next_tmp();
        let _ = writeln!(out, "  {rnegv} = sub i64 0, {r}");
        let absr = self.next_tmp();
        let _ = writeln!(out, "  {absr} = select i1 {rneg}, i64 {rnegv}, i64 {r}");
        let half = self.next_tmp();
        let _ = writeln!(out, "  {half} = sdiv i64 {p}, 2");
        let rgt = self.next_tmp();
        let _ = writeln!(out, "  {rgt} = icmp ugt i64 {absr}, {half}");
        let req = self.next_tmp();
        let _ = writeln!(out, "  {req} = icmp eq i64 {absr}, {half}");
        let qbit = self.next_tmp();
        let _ = writeln!(out, "  {qbit} = and i64 {q}, 1");
        let qodd = self.next_tmp();
        let _ = writeln!(out, "  {qodd} = icmp ne i64 {qbit}, 0");
        let tieaway = self.next_tmp();
        let _ = writeln!(out, "  {tieaway} = and i1 {req}, {qodd}");
        let away = self.next_tmp();
        let _ = writeln!(out, "  {away} = or i1 {rgt}, {tieaway}");
        let xneg = self.next_tmp();
        let _ = writeln!(out, "  {xneg} = icmp slt i64 {val}, 0");
        let delta = self.next_tmp();
        let _ = writeln!(out, "  {delta} = select i1 {xneg}, i64 -1, i64 1");
        let qadj0 = self.next_tmp();
        let _ = writeln!(out, "  {qadj0} = add i64 {q}, {delta}");
        let qadj = self.next_tmp();
        let _ = writeln!(out, "  {qadj} = select i1 {away}, i64 {qadj0}, i64 {q}");
        let pair = self.next_tmp();
        let _ = writeln!(
            out,
            "  {pair} = call {{ i64, i1 }} @llvm.smul.with.overflow.i64(i64 {qadj}, i64 {p})"
        );
        let prod = self.next_tmp();
        let _ = writeln!(out, "  {prod} = extractvalue {{ i64, i1 }} {pair}, 0");
        let movf = self.next_tmp();
        let _ = writeln!(out, "  {movf} = extractvalue {{ i64, i1 }} {pair}, 1");
        let ovf_lbl = self.fresh_label("round.i.ovf");
        let ok_lbl = self.fresh_label("round.i.ok");
        self.emit_cond_br(&movf, &ovf_lbl, &ok_lbl, out);
        self.start_block(&ovf_lbl, out);
        if self.is_compat() {
            self.emit_raise_builtin(crate::exceptions::OVERFLOW_ERROR, "integer overflow", out);
        } else {
            self.used_int_overflow_fail = true;
            let _ = writeln!(out, "  call void @archx_int_overflow_fail()");
            let _ = writeln!(out, "  unreachable");
            self.terminated = true;
        }
        self.start_block(&ok_lbl, out);
        let _ = writeln!(out, "  store i64 {prod}, ptr {slot}, align 8");
        self.emit_br(&done_lbl, out);

        self.start_block(&zero_lbl, out);
        let _ = writeln!(out, "  store i64 0, ptr {slot}, align 8");
        self.emit_br(&done_lbl, out);

        self.start_block(&done_lbl, out);
        let res = self.next_tmp();
        let _ = writeln!(out, "  {res} = load i64, ptr {slot}, align 8");
        res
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
        let reg_arg = self.alloc_region_arg();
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
                if self.is_compat() {
                    self.emit_raise_builtin(crate::exceptions::OVERFLOW_ERROR, "integer overflow", out);
                } else {
                    let _ = writeln!(out, "  call void @archx_int_overflow_fail()");
                    let _ = writeln!(out, "  unreachable");
                    self.terminated = true;
                }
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
            // General iterables (tuple, range, generator, or dynamically typed sequences) are
            // materialised into a `list[Any]` with the shared dynamic iteration machinery and
            // folded through `@archx_any_cmp`, which gives CPython's cross-numeric ordering.
            let dyn_vec = match &ty {
                Type::Array(elem) if **elem == Type::Any => Some((vec_val.clone(), false)),
                Type::Any => Some((
                    self.emit_dyn_iter_to_any_list(&vec_val, args[0].span, out)?,
                    true,
                )),
                Type::Tuple(_) | Type::Set(_) | Type::Dict(_, _) | Type::Str => {
                    let boxed = self.emit_box_any_owned(&ty, &vec_val, args[0].span, out)?;
                    self.stmt_temps.push(TempDrop {
                        val: boxed.clone(),
                        ty: Type::Any,
                    });
                    Some((
                        self.emit_dyn_iter_to_any_list(&boxed, args[0].span, out)?,
                        true,
                    ))
                }
                _ => None,
            };
            if let Some((vec, owns_vec)) = dyn_vec {
                return self.emit_minmax_any(&vec, owns_vec, is_min, fn_name, args[0].span, out);
            }
            let Type::Array(elem_ty) = ty else {
                return Err(Diagnostic::new(
                    format!(
                        "single-argument `{fn_name}(seq)` requires `list[int]`, `list[float]` or an iterable"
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
            if self.is_compat() {
                let msg = format!("{fn_name}() arg is an empty sequence");
                self.emit_raise_builtin(crate::exceptions::VALUE_ERROR, &msg, out);
            } else {
                let _ = writeln!(out, "  call void @archx_pop_empty_fail()");
                let _ = writeln!(out, "  unreachable");
                self.terminated = true;
            }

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
            self.emit_proven_arith(
                out, &ni, "add", "nuw nsw", &ci, "1",
                Proof::loop_bound("mini/maxi index", "len <= MAX_ARRAY_LEN"),
                "min/max loop index is guarded by ci < len and live lengths are <= MAX_ARRAY_LEN (2^47); ci + 1 fits i64",
            );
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

    /// Fold a materialised `list[Any]` with `@archx_any_cmp`, raising CPython's exact
    /// `ValueError: min()/max() arg is an empty sequence` on an empty iterable.
    fn emit_minmax_any(
        &mut self,
        vec_val: &str,
        owns_vec: bool,
        is_min: bool,
        fn_name: &str,
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        self.mark_runtime_type(&Type::Any);
        self.mark_runtime_type(&Type::Array(Box::new(Type::Any)));
        self.used_any_rt = true;
        if owns_vec {
            self.stmt_temps.push(TempDrop {
                val: vec_val.to_string(),
                ty: Type::Array(Box::new(Type::Any)),
            });
        }
        let len_v = self.next_tmp();
        let _ = writeln!(out, "  {len_v} = extractvalue %ArchxVec {vec_val}, 0");
        let empty = self.next_tmp();
        let _ = writeln!(out, "  {empty} = icmp sle i64 {len_v}, 0");
        let bad_lbl = self.fresh_label("mmany.empty");
        let ok_lbl = self.fresh_label("mmany.ok");
        self.emit_cond_br(&empty, &bad_lbl, &ok_lbl, out);
        self.start_block(&bad_lbl, out);
        if self.is_compat() {
            let msg = format!("{fn_name}() arg is an empty sequence");
            self.emit_raise_builtin(crate::exceptions::VALUE_ERROR, &msg, out);
        } else {
            self.used_pop_empty_fail = true;
            let _ = writeln!(out, "  call void @archx_pop_empty_fail()");
            let _ = writeln!(out, "  unreachable");
            self.terminated = true;
        }
        self.start_block(&ok_lbl, out);
        let data_p = self.next_tmp();
        let _ = writeln!(out, "  {data_p} = extractvalue %ArchxVec {vec_val}, 2");
        let aslot = self.next_slot("mmany.acc");
        let islot = self.next_slot("mmany.idx");
        let _ = writeln!(self.allocas, "  {aslot} = alloca %ArchxAny, align 8");
        let _ = writeln!(self.allocas, "  {islot} = alloca i64, align 8");
        let first = self.next_tmp();
        let _ = writeln!(out, "  {first} = load %ArchxAny, ptr {data_p}, align 8");
        let first_c = self.next_tmp();
        let _ = writeln!(
            out,
            "  {first_c} = call fastcc %ArchxAny @archx_any_clone(%ArchxAny {first})"
        );
        let _ = writeln!(out, "  store %ArchxAny {first_c}, ptr {aslot}, align 8");
        let _ = writeln!(out, "  store i64 1, ptr {islot}, align 8");

        let cl = self.fresh_label("mmany.cond");
        let bl = self.fresh_label("mmany.body");
        let el = self.fresh_label("mmany.end");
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
            "  {ep} = getelementptr inbounds %ArchxAny, ptr {data_p}, i64 {ci}"
        );
        let cur = self.next_tmp();
        let _ = writeln!(out, "  {cur} = load %ArchxAny, ptr {ep}, align 8");
        let prev = self.next_tmp();
        let _ = writeln!(out, "  {prev} = load %ArchxAny, ptr {aslot}, align 8");
        let code = if is_min { 0 } else { 1 };
        let take = self.next_tmp();
        let _ = writeln!(
            out,
            "  {take} = call fastcc i1 @archx_any_cmp(%ArchxAny {cur}, %ArchxAny {prev}, i64 {code})"
        );
        self.emit_exc_check(span.line, out);
        let sel = self.next_tmp();
        let _ = writeln!(
            out,
            "  {sel} = select i1 {take}, %ArchxAny {cur}, %ArchxAny {prev}"
        );
        let sel_c = self.next_tmp();
        let _ = writeln!(
            out,
            "  {sel_c} = call fastcc %ArchxAny @archx_any_clone(%ArchxAny {sel})"
        );
        let _ = writeln!(out, "  store %ArchxAny {sel_c}, ptr {aslot}, align 8");
        let _ = writeln!(out, "  call fastcc void @archx_any_drop(%ArchxAny {prev})");
        let ni = self.next_tmp();
        let _ = writeln!(out, "  {ni} = add i64 {ci}, 1");
        let _ = writeln!(out, "  store i64 {ni}, ptr {islot}, align 8");
        self.emit_br(&cl, out);

        self.start_block(&el, out);
        let res = self.next_tmp();
        let _ = writeln!(out, "  {res} = load %ArchxAny, ptr {aslot}, align 8");
        let _ = writeln!(out, "  store %ArchxAny zeroinitializer, ptr {aslot}, align 8");
        self.stmt_temps.push(TempDrop {
            val: res.clone(),
            ty: Type::Any,
        });
        Ok((Type::Any, res))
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
        if seq_ty == Type::Any
            || matches!(&seq_ty, Type::Array(inner) if **inner == Type::Any)
        {
            return self.gen_sum_any(&seq_ty, &vec_val, args.get(1), span, out);
        }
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
        self.emit_proven_arith(
            out, &ni, "add", "nuw nsw", &ci, "1",
            Proof::loop_bound("sum loop index", "len <= MAX_ARRAY_LEN"),
            "sum loop index is guarded by ci < len and live lengths are <= MAX_ARRAY_LEN (2^47); ci + 1 fits i64",
        );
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
            if self.is_compat() {
                let n = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {n} = call fastcc i64 @archx_str_cp_len(%ArchxStr {val})"
                );
                let one = self.next_tmp();
                let _ = writeln!(out, "  {one} = icmp eq i64 {n}, 1");
                let ok_lbl = self.fresh_label("ord.cp.ok");
                let bad_lbl = self.fresh_label("ord.cp.bad");
                self.emit_cond_br(&one, &ok_lbl, &bad_lbl, out);
                self.start_block(&bad_lbl, out);
                self.emit_raise_ord_len(&n, out)?;
                self.start_block(&ok_lbl, out);
            }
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
            if self.is_compat() {
                let big = self.next_tmp();
                let _ = writeln!(out, "  {big} = icmp ugt i64 {val}, 1114111");
                let ge = self.next_tmp();
                let _ = writeln!(out, "  {ge} = icmp uge i64 {val}, 55296");
                let le = self.next_tmp();
                let _ = writeln!(out, "  {le} = icmp ule i64 {val}, 57343");
                let sur = self.next_tmp();
                let _ = writeln!(out, "  {sur} = and i1 {ge}, {le}");
                let bad = self.next_tmp();
                let _ = writeln!(out, "  {bad} = or i1 {big}, {sur}");
                let ok_lbl = self.fresh_label("chr.cp.ok");
                let bad_lbl = self.fresh_label("chr.cp.bad");
                self.emit_cond_br(&bad, &bad_lbl, &ok_lbl, out);
                self.start_block(&bad_lbl, out);
                self.emit_raise_builtin(
                    crate::exceptions::VALUE_ERROR,
                    "chr() arg not in range(0x110000)",
                    out,
                );
                self.start_block(&ok_lbl, out);
            }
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
        self.emit_proven_arith(
            out, &sh, "shl", "nuw", &val, "32",
            Proof::range(0, 255),
            "chr()'s ok branch dominates the shift and proves val <= 255; val << 32 fits in i64 without unsigned wrap",
        );
        let w0 = self.next_tmp();
        let _ = writeln!(out, "  {w0} = or i64 {sh}, 1");
        let s0 = self.next_tmp();
        let _ = writeln!(out, "  {s0} = insertvalue %ArchxStr poison, i64 {w0}, 0");
        let s1 = self.next_tmp();
        let _ = writeln!(out, "  {s1} = insertvalue %ArchxStr {s0}, i64 0, 1");
        Ok((Type::Str, s1))
    }

    /// `any(seq)` / `all(seq)` — fused short-circuit scan over a list (or `str`/`any`).
    ///
    /// The scan reads the `%ArchxVec` buffer directly: no materialisation, no per-element
    /// call for typed elements (truthiness is inlined by element type, mirroring
    /// `gen_conv_bool`), and the loop exits on the first decisive element exactly like
    /// CPython (`any` stops at the first truthy, `all` at the first falsy). An empty
    /// sequence yields `False` for `any` and `True` for `all`. Generator expressions
    /// are handled earlier by `try_gen_reduction`; this is the standalone form.
    pub(super) fn gen_builtin_any_all(
        &mut self,
        args: &[Expr],
        is_any: bool,
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        let fn_name = if is_any { "any" } else { "all" };
        if args.len() != 1 {
            return Err(Diagnostic::new(
                format!("`{fn_name}()` takes exactly 1 argument"),
                span,
            ));
        }
        let (ty, val) = self.eval_expr(&args[0], out)?;
        match ty {
            Type::Array(elem_ty) => {
                let elem = (*elem_ty).clone();
                self.emit_any_all_over_vec(&elem, &val, is_any, span, out)
            }
            Type::Str => {
                // CPython iterates characters; every character is a non-empty string,
                // so `any(s)` is `len(s) > 0` and `all(s)` is always `True`.
                if is_any {
                    let w0 = self.next_tmp();
                    let _ = writeln!(out, "  {w0} = extractvalue %ArchxStr {val}, 0");
                    let l = self.next_tmp();
                    let _ = writeln!(out, "  {l} = and i64 {w0}, 4294967295");
                    let r = self.next_tmp();
                    let _ = writeln!(out, "  {r} = icmp ne i64 {l}, 0");
                    Ok((Type::Bool, r))
                } else {
                    Ok((Type::Bool, "true".to_string()))
                }
            }
            Type::Any => {
                // Dynamic value: materialise to `list[Any]` (safety first), then scan
                // with the runtime truthiness helper per element.
                let vec = self.emit_dyn_iter_to_any_list(&val, span, out)?;
                self.emit_any_all_over_vec(&Type::Any, &vec, is_any, span, out)
            }
            other => Err(Diagnostic::new(
                format!(
                    "`{fn_name}()` expects a `list`, `str` or `any`, found `{}`",
                    other.name()
                ),
                args[0].span,
            )),
        }
    }

    /// Fused `any`/`all` scan over a materialised `%ArchxVec`. The list is never mutated
    /// during the scan (the only call is the pure `archx_any_truthy`), so the length
    /// extracted once before the loop stays valid — no iterator invalidation.
    fn emit_any_all_over_vec(
        &mut self,
        elem_ty: &Type,
        vec_val: &str,
        is_any: bool,
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        match elem_ty {
            Type::Bool
            | Type::Int
            | Type::Float
            | Type::Str
            | Type::Array(_)
            | Type::Dict(_, _)
            | Type::Set(_)
            | Type::Tuple(_)
            | Type::Any => {}
            other => {
                return Err(Diagnostic::new(
                    format!(
                        "`{}` elements of type `{}` have no defined truthiness",
                        if is_any { "any" } else { "all" },
                        other.name()
                    ),
                    span,
                ));
            }
        }
        self.used_vec_type = true;
        let len_v = self.next_tmp();
        let _ = writeln!(out, "  {len_v} = extractvalue %ArchxVec {vec_val}, 0");
        let data_p = self.next_tmp();
        let _ = writeln!(out, "  {data_p} = extractvalue %ArchxVec {vec_val}, 2");
        let mem_ty = elem_mem_ir_type(elem_ty);
        let acc_slot = self.next_slot("anyall.acc");
        let _ = writeln!(self.allocas, "  {acc_slot} = alloca i1, align 1");
        let init = if is_any { "false" } else { "true" };
        let _ = writeln!(out, "  store i1 {init}, ptr {acc_slot}, align 1");
        let islot = self.next_slot("anyall.idx");
        let _ = writeln!(self.allocas, "  {islot} = alloca i64, align 8");
        let _ = writeln!(out, "  store i64 0, ptr {islot}, align 8");

        let cl = self.fresh_label("anyall.cond");
        let bl = self.fresh_label("anyall.body");
        let hit = self.fresh_label("anyall.hit");
        let miss = self.fresh_label("anyall.miss");
        let el = self.fresh_label("anyall.end");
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
            "  {ep} = getelementptr inbounds {mem_ty}, ptr {data_p}, i64 {ci}"
        );
        let cur = self.emit_elem_load(elem_ty, &ep, out);
        let truthy = self.emit_elem_truthy(elem_ty, &cur, span, out)?;
        // `any` is decisive on truthy, `all` on falsy; the other case advances.
        let (hit_lbl, miss_lbl) = if is_any {
            (&hit, &miss)
        } else {
            (&miss, &hit)
        };
        self.emit_cond_br(&truthy, hit_lbl, miss_lbl, out);

        self.start_block(&hit, out);
        let decisive = if is_any { "true" } else { "false" };
        let _ = writeln!(out, "  store i1 {decisive}, ptr {acc_slot}, align 1");
        self.emit_br(&el, out);

        self.start_block(&miss, out);
        let ni = self.next_tmp();
        self.emit_proven_arith(
            out, &ni, "add", "nuw nsw", &ci, "1",
            Proof::loop_bound("any/all loop index", "len <= MAX_ARRAY_LEN"),
            "any/all loop index is guarded by i < len and live lengths are <= MAX_ARRAY_LEN (2^47); i + 1 fits i64",
        );
        let _ = writeln!(out, "  store i64 {ni}, ptr {islot}, align 8");
        self.emit_br(&cl, out);

        self.start_block(&el, out);
        let res = self.next_tmp();
        let _ = writeln!(out, "  {res} = load i1, ptr {acc_slot}, align 1");
        Ok((Type::Bool, res))
    }

    /// CPython truthiness of one already-loaded element, mirroring `gen_conv_bool`.
    fn emit_elem_truthy(
        &mut self,
        elem_ty: &Type,
        cur: &str,
        span: Span,
        out: &mut String,
    ) -> Result<String> {
        match elem_ty {
            Type::Bool => Ok(cur.to_string()),
            Type::Int => {
                let r = self.next_tmp();
                let _ = writeln!(out, "  {r} = icmp ne i64 {cur}, 0");
                Ok(r)
            }
            Type::Float => {
                let r = self.next_tmp();
                let _ = writeln!(out, "  {r} = fcmp une double {cur}, 0x0000000000000000");
                Ok(r)
            }
            Type::Str => {
                let w0 = self.next_tmp();
                let _ = writeln!(out, "  {w0} = extractvalue %ArchxStr {cur}, 0");
                let l = self.next_tmp();
                let _ = writeln!(out, "  {l} = and i64 {w0}, 4294967295");
                let r = self.next_tmp();
                let _ = writeln!(out, "  {r} = icmp ne i64 {l}, 0");
                Ok(r)
            }
            Type::Array(_) => {
                let l = self.next_tmp();
                let _ = writeln!(out, "  {l} = extractvalue %ArchxVec {cur}, 0");
                let r = self.next_tmp();
                let _ = writeln!(out, "  {r} = icmp sgt i64 {l}, 0");
                Ok(r)
            }
            Type::Dict(_, _) | Type::Set(_) => {
                let l = self.emit_dict_len(cur, out);
                let r = self.next_tmp();
                let _ = writeln!(out, "  {r} = icmp sgt i64 {l}, 0");
                Ok(r)
            }
            Type::Tuple(items) => Ok((!items.is_empty()).to_string()),
            Type::Any => {
                self.mark_runtime_type(&Type::Any);
                self.used_any_rt = true;
                let r = self.next_tmp();
                let _ = writeln!(out, "  {r} = call fastcc i1 @archx_any_truthy(%ArchxAny {cur})");
                Ok(r)
            }
            other => Err(Diagnostic::new(
                format!(
                    "`any()`/`all()` elements of type `{}` have no defined truthiness",
                    other.name()
                ),
                span,
            )),
        }
    }

    /// `reversed(seq)` — a fresh materialised reversed copy (`list[T]`).
    ///
    /// CPython returns a lazy reverse iterator; Archx has no iterator value for this, so
    /// the copy is materialised here (the same shape as `sorted(...)`): a new buffer
    /// filled with `dst[i] = clone(src[len - 1 - i])`. The source is never mutated and
    /// owned elements are cloned, so the result aliases nothing. `list(reversed(xs))`
    /// is then the usual identity copy, and the printed bytes match CPython exactly.
    pub(super) fn gen_builtin_reversed(
        &mut self,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if args.len() != 1 {
            return Err(Diagnostic::new("`reversed()` takes exactly 1 argument", span));
        }
        let (ty, val) = self.eval_expr(&args[0], out)?;
        let Type::Array(elem_ty) = ty else {
            return Err(Diagnostic::new(
                format!("`reversed()` expects a `list`, found `{}`", ty.name()),
                args[0].span,
            ));
        };
        let elem_ty = (*elem_ty).clone();
        self.used_vec_type = true;
        let len_v = self.next_tmp();
        let _ = writeln!(out, "  {len_v} = extractvalue %ArchxVec {val}, 0");
        let data_p = self.next_tmp();
        let _ = writeln!(out, "  {data_p} = extractvalue %ArchxVec {val}, 2");
        let elem_sz = self.emit_elem_sizeof(&elem_ty, out);
        let bytes = self.emit_elem_bytes_val_mul(&len_v, &elem_sz, out);
        let dst = self.emit_checked_malloc(&bytes, out);
        let mem_ty = elem_mem_ir_type(&elem_ty);
        let needs_drop = self.type_needs_drop(&elem_ty);

        let islot = self.next_slot("revv.i");
        let _ = writeln!(self.allocas, "  {islot} = alloca i64, align 8");
        let _ = writeln!(out, "  store i64 0, ptr {islot}, align 8");
        let cl = self.fresh_label("revv.cond");
        let bl = self.fresh_label("revv.body");
        let el = self.fresh_label("revv.end");
        self.emit_br(&cl, out);
        self.start_block(&cl, out);
        let ci = self.next_tmp();
        let _ = writeln!(out, "  {ci} = load i64, ptr {islot}, align 8");
        let mc = self.next_tmp();
        let _ = writeln!(out, "  {mc} = icmp slt i64 {ci}, {len_v}");
        self.emit_cond_br(&mc, &bl, &el, out);

        self.start_block(&bl, out);
        // Body runs only when i < len, so len >= 1 and len - 1 - i is in [0, len).
        let last = self.next_tmp();
        self.emit_proven_arith(
            out, &last, "sub", "nsw", &len_v, "1",
            Proof::range(0, MAX_ARRAY_LEN),
            "reversed copy body runs only when i < len, so len >= 1; len - 1 fits i64",
        );
        let src_idx = self.next_tmp();
        self.emit_proven_arith(
            out, &src_idx, "sub", "nsw", &last, &ci,
            Proof::range(0, MAX_ARRAY_LEN),
            "reversed source index len-1-i with i < len is in [0, len) <= MAX_ARRAY_LEN; subtraction fits i64",
        );
        let sp = self.next_tmp();
        let _ = writeln!(
            out,
            "  {sp} = getelementptr inbounds {mem_ty}, ptr {data_p}, i64 {src_idx}"
        );
        let raw_v = self.emit_elem_load(&elem_ty, &sp, out);
        let v = if needs_drop {
            self.emit_clone_value(&elem_ty, &raw_v, out)
        } else {
            raw_v
        };
        let dp = self.next_tmp();
        let _ = writeln!(
            out,
            "  {dp} = getelementptr inbounds {mem_ty}, ptr {dst}, i64 {ci}"
        );
        self.emit_elem_store(&elem_ty, &v, &dp, out);
        let ni = self.next_tmp();
        self.emit_proven_arith(
            out, &ni, "add", "nuw nsw", &ci, "1",
            Proof::loop_bound("reversed copy index", "len <= MAX_ARRAY_LEN"),
            "reversed copy loop index is guarded by i < len and live lengths are <= MAX_ARRAY_LEN (2^47); i + 1 fits i64",
        );
        let _ = writeln!(out, "  store i64 {ni}, ptr {islot}, align 8");
        self.emit_br(&cl, out);

        self.start_block(&el, out);
        let vec = self.build_vec_val(&len_v, &len_v, &dst, out);
        let arr_ty = Type::Array(Box::new(elem_ty));
        self.stmt_temps.push(TempDrop {
            val: vec.clone(),
            ty: arr_ty.clone(),
        });
        Ok((arr_ty, vec))
    }

    // ---------------- Core `len` / `push` / `pop` ----------------------------

}
