//! AX-051: generator lowering on LLVM coroutine intrinsics.
//!
//! A generator function is compiled with the same body lowering as any other function, wrapped
//! in a minimal coroutine prologue/epilogue (`llvm.coro.id`/`alloc`/`begin`/`suspend`/`end`).
//! Every `yield` is an `llvm.coro.suspend` point; LLVM's CoroSplit pass moves every live local
//! and SSA temporary into the coroutine frame automatically, so loops, branches, `try`, nested
//! calls and expression temporaries stay correct across suspension with zero manual state-machine
//! bookkeeping.
//!
//! The coroutine promise is a fixed `{ %ArchxAny yielded, %ArchxAny sent }` record at the front
//! of the frame. A generator value is a reference-counted heap wrapper stored as a dynamic
//! `%ArchxAny` with tag 13 (`word1 = ptr | 1`, heap marker). All dynamic surfaces (`for`, `list`,
//! `sum`, `next`, `send`, cloning and dropping) share one coherent ownership model:
//! * `@archx_gen_step(gen, sent, out)` clones `sent` into the promise, resumes the frame, and
//!   either moves the yielded `%ArchxAny` into `out` (returning true) or returns false when done;
//! * promise fields are cleared when consumed and dropped on normal completion / destruction;
//! * the wrapper is freed (destroying the frame through `llvm.coro.destroy`) when its refcount
//!   reaches zero.

use std::fmt::Write as _;

use crate::ast::*;
use crate::diag::{Diagnostic, Result, Span};

use super::*;

impl Codegen {
    /// Mark the module as using the generator runtime and initialise function-local coroutine
    /// state. Called once at the start of `gen_func` for a generator.
    pub(super) fn begin_generator_function(&mut self) -> GenCtx {
        self.used_generator = true;
        self.mark_runtime_type(&Type::Any);
        self.used_any_type = true;
        self.used_any_rt = true;
        self.used_malloc = true;
        self.used_free = true;
        self.used_oom_fail = true;
        let promise = self.next_slot("gen.promise");
        let _ = writeln!(
            self.allocas,
            "  {promise} = alloca {{ %ArchxAny, %ArchxAny, %ArchxAny }}, align 16"
        );
        let id = self.next_tmp();
        let hdl = self.next_tmp();
        let ramp_label = self.fresh_label("gen.ramp.ret");
        let finish_label = self.fresh_label("gen.finish");
        let free_label = self.fresh_label("gen.free");
        let ctx = GenCtx {
            promise,
            hdl,
            id,
            ramp_label,
            finish_label,
            free_label,
        };
        self.gen_ctx = Some(ctx.clone());
        ctx
    }

    /// Allocates a zero-initialised owned spill slot in the current scope (used for `yield from`
    /// and dynamic iterator/list/sum builders).
    fn alloc_gen_owned_slot(&mut self, hint: &str, ty: &Type, out: &mut String) -> String {
        let ptr = self.next_slot(hint);
        let _ = writeln!(
            self.allocas,
            "  {ptr} = alloca {}, align {}",
            ir_type(ty),
            ir_align(ty)
        );
        let _ = writeln!(
            out,
            "  store {} zeroinitializer, ptr {ptr}, align {}",
            ir_type(ty),
            ir_align(ty)
        );
        if self.type_needs_drop(ty) {
            self.scopes
                .last_mut()
                .expect("generator scope")
                .owned_buffers
                .push(DropTarget::TypedSlot {
                    ptr: ptr.clone(),
                    ty: ty.clone(),
                });
        }
        ptr
    }

    /// Drops one `%ArchxAny` field of the coroutine promise and zeroes it. Safe to call on
    /// already-empty fields (dropping a zero `%ArchxAny` is a no-op).
    fn emit_gen_promise_field_drop(&mut self, field: i64, out: &mut String) {
        let Some(ctx) = self.gen_ctx.clone() else {
            return;
        };
        let p = self.next_tmp();
        let _ = writeln!(
            out,
            "  {p} = getelementptr inbounds {{ %ArchxAny, %ArchxAny, %ArchxAny }}, ptr {}, i32 0, i32 {field}",
            ctx.promise
        );
        let v = self.next_tmp();
        let _ = writeln!(out, "  {v} = load %ArchxAny, ptr {p}, align 8");
        let _ = writeln!(out, "  store %ArchxAny zeroinitializer, ptr {p}, align 8");
        self.emit_drop_value(&Type::Any, &v, out);
    }

    /// Drops only the yielded/sent promise fields (used before the final suspend so a pending
    /// return value stays readable by `yield from` until the frame is destroyed).
    fn emit_gen_promise_drop_ys(&mut self, out: &mut String) {
        self.emit_gen_promise_field_drop(0, out);
        self.emit_gen_promise_field_drop(1, out);
    }

    /// Drops all three promise fields (`yielded`, `sent`, `returned`).
    fn emit_gen_promise_drop(&mut self, out: &mut String) {
        self.emit_gen_promise_field_drop(0, out);
        self.emit_gen_promise_field_drop(1, out);
        self.emit_gen_promise_field_drop(2, out);
    }

    /// Stores an owned `%ArchxAny` return value into the coroutine promise field 2.
    pub(super) fn store_gen_return_any(&mut self, val: &str, out: &mut String) {
        let Some(ctx) = self.gen_ctx.clone() else {
            return;
        };
        let p = self.next_tmp();
        let _ = writeln!(
            out,
            "  {p} = getelementptr inbounds {{ %ArchxAny, %ArchxAny, %ArchxAny }}, ptr {}, i32 0, i32 2",
            ctx.promise
        );
        let v = if val == "zeroinitializer" {
            "zeroinitializer".to_string()
        } else {
            val.to_string()
        };
        let _ = writeln!(out, "  store %ArchxAny {v}, ptr {p}, align 8");
    }

    /// Cleanup for the coroutine frame-destroy path: drop live statement temporaries, promise
    /// fields, every active scope's owned variables and active regions.
    pub(super) fn emit_gen_destroy_cleanup(&mut self, out: &mut String) {
        let temps = self.stmt_temps.clone();
        for td in temps.into_iter().rev() {
            self.emit_drop_value(&td.ty, &td.val, out);
        }
        self.emit_gen_promise_drop(out);
        self.emit_drops_down_to(0, None, out);
        self.emit_region_exits_down_to(0, out);
    }

