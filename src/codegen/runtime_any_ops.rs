//! AX-060: semantics-complete dynamic `any` operation helpers.
//!
//! The helpers are generated from Rust (rather than the large raw IR templates that predated
//! AX-060) so every SSA name is unique by construction and the compatible/native branches for
//! integer growth, checked overflow, float modulo and error reporting stay readable and auditable.
//! Every helper is emitted on demand through the existing `referenced_helpers` fixpoint, so the
//! AX-020 dialect-isolation guarantee (no dead `any` runtime in a static program) is unchanged.
//!
//! Dialect contract:
//! * compat: CPython semantics — exact int/float comparisons, true division, floor `//`/`%`,
//!   arbitrary-precision int growth, lexicographic string/list order, set relations and algebra,
//!   and CPython-classified exceptions routed through `@archx_any_fail` + the pending slot;
//! * native: documented Archx semantics — trapping i64 overflow via checked intrinsics, masked
//!   shifts, IEEE `frem` for float `%`, and exit-101 traps carrying `<file>:<line>:<col>`.
use std::fmt::Write as _;

use super::runtime_any_err::*;
use super::*;

struct FnBuilder {
    name: &'static str,
    params: &'static str,
    ret: &'static str,
    allocas: String,
    body: String,
    tmp: usize,
    lbl: usize,
    pfx: &'static str,
}

impl FnBuilder {
    fn new(name: &'static str, params: &'static str, ret: &'static str, pfx: &'static str) -> Self {
        Self {
            name,
            params,
            ret,
            allocas: String::new(),
            body: String::new(),
            tmp: 0,
            lbl: 0,
            pfx,
        }
    }

    fn t(&mut self) -> String {
        self.tmp += 1;
        format!("%{}{}", self.pfx, self.tmp)
    }

    fn l(&mut self, base: &str) -> String {
        self.lbl += 1;
        format!("{base}.{}", self.lbl)
    }

    fn alloca(&mut self, ty: &str, align: u32) -> String {
        self.tmp += 1;
        let slot = format!("%{}{}_a{}", self.pfx, self.tmp, self.tmp);
        let _ = writeln!(self.allocas, "  {slot} = alloca {ty}, align {align}");
        slot
    }

    fn line(&mut self, text: &str) {
        let _ = writeln!(self.body, "  {text}");
    }

    fn label(&mut self, label: &str) {
        let _ = writeln!(self.body, "{label}:");
    }

    fn finish(self) -> String {
        format!(
            "define private fastcc {} @{}({}) {{\nentry:\n{}{}}}\n\n",
            self.ret, self.name, self.params, self.allocas, self.body
        )
    }
}

fn emit_fail_msg(
    f: &mut FnBuilder,
    kind: i64,
    pattern: i64,
    a: &str,
    b: &str,
    ret_ty: &str,
    ret_val: &str,
) {
    let msg = f.t();
    let _ = writeln!(
        f.body,
        "  {msg} = call fastcc %ArchxStr @archx_any_error_msg(i64 {pattern}, %ArchxAny {a}, %ArchxAny {b})"
    );
    let _ = writeln!(
        f.body,
        "  call fastcc void @archx_any_fail(i64 {kind}, %ArchxStr {msg})"
    );
    let _ = writeln!(f.body, "  ret {ret_ty} {ret_val}");
}

fn emit_fail_static(
    f: &mut FnBuilder,
    kind: i64,
    global_name: &str,
    ret_ty: &str,
    ret_val: &str,
) {
    let (sym, len) = static_error(global_name);
    let _ = writeln!(
        f.body,
        "  call fastcc void @archx_any_fail_static(i64 {kind}, ptr {sym}, i64 {len})"
    );
    let _ = writeln!(f.body, "  ret {ret_ty} {ret_val}");
}

fn emit_box_i64(f: &mut FnBuilder, val: &str) -> String {
    let r = f.t();
    let _ = writeln!(
        f.body,
        "  {r} = insertvalue %ArchxAny {{ i64 2, i64 0, i64 0 }}, i64 {val}, 1"
    );
    r
}

fn emit_box_float(f: &mut FnBuilder, dbl: &str) -> String {
    let bits = f.t();
    let _ = writeln!(f.body, "  {bits} = bitcast double {dbl} to i64");
    let r = f.t();
    let _ = writeln!(
        f.body,
        "  {r} = insertvalue %ArchxAny {{ i64 3, i64 0, i64 0 }}, i64 {bits}, 1"
    );
    r
}

/// Returns an i1 SSA name: is `tag` in {1 (bool), 2 (int), 3 (float), 8 (bigint)}?
fn emit_is_num(f: &mut FnBuilder, tag: &str) -> String {
    let ge = f.t();
    let _ = writeln!(f.body, "  {ge} = icmp uge i64 {tag}, 1");
    let le = f.t();
    let _ = writeln!(f.body, "  {le} = icmp ule i64 {tag}, 3");
    let small = f.t();
    let _ = writeln!(f.body, "  {small} = and i1 {ge}, {le}");
    let big = f.t();
    let _ = writeln!(f.body, "  {big} = icmp eq i64 {tag}, 8");
    let r = f.t();
    let _ = writeln!(f.body, "  {r} = or i1 {small}, {big}");
    r
}

fn emit_tag_eq(f: &mut FnBuilder, tag: &str, val: i64) -> String {
    let r = f.t();
    let _ = writeln!(f.body, "  {r} = icmp eq i64 {tag}, {val}");
    r
}

// ---------------------------------------------------------------------------------------------
// Small conversion/allocation helpers
// ---------------------------------------------------------------------------------------------

fn gen_any_from_big() -> String {
    let mut f = FnBuilder::new(
        "archx_any_from_big",
        "%ArchxBig %b",
        "%ArchxAny",
        "afb",
    );
    f.line("%v = extractvalue %ArchxBig %b, 0");
    f.line("%h = extractvalue %ArchxBig %b, 1");
    f.line("%isnull = icmp eq ptr %h, null");
    let small = f.l("small");
    let heap = f.l("heap");
    let done = f.l("done");
    f.line(&format!("br i1 %isnull, label %{small}, label %{heap}"));
    f.label(&small);
    f.line("%s0 = insertvalue %ArchxAny { i64 2, i64 0, i64 0 }, i64 %v, 1");
    f.line(&format!("br label %{done}"));
    f.label(&heap);
    f.line("%hi = ptrtoint ptr %h to i64");
    f.line("%h0 = insertvalue %ArchxAny { i64 8, i64 0, i64 0 }, i64 %v, 1");
    f.line("%h1 = insertvalue %ArchxAny %h0, i64 %hi, 2");
    f.line(&format!("br label %{done}"));
    f.label(&done);
    f.line(&format!("%r = phi %ArchxAny [ %s0, %{small} ], [ %h1, %{heap} ]"));
    f.line("ret %ArchxAny %r");
    f.finish()
}

fn gen_any_to_big() -> String {
    let mut f = FnBuilder::new("archx_any_to_big", "%ArchxAny %v", "%ArchxBig", "atb");
    f.line("%tag = extractvalue %ArchxAny %v, 0");
    f.line("%w1 = extractvalue %ArchxAny %v, 1");
    f.line("%w2 = extractvalue %ArchxAny %v, 2");
    f.line("%is8 = icmp eq i64 %tag, 8");
    let big = f.l("big");
    let small = f.l("small");
    f.line(&format!("br i1 %is8, label %{big}, label %{small}"));
    f.label(&big);
    f.line("%hp = inttoptr i64 %w2 to ptr");
    f.line("%b0 = insertvalue %ArchxBig poison, i64 %w1, 0");
    f.line("%b1 = insertvalue %ArchxBig %b0, ptr %hp, 1");
    f.line("ret %ArchxBig %b1");
    f.label(&small);
    f.line("%s0 = insertvalue %ArchxBig poison, i64 %w1, 0");
    f.line("%s1 = insertvalue %ArchxBig %s0, ptr null, 1");
    f.line("ret %ArchxBig %s1");
    f.finish()
}

fn gen_any_to_f64(compat: bool) -> String {
    let mut f = FnBuilder::new("archx_any_to_f64", "%ArchxAny %v", "double", "atf");
    f.line("%tag = extractvalue %ArchxAny %v, 0");
    f.line("%w1 = extractvalue %ArchxAny %v, 1");
    f.line("%is_f = icmp eq i64 %tag, 3");
    let flt = f.l("flt");
    let chk8 = f.l("chk8");
    let small = f.l("small");
    f.line(&format!("br i1 %is_f, label %{flt}, label %{chk8}"));
    f.label(&flt);
    f.line("%d = bitcast i64 %w1 to double");
    f.line("ret double %d");
    f.label(&chk8);
    f.line("%is8 = icmp eq i64 %tag, 8");
    if compat {
        let big = f.l("big");
        f.line(&format!("br i1 %is8, label %{big}, label %{small}"));
        f.label(&small);
        f.line("%s = sitofp i64 %w1 to double");
        f.line("ret double %s");
        f.label(&big);
        f.line("%w2 = extractvalue %ArchxAny %v, 2");
        f.line("%hp = inttoptr i64 %w2 to ptr");
        f.line("%b0 = insertvalue %ArchxBig { i64 0, ptr null }, i64 %w1, 0");
        f.line("%b1 = insertvalue %ArchxBig %b0, ptr %hp, 1");
        f.line("%bd = call fastcc double @archx_bigint_to_f64(%ArchxBig %b1)");
        f.line("%bits = bitcast double %bd to i64");
        f.line("%absb = and i64 %bits, 9223372036854775807");
        f.line("%isinf = icmp eq i64 %absb, 9218868437227405312");
        let ovf = f.l("ovf");
        let ok = f.l("ok");
        f.line(&format!("br i1 %isinf, label %{ovf}, label %{ok}"));
        f.label(&ovf);
        emit_fail_static(&mut f, KIND_OVERFLOW, "@.any.msg.bigfloat", "double", "0.0");
        f.label(&ok);
        f.line("ret double %bd");
    } else {
        f.line(&format!("br i1 %is8, label %{small}, label %{small}"));
        f.label(&small);
        f.line("%s = sitofp i64 %w1 to double");
        f.line("ret double %s");
    }
    f.finish()
}

/// Native-only checked integer exponentiation (`exp >= 0`), trapping on overflow.
fn gen_any_ipow_checked() -> String {
    let mut f = FnBuilder::new(
        "archx_any_ipow_checked",
        "i64 %base, i64 %exp",
        "i64",
        "ipo",
    );
    let acc_p = f.alloca("i64", 8);
    let base_p = f.alloca("i64", 8);
    let exp_p = f.alloca("i64", 8);
    f.line(&format!("store i64 1, ptr {acc_p}, align 8"));
    f.line(&format!("store i64 %base, ptr {base_p}, align 8"));
    f.line(&format!("store i64 %exp, ptr {exp_p}, align 8"));
    let cond = f.l("cond");
    let body = f.l("body");
    let done = f.l("done");
    let ovf = f.l("ovf");
    let step = f.l("step");
    f.line(&format!("br label %{cond}"));
    f.label(&cond);
    let e = f.t();
    let _ = writeln!(f.body, "  {e} = load i64, ptr {exp_p}, align 8");
    let gt = f.t();
    let _ = writeln!(f.body, "  {gt} = icmp sgt i64 {e}, 0");
    f.line(&format!("br i1 {gt}, label %{body}, label %{done}"));
    f.label(&body);
    let b = f.t();
    let _ = writeln!(f.body, "  {b} = load i64, ptr {base_p}, align 8");
    let acc = f.t();
    let _ = writeln!(f.body, "  {acc} = load i64, ptr {acc_p}, align 8");
    let bit = f.t();
    let _ = writeln!(f.body, "  {bit} = and i64 {e}, 1");
    let odd = f.t();
    let _ = writeln!(f.body, "  {odd} = icmp ne i64 {bit}, 0");
    let apair = f.t();
    let _ = writeln!(
        f.body,
        "  {apair} = call {{ i64, i1 }} @llvm.smul.with.overflow.i64(i64 {acc}, i64 {b})"
    );
    let prod = f.t();
    let _ = writeln!(f.body, "  {prod} = extractvalue {{ i64, i1 }} {apair}, 0");
    let aovf = f.t();
    let _ = writeln!(f.body, "  {aovf} = extractvalue {{ i64, i1 }} {apair}, 1");
    let bpair = f.t();
    let _ = writeln!(
        f.body,
        "  {bpair} = call {{ i64, i1 }} @llvm.smul.with.overflow.i64(i64 {b}, i64 {b})"
    );
    let b2 = f.t();
    let _ = writeln!(f.body, "  {b2} = extractvalue {{ i64, i1 }} {bpair}, 0");
    let bovf = f.t();
    let _ = writeln!(f.body, "  {bovf} = extractvalue {{ i64, i1 }} {bpair}, 1");
    let next_acc = f.t();
    let _ = writeln!(f.body, "  {next_acc} = select i1 {odd}, i64 {prod}, i64 {acc}");
    let e2 = f.t();
    let _ = writeln!(f.body, "  {e2} = lshr i64 {e}, 1");
    let again = f.t();
    let _ = writeln!(f.body, "  {again} = icmp ne i64 {e2}, 0");
    let use_acc = f.t();
    let _ = writeln!(f.body, "  {use_acc} = and i1 {odd}, {aovf}");
    let use_base = f.t();
    let _ = writeln!(f.body, "  {use_base} = and i1 {again}, {bovf}");
    let bad = f.t();
    let _ = writeln!(f.body, "  {bad} = or i1 {use_acc}, {use_base}");
    f.line(&format!("br i1 {bad}, label %{ovf}, label %{step}"));
    f.label(&ovf);
    emit_fail_static(&mut f, KIND_OVERFLOW, "@.any.msg.overflow", "i64", "0");
    f.label(&step);
    f.line(&format!("store i64 {next_acc}, ptr {acc_p}, align 8"));
    f.line(&format!("store i64 {b2}, ptr {base_p}, align 8"));
    f.line(&format!("store i64 {e2}, ptr {exp_p}, align 8"));
    f.line(&format!("br label %{cond}"));
    f.label(&done);
    let res = f.t();
    let _ = writeln!(f.body, "  {res} = load i64, ptr {acc_p}, align 8");
    f.line(&format!("ret i64 {res}"));
    f.finish()
}

/// Compat bigint shift by a non-negative i64 count: `shl` = multiply by 2^count, `shr` =
/// floor-divide by 2^count (CPython's sign-follows-divisor floor division matches `>>`).
fn gen_any_big_shift() -> String {
    let mut f = FnBuilder::new(
        "archx_any_big_shift",
        "%ArchxBig %base, i64 %count, i64 %op",
        "%ArchxBig",
        "abs",
    );
    let two = f.t();
    let _ = writeln!(
        f.body,
        "  {two} = insertvalue %ArchxBig {{ i64 2, ptr null }}, i64 2, 0"
    );
    let z = f.t();
    let _ = writeln!(
        f.body,
        "  {z} = insertvalue %ArchxBig {{ i64 0, ptr null }}, i64 0, 0"
    );
    let is0 = f.t();
    let _ = writeln!(f.body, "  {is0} = icmp eq i64 %count, 0");
    let zero_lbl = f.l("zero");
    let go = f.l("go");
    let done = f.l("done");
    f.line(&format!("br i1 {is0}, label %{zero_lbl}, label %{go}"));
    f.label(&zero_lbl);
    let cl = f.t();
    let _ = writeln!(
        f.body,
        "  {cl} = call fastcc %ArchxBig @archx_bigint_add(%ArchxBig %base, %ArchxBig {z})"
    );
    f.line(&format!("ret %ArchxBig {cl}"));
    f.label(&go);
    let pow2 = f.t();
    let _ = writeln!(
        f.body,
        "  {pow2} = call fastcc %ArchxBig @archx_bigint_pow(%ArchxBig {two}, i64 %count)"
    );
    let is_shl = f.t();
    let _ = writeln!(f.body, "  {is_shl} = icmp eq i64 %op, 10");
    let shl_l = f.l("shl");
    let shr_l = f.l("shr");
    f.line(&format!("br i1 {is_shl}, label %{shl_l}, label %{shr_l}"));
    f.label(&shl_l);
    let r1 = f.t();
    let _ = writeln!(
        f.body,
        "  {r1} = call fastcc %ArchxBig @archx_bigint_mul(%ArchxBig %base, %ArchxBig {pow2})"
    );
    f.line(&format!("br label %{done}"));
    f.label(&shr_l);
    let r2 = f.t();
    let _ = writeln!(
        f.body,
        "  {r2} = call fastcc %ArchxBig @archx_bigint_floordiv(%ArchxBig %base, %ArchxBig {pow2})"
    );
    f.line(&format!("br label %{done}"));
    f.label(&done);
    let res = f.t();
    let _ = writeln!(
        f.body,
        "  {res} = phi %ArchxBig [ {r1}, %{shl_l} ], [ {r2}, %{shr_l} ]"
    );
    let _ = writeln!(f.body, "  call fastcc void @archx_bigint_drop(%ArchxBig {pow2})");
    f.line(&format!("ret %ArchxBig {res}"));
    f.finish()
}

fn gen_any_wrap_list() -> String {
    let mut f = FnBuilder::new(
        "archx_any_wrap_list",
        "%ArchxVec %vec",
        "%ArchxAny",
        "awl",
    );
    f.line("%cell = call noalias align 16 ptr @malloc(i64 24)");
    f.line("%isnull = icmp eq ptr %cell, null");
    let oom = f.l("oom");
    let ok = f.l("ok");
    f.line(&format!("br i1 %isnull, label %{oom}, label %{ok}"));
    f.label(&oom);
    f.line("call void @archx_oom_fail()");
    f.line("unreachable");
    f.label(&ok);
    f.line("store %ArchxVec %vec, ptr %cell, align 8");
    f.line("%pi = ptrtoint ptr %cell to i64");
    f.line("%tagged = or i64 %pi, 1");
    f.line("%r = insertvalue %ArchxAny { i64 5, i64 0, i64 0 }, i64 %tagged, 1");
    f.line("ret %ArchxAny %r");
    f.finish()
}

fn gen_any_list_concat() -> String {
    let mut f = FnBuilder::new(
        "archx_any_list_concat",
        "%ArchxAny %a, %ArchxAny %b",
        "%ArchxAny",
        "alc",
    );
    f.line("%wa1 = extractvalue %ArchxAny %a, 1");
    f.line("%wb1 = extractvalue %ArchxAny %b, 1");
    f.line("%ra = and i64 %wa1, -4");
    f.line("%rb = and i64 %wb1, -4");
    f.line("%lpa = inttoptr i64 %ra to ptr");
    f.line("%lpb = inttoptr i64 %rb to ptr");
    f.line("%va = load %ArchxVec, ptr %lpa, align 8");
    f.line("%vb = load %ArchxVec, ptr %lpb, align 8");
    f.line("%la = extractvalue %ArchxVec %va, 0");
    f.line("%lb = extractvalue %ArchxVec %vb, 0");
    f.line("%da = extractvalue %ArchxVec %va, 2");
    f.line("%db = extractvalue %ArchxVec %vb, 2");
    f.line("%total = add i64 %la, %lb");
    f.line("%toobig = icmp ugt i64 %total, 140737488355328");
    let oom = f.l("oom");
    let ok = f.l("ok");
    f.line(&format!("br i1 %toobig, label %{oom}, label %{ok}"));
    f.label(&oom);
    f.line("call void @archx_oom_fail()");
    f.line("unreachable");
    f.label(&ok);
    f.line("%bytes = mul i64 %total, 24");
    f.line("%dst = call noalias align 16 ptr @malloc(i64 %bytes)");
    f.line("%dnull = icmp eq ptr %dst, null");
    let oom2 = f.l("oom2");
    let alloc_ok = f.l("allocok");
    f.line(&format!("br i1 %dnull, label %{oom2}, label %{alloc_ok}"));
    f.label(&oom2);
    f.line("call void @archx_oom_fail()");
    f.line("unreachable");
    f.label(&alloc_ok);
    let i1p = f.alloca("i64", 8);
    f.line(&format!("store i64 0, ptr {i1p}, align 8"));
    let c1 = f.l("c1");
    let b1 = f.l("b1");
    let d1 = f.l("d1");
    f.line(&format!("br label %{c1}"));
    f.label(&c1);
    let i1v = f.t();
    let _ = writeln!(f.body, "  {i1v} = load i64, ptr {i1p}, align 8");
    let m1 = f.t();
    let _ = writeln!(f.body, "  {m1} = icmp slt i64 {i1v}, %la");
    f.line(&format!("br i1 {m1}, label %{b1}, label %{d1}"));
    f.label(&b1);
    let pa = f.t();
    let _ = writeln!(
        f.body,
        "  {pa} = getelementptr inbounds %ArchxAny, ptr %da, i64 {i1v}"
    );
    let ea = f.t();
    let _ = writeln!(f.body, "  {ea} = load %ArchxAny, ptr {pa}, align 8");
    let ca = f.t();
    let _ = writeln!(
        f.body,
        "  {ca} = call fastcc %ArchxAny @archx_any_clone(%ArchxAny {ea})"
    );
    let dp = f.t();
    let _ = writeln!(
        f.body,
        "  {dp} = getelementptr inbounds %ArchxAny, ptr %dst, i64 {i1v}"
    );
    f.line(&format!("store %ArchxAny {ca}, ptr {dp}, align 8"));
    let nx = f.t();
    let _ = writeln!(f.body, "  {nx} = add i64 {i1v}, 1");
    f.line(&format!("store i64 {nx}, ptr {i1p}, align 8"));
    f.line(&format!("br label %{c1}"));
    f.label(&d1);
    let i2p = f.alloca("i64", 8);
    f.line(&format!("store i64 0, ptr {i2p}, align 8"));
    let c2 = f.l("c2");
    let b2 = f.l("b2");
    let d2 = f.l("d2");
    f.line(&format!("br label %{c2}"));
    f.label(&c2);
    let i2v = f.t();
    let _ = writeln!(f.body, "  {i2v} = load i64, ptr {i2p}, align 8");
    let m2 = f.t();
    let _ = writeln!(f.body, "  {m2} = icmp slt i64 {i2v}, %lb");
    f.line(&format!("br i1 {m2}, label %{b2}, label %{d2}"));
    f.label(&b2);
    let pb = f.t();
    let _ = writeln!(
        f.body,
        "  {pb} = getelementptr inbounds %ArchxAny, ptr %db, i64 {i2v}"
    );
    let eb = f.t();
    let _ = writeln!(f.body, "  {eb} = load %ArchxAny, ptr {pb}, align 8");
    let cb = f.t();
    let _ = writeln!(
        f.body,
        "  {cb} = call fastcc %ArchxAny @archx_any_clone(%ArchxAny {eb})"
    );
    let off = f.t();
    let _ = writeln!(f.body, "  {off} = add i64 %la, {i2v}");
    let dp2 = f.t();
    let _ = writeln!(
        f.body,
        "  {dp2} = getelementptr inbounds %ArchxAny, ptr %dst, i64 {off}"
    );
    f.line(&format!("store %ArchxAny {cb}, ptr {dp2}, align 8"));
    let nx2 = f.t();
    let _ = writeln!(f.body, "  {nx2} = add i64 {i2v}, 1");
    f.line(&format!("store i64 {nx2}, ptr {i2p}, align 8"));
    f.line(&format!("br label %{c2}"));
    f.label(&d2);
    f.line("%v0 = insertvalue %ArchxVec poison, i64 %total, 0");
    f.line("%v1 = insertvalue %ArchxVec %v0, i64 %total, 1");
    f.line("%v2 = insertvalue %ArchxVec %v1, ptr %dst, 2");
    f.line("%out = call fastcc %ArchxAny @archx_any_wrap_list(%ArchxVec %v2)");
    f.line("ret %ArchxAny %out");
    f.finish()
}

