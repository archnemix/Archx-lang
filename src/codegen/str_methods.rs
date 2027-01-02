//! SSO-aware string-method lowering (`.strip()`, `.split()`, `.startswith()`,
//! `.endswith()`, `.upper()`, `.lower()`, `.find()`, `.replace()`) and `str.format`.
//! Method dispatch stays in `methods.rs`.
use std::fmt::Write as _;

use crate::ast::*;
use crate::diag::{Diagnostic, Result, Span};

use super::*;

impl Codegen {
    /// `"{}-{}".format(a, b)` — expand a literal template into `str` pieces and values.
    ///
    /// Supports `{}` (auto-numbered), `{N}` (indexed), `{N:spec}` (format spec, same rules as an
    /// f-string), `{{`/`}}` escapes, and `{name}` for a keyword-free named form (rejected, since
    /// `str.format` keyword arguments would need dict support).
    pub(super) fn gen_str_format(
        &mut self,
        template: &str,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        let mut acc: Option<String> = None;
        let mut next_auto = 0usize;
        let mut literal = String::new();
        let chars: Vec<char> = template.chars().collect();
        let mut i = 0usize;

        let push_lit = |lit: &str, cg: &mut Self, acc: &mut Option<String>, out: &mut String| {
            if lit.is_empty() {
                return;
            }
            let lit_expr = Expr {
                kind: ExprKind::Str(lit.to_string()),
                origin: crate::ast::NodeOrigin::new(cg.dialect, span),
            };
            let seg = cg.eval_expr(&lit_expr, out).map(|(_, v)| v).unwrap_or_default();
            *acc = Some(match acc.take() {
                None => seg,
                Some(prev) => cg.emit_str_concat_call(&prev, &seg, out),
            });
        };

        while i < chars.len() {
            let c = chars[i];
            if c == '{' {
                if chars.get(i + 1) == Some(&'{') {
                    literal.push('{');
                    i += 2;
                    continue;
                }
                // Collect the field text up to the closing brace.
                let mut field = String::new();
                i += 1;
                while i < chars.len() && chars[i] != '}' {
                    field.push(chars[i]);
                    i += 1;
                }
                if i >= chars.len() {
                    return Err(Diagnostic::new("unterminated `{` in `str.format` template", span));
                }
                i += 1; // consume `}`
                let (index_part, spec_part) = match field.find(':') {
                    Some(k) => (field[..k].to_string(), Some(field[k + 1..].to_string())),
                    None => (field.clone(), None),
                };
                let idx = if index_part.is_empty() {
                    let n = next_auto;
                    next_auto += 1;
                    n
                } else {
                    next_auto += 1;
                    index_part.parse::<usize>().map_err(|_| {
                        Diagnostic::new(
                            format!("`str.format` field `{{{field}}}` must be `{{}}`, `{{N}}` or `{{N:spec}}`"),
                            span,
                        )
                    })?
                };
                if idx >= args.len() {
                    return Err(Diagnostic::new(
                        format!(
                            "`str.format` field {idx} has no matching argument ({} given)",
                            args.len()
                        ),
                        span,
                    ));
                }
                push_lit(&literal, self, &mut acc, out);
                literal.clear();
                let (ty, val) = self.eval_expr(&args[idx], out)?;
                let seg = match spec_part {
                    Some(spec) if !spec.is_empty() => {
                        self.emit_value_to_str_spec(&ty, &val, &spec, span, out)?
                    }
                    _ => self.emit_value_to_str(&ty, &val, span, out)?,
                };
                acc = Some(match acc.take() {
                    None => seg,
                    Some(prev) => self.emit_str_concat_call(&prev, &seg, out),
                });
                continue;
            }
            if c == '}' {
                if chars.get(i + 1) == Some(&'}') {
                    literal.push('}');
                    i += 2;
                    continue;
                }
                return Err(Diagnostic::new("single `}` in `str.format` template", span));
            }
            literal.push(c);
            i += 1;
        }
        push_lit(&literal, self, &mut acc, out);

        self.used_str_type = true;
        // Allocate the result so its ownership is unambiguous.
        let raw = acc.unwrap_or_else(|| "{ i64 0, i64 0 }".to_string());
        let reg = self.alloc_region_arg();
        let res = self.next_tmp();
        let _ = writeln!(
            out,
            "  {res} = call fastcc %ArchxStr @archx_str_concat(%ArchxStr {{ i64 0, i64 0 }}, %ArchxStr {raw}, ptr {reg})"
        );
        self.used_str_concat = true;
        self.stmt_temps.push(TempDrop {
            val: res.clone(),
            ty: Type::Str,
        });
        Ok((Type::Str, res))
    }