    /// Emits a suspend point that yields `yielded` (an owned `%ArchxAny`, transferred into the
    /// promise). The returned-to caller block continues after resume; the destroy arm cleans up
    /// and branches to the generator frame-free block.
    fn emit_gen_suspend(&mut self, yielded: &str, out: &mut String) -> Result<()> {
        let ctx = self.gen_ctx.clone().ok_or_else(|| {
            Diagnostic::new(
                "`yield` is only allowed inside a function body",
                Span::new(1, 1),
            )
        })?;
        let p0 = self.next_tmp();
        let _ = writeln!(
            out,
            "  {p0} = getelementptr inbounds {{ %ArchxAny, %ArchxAny, %ArchxAny }}, ptr {}, i32 0, i32 0",
            ctx.promise
        );
        let _ = writeln!(out, "  store %ArchxAny {yielded}, ptr {p0}, align 8");
        let save = self.next_tmp();
        let _ = writeln!(out, "  {save} = call token @llvm.coro.save(ptr null)");
        let s = self.next_tmp();
        let _ = writeln!(out, "  {s} = call i8 @llvm.coro.suspend(token {save}, i1 false)");
        let resume = self.fresh_label("gen.resume");
        let destroy = self.fresh_label("gen.destroy");
        let _ = writeln!(
            out,
            "  switch i8 {s}, label %{} [ i8 0, label %{resume} i8 1, label %{destroy} ]",
            ctx.ramp_label
        );
        self.terminated = true;
        self.start_block(&destroy, out);
        self.emit_gen_destroy_cleanup(out);
        self.emit_br(&ctx.free_label, out);
        self.start_block(&resume, out);
        Ok(())
    }

    /// Loads (and clears) the value sent by the caller after a resume from the promise field 1.
    fn emit_gen_take_sent(&mut self, out: &mut String) -> Result<String> {
        let ctx = self.gen_ctx.clone().ok_or_else(|| {
            Diagnostic::new(
                "`yield` is only allowed inside a function body",
                Span::new(1, 1),
            )
        })?;
        let p1 = self.next_tmp();
        let _ = writeln!(
            out,
            "  {p1} = getelementptr inbounds {{ %ArchxAny, %ArchxAny, %ArchxAny }}, ptr {}, i32 0, i32 1",
            ctx.promise
        );
        let sent = self.next_tmp();
        let _ = writeln!(out, "  {sent} = load %ArchxAny, ptr {p1}, align 8");
        let _ = writeln!(out, "  store %ArchxAny zeroinitializer, ptr {p1}, align 8");
        Ok(sent)
    }

    /// Lowers `yield expr` (or bare `yield`). The yield expression's value is the next value
    /// sent into the generator (None for `next`/`for`), owned as an `%ArchxAny` temp.
    pub(super) fn gen_yield_expr(
        &mut self,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if self.gen_ctx.is_none() {
            return Err(Diagnostic::new(
                "`yield` is only allowed inside a function body",
                span,
            ));
        }
        if args.len() > 1 {
            return Err(Diagnostic::new(
                "`yield` accepts at most one expression",
                span,
            ));
        }
        let yielded = if args.is_empty() {
            "zeroinitializer".to_string()
        } else {
            self.eval_owned_for_slot(&Type::Any, &args[0], out)?
        };
        self.emit_gen_suspend(&yielded, out)?;
        let sent = self.emit_gen_take_sent(out)?;
        self.stmt_temps.push(TempDrop {
            val: sent.clone(),
            ty: Type::Any,
        });
        Ok((Type::Any, sent))
    }