fn gen_any_list_repeat() -> String {
    let mut f = FnBuilder::new(
        "archx_any_list_repeat",
        "%ArchxAny %list, i64 %count",
        "%ArchxAny",
        "alr",
    );
    f.line("%w1 = extractvalue %ArchxAny %list, 1");
    f.line("%raw = and i64 %w1, -4");
    f.line("%cell = inttoptr i64 %raw to ptr");
    f.line("%vec = load %ArchxVec, ptr %cell, align 8");
    f.line("%len = extractvalue %ArchxVec %vec, 0");
    f.line("%src = extractvalue %ArchxVec %vec, 2");
    let pos = f.l("pos");
    let empty = f.l("empty");
    let build = f.l("build");
    let oom = f.l("oom");
    let done = f.l("done");
    f.line("%ispos = icmp sgt i64 %count, 0");
    f.line(&format!("br i1 %ispos, label %{pos}, label %{empty}"));
    f.label(&pos);
    f.line("%haslen = icmp sgt i64 %len, 0");
    f.line(&format!("br i1 %haslen, label %{build}, label %{empty}"));
    f.label(&build);
    f.line("%total = mul i64 %len, %count");
    f.line("%badcount = icmp sgt i64 %count, 140737488355328");
    f.line("%badlen = icmp ugt i64 %total, 140737488355328");
    f.line("%badmul = icmp slt i64 %total, 0");
    f.line("%bad0 = or i1 %badcount, %badlen");
    f.line("%bad = or i1 %bad0, %badmul");
    f.line(&format!("br i1 %bad, label %{oom}, label %{done}"));
    f.label(&oom);
    f.line("call void @archx_oom_fail()");
    f.line("unreachable");
    f.label(&done);
    f.line("%bytes = mul i64 %total, 24");
    f.line("%dst = call noalias align 16 ptr @malloc(i64 %bytes)");
    f.line("%dnull = icmp eq ptr %dst, null");
    let oom2 = f.l("oom2");
    let allocok = f.l("allocok");
    f.line(&format!("br i1 %dnull, label %{oom2}, label %{allocok}"));
    f.label(&oom2);
    f.line("call void @archx_oom_fail()");
    f.line("unreachable");
    f.label(&allocok);
    let ip = f.alloca("i64", 8);
    f.line(&format!("store i64 0, ptr {ip}, align 8"));
    let cond = f.l("cond");
    let body = f.l("body");
    let fin = f.l("fin");
    f.line(&format!("br label %{cond}"));
    f.label(&cond);
    let iv = f.t();
    let _ = writeln!(f.body, "  {iv} = load i64, ptr {ip}, align 8");
    let more = f.t();
    let _ = writeln!(f.body, "  {more} = icmp slt i64 {iv}, %total");
    f.line(&format!("br i1 {more}, label %{body}, label %{fin}"));
    f.label(&body);
    let si = f.t();
    let _ = writeln!(f.body, "  {si} = srem i64 {iv}, %len");
    let sp = f.t();
    let _ = writeln!(
        f.body,
        "  {sp} = getelementptr inbounds %ArchxAny, ptr %src, i64 {si}"
    );
    let ev = f.t();
    let _ = writeln!(f.body, "  {ev} = load %ArchxAny, ptr {sp}, align 8");
    let cv = f.t();
    let _ = writeln!(
        f.body,
        "  {cv} = call fastcc %ArchxAny @archx_any_clone(%ArchxAny {ev})"
    );
    let dp = f.t();
    let _ = writeln!(
        f.body,
        "  {dp} = getelementptr inbounds %ArchxAny, ptr %dst, i64 {iv}"
    );
    f.line(&format!("store %ArchxAny {cv}, ptr {dp}, align 8"));
    let nx = f.t();
    let _ = writeln!(f.body, "  {nx} = add i64 {iv}, 1");
    f.line(&format!("store i64 {nx}, ptr {ip}, align 8"));
    f.line(&format!("br label %{cond}"));
    f.label(&fin);
    f.line("%v0 = insertvalue %ArchxVec poison, i64 %total, 0");
    f.line("%v1 = insertvalue %ArchxVec %v0, i64 %total, 1");
    f.line("%v2 = insertvalue %ArchxVec %v1, ptr %dst, 2");
    f.line("%out = call fastcc %ArchxAny @archx_any_wrap_list(%ArchxVec %v2)");
    f.line("ret %ArchxAny %out");
    f.label(&empty);
    f.line("%e0 = insertvalue %ArchxVec poison, i64 0, 0");
    f.line("%e1 = insertvalue %ArchxVec %e0, i64 0, 1");
    f.line("%e2 = insertvalue %ArchxVec %e1, ptr null, 2");
    f.line("%eo = call fastcc %ArchxAny @archx_any_wrap_list(%ArchxVec %e2)");
    f.line("ret %ArchxAny %eo");
    f.finish()
}

/// Appends a loop that inserts every key from `keys_ptr[0..len]` into `set`, optionally only when
/// membership in `filter_w1` matches `want_present`.
fn emit_set_insert_loop(
    f: &mut FnBuilder,
    keys_ptr: &str,
    len: &str,
    set_val: &str,
    filter: Option<&str>,
    want_present: bool,
) {
    let ip = f.alloca("i64", 8);
    f.line(&format!("store i64 0, ptr {ip}, align 8"));
    let cond = f.l("icond");
    let body = f.l("ibody");
    let step = f.l("istep");
    let done = f.l("idone");
    f.line(&format!("br label %{cond}"));
    f.label(&cond);
    let iv = f.t();
    let _ = writeln!(f.body, "  {iv} = load i64, ptr {ip}, align 8");
    let more = f.t();
    let _ = writeln!(f.body, "  {more} = icmp slt i64 {iv}, {len}");
    f.line(&format!("br i1 {more}, label %{body}, label %{done}"));
    f.label(&body);
    let kp = f.t();
    let _ = writeln!(
        f.body,
        "  {kp} = getelementptr inbounds %ArchxAny, ptr {keys_ptr}, i64 {iv}"
    );
    let kv = f.t();
    let _ = writeln!(f.body, "  {kv} = load %ArchxAny, ptr {kp}, align 8");
    if let Some(fw1) = filter {
        let idx = f.t();
        let _ = writeln!(
            f.body,
            "  {idx} = call fastcc i64 @archx_dict_lookup_any(i64 {fw1}, %ArchxAny {kv})"
        );
        let found = f.t();
        let _ = writeln!(f.body, "  {found} = icmp sge i64 {idx}, 0");
        let do_lbl = f.l("do");
        let skip_lbl = f.l("skip");
        if want_present {
            f.line(&format!("br i1 {found}, label %{do_lbl}, label %{skip_lbl}"));
        } else {
            f.line(&format!("br i1 {found}, label %{skip_lbl}, label %{do_lbl}"));
        }
        f.label(&do_lbl);
        let up = f.t();
        let _ = writeln!(
            f.body,
            "  {up} = call fastcc {{ i64, i1 }} @archx_dict_upsert_any(i64 {set_val}, %ArchxAny {kv})"
        );
        f.line(&format!("br label %{step}"));
        f.label(&skip_lbl);
        f.line(&format!("br label %{step}"));
    } else {
        let up = f.t();
        let _ = writeln!(
            f.body,
            "  {up} = call fastcc {{ i64, i1 }} @archx_dict_upsert_any(i64 {set_val}, %ArchxAny {kv})"
        );
        f.line(&format!("br label %{step}"));
    }
    f.label(&step);
    let nx = f.t();
    let _ = writeln!(f.body, "  {nx} = add i64 {iv}, 1");
    f.line(&format!("store i64 {nx}, ptr {ip}, align 8"));
    f.line(&format!("br label %{cond}"));
    f.label(&done);
}

/// Set algebra for `-`, `&`, `|`, `^`: op 0 = difference, 1 = intersection, 2 = union,
/// 3 = symmetric difference.
fn gen_any_set_op() -> String {
    let mut f = FnBuilder::new(
        "archx_any_set_op",
        "%ArchxAny %a, %ArchxAny %b, i64 %op, ptr %reg",
        "%ArchxAny",
        "aso",
    );
    f.line("%wa1 = extractvalue %ArchxAny %a, 1");
    f.line("%wb1 = extractvalue %ArchxAny %b, 1");
    f.line("%ra = and i64 %wa1, -4");
    f.line("%rb = and i64 %wb1, -4");
    f.line("%ha = inttoptr i64 %ra to ptr");
    f.line("%hb = inttoptr i64 %rb to ptr");
    f.line("%la = load i64, ptr %ha, align 8");
    f.line("%lb = load i64, ptr %hb, align 8");
    f.line("%akp = getelementptr inbounds %ArchxDictHdr, ptr %ha, i32 0, i32 5");
    f.line("%bkp = getelementptr inbounds %ArchxDictHdr, ptr %hb, i32 0, i32 5");
    f.line("%akeys = load ptr, ptr %akp, align 8");
    f.line("%bkeys = load ptr, ptr %bkp, align 8");
    let meta = 2i64 | (24i64 << 8);
    f.line(&format!(
        "%set = call fastcc i64 @archx_dict_new(i64 {meta}, ptr %reg)"
    ));
    let op_union = f.l("union");
    let op_inter = f.l("inter");
    let op_xor = f.l("xor");
    let c0 = f.t();
    let _ = writeln!(f.body, "  {c0} = icmp eq i64 %op, 2");
    let not0 = f.l("notu");
    f.line(&format!("br i1 {c0}, label %{op_union}, label %{not0}"));
    f.label(&not0);
    let c1 = f.t();
    let _ = writeln!(f.body, "  {c1} = icmp eq i64 %op, 1");
    let not1 = f.l("noti");
    f.line(&format!("br i1 {c1}, label %{op_inter}, label %{not1}"));
    f.label(&not1);
    let c3 = f.t();
    let _ = writeln!(f.body, "  {c3} = icmp eq i64 %op, 3");
    f.line(&format!("br i1 {c3}, label %{op_xor}, label %{op_inter}"));
    // no unions result block pattern: build result then branch to finish with phi? simpler
    // each branch boxes and returns directly via a shared wrap helper.
    let finish = f.l("finish");
    // Because we return directly, each path emits its own insertvalue+ret.
    f.label(&op_union);
    emit_set_insert_loop(&mut f, "%akeys", "%la", "%set", None, true);
    emit_set_insert_loop(&mut f, "%bkeys", "%lb", "%set", None, true);
    f.line("%us0 = insertvalue %ArchxAny { i64 7, i64 0, i64 0 }, i64 %set, 1");
    f.line("ret %ArchxAny %us0");
    f.label(&op_inter);
    // op==0 difference also funnels here: want_present = (op != 0)
    let is_diff = f.t();
    let _ = writeln!(f.body, "  {is_diff} = icmp eq i64 %op, 0");
    let inter_body = f.l("inter_body");
    let diff_body = f.l("diff_body");
    f.line(&format!(
        "br i1 {is_diff}, label %{diff_body}, label %{inter_body}"
    ));
    f.label(&inter_body);
    emit_set_insert_loop(&mut f, "%akeys", "%la", "%set", Some("%wb1"), true);
    f.line("%is0 = insertvalue %ArchxAny { i64 7, i64 0, i64 0 }, i64 %set, 1");
    f.line("ret %ArchxAny %is0");
    f.label(&diff_body);
    emit_set_insert_loop(&mut f, "%akeys", "%la", "%set", Some("%wb1"), false);
    f.line("%ds0 = insertvalue %ArchxAny { i64 7, i64 0, i64 0 }, i64 %set, 1");
    f.line("ret %ArchxAny %ds0");
    f.label(&op_xor);
    emit_set_insert_loop(&mut f, "%akeys", "%la", "%set", Some("%wb1"), false);
    emit_set_insert_loop(&mut f, "%bkeys", "%lb", "%set", Some("%wa1"), false);
    f.line("%xs0 = insertvalue %ArchxAny { i64 7, i64 0, i64 0 }, i64 %set, 1");
    f.line("ret %ArchxAny %xs0");
    f.label(&finish);
    f.line("ret %ArchxAny zeroinitializer");
    f.finish()
}

fn pack_small_big(f: &mut FnBuilder, val: &str) -> String {
    let r = f.t();
    let _ = writeln!(
        f.body,
        "  {r} = insertvalue %ArchxBig {{ i64 0, ptr null }}, i64 {val}, 0"
    );
    r
}

fn gen_any_eq() -> String {
    let mut f = FnBuilder::new(
        "archx_any_eq",
        "%ArchxAny %a, %ArchxAny %b",
        "i1",
        "aeq",
    );
    f.line("%ta = extractvalue %ArchxAny %a, 0");
    f.line("%tb = extractvalue %ArchxAny %b, 0");
    f.line("%wa1 = extractvalue %ArchxAny %a, 1");
    f.line("%wb1 = extractvalue %ArchxAny %b, 1");
    let na = emit_is_num(&mut f, "%ta");
    let nb = emit_is_num(&mut f, "%tb");
    let both_num = f.t();
    let _ = writeln!(f.body, "  {both_num} = and i1 {na}, {nb}");
    let num_lbl = f.l("num");
    let same_lbl = f.l("same");
    f.line(&format!(
        "br i1 {both_num}, label %{num_lbl}, label %{same_lbl}"
    ));

    // --- numeric equality: compare in the exact mathematical domain ---
    f.label(&num_lbl);
    let a8 = emit_tag_eq(&mut f, "%ta", 8);
    let b8 = emit_tag_eq(&mut f, "%tb", 8);
    let any_big = f.t();
    let _ = writeln!(f.body, "  {any_big} = or i1 {a8}, {b8}");
    let big_lbl = f.l("num_big");
    let chk_flt = f.l("num_chkflt");
    f.line(&format!(
        "br i1 {any_big}, label %{big_lbl}, label %{chk_flt}"
    ));
    f.label(&big_lbl);
    let baf = emit_tag_eq(&mut f, "%ta", 3);
    let bbf = emit_tag_eq(&mut f, "%tb", 3);
    let any_flt = f.t();
    let _ = writeln!(f.body, "  {any_flt} = or i1 {baf}, {bbf}");
    let big_flt = f.l("big_flt");
    let big_int = f.l("big_int");
    f.line(&format!(
        "br i1 {any_flt}, label %{big_flt}, label %{big_int}"
    ));
    f.label(&big_flt);
    let a_is_flt = f.l("a_flt");
    let b_is_flt = f.l("b_flt");
    f.line(&format!(
        "br i1 {baf}, label %{a_is_flt}, label %{b_is_flt}"
    ));
    f.label(&a_is_flt);
    let bb_big = f.t();
    let _ = writeln!(
        f.body,
        "  {bb_big} = call fastcc %ArchxBig @archx_any_to_big(%ArchxAny %b)"
    );
    let fa = f.t();
    let _ = writeln!(f.body, "  {fa} = bitcast i64 %wa1 to double");
    let c1 = f.t();
    let _ = writeln!(
        f.body,
        "  {c1} = call fastcc i64 @archx_bigint_cmp_f64(%ArchxBig {bb_big}, double {fa})"
    );
    let e1 = f.t();
    let _ = writeln!(f.body, "  {e1} = icmp eq i64 {c1}, 0");
    f.line(&format!("ret i1 {e1}"));
    f.label(&b_is_flt);
    let ab_big = f.t();
    let _ = writeln!(
        f.body,
        "  {ab_big} = call fastcc %ArchxBig @archx_any_to_big(%ArchxAny %a)"
    );
    let fb = f.t();
    let _ = writeln!(f.body, "  {fb} = bitcast i64 %wb1 to double");
    let c2 = f.t();
    let _ = writeln!(
        f.body,
        "  {c2} = call fastcc i64 @archx_bigint_cmp_f64(%ArchxBig {ab_big}, double {fb})"
    );
    let e2 = f.t();
    let _ = writeln!(f.body, "  {e2} = icmp eq i64 {c2}, 0");
    f.line(&format!("ret i1 {e2}"));
    f.label(&big_int);
    let abi = f.t();
    let _ = writeln!(
        f.body,
        "  {abi} = call fastcc %ArchxBig @archx_any_to_big(%ArchxAny %a)"
    );
    let bbi = f.t();
    let _ = writeln!(
        f.body,
        "  {bbi} = call fastcc %ArchxBig @archx_any_to_big(%ArchxAny %b)"
    );
    let ci = f.t();
    let _ = writeln!(
        f.body,
        "  {ci} = call fastcc i64 @archx_bigint_cmp(%ArchxBig {abi}, %ArchxBig {bbi})"
    );
    let ei = f.t();
    let _ = writeln!(f.body, "  {ei} = icmp eq i64 {ci}, 0");
    f.line(&format!("ret i1 {ei}"));

    f.label(&chk_flt);
    let af = emit_tag_eq(&mut f, "%ta", 3);
    let bf = emit_tag_eq(&mut f, "%tb", 3);
    let anyf = f.t();
    let _ = writeln!(f.body, "  {anyf} = or i1 {af}, {bf}");
    let flt_lbl = f.l("num_flt");
    let int_lbl = f.l("num_int");
    f.line(&format!(
        "br i1 {anyf}, label %{flt_lbl}, label %{int_lbl}"
    ));
    f.label(&flt_lbl);
    let bothf = f.t();
    let _ = writeln!(f.body, "  {bothf} = and i1 {af}, {bf}");
    let ff_lbl = f.l("ff");
    let mf_lbl = f.l("mf");
    f.line(&format!(
        "br i1 {bothf}, label %{ff_lbl}, label %{mf_lbl}"
    ));
    f.label(&ff_lbl);
    let dfa = f.t();
    let _ = writeln!(f.body, "  {dfa} = bitcast i64 %wa1 to double");
    let dfb = f.t();
    let _ = writeln!(f.body, "  {dfb} = bitcast i64 %wb1 to double");
    let feq = f.t();
    let _ = writeln!(f.body, "  {feq} = fcmp oeq double {dfa}, {dfb}");
    f.line(&format!("ret i1 {feq}"));
    f.label(&mf_lbl);
    let a_float_branch = f.l("a_float");
    let b_float_branch = f.l("b_float");
    f.line(&format!(
        "br i1 {af}, label %{a_float_branch}, label %{b_float_branch}"
    ));
    f.label(&a_float_branch);
    let fva = f.t();
    let _ = writeln!(f.body, "  {fva} = bitcast i64 %wa1 to double");
    let mc1 = f.t();
    let _ = writeln!(
        f.body,
        "  {mc1} = call fastcc i64 @archx_cmp_i64_f64(i64 %wb1, double {fva})"
    );
    let me1 = f.t();
    let _ = writeln!(f.body, "  {me1} = icmp eq i64 {mc1}, 0");
    f.line(&format!("ret i1 {me1}"));
    f.label(&b_float_branch);
    let fvb = f.t();
    let _ = writeln!(f.body, "  {fvb} = bitcast i64 %wb1 to double");
    let mc2 = f.t();
    let _ = writeln!(
        f.body,
        "  {mc2} = call fastcc i64 @archx_cmp_i64_f64(i64 %wa1, double {fvb})"
    );
    let me2 = f.t();
    let _ = writeln!(f.body, "  {me2} = icmp eq i64 {mc2}, 0");
    f.line(&format!("ret i1 {me2}"));
    f.label(&int_lbl);
    let ieq = f.t();
    let _ = writeln!(f.body, "  {ieq} = icmp eq i64 %wa1, %wb1");
    f.line(&format!("ret i1 {ieq}"));

    // --- same tag dispatch ---
    f.label(&same_lbl);
    let teq = f.t();
    let _ = writeln!(f.body, "  {teq} = icmp eq i64 %ta, %tb");
    let by_tag = f.l("by_tag");
    let ret_f = f.l("ret_f");
    f.line(&format!(
        "br i1 {teq}, label %{by_tag}, label %{ret_f}"
    ));
    f.label(&ret_f);
    f.line("ret i1 false");
    f.label(&by_tag);
    let chk_str = f.l("chk_str");
    let is_none = emit_tag_eq(&mut f, "%ta", 0);
    let ret_t = f.l("ret_t");
    f.line(&format!(
        "br i1 {is_none}, label %{ret_t}, label %{chk_str}"
    ));
    f.label(&ret_t);
    f.line("ret i1 true");
    f.label(&chk_str);
    let is_str = emit_tag_eq(&mut f, "%ta", 4);
    let str_lbl = f.l("eq_str");
    let chk_list = f.l("chk_list");
    f.line(&format!(
        "br i1 {is_str}, label %{str_lbl}, label %{chk_list}"
    ));
    f.label(&str_lbl);
    f.line("%sa2 = extractvalue %ArchxAny %a, 2");
    f.line("%sb2 = extractvalue %ArchxAny %b, 2");
    f.line("%sa0 = insertvalue %ArchxStr poison, i64 %wa1, 0");
    f.line("%sa1 = insertvalue %ArchxStr %sa0, i64 %sa2, 1");
    f.line("%sb0 = insertvalue %ArchxStr poison, i64 %wb1, 0");
    f.line("%sb1 = insertvalue %ArchxStr %sb0, i64 %sb2, 1");
    let seq = f.t();
    let _ = writeln!(
        f.body,
        "  {seq} = call fastcc i1 @archx_str_eq(%ArchxStr %sa1, %ArchxStr %sb1)"
    );
    f.line(&format!("ret i1 {seq}"));
    f.label(&chk_list);
    let is_list5 = emit_tag_eq(&mut f, "%ta", 5);
    // AX-054 compat tuples share the 24-byte cell layout with lists; tag 10 distinguishes them
    // at the type level, but same-tag sequence equality has identical element semantics.
    let is_tuple10 = emit_tag_eq(&mut f, "%ta", 10);
    let is_list = f.t();
    let _ = writeln!(f.body, "  {is_list} = or i1 {is_list5}, {is_tuple10}");
    let list_lbl = f.l("eq_list");
    let chk_ds = f.l("chk_ds");
    f.line(&format!(
        "br i1 {is_list}, label %{list_lbl}, label %{chk_ds}"
    ));
    f.label(&list_lbl);
    f.line("%lra = and i64 %wa1, -4");
    f.line("%lrb = and i64 %wb1, -4");
    f.line("%lpa = inttoptr i64 %lra to ptr");
    f.line("%lpb = inttoptr i64 %lrb to ptr");
    f.line("%lva = load %ArchxVec, ptr %lpa, align 8");
    f.line("%lvb = load %ArchxVec, ptr %lpb, align 8");
    f.line("%lla = extractvalue %ArchxVec %lva, 0");
    f.line("%llb = extractvalue %ArchxVec %lvb, 0");
    let llen_eq = f.t();
    let _ = writeln!(f.body, "  {llen_eq} = icmp eq i64 %lla, %llb");
    let lloop_init = f.l("leq_init");
    let lret_f = f.l("leq_false");
    f.line(&format!(
        "br i1 {llen_eq}, label %{lloop_init}, label %{lret_f}"
    ));
    f.label(&lret_f);
    f.line("ret i1 false");
    f.label(&lloop_init);
    f.line("%lda = extractvalue %ArchxVec %lva, 2");
    f.line("%ldb = extractvalue %ArchxVec %lvb, 2");
    let ip = f.alloca("i64", 8);
    f.line(&format!("store i64 0, ptr {ip}, align 8"));
    let lcond = f.l("leq_cond");
    let lbody = f.l("leq_body");
    let lnext = f.l("leq_next");
    let ltrue = f.l("leq_true");
    f.line(&format!("br label %{lcond}"));
    f.label(&lcond);
    let li = f.t();
    let _ = writeln!(f.body, "  {li} = load i64, ptr {ip}, align 8");
    let lmore = f.t();
    let _ = writeln!(f.body, "  {lmore} = icmp slt i64 {li}, %lla");
    f.line(&format!(
        "br i1 {lmore}, label %{lbody}, label %{ltrue}"
    ));
    f.label(&lbody);
    let lea = f.t();
    let _ = writeln!(
        f.body,
        "  {lea} = getelementptr inbounds %ArchxAny, ptr %lda, i64 {li}"
    );
    let vea = f.t();
    let _ = writeln!(f.body, "  {vea} = load %ArchxAny, ptr {lea}, align 8");
    let leb = f.t();
    let _ = writeln!(
        f.body,
        "  {leb} = getelementptr inbounds %ArchxAny, ptr %ldb, i64 {li}"
    );
    let veb = f.t();
    let _ = writeln!(f.body, "  {veb} = load %ArchxAny, ptr {leb}, align 8");
    let eeq = f.t();
    let _ = writeln!(
        f.body,
        "  {eeq} = call fastcc i1 @archx_any_eq(%ArchxAny {vea}, %ArchxAny {veb})"
    );
    f.line(&format!(
        "br i1 {eeq}, label %{lnext}, label %{lret_f}"
    ));
    f.label(&lnext);
    let lin = f.t();
    let _ = writeln!(f.body, "  {lin} = add i64 {li}, 1");
    f.line(&format!("store i64 {lin}, ptr {ip}, align 8"));
    f.line(&format!("br label %{lcond}"));
    f.label(&ltrue);
    f.line("ret i1 true");

    f.label(&chk_ds);
    let is_dict = emit_tag_eq(&mut f, "%ta", 6);
    let is_set = emit_tag_eq(&mut f, "%ta", 7);
    let is_ds = f.t();
    let _ = writeln!(f.body, "  {is_ds} = or i1 {is_dict}, {is_set}");
    let ds_lbl = f.l("eq_ds");
    let chk_fn = f.l("chk_fn");
    f.line(&format!(
        "br i1 {is_ds}, label %{ds_lbl}, label %{chk_fn}"
    ));
    f.label(&ds_lbl);
    f.line("%dra = and i64 %wa1, -4");
    f.line("%drb = and i64 %wb1, -4");
    f.line("%dha = inttoptr i64 %dra to ptr");
    f.line("%dhb = inttoptr i64 %drb to ptr");
    f.line("%dla = load i64, ptr %dha, align 8");
    f.line("%dlb = load i64, ptr %dhb, align 8");
    let dlen_eq = f.t();
    let _ = writeln!(f.body, "  {dlen_eq} = icmp eq i64 %dla, %dlb");
    let dinit = f.l("deq_init");
    let dret_f = f.l("deq_false");
    f.line(&format!(
        "br i1 {dlen_eq}, label %{dinit}, label %{dret_f}"
    ));
    f.label(&dret_f);
    f.line("ret i1 false");
    f.label(&dinit);
    f.line("%akp_p = getelementptr inbounds %ArchxDictHdr, ptr %dha, i32 0, i32 5");
    f.line("%avp_p = getelementptr inbounds %ArchxDictHdr, ptr %dha, i32 0, i32 6");
    f.line("%bvp_p = getelementptr inbounds %ArchxDictHdr, ptr %dhb, i32 0, i32 6");
    f.line("%akeys = load ptr, ptr %akp_p, align 8");
    f.line("%avals = load ptr, ptr %avp_p, align 8");
    f.line("%bvals = load ptr, ptr %bvp_p, align 8");
    let dip = f.alloca("i64", 8);
    f.line(&format!("store i64 0, ptr {dip}, align 8"));
    let dcond = f.l("deq_cond");
    let dbody = f.l("deq_body");
    let dnext = f.l("deq_next");
    let dtrue = f.l("deq_true");
    f.line(&format!("br label %{dcond}"));
    f.label(&dcond);
    let di = f.t();
    let _ = writeln!(f.body, "  {di} = load i64, ptr {dip}, align 8");
    let dmore = f.t();
    let _ = writeln!(f.body, "  {dmore} = icmp slt i64 {di}, %dla");
    f.line(&format!(
        "br i1 {dmore}, label %{dbody}, label %{dtrue}"
    ));
    f.label(&dbody);
    let akp = f.t();
    let _ = writeln!(
        f.body,
        "  {akp} = getelementptr inbounds %ArchxAny, ptr %akeys, i64 {di}"
    );
    let ak = f.t();
    let _ = writeln!(f.body, "  {ak} = load %ArchxAny, ptr {akp}, align 8");
    let bidx = f.t();
    let _ = writeln!(
        f.body,
        "  {bidx} = call fastcc i64 @archx_dict_lookup_any(i64 %wb1, %ArchxAny {ak})"
    );
    let found = f.t();
    let _ = writeln!(f.body, "  {found} = icmp sge i64 {bidx}, 0");
    let dchk_val = f.l("deq_chkval");
    f.line(&format!(
        "br i1 {found}, label %{dchk_val}, label %{dret_f}"
    ));
    f.label(&dchk_val);
    let dval_lbl = f.l("deq_val");
    f.line(&format!(
        "br i1 {is_dict}, label %{dval_lbl}, label %{dnext}"
    ));
    f.label(&dval_lbl);
    let avp = f.t();
    let _ = writeln!(
        f.body,
        "  {avp} = getelementptr inbounds %ArchxAny, ptr %avals, i64 {di}"
    );
    let av = f.t();
    let _ = writeln!(f.body, "  {av} = load %ArchxAny, ptr {avp}, align 8");
    let bvp = f.t();
    let _ = writeln!(
        f.body,
        "  {bvp} = getelementptr inbounds %ArchxAny, ptr %bvals, i64 {bidx}"
    );
    let bv = f.t();
    let _ = writeln!(f.body, "  {bv} = load %ArchxAny, ptr {bvp}, align 8");
    let veq = f.t();
    let _ = writeln!(
        f.body,
        "  {veq} = call fastcc i1 @archx_any_eq(%ArchxAny {av}, %ArchxAny {bv})"
    );
    f.line(&format!(
        "br i1 {veq}, label %{dnext}, label %{dret_f}"
    ));
    f.label(&dnext);
    let din = f.t();
    let _ = writeln!(f.body, "  {din} = add i64 {di}, 1");
    f.line(&format!("store i64 {din}, ptr {dip}, align 8"));
    f.line(&format!("br label %{dcond}"));
    f.label(&dtrue);
    f.line("ret i1 true");

    f.label(&chk_fn);
    let is_fn = emit_tag_eq(&mut f, "%ta", 9);
    let fn_lbl = f.l("eq_fn");
    let other_lbl = f.l("eq_other");
    f.line(&format!(
        "br i1 {is_fn}, label %{fn_lbl}, label %{other_lbl}"
    ));
    f.label(&fn_lbl);
    let feqv = f.t();
    let _ = writeln!(f.body, "  {feqv} = icmp eq i64 %wa1, %wb1");
    f.line(&format!("ret i1 {feqv}"));
    f.label(&other_lbl);
    let is_user = emit_tag_eq(&mut f, "%ta", 11);
    let user_l = f.l("eq_user");
    let chk_boxed = f.l("eq_chk_boxed");
    f.line(&format!(
        "br i1 {is_user}, label %{user_l}, label %{chk_boxed}"
    ));
    f.label(&user_l);
    f.line("%ua2 = extractvalue %ArchxAny %a, 2");
    f.line("%ub2 = extractvalue %ArchxAny %b, 2");
    let ueq_id = f.t();
    let _ = writeln!(f.body, "  {ueq_id} = icmp eq i64 %ua2, %ub2");
    let ueq_ptr = f.t();
    let _ = writeln!(f.body, "  {ueq_ptr} = icmp eq i64 %wa1, %wb1");
    let ueq = f.t();
    let _ = writeln!(f.body, "  {ueq} = and i1 {ueq_id}, {ueq_ptr}");
    f.line(&format!("ret i1 {ueq}"));
    f.label(&chk_boxed);
    let is_boxed = emit_tag_eq(&mut f, "%ta", 12);
    let boxed_l = f.l("eq_boxed");
    let false_l = f.l("eq_false");
    f.line(&format!(
        "br i1 {is_boxed}, label %{boxed_l}, label %{false_l}"
    ));
    f.label(&boxed_l);
    f.line("%b12ra = and i64 %wa1, -4");
    f.line("%b12rb = and i64 %wb1, -4");
    f.line("%b12ca = inttoptr i64 %b12ra to ptr");
    f.line("%b12cb = inttoptr i64 %b12rb to ptr");
    f.line("%b12oa = load ptr, ptr %b12ca, align 8");
    f.line("%b12ob = load ptr, ptr %b12cb, align 8");
    let b12eq = f.t();
    let _ = writeln!(f.body, "  {b12eq} = icmp eq ptr %b12oa, %b12ob");
    f.line(&format!("ret i1 {b12eq}"));
    f.label(&false_l);
    f.line("ret i1 false");
    f.finish()
}

