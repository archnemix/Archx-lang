//! AX-098: post-lowering sanitizer IR transforms.
//!
//! Clang only instruments LLVM IR input with its LLVM IR passes (ASan/MSan/TSan/HWASan). Several
//! flags people assume are passes are actually Clang frontend features that are silent no-ops on
//! a `.ll` input:
//!
//! * UBSan (`-fsanitize=undefined`) checks are emitted by Clang's C/C++ CodeGen; there is no LLVM
//!   UBSan pass. Archx therefore emits its own UBSan-style checks for the UB-bearing operations in
//!   its IR (overflow intrinsics' `nsw`/`nuw` flags, div/rem, shifts, float-to-int casts).
//! * CFI `llvm.type.test` checks and `!type` metadata are emitted by the frontend. The Archx
//!   function-value codegen emits the checks and this pass attaches the metadata + the
//!   `CFI Canonical Jump Tables` module flag that LLVM's LowerTypeTests pass consumes under LTO.
//! * SafeStack and ShadowCallStack run as LLVM passes, but only for functions carrying the
//!   `safestack` / `shadowcallstack` function attributes, which the C frontend normally adds.
//!   This pass adds those attributes to every Archx function definition.
//!
//! Every transform is gated by the selected sanitizer profile, so ordinary builds emit
//! byte-identical IR to before AX-098.

use std::collections::BTreeSet;

use crate::diag::{Diagnostic, Result, Span};
use crate::sanitizer::Sanitizer;

pub(super) fn apply(ir: &str, sanitizer: Option<Sanitizer>) -> Result<String> {
    match sanitizer {
        Some(Sanitizer::Cfi) => apply_cfi(ir),
        Some(Sanitizer::SafeStack) => apply_function_attribute(ir, "safestack"),
        Some(Sanitizer::ShadowCallStack) => apply_function_attribute(ir, "shadowcallstack"),
        Some(Sanitizer::Ubsan) => apply_ubsan(ir),
        _ => Ok(ir.to_string()),
    }
}

/// Splits emitted IR into the function/global body and the trailing metadata block (which starts
/// at `!llvm.module.flags`). Keeping the split explicit lets transforms insert top-level
/// attributes/definitions before the metadata block where LLVM's parser expects them.
fn split_module(ir: &str) -> (&str, &str) {
    let marker = "!llvm.module.flags";
    if let Some(pos) = ir.find(marker) {
        let mut line_start = pos;
        let bytes = ir.as_bytes();
        while line_start > 0 && bytes[line_start - 1] != b'\n' {
            line_start -= 1;
        }
        (&ir[..line_start], &ir[line_start..])
    } else {
        (ir, "")
    }
}

fn ensure_trailing_newline(text: &mut String) {
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
}

/// Maximum numeric metadata id already present in the textual IR (`!0`, `!1`, ...).
fn next_metadata_id(ir: &str) -> usize {
    let mut next = 0usize;
    for line in ir.lines() {
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix('!') {
            let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
            if let Ok(id) = digits.parse::<usize>() {
                next = next.max(id + 1);
            }
        }
    }
    next
}

