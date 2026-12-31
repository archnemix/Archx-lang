//! AX-049: first-class function values and closure environments.
//!
//! Every `Fn[(params...), ret]` value is represented as one pointer to a reference-counted
//! environment object. The environment header is:
//!
//! ```llvm
//! { i64 rc, ptr typed_thunk, ptr any_thunk, ptr drop_fn, i64 sig_id, captures... }
//! ```
//!
//! * `rc < 0` marks an immortal static environment (named functions and captureless lambdas);
//!   `rc >= 0` is an ordinary reference count, so copying a function value is one increment.
//! * `typed_thunk(ptr env, params...) -> ret` is the statically typed indirect-call ABI. A named
//!   function gets a tiny thunk forwarding to its `fastcc` symbol; a lambda gets a thunk that
//!   unpacks its captures and forwards to the lifted closure body.
//! * `any_thunk(ptr env, i64 argc, ptr args_any) -> %ArchxAny` is the erased dynamic-call ABI
//!   used by compat `any` values. One thunk is emitted per distinct `Fn` signature; it validates
//!   arity, unboxes each argument with the usual runtime type guards, calls the typed thunk and
//!   boxes the return value.
//! * `drop_fn(ptr env)` drops captures and frees the environment when the count reaches zero.
//! * `sig_id` is a 64-bit hash of the canonical `Fn[...]` type, checked when an `any` is unboxed
//!   back to a statically typed function value so a signature mismatch can never corrupt a call.

use std::fmt::Write as _;

use crate::ast::*;
use crate::diag::{Diagnostic, Result, Span};

use super::*;

/// Literal LLVM type of the fixed closure-environment header.
pub(super) fn fn_header_ir() -> &'static str {
    "{ i64, ptr, ptr, ptr, i64 }"
}

/// Full environment struct literal type with capture fields. A cell capture stores a pointer to
/// a shared `{ i64, T }` heap cell instead of an inline `T` snapshot.
pub(super) fn fn_env_ir(capture_types: &[Type], capture_cells: &[bool]) -> String {
    let mut s = String::from("{ i64, ptr, ptr, ptr, i64");
    for (i, t) in capture_types.iter().enumerate() {
        s.push_str(", ");
        if capture_cells.get(i).copied().unwrap_or(false) {
            s.push_str("ptr");
        } else {
            s.push_str(&ir_type(t));
        }
    }
    s.push('}');
    s
}