/// Exact three-way numeric comparison: -1 (a<b), 0 (=), 1 (a>b), 2 (unordered/NaN).
fn gen_any_num_cmp() -> String {
    let mut f = FnBuilder::new(
        "archx_any_num_cmp",
        "%ArchxAny %a, %ArchxAny %b",
        "i64",
        "anc",
    );
    f.line("%ta = extractvalue %ArchxAny %a, 0");
    f.line("%tb = extractvalue %ArchxAny %b, 0");
    f.line("%wa1 = extractvalue %ArchxAny %a, 1");
    f.line("%wb1 = extractvalue %ArchxAny %b, 1");
    let a8 = emit_tag_eq(&mut f, "%ta", 8);
    let b8 = emit_tag_eq(&mut f, "%tb", 8);
    let anyb = f.t();
    let _ = writeln!(f.body, "  {anyb} = or i1 {a8}, {b8}");
    let big_lbl = f.l("big");
    let no_big = f.l("nobig");
    f.line(&format!("br i1 {anyb}, label %{big_lbl}, label %{no_big}"));

    f.label(&big_lbl);
    let af = emit_tag_eq(&mut f, "%ta", 3);
    let bf = emit_tag_eq(&mut f, "%tb", 3);
    let anyf = f.t();
    let _ = writeln!(f.body, "  {anyf} = or i1 {af}, {bf}");
    let big_flt = f.l("bigflt");
    let big_int = f.l("bigint");
    f.line(&format!(
        "br i1 {anyf}, label %{big_flt}, label %{big_int}"
    ));
    f.label(&big_flt);
    let a_flt = f.l("aflt");
    let b_flt = f.l("bflt");
    f.line(&format!("br i1 {af}, label %{a_flt}, label %{b_flt}"));
    f.label(&a_flt);
    let bb = f.t();
    let _ = writeln!(
        f.body,
        "  {bb} = call fastcc %ArchxBig @archx_any_to_big(%ArchxAny %b)"
    );
    let fa = f.t();
    let _ = writeln!(f.body, "  {fa} = bitcast i64 %wa1 to double");
    let c1 = f.t();
    let _ = writeln!(
        f.body,
        "  {c1} = call fastcc i64 @archx_bigint_cmp_f64(%ArchxBig {bb}, double {fa})"
    );
    // c1 compares b vs a; invert for a vs b unless unordered (2).
    let un1 = f.t();
    let _ = writeln!(f.body, "  {un1} = icmp eq i64 {c1}, 2");
    let un1_l = f.l("un1");
    let neg1_l = f.l("neg1");
    f.line(&format!(
        "br i1 {un1}, label %{un1_l}, label %{neg1_l}"
    ));
    f.label(&un1_l);
    f.line("ret i64 2");
    f.label(&neg1_l);
    let n1 = f.t();
    let _ = writeln!(f.body, "  {n1} = sub i64 0, {c1}");
    f.line(&format!("ret i64 {n1}"));
    f.label(&b_flt);
    let ab = f.t();
    let _ = writeln!(
        f.body,
        "  {ab} = call fastcc %ArchxBig @archx_any_to_big(%ArchxAny %a)"
    );
    let fb = f.t();
    let _ = writeln!(f.body, "  {fb} = bitcast i64 %wb1 to double");
    let c2 = f.t();
    let _ = writeln!(
        f.body,
        "  {c2} = call fastcc i64 @archx_bigint_cmp_f64(%ArchxBig {ab}, double {fb})"
    );
    f.line(&format!("ret i64 {c2}"));
    f.label(&big_int);
    let abi = f.t();
    let _ = writeln!(
        f.body,
        "  {abi} = call fastcc %ArchxBig @archx_any_to_big(%ArchxAny %a)"
    );
    let bbi = f.t();
    let _ = writeln!(
        f.body,
        "  {bbi} = call fastcc %ArchxBig @archx_any_to_big(%ArchxAny %b)"
    );
    let ci = f.t();
    let _ = writeln!(
        f.body,
        "  {ci} = call fastcc i64 @archx_bigint_cmp(%ArchxBig {abi}, %ArchxBig {bbi})"
    );
    f.line(&format!("ret i64 {ci}"));

    f.label(&no_big);
    let af2 = emit_tag_eq(&mut f, "%ta", 3);
    let bf2 = emit_tag_eq(&mut f, "%tb", 3);
    let anyf2 = f.t();
    let _ = writeln!(f.body, "  {anyf2} = or i1 {af2}, {bf2}");
    let flt_lbl = f.l("flt");
    let int_lbl = f.l("int");
    f.line(&format!(
        "br i1 {anyf2}, label %{flt_lbl}, label %{int_lbl}"
    ));
    f.label(&flt_lbl);
    let bothf = f.t();
    let _ = writeln!(f.body, "  {bothf} = and i1 {af2}, {bf2}");
    let ff_lbl = f.l("ff");
    let mf_lbl = f.l("mf");
    f.line(&format!(
        "br i1 {bothf}, label %{ff_lbl}, label %{mf_lbl}"
    ));
    f.label(&ff_lbl);
    let da = f.t();
    let _ = writeln!(f.body, "  {da} = bitcast i64 %wa1 to double");
    let db = f.t();
    let _ = writeln!(f.body, "  {db} = bitcast i64 %wb1 to double");
    let flt_lt = f.t();
    let _ = writeln!(f.body, "  {flt_lt} = fcmp olt double {da}, {db}");
    let flt_gt = f.t();
    let _ = writeln!(f.body, "  {flt_gt} = fcmp ogt double {da}, {db}");
    let flt_eq = f.t();
    let _ = writeln!(f.body, "  {flt_eq} = fcmp oeq double {da}, {db}");
    let sel_lt = f.t();
    let _ = writeln!(f.body, "  {sel_lt} = select i1 {flt_lt}, i64 -1, i64 2");
    let sel_gt = f.t();
    let _ = writeln!(f.body, "  {sel_gt} = select i1 {flt_gt}, i64 1, i64 {sel_lt}");
    let sel_eq = f.t();
    let _ = writeln!(f.body, "  {sel_eq} = select i1 {flt_eq}, i64 0, i64 {sel_gt}");
    f.line(&format!("ret i64 {sel_eq}"));
    f.label(&mf_lbl);
    let a_ref = f.l("aref");
    let b_ref = f.l("bref");
    f.line(&format!(
        "br i1 {af2}, label %{a_ref}, label %{b_ref}"
    ));
    f.label(&a_ref);
    let fva = f.t();
    let _ = writeln!(f.body, "  {fva} = bitcast i64 %wa1 to double");
    let mc1 = f.t();
    let _ = writeln!(
        f.body,
        "  {mc1} = call fastcc i64 @archx_cmp_i64_f64(i64 %wb1, double {fva})"
    );
    let un = f.t();
    let _ = writeln!(f.body, "  {un} = icmp eq i64 {mc1}, 2");
    let un_l = f.l("un");
    let neg_l = f.l("neg");
    f.line(&format!("br i1 {un}, label %{un_l}, label %{neg_l}"));
    f.label(&un_l);
    f.line("ret i64 2");
    f.label(&neg_l);
    let neg = f.t();
    let _ = writeln!(f.body, "  {neg} = sub i64 0, {mc1}");
    f.line(&format!("ret i64 {neg}"));
    f.label(&b_ref);
    let fvb = f.t();
    let _ = writeln!(f.body, "  {fvb} = bitcast i64 %wb1 to double");
    let mc2 = f.t();
    let _ = writeln!(
        f.body,
        "  {mc2} = call fastcc i64 @archx_cmp_i64_f64(i64 %wa1, double {fvb})"
    );
    f.line(&format!("ret i64 {mc2}"));
    f.label(&int_lbl);
    let lt = f.t();
    let _ = writeln!(f.body, "  {lt} = icmp slt i64 %wa1, %wb1");
    let gt = f.t();
    let _ = writeln!(f.body, "  {gt} = icmp sgt i64 %wa1, %wb1");
    let s1 = f.t();
    let _ = writeln!(f.body, "  {s1} = select i1 {lt}, i64 -1, i64 0");
    let s2 = f.t();
    let _ = writeln!(f.body, "  {s2} = select i1 {gt}, i64 1, i64 {s1}");
    f.line(&format!("ret i64 {s2}"));
    f.finish()
}

fn gen_any_set_subset() -> String {
    let mut f = FnBuilder::new(
        "archx_any_set_subset",
        "i64 %sub, i64 %sup",
        "i1",
        "ass",
    );
    f.line("%sr = and i64 %sub, -4");
    f.line("%sh = inttoptr i64 %sr to ptr");
    f.line("%slen = load i64, ptr %sh, align 8");
    f.line("%skp = getelementptr inbounds %ArchxDictHdr, ptr %sh, i32 0, i32 5");
    f.line("%skeys = load ptr, ptr %skp, align 8");
    let ip = f.alloca("i64", 8);
    f.line(&format!("store i64 0, ptr {ip}, align 8"));
    let cond = f.l("cond");
    let body = f.l("body");
    let next = f.l("next");
    let yes = f.l("yes");
    let no = f.l("no");
    f.line(&format!("br label %{cond}"));
    f.label(&cond);
    let iv = f.t();
    let _ = writeln!(f.body, "  {iv} = load i64, ptr {ip}, align 8");
    let more = f.t();
    let _ = writeln!(f.body, "  {more} = icmp slt i64 {iv}, %slen");
    f.line(&format!("br i1 {more}, label %{body}, label %{yes}"));
    f.label(&body);
    let kp = f.t();
    let _ = writeln!(
        f.body,
        "  {kp} = getelementptr inbounds %ArchxAny, ptr %skeys, i64 {iv}"
    );
    let kv = f.t();
    let _ = writeln!(f.body, "  {kv} = load %ArchxAny, ptr {kp}, align 8");
    let idx = f.t();
    let _ = writeln!(
        f.body,
        "  {idx} = call fastcc i64 @archx_dict_lookup_any(i64 %sup, %ArchxAny {kv})"
    );
    let found = f.t();
    let _ = writeln!(f.body, "  {found} = icmp sge i64 {idx}, 0");
    f.line(&format!("br i1 {found}, label %{next}, label %{no}"));
    f.label(&next);
    let nx = f.t();
    let _ = writeln!(f.body, "  {nx} = add i64 {iv}, 1");
    f.line(&format!("store i64 {nx}, ptr {ip}, align 8"));
    f.line(&format!("br label %{cond}"));
    f.label(&yes);
    f.line("ret i1 true");
    f.label(&no);
    f.line("ret i1 false");
    f.finish()
}

fn gen_any_list_cmp() -> String {
    let mut f = FnBuilder::new(
        "archx_any_list_cmp",
        "%ArchxAny %a, %ArchxAny %b, i64 %op",
        "i1",
        "alm",
    );
    f.line("%wa1 = extractvalue %ArchxAny %a, 1");
    f.line("%wb1 = extractvalue %ArchxAny %b, 1");
    f.line("%ra = and i64 %wa1, -4");
    f.line("%rb = and i64 %wb1, -4");
    f.line("%pa = inttoptr i64 %ra to ptr");
    f.line("%pb = inttoptr i64 %rb to ptr");
    f.line("%va = load %ArchxVec, ptr %pa, align 8");
    f.line("%vb = load %ArchxVec, ptr %pb, align 8");
    f.line("%la = extractvalue %ArchxVec %va, 0");
    f.line("%lb = extractvalue %ArchxVec %vb, 0");
    f.line("%da = extractvalue %ArchxVec %va, 2");
    f.line("%db = extractvalue %ArchxVec %vb, 2");
    let ltlen = f.t();
    let _ = writeln!(f.body, "  {ltlen} = icmp slt i64 %la, %lb");
    let minl = f.t();
    let _ = writeln!(f.body, "  {minl} = select i1 {ltlen}, i64 %la, i64 %lb");
    let ip = f.alloca("i64", 8);
    f.line(&format!("store i64 0, ptr {ip}, align 8"));
    let cond = f.l("cond");
    let body = f.l("body");
    let next = f.l("next");
    let done = f.l("done");
    f.line(&format!("br label %{cond}"));
    f.label(&cond);
    let iv = f.t();
    let _ = writeln!(f.body, "  {iv} = load i64, ptr {ip}, align 8");
    let more = f.t();
    let _ = writeln!(f.body, "  {more} = icmp slt i64 {iv}, {minl}");
    f.line(&format!("br i1 {more}, label %{body}, label %{done}"));
    f.label(&body);
    let epa = f.t();
    let _ = writeln!(
        f.body,
        "  {epa} = getelementptr inbounds %ArchxAny, ptr %da, i64 {iv}"
    );
    let ea = f.t();
    let _ = writeln!(f.body, "  {ea} = load %ArchxAny, ptr {epa}, align 8");
    let epb = f.t();
    let _ = writeln!(
        f.body,
        "  {epb} = getelementptr inbounds %ArchxAny, ptr %db, i64 {iv}"
    );
    let eb = f.t();
    let _ = writeln!(f.body, "  {eb} = load %ArchxAny, ptr {epb}, align 8");
    let eq = f.t();
    let _ = writeln!(
        f.body,
        "  {eq} = call fastcc i1 @archx_any_eq(%ArchxAny {ea}, %ArchxAny {eb})"
    );
    let neq = f.l("neq");
    f.line(&format!("br i1 {eq}, label %{next}, label %{neq}"));
    f.label(&neq);
    let rc = f.t();
    let _ = writeln!(
        f.body,
        "  {rc} = call fastcc i1 @archx_any_cmp(%ArchxAny {ea}, %ArchxAny {eb}, i64 %op)"
    );
    f.line(&format!("ret i1 {rc}"));
    f.label(&next);
    let nx = f.t();
    let _ = writeln!(f.body, "  {nx} = add i64 {iv}, 1");
    f.line(&format!("store i64 {nx}, ptr {ip}, align 8"));
    f.line(&format!("br label %{cond}"));
    f.label(&done);
    // Prefix equal: length decides with the requested op.
    let is0 = f.t();
    let _ = writeln!(f.body, "  {is0} = icmp eq i64 %op, 0");
    let is1 = f.t();
    let _ = writeln!(f.body, "  {is1} = icmp eq i64 %op, 1");
    let is2 = f.t();
    let _ = writeln!(f.body, "  {is2} = icmp eq i64 %op, 2");
    let is3 = f.t();
    let _ = writeln!(f.body, "  {is3} = icmp eq i64 %op, 3");
    let blt = f.t();
    let _ = writeln!(f.body, "  {blt} = icmp slt i64 %la, %lb");
    let bgt = f.t();
    let _ = writeln!(f.body, "  {bgt} = icmp sgt i64 %la, %lb");
    let ble = f.t();
    let _ = writeln!(f.body, "  {ble} = icmp sle i64 %la, %lb");
    let bge = f.t();
    let _ = writeln!(f.body, "  {bge} = icmp sge i64 %la, %lb");
    let r01 = f.t();
    let _ = writeln!(f.body, "  {r01} = select i1 {is0}, i1 {blt}, i1 {bgt}");
    let r012 = f.t();
    let _ = writeln!(f.body, "  {r012} = select i1 {is2}, i1 {ble}, i1 {r01}");
    let r = f.t();
    let _ = writeln!(f.body, "  {r} = select i1 {is3}, i1 {bge}, i1 {r012}");
    f.line(&format!("ret i1 {r}"));
    f.finish()
}

