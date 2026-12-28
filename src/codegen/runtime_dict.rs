//! Planar SIMD SwissTable dict runtime (`%ArchxDictHdr`, `<16 x i8>` group probing,
//! zero-tombstone dense arrays): declarations, the generic core, and the typed families.
//! Emitted under the reference fixpoint in `runtime_hash_any`.
use super::*;

impl Codegen {
    pub(super) fn emit_dict_declarations(&self, out: &mut String) {
        if self.used_key_fail {
            emit_cstr_global(
                out,
                "@.err.key",
                "archx runtime panic: KeyError: key not found in dict/set\n",
            );
            out.push_str(
                r#"
define private void @archx_key_fail() cold noreturn nounwind {
entry:
  %c = call i32 (ptr, ...) @printf(ptr @.err.key)
  call void @exit(i32 101)
  unreachable
}
"#,
            );
        }

        if self.used_type_fail {
            emit_cstr_global(
                out,
                "@.err.type",
                "archx runtime panic: TypeError: %s\n",
            );
            out.push_str(
                r#"
define private void @archx_type_fail(ptr %msg) cold noreturn nounwind {
entry:
  %c = call i32 (ptr, ...) @printf(ptr @.err.type, ptr %msg)
  call void @exit(i32 101)
  unreachable
}
"#,
            );
        }

        // `emit_dict_runtime` / `emit_slice_runtime` / `emit_any_runtime` already ran inside
        // `collect_helper_references` (buffered into `helper_preamble`) so the reference scan could
        // see them; here we only emit the error helpers and shared globals that gates consult.

        if self.used_any_rt || self.used_array_print {
            emit_cstr_global(out, "@.fmt.lbrace", "{");
            emit_cstr_global(out, "@.fmt.rbrace", "}");
            emit_cstr_global(out, "@.fmt.setempty", "set()");
            emit_cstr_global(out, "@.fmt.colon", ": ");
            emit_cstr_global(out, "@.fmt.nl", "\n");
        }

        if self.used_dict_rt {
            out.push_str(
                "declare i32 @llvm.cttz.i32(i32, i1 immarg) nounwind readnone speculatable\n",
            );
        }
    }

