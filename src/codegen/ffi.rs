//! AX-044: C FFI support — C ABI type mapping, argument/return lowering for `extern "C"`
//! calls, and the on-demand string conversion runtime (`str` <-> `cstr`).
//!
//! The C ABI boundary is deliberately narrow: `int` maps to `i32`, `float` to `double`, `bool`
//! to `i1`, `cstr`/`ptr` to `ptr`, and a struct to its `%ArchxStruct_*` by value (C mirrors it
//! with `int64_t` fields). Archx's own `i64` `int` is truncated to `i32` at the call and
//! sign-extended on return. Everything else is rejected by [`validate_extern_type`] with `E0301`.

use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;

use crate::ast::*;
use crate::diag::{Diagnostic, Result, Span};
use crate::target::{Arch, Os, Target};

use super::*;

/// How clang lowers a struct argument/return for the host's C ABI. Archx emits IR directly, so
/// it must reproduce clang's front-end coercion: C structs are not passed as LLVM aggregates
/// verbatim. The shapes we support are flat structs whose fields are all `int` (`int64_t` in C),
/// whose LLVM layout (`%ArchxStruct_*` of `i64`s) already matches the C layout exactly.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum StructAbi {
    /// x86-64 System V (Linux, macOS): up to two eightbytes in registers (`i64`), larger structs
    /// by hidden pointer with `byval`; returns up to 16 bytes in registers (`i64` / `{i64,i64}`).
    SysVx64,
    /// Windows x64: an 8-byte struct in one register (`i64`), larger ones by pointer; returns
    /// larger than 8 bytes through a hidden `sret` pointer.
    MsX64,
    /// AArch64 AAPCS (Linux, macOS): up to two eightbytes in `[N x i64]`; larger structs by
    /// pointer; returns larger than 16 bytes through `sret`.
    Aapcs64,
}

pub(super) fn struct_abi_for(target: Target) -> Option<StructAbi> {
    match (target.arch, target.os) {
        (Arch::X86_64, Os::Linux) | (Arch::X86_64, Os::Macos) => Some(StructAbi::SysVx64),
        (Arch::X86_64, Os::Windows) => Some(StructAbi::MsX64),
        (Arch::Aarch64, Os::Linux) | (Arch::Aarch64, Os::Macos) => Some(StructAbi::Aapcs64),
        _ => None,
    }
}

/// Checks that `ty` is representable in the C ABI of an `extern "C"` declaration or a C-callable
/// library export. Scalar types are always fine; a struct is fine when it is a non-empty flat
/// struct of `int` fields (mirroring C `int64_t`) and the host C ABI is one we know how to lower.
/// Returns the human-readable reason when it is not.
pub(super) fn c_abi_type_problem(
    ty: &Type,
    structs: &HashMap<String, Vec<Param>>,
    target: Target,
) -> Option<String> {
    let mut visiting = HashSet::new();
    validate_c_type(ty, structs, target, &mut visiting).err()
}

fn validate_c_type(
    ty: &Type,
    structs: &HashMap<String, Vec<Param>>,
    target: Target,
    visiting: &mut HashSet<String>,
) -> std::result::Result<(), String> {
    match ty {
        Type::Int | Type::Float | Type::Bool | Type::Ptr | Type::CStr => Ok(()),
        Type::Struct(name) => {
            let Some(fields) = structs.get(name) else {
                return Err(format!(
                    "unknown struct `{name}` in an `extern \"C\"` declaration"
                ));
            };
            if fields.is_empty() {
                return Err(format!(
                    "empty struct `{name}` cannot cross the C ABI (C structs need at least one field)"
                ));
            }
            if struct_abi_for(target).is_none() {
                return Err(format!(
                    "struct-by-value FFI (`{name}`) is not supported on target `{}`",
                    target.name()
                ));
            }
            if !visiting.insert(name.clone()) {
                return Err(format!(
                    "recursive struct `{name}` cannot be passed by value across the C ABI"
                ));
            }
            for field in fields {
                if field.ty != Type::Int {
                    return Err(format!(
                        "struct `{name}` field `{}` has type `{}`; a struct crossing the C ABI must have only `int` fields (C `int64_t`)",
                        field.name,
                        field.ty.name()
                    ));
                }
            }
            visiting.remove(name);
            Ok(())
        }
        other => Err(format!(
            "`{}` is not representable across the C ABI of an `extern \"C\"` declaration; use `int`, `float`, `bool`, `cstr`, `ptr`, or a struct of `int` fields",
            other.name()
        )),
    }
}