fn gen_any_cmp() -> String {
    let mut f = FnBuilder::new(
        "archx_any_cmp",
        "%ArchxAny %a, %ArchxAny %b, i64 %op",
        "i1",
        "acm",
    );
    f.line("%ta = extractvalue %ArchxAny %a, 0");
    f.line("%tb = extractvalue %ArchxAny %b, 0");
    f.line("%wa1 = extractvalue %ArchxAny %a, 1");
    f.line("%wb1 = extractvalue %ArchxAny %b, 1");
    let na = emit_is_num(&mut f, "%ta");
    let nb = emit_is_num(&mut f, "%tb");
    let both_num = f.t();
    let _ = writeln!(f.body, "  {both_num} = and i1 {na}, {nb}");
    let num_lbl = f.l("num");
    let other_lbl = f.l("other");
    f.line(&format!(
        "br i1 {both_num}, label %{num_lbl}, label %{other_lbl}"
    ));
    f.label(&num_lbl);
    let c = f.t();
    let _ = writeln!(
        f.body,
        "  {c} = call fastcc i64 @archx_any_num_cmp(%ArchxAny %a, %ArchxAny %b)"
    );
    let is0 = f.t();
    let _ = writeln!(f.body, "  {is0} = icmp eq i64 %op, 0");
    let is1 = f.t();
    let _ = writeln!(f.body, "  {is1} = icmp eq i64 %op, 1");
    let is2 = f.t();
    let _ = writeln!(f.body, "  {is2} = icmp eq i64 %op, 2");
    let is3 = f.t();
    let _ = writeln!(f.body, "  {is3} = icmp eq i64 %op, 3");
    let clt = f.t();
    let _ = writeln!(f.body, "  {clt} = icmp eq i64 {c}, -1");
    let cgt = f.t();
    let _ = writeln!(f.body, "  {cgt} = icmp eq i64 {c}, 1");
    let ceq = f.t();
    let _ = writeln!(f.body, "  {ceq} = icmp eq i64 {c}, 0");
    let clte = f.t();
    let _ = writeln!(f.body, "  {clte} = or i1 {clt}, {ceq}");
    let cgte = f.t();
    let _ = writeln!(f.body, "  {cgte} = or i1 {cgt}, {ceq}");
    let r01 = f.t();
    let _ = writeln!(f.body, "  {r01} = select i1 {is0}, i1 {clt}, i1 {cgt}");
    let r012 = f.t();
    let _ = writeln!(f.body, "  {r012} = select i1 {is2}, i1 {clte}, i1 {r01}");
    let rn = f.t();
    let _ = writeln!(f.body, "  {rn} = select i1 {is3}, i1 {cgte}, i1 {r012}");
    f.line(&format!("ret i1 {rn}"));

    f.label(&other_lbl);
    let is_str = f.t();
    let _ = writeln!(f.body, "  {is_str} = icmp eq i64 %ta, 4");
    let is_strb = f.t();
    let _ = writeln!(f.body, "  {is_strb} = icmp eq i64 %tb, 4");
    let both_s = f.t();
    let _ = writeln!(f.body, "  {both_s} = and i1 {is_str}, {is_strb}");
    let str_lbl = f.l("str");
    let chk_list = f.l("chk_list");
    f.line(&format!(
        "br i1 {both_s}, label %{str_lbl}, label %{chk_list}"
    ));
    f.label(&str_lbl);
    f.line("%sa2 = extractvalue %ArchxAny %a, 2");
    f.line("%sb2 = extractvalue %ArchxAny %b, 2");
    f.line("%sa0 = insertvalue %ArchxStr poison, i64 %wa1, 0");
    f.line("%sa1 = insertvalue %ArchxStr %sa0, i64 %sa2, 1");
    f.line("%sb0 = insertvalue %ArchxStr poison, i64 %wb1, 0");
    f.line("%sb1 = insertvalue %ArchxStr %sb0, i64 %sb2, 1");
    let sc = f.t();
    let _ = writeln!(
        f.body,
        "  {sc} = call fastcc i32 @archx_str_cmp(%ArchxStr %sa1, %ArchxStr %sb1)"
    );
    let os0 = f.t();
    let _ = writeln!(f.body, "  {os0} = icmp eq i64 %op, 0");
    let os1 = f.t();
    let _ = writeln!(f.body, "  {os1} = icmp eq i64 %op, 1");
    let os2 = f.t();
    let _ = writeln!(f.body, "  {os2} = icmp eq i64 %op, 2");
    let os3 = f.t();
    let _ = writeln!(f.body, "  {os3} = icmp eq i64 %op, 3");
    let slt = f.t();
    let _ = writeln!(f.body, "  {slt} = icmp slt i32 {sc}, 0");
    let sgt = f.t();
    let _ = writeln!(f.body, "  {sgt} = icmp sgt i32 {sc}, 0");
    let sle = f.t();
    let _ = writeln!(f.body, "  {sle} = icmp sle i32 {sc}, 0");
    let sge = f.t();
    let _ = writeln!(f.body, "  {sge} = icmp sge i32 {sc}, 0");
    let sr01 = f.t();
    let _ = writeln!(f.body, "  {sr01} = select i1 {os0}, i1 {slt}, i1 {sgt}");
    let sr012 = f.t();
    let _ = writeln!(f.body, "  {sr012} = select i1 {os2}, i1 {sle}, i1 {sr01}");
    let sr = f.t();
    let _ = writeln!(f.body, "  {sr} = select i1 {os3}, i1 {sge}, i1 {sr012}");
    f.line(&format!("ret i1 {sr}"));

    f.label(&chk_list);
    let is_list = f.t();
    let _ = writeln!(f.body, "  {is_list} = icmp eq i64 %ta, 5");
    let is_listb = f.t();
    let _ = writeln!(f.body, "  {is_listb} = icmp eq i64 %tb, 5");
    let both_l = f.t();
    let _ = writeln!(f.body, "  {both_l} = and i1 {is_list}, {is_listb}");
    let is_tup = f.t();
    let _ = writeln!(f.body, "  {is_tup} = icmp eq i64 %ta, 10");
    let is_tupb = f.t();
    let _ = writeln!(f.body, "  {is_tupb} = icmp eq i64 %tb, 10");
    let both_t = f.t();
    let _ = writeln!(f.body, "  {both_t} = and i1 {is_tup}, {is_tupb}");
    let both_seq = f.t();
    let _ = writeln!(f.body, "  {both_seq} = or i1 {both_l}, {both_t}");
    let list_lbl = f.l("list");
    let chk_set = f.l("chk_set");
    f.line(&format!(
        "br i1 {both_seq}, label %{list_lbl}, label %{chk_set}"
    ));
    f.label(&list_lbl);
    let lr = f.t();
    let _ = writeln!(
        f.body,
        "  {lr} = call fastcc i1 @archx_any_list_cmp(%ArchxAny %a, %ArchxAny %b, i64 %op)"
    );
    f.line(&format!("ret i1 {lr}"));

    f.label(&chk_set);
    let is_set = f.t();
    let _ = writeln!(f.body, "  {is_set} = icmp eq i64 %ta, 7");
    let is_setb = f.t();
    let _ = writeln!(f.body, "  {is_setb} = icmp eq i64 %tb, 7");
    let both_set = f.t();
    let _ = writeln!(f.body, "  {both_set} = and i1 {is_set}, {is_setb}");
    let set_lbl = f.l("set");
    let err_lbl = f.l("err");
    f.line(&format!(
        "br i1 {both_set}, label %{set_lbl}, label %{err_lbl}"
    ));
    f.label(&set_lbl);
    f.line("%sra = and i64 %wa1, -4");
    f.line("%srb = and i64 %wb1, -4");
    f.line("%sha = inttoptr i64 %sra to ptr");
    f.line("%shb = inttoptr i64 %srb to ptr");
    f.line("%sla = load i64, ptr %sha, align 8");
    f.line("%slb = load i64, ptr %shb, align 8");
    let sub_ab = f.t();
    let _ = writeln!(
        f.body,
        "  {sub_ab} = call fastcc i1 @archx_any_set_subset(i64 %wa1, i64 %wb1)"
    );
    let sub_ba = f.t();
    let _ = writeln!(
        f.body,
        "  {sub_ba} = call fastcc i1 @archx_any_set_subset(i64 %wb1, i64 %wa1)"
    );
    let o0 = f.t();
    let _ = writeln!(f.body, "  {o0} = icmp eq i64 %op, 0");
    let o1 = f.t();
    let _ = writeln!(f.body, "  {o1} = icmp eq i64 %op, 1");
    let o2 = f.t();
    let _ = writeln!(f.body, "  {o2} = icmp eq i64 %op, 2");
    let o3 = f.t();
    let _ = writeln!(f.body, "  {o3} = icmp eq i64 %op, 3");
    let llt = f.t();
    let _ = writeln!(f.body, "  {llt} = icmp slt i64 %sla, %slb");
    let lgt = f.t();
    let _ = writeln!(f.body, "  {lgt} = icmp sgt i64 %sla, %slb");
    let proper_sub = f.t();
    let _ = writeln!(f.body, "  {proper_sub} = and i1 {llt}, {sub_ab}");
    let proper_sup = f.t();
    let _ = writeln!(f.body, "  {proper_sup} = and i1 {lgt}, {sub_ba}");
    let p01 = f.t();
    let _ = writeln!(f.body, "  {p01} = select i1 {o0}, i1 {proper_sub}, i1 {proper_sup}");
    let p012 = f.t();
    let _ = writeln!(f.body, "  {p012} = select i1 {o2}, i1 {sub_ab}, i1 {p01}");
    let ps = f.t();
    let _ = writeln!(f.body, "  {ps} = select i1 {o3}, i1 {sub_ba}, i1 {p012}");
    f.line(&format!("ret i1 {ps}"));

    f.label(&err_lbl);
    let pat = f.t();
    let _ = writeln!(f.body, "  {pat} = add i64 24, %op");
    let emsg = f.t();
    let _ = writeln!(
        f.body,
        "  {emsg} = call fastcc %ArchxStr @archx_any_error_msg(i64 {pat}, %ArchxAny %a, %ArchxAny %b)"
    );
    let _ = writeln!(
        f.body,
        "  call fastcc void @archx_any_fail(i64 {KIND_TYPE}, %ArchxStr {emsg})"
    );
    f.line("ret i1 false");
    f.finish()
}

fn gen_any_in() -> String {
    let mut f = FnBuilder::new(
        "archx_any_in",
        "%ArchxAny %needle, %ArchxAny %hay",
        "i1",
        "ain",
    );
    f.line("%htag = extractvalue %ArchxAny %hay, 0");
    f.line("%hw1 = extractvalue %ArchxAny %hay, 1");
    f.line("%ntag = extractvalue %ArchxAny %needle, 0");
    let h_list5 = emit_tag_eq(&mut f, "%htag", 5);
    let h_tuple10 = emit_tag_eq(&mut f, "%htag", 10);
    let h_list = f.t();
    let _ = writeln!(f.body, "  {h_list} = or i1 {h_list5}, {h_tuple10}");
    let list_lbl = f.l("list");
    let chk_ds = f.l("chk_ds");
    f.line(&format!(
        "br i1 {h_list}, label %{list_lbl}, label %{chk_ds}"
    ));
    f.label(&list_lbl);
    f.line("%lraw = and i64 %hw1, -4");
    f.line("%lp = inttoptr i64 %lraw to ptr");
    f.line("%lvec = load %ArchxVec, ptr %lp, align 8");
    f.line("%llen = extractvalue %ArchxVec %lvec, 0");
    f.line("%ldat = extractvalue %ArchxVec %lvec, 2");
    let ip = f.alloca("i64", 8);
    f.line(&format!("store i64 0, ptr {ip}, align 8"));
    let cond = f.l("cond");
    let body = f.l("body");
    let next = f.l("next");
    let t_lbl = f.l("true");
    let f_lbl = f.l("false");
    f.line(&format!("br label %{cond}"));
    f.label(&cond);
    let iv = f.t();
    let _ = writeln!(f.body, "  {iv} = load i64, ptr {ip}, align 8");
    let more = f.t();
    let _ = writeln!(f.body, "  {more} = icmp slt i64 {iv}, %llen");
    f.line(&format!("br i1 {more}, label %{body}, label %{f_lbl}"));
    f.label(&body);
    let ep = f.t();
    let _ = writeln!(
        f.body,
        "  {ep} = getelementptr inbounds %ArchxAny, ptr %ldat, i64 {iv}"
    );
    let ev = f.t();
    let _ = writeln!(f.body, "  {ev} = load %ArchxAny, ptr {ep}, align 8");
    let eq = f.t();
    let _ = writeln!(
        f.body,
        "  {eq} = call fastcc i1 @archx_any_eq(%ArchxAny %needle, %ArchxAny {ev})"
    );
    f.line(&format!("br i1 {eq}, label %{t_lbl}, label %{next}"));
    f.label(&next);
    let nx = f.t();
    let _ = writeln!(f.body, "  {nx} = add i64 {iv}, 1");
    f.line(&format!("store i64 {nx}, ptr {ip}, align 8"));
    f.line(&format!("br label %{cond}"));
    f.label(&t_lbl);
    f.line("ret i1 true");
    f.label(&f_lbl);
    f.line("ret i1 false");

    f.label(&chk_ds);
    let is_d = emit_tag_eq(&mut f, "%htag", 6);
    let is_s = emit_tag_eq(&mut f, "%htag", 7);
    let is_ds = f.t();
    let _ = writeln!(f.body, "  {is_ds} = or i1 {is_d}, {is_s}");
    let ds_lbl = f.l("dict_set");
    let chk_str = f.l("chk_str");
    f.line(&format!(
        "br i1 {is_ds}, label %{ds_lbl}, label %{chk_str}"
    ));
    f.label(&ds_lbl);
    let didx = f.t();
    let _ = writeln!(
        f.body,
        "  {didx} = call fastcc i64 @archx_dict_lookup_any(i64 %hw1, %ArchxAny %needle)"
    );
    let dfnd = f.t();
    let _ = writeln!(f.body, "  {dfnd} = icmp sge i64 {didx}, 0");
    f.line(&format!("ret i1 {dfnd}"));

    f.label(&chk_str);
    let is_hs = emit_tag_eq(&mut f, "%htag", 4);
    let hs_lbl = f.l("hay_str");
    let bad_lbl = f.l("bad");
    f.line(&format!(
        "br i1 {is_hs}, label %{hs_lbl}, label %{bad_lbl}"
    ));
    f.label(&hs_lbl);
    let is_ns = emit_tag_eq(&mut f, "%ntag", 4);
    let both_s = f.t();
    let _ = writeln!(f.body, "  {both_s} = and i1 {is_hs}, {is_ns}");
    let str_lbl = f.l("both_str");
    let str_err = f.l("str_err");
    f.line(&format!(
        "br i1 {both_s}, label %{str_lbl}, label %{str_err}"
    ));
    f.label(&str_lbl);
    f.line("%hw2 = extractvalue %ArchxAny %hay, 2");
    f.line("%nw1 = extractvalue %ArchxAny %needle, 1");
    f.line("%nw2 = extractvalue %ArchxAny %needle, 2");
    f.line("%hs0 = insertvalue %ArchxStr poison, i64 %hw1, 0");
    f.line("%hs1 = insertvalue %ArchxStr %hs0, i64 %hw2, 1");
    f.line("%ns0 = insertvalue %ArchxStr poison, i64 %nw1, 0");
    f.line("%ns1 = insertvalue %ArchxStr %ns0, i64 %nw2, 1");
    let pos = f.t();
    let _ = writeln!(
        f.body,
        "  {pos} = call fastcc i64 @archx_str_find(%ArchxStr %hs1, %ArchxStr %ns1)"
    );
    let sfnd = f.t();
    let _ = writeln!(f.body, "  {sfnd} = icmp sge i64 {pos}, 0");
    f.line(&format!("ret i1 {sfnd}"));

    f.label(&str_err);
    emit_fail_msg(
        &mut f,
        KIND_TYPE,
        P_STR_IN_LEFT,
        "%needle",
        "%hay",
        "i1",
        "false",
    );
    f.label(&bad_lbl);
    emit_fail_msg(
        &mut f,
        KIND_TYPE,
        P_NOT_CONTAINER,
        "%needle",
        "%hay",
        "i1",
        "false",
    );
    f.finish()
}

fn gen_any_neg(compat: bool) -> String {
    let mut f = FnBuilder::new("archx_any_neg", "%ArchxAny %v", "%ArchxAny", "ang");
    f.line("%tag = extractvalue %ArchxAny %v, 0");
    f.line("%w1 = extractvalue %ArchxAny %v, 1");
    let is_bool = emit_tag_eq(&mut f, "%tag", 1);
    let is_int = emit_tag_eq(&mut f, "%tag", 2);
    let is_intlike = f.t();
    let _ = writeln!(f.body, "  {is_intlike} = or i1 {is_bool}, {is_int}");
    let int_lbl = f.l("int");
    let chk_f = f.l("chk_f");
    f.line(&format!(
        "br i1 {is_intlike}, label %{int_lbl}, label %{chk_f}"
    ));
    f.label(&int_lbl);
    let pair = f.t();
    let _ = writeln!(
        f.body,
        "  {pair} = call {{ i64, i1 }} @llvm.ssub.with.overflow.i64(i64 0, i64 %w1)"
    );
    let res = f.t();
    let _ = writeln!(f.body, "  {res} = extractvalue {{ i64, i1 }} {pair}, 0");
    let ovf = f.t();
    let _ = writeln!(f.body, "  {ovf} = extractvalue {{ i64, i1 }} {pair}, 1");
    let ovf_l = f.l("ovf");
    let ok_l = f.l("ok");
    f.line(&format!("br i1 {ovf}, label %{ovf_l}, label %{ok_l}"));
    f.label(&ovf_l);
    if compat {
        let sb = pack_small_big(&mut f, "%w1");
        let nb = f.t();
        let _ = writeln!(
            f.body,
            "  {nb} = call fastcc %ArchxBig @archx_bigint_neg(%ArchxBig {sb})"
        );
        let out = f.t();
        let _ = writeln!(
            f.body,
            "  {out} = call fastcc %ArchxAny @archx_any_from_big(%ArchxBig {nb})"
        );
        f.line(&format!("ret %ArchxAny {out}"));
    } else {
        emit_fail_static(&mut f, KIND_OVERFLOW, "@.any.msg.overflow", "%ArchxAny", "zeroinitializer");
    }
    f.label(&ok_l);
    let boxed = emit_box_i64(&mut f, &res);
    f.line(&format!("ret %ArchxAny {boxed}"));

    f.label(&chk_f);
    let is_f = emit_tag_eq(&mut f, "%tag", 3);
    let flt_lbl = f.l("flt");
    let chk_big = f.l("chk_big");
    f.line(&format!(
        "br i1 {is_f}, label %{flt_lbl}, label %{chk_big}"
    ));
    f.label(&flt_lbl);
    let d = f.t();
    let _ = writeln!(f.body, "  {d} = bitcast i64 %w1 to double");
    let nd = f.t();
    let _ = writeln!(f.body, "  {nd} = fneg double {d}");
    let bf = emit_box_float(&mut f, &nd);
    f.line(&format!("ret %ArchxAny {bf}"));

    f.label(&chk_big);
    let is_big = emit_tag_eq(&mut f, "%tag", 8);
    let big_lbl = f.l("big");
    let bad_lbl = f.l("bad");
    f.line(&format!(
        "br i1 {is_big}, label %{big_lbl}, label %{bad_lbl}"
    ));
    f.label(&big_lbl);
    if compat {
        f.line("%bw2 = extractvalue %ArchxAny %v, 2");
        f.line("%bhp = inttoptr i64 %bw2 to ptr");
        f.line("%bb0 = insertvalue %ArchxBig { i64 0, ptr null }, i64 %w1, 0");
        f.line("%bb1 = insertvalue %ArchxBig %bb0, ptr %bhp, 1");
        let nb = f.t();
        let _ = writeln!(
            f.body,
            "  {nb} = call fastcc %ArchxBig @archx_bigint_neg(%ArchxBig %bb1)"
        );
        let out = f.t();
        let _ = writeln!(
            f.body,
            "  {out} = call fastcc %ArchxAny @archx_any_from_big(%ArchxBig {nb})"
        );
        f.line(&format!("ret %ArchxAny {out}"));
    } else {
        f.line("ret %ArchxAny zeroinitializer");
    }
    f.label(&bad_lbl);
    emit_fail_msg(
        &mut f,
        KIND_TYPE,
        P_UNARY_NEG,
        "%v",
        "%v",
        "%ArchxAny",
        "zeroinitializer",
    );
    f.finish()
}

fn gen_any_bitnot(compat: bool) -> String {
    let mut f = FnBuilder::new(
        "archx_any_bitnot",
        "%ArchxAny %v",
        "%ArchxAny",
        "abn",
    );
    f.line("%tag = extractvalue %ArchxAny %v, 0");
    f.line("%w1 = extractvalue %ArchxAny %v, 1");
    let is_bool = emit_tag_eq(&mut f, "%tag", 1);
    let is_int = emit_tag_eq(&mut f, "%tag", 2);
    let is_ii = f.t();
    let _ = writeln!(f.body, "  {is_ii} = or i1 {is_bool}, {is_int}");
    let int_lbl = f.l("int");
    let chk_big = f.l("chk_big");
    f.line(&format!(
        "br i1 {is_ii}, label %{int_lbl}, label %{chk_big}"
    ));
    f.label(&int_lbl);
    let nv = f.t();
    let _ = writeln!(f.body, "  {nv} = xor i64 %w1, -1");
    let boxed = emit_box_i64(&mut f, &nv);
    f.line(&format!("ret %ArchxAny {boxed}"));

    f.label(&chk_big);
    let is_big = emit_tag_eq(&mut f, "%tag", 8);
    let big_lbl = f.l("big");
    let bad_lbl = f.l("bad");
    f.line(&format!(
        "br i1 {is_big}, label %{big_lbl}, label %{bad_lbl}"
    ));
    f.label(&big_lbl);
    if compat {
        f.line("%bw2 = extractvalue %ArchxAny %v, 2");
        f.line("%bhp = inttoptr i64 %bw2 to ptr");
        f.line("%bb0 = insertvalue %ArchxBig { i64 0, ptr null }, i64 %w1, 0");
        f.line("%bb1 = insertvalue %ArchxBig %bb0, ptr %bhp, 1");
        let neg1 = f.t();
        let _ = writeln!(
            f.body,
            "  {neg1} = insertvalue %ArchxBig {{ i64 0, ptr null }}, i64 -1, 0"
        );
        let r = f.t();
        let _ = writeln!(
            f.body,
            "  {r} = call fastcc %ArchxBig @archx_bigint_sub(%ArchxBig {neg1}, %ArchxBig %bb1)"
        );
        let out = f.t();
        let _ = writeln!(
            f.body,
            "  {out} = call fastcc %ArchxAny @archx_any_from_big(%ArchxBig {r})"
        );
        f.line(&format!("ret %ArchxAny {out}"));
    } else {
        f.line("ret %ArchxAny zeroinitializer");
    }
    f.label(&bad_lbl);
    emit_fail_msg(
        &mut f,
        KIND_TYPE,
        P_UNARY_INV,
        "%v",
        "%v",
        "%ArchxAny",
        "zeroinitializer",
    );
    f.finish()
}