fn escape_metadata_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\22"),
            '\\' => out.push_str("\\5C"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\{:02X}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// Adds a function attribute group (`safestack` / `shadowcallstack`) to every `define` line and
/// inserts the group definition before module metadata.
fn apply_function_attribute(ir: &str, attribute: &str) -> Result<String> {
    let (body, meta) = split_module(ir);
    let mut group_id = 0usize;
    for line in ir.lines() {
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix("attributes #") {
            let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
            if let Ok(id) = digits.parse::<usize>() {
                group_id = group_id.max(id + 1);
            }
        }
    }
    let mut out = String::with_capacity(body.len() + meta.len() + 64);
    for line in body.split_inclusive('\n') {
        let line_no_nl = line.strip_suffix('\n').unwrap_or(line);
        let trimmed_end = line_no_nl.trim_end();
        if trimmed_end.starts_with("define ") && trimmed_end.ends_with('{') {
            let head = trimmed_end[..trimmed_end.len() - 1].trim_end();
            out.push_str(head);
            out.push_str(&format!(" #{group_id} {{\n"));
        } else {
            out.push_str(line);
        }
    }
    ensure_trailing_newline(&mut out);
    out.push_str(&format!("attributes #{group_id} = {{ {attribute} }}\n"));
    out.push_str(meta);
    Ok(out)
}

/// CFI: turns `; archx.cfi_type=<id>` markers emitted on thunk/drop definitions into `!type`
/// metadata, adds the `CFI Canonical Jump Tables` module flag, and declares the intrinsics used by
/// the codegen-emitted type tests.
fn apply_cfi(ir: &str) -> Result<String> {
    let (body, meta) = split_module(ir);
    let mut next_id = next_metadata_id(ir);
    let mut type_nodes: Vec<(String, usize)> = Vec::new();
    let mut type_index: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    let mut out = String::with_capacity(ir.len() + 256);
    let marker = "; archx.cfi_type=";
    for line in body.split_inclusive('\n') {
        let has_nl = line.ends_with('\n');
        let raw = line.strip_suffix('\n').unwrap_or(line);
        if let Some(pos) = raw.find(marker) {
            let head = raw[..pos].trim_end();
            let type_id = raw[pos + marker.len()..].trim();
            if type_id.is_empty() || head.contains('"') || !head.ends_with('{') {
                return Err(Diagnostic::new(
                    format!("internal error: malformed CFI marker on `{}`", raw.trim()),
                    Span::new(1, 1),
                ));
            }
            let node_id = *type_index.entry(type_id.to_string()).or_insert_with(|| {
                let id = next_id;
                next_id += 1;
                type_nodes.push((type_id.to_string(), id));
                id
            });
            let define_head = head[..head.len() - 1].trim_end();
            out.push_str(&format!("{define_head} !type !{node_id} {{\n"));
            let _ = has_nl;
            continue;
        }
        out.push_str(line);
    }
    ensure_trailing_newline(&mut out);

    // Declare the intrinsics used by emitted CFI checks (unless already declared).
    let has_type_test_decl = out.lines().any(|line| {
        let trimmed = line.trim_start();
        trimmed.starts_with("declare ") && trimmed.contains("@llvm.type.test(")
    });
    let has_ubsantrap_decl = out.lines().any(|line| {
        let trimmed = line.trim_start();
        trimmed.starts_with("declare ") && trimmed.contains("@llvm.ubsantrap(")
    });
    if !has_type_test_decl {
        out.push_str("declare i1 @llvm.type.test(ptr, metadata)\n");
    }
    if !has_ubsantrap_decl {
        out.push_str("declare void @llvm.ubsantrap(i8 immarg)\n");
    }

    let flag_id = next_id;
    next_id += 1;
    let _ = next_id;
    let mut new_meta = String::with_capacity(meta.len() + 256);
    let mut rewrote_flags = false;
    for line in meta.split_inclusive('\n') {
        if line.starts_with("!llvm.module.flags") {
            if let (Some(open), Some(close)) = (line.find('{'), line.rfind('}')) {
                let inner = line[open + 1..close].trim();
                let replacement = if inner.is_empty() {
                    format!("{{{flag_id}}}")
                } else {
                    format!("{{{inner}, !{flag_id}}}")
                };
                new_meta.push_str(&line[..open]);
                new_meta.push_str(&replacement);
                new_meta.push_str(&line[close + 1..]);
                rewrote_flags = true;
                continue;
            }
        }
        new_meta.push_str(line);
    }
    if !rewrote_flags {
        ensure_trailing_newline(&mut new_meta);
        new_meta.push_str(&format!("!llvm.module.flags = !{{!{flag_id}}}\n"));
    }
    ensure_trailing_newline(&mut new_meta);
    new_meta.push_str(&format!(
        "!{flag_id} = !{{i32 4, !\"CFI Canonical Jump Tables\", i32 1}}\n"
    ));
    for (type_id, id) in type_nodes {
        new_meta.push_str(&format!(
            "!{id} = !{{i64 0, !\"{}\"}}\n",
            escape_metadata_string(&type_id)
        ));
    }
    out.push_str(&new_meta);
    Ok(out)
}

// ---------------------------------------------------------------------------
// UBSan-style IR checks
// ---------------------------------------------------------------------------

const UBSAN_FAIL: &str = "__archx_ubsan_fail";

fn ub_msg_name(kind: &str) -> String {
    format!(".ubsan.msg.{kind}")
}

fn ub_msg_text(kind: &str) -> &'static str {
    match kind {
        "sadd" => "runtime error: signed integer overflow: addition",
        "ssub" => "runtime error: signed integer overflow: subtraction",
        "smul" => "runtime error: signed integer overflow: multiplication",
        "uadd" => "runtime error: unsigned integer overflow: addition",
        "usub" => "runtime error: unsigned integer overflow: subtraction",
        "umul" => "runtime error: unsigned integer overflow: multiplication",
        "divzero" => "runtime error: division by zero",
        "sdiv" => "runtime error: signed integer overflow: division",
        "shift" => "runtime error: shift exponent too large",
        "fpcast" => "runtime error: float-cast-overflow",
        _ => "runtime error: undefined behavior",
    }
}