    /// Lowers `yield from iterable`: delegates to a sub-generator (forwarding sent values) or to
    /// any other dynamic iterable (list/tuple/dict/set/str), yielding each element outward.
    pub(super) fn gen_yield_from_expr(
        &mut self,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if self.gen_ctx.is_none() {
            return Err(Diagnostic::new(
                "`yield from` is only allowed inside a function body",
                span,
            ));
        }
        if args.len() != 1 {
            return Err(Diagnostic::new(
                "`yield from` expects exactly one iterable expression",
                span,
            ));
        }
        self.mark_runtime_type(&Type::Any);
        self.used_any_rt = true;
        self.push_scope();
        let sub_slot = self.alloc_gen_owned_slot("gen.from.sub", &Type::Any, out);
        let sub_owned = self.eval_owned_for_slot(&Type::Any, &args[0], out)?;
        let _ = writeln!(out, "  store %ArchxAny {sub_owned}, ptr {sub_slot}, align 8");
        let sent_slot = self.alloc_gen_owned_slot("gen.from.sent", &Type::Any, out);
        let step_out = self.next_slot("gen.from.step");
        let _ = writeln!(self.allocas, "  {step_out} = alloca %ArchxAny, align 8");

        let gen_lbl = self.fresh_label("gen.from.gen");
        let iter_lbl = self.fresh_label("gen.from.iter");
        let after_lbl = self.fresh_label("gen.from.after");
        let result_slot = self.next_slot("gen.from.result");
        let _ = writeln!(self.allocas, "  {result_slot} = alloca %ArchxAny, align 8");
        let _ = writeln!(
            out,
            "  store %ArchxAny zeroinitializer, ptr {result_slot}, align 8"
        );
        let sub0 = self.next_tmp();
        let _ = writeln!(out, "  {sub0} = load %ArchxAny, ptr {sub_slot}, align 8");
        let tag0 = self.next_tmp();
        let _ = writeln!(out, "  {tag0} = extractvalue %ArchxAny {sub0}, 0");
        let is_gen = self.next_tmp();
        let _ = writeln!(out, "  {is_gen} = icmp eq i64 {tag0}, 13");
        self.emit_cond_br(&is_gen, &gen_lbl, &iter_lbl, out);

        // ---- sub-generator delegation ----
        self.start_block(&gen_lbl, out);
        let loop_lbl = self.fresh_label("gen.from.loop");
        let yield_lbl = self.fresh_label("gen.from.yield");
        let done_lbl = self.fresh_label("gen.from.done");
        self.emit_br(&loop_lbl, out);
        self.start_block(&loop_lbl, out);
        let subv = self.next_tmp();
        let _ = writeln!(out, "  {subv} = load %ArchxAny, ptr {sub_slot}, align 8");
        let sentv = self.next_tmp();
        let _ = writeln!(out, "  {sentv} = load %ArchxAny, ptr {sent_slot}, align 8");
        let ok = self.next_tmp();
        let _ = writeln!(
            out,
            "  {ok} = call fastcc i1 @archx_gen_step(%ArchxAny {subv}, %ArchxAny {sentv}, ptr {step_out})"
        );
        self.emit_exc_check(span.line, out);
        let old_sent = self.next_tmp();
        let _ = writeln!(out, "  {old_sent} = load %ArchxAny, ptr {sent_slot}, align 8");
        let _ = writeln!(
            out,
            "  store %ArchxAny zeroinitializer, ptr {sent_slot}, align 8"
        );
        self.emit_drop_value(&Type::Any, &old_sent, out);
        self.emit_cond_br(&ok, &yield_lbl, &done_lbl, out);

        self.start_block(&yield_lbl, out);
        let yv = self.next_tmp();
        let _ = writeln!(out, "  {yv} = load %ArchxAny, ptr {step_out}, align 8");
        let _ = writeln!(
            out,
            "  store %ArchxAny zeroinitializer, ptr {step_out}, align 8"
        );
        self.emit_gen_suspend(&yv, out)?;
        let next_sent = self.emit_gen_take_sent(out)?;
        let _ = writeln!(out, "  store %ArchxAny {next_sent}, ptr {sent_slot}, align 8");
        self.emit_br(&loop_lbl, out);

        self.start_block(&done_lbl, out);
        let subdone = self.next_tmp();
        let _ = writeln!(out, "  {subdone} = load %ArchxAny, ptr {sub_slot}, align 8");
        let retv = self.next_tmp();
        let _ = writeln!(
            out,
            "  {retv} = call fastcc %ArchxAny @archx_gen_take_returned(%ArchxAny {subdone})"
        );
        let _ = writeln!(out, "  store %ArchxAny {retv}, ptr {result_slot}, align 8");
        self.emit_br(&after_lbl, out);

        // ---- plain iterable delegation (list/tuple/dict/set/str) ----
        self.start_block(&iter_lbl, out);
        let subi = self.next_tmp();
        let _ = writeln!(out, "  {subi} = load %ArchxAny, ptr {sub_slot}, align 8");
        let len = self.next_tmp();
        let _ = writeln!(
            out,
            "  {len} = call fastcc i64 @archx_any_len(%ArchxAny {subi})"
        );
        self.emit_exc_check(span.line, out);
        let idx_slot = self.next_slot("gen.from.idx");
        let _ = writeln!(self.allocas, "  {idx_slot} = alloca i64, align 8");
        let _ = writeln!(out, "  store i64 0, ptr {idx_slot}, align 8");
        let cond_lbl = self.fresh_label("gen.from.icond");
        let body_lbl = self.fresh_label("gen.from.ibody");
        let step_lbl = self.fresh_label("gen.from.istep");
        let iend_lbl = self.fresh_label("gen.from.iend");
        self.emit_br(&cond_lbl, out);
        self.start_block(&cond_lbl, out);
        let i = self.next_tmp();
        let _ = writeln!(out, "  {i} = load i64, ptr {idx_slot}, align 8");
        let more = self.next_tmp();
        let _ = writeln!(out, "  {more} = icmp slt i64 {i}, {len}");
        self.emit_cond_br(&more, &body_lbl, &iend_lbl, out);

        self.start_block(&body_lbl, out);
        let subb = self.next_tmp();
        let _ = writeln!(out, "  {subb} = load %ArchxAny, ptr {sub_slot}, align 8");
        let elem = self.next_tmp();
        let _ = writeln!(
            out,
            "  {elem} = call fastcc %ArchxAny @archx_any_iter_get(%ArchxAny {subb}, i64 {i})"
        );
        self.emit_exc_check(span.line, out);
        self.emit_gen_suspend(&elem, out)?;
        let discarded = self.emit_gen_take_sent(out)?;
        self.emit_drop_value(&Type::Any, &discarded, out);
        self.emit_br(&step_lbl, out);

        self.start_block(&step_lbl, out);
        let i2 = self.next_tmp();
        let _ = writeln!(out, "  {i2} = load i64, ptr {idx_slot}, align 8");
        let inext = self.next_tmp();
        let _ = writeln!(out, "  {inext} = add i64 {i2}, 1");
        let _ = writeln!(out, "  store i64 {inext}, ptr {idx_slot}, align 8");
        self.emit_br(&cond_lbl, out);
        self.start_block(&iend_lbl, out);
        self.emit_br(&after_lbl, out);

        self.start_block(&after_lbl, out);
        let res = self.next_tmp();
        let _ = writeln!(out, "  {res} = load %ArchxAny, ptr {result_slot}, align 8");
        let _ = writeln!(
            out,
            "  store %ArchxAny zeroinitializer, ptr {result_slot}, align 8"
        );
        self.pop_scope_with_drops(out);
        self.stmt_temps.push(TempDrop {
            val: res.clone(),
            ty: Type::Any,
        });
        Ok((Type::Any, res))
    }

    /// Calls `@archx_gen_step` on a borrowed `%ArchxAny` generator and returns `(ok_i1, out_slot)`
    /// where `out_slot` holds the owned yielded `%ArchxAny` on the success path. Runs the usual
    /// compat pending-exception check after the resume.
    fn emit_gen_step_call(
        &mut self,
        gen_any: &str,
        sent: &str,
        span: Span,
        out: &mut String,
    ) -> Result<(String, String)> {
        self.note_generator_runtime();
        let slot = self.next_slot("gen.step.out");
        let _ = writeln!(self.allocas, "  {slot} = alloca %ArchxAny, align 8");
        let ok = self.next_tmp();
        let _ = writeln!(
            out,
            "  {ok} = call fastcc i1 @archx_gen_step(%ArchxAny {gen_any}, %ArchxAny {sent}, ptr {slot})"
        );
        self.emit_exc_check(span.line, out);
        Ok((ok, slot))
    }