/// Emits numeric dispatch for `+`, `-`, `*`: int fast path with overflow promotion/trap, float
/// path, bigint path, and starts the caller's "other operand types" block.
fn emit_num_arith(
    f: &mut FnBuilder,
    compat: bool,
    dbl_instr: &str,
    ovf_intr: &str,
    big_fn: &str,
) {
    let na = emit_is_num(f, "%ta");
    let nb = emit_is_num(f, "%tb");
    let both = f.t();
    let _ = writeln!(f.body, "  {both} = and i1 {na}, {nb}");
    let num_l = f.l("num");
    let other_l = f.l("other");
    f.line(&format!("br i1 {both}, label %{num_l}, label %{other_l}"));
    f.label(&num_l);
    let af = emit_tag_eq(f, "%ta", 3);
    let bf = emit_tag_eq(f, "%tb", 3);
    let anyf = f.t();
    let _ = writeln!(f.body, "  {anyf} = or i1 {af}, {bf}");
    let flt_l = f.l("flt");
    let int_l = f.l("int");
    f.line(&format!("br i1 {anyf}, label %{flt_l}, label %{int_l}"));
    f.label(&flt_l);
    let da = f.t();
    let _ = writeln!(f.body, "  {da} = call fastcc double @archx_any_to_f64(%ArchxAny %a)");
    let db = f.t();
    let _ = writeln!(f.body, "  {db} = call fastcc double @archx_any_to_f64(%ArchxAny %b)");
    let fr = f.t();
    let _ = writeln!(f.body, "  {fr} = {dbl_instr} double {da}, {db}");
    let fb = emit_box_float(f, &fr);
    f.line(&format!("ret %ArchxAny {fb}"));
    f.label(&int_l);
    let a8 = emit_tag_eq(f, "%ta", 8);
    let b8 = emit_tag_eq(f, "%tb", 8);
    let anyb = f.t();
    let _ = writeln!(f.body, "  {anyb} = or i1 {a8}, {b8}");
    let big_l = f.l("big");
    let small_l = f.l("small");
    f.line(&format!("br i1 {anyb}, label %{big_l}, label %{small_l}"));
    f.label(&big_l);
    let ba = f.t();
    let _ = writeln!(f.body, "  {ba} = call fastcc %ArchxBig @archx_any_to_big(%ArchxAny %a)");
    let bb = f.t();
    let _ = writeln!(f.body, "  {bb} = call fastcc %ArchxBig @archx_any_to_big(%ArchxAny %b)");
    let br = f.t();
    let _ = writeln!(f.body, "  {br} = call fastcc %ArchxBig {big_fn}(%ArchxBig {ba}, %ArchxBig {bb})");
    let bout = f.t();
    let _ = writeln!(f.body, "  {bout} = call fastcc %ArchxAny @archx_any_from_big(%ArchxBig {br})");
    f.line(&format!("ret %ArchxAny {bout}"));
    f.label(&small_l);
    let pair = f.t();
    let _ = writeln!(
        f.body,
        "  {pair} = call {{ i64, i1 }} @llvm.{ovf_intr}.with.overflow.i64(i64 %wa1, i64 %wb1)"
    );
    let v = f.t();
    let _ = writeln!(f.body, "  {v} = extractvalue {{ i64, i1 }} {pair}, 0");
    let ov = f.t();
    let _ = writeln!(f.body, "  {ov} = extractvalue {{ i64, i1 }} {pair}, 1");
    let ov_l = f.l("ovf");
    let ok_l = f.l("ok");
    f.line(&format!("br i1 {ov}, label %{ov_l}, label %{ok_l}"));
    f.label(&ov_l);
    if compat {
        let sba = pack_small_big(f, "%wa1");
        let sbb = pack_small_big(f, "%wb1");
        let br2 = f.t();
        let _ = writeln!(f.body, "  {br2} = call fastcc %ArchxBig {big_fn}(%ArchxBig {sba}, %ArchxBig {sbb})");
        let out2 = f.t();
        let _ = writeln!(f.body, "  {out2} = call fastcc %ArchxAny @archx_any_from_big(%ArchxBig {br2})");
        f.line(&format!("ret %ArchxAny {out2}"));
    } else {
        emit_fail_static(f, KIND_OVERFLOW, "@.any.msg.overflow", "%ArchxAny", "zeroinitializer");
    }
    f.label(&ok_l);
    let boxv = emit_box_i64(f, &v);
    f.line(&format!("ret %ArchxAny {boxv}"));
    f.label(&other_l);
}

fn emit_fail_binop(f: &mut FnBuilder, op_code: i64) {
    emit_fail_msg(
        f,
        KIND_TYPE,
        P_BINOP + op_code,
        "%a",
        "%b",
        "%ArchxAny",
        "zeroinitializer",
    );
}

fn emit_op_add(f: &mut FnBuilder, compat: bool) {
    emit_num_arith(f, compat, "fadd", "sadd", "@archx_bigint_add");
    // str + str
    let is_sa = emit_tag_eq(f, "%ta", 4);
    let is_sb = emit_tag_eq(f, "%tb", 4);
    let both_s = f.t();
    let _ = writeln!(f.body, "  {both_s} = and i1 {is_sa}, {is_sb}");
    let str_l = f.l("str");
    let chk_list = f.l("chk_list");
    f.line(&format!("br i1 {both_s}, label %{str_l}, label %{chk_list}"));
    f.label(&str_l);
    f.line("%sa0 = insertvalue %ArchxStr poison, i64 %wa1, 0");
    f.line("%sa1 = insertvalue %ArchxStr %sa0, i64 %wa2, 1");
    f.line("%sb0 = insertvalue %ArchxStr poison, i64 %wb1, 0");
    f.line("%sb1 = insertvalue %ArchxStr %sb0, i64 %wb2, 1");
    let cat = f.t();
    let _ = writeln!(
        f.body,
        "  {cat} = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %sa1, %ArchxStr %sb1, ptr %reg)"
    );
    let cat0 = f.t();
    let _ = writeln!(f.body, "  {cat0} = extractvalue %ArchxStr {cat}, 0");
    let cat1 = f.t();
    let _ = writeln!(f.body, "  {cat1} = extractvalue %ArchxStr {cat}, 1");
    let cb0 = f.t();
    let _ = writeln!(f.body, "  {cb0} = insertvalue %ArchxAny {{ i64 4, i64 0, i64 0 }}, i64 {cat0}, 1");
    let cb1 = f.t();
    let _ = writeln!(f.body, "  {cb1} = insertvalue %ArchxAny {cb0}, i64 {cat1}, 2");
    f.line(&format!("ret %ArchxAny {cb1}"));
    f.label(&chk_list);
    let is_la = emit_tag_eq(f, "%ta", 5);
    let is_lb = emit_tag_eq(f, "%tb", 5);
    let both_l = f.t();
    let _ = writeln!(f.body, "  {both_l} = and i1 {is_la}, {is_lb}");
    let list_l = f.l("list");
    let err_l = f.l("err");
    f.line(&format!("br i1 {both_l}, label %{list_l}, label %{err_l}"));
    f.label(&list_l);
    let lc = f.t();
    let _ = writeln!(
        f.body,
        "  {lc} = call fastcc %ArchxAny @archx_any_list_concat(%ArchxAny %a, %ArchxAny %b)"
    );
    f.line(&format!("ret %ArchxAny {lc}"));
    f.label(&err_l);
    // pattern: left str -> concat str (20), left list -> concat list (21), else binop 0
    let p0 = f.t();
    let _ = writeln!(f.body, "  {p0} = select i1 {is_sa}, i64 {P_CONCAT_STR}, i64 {P_BINOP}");
    let p1 = f.t();
    let _ = writeln!(f.body, "  {p1} = select i1 {is_la}, i64 {P_CONCAT_LIST}, i64 {p0}");
    let msg = f.t();
    let _ = writeln!(
        f.body,
        "  {msg} = call fastcc %ArchxStr @archx_any_error_msg(i64 {p1}, %ArchxAny %a, %ArchxAny %b)"
    );
    let _ = writeln!(
        f.body,
        "  call fastcc void @archx_any_fail(i64 {KIND_TYPE}, %ArchxStr {msg})"
    );
    f.line("ret %ArchxAny zeroinitializer");
}

fn emit_op_sub(f: &mut FnBuilder, compat: bool) {
    emit_num_arith(f, compat, "fsub", "ssub", "@archx_bigint_sub");
    let is_sa = emit_tag_eq(f, "%ta", 7);
    let is_sb = emit_tag_eq(f, "%tb", 7);
    let both_s = f.t();
    let _ = writeln!(f.body, "  {both_s} = and i1 {is_sa}, {is_sb}");
    let set_l = f.l("set");
    let err_l = f.l("err");
    f.line(&format!("br i1 {both_s}, label %{set_l}, label %{err_l}"));
    f.label(&set_l);
    let so = f.t();
    let _ = writeln!(
        f.body,
        "  {so} = call fastcc %ArchxAny @archx_any_set_op(%ArchxAny %a, %ArchxAny %b, i64 0, ptr %reg)"
    );
    f.line(&format!("ret %ArchxAny {so}"));
    f.label(&err_l);
    emit_fail_binop(f, 1);
}

fn emit_op_mul(f: &mut FnBuilder, compat: bool) {
    emit_num_arith(f, compat, "fmul", "smul", "@archx_bigint_mul");
    let is_int = |f: &mut FnBuilder, tag: &str| -> String {
        let b = emit_tag_eq(f, tag, 1);
        let i = emit_tag_eq(f, tag, 2);
        let r = f.t();
        let _ = writeln!(f.body, "  {r} = or i1 {b}, {i}");
        r
    };
    let is_b_i = is_int(f, "%tb");
    let is_a_i = is_int(f, "%ta");
    let is_sa = emit_tag_eq(f, "%ta", 4);
    let is_sb = emit_tag_eq(f, "%tb", 4);
    let is_la = emit_tag_eq(f, "%ta", 5);
    let is_lb = emit_tag_eq(f, "%tb", 5);
    let a_str_int = f.t();
    let _ = writeln!(f.body, "  {a_str_int} = and i1 {is_sa}, {is_b_i}");
    let b_str_int = f.t();
    let _ = writeln!(f.body, "  {b_str_int} = and i1 {is_sb}, {is_a_i}");
    let any_str = f.t();
    let _ = writeln!(f.body, "  {any_str} = or i1 {a_str_int}, {b_str_int}");
    let str_l = f.l("strrepeat");
    let chk_list = f.l("chk_list");
    f.line(&format!("br i1 {any_str}, label %{str_l}, label %{chk_list}"));
    f.label(&str_l);
    let a_l = f.l("a_str");
    let b_l = f.l("b_str");
    f.line(&format!("br i1 {a_str_int}, label %{a_l}, label %{b_l}"));
    f.label(&a_l);
    f.line("%rsa0 = insertvalue %ArchxStr poison, i64 %wa1, 0");
    f.line("%rsa1 = insertvalue %ArchxStr %rsa0, i64 %wa2, 1");
    let rr1 = f.t();
    let _ = writeln!(
        f.body,
        "  {rr1} = call fastcc %ArchxStr @archx_str_repeat(%ArchxStr %rsa1, i64 %wb1, ptr %reg)"
    );
    let rr10 = f.t();
    let _ = writeln!(f.body, "  {rr10} = extractvalue %ArchxStr {rr1}, 0");
    let rr11 = f.t();
    let _ = writeln!(f.body, "  {rr11} = extractvalue %ArchxStr {rr1}, 1");
    let rb0 = f.t();
    let _ = writeln!(f.body, "  {rb0} = insertvalue %ArchxAny {{ i64 4, i64 0, i64 0 }}, i64 {rr10}, 1");
    let rb1 = f.t();
    let _ = writeln!(f.body, "  {rb1} = insertvalue %ArchxAny {rb0}, i64 {rr11}, 2");
    f.line(&format!("ret %ArchxAny {rb1}"));
    f.label(&b_l);
    f.line("%rsb0 = insertvalue %ArchxStr poison, i64 %wb1, 0");
    f.line("%rsb1 = insertvalue %ArchxStr %rsb0, i64 %wb2, 1");
    let rr2 = f.t();
    let _ = writeln!(
        f.body,
        "  {rr2} = call fastcc %ArchxStr @archx_str_repeat(%ArchxStr %rsb1, i64 %wa1, ptr %reg)"
    );
    let rr20 = f.t();
    let _ = writeln!(f.body, "  {rr20} = extractvalue %ArchxStr {rr2}, 0");
    let rr21 = f.t();
    let _ = writeln!(f.body, "  {rr21} = extractvalue %ArchxStr {rr2}, 1");
    let rb2 = f.t();
    let _ = writeln!(f.body, "  {rb2} = insertvalue %ArchxAny {{ i64 4, i64 0, i64 0 }}, i64 {rr20}, 1");
    let rb3 = f.t();
    let _ = writeln!(f.body, "  {rb3} = insertvalue %ArchxAny {rb2}, i64 {rr21}, 2");
    f.line(&format!("ret %ArchxAny {rb3}"));

    f.label(&chk_list);
    let a_list_int = f.t();
    let _ = writeln!(f.body, "  {a_list_int} = and i1 {is_la}, {is_b_i}");
    let b_list_int = f.t();
    let _ = writeln!(f.body, "  {b_list_int} = and i1 {is_lb}, {is_a_i}");
    let any_list = f.t();
    let _ = writeln!(f.body, "  {any_list} = or i1 {a_list_int}, {b_list_int}");
    let list_l = f.l("listrepeat");
    let err_l = f.l("err");
    f.line(&format!("br i1 {any_list}, label %{list_l}, label %{err_l}"));
    f.label(&list_l);
    let la_l = f.l("a_list");
    let lb_l = f.l("b_list");
    f.line(&format!("br i1 {a_list_int}, label %{la_l}, label %{lb_l}"));
    f.label(&la_l);
    let lr1 = f.t();
    let _ = writeln!(
        f.body,
        "  {lr1} = call fastcc %ArchxAny @archx_any_list_repeat(%ArchxAny %a, i64 %wb1)"
    );
    f.line(&format!("ret %ArchxAny {lr1}"));
    f.label(&lb_l);
    let lr2 = f.t();
    let _ = writeln!(
        f.body,
        "  {lr2} = call fastcc %ArchxAny @archx_any_list_repeat(%ArchxAny %b, i64 %wa1)"
    );
    f.line(&format!("ret %ArchxAny {lr2}"));

    f.label(&err_l);
    let is_seq_a = f.t();
    let _ = writeln!(f.body, "  {is_seq_a} = or i1 {is_sa}, {is_la}");
    let is_seq_b = f.t();
    let _ = writeln!(f.body, "  {is_seq_b} = or i1 {is_sb}, {is_lb}");
    let pe = f.t();
    let _ = writeln!(
        f.body,
        "  {pe} = select i1 {is_seq_b}, i64 {P_MUL_SEQ_LEFT}, i64 {P_BINOP}"
    );
    let pat = f.t();
    let _ = writeln!(
        f.body,
        "  {pat} = select i1 {is_seq_a}, i64 {P_MUL_SEQ_RIGHT}, i64 {pe}"
    );
    let msg = f.t();
    let _ = writeln!(
        f.body,
        "  {msg} = call fastcc %ArchxStr @archx_any_error_msg(i64 {pat}, %ArchxAny %a, %ArchxAny %b)"
    );
    let _ = writeln!(
        f.body,
        "  call fastcc void @archx_any_fail(i64 {KIND_TYPE}, %ArchxStr {msg})"
    );
    f.line("ret %ArchxAny zeroinitializer");
}

fn emit_op_div(f: &mut FnBuilder, _compat: bool) {
    let na = emit_is_num(f, "%ta");
    let nb = emit_is_num(f, "%tb");
    let both = f.t();
    let _ = writeln!(f.body, "  {both} = and i1 {na}, {nb}");
    let num_l = f.l("num");
    let err_l = f.l("err");
    f.line(&format!("br i1 {both}, label %{num_l}, label %{err_l}"));
    f.label(&num_l);
    let af = emit_tag_eq(f, "%ta", 3);
    let bf = emit_tag_eq(f, "%tb", 3);
    let a8 = emit_tag_eq(f, "%ta", 8);
    let b8 = emit_tag_eq(f, "%tb", 8);
    let f0 = f.t();
    let _ = writeln!(f.body, "  {f0} = or i1 {af}, {bf}");
    let b0 = f.t();
    let _ = writeln!(f.body, "  {b0} = or i1 {a8}, {b8}");
    let usef = f.t();
    let _ = writeln!(f.body, "  {usef} = or i1 {f0}, {b0}");
    let flt_l = f.l("flt");
    let int_l = f.l("int");
    f.line(&format!(
        "br i1 {usef}, label %{flt_l}, label %{int_l}"
    ));
    f.label(&flt_l);
    let da = f.t();
    let _ = writeln!(f.body, "  {da} = call fastcc double @archx_any_to_f64(%ArchxAny %a)");
    let db = f.t();
    let _ = writeln!(f.body, "  {db} = call fastcc double @archx_any_to_f64(%ArchxAny %b)");
    let z = f.t();
    let _ = writeln!(f.body, "  {z} = fcmp oeq double {db}, 0.0");
    let zl = f.l("zero");
    let okl = f.l("ok");
    f.line(&format!("br i1 {z}, label %{zl}, label %{okl}"));
    f.label(&zl);
    emit_fail_static(f, KIND_ZERO_DIVISION, "@.any.msg.divzero", "%ArchxAny", "zeroinitializer");
    f.label(&okl);
    let r = f.t();
    let _ = writeln!(f.body, "  {r} = fdiv double {da}, {db}");
    let boxed = emit_box_float(f, &r);
    f.line(&format!("ret %ArchxAny {boxed}"));
    f.label(&int_l);
    let z2 = f.t();
    let _ = writeln!(f.body, "  {z2} = icmp eq i64 %wb1, 0");
    let zl2 = f.l("zero");
    let okl2 = f.l("ok");
    f.line(&format!("br i1 {z2}, label %{zl2}, label %{okl2}"));
    f.label(&zl2);
    emit_fail_static(f, KIND_ZERO_DIVISION, "@.any.msg.divzero", "%ArchxAny", "zeroinitializer");
    f.label(&okl2);
    let r2 = f.t();
    let _ = writeln!(
        f.body,
        "  {r2} = call fastcc double @archx_i64_div_to_f64(i64 %wa1, i64 %wb1)"
    );
    let box2 = emit_box_float(f, &r2);
    f.line(&format!("ret %ArchxAny {box2}"));
    f.label(&err_l);
    emit_fail_binop(f, 3);
}

