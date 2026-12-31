//! `str.isdigit`/`isalpha`/`isalnum`/`isspace`/`isupper`/`islower` runtime (AX-042).
//!
//! One private helper `@archx_str_classify(%ArchxStr, i32 kind, i1 unicode)` serves all six
//! predicates. `kind` selects the property (0 digit, 1 alpha, 2 alnum, 3 space, 4 upper,
//! 5 lower; 6 is the internal "cased" property used by the case predicates), and `unicode`
//! selects the character model: the compat dialect decodes UTF-8 code points and consults the
//! generated `unicode_props` tables, the native dialect walks bytes against ASCII ranges.
//! `isupper`/`islower` follow Python's whole-string rule: at least one cased character and
//! every cased character is upper/lower (case-ignorable characters are ignored).
use std::fmt::Write;

use super::unicode_props::{ALPHA, ALNUM, CASED, DIGIT, LOWER, SPACE, UPPER};
use super::Codegen;

impl Codegen {
    /// Emits the range tables and helpers when a module uses any string classifier.
    pub(super) fn emit_str_classify_runtime(&self, out: &mut String) {
        if !self.used_str_classify {
            return;
        }
        out.push_str("%StrPropRange = type { i32, i32 }\n");
        let mut emit_table = |name: &str, rows: &[(u32, u32)]| {
            let _ = writeln!(
                out,
                "@.strprop.{name} = private unnamed_addr constant [{} x %StrPropRange] [",
                rows.len()
            );
            for (i, (lo, hi)) in rows.iter().enumerate() {
                let comma = if i + 1 == rows.len() { "" } else { "," };
                let _ = writeln!(out, "  %StrPropRange {{ i32 {lo}, i32 {hi} }}{comma}");
            }
            out.push_str("]\n");
        };
        emit_table("DIGIT", DIGIT);
        emit_table("ALPHA", ALPHA);
        emit_table("ALNUM", ALNUM);
        emit_table("SPACE", SPACE);
        emit_table("UPPER", UPPER);
        emit_table("LOWER", LOWER);
        emit_table("CASED", CASED);

        let _ = write!(
            out,
            r#"
; Membership in a sorted inclusive range table via binary search.
define private fastcc i1 @archx_str_prop_lookup(i64 %cp, ptr %tab, i64 %n) {{
entry:
  %lo = alloca i64, align 8
  %hi = alloca i64, align 8
  store i64 0, ptr %lo, align 8
  store i64 %n, ptr %hi, align 8
  br label %loop
loop:
  %lov = load i64, ptr %lo, align 8
  %hiv = load i64, ptr %hi, align 8
  %more = icmp slt i64 %lov, %hiv
  br i1 %more, label %body, label %miss
body:
  %sum = add nuw nsw i64 %lov, %hiv ; archx.proof kind=range value=%sum site=runtime detail=binary-search bounds lo < hi <= small static range-table size; lo+hi and mid+1 fit i64
  %mid = lshr i64 %sum, 1
  %rlo_p = getelementptr inbounds %StrPropRange, ptr %tab, i64 %mid, i32 0
  %rlo32 = load i32, ptr %rlo_p, align 4
  %rlo = sext i32 %rlo32 to i64
  %rhi_p = getelementptr inbounds %StrPropRange, ptr %tab, i64 %mid, i32 1
  %rhi32 = load i32, ptr %rhi_p, align 4
  %rhi = sext i32 %rhi32 to i64
  %below = icmp slt i64 %cp, %rlo
  br i1 %below, label %go_lo, label %chk_hi
chk_hi:
  %above = icmp sgt i64 %cp, %rhi
  br i1 %above, label %go_hi, label %hit
go_lo:
  store i64 %mid, ptr %hi, align 8
  br label %loop
go_hi:
  %next = add nuw nsw i64 %mid, 1 ; archx.proof kind=loop-bound value=%next site=runtime detail=binary-search bounds lo < hi <= small static range-table size; lo+hi and mid+1 fit i64
  store i64 %next, ptr %lo, align 8
  br label %loop
hit:
  ret i1 true
miss:
  ret i1 false
}}

; Unicode property lookup: dispatch on the property id to the matching range table.
define private fastcc i1 @archx_str_prop_cp(i64 %cp, i32 %kind) {{
entry:
  switch i32 %kind, label %miss [
    i32 0, label %t_digit
    i32 1, label %t_alpha
    i32 2, label %t_alnum
    i32 3, label %t_space
    i32 4, label %t_upper
    i32 5, label %t_lower
    i32 6, label %t_cased
  ]
t_digit:
  %r0 = call fastcc i1 @archx_str_prop_lookup(i64 %cp, ptr @.strprop.DIGIT, i64 {digit_n})
  ret i1 %r0
t_alpha:
  %r1 = call fastcc i1 @archx_str_prop_lookup(i64 %cp, ptr @.strprop.ALPHA, i64 {alpha_n})
  ret i1 %r1
t_alnum:
  %r2 = call fastcc i1 @archx_str_prop_lookup(i64 %cp, ptr @.strprop.ALNUM, i64 {alnum_n})
  ret i1 %r2
t_space:
  %r3 = call fastcc i1 @archx_str_prop_lookup(i64 %cp, ptr @.strprop.SPACE, i64 {space_n})
  ret i1 %r3
t_upper:
  %r4 = call fastcc i1 @archx_str_prop_lookup(i64 %cp, ptr @.strprop.UPPER, i64 {upper_n})
  ret i1 %r4
t_lower:
  %r5 = call fastcc i1 @archx_str_prop_lookup(i64 %cp, ptr @.strprop.LOWER, i64 {lower_n})
  ret i1 %r5
t_cased:
  %r6 = call fastcc i1 @archx_str_prop_lookup(i64 %cp, ptr @.strprop.CASED, i64 {cased_n})
  ret i1 %r6
miss:
  ret i1 false
}}

; ASCII property lookup for the native dialect (one byte = one character).
define private fastcc i1 @archx_str_prop_ascii(i64 %cp, i32 %kind) {{
entry:
  %d_lo = icmp sge i64 %cp, 48
  %d_hi = icmp sle i64 %cp, 57
  %is_digit = and i1 %d_lo, %d_hi
  %u_lo = icmp sge i64 %cp, 65
  %u_hi = icmp sle i64 %cp, 90
  %is_upper = and i1 %u_lo, %u_hi
  %l_lo = icmp sge i64 %cp, 97
  %l_hi = icmp sle i64 %cp, 122
  %is_lower = and i1 %l_lo, %l_hi
  %is_alpha = or i1 %is_upper, %is_lower
  %is_alnum = or i1 %is_alpha, %is_digit
  %s_sp = icmp eq i64 %cp, 32
  %s_lo = icmp sge i64 %cp, 9
  %s_hi = icmp sle i64 %cp, 13
  %is_wspace = and i1 %s_lo, %s_hi
  %is_space = or i1 %s_sp, %is_wspace
  switch i32 %kind, label %miss [
    i32 0, label %r_digit
    i32 1, label %r_alpha
    i32 2, label %r_alnum
    i32 3, label %r_space
    i32 4, label %r_upper
    i32 5, label %r_lower
    i32 6, label %r_cased
  ]
r_digit:
  ret i1 %is_digit
r_alpha:
  ret i1 %is_alpha
r_alnum:
  ret i1 %is_alnum
r_space:
  ret i1 %is_space
r_upper:
  ret i1 %is_upper
r_lower:
  ret i1 %is_lower
r_cased:
  ret i1 %is_alpha
miss:
  ret i1 false
}}

; Whole-string predicate: %kind 0..3 require every character to satisfy the property and the
; string to be non-empty; %kind 4/5 require at least one cased character and every cased
; character to be uppercase/lowercase. %unicode selects code points over UTF-8 vs raw bytes.
define private fastcc i1 @archx_str_classify(%ArchxStr %s, i32 %kind, i1 %unicode) {{
entry:
  %scratch = alloca [16 x i8], align 8
  %base = call fastcc ptr @archx_str_bytes(%ArchxStr %s, ptr %scratch)
  %w0 = extractvalue %ArchxStr %s, 0
  %len = and i64 %w0, 4294967295
  %empty = icmp eq i64 %len, 0
  br i1 %empty, label %ret_false, label %init
init:
  %i = alloca i64, align 8
  %has = alloca i1, align 1
  %bad = alloca i1, align 1
  store i64 0, ptr %i, align 8
  store i1 false, ptr %has, align 1
  store i1 false, ptr %bad, align 1
  %case_kind = icmp sge i32 %kind, 4
  br label %loop
loop:
  %iv = load i64, ptr %i, align 8
  %more = icmp slt i64 %iv, %len
  br i1 %more, label %body, label %done
body:
  br i1 %unicode, label %u_cp, label %a_cp
a_cp:
  %ap = getelementptr i8, ptr %base, i64 %iv
  %ab = load i8, ptr %ap, align 1
  %cp_a = zext i8 %ab to i64
  %nidx_a = add nuw nsw i64 %iv, 1 ; archx.proof kind=loop-bound value=%nidx_a site=runtime detail=string index iv < len <= 2^32-1 and UTF-8 advance <= 4; index + 1/+nb fits i64
  br label %have
u_cp:
  %up = getelementptr i8, ptr %base, i64 %iv
  %dec = call fastcc {{ i64, i64 }} @archx_utf8_decode(ptr %up)
  %cp_u = extractvalue {{ i64, i64 }} %dec, 0
  %nb = extractvalue {{ i64, i64 }} %dec, 1
  %nidx_u = add nuw nsw i64 %iv, %nb ; archx.proof kind=loop-bound value=%nidx_u site=runtime detail=string index iv < len <= 2^32-1 and UTF-8 advance <= 4; index + 1/+nb fits i64
  br label %have
have:
  %cp = phi i64 [ %cp_a, %a_cp ], [ %cp_u, %u_cp ]
  %nidx = phi i64 [ %nidx_a, %a_cp ], [ %nidx_u, %u_cp ]
  br i1 %case_kind, label %case_step, label %class_step
class_step:
  %ok = call fastcc i1 @archx_str_prop(i64 %cp, i32 %kind, i1 %unicode)
  br i1 %ok, label %next, label %ret_false
case_step:
  %iscased = call fastcc i1 @archx_str_prop(i64 %cp, i32 6, i1 %unicode)
  br i1 %iscased, label %cased_set, label %next
cased_set:
  store i1 true, ptr %has, align 1
  %is_ok = call fastcc i1 @archx_str_prop(i64 %cp, i32 %kind, i1 %unicode)
  br i1 %is_ok, label %next, label %bad_set
bad_set:
  store i1 true, ptr %bad, align 1
  br label %next
next:
  store i64 %nidx, ptr %i, align 8
  br label %loop
done:
  br i1 %case_kind, label %done_case, label %ret_true
done_case:
  %hv = load i1, ptr %has, align 1
  %bv = load i1, ptr %bad, align 1
  %nobad = xor i1 %bv, true
  %res = and i1 %hv, %nobad
  ret i1 %res
ret_true:
  ret i1 true
ret_false:
  ret i1 false
}}

define private fastcc i1 @archx_str_prop(i64 %cp, i32 %kind, i1 %unicode) {{
entry:
  br i1 %unicode, label %uni, label %asc
uni:
  %ru = call fastcc i1 @archx_str_prop_cp(i64 %cp, i32 %kind)
  ret i1 %ru
asc:
  %ra = call fastcc i1 @archx_str_prop_ascii(i64 %cp, i32 %kind)
  ret i1 %ra
}}
"#,
            digit_n = DIGIT.len(),
            alpha_n = ALPHA.len(),
            alnum_n = ALNUM.len(),
            space_n = SPACE.len(),
            upper_n = UPPER.len(),
            lower_n = LOWER.len(),
            cased_n = CASED.len(),
        );
    }
}