    /// Raises StopIteration in compat code; in native code traps deterministically through the
    /// standard dynamic failure helper (native has no exceptions).
    fn emit_gen_stop_iteration(&mut self, out: &mut String) {
        if self.is_compat() {
            self.emit_raise_builtin(crate::exceptions::STOP_ITERATION, "", out);
            if !self.terminated {
                let _ = writeln!(out, "  unreachable");
                self.terminated = true;
            }
        } else {
            self.note_generator_runtime();
            let msg = "StopIteration";
            let sym = self.strings.intern(msg);
            let _ = writeln!(
                out,
                "  call fastcc void @archx_any_fail_static(i64 {}, ptr {sym}, i64 {})",
                super::runtime_any_err::KIND_VALUE,
                msg.len()
            );
            let _ = writeln!(out, "  unreachable");
            self.terminated = true;
        }
    }

    pub(super) fn gen_builtin_next(
        &mut self,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if args.is_empty() || args.len() > 2 {
            return Err(Diagnostic::new(
                "`next()` expects 1 or 2 arguments (`next(gen[, default])`)",
                span,
            ));
        }
        let gen = self.eval_expr_as_any(&args[0], out)?;
        self.emit_gen_next_value(&gen, args.get(1), span, out)
    }

    pub(super) fn emit_gen_next_value(
        &mut self,
        gen: &str,
        default: Option<&Expr>,
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        let (ok, slot) = self.emit_gen_step_call(gen, "zeroinitializer", span, out)?;
        let res_slot = self.next_slot("next.res");
        let _ = writeln!(self.allocas, "  {res_slot} = alloca %ArchxAny, align 8");
        let ok_lbl = self.fresh_label("next.ok");
        let done_lbl = self.fresh_label("next.done");
        let merge_lbl = self.fresh_label("next.merge");
        self.emit_cond_br(&ok, &ok_lbl, &done_lbl, out);

        self.start_block(&ok_lbl, out);
        let val = self.next_tmp();
        let _ = writeln!(out, "  {val} = load %ArchxAny, ptr {slot}, align 8");
        let _ = writeln!(out, "  store %ArchxAny zeroinitializer, ptr {slot}, align 8");
        let _ = writeln!(out, "  store %ArchxAny {val}, ptr {res_slot}, align 8");
        self.emit_br(&merge_lbl, out);

        self.start_block(&done_lbl, out);
        if let Some(default_expr) = default {
            let def = self.eval_owned_for_slot(&Type::Any, default_expr, out)?;
            let _ = writeln!(out, "  store %ArchxAny {def}, ptr {res_slot}, align 8");
            self.emit_br(&merge_lbl, out);
        } else {
            self.emit_gen_stop_iteration(out);
        }

        self.start_block(&merge_lbl, out);
        let res = self.next_tmp();
        let _ = writeln!(out, "  {res} = load %ArchxAny, ptr {res_slot}, align 8");
        self.stmt_temps.push(TempDrop {
            val: res.clone(),
            ty: Type::Any,
        });
        Ok((Type::Any, res))
    }

    pub(super) fn gen_builtin_send(
        &mut self,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if args.len() != 2 {
            return Err(Diagnostic::new(
                "`send()` expects 2 arguments (`send(gen, value)`)",
                span,
            ));
        }
        let gen = self.eval_expr_as_any(&args[0], out)?;
        let sent = self.eval_expr_as_any(&args[1], out)?;
        self.emit_gen_send_value(&gen, &sent, span, out)
    }

    pub(super) fn emit_gen_send_value(
        &mut self,
        gen: &str,
        sent: &str,
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        let (ok, slot) = self.emit_gen_step_call(gen, sent, span, out)?;
        let res_slot = self.next_slot("send.res");
        let _ = writeln!(self.allocas, "  {res_slot} = alloca %ArchxAny, align 8");
        let ok_lbl = self.fresh_label("send.ok");
        let done_lbl = self.fresh_label("send.done");
        let merge_lbl = self.fresh_label("send.merge");
        self.emit_cond_br(&ok, &ok_lbl, &done_lbl, out);

        self.start_block(&ok_lbl, out);
        let val = self.next_tmp();
        let _ = writeln!(out, "  {val} = load %ArchxAny, ptr {slot}, align 8");
        let _ = writeln!(out, "  store %ArchxAny zeroinitializer, ptr {slot}, align 8");
        let _ = writeln!(out, "  store %ArchxAny {val}, ptr {res_slot}, align 8");
        self.emit_br(&merge_lbl, out);

        self.start_block(&done_lbl, out);
        self.emit_gen_stop_iteration(out);

        self.start_block(&merge_lbl, out);
        let res = self.next_tmp();
        let _ = writeln!(out, "  {res} = load %ArchxAny, ptr {res_slot}, align 8");
        self.stmt_temps.push(TempDrop {
            val: res.clone(),
            ty: Type::Any,
        });
        Ok((Type::Any, res))
    }

