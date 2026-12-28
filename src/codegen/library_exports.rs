//! AX-045: C-ABI export wrappers for library crate types.
//!
//! Each root-module `pub fn` whose signature can cross the C ABI gets a default-convention wrapper
//! symbol `archx_export_<module>_<name>` that converts C arguments into the Archx `fastcc` ABI,
//! calls the mangled Archx function, and converts the result back. The conversion is the mirror
//! image of [`super::ffi`]: `int` <-> `i32` (sext/trunc), `float` <-> `double`, `bool` <-> `i1`,
//! `ptr`/`cstr` unchanged, and target-specific struct lowering (x86-64 SysV / Windows x64 /
//! AArch64). A `pub fn` that cannot be represented in C is listed in the symbol map as
//! `"abi": "archx"` with a reason, but is still available under its mangled Archx symbol.

use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;

use crate::ast::{Func, Param, Program, Type};
use crate::library::ExportSymbol;

use super::ffi;

/// Plans the export table for `export_names` and renders the wrapper IR for the C-ABI-safe ones.
pub(super) fn plan_and_emit(
    program: &Program,
    export_names: &[String],
    structs: &HashMap<String, Vec<Param>>,
    hierarchy: &super::inheritance::Hierarchy,
    module: &str,
    target: crate::target::Target,
    dllexport: bool,
) -> (Vec<ExportSymbol>, String) {
    let mut funcs: Vec<&Func> = Vec::new();
    for name in export_names {
        if let Some(func) = program
            .funcs
            .iter()
            .find(|f| f.name == *name && f.is_pub && f.type_params.is_empty())
        {
            funcs.push(func);
        }
    }
    funcs.sort_by(|a, b| a.name.cmp(&b.name));

    let mut exports = Vec::with_capacity(funcs.len());
    let mut used_c_symbols: HashSet<String> = HashSet::new();
    for func in funcs {
        let params: Vec<Type> = func.params.iter().map(|p| p.ty.clone()).collect();
        let ret = match &func.ret {
            Some(Type::Void) | None => None,
            Some(ty) => Some(ty.clone()),
        };
        let archx_symbol = super::ir_text::mangle(module, &func.name);
        match export_problem(func, structs, hierarchy, target) {
            Some(reason) => exports.push(ExportSymbol {
                name: func.name.clone(),
                c_symbol: None,
                archx_symbol,
                c_abi: false,
                reason: Some(reason),
                params,
                ret,
            }),
            None => {
                let base = format!(
                    "archx_export_{}_{}",
                    crate::library::sanitize_ident(module),
                    crate::library::sanitize_ident(&func.name)
                );
                let mut c_symbol = base.clone();
                let mut suffix = 2usize;
                while !used_c_symbols.insert(c_symbol.clone()) {
                    c_symbol = format!("{base}_{suffix}");
                    suffix += 1;
                }
                exports.push(ExportSymbol {
                    name: func.name.clone(),
                    c_symbol: Some(c_symbol),
                    archx_symbol,
                    c_abi: true,
                    reason: None,
                    params,
                    ret,
                });
            }
        }
    }

    let wrappers = emit_wrappers(&exports, structs, target, dllexport);
    (exports, wrappers)
}

fn export_problem(
    func: &Func,
    structs: &HashMap<String, Vec<Param>>,
    hierarchy: &super::inheritance::Hierarchy,
    target: crate::target::Target,
) -> Option<String> {
    if !func.type_params.is_empty() {
        return Some("generic functions do not have a single C ABI signature".to_string());
    }
    if func.params.iter().any(|p| p.kind != crate::ast::ParamKind::Normal) {
        return Some("variadic functions do not have a single C ABI signature".to_string());
    }
    if crate::ast::stmts_contain_yield(&func.body) {
        return Some(
            "generator functions return a coroutine frame and cannot cross the C ABI yet"
                .to_string(),
        );
    }
    for param in &func.params {
        if param.ty == Type::Void {
            return Some(format!("parameter `{}` has type `void`", param.name));
        }
        if let Type::Struct(n) = &param.ty {
            if hierarchy.is_boxed(n) {
                return Some(format!(
                    "parameter `{}`: polymorphic class/trait `{n}` has a reference-object layout, not a C struct layout",
                    param.name
                ));
            }
        }
        if let Some(reason) = ffi::c_abi_type_problem(&param.ty, structs, target) {
            return Some(format!("parameter `{}`: {reason}", param.name));
        }
    }
    if let Some(ty) = &func.ret {
        if *ty != Type::Void {
            if let Type::Struct(n) = ty {
                if hierarchy.is_boxed(n) {
                    return Some(format!(
                        "return type: polymorphic class/trait `{n}` has a reference-object layout, not a C struct layout"
                    ));
                }
            }
            if let Some(reason) = ffi::c_abi_type_problem(ty, structs, target) {
                return Some(format!("return type: {reason}"));
            }
        }
    }
    None
}

