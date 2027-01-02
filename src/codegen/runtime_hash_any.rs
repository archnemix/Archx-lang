//! Dynamic `any` runtime (`%ArchxAny` 24B tagged value, zero GC, deterministic RAII) and the
//! helper-reference fixpoint that drives reference-gated emission of the slice/dict/any runtimes
//! (AX-020). Slice helper text lives in `runtime_slice`; dict helper text in `runtime_dict`.
use super::*;

impl Codegen {
    /// The `any` runtime needs the dict runtime and the raw allocators even before the reference
    /// fixpoint runs — the fixpoint only sees the dict helpers (and their `@archx_any_*` calls)
    /// once `used_dict_rt` is set (AX-020).
    pub(super) fn propagate_any_rt_flags(&mut self) {
        if self.used_any_rt {
            self.mark_runtime_type(&Type::Any);
            self.used_dict_rt = true;
            self.used_malloc = true;
            self.used_calloc = true;
            self.used_realloc = true;
            self.used_free = true;
            self.used_memset = true;
            self.used_memcpy = true;
            self.used_oom_fail = true;
            // AX-060: the shared `any` comparison helpers include the tag-8 bigint arms; make
            // the type/helper availability unconditional whenever the dynamic runtime is present
            // (native never creates tag 8 values, compat grows into them via the bigint tier).
            self.used_bigint = true;
            self.used_str_type = true;
            self.used_vec_type = true;
        }
    }

    pub(super) fn finalize_hash_any_runtime_flags(&mut self) {

        // AX-020: the `any` runtime is per-helper, not wholesale. The seed set is what the function
        // bodies actually reference; the closure adds the helpers those helpers call, and the flags
        // for the non-any support runtime (previously this whole list was forced on, so a dynamic
        // `x + 1` dragged in string formatting, container printing, and float math it never used).
        let needed = self.referenced_helpers.clone();
        let has = |name: &str| needed.contains(name);
        // AX-049: tag 9 (function values) shares the `any` drop/clone helpers' refcount calls.
        if has("archx_any_drop") {
            self.ensure_fn_drop_helper();
        }
        if has("archx_any_clone") {
            self.ensure_fn_clone_helper();
        }
        if has("archx_any_drop") {
            self.used_str_drop = true;
            let _ = self.ensure_vec_drop_helper(&Type::Any);
            let _ = self.ensure_dict_drop_helper(&Type::Any, Some(&Type::Any));
            let _ = self.ensure_dict_drop_helper(&Type::Any, None);
        }
        if has("archx_any_clone") {
            self.used_str_clone = true;
            let _ = self.ensure_vec_clone_helper(&Type::Any);
            let _ = self.ensure_dict_clone_helper(&Type::Any, Some(&Type::Any));
            let _ = self.ensure_dict_clone_helper(&Type::Any, None);
        }
        if has("archx_any_hash") {
            self.used_type_fail = true;
        }
        if has("archx_any_eq") {
            self.used_str_eq = true;
        }
        if has("archx_any_type_name") {
            self.used_str_from_slice = true;
        }
        if has("archx_any_to_str") {
            self.used_str_clone = true;
            self.used_str_from_float = true;
            self.used_str_from_int = true;
            self.used_str_from_slice = true;
            self.used_print_inline = true; // @.fmt.str.elem, @.str.none
        }
        if self.referenced_helpers.contains("archx_any_print") {
            // str() conversion of an `any` reuses the same runtime; ensure the nested repr
            // helper exists before the preamble is finalized.
            if self.dialect.container_repr() {
                self.used_str_print_repr = true;
                self.mark_str_repr_needed();
                self.used_str_print = true;
            }
            if self.used_bigint {
                self.used_str_drop = true;
            }
            self.used_str_drop = true; // tag-11 user-type print drops the type-name string
            self.used_str_from_slice = true; // tag-12 boxed object print builds its descriptor name
            self.used_print_float = true;
            self.used_str_print = true;
            self.used_print_inline = true; // @.fmt.lbrack / lbrace / colon / nl / str.elem, @.str.none
            self.used_array_print = true;  // @.fmt.lbrace / rbrace / colon / nl in emit_hash_any
        }
        if has("archx_any_len") {
            self.used_type_fail = true;
        }
        if has("archx_any_get_idx") {
            self.used_bounds_fail = true;
            self.used_key_fail = true;
            self.used_str_byte_at = true;
            self.used_type_fail = true;
        }
        if has("archx_any_set_idx") {
            self.used_bounds_fail = true;
            self.used_type_fail = true;
        }
        if has("archx_any_in") {
            self.used_str_find = true;
            self.used_type_fail = true;
        }
        if self.used_str_slice {
            self.used_str_from_slice = true;
        }
        if self.referenced_helpers.contains("archx_dict_erase_slot")
            && crate::dialect_rules::value(
                crate::dialect_rules::Rule::DeletionOrder,
                self.dialect,
            ) == crate::dialect_rules::RuleValue::InsertionOrder
        {
            // Compat ordered deletion shifts dense arrays with llvm.memmove.
            self.used_memmove = true;
        }
        if has("archx_zero_step_fail") {
            self.used_zero_step_fail = true;
        }
        if has("archx_any_neg") || has("archx_any_cmp") {
            self.used_type_fail = true;
        }
        if has("archx_any_binop") {
            self.used_div_zero_fail = true;
            self.used_neg_exp_fail = true;
            self.used_str_concat = true;
            self.used_str_repeat = true;
            self.used_type_fail = true;
        }
        // AX-060: source-spanned dynamic failures. Compat raises real exceptions through the
        // pending slot; native traps with file:line:col. The message formatter and static-failure
        // wrapper pull in the string/runtime support they reference.
        let any_err = has("archx_any_fail")
            || has("archx_any_fail_static")
            || has("archx_any_error_msg");
        if any_err {
            self.used_type_fail = true;
            if self.is_compat() {
                self.used_exception_rt = true;
                self.referenced_helpers.insert("archx_exc_new".to_string());
                self.used_str_drop = true;
                self.used_str_clone = true;
            }
        }
        if has("archx_any_error_msg") {
            self.used_str_type = true;
            self.used_str_from_slice = true;
            self.used_str_concat = true;
            self.used_str_drop = true;
            self.used_str_clone = true;
        }
        if has("archx_any_fail_static") {
            self.used_str_type = true;
            self.used_str_from_slice = true;
            self.used_str_drop = true;
        }
        if has("archx_any_binop") || has("archx_any_cmp") {
            self.used_str_cmp = true;
            self.used_str_find = true;
            self.used_str_repeat = true;
            self.used_str_concat = true;
            self.used_str_eq = true;
            self.used_str_drop = true;
            self.used_str_clone = true;
            self.used_pow_f64 = true;
            self.used_floor_f64 = true;
        }
        if has("archx_i64_div_to_f64") {
            self.used_int_div_exact = true;
        }
        if has("archx_any_eq")
            || has("archx_any_cmp")
            || has("archx_any_to_f64")
            || has("archx_any_num_cmp")
            || has("archx_any_binop")
        {
            self.used_cmp_i64_f64 = true;
        }
        if has("archx_any_binop")
            && (has("archx_bigint_add")
                || has("archx_bigint_sub")
                || has("archx_bigint_mul")
                || has("archx_bigint_pow"))
        {
            self.used_bigint = true;
        }
        if has("archx_any_binop") || has("archx_any_list_concat") {
            self.used_vec_type = true;
        }
        if has("archx_any_eq") || has("archx_any_cmp") || has("archx_any_in") {
            self.used_str_eq = true;
            self.used_str_find = true;
            self.used_str_cmp = true;
            self.used_str_type = true;
            self.used_any_rt = true;
        }

        if self.used_slice_rt {
            self.used_malloc = true;
            self.used_free = true;
            self.used_memcpy = true;
            self.used_oom_fail = true;
        }

        if self.used_dict_rt {
            self.used_dict_type = true;
            self.used_str_type = true;
            self.used_malloc = true;
            self.used_calloc = true;
            self.used_realloc = true;
            self.used_free = true;
            self.used_memset = true;
            self.used_memcpy = true;
            self.used_oom_fail = true;
        }

        // The str probe family compares with `archx_str_eq` and clones on insert; i64-only dicts
        // need neither (AX-020).
        if self.used_dict_str_upsert || self.used_dict_str_lookup || self.used_dict_str_find {
            self.used_str_eq = true;
        }
        if self.used_dict_str_upsert {
            self.used_str_clone = true;
        }
    }

    /// AX-020: runtime helpers reference other runtime helpers, but they are appended to the
    /// module *after* the function bodies are scanned. This pre-pass emits the (flag-decided)
    /// slice/dict/any helpers gated on the current `referenced_helpers` set, scans the result for
    /// the `@archx_*` names it calls, grows the set, and repeats until a fixpoint: the gates and
    /// the emitted text are then consistent by construction, with no hand-maintained edge table.
    pub(super) fn collect_helper_references(&mut self) {
        loop {
            let mut buf = String::new();
            if self.used_slice_rt {
                self.emit_slice_runtime(&mut buf);
            }
            if self.used_dict_rt {
                self.emit_dict_runtime(&mut buf);
            }
            if self.used_any_rt {
                self.emit_any_runtime(&mut buf);
            }
            if self.used_generator {
                self.emit_generator_runtime(&mut buf);
            }
            // The bigint family self-gates on `used_bigint` and emits per-helper, so it joins
            // the same fixpoint: helper→helper edges (pow → promote → mag_*) resolve by scanning.
            self.emit_bigint_runtime(&mut buf);
            let mut grew = false;
            for name in collect_referenced_helpers(&[&buf]) {
                grew |= self.referenced_helpers.insert(name);
            }
            self.helper_preamble = buf;
            if !grew {
                break;
            }
        }
    }

    pub(super) fn emit_hash_any_runtime_helpers(&self, out: &mut String) {
        // AX-060: per-call source location for dynamic `any` failures: one thread-local slot per
        // thread shared by every module. AX-047/LNK1227 (the same fix as the exception slots):
        // `linkonce_odr` put one COMDAT definition in each object, and the MSVC linker rejects the
        // conflicting weak definitions on Windows ("conflicting weak extern definition for
        // '__archx_any_loc'", run 53263239499 json tests). Only the root module defines the slot,
        // unconditionally (plain `global`); every other module that uses `any` declares it
        // `external` and resolves to the root's single definition at link time.
        if self.is_root {
            out.push_str("@__archx_any_loc = thread_local global i64 0, align 8\n\n");
        } else if self.used_any_rt {
            out.push_str("@__archx_any_loc = external thread_local global i64\n\n");
        }
        // Pre-emitted by `collect_helper_references` so the reference scan could see the helpers.
        out.push_str(&self.helper_preamble);
        self.emit_dict_declarations(out);
    }