fn emit_op_floordiv(f: &mut FnBuilder, compat: bool) {
    let na = emit_is_num(f, "%ta");
    let nb = emit_is_num(f, "%tb");
    let both = f.t();
    let _ = writeln!(f.body, "  {both} = and i1 {na}, {nb}");
    let num_l = f.l("num");
    let err_l = f.l("err");
    f.line(&format!("br i1 {both}, label %{num_l}, label %{err_l}"));
    f.label(&num_l);
    let af = emit_tag_eq(f, "%ta", 3);
    let bf = emit_tag_eq(f, "%tb", 3);
    let anyf = f.t();
    let _ = writeln!(f.body, "  {anyf} = or i1 {af}, {bf}");
    let flt_l = f.l("flt");
    let int_l = f.l("int");
    f.line(&format!("br i1 {anyf}, label %{flt_l}, label %{int_l}"));

    f.label(&flt_l);
    let da = f.t();
    let _ = writeln!(f.body, "  {da} = call fastcc double @archx_any_to_f64(%ArchxAny %a)");
    let db = f.t();
    let _ = writeln!(f.body, "  {db} = call fastcc double @archx_any_to_f64(%ArchxAny %b)");
    let z = f.t();
    let _ = writeln!(f.body, "  {z} = fcmp oeq double {db}, 0.0");
    let zl = f.l("zero");
    let okl = f.l("ok");
    f.line(&format!("br i1 {z}, label %{zl}, label %{okl}"));
    f.label(&zl);
    emit_fail_static(f, KIND_ZERO_DIVISION, "@.any.msg.divzero", "%ArchxAny", "zeroinitializer");
    f.label(&okl);
    if compat {
        let r0 = f.t();
        let _ = writeln!(f.body, "  {r0} = frem double {da}, {db}");
        let nz = f.t();
        let _ = writeln!(f.body, "  {nz} = fcmp one double {r0}, 0.0");
        let rsign = f.t();
        let _ = writeln!(f.body, "  {rsign} = fcmp olt double {r0}, 0.0");
        let bsign = f.t();
        let _ = writeln!(f.body, "  {bsign} = fcmp olt double {db}, 0.0");
        let differ = f.t();
        let _ = writeln!(f.body, "  {differ} = xor i1 {rsign}, {bsign}");
        let need = f.t();
        let _ = writeln!(f.body, "  {need} = and i1 {nz}, {differ}");
        let diff = f.t();
        let _ = writeln!(f.body, "  {diff} = fsub double {da}, {r0}");
        let divraw = f.t();
        let _ = writeln!(f.body, "  {divraw} = fdiv double {diff}, {db}");
        let divm1 = f.t();
        let _ = writeln!(f.body, "  {divm1} = fsub double {divraw}, 1.0");
        let div = f.t();
        let _ = writeln!(f.body, "  {div} = select i1 {need}, double {divm1}, double {divraw}");
        let fl = f.t();
        let _ = writeln!(f.body, "  {fl} = call double @llvm.floor.f64(double {div})");
        let frac = f.t();
        let _ = writeln!(f.body, "  {frac} = fsub double {div}, {fl}");
        let nearup = f.t();
        let _ = writeln!(f.body, "  {nearup} = fcmp ogt double {frac}, 0.5");
        let fl1 = f.t();
        let _ = writeln!(f.body, "  {fl1} = fadd double {fl}, 1.0");
        let fladj = f.t();
        let _ = writeln!(f.body, "  {fladj} = select i1 {nearup}, double {fl1}, double {fl}");
        let qz = f.t();
        let _ = writeln!(f.body, "  {qz} = fcmp oeq double {div}, 0.0");
        let lb = f.t();
        let _ = writeln!(f.body, "  {lb} = bitcast double {da} to i64");
        let rb = f.t();
        let _ = writeln!(f.body, "  {rb} = bitcast double {db} to i64");
        let xb = f.t();
        let _ = writeln!(f.body, "  {xb} = xor i64 {lb}, {rb}");
        let sz = f.t();
        let _ = writeln!(f.body, "  {sz} = and i64 {xb}, -9223372036854775808");
        let qzv = f.t();
        let _ = writeln!(f.body, "  {qzv} = bitcast i64 {sz} to double");
        let res = f.t();
        let _ = writeln!(f.body, "  {res} = select i1 {qz}, double {qzv}, double {fladj}");
        let boxed = emit_box_float(f, &res);
        f.line(&format!("ret %ArchxAny {boxed}"));
    } else {
        let q = f.t();
        let _ = writeln!(f.body, "  {q} = fdiv double {da}, {db}");
        let fl = f.t();
        let _ = writeln!(f.body, "  {fl} = call double @llvm.floor.f64(double {q})");
        let boxed = emit_box_float(f, &fl);
        f.line(&format!("ret %ArchxAny {boxed}"));
    }

    f.label(&int_l);
    let a8 = emit_tag_eq(f, "%ta", 8);
    let b8 = emit_tag_eq(f, "%tb", 8);
    let anyb = f.t();
    let _ = writeln!(f.body, "  {anyb} = or i1 {a8}, {b8}");
    let big_l = f.l("big");
    let small_l = f.l("small");
    f.line(&format!("br i1 {anyb}, label %{big_l}, label %{small_l}"));
    f.label(&big_l);
    let ba = f.t();
    let _ = writeln!(f.body, "  {ba} = call fastcc %ArchxBig @archx_any_to_big(%ArchxAny %a)");
    let bb = f.t();
    let _ = writeln!(f.body, "  {bb} = call fastcc %ArchxBig @archx_any_to_big(%ArchxAny %b)");
    let bz = f.t();
    let _ = writeln!(f.body, "  {bz} = insertvalue %ArchxBig {{ i64 0, ptr null }}, i64 0, 0");
    let cz = f.t();
    let _ = writeln!(f.body, "  {cz} = call fastcc i64 @archx_bigint_cmp(%ArchxBig {bb}, %ArchxBig {bz})");
    let isz = f.t();
    let _ = writeln!(f.body, "  {isz} = icmp eq i64 {cz}, 0");
    let bzl = f.l("zero");
    let bol = f.l("ok");
    f.line(&format!("br i1 {isz}, label %{bzl}, label %{bol}"));
    f.label(&bzl);
    emit_fail_static(f, KIND_ZERO_DIVISION, "@.any.msg.divzero", "%ArchxAny", "zeroinitializer");
    f.label(&bol);
    let bq = f.t();
    let _ = writeln!(f.body, "  {bq} = call fastcc %ArchxBig @archx_bigint_floordiv(%ArchxBig {ba}, %ArchxBig {bb})");
    let bo = f.t();
    let _ = writeln!(f.body, "  {bo} = call fastcc %ArchxAny @archx_any_from_big(%ArchxBig {bq})");
    f.line(&format!("ret %ArchxAny {bo}"));
    f.label(&small_l);
    let z2 = f.t();
    let _ = writeln!(f.body, "  {z2} = icmp eq i64 %wb1, 0");
    let zl2 = f.l("zero");
    let ok2 = f.l("ok");
    f.line(&format!("br i1 {z2}, label %{zl2}, label %{ok2}"));
    f.label(&zl2);
    emit_fail_static(f, KIND_ZERO_DIVISION, "@.any.msg.divzero", "%ArchxAny", "zeroinitializer");
    f.label(&ok2);
    let ismin = f.t();
    let _ = writeln!(f.body, "  {ismin} = icmp eq i64 %wa1, -9223372036854775808");
    let ism1 = f.t();
    let _ = writeln!(f.body, "  {ism1} = icmp eq i64 %wb1, -1");
    let ovf = f.t();
    let _ = writeln!(f.body, "  {ovf} = and i1 {ismin}, {ism1}");
    let ovfl = f.l("ovf");
    let norml = f.l("normal");
    f.line(&format!("br i1 {ovf}, label %{ovfl}, label %{norml}"));
    f.label(&ovfl);
    if compat {
        let sba = pack_small_big(f, "%wa1");
        let sbb = pack_small_big(f, "%wb1");
        let bq2 = f.t();
        let _ = writeln!(f.body, "  {bq2} = call fastcc %ArchxBig @archx_bigint_floordiv(%ArchxBig {sba}, %ArchxBig {sbb})");
        let bo2 = f.t();
        let _ = writeln!(f.body, "  {bo2} = call fastcc %ArchxAny @archx_any_from_big(%ArchxBig {bq2})");
        f.line(&format!("ret %ArchxAny {bo2}"));
    } else {
        emit_fail_static(f, KIND_OVERFLOW, "@.any.msg.overflow", "%ArchxAny", "zeroinitializer");
    }
    f.label(&norml);
    let safe = f.t();
    let _ = writeln!(f.body, "  {safe} = select i1 {ovf}, i64 1, i64 %wb1");
    let q = f.t();
    let _ = writeln!(f.body, "  {q} = sdiv i64 %wa1, {safe}");
    let rem = f.t();
    let _ = writeln!(f.body, "  {rem} = srem i64 %wa1, {safe}");
    let rnz = f.t();
    let _ = writeln!(f.body, "  {rnz} = icmp ne i64 {rem}, 0");
    let xr = f.t();
    let _ = writeln!(f.body, "  {xr} = xor i64 %wa1, {safe}");
    let sign = f.t();
    let _ = writeln!(f.body, "  {sign} = icmp slt i64 {xr}, 0");
    let need = f.t();
    let _ = writeln!(f.body, "  {need} = and i1 {rnz}, {sign}");
    let adj = f.t();
    let _ = writeln!(f.body, "  {adj} = zext i1 {need} to i64");
    let res = f.t();
    let _ = writeln!(f.body, "  {res} = sub i64 {q}, {adj}");
    let boxed = emit_box_i64(f, &res);
    f.line(&format!("ret %ArchxAny {boxed}"));

    f.label(&err_l);
    emit_fail_binop(f, 4);
}

fn emit_op_mod(f: &mut FnBuilder, compat: bool) {
    let na = emit_is_num(f, "%ta");
    let nb = emit_is_num(f, "%tb");
    let both = f.t();
    let _ = writeln!(f.body, "  {both} = and i1 {na}, {nb}");
    let num_l = f.l("num");
    let err_l = f.l("err");
    f.line(&format!("br i1 {both}, label %{num_l}, label %{err_l}"));
    f.label(&num_l);
    let af = emit_tag_eq(f, "%ta", 3);
    let bf = emit_tag_eq(f, "%tb", 3);
    let anyf = f.t();
    let _ = writeln!(f.body, "  {anyf} = or i1 {af}, {bf}");
    let flt_l = f.l("flt");
    let int_l = f.l("int");
    f.line(&format!("br i1 {anyf}, label %{flt_l}, label %{int_l}"));
    f.label(&flt_l);
    let da = f.t();
    let _ = writeln!(f.body, "  {da} = call fastcc double @archx_any_to_f64(%ArchxAny %a)");
    let db = f.t();
    let _ = writeln!(f.body, "  {db} = call fastcc double @archx_any_to_f64(%ArchxAny %b)");
    let z = f.t();
    let _ = writeln!(f.body, "  {z} = fcmp oeq double {db}, 0.0");
    let zl = f.l("zero");
    let okl = f.l("ok");
    f.line(&format!("br i1 {z}, label %{zl}, label %{okl}"));
    f.label(&zl);
    emit_fail_static(f, KIND_ZERO_DIVISION, "@.any.msg.divzero", "%ArchxAny", "zeroinitializer");
    f.label(&okl);
    if compat {
        let r0 = f.t();
        let _ = writeln!(f.body, "  {r0} = frem double {da}, {db}");
        let nz = f.t();
        let _ = writeln!(f.body, "  {nz} = fcmp one double {r0}, 0.0");
        let rsign = f.t();
        let _ = writeln!(f.body, "  {rsign} = fcmp olt double {r0}, 0.0");
        let bsign = f.t();
        let _ = writeln!(f.body, "  {bsign} = fcmp olt double {db}, 0.0");
        let differ = f.t();
        let _ = writeln!(f.body, "  {differ} = xor i1 {rsign}, {bsign}");
        let need = f.t();
        let _ = writeln!(f.body, "  {need} = and i1 {nz}, {differ}");
        let adj = f.t();
        let _ = writeln!(f.body, "  {adj} = select i1 {need}, double {db}, double 0.0");
        let res = f.t();
        let _ = writeln!(f.body, "  {res} = fadd double {r0}, {adj}");
        let isz = f.t();
        let _ = writeln!(f.body, "  {isz} = fcmp oeq double {r0}, 0.0");
        let bbits = f.t();
        let _ = writeln!(f.body, "  {bbits} = bitcast double {db} to i64");
        let sbit = f.t();
        let _ = writeln!(f.body, "  {sbit} = and i64 {bbits}, -9223372036854775808");
        let zsign = f.t();
        let _ = writeln!(f.body, "  {zsign} = bitcast i64 {sbit} to double");
        let fres = f.t();
        let _ = writeln!(f.body, "  {fres} = select i1 {isz}, double {zsign}, double {res}");
        let boxed = emit_box_float(f, &fres);
        f.line(&format!("ret %ArchxAny {boxed}"));
    } else {
        let r = f.t();
        let _ = writeln!(f.body, "  {r} = frem double {da}, {db}");
        let boxed = emit_box_float(f, &r);
        f.line(&format!("ret %ArchxAny {boxed}"));
    }

    f.label(&int_l);
    let a8 = emit_tag_eq(f, "%ta", 8);
    let b8 = emit_tag_eq(f, "%tb", 8);
    let anyb = f.t();
    let _ = writeln!(f.body, "  {anyb} = or i1 {a8}, {b8}");
    let big_l = f.l("big");
    let small_l = f.l("small");
    f.line(&format!("br i1 {anyb}, label %{big_l}, label %{small_l}"));
    f.label(&big_l);
    let ba = f.t();
    let _ = writeln!(f.body, "  {ba} = call fastcc %ArchxBig @archx_any_to_big(%ArchxAny %a)");
    let bb = f.t();
    let _ = writeln!(f.body, "  {bb} = call fastcc %ArchxBig @archx_any_to_big(%ArchxAny %b)");
    let bz = f.t();
    let _ = writeln!(f.body, "  {bz} = insertvalue %ArchxBig {{ i64 0, ptr null }}, i64 0, 0");
    let cz = f.t();
    let _ = writeln!(f.body, "  {cz} = call fastcc i64 @archx_bigint_cmp(%ArchxBig {bb}, %ArchxBig {bz})");
    let isz = f.t();
    let _ = writeln!(f.body, "  {isz} = icmp eq i64 {cz}, 0");
    let bzl = f.l("zero");
    let bol = f.l("ok");
    f.line(&format!("br i1 {isz}, label %{bzl}, label %{bol}"));
    f.label(&bzl);
    emit_fail_static(f, KIND_ZERO_DIVISION, "@.any.msg.divzero", "%ArchxAny", "zeroinitializer");
    f.label(&bol);
    let bm = f.t();
    let _ = writeln!(f.body, "  {bm} = call fastcc %ArchxBig @archx_bigint_mod(%ArchxBig {ba}, %ArchxBig {bb})");
    let bo = f.t();
    let _ = writeln!(f.body, "  {bo} = call fastcc %ArchxAny @archx_any_from_big(%ArchxBig {bm})");
    f.line(&format!("ret %ArchxAny {bo}"));
    f.label(&small_l);
    let z2 = f.t();
    let _ = writeln!(f.body, "  {z2} = icmp eq i64 %wb1, 0");
    let zl2 = f.l("zero");
    let ok2 = f.l("ok");
    f.line(&format!("br i1 {z2}, label %{zl2}, label %{ok2}"));
    f.label(&zl2);
    emit_fail_static(f, KIND_ZERO_DIVISION, "@.any.msg.divzero", "%ArchxAny", "zeroinitializer");
    f.label(&ok2);
    let ismin = f.t();
    let _ = writeln!(f.body, "  {ismin} = icmp eq i64 %wa1, -9223372036854775808");
    let ism1 = f.t();
    let _ = writeln!(f.body, "  {ism1} = icmp eq i64 %wb1, -1");
    let ovf = f.t();
    let _ = writeln!(f.body, "  {ovf} = and i1 {ismin}, {ism1}");
    let safe = f.t();
    let _ = writeln!(f.body, "  {safe} = select i1 {ovf}, i64 1, i64 %wb1");
    let raw = f.t();
    let _ = writeln!(f.body, "  {raw} = srem i64 %wa1, {safe}");
    let rnz = f.t();
    let _ = writeln!(f.body, "  {rnz} = icmp ne i64 {raw}, 0");
    let rs = f.t();
    let _ = writeln!(f.body, "  {rs} = icmp slt i64 {raw}, 0");
    let bs = f.t();
    let _ = writeln!(f.body, "  {bs} = icmp slt i64 {safe}, 0");
    let diff = f.t();
    let _ = writeln!(f.body, "  {diff} = xor i1 {rs}, {bs}");
    let need = f.t();
    let _ = writeln!(f.body, "  {need} = and i1 {rnz}, {diff}");
    let adj = f.t();
    let _ = writeln!(f.body, "  {adj} = select i1 {need}, i64 {safe}, i64 0");
    let res = f.t();
    let _ = writeln!(f.body, "  {res} = add i64 {raw}, {adj}");
    let boxed = emit_box_i64(f, &res);
    f.line(&format!("ret %ArchxAny {boxed}"));

    f.label(&err_l);
    // CPython's `%` accepts a mapping/sequence operand on a format string with no
    // conversions (returns the format unchanged); anything else on the left is an operand
    // TypeError. (Format-spec `%` with conversions remains a documented limitation.)
    let is_sa = emit_tag_eq(f, "%ta", 4);
    let str_err = f.l("strfmt_err");
    let plain_err = f.l("plain_err");
    f.line(&format!(
        "br i1 {is_sa}, label %{str_err}, label %{plain_err}"
    ));
    f.label(&str_err);
    let rhs_list = emit_tag_eq(f, "%tb", 5);
    let rhs_dict = emit_tag_eq(f, "%tb", 6);
    let rhs_ok = f.t();
    let _ = writeln!(f.body, "  {rhs_ok} = or i1 {rhs_list}, {rhs_dict}");
    let fmt_ret = f.l("fmt_ret");
    let fmt_bad = f.l("fmt_bad");
    f.line(&format!(
        "br i1 {rhs_ok}, label %{fmt_ret}, label %{fmt_bad}"
    ));
    f.label(&fmt_ret);
    f.line("%fsa0 = insertvalue %ArchxStr poison, i64 %wa1, 0");
    f.line("%fsa1 = insertvalue %ArchxStr %fsa0, i64 %wa2, 1");
    let fclone = f.t();
    let _ = writeln!(
        f.body,
        "  {fclone} = call fastcc %ArchxStr @archx_str_clone(%ArchxStr %fsa1)"
    );
    let fc0 = f.t();
    let _ = writeln!(f.body, "  {fc0} = extractvalue %ArchxStr {fclone}, 0");
    let fc1 = f.t();
    let _ = writeln!(f.body, "  {fc1} = extractvalue %ArchxStr {fclone}, 1");
    let fb0 = f.t();
    let _ = writeln!(f.body, "  {fb0} = insertvalue %ArchxAny {{ i64 4, i64 0, i64 0 }}, i64 {fc0}, 1");
    let fb1 = f.t();
    let _ = writeln!(f.body, "  {fb1} = insertvalue %ArchxAny {fb0}, i64 {fc1}, 2");
    f.line(&format!("ret %ArchxAny {fb1}"));
    f.label(&fmt_bad);
    emit_fail_static(f, KIND_TYPE, "@.any.msg.strfmt", "%ArchxAny", "zeroinitializer");
    f.label(&plain_err);
    emit_fail_binop(f, 5);
}

fn emit_op_pow(f: &mut FnBuilder, compat: bool) {
    let na = emit_is_num(f, "%ta");
    let nb = emit_is_num(f, "%tb");
    let both = f.t();
    let _ = writeln!(f.body, "  {both} = and i1 {na}, {nb}");
    let num_l = f.l("num");
    let err_l = f.l("err");
    f.line(&format!("br i1 {both}, label %{num_l}, label %{err_l}"));
    f.label(&num_l);
    let af = emit_tag_eq(f, "%ta", 3);
    let bf = emit_tag_eq(f, "%tb", 3);
    let anyf = f.t();
    let _ = writeln!(f.body, "  {anyf} = or i1 {af}, {bf}");
    let flt_l = f.l("flt");
    let int_l = f.l("int");
    f.line(&format!("br i1 {anyf}, label %{flt_l}, label %{int_l}"));
    f.label(&flt_l);
    let da = f.t();
    let _ = writeln!(f.body, "  {da} = call fastcc double @archx_any_to_f64(%ArchxAny %a)");
    let db = f.t();
    let _ = writeln!(f.body, "  {db} = call fastcc double @archx_any_to_f64(%ArchxAny %b)");
    let bz = f.t();
    let _ = writeln!(f.body, "  {bz} = fcmp oeq double {da}, 0.0");
    let en = f.t();
    let _ = writeln!(f.body, "  {en} = fcmp olt double {db}, 0.0");
    let zneg = f.t();
    let _ = writeln!(f.body, "  {zneg} = and i1 {bz}, {en}");
    let znl = f.l("zeroneg");
    let fok = f.l("fok");
    f.line(&format!("br i1 {zneg}, label %{znl}, label %{fok}"));
    f.label(&znl);
    emit_fail_static(f, KIND_ZERO_DIVISION, "@.any.msg.zeronegpow", "%ArchxAny", "zeroinitializer");
    f.label(&fok);
    let r = f.t();
    let _ = writeln!(f.body, "  {r} = call double @llvm.pow.f64(double {da}, double {db})");
    if compat {
        let lb = f.t();
        let _ = writeln!(f.body, "  {lb} = bitcast double {da} to i64");
        let la = f.t();
        let _ = writeln!(f.body, "  {la} = and i64 {lb}, 9223372036854775807");
        let lfin = f.t();
        let _ = writeln!(f.body, "  {lfin} = icmp ult i64 {la}, 9218868437227405312");
        let rb = f.t();
        let _ = writeln!(f.body, "  {rb} = bitcast double {db} to i64");
        let ra = f.t();
        let _ = writeln!(f.body, "  {ra} = and i64 {rb}, 9223372036854775807");
        let rfin = f.t();
        let _ = writeln!(f.body, "  {rfin} = icmp ult i64 {ra}, 9218868437227405312");
        let resb = f.t();
        let _ = writeln!(f.body, "  {resb} = bitcast double {r} to i64");
        let resa = f.t();
        let _ = writeln!(f.body, "  {resa} = and i64 {resb}, 9223372036854775807");
        let rinf = f.t();
        let _ = writeln!(f.body, "  {rinf} = icmp eq i64 {resa}, 9218868437227405312");
        let finboth = f.t();
        let _ = writeln!(f.body, "  {finboth} = and i1 {lfin}, {rfin}");
        let bad = f.t();
        let _ = writeln!(f.body, "  {bad} = and i1 {rinf}, {finboth}");
        let bl = f.l("powovf");
        let ol = f.l("powok");
        f.line(&format!("br i1 {bad}, label %{bl}, label %{ol}"));
        f.label(&bl);
        emit_fail_static(f, KIND_OVERFLOW, "@.any.msg.powoverflow", "%ArchxAny", "zeroinitializer");
        f.label(&ol);
    }
    let boxed = emit_box_float(f, &r);
    f.line(&format!("ret %ArchxAny {boxed}"));

    f.label(&int_l);
    let b8 = emit_tag_eq(f, "%tb", 8);
    let exp_big = f.l("expbig");
    let exp_small = f.l("expsmall");
    f.line(&format!("br i1 {b8}, label %{exp_big}, label %{exp_small}"));
    f.label(&exp_small);
    let neg = f.t();
    let _ = writeln!(f.body, "  {neg} = icmp slt i64 %wb1, 0");
    let neg_l = f.l("negexp");
    let pos_l = f.l("posexp");
    f.line(&format!("br i1 {neg}, label %{neg_l}, label %{pos_l}"));
    f.label(&neg_l);
    if compat {
        let basef = f.t();
        let _ = writeln!(f.body, "  {basef} = call fastcc double @archx_any_to_f64(%ArchxAny %a)");
        let ez = f.t();
        let _ = writeln!(f.body, "  {ez} = fcmp oeq double {basef}, 0.0");
        let ezl = f.l("zeroneg");
        let eok = f.l("negok");
        f.line(&format!("br i1 {ez}, label %{ezl}, label %{eok}"));
        f.label(&ezl);
        emit_fail_static(f, KIND_ZERO_DIVISION, "@.any.msg.zeronegpow", "%ArchxAny", "zeroinitializer");
        f.label(&eok);
        let expf = f.t();
        let _ = writeln!(f.body, "  {expf} = sitofp i64 %wb1 to double");
        let pr = f.t();
        let _ = writeln!(f.body, "  {pr} = call double @llvm.pow.f64(double {basef}, double {expf})");
        let boxed = emit_box_float(f, &pr);
        f.line(&format!("ret %ArchxAny {boxed}"));
    } else {
        emit_fail_static(f, KIND_VALUE, "@.any.msg.negexp", "%ArchxAny", "zeroinitializer");
    }
    f.label(&pos_l);
    if compat {
        let ba = f.t();
        let _ = writeln!(f.body, "  {ba} = call fastcc %ArchxBig @archx_any_to_big(%ArchxAny %a)");
        let pr = f.t();
        let _ = writeln!(f.body, "  {pr} = call fastcc %ArchxBig @archx_bigint_pow(%ArchxBig {ba}, i64 %wb1)");
        let bo = f.t();
        let _ = writeln!(f.body, "  {bo} = call fastcc %ArchxAny @archx_any_from_big(%ArchxBig {pr})");
        f.line(&format!("ret %ArchxAny {bo}"));
    } else {
        let pr = f.t();
        let _ = writeln!(f.body, "  {pr} = call fastcc i64 @archx_any_ipow_checked(i64 %wa1, i64 %wb1)");
        let boxed = emit_box_i64(f, &pr);
        f.line(&format!("ret %ArchxAny {boxed}"));
    }
    f.label(&exp_big);
    if compat {
        let bb = f.t();
        let _ = writeln!(f.body, "  {bb} = call fastcc %ArchxBig @archx_any_to_big(%ArchxAny %b)");
        let bz = f.t();
        let _ = writeln!(f.body, "  {bz} = insertvalue %ArchxBig {{ i64 0, ptr null }}, i64 0, 0");
        let cz = f.t();
        let _ = writeln!(f.body, "  {cz} = call fastcc i64 @archx_bigint_cmp(%ArchxBig {bb}, %ArchxBig {bz})");
        let isneg = f.t();
        let _ = writeln!(f.body, "  {isneg} = icmp slt i64 {cz}, 0");
        let negbig = f.l("negbig");
        let posbig = f.l("posbig");
        f.line(&format!("br i1 {isneg}, label %{negbig}, label %{posbig}"));
        f.label(&negbig);
        let basef = f.t();
        let _ = writeln!(f.body, "  {basef} = call fastcc double @archx_any_to_f64(%ArchxAny %a)");
        let ez = f.t();
        let _ = writeln!(f.body, "  {ez} = fcmp oeq double {basef}, 0.0");
        let ezl = f.l("zeroneg");
        let eok = f.l("negok");
        f.line(&format!("br i1 {ez}, label %{ezl}, label %{eok}"));
        f.label(&ezl);
        emit_fail_static(f, KIND_ZERO_DIVISION, "@.any.msg.zeronegpow", "%ArchxAny", "zeroinitializer");
        f.label(&eok);
        let expf = f.t();
        let _ = writeln!(f.body, "  {expf} = call fastcc double @archx_any_to_f64(%ArchxAny %b)");
        let pr = f.t();
        let _ = writeln!(f.body, "  {pr} = call double @llvm.pow.f64(double {basef}, double {expf})");
        let boxed = emit_box_float(f, &pr);
        f.line(&format!("ret %ArchxAny {boxed}"));
        f.label(&posbig);
        let ei = f.t();
        let _ = writeln!(f.body, "  {ei} = call fastcc i64 @archx_bigint_narrow(%ArchxBig {bb})");
        let ba = f.t();
        let _ = writeln!(f.body, "  {ba} = call fastcc %ArchxBig @archx_any_to_big(%ArchxAny %a)");
        let pr = f.t();
        let _ = writeln!(f.body, "  {pr} = call fastcc %ArchxBig @archx_bigint_pow(%ArchxBig {ba}, i64 {ei})");
        let bo = f.t();
        let _ = writeln!(f.body, "  {bo} = call fastcc %ArchxAny @archx_any_from_big(%ArchxBig {pr})");
        f.line(&format!("ret %ArchxAny {bo}"));
    } else {
        f.line("ret %ArchxAny zeroinitializer");
    }

    f.label(&err_l);
    emit_fail_binop(f, 6);
}