fn int_bits(ty: &str) -> Option<u32> {
    let rest = ty.strip_prefix('i')?;
    if rest.is_empty() || !rest.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    match rest.parse::<u32>().ok()? {
        8 | 16 | 32 | 64 => Some(rest.parse().ok()?),
        _ => None,
    }
}

fn is_simple_int_operand(operand: &str) -> bool {
    let operand = operand.trim();
    if let Some(rest) = operand.strip_prefix('%') {
        return !rest.is_empty()
            && rest
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-');
    }
    if operand == "true" || operand == "false" {
        return true;
    }
    let digits = operand.strip_prefix('-').unwrap_or(operand);
    !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit())
}

fn is_simple_fp_operand(operand: &str) -> bool {
    let operand = operand.trim();
    if operand.starts_with('%') {
        return is_simple_int_operand(operand);
    }
    operand
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '+' | '-' | 'x' | 'X'))
        && !operand.is_empty()
}

/// Identifies the UBSan check(s) needed before one IR instruction. Returns `(helper_key,
/// call_arguments)` pairs in deterministic order.
fn checks_for_line(code: &str) -> Vec<(String, String)> {
    let Some((_, rhs)) = code.split_once('=') else {
        return Vec::new();
    };
    let rhs = rhs.trim();
    let mut words = rhs.split_whitespace();
    let Some(op) = words.next() else {
        return Vec::new();
    };
    match op {
        "add" | "sub" | "mul" => {
            let Some((left, right)) = rhs[op.len()..].split_once(',') else {
                return Vec::new();
            };
            let left = left.trim();
            let right = right.trim();
            let parts = left.split_whitespace().collect::<Vec<_>>();
            if parts.len() < 2 {
                return Vec::new();
            }
            let operand_a = parts[parts.len() - 1];
            let ty = parts[parts.len() - 2];
            let flags = &parts[..parts.len() - 2];
            if int_bits(ty).is_none()
                || !is_simple_int_operand(operand_a)
                || !is_simple_int_operand(right)
            {
                return Vec::new();
            }
            let mut checks = Vec::new();
            let op_name = match op {
                "add" => "add",
                "sub" => "sub",
                _ => "mul",
            };
            for flag in flags {
                let prefix = match *flag {
                    "nsw" => format!("s{op_name}_"),
                    "nuw" => format!("u{op_name}_"),
                    _ => continue,
                };
                let key = format!("{prefix}{ty}");
                let args = format!("{ty} {operand_a}, {ty} {right}");
                checks.push((key, args));
            }
            checks
        }
        "sdiv" | "udiv" | "srem" | "urem" => {
            let Some((left, right)) = rhs[op.len()..].split_once(',') else {
                return Vec::new();
            };
            let left = left.trim();
            let right = right.trim();
            let parts = left.split_whitespace().collect::<Vec<_>>();
            if parts.len() < 2 {
                return Vec::new();
            }
            let operand_a = parts[parts.len() - 1];
            let ty = parts[parts.len() - 2];
            if int_bits(ty).is_none()
                || !is_simple_int_operand(operand_a)
                || !is_simple_int_operand(right)
            {
                return Vec::new();
            }
            // `sdiv`/`srem` may carry `exact`; it does not change the helper's checks.
            vec![(format!("{op}_{ty}"), format!("{ty} {operand_a}, {ty} {right}"))]
        }
        "shl" | "lshr" | "ashr" => {
            let Some((left, right)) = rhs[op.len()..].split_once(',') else {
                return Vec::new();
            };
            let left = left.trim();
            let right = right.trim();
            let parts = left.split_whitespace().collect::<Vec<_>>();
            if parts.len() < 2 {
                return Vec::new();
            }
            let operand_a = parts[parts.len() - 1];
            let ty = parts[parts.len() - 2];
            let flags = &parts[..parts.len() - 2];
            if int_bits(ty).is_none()
                || !is_simple_int_operand(operand_a)
                || !is_simple_int_operand(right)
            {
                return Vec::new();
            }
            let mut checks = Vec::new();
            let args = format!("{ty} {operand_a}, {ty} {right}");
            if op == "shl" {
                // For shl, flags add result-overflow checks; keep the plain amount check and
                // also call the flag-specific checker (which re-checks the amount first).
                let has_nuw = flags.contains(&"nuw");
                let has_nsw = flags.contains(&"nsw");
                if has_nuw {
                    checks.push((format!("shl_nuw_{ty}"), args.clone()));
                }
                if has_nsw {
                    checks.push((format!("shl_nsw_{ty}"), args.clone()));
                }
                if !has_nuw && !has_nsw {
                    checks.push((format!("shl_{ty}"), args));
                }
            } else {
                checks.push((format!("{op}_{ty}"), args));
            }
            checks
        }
        "fptosi" | "fptoui" => {
            let tokens = rhs.split_whitespace().collect::<Vec<_>>();
            if tokens.len() != 5 || tokens[3] != "to" {
                return Vec::new();
            }
            let src_ty = tokens[1];
            let operand = tokens[2];
            let dst_ty = tokens[4];
            if !matches!(src_ty, "double" | "float")
                || int_bits(dst_ty).is_none()
                || !is_simple_fp_operand(operand)
            {
                return Vec::new();
            }
            vec![(
                format!("{op}_{dst_ty}_{src_ty}"),
                format!("{src_ty} {operand}"),
            )]
        }
        _ => Vec::new(),
    }
}