    pub(super) fn emit_dict_runtime(&self, out: &mut String) {
        // AX-020: the hash functions and dict infrastructure are emitted iff the module actually
        // references them (directly from a body or transitively through a gated helper); the
        // fixpoint in `collect_helper_references` makes that set exact.
        if self.referenced_helpers.contains("archx_hash_i64") {
            out.push_str(
                r#"
define private fastcc i64 @archx_hash_i64(i64 %k) alwaysinline nounwind {
entry:
  %s1 = lshr i64 %k, 30
  %x1 = xor i64 %k, %s1
  %m1 = mul i64 %x1, -4658895280553007687
  %s2 = lshr i64 %m1, 27
  %x2 = xor i64 %m1, %s2
  %m2 = mul i64 %x2, -7723592293110705685
  %s3 = lshr i64 %m2, 31
  %x3 = xor i64 %m2, %s3
  ret i64 %x3
}
"#,
            );
        }
        if self.referenced_helpers.contains("archx_hash_str") {
            out.push_str(
                r#"
define private fastcc i64 @archx_hash_str(%ArchxStr %s) alwaysinline nounwind {
entry:
  %w0 = extractvalue %ArchxStr %s, 0
  %w1 = extractvalue %ArchxStr %s, 1
  %len = and i64 %w0, 4294967295
  %short = icmp ule i64 %len, 12
  br i1 %short, label %sso_hash, label %long_hash
sso_hash:
  %p0_raw = lshr i64 %w0, 32
  %le4 = icmp ule i64 %len, 4
  br i1 %le4, label %sso_le4, label %sso_gt4
sso_le4:
  %sh0 = shl i64 %len, 3
  %m0_a = shl i64 1, %sh0
  %m0 = sub i64 %m0_a, 1
  %p0_4 = and i64 %p0_raw, %m0
  br label %sso_mix
sso_gt4:
  %eq12 = icmp eq i64 %len, 12
  br i1 %eq12, label %sso_12, label %sso_mid
sso_12:
  br label %sso_mix
sso_mid:
  %rem = sub i64 %len, 4
  %sh1 = shl i64 %rem, 3
  %m1_a = shl i64 1, %sh1
  %m1 = sub i64 %m1_a, 1
  %p1_m = and i64 %w1, %m1
  br label %sso_mix
sso_mix:
  %p0 = phi i64 [ %p0_4, %sso_le4 ], [ %p0_raw, %sso_12 ], [ %p0_raw, %sso_mid ]
  %p1 = phi i64 [ 0, %sso_le4 ], [ %w1, %sso_12 ], [ %p1_m, %sso_mid ]
  %a0 = mul i64 %p0, -7046029254386353131
  %a1 = mul i64 %p1, -4417276706812531889
  %ax = xor i64 %a0, %a1
  %al = xor i64 %ax, %len
  %res_sso = call fastcc i64 @archx_hash_i64(i64 %al)
  ret i64 %res_sso

long_hash:
  %raw = and i64 %w1, -4
  %ptr = inttoptr i64 %raw to ptr
  %seed = mul i64 %len, -7046029254386353131
  br label %l_cond
l_cond:
  %idx = phi i64 [ 0, %long_hash ], [ %idx_next, %l_body ]
  %acc = phi i64 [ %seed, %long_hash ], [ %acc_next, %l_body ]
  %rem_l = sub i64 %len, %idx
  %ge8 = icmp sge i64 %rem_l, 8
  br i1 %ge8, label %l_body, label %l_tail_cond
l_body:
  %lp = getelementptr inbounds i8, ptr %ptr, i64 %idx
  %lane = load i64, ptr %lp, align 1
  %lm = mul i64 %lane, -4417276706812531889
  %lx = xor i64 %acc, %lm
  %lr = call fastcc i64 @archx_hash_i64(i64 %lx)
  %acc_next = add i64 %lr, %idx
  %idx_next = add i64 %idx, 8
  br label %l_cond
l_tail_cond:
  %ti = phi i64 [ %idx, %l_cond ], [ %ti_next, %l_tail_body ]
  %tacc = phi i64 [ %acc, %l_cond ], [ %tacc_next, %l_tail_body ]
  %tmore = icmp slt i64 %ti, %len
  br i1 %tmore, label %l_tail_body, label %l_done
l_tail_body:
  %tp = getelementptr inbounds i8, ptr %ptr, i64 %ti
  %tb = load i8, ptr %tp, align 1
  %tz = zext i8 %tb to i64
  %tx = xor i64 %tacc, %tz
  %tacc_next = mul i64 %tx, 1099511628211
  %ti_next = add i64 %ti, 1
  br label %l_tail_cond
l_done:
  %res_l = call fastcc i64 @archx_hash_i64(i64 %tacc)
  ret i64 %res_l
}
"#,
            );
        }
        if self.referenced_helpers.contains("archx_dict_set_ctrl") {
            out.push_str(
                r#"
define private fastcc void @archx_dict_set_ctrl(ptr %ctrl, i64 %scap, i64 %slot, i8 %val) alwaysinline nounwind {
entry:
  %p = getelementptr inbounds i8, ptr %ctrl, i64 %slot
  store i8 %val, ptr %p, align 1
  %mir = icmp ult i64 %slot, 16
  br i1 %mir, label %do_mir, label %done
do_mir:
  %moff = add i64 %scap, %slot
  %mp = getelementptr inbounds i8, ptr %ctrl, i64 %moff
  store i8 %val, ptr %mp, align 1
  br label %done
done:
  ret void
}
"#,
            );
        }

        // `@archx_dict_new(i64 %meta, ptr %reg) -> i64`
        if self.referenced_helpers.contains("archx_dict_new") {
            out.push_str(
            r#"
define private fastcc i64 @archx_dict_new(i64 %meta, ptr %reg) {
entry:
"#,
        );
        if self.used_region {
            out.push_str(
                r#"  %is_reg = icmp ne ptr %reg, null
  br i1 %is_reg, label %alloc_reg, label %alloc_heap
alloc_reg:
  %rp = call fastcc nonnull align 16 ptr @archx_region_alloc(ptr %reg, i64 64)
  call void @llvm.memset.p0.i64(ptr nonnull align 16 %rp, i8 0, i64 64, i1 false)
  %r_reg_gep = getelementptr inbounds %ArchxDictHdr, ptr %rp, i32 0, i32 3
  store ptr %reg, ptr %r_reg_gep, align 8
  %r_meta_gep = getelementptr inbounds %ArchxDictHdr, ptr %rp, i32 0, i32 7
  store i64 %meta, ptr %r_meta_gep, align 8
  %rpi = ptrtoint ptr %rp to i64
  %rtag = or i64 %rpi, 2
  ret i64 %rtag
alloc_heap:
"#,
            );
        }
        out.push_str(
            r#"  %hp = call noalias align 16 ptr @calloc(i64 1, i64 64)
  %hnull = icmp eq ptr %hp, null
  br i1 %hnull, label %oom, label %ok
oom:
  call void @archx_oom_fail()
  unreachable
ok:
  %h_meta_gep = getelementptr inbounds %ArchxDictHdr, ptr %hp, i32 0, i32 7
  store i64 %meta, ptr %h_meta_gep, align 8
  %hpi = ptrtoint ptr %hp to i64
  %htag = or i64 %hpi, 1
  ret i64 %htag
}
"#,
            );
        }

        // `@archx_dict_key_hash_at`
        if self.referenced_helpers.contains("archx_dict_key_hash_at") {
            out.push_str(
            r#"
define private fastcc i64 @archx_dict_key_hash_at(ptr %keys, i64 %idx, i64 %kind) {
entry:
  %is0 = icmp eq i64 %kind, 0
  br i1 %is0, label %k_i64, label %chk1
k_i64:
  %pi = getelementptr inbounds i64, ptr %keys, i64 %idx
  %vi = load i64, ptr %pi, align 8
  %hi = call fastcc i64 @archx_hash_i64(i64 %vi)
  ret i64 %hi
chk1:
"#,
        );
        if self.used_bigint {
            out.push_str(
                r#"  %is3 = icmp eq i64 %kind, 3
  br i1 %is3, label %k_big, label %chk_rest
chk_rest:
"#,
            );
        }
        if self.used_any_rt {
            out.push_str(
                r#"  %is1 = icmp eq i64 %kind, 1
  br i1 %is1, label %k_str, label %k_any
k_any:
  %pa = getelementptr inbounds %ArchxAny, ptr %keys, i64 %idx
  %va = load %ArchxAny, ptr %pa, align 8
  %ha = call fastcc i64 @archx_any_hash(%ArchxAny %va)
  ret i64 %ha
"#,
            );
        } else {
            out.push_str("  br label %k_str\n");
        }
        out.push_str(
            r#"k_str:
  %ps = getelementptr inbounds %ArchxStr, ptr %keys, i64 %idx
  %vs = load %ArchxStr, ptr %ps, align 8
  %hs = call fastcc i64 @archx_hash_str(%ArchxStr %vs)
  ret i64 %hs
"#,
        );
        if self.used_bigint {
            out.push_str(
                r#"k_big:
  %pb = getelementptr inbounds %ArchxBig, ptr %keys, i64 %idx
  %vb = load %ArchxBig, ptr %pb, align 8
  %hb = call fastcc i64 @archx_bigint_hash(%ArchxBig %vb)
  ret i64 %hb
"#,
            );
        }
        out.push_str("}\n");
    }

        // `@archx_dict_grow(ptr %hdr)`
        if self.referenced_helpers.contains("archx_dict_grow") {
            out.push_str(
            r#"
define private fastcc void @archx_dict_grow(ptr %hdr) noinline {
entry:
  %len_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 0
  %used_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 1
  %mask_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 2
  %reg_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 3
  %ctrl_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 4
  %keys_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 5
  %vals_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 6
  %meta_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 7

  %len = load i64, ptr %len_p, align 8
  %old_mask = load i64, ptr %mask_p, align 8
  %reg = load ptr, ptr %reg_p, align 8
  %old_ctrl = load ptr, ptr %ctrl_p, align 8
  %old_keys = load ptr, ptr %keys_p, align 8
  %old_vals = load ptr, ptr %vals_p, align 8
  %meta = load i64, ptr %meta_p, align 8

  %kind = and i64 %meta, 255
  %ksz_sh = lshr i64 %meta, 8
  %ksz = and i64 %ksz_sh, 16777215
  %vsz = lshr i64 %meta, 32

  %uninit = icmp eq ptr %old_ctrl, null
  %old_scap = add i64 %old_mask, 1
  %dbl_scap = shl i64 %old_scap, 1
  %new_scap = select i1 %uninit, i64 16, i64 %dbl_scap
  %new_mask = sub i64 %new_scap, 1
  %sc7 = mul i64 %new_scap, 7
  %new_dcap = lshr i64 %sc7, 3

  %c_mul = mul i64 %new_scap, 5
  %ctrl_bytes = add i64 %c_mul, 16
  %ctrl_init_len = add i64 %new_scap, 16
  %k_bytes = mul i64 %new_dcap, %ksz
  %v_bytes = mul i64 %new_dcap, %vsz
  %has_vals = icmp ugt i64 %vsz, 0
"#,
        );
        if self.used_region {
            out.push_str(
                r#"  %in_reg = icmp ne ptr %reg, null
  br i1 %in_reg, label %grow_reg, label %grow_heap
grow_reg:
  %rc = call fastcc nonnull align 16 ptr @archx_region_alloc(ptr %reg, i64 %ctrl_bytes)
  %rk = call fastcc nonnull align 16 ptr @archx_region_alloc(ptr %reg, i64 %k_bytes)
  %has_old_k = icmp sgt i64 %len, 0
  br i1 %has_old_k, label %rk_copy, label %rk_done
rk_copy:
  %old_kb = mul i64 %len, %ksz
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 8 %rk, ptr nonnull align 8 %old_keys, i64 %old_kb, i1 false)
  br label %rk_done
rk_done:
  br i1 %has_vals, label %rv_alloc, label %rv_null
rv_alloc:
  %rv = call fastcc nonnull align 16 ptr @archx_region_alloc(ptr %reg, i64 %v_bytes)
  br i1 %has_old_k, label %rv_copy, label %rv_set
rv_copy:
  %old_vb = mul i64 %len, %vsz
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %rv, ptr nonnull align 1 %old_vals, i64 %old_vb, i1 false)
  br label %rv_set
rv_set:
  br label %alloc_done
rv_null:
  br label %alloc_done
grow_heap:
"#,
            );
        } else {
            out.push_str("  br label %grow_heap\ngrow_heap:\n");
        }
        out.push_str(
            r#"  %hc = call noalias align 16 ptr @malloc(i64 %ctrl_bytes)
  %hc_null = icmp eq ptr %hc, null
  br i1 %hc_null, label %oom, label %hk_do
hk_do:
  %hk = call ptr @realloc(ptr %old_keys, i64 %k_bytes)
  %hk_null = icmp eq ptr %hk, null
  br i1 %hk_null, label %oom, label %hv_chk
hv_chk:
  br i1 %has_vals, label %hv_do, label %hv_skip
hv_do:
  %hv = call ptr @realloc(ptr %old_vals, i64 %v_bytes)
  %hv_null = icmp eq ptr %hv, null
  br i1 %hv_null, label %oom, label %hfree_old
hv_skip:
  br label %hfree_old
hfree_old:
  %hv_phi = phi ptr [ %hv, %hv_do ], [ null, %hv_skip ]
  call void @free(ptr %old_ctrl)
  br label %alloc_done
oom:
  call void @archx_oom_fail()
  unreachable
alloc_done:
"#,
        );
        if self.used_region {
            out.push_str(
                r#"  %new_ctrl = phi ptr [ %rc, %rv_set ], [ %rc, %rv_null ], [ %hc, %hfree_old ]
  %new_keys = phi ptr [ %rk, %rv_set ], [ %rk, %rv_null ], [ %hk, %hfree_old ]
  %new_vals = phi ptr [ %rv, %rv_set ], [ null, %rv_null ], [ %hv_phi, %hfree_old ]
"#,
            );
        } else {
            out.push_str(
                r#"  %new_ctrl = phi ptr [ %hc, %hfree_old ]
  %new_keys = phi ptr [ %hk, %hfree_old ]
  %new_vals = phi ptr [ %hv_phi, %hfree_old ]
"#,
            );
        }
        out.push_str(
            r#"  call void @llvm.memset.p0.i64(ptr nonnull align 1 %new_ctrl, i8 -128, i64 %ctrl_init_len, i1 false)
  %idx_base = getelementptr inbounds i8, ptr %new_ctrl, i64 %ctrl_init_len
  br label %rehash_cond
rehash_cond:
  %i = phi i64 [ 0, %alloc_done ], [ %i_next, %rehash_put ]
  %more = icmp slt i64 %i, %len
  br i1 %more, label %rehash_item, label %rehash_done
rehash_item:
  %h = call fastcc i64 @archx_dict_key_hash_at(ptr %new_keys, i64 %i, i64 %kind)
  %h2_64 = lshr i64 %h, 57
  %h2 = trunc i64 %h2_64 to i8
  %pos0 = and i64 %h, %new_mask
  br label %rprobe
rprobe:
  %pos = phi i64 [ %pos0, %rehash_item ], [ %pos_next, %rprobe_next ]
  %step = phi i64 [ 0, %rehash_item ], [ %step_next, %rprobe_next ]
  %gp = getelementptr inbounds i8, ptr %new_ctrl, i64 %pos
  %grp = load <16 x i8>, ptr %gp, align 1
  %ecmp = icmp eq <16 x i8> %grp, <i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128>
  %ebits = bitcast <16 x i1> %ecmp to i16
  %emask = zext i16 %ebits to i32
  %has_e = icmp ne i32 %emask, 0
  br i1 %has_e, label %rehash_put, label %rprobe_next
rprobe_next:
  %step_next = add i64 %step, 16
  %padd = add i64 %pos, %step_next
  %pos_next = and i64 %padd, %new_mask
  br label %rprobe
rehash_put:
  %tz = call i32 @llvm.cttz.i32(i32 %emask, i1 true)
  %tz64 = zext i32 %tz to i64
  %s_add = add i64 %pos, %tz64
  %slot = and i64 %s_add, %new_mask
  call fastcc void @archx_dict_set_ctrl(ptr %new_ctrl, i64 %new_scap, i64 %slot, i8 %h2)
  %ip = getelementptr inbounds i32, ptr %idx_base, i64 %slot
  %i32v = trunc i64 %i to i32
  store i32 %i32v, ptr %ip, align 4
  %i_next = add nuw nsw i64 %i, 1 ; archx.proof kind=loop-bound value=%i_next site=runtime detail=dict rehash loop index i < dense length; live container lengths <= MAX_ARRAY_LEN (2^47)
  br label %rehash_cond
rehash_done:
  store i64 %len, ptr %used_p, align 8
  store i64 %new_mask, ptr %mask_p, align 8
  store ptr %new_ctrl, ptr %ctrl_p, align 8
  store ptr %new_keys, ptr %keys_p, align 8
  store ptr %new_vals, ptr %vals_p, align 8
  ret void
}
"#,
            );
        }

