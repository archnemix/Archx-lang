//! AX-094: escape-driven stack/region promotion helpers and proof-carrying return promotion.
//!
//! The actual escape classification lives in `escape.rs`. This module owns the codegen side:
//! lazy frame-region slots, stack/list alloca creation with negative-capacity markers, promoted
//! region allocations, and the return-edge promotion proof. Every promotion site records an
//! `archx.proof` citation so `tools/audit_proofs.py` and `explain-perf` can audit the decision.

use std::fmt::Write as _;

use crate::ast::*;
use crate::diag::Span;

use super::*;

/// Maximum stack-list byte budget. Keeps promoted frames bounded while covering the small
/// temporary lists that dominate local container use. Larger fixed lists fall back to heap.
pub(super) const STACK_LIST_MAX_BYTES: i64 = 4096;

impl Codegen {
    /// Returns the region pointer to pass to string allocation helpers. Explicit lexical
    /// `region:` blocks always win; otherwise the implicit frame region is used only while
    /// lowering an escape-proven binding initializer.
    pub(super) fn alloc_region_arg(&mut self) -> String {
        if !self.region_stack.is_empty() {
            self.func_region_slot
                .clone()
                .expect("func_region_slot set for active region")
        } else if self.promo_region_active {
            let slot = self.ensure_promo_region_slot();
            self.promo_region_alloc_count = self.promo_region_alloc_count.saturating_add(1);
            slot
        } else {
            "null".to_string()
        }
    }

    pub(super) fn alloc_region_active(&self) -> bool {
        !self.region_stack.is_empty() || self.promo_region_active
    }

    /// Lazily creates the function's implicit promotion region slot in the entry block. Keeping it
    /// separate from the lexical-region slot means a `region:` rewind cannot reclaim values whose
    /// lifetime the escape analysis proved to be the whole function.
    pub(super) fn ensure_promo_region_slot(&mut self) -> String {
        if let Some(slot) = &self.promo_region_slot {
            return slot.clone();
        }
        let slot = self.next_slot("frame.region");
        let _ = writeln!(self.allocas, "  {slot} = alloca %ArchxRegion, align 8");
        let _ = writeln!(
            self.allocas,
            "  store %ArchxRegion zeroinitializer, ptr {slot}, align 8"
        );
        self.used_region = true;
        self.promo_region_slot = Some(slot.clone());
        slot
    }

    /// Allocates `bytes` from the active region (lexical or implicit frame region) and records the
    /// AX-094 region-promotion proof. Caller must have checked `alloc_region_active()`.
    pub(super) fn emit_promoted_region_alloc(
        &mut self,
        bytes: &str,
        what: &str,
        span: Option<Span>,
        out: &mut String,
    ) -> String {
        let slot = if !self.region_stack.is_empty() {
            self.func_region_slot
                .clone()
                .expect("func_region_slot set for active region")
        } else {
            let slot = self.ensure_promo_region_slot();
            self.promo_region_alloc_count = self.promo_region_alloc_count.saturating_add(1);
            slot
        };
        self.used_region = true;
        let p = self.next_tmp();
        let _ = writeln!(
            out,
            "  {p} = call fastcc nonnull align 16 ptr @archx_region_alloc(ptr {slot}, i64 {bytes})"
        );
        let detail = format!(
            "escape analysis proved {what} does not outlive its frame; the buffer is bump-allocated in the {slot_kind} region instead of malloc and has no free",
            slot_kind = if self.region_stack.is_empty() {
                "implicit frame"
            } else {
                "explicit lexical"
            }
        );
        self.emit_proof_comment(
            out,
            &p,
            Proof::Disjoint {
                other: "other-live-region-objects".into(),
            },
            "region-promote",
            &detail,
            span,
        );
        self.function_has_promotion = true;
        p
    }

    /// Static byte size of an element type for the stack-capacity budget. Types whose LLVM layout
    /// is computed structurally (structs/enums/tuples/results/optionals) conservatively return
    /// `None` and stay on the heap/region path.
    pub(super) fn static_stack_elem_size(&self, ty: &Type) -> Option<i64> {
        match ty {
            Type::Bool => Some(1),
            Type::Int
            | Type::Float
            | Type::Dict(_, _)
            | Type::Set(_)
            | Type::Ptr
            | Type::CStr
            | Type::Exception
            | Type::Fn { .. } => Some(8),
            Type::BigInt | Type::Str => Some(16),
            Type::Array(_) | Type::Any => Some(24),
            Type::Void => Some(0),
            Type::Struct(_)
            | Type::Enum(_)
            | Type::Tuple(_)
            | Type::Optional(_)
            | Type::Result { .. }
            | Type::GenericInst { .. } => None,
        }
    }