/// Validates that `ty` is representable in the C ABI of an `extern "C"` declaration. `void` is
/// only meaningful as a return type and is handled by the caller before validation.
pub(super) fn validate_extern_type(
    ty: &Type,
    structs: &HashMap<String, Vec<Param>>,
    span: Span,
    target: Target,
) -> Result<()> {
    match c_abi_type_problem(ty, structs, target) {
        None => Ok(()),
        Some(reason) => Err(Diagnostic::new(format!("E0301: {reason}"), span)),
    }
}

pub(super) fn struct_field_count(name: &str, structs: &HashMap<String, Vec<Param>>) -> usize {
    structs.get(name).map_or(0, Vec::len)
}

/// The LLVM type a C-ABI scalar of `ty` crosses the boundary as. Validated before lowering, so
/// the catch-all arm is unreachable in practice.
pub(super) fn c_abi_value_ir(ty: &Type) -> String {
    match ty {
        Type::Int => "i32".to_string(),
        Type::Float => "double".to_string(),
        Type::Bool => "i1".to_string(),
        Type::Ptr | Type::CStr => "ptr".to_string(),
        other => ir_type(other),
    }
}

/// The parameter declarations of one Archx parameter in a C-ABI signature. A scalar maps to
/// one entry; a struct may expand to two register scalars or to one indirect pointer parameter.
pub(super) fn c_abi_param_decls(
    ty: &Type,
    structs: &HashMap<String, Vec<Param>>,
    target: Target,
) -> Vec<String> {
    match ty {
        Type::Bool => vec!["i1 zeroext".to_string()],
        Type::Struct(name) => {
            let n = struct_field_count(name, structs);
            match struct_abi_for(target) {
                Some(StructAbi::SysVx64) => {
                    if n <= 2 {
                        vec!["i64".to_string(); n]
                    } else {
                        vec![format!("ptr byval(%ArchxStruct_{name}) align 8")]
                    }
                }
                Some(StructAbi::MsX64) => {
                    if n == 1 {
                        vec!["i64".to_string()]
                    } else {
                        vec!["ptr".to_string()]
                    }
                }
                Some(StructAbi::Aapcs64) => {
                    if n <= 2 {
                        vec![format!("[{n} x i64]")]
                    } else {
                        vec!["ptr".to_string()]
                    }
                }
                None => vec!["ptr".to_string()],
            }
        }
        other => vec![c_abi_value_ir(other)],
    }
}

/// The return type spelling for a C-ABI declaration/call and, for a large struct return, the
/// hidden `sret` parameter attribute that precedes the real parameters.
pub(super) fn c_abi_return(
    ret: Option<&Type>,
    structs: &HashMap<String, Vec<Param>>,
    target: Target,
) -> (String, Option<String>) {
    match ret {
        None | Some(Type::Void) => ("void".to_string(), None),
        Some(Type::Bool) => ("zeroext i1".to_string(), None),
        Some(Type::Int) => ("i32".to_string(), None),
        Some(Type::Float) => ("double".to_string(), None),
        Some(Type::Ptr) | Some(Type::CStr) => ("ptr".to_string(), None),
        Some(Type::Struct(name)) => {
            let n = struct_field_count(name, structs);
            match struct_abi_for(target) {
                Some(StructAbi::SysVx64) => {
                    if n == 1 {
                        ("i64".to_string(), None)
                    } else if n == 2 {
                        ("{ i64, i64 }".to_string(), None)
                    } else {
                        (
                            "void".to_string(),
                            Some(format!("ptr sret(%ArchxStruct_{name}) align 8")),
                        )
                    }
                }
                Some(StructAbi::MsX64) => {
                    if n == 1 {
                        ("i64".to_string(), None)
                    } else {
                        (
                            "void".to_string(),
                            Some(format!("ptr sret(%ArchxStruct_{name}) align 8")),
                        )
                    }
                }
                Some(StructAbi::Aapcs64) => {
                    if n == 1 {
                        ("i64".to_string(), None)
                    } else if n == 2 {
                        ("[2 x i64]".to_string(), None)
                    } else {
                        (
                            "void".to_string(),
                            Some(format!("ptr sret(%ArchxStruct_{name}) align 8")),
                        )
                    }
                }
                None => ("void".to_string(), None),
            }
        }
        Some(other) => (c_abi_value_ir(other), None),
    }
}

