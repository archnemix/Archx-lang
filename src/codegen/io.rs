//! Pythonic I/O & formatting lowering: `print(*args, sep=..., end=...)`, `input([prompt])`,
//! `str(x)` conversion, and `f"..."` string interpolation.

use std::fmt::Write as _;

use crate::ast::*;
use crate::diag::{Diagnostic, Result, Span};

use super::expr::pack_sso_str_words;
use super::*;

impl Codegen {
    pub(super) fn gen_builtin_print(
        &mut self,
        args: &[Expr],
        sep_expr: Option<&Expr>,
        end_expr: Option<&Expr>,
        file_expr: Option<&Expr>,
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        // Fast path: 1 argument with default `sep`, `end`, and stdout
        if args.len() == 1 && sep_expr.is_none() && end_expr.is_none() && file_expr.is_none() {
            if let ExprKind::Str(lit) = &args[0].kind {
                if !lit.as_bytes().contains(&0) {
                    let sym = self.strings.intern(lit);
                    let reg = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {reg} = call i32 (ptr, ...) @printf(ptr @.fmt.str, ptr {sym})"
                    );
                    return Ok((Type::Void, reg));
                }
            }

            let (ty, val) = self.eval_expr(&args[0], out)?;
            match ty {
                Type::Str => {
                    self.used_str_print = true;
                    let _ = writeln!(
                        out,
                        "  call fastcc void @archx_str_print(%ArchxStr {val}, i1 true)"
                    );
                    return Ok((Type::Void, String::new()));
                }
                Type::Exception => {
                    let s = self.emit_exc_msg_str(&val, out);
                    self.used_str_print = true;
                    self.used_str_drop = true;
                    let _ = writeln!(
                        out,
                        "  call fastcc void @archx_str_print(%ArchxStr {s}, i1 true)"
                    );
                    let _ = writeln!(out, "  call fastcc void @archx_str_drop(%ArchxStr {s})");
                    return Ok((Type::Void, String::new()));
                }
                Type::BigInt => {
                    self.used_bigint = true;
                    let s = self.emit_value_to_str(&Type::BigInt, &val, args[0].span, out)?;
                    self.used_str_print = true;
                    let _ = writeln!(
                        out,
                        "  call fastcc void @archx_str_print(%ArchxStr {s}, i1 true)"
                    );
                    return Ok((Type::Void, String::new()));
                }
                Type::Int => {
                    let reg = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {reg} = call i32 (ptr, ...) @printf(ptr @.fmt.int, i64 {val})"
                    );
                    return Ok((Type::Void, reg));
                }
                Type::Float => {
                    self.used_print_float = true;
                    let _ = writeln!(
                        out,
                        "  call fastcc void @archx_print_float(double {val}, i1 true)"
                    );
                    return Ok((Type::Void, String::new()));
                }
                Type::Bool => {
                    let selected = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {selected} = select i1 {val}, ptr @.str.true, ptr @.str.false"
                    );
                    let reg = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {reg} = call i32 (ptr, ...) @printf(ptr @.fmt.str, ptr {selected})"
                    );
                    return Ok((Type::Void, reg));
                }
                Type::Void => {
                    self.used_print_inline = true;
                    let reg = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {reg} = call i32 (ptr, ...) @printf(ptr @.fmt.str, ptr @.str.none)"
                    );
                    return Ok((Type::Void, reg));
                }
                Type::Array(elem_ty) => {
                    self.emit_print_array(&elem_ty, &val, true, span, out)?;
                    return Ok((Type::Void, String::new()));
                }
                Type::Dict(k_ty, v_ty) => {
                    self.emit_print_dict_or_set(&k_ty, Some(&v_ty), &val, true, span, out)?;
                    return Ok((Type::Void, String::new()));
                }
                Type::Set(elem_ty) => {
                    self.emit_print_dict_or_set(&elem_ty, None, &val, true, span, out)?;
                    return Ok((Type::Void, String::new()));
                }
                Type::Any => {
                    self.mark_runtime_type(&Type::Any);
                    self.used_any_rt = true;
                    let _ = writeln!(
                        out,
                        "  call fastcc void @archx_any_print(%ArchxAny {val}, i1 true, i1 false)"
                    );
                    return Ok((Type::Void, String::new()));
                }
                Type::Tuple(_) | Type::Optional(_) | Type::Enum(_) => {
                    self.emit_print_composite_v8(&ty, &val, true, span, out)?;
                    return Ok((Type::Void, String::new()));
                }
                Type::Struct(sname) => {
                    return Err(Diagnostic::new(
                        format!(
                            "`print` does not format class/struct `{sname}` automatically; print its fields or an f-string"
                        ),
                        span,
                    ));
                }
                Type::GenericInst { .. } => {
                    return Err(Diagnostic::new(
                        format!(
                            "`print` does not format generic `{}` automatically; print its fields or an f-string",
                            ty.name()
                        ),
                        span,
                    ));
                }
                Type::Result { .. } => {
                    return Err(Diagnostic::new(
                        format!(
                            "`print` does not format `{}` automatically; match on `Ok`/`Err` and print the payload",
                            ty.name()
                        ),
                        span,
                    ));
                }
                Type::Ptr | Type::CStr => {
                    return Err(Diagnostic::new(
                        format!(
                            "`print` does not format raw `{}` values automatically; convert a `cstr` with `str(...)` first",
                            ty.name()
                        ),
                        span,
                    ));
                }
                Type::Fn { .. } => {
                    // CPython prints `<function ... at 0x...>`; keep a stable short form.
                    let sym = self.strings.intern("<function>");
                    let reg = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {reg} = call i32 (ptr, ...) @printf(ptr @.fmt.str, ptr {sym})"
                    );
                    return Ok((Type::Void, reg));
                }
            }
        }

        // General Python `print(*args, sep=..., end=...)`:
        // Evaluate every argument in source order. A container argument that is a plain variable
        // living in an alloca slot is recorded with that slot instead of being eagerly copied here:
        // CPython evaluates all argument expressions first and only then stringifies them, so a later
        // in-place mutation (`xs.pop()`) must be visible when an earlier container argument (`xs`) is
        // rendered. Rendering reads the live slot at print time (see the render loops below).
        let mut evaluated: Vec<(Span, Type, String, Option<String>)> = Vec::with_capacity(args.len());
        for a in args {
            if let ExprKind::Var(name) = &a.kind {
                if let Some(entry) = self.lookup_var(name) {
                    if matches!(entry.ty, Type::Array(_) | Type::Dict(_, _) | Type::Set(_)) {
                        if let VarStorage::Slot(slot) = &entry.storage {
                            evaluated.push((a.span, entry.ty.clone(), String::new(), Some(slot.clone())));
                            continue;
                        }
                    }
                }
            }
            let (ty, val) = self.eval_expr(a, out)?;
            evaluated.push((a.span, ty, val, None));
        }

        let sep_val = if let Some(se) = sep_expr {
            let (sty, sv) = self.eval_expr(se, out)?;
            if sty != Type::Str {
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
                return Err(Diagnostic::new(
                    format!("`end` must be `str`, found `{}`", ety.name()),
                    ee.span,
                ));
            }
            Some(ev)
        } else {
            None
        };

        // AX-041: `print(..., file=handle)` redirects every rendered piece to an opaque stream
        // handle (a `FILE*` as `int`, from `std.io.stdout()`/`stderr()` or a `std.fs` open handle).
        // Values go through the same `emit_value_to_str` formatter as f-strings/`str()`, so bool
        // words and container reprs stay dialect-correct, and the module-local helper writes bytes
        // with `fwrite` — the default stdout path above is untouched.
        if let Some(fe) = file_expr {
            let (fty, fval) = self.eval_expr(fe, out)?;
            if fty != Type::Int {
                return Err(Diagnostic::new(
                    format!("`file` must be a stream handle (`int`), found `{}`", fty.name()),
                    fe.span,
                ));
            }
            self.used_file_print = true;
            self.used_str_type = true;
            let (sp0, sp1) = pack_sso_str_words(b" ");
            let sep_op = sep_val
                .clone()
                .unwrap_or_else(|| format!("{{ i64 {sp0}, i64 {sp1} }}"));
            let (nl0, nl1) = pack_sso_str_words(b"\n");
            let end_op = end_val
                .clone()
                .unwrap_or_else(|| format!("{{ i64 {nl0}, i64 {nl1} }}"));
            for (i, (aspan, ty, val, slot)) in evaluated.iter().enumerate() {
                if i > 0 {
                    let _ = writeln!(
                        out,
                        "  call fastcc i64 @__archx_print_to_stream(i64 {fval}, %ArchxStr {sep_op})"
                    );
                }
                let render_val = self.render_arg_value(val, ty, slot, out);
                let rendered = self.emit_value_to_str(ty, &render_val, *aspan, out)?;
                let _ = writeln!(
                    out,
                    "  call fastcc i64 @__archx_print_to_stream(i64 {fval}, %ArchxStr {rendered})"
                );
            }
            let _ = writeln!(
                out,
                "  call fastcc i64 @__archx_print_to_stream(i64 {fval}, %ArchxStr {end_op})"
            );
            return Ok((Type::Void, String::new()));
        }

        for (i, (aspan, ty, val, slot)) in evaluated.iter().enumerate() {
            if i > 0 {
                if let Some(sv) = &sep_val {
                    self.used_str_print = true;
                    let _ = writeln!(
                        out,
                        "  call fastcc void @archx_str_print(%ArchxStr {sv}, i1 false)"
                    );
                } else {
                    self.used_putchar = true;
                    let pc = self.next_tmp();
                    let _ = writeln!(out, "  {pc} = call i32 @putchar(i32 32)");
                }
            }
            let render_val = self.render_arg_value(val, ty, slot, out);
            self.emit_print_inline_val(ty, &render_val, false, *aspan, out)?;
        }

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

        Ok((Type::Void, String::new()))
    }

    /// Resolves the SSA value to render for one already-evaluated `print` argument.
    ///
    /// For a container argument that was deferred to its alloca slot (see `gen_builtin_print`),
    /// this loads the live value from the slot so the rendered value reflects any in-place
    /// mutation a later argument performed. The slot's IR type depends on the container:
    /// `Array` stores a `%ArchxVec`, while `Dict`/`Set` store an `i64` handle. Every other
    /// argument renders the value produced at evaluation time.
    fn render_arg_value(&mut self, val: &str, ty: &Type, slot: &Option<String>, out: &mut String) -> String {
        match slot {
            Some(slot) => {
                let v = self.next_tmp();
                let _ = writeln!(out, "  {v} = load {}, ptr {slot}, align 8", ir_type(ty));
                v
            }
            None => val.to_string(),
        }
    }

    /// Prints one value with no separators.
    ///
    /// `in_container` selects the element rendering: a compat module must use `repr()` inside a list,
    /// tuple, dict or set (`['a']`), but the bare spelling at the top level (`print('a')` → `a`). The
    /// two are not the same function in CPython either — `print` calls `str`, a container calls `repr`.
    pub(super) fn emit_print_inline_val(
        &mut self,
        ty: &Type,
        val: &str,
        in_container: bool,
        span: Span,
        out: &mut String,
    ) -> Result<()> {
        self.used_print_inline = true;
        match ty {
            Type::Str => {
                if in_container && self.dialect.container_repr() {
                    self.used_str_print = true;
                    self.used_str_print_repr = true;
                    self.mark_str_repr_needed();
                    let _ = writeln!(
                        out,
                        "  call fastcc void @archx_str_print_repr(%ArchxStr {val})"
                    );
                } else {
                    self.used_str_print = true;
                    let _ = writeln!(
                        out,
                        "  call fastcc void @archx_str_print(%ArchxStr {val}, i1 false)"
                    );
                }
            }
            Type::Int => {
                let r = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {r} = call i32 (ptr, ...) @printf(ptr @.fmt.int.elem, i64 {val})"
                );
            }
            Type::BigInt => {
                // `repr(big) == str(big)` for integers, so containers print the decimal too.
                // The temp string is dropped immediately: this arm runs inside the container
                // print loop, where a statement-end temp drop would not be dominated.
                self.used_bigint = true;
                self.used_str_print = true;
                self.used_str_drop = true;
                let reg_arg = self.alloc_region_arg();
                let s = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {s} = call fastcc %ArchxStr @archx_bigint_to_str(%ArchxBig {val}, ptr {reg_arg})"
                );
                let _ = writeln!(
                    out,
                    "  call fastcc void @archx_str_print(%ArchxStr {s}, i1 false)"
                );
                let _ = writeln!(out, "  call fastcc void @archx_str_drop(%ArchxStr {s})");
            }
            Type::Float => {
                self.used_print_float = true;
                let _ = writeln!(
                    out,
                    "  call fastcc void @archx_print_float(double {val}, i1 false)"
                );
            }
            Type::Bool => {
                let sel = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {sel} = select i1 {val}, ptr @.str.true, ptr @.str.false"
                );
                let r = self.next_tmp();
                // `True`/`False` are keywords in Python, never quoted, so this stays the plain format.
                let _ = writeln!(
                    out,
                    "  {r} = call i32 (ptr, ...) @printf(ptr @.fmt.str.elem, ptr {sel})"
                );
            }
            Type::Void => {
                let r = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {r} = call i32 (ptr, ...) @printf(ptr @.fmt.str.elem, ptr @.str.none)"
                );
            }
            Type::Exception => {
                let s = self.emit_exc_msg_str(val, out);
                self.used_str_print = true;
                self.used_str_drop = true;
                let _ = writeln!(
                    out,
                    "  call fastcc void @archx_str_print(%ArchxStr {s}, i1 false)"
                );
                let _ = writeln!(out, "  call fastcc void @archx_str_drop(%ArchxStr {s})");
            }
            Type::Array(elem_ty) => {
                self.emit_print_array(elem_ty, val, false, span, out)?;
            }
            Type::Dict(k_ty, v_ty) => {
                self.emit_print_dict_or_set(k_ty, Some(v_ty), val, false, span, out)?;
            }
            Type::Set(elem_ty) => {
                self.emit_print_dict_or_set(elem_ty, None, val, false, span, out)?;
            }
            Type::Any => {
                self.mark_runtime_type(&Type::Any);
                self.used_any_rt = true;
                let cont = if in_container { "true" } else { "false" };
                let _ = writeln!(
                    out,
                    "  call fastcc void @archx_any_print(%ArchxAny {val}, i1 false, i1 {cont})"
                );
            }
            Type::Tuple(_) | Type::Optional(_) | Type::Enum(_) => {
                self.emit_print_composite_v8(ty, val, false, span, out)?;
            }
            Type::Struct(sname) => {
                return Err(Diagnostic::new(
                    format!(
                        "`print` does not format class/struct `{sname}` automatically; print its fields or an f-string"
                    ),
                    span,
                ));
            }
            Type::GenericInst { .. } => {
                return Err(Diagnostic::new(
                    format!(
                        "`print` does not format generic `{}` automatically; print its fields or an f-string",
                        ty.name()
                    ),
                    span,
                ));
            }
            Type::Result { .. } => {
                return Err(Diagnostic::new(
                    format!(
                        "`print` does not format `{}` automatically; match on `Ok`/`Err` and print the payload",
                        ty.name()
                    ),
                    span,
                ));
            }
            Type::Ptr | Type::CStr => {
                return Err(Diagnostic::new(
                    format!(
                        "`print` does not format raw `{}` values automatically; convert a `cstr` with `str(...)` first",
                        ty.name()
                    ),
                    span,
                ));
            }
            Type::Fn { .. } => {
                let sym = self.strings.intern("<function>");
                let r = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {r} = call i32 (ptr, ...) @printf(ptr @.fmt.str.elem, ptr {sym})"
                );
            }
        }
        Ok(())
    }

    fn emit_print_array(
        &mut self,
        elem_ty: &Type,
        val: &str,
        newline: bool,
        span: Span,
        out: &mut String,
    ) -> Result<()> {
        if matches!(elem_ty, Type::Struct(_) | Type::GenericInst { .. }) {
            return Err(Diagnostic::new(
                "`print` does not format lists of structs automatically; print fields in a loop",
                span,
            ));
        }
        self.used_array_print = true;
        self.used_print_inline = true;
        let open = self.next_tmp();
        let _ = writeln!(out, "  {open} = call i32 (ptr, ...) @printf(ptr @.fmt.lbrack)");

        let len = self.next_tmp();
        let _ = writeln!(out, "  {len} = extractvalue %ArchxVec {val}, 0");
        let data = self.next_tmp();
        let _ = writeln!(out, "  {data} = extractvalue %ArchxVec {val}, 2");

        let idx_slot = self.next_slot("print.idx");
        let _ = writeln!(self.allocas, "  {idx_slot} = alloca i64, align 8");
        let _ = writeln!(out, "  store i64 0, ptr {idx_slot}, align 8");

        let cond_lbl = self.fresh_label("print.cond");
        let body_lbl = self.fresh_label("print.body");
        let sep_lbl = self.fresh_label("print.sep");
        let elem_lbl = self.fresh_label("print.elem");
        let end_lbl = self.fresh_label("print.end");

        self.emit_br(&cond_lbl, out);
        self.start_block(&cond_lbl, out);
        let pi = self.next_tmp();
        let _ = writeln!(out, "  {pi} = load i64, ptr {idx_slot}, align 8");
        let pcmp = self.next_tmp();
        let _ = writeln!(out, "  {pcmp} = icmp slt i64 {pi}, {len}");
        self.emit_cond_br(&pcmp, &body_lbl, &end_lbl, out);

        self.start_block(&body_lbl, out);
        let gt0 = self.next_tmp();
        let _ = writeln!(out, "  {gt0} = icmp sgt i64 {pi}, 0");
        self.emit_cond_br(&gt0, &sep_lbl, &elem_lbl, out);

        self.start_block(&sep_lbl, out);
        let sc = self.next_tmp();
        let _ = writeln!(out, "  {sc} = call i32 (ptr, ...) @printf(ptr @.fmt.sep)");
        self.emit_br(&elem_lbl, out);

        self.start_block(&elem_lbl, out);
        let mem_ty = elem_mem_ir_type(elem_ty);
        let ep = self.next_tmp();
        let _ = writeln!(
            out,
            "  {ep} = getelementptr inbounds {mem_ty}, ptr {data}, i64 {pi}"
        );
        let elem_val = self.emit_elem_load(elem_ty, &ep, out);
        self.emit_print_inline_val(elem_ty, &elem_val, true, span, out)?;
        let pnext = self.next_tmp();
        self.emit_proven_arith(
            out, &pnext, "add", "nsw", &pi, "1",
            Proof::loop_bound("print.index", "len <= MAX_ARRAY_LEN"),
            "list print loop index is guarded by pi < len and live list lengths are <= MAX_ARRAY_LEN (2^47); pi + 1 fits i64",
        );
        let _ = writeln!(out, "  store i64 {pnext}, ptr {idx_slot}, align 8");
        self.emit_br(&cond_lbl, out);

        self.start_block(&end_lbl, out);
        let close = self.next_tmp();
        let close_fmt = if newline {
            "@.fmt.rbrack"
        } else {
            "@.fmt.rbrack.inline"
        };
        let _ = writeln!(out, "  {close} = call i32 (ptr, ...) @printf(ptr {close_fmt})");
        Ok(())
    }

    fn emit_print_dict_or_set(
        &mut self,
        k_ty: &Type,
        v_ty: Option<&Type>,
        d_val: &str,
        newline: bool,
        span: Span,
        out: &mut String,
    ) -> Result<()> {
        if let Some(Type::Struct(sname)) = v_ty {
            return Err(Diagnostic::new(
                format!("`print` does not format dict values of struct `{sname}` automatically"),
                span,
            ));
        }
        if matches!(v_ty, Some(Type::GenericInst { .. })) {
            return Err(Diagnostic::new(
                "`print` does not format dict values of a generic class automatically",
                span,
            ));
        }
        self.used_array_print = true;
        self.used_print_inline = true;
        self.used_dict_type = true;

        let is_compat_set = v_ty.is_none() && self.dialect.container_repr();
        let len = self.emit_dict_len(d_val, out);
        let non_empty = self.next_tmp();
        let _ = writeln!(out, "  {non_empty} = icmp sgt i64 {len}, 0");

        let init_lbl = self.fresh_label("pdict.init");
        let cond_lbl = self.fresh_label("pdict.cond");
        let body_lbl = self.fresh_label("pdict.body");
        let sep_lbl = self.fresh_label("pdict.sep");
        let item_lbl = self.fresh_label("pdict.item");
        let end_lbl = self.fresh_label("pdict.end");
        let set_done_lbl = if is_compat_set {
            Some(self.fresh_label("pdict.setdone"))
        } else {
            None
        };
        if is_compat_set {
            // CPython prints an empty set as `set()`, not `{}` (which is an empty dict).
            let nonempty_lbl = self.fresh_label("pdict.setnonempty");
            let empty_lbl = self.fresh_label("pdict.setempty");
            self.emit_cond_br(&non_empty, &nonempty_lbl, &empty_lbl, out);
            self.start_block(&empty_lbl, out);
            let es = self.next_tmp();
            let _ = writeln!(out, "  {es} = call i32 (ptr, ...) @printf(ptr @.fmt.setempty)");
            if newline {
                let nl = self.next_tmp();
                let _ = writeln!(out, "  {nl} = call i32 (ptr, ...) @printf(ptr @.fmt.nl)");
            }
            self.emit_br(set_done_lbl.as_ref().unwrap(), out);
            self.start_block(&nonempty_lbl, out);
            let open = self.next_tmp();
            let _ = writeln!(out, "  {open} = call i32 (ptr, ...) @printf(ptr @.fmt.lbrace)");
            self.emit_br(&init_lbl, out);
        } else {
            let open = self.next_tmp();
            let _ = writeln!(out, "  {open} = call i32 (ptr, ...) @printf(ptr @.fmt.lbrace)");
            self.emit_cond_br(&non_empty, &init_lbl, &end_lbl, out);
        }

        let idx_slot = self.next_slot("pdict.idx");
        let _ = writeln!(self.allocas, "  {idx_slot} = alloca i64, align 8");

        self.start_block(&init_lbl, out);
        let _ = writeln!(out, "  store i64 0, ptr {idx_slot}, align 8");
        self.emit_br(&cond_lbl, out);

        self.start_block(&cond_lbl, out);
        let pi = self.next_tmp();
        let _ = writeln!(out, "  {pi} = load i64, ptr {idx_slot}, align 8");
        let more = self.next_tmp();
        let _ = writeln!(out, "  {more} = icmp slt i64 {pi}, {len}");
        self.emit_cond_br(&more, &body_lbl, &end_lbl, out);

        self.start_block(&body_lbl, out);
        let gt0 = self.next_tmp();
        let _ = writeln!(out, "  {gt0} = icmp sgt i64 {pi}, 0");
        self.emit_cond_br(&gt0, &sep_lbl, &item_lbl, out);

        self.start_block(&sep_lbl, out);
        let sc = self.next_tmp();
        let _ = writeln!(out, "  {sc} = call i32 (ptr, ...) @printf(ptr @.fmt.sep)");
        self.emit_br(&item_lbl, out);

        self.start_block(&item_lbl, out);
        let raw = self.next_tmp();
        let _ = writeln!(out, "  {raw} = and i64 {d_val}, -4");
        let hdr = self.next_tmp();
        let _ = writeln!(out, "  {hdr} = inttoptr i64 {raw} to ptr");
        let kg = self.next_tmp();
        let _ = writeln!(
            out,
            "  {kg} = getelementptr inbounds %ArchxDictHdr, ptr {hdr}, i32 0, i32 5"
        );
        let kp = self.next_tmp();
        let _ = writeln!(out, "  {kp} = load ptr, ptr {kg}, align 8");
        let kstore = Self::dict_key_storage_ir(k_ty);
        let kep = self.next_tmp();
        let _ = writeln!(out, "  {kep} = getelementptr inbounds {kstore}, ptr {kp}, i64 {pi}");
        let kv = self.emit_load_dict_key(k_ty, &kep, out);
        self.emit_print_inline_val(k_ty, &kv, true, span, out)?;

        if let Some(vt) = v_ty {
            let col = self.next_tmp();
            let _ = writeln!(out, "  {col} = call i32 (ptr, ...) @printf(ptr @.fmt.colon)");
            let vg = self.next_tmp();
            let _ = writeln!(
                out,
                "  {vg} = getelementptr inbounds %ArchxDictHdr, ptr {hdr}, i32 0, i32 6"
            );
            let vp = self.next_tmp();
            let _ = writeln!(out, "  {vp} = load ptr, ptr {vg}, align 8");
            let vmem = elem_mem_ir_type(vt);
            let vep = self.next_tmp();
            let _ = writeln!(out, "  {vep} = getelementptr inbounds {vmem}, ptr {vp}, i64 {pi}");
            let vv = self.emit_elem_load(vt, &vep, out);
            self.emit_print_inline_val(vt, &vv, true, span, out)?;
        }

        let pnext = self.next_tmp();
        self.emit_proven_arith(
            out, &pnext, "add", "nuw nsw", &pi, "1",
            Proof::loop_bound("print.index", "len <= MAX_ARRAY_LEN"),
            "dict print loop index is guarded by pi < len and live dict dense lengths are <= MAX_ARRAY_LEN (2^47); pi + 1 fits i64",
        );
        let _ = writeln!(out, "  store i64 {pnext}, ptr {idx_slot}, align 8");
        self.emit_br(&cond_lbl, out);

        self.start_block(&end_lbl, out);
        let cl = self.next_tmp();
        let _ = writeln!(out, "  {cl} = call i32 (ptr, ...) @printf(ptr @.fmt.rbrace)");
        if newline {
            let nl = self.next_tmp();
            let _ = writeln!(out, "  {nl} = call i32 (ptr, ...) @printf(ptr @.fmt.nl)");
        }
        if let Some(done) = set_done_lbl {
            self.emit_br(&done, out);
            self.start_block(&done, out);
        }
        Ok(())
    }

    // ---------------- `input([prompt])` --------------------------------------

    pub(super) fn gen_builtin_input(
        &mut self,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if args.len() > 1 {
            return Err(Diagnostic::new(
                "`input()` takes at most 1 argument (`input([prompt])`)",
                span,
            ));
        }
        self.used_input = true;
        let reg_arg = self.alloc_region_arg();
        let res = self.next_tmp();
        if args.len() == 1 {
            self.used_str_print = true;
            let (pty, pval) = self.eval_expr(&args[0], out)?;
            if pty != Type::Str {
                return Err(Diagnostic::new(
                    format!("`input()` prompt must be `str`, found `{}`", pty.name()),
                    args[0].span,
                ));
            }
            let _ = writeln!(
                out,
                "  {res} = call fastcc %ArchxStr @archx_input(%ArchxStr {pval}, i1 true, ptr {reg_arg})"
            );
        } else {
            let _ = writeln!(
                out,
                "  {res} = call fastcc %ArchxStr @archx_input(%ArchxStr zeroinitializer, i1 false, ptr {reg_arg})"
            );
        }
        self.stmt_temps.push(TempDrop {
            val: res.clone(),
            ty: Type::Str,
        });
        Ok((Type::Str, res))
    }

    // ---------------- `str(x)` & `f"..."` ------------------------------------

    pub(super) fn gen_conv_str(
        &mut self,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        self.used_str_type = true;
        if args.is_empty() {
            return Ok((Type::Str, "{ i64 0, i64 0 }".to_string()));
        }
        if args.len() != 1 {
            return Err(Diagnostic::new("`str()` takes at most 1 argument", span));
        }
        let (ty, val) = self.eval_expr(&args[0], out)?;
        let s = self.emit_value_to_str(&ty, &val, args[0].span, out)?;
        Ok((Type::Str, s))
    }

    /// `f"{x:spec}"` — implement the common Python format specifications.
    ///
    /// Supported: `[[fill]align][0][width][.precision][type]` where `type` is one of
    /// `f F e E g G d x X o b %` and `align` is one of `< > ^`. Anything else is rejected with a
    /// clear error rather than silently ignored.
    pub(super) fn emit_value_to_str_spec(
        &mut self,
        ty: &Type,
        val: &str,
        spec: &str,
        span: Span,
        out: &mut String,
    ) -> Result<String> {
        let parsed = parse_spec_template(spec.as_bytes(), &[])
            .ok_or_else(|| Diagnostic::new(format!("unsupported format spec `{{:{spec}}}`"), span))?;
        self.emit_value_to_str_parsed(ty, val, &parsed, span, out)
    }

    /// Resolves a parsed f-string format spec (which may contain nested replacement-field
    /// expressions such as `f"{x:>{width}}"`) and formats `val`.
    pub(super) fn emit_value_to_str_spec_parts(
        &mut self,
        ty: &Type,
        val: &str,
        parts: &[FStrSpecPart],
        span: Span,
        out: &mut String,
    ) -> Result<String> {
        let all_lit = parts.iter().all(|p| matches!(p, FStrSpecPart::Lit(_)));
        if all_lit {
            let raw: String = parts
                .iter()
                .map(|p| match p {
                    FStrSpecPart::Lit(text) => text.as_str(),
                    FStrSpecPart::Expr(_) => unreachable!(),
                })
                .collect();
            return self.emit_value_to_str_spec(ty, val, &raw, span, out);
        }
        let mut template: Vec<u8> = Vec::new();
        let mut dyn_vals: Vec<String> = Vec::new();
        let mut display = String::new();
        for part in parts {
            match part {
                FStrSpecPart::Lit(text) => {
                    template.extend_from_slice(text.as_bytes());
                    display.push_str(text);
                }
                FStrSpecPart::Expr(expr) => {
                    let (ety, eval) = self.eval_expr(expr, out)?;
                    let ssa = match ety {
                        Type::Int => eval,
                        Type::Bool => {
                            let z = self.next_tmp();
                            let _ = writeln!(out, "  {z} = zext i1 {eval} to i64");
                            z
                        }
                        other => {
                            return Err(Diagnostic::new(
                                format!(
                                    "nested format spec expression must be `int`, found `{}`",
                                    other.name()
                                ),
                                expr.span,
                            ))
                        }
                    };
                    template.push(2u8);
                    dyn_vals.push(ssa);
                    display.push_str("{}");
                }
            }
        }
        let parsed = parse_spec_template(&template, &dyn_vals).ok_or_else(|| {
            Diagnostic::new(format!("unsupported format spec `{{:{display}}}`"), span)
        })?;
        self.emit_value_to_str_parsed(ty, val, &parsed, span, out)
    }

    /// Formats one value according to a parsed spec whose width/precision may be runtime values.
    fn emit_value_to_str_parsed(
        &mut self,
        ty: &Type,
        val: &str,
        spec: &ParsedFmtSpec,
        span: Span,
        out: &mut String,
    ) -> Result<String> {
        let fill = spec.fill;
        let align = spec.align;
        let kind = spec.kind;
        let is_int_ty = *ty == Type::Int;
        let is_float_ty = *ty == Type::Float;
        let is_str_ty = *ty == Type::Str;

        // Dynamic (`any`) values have no static numeric kind here: render the value with the
        // runtime `str` formatter, then apply the positional part (fill/align/width/precision)
        // as a string spec.
        if *ty == Type::Any {
            let s = self.emit_value_to_str(ty, val, span, out)?;
            let norm = ParsedFmtSpec {
                fill,
                align,
                width: spec.width.clone(),
                prec: spec.prec.clone(),
                kind: None,
            };
            return self.emit_value_to_str_parsed(&Type::Str, &s, &norm, span, out);
        }

        // --- build the number body through sprintf so rounding matches C's `%f` (== Python) ---
        let mut body: String = match kind {
            Some('d') if is_int_ty => {
                self.used_str_from_int = true;
                let reg = self.alloc_region_arg();
                let r = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {r} = call fastcc %ArchxStr @archx_str_from_int(i64 {val}, ptr {reg})"
                );
                r
            }
            Some('x') | Some('X') | Some('o') | Some('b') if is_int_ty => {
                // Format specs use the *unprefixed* form (`{255:x}` is `ff`, not `0xff`).
                self.used_int_to_base_raw = true;
                let reg = self.alloc_region_arg();
                let base = if kind == Some('o') {
                    8
                } else if kind == Some('b') {
                    2
                } else {
                    16
                };
                let upper = matches!(kind, Some('X'));
                let r = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {r} = call fastcc %ArchxStr @archx_int_to_base_raw(i64 {val}, i32 {base}, i1 {upper}, ptr {reg})"
                );
                r
            }
            Some('f') | Some('F') | Some('e') | Some('E') | Some('g') | Some('G') | Some('%')
                if is_float_ty || is_int_ty =>
            {
                let dval = if is_int_ty {
                    let d = self.next_tmp();
                    let _ = writeln!(out, "  {d} = sitofp i64 {val} to double");
                    d
                } else {
                    val.to_string()
                };
                let precision = match &spec.prec {
                    Some(n) => n.as_ssa(),
                    None => "6".to_string(),
                };
                self.used_sprintf_fmt = true;
                let reg = self.alloc_region_arg();
                let dval = if kind == Some('%') {
                    // `{x:.1%}` multiplies by 100 and appends a percent sign.
                    let scaled = self.next_tmp();
                    let _ = writeln!(out, "  {scaled} = fmul double {dval}, 1.0e2");
                    scaled
                } else {
                    dval
                };
                let r = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {r} = call fastcc %ArchxStr @archx_str_from_float_fmt(double {dval}, ptr @.fmt.spec.{kindid}, i64 {precision}, ptr {reg})",
                    kindid = fmt_label_id(kind.unwrap())
                );
                if kind == Some('%') {
                    self.used_str_percent_suffix = true;
                    let lit = self.next_tmp();
                    let _ = writeln!(out, "  {lit} = call fastcc %ArchxStr @archx_str_percent_suffix(ptr {reg})");
                    let joined = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {joined} = call fastcc %ArchxStr @archx_str_concat(%ArchxStr {r}, %ArchxStr {lit}, ptr null)"
                    );
                    joined
                } else {
                    r
                }
            }
            None if is_float_ty => {
                self.used_str_from_float = true;
                let reg = self.alloc_region_arg();
                let r = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {r} = call fastcc %ArchxStr @archx_str_from_float(double {val}, ptr {reg})"
                );
                r
            }
            None if is_int_ty => {
                self.used_str_from_int = true;
                let reg = self.alloc_region_arg();
                let r = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {r} = call fastcc %ArchxStr @archx_str_from_int(i64 {val}, ptr {reg})"
                );
                r
            }
            None if is_str_ty => val.to_string(),
            Some('s') if is_str_ty => val.to_string(),
            _ => {
                // Fall back to the unspecialised conversion (`bool`, `None`, nested types), then
                // apply the positional fill/align/width/precision as a string spec.
                let s = self.emit_value_to_str(ty, val, span, out)?;
                let norm = ParsedFmtSpec {
                    fill,
                    align,
                    width: spec.width.clone(),
                    prec: spec.prec.clone(),
                    kind: None,
                };
                return self.emit_value_to_str_parsed(&Type::Str, &s, &norm, span, out);
            }
        };
        // Non-string branches construct a fresh string here; the string branches borrow the input
        // (or receive an already-tracked temporary), so they must not add a duplicate drop.
        if !is_str_ty {
            self.stmt_temps.push(TempDrop {
                val: body.clone(),
                ty: Type::Str,
            });
        }

        // Truncate for strings: `{s:.3}` keeps at most three characters.
        if is_str_ty {
            if let Some(p) = &spec.prec {
                self.used_slice_rt = true;
                let reg = self.alloc_region_arg();
                let r = self.next_tmp();
                let p = p.as_ssa();
                // AX-028: compat precision counts code points.
                if self.dialect.str_code_points() {
                    self.used_str_cp = true;
                    let _ = writeln!(
                        out,
                        "  {r} = call fastcc %ArchxStr @archx_str_cp_slice(%ArchxStr {body}, i64 0, i1 true, i64 {p}, i1 true, i64 1, ptr {reg})"
                    );
                } else {
                    self.used_str_slice = true;
                    let _ = writeln!(
                        out,
                        "  {r} = call fastcc %ArchxStr @archx_str_slice(%ArchxStr {body}, i64 0, i1 true, i64 {p}, i1 true, i64 1, ptr {reg})"
                    );
                }
                body = r;
                self.stmt_temps.push(TempDrop {
                    val: body.clone(),
                    ty: Type::Str,
                });
            }
        }

        let Some(width_val) = &spec.width else {
            return Ok(body);
        };
        if matches!(width_val, SpecNum::Const(0)) {
            return Ok(body);
        }
        let width = width_val.as_ssa();
        // AX-028: compat measures the pad width in code points (CPython), native in bytes.
        let cp_pad = self.dialect.str_code_points();
        if cp_pad {
            self.used_str_pad_cp = true;
        } else {
            self.used_str_pad = true;
        }
        let align_code: i64 = match align {
            Some('<') => 0,
            Some('>') => 1,
            Some('^') => 2,
            _ => match ty {
                Type::Int | Type::Float => 1,
                _ => 0,
            },
        };
        let reg = self.alloc_region_arg();
        let r = self.next_tmp();
        let helper = if cp_pad {
            "@archx_str_pad_cp"
        } else {
            "@archx_str_pad"
        };
        let _ = writeln!(
            out,
            "  {r} = call fastcc %ArchxStr {helper}(%ArchxStr {body}, i64 {width}, i8 {fill}, i64 {align_code}, ptr {reg})"
        );
        // Both pad helpers always return an owned copy (the fits-without-padding path clones),
        // so the formatted result is tracked here regardless of whether it changed.
        self.stmt_temps.push(TempDrop {
            val: r.clone(),
            ty: Type::Str,
        });
        Ok(r)
    }

    pub(super) fn emit_value_to_str(
        &mut self,
        ty: &Type,
        val: &str,
        span: Span,
        out: &mut String,
    ) -> Result<String> {
        self.used_str_type = true;
        match ty {
            Type::Str => Ok(val.to_string()),
            Type::Int => {
                self.used_str_from_int = true;
                let reg_arg = self.alloc_region_arg();
                let r = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {r} = call fastcc %ArchxStr @archx_str_from_int(i64 {val}, ptr {reg_arg})"
                );
                self.stmt_temps.push(TempDrop {
                    val: r.clone(),
                    ty: Type::Str,
                });
                Ok(r)
            }
            Type::BigInt => {
                self.used_bigint = true;
                let reg_arg = self.alloc_region_arg();
                let r = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {r} = call fastcc %ArchxStr @archx_bigint_to_str(%ArchxBig {val}, ptr {reg_arg})"
                );
                self.stmt_temps.push(TempDrop {
                    val: r.clone(),
                    ty: Type::Str,
                });
                Ok(r)
            }
            Type::Float => {
                self.used_str_from_float = true;
                let reg_arg = self.alloc_region_arg();
                let r = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {r} = call fastcc %ArchxStr @archx_str_from_float(double {val}, ptr {reg_arg})"
                );
                self.stmt_temps.push(TempDrop {
                    val: r.clone(),
                    ty: Type::Str,
                });
                Ok(r)
            }
            Type::Bool => {
                // AX-024: the dialect's words, not always the systems ones — `f"{True}"` in a
                // compat module must render `True` exactly as `print(True)` does.
                let (tw, fw) = self.dialect.bool_words();
                let (tw0, tw1) = pack_sso_str_words(tw.as_bytes());
                let (fw0, fw1) = pack_sso_str_words(fw.as_bytes());
                let r = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {r} = select i1 {val}, %ArchxStr {{ i64 {tw0}, i64 {tw1} }}, %ArchxStr {{ i64 {fw0}, i64 {fw1} }}"
                );
                Ok(r)
            }
            Type::Void => {
                let (nw0, nw1) = pack_sso_str_words(b"None");
                Ok(format!("{{ i64 {nw0}, i64 {nw1} }}"))
            }
            Type::Exception => {
                let r = self.emit_exc_msg_str(val, out);
                self.stmt_temps.push(TempDrop {
                    val: r.clone(),
                    ty: Type::Str,
                });
                Ok(r)
            }
            Type::Optional(inner) => {
                let opt_ir = ir_type(ty);
                let has = self.next_tmp();
                let _ = writeln!(out, "  {has} = extractvalue {opt_ir} {val}, 0");
                let res_slot = self.next_slot("stropt.res");
                let _ = writeln!(self.allocas, "  {res_slot} = alloca %ArchxStr, align 8");
                let (nw0, nw1) = pack_sso_str_words(b"None");
                let _ = writeln!(
                    out,
                    "  store %ArchxStr {{ i64 {nw0}, i64 {nw1} }}, ptr {res_slot}, align 8"
                );
                let some_lbl = self.fresh_label("stropt.some");
                let done_lbl = self.fresh_label("stropt.done");
                self.emit_cond_br(&has, &some_lbl, &done_lbl, out);

                self.start_block(&some_lbl, out);
                let iv = self.next_tmp();
                let _ = writeln!(out, "  {iv} = extractvalue {opt_ir} {val}, 1");
                let inner_s = self.emit_value_to_str(inner, &iv, span, out)?;
                let owned_s = if self.claim_stmt_temp(&inner_s) {
                    inner_s
                } else {
                    self.emit_clone_value(&Type::Str, &inner_s, out)
                };
                let _ = writeln!(out, "  store %ArchxStr {owned_s}, ptr {res_slot}, align 8");
                self.emit_br(&done_lbl, out);

                self.start_block(&done_lbl, out);
                let r = self.next_tmp();
                let _ = writeln!(out, "  {r} = load %ArchxStr, ptr {res_slot}, align 8");
                self.stmt_temps.push(TempDrop {
                    val: r.clone(),
                    ty: Type::Str,
                });
                Ok(r)
            }
            Type::Tuple(items) => {
                let (lp0, lp1) = pack_sso_str_words(b"(");
                let mut acc = format!("{{ i64 {lp0}, i64 {lp1} }}");
                let tup_ir = ir_type(ty);
                for (i, item_ty) in items.iter().enumerate() {
                    if i > 0 {
                        let (sp0, sp1) = pack_sso_str_words(b", ");
                        let sep = format!("{{ i64 {sp0}, i64 {sp1} }}");
                        acc = self.emit_str_concat_call(&acc, &sep, out);
                    }
                    let fv = self.next_tmp();
                    let _ = writeln!(out, "  {fv} = extractvalue {tup_ir} {val}, {i}");
                    let es = self.emit_elem_to_repr_str(item_ty, &fv, span, out)?;
                    acc = self.emit_str_concat_call(&acc, &es, out);
                }
                let close_bytes: &[u8] = if items.len() == 1 { b",)" } else { b")" };
                let (rp0, rp1) = pack_sso_str_words(close_bytes);
                let rp = format!("{{ i64 {rp0}, i64 {rp1} }}");
                Ok(self.emit_str_concat_call(&acc, &rp, out))
            }
            Type::Any => {
                self.mark_runtime_type(&Type::Any);
                self.used_any_rt = true;
                let reg_arg = self.alloc_region_arg();
                let r = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {r} = call fastcc %ArchxStr @archx_any_to_str(%ArchxAny {val}, ptr {reg_arg})"
                );
                self.stmt_temps.push(TempDrop {
                    val: r.clone(),
                    ty: Type::Str,
                });
                Ok(r)
            }
            Type::Array(elem_ty) => self.emit_array_to_str(elem_ty, val, span, out),
            Type::Dict(k_ty, v_ty) => {
                self.emit_dict_or_set_to_str(k_ty, Some(v_ty), val, span, out)
            }
            Type::Set(elem_ty) => self.emit_dict_or_set_to_str(elem_ty, None, val, span, out),
            Type::Fn { .. } => {
                let (w0, w1) = pack_sso_str_words(b"<function>");
                Ok(format!("{{ i64 {w0}, i64 {w1} }}"))
            }
            Type::CStr => {
                // AX-044: `str(c)` reads a NUL-terminated C string into an owned Archx `str`
                // (heap-allocated, so the result outlives the C buffer and drops normally).
                self.used_str_from_cstr = true;
                let reg_arg = self.alloc_region_arg();
                let r = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {r} = call fastcc %ArchxStr @archx_str_from_cstr(ptr {val}, ptr {reg_arg})"
                );
                self.stmt_temps.push(TempDrop {
                    val: r.clone(),
                    ty: Type::Str,
                });
                Ok(r)
            }
            other => Err(Diagnostic::new(
                format!("cannot convert `{}` to `str`", other.name()),
                span,
            )),
        }
    }

    /// Renders one container *element* for `str()`/`f"..."` (AX-024): same rendering rule the
    /// print path uses — a `str` inside a container is repr'd (single-quoted) in compat and raw
    /// in native, everything else goes through the one entry point unchanged.
    fn emit_elem_to_repr_str(
        &mut self,
        ty: &Type,
        val: &str,
        span: Span,
        out: &mut String,
    ) -> Result<String> {
        if matches!(ty, Type::Str) && self.dialect.container_repr() {
            // AX-024: CPython-quoted/escaped repr via the shared runtime helper.
            self.mark_str_repr_needed();
            let reg = self.alloc_region_arg();
            let r = self.next_tmp();
            let _ = writeln!(
                out,
                "  {r} = call fastcc %ArchxStr @archx_str_repr(%ArchxStr {val}, ptr {reg})"
            );
            return Ok(r);
        }
        self.emit_value_to_str(ty, val, span, out)
    }

    /// `str(list)` / `f"{list}"` — builds `[e0, e1, ...]` as a string, mirroring
    /// `emit_print_array`'s loop but accumulating with `archx_str_concat` (AX-024).
    fn emit_array_to_str(
        &mut self,
        elem_ty: &Type,
        val: &str,
        span: Span,
        out: &mut String,
    ) -> Result<String> {
        if matches!(elem_ty, Type::Struct(_) | Type::GenericInst { .. }) {
            return Err(Diagnostic::new(
                "`str` does not format lists of structs automatically; format fields in a loop",
                span,
            ));
        }
        let (ob0, ob1) = pack_sso_str_words(b"[");
        let acc_slot = self.next_slot("lstr.acc");
        let _ = writeln!(self.allocas, "  {acc_slot} = alloca %ArchxStr, align 8");
        let _ = writeln!(
            out,
            "  store %ArchxStr {{ i64 {ob0}, i64 {ob1} }}, ptr {acc_slot}, align 8"
        );
        let len = self.next_tmp();
        let _ = writeln!(out, "  {len} = extractvalue %ArchxVec {val}, 0");
        let data = self.next_tmp();
        let _ = writeln!(out, "  {data} = extractvalue %ArchxVec {val}, 2");
        // Loop-iteration concat links are dropped inside the iteration's own blocks so the
        // drop sites dominate (a function-end drop could not see them from earlier blocks).
        let temps_mark = self.stmt_temps.len();

        let idx_slot = self.next_slot("lstr.idx");
        let _ = writeln!(self.allocas, "  {idx_slot} = alloca i64, align 8");
        let _ = writeln!(out, "  store i64 0, ptr {idx_slot}, align 8");
        let cond_lbl = self.fresh_label("lstr.cond");
        let body_lbl = self.fresh_label("lstr.body");
        let sep_lbl = self.fresh_label("lstr.sep");
        let elem_lbl = self.fresh_label("lstr.elem");
        let end_lbl = self.fresh_label("lstr.end");
        self.emit_br(&cond_lbl, out);

        self.start_block(&cond_lbl, out);
        let i = self.next_tmp();
        let _ = writeln!(out, "  {i} = load i64, ptr {idx_slot}, align 8");
        let more = self.next_tmp();
        let _ = writeln!(out, "  {more} = icmp slt i64 {i}, {len}");
        self.emit_cond_br(&more, &body_lbl, &end_lbl, out);

        self.start_block(&body_lbl, out);
        let gt0 = self.next_tmp();
        let _ = writeln!(out, "  {gt0} = icmp sgt i64 {i}, 0");
        self.emit_cond_br(&gt0, &sep_lbl, &elem_lbl, out);

        // The separator is added in the element block, not its own block: every concat temp
        // must be created and dropped within one block (LLVM dominance — AX-024).
        self.start_block(&sep_lbl, out);
        self.emit_br(&elem_lbl, out);

        self.start_block(&elem_lbl, out);
        let mem_ty = elem_mem_ir_type(elem_ty);
        let ep = self.next_tmp();
        let _ = writeln!(out, "  {ep} = getelementptr inbounds {mem_ty}, ptr {data}, i64 {i}");
        let elem_val = self.emit_elem_load(elem_ty, &ep, out);
        let es = self.emit_elem_to_repr_str(elem_ty, &elem_val, span, out)?;
        let acc1 = self.next_tmp();
        let _ = writeln!(out, "  {acc1} = load %ArchxStr, ptr {acc_slot}, align 8");
        let sep_gt0 = self.next_tmp();
        let _ = writeln!(out, "  {sep_gt0} = icmp sgt i64 {i}, 0");
        let (sp0, sp1) = pack_sso_str_words(b", ");
        let sep_sso = format!("{{ i64 {sp0}, i64 {sp1} }}");
        let sep_sel = self.next_tmp();
        let _ = writeln!(
            out,
            "  {sep_sel} = select i1 {sep_gt0}, %ArchxStr {sep_sso}, %ArchxStr {{ i64 0, i64 0 }}"
        );
        let acc_sep = self.emit_str_concat_call(&acc1, &sep_sel, out);
        let acc2 = self.emit_str_concat_call(&acc_sep, &es, out);
        self.claim_stmt_temp(&acc2);
        self.stmt_temps.push(TempDrop {
            val: acc2.clone(),
            ty: Type::Str,
        });
        let _ = writeln!(out, "  store %ArchxStr {acc2}, ptr {acc_slot}, align 8");
        let inext = self.next_tmp();
        let _ = writeln!(out, "  {inext} = add i64 {i}, 1");
        let _ = writeln!(out, "  store i64 {inext}, ptr {idx_slot}, align 8");
        self.flush_stmt_temps_from(temps_mark, out);
        self.emit_br(&cond_lbl, out);

        self.start_block(&end_lbl, out);
        let accf = self.next_tmp();
        let _ = writeln!(out, "  {accf} = load %ArchxStr, ptr {acc_slot}, align 8");
        let (cb0, cb1) = pack_sso_str_words(b"]");
        let done = self.emit_str_concat_call(&accf, &format!("{{ i64 {cb0}, i64 {cb1} }}"), out);
        self.claim_stmt_temp(&done);
        Ok(done)
    }

    /// `str(dict)` / `str(set)` — builds `{k: v, ...}` / `{e, ...}`, mirroring
    /// `emit_print_dict_or_set` (AX-024).
    fn emit_dict_or_set_to_str(
        &mut self,
        k_ty: &Type,
        v_ty: Option<&Type>,
        d_val: &str,
        span: Span,
        out: &mut String,
    ) -> Result<String> {
        if let Some(Type::Struct(sname)) = v_ty {
            return Err(Diagnostic::new(
                format!("`str` does not format dict values of struct `{sname}` automatically"),
                span,
            ));
        }
        self.used_dict_type = true;
        let (ob0, ob1) = pack_sso_str_words(b"{");
        let acc_slot = self.next_slot("dstr.acc");
        let _ = writeln!(self.allocas, "  {acc_slot} = alloca %ArchxStr, align 8");
        let _ = writeln!(
            out,
            "  store %ArchxStr {{ i64 {ob0}, i64 {ob1} }}, ptr {acc_slot}, align 8"
        );
        let len = self.emit_dict_len(d_val, out);
        let temps_mark = self.stmt_temps.len();
        let idx_slot = self.next_slot("dstr.idx");
        let _ = writeln!(self.allocas, "  {idx_slot} = alloca i64, align 8");
        let _ = writeln!(out, "  store i64 0, ptr {idx_slot}, align 8");
        let cond_lbl = self.fresh_label("dstr.cond");
        let body_lbl = self.fresh_label("dstr.body");
        let sep_lbl = self.fresh_label("dstr.sep");
        let item_lbl = self.fresh_label("dstr.item");
        let end_lbl = self.fresh_label("dstr.end");
        self.emit_br(&cond_lbl, out);

        self.start_block(&cond_lbl, out);
        let i = self.next_tmp();
        let _ = writeln!(out, "  {i} = load i64, ptr {idx_slot}, align 8");
        let more = self.next_tmp();
        let _ = writeln!(out, "  {more} = icmp slt i64 {i}, {len}");
        self.emit_cond_br(&more, &body_lbl, &end_lbl, out);

        self.start_block(&body_lbl, out);
        let gt0 = self.next_tmp();
        let _ = writeln!(out, "  {gt0} = icmp sgt i64 {i}, 0");
        self.emit_cond_br(&gt0, &sep_lbl, &item_lbl, out);

        self.start_block(&sep_lbl, out);
        self.emit_br(&item_lbl, out);

        self.start_block(&item_lbl, out);
        let sep_gt0 = self.next_tmp();
        let _ = writeln!(out, "  {sep_gt0} = icmp sgt i64 {i}, 0");
        let (sp0, sp1) = pack_sso_str_words(b", ");
        let sep_sso = format!("{{ i64 {sp0}, i64 {sp1} }}");
        let raw = self.next_tmp();
        let _ = writeln!(out, "  {raw} = and i64 {d_val}, -4");
        let hdr = self.next_tmp();
        let _ = writeln!(out, "  {hdr} = inttoptr i64 {raw} to ptr");
        let kg = self.next_tmp();
        let _ = writeln!(
            out,
            "  {kg} = getelementptr inbounds %ArchxDictHdr, ptr {hdr}, i32 0, i32 5"
        );
        let kp = self.next_tmp();
        let _ = writeln!(out, "  {kp} = load ptr, ptr {kg}, align 8");
        let kstore = Self::dict_key_storage_ir(k_ty);
        let kep = self.next_tmp();
        let _ = writeln!(out, "  {kep} = getelementptr inbounds {kstore}, ptr {kp}, i64 {i}");
        let kv = self.emit_load_dict_key(k_ty, &kep, out);
        let ks = self.emit_elem_to_repr_str(k_ty, &kv, span, out)?;
        let acc1 = self.next_tmp();
        let _ = writeln!(out, "  {acc1} = load %ArchxStr, ptr {acc_slot}, align 8");
        let sep_sel = self.next_tmp();
        let _ = writeln!(
            out,
            "  {sep_sel} = select i1 {sep_gt0}, %ArchxStr {sep_sso}, %ArchxStr {{ i64 0, i64 0 }}"
        );
        let acc_sep = self.emit_str_concat_call(&acc1, &sep_sel, out);
        let acc2 = self.emit_str_concat_call(&acc_sep, &ks, out);
        self.claim_stmt_temp(&acc2);
        self.stmt_temps.push(TempDrop {
            val: acc2.clone(),
            ty: Type::Str,
        });
        let _ = writeln!(out, "  store %ArchxStr {acc2}, ptr {acc_slot}, align 8");

        if let Some(vt) = v_ty {
            let accc = self.next_tmp();
            let _ = writeln!(out, "  {accc} = load %ArchxStr, ptr {acc_slot}, align 8");
            let (co0, co1) = pack_sso_str_words(b": ");
            let acc3 =
                self.emit_str_concat_call(&accc, &format!("{{ i64 {co0}, i64 {co1} }}"), out);
            self.claim_stmt_temp(&acc3);
            self.stmt_temps.push(TempDrop {
                val: acc3.clone(),
                ty: Type::Str,
            });
            let vg = self.next_tmp();
            let _ = writeln!(
                out,
                "  {vg} = getelementptr inbounds %ArchxDictHdr, ptr {hdr}, i32 0, i32 6"
            );
            let vp = self.next_tmp();
            let _ = writeln!(out, "  {vp} = load ptr, ptr {vg}, align 8");
            let vmem = elem_mem_ir_type(vt);
            let vep = self.next_tmp();
            let _ = writeln!(out, "  {vep} = getelementptr inbounds {vmem}, ptr {vp}, i64 {i}");
            let vv = self.emit_elem_load(vt, &vep, out);
            let vs = self.emit_elem_to_repr_str(vt, &vv, span, out)?;
            let acc4 = self.emit_str_concat_call(&acc3, &vs, out);
            self.claim_stmt_temp(&acc4);
            self.stmt_temps.push(TempDrop {
                val: acc4.clone(),
                ty: Type::Str,
            });
            let _ = writeln!(out, "  store %ArchxStr {acc4}, ptr {acc_slot}, align 8");
        }

        let inext = self.next_tmp();
        let _ = writeln!(out, "  {inext} = add i64 {i}, 1");
        let _ = writeln!(out, "  store i64 {inext}, ptr {idx_slot}, align 8");
        self.flush_stmt_temps_from(temps_mark, out);
        self.emit_br(&cond_lbl, out);

        self.start_block(&end_lbl, out);
        let accf = self.next_tmp();
        let _ = writeln!(out, "  {accf} = load %ArchxStr, ptr {acc_slot}, align 8");
        let (cb0, cb1) = pack_sso_str_words(b"}");
        let done = self.emit_str_concat_call(&accf, &format!("{{ i64 {cb0}, i64 {cb1} }}"), out);
        self.claim_stmt_temp(&done);
        Ok(done)
    }

    /// `repr(x)` spelling for f-string conversions and debug fields (`{x=}` / `{x!r}`).
    /// Compat quotes strings (matching container element repr); native keeps its raw string form.
    pub(super) fn emit_value_to_repr(
        &mut self,
        ty: &Type,
        val: &str,
        span: Span,
        out: &mut String,
    ) -> Result<String> {
        if matches!(ty, Type::Str) {
            return self.emit_elem_to_repr_str(ty, val, span, out);
        }
        self.emit_value_to_str(ty, val, span, out)
    }

    /// `!a` (ascii) conversion. For ASCII strings this equals repr; non-ASCII escaping is a
    /// documented future refinement, so the current spelling matches `!r` in both dialects.
    pub(super) fn emit_value_to_ascii(
        &mut self,
        ty: &Type,
        val: &str,
        span: Span,
        out: &mut String,
    ) -> Result<String> {
        self.emit_value_to_repr(ty, val, span, out)
    }

    pub(super) fn gen_fstring(
        &mut self,
        parts: &[FStrPart],
        out: &mut String,
    ) -> Result<(Type, String)> {
        self.used_str_type = true;
        if parts.is_empty() {
            return Ok((Type::Str, "{ i64 0, i64 0 }".to_string()));
        }

        let mut acc: Option<String> = None;
        for part in parts {
            let seg = match part {
                FStrPart::Lit(lit) => {
                    let lit_expr = Expr {
                        kind: ExprKind::Str(lit.clone()),
                        origin: crate::ast::NodeOrigin::new(self.dialect, Span::new(1, 1)),
                    };
                    self.eval_expr(&lit_expr, out)?.1
                }
                FStrPart::Expr(expr) => {
                    let (ty, val) = self.eval_expr(expr, out)?;
                    self.emit_value_to_str(&ty, &val, expr.span, out)?
                }
                FStrPart::Formatted {
                    expr,
                    conversion,
                    spec,
                    debug,
                } => {
                    let (ty, val) = self.eval_expr(expr, out)?;
                    // Python's debug `=` uses repr when there is no format spec; with a spec
                    // (even an empty one) the value is formatted directly unless `!conv` is given.
                    let eff_conv = match conversion {
                        Some(c) => Some(*c),
                        None if debug.is_some() && spec.is_none() => Some(FStrConv::Repr),
                        None => None,
                    };
                    let mut rendered = if let Some(conv) = eff_conv {
                        let s = match conv {
                            FStrConv::Str => self.emit_value_to_str(&ty, &val, expr.span, out)?,
                            FStrConv::Repr => self.emit_value_to_repr(&ty, &val, expr.span, out)?,
                            FStrConv::Ascii => {
                                self.emit_value_to_ascii(&ty, &val, expr.span, out)?
                            }
                        };
                        if let Some(sp) = spec {
                            self.emit_value_to_str_spec_parts(&Type::Str, &s, sp, expr.span, out)?
                        } else {
                            s
                        }
                    } else if let Some(sp) = spec {
                        self.emit_value_to_str_spec_parts(&ty, &val, sp, expr.span, out)?
                    } else {
                        self.emit_value_to_str(&ty, &val, expr.span, out)?
                    };
                    if let Some(prefix) = debug {
                        let prefix_expr = Expr {
                            kind: ExprKind::Str(prefix.clone()),
                            origin: crate::ast::NodeOrigin::new(self.dialect, Span::new(1, 1)),
                        };
                        let pre = self.eval_expr(&prefix_expr, out)?.1;
                        rendered = self.emit_str_concat_call(&pre, &rendered, out);
                    }
                    rendered
                }
            };
            acc = Some(match acc {
                None => seg,
                Some(prev) => self.emit_str_concat_call(&prev, &seg, out),
            });
        }
        Ok((Type::Str, acc.unwrap()))
    }
}

