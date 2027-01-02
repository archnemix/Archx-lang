//! Function lowering: `gen_func` (params, slots, body, exit cleanup) and the module
//! globals initializer. Called from the module driver in `mod.rs`.
use std::fmt::Write as _;

use crate::ast::*;
use crate::diag::{Diagnostic, Result};

use super::analysis::*;
use super::adaptive_hints::*;
use super::*;

impl Codegen {
    pub(super) fn gen_func(&mut self, func: &Func, out: &mut String) -> Result<()> {
        let is_generator = crate::ast::stmts_contain_yield(&func.body);
        if is_generator && (func.is_script_main || func.name == "main") {
            return Err(Diagnostic::new(
                "`yield` is only allowed inside a non-main function body",
                func.span,
            ));
        }
        self.cur_safety = func.safety.clone();
        self.scopes = vec![Scope::default()];
        self.stmt_temps.clear();
        // AX-054: physical parameters in canonical ABI order: fixed positional-or-keyword
        // parameters, keyword-only parameters, then the packed `*args` and `**kwargs` containers.
        // The body-binding, adaptive hints and mutation analysis all see the lowered container
        // types (`any`/`dict[str,any]` in compat; `list[T]`/`dict[str,T]` in native).
        let mut lowered_params: Vec<Param> = Vec::with_capacity(func.params.len());
        for want in [
            ParamKind::Normal,
            ParamKind::KwOnly,
            ParamKind::VarArgs,
            ParamKind::KwArgs,
        ] {
            for param in &func.params {
                if param.kind == want {
                    lowered_params.push(Param {
                        name: param.name.clone(),
                        ty: self.lowered_param_type(param.kind, &param.ty),
                        default: None,
                        kind: ParamKind::Normal,
                    });
                }
            }
        }
        self.adaptive_hints = compute_adaptive_hints(
            &lowered_params,
            &func.body,
            &self.structs,
            &self.enums,
            &self.sigs,
        );
        if self.is_compat() {
            for name in super::adaptive_hints::loop_float_promote_vars(&func.body) {
                self.adaptive_hints.dynamic_vars.insert(name);
            }
        }
        let mut mutated =
            collect_mutated_vars(&lowered_params, &func.body, &self.mutating_method_names);
        for dvar in &self.adaptive_hints.dynamic_vars {
            mutated.insert(dvar.clone());
        }
        // A name that is ever `del`-ed cannot keep a typed slot: `del x` then `x = "s"` would
        // have to store a `str` into a `list[int]` slot. Such names stay immediates and `del`
        // only forgets the binding, which `gen_del` handles.
        self.deleted_vars = collect_deleted_vars(&func.body);
        for name in self.deleted_vars.clone() {
            mutated.remove(&name);
        }
        self.returned_vars = collect_returned_vars(&func.body);
        self.mutated_vars = mutated;
        self.escape_plan = analyze_escape(&lowered_params, &func.body, &self.mutating_method_names);
        self.loop_stack.clear();
        self.loop_bounds.clear();
        self.region_stack.clear();
        self.func_region_slot = None;
        self.promo_region_slot = None;
        self.promo_region_active = false;
        self.stack_list_request = false;
        self.promoted_vector_data.clear();
        self.function_has_promotion = false;
        self.promo_region_alloc_count = 0;
        self.break_count = 0;
        self.depth = 0;
        self.next_tmp = 0;
        self.next_label = 0;
        self.terminated = false;
        // AX-067: only a root `bin` module's script-`main` or user `main` is an entry point.
        // A dependency's user-written `def main()` is an ordinary library function (mangled and
        // callable) — only its synthesized script `main` becomes `__archx_init_<module>`.
        self.is_script_main = func.is_script_main;
        self.is_main = if self.requires_main {
            func.name == "main"
        } else {
            func.is_script_main
        };
        self.current_func_name = if self.is_main {
            "<module>".to_string()
        } else {
            func.name.clone()
        };
        self.current_line = 0;
        self.exc_targets.clear();
        self.finally_stack.clear();
        self.exc_targets.push(ExcTarget {
            kind: ExcTargetKind::Function,
            scope_depth: 0,
            region_depth: 0,
            finally_depth: 0,
        });
        self.declared_globals = func.globals.iter().cloned().collect();
        self.allocas.clear();
        // The 16-byte sort scratch slot is per function (it lives in `allocas`).
        self.sort_tmp_slot = None;
        self.sort_tmp_bytes = 0;
        self.gen_ctx = None;
        let gen_ctx = if is_generator {
            Some(self.begin_generator_function())
        } else {
            None
        };

        let ir_ret = if is_generator {
            // AX-051: the physical ramp returns the raw coroutine frame handle; call sites wrap
            // it in a refcounted tag-13 `%ArchxAny` generator object.
            "ptr".to_string()
        } else if self.is_main && self.requires_main {
            "i32".to_string()
        } else if self.is_main {
            "void".to_string() // a dependency's script-`main` is `__archx_init_<module>` (AX-033)
        } else {
            ir_ret_type(func.ret.as_ref())
        };

        self.current_ret = if is_generator {
            Some(Type::Any)
        } else if self.is_main && self.requires_main {
            Some(Type::Int)
        } else if self.is_main {
            None
        } else {
            match &func.ret {
                Some(Type::Void) => None,
                other => other.clone(),
            }
        };

        let mut header = String::new();
        // AX-037: the root's C `main` takes `argc`/`argv` so `std.sys` can be initialised with the
        // real command line before any user code runs. The signature is complete here (the user
        // `main` never declares parameters), so the params loop and trailing `) {` are skipped.
        let main_takes_argv = self.is_main && self.requires_main;
        if main_takes_argv {
            let _ = write!(header, "define i32 @main(i32 %argc, ptr %argv) {{");
        } else if self.is_main {
            // A dependency module's script-`main` is its initialization: the entry point is the
            // root's `main`, and this body runs from it (AX-033). External so the root can call.
            let hidden = match self.visibility {
                SymbolVisibility::Hidden => "hidden ",
                SymbolVisibility::Default => "",
            };
            let _ = write!(header, "define {hidden}{} {}(", ir_ret, mangle_init(&self.module));
        } else {
            // AX-031: `pub fn` is the module's interface — external linkage and a stable,
            // module-qualified ABI name. A private function stays `internal`: it cannot be
            // referenced from another object, and the linker may discard it outright.
            // AX-035: under `--lto` the exported name is `hidden`, so the LTO link may
            // internalize the definition once every cross-module caller is inlined.
            let linkage = match (func.is_pub, self.visibility) {
                (true, SymbolVisibility::Hidden) => "define hidden fastcc",
                (true, SymbolVisibility::Default) => "define fastcc",
                (false, _) => "define internal fastcc",
            };
            let _ = write!(
                header,
                "{linkage} {ir_ret} {}(",
                mangle(&self.module, &func.name)
            );
        }
        if !main_takes_argv {
            for (i, param) in lowered_params.iter().enumerate() {
                if i > 0 {
                    header.push_str(", ");
                }
                let _ = write!(header, "{} %arg.{}", ir_type(&param.ty), param.name);
            }
            if is_generator {
                // AX-051: marks the function for LLVM's coroutine splitting passes.
                header.push_str(") #0 {");
            } else {
                header.push_str(") {");
            }
        }

        let mut setup_body = String::new();
        if stmts_use_region(&func.body) {
            self.used_region = true;
            let rslot = "%func.region".to_string();
            let _ = writeln!(self.allocas, "  {rslot} = alloca %ArchxRegion, align 8");
            let _ = writeln!(
                setup_body,
                "  store %ArchxRegion zeroinitializer, ptr {rslot}, align 8"
            );
            self.func_region_slot = Some(rslot);
        }

        self.setup_cell_vars(&func.params, &func.body, &mut setup_body)?;

        for param in &lowered_params {
            if self.cell_vars.contains_key(&param.name) {
                continue;
            }
            let arg_ssa = format!("%arg.{}", param.name);
            // AX-051: generator parameters are owned by the coroutine frame (cloned into slots
            // before the initial suspend) because the generator body runs after the call returns
            // and the caller's argument temporaries may already be gone.
            let is_mut = self.mutated_vars.contains(&param.name) || is_generator;
            let storage = if is_mut {
                let ty_ir = ir_type(&param.ty);
                let align = ir_align(&param.ty);
                let ptr = self.next_slot(&format!("param.{}", param.name));
                let _ = writeln!(self.allocas, "  {ptr} = alloca {ty_ir}, align {align}");
                let init_val = if self.type_needs_drop(&param.ty) {
                    self.emit_clone_value(&param.ty, &arg_ssa, &mut setup_body)
                } else {
                    arg_ssa
                };
                let _ = writeln!(
                    setup_body,
                    "  store {ty_ir} {init_val}, ptr {ptr}, align {align}"
                );
                if self.type_needs_drop(&param.ty) {
                    self.scopes[0].owned_buffers.push(DropTarget::TypedSlot {
                        ptr: ptr.clone(),
                        ty: param.ty.clone(),
                    });
                }
                VarStorage::Slot(ptr)
            } else {
                VarStorage::Imm(arg_ssa)
            };

            self.scopes[0].vars.insert(
                param.name.clone(),
                VarEntry {
                    ty: param.ty.clone(),
                    storage,
                    is_param: !is_mut,
                    region_depth: 0,
                },
            );
        }

        // `main` is the module entry point, so module-level `global` assignments run here first,
        // in source order, before any user statement (Python's module-execution order).
        if self.is_main {
            // AX-037: hand the real command line to `std.sys` before anything else. The symbol is
            // defined only in the `std.sys` object's runtime, so the call is emitted only when the
            // program actually links that module (see `uses_sys`); the matching `declare` is seeded
            // alongside the dependency-init declares.
            if self.requires_main && self.uses_sys {
                setup_body.push_str(
                    "  %argc64 = sext i32 %argc to i64\n  call fastcc void @__archx_sys_init(i64 %argc64, ptr %argv)\n",
                );
            }
            self.gen_module_globals_init(&mut setup_body)?;
            // AX-033: a dependency's top-level statements are its initialization. The root's
            // `main` runs every imported module's `__archx_init_*` once, dependencies first —
            // Python's import-execution order.
            let graph_inits = self.graph_inits.clone();
            for init in &graph_inits {
                let _ = writeln!(setup_body, "  call fastcc void {init}()");
                self.emit_exc_check(1, &mut setup_body);
            }
        }

        let mut body = String::new();
        if let Some(ctx) = &gen_ctx {
            let alloc_do = self.fresh_label("gen.alloc.do");
            let after_alloc = self.fresh_label("gen.after.alloc");
            let init_destroy = self.fresh_label("gen.init.destroy");
            let start_lbl = self.fresh_label("gen.start");
            let alloc = self.next_tmp();
            let sz = self.next_tmp();
            let mem = self.next_tmp();
            let frame0 = self.next_tmp();
            let _ = writeln!(
                body,
                "  {} = call token @llvm.coro.id(i32 16, ptr {}, ptr null, ptr null)",
                ctx.id, ctx.promise
            );
            let _ = writeln!(body, "  {alloc} = call i1 @llvm.coro.alloc(token {})", ctx.id);
            let _ = writeln!(
                body,
                "  br i1 {alloc}, label %{alloc_do}, label %{after_alloc}"
            );
            self.terminated = true;
            self.start_block(&alloc_do, &mut body);
            let _ = writeln!(body, "  {sz} = call i64 @llvm.coro.size.i64()");
            let _ = writeln!(body, "  {mem} = call ptr @malloc(i64 {sz})");
            self.emit_br(&after_alloc, &mut body);
            self.start_block(&after_alloc, &mut body);
            let _ = writeln!(
                body,
                "  {frame0} = phi ptr [ null, %entry ], [ {mem}, %{alloc_do} ]"
            );
            let _ = writeln!(
                body,
                "  {} = call ptr @llvm.coro.begin(token {}, ptr {frame0})",
                ctx.hdl, ctx.id
            );
            let _ = writeln!(
                body,
                "  store {{ %ArchxAny, %ArchxAny, %ArchxAny }} zeroinitializer, ptr {}, align 16",
                ctx.promise
            );
            body.push_str(&setup_body);
            let save = self.next_tmp();
            let s = self.next_tmp();
            let _ = writeln!(body, "  {save} = call token @llvm.coro.save(ptr null)");
            let _ = writeln!(
                body,
                "  {s} = call i8 @llvm.coro.suspend(token {save}, i1 false)"
            );
            let _ = writeln!(
                body,
                "  switch i8 {s}, label %{} [ i8 0, label %{start_lbl} i8 1, label %{init_destroy} ]",
                ctx.ramp_label
            );
            self.terminated = true;
            self.start_block(&init_destroy, &mut body);
            self.emit_gen_destroy_cleanup(&mut body);
            self.emit_br(&ctx.free_label, &mut body);
            self.start_block(&start_lbl, &mut body);
        } else {
            body.push_str(&setup_body);
        }
        self.gen_block(&func.body, &mut body)?;

        if let Some(ctx) = &gen_ctx {
            if !self.terminated {
                self.flush_stmt_temps(&mut body);
                self.emit_func_exit_cleanup(None, &mut body);
                self.emit_br(&ctx.finish_label, &mut body);
            }
            self.emit_generator_epilogue(&mut body, ctx)?;
            self.gen_ctx = None;
        } else if !self.terminated {
            if self.is_main && self.requires_main {
                self.emit_func_exit_cleanup(None, &mut body);
                body.push_str("  ret i32 0\n");
            } else if self.is_main {
                // A dependency's script-`main` is `__archx_init_<module>`: `void` returning.
                self.emit_func_exit_cleanup(None, &mut body);
                body.push_str("  ret void\n");
            } else if self.current_ret.is_none() {
                self.emit_func_exit_cleanup(None, &mut body);
                body.push_str("  ret void\n");
            } else if self.current_ret == Some(Type::Any) {
                self.used_any_type = true;
                self.emit_func_exit_cleanup(None, &mut body);
                body.push_str("  ret %ArchxAny zeroinitializer\n");
            } else if let Some(Type::Optional(inner)) = &self.current_ret.clone() {
                let opt_ir = ir_type(&Type::Optional(inner.clone()));
                self.emit_func_exit_cleanup(None, &mut body);
                let _ = writeln!(body, "  ret {opt_ir} zeroinitializer");
            } else {
                return Err(Diagnostic::new(
                    format!(
                        "function `{}` must return a value on every path",
                        func.name
                    ),
                    func.span,
                ));
            }
        }

        let _ = writeln!(out, "{header}");
        let _ = writeln!(out, "entry:");
        out.push_str(&self.allocas);
        out.push_str(&body);
        let _ = writeln!(out, "}}\n");
        Ok(())
    }