/// Applies the UBSan checks to every function body in `body`, returning the new body and the set
/// of helper keys that were actually referenced.
fn instrument_ubsan_body(body: &str) -> (String, BTreeSet<String>, String) {
    let mut out = String::with_capacity(body.len() + body.len() / 8);
    let mut needed: BTreeSet<String> = BTreeSet::new();
    let mut current_fn: Option<String> = None;
    for line in body.split_inclusive('\n') {
        let line_no_nl = line.strip_suffix('\n').unwrap_or(line);
        let trimmed = line_no_nl.trim();
        if trimmed.starts_with("define ") {
            if let Some(at) = trimmed.find('@') {
                let name: String = trimmed[at + 1..]
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'))
                    .collect();
                current_fn = Some(name);
            }
        }
        if current_fn.is_some() && line_no_nl.starts_with("  %") && line_no_nl.contains(" = ") {
            let code = line_no_nl.split(';').next().unwrap_or(line_no_nl);
            for (key, args) in checks_for_line(code) {
                out.push_str(&format!("  call void @__archx_ubsan_{key}({args})\n"));
                needed.insert(key);
            }
        }
        out.push_str(line);
        if trimmed == "}" {
            current_fn = None;
        }
    }
    (out, needed, String::new())
}

fn emit_cstr_global(out: &mut String, name: &str, message: &str) {
    let mut escaped = String::new();
    for byte in message.bytes() {
        match byte {
            b'\\' => escaped.push_str("\\5C"),
            b'"' => escaped.push_str("\\22"),
            0x20..=0x7E => escaped.push(byte as char),
            other => escaped.push_str(&format!("\\{:02X}", other)),
        }
    }
    escaped.push_str("\\0A\\00");
    let len = message.len() + 2;
    out.push_str(&format!(
        "@{name} = private unnamed_addr constant [{len} x i8] c\"{escaped}\", align 1\n"
    ));
}