    fn emit_any_runtime(&self, out: &mut String) {
        let vec_drop_any = format!("@archx_vec_drop_{}", type_mangle_key(&Type::Any));
        let vec_clone_any = format!("@archx_vec_clone_{}", type_mangle_key(&Type::Any));
        let dict_drop_aa = format!("@archx_dict_drop_{}_{}", type_mangle_key(&Type::Any), type_mangle_key(&Type::Any));
        let dict_clone_aa = format!("@archx_dict_clone_{}_{}", type_mangle_key(&Type::Any), type_mangle_key(&Type::Any));
        let set_drop_a = format!("@archx_set_drop_{}", type_mangle_key(&Type::Any));
        let set_clone_a = format!("@archx_set_clone_{}", type_mangle_key(&Type::Any));

        use std::fmt::Write as _;
        // AX-020: each helper is emitted only when the finished function bodies reference it (plus
        // the helper-to-helper edges closed over in finalize_hash_any_runtime_flags). The cstr
        // globals follow the helpers that reference them.

        if self.referenced_helpers.contains("archx_any_hash") {
            emit_cstr_global(out, "@.any.unhash", "mutable list/dict/set is unhashable");
        }

        if self.referenced_helpers.contains("archx_any_neg") || self.referenced_helpers.contains("archx_any_cmp") || self.referenced_helpers.contains("archx_any_binop") {
            emit_cstr_global(out, "@.any.badop", "unsupported operand types for dynamic operation");
            }

        // AX-060: source-spanned dynamic error reporting helpers + CPython-shaped message table.
        super::runtime_any_err::emit_any_error_runtime(self, out);
        // AX-060: semantics-complete operation helpers (equality/comparison/binop/unary/...).
        super::runtime_any_ops::emit_any_ops_runtime(self, out);

        if self.referenced_helpers.contains("archx_any_get_idx") || self.referenced_helpers.contains("archx_any_set_idx") {
            emit_cstr_global(out, "@.any.badidx", "dynamic value is not subscriptable or index has wrong type");
        }

        if self.referenced_helpers.contains("archx_any_len") {
            emit_cstr_global(out, "@.any.badlen", "object of this dynamic type has no len()");
        }

        if self.referenced_helpers.contains("archx_any_in") {
            emit_cstr_global(out, "@.any.badin", "argument of dynamic 'in' is not a container");
        }

        if self.referenced_helpers.contains("archx_any_type_name") {
            emit_cstr_global(out, "@.tn.none", "NoneType");
        }

        if self.referenced_helpers.contains("archx_any_type_name") {
            emit_cstr_global(out, "@.tn.bool", "bool");
        }

        if self.referenced_helpers.contains("archx_any_type_name") {
            emit_cstr_global(out, "@.tn.int", "int");
        }

        if self.referenced_helpers.contains("archx_any_type_name") {
            emit_cstr_global(out, "@.tn.float", "float");
        }

        if self.referenced_helpers.contains("archx_any_type_name") {
            emit_cstr_global(out, "@.tn.str", "str");
        }

        if self.referenced_helpers.contains("archx_any_type_name") {
            emit_cstr_global(out, "@.tn.list", "list");
        }

        if self.referenced_helpers.contains("archx_any_type_name") {
            emit_cstr_global(out, "@.tn.dict", "dict");
        }

        if self.referenced_helpers.contains("archx_any_type_name") {
            emit_cstr_global(out, "@.tn.set", "set");
        }

        if self.referenced_helpers.contains("archx_any_type_name") {
            emit_cstr_global(out, "@.tn.tuple", "tuple");
        }

        if self.referenced_helpers.contains("archx_any_type_name") {
            emit_cstr_global(out, "@.tn.function", "function");
        }

        if self.referenced_helpers.contains("archx_any_print") {
            emit_cstr_global(out, "@.fn.repr", "<function>");
        }
        if self.used_generator && self.referenced_helpers.contains("archx_any_print") {
            emit_cstr_global(out, "@.gen.repr", "<generator object>");
        }
        if self.used_generator && self.referenced_helpers.contains("archx_any_type_name") {
            emit_cstr_global(out, "@.tn.generator", "generator");
        }

        let has_user_types = !self.structs.is_empty() || !self.enums.is_empty();
        let has_boxed_types = self
            .hierarchy
            .boxed
            .iter()
            .any(|n| !self.hierarchy.is_trait(n));
        if self.referenced_helpers.contains("archx_any_drop") {
            let drop_boxed_arm = if has_boxed_types {
                r#"chk_boxed:
  %is_boxed = icmp eq i64 %tag, 12
  br i1 %is_boxed, label %d_boxed, label %done
d_boxed:
  %d12raw = and i64 %w1, -4
  %d12cell = inttoptr i64 %d12raw to ptr
  %d12obj = load ptr, ptr %d12cell, align 8
  %d12null = icmp eq ptr %d12obj, null
  br i1 %d12null, label %d12_free, label %d12_dec
d12_dec:
  %d12rcp = getelementptr inbounds i64, ptr %d12obj, i64 1
  %d12rc = load i64, ptr %d12rcp, align 8
  %d12nrc = sub i64 %d12rc, 1
  store i64 %d12nrc, ptr %d12rcp, align 8
  %d12zero = icmp eq i64 %d12nrc, 0
  br i1 %d12zero, label %d12_dtor, label %d12_free
d12_dtor:
  %d12vt = load ptr, ptr %d12obj, align 8
  %d12fn = load ptr, ptr %d12vt, align 8
  call fastcc void %d12fn(ptr %d12obj)
  br label %d12_free
d12_free:
  %d12tag = and i64 %w1, 3
  %d12heap = icmp eq i64 %d12tag, 1
  br i1 %d12heap, label %d12_dofree, label %done
d12_dofree:
  call void @free(ptr %d12cell)
  ret void"#
            } else {
                ""
            };
            let drop_user_arm = if has_user_types && has_boxed_types {
                format!(
                    r#"chk_user:
  %is_user = icmp eq i64 %tag, 11
  br i1 %is_user, label %d_user, label %chk_boxed
d_user:
  %uraw = and i64 %w1, -4
  %up = inttoptr i64 %uraw to ptr
  call fastcc void @archx_any_user_drop(ptr %up, i64 %w2)
  %utag = and i64 %w1, 3
  %uheap = icmp eq i64 %utag, 1
  br i1 %uheap, label %d_user_free, label %done
d_user_free:
  call void @free(ptr %up)
  ret void
{drop_boxed_arm}"#
                )
            } else if has_user_types {
                r#"chk_user:
  %is_user = icmp eq i64 %tag, 11
  br i1 %is_user, label %d_user, label %done
d_user:
  %uraw = and i64 %w1, -4
  %up = inttoptr i64 %uraw to ptr
  call fastcc void @archx_any_user_drop(ptr %up, i64 %w2)
  %utag = and i64 %w1, 3
  %uheap = icmp eq i64 %utag, 1
  br i1 %uheap, label %d_user_free, label %done
d_user_free:
  call void @free(ptr %up)
  ret void"#
                .to_string()
            } else if has_boxed_types {
                format!("chk_user:\n  br label %chk_boxed\n{drop_boxed_arm}")
            } else {
                "chk_user:\n  br label %done".to_string()
            };
            let gen_drop_arm = if self.used_generator {
                r#"chk_gen:
  %is_gen = icmp eq i64 %tag, 13
  br i1 %is_gen, label %d_gen, label %chk_user
d_gen:
  %graw = and i64 %w1, -4
  %gp = inttoptr i64 %graw to ptr
  %rcp = getelementptr inbounds { i64, ptr }, ptr %gp, i32 0, i32 0
  %rc = load i64, ptr %rcp, align 8
  %rc1 = sub i64 %rc, 1
  store i64 %rc1, ptr %rcp, align 8
  %gzero = icmp eq i64 %rc1, 0
  br i1 %gzero, label %d_gen_free, label %done
d_gen_free:
  %ghp = getelementptr inbounds { i64, ptr }, ptr %gp, i32 0, i32 1
  %gframe = load ptr, ptr %ghp, align 8
  call void @llvm.coro.destroy(ptr %gframe)
  call void @free(ptr %gp)
  ret void
"#
            } else {
                "chk_gen:\n  br label %chk_user\n"
            };
            let _ = write!(
                out,
                r#"
define private fastcc void @archx_any_drop(%ArchxAny %v) {{
entry:
  %tag = extractvalue %ArchxAny %v, 0
  %pod = icmp ult i64 %tag, 4
  br i1 %pod, label %done, label %heap_chk
heap_chk:
  %w1 = extractvalue %ArchxAny %v, 1
  %w2 = extractvalue %ArchxAny %v, 2
  %is_str = icmp eq i64 %tag, 4
  br i1 %is_str, label %d_str, label %chk_list
d_str:
  %s0 = insertvalue %ArchxStr poison, i64 %w1, 0
  %s1 = insertvalue %ArchxStr %s0, i64 %w2, 1
  call fastcc void @archx_str_drop(%ArchxStr %s1)
  ret void
chk_list:
  %is_list5 = icmp eq i64 %tag, 5
  %is_list10 = icmp eq i64 %tag, 10
  %is_list = or i1 %is_list5, %is_list10
  br i1 %is_list, label %d_list, label %chk_dict
d_list:
  %lp_raw = and i64 %w1, -4
  %lp_z = icmp eq i64 %lp_raw, 0
  br i1 %lp_z, label %done, label %d_list_do
d_list_do:
  %lp = inttoptr i64 %lp_raw to ptr
  %vec = load %ArchxVec, ptr %lp, align 8
  call fastcc void {vec_drop_any}(%ArchxVec %vec)
  %ltag = and i64 %w1, 3
  %lheap = icmp eq i64 %ltag, 1
  br i1 %lheap, label %d_list_free, label %done
d_list_free:
  call void @free(ptr %lp)
  ret void
chk_dict:
  %is_dict = icmp eq i64 %tag, 6
  br i1 %is_dict, label %d_dict, label %chk_set
d_dict:
  call fastcc void {dict_drop_aa}(i64 %w1)
  ret void
chk_set:
  %is_set = icmp eq i64 %tag, 7
  br i1 %is_set, label %d_set, label %chk_big
d_set:
  call fastcc void {set_drop_a}(i64 %w1)
  br label %done
chk_big:
  ; AX-027: tag 8 boxes a big int as {{ small, heap }} — free the heap buffer if present.
  %is_big = icmp eq i64 %tag, 8
  br i1 %is_big, label %d_big, label %chk_fn
d_big:
  %bp = inttoptr i64 %w2 to ptr
  %bz = icmp eq ptr %bp, null
  br i1 %bz, label %done, label %d_big_do
d_big_do:
  call void @free(ptr %bp)
  ret void
chk_fn:
  %is_fn = icmp eq i64 %tag, 9
  br i1 %is_fn, label %d_fn, label %chk_gen
d_fn:
  %fenv = inttoptr i64 %w1 to ptr
  call fastcc void @archx_fn_drop(ptr %fenv)
  ret void
{gen_drop_arm}{drop_user_arm}
done:
  ret void
}}
"#
            );
        }

        if self.referenced_helpers.contains("archx_any_clone") {
            let clone_boxed_arm = if has_boxed_types {
                r#"chk_boxed:
  %is_boxed = icmp eq i64 %tag, 12
  br i1 %is_boxed, label %c_boxed, label %c_self
c_boxed:
  %c12raw = and i64 %w1, -4
  %c12cell = inttoptr i64 %c12raw to ptr
  %c12obj = load ptr, ptr %c12cell, align 8
  %c12null = icmp eq ptr %c12obj, null
  br i1 %c12null, label %c12_copy, label %c12_inc
c12_inc:
  %c12rcp = getelementptr inbounds i64, ptr %c12obj, i64 1
  %c12rc = load i64, ptr %c12rcp, align 8
  %c12nrc = add i64 %c12rc, 1
  store i64 %c12nrc, ptr %c12rcp, align 8
  br label %c12_copy
c12_copy:
  %c12new = call noalias align 16 ptr @malloc(i64 8)
  %c12new_null = icmp eq ptr %c12new, null
  br i1 %c12new_null, label %oom, label %c12_ok
c12_ok:
  store ptr %c12obj, ptr %c12new, align 8
  %c12ni = ptrtoint ptr %c12new to i64
  %c12nt = or i64 %c12ni, 1
  %c12a0 = insertvalue %ArchxAny { i64 12, i64 0, i64 0 }, i64 %c12nt, 1
  %c12a1 = insertvalue %ArchxAny %c12a0, i64 %w2, 2
  ret %ArchxAny %c12a1"#
            } else {
                ""
            };
            let clone_user_arm = if has_user_types && has_boxed_types {
                format!(
                    r#"chk_user:
  %is_user = icmp eq i64 %tag, 11
  br i1 %is_user, label %c_user, label %chk_boxed
c_user:
  %uraw = and i64 %w1, -4
  %up = inttoptr i64 %uraw to ptr
  %ucell = call fastcc ptr @archx_any_user_clone(ptr %up, i64 %w2)
  %uci = ptrtoint ptr %ucell to i64
  %uct = or i64 %uci, 1
  %au0 = insertvalue %ArchxAny {{ i64 11, i64 0, i64 0 }}, i64 %uct, 1
  %au1 = insertvalue %ArchxAny %au0, i64 %w2, 2
  ret %ArchxAny %au1
{clone_boxed_arm}"#
                )
            } else if has_user_types {
                r#"chk_user:
  %is_user = icmp eq i64 %tag, 11
  br i1 %is_user, label %c_user, label %c_self
c_user:
  %uraw = and i64 %w1, -4
  %up = inttoptr i64 %uraw to ptr
  %ucell = call fastcc ptr @archx_any_user_clone(ptr %up, i64 %w2)
  %uci = ptrtoint ptr %ucell to i64
  %uct = or i64 %uci, 1
  %au0 = insertvalue %ArchxAny { i64 11, i64 0, i64 0 }, i64 %uct, 1
  %au1 = insertvalue %ArchxAny %au0, i64 %w2, 2
  ret %ArchxAny %au1"#
                .to_string()
            } else if has_boxed_types {
                format!("chk_user:\n  br label %chk_boxed\n{clone_boxed_arm}")
            } else {
                "chk_user:\n  br label %c_self".to_string()
            };
            let gen_clone_arm = if self.used_generator {
                r#"chk_gen:
  %is_gen = icmp eq i64 %tag, 13
  br i1 %is_gen, label %c_gen, label %chk_user
c_gen:
  %graw = and i64 %w1, -4
  %gp = inttoptr i64 %graw to ptr
  %rcp = getelementptr inbounds { i64, ptr }, ptr %gp, i32 0, i32 0
  %rc = load i64, ptr %rcp, align 8
  %rc1 = add i64 %rc, 1
  store i64 %rc1, ptr %rcp, align 8
  ret %ArchxAny %v
"#
            } else {
                "chk_gen:\n  br label %chk_user\n"
            };
            let _ = write!(
                out,
                r#"
define private fastcc %ArchxAny @archx_any_clone(%ArchxAny %v) {{
entry:
  %tag = extractvalue %ArchxAny %v, 0
  %pod = icmp ult i64 %tag, 4
  br i1 %pod, label %ret_self, label %heap_chk
ret_self:
  ret %ArchxAny %v
heap_chk:
  %w1 = extractvalue %ArchxAny %v, 1
  %w2 = extractvalue %ArchxAny %v, 2
  %is_str = icmp eq i64 %tag, 4
  br i1 %is_str, label %c_str, label %chk_list
c_str:
  %s0 = insertvalue %ArchxStr poison, i64 %w1, 0
  %s1 = insertvalue %ArchxStr %s0, i64 %w2, 1
  %sc = call fastcc %ArchxStr @archx_str_clone(%ArchxStr %s1)
  %sw0 = extractvalue %ArchxStr %sc, 0
  %sw1 = extractvalue %ArchxStr %sc, 1
  %as0 = insertvalue %ArchxAny {{ i64 4, i64 0, i64 0 }}, i64 %sw0, 1
  %as1 = insertvalue %ArchxAny %as0, i64 %sw1, 2
  ret %ArchxAny %as1
chk_list:
  %is_list5 = icmp eq i64 %tag, 5
  %is_list10 = icmp eq i64 %tag, 10
  %is_list = or i1 %is_list5, %is_list10
  br i1 %is_list, label %c_list, label %chk_dict
c_list:
  %lp_raw = and i64 %w1, -4
  %lp = inttoptr i64 %lp_raw to ptr
  %vec = load %ArchxVec, ptr %lp, align 8
  %vc = call fastcc %ArchxVec {vec_clone_any}(%ArchxVec %vec)
  %ncell = call noalias align 16 ptr @malloc(i64 24)
  %nc_null = icmp eq ptr %ncell, null
  br i1 %nc_null, label %oom, label %c_list_ok
oom:
  call void @archx_oom_fail()
  unreachable
c_list_ok:
  store %ArchxVec %vc, ptr %ncell, align 8
  %nci = ptrtoint ptr %ncell to i64
  %nct = or i64 %nci, 1
  %alz = insertvalue %ArchxAny zeroinitializer, i64 %tag, 0
  %al0 = insertvalue %ArchxAny %alz, i64 %nct, 1
  ret %ArchxAny %al0
chk_dict:
  %is_dict = icmp eq i64 %tag, 6
  br i1 %is_dict, label %c_dict, label %chk_setb
c_dict:
  %dc = call fastcc i64 {dict_clone_aa}(i64 %w1)
  %ad0 = insertvalue %ArchxAny {{ i64 6, i64 0, i64 0 }}, i64 %dc, 1
  ret %ArchxAny %ad0
chk_setb:
  %is_setb = icmp eq i64 %tag, 7
  br i1 %is_setb, label %c_set, label %chk_big
c_set:
  %ec = call fastcc i64 {set_clone_a}(i64 %w1)
  %ae0 = insertvalue %ArchxAny {{ i64 7, i64 0, i64 0 }}, i64 %ec, 1
  ret %ArchxAny %ae0
chk_big:
  ; AX-027: tag 8 (big int) — a small form (heap == null) clones as itself; otherwise copy limbs.
  %is_big = icmp eq i64 %tag, 8
  br i1 %is_big, label %c_big, label %chk_fn
chk_fn:
  %is_fn = icmp eq i64 %tag, 9
  br i1 %is_fn, label %c_fn, label %chk_gen
c_fn:
  %fenv = inttoptr i64 %w1 to ptr
  %fclone = call fastcc ptr @archx_fn_clone(ptr %fenv)
  ret %ArchxAny %v
{gen_clone_arm}{clone_user_arm}
c_self:
  ret %ArchxAny %v
c_big:
  %bp = inttoptr i64 %w2 to ptr
  %bz = icmp eq ptr %bp, null
  br i1 %bz, label %c_self, label %c_big_do
c_big_do:
  %bln = load i64, ptr %bp, align 8
  %blneg = icmp slt i64 %bln, 0
  %blabs0 = sub i64 0, %bln
  %blabs = select i1 %blneg, i64 %blabs0, i64 %bln
  %bbytes = mul i64 %blabs, 8
  %bsz = add i64 %bbytes, 8
  %nb = call noalias ptr @malloc(i64 %bsz)
  %nbz = icmp eq ptr %nb, null
  br i1 %nbz, label %boom, label %bcopy
boom:
  call void @archx_oom_fail()
  unreachable
bcopy:
  %nbb = getelementptr i8, ptr %nb, i64 8
  %pbb = getelementptr i8, ptr %bp, i64 8
  call void @llvm.memcpy.p0.p0.i64(ptr %nbb, ptr %pbb, i64 %bbytes, i1 false)
  store i64 %bln, ptr %nb, align 8
  %nbi = ptrtoint ptr %nb to i64
  %ab0 = insertvalue %ArchxAny {{ i64 8, i64 0, i64 0 }}, i64 %w1, 1
  %ab1 = insertvalue %ArchxAny %ab0, i64 %nbi, 2
  ret %ArchxAny %ab1
}}
"#
            );
        }

        if self.referenced_helpers.contains("archx_any_promote") {
            let _ = write!(
                out,
                r#"
define private fastcc %ArchxAny @archx_any_promote(%ArchxAny %v) {{
entry:
  %tag = extractvalue %ArchxAny %v, 0
  %pod = icmp ult i64 %tag, 4
  br i1 %pod, label %ret_self, label %do_prom
ret_self:
  ret %ArchxAny %v
do_prom:
  %c = call fastcc %ArchxAny @archx_any_clone(%ArchxAny %v)
  call fastcc void @archx_any_drop(%ArchxAny %v)
  ret %ArchxAny %c
}}
"#
            );
        }

        if self.referenced_helpers.contains("archx_any_truthy") {
            let _ = write!(
                out,
                r#"
define private fastcc i1 @archx_any_truthy(%ArchxAny %v) nounwind {{
entry:
  %tag = extractvalue %ArchxAny %v, 0
  %w1 = extractvalue %ArchxAny %v, 1
  %is0 = icmp eq i64 %tag, 0
  br i1 %is0, label %ret_f, label %chk_num
ret_f:
  ret i1 false
chk_num:
  %le2 = icmp ule i64 %tag, 2
  br i1 %le2, label %t_int, label %chk_flt
t_int:
  %nz = icmp ne i64 %w1, 0
  ret i1 %nz
chk_flt:
  %is3 = icmp eq i64 %tag, 3
  br i1 %is3, label %t_flt, label %chk_str
t_flt:
  %fv = bitcast i64 %w1 to double
  %fnz = fcmp une double %fv, 0.0
  ret i1 %fnz
chk_str:
  %is4 = icmp eq i64 %tag, 4
  br i1 %is4, label %t_str, label %chk_big
t_str:
  %slen = and i64 %w1, 4294967295
  %snz = icmp ne i64 %slen, 0
  ret i1 %snz
chk_big:
  ; AX-027: big int truthiness — zero is exactly "no limbs" (or a zero small word).
  %is_big = icmp eq i64 %tag, 8
  br i1 %is_big, label %t_big, label %chk_fn
t_big:
  %bw2 = extractvalue %ArchxAny %v, 2
  %bhp = inttoptr i64 %bw2 to ptr
  %bhz = icmp eq ptr %bhp, null
  br i1 %bhz, label %t_big_small, label %t_big_heap
t_big_small:
  %bnz = icmp ne i64 %w1, 0
  ret i1 %bnz
t_big_heap:
  %bl = load i64, ptr %bhp, align 8
  %blnz = icmp ne i64 %bl, 0
  ret i1 %blnz
chk_fn:
  %is_fn = icmp eq i64 %tag, 9
  br i1 %is_fn, label %ret_t, label %chk_boxed_t
chk_boxed_t:
  %is_boxed_t = icmp eq i64 %tag, 12
  br i1 %is_boxed_t, label %ret_t, label %t_ptr
ret_t:
  ret i1 true
t_ptr:
  %raw = and i64 %w1, -4
  %pz = icmp eq i64 %raw, 0
  br i1 %pz, label %ret_f, label %t_load_len
t_load_len:
  %hp = inttoptr i64 %raw to ptr
  %clen = load i64, ptr %hp, align 8
  %cnz = icmp sgt i64 %clen, 0
  ret i1 %cnz
}}
"#
            );
        }

        if self.referenced_helpers.contains("archx_any_hash") {
            let _ = write!(
                out,
                r#"
define private fastcc i64 @archx_any_hash(%ArchxAny %v) {{
entry:
  %tag = extractvalue %ArchxAny %v, 0
  %w1 = extractvalue %ArchxAny %v, 1
  %is0 = icmp eq i64 %tag, 0
  br i1 %is0, label %h_none, label %chk_int
h_none:
  ret i64 5871781006564002453
chk_int:
  %le2 = icmp ule i64 %tag, 2
  br i1 %le2, label %h_i64, label %chk_flt
h_i64:
  %hi = call fastcc i64 @archx_hash_i64(i64 %w1)
  ret i64 %hi
chk_flt:
  %is3 = icmp eq i64 %tag, 3
  br i1 %is3, label %h_flt, label %chk_str
h_flt:
  %fv = bitcast i64 %w1 to double
  %iv = call i64 @llvm.fptosi.sat.i64.f64(double %fv)
  %back = sitofp i64 %iv to double
  %exact = fcmp oeq double %fv, %back
  %hkey = select i1 %exact, i64 %iv, i64 %w1
  %hf = call fastcc i64 @archx_hash_i64(i64 %hkey)
  ret i64 %hf
chk_str:
  %is4 = icmp eq i64 %tag, 4
  br i1 %is4, label %h_str, label %chk_big
h_str:
  %w2 = extractvalue %ArchxAny %v, 2
  %s0 = insertvalue %ArchxStr poison, i64 %w1, 0
  %s1 = insertvalue %ArchxStr %s0, i64 %w2, 1
  %hs = call fastcc i64 @archx_hash_str(%ArchxStr %s1)
  ret i64 %hs
chk_big:
  ; AX-027: a big int that fits one limb hashes exactly like the equal `int` (tag 2), so
  ; `d[2**40]` and `d[1099511627776]` collide correctly; larger values fold limbs.
  %is_big = icmp eq i64 %tag, 8
  br i1 %is_big, label %h_big, label %chk_fn
h_big:
  %bw2 = extractvalue %ArchxAny %v, 2
  %bhp = inttoptr i64 %bw2 to ptr
  %bhz = icmp eq ptr %bhp, null
  br i1 %bhz, label %h_big_small, label %h_big_heap
h_big_small:
  %hsm = call fastcc i64 @archx_hash_i64(i64 %w1)
  ret i64 %hsm
h_big_heap:
  %bl = load i64, ptr %bhp, align 8
  %blneg = icmp slt i64 %bl, 0
  %bl0 = sub i64 0, %bl
  %blen = select i1 %blneg, i64 %bl0, i64 %bl
  %is1 = icmp eq i64 %blen, 1
  br i1 %is1, label %h_big_one, label %h_big_many
h_big_one:
  %l1p = getelementptr i64, ptr %bhp, i64 1
  %l1 = load i64, ptr %l1p, align 8
  %l1n = sub i64 0, %l1
  %l1s = select i1 %blneg, i64 %l1n, i64 %l1
  %h1 = call fastcc i64 @archx_hash_i64(i64 %l1s)
  ret i64 %h1
h_big_many:
  %hbi = alloca i64, align 8
  %h = alloca i64, align 8
  store i64 %blen, ptr %hbi, align 8
  store i64 %blen, ptr %h, align 8
  br label %h_big_loop
h_big_loop:
  %hbiv = load i64, ptr %hbi, align 8
  %more = icmp sgt i64 %hbiv, 0
  br i1 %more, label %h_big_body, label %h_big_fin
h_big_body:
  %lp = getelementptr i64, ptr %bhp, i64 %hbiv
  %lv = load i64, ptr %lp, align 8
  %hv = load i64, ptr %h, align 8
  %hm = mul i64 %hv, 1000003
  %hx = xor i64 %hm, %lv
  store i64 %hx, ptr %h, align 8
  %inext = sub i64 %hbiv, 1
  store i64 %inext, ptr %hbi, align 8
  br label %h_big_loop
h_big_fin:
  %hbf = load i64, ptr %h, align 8
  %hbfn = sub i64 0, %hbf
  %hbfs = select i1 %blneg, i64 %hbfn, i64 %hbf
  %h2 = call fastcc i64 @archx_hash_i64(i64 %hbfs)
  ret i64 %h2
chk_fn:
  %is_fn = icmp eq i64 %tag, 9
  br i1 %is_fn, label %h_fn, label %unhash
h_fn:
  %hfh = call fastcc i64 @archx_hash_i64(i64 %w1)
  ret i64 %hfh
unhash:
  %um = call fastcc %ArchxStr @archx_any_error_msg(i64 36, %ArchxAny %v, %ArchxAny %v)
  call fastcc void @archx_any_fail(i64 10, %ArchxStr %um)
  ret i64 0
}}
"#
            );
        }

        // B2 interim contract: compat integer arithmetic stops at the checked i64 boundary
        // (pinned by `ax027_compat_integer_arithmetic_i64_boundary_contract`); the %ArchxBig
        // comparison arms below are not wired up yet.
        if false && self.referenced_helpers.contains("archx_any_eq") {
            // AX-027: bigint arms are only referenced when the module uses big ints — the
            // `%ArchxBig` type and `@archx_bigint_cmp` exist exactly in that case.
            let (eq_mix_lbl, eq_mix_arm, eq_list_else, eq_big_arm) = if self.used_bigint {
                (
                    "chk_mix",
                    r#"chk_mix:
  ; one side tag 8, the other bool/int (tags 1..2) — compare in the bigint domain
  %a8 = icmp eq i64 %ta, 8
  %b8 = icmp eq i64 %tb, 8
  %tb1 = icmp uge i64 %tb, 1
  %tb2 = icmp ule i64 %tb, 2
  %tbok = and i1 %tb1, %tb2
  %ta1 = icmp uge i64 %ta, 1
  %ta2 = icmp ule i64 %ta, 2
  %taok = and i1 %ta1, %ta2
  %amix = and i1 %a8, %tbok
  %bmix = and i1 %b8, %taok
  %mix = or i1 %amix, %bmix
  br i1 %mix, label %big_xeq, label %ret_f
big_xeq:
  %wa2x = extractvalue %ArchxAny %a, 2
  %wb2x = extractvalue %ArchxAny %b, 2
  %pax = inttoptr i64 %wa2x to ptr
  %pbx = inttoptr i64 %wb2x to ptr
  %pa2 = select i1 %a8, ptr %pax, ptr null
  %pb2 = select i1 %b8, ptr %pbx, ptr null
  %bxa0 = insertvalue %ArchxBig poison, i64 %wa1, 0
  %bxa1 = insertvalue %ArchxBig %bxa0, ptr %pa2, 1
  %bxb0 = insertvalue %ArchxBig poison, i64 %wb1, 0
  %bxb1 = insertvalue %ArchxBig %bxb0, ptr %pb2, 1
  %bxc = call fastcc i64 @archx_bigint_cmp(%ArchxBig %bxa1, %ArchxBig %bxb1)
  %bxf = icmp eq i64 %bxc, 0
  ret i1 %bxf
"#,
                    "chk_big8",
                    r#"chk_big8:
  %is8 = icmp eq i64 %ta, 8
  br i1 %is8, label %eq_big, label %chk_dict
eq_big:
  %ea2 = extractvalue %ArchxAny %a, 2
  %eb2 = extractvalue %ArchxAny %b, 2
  %epa = inttoptr i64 %ea2 to ptr
  %epb = inttoptr i64 %eb2 to ptr
  %ega0 = insertvalue %ArchxBig poison, i64 %wa1, 0
  %ega1 = insertvalue %ArchxBig %ega0, ptr %epa, 1
  %egb0 = insertvalue %ArchxBig poison, i64 %wb1, 0
  %egb1 = insertvalue %ArchxBig %egb0, ptr %epb, 1
  %egc = call fastcc i64 @archx_bigint_cmp(%ArchxBig %ega1, %ArchxBig %egb1)
  %ege = icmp eq i64 %egc, 0
  ret i1 %ege
"#,
                )
            } else {
                ("ret_f", "", "chk_dict", "")
            };
            let _ = write!(
                out,
                r#"
define private fastcc i1 @archx_any_eq(%ArchxAny %a, %ArchxAny %b) {{
entry:
  %ta = extractvalue %ArchxAny %a, 0
  %tb = extractvalue %ArchxAny %b, 0
  %wa1 = extractvalue %ArchxAny %a, 1
  %wb1 = extractvalue %ArchxAny %b, 1
  %na1 = icmp uge i64 %ta, 1
  %na2 = icmp ule i64 %ta, 3
  %na = and i1 %na1, %na2
  %nb1 = icmp uge i64 %tb, 1
  %nb2 = icmp ule i64 %tb, 3
  %nb = and i1 %nb1, %nb2
  %both_num = and i1 %na, %nb
  br i1 %both_num, label %num_eq, label %same_tag_chk
num_eq:
  %fa_is = icmp eq i64 %ta, 3
  %fb_is = icmp eq i64 %tb, 3
  %any_flt = or i1 %fa_is, %fb_is
  br i1 %any_flt, label %flt_eq, label %int_eq
int_eq:
  %ieq = icmp eq i64 %wa1, %wb1
  ret i1 %ieq
flt_eq:
  %da_b = bitcast i64 %wa1 to double
  %da_i = sitofp i64 %wa1 to double
  %da = select i1 %fa_is, double %da_b, double %da_i
  %db_b = bitcast i64 %wb1 to double
  %db_i = sitofp i64 %wb1 to double
  %db = select i1 %fb_is, double %db_b, double %db_i
  %feq = fcmp oeq double %da, %db
  ret i1 %feq
same_tag_chk:
  %teq = icmp eq i64 %ta, %tb
  br i1 %teq, label %by_tag, label %{eq_mix_lbl}
{eq_mix_arm}ret_f:
  ret i1 false
by_tag:
  %is12 = icmp eq i64 %ta, 12
  br i1 %is12, label %eq_boxed, label %chk_notfn
eq_boxed:
  %wa12r = and i64 %wa1, -4
  %wb12r = and i64 %wb1, -4
  %wa12c = inttoptr i64 %wa12r to ptr
  %wb12c = inttoptr i64 %wb12r to ptr
  %wa12o = load ptr, ptr %wa12c, align 8
  %wb12o = load ptr, ptr %wb12c, align 8
  %b12eq = icmp eq ptr %wa12o, %wb12o
  ret i1 %b12eq
chk_notfn:
  %is9 = icmp eq i64 %ta, 9
  br i1 %is9, label %eq_fn, label %chk_tag0
chk_tag0:
  %is0 = icmp eq i64 %ta, 0
  br i1 %is0, label %ret_t, label %chk_str
eq_fn:
  %fneq = icmp eq i64 %wa1, %wb1
  ret i1 %fneq
ret_t:
  ret i1 true
chk_str:
  %is4 = icmp eq i64 %ta, 4
  br i1 %is4, label %eq_str, label %chk_list
eq_str:
  %wa2 = extractvalue %ArchxAny %a, 2
  %wb2 = extractvalue %ArchxAny %b, 2
  %sa0 = insertvalue %ArchxStr poison, i64 %wa1, 0
  %sa = insertvalue %ArchxStr %sa0, i64 %wa2, 1
  %sb0 = insertvalue %ArchxStr poison, i64 %wb1, 0
  %sb = insertvalue %ArchxStr %sb0, i64 %wb2, 1
  %seq = call fastcc i1 @archx_str_eq(%ArchxStr %sa, %ArchxStr %sb)
  ret i1 %seq
chk_list:
  %is5 = icmp eq i64 %ta, 5
  %is10 = icmp eq i64 %ta, 10
  %is_list_ty = or i1 %is5, %is10
  br i1 %is_list_ty, label %eq_list, label %{eq_list_else}
{eq_big_arm}eq_list:
  %ra = and i64 %wa1, -4
  %rb = and i64 %wb1, -4
  %lpa = inttoptr i64 %ra to ptr
  %lpb = inttoptr i64 %rb to ptr
  %va = load %ArchxVec, ptr %lpa, align 8
  %vb = load %ArchxVec, ptr %lpb, align 8
  %la = extractvalue %ArchxVec %va, 0
  %lb = extractvalue %ArchxVec %vb, 0
  %lleq = icmp eq i64 %la, %lb
  br i1 %lleq, label %lloop_init, label %ret_f
lloop_init:
  %da_p = extractvalue %ArchxVec %va, 2
  %db_p = extractvalue %ArchxVec %vb, 2
  br label %lloop_cond
lloop_cond:
  %li = phi i64 [ 0, %lloop_init ], [ %li_next, %lloop_next ]
  %lmore = icmp slt i64 %li, %la
  br i1 %lmore, label %lloop_body, label %ret_t
lloop_body:
  %ea_p = getelementptr inbounds %ArchxAny, ptr %da_p, i64 %li
  %eb_p = getelementptr inbounds %ArchxAny, ptr %db_p, i64 %li
  %ea = load %ArchxAny, ptr %ea_p, align 8
  %eb = load %ArchxAny, ptr %eb_p, align 8
  %eeq = call fastcc i1 @archx_any_eq(%ArchxAny %ea, %ArchxAny %eb)
  br i1 %eeq, label %lloop_next, label %ret_f
lloop_next:
  %li_next = add nuw nsw i64 %li, 1 ; archx.proof kind=loop-bound value=%li_next site=runtime detail=container comparison loop index guarded by i < len <= MAX_ARRAY_LEN (2^47); +1 fits i64
  br label %lloop_cond
chk_dict:
  %dra = and i64 %wa1, -4
  %drb = and i64 %wb1, -4
  %dha = inttoptr i64 %dra to ptr
  %dhb = inttoptr i64 %drb to ptr
  %dla = load i64, ptr %dha, align 8
  %dlb = load i64, ptr %dhb, align 8
  %dleq = icmp eq i64 %dla, %dlb
  br i1 %dleq, label %dloop_init, label %ret_f
dloop_init:
  %akp_p = getelementptr inbounds %ArchxDictHdr, ptr %dha, i32 0, i32 5
  %avp_p = getelementptr inbounds %ArchxDictHdr, ptr %dha, i32 0, i32 6
  %bvp_p = getelementptr inbounds %ArchxDictHdr, ptr %dhb, i32 0, i32 6
  %akeys = load ptr, ptr %akp_p, align 8
  %avals = load ptr, ptr %avp_p, align 8
  %bvals = load ptr, ptr %bvp_p, align 8
  %is_dict_t = icmp eq i64 %ta, 6
  br label %dloop_cond
dloop_cond:
  %di = phi i64 [ 0, %dloop_init ], [ %di_next, %dloop_next ]
  %dmore = icmp slt i64 %di, %dla
  br i1 %dmore, label %dloop_body, label %ret_t
dloop_body:
  %ak_p = getelementptr inbounds %ArchxAny, ptr %akeys, i64 %di
  %ak = load %ArchxAny, ptr %ak_p, align 8
  %bidx = call fastcc i64 @archx_dict_lookup_any(i64 %wb1, %ArchxAny %ak)
  %bfound = icmp sge i64 %bidx, 0
  br i1 %bfound, label %dchk_val, label %ret_f
dchk_val:
  br i1 %is_dict_t, label %dchk_dv, label %dloop_next
dchk_dv:
  %av_p = getelementptr inbounds %ArchxAny, ptr %avals, i64 %di
  %bv_p = getelementptr inbounds %ArchxAny, ptr %bvals, i64 %bidx
  %av = load %ArchxAny, ptr %av_p, align 8
  %bv = load %ArchxAny, ptr %bv_p, align 8
  %veq = call fastcc i1 @archx_any_eq(%ArchxAny %av, %ArchxAny %bv)
  br i1 %veq, label %dloop_next, label %ret_f
dloop_next:
  %di_next = add nuw nsw i64 %di, 1 ; archx.proof kind=loop-bound value=%di_next site=runtime detail=container comparison loop index guarded by i < len <= MAX_ARRAY_LEN (2^47); +1 fits i64
  br label %dloop_cond
}}
"#
            );
        }

        if false && self.referenced_helpers.contains("archx_any_type_name") {
            let _ = write!(
                out,
                r#"
define private fastcc %ArchxStr @archx_any_type_name(%ArchxAny %v) {{
entry:
  %tag = extractvalue %ArchxAny %v, 0
  %is0 = icmp eq i64 %tag, 0
  br i1 %is0, label %t0, label %c1
t0:
  %s0 = call fastcc %ArchxStr @archx_str_from_slice(ptr @.tn.none, i64 8, ptr null)
  ret %ArchxStr %s0
c1:
  %is1 = icmp eq i64 %tag, 1
  br i1 %is1, label %t1, label %c2
t1:
  %s1 = call fastcc %ArchxStr @archx_str_from_slice(ptr @.tn.bool, i64 4, ptr null)
  ret %ArchxStr %s1
c2:
  %is2 = icmp eq i64 %tag, 2
  br i1 %is2, label %t2, label %c3
t2:
  %s2 = call fastcc %ArchxStr @archx_str_from_slice(ptr @.tn.int, i64 3, ptr null)
  ret %ArchxStr %s2
c3:
  %is3 = icmp eq i64 %tag, 3
  br i1 %is3, label %t3, label %c4
t3:
  %s3 = call fastcc %ArchxStr @archx_str_from_slice(ptr @.tn.float, i64 5, ptr null)
  ret %ArchxStr %s3
c4:
  %is4 = icmp eq i64 %tag, 4
  br i1 %is4, label %t4, label %c5
t4:
  %s4 = call fastcc %ArchxStr @archx_str_from_slice(ptr @.tn.str, i64 3, ptr null)
  ret %ArchxStr %s4
c5:
  %is5 = icmp eq i64 %tag, 5
  br i1 %is5, label %t5, label %c6
t5:
  %s5 = call fastcc %ArchxStr @archx_str_from_slice(ptr @.tn.list, i64 4, ptr null)
  ret %ArchxStr %s5
c6:
  %is6 = icmp eq i64 %tag, 6
  br i1 %is6, label %t6, label %c8
c8:
  ; AX-027: a boxed big int is still an `int`.
  %is8 = icmp eq i64 %tag, 8
  br i1 %is8, label %t2, label %c9
c9:
  ; AX-049: a first-class function value.
  %is9 = icmp eq i64 %tag, 9
  br i1 %is9, label %t9, label %c10
c10:
  ; AX-054: a boxed tuple (compat *args / tuple values).
  %is10 = icmp eq i64 %tag, 10
  br i1 %is10, label %t10, label %t7
t9:
  %s9 = call fastcc %ArchxStr @archx_str_from_slice(ptr @.tn.function, i64 8, ptr null)
  ret %ArchxStr %s9
t10:
  %s10 = call fastcc %ArchxStr @archx_str_from_slice(ptr @.tn.tuple, i64 5, ptr null)
  ret %ArchxStr %s10
t6:
  %s6 = call fastcc %ArchxStr @archx_str_from_slice(ptr @.tn.dict, i64 4, ptr null)
  ret %ArchxStr %s6
t7:
  %s7 = call fastcc %ArchxStr @archx_str_from_slice(ptr @.tn.set, i64 3, ptr null)
  ret %ArchxStr %s7
}}
"#
            );
        }

        if self.referenced_helpers.contains("archx_any_to_str") {
            // AX-027: the bigint arm needs the bigint runtime, present exactly when used_bigint.
            let (to_str_else, big_str_arm) = if self.used_bigint {
                (
                    "c8",
                    r#"c8:
  %is8 = icmp eq i64 %tag, 8
  br i1 %is8, label %s_big, label %s_other
s_big:
  %bpbig = inttoptr i64 %w2 to ptr
  %bb0 = insertvalue %ArchxBig poison, i64 %w1, 0
  %bb1 = insertvalue %ArchxBig %bb0, ptr %bpbig, 1
  %bs = call fastcc %ArchxStr @archx_bigint_to_str(%ArchxBig %bb1, ptr %reg)
  ret %ArchxStr %bs
"#,
                )
            } else {
                ("s_other", "")
            };
            let _ = write!(
                out,
                r#"
define private fastcc %ArchxStr @archx_any_to_str(%ArchxAny %v, ptr %reg) {{
entry:
  %tag = extractvalue %ArchxAny %v, 0
  %w1 = extractvalue %ArchxAny %v, 1
  %w2 = extractvalue %ArchxAny %v, 2
  %is0 = icmp eq i64 %tag, 0
  br i1 %is0, label %s_none, label %c1
s_none:
  %rn = call fastcc %ArchxStr @archx_str_from_slice(ptr @.str.none, i64 4, ptr %reg)
  ret %ArchxStr %rn
c1:
  %is1 = icmp eq i64 %tag, 1
  br i1 %is1, label %s_bool, label %c2
s_bool:
  %bt = icmp ne i64 %w1, 0
  %bp = select i1 %bt, ptr @.str.true, ptr @.str.false
  %bl = select i1 %bt, i64 4, i64 5
  %rb = call fastcc %ArchxStr @archx_str_from_slice(ptr %bp, i64 %bl, ptr %reg)
  ret %ArchxStr %rb
c2:
  %is2 = icmp eq i64 %tag, 2
  br i1 %is2, label %s_int, label %c3
s_int:
  %ri = call fastcc %ArchxStr @archx_str_from_int(i64 %w1, ptr %reg)
  ret %ArchxStr %ri
c3:
  %is3 = icmp eq i64 %tag, 3
  br i1 %is3, label %s_flt, label %c4
s_flt:
  %fv = bitcast i64 %w1 to double
  %rf = call fastcc %ArchxStr @archx_str_from_float(double %fv, ptr %reg)
  ret %ArchxStr %rf
c4:
  %is4 = icmp eq i64 %tag, 4
  br i1 %is4, label %s_str, label %{to_str_else}
{big_str_arm}s_str:
  %ss0 = insertvalue %ArchxStr poison, i64 %w1, 0
  %ss1 = insertvalue %ArchxStr %ss0, i64 %w2, 1
  %rc = call fastcc %ArchxStr @archx_str_clone(%ArchxStr %ss1)
  ret %ArchxStr %rc
s_other:
  %rt = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %v)
  ret %ArchxStr %rt
}}
"#
            );
        }