fn emit_wrappers(
    exports: &[ExportSymbol],
    structs: &HashMap<String, Vec<Param>>,
    target: crate::target::Target,
    dllexport: bool,
) -> String {
    let mut out = String::new();
    let export_attr = if dllexport { "dllexport " } else { "" };
    for export in exports {
        let Some(c_symbol) = &export.c_symbol else {
            continue;
        };
        let mut next = 0usize;
        let tmp = |prefix: &str, next: &mut usize| -> String {
            let name = format!("%{prefix}{}", *next);
            *next += 1;
            name
        };
        let (ret_decl, sret_param) = ffi::c_abi_return(export.ret.as_ref(), structs, target);
        let mut decls: Vec<String> = Vec::new();
        let mut sret_name: Option<String> = None;
        if let Some(attr) = &sret_param {
            let name = tmp("c", &mut next);
            decls.push(format!("{attr} {name}"));
            sret_name = Some(name);
        }
        let mut c_params: Vec<Vec<String>> = Vec::with_capacity(export.params.len());
        for pty in &export.params {
            let mut vals = Vec::new();
            for decl in ffi::c_abi_param_decls(pty, structs, target) {
                let name = tmp("c", &mut next);
                decls.push(format!("{decl} {name}"));
                vals.push(name);
            }
            c_params.push(vals);
        }
        let _ = writeln!(
            out,
            "define {export_attr}{ret_decl} @{c_symbol}({}) {{",
            decls.join(", ")
        );
        let _ = writeln!(out, "entry:");

        let mut call_args = Vec::new();
        for (i, pty) in export.params.iter().enumerate() {
            let vals = &c_params[i];
            let rendered = match pty {
                Type::Int => {
                    let wide = tmp("e", &mut next);
                    let _ = writeln!(out, "  {wide} = sext i32 {} to i64", vals[0]);
                    format!("i64 {wide}")
                }
                Type::Float => format!("double {}", vals[0]),
                Type::Bool => format!("i1 {}", vals[0]),
                Type::Ptr | Type::CStr => format!("ptr {}", vals[0]),
                Type::Struct(sname) => {
                    let n = ffi::struct_field_count(sname, structs);
                    let ir = format!("%ArchxStruct_{sname}");
                    let value = match ffi::struct_abi_for(target) {
                        Some(ffi::StructAbi::SysVx64) => {
                            if n <= 2 {
                                build_struct_value(&ir, n, &vals[..], &mut next, &mut out)
                            } else {
                                load_struct_value(&ir, &vals[0], &mut next, &mut out)
                            }
                        }
                        Some(ffi::StructAbi::MsX64) => {
                            if n == 1 {
                                build_struct_value(&ir, 1, &vals[..], &mut next, &mut out)
                            } else {
                                load_struct_value(&ir, &vals[0], &mut next, &mut out)
                            }
                        }
                        Some(ffi::StructAbi::Aapcs64) => {
                            if n <= 2 {
                                let mut agg = "poison".to_string();
                                for k in 0..n {
                                    let field = tmp("e", &mut next);
                                    let _ = writeln!(
                                        out,
                                        "  {field} = extractvalue [{n} x i64] {}, {k}",
                                        vals[0]
                                    );
                                    let next_val = tmp("e", &mut next);
                                    let _ = writeln!(
                                        out,
                                        "  {next_val} = insertvalue {ir} {agg}, i64 {field}, {k}"
                                    );
                                    agg = next_val;
                                }
                                agg
                            } else {
                                load_struct_value(&ir, &vals[0], &mut next, &mut out)
                            }
                        }
                        None => vals[0].clone(),
                    };
                    format!("{ir} {value}")
                }
                other => format!("{} {}", super::ir_text::ir_type(other), vals[0]),
            };
            call_args.push(rendered);
        }
        let args = call_args.join(", ");
        let sym = &export.archx_symbol;

        if let (Some(Type::Struct(sname)), Some(sret)) = (&export.ret, &sret_name) {
            let ir = format!("%ArchxStruct_{sname}");
            let result = tmp("e", &mut next);
            let _ = writeln!(out, "  {result} = call fastcc {ir} {sym}({args})");
            let _ = writeln!(out, "  store {ir} {result}, ptr {sret}, align 8");
            let _ = writeln!(out, "  ret void");
            let _ = writeln!(out, "}}\n");
            continue;
        }

        match &export.ret {
            None | Some(Type::Void) => {
                let _ = writeln!(out, "  call fastcc void {sym}({args})");
                let _ = writeln!(out, "  ret void");
            }
            Some(Type::Int) => {
                let raw = tmp("e", &mut next);
                let _ = writeln!(out, "  {raw} = call fastcc i64 {sym}({args})");
                let narrow = tmp("e", &mut next);
                let _ = writeln!(out, "  {narrow} = trunc i64 {raw} to i32");
                let _ = writeln!(out, "  ret i32 {narrow}");
            }
            Some(Type::Float) => {
                let raw = tmp("e", &mut next);
                let _ = writeln!(out, "  {raw} = call fastcc double {sym}({args})");
                let _ = writeln!(out, "  ret double {raw}");
            }
            Some(Type::Bool) => {
                let raw = tmp("e", &mut next);
                let _ = writeln!(out, "  {raw} = call fastcc i1 {sym}({args})");
                let _ = writeln!(out, "  ret i1 {raw}");
            }
            Some(Type::Ptr) | Some(Type::CStr) => {
                let raw = tmp("e", &mut next);
                let _ = writeln!(out, "  {raw} = call fastcc ptr {sym}({args})");
                let _ = writeln!(out, "  ret ptr {raw}");
            }
            Some(Type::Struct(sname)) => {
                let ir = format!("%ArchxStruct_{sname}");
                let raw = tmp("e", &mut next);
                let _ = writeln!(out, "  {raw} = call fastcc {ir} {sym}({args})");
                let n = ffi::struct_field_count(sname, structs);
                match ffi::struct_abi_for(target) {
                    Some(ffi::StructAbi::SysVx64) if n == 1 => {
                        emit_field_extract_return(&ir, &raw, &mut next, &mut out);
                    }
                    Some(ffi::StructAbi::SysVx64) => {
                        let f0 = tmp("e", &mut next);
                        let _ = writeln!(out, "  {f0} = extractvalue {ir} {raw}, 0");
                        let f1 = tmp("e", &mut next);
                        let _ = writeln!(out, "  {f1} = extractvalue {ir} {raw}, 1");
                        let a0 = tmp("e", &mut next);
                        let _ = writeln!(
                            out,
                            "  {a0} = insertvalue {{ i64, i64 }} poison, i64 {f0}, 0"
                        );
                        let a1 = tmp("e", &mut next);
                        let _ = writeln!(
                            out,
                            "  {a1} = insertvalue {{ i64, i64 }} {a0}, i64 {f1}, 1"
                        );
                        let _ = writeln!(out, "  ret {{ i64, i64 }} {a1}");
                    }
                    Some(ffi::StructAbi::MsX64) => {
                        emit_field_extract_return(&ir, &raw, &mut next, &mut out);
                    }
                    Some(ffi::StructAbi::Aapcs64) if n == 1 => {
                        emit_field_extract_return(&ir, &raw, &mut next, &mut out);
                    }
                    Some(ffi::StructAbi::Aapcs64) => {
                        let f0 = tmp("e", &mut next);
                        let _ = writeln!(out, "  {f0} = extractvalue {ir} {raw}, 0");
                        let f1 = tmp("e", &mut next);
                        let _ = writeln!(out, "  {f1} = extractvalue {ir} {raw}, 1");
                        let a0 = tmp("e", &mut next);
                        let _ = writeln!(
                            out,
                            "  {a0} = insertvalue [2 x i64] poison, i64 {f0}, 0"
                        );
                        let a1 = tmp("e", &mut next);
                        let _ = writeln!(
                            out,
                            "  {a1} = insertvalue [2 x i64] {a0}, i64 {f1}, 1"
                        );
                        let _ = writeln!(out, "  ret [2 x i64] {a1}");
                    }
                    None => {
                        let _ = writeln!(out, "  ret void");
                    }
                }
            }
            Some(other) => {
                let _ = writeln!(out, "  ret {} zeroinitializer", super::ir_text::ir_type(other));
            }
        }
        let _ = writeln!(out, "}}\n");
    }
    out
}

fn build_struct_value(
    ir: &str,
    n: usize,
    vals: &[String],
    next: &mut usize,
    out: &mut String,
) -> String {
    let mut agg = "poison".to_string();
    for (i, val) in vals.iter().enumerate().take(n) {
        let name = format!("%e{}", *next);
        *next += 1;
        let _ = writeln!(out, "  {name} = insertvalue {ir} {agg}, i64 {val}, {i}");
        agg = name;
    }
    agg
}

fn load_struct_value(ir: &str, ptr: &str, next: &mut usize, out: &mut String) -> String {
    let name = format!("%e{}", *next);
    *next += 1;
    let _ = writeln!(out, "  {name} = load {ir}, ptr {ptr}, align 8");
    name
}

fn emit_field_extract_return(
    ir: &str,
    raw: &str,
    next: &mut usize,
    out: &mut String,
) {
    let field = format!("%e{}", *next);
    *next += 1;
    let _ = writeln!(out, "  {field} = extractvalue {ir} {raw}, 0");
    let _ = writeln!(out, "  ret i64 {field}");
}