fn fail_call(message_kind: &str) -> String {
    format!("  call void @{UBSAN_FAIL}(ptr @{})\n", ub_msg_name(message_kind))
}

fn emit_arith_helper(out: &mut String, key: &str) {
    // key = sadd_i64 / usub_i32 / ...
    let Some((prefix, ty)) = key.split_once('_') else {
        return;
    };
    let Some(width) = int_bits(ty) else {
        return;
    };
    let intrinsic_op = match prefix {
        "sadd" => "sadd",
        "ssub" => "ssub",
        "smul" => "smul",
        "uadd" => "uadd",
        "usub" => "usub",
        "umul" => "umul",
        _ => return,
    };
    let intrinsic = format!("@llvm.{intrinsic_op}.with.overflow.{ty}");
    let message_kind = prefix;
    out.push_str(&format!(
        "define private void @__archx_ubsan_{key}({ty} %a, {ty} %b) {{\n\
         entry:\n\
         \x20 %pair = call {{ {ty}, i1 }} {intrinsic}({ty} %a, {ty} %b)\n\
         \x20 %ov = extractvalue {{ {ty}, i1 }} %pair, 1\n\
         \x20 br i1 %ov, label %fail, label %ok\n\
         fail:\n\
         {}\
         \x20 unreachable\n\
         ok:\n\
         \x20 ret void\n\
         }}\n",
        fail_call(message_kind)
    ));
    let _ = width;
}

fn emit_div_helper(out: &mut String, key: &str) {
    let Some((op, ty)) = key.split_once('_') else {
        return;
    };
    let Some(width) = int_bits(ty) else {
        return;
    };
    let signed = matches!(op, "sdiv" | "srem");
    let min = -(1i128 << (width - 1));
    out.push_str(&format!(
        "define private void @__archx_ubsan_{key}({ty} %a, {ty} %b) {{\n\
         entry:\n\
         \x20 %bz = icmp eq {ty} %b, 0\n\
         \x20 br i1 %bz, label %divzero, label %chk\n\
         chk:\n"
    ));
    if signed {
        out.push_str(&format!(
            "  %amin = icmp eq {ty} %a, {min}\n\
             \x20 %bneg = icmp eq {ty} %b, -1\n\
             \x20 %ov = and i1 %amin, %bneg\n\
             \x20 br i1 %ov, label %overflow, label %ok\n"
        ));
    } else {
        out.push_str("  br label %ok\n");
    }
    out.push_str("divzero:\n");
    out.push_str(&fail_call("divzero"));
    out.push_str("  unreachable\n");
    if signed {
        out.push_str("overflow:\n");
        out.push_str(&fail_call("sdiv"));
        out.push_str("  unreachable\n");
    }
    out.push_str("ok:\n  ret void\n}\n");
}

