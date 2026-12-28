//! Module-flag and runtime-intrinsic emission: `archx.*` artifact flags (dialect,
//! wrapping, safety opt-outs — AX-002/AX-022) and the sys/fs/math/time/io extern signatures
//! seeded into every module. Called from the module driver in `mod.rs`.
use std::collections::HashMap;

use crate::ast::*;

use super::*;

/// The module flag that records which contract this IR was lowered against (AX-013).
///
/// It is carried as a comment *and* as LLVM named metadata, so the flag survives in the `.ll` file:
/// anyone holding only the IR can tell compat from native without reparsing the source, and two
/// dialect builds of one module never produce byte-identical IR.
pub(super) fn dialect_flag(spec: &crate::dialect::DialectSpec) -> String {
    let source = match spec.source {
        crate::dialect::DialectSource::Directive => "directive",
        crate::dialect::DialectSource::Cli => "cli",
    };
    format!(
        "; archx.dialect={} version={} source={source}\n",
        spec.dialect.name(),
        spec.version
    )
}

/// The same flag for a machine reader, as an `llvm.module.flags` metadata pair.
///
/// Module flags are the only place LLVM lets a frontend record a module-level property that
/// survives `llvm-as`/`opt`/`clang` without being attached to a declaration. Behaviour bit 1 means
/// `Error`: a linker that sees two modules claiming different dialects fails instead of silently
/// picking one — exactly the mistake this flag exists to prevent.
pub(super) fn dialect_flag_defs(
    spec: &crate::dialect::DialectSpec,
    wrapping: bool,
    safety_opt_outs: &[&str],
    hardening: &Hardening,
) -> String {
    // `archx.wrapping` records that this module deliberately uses modular arithmetic through
    // `wrapping_*`. It is part of the artifact, so a binary that opted out of trapping `int`
    // arithmetic is identifiable from its IR alone — the opt-out cannot be a silent property of a
    // source file nobody kept (AX-002).
    // `archx.safety_optouts` names every safety check a function in this module opted out of
    // through `@archx.*` decorators (AX-022): like `archx.wrapping`, the trade must be visible in
    // the artifact, not just in source nobody kept.
    let opt_outs = if safety_opt_outs.is_empty() {
        "none".to_string()
    } else {
        safety_opt_outs.join(",")
    };
    let mut flags: Vec<String> = vec![
        format!("!{{i32 1, !\"archx.dialect\", !\"{}\"}}", spec.dialect.name()),
        format!("!{{i32 1, !\"archx.directive_version\", !\"{}\"}}", spec.version),
        format!("!{{i32 1, !\"archx.wrapping\", !\"{}\"}}", if wrapping { "true" } else { "false" }),
        format!("!{{i32 1, !\"archx.safety_optouts\", !\"{}\"}}", opt_outs),
    ];
    // AX-097: hardened builds record what IR-level hardening they carry, plus the target
    // properties clang's C frontend would ordinarily emit (CET / BTI+PAC / stack-clash probes).
    // These are the effective switches: clang's matching command-line flags do not reach `.ll`
    // input. Default builds append nothing, keeping the historical four-flag IR unchanged.
    if hardening.is_hardened() {
        flags.push("!{i32 1, !\"archx.hardened\", !\"true\"}".to_string());
        flags.push(format!(
            "!{{i32 1, !\"archx.hardening\", !\"{}\"}}",
            hardening.summary()
        ));
        if hardening.cf_protection {
            flags.push("!{i32 8, !\"cf-protection-branch\", i32 1}".to_string());
            flags.push("!{i32 8, !\"cf-protection-return\", i32 1}".to_string());
        }
        if hardening.branch_protection {
            flags.push("!{i32 8, !\"branch-target-enforcement\", i32 2}".to_string());
            flags.push("!{i32 8, !\"guarded-control-stack\", i32 2}".to_string());
            flags.push("!{i32 8, !\"sign-return-address\", i32 2}".to_string());
        }
        if hardening.stack_clash {
            flags.push("!{i32 4, !\"probe-stack\", !\"inline-asm\"}".to_string());
        }
    }
    let refs: Vec<String> = (0..flags.len()).map(|i| format!("!{i}")).collect();
    let mut out = format!("\n!llvm.module.flags = !{{{}}}\n", refs.join(", "));
    for (i, body) in flags.iter().enumerate() {
        out.push_str(&format!("!{i} = {body}\n"));
    }
    out
}