        if self.referenced_helpers.contains("archx_any_print") {
            emit_cstr_global(out, "@.any.setempty", "set()");
            // AX-027: as for to_str — the bigint arm exists exactly when the runtime does.
            let (print_else, big_print_arm) = if self.used_bigint {
                (
                    "c8",
                    r#"c8:
  %is8 = icmp eq i64 %tag, 8
  br i1 %is8, label %p_big, label %p_fnchk
p_big:
  %bp8 = inttoptr i64 %w2 to ptr
  %pb0 = insertvalue %ArchxBig poison, i64 %w1, 0
  %pb1 = insertvalue %ArchxBig %pb0, ptr %bp8, 1
  %pbs = call fastcc %ArchxStr @archx_bigint_to_str(%ArchxBig %pb1, ptr null)
  call fastcc void @archx_str_print(%ArchxStr %pbs, i1 false)
  call fastcc void @archx_str_drop(%ArchxStr %pbs)
  br label %finish_nl
"#,
                )
            } else {
                ("p_fnchk", "")
            };
            const BOXED_PRINT_ARM: &str = r#"p_boxed:
  %bpch1 = call i32 @putchar(i32 60)
  %bpdesc = inttoptr i64 %w2 to ptr
  %bpnp_slot = getelementptr inbounds { ptr, ptr, i64, i64, i64 }, ptr %bpdesc, i32 0, i32 1
  %bpnp = load ptr, ptr %bpnp_slot, align 8
  %bpbnl_slot = getelementptr inbounds { ptr, ptr, i64, i64, i64 }, ptr %bpdesc, i32 0, i32 2
  %bpbnl = load i64, ptr %bpbnl_slot, align 8
  %bpname = call fastcc %ArchxStr @archx_str_from_slice(ptr %bpnp, i64 %bpbnl, ptr null)
  call fastcc void @archx_str_print(%ArchxStr %bpname, i1 false)
  call fastcc void @archx_str_drop(%ArchxStr %bpname)
  %bpch3 = call i32 @putchar(i32 62)
  br label %finish_nl
"#;
            let gen_print_arm = if self.used_generator {
                format!(
                    "br i1 %is_user, label %p_user, label %p_chk_boxed\np_chk_boxed:\n  %is_boxed = icmp eq i64 %tag, 12\n  br i1 %is_boxed, label %p_boxed, label %p_genchk\np_genchk:\n  %p_is_gen = icmp eq i64 %tag, 13\n  br i1 %p_is_gen, label %p_gen, label %p_dictset\np_gen:\n  %p_cgen = call i32 (ptr, ...) @printf(ptr @.fmt.str.elem, ptr @.gen.repr)\n  br label %finish_nl\n{BOXED_PRINT_ARM}"
                )
            } else {
                format!(
                    "br i1 %is_user, label %p_user, label %p_chk_boxed\np_chk_boxed:\n  %is_boxed = icmp eq i64 %tag, 12\n  br i1 %is_boxed, label %p_boxed, label %p_dictset\n{BOXED_PRINT_ARM}"
                )
            };
            let str_print_arm = if self.dialect.container_repr() {
                r#"br i1 %container, label %p_str_repr, label %p_str_plain
p_str_plain:
  call fastcc void @archx_str_print(%ArchxStr %ss1, i1 false)
  br label %finish_nl
p_str_repr:
  call fastcc void @archx_str_print_repr(%ArchxStr %ss1)
  br label %finish_nl"#
            } else {
                r#"call fastcc void @archx_str_print(%ArchxStr %ss1, i1 false)
  br label %finish_nl"#
            };
            let _ = write!(
                out,
                r#"
define private fastcc void @archx_any_print(%ArchxAny %v, i1 %newline, i1 %container) {{
entry:
  %tag = extractvalue %ArchxAny %v, 0
  %w1 = extractvalue %ArchxAny %v, 1
  %w2 = extractvalue %ArchxAny %v, 2
  %is0 = icmp eq i64 %tag, 0
  br i1 %is0, label %p_none, label %c1
p_none:
  %cn = call i32 (ptr, ...) @printf(ptr @.fmt.str.elem, ptr @.str.none)
  br label %finish_nl
c1:
  %is1 = icmp eq i64 %tag, 1
  br i1 %is1, label %p_bool, label %c2
p_bool:
  %bt = icmp ne i64 %w1, 0
  %bp = select i1 %bt, ptr @.str.true, ptr @.str.false
  %cb = call i32 (ptr, ...) @printf(ptr @.fmt.str.elem, ptr %bp)
  br label %finish_nl
c2:
  %is2 = icmp eq i64 %tag, 2
  br i1 %is2, label %p_int, label %c3
p_int:
  %ci = call i32 (ptr, ...) @printf(ptr @.fmt.int.elem, i64 %w1)
  br label %finish_nl
c3:
  %is3 = icmp eq i64 %tag, 3
  br i1 %is3, label %p_flt, label %c4
p_flt:
  %fv = bitcast i64 %w1 to double
  call fastcc void @archx_print_float(double %fv, i1 false)
  br label %finish_nl
c4:
  %is4 = icmp eq i64 %tag, 4
  br i1 %is4, label %p_str, label %c5
p_str:
  %ss0 = insertvalue %ArchxStr poison, i64 %w1, 0
  %ss1 = insertvalue %ArchxStr %ss0, i64 %w2, 1
  {str_print_arm}
c5:
  %is5 = icmp eq i64 %tag, 5
  br i1 %is5, label %p_list, label %c5b
c5b:
  %is10 = icmp eq i64 %tag, 10
  br i1 %is10, label %p_tuple, label %{print_else}
{big_print_arm}p_tuple:
  %to = call i32 @putchar(i32 40)
  %traw = and i64 %w1, -4
  %tp = inttoptr i64 %traw to ptr
  %tvec = load %ArchxVec, ptr %tp, align 8
  %tlen = extractvalue %ArchxVec %tvec, 0
  %tdat = extractvalue %ArchxVec %tvec, 2
  br label %tt_cond
tt_cond:
  %ti = phi i64 [ 0, %p_tuple ], [ %ti_next, %tt_elem ]
  %tmore = icmp slt i64 %ti, %tlen
  br i1 %tmore, label %tt_body, label %tt_done
tt_body:
  %tgt0 = icmp sgt i64 %ti, 0
  br i1 %tgt0, label %tt_sep, label %tt_elem
tt_sep:
  %tsc = call i32 (ptr, ...) @printf(ptr @.fmt.sep)
  br label %tt_elem
tt_elem:
  %tep = getelementptr inbounds %ArchxAny, ptr %tdat, i64 %ti
  %te = load %ArchxAny, ptr %tep, align 8
  call fastcc void @archx_any_print(%ArchxAny %te, i1 false, i1 true)
  %ti_next = add nuw nsw i64 %ti, 1 ; archx.proof kind=loop-bound value=%ti_next site=runtime detail=tuple print loop index guarded by i < len <= MAX_ARRAY_LEN (2^47); +1 fits i64
  br label %tt_cond
tt_done:
  %tone = icmp eq i64 %tlen, 1
  br i1 %tone, label %tt_comma, label %tt_close
tt_comma:
  %tcm = call i32 @putchar(i32 44)
  br label %tt_close
tt_close:
  %tc = call i32 @putchar(i32 41)
  br label %finish_nl
p_list:
  %lo = call i32 (ptr, ...) @printf(ptr @.fmt.lbrack)
  %lraw = and i64 %w1, -4
  %lp = inttoptr i64 %lraw to ptr
  %lvec = load %ArchxVec, ptr %lp, align 8
  %llen = extractvalue %ArchxVec %lvec, 0
  %ldat = extractvalue %ArchxVec %lvec, 2
  br label %ll_cond
ll_cond:
  %li = phi i64 [ 0, %p_list ], [ %li_next, %ll_elem ]
  %lmore = icmp slt i64 %li, %llen
  br i1 %lmore, label %ll_body, label %ll_done
ll_body:
  %lgt0 = icmp sgt i64 %li, 0
  br i1 %lgt0, label %ll_sep, label %ll_elem
ll_sep:
  %lsc = call i32 (ptr, ...) @printf(ptr @.fmt.sep)
  br label %ll_elem
ll_elem:
  %lep = getelementptr inbounds %ArchxAny, ptr %ldat, i64 %li
  %le = load %ArchxAny, ptr %lep, align 8
  call fastcc void @archx_any_print(%ArchxAny %le, i1 false, i1 true)
  %li_next = add nuw nsw i64 %li, 1 ; archx.proof kind=loop-bound value=%li_next site=runtime detail=container print loop index guarded by i < len <= MAX_ARRAY_LEN (2^47); +1 fits i64
  br label %ll_cond
ll_done:
  %lc = call i32 (ptr, ...) @printf(ptr @.fmt.rbrack.inline)
  br label %finish_nl
p_fnchk:
  %is_fn = icmp eq i64 %tag, 9
  br i1 %is_fn, label %p_fn, label %p_chk_user
p_chk_user:
  %is_user = icmp eq i64 %tag, 11
  {gen_print_arm}
p_fn:
  %cfn = call i32 (ptr, ...) @printf(ptr @.fmt.str.elem, ptr @.fn.repr)
  br label %finish_nl
p_user:
  %upch = call i32 @putchar(i32 60)
  %unstr = call fastcc %ArchxStr @archx_any_user_type_name(i64 %w2)
  call fastcc void @archx_str_print(%ArchxStr %unstr, i1 false)
  call fastcc void @archx_str_drop(%ArchxStr %unstr)
  %upch2 = call i32 @putchar(i32 62)
  br label %finish_nl
p_dictset:
  %draw = and i64 %w1, -4
  %dz = icmp eq i64 %draw, 0
  %is_set0 = icmp eq i64 %tag, 7
  br i1 %dz, label %ds_zero, label %ds_load
ds_zero:
  br label %ds_after
ds_load:
  %dh = inttoptr i64 %draw to ptr
  %dlen = load i64, ptr %dh, align 8
  %dkp = getelementptr inbounds %ArchxDictHdr, ptr %dh, i32 0, i32 5
  %dvp = getelementptr inbounds %ArchxDictHdr, ptr %dh, i32 0, i32 6
  %dkeys = load ptr, ptr %dkp, align 8
  %dvals = load ptr, ptr %dvp, align 8
  br label %ds_after
ds_after:
  %dlen_p = phi i64 [ 0, %ds_zero ], [ %dlen, %ds_load ]
  %dkeys_p = phi ptr [ null, %ds_zero ], [ %dkeys, %ds_load ]
  %dvals_p = phi ptr [ null, %ds_zero ], [ %dvals, %ds_load ]
  %dlen0 = icmp eq i64 %dlen_p, 0
  %empty_set = and i1 %is_set0, %dlen0
  br i1 %empty_set, label %ds_setempty, label %ds_open
ds_setempty:
  %cse = call i32 (ptr, ...) @printf(ptr @.fmt.str.elem, ptr @.any.setempty)
  br label %finish_nl
ds_open:
  %do = call i32 (ptr, ...) @printf(ptr @.fmt.lbrace)
  %is_d = icmp eq i64 %tag, 6
  br label %dd_cond
dd_cond:
  %di = phi i64 [ 0, %ds_open ], [ %di_next, %dd_next ]
  %dmore = icmp slt i64 %di, %dlen_p
  br i1 %dmore, label %dd_body, label %dd_done
dd_body:
  %dgt0 = icmp sgt i64 %di, 0
  br i1 %dgt0, label %dd_sep, label %dd_key
dd_sep:
  %dsc = call i32 (ptr, ...) @printf(ptr @.fmt.sep)
  br label %dd_key
dd_key:
  %dk_e = getelementptr inbounds %ArchxAny, ptr %dkeys_p, i64 %di
  %dkv = load %ArchxAny, ptr %dk_e, align 8
  call fastcc void @archx_any_print(%ArchxAny %dkv, i1 false, i1 true)
  br i1 %is_d, label %dd_val, label %dd_next
dd_val:
  %dcol = call i32 (ptr, ...) @printf(ptr @.fmt.colon)
  %dv_e = getelementptr inbounds %ArchxAny, ptr %dvals_p, i64 %di
  %dvv = load %ArchxAny, ptr %dv_e, align 8
  call fastcc void @archx_any_print(%ArchxAny %dvv, i1 false, i1 true)
  br label %dd_next
dd_next:
  %di_next = add nuw nsw i64 %di, 1 ; archx.proof kind=loop-bound value=%di_next site=runtime detail=container print loop index guarded by i < len <= MAX_ARRAY_LEN (2^47); +1 fits i64
  br label %dd_cond
dd_done:
  %dc = call i32 (ptr, ...) @printf(ptr @.fmt.rbrace)
  br label %finish_nl
finish_nl:
  br i1 %newline, label %do_nl, label %ret_done
do_nl:
  %cnl = call i32 (ptr, ...) @printf(ptr @.fmt.nl)
  br label %ret_done
ret_done:
  ret void
}}
"#
            );
        }