fn emit_shift_helper(out: &mut String, key: &str) {
    let Some((op_part, ty)) = key.rsplit_once('_') else {
        return;
    };
    let Some(width) = int_bits(ty) else {
        return;
    };
    let (base_op, extra) = if let Some(prefix) = op_part.strip_suffix("_nuw") {
        (prefix, Some("nuw"))
    } else if let Some(prefix) = op_part.strip_suffix("_nsw") {
        (prefix, Some("nsw"))
    } else {
        (op_part, None)
    };
    if !matches!(base_op, "shl" | "lshr" | "ashr") {
        return;
    }
    out.push_str(&format!(
        "define private void @__archx_ubsan_{key}({ty} %v, {ty} %amt) {{\n\
         entry:\n\
         \x20 %bad = icmp uge {ty} %amt, {width}\n\
         \x20 br i1 %bad, label %shift_bad, label %shift_ok\n\
         shift_bad:\n\
         {}\
         \x20 unreachable\n\
         shift_ok:\n",
        fail_call("shift")
    ));
    if let Some(flag) = extra {
        out.push_str(&format!(
            "  %res = shl {ty} %v, %amt\n"
        ));
        if flag == "nuw" {
            out.push_str(&format!(
                "  %back = lshr {ty} %res, %amt\n\
                 \x20 %ov = icmp ne {ty} %back, %v\n\
                 \x20 br i1 %ov, label %ovf, label %done\n"
            ));
        } else {
            out.push_str(&format!(
                "  %back = ashr {ty} %res, %amt\n\
                 \x20 %ov = icmp ne {ty} %back, %v\n\
                 \x20 br i1 %ov, label %ovf, label %done\n"
            ));
        }
        out.push_str("ovf:\n");
        out.push_str(&fail_call("shift"));
        out.push_str("  unreachable\ndone:\n  ret void\n}\n");
    } else {
        out.push_str("  ret void\n}\n");
    }
}

fn f64_bound(value: i128) -> String {
    format!("{value}.0")
}

fn emit_fp_helper(out: &mut String, key: &str) {
    let parts: Vec<&str> = key.split('_').collect();
    if parts.len() != 3 {
        return;
    }
    let op = parts[0];
    let dst_ty = parts[1];
    let src_ty = parts[2];
    let Some(width) = int_bits(dst_ty) else {
        return;
    };
    if !matches!(src_ty, "double" | "float") {
        return;
    }
    let (lo, hi) = if op == "fptosi" {
        (f64_bound(-(1i128 << (width - 1))), f64_bound(1i128 << (width - 1)))
    } else {
        ("-1.0".to_string(), f64_bound(1i128 << width))
    };
    out.push_str(&format!(
        "define private void @__archx_ubsan_{key}({src_ty} %v) {{\nentry:\n"
    ));
    let value = if src_ty == "float" {
        out.push_str("  %d = fpext float %v to double\n");
        "%d"
    } else {
        "%v"
    };
    out.push_str(&format!(
        "  %nan = fcmp uno double {value}, {value}\n"
    ));
    if op == "fptosi" {
        out.push_str(&format!(
            "  %below = fcmp olt double {value}, {lo}\n\
             \x20 %above = fcmp oge double {value}, {hi}\n"
        ));
    } else {
        out.push_str(&format!(
            "  %below = fcmp ole double {value}, {lo}\n\
             \x20 %above = fcmp oge double {value}, {hi}\n"
        ));
    }
    out.push_str(&format!(
        "  %bad1 = or i1 %below, %above\n\
         \x20 %bad = or i1 %bad1, %nan\n\
         \x20 br i1 %bad, label %fail, label %ok\n\
         fail:\n\
         {}\
         \x20 unreachable\n\
         ok:\n\
         \x20 ret void\n\
         }}\n",
        fail_call("fpcast")
    ));
}