    /// Generator branch of dynamic `for x in iterable:` (the `%ArchxAny` tag-13 case). Drives
    /// the generator with `@archx_gen_step` until done; every yielded value is an owned
    /// `%ArchxAny` bound to `var` in function scope (Python loop variables persist after the
    /// loop) and dropped before the next iteration overwrites it.
    pub(super) fn gen_foreach_generator_any(
        &mut self,
        any_val: &str,
        body: &[Stmt],
        span: Span,
        end_lbl: &str,
        var_slot: &str,
        out: &mut String,
    ) -> Result<()> {
        self.note_generator_runtime();
        let step_out = self.next_slot("foreach.gen.step");
        let _ = writeln!(self.allocas, "  {step_out} = alloca %ArchxAny, align 8");
        let cond_lbl = self.fresh_label("foreach.gen.cond");
        let body_lbl = self.fresh_label("foreach.gen.body");
        let step_lbl = self.fresh_label("foreach.gen.step.lbl");
        let outer_depth = self.scopes.len();
        let outer_rdepth = self.region_stack.len();

        self.emit_br(&cond_lbl, out);
        self.start_block(&cond_lbl, out);
        let ok = self.next_tmp();
        let _ = writeln!(
            out,
            "  {ok} = call fastcc i1 @archx_gen_step(%ArchxAny {any_val}, %ArchxAny zeroinitializer, ptr {step_out})"
        );
        self.emit_exc_check(span.line, out);
        self.emit_cond_br(&ok, &body_lbl, end_lbl, out);

        self.start_block(&body_lbl, out);
        let elem = self.next_tmp();
        let _ = writeln!(out, "  {elem} = load %ArchxAny, ptr {step_out}, align 8");
        let _ = writeln!(out, "  store %ArchxAny zeroinitializer, ptr {step_out}, align 8");
        let prev = self.next_tmp();
        let _ = writeln!(out, "  {prev} = load %ArchxAny, ptr {var_slot}, align 8");
        self.emit_drop_value(&Type::Any, &prev, out);
        let _ = writeln!(out, "  store %ArchxAny {elem}, ptr {var_slot}, align 8");

        self.push_scope();
        self.loop_stack.push(LoopLabels {
            break_flag: self.pending_break_flag.take(),
            break_label: end_lbl.to_string(),
            continue_label: step_lbl.clone(),
            scope_depth: outer_depth,
            region_depth: outer_rdepth,
        });
        self.gen_block(body, out)?;
        self.loop_stack.pop();
        self.pop_scope_with_drops(out);
        if !self.terminated {
            self.emit_br(&step_lbl, out);
        }
        self.start_block(&step_lbl, out);
        self.emit_br(&cond_lbl, out);
        Ok(())
    }

    /// Materialises any dynamically-typed iterable (`list`, `tuple`, `dict`, `set`, `str`, or a
    /// generator) into a fresh owned `%ArchxVec` of `%ArchxAny`, returning the vector value. The
    /// generator is consumed via `@archx_gen_step`; other containers use len + get_idx.
    pub(super) fn emit_dyn_iter_to_any_list(
        &mut self,
        iter_val: &str,
        span: Span,
        out: &mut String,
    ) -> Result<String> {
        self.note_generator_runtime();
        self.push_scope();
        let builder =
            self.alloc_gen_owned_slot("list.builder", &Type::Array(Box::new(Type::Any)), out);
        let step_out = self.next_slot("list.gen.step");
        let _ = writeln!(self.allocas, "  {step_out} = alloca %ArchxAny, align 8");
        let gen_lbl = self.fresh_label("list.iter.gen");
        let other_lbl = self.fresh_label("list.iter.other");
        let merge_lbl = self.fresh_label("list.iter.merge");

        let tag = self.next_tmp();
        let _ = writeln!(out, "  {tag} = extractvalue %ArchxAny {iter_val}, 0");
        let is_gen = self.next_tmp();
        let _ = writeln!(out, "  {is_gen} = icmp eq i64 {tag}, 13");
        self.emit_cond_br(&is_gen, &gen_lbl, &other_lbl, out);

        self.start_block(&gen_lbl, out);
        let gcond = self.fresh_label("list.gen.cond");
        let gbody = self.fresh_label("list.gen.body");
        let gdone = self.fresh_label("list.gen.done");
        self.emit_br(&gcond, out);
        self.start_block(&gcond, out);
        let ok = self.next_tmp();
        let _ = writeln!(
            out,
            "  {ok} = call fastcc i1 @archx_gen_step(%ArchxAny {iter_val}, %ArchxAny zeroinitializer, ptr {step_out})"
        );
        self.emit_exc_check(span.line, out);
        self.emit_cond_br(&ok, &gbody, &gdone, out);
        self.start_block(&gbody, out);
        let ev = self.next_tmp();
        let _ = writeln!(out, "  {ev} = load %ArchxAny, ptr {step_out}, align 8");
        let _ = writeln!(out, "  store %ArchxAny zeroinitializer, ptr {step_out}, align 8");
        self.emit_list_push_raw(&builder, &Type::Any, &ev, out)?;
        self.emit_br(&gcond, out);
        self.start_block(&gdone, out);
        self.emit_br(&merge_lbl, out);

        self.start_block(&other_lbl, out);
        self.emit_any_loc(span, out);
        let len = self.next_tmp();
        let _ = writeln!(
            out,
            "  {len} = call fastcc i64 @archx_any_len(%ArchxAny {iter_val})"
        );
        self.emit_exc_check(span.line, out);
        let idx_slot = self.next_slot("list.iter.idx");
        let _ = writeln!(self.allocas, "  {idx_slot} = alloca i64, align 8");
        let _ = writeln!(out, "  store i64 0, ptr {idx_slot}, align 8");
        let ocond = self.fresh_label("list.ocond");
        let obody = self.fresh_label("list.obody");
        let ostep = self.fresh_label("list.ostep");
        let odone = self.fresh_label("list.odone");
        self.emit_br(&ocond, out);
        self.start_block(&ocond, out);
        let i = self.next_tmp();
        let _ = writeln!(out, "  {i} = load i64, ptr {idx_slot}, align 8");
        let more = self.next_tmp();
        let _ = writeln!(out, "  {more} = icmp slt i64 {i}, {len}");
        self.emit_cond_br(&more, &obody, &odone, out);
        self.start_block(&obody, out);
        self.emit_any_loc(span, out);
        let ov = self.next_tmp();
        let _ = writeln!(
            out,
            "  {ov} = call fastcc %ArchxAny @archx_any_iter_get(%ArchxAny {iter_val}, i64 {i})"
        );
        self.emit_exc_check(span.line, out);
        self.emit_list_push_raw(&builder, &Type::Any, &ov, out)?;
        self.emit_br(&ostep, out);
        self.start_block(&ostep, out);
        let i2 = self.next_tmp();
        let _ = writeln!(out, "  {i2} = load i64, ptr {idx_slot}, align 8");
        let inext = self.next_tmp();
        let _ = writeln!(out, "  {inext} = add i64 {i2}, 1");
        let _ = writeln!(out, "  store i64 {inext}, ptr {idx_slot}, align 8");
        self.emit_br(&ocond, out);
        self.start_block(&odone, out);
        self.emit_br(&merge_lbl, out);

        self.start_block(&merge_lbl, out);
        let vec = self.next_tmp();
        let _ = writeln!(out, "  {vec} = load %ArchxVec, ptr {builder}, align 8");
        let _ = writeln!(
            out,
            "  store %ArchxVec zeroinitializer, ptr {builder}, align 8"
        );
        self.pop_scope_with_drops(out);
        self.mark_runtime_type(&Type::Array(Box::new(Type::Any)));
        Ok(vec)
    }