/// The sorted, de-duplicated names of the safety checks any function in this module opted out of
/// (AX-022) — the value recorded in the `archx.safety_optouts` module flag.
pub(crate) fn module_safety_opt_outs(program: &crate::ast::Program) -> Vec<&'static str> {
    let mut names: Vec<&'static str> = Vec::new();
    let mut collect = |f: &crate::ast::Func| {
        if f.safety.boundscheck_off.is_some() {
            names.push("boundscheck");
        }
        if f.safety.negative_index_off.is_some() {
            names.push("negative_index");
        }
        if f.safety.overflow_assume.is_some() {
            names.push("overflow_assume");
        }
    };
    for f in &program.funcs {
        collect(f);
    }
    for s in &program.structs {
        for m in &s.methods {
            collect(m);
        }
    }
    names.sort_unstable();
    names.dedup();
    names
}

/// AX-037: the `__archx_sys_*` intrinsics that back `stdlib/sys.archx.lang`, injected into the
/// `std.sys` module's signature table and extern-symbol map so its source wrappers typecheck and
/// emit exactly like cross-module calls. The definitions are compiler-emitted (`emit_sys_runtime`)
/// under the same unmangled `@__archx_sys_*` names. Archx has no raw-pointer type, so the whole
/// surface is expressed in `int` / `bool` / `str` / `list[str]`; the pointer work stays in IR.
pub(super) fn inject_sys_intrinsics(
    sigs: &mut HashMap<String, FuncSig>,
    extern_symbols: &mut std::collections::BTreeMap<String, String>,
) {
    use Type::*;
    let list_str = || Array(Box::new(Str));
    // (name, params, ret). `None` ret lowers to `void`. Parameter names are unused (no defaults,
    // no keyword calls into intrinsics), so a single conventional name per slot is enough.
    let table: &[(&str, Vec<Type>, Option<Type>)] = &[
        ("__archx_sys_argc", vec![], Some(Int)),
        ("__archx_sys_argv_list", vec![], Some(list_str())),
        ("__archx_sys_arg_str", vec![Int], Some(Str)),
        ("__archx_sys_env_get", vec![Str], Some(Str)),
        ("__archx_sys_env_has", vec![Str], Some(Bool)),
        ("__archx_sys_env_set", vec![Str, Str, Bool], Some(Int)),
        ("__archx_sys_env_unset", vec![Str], Some(Int)),
        ("__archx_sys_exit", vec![Int], None),
        ("__archx_sys_abort", vec![], None),
        ("__archx_sys_platform", vec![], Some(Str)),
    ];
    for (name, params, ret) in table {
        let param_names = (0..params.len()).map(|i| format!("a{i}")).collect();
        sigs.insert(
            name.to_string(),
            FuncSig {
                params: params.clone(),
                param_names,
                defaults: vec![None; params.len()],
                param_kinds: vec![ParamKind::Normal; params.len()],
                vararg_elem: None,
                kwarg_val: None,
                ret: ret.clone(),
                c_abi: false,
                param_owned: Vec::new(),
                is_generator: false,
            },
        );
        extern_symbols.insert(name.to_string(), format!("@{name}"));
    }
}