        // Emit specialized `<16 x i8>` SIMD probes for exactly the (key type, operation) pairs the
        // module uses (AX-020): an str-insert-only module never carries the i64 probe or a lookup
        // wrapper. The `any` family stays wholesale: `used_any_rt` means the module is already dynamic.
        self.emit_dict_typed_family(
            out,
            "i64",
            "i64",
            0,
            self.used_dict_i64_lookup || self.used_dict_i64_find,
            self.used_dict_i64_lookup,
            self.used_dict_i64_upsert,
        );
        self.emit_dict_typed_family(
            out,
            "str",
            "%ArchxStr",
            1,
            self.used_dict_str_lookup || self.used_dict_str_find,
            self.used_dict_str_lookup,
            self.used_dict_str_upsert,
        );
        if self.used_any_rt {
            let want_find = self.referenced_helpers.contains("archx_dict_find_any");
            let want_lookup = self.referenced_helpers.contains("archx_dict_lookup_any")
                || self.referenced_helpers.contains("archx_any_get_idx")
                || self.referenced_helpers.contains("archx_any_in")
                || self.referenced_helpers.contains("archx_any_eq");
            let want_upsert = self.referenced_helpers.contains("archx_dict_upsert_any")
                || self.referenced_helpers.contains("archx_any_set_idx");
            self.emit_dict_typed_family(out, "any", "%ArchxAny", 2, want_find, want_lookup, want_upsert);
        }
        if self.used_bigint {
            // AX-027: arbitrary-precision keys (`%ArchxBig` storage, meta kind 3).
            let want_find = self.referenced_helpers.contains("archx_dict_find_big");
            let want_lookup = self.referenced_helpers.contains("archx_dict_lookup_big");
            let want_upsert = self.referenced_helpers.contains("archx_dict_upsert_big");
            self.emit_dict_typed_family(out, "big", "%ArchxBig", 3, want_find, want_lookup, want_upsert);
        }