impl Codegen {
    /// Lowers a call to an `extern "C"` function (AX-044): evaluates arguments, converts at the
    /// boundary (`str` -> temporary `cstr`, `i64` -> `i32`, `int` -> `double`), emits a default
    /// calling-convention call (never `fastcc`), frees borrowed `cstr` temporaries after the
    /// call, and widens the C return value back to the Archx representation.
    pub(super) fn emit_c_abi_call(
        &mut self,
        name: &str,
        sig: &FuncSig,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        let symbol = self
            .extern_symbols
            .get(name)
            .cloned()
            .unwrap_or_else(|| format!("@{name}"));
        let mut call_args: Vec<String> = Vec::with_capacity(args.len());
        let mut borrowed_cstrs: Vec<String> = Vec::new();

        for (i, arg) in args.iter().enumerate() {
            let pty = &sig.params[i];
            match pty {
                Type::CStr => {
                    let (ty, val) = self.eval_expr(arg, out)?;
                    match ty {
                        Type::CStr => call_args.push(format!("ptr {val}")),
                        Type::Str => {
                            self.used_cstr_from_str = true;
                            let ptr = self.next_tmp();
                            let _ = writeln!(
                                out,
                                "  {ptr} = call fastcc ptr @archx_cstr_from_str(%ArchxStr {val})"
                            );
                            if !sig.param_owned.get(i).copied().unwrap_or(false) {
                                borrowed_cstrs.push(ptr.clone());
                            }
                            call_args.push(format!("ptr {ptr}"));
                        }
                        other => {
                            return Err(Diagnostic::new(
                                format!(
                                    "argument {} of `{name}` expects `cstr`, found `{}`",
                                    i + 1,
                                    other.name()
                                ),
                                arg.span,
                            ))
                        }
                    }
                }
                Type::Int => {
                    let (ty, val) = self.eval_expr_typed(arg, Some(&Type::Int), out)?;
                    let wide = match ty {
                        Type::Int => val,
                        Type::BigInt => self.emit_bigint_narrow(&val, out),
                        Type::Any => self.emit_unbox_any(&Type::Int, &val, arg.span, out)?,
                        other => {
                            return Err(Diagnostic::new(
                                format!(
                                    "argument {} of `{name}` expects `int`, found `{}`",
                                    i + 1,
                                    other.name()
                                ),
                                arg.span,
                            ))
                        }
                    };
                    let narrow = self.next_tmp();
                    let _ = writeln!(out, "  {narrow} = trunc i64 {wide} to i32");
                    call_args.push(format!("i32 {narrow}"));
                }
                Type::Float => {
                    let (ty, val) = self.eval_expr_typed(arg, Some(&Type::Float), out)?;
                    match ty {
                        Type::Float => call_args.push(format!("double {val}")),
                        Type::Int => {
                            let d = self.next_tmp();
                            let _ = writeln!(out, "  {d} = sitofp i64 {val} to double");
                            call_args.push(format!("double {d}"));
                        }
                        Type::BigInt => {
                            let narrow = self.emit_bigint_narrow(&val, out);
                            let d = self.next_tmp();
                            let _ = writeln!(out, "  {d} = sitofp i64 {narrow} to double");
                            call_args.push(format!("double {d}"));
                        }
                        Type::Any => {
                            let unboxed =
                                self.emit_unbox_any(&Type::Float, &val, arg.span, out)?;
                            call_args.push(format!("double {unboxed}"));
                        }
                        other => {
                            return Err(Diagnostic::new(
                                format!(
                                    "argument {} of `{name}` expects `float`, found `{}`",
                                    i + 1,
                                    other.name()
                                ),
                                arg.span,
                            ))
                        }
                    }
                }
                Type::Bool => {
                    let (ty, val) = self.eval_expr_typed(arg, Some(&Type::Bool), out)?;
                    if ty != Type::Bool {
                        return Err(Diagnostic::new(
                            format!(
                                "argument {} of `{name}` expects `bool`, found `{}`",
                                i + 1,
                                ty.name()
                            ),
                            arg.span,
                        ));
                    }
                    call_args.push(format!("i1 zeroext {val}"));
                }
                Type::Ptr => {
                    let (ty, val) = self.eval_expr_typed(arg, Some(pty), out)?;
                    if ty != *pty {
                        return Err(Diagnostic::new(
                            format!(
                                "argument {} of `{name}` expects `{}`, found `{}`",
                                i + 1,
                                pty.name(),
                                ty.name()
                            ),
                            arg.span,
                        ));
                    }
                    call_args.push(format!("ptr {val}"));
                }
                Type::Struct(sname) => {
                    let (ty, val) = self.eval_expr_typed(arg, Some(pty), out)?;
                    if ty != *pty {
                        return Err(Diagnostic::new(
                            format!(
                                "argument {} of `{name}` expects `{}`, found `{}`",
                                i + 1,
                                pty.name(),
                                ty.name()
                            ),
                            arg.span,
                        ));
                    }
                    let n = self.structs.get(sname).map_or(0, Vec::len);
                    match struct_abi_for(self.target) {
                        Some(StructAbi::SysVx64) => {
                            if n <= 2 {
                                for field_idx in 0..n {
                                    let fv = self.next_tmp();
                                    let _ = writeln!(
                                        out,
                                        "  {fv} = extractvalue %ArchxStruct_{sname} {val}, {field_idx}"
                                    );
                                    call_args.push(format!("i64 {fv}"));
                                }
                            } else {
                                let slot = self.emit_ffi_struct_slot(sname, &val, out);
                                call_args.push(format!(
                                    "ptr byval(%ArchxStruct_{sname}) align 8 {slot}"
                                ));
                            }
                        }
                        Some(StructAbi::MsX64) => {
                            if n == 1 {
                                let fv = self.next_tmp();
                                let _ = writeln!(
                                    out,
                                    "  {fv} = extractvalue %ArchxStruct_{sname} {val}, 0"
                                );
                                call_args.push(format!("i64 {fv}"));
                            } else {
                                let slot = self.emit_ffi_struct_slot(sname, &val, out);
                                call_args.push(format!("ptr {slot}"));
                            }
                        }
                        Some(StructAbi::Aapcs64) => {
                            if n <= 2 {
                                let mut agg = "undef".to_string();
                                for field_idx in 0..n {
                                    let fv = self.next_tmp();
                                    let _ = writeln!(
                                        out,
                                        "  {fv} = extractvalue %ArchxStruct_{sname} {val}, {field_idx}"
                                    );
                                    let next = self.next_tmp();
                                    let _ = writeln!(
                                        out,
                                        "  {next} = insertvalue [{n} x i64] {agg}, i64 {fv}, {field_idx}"
                                    );
                                    agg = next;
                                }
                                call_args.push(format!("[{n} x i64] {agg}"));
                            } else {
                                let slot = self.emit_ffi_struct_slot(sname, &val, out);
                                call_args.push(format!("ptr {slot}"));
                            }
                        }
                        None => {
                            return Err(Diagnostic::new(
                                format!(
                                    "E0301: struct-by-value FFI (`{sname}`) is not supported on this target architecture"
                                ),
                                span,
                            ))
                        }
                    }
                }
                other => {
                    return Err(Diagnostic::new(
                        format!(
                            "E0301: `{}` is not representable across the C ABI of an `extern \"C\"` declaration",
                            other.name()
                        ),
                        span,
                    ))
                }
            }
        }

        let Some(ret_ty) = &sig.ret else {
            let args_joined = call_args.join(", ");
            let _ = writeln!(out, "  call void {symbol}({args_joined})");
            self.emit_borrowed_cstr_frees(&borrowed_cstrs, out);
            return Ok((Type::Void, String::new()));
        };

        let (ret_decl, sret_param) = c_abi_return(Some(ret_ty), &self.structs, self.target);
        if let Some(sret_attr) = sret_param {
            let Type::Struct(sname) = ret_ty else {
                unreachable!("sret is only produced for struct returns")
            };
            let slot = self.next_slot("ffi.ret");
            let _ = writeln!(
                self.allocas,
                "  {slot} = alloca %ArchxStruct_{sname}, align 8"
            );
            let mut all_args = Vec::with_capacity(call_args.len() + 1);
            all_args.push(format!("{sret_attr} {slot}"));
            all_args.extend(call_args);
            let _ = writeln!(out, "  call void {symbol}({})", all_args.join(", "));
            self.emit_borrowed_cstr_frees(&borrowed_cstrs, out);
            let res = self.next_tmp();
            let _ = writeln!(
                out,
                "  {res} = load %ArchxStruct_{sname}, ptr {slot}, align 8"
            );
            return Ok(self.finish_c_abi_struct_return(ret_ty, res));
        }

        let raw = self.next_tmp();
        let args_joined = call_args.join(", ");
        let _ = writeln!(out, "  {raw} = call {ret_decl} {symbol}({args_joined})");
        self.emit_borrowed_cstr_frees(&borrowed_cstrs, out);

        match ret_ty {
            Type::Int => {
                let wide = self.next_tmp();
                let _ = writeln!(out, "  {wide} = sext i32 {raw} to i64");
                Ok((Type::Int, wide))
            }
            Type::Struct(_) => {
                let assembled = self.assemble_c_abi_struct_return(ret_ty, &raw, out);
                Ok(self.finish_c_abi_struct_return(ret_ty, assembled))
            }
            other => {
                if self.type_needs_drop(other) {
                    self.stmt_temps.push(TempDrop {
                        val: raw.clone(),
                        ty: other.clone(),
                    });
                }
                Ok((other.clone(), raw))
            }
        }
    }