    pub(super) fn gen_str_method(
        &mut self,
        s_val: &str,
        method: &str,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        match method {

            "strip" | "lstrip" | "rstrip" => {
                if args.len() > 1 {
                    return Err(Diagnostic::new(
                        format!("`str.{method}()` takes at most 1 `str` argument"),
                        span,
                    ));
                }
                let mode = match method {
                    "lstrip" => 1,
                    "rstrip" => 2,
                    _ => 0,
                };
                let chars_val = if let Some(chars_arg) = args.first() {
                    let (cty, cval) = self.eval_expr(chars_arg, out)?;
                    if cty != Type::Str {
                        return Err(Diagnostic::new(
                            format!("`str.{method}()` expects `str`, found `{}`", cty.name()),
                            chars_arg.span,
                        ));
                    }
                    cval
                } else {
                    "zeroinitializer".to_string()
                };
                self.used_str_strip_chars = true;
                let reg_arg = self.alloc_region_arg();
                let res = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {res} = call fastcc %ArchxStr @archx_str_strip_chars(%ArchxStr {s_val}, %ArchxStr {chars_val}, i64 {mode}, ptr {reg_arg})"
                );
                self.stmt_temps.push(TempDrop {
                    val: res.clone(),
                    ty: Type::Str,
                });
                Ok((Type::Str, res))
            }
            "title" => {
                if !args.is_empty() {
                    return Err(Diagnostic::new("`str.title()` takes 0 arguments", span));
                }
                // Reuse the compat Unicode case tables for the first cased character of each word
                // (upper) and every later cased character (lower).
                self.used_str_ucase = true;
                self.used_str_title = true;
                let reg_arg = self.alloc_region_arg();
                let res = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {res} = call fastcc %ArchxStr @archx_str_title(%ArchxStr {s_val}, ptr {reg_arg})"
                );
                self.stmt_temps.push(TempDrop {
                    val: res.clone(),
                    ty: Type::Str,
                });
                Ok((Type::Str, res))
            }
            "zfill" | "ljust" | "rjust" | "center" => {
                if args.is_empty() || args.len() > 2 {
                    return Err(Diagnostic::new(
                        format!("`str.{method}()` takes at most 2 arguments: 1 `int` width and an optional 1-char `str` fill"),
                        span,
                    ));
                }
                let (wty, wval) = self.eval_expr(&args[0], out)?;
                if wty != Type::Int {
                    return Err(Diagnostic::new(
                        format!("`str.{method}()` expects `int` width, found `{}`", wty.name()),
                        args[0].span,
                    ));
                }
                let align = match method {
                    "ljust" => 0,
                    "rjust" | "zfill" => 1,
                    _ => 2,
                };
                // `zfill` pads with ASCII '0' (for unsigned strings, equivalent to rjust('0')).
                let fill_ir = if method == "zfill" {
                    "48".to_string()
                } else if let Some(fill_expr) = args.get(1) {
                    let (fty, fval) = self.eval_expr(fill_expr, out)?;
                    if fty != Type::Str {
                        return Err(Diagnostic::new(
                            format!("`str.{method}()` expects `str` fill, found `{}`", fty.name()),
                            fill_expr.span,
                        ));
                    }
                    self.used_str_byte_at = true;
                    let ch = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {ch} = call fastcc %ArchxStr @archx_str_byte_at(%ArchxStr {fval}, i64 0)"
                    );
                    let cp = self.next_tmp();
                    let _ = writeln!(out, "  {cp} = call fastcc i64 @archx_str_ord(%ArchxStr {ch})");
                    let byte = self.next_tmp();
                    let _ = writeln!(out, "  {byte} = trunc i64 {cp} to i8");
                    byte
                } else {
                    "32".to_string()
                };
                self.used_str_pad_cp = true;
                let reg_arg = self.alloc_region_arg();
                let res = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {res} = call fastcc %ArchxStr @archx_str_pad_cp(%ArchxStr {s_val}, i64 {wval}, i8 {fill_ir}, i64 {align}, ptr {reg_arg})"
                );
                self.stmt_temps.push(TempDrop {
                    val: res.clone(),
                    ty: Type::Str,
                });
                Ok((Type::Str, res))
            }
            "upper" | "lower" => {
                if !args.is_empty() {
                    return Err(Diagnostic::new(
                        format!("`str.{method}()` takes 0 arguments"),
                        span,
                    ));
                }
                let reg_arg = self.alloc_region_arg();
                let up = if method == "upper" { "true" } else { "false" };
                let res = self.next_tmp();
                // AX-028: compat applies full Unicode case mapping; native stays ASCII-fast.
                if self.dialect.str_code_points() {
                    self.used_str_ucase = true;
                    let _ = writeln!(
                        out,
                        "  {res} = call fastcc %ArchxStr @archx_str_ucase(%ArchxStr {s_val}, i1 {up}, ptr {reg_arg})"
                    );
                } else {
                    self.used_str_case = true;
                    let _ = writeln!(
                        out,
                        "  {res} = call fastcc %ArchxStr @archx_str_case(%ArchxStr {s_val}, i1 {up}, ptr {reg_arg})"
                    );
                }
                self.stmt_temps.push(TempDrop {
                    val: res.clone(),
                    ty: Type::Str,
                });
                Ok((Type::Str, res))
            }
            "startswith" | "endswith" => {
                if args.len() != 1 {
                    return Err(Diagnostic::new(
                        format!("`str.{method}()` takes exactly 1 `str` argument"),
                        span,
                    ));
                }
                let (aty, aval) = self.eval_expr(&args[0], out)?;
                if aty != Type::Str {
                    return Err(Diagnostic::new(
                        format!("`str.{method}()` expects `str`, found `{}`", aty.name()),
                        args[0].span,
                    ));
                }
                self.used_str_starts_ends = true;
                let helper = if method == "startswith" {
                    "@archx_str_startswith"
                } else {
                    "@archx_str_endswith"
                };
                let res = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {res} = call fastcc i1 {helper}(%ArchxStr {s_val}, %ArchxStr {aval})"
                );
                Ok((Type::Bool, res))
            }
            "isdigit" | "isalpha" | "isalnum" | "isspace" | "isupper" | "islower" => {
                if !args.is_empty() {
                    return Err(Diagnostic::new(
                        format!("`str.{method}()` takes 0 arguments"),
                        span,
                    ));
                }
                // AX-028: CPython's classifiers are Unicode-aware (`"٣".isdigit()` is True).
                // `archx_str_classify` therefore walks code points in compat and bytes in native,
                // selecting the predicate with a small integer id so one helper serves all six.
                self.used_str_classify = true;
                let id = match method {
                    "isdigit" => 0,
                    "isalpha" => 1,
                    "isalnum" => 2,
                    "isspace" => 3,
                    "isupper" => 4,
                    _ => 5,
                };
                let kind = if self.dialect.str_code_points() { "true" } else { "false" };
                let res = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {res} = call fastcc i1 @archx_str_classify(%ArchxStr {s_val}, i32 {id}, i1 {kind})"
                );
                Ok((Type::Bool, res))
            }
            "count" => {
                if args.len() != 1 {
                    return Err(Diagnostic::new(
                        "`str.count()` takes exactly 1 `str` argument",
                        span,
                    ));
                }
                let (aty, aval) = self.eval_expr(&args[0], out)?;
                if aty != Type::Str {
                    return Err(Diagnostic::new(
                        format!("`str.count()` expects `str`, found `{}`", aty.name()),
                        args[0].span,
                    ));
                }
                self.used_str_count = true;
                let res = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {res} = call fastcc i64 @archx_str_count(%ArchxStr {s_val}, %ArchxStr {aval})"
                );
                Ok((Type::Int, res))
            }
            "find" => {
                if args.len() != 1 {
                    return Err(Diagnostic::new(
                        "`str.find()` takes exactly 1 `str` argument",
                        span,
                    ));
                }
                let (aty, aval) = self.eval_expr(&args[0], out)?;
                if aty != Type::Str {
                    return Err(Diagnostic::new(
                        format!("`str.find()` expects `str`, found `{}`", aty.name()),
                        args[0].span,
                    ));
                }
                self.used_str_find = true;
                let res = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {res} = call fastcc i64 @archx_str_find(%ArchxStr {s_val}, %ArchxStr {aval})"
                );
                // AX-028: compat reports the hit in code points (the byte search itself is
                // cp-safe for valid UTF-8 — a needle's lead byte only matches at boundaries).
                if self.dialect.str_code_points() {
                    self.used_str_cp = true;
                    let hit = self.next_tmp();
                    let _ = writeln!(out, "  {hit} = icmp sge i64 {res}, 0");
                    let conv = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {conv} = call fastcc i64 @archx_str_cp_of_byte(%ArchxStr {s_val}, i64 {res})"
                    );
                    let sel = self.next_tmp();
                    let _ = writeln!(out, "  {sel} = select i1 {hit}, i64 {conv}, i64 {res}");
                    return Ok((Type::Int, sel));
                }
                Ok((Type::Int, res))
            }
            "replace" => {
                if args.len() != 2 {
                    return Err(Diagnostic::new(
                        "`str.replace()` takes 2 `str` arguments (`s.replace(old, new)`)",
                        span,
                    ));
                }
                let (ot, ov) = self.eval_expr(&args[0], out)?;
                if ot != Type::Str {
                    return Err(Diagnostic::new(
                        format!("`str.replace()` expects `str`, found `{}`", ot.name()),
                        args[0].span,
                    ));
                }
                let (nt, nv) = self.eval_expr(&args[1], out)?;
                if nt != Type::Str {
                    return Err(Diagnostic::new(
                        format!("`str.replace()` expects `str`, found `{}`", nt.name()),
                        args[1].span,
                    ));
                }
                self.used_str_replace = true;
                let reg_arg = self.alloc_region_arg();
                let res = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {res} = call fastcc %ArchxStr @archx_str_replace(%ArchxStr {s_val}, %ArchxStr {ov}, %ArchxStr {nv}, ptr {reg_arg})"
                );
                self.emit_exc_check(span.line, out);
                self.stmt_temps.push(TempDrop {
                    val: res.clone(),
                    ty: Type::Str,
                });
                Ok((Type::Str, res))
            }
            "split" => {
                if args.len() > 1 {
                    return Err(Diagnostic::new(
                        "`str.split()` takes at most 1 separator argument",
                        span,
                    ));
                }
                self.used_vec_type = true;
                let res = self.next_tmp();
                if args.is_empty() {
                    self.used_str_split_ws = true;
                    let _ = writeln!(
                        out,
                        "  {res} = call fastcc %ArchxVec @archx_str_split_ws(%ArchxStr {s_val})"
                    );
                } else {
                    let (sty, sval) = self.eval_expr(&args[0], out)?;
                    if sty != Type::Str {
                        return Err(Diagnostic::new(
                            format!("`str.split()` separator must be `str`, found `{}`", sty.name()),
                            args[0].span,
                        ));
                    }
                    self.used_str_split_sep = true;
                    let _ = writeln!(
                        out,
                        "  {res} = call fastcc %ArchxVec @archx_str_split_sep(%ArchxStr {s_val}, %ArchxStr {sval})"
                    );
                    self.emit_exc_check(span.line, out);
                }
                let arr_ty = Type::Array(Box::new(Type::Str));
                self.stmt_temps.push(TempDrop {
                    val: res.clone(),
                    ty: arr_ty.clone(),
                });
                Ok((arr_ty, res))
            }
            "join" => {
                if args.len() != 1 {
                    return Err(Diagnostic::new(
                        "`str.join()` takes exactly 1 argument: `sep.join(list_of_str)`",
                        span,
                    ));
                }
                // An empty literal carries no element type; `join` fixes it to `str`.
                let expected_join = Type::Array(Box::new(Type::Str));
                let (aty, avec) =
                    self.eval_expr_typed(&args[0], Some(&expected_join), out)?;
                let Type::Array(elem) = &aty else {
                    return Err(Diagnostic::new(
                        format!("`str.join()` expects a `list[str]`, found `{}`", aty.name()),
                        args[0].span,
                    ));
                };
                if **elem != Type::Str {
                    return Err(Diagnostic::new(
                        format!("`str.join()` expects a `list[str]`, found `{}`", aty.name()),
                        args[0].span,
                    ));
                }
                self.used_str_concat = true;
                self.used_str_drop = true;
                let acc_slot = self.next_slot("join.acc");
                let _ = writeln!(self.allocas, "  {acc_slot} = alloca %ArchxStr, align 8");
                // Start from the empty string so the first concatenation has a real operand.
                let _ = writeln!(out, "  store %ArchxStr {{ i64 0, i64 0 }}, ptr {acc_slot}, align 8");
                let len = self.next_tmp();
                let _ = writeln!(out, "  {len} = extractvalue %ArchxVec {avec}, 0");
                let data = self.next_tmp();
                let _ = writeln!(out, "  {data} = extractvalue %ArchxVec {avec}, 2");
                let i_slot = self.next_slot("join.i");
                let _ = writeln!(self.allocas, "  {i_slot} = alloca i64, align 8");
                let _ = writeln!(out, "  store i64 0, ptr {i_slot}, align 8");
                let cond = self.fresh_label("join.cond");
                let body = self.fresh_label("join.body");
                let sep_l = self.fresh_label("join.sep");
                let elem_l = self.fresh_label("join.elem");
                let both = self.fresh_label("join.both");
                let incr = self.fresh_label("join.incr");
                let done = self.fresh_label("join.done");
                self.emit_br(&cond, out);

                self.start_block(&cond, out);
                let i = self.next_tmp();
                let _ = writeln!(out, "  {i} = load i64, ptr {i_slot}, align 8");
                let more = self.next_tmp();
                let _ = writeln!(out, "  {more} = icmp slt i64 {i}, {len}");
                self.emit_cond_br(&more, &body, &done, out);

                self.start_block(&body, out);
                let ep = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {ep} = getelementptr inbounds %ArchxStr, ptr {data}, i64 {i}"
                );
                let cur = self.next_tmp();
                let _ = writeln!(out, "  {cur} = load %ArchxStr, ptr {ep}, align 8");
                let first = self.next_tmp();
                let _ = writeln!(out, "  {first} = icmp eq i64 {i}, 0");
                self.emit_cond_br(&first, &elem_l, &sep_l, out);

                // `non-first`: append the separator to the accumulator first.
                self.start_block(&sep_l, out);
                let acc_sep = self.next_tmp();
                let _ = writeln!(out, "  {acc_sep} = load %ArchxStr, ptr {acc_slot}, align 8");
                let with_sep = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {with_sep} = call fastcc %ArchxStr @archx_str_concat(%ArchxStr {acc_sep}, %ArchxStr {s_val}, ptr null)"
                );
                let _ = writeln!(out, "  call fastcc void @archx_str_drop(%ArchxStr {acc_sep})");
                let _ = writeln!(out, "  store %ArchxStr {with_sep}, ptr {acc_slot}, align 8");
                self.emit_br(&both, out);
                self.start_block(&elem_l, out);
                self.emit_br(&both, out);

                self.start_block(&both, out);
                let acc2 = self.next_tmp();
                let _ = writeln!(out, "  {acc2} = load %ArchxStr, ptr {acc_slot}, align 8");
                let joined = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {joined} = call fastcc %ArchxStr @archx_str_concat(%ArchxStr {acc2}, %ArchxStr {cur}, ptr null)"
                );
                let _ = writeln!(out, "  call fastcc void @archx_str_drop(%ArchxStr {acc2})");
                let _ = writeln!(out, "  store %ArchxStr {joined}, ptr {acc_slot}, align 8");
                self.emit_br(&incr, out);

                self.start_block(&incr, out);
                let ni = self.next_tmp();
                self.emit_proven_arith(
                    out, &ni, "add", "nuw nsw", &i, "1",
                    Proof::loop_bound("join.index", "len <= MAX_ARRAY_LEN"),
                    "str.join list index is guarded by i < len and live list lengths are <= MAX_ARRAY_LEN (2^47); i + 1 fits i64",
                );
                let _ = writeln!(out, "  store i64 {ni}, ptr {i_slot}, align 8");
                self.emit_br(&cond, out);

                self.start_block(&done, out);
                let res = self.next_tmp();
                let _ = writeln!(out, "  {res} = load %ArchxStr, ptr {acc_slot}, align 8");
                self.stmt_temps.push(TempDrop {
                    val: res.clone(),
                    ty: Type::Str,
                });
                Ok((Type::Str, res))
            }
            other => Err(Diagnostic::new(
                format!("`str` has no method `{other}`"),
                span,
            )),
        }
    }

}