    fn emit_sum_acc_add(
        &mut self,
        acc_slot: &str,
        elem: &str,
        elem_owned: bool,
        span: Span,
        out: &mut String,
    ) {
        if elem_owned {
            self.stmt_temps.push(TempDrop {
                val: elem.to_string(),
                ty: Type::Any,
            });
        }
        let old = self.next_tmp();
        let _ = writeln!(out, "  {old} = load %ArchxAny, ptr {acc_slot}, align 8");
        self.emit_any_loc(span, out);
        let nv = self.next_tmp();
        let _ = writeln!(
            out,
            "  {nv} = call fastcc %ArchxAny @archx_any_binop(%ArchxAny {old}, %ArchxAny {elem}, i64 0, ptr null)"
        );
        self.emit_exc_check(span.line, out);
        if elem_owned {
            let _ = self.claim_stmt_temp(elem);
        }
        self.emit_drop_value(&Type::Any, &old, out);
        let _ = writeln!(out, "  store %ArchxAny {nv}, ptr {acc_slot}, align 8");
        if elem_owned {
            self.emit_drop_value(&Type::Any, elem, out);
        }
    }

    /// Dynamic `sum()` over a generator, a boxed iterable or `list[any]`. Starts from `0` (or
    /// the optional second argument), adds each element with `@archx_any_binop` (CPython numeric
    /// semantics), and returns an owned `%ArchxAny`.
    pub(super) fn gen_sum_any(
        &mut self,
        seq_ty: &Type,
        seq_val: &str,
        start_expr: Option<&Expr>,
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        self.note_generator_runtime();
        self.push_scope();
        let acc_slot = self.alloc_gen_owned_slot("sum.acc", &Type::Any, out);
        let init = if let Some(expr) = start_expr {
            self.eval_owned_for_slot(&Type::Any, expr, out)?
        } else {
            let t = self.next_tmp();
            let _ = writeln!(
                out,
                "  {t} = insertvalue %ArchxAny {{ i64 2, i64 0, i64 0 }}, i64 0, 1"
            );
            t
        };
        let _ = writeln!(out, "  store %ArchxAny {init}, ptr {acc_slot}, align 8");

        if matches!(seq_ty, Type::Array(inner) if **inner == Type::Any) {
            let len = self.next_tmp();
            let _ = writeln!(out, "  {len} = extractvalue %ArchxVec {seq_val}, 0");
            let data = self.next_tmp();
            let _ = writeln!(out, "  {data} = extractvalue %ArchxVec {seq_val}, 2");
            let idx_slot = self.next_slot("sum.any.idx");
            let _ = writeln!(self.allocas, "  {idx_slot} = alloca i64, align 8");
            let _ = writeln!(out, "  store i64 0, ptr {idx_slot}, align 8");
            let cond = self.fresh_label("sum.any.cond");
            let body = self.fresh_label("sum.any.body");
            let step = self.fresh_label("sum.any.step");
            let end = self.fresh_label("sum.any.end");
            self.emit_br(&cond, out);
            self.start_block(&cond, out);
            let i = self.next_tmp();
            let _ = writeln!(out, "  {i} = load i64, ptr {idx_slot}, align 8");
            let more = self.next_tmp();
            let _ = writeln!(out, "  {more} = icmp slt i64 {i}, {len}");
            self.emit_cond_br(&more, &body, &end, out);
            self.start_block(&body, out);
            let ep = self.next_tmp();
            let _ = writeln!(
                out,
                "  {ep} = getelementptr inbounds %ArchxAny, ptr {data}, i64 {i}"
            );
            let ev = self.next_tmp();
            let _ = writeln!(out, "  {ev} = load %ArchxAny, ptr {ep}, align 8");
            self.emit_sum_acc_add(&acc_slot, &ev, false, span, out);
            self.emit_br(&step, out);
            self.start_block(&step, out);
            let i2 = self.next_tmp();
            let _ = writeln!(out, "  {i2} = load i64, ptr {idx_slot}, align 8");
            let inext = self.next_tmp();
            let _ = writeln!(out, "  {inext} = add i64 {i2}, 1");
            let _ = writeln!(out, "  store i64 {inext}, ptr {idx_slot}, align 8");
            self.emit_br(&cond, out);
            self.start_block(&end, out);
        } else if *seq_ty == Type::Any {
            let step_out = self.next_slot("sum.gen.step");
            let _ = writeln!(self.allocas, "  {step_out} = alloca %ArchxAny, align 8");
            let gen_lbl = self.fresh_label("sum.iter.gen");
            let other_lbl = self.fresh_label("sum.iter.other");
            let merge_lbl = self.fresh_label("sum.iter.merge");
            let tag = self.next_tmp();
            let _ = writeln!(out, "  {tag} = extractvalue %ArchxAny {seq_val}, 0");
            let is_gen = self.next_tmp();
            let _ = writeln!(out, "  {is_gen} = icmp eq i64 {tag}, 13");
            self.emit_cond_br(&is_gen, &gen_lbl, &other_lbl, out);

            self.start_block(&gen_lbl, out);
            let gcond = self.fresh_label("sum.gen.cond");
            let gbody = self.fresh_label("sum.gen.body");
            let gdone = self.fresh_label("sum.gen.done");
            self.emit_br(&gcond, out);
            self.start_block(&gcond, out);
            let ok = self.next_tmp();
            let _ = writeln!(
                out,
                "  {ok} = call fastcc i1 @archx_gen_step(%ArchxAny {seq_val}, %ArchxAny zeroinitializer, ptr {step_out})"
            );
            self.emit_exc_check(span.line, out);
            self.emit_cond_br(&ok, &gbody, &gdone, out);
            self.start_block(&gbody, out);
            let ev = self.next_tmp();
            let _ = writeln!(out, "  {ev} = load %ArchxAny, ptr {step_out}, align 8");
            let _ = writeln!(out, "  store %ArchxAny zeroinitializer, ptr {step_out}, align 8");
            self.emit_sum_acc_add(&acc_slot, &ev, true, span, out);
            self.emit_br(&gcond, out);
            self.start_block(&gdone, out);
            self.emit_br(&merge_lbl, out);

            self.start_block(&other_lbl, out);
            self.emit_any_loc(span, out);
            let len = self.next_tmp();
            let _ = writeln!(
                out,
                "  {len} = call fastcc i64 @archx_any_len(%ArchxAny {seq_val})"
            );
            self.emit_exc_check(span.line, out);
            let idx_slot = self.next_slot("sum.iter.idx");
            let _ = writeln!(self.allocas, "  {idx_slot} = alloca i64, align 8");
            let _ = writeln!(out, "  store i64 0, ptr {idx_slot}, align 8");
            let ocond = self.fresh_label("sum.ocond");
            let obody = self.fresh_label("sum.obody");
            let ostep = self.fresh_label("sum.ostep");
            let odone = self.fresh_label("sum.odone");
            self.emit_br(&ocond, out);
            self.start_block(&ocond, out);
            let i = self.next_tmp();
            let _ = writeln!(out, "  {i} = load i64, ptr {idx_slot}, align 8");
            let more = self.next_tmp();
            let _ = writeln!(out, "  {more} = icmp slt i64 {i}, {len}");
            self.emit_cond_br(&more, &obody, &odone, out);
            self.start_block(&obody, out);
            self.emit_any_loc(span, out);
            let ov = self.next_tmp();
            let _ = writeln!(
                out,
                "  {ov} = call fastcc %ArchxAny @archx_any_iter_get(%ArchxAny {seq_val}, i64 {i})"
            );
            self.emit_exc_check(span.line, out);
            self.emit_sum_acc_add(&acc_slot, &ov, true, span, out);
            self.emit_br(&ostep, out);
            self.start_block(&ostep, out);
            let i2 = self.next_tmp();
            let _ = writeln!(out, "  {i2} = load i64, ptr {idx_slot}, align 8");
            let inext = self.next_tmp();
            let _ = writeln!(out, "  {inext} = add i64 {i2}, 1");
            let _ = writeln!(out, "  store i64 {inext}, ptr {idx_slot}, align 8");
            self.emit_br(&ocond, out);
            self.start_block(&odone, out);
            self.emit_br(&merge_lbl, out);

            self.start_block(&merge_lbl, out);
        }
        let res = self.next_tmp();
        let _ = writeln!(out, "  {res} = load %ArchxAny, ptr {acc_slot}, align 8");
        let _ = writeln!(
            out,
            "  store %ArchxAny zeroinitializer, ptr {acc_slot}, align 8"
        );
        self.pop_scope_with_drops(out);
        self.stmt_temps.push(TempDrop {
            val: res.clone(),
            ty: Type::Any,
        });
        Ok((Type::Any, res))
    }

