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
        self.cur_safety = func.safety.clone();
        self.scopes = vec![Scope::default()];
        self.stmt_temps.clear();
        self.adaptive_hints = compute_adaptive_hints(
            &func.params,
            &func.body,
            &self.structs,
            &self.enums,
            &self.sigs,
        );
        let mut mutated =
            collect_mutated_vars(&func.params, &func.body, &self.mutating_method_names);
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
        self.loop_stack.clear();
        self.loop_bounds.clear();
        self.region_stack.clear();
        self.func_region_slot = None;
        self.break_count = 0;
        self.depth = 0;
        self.next_tmp = 0;
        self.next_label = 0;
        self.terminated = false;
        self.is_main = func.name == "main";
        self.declared_globals = func.globals.iter().cloned().collect();
        self.allocas.clear();
        // The 16-byte sort scratch slot is per function (it lives in `allocas`).
        self.sort_tmp_slot = None;
        self.sort_tmp_bytes = 0;

        let ir_ret = if self.is_main && self.requires_main {
            "i32".to_string()
        } else if self.is_main {
            "void".to_string() // a dependency's script-`main` is `__archx_init_<module>` (AX-033)
        } else {
            ir_ret_type(func.ret.as_ref())
        };

        self.current_ret = if self.is_main && self.requires_main {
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
            for (i, param) in func.params.iter().enumerate() {
                if i > 0 {
                    header.push_str(", ");
                }
                let _ = write!(header, "{} %arg.{}", ir_type(&param.ty), param.name);
            }
            header.push_str(") {");
        }

        let mut body = String::new();
        if stmts_use_region(&func.body) {
            self.used_region = true;
            let rslot = "%func.region".to_string();
            let _ = writeln!(self.allocas, "  {rslot} = alloca %ArchxRegion, align 8");
            let _ = writeln!(
                body,
                "  store %ArchxRegion zeroinitializer, ptr {rslot}, align 8"
            );
            self.func_region_slot = Some(rslot);
        }

        for param in &func.params {
            let arg_ssa = format!("%arg.{}", param.name);
            let is_mut = self.mutated_vars.contains(&param.name);
            let storage = if is_mut {
                let ty_ir = ir_type(&param.ty);
                let align = ir_align(&param.ty);
                let ptr = self.next_slot(&format!("param.{}", param.name));
                let _ = writeln!(self.allocas, "  {ptr} = alloca {ty_ir}, align {align}");
                let init_val = if self.type_needs_drop(&param.ty) {
                    self.emit_clone_value(&param.ty, &arg_ssa, &mut body)
                } else {
                    arg_ssa
                };
                let _ = writeln!(body, "  store {ty_ir} {init_val}, ptr {ptr}, align {align}");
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
                body.push_str(
                    "  %argc64 = sext i32 %argc to i64\n  call fastcc void @__archx_sys_init(i64 %argc64, ptr %argv)\n",
                );
            }
            self.gen_module_globals_init(&mut body)?;
            // AX-033: a dependency's top-level statements are its initialization. The root's
            // `main` runs every imported module's `__archx_init_*` once, dependencies first —
            // Python's import-execution order.
            for init in &self.graph_inits {
                let _ = writeln!(body, "  call fastcc void {init}()");
            }
        }

        self.gen_block(&func.body, &mut body)?;

        if !self.terminated {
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
            let (_, val) = self.eval_expr(value, out)?;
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
    }

}
