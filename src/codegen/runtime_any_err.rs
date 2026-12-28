//! AX-060: dynamic `any` failure reporting with source spans.
//!
//! Every dynamic failure site in the `any` runtime funnels through `@archx_any_fail`:
//! * compat: builds a `%ArchxExc` (message already formatted with CPython-style wording), drops
//!   the temporary message, stores the exception in `@__archx_exc_pending`, and returns so the
//!   caller's `emit_exc_check` can run RAII cleanup and `except` dispatch;
//! * native: reads the per-call packed source location stored in `@__archx_any_loc`, prints
//!   `archx runtime panic: <file>:<line>:<col>: <ExceptionName>: <message>` to stdout, and exits
//!   101 — still a deterministic trap, now with the exact span instead of a location-less panic.
//!
//! The formatter `@archx_any_error_msg` expands a small table of CPython-shaped operand-error
//! templates (`TypeA`/`TypeB` are resolved through `@archx_any_type_name`). It runs only on the
//! cold error path; successful operations pay nothing.
use std::fmt::Write as _;

use super::*;

pub(super) const KIND_ZERO_DIVISION: i64 = crate::exceptions::ZERO_DIVISION_ERROR as i64;
pub(super) const KIND_OVERFLOW: i64 = crate::exceptions::OVERFLOW_ERROR as i64;
pub(super) const KIND_INDEX: i64 = crate::exceptions::INDEX_ERROR as i64;
pub(super) const KIND_KEY: i64 = crate::exceptions::KEY_ERROR as i64;
pub(super) const KIND_VALUE: i64 = crate::exceptions::VALUE_ERROR as i64;
pub(super) const KIND_TYPE: i64 = crate::exceptions::TYPE_ERROR as i64;

// Pattern ids shared between the formatter table and the generated operation helpers.
pub(super) const P_BINOP: i64 = 0; // + op code (0..=11)
pub(super) const P_CONCAT_STR: i64 = 20;
pub(super) const P_CONCAT_LIST: i64 = 21;
pub(super) const P_MUL_SEQ_RIGHT: i64 = 22;
pub(super) const P_MUL_SEQ_LEFT: i64 = 23;
pub(super) const P_CMP_LT: i64 = 24;
pub(super) const P_CMP_GT: i64 = 25;
pub(super) const P_CMP_LE: i64 = 26;
pub(super) const P_CMP_GE: i64 = 27;
pub(super) const P_UNARY_NEG: i64 = 28;
pub(super) const P_UNARY_INV: i64 = 29;
pub(super) const P_NOT_SUBSCRIPTABLE: i64 = 30;
pub(super) const P_LIST_INDEX_TYPE: i64 = 31;
pub(super) const P_STR_INDEX_TYPE: i64 = 32;
pub(super) const P_BAD_LEN: i64 = 33;
pub(super) const P_NOT_CONTAINER: i64 = 34;
pub(super) const P_STR_IN_LEFT: i64 = 35;
pub(super) const P_UNHASHABLE: i64 = 36;
pub(super) const P_NOT_CALLABLE: i64 = 37;
pub(super) const P_NO_ITEM_ASSIGN: i64 = 38;