fn emit_ubsan_helpers(body: &str, needed: &BTreeSet<String>) -> String {
    let mut out = String::new();
    if needed.is_empty() {
        return out;
    }
    let mut messages: BTreeSet<&'static str> = BTreeSet::new();
    let mut intrinsics: BTreeSet<String> = BTreeSet::new();
    for key in needed {
        if let Some((prefix, ty)) = key.split_once('_') {
            match prefix {
                "sadd" => {
                    messages.insert("sadd");
                    intrinsics.insert(format!("llvm.sadd.with.overflow.{ty}"));
                }
                "ssub" => {
                    messages.insert("ssub");
                    intrinsics.insert(format!("llvm.ssub.with.overflow.{ty}"));
                }
                "smul" => {
                    messages.insert("smul");
                    intrinsics.insert(format!("llvm.smul.with.overflow.{ty}"));
                }
                "uadd" => {
                    messages.insert("uadd");
                    intrinsics.insert(format!("llvm.uadd.with.overflow.{ty}"));
                }
                "usub" => {
                    messages.insert("usub");
                    intrinsics.insert(format!("llvm.usub.with.overflow.{ty}"));
                }
                "umul" => {
                    messages.insert("umul");
                    intrinsics.insert(format!("llvm.umul.with.overflow.{ty}"));
                }
                "sdiv" | "srem" => {
                    messages.insert("divzero");
                    messages.insert("sdiv");
                }
                "udiv" | "urem" => {
                    messages.insert("divzero");
                }
                "shl" | "lshr" | "ashr" | "shl_nuw" | "shl_nsw" => {
                    messages.insert("shift");
                }
                "fptosi" | "fptoui" => {
                    messages.insert("fpcast");
                }
                _ => {}
            }
        }
    }
    for kind in &messages {
        emit_cstr_global(&mut out, &ub_msg_name(kind), ub_msg_text(kind));
    }
    out.push_str(&format!(
        "define private void @{UBSAN_FAIL}(ptr %msg) cold noreturn {{\n\
         entry:\n\
         \x20 %r = call i32 (ptr, ...) @printf(ptr %msg)\n\
         \x20 call void @exit(i32 1)\n\
         \x20 unreachable\n\
         }}\n"
    ));
    for key in needed {
        match key.as_str() {
            k if k.starts_with("sadd_")
                || k.starts_with("ssub_")
                || k.starts_with("smul_")
                || k.starts_with("uadd_")
                || k.starts_with("usub_")
                || k.starts_with("umul_") =>
            {
                emit_arith_helper(&mut out, key)
            }
            k if k.starts_with("sdiv_")
                || k.starts_with("udiv_")
                || k.starts_with("srem_")
                || k.starts_with("urem_") =>
            {
                emit_div_helper(&mut out, key)
            }
            k if k.starts_with("shl_")
                || k.starts_with("lshr_")
                || k.starts_with("ashr_") =>
            {
                emit_shift_helper(&mut out, key)
            }
            k if k.starts_with("fptosi_") || k.starts_with("fptoui_") => {
                emit_fp_helper(&mut out, key)
            }
            _ => {}
        }
    }
    let has_decl = |name: &str| {
        body.lines().any(|line| {
            let trimmed = line.trim_start();
            trimmed.starts_with("declare ") && trimmed.contains(name)
        })
    };
    if !has_decl("@printf(") {
        out.push_str("declare i32 @printf(ptr, ...)\n");
    }
    if !has_decl("@exit(") {
        out.push_str("declare void @exit(i32) noreturn\n");
    }
    for intrinsic in intrinsics {
        if !has_decl(&format!("@{intrinsic}(")) {
            let ty = intrinsic.rsplit('.').next().unwrap_or("i64");
            out.push_str(&format!(
                "declare {{ {ty}, i1 }} @{intrinsic}({ty}, {ty}) nounwind readnone\n"
            ));
        }
    }
    out
}

fn apply_ubsan(ir: &str) -> Result<String> {
    let (body, meta) = split_module(ir);
    let (instrumented, needed, _) = instrument_ubsan_body(body);
    if needed.is_empty() {
        return Ok(ir.to_string());
    }
    let helpers = emit_ubsan_helpers(body, &needed);
    let mut out = String::with_capacity(instrumented.len() + helpers.len() + meta.len() + 16);
    out.push_str(&instrumented);
    ensure_trailing_newline(&mut out);
    out.push_str(&helpers);
    out.push_str(meta);
    Ok(out)
}
