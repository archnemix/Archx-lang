//! AX-047: compat-dialect exception lowering (`try`/`except`/`else`/`finally`, `raise`,
//! exception constructors, runtime-failure raises, and explicit propagation checks).
//!
//! The design is safety-first and portable: no LLVM unwinding tables, no personality routines, no
//! `setjmp`/`longjmp`. A shared pending-exception pointer is set by a raising operation; every
//! potentially raising call/failure site emits an ordinary CFG branch that runs the same RAII
//! drops/clones the normal exits use, then jumps to the lexically enclosing handler, `finally`, or
//! function epilogue. `finally` uses a per-statement completion record so `return`, `break`,
//! `continue`, and exceptions all execute it exactly once and a transfer inside `finally`
//! overrides the pending one (dropping the abandoned return value or exception).
use std::fmt::Write as _;

use crate::ast::*;
use crate::diag::{Diagnostic, Result, Span};
use crate::exceptions as exc_model;

use super::expr::pack_long_str_w0;
use super::*;

const ACT_NORMAL: i32 = 0;
const ACT_RETURN: i32 = 1;
const ACT_BREAK: i32 = 2;
const ACT_CONTINUE: i32 = 3;
const ACT_EXCEPTION: i32 = 4;

impl Codegen {
    pub(super) fn is_compat(&self) -> bool {
        self.dialect == crate::dialect::Dialect::Compat
    }

    // ---------------- exception value creation / raising primitives ----------------

    /// Emit a `%ArchxStr` SSA value for a compile-time message literal (SSO for <= 12 bytes, a
    /// static data global otherwise). Does not allocate and does not need a drop.
    pub(super) fn emit_exc_literal_str(&mut self, msg: &str, out: &mut String) -> String {
        self.used_exception_rt = true;
        self.used_str_type = true;
        let bytes = msg.as_bytes();
        if bytes.len() <= 12 {
            self.eval_str_lit(msg).1
        } else {
            let sym = self.strings.intern(msg);
            let w0 = pack_long_str_w0(bytes);
            let p_int = self.next_tmp();
            let _ = writeln!(out, "  {p_int} = ptrtoint ptr {sym} to i64");
            let s0 = self.next_tmp();
            let _ = writeln!(out, "  {s0} = insertvalue %ArchxStr poison, i64 {w0}, 0");
            let s1 = self.next_tmp();
            let _ = writeln!(out, "  {s1} = insertvalue %ArchxStr {s0}, i64 {p_int}, 1");
            s1
        }
    }

    /// Allocate a new exception object of `kind` (a `src/exceptions.rs` id) with `msg` as its
    /// owned message. `msg` is borrowed by the helper (cloned internally), so callers keep normal
    /// temp-drop semantics.
    pub(super) fn emit_exc_new_val(
        &mut self,
        kind: u16,
        msg_val: &str,
        out: &mut String,
    ) -> String {
        self.used_exception_rt = true;
        let e = self.next_tmp();
        let _ = writeln!(
            out,
            "  {e} = call fastcc ptr @archx_exc_new(i64 {kind}, %ArchxStr {msg_val})"
        );
        e
    }

    pub(super) fn emit_exc_new_literal(
        &mut self,
        kind: u16,
        msg: &str,
        out: &mut String,
    ) -> String {
        let mv = self.emit_exc_literal_str(msg, out);
        self.emit_exc_new_val(kind, &mv, out)
    }

    /// Prepend a traceback frame naming the current function and `line` to exception `e`.
    pub(super) fn emit_exc_push_frame(&mut self, e: &str, line: usize, out: &mut String) {
        self.used_exception_rt = true;
        let file = self.source_file.clone();
        let func = if self.current_func_name.is_empty() {
            "<module>".to_string()
        } else {
            self.current_func_name.clone()
        };
        let file_sym = self.strings.intern(&file);
        let func_sym = self.strings.intern(&func);
        let line = line.max(1);
        let _ = writeln!(
            out,
            "  call fastcc void @archx_exc_push_frame(ptr {e}, ptr {file_sym}, ptr {func_sym}, i64 {line})"
        );
    }

    /// Set the shared pending slot to an owned exception pointer and transfer control to the
    /// current exception target. The pointer ownership moves into the pending slot.
    pub(super) fn emit_exc_raise_ptr(
        &mut self,
        e: &str,
        line: usize,
        push_frame: bool,
        out: &mut String,
    ) {
        self.used_exception_rt = true;
        if push_frame {
            self.emit_exc_push_frame(e, line, out);
        }
        let _ = writeln!(out, "  store ptr {e}, ptr @__archx_exc_pending, align 8");
        self.emit_exception_transfer(out);
    }

    /// Raise CPython's exact `TypeError` for `ord()` on a string whose code-point length is
    /// `n_val` (an i64 SSA value): `"ord() expected a character, but string of length N found"`.
    pub(super) fn emit_raise_ord_len(&mut self, n_val: &str, out: &mut String) -> Result<()> {
        self.used_exception_rt = true;
        self.used_str_type = true;
        self.used_str_concat = true;
        self.used_str_from_int = true;
        let saved_temps = self.stmt_temps.clone();
        let pre = self.emit_exc_literal_str(
            "ord() expected a character, but string of length ",
            out,
        );
        let num = self.next_tmp();
        let _ = writeln!(
            out,
            "  {num} = call fastcc %ArchxStr @archx_str_from_int(i64 {n_val}, ptr null)"
        );
        self.stmt_temps.push(TempDrop {
            val: num.clone(),
            ty: Type::Str,
        });
        let suf = self.emit_exc_literal_str(" found", out);
        let t1 = self.next_tmp();
        let _ = writeln!(
            out,
            "  {t1} = call fastcc %ArchxStr @archx_str_concat(%ArchxStr {pre}, %ArchxStr {num}, ptr null)"
        );
        self.stmt_temps.push(TempDrop {
            val: t1.clone(),
            ty: Type::Str,
        });
        let t2 = self.next_tmp();
        let _ = writeln!(
            out,
            "  {t2} = call fastcc %ArchxStr @archx_str_concat(%ArchxStr {t1}, %ArchxStr {suf}, ptr null)"
        );
        self.stmt_temps.push(TempDrop {
            val: t2.clone(),
            ty: Type::Str,
        });
        let e = self.emit_exc_new_val(crate::exceptions::TYPE_ERROR, &t2, out);
        let line = self.current_line.max(1);
        self.emit_exc_raise_ptr(&e, line, true, out);
        self.stmt_temps = saved_temps;
        Ok(())
    }