    /// Allocates a stack slot for a struct argument passed indirectly and stores `val` into it.
    fn emit_ffi_struct_slot(&mut self, sname: &str, val: &str, out: &mut String) -> String {
        let slot = self.next_slot("ffi.struct");
        let _ = writeln!(
            self.allocas,
            "  {slot} = alloca %ArchxStruct_{sname}, align 8"
        );
        let _ = writeln!(
            out,
            "  store %ArchxStruct_{sname} {val}, ptr {slot}, align 8"
        );
        slot
    }

    /// Reassembles a register-returned C struct into its `%ArchxStruct_*` value.
    fn assemble_c_abi_struct_return(&mut self, ret_ty: &Type, raw: &str, out: &mut String) -> String {
        let Type::Struct(sname) = ret_ty else {
            return raw.to_string();
        };
        let n = self.structs.get(sname).map_or(0, Vec::len);
        let ir = format!("%ArchxStruct_{sname}");
        let mut agg = "poison".to_string();
        let (raw_ir, single_value) = match struct_abi_for(self.target) {
            Some(StructAbi::SysVx64) if n == 1 => ("i64", true),
            Some(StructAbi::SysVx64) => ("{ i64, i64 }", false),
            Some(StructAbi::MsX64) => ("i64", true),
            Some(StructAbi::Aapcs64) if n == 1 => ("i64", true),
            Some(StructAbi::Aapcs64) => ("[2 x i64]", false),
            None => return raw.to_string(),
        };
        if single_value {
            let next = self.next_tmp();
            let _ = writeln!(out, "  {next} = insertvalue {ir} {agg}, i64 {raw}, 0");
            return next;
        }
        for i in 0..n {
            let field = self.next_tmp();
            let _ = writeln!(out, "  {field} = extractvalue {raw_ir} {raw}, {i}");
            let next = self.next_tmp();
            let _ = writeln!(out, "  {next} = insertvalue {ir} {agg}, i64 {field}, {i}");
            agg = next;
        }
        agg
    }