    /// Emits the shared coroutine epilogue: normal completion (final suspend), frame free and
    /// the ramp return path.
    pub(super) fn emit_generator_epilogue(
        &mut self,
        out: &mut String,
        ctx: &GenCtx,
    ) -> Result<()> {
        let save = self.next_tmp();
        let sf = self.next_tmp();
        let final_ret = self.fresh_label("gen.final.ret");
        let do_free = self.fresh_label("gen.do.free");

        self.start_block(&ctx.finish_label, out);
        self.emit_gen_promise_drop_ys(out);
        let _ = writeln!(out, "  {save} = call token @llvm.coro.save(ptr null)");
        let _ = writeln!(
            out,
            "  {sf} = call i8 @llvm.coro.suspend(token {save}, i1 true)"
        );
        let _ = writeln!(
            out,
            "  switch i8 {sf}, label %{} [ i8 0, label %{} i8 1, label %{} ]",
            ctx.ramp_label, ctx.free_label, ctx.free_label
        );
        self.terminated = true;

        self.start_block(&ctx.ramp_label, out);
        self.emit_br(&final_ret, out);

        self.start_block(&ctx.free_label, out);
        self.emit_gen_promise_drop(out);
        let tofree = self.next_tmp();
        let _ = writeln!(
            out,
            "  {tofree} = call ptr @llvm.coro.free(token {}, ptr {})",
            ctx.id, ctx.hdl
        );
        let isnull = self.next_tmp();
        let _ = writeln!(out, "  {isnull} = icmp eq ptr {tofree}, null");
        self.emit_cond_br(&isnull, &final_ret, &do_free, out);
        self.start_block(&do_free, out);
        let _ = writeln!(out, "  call void @free(ptr {tofree})");
        self.emit_br(&final_ret, out);

        self.start_block(&final_ret, out);
        let _ = writeln!(out, "  call void @llvm.coro.end(ptr null, i1 false, token none)");
        let _ = writeln!(out, "  ret ptr {}", ctx.hdl);
        self.terminated = true;
        Ok(())
    }

    /// Records that a dynamically-typed call site may drive a generator and emits the runtime
    /// glue when a module only passes one around without defining one itself.
    pub(super) fn note_generator_runtime(&mut self) {
        self.used_generator = true;
        self.mark_runtime_type(&Type::Any);
        self.used_any_type = true;
        self.used_any_rt = true;
        self.used_malloc = true;
        self.used_free = true;
        self.used_oom_fail = true;
    }

