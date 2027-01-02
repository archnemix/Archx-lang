//! Milestone 9 (`v0.9.0`) — inline monomorphized sorting: `sorted(xs, key=..., reverse=...)`
//! and `xs.sort(key=..., reverse=...)`.
//!
//! Everything is emitted as **inline IR**: no comparator callbacks, no boxing, no dynamic
//! dispatch, no intermediate list of Python objects.
//!
//! The single engine is a **stable bottom-up merge sort**, which for this workload beats the
//! classic quicksort choice on every axis that matters here:
//!
//! * `O(N log N)` compares *and* moves with **no quadratic worst case** (a keyless quicksort
//!   on adversarial input degrades to `O(N^2)`; the `introsort` fix adds a heapsort fallback
//!   and a recursion depth guard — all of which disappear here).
//! * **No recursion**, so no shadow stack and no depth-dependent stack blow-up.
//! * **Stable by construction** — equal keys never cross, so no tie-break bookkeeping is
//!   needed for keyless sorts; keyed sorts carry an explicit `orig_idx` field.
//! * Runs of 16 are insertion-sorted first, so short inputs take a single linear pass and
//!   the merge stage then works on already-sorted runs (branch-predictable, cache-friendly).
//!
//! **Keyed** sorts use a **planar Schwartzian transform**: one contiguous array of
//! `{ key, orig_idx }` records, filled with exactly `N` key evaluations (the key expression is
//! inlined into the fill loop, with the lambda parameter bound to the loaded element), sorted,
//! then applied back to the payload as a raw byte gather. Payload elements are *moved*, never
//! cloned, so owned values (`str`, `list`, `dict`) keep exactly one owner.
//!
//! `reverse=True` inverts only the **key** comparison; `orig_idx` still ascends, so sorting is
//! stable for `reverse=True` too — matching Python's `sorted` / `list.sort` exactly.

use std::fmt::Write as _;

use crate::ast::*;
use crate::diag::{Diagnostic, Result, Span};

use super::*;


/// Size of the insertion-sorted runs the first pass produces.
pub(super) const RUN_LEN: i64 = 16;

#[derive(Clone, PartialEq, Eq)]
pub(super) enum KeyKind {
    Int,
    Float,
    Bool,
    Str,
    /// First component of a tuple; `nested` describes the tail.
    TupleInt,
    TupleStr,
    /// A tuple component whose own first field is a tuple; carries the element type so the
    /// field can be loaded as an aggregate before recursing.
    Aggregate(Type),
    /// Dynamically typed `%ArchxAny` element, compared via `@archx_any_cmp`.
    Any,
    /// Anything with no comparable first component: `key_before` is always false.
    Opaque,
}

impl KeyKind {
    pub(super) fn size(&self) -> i64 {
        match self {
            KeyKind::Aggregate(ref ty) => static_tuple_size(ty).unwrap_or(8),
            KeyKind::Str | KeyKind::TupleStr => 16,
            KeyKind::Any => 24,
            KeyKind::Bool => 1,
            _ => 8,
        }
    }

    pub(super) fn ir(&self) -> String {
        match self {
            KeyKind::Aggregate(ty) => ir_type(ty),
            KeyKind::Str | KeyKind::TupleStr => "%ArchxStr".to_string(),
            KeyKind::Any => "%ArchxAny".to_string(),
            KeyKind::Float => "double".to_string(),
            KeyKind::Bool | KeyKind::Opaque => "i8".to_string(),
            KeyKind::Int | KeyKind::TupleInt => "i64".to_string(),
        }
    }

    pub(super) fn align(&self) -> u32 {
        match self {
            KeyKind::Aggregate(ty) => ir_align(ty),
            KeyKind::Bool | KeyKind::Opaque => 1,
            _ => 8,
        }
    }
}

/// True when a tuple/list key can be compared lexicographically by the inline comparator.
fn is_sortable_aggregate(ty: &Type) -> bool {
    match ty {
        Type::Int | Type::Float | Type::Bool | Type::Str | Type::Any => true,
        Type::Tuple(items) => items.iter().all(is_sortable_aggregate),
        Type::Array(inner) => is_sortable_aggregate(inner),
        _ => false,
    }
}

/// An inlineable `key=` callable: the parameter name plus the key expression.
#[derive(Clone, Debug)]
pub(super) struct LambdaSpec {
    pub param: String,
    pub body: Expr,
}