    /// Emits an entry-block stack buffer for a non-escaping fixed-count list. Returns `None` when
    /// the element type has no static size or the byte budget would be exceeded. The resulting
    /// vector must use a negative capacity marker so drops skip `free` and promotions clone.
    pub(super) fn try_emit_stack_list_alloc(
        &mut self,
        elem_ty: &Type,
        count: i64,
        span: Span,
        out: &mut String,
    ) -> Option<String> {
        if count <= 0 {
            return None;
        }
        let elem_size = self.static_stack_elem_size(elem_ty)?;
        let bytes = count.checked_mul(elem_size)?;
        if bytes <= 0 || bytes > STACK_LIST_MAX_BYTES {
            return None;
        }
        let stk = self.next_slot("stack.vec");
        let _ = writeln!(
            self.allocas,
            "  {stk} = alloca [{bytes} x i8], align 16"
        );
        let data = self.next_tmp();
        let _ = writeln!(
            out,
            "  {data} = getelementptr inbounds [{bytes} x i8], ptr {stk}, i64 0, i64 0"
        );
        let detail = format!(
            "non-escaping list[{}] with constant count {count} ({bytes} bytes <= {STACK_LIST_MAX_BYTES}) is promoted to an align-16 stack alloca; negative region-marker capacity prevents free/realloc of stack storage",
            elem_ty.name()
        );
        self.emit_proof_comment(
            out,
            &data,
            Proof::Aligned { bytes: 16 },
            "stack-promote",
            &detail,
            Some(span),
        );
        self.function_has_promotion = true;
        Some(data)
    }

    /// Records a binding-level `region-promote` proof when the escape-proven initializer actually
    /// allocated from the implicit frame region (string/format helpers take the region through
    /// `alloc_region_arg`, list/SoA allocations call `emit_promoted_region_alloc`).
    pub(super) fn emit_binding_region_proof(
        &mut self,
        name: &str,
        ty: &Type,
        val: &str,
        span: Span,
        before_count: u32,
        out: &mut String,
    ) {
        if self.promo_region_alloc_count <= before_count {
            return;
        }
        let proof_val = if val.is_empty() || val.chars().any(char::is_whitespace) {
            format!("binding:{}:{}:{}", name, span.line, span.col)
        } else {
            val.to_string()
        };
        let allocations = self.promo_region_alloc_count - before_count;
        let detail = format!(
            "escape analysis proved binding `{name}` of type `{}` never escapes its frame; its initializer performed {allocations} implicit frame-region allocation(s) instead of heap malloc/free",
            ty.name()
        );
        self.emit_proof_comment(
            out,
            &proof_val,
            Proof::Disjoint {
                other: "other-live-region-objects".into(),
            },
            "region-promote",
            &detail,
            Some(span),
        );
    }

    /// Marks a vector SSA value as non-heap-backed (stack or region). Its implicit POD drop path
    /// must not free the data pointer; the negative capacity already makes the generic drop
    /// helper skip `free`, this set closes the direct `DataPtr` fast path as well.
    pub(super) fn record_promoted_vector(&mut self, vec_val: &str) {
        self.promoted_vector_data.insert(vec_val.to_string());
    }

    /// Promotes a return value out of an active lexical region and records the AX-094 proof.
    /// Non-region returns pass through unchanged; inside a region every drop-needing value goes
    /// through `emit_promote_to_heap`, which deep-clones region-tagged storage before teardown.
    pub(super) fn emit_promote_return_value(
        &mut self,
        ty: &Type,
        val: &str,
        span: Option<Span>,
        out: &mut String,
    ) -> String {
        if !self.type_needs_drop(ty) || self.region_stack.is_empty() {
            return val.to_string();
        }
        let promoted = self.emit_promote_to_heap(ty, val, out);
        let proof_val = if promoted.chars().any(char::is_whitespace) {
            // SSO literals are brace/space aggregates, not SSA names. Use a unique pseudo value
            // so the inline marker and metadata node still match one-for-one.
            let id = self.next_tmp();
            format!("return:{}:{}", ty.name().replace(' ', "_"), id)
        } else {
            promoted.clone()
        };
        let detail = format!(
            "return of `{}` from an active region promotes the value first: region-tagged strings (tag 2) and negative-capacity lists/composites are deep-cloned to fresh heap-owned storage before the region slab is rewound, so the returned value cannot alias the reclaimed region",
            ty.name()
        );
        self.emit_proof_comment(
            out,
            &proof_val,
            Proof::NoAlias {
                other: "region-slab".into(),
            },
            "return-promote",
            &detail,
            span,
        );
        promoted
    }

    /// Releases the implicit frame region (if any). Called once per exit path before returning.
    pub(super) fn emit_promo_region_release(&mut self, out: &mut String) {
        if let Some(rslot) = self.promo_region_slot.clone() {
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