/// AX-038: the `__archx_fs_*` intrinsics that back `stdlib/fs.archx.lang`, injected exactly like
/// the `std.sys` ones. The whole surface is `int` / `bool` / `str` / `list[str]` (Archx has no
/// raw-pointer type); `FILE*` handles cross the boundary as opaque `int`s (0 = failed) and the
/// failure reason is read back through `__archx_fs_errno` (AX-064: `__archx_fs_error_kind`
/// maps it to a portable `IoError` in the Archx wrapper, see `runtime_errno.rs`).
pub(super) fn inject_fs_intrinsics(
    sigs: &mut HashMap<String, FuncSig>,
    extern_symbols: &mut std::collections::BTreeMap<String, String>,
) {
    use Type::*;
    let list_str = || Array(Box::new(Str));
    let table: &[(&str, Vec<Type>, Option<Type>)] = &[
        ("__archx_fs_errno", vec![], Some(Int)),
        ("__archx_fs_strerror", vec![Int], Some(Str)),
        ("__archx_fs_error_kind", vec![Int], Some(Int)),
        ("__archx_fs_open", vec![Str, Int], Some(Int)),
        ("__archx_fs_close", vec![Int], Some(Int)),
        ("__archx_fs_flush", vec![Int], Some(Int)),
        ("__archx_fs_write", vec![Int, Str], Some(Int)),
        ("__archx_fs_read", vec![Int, Int], Some(Str)),
        ("__archx_fs_ferror", vec![Int], Some(Bool)),
        ("__archx_fs_read_all", vec![Str], Some(Str)),
        ("__archx_fs_write_all", vec![Str, Str, Bool], Some(Int)),
        ("__archx_fs_exists", vec![Str], Some(Bool)),
        ("__archx_fs_remove", vec![Str], Some(Int)),
        ("__archx_fs_getcwd", vec![], Some(Str)),
        ("__archx_fs_list_dir", vec![Str], Some(list_str())),
    ];
    for (name, params, ret) in table {
        let param_names = (0..params.len()).map(|i| format!("a{i}")).collect();
        sigs.insert(
            name.to_string(),
            FuncSig {
                params: params.clone(),
                param_names,
                defaults: vec![None; params.len()],
                param_kinds: vec![ParamKind::Normal; params.len()],
                vararg_elem: None,
                kwarg_val: None,
                ret: ret.clone(),
                c_abi: false,
                param_owned: Vec::new(),
                is_generator: false,
            },
        );
        extern_symbols.insert(name.to_string(), format!("@{name}"));
    }
}

/// AX-039: the `__archx_math_*` intrinsics that back `stdlib/math.archx.lang`, injected exactly
/// like the `std.sys`/`std.fs` ones. The surface is pure `float` in / `float` out, plus three
/// `bool` classification predicates — Archx has no `extern "C"` declaration yet (AX-044), so the
/// libm calls are emitted by `runtime_math.rs` as one typed passthrough each. Calling the
/// platform libm directly is what makes the results byte-identical to CPython's `math` module,
/// which wraps the same libm (see the `runtime_math.rs` module doc). Return types match the
/// injected signatures exactly (`double` for the functions, `i1` for the predicates) — see the
/// `std.fs` note in `runtime_fs.rs` for why declare/define types must agree.
pub(super) fn inject_math_intrinsics(
    sigs: &mut HashMap<String, FuncSig>,
    extern_symbols: &mut std::collections::BTreeMap<String, String>,
) {
    use Type::*;
    let unary = [
        "cbrt", "sin", "cos", "tan", "asin", "acos", "atan", "sinh", "cosh", "tanh", "log",
        "log2", "log10", "log1p", "exp", "expm1", "sqrt", "floor", "ceil", "trunc", "fabs",
    ];
    let binary = ["pow", "fmod", "atan2", "hypot", "copysign"];
    let mut table: Vec<(&str, Vec<Type>, Option<Type>)> = Vec::new();
    for f in unary {
        table.push((f, vec![Float], Some(Float)));
    }
    for f in binary {
        table.push((f, vec![Float, Float], Some(Float)));
    }
    // Zero-arg and ternary functions plus the classification predicates.
    table.push(("fma", vec![Float, Float, Float], Some(Float)));
    table.push(("inf", vec![], Some(Float)));
    table.push(("nan", vec![], Some(Float)));
    table.push(("isnan", vec![Float], Some(Bool)));
    table.push(("isinf", vec![Float], Some(Bool)));
    table.push(("isfinite", vec![Float], Some(Bool)));

    for (name, params, ret) in table {
        let name = format!("__archx_math_{name}");
        let arity = params.len();
        let param_names = (0..arity).map(|i| format!("a{i}")).collect();
        sigs.insert(
            name.clone(),
            FuncSig {
                params,
                param_names,
                defaults: vec![None; arity],
                param_kinds: vec![ParamKind::Normal; arity],
                vararg_elem: None,
                kwarg_val: None,
                ret,
                c_abi: false,
                param_owned: Vec::new(),
                is_generator: false,
            },
        );
        extern_symbols.insert(name.clone(), format!("@{name}"));
    }
}