impl LambdaSpec {
    pub(super) fn from_expr(expr: &Expr) -> Result<Self> {
        match &expr.kind {
            ExprKind::Lambda { params, body } => {
                if params.len() != 1 {
                    return Err(Diagnostic::new(
                        "`key=` lambdas take exactly 1 parameter (e.g. `key=lambda x: -x`)",
                        expr.span,
                    ));
                }
                Ok(LambdaSpec {
                    param: params[0].name.clone(),
                    body: (**body).clone(),
                })
            }
            _ => Err(Diagnostic::new(
                "`key=` must be a `lambda` (e.g. `key=lambda x: -x`)",
                expr.span,
            )),
        }
    }
}

/// Static description of one merge-sort invocation.
pub(super) struct SortCfg {
    /// Base pointer of the array being sorted **in place**.
    pub(super) base: String,
    pub(super) len: String,
    /// Bytes per record (element size for keyless, record size for keyed).
    pub(super) stride: i64,
    /// Byte offset of the sort key inside a record.
    pub(super) key_off: i64,
    pub(super) kind: KeyKind,
    /// For keyed sorts: byte offset of the `orig_idx` stability field.
    pub(super) idx_off: Option<i64>,
    pub(super) reverse: bool,
    /// Tuple/list type compared lexicographically component by component: either the keyless
    /// element type (tuple/list sorts) or a keyed sort's aggregate key type.
    pub(super) cmp_ty: Option<Type>,
}

impl Codegen {
    // ---------------- Public entry points ----------------------------------

    /// `sorted(xs, key=..., reverse=...)` → a fresh sorted list.
    pub(super) fn gen_sorted(
        &mut self,
        pos_args: &[Expr],
        kw_args: &[(String, Expr, Span)],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if pos_args.len() != 1 {
            return Err(Diagnostic::new(
                "`sorted(...)` takes exactly 1 positional argument: `sorted(list, key=..., reverse=...)`",
                span,
            ));
        }
        let (src_ty, src_vec) = self.eval_expr(&pos_args[0], out)?;
        let (key, reverse) = parse_sort_kwargs(kw_args, "sorted")?;
        // `sorted(dict)` sorts the keys; `sorted(set)` sorts the elements. Both containers
        // keep their entries in the same dense key plane, so materialising that plane gives a
        // fresh owned list that the existing sort engine sorts directly. Insertion/plane order
        // is deterministic and matches CPython's dict insertion order.
        let (copy, elem_ty, res_ty, owns_copy) = match &src_ty {
            Type::Array(elem_ty) => (
                self.emit_vec_shallow_copy(elem_ty, &src_vec, out),
                elem_ty.clone(),
                src_ty.clone(),
                true,
            ),
            Type::Dict(k, _) | Type::Set(k) => {
                let (list_ty, list_val) =
                    self.emit_extract_dict_plane(k, &src_vec, true, out)?;
                let Type::Array(elem_ty) = list_ty.clone() else {
                    unreachable!("emit_extract_dict_plane returns a list")
                };
                (list_val, elem_ty, list_ty, false)
            }
            other => {
                return Err(Diagnostic::new(
                    format!("`sorted(...)` expects a list, dict or set, found `{}`", other.name()),
                    pos_args[0].span,
                ))
            }
        };
        self.sort_list(&elem_ty, &copy, key, reverse, pos_args[0].span, out)?;
        if owns_copy {
            self.stmt_temps.push(TempDrop {
                val: copy.clone(),
                ty: res_ty.clone(),
            });
        }
        Ok((res_ty, copy))
    }

    /// `xs.sort(key=..., reverse=...)` → sorts the list in place, evaluates to `None`.
    pub(super) fn gen_list_sort(
        &mut self,
        target: &Expr,
        pos_args: &[Expr],
        kw_args: &[(String, Expr, Span)],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        if !pos_args.is_empty() {
            return Err(Diagnostic::new(
                "`list.sort()` takes no positional arguments; use `key=` / `reverse=`",
                span,
            ));
        }
        let ExprKind::Var(name) = &target.kind else {
            return Err(Diagnostic::new(
                "`list.sort()` must be called on a list variable",
                target.span,
            ));
        };
        let entry = self.lookup_var(name).cloned().ok_or_else(|| {
            Diagnostic::new(format!("undefined variable `{name}`"), target.span)
        })?;
        if entry.is_param {
            return Err(Diagnostic::new(
                format!(
                    "cannot sort borrowed parameter `{name}` in place; assign it to a local list first"
                ),
                target.span,
            ));
        }
        let Type::Array(elem_ty) = entry.ty.clone() else {
            return Err(Diagnostic::new(
                format!("`sort()` expects a `list`, found `{}`", entry.ty.name()),
                target.span,
            ));
        };
        let VarStorage::Slot(slot) = entry.storage else {
            return Err(Diagnostic::new(
                format!("internal error: sorted list `{name}` has no storage slot"),
                span,
            ));
        };
        let (key, reverse) = parse_sort_kwargs(kw_args, "sort")?;
        let vec = self.next_tmp();
        let _ = writeln!(out, "  {vec} = load %ArchxVec, ptr {slot}, align 8");
        self.sort_list(&elem_ty, &vec, key, reverse, span, out)?;
        Ok((Type::Void, String::new()))
    }