    /// Emits the module-level `global` assignments at the top of `main`'s body. They are compiled
    /// as a throwaway "function" so the expression evaluator sees a clean scope.
    /// Seeds every module-level `global` slot from its declaration's literal, in declaration order,
    /// at the top of `main`. Later assignments happen where they are written, so a `bump()` before
    /// any assignment still sees the declared value.
    /// Emits the module-level `global` assignments at the top of `main`'s body. They are compiled
    /// as a throwaway "function" so the expression evaluator sees a clean scope.
    /// Seeds every module-level `global` slot from its declaration's literal, in declaration order,
    /// at the top of `main`. Later assignments happen where they are written, so a `bump()` before
    /// any assignment still sees the declared value.
    fn gen_module_globals_init(&mut self, out: &mut String) -> Result<()> {
        let seeds = std::mem::take(&mut self.module_global_seeds);
        for (name, value) in &seeds {
            let Some((ty, sym)) = self.global_slots.get(name).cloned() else {
                continue;
            };
            let val = if ty == Type::Any {
                self.eval_owned_for_slot(&Type::Any, value, out)?
            } else {
                let (_, val) = self.eval_expr(value, out)?;
                val
            };
            let _ = writeln!(
                out,
                "  store {} {val}, ptr {sym}, align {}",
                ir_type(&ty),
                ir_align(&ty)
            );
        }
        self.module_global_seeds = seeds;
        Ok(())
    }

    pub(super) fn emit_func_exit_cleanup(&mut self, skip_slot: Option<&str>, out: &mut String) {
        self.emit_drops_down_to(0, skip_slot, out);
        if let Some(rslot) = self.func_region_slot.clone() {
            let head_gep = self.next_tmp();
            let _ = writeln!(
                out,
                "  {head_gep} = getelementptr inbounds %ArchxRegion, ptr {rslot}, i32 0, i32 2"
            );
            let head = self.next_tmp();
            let _ = writeln!(out, "  {head} = load ptr, ptr {head_gep}, align 8");
            let _ = writeln!(
                out,
                "  call fastcc void @archx_region_release_from(ptr {head})"
            );
        }
        self.emit_promo_region_release(out);
    }

}