        // AX-066: compat preserves insertion order on deletion by compacting the dense arrays
        // (shifting later entries left and decrementing the sparse-index entries that moved).
        // This keeps every iterator/serializer's `0..len` dense-order assumption true and matches
        // CPython's dict/set order semantics. Native keeps the O(1) swap-remove: the resulting
        // order is deterministic (last entry fills the hole) and documented as a native contract.
        if self.used_dict_erase || self.referenced_helpers.contains("archx_dict_erase_slot") {
            if crate::dialect_rules::value(
            crate::dialect_rules::Rule::DeletionOrder,
            self.dialect,
        ) == crate::dialect_rules::RuleValue::InsertionOrder
        {
                out.push_str(
                r#"
define private fastcc void @archx_dict_erase_slot(ptr %hdr, i64 %sparse_slot) {
entry:
  %len_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 0
  %mask_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 2
  %ctrl_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 4
  %keys_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 5
  %vals_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 6
  %meta_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 7

  %len = load i64, ptr %len_p, align 8
  %mask = load i64, ptr %mask_p, align 8
  %ctrl = load ptr, ptr %ctrl_p, align 8
  %keys = load ptr, ptr %keys_p, align 8
  %vals = load ptr, ptr %vals_p, align 8
  %meta = load i64, ptr %meta_p, align 8

  %scap = add i64 %mask, 1
  %c_init = add i64 %scap, 16
  %idx_base = getelementptr inbounds i8, ptr %ctrl, i64 %c_init
  %sp_ip = getelementptr inbounds i32, ptr %idx_base, i64 %sparse_slot
  %d_idx32 = load i32, ptr %sp_ip, align 4
  %d_idx = zext i32 %d_idx32 to i64

  call fastcc void @archx_dict_set_ctrl(ptr %ctrl, i64 %scap, i64 %sparse_slot, i8 -2)
  %last = sub i64 %len, 1
  store i64 %last, ptr %len_p, align 8
  %need_shift = icmp slt i64 %d_idx, %last
  br i1 %need_shift, label %do_shift, label %done
do_shift:
  %kind = and i64 %meta, 255
  %ksz_sh = lshr i64 %meta, 8
  %ksz = and i64 %ksz_sh, 16777215
  %vsz = lshr i64 %meta, 32
  %count = sub i64 %last, %d_idx

  ; Shift keys[d_idx+1 .. last] left by one slot (ranges overlap: memmove).
  %k_bytes = mul i64 %count, %ksz
  %k_off_d = mul i64 %d_idx, %ksz
  %k_off_next = add i64 %k_off_d, %ksz
  %k_dst = getelementptr inbounds i8, ptr %keys, i64 %k_off_d
  %k_src = getelementptr inbounds i8, ptr %keys, i64 %k_off_next
  call void @llvm.memmove.p0.p0.i64(ptr align 1 %k_dst, ptr align 1 %k_src, i64 %k_bytes, i1 false)

  %has_v = icmp ugt i64 %vsz, 0
  br i1 %has_v, label %shift_v, label %fix_sparse
shift_v:
  %v_bytes = mul i64 %count, %vsz
  %v_off_d = mul i64 %d_idx, %vsz
  %v_off_next = add i64 %v_off_d, %vsz
  %v_dst = getelementptr inbounds i8, ptr %vals, i64 %v_off_d
  %v_src = getelementptr inbounds i8, ptr %vals, i64 %v_off_next
  call void @llvm.memmove.p0.p0.i64(ptr align 1 %v_dst, ptr align 1 %v_src, i64 %v_bytes, i1 false)
  br label %fix_sparse
fix_sparse:
  br label %fix_loop
fix_loop:
  %si = phi i64 [ 0, %fix_sparse ], [ %si_next, %fix_next ]
  %s_more = icmp slt i64 %si, %scap
  br i1 %s_more, label %fix_body, label %done
fix_body:
  %sc = getelementptr inbounds i8, ptr %ctrl, i64 %si
  %cb = load i8, ptr %sc, align 1
  ; Live control bytes hold the 7-bit top hash (0..127); empty=-128, tombstone=-2 are negative.
  %is_live = icmp sge i8 %cb, 0
  br i1 %is_live, label %fix_live, label %fix_next
fix_live:
  %sidxp = getelementptr inbounds i32, ptr %idx_base, i64 %si
  %sidx32 = load i32, ptr %sidxp, align 4
  %sidx = zext i32 %sidx32 to i64
  %moved = icmp sgt i64 %sidx, %d_idx
  br i1 %moved, label %fix_dec, label %fix_next
fix_dec:
  %sidx_dec = sub i64 %sidx, 1
  %sidx_dec32 = trunc i64 %sidx_dec to i32
  store i32 %sidx_dec32, ptr %sidxp, align 4
  br label %fix_next
fix_next:
  %si_next = add i64 %si, 1
  br label %fix_loop
done:
  ret void
}
"#,
                );
            } else {
                out.push_str(
            r#"
define private fastcc void @archx_dict_erase_slot(ptr %hdr, i64 %sparse_slot) {
entry:
  %len_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 0
  %mask_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 2
  %ctrl_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 4
  %keys_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 5
  %vals_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 6
  %meta_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 7

  %len = load i64, ptr %len_p, align 8
  %mask = load i64, ptr %mask_p, align 8
  %ctrl = load ptr, ptr %ctrl_p, align 8
  %keys = load ptr, ptr %keys_p, align 8
  %vals = load ptr, ptr %vals_p, align 8
  %meta = load i64, ptr %meta_p, align 8

  %scap = add i64 %mask, 1
  %c_init = add i64 %scap, 16
  %idx_base = getelementptr inbounds i8, ptr %ctrl, i64 %c_init
  %sp_ip = getelementptr inbounds i32, ptr %idx_base, i64 %sparse_slot
  %d_idx32 = load i32, ptr %sp_ip, align 4
  %d_idx = zext i32 %d_idx32 to i64

  call fastcc void @archx_dict_set_ctrl(ptr %ctrl, i64 %scap, i64 %sparse_slot, i8 -2)
  %last = sub i64 %len, 1
  store i64 %last, ptr %len_p, align 8
  %need_swap = icmp slt i64 %d_idx, %last
  br i1 %need_swap, label %do_swap, label %done
do_swap:
  %kind = and i64 %meta, 255
  %ksz_sh = lshr i64 %meta, 8
  %ksz = and i64 %ksz_sh, 16777215
  %vsz = lshr i64 %meta, 32

  %kd_off = mul i64 %d_idx, %ksz
  %kl_off = mul i64 %last, %ksz
  %kd_p = getelementptr inbounds i8, ptr %keys, i64 %kd_off
  %kl_p = getelementptr inbounds i8, ptr %keys, i64 %kl_off
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %kd_p, ptr nonnull align 1 %kl_p, i64 %ksz, i1 false)

  %has_v = icmp ugt i64 %vsz, 0
  br i1 %has_v, label %swap_v, label %fix_sparse
swap_v:
  %vd_off = mul i64 %d_idx, %vsz
  %vl_off = mul i64 %last, %vsz
  %vd_p = getelementptr inbounds i8, ptr %vals, i64 %vd_off
  %vl_p = getelementptr inbounds i8, ptr %vals, i64 %vl_off
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %vd_p, ptr nonnull align 1 %vl_p, i64 %vsz, i1 false)
  br label %fix_sparse
fix_sparse:
  %h = call fastcc i64 @archx_dict_key_hash_at(ptr %keys, i64 %d_idx, i64 %kind)
  %h2_64 = lshr i64 %h, 57
  %h2 = trunc i64 %h2_64 to i8
  %h2_ins = insertelement <16 x i8> poison, i8 %h2, i32 0
  %h2_vec = shufflevector <16 x i8> %h2_ins, <16 x i8> poison, <16 x i32> zeroinitializer
  %last32 = trunc i64 %last to i32
  %pos0 = and i64 %h, %mask
  br label %fprobe
fprobe:
  %pos = phi i64 [ %pos0, %fix_sparse ], [ %pos_next, %fnext_grp ]
  %step = phi i64 [ 0, %fix_sparse ], [ %step_next, %fnext_grp ]
  %gp = getelementptr inbounds i8, ptr %ctrl, i64 %pos
  %grp = load <16 x i8>, ptr %gp, align 1
  %mcmp = icmp eq <16 x i8> %grp, %h2_vec
  %mbits = bitcast <16 x i1> %mcmp to i16
  %mmask0 = zext i16 %mbits to i32
  br label %fbit
fbit:
  %mmask = phi i32 [ %mmask0, %fprobe ], [ %mmask_next, %fbit_cont ]
  %has_m = icmp ne i32 %mmask, 0
  br i1 %has_m, label %fchk, label %fnext_grp
fchk:
  %tz = call i32 @llvm.cttz.i32(i32 %mmask, i1 true)
  %tz64 = zext i32 %tz to i64
  %s_add = add i64 %pos, %tz64
  %cand = and i64 %s_add, %mask
  %cip = getelementptr inbounds i32, ptr %idx_base, i64 %cand
  %cv = load i32, ptr %cip, align 4
  %hit = icmp eq i32 %cv, %last32
  br i1 %hit, label %fupdate, label %fbit_cont
fbit_cont:
  %mm1 = sub i32 %mmask, 1
  %mmask_next = and i32 %mmask, %mm1
  br label %fbit
fnext_grp:
  %step_next = add i64 %step, 16
  %padd = add i64 %pos, %step_next
  %pos_next = and i64 %padd, %mask
  br label %fprobe
fupdate:
  store i32 %d_idx32, ptr %cip, align 4
  br label %done
done:
  ret void
}
"#,
                );
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn emit_dict_typed_family(
        &self,
        out: &mut String,
        suffix: &str,
        key_ir: &str,
        kind: u8,
        need_find: bool,
        need_lookup: bool,
        need_upsert: bool,
    ) {
        if !need_find && !need_lookup && !need_upsert {
            // find_h is the shared probe: with no operation it has no caller (AX-020).
            return;
        }
        let hash_call = match kind {
            0 => "call fastcc i64 @archx_hash_i64(i64 %key)",
            1 => "call fastcc i64 @archx_hash_str(%ArchxStr %key)",
            3 => "call fastcc i64 @archx_bigint_hash(%ArchxBig %key)",
            _ => "call fastcc i64 @archx_any_hash(%ArchxAny %key)",
        };
        let eq_cmp = match kind {
            0 => "icmp eq i64 %cand_k, %key",
            1 => "call fastcc i1 @archx_str_eq(%ArchxStr %cand_k, %ArchxStr %key)",
            3 => "call fastcc i1 @archx_bigint_eq(%ArchxBig %cand_k, %ArchxBig %key)",
            _ => "call fastcc i1 @archx_any_eq(%ArchxAny %cand_k, %ArchxAny %key)",
        };
        let clone_new_key = match kind {
            0 => "%stored_k = add i64 %key, 0".to_string(),
            1 => "%stored_k = call fastcc %ArchxStr @archx_str_clone(%ArchxStr %key)".to_string(),
            3 => "%stored_k = call fastcc %ArchxBig @archx_bigint_clone(%ArchxBig %key)"
                .to_string(),
            _ => "%stored_k = call fastcc %ArchxAny @archx_any_clone(%ArchxAny %key)".to_string(),
        };
        let inline_attr = if kind != 2 && kind != 3 { "alwaysinline " } else { "" };

        use std::fmt::Write as _;
        // Per-op emission (AX-020): find_h is the shared probe; find wraps it for membership;
        // lookup wraps find; upsert is standalone apart from the probe.
        let _ = write!(
            out,
            r#"
define private fastcc {{ i64, i64 }} @archx_dict_find_h_{suffix}(i64 %d, {key_ir} %key, i64 %h) {inline_attr}{{
entry:
  %raw = and i64 %d, -4
  %is_z = icmp eq i64 %raw, 0
  br i1 %is_z, label %not_found_empty, label %chk_ctrl
chk_ctrl:
  %hdr = inttoptr i64 %raw to ptr
  %ctrl_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 4
  %ctrl = load ptr, ptr %ctrl_p, align 8
  %c_null = icmp eq ptr %ctrl, null
  br i1 %c_null, label %not_found_empty, label %do_probe
do_probe:
  %mask_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 2
  %keys_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 5
  %mask = load i64, ptr %mask_p, align 8
  %keys = load ptr, ptr %keys_p, align 8
  %scap = add i64 %mask, 1
  %c_init = add i64 %scap, 16
  %idx_base = getelementptr inbounds i8, ptr %ctrl, i64 %c_init
  %h2_64 = lshr i64 %h, 57
  %h2 = trunc i64 %h2_64 to i8
  %h2_ins = insertelement <16 x i8> poison, i8 %h2, i32 0
  %h2_vec = shufflevector <16 x i8> %h2_ins, <16 x i8> poison, <16 x i32> zeroinitializer
  %pos0 = and i64 %h, %mask
  br label %probe
probe:
  %pos = phi i64 [ %pos0, %do_probe ], [ %pos_next, %next_grp ]
  %step = phi i64 [ 0, %do_probe ], [ %step_next, %next_grp ]
  %avail = phi i64 [ -1, %do_probe ], [ %avail_cur, %next_grp ]
  %gp = getelementptr inbounds i8, ptr %ctrl, i64 %pos
  %grp = load <16 x i8>, ptr %gp, align 1
  %mcmp = icmp eq <16 x i8> %grp, %h2_vec
  %mbits = bitcast <16 x i1> %mcmp to i16
  %mmask0 = zext i16 %mbits to i32
  br label %mbit
mbit:
  %mmask = phi i32 [ %mmask0, %probe ], [ %mmask_next, %mbit_cont ]
  %has_m = icmp ne i32 %mmask, 0
  br i1 %has_m, label %chk_key, label %chk_empty
chk_key:
  %tz = call i32 @llvm.cttz.i32(i32 %mmask, i1 true)
  %tz64 = zext i32 %tz to i64
  %s_add = add i64 %pos, %tz64
  %slot = and i64 %s_add, %mask
  %ip = getelementptr inbounds i32, ptr %idx_base, i64 %slot
  %didx32 = load i32, ptr %ip, align 4
  %didx = zext i32 %didx32 to i64
  %kp = getelementptr inbounds {key_ir}, ptr %keys, i64 %didx
  %cand_k = load {key_ir}, ptr %kp, align 8
  %eq = {eq_cmp}
  br i1 %eq, label %found, label %mbit_cont
mbit_cont:
  %mm1 = sub i32 %mmask, 1
  %mmask_next = and i32 %mmask, %mm1
  br label %mbit
chk_empty:
  %need_a = icmp slt i64 %avail, 0
  br i1 %need_a, label %find_a, label %after_a
find_a:
  %acmp = icmp slt <16 x i8> %grp, zeroinitializer
  %abits16 = bitcast <16 x i1> %acmp to i16
  %amask0 = zext i16 %abits16 to i32
  %has_a0 = icmp ne i32 %amask0, 0
  br i1 %has_a0, label %set_a, label %after_a
set_a:
  %atz = call i32 @llvm.cttz.i32(i32 %amask0, i1 true)
  %atz64 = zext i32 %atz to i64
  %as_add = add i64 %pos, %atz64
  %aslot = and i64 %as_add, %mask
  br label %after_a
after_a:
  %avail_cur = phi i64 [ %avail, %chk_empty ], [ -1, %find_a ], [ %aslot, %set_a ]
  %ecmp = icmp eq <16 x i8> %grp, <i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128>
  %ebits = bitcast <16 x i1> %ecmp to i16
  %has_e = icmp ne i16 %ebits, 0
  br i1 %has_e, label %not_found_avail, label %next_grp
next_grp:
  %step_next = add i64 %step, 16
  %padd = add i64 %pos, %step_next
  %pos_next = and i64 %padd, %mask
  br label %probe
found:
  %f0 = insertvalue {{ i64, i64 }} poison, i64 %didx, 0
  %f1 = insertvalue {{ i64, i64 }} %f0, i64 %slot, 1
  ret {{ i64, i64 }} %f1
not_found_avail:
  %nf0 = insertvalue {{ i64, i64 }} poison, i64 -1, 0
  %nf1 = insertvalue {{ i64, i64 }} %nf0, i64 %avail_cur, 1
  ret {{ i64, i64 }} %nf1
not_found_empty:
  ret {{ i64, i64 }} {{ i64 -1, i64 -1 }}
}}

"#
        );
        if need_find {
            let _ = write!(
                out,
                r#"define private fastcc {{ i64, i64 }} @archx_dict_find_{suffix}(i64 %d, {key_ir} %key) {inline_attr}{{
entry:
  %h = {hash_call}
  %res = call fastcc {{ i64, i64 }} @archx_dict_find_h_{suffix}(i64 %d, {key_ir} %key, i64 %h)
  ret {{ i64, i64 }} %res
}}

"#
            );
        }
        if need_lookup {
            let _ = write!(
                out,
                r#"define private fastcc i64 @archx_dict_lookup_{suffix}(i64 %d, {key_ir} %key) {inline_attr}{{
entry:
  %pair = call fastcc {{ i64, i64 }} @archx_dict_find_{suffix}(i64 %d, {key_ir} %key)
  %didx = extractvalue {{ i64, i64 }} %pair, 0
  ret i64 %didx
}}