    /// Shallow list copy: `memcpy` for drop-free elements, element clone otherwise.
    fn emit_vec_shallow_copy(&mut self, elem_ty: &Type, vec_val: &str, out: &mut String) -> String {
        if self.type_needs_drop(elem_ty) {
            let helper = self.ensure_vec_clone_helper(elem_ty);
            let r = self.next_tmp();
            let _ = writeln!(
                out,
                "  {r} = call fastcc %ArchxVec {helper}(%ArchxVec {vec_val})"
            );
            return r;
        }
        let len = self.next_tmp();
        let _ = writeln!(out, "  {len} = extractvalue %ArchxVec {vec_val}, 0");
        let data = self.next_tmp();
        let _ = writeln!(out, "  {data} = extractvalue %ArchxVec {vec_val}, 2");
        let elem_sz = self.emit_elem_sizeof(elem_ty, out);
        let bytes = self.emit_elem_bytes_val_mul(&len, &elem_sz, out);
        let (dst, cap) = if !self.region_stack.is_empty() {
            let rslot = self.func_region_slot.clone().unwrap();
            let p = self.next_tmp();
            let _ = writeln!(
                out,
                "  {p} = call fastcc nonnull align 16 ptr @archx_region_alloc(ptr {rslot}, i64 {bytes})"
            );
            let nc = self.next_tmp();
            self.emit_proven_arith(
                out, &nc, "sub", "nsw", "0", &len,
                Proof::range(0, MAX_ARRAY_LEN),
                "live ArchxVec length is bounded by MAX_ARRAY_LEN (2^47); -len fits i64",
            );
            (p, nc)
        } else {
            (self.emit_checked_malloc(&bytes, out), len.clone())
        };
        self.used_memcpy = true;
        let _ = writeln!(
            out,
            "  call void @llvm.memcpy.p0.p0.i64(ptr align 1 {dst}, ptr align 1 {data}, i64 {bytes}, i1 false)"
        );
        self.build_vec_val(&len, &cap, &dst, out)
    }

    // ---------------- Driver ------------------------------------------------

    fn sort_list(
        &mut self,
        elem_ty: &Type,
        vec_val: &str,
        key: Option<LambdaSpec>,
        reverse: bool,
        span: Span,
        out: &mut String,
    ) -> Result<()> {
        let len = self.next_tmp();
        let _ = writeln!(out, "  {len} = extractvalue %ArchxVec {vec_val}, 0");
        let data = self.next_tmp();
        let _ = writeln!(out, "  {data} = extractvalue %ArchxVec {vec_val}, 2");
        let tiny = self.next_tmp();
        let _ = writeln!(out, "  {tiny} = icmp slt i64 {len}, 2");
        let work = self.fresh_label("sort.work");
        let done = self.fresh_label("sort.done");
        self.emit_cond_br(&tiny, &done, &work, out);
        self.start_block(&work, out);

        match key {
            None => {
                let kind = keyless_kind(elem_ty, span)?;
                // A keyless sort shuffles *raw bytes*, so the stride is the exact element
                // size (1 for `bool`, which compares as `i8`).
                let cmp_ty = match elem_ty {
                    Type::Tuple(_) | Type::Array(_) => Some(elem_ty.clone()),
                    _ => None,
                };
                let stride = if kind == KeyKind::Bool && cmp_ty.is_none() {
                    1
                } else {
                    self.elem_stride(elem_ty, out)
                };
                let cfg = SortCfg {
                    base: data,
                    len,
                    stride,
                    key_off: 0,
                    kind,
                    idx_off: None,
                    reverse,
                    cmp_ty,
                };
                self.emit_merge_sort(&cfg, out);
            }
            Some(spec) => {
                self.emit_keyed_sort(elem_ty, &data, &len, reverse, &spec, span, out)?;
            }
        }

        self.emit_br(&done, out);
        self.start_block(&done, out);
        Ok(())
    }

    pub(super) fn elem_stride(&mut self, elem_ty: &Type, out: &mut String) -> i64 {
        match elem_ty {
            Type::Int | Type::Float | Type::Dict(_, _) | Type::Set(_) => 8,
            Type::Bool => 1,
            Type::Str => 16,
            Type::Array(_) | Type::Any => 24,
            other => match self.static_type_size(other) {
                // The merge sort needs a compile-time stride; structs/enums/optionals/results
                // have a static LLVM layout derived from their definitions.
                Some(sz) => sz,
                None => match static_tuple_size(other) {
                    Some(sz) => sz,
                    None => {
                        let sz = self.emit_elem_sizeof(other, out);
                        sz.parse::<i64>().unwrap_or(8)
                    }
                },
            },
        }
    }

}