        if self.referenced_helpers.contains("archx_any_len") {
            // AX-028: a boxed str measures code points in compat, bytes in native.
            let str_arm = if self.dialect.str_code_points() {
                r#"l_str:
  %w2 = extractvalue %ArchxAny %v, 2
  %ss0 = insertvalue %ArchxStr poison, i64 %w1, 0
  %ss1 = insertvalue %ArchxStr %ss0, i64 %w2, 1
  %slen = call fastcc i64 @archx_str_cp_len(%ArchxStr %ss1)
  ret i64 %slen"#
            } else {
                r#"l_str:
  %slen = and i64 %w1, 4294967295
  ret i64 %slen"#
            };
            let _ = write!(
                out,
                r#"
define private fastcc i64 @archx_any_len(%ArchxAny %v) {{
entry:
  %tag = extractvalue %ArchxAny %v, 0
  %w1 = extractvalue %ArchxAny %v, 1
  %is4 = icmp eq i64 %tag, 4
  br i1 %is4, label %l_str, label %chk_cont
{str_arm}
chk_cont:
  %ge5 = icmp uge i64 %tag, 5
  %le7 = icmp ule i64 %tag, 7
  %ok0 = and i1 %ge5, %le7
  %is10 = icmp eq i64 %tag, 10
  %ok = or i1 %ok0, %is10
  br i1 %ok, label %l_cont, label %bad
l_cont:
  %raw = and i64 %w1, -4
  %z = icmp eq i64 %raw, 0
  br i1 %z, label %ret0, label %load_l
ret0:
  ret i64 0
load_l:
  %p = inttoptr i64 %raw to ptr
  %l = load i64, ptr %p, align 8
  ret i64 %l
bad:
  %bm = call fastcc %ArchxStr @archx_any_error_msg(i64 33, %ArchxAny %v, %ArchxAny %v)
  call fastcc void @archx_any_fail(i64 10, %ArchxStr %bm)
  ret i64 0
}}
"#
            );
        }