"#
            );
        }
        if need_upsert {
            let _ = write!(
                out,
                r#"define private fastcc {{ i64, i1 }} @archx_dict_upsert_{suffix}(i64 %d, {key_ir} %key) {{
entry:
  %h = {hash_call}
  %raw = and i64 %d, -4
  %hdr = inttoptr i64 %raw to ptr
  %ctrl_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 4
  %ctrl0 = load ptr, ptr %ctrl_p, align 8
  %uninit = icmp eq ptr %ctrl0, null
  br i1 %uninit, label %do_grow0, label %chk_probe_existing
do_grow0:
  call fastcc void @archx_dict_grow(ptr %hdr)
  br label %probe_insert_init
chk_probe_existing:
  %found_pair = call fastcc {{ i64, i64 }} @archx_dict_find_h_{suffix}(i64 %d, {key_ir} %key, i64 %h)
  %found_idx = extractvalue {{ i64, i64 }} %found_pair, 0
  %avail_slot = extractvalue {{ i64, i64 }} %found_pair, 1
  %exists = icmp sge i64 %found_idx, 0
  br i1 %exists, label %ret_existing, label %chk_cap
ret_existing:
  %re0 = insertvalue {{ i64, i1 }} poison, i64 %found_idx, 0
  %re1 = insertvalue {{ i64, i1 }} %re0, i1 true, 1
  ret {{ i64, i1 }} %re1
chk_cap:
  %used_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 1
  %mask_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 2
  %used0 = load i64, ptr %used_p, align 8
  %mask0 = load i64, ptr %mask_p, align 8
  %scap0 = add i64 %mask0, 1
  %u1 = add i64 %used0, 1
  %lhs = shl i64 %u1, 3
  %rhs = mul i64 %scap0, 7
  %full = icmp sgt i64 %lhs, %rhs
  br i1 %full, label %do_grow1, label %fast_insert_prep
fast_insert_prep:
  %len_pf = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 0
  %used_pf = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 1
  %keys_pf = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 5
  %keys_f = load ptr, ptr %keys_pf, align 8
  %c_init_f = add i64 %scap0, 16
  %idx_base_f = getelementptr inbounds i8, ptr %ctrl0, i64 %c_init_f
  %h2_64_f = lshr i64 %h, 57
  %h2_f = trunc i64 %h2_64_f to i8
  br label %iput_commit
do_grow1:
  call fastcc void @archx_dict_grow(ptr %hdr)
  br label %probe_insert_init
probe_insert_init:
  %len_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 0
  %used_p2 = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 1
  %mask_p2 = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 2
  %keys_p2 = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 5
  %ctrl = load ptr, ptr %ctrl_p, align 8
  %mask = load i64, ptr %mask_p2, align 8
  %keys = load ptr, ptr %keys_p2, align 8
  %scap = add i64 %mask, 1
  %c_init = add i64 %scap, 16
  %idx_base = getelementptr inbounds i8, ptr %ctrl, i64 %c_init
  %h2_64 = lshr i64 %h, 57
  %h2 = trunc i64 %h2_64 to i8
  %pos0 = and i64 %h, %mask
  br label %iprobe
iprobe:
  %pos = phi i64 [ %pos0, %probe_insert_init ], [ %pos_next, %inext ]
  %step = phi i64 [ 0, %probe_insert_init ], [ %step_next, %inext ]
  %gp = getelementptr inbounds i8, ptr %ctrl, i64 %pos
  %grp = load <16 x i8>, ptr %gp, align 1
  %avail_cmp = icmp slt <16 x i8> %grp, zeroinitializer
  %abits = bitcast <16 x i1> %avail_cmp to i16
  %amask = zext i16 %abits to i32
  %has_a = icmp ne i32 %amask, 0
  br i1 %has_a, label %iput, label %inext
inext:
  %step_next = add i64 %step, 16
  %padd = add i64 %pos, %step_next
  %pos_next = and i64 %padd, %mask
  br label %iprobe
iput:
  %tz = call i32 @llvm.cttz.i32(i32 %amask, i1 true)
  %tz64 = zext i32 %tz to i64
  %s_add = add i64 %pos, %tz64
  %slot_g = and i64 %s_add, %mask
  br label %iput_commit
iput_commit:
  %slot = phi i64 [ %avail_slot, %fast_insert_prep ], [ %slot_g, %iput ]
  %ctrl_c = phi ptr [ %ctrl0, %fast_insert_prep ], [ %ctrl, %iput ]
  %scap_c = phi i64 [ %scap0, %fast_insert_prep ], [ %scap, %iput ]
  %idx_base_c = phi ptr [ %idx_base_f, %fast_insert_prep ], [ %idx_base, %iput ]
  %keys_c = phi ptr [ %keys_f, %fast_insert_prep ], [ %keys, %iput ]
  %len_pc = phi ptr [ %len_pf, %fast_insert_prep ], [ %len_p, %iput ]
  %used_pc = phi ptr [ %used_pf, %fast_insert_prep ], [ %used_p2, %iput ]
  %h2_c = phi i8 [ %h2_f, %fast_insert_prep ], [ %h2, %iput ]
  %sp_c = getelementptr inbounds i8, ptr %ctrl_c, i64 %slot
  %old_cb = load i8, ptr %sp_c, align 1
  %was_empty = icmp eq i8 %old_cb, -128
  %u_cur = load i64, ptr %used_pc, align 8
  %u_inc = zext i1 %was_empty to i64
  %u_new = add i64 %u_cur, %u_inc
  store i64 %u_new, ptr %used_pc, align 8
  call fastcc void @archx_dict_set_ctrl(ptr %ctrl_c, i64 %scap_c, i64 %slot, i8 %h2_c)
  %d_idx = load i64, ptr %len_pc, align 8
  %d_new = add i64 %d_idx, 1
  store i64 %d_new, ptr %len_pc, align 8
  %ip = getelementptr inbounds i32, ptr %idx_base_c, i64 %slot
  %d_idx32 = trunc i64 %d_idx to i32
  store i32 %d_idx32, ptr %ip, align 4
  {clone_new_key}
  %kp = getelementptr inbounds {key_ir}, ptr %keys_c, i64 %d_idx
  store {key_ir} %stored_k, ptr %kp, align 8
  %rn0 = insertvalue {{ i64, i1 }} poison, i64 %d_idx, 0
  %rn1 = insertvalue {{ i64, i1 }} %rn0, i1 false, 1
  ret {{ i64, i1 }} %rn1
}}
"#
            );
        }
    }

}