fn emit_op_bitwise(f: &mut FnBuilder, op_code: i64, instr: &str, set_code: i64) {
    let s_a = emit_tag_eq(f, "%ta", 7);
    let s_b = emit_tag_eq(f, "%tb", 7);
    let both_set = f.t();
    let _ = writeln!(f.body, "  {both_set} = and i1 {s_a}, {s_b}");
    let set_l = f.l("set");
    let not_set = f.l("not_set");
    f.line(&format!(
        "br i1 {both_set}, label %{set_l}, label %{not_set}"
    ));
    f.label(&set_l);
    let so = f.t();
    let _ = writeln!(
        f.body,
        "  {so} = call fastcc %ArchxAny @archx_any_set_op(%ArchxAny %a, %ArchxAny %b, i64 {set_code}, ptr %reg)"
    );
    f.line(&format!("ret %ArchxAny {so}"));

    f.label(&not_set);
    let a1 = emit_tag_eq(f, "%ta", 1);
    let a2 = emit_tag_eq(f, "%ta", 2);
    let ai = f.t();
    let _ = writeln!(f.body, "  {ai} = or i1 {a1}, {a2}");
    let b1 = emit_tag_eq(f, "%tb", 1);
    let b2 = emit_tag_eq(f, "%tb", 2);
    let bi = f.t();
    let _ = writeln!(f.body, "  {bi} = or i1 {b1}, {b2}");
    let bothi = f.t();
    let _ = writeln!(f.body, "  {bothi} = and i1 {ai}, {bi}");
    let int_l = f.l("int");
    let not_int = f.l("not_int");
    f.line(&format!(
        "br i1 {bothi}, label %{int_l}, label %{not_int}"
    ));
    f.label(&int_l);
    let v = f.t();
    let _ = writeln!(f.body, "  {v} = {instr} i64 %wa1, %wb1");
    let both_bool = f.t();
    let _ = writeln!(f.body, "  {both_bool} = and i1 {a1}, {b1}");
    let tagv = f.t();
    let _ = writeln!(f.body, "  {tagv} = select i1 {both_bool}, i64 1, i64 2");
    let r0 = f.t();
    let _ = writeln!(
        f.body,
        "  {r0} = insertvalue %ArchxAny {{ i64 0, i64 0, i64 0 }}, i64 {tagv}, 0"
    );
    let r1 = f.t();
    let _ = writeln!(f.body, "  {r1} = insertvalue %ArchxAny {r0}, i64 {v}, 1");
    f.line(&format!("ret %ArchxAny {r1}"));
    f.label(&not_int);
    let a8 = emit_tag_eq(f, "%ta", 8);
    let b8 = emit_tag_eq(f, "%tb", 8);
    let any_big = f.t();
    let _ = writeln!(f.body, "  {any_big} = or i1 {a8}, {b8}");
    let big_err = f.l("biger");
    let plain_err = f.l("plain");
    f.line(&format!(
        "br i1 {any_big}, label %{big_err}, label %{plain_err}"
    ));
    f.label(&big_err);
    emit_fail_static(f, KIND_TYPE, "@.any.msg.bigbitwise", "%ArchxAny", "zeroinitializer");
    f.label(&plain_err);
    emit_fail_binop(f, op_code);
}

fn emit_op_shift(f: &mut FnBuilder, compat: bool, op_code: i64, instr: &str, is_shl: bool) {
    let ai = {
        let b = emit_tag_eq(f, "%ta", 1);
        let i = emit_tag_eq(f, "%ta", 2);
        let g = emit_tag_eq(f, "%ta", 8);
        let o1 = f.t();
        let _ = writeln!(f.body, "  {o1} = or i1 {b}, {i}");
        let o2 = f.t();
        let _ = writeln!(f.body, "  {o2} = or i1 {o1}, {g}");
        o2
    };
    let bi = {
        let b = emit_tag_eq(f, "%tb", 1);
        let i = emit_tag_eq(f, "%tb", 2);
        let g = emit_tag_eq(f, "%tb", 8);
        let o1 = f.t();
        let _ = writeln!(f.body, "  {o1} = or i1 {b}, {i}");
        let o2 = f.t();
        let _ = writeln!(f.body, "  {o2} = or i1 {o1}, {g}");
        o2
    };
    let both = f.t();
    let _ = writeln!(f.body, "  {both} = and i1 {ai}, {bi}");
    let int_l = f.l("int");
    let err_l = f.l("err");
    f.line(&format!("br i1 {both}, label %{int_l}, label %{err_l}"));
    f.label(&int_l);
    let count_slot = f.alloca("i64", 8);
    let b8 = emit_tag_eq(f, "%tb", 8);
    let b_big = f.l("b_big");
    let b_small = f.l("b_small");
    let ok_l = f.l("ok");
    let neg_l = f.l("neg");
    f.line(&format!("br i1 {b8}, label %{b_big}, label %{b_small}"));
    f.label(&b_big);
    if compat {
        let bb = f.t();
        let _ = writeln!(f.body, "  {bb} = call fastcc %ArchxBig @archx_any_to_big(%ArchxAny %b)");
        let bz = f.t();
        let _ = writeln!(f.body, "  {bz} = insertvalue %ArchxBig {{ i64 0, ptr null }}, i64 0, 0");
        let cz = f.t();
        let _ = writeln!(f.body, "  {cz} = call fastcc i64 @archx_bigint_cmp(%ArchxBig {bb}, %ArchxBig {bz})");
        let neg = f.t();
        let _ = writeln!(f.body, "  {neg} = icmp slt i64 {cz}, 0");
        let nonneg_l = f.l("nonneg");
        f.line(&format!("br i1 {neg}, label %{neg_l}, label %{nonneg_l}"));
        f.label(&nonneg_l);
        let cnt = f.t();
        let _ = writeln!(f.body, "  {cnt} = call fastcc i64 @archx_bigint_narrow(%ArchxBig {bb})");
        f.line(&format!("store i64 {cnt}, ptr {count_slot}, align 8"));
        f.line(&format!("br label %{ok_l}"));
    } else {
        f.line(&format!("br label %{neg_l}"));
    }
    f.label(&b_small);
    let neg2 = f.t();
    let _ = writeln!(f.body, "  {neg2} = icmp slt i64 %wb1, 0");
    let st_l = f.l("store");
    f.line(&format!("br i1 {neg2}, label %{neg_l}, label %{st_l}"));
    f.label(&st_l);
    f.line(&format!("store i64 %wb1, ptr {count_slot}, align 8"));
    f.line(&format!("br label %{ok_l}"));
    f.label(&neg_l);
    emit_fail_static(f, KIND_VALUE, "@.any.msg.negshift", "%ArchxAny", "zeroinitializer");
    f.label(&ok_l);
    let cnt = f.t();
    let _ = writeln!(f.body, "  {cnt} = load i64, ptr {count_slot}, align 8");
    if !compat {
        let m = f.t();
        let _ = writeln!(f.body, "  {m} = and i64 {cnt}, 63");
        let r = f.t();
        let _ = writeln!(f.body, "  {r} = {instr} i64 %wa1, {m}");
        let boxed = emit_box_i64(f, &r);
        f.line(&format!("ret %ArchxAny {boxed}"));
    } else {
        let a8 = emit_tag_eq(f, "%ta", 8);
        let big_l = f.l("big");
        let small_l = f.l("small");
        f.line(&format!("br i1 {a8}, label %{big_l}, label %{small_l}"));
        f.label(&small_l);
        if is_shl {
            let toomuch = f.t();
            let _ = writeln!(f.body, "  {toomuch} = icmp sgt i64 {cnt}, 62");
            let shl_try = f.l("shl_try");
            f.line(&format!("br i1 {toomuch}, label %{big_l}, label %{shl_try}"));
            f.label(&shl_try);
            let v = f.t();
            let _ = writeln!(f.body, "  {v} = shl i64 %wa1, {cnt}");
            let back = f.t();
            let _ = writeln!(f.body, "  {back} = ashr i64 {v}, {cnt}");
            let ok = f.t();
            let _ = writeln!(f.body, "  {ok} = icmp eq i64 {back}, %wa1");
            let ret_l = f.l("ret");
            let big2 = f.l("big2");
            f.line(&format!("br i1 {ok}, label %{ret_l}, label %{big2}"));
            f.label(&ret_l);
            let boxed = emit_box_i64(f, &v);
            f.line(&format!("ret %ArchxAny {boxed}"));
            f.label(&big2);
            f.line(&format!("br label %{big_l}"));
        } else {
            let toomuch = f.t();
            let _ = writeln!(f.body, "  {toomuch} = icmp sgt i64 {cnt}, 63");
            let clamped = f.t();
            let _ = writeln!(f.body, "  {clamped} = select i1 {toomuch}, i64 63, i64 {cnt}");
            let v = f.t();
            let _ = writeln!(f.body, "  {v} = ashr i64 %wa1, {clamped}");
            let boxed = emit_box_i64(f, &v);
            f.line(&format!("ret %ArchxAny {boxed}"));
        }
        f.label(&big_l);
        let ba = f.t();
        let _ = writeln!(f.body, "  {ba} = call fastcc %ArchxBig @archx_any_to_big(%ArchxAny %a)");
        let r = f.t();
        let _ = writeln!(
            f.body,
            "  {r} = call fastcc %ArchxBig @archx_any_big_shift(%ArchxBig {ba}, i64 {cnt}, i64 {op_code})"
        );
        let out = f.t();
        let _ = writeln!(f.body, "  {out} = call fastcc %ArchxAny @archx_any_from_big(%ArchxBig {r})");
        f.line(&format!("ret %ArchxAny {out}"));
    }
    f.label(&err_l);
    emit_fail_binop(f, op_code);
}

fn gen_any_binop(compat: bool) -> String {
    let mut f = FnBuilder::new(
        "archx_any_binop",
        "%ArchxAny %a, %ArchxAny %b, i64 %op, ptr %reg",
        "%ArchxAny",
        "abp",
    );
    f.line("%ta = extractvalue %ArchxAny %a, 0");
    f.line("%tb = extractvalue %ArchxAny %b, 0");
    f.line("%wa1 = extractvalue %ArchxAny %a, 1");
    f.line("%wb1 = extractvalue %ArchxAny %b, 1");
    f.line("%wa2 = extractvalue %ArchxAny %a, 2");
    f.line("%wb2 = extractvalue %ArchxAny %b, 2");
    let mut sw = String::from("  switch i64 %op, label %op_bad [\n");
    for i in 0..12 {
        let _ = writeln!(sw, "    i64 {i}, label %op{i}");
    }
    sw.push_str("  ]\n");
    f.body.push_str(&sw);
    for i in 0..12 {
        f.label(&format!("op{i}"));
        match i {
            0 => emit_op_add(&mut f, compat),
            1 => emit_op_sub(&mut f, compat),
            2 => emit_op_mul(&mut f, compat),
            3 => emit_op_div(&mut f, compat),
            4 => emit_op_floordiv(&mut f, compat),
            5 => emit_op_mod(&mut f, compat),
            6 => emit_op_pow(&mut f, compat),
            7 => emit_op_bitwise(&mut f, 7, "and", 1),
            8 => emit_op_bitwise(&mut f, 8, "or", 2),
            9 => emit_op_bitwise(&mut f, 9, "xor", 3),
            10 => emit_op_shift(&mut f, compat, 10, "shl", true),
            11 => emit_op_shift(&mut f, compat, 11, "ashr", false),
            _ => unreachable!(),
        }
    }
    f.label("op_bad");
    emit_fail_binop(&mut f, 0);
    f.finish()
}

/// Emits every new `any` operation helper that is referenced by the current fixpoint set.
pub(super) fn emit_any_ops_runtime(cg: &Codegen, out: &mut String) {
    let refs = &cg.referenced_helpers;
    let compat = cg.dialect.bigint_growth();
    let has = |name: &str| refs.contains(name);
    if has("archx_any_from_big") {
        out.push_str(&gen_any_from_big());
    }
    if has("archx_any_to_big") {
        out.push_str(&gen_any_to_big());
    }
    if has("archx_any_to_f64") {
        out.push_str(&gen_any_to_f64(compat));
    }
    if has("archx_any_ipow_checked") && !compat {
        out.push_str(&gen_any_ipow_checked());
    }
    if has("archx_any_big_shift") && compat {
        out.push_str(&gen_any_big_shift());
    }
    if has("archx_any_wrap_list") {
        out.push_str(&gen_any_wrap_list());
    }
    if has("archx_any_list_concat") {
        out.push_str(&gen_any_list_concat());
    }
    if has("archx_any_list_repeat") {
        out.push_str(&gen_any_list_repeat());
    }
    if has("archx_any_set_op") {
        out.push_str(&gen_any_set_op());
    }
    if has("archx_any_eq") {
        out.push_str(&gen_any_eq());
    }
    if has("archx_any_num_cmp") {
        out.push_str(&gen_any_num_cmp());
    }
    if has("archx_any_set_subset") {
        out.push_str(&gen_any_set_subset());
    }
    if has("archx_any_list_cmp") {
        out.push_str(&gen_any_list_cmp());
    }
    if has("archx_any_cmp") {
        out.push_str(&gen_any_cmp());
    }
    if has("archx_any_in") {
        out.push_str(&gen_any_in());
    }
    if has("archx_any_neg") {
        out.push_str(&gen_any_neg(compat));
    }
    if has("archx_any_bitnot") {
        out.push_str(&gen_any_bitnot(compat));
    }
    if has("archx_any_binop") {
        out.push_str(&gen_any_binop(compat));
    }
    if has("archx_any_get_idx") {
        out.push_str(&gen_any_get_idx(compat, cg.dialect.str_code_points()));
    }
    if has("archx_any_set_idx") {
        out.push_str(&gen_any_set_idx(compat));
    }
    if has("archx_any_user_drop") {
        out.push_str(&gen_any_user_drop(cg));
    }
    if has("archx_any_user_clone") {
        out.push_str(&gen_any_user_clone(cg));
    }
    if has("archx_any_type_name") {
        out.push_str(&gen_any_type_name(cg));
    }
    if has("archx_any_user_type_name") {
        let mut globals = String::new();
        let body = gen_any_user_type_name(cg, &mut globals);
        out.push_str(&globals);
        out.push_str(&body);
    }
}

fn gen_any_get_idx(compat: bool, str_cp: bool) -> String {
    let mut f = FnBuilder::new(
        "archx_any_get_idx",
        "%ArchxAny %target, %ArchxAny %idx",
        "%ArchxAny",
        "agi",
    );
    f.line("%ttag = extractvalue %ArchxAny %target, 0");
    f.line("%tw1 = extractvalue %ArchxAny %target, 1");
    f.line("%tw2 = extractvalue %ArchxAny %target, 2");
    f.line("%itag = extractvalue %ArchxAny %idx, 0");
    f.line("%iw1 = extractvalue %ArchxAny %idx, 1");
    let is_list5 = emit_tag_eq(&mut f, "%ttag", 5);
    let is_tuple10 = emit_tag_eq(&mut f, "%ttag", 10);
    let is_list = f.t();
    let _ = writeln!(f.body, "  {is_list} = or i1 {is_list5}, {is_tuple10}");
    let list_l = f.l("list");
    let chk_dict = f.l("chk_dict");
    f.line(&format!(
        "br i1 {is_list}, label %{list_l}, label %{chk_dict}"
    ));
    f.label(&list_l);
    let ige1 = f.t();
    let _ = writeln!(f.body, "  {ige1} = icmp uge i64 %itag, 1");
    let ile2 = f.t();
    let _ = writeln!(f.body, "  {ile2} = icmp ule i64 %itag, 2");
    let iok = f.t();
    let _ = writeln!(f.body, "  {iok} = and i1 {ige1}, {ile2}");
    let gl_idx = f.l("gl_idx");
    let gl_badty = f.l("gl_badty");
    f.line(&format!("br i1 {iok}, label %{gl_idx}, label %{gl_badty}"));
    f.label(&gl_badty);
    emit_fail_msg(
        &mut f,
        KIND_TYPE,
        P_LIST_INDEX_TYPE,
        "%target",
        "%idx",
        "%ArchxAny",
        "zeroinitializer",
    );
    f.label(&gl_idx);
    f.line("%lraw = and i64 %tw1, -4");
    f.line("%lp = inttoptr i64 %lraw to ptr");
    f.line("%lvec = load %ArchxVec, ptr %lp, align 8");
    f.line("%llen = extractvalue %ArchxVec %lvec, 0");
    let neg = f.t();
    let _ = writeln!(f.body, "  {neg} = icmp slt i64 %iw1, 0");
    let adj = f.t();
    let _ = writeln!(f.body, "  {adj} = add i64 %iw1, %llen");
    let eff = f.t();
    let _ = writeln!(f.body, "  {eff} = select i1 {neg}, i64 {adj}, i64 %iw1");
    let oob = f.t();
    let _ = writeln!(f.body, "  {oob} = icmp uge i64 {eff}, %llen");
    let gl_oob = f.l("gl_oob");
    let gl_ok = f.l("gl_ok");
    f.line(&format!("br i1 {oob}, label %{gl_oob}, label %{gl_ok}"));
    f.label(&gl_oob);
    emit_fail_static(
        &mut f,
        KIND_INDEX,
        "@.any.msg.listindex",
        "%ArchxAny",
        "zeroinitializer",
    );
    f.label(&gl_ok);
    f.line("%ldat = extractvalue %ArchxVec %lvec, 2");
    let ep = f.t();
    let _ = writeln!(
        f.body,
        "  {ep} = getelementptr inbounds %ArchxAny, ptr %ldat, i64 {eff}"
    );
    let ev = f.t();
    let _ = writeln!(f.body, "  {ev} = load %ArchxAny, ptr {ep}, align 8");
    let ec = f.t();
    let _ = writeln!(
        f.body,
        "  {ec} = call fastcc %ArchxAny @archx_any_clone(%ArchxAny {ev})"
    );
    f.line(&format!("ret %ArchxAny {ec}"));

    f.label(&chk_dict);
    let is_dict = emit_tag_eq(&mut f, "%ttag", 6);
    let g_dict = f.l("g_dict");
    let chk_str = f.l("chk_str");
    f.line(&format!(
        "br i1 {is_dict}, label %{g_dict}, label %{chk_str}"
    ));
    f.label(&g_dict);
    let didx = f.t();
    let _ = writeln!(
        f.body,
        "  {didx} = call fastcc i64 @archx_dict_lookup_any(i64 %tw1, %ArchxAny %idx)"
    );
    let dfound = f.t();
    let _ = writeln!(f.body, "  {dfound} = icmp sge i64 {didx}, 0");
    let gd_ok = f.l("gd_ok");
    let gd_miss = f.l("gd_miss");
    f.line(&format!(
        "br i1 {dfound}, label %{gd_ok}, label %{gd_miss}"
    ));
    f.label(&gd_miss);
    if compat {
        let pp = f.t();
        let _ = writeln!(
            f.body,
            "  {pp} = load ptr, ptr @__archx_exc_pending, align 8"
        );
        let has = f.t();
        let _ = writeln!(f.body, "  {has} = icmp ne ptr {pp}, null");
        let err_ret = f.l("pend_ret");
        let key_fail = f.l("key_fail");
        f.line(&format!(
            "br i1 {has}, label %{err_ret}, label %{key_fail}"
        ));
        f.label(&err_ret);
        f.line("ret %ArchxAny zeroinitializer");
        f.label(&key_fail);
    }
    emit_fail_static(
        &mut f,
        KIND_KEY,
        "@.any.msg.missingkey",
        "%ArchxAny",
        "zeroinitializer",
    );
    f.label(&gd_ok);
    f.line("%draw = and i64 %tw1, -4");
    f.line("%dh = inttoptr i64 %draw to ptr");
    f.line("%dvp = getelementptr inbounds %ArchxDictHdr, ptr %dh, i32 0, i32 6");
    f.line("%dvals = load ptr, ptr %dvp, align 8");
    let vp = f.t();
    let _ = writeln!(
        f.body,
        "  {vp} = getelementptr inbounds %ArchxAny, ptr %dvals, i64 {didx}"
    );
    let vv = f.t();
    let _ = writeln!(f.body, "  {vv} = load %ArchxAny, ptr {vp}, align 8");
    let vc = f.t();
    let _ = writeln!(
        f.body,
        "  {vc} = call fastcc %ArchxAny @archx_any_clone(%ArchxAny {vv})"
    );
    f.line(&format!("ret %ArchxAny {vc}"));

    f.label(&chk_str);
    let is_str = emit_tag_eq(&mut f, "%ttag", 4);
    let str_chk = f.l("str_chk");
    let bad_target = f.l("bad_target");
    f.line(&format!(
        "br i1 {is_str}, label %{str_chk}, label %{bad_target}"
    ));
    f.label(&str_chk);
    let sge1 = f.t();
    let _ = writeln!(f.body, "  {sge1} = icmp uge i64 %itag, 1");
    let sle2 = f.t();
    let _ = writeln!(f.body, "  {sle2} = icmp ule i64 %itag, 2");
    let si_ok = f.t();
    let _ = writeln!(f.body, "  {si_ok} = and i1 {sge1}, {sle2}");
    let g_str = f.l("g_str");
    let str_badty = f.l("str_badty");
    f.line(&format!(
        "br i1 {si_ok}, label %{g_str}, label %{str_badty}"
    ));
    f.label(&str_badty);
    emit_fail_msg(
        &mut f,
        KIND_TYPE,
        P_STR_INDEX_TYPE,
        "%target",
        "%idx",
        "%ArchxAny",
        "zeroinitializer",
    );
    f.label(&g_str);
    if str_cp {
        f.line("%ss0 = insertvalue %ArchxStr poison, i64 %tw1, 0");
        f.line("%ss1 = insertvalue %ArchxStr %ss0, i64 %tw2, 1");
        let ch = f.t();
        let _ = writeln!(
            f.body,
            "  {ch} = call fastcc %ArchxStr @archx_str_cp_at(%ArchxStr %ss1, i64 %iw1)"
        );
        let cw0 = f.t();
        let _ = writeln!(f.body, "  {cw0} = extractvalue %ArchxStr {ch}, 0");
        let cw1 = f.t();
        let _ = writeln!(f.body, "  {cw1} = extractvalue %ArchxStr {ch}, 1");
        let ar0 = f.t();
        let _ = writeln!(f.body, "  {ar0} = insertvalue %ArchxAny {{ i64 4, i64 0, i64 0 }}, i64 {cw0}, 1");
        let ar1 = f.t();
        let _ = writeln!(f.body, "  {ar1} = insertvalue %ArchxAny {ar0}, i64 {cw1}, 2");
        f.line(&format!("ret %ArchxAny {ar1}"));
    } else {
        f.line("%slen = and i64 %tw1, 4294967295");
        let sneg = f.t();
        let _ = writeln!(f.body, "  {sneg} = icmp slt i64 %iw1, 0");
        let sadj = f.t();
        let _ = writeln!(f.body, "  {sadj} = add i64 %iw1, %slen");
        let seff = f.t();
        let _ = writeln!(f.body, "  {seff} = select i1 {sneg}, i64 {sadj}, i64 %iw1");
        let soob = f.t();
        let _ = writeln!(f.body, "  {soob} = icmp uge i64 {seff}, %slen");
        let gs_oob = f.l("gs_oob");
        let gs_ok = f.l("gs_ok");
        f.line(&format!("br i1 {soob}, label %{gs_oob}, label %{gs_ok}"));
        f.label(&gs_oob);
        emit_fail_static(
            &mut f,
            KIND_INDEX,
            "@.any.msg.strindex",
            "%ArchxAny",
            "zeroinitializer",
        );
        f.label(&gs_ok);
        f.line("%ss0 = insertvalue %ArchxStr poison, i64 %tw1, 0");
        f.line("%ss1 = insertvalue %ArchxStr %ss0, i64 %tw2, 1");
        let ch = f.t();
        let _ = writeln!(
            f.body,
            "  {ch} = call fastcc %ArchxStr @archx_str_byte_at(%ArchxStr %ss1, i64 {seff})"
        );
        let cw0 = f.t();
        let _ = writeln!(f.body, "  {cw0} = extractvalue %ArchxStr {ch}, 0");
        let cw1 = f.t();
        let _ = writeln!(f.body, "  {cw1} = extractvalue %ArchxStr {ch}, 1");
        let ar0 = f.t();
        let _ = writeln!(f.body, "  {ar0} = insertvalue %ArchxAny {{ i64 4, i64 0, i64 0 }}, i64 {cw0}, 1");
        let ar1 = f.t();
        let _ = writeln!(f.body, "  {ar1} = insertvalue %ArchxAny {ar0}, i64 {cw1}, 2");
        f.line(&format!("ret %ArchxAny {ar1}"));
    }
    f.label(&bad_target);
    emit_fail_msg(
        &mut f,
        KIND_TYPE,
        P_NOT_SUBSCRIPTABLE,
        "%target",
        "%idx",
        "%ArchxAny",
        "zeroinitializer",
    );
    f.finish()
}