    /// Emits the generator runtime glue into `out` (the module helper preamble). The
    /// reference fixpoint scans this text, so helper-to-helper edges resolve automatically.
    pub(super) fn emit_generator_runtime(&self, out: &mut String) {
        out.push_str(
            r#"attributes #0 = { presplitcoroutine }
declare token @llvm.coro.id(i32, ptr, ptr, ptr)
declare i1 @llvm.coro.alloc(token)
declare i64 @llvm.coro.size.i64()
declare ptr @llvm.coro.begin(token, ptr)
declare token @llvm.coro.save(ptr)
declare i8 @llvm.coro.suspend(token, i1)
declare void @llvm.coro.end(ptr, i1, token)
declare ptr @llvm.coro.free(token, ptr)
declare ptr @llvm.coro.promise(ptr, i32, i1)
declare i1 @llvm.coro.done(ptr)
declare void @llvm.coro.resume(ptr)
declare void @llvm.coro.destroy(ptr)

define private fastcc %ArchxAny @archx_gen_wrap(ptr %frame) {
entry:
  %obj = call noalias align 16 ptr @malloc(i64 16)
  %isnull = icmp eq ptr %obj, null
  br i1 %isnull, label %oom, label %ok
oom:
  call void @archx_oom_fail()
  unreachable
ok:
  store i64 1, ptr %obj, align 8
  %hp = getelementptr inbounds { i64, ptr }, ptr %obj, i32 0, i32 1
  store ptr %frame, ptr %hp, align 8
  %pi = ptrtoint ptr %obj to i64
  %tagged = or i64 %pi, 1
  %r = insertvalue %ArchxAny { i64 13, i64 0, i64 0 }, i64 %tagged, 1
  ret %ArchxAny %r
}

define private fastcc i1 @archx_gen_step(%ArchxAny %gen, %ArchxAny %sent, ptr %out) {
entry:
  %tag = extractvalue %ArchxAny %gen, 0
  %isgen = icmp eq i64 %tag, 13
  br i1 %isgen, label %ok, label %ret_false
ok:
  %w1 = extractvalue %ArchxAny %gen, 1
  %graw = and i64 %w1, -4
  %obj = inttoptr i64 %graw to ptr
  %hp = getelementptr inbounds { i64, ptr }, ptr %obj, i32 0, i32 1
  %frame = load ptr, ptr %hp, align 8
  %done0 = call i1 @llvm.coro.done(ptr %frame)
  br i1 %done0, label %ret_false, label %resume_blk
resume_blk:
  %prom = call ptr @llvm.coro.promise(ptr %frame, i32 16, i1 false)
  %sentp = getelementptr inbounds { %ArchxAny, %ArchxAny, %ArchxAny }, ptr %prom, i32 0, i32 1
  %sentc = call fastcc %ArchxAny @archx_any_clone(%ArchxAny %sent)
  store %ArchxAny %sentc, ptr %sentp, align 8
  call void @llvm.coro.resume(ptr %frame)
  %done1 = call i1 @llvm.coro.done(ptr %frame)
  br i1 %done1, label %ret_false, label %take
take:
  %yp = getelementptr inbounds { %ArchxAny, %ArchxAny, %ArchxAny }, ptr %prom, i32 0, i32 0
  %yv = load %ArchxAny, ptr %yp, align 8
  store %ArchxAny zeroinitializer, ptr %yp, align 8
  store %ArchxAny %yv, ptr %out, align 8
  ret i1 true
ret_false:
  ret i1 false
}

define private fastcc %ArchxAny @archx_gen_take_returned(%ArchxAny %gen) {
entry:
  %tag = extractvalue %ArchxAny %gen, 0
  %isgen = icmp eq i64 %tag, 13
  br i1 %isgen, label %ok, label %none
ok:
  %w1 = extractvalue %ArchxAny %gen, 1
  %graw = and i64 %w1, -4
  %obj = inttoptr i64 %graw to ptr
  %hp = getelementptr inbounds { i64, ptr }, ptr %obj, i32 0, i32 1
  %frame = load ptr, ptr %hp, align 8
  %prom = call ptr @llvm.coro.promise(ptr %frame, i32 16, i1 false)
  %rp = getelementptr inbounds { %ArchxAny, %ArchxAny, %ArchxAny }, ptr %prom, i32 0, i32 2
  %rv = load %ArchxAny, ptr %rp, align 8
  store %ArchxAny zeroinitializer, ptr %rp, align 8
  ret %ArchxAny %rv
none:
  ret %ArchxAny zeroinitializer
}

define private fastcc %ArchxAny @archx_any_iter_get(%ArchxAny %v, i64 %idx) {
entry:
  %tag = extractvalue %ArchxAny %v, 0
  %w1 = extractvalue %ArchxAny %v, 1
  %is_list5 = icmp eq i64 %tag, 5
  %is_list10 = icmp eq i64 %tag, 10
  %is_list = or i1 %is_list5, %is_list10
  br i1 %is_list, label %list, label %chk_ds
list:
  %raw = and i64 %w1, -4
  %p = inttoptr i64 %raw to ptr
  %vec = load %ArchxVec, ptr %p, align 8
  %data = extractvalue %ArchxVec %vec, 2
  %ep = getelementptr inbounds %ArchxAny, ptr %data, i64 %idx
  %ev = load %ArchxAny, ptr %ep, align 8
  %ec = call fastcc %ArchxAny @archx_any_clone(%ArchxAny %ev)
  ret %ArchxAny %ec
chk_ds:
  %is_dict = icmp eq i64 %tag, 6
  %is_set = icmp eq i64 %tag, 7
  %is_ds = or i1 %is_dict, %is_set
  br i1 %is_ds, label %dictset, label %generic
dictset:
  %draw = and i64 %w1, -4
  %dh = inttoptr i64 %draw to ptr
  %kg = getelementptr inbounds %ArchxDictHdr, ptr %dh, i32 0, i32 5
  %kp = load ptr, ptr %kg, align 8
  %kep = getelementptr inbounds %ArchxAny, ptr %kp, i64 %idx
  %kv = load %ArchxAny, ptr %kep, align 8
  %kc = call fastcc %ArchxAny @archx_any_clone(%ArchxAny %kv)
  ret %ArchxAny %kc
generic:
  %idx_any = insertvalue %ArchxAny { i64 2, i64 0, i64 0 }, i64 %idx, 1
  %gv = call fastcc %ArchxAny @archx_any_get_idx(%ArchxAny %v, %ArchxAny %idx_any)
  ret %ArchxAny %gv
}
"#,
        );
    }
}