        if false && self.referenced_helpers.contains("archx_any_get_idx") {
            // AX-028: indexing a boxed str counts code points in compat.
            let str_idx_arm = if self.dialect.str_code_points() {
                r#"g_str:
  %ss0 = insertvalue %ArchxStr poison, i64 %tw1, 0
  %ss1 = insertvalue %ArchxStr %ss0, i64 %tw2, 1
  %ch = call fastcc %ArchxStr @archx_str_cp_at(%ArchxStr %ss1, i64 %iw1)
  %cw0 = extractvalue %ArchxStr %ch, 0
  %cw1 = extractvalue %ArchxStr %ch, 1
  %ar0 = insertvalue %ArchxAny { i64 4, i64 0, i64 0 }, i64 %cw0, 1
  %ar1 = insertvalue %ArchxAny %ar0, i64 %cw1, 2
  ret %ArchxAny %ar1"#
            } else {
                r#"g_str:
  %slen = and i64 %tw1, 4294967295
  %sneg = icmp slt i64 %iw1, 0
  %sadj = add i64 %iw1, %slen
  %seff = select i1 %sneg, i64 %sadj, i64 %iw1
  %soob = icmp uge i64 %seff, %slen
  br i1 %soob, label %gs_oob, label %gs_ok
gs_oob:
  call void @archx_bounds_fail(i64 %iw1, i64 %slen)
  unreachable
gs_ok:
  %ss0 = insertvalue %ArchxStr poison, i64 %tw1, 0
  %ss1 = insertvalue %ArchxStr %ss0, i64 %tw2, 1
  %ch = call fastcc %ArchxStr @archx_str_byte_at(%ArchxStr %ss1, i64 %seff)
  %cw0 = extractvalue %ArchxStr %ch, 0
  %cw1 = extractvalue %ArchxStr %ch, 1
  %ar0 = insertvalue %ArchxAny { i64 4, i64 0, i64 0 }, i64 %cw0, 1
  %ar1 = insertvalue %ArchxAny %ar0, i64 %cw1, 2
  ret %ArchxAny %ar1"#
            };
            let _ = write!(
                out,
                r#"
define private fastcc %ArchxAny @archx_any_get_idx(%ArchxAny %target, %ArchxAny %idx) {{
entry:
  %ttag = extractvalue %ArchxAny %target, 0
  %tw1 = extractvalue %ArchxAny %target, 1
  %tw2 = extractvalue %ArchxAny %target, 2
  %itag = extractvalue %ArchxAny %idx, 0
  %iw1 = extractvalue %ArchxAny %idx, 1
  %is_list5 = icmp eq i64 %ttag, 5
  %is_list10 = icmp eq i64 %ttag, 10
  %is_list = or i1 %is_list5, %is_list10
  br i1 %is_list, label %g_list, label %chk_dict
g_list:
  %i_ok = icmp eq i64 %itag, 2
  br i1 %i_ok, label %gl_idx, label %bad_idx
gl_idx:
  %lraw = and i64 %tw1, -4
  %lp = inttoptr i64 %lraw to ptr
  %lvec = load %ArchxVec, ptr %lp, align 8
  %llen = extractvalue %ArchxVec %lvec, 0
  %neg = icmp slt i64 %iw1, 0
  %adj = add i64 %iw1, %llen
  %eff = select i1 %neg, i64 %adj, i64 %iw1
  %oob = icmp uge i64 %eff, %llen
  br i1 %oob, label %gl_oob, label %gl_ok
gl_oob:
  call void @archx_bounds_fail(i64 %iw1, i64 %llen)
  unreachable
gl_ok:
  %ldat = extractvalue %ArchxVec %lvec, 2
  %ep = getelementptr inbounds %ArchxAny, ptr %ldat, i64 %eff
  %ev = load %ArchxAny, ptr %ep, align 8
  %ec = call fastcc %ArchxAny @archx_any_clone(%ArchxAny %ev)
  ret %ArchxAny %ec
chk_dict:
  %is_dict = icmp eq i64 %ttag, 6
  br i1 %is_dict, label %g_dict, label %chk_str
g_dict:
  %didx = call fastcc i64 @archx_dict_lookup_any(i64 %tw1, %ArchxAny %idx)
  %dfound = icmp sge i64 %didx, 0
  br i1 %dfound, label %gd_ok, label %gd_miss
gd_miss:
  call void @archx_key_fail()
  unreachable
gd_ok:
  %draw = and i64 %tw1, -4
  %dh = inttoptr i64 %draw to ptr
  %dvp = getelementptr inbounds %ArchxDictHdr, ptr %dh, i32 0, i32 6
  %dvals = load ptr, ptr %dvp, align 8
  %vp = getelementptr inbounds %ArchxAny, ptr %dvals, i64 %didx
  %vv = load %ArchxAny, ptr %vp, align 8
  %vc = call fastcc %ArchxAny @archx_any_clone(%ArchxAny %vv)
  ret %ArchxAny %vc
chk_str:
  %is_str = icmp eq i64 %ttag, 4
  %si_ok = icmp eq i64 %itag, 2
  %sok = and i1 %is_str, %si_ok
  br i1 %sok, label %g_str, label %bad_idx
{str_idx_arm}
bad_idx:
  call void @archx_type_fail(ptr @.any.badidx)
  unreachable
}}
"#
            );
        }