/// AX-040: the `__archx_time_*` intrinsics that back `stdlib/time.archx.lang`, injected exactly
/// like the `std.sys`/`std.fs`/`std.math` ones. The surface is `int` (nanoseconds / epoch
/// seconds), `void` (sleep), and `str` (UTC `strftime`); the host clock calls, the `timespec` /
/// `time_t` / `struct tm` pointers, and the C-string materialisation stay in `runtime_time.rs`.
/// Return types match the emitted definitions exactly (`i64` for `int`, `%ArchxStr` for `str`,
/// `void` for `void`) — see the `std.fs` note in `runtime_fs.rs` for why declare/define types
/// must agree.
pub(super) fn inject_time_intrinsics(
    sigs: &mut HashMap<String, FuncSig>,
    extern_symbols: &mut std::collections::BTreeMap<String, String>,
) {
    use Type::*;
    let table: &[(&str, Vec<Type>, Option<Type>)] = &[
        ("__archx_time_monotonic_ns", vec![], Some(Int)),
        ("__archx_time_realtime_ns", vec![], Some(Int)),
        ("__archx_time_sleep_ns", vec![Int], None),
        ("__archx_time_strftime", vec![Str, Int], Some(Str)),
    ];
    for (name, params, ret) in table {
        let param_names = (0..params.len()).map(|i| format!("a{i}")).collect();
        sigs.insert(
            name.to_string(),
            FuncSig {
                params: params.clone(),
                param_names,
                defaults: vec![None; params.len()],
                param_kinds: vec![ParamKind::Normal; params.len()],
                vararg_elem: None,
                kwarg_val: None,
                ret: ret.clone(),
                c_abi: false,
                param_owned: Vec::new(),
                is_generator: false,
            },
        );
        extern_symbols.insert(name.to_string(), format!("@{name}"));
    }
}

/// AX-041: the `__archx_io_*` intrinsics that back `stdlib/io.archx.lang`, injected exactly like
/// the sys/fs/math/time ones. Handles are opaque nonzero `int`s (the C `FILE*` cast to an
/// integer); reads/writes carry explicit byte lengths, so embedded NULs and binary data survive.
/// Every return type matches the emitted definitions in `runtime_io.rs` exactly (`i1` for `bool`,
/// `%ArchxStr` for `str`, `i64` for `int`).
pub(super) fn inject_io_intrinsics(
    sigs: &mut HashMap<String, FuncSig>,
    extern_symbols: &mut std::collections::BTreeMap<String, String>,
) {
    use Type::*;
    let table: &[(&str, Vec<Type>, Option<Type>)] = &[
        ("__archx_io_stdin", vec![], Some(Int)),
        ("__archx_io_stdout", vec![], Some(Int)),
        ("__archx_io_stderr", vec![], Some(Int)),
        ("__archx_io_write", vec![Int, Str], Some(Int)),
        ("__archx_io_flush", vec![Int], Some(Int)),
        ("__archx_io_read", vec![Int, Int], Some(Str)),
        ("__archx_io_read_all", vec![Int], Some(Str)),
        ("__archx_io_read_line", vec![Int], Some(Str)),
        ("__archx_io_ferror", vec![Int], Some(Bool)),
        ("__archx_io_eof", vec![Int], Some(Bool)),
        ("__archx_io_set_buffer", vec![Int, Int], Some(Int)),
    ];
    for (name, params, ret) in table {
        let param_names = (0..params.len()).map(|i| format!("a{i}")).collect();
        sigs.insert(
            name.to_string(),
            FuncSig {
                params: params.clone(),
                param_names,
                defaults: vec![None; params.len()],
                param_kinds: vec![ParamKind::Normal; params.len()],
                vararg_elem: None,
                kwarg_val: None,
                ret: ret.clone(),
                c_abi: false,
                param_owned: Vec::new(),
                is_generator: false,
            },
        );
        extern_symbols.insert(name.to_string(), format!("@{name}"));
    }
}