#[derive(Clone, Copy)]
enum Piece {
    Lit(&'static str),
    TypeA,
    TypeB,
}

struct Pattern {
    id: i64,
    pieces: &'static [Piece],
}

fn patterns() -> Vec<Pattern> {
    let mut out = Vec::new();
    let binop_pieces: [&[Piece]; 12] = [
        &[
            Piece::Lit("unsupported operand type(s) for +: '"),
            Piece::TypeA,
            Piece::Lit("' and '"),
            Piece::TypeB,
            Piece::Lit("'"),
        ],
        &[
            Piece::Lit("unsupported operand type(s) for -: '"),
            Piece::TypeA,
            Piece::Lit("' and '"),
            Piece::TypeB,
            Piece::Lit("'"),
        ],
        &[
            Piece::Lit("unsupported operand type(s) for *: '"),
            Piece::TypeA,
            Piece::Lit("' and '"),
            Piece::TypeB,
            Piece::Lit("'"),
        ],
        &[
            Piece::Lit("unsupported operand type(s) for /: '"),
            Piece::TypeA,
            Piece::Lit("' and '"),
            Piece::TypeB,
            Piece::Lit("'"),
        ],
        &[
            Piece::Lit("unsupported operand type(s) for //: '"),
            Piece::TypeA,
            Piece::Lit("' and '"),
            Piece::TypeB,
            Piece::Lit("'"),
        ],
        &[
            Piece::Lit("unsupported operand type(s) for %: '"),
            Piece::TypeA,
            Piece::Lit("' and '"),
            Piece::TypeB,
            Piece::Lit("'"),
        ],
        &[
            Piece::Lit("unsupported operand type(s) for ** or pow(): '"),
            Piece::TypeA,
            Piece::Lit("' and '"),
            Piece::TypeB,
            Piece::Lit("'"),
        ],
        &[
            Piece::Lit("unsupported operand type(s) for &: '"),
            Piece::TypeA,
            Piece::Lit("' and '"),
            Piece::TypeB,
            Piece::Lit("'"),
        ],
        &[
            Piece::Lit("unsupported operand type(s) for |: '"),
            Piece::TypeA,
            Piece::Lit("' and '"),
            Piece::TypeB,
            Piece::Lit("'"),
        ],
        &[
            Piece::Lit("unsupported operand type(s) for ^: '"),
            Piece::TypeA,
            Piece::Lit("' and '"),
            Piece::TypeB,
            Piece::Lit("'"),
        ],
        &[
            Piece::Lit("unsupported operand type(s) for <<: '"),
            Piece::TypeA,
            Piece::Lit("' and '"),
            Piece::TypeB,
            Piece::Lit("'"),
        ],
        &[
            Piece::Lit("unsupported operand type(s) for >>: '"),
            Piece::TypeA,
            Piece::Lit("' and '"),
            Piece::TypeB,
            Piece::Lit("'"),
        ],
    ];
    const SPECIAL: &[(i64, &[Piece])] = &[
        (
            P_CONCAT_STR,
            &[
                Piece::Lit("can only concatenate str (not \""),
                Piece::TypeB,
                Piece::Lit("\") to str"),
            ],
        ),
        (
            P_CONCAT_LIST,
            &[
                Piece::Lit("can only concatenate list (not \""),
                Piece::TypeB,
                Piece::Lit("\") to list"),
            ],
        ),
        (
            P_MUL_SEQ_RIGHT,
            &[
                Piece::Lit("can't multiply sequence by non-int of type '"),
                Piece::TypeB,
                Piece::Lit("'"),
            ],
        ),
        (
            P_MUL_SEQ_LEFT,
            &[
                Piece::Lit("can't multiply sequence by non-int of type '"),
                Piece::TypeA,
                Piece::Lit("'"),
            ],
        ),
        (
            P_CMP_LT,
            &[
                Piece::Lit("'<' not supported between instances of '"),
                Piece::TypeA,
                Piece::Lit("' and '"),
                Piece::TypeB,
                Piece::Lit("'"),
            ],
        ),
        (
            P_CMP_GT,
            &[
                Piece::Lit("'>' not supported between instances of '"),
                Piece::TypeA,
                Piece::Lit("' and '"),
                Piece::TypeB,
                Piece::Lit("'"),
            ],
        ),
        (
            P_CMP_LE,
            &[
                Piece::Lit("'<=' not supported between instances of '"),
                Piece::TypeA,
                Piece::Lit("' and '"),
                Piece::TypeB,
                Piece::Lit("'"),
            ],
        ),
        (
            P_CMP_GE,
            &[
                Piece::Lit("'>=' not supported between instances of '"),
                Piece::TypeA,
                Piece::Lit("' and '"),
                Piece::TypeB,
                Piece::Lit("'"),
            ],
        ),
        (
            P_UNARY_NEG,
            &[
                Piece::Lit("bad operand type for unary -: '"),
                Piece::TypeA,
                Piece::Lit("'"),
            ],
        ),
        (
            P_UNARY_INV,
            &[
                Piece::Lit("bad operand type for unary ~: '"),
                Piece::TypeA,
                Piece::Lit("'"),
            ],
        ),
        (
            P_NOT_SUBSCRIPTABLE,
            &[
                Piece::Lit("'"),
                Piece::TypeA,
                Piece::Lit("' object is not subscriptable"),
            ],
        ),
        (
            P_LIST_INDEX_TYPE,
            &[
                Piece::Lit("list indices must be integers or slices, not "),
                Piece::TypeB,
            ],
        ),
        (
            P_STR_INDEX_TYPE,
            &[
                Piece::Lit("string indices must be integers, not '"),
                Piece::TypeB,
                Piece::Lit("'"),
            ],
        ),
        (
            P_BAD_LEN,
            &[
                Piece::Lit("object of type '"),
                Piece::TypeA,
                Piece::Lit("' has no len()"),
            ],
        ),
        (
            P_NOT_CONTAINER,
            &[
                Piece::Lit("argument of type '"),
                Piece::TypeB,
                Piece::Lit("' is not a container or iterable"),
            ],
        ),
        (
            P_STR_IN_LEFT,
            &[
                Piece::Lit("'in <string>' requires string as left operand, not "),
                Piece::TypeA,
            ],
        ),
        (
            P_UNHASHABLE,
            &[
                Piece::Lit("unhashable type: '"),
                Piece::TypeA,
                Piece::Lit("'"),
            ],
        ),
        (
            P_NOT_CALLABLE,
            &[
                Piece::Lit("'"),
                Piece::TypeA,
                Piece::Lit("' object is not callable"),
            ],
        ),
        (
            P_NO_ITEM_ASSIGN,
            &[
                Piece::Lit("'"),
                Piece::TypeA,
                Piece::Lit("' object does not support item assignment"),
            ],
        ),
    ];
    for (id, pieces) in binop_pieces.iter().enumerate() {
        out.push(Pattern {
            id: id as i64,
            pieces,
        });
    }
    for (id, pieces) in SPECIAL {
        out.push(Pattern {
            id: *id,
            pieces,
        });
    }
    out
}

fn msg_global(pat: i64, idx: usize) -> String {
    format!("@.any.msg.{pat}.{idx}")
}

/// Static messages used through `@archx_any_fail_static` by the operation helpers. Keeping the
/// text in one table makes the byte length passed to `@archx_str_from_slice` impossible to drift.
pub(super) const STATIC_ERRORS: &[(&str, &str)] = &[
    ("@.any.msg.divzero", "division by zero"),
    ("@.any.msg.negshift", "negative shift count"),
    ("@.any.msg.zeronegpow", "zero to a negative power"),
    ("@.any.msg.overflow", "integer overflow"),
    ("@.any.msg.listindex", "list index out of range"),
    ("@.any.msg.strindex", "string index out of range"),
    ("@.any.msg.bigfloat", "int too large to convert to float"),
    ("@.any.msg.powoverflow", "Result too large"),
    ("@.any.msg.strfmt", "not all arguments converted during string formatting"),
    ("@.any.msg.bigbitwise", "bitwise operations on huge ints are not supported"),
    ("@.any.msg.missingkey", "key not found"),
    (
        "@.any.msg.negexp",
        "negative exponent in integer `**` (convert to `float` first)",
    ),
];

pub(super) fn static_error(name: &str) -> (&'static str, i64) {
    let (sym, text) = STATIC_ERRORS
        .iter()
        .find(|(sym, _)| *sym == name)
        .unwrap_or_else(|| panic!("unknown static error `{name}`"));
    (sym, text.len() as i64)
}

/// Emits the dynamic-error runtime: formatter table, `@archx_any_fail` (compat/native variants),
/// and `@archx_any_fail_static`. Gated by the referenced helper set so modules that never take a
/// dynamic error path stay free of this support code.
pub(super) fn emit_any_error_runtime(cg: &Codegen, out: &mut String) {
    let refs = &cg.referenced_helpers;
    let want_msg = refs.contains("archx_any_error_msg");
    let want_fail = refs.contains("archx_any_fail");
    let want_static = refs.contains("archx_any_fail_static");
    if !want_msg && !want_fail && !want_static {
        return;
    }

    if want_static {
        for (sym, text) in STATIC_ERRORS {
            emit_cstr_global(out, sym, text);
        }
    }
    if want_msg {
        for pat in patterns() {
            for (i, piece) in pat.pieces.iter().enumerate() {
                if let Piece::Lit(text) = piece {
                    emit_cstr_global(out, &msg_global(pat.id, i), text);
                }
            }
        }
    }
    if want_fail && !cg.is_compat() {
        emit_cstr_global(out, "@.any.trap.fmt", "archx runtime panic: %s:%lld:%lld: %s: %.*s\n");
        emit_cstr_global(out, "@.any.srcfile", &cg.source_file);
        emit_cstr_global(out, "@.any.kind.type", "TypeError");
        emit_cstr_global(out, "@.any.kind.zerodiv", "ZeroDivisionError");
        emit_cstr_global(out, "@.any.kind.overflow", "OverflowError");
        emit_cstr_global(out, "@.any.kind.index", "IndexError");
        emit_cstr_global(out, "@.any.kind.key", "KeyError");
        emit_cstr_global(out, "@.any.kind.value", "ValueError");
        emit_cstr_global(out, "@.any.kind.other", "Exception");
        out.push_str(
            r#"
define private fastcc ptr @archx_any_kind_name(i64 %kind) nounwind {
entry:
  switch i64 %kind, label %other [
    i64 10, label %ty
    i64 3, label %zd
    i64 4, label %ov
    i64 7, label %ix
    i64 8, label %ky
    i64 9, label %va
  ]
ty:
  ret ptr @.any.kind.type
zd:
  ret ptr @.any.kind.zerodiv
ov:
  ret ptr @.any.kind.overflow
ix:
  ret ptr @.any.kind.index
ky:
  ret ptr @.any.kind.key
va:
  ret ptr @.any.kind.value
other:
  ret ptr @.any.kind.other
}

define private fastcc void @archx_any_fail(i64 %kind, %ArchxStr %msg) {
entry:
  %loc = load i64, ptr @__archx_any_loc, align 8
  %line = lshr i64 %loc, 32
  %col = and i64 %loc, 4294967295
  %name = call fastcc ptr @archx_any_kind_name(i64 %kind)
  %tmp = alloca [12 x i8], align 4
  %w0 = extractvalue %ArchxStr %msg, 0
  %w1 = extractvalue %ArchxStr %msg, 1
  %len = and i64 %w0, 4294967295
  %short = icmp ule i64 %len, 12
  br i1 %short, label %prep_short, label %prep_long
prep_short:
  %p4 = lshr i64 %w0, 32
  %p4_32 = trunc i64 %p4 to i32
  store i32 %p4_32, ptr %tmp, align 4
  %tmp4 = getelementptr inbounds i8, ptr %tmp, i64 4
  store i64 %w1, ptr %tmp4, align 4
  br label %emit
prep_long:
  %raw = and i64 %w1, -4
  %lptr = inttoptr i64 %raw to ptr
  br label %emit
emit:
  %data = phi ptr [ %tmp, %prep_short ], [ %lptr, %prep_long ]
  %len32 = trunc i64 %len to i32
  %r = call i32 (ptr, ...) @printf(ptr @.any.trap.fmt, ptr @.any.srcfile, i64 %line, i64 %col, ptr %name, i32 %len32, ptr nonnull %data)
  call void @exit(i32 101)
  unreachable
}
"#,
        );
    } else if want_fail {
        // compat: construct the exception, transfer ownership of the message, publish pending.
        out.push_str(
            r#"
define private fastcc void @archx_any_fail(i64 %kind, %ArchxStr %msg) {
entry:
  %e = call fastcc ptr @archx_exc_new(i64 %kind, %ArchxStr %msg)
  call fastcc void @archx_str_drop(%ArchxStr %msg)
  store ptr %e, ptr @__archx_exc_pending, align 8
  ret void
}
"#,
        );
    }

    if want_static {
        out.push_str(
            r#"
define private fastcc void @archx_any_fail_static(i64 %kind, ptr %msg, i64 %len) {
entry:
  %s = call fastcc %ArchxStr @archx_str_from_slice(ptr %msg, i64 %len, ptr null)
  call fastcc void @archx_any_fail(i64 %kind, %ArchxStr %s)
  ret void
}
"#,
        );
    }

    if want_msg {
        let mut s = String::new();
        let pats = patterns();
        s.push_str("define private fastcc %ArchxStr @archx_any_error_msg(i64 %pattern, %ArchxAny %a, %ArchxAny %b) {\nentry:\n  switch i64 %pattern, label %default [\n");
        for pat in &pats {
            let _ = writeln!(s, "    i64 {}, label %pat{}", pat.id, pat.id);
        }
        s.push_str("  ]\n");
        // default: a deterministic fallback if a pattern id is ever wrong.
        emit_cstr_global(out, "@.any.msg.default", "dynamic type error");
        let _ = writeln!(
            s,
            "default:\n  %dflt = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.default, i64 17, ptr null)\n  ret %ArchxStr %dflt"
        );
        for pat in &pats {
            let _ = writeln!(s, "pat{}:", pat.id);
            let mut acc: Option<String> = None;
            for (idx, piece) in pat.pieces.iter().enumerate() {
                let (piece_val, piece_name) = match piece {
                    Piece::Lit(text) => {
                        let t = format!("%p{}_{}lit", pat.id, idx);
                        let g = msg_global(pat.id, idx);
                        let _ = writeln!(
                            s,
                            "  {t} = call fastcc %ArchxStr @archx_str_from_slice(ptr {g}, i64 {}, ptr null)",
                            text.len()
                        );
                        (t, "lit")
                    }
                    Piece::TypeA => {
                        let t = format!("%p{}_ta", pat.id);
                        let _ = writeln!(
                            s,
                            "  {t} = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %a)"
                        );
                        (t, "ta")
                    }
                    Piece::TypeB => {
                        let t = format!("%p{}_tb", pat.id);
                        let _ = writeln!(
                            s,
                            "  {t} = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %b)"
                        );
                        (t, "tb")
                    }
                };
                let _ = piece_name;
                acc = Some(match acc {
                    None => piece_val,
                    Some(prev) => {
                        let c = format!("%p{}_c{}", pat.id, idx);
                        let _ = writeln!(
                            s,
                            "  {c} = call fastcc %ArchxStr @archx_str_concat(%ArchxStr {prev}, %ArchxStr {piece_val}, ptr null)"
                        );
                        let _ = writeln!(s, "  call fastcc void @archx_str_drop(%ArchxStr {prev})");
                        let _ = writeln!(
                            s,
                            "  call fastcc void @archx_str_drop(%ArchxStr {piece_val})"
                        );
                        c
                    }
                });
            }
            let res = acc.unwrap_or_else(|| "zeroinitializer".to_string());
            let _ = writeln!(s, "  ret %ArchxStr {res}");
        }
        s.push_str("}\n\n");
        out.push_str(&s);
    }
}