        if false && self.referenced_helpers.contains("archx_any_set_idx") {
            let _ = write!(
                out,
                r#"
define private fastcc void @archx_any_set_idx(%ArchxAny %target, %ArchxAny %idx, %ArchxAny %val) {{
entry:
  %ttag = extractvalue %ArchxAny %target, 0
  %tw1 = extractvalue %ArchxAny %target, 1
  %itag = extractvalue %ArchxAny %idx, 0
  %iw1 = extractvalue %ArchxAny %idx, 1
  %is_list = icmp eq i64 %ttag, 5
  br i1 %is_list, label %s_list, label %chk_dict
s_list:
  %i_ok = icmp eq i64 %itag, 2
  br i1 %i_ok, label %sl_do, label %bad_idx
sl_do:
  %lraw = and i64 %tw1, -4
  %lp = inttoptr i64 %lraw to ptr
  %lvec = load %ArchxVec, ptr %lp, align 8
  %llen = extractvalue %ArchxVec %lvec, 0
  %neg = icmp slt i64 %iw1, 0
  %adj = add i64 %iw1, %llen
  %eff = select i1 %neg, i64 %adj, i64 %iw1
  %oob = icmp uge i64 %eff, %llen
  br i1 %oob, label %sl_oob, label %sl_ok
sl_oob:
  call void @archx_bounds_fail(i64 %iw1, i64 %llen)
  unreachable
sl_ok:
  %ldat = extractvalue %ArchxVec %lvec, 2
  %ep = getelementptr inbounds %ArchxAny, ptr %ldat, i64 %eff
  %old = load %ArchxAny, ptr %ep, align 8
  %vc = call fastcc %ArchxAny @archx_any_clone(%ArchxAny %val)
  call fastcc void @archx_any_drop(%ArchxAny %old)
  store %ArchxAny %vc, ptr %ep, align 8
  ret void
chk_dict:
  %is_dict = icmp eq i64 %ttag, 6
  br i1 %is_dict, label %s_dict, label %bad_idx
s_dict:
  %up = call fastcc {{ i64, i1 }} @archx_dict_upsert_any(i64 %tw1, %ArchxAny %idx)
  %didx = extractvalue {{ i64, i1 }} %up, 0
  %existed = extractvalue {{ i64, i1 }} %up, 1
  %draw = and i64 %tw1, -4
  %dh = inttoptr i64 %draw to ptr
  %dvp = getelementptr inbounds %ArchxDictHdr, ptr %dh, i32 0, i32 6
  %dvals = load ptr, ptr %dvp, align 8
  %vp = getelementptr inbounds %ArchxAny, ptr %dvals, i64 %didx
  %vc2 = call fastcc %ArchxAny @archx_any_clone(%ArchxAny %val)
  br i1 %existed, label %sd_drop_old, label %sd_store
sd_drop_old:
  %oldv = load %ArchxAny, ptr %vp, align 8
  call fastcc void @archx_any_drop(%ArchxAny %oldv)
  br label %sd_store
sd_store:
  store %ArchxAny %vc2, ptr %vp, align 8
  ret void
bad_idx:
  call void @archx_type_fail(ptr @.any.badidx)
  unreachable
}}
"#
            );
        }