/// A width/precision value: compile-time constant or runtime SSA integer (nested spec field).
#[derive(Debug, Clone)]
enum SpecNum {
    Const(i64),
    Dyn(String),
}

impl SpecNum {
    fn as_ssa(&self) -> String {
        match self {
            SpecNum::Const(n) => n.to_string(),
            SpecNum::Dyn(s) => s.clone(),
        }
    }
}

#[derive(Debug, Clone)]
struct ParsedFmtSpec {
    fill: u8,
    align: Option<char>,
    width: Option<SpecNum>,
    prec: Option<SpecNum>,
    kind: Option<char>,
}

/// Parses `[[fill]align][0][width][.precision][type]`; a byte `2` marks a nested replacement-field
/// hold whose SSA integer value is supplied in `dyn_vals` in order.
fn parse_spec_template(bytes: &[u8], dyn_vals: &[String]) -> Option<ParsedFmtSpec> {
    let mut i = 0usize;
    let mut dyn_i = 0usize;
    let mut fill = b' ';
    let mut align: Option<char> = None;
    if bytes.len() >= 2 && matches!(bytes[1] as char, '<' | '>' | '^') {
        if bytes[0] == 2 {
            return None;
        }
        fill = bytes[0];
        align = Some(bytes[1] as char);
        i = 2;
    } else if !bytes.is_empty() && matches!(bytes[0] as char, '<' | '>' | '^') {
        align = Some(bytes[0] as char);
        i = 1;
    } else if !bytes.is_empty() && bytes[0] == b'0' {
        fill = b'0';
        align = Some('>');
        i = 1;
    }
    let mut width_digits = String::new();
    let mut width_hole: Option<String> = None;
    while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == 2) {
        if bytes[i] == 2 {
            if width_hole.is_some() || !width_digits.is_empty() {
                return None;
            }
            let v = dyn_vals.get(dyn_i)?.clone();
            dyn_i += 1;
            width_hole = Some(v);
        } else {
            if width_hole.is_some() {
                return None;
            }
            width_digits.push(bytes[i] as char);
        }
        i += 1;
    }
    let width = if let Some(h) = width_hole {
        Some(SpecNum::Dyn(h))
    } else if !width_digits.is_empty() {
        Some(SpecNum::Const(width_digits.parse::<i64>().ok()?))
    } else {
        None
    };
    let mut prec = None;
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        let mut pdigits = String::new();
        let mut phole: Option<String> = None;
        while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == 2) {
            if bytes[i] == 2 {
                if phole.is_some() || !pdigits.is_empty() {
                    return None;
                }
                let v = dyn_vals.get(dyn_i)?.clone();
                dyn_i += 1;
                phole = Some(v);
            } else {
                if phole.is_some() {
                    return None;
                }
                pdigits.push(bytes[i] as char);
            }
            i += 1;
        }
        if pdigits.is_empty() && phole.is_none() {
            return None;
        }
        prec = Some(match phole {
            Some(h) => SpecNum::Dyn(h),
            None => SpecNum::Const(pdigits.parse::<i64>().ok()?),
        });
    }
    let kind = if i < bytes.len() {
        let b = bytes[i];
        if b == 2 {
            return None;
        }
        let c = b as char;
        if !matches!(c, 'f' | 'F' | 'e' | 'E' | 'g' | 'G' | 'd' | 'x' | 'X' | 'o' | 'b' | '%' | 's')
        {
            return None;
        }
        if i + 1 != bytes.len() {
            return None;
        }
        i += 1;
        Some(c)
    } else {
        None
    };
    if i != bytes.len() || dyn_i != dyn_vals.len() {
        return None;
    }
    Some(ParsedFmtSpec {
        fill,
        align,
        width,
        prec,
        kind,
    })
}

fn fmt_label_id(kind: char) -> &'static str {
    match kind {
        'f' => "f",
        'F' => "F",
        'e' => "e",
        'E' => "E",
        'g' => "g",
        'G' => "G",
        _ => "pct",
    }
}