    /// Raise `KeyError` with Python's `repr(key)` message for a dict/set key of `k_ty`.
    pub(super) fn emit_raise_key_error(&mut self, k_ty: &Type, key_val: &str, out: &mut String) -> Result<()> {
        self.used_exception_rt = true;
        let saved_temps = self.stmt_temps.clone();
        let msg = match k_ty {
            Type::Str => {
                // Wrap the key in single quotes like Python's repr for ordinary string keys.
                self.used_str_type = true;
                self.used_str_concat = true;
                let (_, q) = self.eval_str_lit("'");
                let t1 = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {t1} = call fastcc %ArchxStr @archx_str_concat(%ArchxStr {q}, %ArchxStr {key_val}, ptr null)"
                );
                self.stmt_temps.push(TempDrop {
                    val: t1.clone(),
                    ty: Type::Str,
                });
                let t2 = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {t2} = call fastcc %ArchxStr @archx_str_concat(%ArchxStr {t1}, %ArchxStr {q}, ptr null)"
                );
                self.stmt_temps.push(TempDrop {
                    val: t2.clone(),
                    ty: Type::Str,
                });
                t2
            }
            _ => {
                let span = Span::new(self.current_line.max(1), 1);
                self.emit_value_to_str(k_ty, key_val, span, out)?
            }
        };
        let e = self.emit_exc_new_val(crate::exceptions::KEY_ERROR, &msg, out);
        let line = self.current_line.max(1);
        self.emit_exc_raise_ptr(&e, line, true, out);
        // Restore the success path's temporary list: the error edge above dropped its snapshot.
        self.stmt_temps = saved_temps;
        Ok(())
    }

    /// Raise a freshly constructed built-in exception with a literal message from a runtime
    /// failure site (`1/0`, bounds check, missing key, assert, ...).
    pub(super) fn emit_raise_builtin(
        &mut self,
        kind: u16,
        msg: &str,
        out: &mut String,
    ) {
        let line = self.current_line.max(1);
        self.emit_raise_builtin_line(kind, msg, line, out);
    }

    /// AX-060: like [`Self::emit_raise_builtin`] but with an explicit source line from the
    /// expression span (dynamic operations run outside a statement's `current_line` update).
    pub(super) fn emit_raise_builtin_line(
        &mut self,
        kind: u16,
        msg: &str,
        line: usize,
        out: &mut String,
    ) {
        let line = line.max(1);
        self.used_exception_rt = true;
        let e = self.emit_exc_new_literal(kind, msg, out);
        self.emit_exc_raise_ptr(&e, line, true, out);
    }

    /// Emit the post-call pending-exception check for compat code. The caller's result value is
    /// not touched; on a raised exception the error edge runs cleanup and branches to the active
    /// handler/finally/function target. `line` is the call-site line for the traceback frame.
    pub(super) fn emit_exc_check(&mut self, line: usize, out: &mut String) {
        if !self.is_compat() {
            return;
        }
        self.used_exception_rt = true;
        let pp = self.next_tmp();
        let _ = writeln!(out, "  {pp} = load ptr, ptr @__archx_exc_pending, align 8");
        let has = self.next_tmp();
        let _ = writeln!(out, "  {has} = icmp ne ptr {pp}, null");
        let fail = self.fresh_label("exc.unwind");
        let ok = self.fresh_label("exc.ok");
        self.emit_cond_br(&has, &fail, &ok, out);
        self.start_block(&fail, out);
        self.emit_exc_push_frame(&pp, line, out);
        self.emit_exception_transfer(out);
        self.start_block(&ok, out);
    }

    // ---------------- cleanup and transfer helpers ----------------

    /// Drop `stmt_temps` on an error edge without consuming them from the success path. Used by
    /// exception transfer so partial expression temporaries are freed exactly once.
    fn emit_temp_drops_snapshot(&mut self, out: &mut String) {
        let temps = self.stmt_temps.clone();
        for td in temps.into_iter().rev() {
            self.emit_drop_value(&td.ty, &td.val, out);
        }
    }

    /// Discard completion records of finally frames that are being exited/overridden: frames at
    /// indices `min_index..` (these are frames whose body was currently executing, i.e. a transfer
    /// from inside `finally` overrides their pending return/exception). Any pending return value or
    /// exception reference owned by the frame is dropped; a frame's active-restore scope is handled
    /// separately by the normal scope cleanup.
    pub(super) fn emit_override_finally_frames(&mut self, min_index: usize, out: &mut String) {
        let frames: Vec<FinallyFrame> = self.finally_stack[min_index..]
            .iter()
            .rev()
            .cloned()
            .collect();
        for f in frames {
            let act = self.next_tmp();
            let _ = writeln!(out, "  {act} = load i32, ptr {}, align 8", f.act_slot);
            // Return pending value drop (only when the return type owns heap memory).
            if let (Some(ty), Some(ret_ir), Some(slot)) =
                (f.ret_drop_ty.clone(), f.ret_ir.clone(), f.ret_slot.clone())
            {
                let is_ret = self.next_tmp();
                let _ = writeln!(out, "  {is_ret} = icmp eq i32 {act}, {ACT_RETURN}");
                let rl = self.fresh_label("fin.override.ret");
                let next = self.fresh_label("fin.override.chkexc");
                self.emit_cond_br(&is_ret, &rl, &next, out);
                self.start_block(&rl, out);
                let val = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {val} = load {ret_ir}, ptr {slot}, align {}",
                    ir_align(&ty)
                );
                self.emit_drop_value(&ty, &val, out);
                let _ = writeln!(out, "  store i32 0, ptr {}, align 8", f.act_slot);
                let after = self.fresh_label("fin.override.afterret");
                self.emit_br(&after, out);
                self.start_block(&next, out);
                // Continue into the exception check below; wrap it with a join after drop.
                let chk_exc_lbl = self.fresh_label("fin.override.excchk");
                self.emit_br(&chk_exc_lbl, out);
                self.start_block(&after, out);
                self.emit_br(&chk_exc_lbl, out);
                self.start_block(&chk_exc_lbl, out);
            }
            // Exception pending drop (always possible: exception path sets act=4).
            let act2 = self.next_tmp();
            let _ = writeln!(out, "  {act2} = load i32, ptr {}, align 8", f.act_slot);
            let is_exc = self.next_tmp();
            let _ = writeln!(out, "  {is_exc} = icmp eq i32 {act2}, {ACT_EXCEPTION}");
            let xl = self.fresh_label("fin.override.exc");
            let after_exc = self.fresh_label("fin.override.excdone");
            self.emit_cond_br(&is_exc, &xl, &after_exc, out);
            self.start_block(&xl, out);
            let ep = self.next_tmp();
            let _ = writeln!(out, "  {ep} = load ptr, ptr {}, align 8", f.exc_slot);
            let _ = writeln!(out, "  call fastcc void @archx_exc_drop(ptr {ep})");
            let _ = writeln!(out, "  store ptr null, ptr {}, align 8", f.exc_slot);
            let _ = writeln!(out, "  store i32 0, ptr {}, align 8", f.act_slot);
            self.emit_br(&after_exc, out);
            self.start_block(&after_exc, out);
        }
    }

    /// Emit the function-unwind epilogue for an uncaught exception (pending is set). Non-root
    /// functions return a zero/default value so their caller's pending check takes over; the root
    /// `main` prints the traceback to stderr and exits 1.
    pub(super) fn emit_function_unwind_return(&mut self, out: &mut String) {
        if let Some(ctx) = self.gen_ctx.clone() {
            // AX-051: the pending exception is already set and the error edge already ran its
            // scope/region cleanup. Reaching the coroutine's final suspend returns control to
            // `@archx_gen_step`, whose caller's `emit_exc_check` propagates the pending exception.
            self.emit_br(&ctx.finish_label, out);
            self.terminated = true;
            return;
        }
        if self.is_main && self.requires_main {
            let e = self.next_tmp();
            let _ = writeln!(out, "  {e} = load ptr, ptr @__archx_exc_pending, align 8");
            let _ = writeln!(out, "  store ptr null, ptr @__archx_exc_pending, align 8");
            let _ = writeln!(out, "  store ptr null, ptr @__archx_exc_active, align 8");
            let isnull = self.next_tmp();
            let _ = writeln!(out, "  {isnull} = icmp eq ptr {e}, null");
            let done = self.fresh_label("exc.main.empty");
            let print = self.fresh_label("exc.main.print");
            self.emit_cond_br(&isnull, &done, &print, out);
            self.start_block(&print, out);
            let _ = writeln!(out, "  call fastcc void @archx_exc_print_uncaught(ptr {e})");
            let _ = writeln!(out, "  unreachable");
            self.terminated = true;
            self.start_block(&done, out);
            let _ = writeln!(out, "  ret i32 0");
            self.terminated = true;
            return;
        }
        match &self.current_ret {
            None => {
                let _ = writeln!(out, "  ret void");
            }
            Some(Type::Void) => {
                let _ = writeln!(out, "  ret void");
            }
            Some(ty) => {
                let ret_ir = ir_type(ty);
                let _ = writeln!(out, "  ret {ret_ir} zeroinitializer");
            }
        }
        self.terminated = true;
    }

    /// Propagate the currently pending exception to the innermost active exception target.
    /// Emits all cleanup on the error edge (partial temporaries, scopes, regions, overridden
    /// finally completions) and terminates the current block by branching to the target.
    pub(super) fn emit_exception_transfer(&mut self, out: &mut String) {
        let target = self.exc_targets.last().cloned().unwrap_or(ExcTarget {
            kind: ExcTargetKind::Function,
            scope_depth: 0,
            region_depth: 0,
            finally_depth: 0,
        });
        self.emit_temp_drops_snapshot(out);
        self.emit_drops_down_to(target.scope_depth, None, out);
        self.emit_region_exits_down_to(target.region_depth, out);
        if target.finally_depth < self.finally_stack.len() {
            self.emit_override_finally_frames(target.finally_depth, out);
        }
        match &target.kind {
            ExcTargetKind::Handler { label } => {
                let label = label.clone();
                self.emit_br(&label, out);
            }
            ExcTargetKind::Finally { frame_id } => {
                let frame = self
                    .finally_stack
                    .iter()
                    .find(|f| f.id == *frame_id)
                    .cloned();
                let Some(frame) = frame else {
                    self.emit_function_unwind_return(out);
                    return;
                };
                let e = self.next_tmp();
                let _ = writeln!(out, "  {e} = load ptr, ptr @__archx_exc_pending, align 8");
                let _ = writeln!(out, "  store ptr null, ptr @__archx_exc_pending, align 8");
                let _ = writeln!(out, "  store ptr {e}, ptr {}, align 8", frame.exc_slot);
                let old = self.next_tmp();
                let _ = writeln!(out, "  {old} = load ptr, ptr @__archx_exc_active, align 8");
                let _ = writeln!(
                    out,
                    "  store ptr {old}, ptr {}, align 8",
                    frame.saved_active_slot
                );
                let _ = writeln!(out, "  store ptr {e}, ptr @__archx_exc_active, align 8");
                let _ = writeln!(out, "  store i32 {ACT_EXCEPTION}, ptr {}, align 8", frame.act_slot);
                let entry = frame.finally_entry.clone();
                self.emit_br(&entry, out);
            }
            ExcTargetKind::Function => {
                // AX-094: the implicit frame promotion region is function-scoped; release it on
                // the exception unwind edge too (the explicit lexical region exits above only
                // rewind active blocks).
                self.emit_promo_region_release(out);
                self.emit_function_unwind_return(out);
            }
        }
    }

    /// Finish a `return` after the caller produced an owned return value. In compat code this
    /// routes through enclosing `finally` frames (if any) or performs the direct return; in
    /// native code it is the existing flush + cleanup + `ret` sequence.
    pub(super) fn emit_return_exit(
        &mut self,
        val: Option<(&str, &str, Option<Type>)>,
        out: &mut String,
    ) {
        self.flush_stmt_temps(out);
        if self.is_compat() {
            self.emit_compat_return_value(val, out);
            return;
        }
        if let Some(ctx) = self.gen_ctx.clone() {
            if let Some((ret_ir, v, drop_ty)) = &val {
                if *ret_ir == "%ArchxAny" {
                    self.store_gen_return_any(v, out);
                } else if let Some(drop_ty) = drop_ty {
                    let v = v.to_string();
                    let drop_ty = drop_ty.clone();
                    self.emit_drop_value(&drop_ty, &v, out);
                }
            }
            self.emit_func_exit_cleanup(None, out);
            self.emit_br(&ctx.finish_label, out);
            self.terminated = true;
            return;
        }
        self.emit_func_exit_cleanup(None, out);
        match val {
            None => {
                out.push_str("  ret void\n");
            }
            Some((ret_ir, v, _)) => {
                let _ = writeln!(out, "  ret {ret_ir} {v}");
            }
        }
        self.terminated = true;
    }

    /// True when a `return` in compat code currently has a non-finally-body frame it must run.
    pub(super) fn compat_return_has_finally(&self) -> bool {
        self.is_compat() && self.finally_stack.iter().any(|f| !f.in_finally_body)
    }

    /// Emit a compat return transferring an already-produced value through any enclosing
    /// `finally` frames (or performing the direct function return when none remain).
    /// `val` is `Some((ir_type, value, drop_type))` for non-void returns.
    pub(super) fn emit_compat_return_value(
        &mut self,
        val: Option<(&str, &str, Option<Type>)>,
        out: &mut String,
    ) {
        // Find the innermost non-finally-body frame: that finally must run before the return can
        // leave the protected region. Frames above it (currently executing finally bodies) are
        // overridden and their pending completions discarded.
        let target_idx = self
            .finally_stack
            .iter()
            .rposition(|f| !f.in_finally_body);
        if let Some(idx) = target_idx {
            let frame = self.finally_stack[idx].clone();
            // Frames above the target are in-finally-body frames being overridden.
            if idx + 1 < self.finally_stack.len() {
                self.emit_override_finally_frames(idx + 1, out);
            }
            self.emit_drops_down_to(frame.protected_scope_depth, None, out);
            self.emit_region_exits_down_to(frame.region_depth, out);
            if let (Some((ret_ir, v, _drop)), Some(slot)) = (val, frame.ret_slot.clone()) {
                let align = if ret_ir == "i32" { 4 } else { 8 };
                let _ = writeln!(out, "  store {ret_ir} {v}, ptr {slot}, align {align}");
            }
            let _ = writeln!(
                out,
                "  store i32 {ACT_RETURN}, ptr {}, align 8",
                frame.act_slot
            );
            let entry = frame.finally_normal_entry.clone();
            self.emit_br(&entry, out);
            return;
        }
        // No protected finally remains: discard any in-finally-body overrides and return.
        if !self.finally_stack.is_empty() {
            self.emit_override_finally_frames(0, out);
        }
        self.flush_stmt_temps(out);
        if let Some(ctx) = self.gen_ctx.clone() {
            // AX-051: a generator `return` stores its value in the promise's returned slot (read
            // by `yield from`) and suspends at the coroutine's final suspend.
            if let Some((ret_ir, v, drop_ty)) = &val {
                if *ret_ir == "%ArchxAny" {
                    self.store_gen_return_any(v, out);
                } else if let Some(drop_ty) = drop_ty {
                    let v = v.to_string();
                    let drop_ty = drop_ty.clone();
                    self.emit_drop_value(&drop_ty, &v, out);
                }
            }
            self.emit_func_exit_cleanup(None, out);
            self.emit_br(&ctx.finish_label, out);
            self.terminated = true;
            return;
        }
        self.emit_func_exit_cleanup(None, out);
        match val {
            None => {
                if self.is_main && self.requires_main {
                    let _ = writeln!(out, "  ret i32 0");
                } else {
                    let _ = writeln!(out, "  ret void");
                }
            }
            Some((ret_ir, v, _)) => {
                let _ = writeln!(out, "  ret {ret_ir} {v}");
            }
        }
        self.terminated = true;
    }

    /// Emit a compat `break`/`continue` through any enclosing `finally` frames inside the target
    /// loop, or directly to the loop target when none remain. Always terminates the current block.
    pub(super) fn emit_compat_loop_transfer(&mut self, is_break: bool, out: &mut String) {
        let loop_depth = self.loop_stack.len();
        // Innermost frame that is inside the target loop and whose protected body we're in.
        let target_idx = self
            .finally_stack
            .iter()
            .rposition(|f| f.loop_depth >= loop_depth && !f.in_finally_body);
        if let Some(idx) = target_idx {
            let frame = self.finally_stack[idx].clone();
            if idx + 1 < self.finally_stack.len() {
                self.emit_override_finally_frames(idx + 1, out);
            }
            self.emit_drops_down_to(frame.protected_scope_depth, None, out);
            self.emit_region_exits_down_to(frame.region_depth, out);
            let act = if is_break { ACT_BREAK } else { ACT_CONTINUE };
            let _ = writeln!(out, "  store i32 {act}, ptr {}, align 8", frame.act_slot);
            let entry = frame.finally_normal_entry.clone();
            self.emit_br(&entry, out);
            return;
        }
        // Override any in-finally-body frames that are inside this loop, then branch directly.
        if let Some(first) = self
            .finally_stack
            .iter()
            .position(|f| f.loop_depth >= loop_depth)
        {
            self.emit_override_finally_frames(first, out);
        }
        let Some(loop_info) = self.loop_stack.last().map(|l| {
            (
                l.break_label.clone(),
                l.continue_label.clone(),
                l.scope_depth,
                l.region_depth,
                l.break_flag.clone(),
            )
        }) else {
            return;
        };
        let (break_label, continue_label, sdepth, rdepth, flag) = loop_info;
        if is_break {
            if let Some(flag) = flag {
                let _ = writeln!(out, "  store i1 false, ptr {flag}, align 8");
            }
        }
        self.emit_drops_down_to(sdepth, None, out);
        self.emit_region_exits_down_to(rdepth, out);
        if is_break {
            self.break_count += 1;
            self.emit_br(&break_label, out);
        } else {
            self.emit_br(&continue_label, out);
        }
    }

    /// True when a break/continue in the current loop must consult finally frames (either to run a
    /// frame inside the loop or to override a pending finally completion).
    pub(super) fn compat_loop_needs_finally(&self) -> bool {
        if !self.is_compat() {
            return false;
        }
        let loop_depth = self.loop_stack.len();
        self.finally_stack
            .iter()
            .any(|f| f.loop_depth >= loop_depth)
    }

    /// Emit `%ArchxStr` = a fresh owned copy of the exception's message.
    pub(super) fn emit_exc_msg_str(&mut self, val: &str, out: &mut String) -> String {
        self.used_exception_rt = true;
        let r = self.next_tmp();
        let _ = writeln!(out, "  {r} = call fastcc %ArchxStr @archx_exc_to_str(ptr {val})");
        r
    }

    /// Built-in exception constructor call in compat code (`ValueError("boom")`, `KeyError()`).
    pub(super) fn gen_exc_construct(
        &mut self,
        kind: u16,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if args.len() > 1 {
            return Err(Diagnostic::new(
                format!(
                    "{}() takes at most 1 argument, found {}",
                    exc_model::kind_name(kind),
                    args.len()
                ),
                span,
            ));
        }
        self.used_exception_rt = true;
        let msg = if let Some(arg) = args.first() {
            let (ty, val) = self.eval_expr(arg, out)?;
            if kind == crate::exceptions::KEY_ERROR && ty == Type::Str {
                self.used_str_type = true;
                self.used_str_concat = true;
                let (_, q) = self.eval_str_lit("'");
                let t1 = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {t1} = call fastcc %ArchxStr @archx_str_concat(%ArchxStr {q}, %ArchxStr {val}, ptr null)"
                );
                self.stmt_temps.push(TempDrop {
                    val: t1.clone(),
                    ty: Type::Str,
                });
                let t2 = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {t2} = call fastcc %ArchxStr @archx_str_concat(%ArchxStr {t1}, %ArchxStr {q}, ptr null)"
                );
                self.stmt_temps.push(TempDrop {
                    val: t2.clone(),
                    ty: Type::Str,
                });
                t2
            } else if ty == Type::Str {
                val
            } else {
                self.emit_value_to_str(&ty, &val, arg.span, out)?
            }
        } else {
            self.emit_exc_literal_str("", out)
        };
        let e = self.emit_exc_new_val(kind, &msg, out);
        self.stmt_temps.push(TempDrop {
            val: e.clone(),
            ty: Type::Exception,
        });
        Ok((Type::Exception, e))
    }

    // ---------------- raise statement ----------------

    pub(super) fn gen_raise(
        &mut self,
        exc: &Option<Expr>,
        stmt_span: Span,
        out: &mut String,
    ) -> Result<()> {
        if !self.is_compat() {
            return Err(Diagnostic::new(
                "`raise` is a compat-dialect feature (see `archx explain E0801`)",
                stmt_span,
            ));
        }
        self.used_exception_rt = true;
        let line = stmt_span.line;
        match exc {
            None => {
                // Bare `raise`: re-raise pending (if any), else the active exception, else a
                // RuntimeError with CPython's message.
                let pp = self.next_tmp();
                let _ = writeln!(out, "  {pp} = load ptr, ptr @__archx_exc_pending, align 8");
                let has_pending = self.next_tmp();
                let _ = writeln!(out, "  {has_pending} = icmp ne ptr {pp}, null");
                let use_pending = self.fresh_label("raise.pending");
                let chk_active = self.fresh_label("raise.active");
                self.emit_cond_br(&has_pending, &use_pending, &chk_active, out);
                self.start_block(&use_pending, out);
                self.emit_exception_transfer(out);
                self.start_block(&chk_active, out);
                let act = self.next_tmp();
                let _ = writeln!(out, "  {act} = load ptr, ptr @__archx_exc_active, align 8");
                let has_active = self.next_tmp();
                let _ = writeln!(out, "  {has_active} = icmp ne ptr {act}, null");
                let use_active = self.fresh_label("raise.active.use");
                let none = self.fresh_label("raise.none");
                self.emit_cond_br(&has_active, &use_active, &none, out);
                self.start_block(&use_active, out);
                let cloned = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {cloned} = call fastcc ptr @archx_exc_clone(ptr {act})"
                );
                let _ = writeln!(
                    out,
                    "  store ptr {cloned}, ptr @__archx_exc_pending, align 8"
                );
                self.emit_exception_transfer(out);
                self.start_block(&none, out);
                let re = self.emit_exc_new_literal(
                    exc_model::RUNTIME_ERROR,
                    "No active exception to reraise",
                    out,
                );
                self.emit_exc_raise_ptr(&re, line, true, out);
                self.terminated = true;
                self.stmt_temps.clear();
                Ok(())
            }
            Some(expr) => {
                // `raise ValueError` (class name without call) constructs an empty exception.
                if let ExprKind::Var(name) = &expr.kind {
                    if let Some(kind) = exc_model::kind_from_name(name) {
                        if self.lookup_var(name).is_none() {
                            let e = self.emit_exc_new_literal(kind, "", out);
                            self.emit_exc_raise_ptr(&e, line, true, out);
                            self.stmt_temps.clear();
                            return Ok(());
                        }
                    }
                }
                let (ty, raw) = self.eval_expr(expr, out)?;
                if ty != Type::Exception {
                    // CPython evaluates the operand and raises TypeError at runtime when it is
                    // not a BaseException; mirror that instead of rejecting the program.
                    let e = self.emit_exc_new_literal(
                        exc_model::TYPE_ERROR,
                        "exceptions must derive from BaseException",
                        out,
                    );
                    self.emit_exc_raise_ptr(&e, line, true, out);
                    self.stmt_temps.clear();
                    return Ok(());
                }
                let owned = if self.claim_stmt_temp(&raw) {
                    raw
                } else {
                    self.emit_clone_value(&Type::Exception, &raw, out)
                };
                self.emit_exc_raise_ptr(&owned, line, true, out);
                self.stmt_temps.clear();
                Ok(())
            }
        }
    }

    // ---------------- try / except / else / finally ----------------

    fn make_finally_frame(&mut self, try_scope_depth: usize, base_region: usize) -> FinallyFrame {
        let id = self.next_finally_id;
        self.next_finally_id += 1;
        let act_slot = self.next_slot(&format!("fin.act.{id}"));
        let exc_slot = self.next_slot(&format!("fin.exc.{id}"));
        let saved_active_slot = self.next_slot(&format!("fin.active.{id}"));
        let _ = writeln!(self.allocas, "  {act_slot} = alloca i32, align 8");
        let _ = writeln!(self.allocas, "  {exc_slot} = alloca ptr, align 8");
        let _ = writeln!(self.allocas, "  {saved_active_slot} = alloca ptr, align 8");

        let (ret_slot, ret_ir, ret_drop_ty) = if self.is_main && self.requires_main {
            let slot = self.next_slot(&format!("fin.ret.{id}"));
            let _ = writeln!(self.allocas, "  {slot} = alloca i32, align 8");
            (Some(slot), Some("i32".to_string()), None)
        } else {
            match self.current_ret.clone() {
                Some(Type::Void) | None => (None, None, None),
                Some(ty) => {
                    let ir = ir_type(&ty);
                    let slot = self.next_slot(&format!("fin.ret.{id}"));
                    let align = ir_align(&ty);
                    let _ = writeln!(self.allocas, "  {slot} = alloca {ir}, align {align}");
                    let drop_ty = if self.type_needs_drop(&ty) {
                        Some(ty.clone())
                    } else {
                        None
                    };
                    (Some(slot), Some(ir), drop_ty)
                }
            }
        };

        FinallyFrame {
            id,
            act_slot,
            exc_slot,
            saved_active_slot,
            ret_slot,
            ret_ir,
            ret_drop_ty,
            protected_scope_depth: try_scope_depth,
            region_depth: base_region,
            finally_entry: self.fresh_label("finally.body"),
            finally_normal_entry: self.fresh_label("finally.normal.entry"),
            dispatch_label: self.fresh_label("finally.dispatch"),
            in_finally_body: false,
            loop_depth: self.loop_stack.len(),
        }
    }

    pub(super) fn gen_try(
        &mut self,
        body: &[Stmt],
        handlers: &[ExceptHandler],
        else_body: Option<&Vec<Stmt>>,
        finally_body: Option<&Vec<Stmt>>,
        stmt_span: Span,
        out: &mut String,
    ) -> Result<()> {
        if !self.is_compat() {
            return Err(Diagnostic::new(
                "`try`/`except`/`finally` is a compat-dialect feature (see `archx explain E0801`)",
                stmt_span,
            ));
        }
        self.used_exception_rt = true;
        let outer_target = self.exc_targets.last().cloned().unwrap_or(ExcTarget {
            kind: ExcTargetKind::Function,
            scope_depth: 0,
            region_depth: 0,
            finally_depth: 0,
        });
        self.push_scope(); // the statement-wide try scope (kept alive through handlers/finally)
        let try_scope_depth = self.scopes.len();
        let base_region = self.region_stack.len();

        let dispatch_label = if handlers.is_empty() {
            None
        } else {
            Some(self.fresh_label("try.dispatch"))
        };
        let else_label = if else_body.is_some() {
            Some(self.fresh_label("try.else"))
        } else {
            None
        };
        let merge_label = self.fresh_label("try.merge");

        let mut frame = if finally_body.is_some() {
            Some(self.make_finally_frame(try_scope_depth, base_region))
        } else {
            None
        };
        let finally_normal_label = if frame.is_some() {
            Some(self.fresh_label("finally.normal"))
        } else {
            None
        };

        if let Some(f) = &frame {
            self.finally_stack.push(f.clone());
        }
        let finally_depth_now = self.finally_stack.len();

        // ---------- protected body ----------
        let body_target = if let Some(dl) = &dispatch_label {
            ExcTarget {
                kind: ExcTargetKind::Handler { label: dl.clone() },
                scope_depth: try_scope_depth,
                region_depth: base_region,
                finally_depth: finally_depth_now,
            }
        } else if let Some(f) = &frame {
            ExcTarget {
                kind: ExcTargetKind::Finally { frame_id: f.id },
                scope_depth: try_scope_depth,
                region_depth: base_region,
                finally_depth: finally_depth_now,
            }
        } else {
            outer_target.clone()
        };

        self.exc_targets.push(body_target);
        self.gen_block(body, out)?;
        self.exc_targets.pop();
        let mut merge_reachable = false;
        if !self.terminated {
            merge_reachable = true;
            let normal_dest = if let Some(el) = &else_label {
                el.clone()
            } else if let Some(fl) = &finally_normal_label {
                fl.clone()
            } else {
                merge_label.clone()
            };
            self.emit_br(&normal_dest, out);
        }

        // ---------- except handlers ----------
        if let Some(dl) = dispatch_label.clone() {
            self.start_block(&dl, out);
            let mut unreachable_tail = false;
            for (hi, h) in handlers.iter().enumerate() {
                let body_lbl = self.fresh_label(&format!("except.body.{hi}"));
                let next_lbl = self.fresh_label(&format!("except.next.{hi}"));
                if h.types.is_empty() {
                    self.emit_br(&body_lbl, out);
                    unreachable_tail = true;
                } else {
                    let pp = self.next_tmp();
                    let _ = writeln!(out, "  {pp} = load ptr, ptr @__archx_exc_pending, align 8");
                    let kind = self.next_tmp();
                    let _ = writeln!(out, "  {kind} = load i64, ptr {pp}, align 8");
                    let mask = exc_model::target_mask(&h.types);
                    let am = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {am} = call fastcc i64 @archx_exc_ancestor_mask(i64 {kind})"
                    );
                    let hit = self.next_tmp();
                    let _ = writeln!(out, "  {hit} = and i64 {am}, {mask}");
                    let cond = self.next_tmp();
                    let _ = writeln!(out, "  {cond} = icmp ne i64 {hit}, 0");
                    self.emit_cond_br(&cond, &body_lbl, &next_lbl, out);
                }

                self.start_block(&body_lbl, out);
                // Catch: move the pending reference into a handler-owned slot, clear pending,
                // publish the exception as the active one for bare `raise`, and enter a scope
                // whose cleanup drops `e`/the caught ref and restores the previous active value.
                let caught_slot = self.next_slot("exc.caught");
                let saved_active_slot = self.next_slot("exc.active.save");
                let _ = writeln!(self.allocas, "  {caught_slot} = alloca ptr, align 8");
                let _ = writeln!(self.allocas, "  {saved_active_slot} = alloca ptr, align 8");
                let caught = self.next_tmp();
                let _ = writeln!(out, "  {caught} = load ptr, ptr @__archx_exc_pending, align 8");
                let _ = writeln!(out, "  store ptr null, ptr @__archx_exc_pending, align 8");
                let _ = writeln!(out, "  store ptr {caught}, ptr {caught_slot}, align 8");
                let old_act = self.next_tmp();
                let _ = writeln!(out, "  {old_act} = load ptr, ptr @__archx_exc_active, align 8");
                let _ = writeln!(
                    out,
                    "  store ptr {old_act}, ptr {saved_active_slot}, align 8"
                );
                let _ = writeln!(out, "  store ptr {caught}, ptr @__archx_exc_active, align 8");

                self.push_scope();
                {
                    let sc = self.scopes.last_mut().unwrap();
                    sc.active_restore = Some(saved_active_slot.clone());
                    sc.owned_buffers.push(DropTarget::ExcSlot { ptr: caught_slot.clone() });
                }
                let mut handler_mat_ty = None;
                if let Some(ename) = &h.name {
                    if self.lookup_var(ename).is_some() {
                        return Err(Diagnostic::new(
                            format!("variable `{ename}` is already defined in this scope"),
                            h.span,
                        ));
                    }
                    let eraw = self.next_tmp();
                    let _ = writeln!(out, "  {eraw} = load ptr, ptr {caught_slot}, align 8");
                    let eclone = self.next_tmp();
                    let _ = writeln!(
                        out,
                        "  {eclone} = call fastcc ptr @archx_exc_clone(ptr {eraw})"
                    );
                    let eslot = self.next_slot(&format!("var.{ename}"));
                    let _ = writeln!(self.allocas, "  {eslot} = alloca ptr, align 8");
                    let _ = writeln!(out, "  store ptr {eclone}, ptr {eslot}, align 8");
                    self.scopes.last_mut().unwrap().owned_buffers.push(
                        DropTarget::TypedSlot {
                            ptr: eslot.clone(),
                            ty: Type::Exception,
                        },
                    );
                    self.scopes.last_mut().unwrap().vars.insert(
                        ename.clone(),
                        VarEntry {
                            ty: Type::Exception,
                            storage: VarStorage::Slot(eslot),
                            is_param: false,
                            region_depth: self.region_stack.len(),
                        },
                    );
                    handler_mat_ty = Some(ename.clone());
                }
                let _ = handler_mat_ty;

                let handler_target = if let Some(f) = &frame {
                    ExcTarget {
                        kind: ExcTargetKind::Finally { frame_id: f.id },
                        scope_depth: try_scope_depth,
                        region_depth: base_region,
                        finally_depth: finally_depth_now,
                    }
                } else {
                    outer_target.clone()
                };
                self.exc_targets.push(handler_target);
                self.gen_block(&h.body, out)?;
                self.exc_targets.pop();
                self.pop_scope_with_drops(out);
                if !self.terminated {
                    merge_reachable = true;
                    let dest = if let Some(fl) = &finally_normal_label {
                        fl.clone()
                    } else {
                        merge_label.clone()
                    };
                    self.emit_br(&dest, out);
                }

                if !unreachable_tail {
                    self.start_block(&next_lbl, out);
                }
            }
            if !unreachable_tail {
                // No handler matched: pending is still set. Route it to this try's finally or the
                // enclosing target (also dropping the try scope when leaving for good).
                let no_match_target = if let Some(f) = &frame {
                    ExcTarget {
                        kind: ExcTargetKind::Finally { frame_id: f.id },
                        scope_depth: try_scope_depth,
                        region_depth: base_region,
                        finally_depth: finally_depth_now,
                    }
                } else {
                    outer_target.clone()
                };
                self.exc_targets.push(no_match_target);
                self.emit_exception_transfer(out);
                self.exc_targets.pop();
            }
        }

        // ---------- else ----------
        if let Some(el) = else_label.clone() {
            self.start_block(&el, out);
            let else_target = if let Some(f) = &frame {
                ExcTarget {
                    kind: ExcTargetKind::Finally { frame_id: f.id },
                    scope_depth: try_scope_depth,
                    region_depth: base_region,
                    finally_depth: finally_depth_now,
                }
            } else {
                outer_target.clone()
            };
            self.exc_targets.push(else_target);
            if let Some(eb) = else_body {
                self.gen_block(eb, out)?;
            }
            self.exc_targets.pop();
            if !self.terminated {
                merge_reachable = true;
                let dest = if let Some(fl) = &finally_normal_label {
                    fl.clone()
                } else {
                    merge_label.clone()
                };
                self.emit_br(&dest, out);
            }
        }

        // ---------- finally body + dispatch ----------
        if let (Some(frame), Some(normal_lbl), Some(fb)) =
            (frame.take(), finally_normal_label.clone(), finally_body)
        {
            // Normal-completion entry: record action Normal, then save the current active pointer
            // and run the finally body.
            self.start_block(&normal_lbl, out);
            let _ = writeln!(out, "  store i32 {ACT_NORMAL}, ptr {}, align 8", frame.act_slot);
            self.emit_br(&frame.finally_normal_entry, out);

            // Shared normal/return/break/continue pre-entry: save active (so the finally scope
            // restores it on exit) then enter the body.
            self.start_block(&frame.finally_normal_entry, out);
            let av = self.next_tmp();
            let _ = writeln!(out, "  {av} = load ptr, ptr @__archx_exc_active, align 8");
            let _ = writeln!(
                out,
                "  store ptr {av}, ptr {}, align 8",
                frame.saved_active_slot
            );
            self.emit_br(&frame.finally_entry, out);

            // Body. Mark the frame so transfers inside the finally body override it instead of
            // re-entering it; push a scope whose cleanup restores the previous active pointer.
            if let Some(fref) = self.finally_stack.iter_mut().find(|f| f.id == frame.id) {
                fref.in_finally_body = true;
            }
            self.start_block(&frame.finally_entry, out);
            self.push_scope();
            self.scopes.last_mut().unwrap().active_restore =
                Some(frame.saved_active_slot.clone());
            self.gen_block(fb, out)?;
            self.pop_scope_with_drops(out);
            if !self.terminated {
                self.emit_br(&frame.dispatch_label, out);
            }
            // The frame is consumed now; transfers emitted from the dispatch code target the
            // enclosing frames/targets, not this one.
            if let Some(pos) = self.finally_stack.iter().rposition(|f| f.id == frame.id) {
                self.finally_stack.remove(pos);
            }

            self.start_block(&frame.dispatch_label, out);
            let act = self.next_tmp();
            let _ = writeln!(out, "  {act} = load i32, ptr {}, align 8", frame.act_slot);
            let l_normal = self.fresh_label("fin.act.normal");
            let l_ret = self.fresh_label("fin.act.ret");
            let l_break = self.fresh_label("fin.act.break");
            let l_cont = self.fresh_label("fin.act.cont");
            let l_exc = self.fresh_label("fin.act.exc");
            let l_chk1 = self.fresh_label("fin.chk.ret");
            let l_chk2 = self.fresh_label("fin.chk.break");
            let l_chk3 = self.fresh_label("fin.chk.cont");
            let l_chk4 = self.fresh_label("fin.chk.exc");
            let emit_eq = |cg: &mut Self,
                           cur_act: &str,
                           value: i32,
                           hit: &str,
                           miss: &str,
                           out: &mut String| {
                let c = cg.next_tmp();
                let _ = writeln!(out, "  {c} = icmp eq i32 {cur_act}, {value}");
                cg.emit_cond_br(&c, hit, miss, out);
            };
            emit_eq(self, &act, ACT_NORMAL, &l_normal, &l_chk1, out);
            self.start_block(&l_chk1, out);
            emit_eq(self, &act, ACT_RETURN, &l_ret, &l_chk2, out);
            self.start_block(&l_chk2, out);
            emit_eq(self, &act, ACT_BREAK, &l_break, &l_chk3, out);
            self.start_block(&l_chk3, out);
            emit_eq(self, &act, ACT_CONTINUE, &l_cont, &l_chk4, out);
            self.start_block(&l_chk4, out);
            emit_eq(self, &act, ACT_EXCEPTION, &l_exc, &l_normal, out);

            // Normal: fall through to merge where the try scope is dropped.
            self.start_block(&l_normal, out);
            self.emit_br(&merge_label, out);

            // Return: move the saved value out of this frame's slot (ownership transfers), then
            // resume through any outer finally or perform the real function return.
            self.start_block(&l_ret, out);
            {
                let _ = writeln!(out, "  store i32 0, ptr {}, align 8", frame.act_slot);
                let loaded = if let (Some(ret_ir), Some(slot)) =
                    (frame.ret_ir.clone(), frame.ret_slot.clone())
                {
                    let v = self.next_tmp();
                    let align = if ret_ir == "i32" { 4 } else { 8 };
                    let _ = writeln!(out, "  {v} = load {ret_ir}, ptr {slot}, align {align}");
                    Some((ret_ir, v))
                } else {
                    None
                };
                match loaded {
                    Some((ret_ir, v)) => {
                        let drop_ty = frame.ret_drop_ty.clone();
                        self.emit_return_after_finally_dispatch(
                            Some((&ret_ir, &v, drop_ty)),
                            out,
                        );
                    }
                    None => {
                        self.emit_return_after_finally_dispatch(None, out);
                    }
                }
            }

            // Break / continue: resume through outer finally frames inside the same loop or jump.
            self.start_block(&l_break, out);
            let _ = writeln!(out, "  store i32 0, ptr {}, align 8", frame.act_slot);
            if self.loop_stack.is_empty() {
                let _ = writeln!(out, "  unreachable");
                self.terminated = true;
            } else {
                self.emit_compat_loop_transfer(true, out);
            }

            self.start_block(&l_cont, out);
            let _ = writeln!(out, "  store i32 0, ptr {}, align 8", frame.act_slot);
            if self.loop_stack.is_empty() {
                let _ = writeln!(out, "  unreachable");
                self.terminated = true;
            } else {
                self.emit_compat_loop_transfer(false, out);
            }

            // Exception: restore the pending pointer and propagate to the enclosing target.
            self.start_block(&l_exc, out);
            {
                let e = self.next_tmp();
                let _ = writeln!(out, "  {e} = load ptr, ptr {}, align 8", frame.exc_slot);
                let _ = writeln!(out, "  store ptr null, ptr {}, align 8", frame.exc_slot);
                let _ = writeln!(out, "  store ptr {e}, ptr @__archx_exc_pending, align 8");
                let _ = writeln!(out, "  store i32 0, ptr {}, align 8", frame.act_slot);
                self.emit_exception_transfer(out);
            }
        }

        // ---------- merge ----------
        if merge_reachable {
            self.start_block(&merge_label, out);
            self.pop_scope_with_drops(out);
            Ok(())
        } else {
            let _ = writeln!(out, "{merge_label}:");
            let _ = writeln!(out, "  unreachable");
            self.terminated = true;
            // Pop the try scope from codegen state without emitting drops on this dead edge.
            let _ = self.scopes.pop();
            Ok(())
        }
    }

    /// Continue a `return` after a finally frame dispatched its Return action: either hand the
    /// value to the next enclosing finally frame or perform the function return with full cleanup.
    fn emit_return_after_finally_dispatch(
        &mut self,
        val: Option<(&str, &str, Option<Type>)>,
        out: &mut String,
    ) {
        let target_idx = self
            .finally_stack
            .iter()
            .rposition(|f| !f.in_finally_body);
        if let Some(idx) = target_idx {
            let frame = self.finally_stack[idx].clone();
            if idx + 1 < self.finally_stack.len() {
                self.emit_override_finally_frames(idx + 1, out);
            }
            self.emit_drops_down_to(frame.protected_scope_depth, None, out);
            self.emit_region_exits_down_to(frame.region_depth, out);
            if let (Some((ret_ir, v, _)), Some(slot)) = (val, frame.ret_slot.clone()) {
                let align = if ret_ir == "i32" { 4 } else { 8 };
                let _ = writeln!(out, "  store {ret_ir} {v}, ptr {slot}, align {align}");
            }
            let _ = writeln!(
                out,
                "  store i32 {ACT_RETURN}, ptr {}, align 8",
                frame.act_slot
            );
            let entry = frame.finally_normal_entry.clone();
            self.emit_br(&entry, out);
            return;
        }
        if !self.finally_stack.is_empty() {
            self.emit_override_finally_frames(0, out);
        }
        self.flush_stmt_temps(out);
        if let Some(ctx) = self.gen_ctx.clone() {
            if let Some((ret_ir, v, drop_ty)) = &val {
                if *ret_ir == "%ArchxAny" {
                    self.store_gen_return_any(v, out);
                } else if let Some(drop_ty) = drop_ty {
                    let v = v.to_string();
                    let drop_ty = drop_ty.clone();
                    self.emit_drop_value(&drop_ty, &v, out);
                }
            }
            self.emit_func_exit_cleanup(None, out);
            self.emit_br(&ctx.finish_label, out);
            self.terminated = true;
            return;
        }
        self.emit_func_exit_cleanup(None, out);
        match val {
            None => {
                if self.is_main && self.requires_main {
                    let _ = writeln!(out, "  ret i32 0");
                } else {
                    let _ = writeln!(out, "  ret void");
                }
            }
            Some((ret_ir, v, _)) => {
                let _ = writeln!(out, "  ret {ret_ir} {v}");
            }
        }
        self.terminated = true;
    }
}