fn gen_any_set_idx(compat: bool) -> String {
    let mut f = FnBuilder::new(
        "archx_any_set_idx",
        "%ArchxAny %target, %ArchxAny %idx, %ArchxAny %val",
        "void",
        "asi",
    );
    f.line("%ttag = extractvalue %ArchxAny %target, 0");
    f.line("%tw1 = extractvalue %ArchxAny %target, 1");
    f.line("%itag = extractvalue %ArchxAny %idx, 0");
    f.line("%iw1 = extractvalue %ArchxAny %idx, 1");
    let is_list = emit_tag_eq(&mut f, "%ttag", 5);
    let s_list = f.l("list");
    let chk_dict = f.l("chk_dict");
    f.line(&format!(
        "br i1 {is_list}, label %{s_list}, label %{chk_dict}"
    ));
    f.label(&s_list);
    let ige1 = f.t();
    let _ = writeln!(f.body, "  {ige1} = icmp uge i64 %itag, 1");
    let ile2 = f.t();
    let _ = writeln!(f.body, "  {ile2} = icmp ule i64 %itag, 2");
    let iok = f.t();
    let _ = writeln!(f.body, "  {iok} = and i1 {ige1}, {ile2}");
    let sl_do = f.l("sl_do");
    let sl_badty = f.l("sl_badty");
    f.line(&format!("br i1 {iok}, label %{sl_do}, label %{sl_badty}"));
    f.label(&sl_badty);
    emit_fail_msg(
        &mut f,
        KIND_TYPE,
        P_LIST_INDEX_TYPE,
        "%target",
        "%idx",
        "void",
        "",
    );
    f.label(&sl_do);
    f.line("%lraw = and i64 %tw1, -4");
    f.line("%lp = inttoptr i64 %lraw to ptr");
    f.line("%lvec = load %ArchxVec, ptr %lp, align 8");
    f.line("%llen = extractvalue %ArchxVec %lvec, 0");
    let neg = f.t();
    let _ = writeln!(f.body, "  {neg} = icmp slt i64 %iw1, 0");
    let adj = f.t();
    let _ = writeln!(f.body, "  {adj} = add i64 %iw1, %llen");
    let eff = f.t();
    let _ = writeln!(f.body, "  {eff} = select i1 {neg}, i64 {adj}, i64 %iw1");
    let oob = f.t();
    let _ = writeln!(f.body, "  {oob} = icmp uge i64 {eff}, %llen");
    let sl_oob = f.l("sl_oob");
    let sl_ok = f.l("sl_ok");
    f.line(&format!("br i1 {oob}, label %{sl_oob}, label %{sl_ok}"));
    f.label(&sl_oob);
    emit_fail_static(&mut f, KIND_INDEX, "@.any.msg.listindex", "void", "");
    f.label(&sl_ok);
    f.line("%ldat = extractvalue %ArchxVec %lvec, 2");
    let ep = f.t();
    let _ = writeln!(
        f.body,
        "  {ep} = getelementptr inbounds %ArchxAny, ptr %ldat, i64 {eff}"
    );
    let old = f.t();
    let _ = writeln!(f.body, "  {old} = load %ArchxAny, ptr {ep}, align 8");
    let vc = f.t();
    let _ = writeln!(
        f.body,
        "  {vc} = call fastcc %ArchxAny @archx_any_clone(%ArchxAny %val)"
    );
    let _ = writeln!(
        f.body,
        "  call fastcc void @archx_any_drop(%ArchxAny {old})"
    );
    f.line(&format!("store %ArchxAny {vc}, ptr {ep}, align 8"));
    f.line("ret void");

    f.label(&chk_dict);
    let is_dict = emit_tag_eq(&mut f, "%ttag", 6);
    let s_dict = f.l("s_dict");
    let bad_target = f.l("bad_target");
    f.line(&format!(
        "br i1 {is_dict}, label %{s_dict}, label %{bad_target}"
    ));
    f.label(&s_dict);
    let up = f.t();
    let _ = writeln!(
        f.body,
        "  {up} = call fastcc {{ i64, i1 }} @archx_dict_upsert_any(i64 %tw1, %ArchxAny %idx)"
    );
    let didx = f.t();
    let _ = writeln!(f.body, "  {didx} = extractvalue {{ i64, i1 }} {up}, 0");
    let existed = f.t();
    let _ = writeln!(f.body, "  {existed} = extractvalue {{ i64, i1 }} {up}, 1");
    if compat {
        let pp = f.t();
        let _ = writeln!(
            f.body,
            "  {pp} = load ptr, ptr @__archx_exc_pending, align 8"
        );
        let has = f.t();
        let _ = writeln!(f.body, "  {has} = icmp ne ptr {pp}, null");
        let err_ret = f.l("pend_ret");
        let go = f.l("no_pend");
        f.line(&format!(
            "br i1 {has}, label %{err_ret}, label %{go}"
        ));
        f.label(&err_ret);
        f.line("ret void");
        f.label(&go);
    }
    f.line("%draw = and i64 %tw1, -4");
    f.line("%dh = inttoptr i64 %draw to ptr");
    f.line("%dvp = getelementptr inbounds %ArchxDictHdr, ptr %dh, i32 0, i32 6");
    f.line("%dvals = load ptr, ptr %dvp, align 8");
    let vp = f.t();
    let _ = writeln!(
        f.body,
        "  {vp} = getelementptr inbounds %ArchxAny, ptr %dvals, i64 {didx}"
    );
    let vc2 = f.t();
    let _ = writeln!(
        f.body,
        "  {vc2} = call fastcc %ArchxAny @archx_any_clone(%ArchxAny %val)"
    );
    let drop_old = f.l("drop_old");
    let store_l = f.l("store");
    f.line(&format!(
        "br i1 {existed}, label %{drop_old}, label %{store_l}"
    ));
    f.label(&drop_old);
    let oldv = f.t();
    let _ = writeln!(f.body, "  {oldv} = load %ArchxAny, ptr {vp}, align 8");
    let _ = writeln!(
        f.body,
        "  call fastcc void @archx_any_drop(%ArchxAny {oldv})"
    );
    f.line(&format!("br label %{store_l}"));
    f.label(&store_l);
    f.line(&format!("store %ArchxAny {vc2}, ptr {vp}, align 8"));
    f.line("ret void");

    f.label(&bad_target);
    emit_fail_msg(
        &mut f,
        KIND_TYPE,
        P_NO_ITEM_ASSIGN,
        "%target",
        "%idx",
        "void",
        "",
    );
    f.finish()
}

fn user_type_entries(cg: &Codegen) -> Vec<(String, i64, bool)> {
    let mut out = Vec::new();
    let mut structs: Vec<String> = cg.structs.keys().cloned().collect();
    structs.sort();
    for s in structs {
        out.push((s.clone(), any_user_type_id(false, &s), false));
    }
    let mut enums: Vec<String> = cg.enums.keys().cloned().collect();
    enums.sort();
    for e in enums {
        out.push((e.clone(), any_user_type_id(true, &e), true));
    }
    out
}

fn gen_any_user_drop(cg: &Codegen) -> String {
    let entries = user_type_entries(cg);
    let mut s = String::new();
    s.push_str("define private fastcc void @archx_any_user_drop(ptr %p, i64 %tid) {\nentry:\n");
    if entries.is_empty() {
        s.push_str("  ret void\n}\n\n");
        return s;
    }
    s.push_str("  switch i64 %tid, label %done [\n");
    for (i, (_, id, _)) in entries.iter().enumerate() {
        let _ = writeln!(s, "    i64 {id}, label %t{i}");
    }
    s.push_str("  ]\n");
    for (i, (name, _, is_enum)) in entries.iter().enumerate() {
        let ty_ir = if *is_enum {
            format!("%ArchxEnum_{name}")
        } else {
            format!("%ArchxStruct_{name}")
        };
        let align = if *is_enum {
            8
        } else {
            let fields = &cg.structs[name];
            let mut a = 1u32;
            for f in fields {
                a = a.max(cg_align_for_type(&f.ty));
            }
            a
        };
        let helper = if *is_enum {
            format!("@archx_enum_drop_{name}")
        } else {
            format!("@archx_struct_drop_{name}")
        };
        let _ = writeln!(s, "t{i}:");
        let _ = writeln!(s, "  %v{i} = load {ty_ir}, ptr %p, align {align}");
        let _ = writeln!(
            s,
            "  call fastcc void {helper}({ty_ir} %v{i})"
        );
        s.push_str("  ret void\n");
    }
    s.push_str("done:\n  ret void\n}\n\n");
    s
}

fn cg_align_for_type(ty: &Type) -> u32 {
    // Conservative alignment for pre-emitting user-type loads/stores; nested aggregates are
    // aligned to their largest scalar field or 8 bytes for pointers/heap handles.
    match ty {
        Type::Bool => 1,
        Type::Int | Type::Float | Type::BigInt | Type::Any | Type::Str | Type::Dict(_, _)
        | Type::Set(_) | Type::Array(_) | Type::Tuple(_) | Type::Optional(_)
        | Type::Result { .. } | Type::Fn { .. } | Type::Exception | Type::Ptr | Type::CStr => 8,
        Type::Void => 1,
        Type::Struct(_) | Type::Enum(_) | Type::GenericInst { .. } => 8,
    }
}

fn gen_any_user_clone(cg: &Codegen) -> String {
    let entries = user_type_entries(cg);
    let mut s = String::new();
    s.push_str("define private fastcc ptr @archx_any_user_clone(ptr %p, i64 %tid) {\nentry:\n");
    if entries.is_empty() {
        s.push_str("  ret ptr null\n}\n\n");
        return s;
    }
    s.push_str("  switch i64 %tid, label %done [\n");
    for (i, (_, id, _)) in entries.iter().enumerate() {
        let _ = writeln!(s, "    i64 {id}, label %t{i}");
    }
    s.push_str("  ]\n");
    for (i, (name, _, is_enum)) in entries.iter().enumerate() {
        let ty_ir = if *is_enum {
            format!("%ArchxEnum_{name}")
        } else {
            format!("%ArchxStruct_{name}")
        };
        let align = if *is_enum {
            8
        } else {
            let fields = &cg.structs[name];
            let mut a = 1u32;
            for f in fields {
                a = a.max(cg_align_for_type(&f.ty));
            }
            a
        };
        let helper = if *is_enum {
            format!("@archx_enum_clone_{name}")
        } else {
            format!("@archx_struct_clone_{name}")
        };
        let _ = writeln!(s, "t{i}:");
        let _ = writeln!(s, "  %v{i} = load {ty_ir}, ptr %p, align {align}");
        let _ = writeln!(
            s,
            "  %c{i} = call fastcc {ty_ir} {helper}({ty_ir} %v{i})"
        );
        let _ = writeln!(s, "  %szp{i} = getelementptr inbounds {ty_ir}, ptr null, i32 1");
        let _ = writeln!(s, "  %sz{i} = ptrtoint ptr %szp{i} to i64");
        let _ = writeln!(s, "  %d{i} = call noalias align 16 ptr @malloc(i64 %sz{i})");
        let _ = writeln!(s, "  %dn{i} = icmp eq ptr %d{i}, null");
        let _ = writeln!(s, "  br i1 %dn{i}, label %oom, label %ok{i}");
        let _ = writeln!(s, "ok{i}:");
        let _ = writeln!(s, "  store {ty_ir} %c{i}, ptr %d{i}, align {align}");
        let _ = writeln!(s, "  ret ptr %d{i}");
    }
    s.push_str("oom:\n  call void @archx_oom_fail()\n  unreachable\n");
    s.push_str("done:\n  ret ptr null\n}\n\n");
    s
}

fn gen_any_type_name(cg: &Codegen) -> String {
    let _ = cg;
    let mut f = FnBuilder::new("archx_any_type_name", "%ArchxAny %v", "%ArchxStr", "atn");
    f.line("%tag = extractvalue %ArchxAny %v, 0");
    let chain: Vec<(&str, i64, &str, i64)> = vec![
        ("none", 0, "@.tn.none", 8),
        ("bool", 1, "@.tn.bool", 4),
        ("int", 2, "@.tn.int", 3),
        ("float", 3, "@.tn.float", 5),
        ("str", 4, "@.tn.str", 3),
        ("list", 5, "@.tn.list", 4),
        ("dict", 6, "@.tn.dict", 4),
        ("set", 7, "@.tn.set", 3),
    ];
    // tag 8 is int; tag 9 function; tag 11 user type (tag 10 is compat tuple).
    let mut next_labels: Vec<String> = Vec::new();
    for (i, _) in chain.iter().enumerate() {
        if i + 1 < chain.len() {
            next_labels.push(f.l("chk"));
        } else {
            next_labels.push(f.l("chk_hi"));
        }
    }
    for (i, (name, tagv, glob, len)) in chain.iter().enumerate() {
        let hit = f.l(name);
        let cond = f.t();
        let _ = writeln!(f.body, "  {cond} = icmp eq i64 %tag, {tagv}");
        let _ = i; // the last set chain uses chk_hi via next_labels
        let miss = &next_labels[i];
        f.line(&format!("  br i1 {cond}, label %{hit}, label %{miss}"));
        f.label(&hit);
        let r = f.t();
        let _ = writeln!(
            f.body,
            "  {r} = call fastcc %ArchxStr @archx_str_from_slice(ptr {glob}, i64 {len}, ptr null)"
        );
        f.line(&format!("  ret %ArchxStr {r}"));
        if i + 1 < chain.len() {
            f.label(&next_labels[i]);
        }
    }
    f.label(&next_labels[chain.len() - 1]);
    let c8 = f.t();
    let _ = writeln!(f.body, "  {c8} = icmp eq i64 %tag, 8");
    let l_int8 = f.l("int8");
    let c9l = f.l("c9");
    f.line(&format!("  br i1 {c8}, label %{l_int8}, label %{c9l}"));
    f.label(&l_int8);
    let r8 = f.t();
    let _ = writeln!(
        f.body,
        "  {r8} = call fastcc %ArchxStr @archx_str_from_slice(ptr @.tn.int, i64 3, ptr null)"
    );
    f.line(&format!("  ret %ArchxStr {r8}"));
    f.label(&c9l);
    let c9 = f.t();
    let _ = writeln!(f.body, "  {c9} = icmp eq i64 %tag, 9");
    let l_fn = f.l("function");
    let c10l = f.l("c10");
    f.line(&format!("  br i1 {c9}, label %{l_fn}, label %{c10l}"));
    f.label(&l_fn);
    let r9 = f.t();
    let _ = writeln!(
        f.body,
        "  {r9} = call fastcc %ArchxStr @archx_str_from_slice(ptr @.tn.function, i64 8, ptr null)"
    );
    f.line(&format!("  ret %ArchxStr {r9}"));
    f.label(&c10l);
    let c10 = f.t();
    let _ = writeln!(f.body, "  {c10} = icmp eq i64 %tag, 10");
    let l_tuple = f.l("tuple");
    let c11l = f.l("c11");
    f.line(&format!("  br i1 {c10}, label %{l_tuple}, label %{c11l}"));
    f.label(&l_tuple);
    let r10 = f.t();
    let _ = writeln!(
        f.body,
        "  {r10} = call fastcc %ArchxStr @archx_str_from_slice(ptr @.tn.tuple, i64 5, ptr null)"
    );
    f.line(&format!("  ret %ArchxStr {r10}"));
    f.label(&c11l);
    let c11 = f.t();
    let _ = writeln!(f.body, "  {c11} = icmp eq i64 %tag, 11");
    let l_user = f.l("user");
    let l_boxed = f.l("boxed");
    let l_final = f.l("final");
    let l_after11 = if cg.used_generator {
        f.l("c12")
    } else {
        f.l("other")
    };
    let l_gen = if cg.used_generator {
        Some(f.l("generator"))
    } else {
        None
    };
    f.line(&format!(
        "  br i1 {c11}, label %{l_user}, label %{l_after11}"
    ));
    f.label(&l_user);
    let w2 = f.t();
    let _ = writeln!(f.body, "  {w2} = extractvalue %ArchxAny %v, 2");
    let un = f.t();
    let _ = writeln!(
        f.body,
        "  {un} = call fastcc %ArchxStr @archx_any_user_type_name(i64 {w2})"
    );
    f.line(&format!("  ret %ArchxStr {un}"));
    f.label(&l_after11);
    // AX-052: tag 12 is a boxed class/trait descriptor handle.
    let c12 = f.t();
    let _ = writeln!(f.body, "  {c12} = icmp eq i64 %tag, 12");
    if let Some(l_gen) = &l_gen {
        // AX-051: tag 13 is a coroutine-backed generator value.
        let l_genchk = f.l("genchk");
        f.line(&format!(
            "  br i1 {c12}, label %{l_boxed}, label %{l_genchk}"
        ));
        f.label(&l_genchk);
        let c13 = f.t();
        let _ = writeln!(f.body, "  {c13} = icmp eq i64 %tag, 13");
        f.line(&format!(
            "  br i1 {c13}, label %{l_gen}, label %{l_final}"
        ));
    } else {
        f.line(&format!(
            "  br i1 {c12}, label %{l_boxed}, label %{l_final}"
        ));
    }
    f.label(&l_boxed);
    let bw2 = f.t();
    let _ = writeln!(f.body, "  {bw2} = extractvalue %ArchxAny %v, 2");
    let bdesc = f.t();
    let _ = writeln!(f.body, "  {bdesc} = inttoptr i64 {bw2} to ptr");
    let bnp_slot = f.t();
    let _ = writeln!(
        f.body,
        "  {bnp_slot} = getelementptr inbounds {{ ptr, ptr, i64, i64, i64 }}, ptr {bdesc}, i32 0, i32 1"
    );
    let bnp = f.t();
    let _ = writeln!(f.body, "  {bnp} = load ptr, ptr {bnp_slot}, align 8");
    let bnl_slot = f.t();
    let _ = writeln!(
        f.body,
        "  {bnl_slot} = getelementptr inbounds {{ ptr, ptr, i64, i64, i64 }}, ptr {bdesc}, i32 0, i32 2"
    );
    let bnl = f.t();
    let _ = writeln!(f.body, "  {bnl} = load i64, ptr {bnl_slot}, align 8");
    let bres = f.t();
    let _ = writeln!(
        f.body,
        "  {bres} = call fastcc %ArchxStr @archx_str_from_slice(ptr {bnp}, i64 {bnl}, ptr null)"
    );
    f.line(&format!("  ret %ArchxStr {bres}"));
    if let Some(l_gen) = &l_gen {
        f.label(l_gen);
        let r13 = f.t();
        let _ = writeln!(
            f.body,
            "  {r13} = call fastcc %ArchxStr @archx_str_from_slice(ptr @.tn.generator, i64 9, ptr null)"
        );
        f.line(&format!("  ret %ArchxStr {r13}"));
    }
    f.label(&l_final);
    let ro = f.t();
    let _ = writeln!(
        f.body,
        "  {ro} = call fastcc %ArchxStr @archx_str_from_slice(ptr @.tn.set, i64 3, ptr null)"
    );
    f.line(&format!("  ret %ArchxStr {ro}"));
    f.finish()
}

fn gen_any_user_type_name(cg: &Codegen, out_globals: &mut String) -> String {
    let entries = user_type_entries(cg);
    for (idx, (name, _, _)) in entries.iter().enumerate() {
        emit_cstr_global(out_globals, &format!("@.any.uname.{idx}"), name);
    }
    emit_cstr_global(out_globals, "@.any.uname.default", "object");
    let mut s = String::new();
    s.push_str("define private fastcc %ArchxStr @archx_any_user_type_name(i64 %tid) {\nentry:\n");
    if entries.is_empty() {
        s.push_str("  %d = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.uname.default, i64 6, ptr null)\n  ret %ArchxStr %d\n}\n\n");
        return s;
    }
    s.push_str("  switch i64 %tid, label %dflt [\n");
    for (idx, (_, id, _)) in entries.iter().enumerate() {
        let _ = writeln!(s, "    i64 {id}, label %n{idx}");
    }
    s.push_str("  ]\n");
    for (idx, (name, _, _)) in entries.iter().enumerate() {
        let _ = writeln!(s, "n{idx}:");
        let _ = writeln!(
            s,
            "  %r{idx} = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.uname.{idx}, i64 {}, ptr null)",
            name.len()
        );
        let _ = writeln!(s, "  ret %ArchxStr %r{idx}");
    }
    s.push_str("dflt:\n  %rd = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.uname.default, i64 6, ptr null)\n  ret %ArchxStr %rd\n}\n\n");
    s
}