fn fnv1a64(text: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in text.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// Stable per-signature id embedded in every environment header of that `Fn` type.
pub(super) fn fn_sig_id(ty: &Type) -> i64 {
    fnv1a64(&type_mangle_key(ty)) as i64
}

/// Whether a value of this type can cross the dynamic `any` boundary (box/unbox).
pub(super) fn fn_type_boxable(ty: &Type) -> bool {
    match ty {
        Type::Void
        | Type::Bool
        | Type::Int
        | Type::BigInt
        | Type::Float
        | Type::Str
        | Type::Any
        | Type::Fn { .. } => true,
        Type::Array(inner) | Type::Set(inner) | Type::Optional(inner) => fn_type_boxable(inner),
        Type::Dict(k, v) => fn_type_boxable(k) && fn_type_boxable(v),
        Type::Tuple(items) => items.iter().all(fn_type_boxable),
        Type::Struct(_)
        | Type::Enum(_)
        | Type::GenericInst { .. }
        | Type::Ptr
        | Type::CStr
        | Type::Exception
        | Type::Result { .. } => false,
    }
}

pub(super) struct ClosureSupport {
    pub(super) thunk: String,
    pub(super) any_thunk: String,
    pub(super) drop_fn: Option<String>,
    pub(super) env_symbol: String,
    pub(super) env_ir: String,
    pub(super) sig_id: String,
}

impl Codegen {
    pub(super) fn fn_sig_key(&self, ty: &Type) -> String {
        fn_sig_id(ty).to_string()
    }

    /// AX-098: whether CFI checks/type metadata should be emitted into the IR.
    pub(super) fn cfi_enabled(&self) -> bool {
        self.sanitizer.map(|s| s.is_cfi()).unwrap_or(false)
    }

    /// Canonical CFI type-id for a `Fn[...]` signature. The same FNV-1a hash already stored in
    /// closure environment headers (`sig_id`) gives a short, metadata-safe, signature-unique id.
    pub(super) fn cfi_type_id(ty: &Type) -> String {
        format!("archx.fn.{:016x}", fn_sig_id(ty) as u64)
    }

    /// Emits a CFI type test before an indirect call and traps before calling a callee whose
    /// signature type-id does not match. Only invoked when the `cfi` profile is active.
    pub(super) fn emit_cfi_guard(&mut self, ptr: &str, type_id: &str, out: &mut String) {
        if !self.cfi_enabled() {
            return;
        }
        let ok = self.next_tmp();
        let good = self.fresh_label("cfi.ok");
        let bad = self.fresh_label("cfi.bad");
        let _ = writeln!(
            out,
            "  {ok} = call i1 @llvm.type.test(ptr {ptr}, metadata !\"{type_id}\")"
        );
        let _ = writeln!(out, "  br i1 {ok}, label %{good}, label %{bad}");
        self.start_block(&bad, out);
        let _ = writeln!(out, "  call void @llvm.ubsantrap(i8 2)");
        let _ = writeln!(out, "  unreachable");
        self.start_block(&good, out);
    }

    fn cfi_define_suffix(&self, type_id: &str) -> String {
        if self.cfi_enabled() {
            format!(" ; archx.cfi_type={type_id}")
        } else {
            String::new()
        }
    }

    /// Emits `@archx_fn_clone` once per module (emitted only when a clone site references it).
    pub(super) fn ensure_fn_clone_helper(&mut self) {
        if self.used_fn_clone_helper {
            return;
        }
        self.used_fn_clone_helper = true;
        let hdr = fn_header_ir();
        let h = format!(
            r#"
define private fastcc ptr @archx_fn_clone(ptr %env) {{
entry:
  %isnull = icmp eq ptr %env, null
  br i1 %isnull, label %ret, label %chk
chk:
  %rcp = getelementptr inbounds {hdr}, ptr %env, i32 0, i32 0
  %rc = load i64, ptr %rcp, align 8
  %imm = icmp slt i64 %rc, 0
  br i1 %imm, label %ret, label %inc
inc:
  %rc1 = add i64 %rc, 1
  store i64 %rc1, ptr %rcp, align 8
  br label %ret
ret:
  ret ptr %env
}}
"#
        );
        self.extra_helpers.push_str(&h);
    }

    /// Emits `@archx_fn_drop` once per module (emitted only when a drop site references it).
    pub(super) fn ensure_fn_drop_helper(&mut self) {
        if self.used_fn_drop_helper {
            return;
        }
        self.used_fn_drop_helper = true;
        self.used_free = true;
        let hdr = fn_header_ir();
        // AX-098: when CFI is active, verify the drop function pointer's signature before calling
        // it. Drop functions carry the `archx.fn.drop` type-id (attached in `sanitize_ir`).
        let cfi_guard = if self.cfi_enabled() {
            let ok = self.next_tmp();
            let good = self.fresh_label("cfi.drop.ok");
            let bad = self.fresh_label("cfi.drop.bad");
            format!(
                "  {ok} = call i1 @llvm.type.test(ptr %df, metadata !\"archx.fn.drop\")\n  br i1 {ok}, label %{good}, label %{bad}\n{bad}:\n  call void @llvm.ubsantrap(i8 2)\n  unreachable\n{good}:\n"
            )
        } else {
            String::new()
        };
        let h = format!(
            r#"
define private fastcc void @archx_fn_drop(ptr %env) {{
entry:
  %isnull = icmp eq ptr %env, null
  br i1 %isnull, label %done, label %chk
chk:
  %rcp = getelementptr inbounds {hdr}, ptr %env, i32 0, i32 0
  %rc = load i64, ptr %rcp, align 8
  %imm = icmp slt i64 %rc, 0
  br i1 %imm, label %done, label %dec
dec:
  %rc1 = sub i64 %rc, 1
  store i64 %rc1, ptr %rcp, align 8
  %zero = icmp eq i64 %rc1, 0
  br i1 %zero, label %free, label %done
free:
  %dfp = getelementptr inbounds {hdr}, ptr %env, i32 0, i32 3
  %df = load ptr, ptr %dfp, align 8
  %dfnull = icmp eq ptr %df, null
  br i1 %dfnull, label %free_raw, label %call_df
call_df:
{cfi_guard}  call fastcc void %df(ptr %env)
  br label %done
free_raw:
  call void @free(ptr %env)
  br label %done
done:
  ret void
}}
"#
        );
        self.extra_helpers.push_str(&h);
    }

    #[allow(clippy::type_complexity)]
    fn helper_begin(
        &mut self,
    ) -> (
        usize,
        usize,
        bool,
        String,
        Vec<TempDrop>,
        Vec<RegionSave>,
        Option<String>,
        Vec<Scope>,
        Option<String>,
        bool,
        bool,
        u32,
    ) {
        let saved_tmp = self.next_tmp;
        let saved_lbl = self.next_label;
        let saved_term = self.terminated;
        let saved_allocas = std::mem::take(&mut self.allocas);
        let saved_temps = std::mem::take(&mut self.stmt_temps);
        let saved_regions = std::mem::take(&mut self.region_stack);
        let saved_region_slot = self.func_region_slot.take();
        let saved_scopes = std::mem::take(&mut self.scopes);
        let saved_promo_slot = self.promo_region_slot.take();
        let saved_promo_active = std::mem::replace(&mut self.promo_region_active, false);
        let saved_stack_req = std::mem::replace(&mut self.stack_list_request, false);
        let saved_promo_count = std::mem::replace(&mut self.promo_region_alloc_count, 0);
        self.next_tmp = 0;
        self.next_label = 0;
        self.terminated = false;
        (
            saved_tmp,
            saved_lbl,
            saved_term,
            saved_allocas,
            saved_temps,
            saved_regions,
            saved_region_slot,
            saved_scopes,
            saved_promo_slot,
            saved_promo_active,
            saved_stack_req,
            saved_promo_count,
        )
    }

    #[allow(clippy::type_complexity)]
    fn helper_end(
        &mut self,
        saved: (
            usize,
            usize,
            bool,
            String,
            Vec<TempDrop>,
            Vec<RegionSave>,
            Option<String>,
            Vec<Scope>,
            Option<String>,
            bool,
            bool,
            u32,
        ),
    ) {
        self.next_tmp = saved.0;
        self.next_label = saved.1;
        self.terminated = saved.2;
        self.allocas = saved.3;
        self.stmt_temps = saved.4;
        self.region_stack = saved.5;
        self.func_region_slot = saved.6;
        self.scopes = saved.7;
        self.promo_region_slot = saved.8;
        self.promo_region_active = saved.9;
        self.stack_list_request = saved.10;
        self.promo_region_alloc_count = saved.11;
    }

    /// Emits (once) the erased-ABI `any_thunk` for one concrete `Fn` signature.
    pub(super) fn ensure_any_thunk_for_sig(&mut self, params: &[Type], ret: &Type) -> Result<String> {
        let fn_ty = Type::Fn {
            params: params.to_vec(),
            ret: Box::new(ret.clone()),
        };
        let key = type_mangle_key(&fn_ty);
        let sym = format!("@__archx_fnv_any_{key}");
        if self.emitted_fn_any_thunks.contains(&key) {
            return Ok(sym);
        }
        self.emitted_fn_any_thunks.insert(key);
        self.mark_runtime_type(&Type::Any);
        self.used_any_rt = true;
        self.used_type_fail = true;

        // A signature whose values cannot be represented in `%ArchxAny` (structs, enums,
        // Result, raw pointers) still has a perfectly good statically typed `Fn[...]` value;
        // its dynamic-call stub traps cleanly instead of failing the whole compilation.
        let boxable = params.iter().all(fn_type_boxable) && fn_type_boxable(ret);
        if !boxable {
            let msg = self
                .strings
                .intern("this function signature cannot be called through dynamic `any`");
            let msg_len = "this function signature cannot be called through dynamic `any`".len();
            let mut f = String::new();
            let cfi_suffix = self.cfi_define_suffix("archx.fn.any");
            let _ = writeln!(
                f,
                "define internal fastcc %ArchxAny {sym}(ptr %env, i64 %argc, ptr %args) {{{cfi_suffix}"
            );
            let _ = writeln!(f, "entry:");
            if self.is_compat() {
                self.used_exception_rt = true;
                let _ = writeln!(
                    f,
                    "  call fastcc void @archx_exc_raise_cstr(i64 {}, ptr {msg}, i64 {msg_len})",
                    crate::exceptions::TYPE_ERROR
                );
                let _ = writeln!(f, "  ret %ArchxAny zeroinitializer");
            } else {
                let _ = writeln!(
                    f,
                    "  call fastcc void @archx_any_fail_static(i64 {}, ptr {msg}, i64 {msg_len})",
                    super::runtime_any_err::KIND_TYPE
                );
                let _ = writeln!(f, "  unreachable");
            }
            let _ = writeln!(f, "}}\n");
            self.extra_helpers.push_str(&f);
            return Ok(sym);
        }

        let saved = self.helper_begin();
        let saved_in_thunk = self.in_runtime_thunk;
        self.in_runtime_thunk = true;
        let span = Span::new(1, 1);
        let mut body = String::new();
        let n = params.len();
        let ok_lbl = self.fresh_label("fv.arity.ok");
        let bad_lbl = self.fresh_label("fv.arity.bad");
        let arity = self.next_tmp();
        let _ = writeln!(body, "  {arity} = icmp eq i64 %argc, {n}");
        self.emit_cond_br(&arity, &ok_lbl, &bad_lbl, &mut body);
        self.start_block(&bad_lbl, &mut body);
        let arity_msg = format!(
            "function expects {n} argument{}",
            if n == 1 { "" } else { "s" }
        );
        let msg = self.strings.intern(&arity_msg);
        let msg_len = arity_msg.len();
        if self.is_compat() {
            self.used_exception_rt = true;
            let _ = writeln!(
                body,
                "  call fastcc void @archx_exc_raise_cstr(i64 {}, ptr {msg}, i64 {msg_len})",
                crate::exceptions::TYPE_ERROR
            );
            let _ = writeln!(body, "  ret %ArchxAny zeroinitializer");
        } else {
            let _ = writeln!(
                body,
                "  call fastcc void @archx_any_fail_static(i64 {}, ptr {msg}, i64 {msg_len})",
                super::runtime_any_err::KIND_TYPE
            );
            let _ = writeln!(body, "  unreachable");
        }
        self.start_block(&ok_lbl, &mut body);

        let hdr = fn_header_ir();
        let fnp = self.next_tmp();
        let _ = writeln!(
            body,
            "  {fnp} = getelementptr inbounds {hdr}, ptr %env, i32 0, i32 1"
        );
        let fnv = self.next_tmp();
        let _ = writeln!(body, "  {fnv} = load ptr, ptr {fnp}, align 8");
        let fn_tid = Self::cfi_type_id(&fn_ty);
        self.emit_cfi_guard(&fnv, &fn_tid, &mut body);

        let mut args_ir: Vec<(Type, String)> = Vec::with_capacity(n);
        for (i, pty) in params.iter().enumerate() {
            let ap = self.next_tmp();
            let _ = writeln!(
                body,
                "  {ap} = getelementptr inbounds %ArchxAny, ptr %args, i64 {i}"
            );
            let av = self.next_tmp();
            let _ = writeln!(body, "  {av} = load %ArchxAny, ptr {ap}, align 8");
            if *pty == Type::Any {
                args_ir.push((Type::Any, av));
            } else {
                let unboxed = self.emit_unbox_any(pty, &av, span, &mut body)?;
                args_ir.push((pty.clone(), unboxed));
            }
        }

        let ret_ir = ir_ret_type(if *ret == Type::Void { None } else { Some(ret) });
        let call_result = if *ret == Type::Void {
            let mut c = format!("  call fastcc void {fnv}(ptr %env");
            for (ty, v) in &args_ir {
                let _ = write!(c, ", {} {}", ir_type(ty), v);
            }
            c.push_str(")\n");
            body.push_str(&c);
            None
        } else {
            let res = self.next_tmp();
            let mut c = format!("  {res} = call fastcc {ret_ir} {fnv}(ptr %env");
            for (ty, v) in &args_ir {
                let _ = write!(c, ", {} {}", ir_type(ty), v);
            }
            c.push_str(")\n");
            body.push_str(&c);
            Some(res)
        };

        // Drop the temporary owned clones created by unboxing the arguments.
        for (ty, v) in &args_ir {
            if *ty != Type::Any && self.type_needs_drop(ty) {
                let v = v.clone();
                let ty = ty.clone();
                self.emit_drop_value(&ty, &v, &mut body);
            }
        }

        if self.is_compat() {
            self.used_exception_rt = true;
            let pp = self.next_tmp();
            let _ = writeln!(body, "  {pp} = load ptr, ptr @__archx_exc_pending, align 8");
            let isnull = self.next_tmp();
            let _ = writeln!(body, "  {isnull} = icmp eq ptr {pp}, null");
            let norm_lbl = self.fresh_label("fv.norm");
            let exc_lbl = self.fresh_label("fv.exc");
            self.emit_cond_br(&isnull, &norm_lbl, &exc_lbl, &mut body);
            self.start_block(&exc_lbl, &mut body);
            let _ = writeln!(body, "  ret %ArchxAny zeroinitializer");
            self.start_block(&norm_lbl, &mut body);
        }

        if *ret == Type::Void {
            let _ = writeln!(body, "  ret %ArchxAny zeroinitializer");
        } else if *ret == Type::Any {
            let res = call_result.expect("non-void result");
            let _ = writeln!(body, "  ret %ArchxAny {res}");
        } else {
            let res = call_result.expect("non-void result");
            if self.type_needs_drop(ret) {
                self.stmt_temps.push(TempDrop {
                    val: res.clone(),
                    ty: ret.clone(),
                });
            }
            let boxed = self.emit_box_any_owned(ret, &res, span, &mut body)?;
            let _ = writeln!(body, "  ret %ArchxAny {boxed}");
        }

        let helper_allocas = std::mem::take(&mut self.allocas);
        let mut f = String::new();
        let cfi_suffix = self.cfi_define_suffix("archx.fn.any");
        let _ = writeln!(
            f,
            "define internal fastcc %ArchxAny {sym}(ptr %env, i64 %argc, ptr %args) {{{cfi_suffix}"
        );
        let _ = writeln!(f, "entry:");
        f.push_str(&helper_allocas);
        f.push_str(&body);
        let _ = writeln!(f, "}}\n");
        self.extra_helpers.push_str(&f);
        self.in_runtime_thunk = saved_in_thunk;
        self.helper_end(saved);
        Ok(sym)
    }

    /// Returns (and lazily emits) the static closure environment for a named top-level function.
    pub(super) fn gen_named_fn_value(
        &mut self,
        name: &str,
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        let _ = out;
        let sig = self
            .sigs
            .get(name)
            .cloned()
            .ok_or_else(|| Diagnostic::new(format!("undefined function `{name}`"), span))?;
        if name == "main" {
            return Err(Diagnostic::new(
                "`main` cannot be used as a function value",
                span,
            ));
        }
        if sig.c_abi {
            return Err(Diagnostic::new(
                format!(
                    "`{name}` is an `extern \"C\"` function; raw C function pointers are not first-class `Fn[...]` values"
                ),
                span,
            ));
        }
        if sig.is_variadic() {
            return Err(Diagnostic::new(
                format!(
                    "`{name}` is variadic (`*args`/`**kwargs`) and cannot be used as a first-class `Fn[...]` value"
                ),
                span,
            ));
        }
        if sig.is_generator {
            return Err(Diagnostic::new(
                format!(
                    "generator function `{name}` cannot be used as a first-class function value yet; call it directly"
                ),
                span,
            ));
        }
        let ret = sig.ret.clone().unwrap_or(Type::Void);
        let fn_ty = Type::Fn {
            params: sig.params.clone(),
            ret: Box::new(ret.clone()),
        };
        let any_thunk = self.ensure_any_thunk_for_sig(&sig.params, &ret)?;

        let symbol = self
            .extern_symbols
            .get(name)
            .cloned()
            .unwrap_or_else(|| mangle(&self.module, name));
        let sig_key = type_mangle_key(&fn_ty);
        let key = format!(
            "named_{}_{}",
            sanitize_symbol(&symbol),
            sanitize_symbol(&sig_key)
        );
        let thunk_sym = format!("@__archx_fnv_thunk_{key}");
        let env_sym = format!("@__archx_fnv_env_{key}");
        let sig_id = fn_sig_id(&fn_ty).to_string();

        if !self.emitted_fn_static_envs.contains(&key) {
            self.emitted_fn_static_envs.insert(key.clone());

            // Typed thunk forwarding to the actual function symbol.
            let saved = self.helper_begin();
            let ret_is_void = ret == Type::Void;
            let ret_ir = ir_ret_type(if ret_is_void { None } else { Some(&ret) });
            let mut params_ir = vec!["ptr %env".to_string()];
            for (i, p) in sig.params.iter().enumerate() {
                params_ir.push(format!("{} %p{i}", ir_type(p)));
            }
            let mut body = String::new();
            let result_name = if ret_is_void {
                let mut call = format!("  call fastcc void {symbol}(");
                for (i, p) in sig.params.iter().enumerate() {
                    if i > 0 {
                        call.push_str(", ");
                    }
                    let _ = write!(call, "{} %p{i}", ir_type(p));
                }
                call.push_str(")\n");
                body.push_str(&call);
                let _ = writeln!(body, "  ret void");
                None
            } else {
                let r = self.next_tmp();
                let mut call = format!("  {r} = call fastcc {ret_ir} {symbol}(");
                for (i, p) in sig.params.iter().enumerate() {
                    if i > 0 {
                        call.push_str(", ");
                    }
                    let _ = write!(call, "{} %p{i}", ir_type(p));
                }
                call.push_str(")\n");
                body.push_str(&call);
                let _ = writeln!(body, "  ret {ret_ir} {r}");
                Some(r)
            };
            let _ = result_name;
            let mut f = String::new();
            let cfi_suffix = self.cfi_define_suffix(&Self::cfi_type_id(&fn_ty));
            let _ = writeln!(
                f,
                "define internal fastcc {ret_ir} {thunk_sym}({}) {{{cfi_suffix}",
                params_ir.join(", ")
            );
            let _ = writeln!(f, "entry:");
            f.push_str(&body);
            let _ = writeln!(f, "}}\n");
            self.extra_helpers.push_str(&f);
            self.helper_end(saved);

            let hdr = fn_header_ir();
            let _ = writeln!(
                self.extra_helpers,
                "{env_sym} = private constant {hdr} {{ i64 -1, ptr {thunk_sym}, ptr {any_thunk}, ptr null, i64 {sig_id} }}"
            );
        }
        Ok((fn_ty, env_sym))
    }

    /// Emits the thunks/destructor/static environment for one lifted lambda (idempotent).
    pub(super) fn ensure_closure_support(
        &mut self,
        func: &str,
        capture_types: &[Type],
        capture_cells: &[bool],
        params: &[Type],
        ret: &Type,
        self_param: bool,
    ) -> Result<ClosureSupport> {
        let key = sanitize_symbol(func);
        let thunk = format!("@__archx_fnv_thunk_{key}");
        let drop_sym = format!("@__archx_fnv_drop_{key}");
        let env_symbol = format!("@__archx_fnv_env_{key}");
        let env_ir = fn_env_ir(capture_types, capture_cells);
        let any_thunk = self.ensure_any_thunk_for_sig(params, ret)?;
        let fn_ty = Type::Fn {
            params: params.to_vec(),
            ret: Box::new(ret.clone()),
        };
        let sig_id = fn_sig_id(&fn_ty).to_string();
        if self.emitted_closures.contains(&key) {
            return Ok(ClosureSupport {
                thunk,
                any_thunk,
                drop_fn: if capture_types.is_empty() {
                    None
                } else {
                    Some(drop_sym)
                },
                env_symbol,
                env_ir,
                sig_id,
            });
        }
        self.emitted_closures.insert(key.clone());
        let body_symbol = mangle(&self.module, func);
        let hdr = fn_header_ir();
        let ret_void = *ret == Type::Void;
        let ret_ir = ir_ret_type(if ret_void { None } else { Some(ret) });

        // Typed thunk: unpack captures from the environment and forward to the lifted body.
        let saved = self.helper_begin();
        let mut body = String::new();
        let mut cap_vals = Vec::with_capacity(capture_types.len());
        for (i, cty) in capture_types.iter().enumerate() {
            let gp = self.next_tmp();
            let _ = writeln!(
                body,
                "  {gp} = getelementptr inbounds {env_ir}, ptr %env, i32 0, i32 {}",
                5 + i
            );
            if capture_cells.get(i).copied().unwrap_or(false) {
                // Shared mutable-capture cell: load the current T value out of the cell and pass
                // it as a borrowed leading capture argument.
                let cell = self.next_tmp();
                let _ = writeln!(body, "  {cell} = load ptr, ptr {gp}, align 8");
                let lv = self.emit_cell_load_value(cty, &cell, &mut body);
                cap_vals.push(lv);
            } else {
                let lv = self.next_tmp();
                let _ = writeln!(
                    body,
                    "  {lv} = load {}, ptr {gp}, align {}",
                    ir_type(cty),
                    ir_align(cty)
                );
                cap_vals.push(lv);
            }
        }
        let all_types: Vec<Type> = if self_param {
            std::iter::once(Type::Fn {
                params: params.to_vec(),
                ret: Box::new(ret.clone()),
            })
            .chain(capture_types.iter().cloned())
            .chain(params.iter().cloned())
            .collect()
        } else {
            capture_types
                .iter()
                .cloned()
                .chain(params.iter().cloned())
                .collect()
        };
        let all_vals: Vec<String> = if self_param {
            std::iter::once("%env".to_string())
                .chain(cap_vals.iter().cloned())
                .chain((0..params.len()).map(|i| format!("%p{i}")))
                .collect()
        } else {
            cap_vals
                .iter()
                .cloned()
                .chain((0..params.len()).map(|i| format!("%p{i}")))
                .collect()
        };
        let mut call = String::new();
        let res_name = if ret_void {
            let _ = write!(call, "  call fastcc void {body_symbol}(");
            None
        } else {
            let r = self.next_tmp();
            let _ = write!(call, "  {r} = call fastcc {ret_ir} {body_symbol}(");
            Some(r)
        };
        for (i, (t, v)) in all_types.iter().zip(all_vals.iter()).enumerate() {
            if i > 0 {
                call.push_str(", ");
            }
            let _ = write!(call, "{} {}", ir_type(t), v);
        }
        call.push_str(")\n");
        body.push_str(&call);
        if ret_void {
            let _ = writeln!(body, "  ret void");
        } else if let Some(r) = res_name {
            let _ = writeln!(body, "  ret {ret_ir} {r}");
        }
        let mut params_ir = vec!["ptr %env".to_string()];
        for (i, p) in params.iter().enumerate() {
            params_ir.push(format!("{} %p{i}", ir_type(p)));
        }
        let mut f = String::new();
        let cfi_suffix = self.cfi_define_suffix(&Self::cfi_type_id(&fn_ty));
        let _ = writeln!(
            f,
            "define internal fastcc {ret_ir} {thunk}({}) {{{cfi_suffix}",
            params_ir.join(", ")
        );
        let _ = writeln!(f, "entry:");
        let helper_allocas = std::mem::take(&mut self.allocas);
        f.push_str(&helper_allocas);
        f.push_str(&body);
        let _ = writeln!(f, "}}\n");
        self.helper_end(saved);
        self.extra_helpers.push_str(&f);

        if capture_types.is_empty() {
            let _ = writeln!(
                self.extra_helpers,
                "{env_symbol} = private constant {hdr} {{ i64 -1, ptr {thunk}, ptr {any_thunk}, ptr null, i64 {sig_id} }}"
            );
            return Ok(ClosureSupport {
                thunk,
                any_thunk,
                drop_fn: None,
                env_symbol,
                env_ir,
                sig_id,
            });
        }

        // Destructor for heap environments: drop owned captures, then free the object.
        self.used_free = true;
        let saved = self.helper_begin();
        let mut dbody = String::new();
        for (i, cty) in capture_types.iter().enumerate() {
            let gp = self.next_tmp();
            let _ = writeln!(
                dbody,
                "  {gp} = getelementptr inbounds {env_ir}, ptr %env, i32 0, i32 {}",
                5 + i
            );
            if capture_cells.get(i).copied().unwrap_or(false) {
                let cell = self.next_tmp();
                let _ = writeln!(dbody, "  {cell} = load ptr, ptr {gp}, align 8");
                self.emit_cell_release(cty, &cell, &mut dbody);
                continue;
            }
            if !self.type_needs_drop(cty) {
                continue;
            }
            let lv = self.next_tmp();
            let _ = writeln!(
                dbody,
                "  {lv} = load {}, ptr {gp}, align {}",
                ir_type(cty),
                ir_align(cty)
            );
            self.emit_drop_value(cty, &lv, &mut dbody);
        }
        let _ = writeln!(dbody, "  call void @free(ptr %env)");
        let _ = writeln!(dbody, "  ret void");
        let dalloca = std::mem::take(&mut self.allocas);
        let mut df = String::new();
        let cfi_suffix = self.cfi_define_suffix("archx.fn.drop");
        let _ = writeln!(
            df,
            "define internal fastcc void {drop_sym}(ptr %env) {{{cfi_suffix}"
        );
        let _ = writeln!(df, "entry:");
        df.push_str(&dalloca);
        df.push_str(&dbody);
        let _ = writeln!(df, "}}\n");
        self.helper_end(saved);
        self.extra_helpers.push_str(&df);

        Ok(ClosureSupport {
            thunk,
            any_thunk,
            drop_fn: Some(drop_sym),
            env_symbol,
            env_ir,
            sig_id,
        })
    }

    /// Evaluates a lowered `ExprKind::Closure`: allocates/uses a static environment and stores
    /// cloned captures into it.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn gen_closure_value(
        &mut self,
        func: &str,
        captures: &[Expr],
        capture_types: &[Type],
        capture_cells: &[bool],
        params: &[Type],
        ret: &Type,
        self_param: bool,
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if captures.len() != capture_types.len()
            || (!capture_cells.is_empty() && capture_cells.len() != capture_types.len())
        {
            return Err(Diagnostic::new(
                "internal error: closure capture/type count mismatch",
                span,
            ));
        }
        let support = self.ensure_closure_support(
            func,
            capture_types,
            capture_cells,
            params,
            ret,
            self_param,
        )?;
        let fn_ty = Type::Fn {
            params: params.to_vec(),
            ret: Box::new(ret.clone()),
        };
        self.mark_runtime_type(&fn_ty);
        if captures.is_empty() {
            return Ok((fn_ty, support.env_symbol));
        }

        enum CapturePlan {
            Value { ty: Type, val: String, drops: bool },
            Cell { ty: Type, cell: String },
        }
        // Evaluate and clone owns for every capture first (so capture evaluation order is
        // source order and an exception/type error cannot leak a partially built environment).
        // A cell capture has no value side effect: it shares the existing heap cell by adding a
        // reference when the environment is built.
        let mut plans: Vec<CapturePlan> = Vec::with_capacity(captures.len());
        for (i, (expr, cty)) in captures.iter().zip(capture_types.iter()).enumerate() {
            if capture_cells.get(i).copied().unwrap_or(false) {
                let ExprKind::Var(name) = &expr.kind else {
                    return Err(Diagnostic::new(
                        "internal error: cell capture expression is not a variable",
                        expr.span,
                    ));
                };
                let Some(slot) = self.cell_slots.get(name).cloned() else {
                    return Err(Diagnostic::new(
                        format!("internal error: mutable capture `{name}` has no cell"),
                        expr.span,
                    ));
                };
                plans.push(CapturePlan::Cell {
                    ty: cty.clone(),
                    cell: slot.cell,
                });
                continue;
            }
            let (ty, raw) = self.eval_expr_typed(expr, Some(cty), out)?;
            let coerced = if ty == *cty {
                raw
            } else if ty == Type::Any {
                self.emit_unbox_any(cty, &raw, expr.span, out)?
            } else if *cty == Type::Int && ty == Type::BigInt {
                self.emit_bigint_narrow(&raw, out)
            } else if *cty == Type::BigInt && ty == Type::Int {
                self.used_bigint = true;
                self.emit_bigint_pack_i64(&raw, out)
            } else {
                return Err(Diagnostic::new(
                    format!(
                        "closure capture expects `{}`, found `{}`",
                        cty.name(),
                        ty.name()
                    ),
                    expr.span,
                ));
            };
            let drops = self.type_needs_drop(cty);
            let val = if drops {
                let cloned = self.emit_clone_value(cty, &coerced, out);
                self.stmt_temps.push(TempDrop {
                    val: cloned.clone(),
                    ty: cty.clone(),
                });
                cloned
            } else {
                coerced
            };
            plans.push(CapturePlan::Value {
                ty: cty.clone(),
                val,
                drops,
            });
        }

        let env_ir = support.env_ir.clone();
        let gep = self.next_tmp();
        let _ = writeln!(
            out,
            "  {gep} = getelementptr inbounds {env_ir}, ptr null, i32 1"
        );
        let sz = self.next_tmp();
        let _ = writeln!(out, "  {sz} = ptrtoint ptr {gep} to i64");
        let envp = self.emit_checked_malloc(&sz, out);
        let hdr = fn_header_ir();
        let rc = self.next_tmp();
        let _ = writeln!(
            out,
            "  {rc} = getelementptr inbounds {hdr}, ptr {envp}, i32 0, i32 0"
        );
        let _ = writeln!(out, "  store i64 1, ptr {rc}, align 8");
        let fnp = self.next_tmp();
        let _ = writeln!(
            out,
            "  {fnp} = getelementptr inbounds {hdr}, ptr {envp}, i32 0, i32 1"
        );
        let _ = writeln!(out, "  store ptr {}, ptr {fnp}, align 8", support.thunk);
        let anyp = self.next_tmp();
        let _ = writeln!(
            out,
            "  {anyp} = getelementptr inbounds {hdr}, ptr {envp}, i32 0, i32 2"
        );
        let _ = writeln!(out, "  store ptr {}, ptr {anyp}, align 8", support.any_thunk);
        let dropv = support.drop_fn.clone().unwrap_or_else(|| "null".to_string());
        let dpp = self.next_tmp();
        let _ = writeln!(
            out,
            "  {dpp} = getelementptr inbounds {hdr}, ptr {envp}, i32 0, i32 3"
        );
        let _ = writeln!(out, "  store ptr {dropv}, ptr {dpp}, align 8");
        let sigp = self.next_tmp();
        let _ = writeln!(
            out,
            "  {sigp} = getelementptr inbounds {hdr}, ptr {envp}, i32 0, i32 4"
        );
        let _ = writeln!(
            out,
            "  store i64 {}, ptr {sigp}, align 8",
            support.sig_id
        );
        for (i, plan) in plans.iter().enumerate() {
            let gp = self.next_tmp();
            let _ = writeln!(
                out,
                "  {gp} = getelementptr inbounds {env_ir}, ptr {envp}, i32 0, i32 {}",
                5 + i
            );
            match plan {
                CapturePlan::Value { ty, val, drops } => {
                    let _ = writeln!(
                        out,
                        "  store {} {val}, ptr {gp}, align {}",
                        ir_type(ty),
                        ir_align(ty)
                    );
                    if *drops {
                        self.claim_stmt_temp(val);
                    }
                }
                CapturePlan::Cell { ty, cell } => {
                    let _ = writeln!(out, "  store ptr {cell}, ptr {gp}, align 8");
                    self.emit_cell_addref(ty, cell, out);
                }
            }
        }
        self.stmt_temps.push(TempDrop {
            val: envp.clone(),
            ty: fn_ty.clone(),
        });
        Ok((fn_ty, envp))
    }

    fn coerce_fn_arg(
        &mut self,
        expected: &Type,
        arg: &Expr,
        what: &str,
        idx: usize,
        out: &mut String,
    ) -> Result<String> {
        if *expected == Type::Any {
            return self.eval_expr_as_any(arg, out);
        }
        let (ty, val) = self.eval_expr_typed(arg, Some(expected), out)?;
        if ty == *expected {
            Ok(val)
        } else if ty == Type::Any {
            self.emit_unbox_any(expected, &val, arg.span, out)
        } else if *expected == Type::Int && ty == Type::BigInt {
            Ok(self.emit_bigint_narrow(&val, out))
        } else if *expected == Type::BigInt && ty == Type::Int {
            self.used_bigint = true;
            Ok(self.emit_bigint_pack_i64(&val, out))
        } else {
            Err(Diagnostic::new(
                format!(
                    "argument {} of {what} expects `{}`, found `{}`",
                    idx + 1,
                    expected.name(),
                    ty.name()
                ),
                arg.span,
            ))
        }
    }

    /// Statically typed indirect call through a `Type::Fn` environment pointer.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn emit_fn_indirect_call(
        &mut self,
        params: &[Type],
        ret: &Type,
        env_val: &str,
        args: &[Expr],
        span: Span,
        what: &str,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if args.len() != params.len() {
            return Err(Diagnostic::new(
                format!(
                    "{what} expects {} argument{}, found {}",
                    params.len(),
                    if params.len() == 1 { "" } else { "s" },
                    args.len()
                ),
                span,
            ));
        }
        let mut arg_vals: Vec<(Type, String)> = Vec::with_capacity(params.len());
        for (i, (pty, arg)) in params.iter().zip(args.iter()).enumerate() {
            let v = self.coerce_fn_arg(pty, arg, what, i, out)?;
            arg_vals.push((pty.clone(), v));
        }
        let hdr = fn_header_ir();
        let fnp = self.next_tmp();
        let _ = writeln!(
            out,
            "  {fnp} = getelementptr inbounds {hdr}, ptr {env_val}, i32 0, i32 1"
        );
        let fnv = self.next_tmp();
        let _ = writeln!(out, "  {fnv} = load ptr, ptr {fnp}, align 8");
        let fn_ty = Type::Fn {
            params: params.to_vec(),
            ret: Box::new(ret.clone()),
        };
        let cfi_tid = Self::cfi_type_id(&fn_ty);
        self.emit_cfi_guard(&fnv, &cfi_tid, out);
        if *ret == Type::Void {
            let mut call = format!("  call fastcc void {fnv}(ptr {env_val}");
            for (ty, v) in &arg_vals {
                let _ = write!(call, ", {} {}", ir_type(ty), v);
            }
            call.push_str(")\n");
            out.push_str(&call);
            self.emit_exc_check(span.line, out);
            return Ok((Type::Void, String::new()));
        }
        let ret_ir = ir_type(ret);
        let reg = self.next_tmp();
        let mut call = format!("  {reg} = call fastcc {ret_ir} {fnv}(ptr {env_val}");
        for (ty, v) in &arg_vals {
            let _ = write!(call, ", {} {}", ir_type(ty), v);
        }
        call.push_str(")\n");
        out.push_str(&call);
        self.emit_exc_check(span.line, out);
        if self.type_needs_drop(ret) {
            self.stmt_temps.push(TempDrop {
                val: reg.clone(),
                ty: ret.clone(),
            });
        }
        Ok((ret.clone(), reg))
    }

    /// Dynamic call through a compat `any` that holds a function value (tag 9).
    pub(super) fn emit_any_dynamic_call(
        &mut self,
        callee_val: &str,
        args: &[Expr],
        span: Span,
        what: &str,
        out: &mut String,
    ) -> Result<(Type, String)> {
        self.mark_runtime_type(&Type::Any);
        self.used_any_rt = true;
        self.used_type_fail = true;
        let tag = self.next_tmp();
        let _ = writeln!(out, "  {tag} = extractvalue %ArchxAny {callee_val}, 0");
        let ok = self.next_tmp();
        let _ = writeln!(out, "  {ok} = icmp eq i64 {tag}, 9");
        self.emit_type_guard(
            &ok,
            &format!("{what} is not callable (expected a function value)"),
            span,
            out,
        );
        let w1 = self.next_tmp();
        let _ = writeln!(out, "  {w1} = extractvalue %ArchxAny {callee_val}, 1");
        let envp = self.next_tmp();
        let _ = writeln!(out, "  {envp} = inttoptr i64 {w1} to ptr");
        let hdr = fn_header_ir();
        let ap = self.next_tmp();
        let _ = writeln!(
            out,
            "  {ap} = getelementptr inbounds {hdr}, ptr {envp}, i32 0, i32 2"
        );
        let any_thunk = self.next_tmp();
        let _ = writeln!(out, "  {any_thunk} = load ptr, ptr {ap}, align 8");
        self.emit_cfi_guard(&any_thunk, "archx.fn.any", out);

        let n = args.len();
        let args_ptr = if n > 0 {
            let slot = self.next_slot("fargs");
            let _ = writeln!(self.allocas, "  {slot} = alloca [{n} x %ArchxAny], align 8");
            for (i, arg) in args.iter().enumerate() {
                let av = self.eval_expr_as_any(arg, out)?;
                let ep = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {ep} = getelementptr inbounds %ArchxAny, ptr {slot}, i64 {i}"
                );
                let _ = writeln!(out, "  store %ArchxAny {av}, ptr {ep}, align 8");
            }
            slot
        } else {
            "null".to_string()
        };
        self.emit_any_loc(span, out);
        let res = self.next_tmp();
        let _ = writeln!(
            out,
            "  {res} = call fastcc %ArchxAny {any_thunk}(ptr {envp}, i64 {n}, ptr {args_ptr})"
        );
        self.emit_exc_check(span.line, out);
        self.stmt_temps.push(TempDrop {
            val: res.clone(),
            ty: Type::Any,
        });
        Ok((Type::Any, res))
    }

    /// Dispatch a call whose callee is a first-class value (`Fn` or dynamic `any`).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn emit_fn_call_value(
        &mut self,
        callee_ty: &Type,
        callee_val: &str,
        args: &[Expr],
        span: Span,
        what: &str,
        out: &mut String,
    ) -> Result<(Type, String)> {
        match callee_ty {
            Type::Fn { params, ret } => {
                self.emit_fn_indirect_call(params, ret, callee_val, args, span, what, out)
            }
            Type::Any => self.emit_any_dynamic_call(callee_val, args, span, what, out),
            other => Err(Diagnostic::new(
                format!(
                    "{what} is not callable: a value of type `{}` is not a function",
                    other.name()
                ),
                span,
            )),
        }
    }
}