/// Byte size of a type whose LLVM layout is fully static, following LLVM's field padding
/// rules (8-byte aligned `i64`/`%ArchxStr`/pointer fields).
pub(super) fn static_tuple_size(ty: &Type) -> Option<i64> {
    Some(match ty {
        Type::Bool => 1,
        Type::Int | Type::Float | Type::Dict(_, _) | Type::Set(_) => 8,
        Type::Str | Type::Array(_) | Type::Any => 16.max(match ty {
            Type::Array(_) | Type::Any => 24,
            _ => 16,
        }),
        Type::Tuple(items) => {
            if items.is_empty() {
                return Some(1);
            }
            let mut off: i64 = 0;
            let mut align: i64 = 1;
            for item in items {
                let a = ir_align(item) as i64;
                align = align.max(a);
                off = (off + a - 1) / a * a;
                off += static_tuple_size(item)?;
            }
            (off + align - 1) / align * align
        }
        _ => return None,
    })
}

fn keyless_kind(elem_ty: &Type, span: Span) -> Result<KeyKind> {
    Ok(match elem_ty {
        Type::Int => KeyKind::Int,
        Type::Float => KeyKind::Float,
        Type::Bool => KeyKind::Bool,
        Type::Str => KeyKind::Str,
        Type::Any => KeyKind::Any,
        // Tuples and lists are compared component by component (see `key_before`), so the
        // scalar "key kind" only has to describe the record's leading field.
        Type::Tuple(items) => match items.first() {
            Some(Type::Str) => KeyKind::TupleStr,
            Some(inner @ Type::Tuple(_)) => KeyKind::Aggregate(inner.clone()),
            Some(Type::Void) | None => KeyKind::Opaque,
            Some(_) => KeyKind::TupleInt,
        },
        Type::Array(inner) => match inner.as_ref() {
            Type::Str => KeyKind::TupleStr,
            _ => KeyKind::TupleInt,
        },
        other => {
            return Err(Diagnostic::new(
                format!(
                    "cannot sort `{}` elements without `key=`; pass `key=lambda ...`",
                    other.name()
                ),
                span,
            ))
        }
    })
}

/// Classifies a `key=` lambda result type into a sortable key kind, allowing lexicographic
/// tuple/list keys (e.g. `key=lambda p: (p[1], p[0])`) alongside the scalar kinds.
pub(super) fn keyed_kind(key_ty: &Type, span: Span) -> Result<(KeyKind, Option<Type>)> {
    Ok(match key_ty {
        Type::Int => (KeyKind::Int, None),
        Type::Float => (KeyKind::Float, None),
        Type::Bool => (KeyKind::Bool, None),
        Type::Str => (KeyKind::Str, None),
        Type::Any => (KeyKind::Any, None),
        Type::Tuple(_) | Type::Array(_) if is_sortable_aggregate(key_ty) => {
            (KeyKind::Aggregate(key_ty.clone()), Some(key_ty.clone()))
        }
        other => {
            return Err(Diagnostic::new(
                format!(
                    "sort `key=` must return `int`, `float`, `bool`, `str`, or a sortable tuple/list, found `{}`",
                    other.name()
                ),
                span,
            ))
        }
    })
}

pub(super) fn parse_sort_kwargs(
    kw_args: &[(String, Expr, Span)],
    who: &str,
) -> Result<(Option<LambdaSpec>, bool)> {
    let mut key: Option<LambdaSpec> = None;
    let mut reverse = false;
    for (name, val, kw_span) in kw_args {
        match name.as_str() {
            "key" => {
                if key.is_some() {
                    return Err(Diagnostic::new(
                        format!("duplicate keyword argument `key` in `{who}()`"),
                        *kw_span,
                    ));
                }
                if matches!(val.kind, ExprKind::NoneLit) {
                    continue;
                }
                key = Some(LambdaSpec::from_expr(val)?);
            }
            "reverse" => match &val.kind {
                ExprKind::Bool(b) => reverse = *b,
                _ => {
                    return Err(Diagnostic::new(
                        format!("`reverse=` in `{who}()` must be a literal `True` or `False`"),
                        *kw_span,
                    ))
                }
            },
            other => {
                return Err(Diagnostic::new(
                    format!("`{who}()` got an unexpected keyword argument `{other}`"),
                    *kw_span,
                ))
            }
        }
    }
    Ok((key, reverse))
}