        if false && self.referenced_helpers.contains("archx_any_in") {
            let _ = write!(
                out,
                r#"
define private fastcc i1 @archx_any_in(%ArchxAny %needle, %ArchxAny %hay) {{
entry:
  %htag = extractvalue %ArchxAny %hay, 0
  %hw1 = extractvalue %ArchxAny %hay, 1
  %hw2 = extractvalue %ArchxAny %hay, 2
  %is_list5 = icmp eq i64 %htag, 5
  %is_list10 = icmp eq i64 %htag, 10
  %is_list = or i1 %is_list5, %is_list10
  br i1 %is_list, label %in_list, label %chk_ds
in_list:
  %lraw = and i64 %hw1, -4
  %lp = inttoptr i64 %lraw to ptr
  %lvec = load %ArchxVec, ptr %lp, align 8
  %llen = extractvalue %ArchxVec %lvec, 0
  %ldat = extractvalue %ArchxVec %lvec, 2
  br label %ll_cond
ll_cond:
  %li = phi i64 [ 0, %in_list ], [ %li_next, %ll_next ]
  %lmore = icmp slt i64 %li, %llen
  br i1 %lmore, label %ll_body, label %ret_f
ll_body:
  %ep = getelementptr inbounds %ArchxAny, ptr %ldat, i64 %li
  %ev = load %ArchxAny, ptr %ep, align 8
  %eq = call fastcc i1 @archx_any_eq(%ArchxAny %needle, %ArchxAny %ev)
  br i1 %eq, label %ret_t, label %ll_next
ll_next:
  %li_next = add nuw nsw i64 %li, 1 ; archx.proof kind=loop-bound value=%li_next site=runtime detail=container membership loop index guarded by i < len <= MAX_ARRAY_LEN (2^47); +1 fits i64
  br label %ll_cond
chk_ds:
  %is_d = icmp eq i64 %htag, 6
  %is_s = icmp eq i64 %htag, 7
  %is_ds = or i1 %is_d, %is_s
  br i1 %is_ds, label %in_ds, label %chk_str
in_ds:
  %didx = call fastcc i64 @archx_dict_lookup_any(i64 %hw1, %ArchxAny %needle)
  %fnd = icmp sge i64 %didx, 0
  ret i1 %fnd
chk_str:
  %nt = extractvalue %ArchxAny %needle, 0
  %is_hs = icmp eq i64 %htag, 4
  %is_ns = icmp eq i64 %nt, 4
  %both_s = and i1 %is_hs, %is_ns
  br i1 %both_s, label %in_str, label %bad
in_str:
  %nw1 = extractvalue %ArchxAny %needle, 1
  %nw2 = extractvalue %ArchxAny %needle, 2
  %hs0 = insertvalue %ArchxStr poison, i64 %hw1, 0
  %hs = insertvalue %ArchxStr %hs0, i64 %hw2, 1
  %ns0 = insertvalue %ArchxStr poison, i64 %nw1, 0
  %ns = insertvalue %ArchxStr %ns0, i64 %nw2, 1
  %pos = call fastcc i64 @archx_str_find(%ArchxStr %hs, %ArchxStr %ns)
  %sfnd = icmp sge i64 %pos, 0
  ret i1 %sfnd
ret_t:
  ret i1 true
ret_f:
  ret i1 false
bad:
  call void @archx_type_fail(ptr @.any.badin)
  unreachable
}}
"#
            );
        }

        if false && self.referenced_helpers.contains("archx_any_neg") {
            let _ = write!(
                out,
                r#"
define private fastcc %ArchxAny @archx_any_neg(%ArchxAny %v) {{
entry:
  %tag = extractvalue %ArchxAny %v, 0
  %w1 = extractvalue %ArchxAny %v, 1
  %le2 = icmp uge i64 %tag, 1
  %le2b = icmp ule i64 %tag, 2
  %is_i = and i1 %le2, %le2b
  br i1 %is_i, label %n_int, label %chk_f
n_int:
  %ni = sub i64 0, %w1
  %ri = insertvalue %ArchxAny {{ i64 2, i64 0, i64 0 }}, i64 %ni, 1
  ret %ArchxAny %ri
chk_f:
  %is_f = icmp eq i64 %tag, 3
  br i1 %is_f, label %n_flt, label %bad
n_flt:
  %fv = bitcast i64 %w1 to double
  %nf = fneg double %fv
  %nfi = bitcast double %nf to i64
  %rf = insertvalue %ArchxAny {{ i64 3, i64 0, i64 0 }}, i64 %nfi, 1
  ret %ArchxAny %rf
bad:
  call void @archx_type_fail(ptr @.any.badop)
  unreachable
}}
"#
            );
        }

        if false && self.referenced_helpers.contains("archx_any_cmp") {
            let _ = write!(
                out,
                r#"
define private fastcc i1 @archx_any_cmp(%ArchxAny %a, %ArchxAny %b, i64 %op) {{
entry:
  %ta = extractvalue %ArchxAny %a, 0
  %tb = extractvalue %ArchxAny %b, 0
  %wa1 = extractvalue %ArchxAny %a, 1
  %wb1 = extractvalue %ArchxAny %b, 1
  %na1 = icmp uge i64 %ta, 1
  %na2 = icmp ule i64 %ta, 3
  %na = and i1 %na1, %na2
  %nb1 = icmp uge i64 %tb, 1
  %nb2 = icmp ule i64 %tb, 3
  %nb = and i1 %nb1, %nb2
  %both_num = and i1 %na, %nb
  br i1 %both_num, label %num_cmp, label %bad
num_cmp:
  %fa_is = icmp eq i64 %ta, 3
  %fb_is = icmp eq i64 %tb, 3
  %any_f = or i1 %fa_is, %fb_is
  br i1 %any_f, label %f_cmp, label %i_cmp
i_cmp:
  %ilt = icmp slt i64 %wa1, %wb1
  %igt = icmp sgt i64 %wa1, %wb1
  %ile = icmp sle i64 %wa1, %wb1
  %ige = icmp sge i64 %wa1, %wb1
  %is0 = icmp eq i64 %op, 0
  %is1 = icmp eq i64 %op, 1
  %is2 = icmp eq i64 %op, 2
  %r01 = select i1 %is0, i1 %ilt, i1 %igt
  %r012 = select i1 %is2, i1 %ile, i1 %r01
  %is3 = icmp eq i64 %op, 3
  %ri = select i1 %is3, i1 %ige, i1 %r012
  ret i1 %ri
f_cmp:
  %da_b = bitcast i64 %wa1 to double
  %da_i = sitofp i64 %wa1 to double
  %da = select i1 %fa_is, double %da_b, double %da_i
  %db_b = bitcast i64 %wb1 to double
  %db_i = sitofp i64 %wb1 to double
  %db = select i1 %fb_is, double %db_b, double %db_i
  %flt = fcmp olt double %da, %db
  %fgt = fcmp ogt double %da, %db
  %fle = fcmp ole double %da, %db
  %fge = fcmp oge double %da, %db
  %fs0 = icmp eq i64 %op, 0
  %fs2 = icmp eq i64 %op, 2
  %fs3 = icmp eq i64 %op, 3
  %fr01 = select i1 %fs0, i1 %flt, i1 %fgt
  %fr012 = select i1 %fs2, i1 %fle, i1 %fr01
  %rf = select i1 %fs3, i1 %fge, i1 %fr012
  ret i1 %rf
bad:
  call void @archx_type_fail(ptr @.any.badop)
  unreachable
}}
"#
            );
        }