    fn finish_c_abi_struct_return(&mut self, ret_ty: &Type, val: String) -> (Type, String) {
        if self.type_needs_drop(ret_ty) {
            self.stmt_temps.push(TempDrop {
                val: val.clone(),
                ty: ret_ty.clone(),
            });
        }
        (ret_ty.clone(), val)
    }

    fn emit_borrowed_cstr_frees(&mut self, borrowed: &[String], out: &mut String) {
        for ptr in borrowed {
            let _ = writeln!(out, "  call void @free(ptr {ptr})");
        }
    }

    /// Emits the FFI runtime helpers on demand (AX-044): `@archx_cstr_from_str` copies an Archx
    /// string into a NUL-terminated malloc buffer, and `@archx_str_from_cstr` copies a C string
    /// into an owned Archx string (through `@archx_str_from_slice`).
    pub(super) fn emit_ffi_runtime(&self, out: &mut String) {
        if self.used_cstr_from_str {
            out.push_str(
                r#"
define private fastcc ptr @archx_cstr_from_str(%ArchxStr %s) {
entry:
  %w0 = extractvalue %ArchxStr %s, 0
  %w1 = extractvalue %ArchxStr %s, 1
  %lo32 = trunc i64 %w0 to i32
  %len = zext i32 %lo32 to i64
  %short = icmp ule i64 %len, 12
  br i1 %short, label %sso, label %long
sso:
  %tmp = alloca [12 x i8], align 8
  %hi = lshr i64 %w0, 32
  %hi32 = trunc i64 %hi to i32
  store i32 %hi32, ptr %tmp, align 8
  %tmp4 = getelementptr inbounds i8, ptr %tmp, i64 4
  store i64 %w1, ptr %tmp4, align 4
  br label %alloc
long:
  %raw = and i64 %w1, -4
  %longp = inttoptr i64 %raw to ptr
  br label %alloc
alloc:
  %src = phi ptr [ %tmp, %sso ], [ %longp, %long ]
  %size = add i64 %len, 1
  %buf = call noalias align 1 ptr @malloc(i64 %size)
  %null = icmp eq ptr %buf, null
  br i1 %null, label %oom, label %copy
oom:
  call void @archx_oom_fail()
  unreachable
copy:
  call void @llvm.memcpy.p0.p0.i64(ptr align 1 %buf, ptr align 1 %src, i64 %len, i1 false)
  %end = getelementptr inbounds i8, ptr %buf, i64 %len
  store i8 0, ptr %end, align 1
  ret ptr %buf
}

"#,
            );
        }
        if self.used_str_from_cstr {
            emit_cstr_global(
                out,
                "@.err.cstrnull",
                "archx runtime panic: null `cstr` passed to `str()`\n",
            );
            out.push_str(
                r#"
define private void @archx_cstr_null_fail() cold noreturn nounwind {
entry:
  %c = call i32 (ptr, ...) @printf(ptr @.err.cstrnull)
  call void @exit(i32 101)
  unreachable
}

define private fastcc %ArchxStr @archx_str_from_cstr(ptr %c, ptr %reg) {
entry:
  %isnull = icmp eq ptr %c, null
  br i1 %isnull, label %fail, label %ok
fail:
  call void @archx_cstr_null_fail()
  unreachable
ok:
  %len = call i64 @strlen(ptr %c)
  %s = call fastcc %ArchxStr @archx_str_from_slice(ptr %c, i64 %len, ptr %reg)
  ret %ArchxStr %s
}

"#,
            );
            // std.sys / std.fs already declare `strlen` in their own runtime modules; avoid a
            // duplicate declaration in the same IR module.
            if self.module != "std.sys" && self.module != "std.fs" {
                out.push_str("declare i64 @strlen(ptr nocapture) nounwind readonly\n");
            }
        }
    }
}