        if false && self.referenced_helpers.contains("archx_any_binop") {
            let _ = write!(
                out,
                r#"
define private fastcc %ArchxAny @archx_any_binop(%ArchxAny %a, %ArchxAny %b, i64 %op, ptr %reg) {{
entry:
  %ta = extractvalue %ArchxAny %a, 0
  %tb = extractvalue %ArchxAny %b, 0
  %wa1 = extractvalue %ArchxAny %a, 1
  %wb1 = extractvalue %ArchxAny %b, 1
  %na1 = icmp uge i64 %ta, 1
  %na2 = icmp ule i64 %ta, 3
  %na = and i1 %na1, %na2
  %nb1 = icmp uge i64 %tb, 1
  %nb2 = icmp ule i64 %tb, 3
  %nb = and i1 %nb1, %nb2
  %both_num = and i1 %na, %nb
  br i1 %both_num, label %num_op, label %chk_str_op
num_op:
  %fa_is = icmp eq i64 %ta, 3
  %fb_is = icmp eq i64 %tb, 3
  %any_f = or i1 %fa_is, %fb_is
  br i1 %any_f, label %flt_op, label %int_op
int_op:
  %op_add = icmp eq i64 %op, 0
  br i1 %op_add, label %i_add, label %ic_sub
i_add:
  %va = add i64 %wa1, %wb1
  br label %ret_int
ic_sub:
  %op_sub = icmp eq i64 %op, 1
  br i1 %op_sub, label %i_sub, label %ic_mul
i_sub:
  %vs = sub i64 %wa1, %wb1
  br label %ret_int
ic_mul:
  %op_mul = icmp eq i64 %op, 2
  br i1 %op_mul, label %i_mul, label %ic_div
i_mul:
  %vm = mul i64 %wa1, %wb1
  br label %ret_int
ic_div:
  %op_pow = icmp eq i64 %op, 6
  br i1 %op_pow, label %i_pow, label %ic_divrem
i_pow:
  %neg_e = icmp slt i64 %wb1, 0
  br i1 %neg_e, label %pow_err, label %pow_loop_init
pow_err:
  call void @archx_neg_exp_fail()
  unreachable
pow_loop_init:
  br label %pow_cond
pow_cond:
  %pe = phi i64 [ %wb1, %pow_loop_init ], [ %pe_next, %pow_step ]
  %pacc = phi i64 [ 1, %pow_loop_init ], [ %pacc_next, %pow_step ]
  %pbase = phi i64 [ %wa1, %pow_loop_init ], [ %pbase_next, %pow_step ]
  %pgz = icmp sgt i64 %pe, 0
  br i1 %pgz, label %pow_step, label %ret_int_pow
pow_step:
  %odd = and i64 %pe, 1
  %is_odd = icmp ne i64 %odd, 0
  %pmul = mul i64 %pacc, %pbase
  %pacc_next = select i1 %is_odd, i64 %pmul, i64 %pacc
  %pbase_next = mul i64 %pbase, %pbase
  %pe_next = lshr i64 %pe, 1
  br label %pow_cond
ret_int_pow:
  br label %ret_int
ic_divrem:
  %is_bitwise = icmp uge i64 %op, 7
  br i1 %is_bitwise, label %ret_int_bw, label %div_chk
div_chk:
  %bz = icmp eq i64 %wb1, 0
  br i1 %bz, label %div_z, label %div_ok
div_z:
  call void @archx_div_zero_fail()
  unreachable
div_ok:
  %is_min = icmp eq i64 %wa1, -9223372036854775808
  %is_m1 = icmp eq i64 %wb1, -1
  %ovf_d = and i1 %is_min, %is_m1
  %safe_b = select i1 %ovf_d, i64 1, i64 %wb1
  %q = sdiv i64 %wa1, %safe_b
  %r = srem i64 %wa1, %safe_b
  %op_div = icmp eq i64 %op, 3
  br i1 %op_div, label %i_div, label %ic_fdiv
i_div:
  %vd = select i1 %ovf_d, i64 -9223372036854775808, i64 %q
  br label %ret_int
ic_fdiv:
  %op_fdiv = icmp eq i64 %op, 4
  %r_nz = icmp ne i64 %r, 0
  %xr = xor i64 %wa1, %safe_b
  %diff_s = icmp slt i64 %xr, 0
  %need_adj = and i1 %r_nz, %diff_s
  br i1 %op_fdiv, label %i_fdiv, label %i_mod
i_fdiv:
  %qm1 = sub i64 %q, 1
  %vfd = select i1 %need_adj, i64 %qm1, i64 %q
  br label %ret_int
i_mod:
  %radj = add i64 %r, %safe_b
  %vmd = select i1 %need_adj, i64 %radj, i64 %r
  br label %ret_int
ret_int_bw:
  %op_and = icmp eq i64 %op, 7
  br i1 %op_and, label %i_and, label %ic_or
i_and:
  %vand = and i64 %wa1, %wb1
  br label %ret_int
ic_or:
  %op_or = icmp eq i64 %op, 8
  br i1 %op_or, label %i_or, label %ic_xor
i_or:
  %vor = or i64 %wa1, %wb1
  br label %ret_int
ic_xor:
  %op_xor = icmp eq i64 %op, 9
  br i1 %op_xor, label %i_xor, label %ic_shl
i_xor:
  %vxor = xor i64 %wa1, %wb1
  br label %ret_int
ic_shl:
  %op_shl = icmp eq i64 %op, 10
  br i1 %op_shl, label %i_shl, label %i_shr
i_shl:
  ; shift counts are taken modulo 64, like LLVM's masked shift
  %shl_clamped = and i64 %wb1, 63
  %vshl = shl i64 %wa1, %shl_clamped
  br label %ret_int
i_shr:
  %shr_clamped = and i64 %wb1, 63
  %vshr = ashr i64 %wa1, %shr_clamped
  br label %ret_int
ret_int:
  %ival = phi i64 [ %va, %i_add ], [ %vs, %i_sub ], [ %vm, %i_mul ], [ %pacc, %ret_int_pow ], [ %vd, %i_div ], [ %vfd, %i_fdiv ], [ %vmd, %i_mod ], [ %vand, %i_and ], [ %vor, %i_or ], [ %vxor, %i_xor ], [ %vshl, %i_shl ], [ %vshr, %i_shr ]
  %ri = insertvalue %ArchxAny {{ i64 2, i64 0, i64 0 }}, i64 %ival, 1
  ret %ArchxAny %ri

flt_op:
  %da_b = bitcast i64 %wa1 to double
  %da_i = sitofp i64 %wa1 to double
  %da = select i1 %fa_is, double %da_b, double %da_i
  %db_b = bitcast i64 %wb1 to double
  %db_i = sitofp i64 %wb1 to double
  %db = select i1 %fb_is, double %db_b, double %db_i
  %f_add = icmp eq i64 %op, 0
  br i1 %f_add, label %fl_add, label %fc_sub
fl_add:
  %fva = fadd double %da, %db
  br label %ret_flt
fc_sub:
  %f_sub = icmp eq i64 %op, 1
  br i1 %f_sub, label %fl_sub, label %fc_mul
fl_sub:
  %fvs = fsub double %da, %db
  br label %ret_flt
fc_mul:
  %f_mul = icmp eq i64 %op, 2
  br i1 %f_mul, label %fl_mul, label %fc_pow
fl_mul:
  %fvm = fmul double %da, %db
  br label %ret_flt
fc_pow:
  %f_pow = icmp eq i64 %op, 6
  br i1 %f_pow, label %fl_pow, label %fc_div
fl_pow:
  %fvp = call double @pow(double %da, double %db)
  br label %ret_flt
fc_div:
  %fbz = fcmp oeq double %db, 0.0
  br i1 %fbz, label %fdiv_z, label %fc_div_ok
fdiv_z:
  call void @archx_div_zero_fail()
  unreachable
fc_div_ok:
  %fq = fdiv double %da, %db
  %f_div = icmp eq i64 %op, 3
  br i1 %f_div, label %fl_div, label %fc_fdiv
fl_div:
  br label %ret_flt
fc_fdiv:
  %fflr = call double @llvm.floor.f64(double %fq)
  %f_fdiv = icmp eq i64 %op, 4
  br i1 %f_fdiv, label %fl_fdiv, label %fl_mod
fl_fdiv:
  br label %ret_flt
fl_mod:
  %fmulq = fmul double %fflr, %db
  %fmod = fsub double %da, %fmulq
  br label %ret_flt
ret_flt:
  %fval = phi double [ %fva, %fl_add ], [ %fvs, %fl_sub ], [ %fvm, %fl_mul ], [ %fvp, %fl_pow ], [ %fq, %fl_div ], [ %fflr, %fl_fdiv ], [ %fmod, %fl_mod ]
  %fbits = bitcast double %fval to i64
  %rf = insertvalue %ArchxAny {{ i64 3, i64 0, i64 0 }}, i64 %fbits, 1
  ret %ArchxAny %rf

chk_str_op:
  %wa2 = extractvalue %ArchxAny %a, 2
  %wb2 = extractvalue %ArchxAny %b, 2
  %sa_is = icmp eq i64 %ta, 4
  %sb_is = icmp eq i64 %tb, 4
  %op0 = icmp eq i64 %op, 0
  %both_s = and i1 %sa_is, %sb_is
  %s_cat = and i1 %op0, %both_s
  br i1 %s_cat, label %do_scat, label %chk_srep
do_scat:
  %sa0 = insertvalue %ArchxStr poison, i64 %wa1, 0
  %sa = insertvalue %ArchxStr %sa0, i64 %wa2, 1
  %sb0 = insertvalue %ArchxStr poison, i64 %wb1, 0
  %sb = insertvalue %ArchxStr %sb0, i64 %wb2, 1
  %sc = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %sa, %ArchxStr %sb, ptr %reg)
  %sc0 = extractvalue %ArchxStr %sc, 0
  %sc1 = extractvalue %ArchxStr %sc, 1
  %rsc0 = insertvalue %ArchxAny {{ i64 4, i64 0, i64 0 }}, i64 %sc0, 1
  %rsc = insertvalue %ArchxAny %rsc0, i64 %sc1, 2
  ret %ArchxAny %rsc
chk_srep:
  %op2 = icmp eq i64 %op, 2
  %bi_is = icmp eq i64 %tb, 2
  %ai_is = icmp eq i64 %ta, 2
  %sr1 = and i1 %sa_is, %bi_is
  %sr2 = and i1 %ai_is, %sb_is
  %sr_any = or i1 %sr1, %sr2
  %do_sr = and i1 %op2, %sr_any
  br i1 %do_sr, label %srep_do, label %bad_op
srep_do:
  %r_sw0 = select i1 %sa_is, i64 %wa1, i64 %wb1
  %r_sw1 = select i1 %sa_is, i64 %wa2, i64 %wb2
  %r_cnt = select i1 %sa_is, i64 %wb1, i64 %wa1
  %rs0 = insertvalue %ArchxStr poison, i64 %r_sw0, 0
  %rs = insertvalue %ArchxStr %rs0, i64 %r_sw1, 1
  %rr = call fastcc %ArchxStr @archx_str_repeat(%ArchxStr %rs, i64 %r_cnt, ptr %reg)
  %rr0 = extractvalue %ArchxStr %rr, 0
  %rr1 = extractvalue %ArchxStr %rr, 1
  %rrr0 = insertvalue %ArchxAny {{ i64 4, i64 0, i64 0 }}, i64 %rr0, 1
  %rrr = insertvalue %ArchxAny %rrr0, i64 %rr1, 2
  ret %ArchxAny %rrr
bad_op:
  call void @archx_type_fail(ptr @.any.badop)
  unreachable
}}
"#
            );
        }

    }


}
