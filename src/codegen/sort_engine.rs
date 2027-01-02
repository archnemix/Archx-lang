//! The merge-sort engine: keyed Schwartzian-transform records, run detection, and the
//! bottom-up merge network with per-kind inline comparators.
//!
//! Split out of `sort.rs`: everything here serves `emit_keyed_sort` / `emit_merge_sort`,
//! called by the entry points (`gen_sorted`, `gen_list_sort`, `sort_list`) that stayed behind.

use std::fmt::Write as _;

use crate::ast::*;
use crate::diag::{Diagnostic, Result, Span};

use super::sort::*;
use super::*;

impl Codegen {
    // ---------------- Keyed: planar Schwartzian transform -------------------

    #[allow(clippy::too_many_arguments)]
    pub(super) fn emit_keyed_sort(
        &mut self,
        elem_ty: &Type,
        data: &str,
        len: &str,
        reverse: bool,
        spec: &LambdaSpec,
        span: Span,
        out: &mut String,
    ) -> Result<()> {
        // 1. Key type: probe the key expression against the first element.
        let elem_ir = ir_type(elem_ty);
        let probe = self.next_tmp();
        let _ = writeln!(out, "  {probe} = load {elem_ir}, ptr {data}, align 8");
        let saved = self.lookup_var(&spec.param).cloned();
        self.bind_probe(&spec.param, elem_ty.clone(), probe);
        let key_ty = self.infer_ty(&spec.body).unwrap_or(Type::Any);
        self.restore_probe(&spec.param, saved.clone());
        let (kind, cmp_ty) = keyed_kind(&key_ty, span)?;
        let key_needs_drop = self.type_needs_drop(&key_ty);
        let key_ty_for_drop = key_ty.clone();

        // 2. Contiguous `{ key, orig_idx }` records (8-byte aligned index field).
        let key_bytes = kind.size();
        let idx_off = ((key_bytes + 7) / 8) * 8;
        let rec_bytes = idx_off + 8;
        let rec_total = self.emit_int_mul(len, &rec_bytes.to_string(), out);
        let use_region = !self.region_stack.is_empty();
        let scratch = if use_region {
            let rslot = self.func_region_slot.clone().unwrap();
            let p = self.next_tmp();
            let _ = writeln!(
                out,
                "  {p} = call fastcc nonnull align 16 ptr @archx_region_alloc(ptr {rslot}, i64 {rec_total})"
            );
            p
        } else {
            self.emit_checked_malloc(&rec_total, out)
        };

        // 3. Fill: exactly N key evaluations, key expression inlined into the loop.
        let i_slot = self.next_slot("sort.fill.i");
        let _ = writeln!(self.allocas, "  {i_slot} = alloca i64, align 8");
        let _ = writeln!(out, "  store i64 0, ptr {i_slot}, align 8");
        let fill_cond = self.fresh_label("sort.fill");
        let fill_body = self.fresh_label("sort.fill.body");
        let fill_end = self.fresh_label("sort.fill.end");
        self.emit_br(&fill_cond, out);
        self.start_block(&fill_cond, out);
        let i = self.next_tmp();
        let _ = writeln!(out, "  {i} = load i64, ptr {i_slot}, align 8");
        let more = self.next_tmp();
        let _ = writeln!(out, "  {more} = icmp slt i64 {i}, {len}");
        self.emit_cond_br(&more, &fill_body, &fill_end, out);

        self.start_block(&fill_body, out);
        let ep = self.next_tmp();
        let _ = writeln!(
            out,
            "  {ep} = getelementptr inbounds {elem_ir}, ptr {data}, i64 {i}"
        );
        let elem_val = self.emit_elem_load(elem_ty, &ep, out);
        // Bind the lambda parameter to the loaded element by *reference* (no clone).
        self.bind_probe(&spec.param, elem_ty.clone(), elem_val);
        let temps_mark = self.stmt_temps.len();
        let key_val = self.eval_key_expr(&spec.body, kind.clone(), out)?;
        self.restore_probe(&spec.param, saved.clone());
        // The key record owns its key: clone drop-needing keys (string/tuple/list keys) so
        // borrowed elements never alias, then release any expression temporaries inside this
        // loop iteration (they are defined in the loop body and must not be flushed after it).
        let stored_key = if key_needs_drop {
            self.emit_clone_value(&key_ty_for_drop, &key_val, out)
        } else {
            key_val
        };
        self.flush_stmt_temps_from(temps_mark, out);

        let pad = self.next_tmp();
        self.emit_proven_arith(
            out, &pad, "mul", "nuw nsw", &i, &rec_bytes.to_string(),
            Proof::NoOverflow,
            "keyed-sort fill index i < len <= MAX_ARRAY_LEN (2^47) and rec_bytes <= 24; i*rec_bytes fits i64",
        );
        let recptr = self.next_tmp();
        let _ = writeln!(
            out,
            "  {recptr} = getelementptr inbounds i8, ptr {scratch}, i64 {pad}"
        );
        let kptr = self.next_tmp();
        let _ = writeln!(out, "  {kptr} = getelementptr inbounds i8, ptr {recptr}, i64 0");
        let _ = writeln!(
            out,
            "  store {} {stored_key}, ptr {kptr}, align {}",
            kind.ir(),
            kind.align()
        );
        let iptr = self.next_tmp();
        let _ = writeln!(
            out,
            "  {iptr} = getelementptr inbounds i8, ptr {recptr}, i64 {idx_off}"
        );
        let _ = writeln!(out, "  store i64 {i}, ptr {iptr}, align 8");
        let ni = self.next_tmp();
        self.emit_proven_arith(
            out, &ni, "add", "nsw", &i, "1",
            Proof::loop_bound("sort.fill.i", "len <= MAX_ARRAY_LEN"),
            "keyed-sort fill loop index is guarded by i < len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64",
        );
        let _ = writeln!(out, "  store i64 {ni}, ptr {i_slot}, align 8");
        self.emit_br(&fill_cond, out);
        self.start_block(&fill_end, out);

        // 4. Sort the records by (key, orig_idx).
        let cfg = SortCfg {
            base: scratch.clone(),
            len: len.to_string(),
            stride: rec_bytes,
            key_off: 0,
            kind,
            idx_off: Some(idx_off),
            reverse,
            cmp_ty,
        };
        self.emit_merge_sort(&cfg, out);

        // 5. Apply the permutation as a raw byte gather (payloads are moved, not cloned).
        let elem_bytes = self.elem_stride(elem_ty, out);
        let total = self.emit_int_mul(len, &elem_bytes.to_string(), out);
        let tmp = if use_region {
            let rslot = self.func_region_slot.clone().unwrap();
            let p = self.next_tmp();
            let _ = writeln!(
                out,
                "  {p} = call fastcc nonnull align 16 ptr @archx_region_alloc(ptr {rslot}, i64 {total})"
            );
            p
        } else {
            self.emit_checked_malloc(&total, out)
        };
        self.used_memcpy = true;
        // Element/record pointers can start at arbitrary byte offsets inside a buffer, so keep
        // these copies unaligned (`align 1`): claiming 8/16 alignment here is a miscompile hazard
        // for strides that are not multiples of the claimed alignment (e.g. 24-byte tuple rows).
        let _ = writeln!(
            out,
            "  call void @llvm.memcpy.p0.p0.i64(ptr align 1 {tmp}, ptr align 1 {data}, i64 {total}, i1 false)"
        );

        let g_slot = self.next_slot("sort.gather.i");
        let _ = writeln!(self.allocas, "  {g_slot} = alloca i64, align 8");
        let _ = writeln!(out, "  store i64 0, ptr {g_slot}, align 8");
        let g_cond = self.fresh_label("sort.gather");
        let g_body = self.fresh_label("sort.gather.body");
        let g_end = self.fresh_label("sort.gather.end");
        self.emit_br(&g_cond, out);
        self.start_block(&g_cond, out);
        let gi = self.next_tmp();
        let _ = writeln!(out, "  {gi} = load i64, ptr {g_slot}, align 8");
        let gmore = self.next_tmp();
        let _ = writeln!(out, "  {gmore} = icmp slt i64 {gi}, {len}");
        self.emit_cond_br(&gmore, &g_body, &g_end, out);

        self.start_block(&g_body, out);
        let rpad = self.next_tmp();
        self.emit_proven_arith(
            out, &rpad, "mul", "nuw nsw", &gi, &rec_bytes.to_string(),
            Proof::NoOverflow,
            "keyed-sort gather index gi < len <= MAX_ARRAY_LEN (2^47) and rec_bytes <= 24; gi*rec_bytes fits i64",
        );
        let rptr = self.next_tmp();
        let _ = writeln!(
            out,
            "  {rptr} = getelementptr inbounds i8, ptr {scratch}, i64 {rpad}"
        );
        let optr = self.next_tmp();
        let _ = writeln!(
            out,
            "  {optr} = getelementptr inbounds i8, ptr {rptr}, i64 {idx_off}"
        );
        let orig = self.next_tmp();
        let _ = writeln!(out, "  {orig} = load i64, ptr {optr}, align 8");
        let spad = self.next_tmp();
        self.emit_proven_arith(
            out, &spad, "mul", "nuw nsw", &orig, &elem_bytes.to_string(),
            Proof::NoOverflow,
            "gather source orig is an original index stored in [0, len) and live allocation len*elem_bytes <= i64::MAX; byte offset fits i64",
        );
        let sptr = self.next_tmp();
        let _ = writeln!(
            out,
            "  {sptr} = getelementptr inbounds i8, ptr {tmp}, i64 {spad}"
        );
        let dslot = self.next_tmp();
        self.emit_proven_arith(
            out, &dslot, "mul", "nuw nsw", &gi, &elem_bytes.to_string(),
            Proof::NoOverflow,
            "gather destination gi < len and live allocation len*elem_bytes <= i64::MAX; byte offset fits i64",
        );
        let dptr = self.next_tmp();
        let _ = writeln!(
            out,
            "  {dptr} = getelementptr inbounds i8, ptr {data}, i64 {dslot}"
        );
        let _ = writeln!(
            out,
            "  call void @llvm.memcpy.p0.p0.i64(ptr align 1 {dptr}, ptr align 1 {sptr}, i64 {elem_bytes}, i1 false)"
        );
        let gni = self.next_tmp();
        self.emit_proven_arith(
            out, &gni, "add", "nsw", &gi, "1",
            Proof::loop_bound("sort.gather.i", "len <= MAX_ARRAY_LEN"),
            "keyed-sort gather loop index is guarded by gi < len <= MAX_ARRAY_LEN (2^47); gi + 1 fits i64",
        );
        let _ = writeln!(out, "  store i64 {gni}, ptr {g_slot}, align 8");
        self.emit_br(&g_cond, out);
        self.start_block(&g_end, out);

        // Drop the owned key records now that sorting and gathering are done.
        if key_needs_drop {
            let d_slot = self.next_slot("sort.keydrop.i");
            let _ = writeln!(self.allocas, "  {d_slot} = alloca i64, align 8");
            let _ = writeln!(out, "  store i64 0, ptr {d_slot}, align 8");
            let d_cond = self.fresh_label("sort.keydrop");
            let d_body = self.fresh_label("sort.keydrop.body");
            let d_end = self.fresh_label("sort.keydrop.end");
            self.emit_br(&d_cond, out);
            self.start_block(&d_cond, out);
            let di = self.next_tmp();
            let _ = writeln!(out, "  {di} = load i64, ptr {d_slot}, align 8");
            let dmore = self.next_tmp();
            let _ = writeln!(out, "  {dmore} = icmp slt i64 {di}, {len}");
            self.emit_cond_br(&dmore, &d_body, &d_end, out);
            self.start_block(&d_body, out);
            let d_off = self.next_tmp();
            self.emit_proven_arith(
                out, &d_off, "mul", "nuw nsw", &di, &rec_bytes.to_string(),
                Proof::NoOverflow,
                "keyed-sort key-drop index di < len <= MAX_ARRAY_LEN (2^47) and record stride rec_bytes; the live scratch allocation holds len*rec_bytes <= i64::MAX",
            );
            let d_rec = self.next_tmp();
            let _ = writeln!(
                out,
                "  {d_rec} = getelementptr inbounds i8, ptr {scratch}, i64 {d_off}"
            );
            let d_key = self.next_tmp();
            let _ = writeln!(
                out,
                "  {d_key} = load {}, ptr {d_rec}, align {}",
                ir_type(&key_ty_for_drop),
                ir_align(&key_ty_for_drop)
            );
            self.emit_drop_value(&key_ty_for_drop, &d_key, out);
            let dni = self.next_tmp();
            self.emit_proven_arith(
                out, &dni, "add", "nsw", &di, "1",
                Proof::loop_bound("sort.keydrop.i", "len <= MAX_ARRAY_LEN"),
                "keyed-sort key-drop loop index is guarded by di < len <= MAX_ARRAY_LEN (2^47); di + 1 fits i64",
            );
            let _ = writeln!(out, "  store i64 {dni}, ptr {d_slot}, align 8");
            self.emit_br(&d_cond, out);
            self.start_block(&d_end, out);
        }

        if !use_region {
            self.used_free = true;
            let _ = writeln!(out, "  call void @free(ptr {tmp})");
            let _ = writeln!(out, "  call void @free(ptr {scratch})");
        }
        Ok(())
    }

    fn bind_probe(&mut self, name: &str, ty: Type, val: String) {
        let depth = self.region_stack.len();
        self.scopes.last_mut().unwrap().vars.insert(
            name.to_string(),
            VarEntry {
                ty,
                storage: VarStorage::Imm(val),
                is_param: true,
                region_depth: depth,
            },
        );
    }

    fn restore_probe(&mut self, name: &str, prev: Option<VarEntry>) {
        match prev {
            Some(e) => {
                self.scopes.last_mut().unwrap().vars.insert(name.to_string(), e);
            }
            None => {
                self.scopes.last_mut().unwrap().vars.remove(name);
            }
        }
    }

    fn eval_key_expr(&mut self, expr: &Expr, kind: KeyKind, out: &mut String) -> Result<String> {
        let (ty, val) = self.eval_expr(expr, out)?;
        let kind_ir = kind.ir();
        Ok(match (&kind, &ty) {
            (KeyKind::Bool, Type::Bool) => {
                let z = self.next_tmp();
                let _ = writeln!(out, "  {z} = zext i1 {val} to i8");
                z
            }
            (KeyKind::Int, Type::Int) | (KeyKind::Float, Type::Float) | (KeyKind::Str, Type::Str) => {
                val
            }
            (KeyKind::Aggregate(target), t) if target == t => val,
            (KeyKind::Int, Type::Float) => {
                let c = self.next_tmp();
                let _ = writeln!(out, "  {c} = fptosi double {val} to i64");
                c
            }
            (KeyKind::Float, Type::Int) => {
                let c = self.next_tmp();
                let _ = writeln!(out, "  {c} = sitofp i64 {val} to double");
                c
            }
            _ => {
                return Err(Diagnostic::new(
                    format!(
                        "sort `key=` returns `{}` but the key record holds `{}`",
                        ty.name(),
                        kind_ir
                    ),
                    expr.span,
                ))
            }
        })
    }

    fn emit_int_mul(&mut self, a: &str, b: &str, out: &mut String) -> String {
        let r = self.next_tmp();
        self.emit_proven_arith(
            out, &r, "mul", "nuw nsw", a, b,
            Proof::NoOverflow,
            "sort buffer byte size: the array/record length is a live collection length <= MAX_ARRAY_LEN (2^47) and the stride is its element/record width; successful allocation/construction keeps len*stride <= i64::MAX",
        );
        r
    }

    // ---------------- The merge sort ---------------------------------------

    /// Stable bottom-up merge sort over `cfg.base`, in place, using one scratch buffer.
    pub(super) fn emit_merge_sort(&mut self, cfg: &SortCfg, out: &mut String) {
        let bytes = self.emit_int_mul(&cfg.len, &cfg.stride.to_string(), out);
        let use_region = !self.region_stack.is_empty();
        let scratch = if use_region {
            let rslot = self.func_region_slot.clone().unwrap();
            let p = self.next_tmp();
            let _ = writeln!(
                out,
                "  {p} = call fastcc nonnull align 16 ptr @archx_region_alloc(ptr {rslot}, i64 {bytes})"
            );
            p
        } else {
            self.emit_checked_malloc(&bytes, out)
        };
        self.used_memcpy = true;
        let _ = writeln!(
            out,
            "  call void @llvm.memcpy.p0.p0.i64(ptr align 1 {scratch}, ptr align 1 {}, i64 {bytes}, i1 false)",
            cfg.base
        );

        // Pass 0: insertion-sort runs of `RUN_LEN` inside `scratch`.
        self.emit_run_sort(cfg, &scratch, out);

        // Pass 0 wrote into `scratch`, and scratch is now run-sorted. The merge loop below
        // starts by copying `src -> dst`, so it must treat `scratch` as `src` and
        // `base` as `dst` (i.e. the "flip" state starts as "scratch holds the data").
        // This also makes short inputs (a single run, `len <= RUN_LEN`) correct with no
        // merge pass at all.

        // Passes 1..: merge runs, ping-ponging between `scratch` and `base`.
        let width_slot = self.next_slot("sort.width");
        let _ = writeln!(self.allocas, "  {width_slot} = alloca i64, align 8");
        let _ = writeln!(out, "  store i64 {RUN_LEN}, ptr {width_slot}, align 8");
        let flip_slot = self.next_slot("sort.flip");
        let _ = writeln!(self.allocas, "  {flip_slot} = alloca i1, align 1");
        let _ = writeln!(out, "  store i1 true, ptr {flip_slot}, align 1");

        let cond = self.fresh_label("sort.pass");
        let body = self.fresh_label("sort.pass.body");
        let after = self.fresh_label("sort.pass.after");
        let restore = self.fresh_label("sort.restore");
        let finish = self.fresh_label("sort.finish");
        self.emit_br(&cond, out);
        self.start_block(&cond, out);
        let width = self.next_tmp();
        let _ = writeln!(out, "  {width} = load i64, ptr {width_slot}, align 8");
        let more = self.next_tmp();
        let _ = writeln!(out, "  {more} = icmp slt i64 {width}, {}", cfg.len);
        self.emit_cond_br(&more, &body, &after, out);

        self.start_block(&body, out);
        let flipped = self.next_tmp();
        let _ = writeln!(out, "  {flipped} = load i1, ptr {flip_slot}, align 1");
        let src = self.next_tmp();
        let _ = writeln!(
            out,
            "  {src} = select i1 {flipped}, ptr {scratch}, ptr {}",
            cfg.base
        );
        let dst = self.next_tmp();
        let _ = writeln!(
            out,
            "  {dst} = select i1 {flipped}, ptr {}, ptr {scratch}",
            cfg.base
        );

        let lo_slot = self.next_slot("sort.lo");
        let _ = writeln!(self.allocas, "  {lo_slot} = alloca i64, align 8");
        let _ = writeln!(out, "  store i64 0, ptr {lo_slot}, align 8");
        let run_cond = self.fresh_label("sort.run");
        let run_body = self.fresh_label("sort.run.body");
        let run_next = self.fresh_label("sort.run.next");
        let run_done = self.fresh_label("sort.run.done");
        self.emit_br(&run_cond, out);
        self.start_block(&run_cond, out);
        let lo = self.next_tmp();
        let _ = writeln!(out, "  {lo} = load i64, ptr {lo_slot}, align 8");
        let in_range = self.next_tmp();
        let _ = writeln!(out, "  {in_range} = icmp slt i64 {lo}, {}", cfg.len);
        self.emit_cond_br(&in_range, &run_body, &run_done, out);

        self.start_block(&run_body, out);
        let mid_raw = self.next_tmp();
        self.emit_proven_arith(
            out, &mid_raw, "add", "nsw", &lo, &width,
            Proof::NoOverflow,
            "merge pass: lo < len <= MAX_ARRAY_LEN and width < len <= MAX_ARRAY_LEN, so lo + width < 2^48 fits i64",
        );
        let mid_over = self.next_tmp();
        let _ = writeln!(out, "  {mid_over} = icmp sgt i64 {mid_raw}, {}", cfg.len);
        let mid = self.next_tmp();
        let _ = writeln!(
            out,
            "  {mid} = select i1 {mid_over}, i64 {}, i64 {mid_raw}",
            cfg.len
        );
        let hi_raw = self.next_tmp();
        self.emit_proven_arith(
            out, &hi_raw, "add", "nsw", &mid_raw, &width,
            Proof::NoOverflow,
            "merge pass: mid_raw < 2^48 and width < len <= MAX_ARRAY_LEN (2^47), so hi_raw < 3*2^47 fits i64",
        );
        let hi_over = self.next_tmp();
        let _ = writeln!(out, "  {hi_over} = icmp sgt i64 {hi_raw}, {}", cfg.len);
        let hi = self.next_tmp();
        let _ = writeln!(
            out,
            "  {hi} = select i1 {hi_over}, i64 {}, i64 {hi_raw}",
            cfg.len
        );
        self.emit_merge_into(cfg, &src, &dst, &lo, &mid, &hi, out);
        self.emit_br(&run_next, out);

        self.start_block(&run_next, out);
        let lo2 = self.next_tmp();
        let _ = writeln!(out, "  {lo2} = load i64, ptr {lo_slot}, align 8");
        let step = self.next_tmp();
        self.emit_proven_arith(
            out, &step, "shl", "nuw nsw", &width, "1",
            Proof::NoOverflow,
            "merge pass width starts at RUN_LEN and doubles only while width < len <= MAX_ARRAY_LEN (2^47); 2*width < 2^48 fits i64",
        );
        let lo_next = self.next_tmp();
        self.emit_proven_arith(
            out, &lo_next, "add", "nsw", &lo2, &step,
            Proof::NoOverflow,
            "merge pass: lo2 < len <= MAX_ARRAY_LEN and step = 2*width < 2^48, so lo2 + step < 3*2^47 fits i64",
        );
        let _ = writeln!(out, "  store i64 {lo_next}, ptr {lo_slot}, align 8");
        self.emit_br(&run_cond, out);

        self.start_block(&run_done, out);
        let inv = self.next_tmp();
        let _ = writeln!(out, "  {inv} = xor i1 {flipped}, true");
        let _ = writeln!(out, "  store i1 {inv}, ptr {flip_slot}, align 1");
        let doubled = self.next_tmp();
        self.emit_proven_arith(
            out, &doubled, "shl", "nuw nsw", &width, "1",
            Proof::NoOverflow,
            "merge pass width < len <= MAX_ARRAY_LEN (2^47) at pass entry; 2*width < 2^48 fits i64",
        );
        let _ = writeln!(out, "  store i64 {doubled}, ptr {width_slot}, align 8");
        self.emit_br(&cond, out);

        // Results live in `scratch` iff an odd number of passes flipped them there.
        self.start_block(&after, out);
        let flipped_end = self.next_tmp();
        let _ = writeln!(out, "  {flipped_end} = load i1, ptr {flip_slot}, align 1");
        self.emit_cond_br(&flipped_end, &restore, &finish, out);
        self.start_block(&restore, out);
        let _ = writeln!(
            out,
            "  call void @llvm.memcpy.p0.p0.i64(ptr align 1 {}, ptr align 1 {scratch}, i64 {bytes}, i1 false)",
            cfg.base
        );
        self.emit_br(&finish, out);
        self.start_block(&finish, out);
        if !use_region {
            self.used_free = true;
            let _ = writeln!(out, "  call void @free(ptr {scratch})");
        }
    }

    /// Insertion-sorts runs of `RUN_LEN` records in place inside `buf`.
    fn emit_run_sort(&mut self, cfg: &SortCfg, buf: &str, out: &mut String) {
        let run_slot = self.next_slot("sort.ins.run");
        let _ = writeln!(self.allocas, "  {run_slot} = alloca i64, align 8");
        let _ = writeln!(out, "  store i64 0, ptr {run_slot}, align 8");
        let outer = self.fresh_label("sort.ins.outer");
        let outer_body = self.fresh_label("sort.ins.outer.body");
        let outer_done = self.fresh_label("sort.ins.outer.done");
        self.emit_br(&outer, out);
        self.start_block(&outer, out);
        let run = self.next_tmp();
        let _ = writeln!(out, "  {run} = load i64, ptr {run_slot}, align 8");
        let more = self.next_tmp();
        let _ = writeln!(out, "  {more} = icmp slt i64 {run}, {}", cfg.len);
        self.emit_cond_br(&more, &outer_body, &outer_done, out);

        self.start_block(&outer_body, out);
        let end_raw = self.next_tmp();
        self.emit_proven_arith(
            out, &end_raw, "add", "nsw", &run, &RUN_LEN.to_string(),
            Proof::NoOverflow,
            "insertion-sort run start is guarded by run < len <= MAX_ARRAY_LEN (2^47); run + RUN_LEN fits i64",
        );
        let over = self.next_tmp();
        let _ = writeln!(out, "  {over} = icmp sgt i64 {end_raw}, {}", cfg.len);
        let run_end = self.next_tmp();
        let _ = writeln!(
            out,
            "  {run_end} = select i1 {over}, i64 {}, i64 {end_raw}",
            cfg.len
        );

        let i_slot = self.next_slot("sort.ins.i");
        let _ = writeln!(self.allocas, "  {i_slot} = alloca i64, align 8");
        let start1 = self.next_tmp();
        self.emit_proven_arith(
            out, &start1, "add", "nsw", &run, "1",
            Proof::loop_bound("run", "len <= MAX_ARRAY_LEN"),
            "insertion-sort run start is guarded by run < len <= MAX_ARRAY_LEN (2^47); run + 1 fits i64",
        );
        let _ = writeln!(out, "  store i64 {start1}, ptr {i_slot}, align 8");
        let icond = self.fresh_label("sort.ins.cond");
        let ibody = self.fresh_label("sort.ins.body");
        let inext = self.fresh_label("sort.ins.next");
        self.emit_br(&icond, out);
        self.start_block(&icond, out);
        let cur = self.next_tmp();
        let _ = writeln!(out, "  {cur} = load i64, ptr {i_slot}, align 8");
        let inside = self.next_tmp();
        let _ = writeln!(out, "  {inside} = icmp slt i64 {cur}, {run_end}");
        self.emit_cond_br(&inside, &ibody, &inext, out);

        self.start_block(&ibody, out);
        // One 16-byte stack scratch holds the record being inserted: shifting *roots* by
        // `memcpy` on overlapping ranges would clobber data, so every shift moves the stack
        // copy instead and writes the copy out once when the slot is found.
        let hold_slot = self.scratch_16(cfg.stride);
        let curptr = self.record_ptr(cfg, buf, &cur, out);
        let _ = writeln!(
            out,
            "  call void @llvm.memcpy.p0.p0.i64(ptr align 8 {hold_slot}, ptr align 1 {curptr}, i64 {}, i1 false)",
            cfg.stride
        );
        let j_slot = self.next_slot("sort.ins.j");
        let _ = writeln!(self.allocas, "  {j_slot} = alloca i64, align 8");
        let _ = writeln!(out, "  store i64 {cur}, ptr {j_slot}, align 8");
        let down = self.fresh_label("sort.ins.down");
        let check = self.fresh_label("sort.ins.check");
        let shift = self.fresh_label("sort.ins.shift");
        let place = self.fresh_label("sort.ins.place");
        let tail = self.fresh_label("sort.ins.tail");
        self.emit_br(&down, out);

        self.start_block(&down, out);
        let j = self.next_tmp();
        let _ = writeln!(out, "  {j} = load i64, ptr {j_slot}, align 8");
        // `j - 1` is only a valid element once `j > run`, so the scan-end test must short-circuit
        // *before* the record is addressed: an `inbounds` gep past the start of the run is poison
        // even when its result is never loaded, and LLVM is free to (and does) exploit that.
        let at_start = self.next_tmp();
        let _ = writeln!(out, "  {at_start} = icmp sle i64 {j}, {run}");
        self.emit_cond_br(&at_start, &place, &check, out);

        self.start_block(&check, out);
        let jm1 = self.next_tmp();
        self.emit_proven_arith(
            out, &jm1, "sub", "nsw", &j, "1",
            Proof::range(1, MAX_ARRAY_LEN),
            "the check block runs only when j > run >= 0, so j >= 1; j - 1 fits i64",
        );
        let prev_ptr = self.record_ptr(cfg, buf, &jm1, out);
        let hold_key = self.load_key_field(cfg, &hold_slot, cfg.key_off, out);
        let prev_key = self.load_key_field(cfg, &prev_ptr, cfg.key_off, out);
        // Does the held record belong before `prev`?
        let before = self.key_before(cfg, &hold_key, &hold_slot, &prev_key, &prev_ptr, out);
        let inv = self.next_tmp();
        let _ = writeln!(out, "  {inv} = xor i1 {before}, true");
        self.emit_cond_br(&inv, &place, &shift, out);

        self.start_block(&shift, out);
        let dst_ptr = self.record_ptr(cfg, buf, &j, out);
        let _ = writeln!(
            out,
            "  call void @llvm.memcpy.p0.p0.i64(ptr align 1 {dst_ptr}, ptr align 1 {prev_ptr}, i64 {}, i1 false)",
            cfg.stride
        );
        let _ = writeln!(out, "  store i64 {jm1}, ptr {j_slot}, align 8");
        self.emit_br(&down, out);

        self.start_block(&place, out);
        let jf = self.next_tmp();
        let _ = writeln!(out, "  {jf} = load i64, ptr {j_slot}, align 8");
        let wptr = self.record_ptr(cfg, buf, &jf, out);
        let _ = writeln!(
            out,
            "  call void @llvm.memcpy.p0.p0.i64(ptr align 1 {wptr}, ptr align 8 {hold_slot}, i64 {}, i1 false)",
            cfg.stride
        );
        self.emit_br(&tail, out);

        self.start_block(&tail, out);
        // Advance to the next element of this run (`i` was clobbered by the inner scan).
        let cur_after = self.next_tmp();
        let _ = writeln!(out, "  {cur_after} = load i64, ptr {i_slot}, align 8");
        let next_i = self.next_tmp();
        self.emit_proven_arith(
            out, &next_i, "add", "nsw", &cur_after, "1",
            Proof::loop_bound("cur", "run_end <= len <= MAX_ARRAY_LEN"),
            "insertion-sort cursor is guarded by cur < run_end <= len <= MAX_ARRAY_LEN (2^47); cur + 1 fits i64",
        );
        let _ = writeln!(out, "  store i64 {next_i}, ptr {i_slot}, align 8");
        self.emit_br(&icond, out);

        self.start_block(&inext, out);
        let _ = writeln!(out, "  store i64 {run_end}, ptr {run_slot}, align 8");
        self.emit_br(&outer, out);
        self.start_block(&outer_done, out);
    }

    /// Merges `src[lo..mid)` and `src[mid..hi)` into `dst[lo..hi)`.
    #[allow(clippy::too_many_arguments)]
    fn emit_merge_into(
        &mut self,
        cfg: &SortCfg,
        src: &str,
        dst: &str,
        lo: &str,
        mid: &str,
        hi: &str,
        out: &mut String,
    ) {
        let i_slot = self.next_slot("sort.m.i");
        let j_slot = self.next_slot("sort.m.j");
        let k_slot = self.next_slot("sort.m.k");
        let _ = writeln!(self.allocas, "  {i_slot} = alloca i64, align 8");
        let _ = writeln!(self.allocas, "  {j_slot} = alloca i64, align 8");
        let _ = writeln!(self.allocas, "  {k_slot} = alloca i64, align 8");
        let _ = writeln!(out, "  store i64 {lo}, ptr {i_slot}, align 8");
        let _ = writeln!(out, "  store i64 {mid}, ptr {j_slot}, align 8");
        let _ = writeln!(out, "  store i64 {lo}, ptr {k_slot}, align 8");

        let head = self.fresh_label("sort.m.head");
        let cmp_lbl = self.fresh_label("sort.m.cmp");
        let take_r = self.fresh_label("sort.m.r");
        let take_l = self.fresh_label("sort.m.l");
        let store = self.fresh_label("sort.m.store");
        let drain = self.fresh_label("sort.m.drain");
        let take_r2 = self.fresh_label("sort.m.r2");
        let take_l2 = self.fresh_label("sort.m.l2");
        let end = self.fresh_label("sort.m.end");
        self.emit_br(&head, out);

        self.start_block(&head, out);
        let i = self.next_tmp();
        let _ = writeln!(out, "  {i} = load i64, ptr {i_slot}, align 8");
        let j = self.next_tmp();
        let _ = writeln!(out, "  {j} = load i64, ptr {j_slot}, align 8");
        let k = self.next_tmp();
        let _ = writeln!(out, "  {k} = load i64, ptr {k_slot}, align 8");
        let k_done = self.next_tmp();
        let _ = writeln!(out, "  {k_done} = icmp sge i64 {k}, {hi}");
        let l_done = self.next_tmp();
        let _ = writeln!(out, "  {l_done} = icmp sge i64 {i}, {mid}");
        let r_done = self.next_tmp();
        let _ = writeln!(out, "  {r_done} = icmp sge i64 {j}, {hi}");
        let stop1 = self.next_tmp();
        let _ = writeln!(out, "  {stop1} = or i1 {k_done}, {l_done}");
        let stop = self.next_tmp();
        let _ = writeln!(out, "  {stop} = or i1 {stop1}, {r_done}");
        self.emit_cond_br(&stop, &drain, &cmp_lbl, out);

        self.start_block(&cmp_lbl, out);
        let lp = self.record_ptr(cfg, src, &i, out);
        let lkey = self.load_key_field(cfg, &lp, cfg.key_off, out);
        let rp = self.record_ptr(cfg, src, &j, out);
        let rkey = self.load_key_field(cfg, &rp, cfg.key_off, out);
        // Stable merge: take the right side only when it is strictly *before* the left.
        let right_first = self.key_before(cfg, &rkey, &rp, &lkey, &lp, out);
        self.emit_cond_br(&right_first, &take_r, &take_l, out);

        self.start_block(&take_l, out);
        let lp2 = self.record_ptr(cfg, src, &i, out);
        let dp = self.record_ptr(cfg, dst, &k, out);
        let _ = writeln!(
            out,
            "  call void @llvm.memcpy.p0.p0.i64(ptr align 1 {dp}, ptr align 1 {lp2}, i64 {}, i1 false)",
            cfg.stride
        );
        let ni = self.next_tmp();
        self.emit_proven_arith(
            out, &ni, "add", "nsw", &i, "1",
            Proof::loop_bound("merge.i", "hi <= len <= MAX_ARRAY_LEN"),
            "merge cursor i < mid <= len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64",
        );
        let _ = writeln!(out, "  store i64 {ni}, ptr {i_slot}, align 8");
        self.emit_br(&store, out);

        self.start_block(&take_r, out);
        let rp2 = self.record_ptr(cfg, src, &j, out);
        let dp2 = self.record_ptr(cfg, dst, &k, out);
        let _ = writeln!(
            out,
            "  call void @llvm.memcpy.p0.p0.i64(ptr align 1 {dp2}, ptr align 1 {rp2}, i64 {}, i1 false)",
            cfg.stride
        );
        let nj = self.next_tmp();
        self.emit_proven_arith(
            out, &nj, "add", "nsw", &j, "1",
            Proof::loop_bound("merge.j", "hi <= len <= MAX_ARRAY_LEN"),
            "merge cursor j < hi <= len <= MAX_ARRAY_LEN (2^47); j + 1 fits i64",
        );
        let _ = writeln!(out, "  store i64 {nj}, ptr {j_slot}, align 8");
        self.emit_br(&store, out);

        // Drain whichever side still has records left.
        self.start_block(&drain, out);
        let left_left = self.next_tmp();
        let _ = writeln!(out, "  {left_left} = xor i1 {l_done}, true");
        let right_left = self.next_tmp();
        let _ = writeln!(out, "  {right_left} = xor i1 {r_done}, true");
        let both = self.next_tmp();
        let _ = writeln!(out, "  {both} = and i1 {left_left}, {right_left}");
        let cmp2 = self.fresh_label("sort.m.cmp2");
        let end2 = self.fresh_label("sort.m.end2");
        self.emit_cond_br(&both, &cmp2, &end2, out);

        self.start_block(&cmp2, out);
        let i2 = self.next_tmp();
        let _ = writeln!(out, "  {i2} = load i64, ptr {i_slot}, align 8");
        let j2 = self.next_tmp();
        let _ = writeln!(out, "  {j2} = load i64, ptr {j_slot}, align 8");
        let lp3 = self.record_ptr(cfg, src, &i2, out);
        let lkey2 = self.load_key_field(cfg, &lp3, cfg.key_off, out);
        let rp3 = self.record_ptr(cfg, src, &j2, out);
        let rkey2 = self.load_key_field(cfg, &rp3, cfg.key_off, out);
        let rf = self.key_before(cfg, &rkey2, &rp3, &lkey2, &lp3, out);
        self.emit_cond_br(&rf, &take_r2, &take_l2, out);

        self.start_block(&take_l2, out);
        let dp3 = self.record_ptr(cfg, dst, &k, out);
        let _ = writeln!(
            out,
            "  call void @llvm.memcpy.p0.p0.i64(ptr align 1 {dp3}, ptr align 1 {lp3}, i64 {}, i1 false)",
            cfg.stride
        );
        let ni2 = self.next_tmp();
        self.emit_proven_arith(
            out, &ni2, "add", "nsw", &i2, "1",
            Proof::loop_bound("merge.i", "mid <= len <= MAX_ARRAY_LEN"),
            "drain merge cursor i2 < mid <= len <= MAX_ARRAY_LEN (2^47); i2 + 1 fits i64",
        );
        let _ = writeln!(out, "  store i64 {ni2}, ptr {i_slot}, align 8");
        self.emit_br(&store, out);

        self.start_block(&take_r2, out);
        let dp4 = self.record_ptr(cfg, dst, &k, out);
        let _ = writeln!(
            out,
            "  call void @llvm.memcpy.p0.p0.i64(ptr align 1 {dp4}, ptr align 1 {rp3}, i64 {}, i1 false)",
            cfg.stride
        );
        let nj2 = self.next_tmp();
        self.emit_proven_arith(
            out, &nj2, "add", "nsw", &j2, "1",
            Proof::loop_bound("merge.j", "hi <= len <= MAX_ARRAY_LEN"),
            "drain merge cursor j2 < hi <= len <= MAX_ARRAY_LEN (2^47); j2 + 1 fits i64",
        );
        let _ = writeln!(out, "  store i64 {nj2}, ptr {j_slot}, align 8");
        self.emit_br(&store, out);

        self.start_block(&store, out);
        let nk = self.next_tmp();
        self.emit_proven_arith(
            out, &nk, "add", "nsw", &k, "1",
            Proof::loop_bound("merge.k", "hi <= len <= MAX_ARRAY_LEN"),
            "merge output cursor k < hi <= len <= MAX_ARRAY_LEN (2^47); k + 1 fits i64",
        );
        let _ = writeln!(out, "  store i64 {nk}, ptr {k_slot}, align 8");
        self.emit_br(&head, out);

        self.start_block(&end2, out);
        // Copy the remaining tail of the non-empty half in one memcpy.
        let tail_src_l = self.fresh_label("sort.m.tail.l");
        let tail_src_r = self.fresh_label("sort.m.tail.r");
        let tail_end = self.fresh_label("sort.m.tail.end");
        self.emit_cond_br(&left_left, &tail_src_l, &tail_src_r, out);
        self.start_block(&tail_src_l, out);
        let cnt_l = self.next_tmp();
        self.emit_proven_arith(
            out, &cnt_l, "sub", "nsw", mid, &i,
            Proof::range(0, MAX_ARRAY_LEN),
            "tail-left drain runs when i < mid <= len <= MAX_ARRAY_LEN (2^47); mid - i is non-negative and fits i64",
        );
        let sp = self.record_ptr(cfg, src, &i, out);
        let dpl = self.record_ptr(cfg, dst, &k, out);
        self.emit_memcpy_bytes(&dpl, &sp, &cnt_l, cfg.stride, out);
        self.emit_br(&tail_end, out);
        self.start_block(&tail_src_r, out);
        let cnt_r = self.next_tmp();
        self.emit_proven_arith(
            out, &cnt_r, "sub", "nsw", hi, &j,
            Proof::range(0, MAX_ARRAY_LEN),
            "tail-right drain runs when j < hi <= len <= MAX_ARRAY_LEN (2^47); hi - j is non-negative and fits i64",
        );
        let sp2 = self.record_ptr(cfg, src, &j, out);
        let dpr = self.record_ptr(cfg, dst, &k, out);
        self.emit_memcpy_bytes(&dpr, &sp2, &cnt_r, cfg.stride, out);
        self.emit_br(&tail_end, out);
        self.start_block(&tail_end, out);
        self.emit_br(&end, out);
        self.start_block(&end, out);
    }

    /// `memcpy(dst, src, count * stride)` guarded on `count > 0`.
    fn emit_memcpy_bytes(
        &mut self,
        dst: &str,
        src: &str,
        count: &str,
        stride: i64,
        out: &mut String,
    ) {
        let n = self.next_tmp();
        self.emit_proven_arith(
            out, &n, "mul", "nuw nsw", count, &stride.to_string(),
            Proof::NoOverflow,
            "tail copy count <= len <= MAX_ARRAY_LEN (2^47) and stride is the record element width; count*stride <= live buffer size <= i64::MAX",
        );
        let positive = self.next_tmp();
        let _ = writeln!(out, "  {positive} = icmp sgt i64 {n}, 0");
        let do_lbl = self.fresh_label("sort.cpy");
        let done_lbl = self.fresh_label("sort.cpy.done");
        self.emit_cond_br(&positive, &do_lbl, &done_lbl, out);
        self.start_block(&do_lbl, out);
        self.used_memcpy = true;
        let _ = writeln!(
            out,
            "  call void @llvm.memcpy.p0.p0.i64(ptr align 1 {dst}, ptr align 1 {src}, i64 {n}, i1 false)"
        );
        self.emit_br(&done_lbl, out);
        self.start_block(&done_lbl, out);
    }

    // ---------------- Record helpers ---------------------------------------

    /// Lazily allocates the stack scratch record the insertion sort uses to hold one element
    /// while it shifts its neighbours. Sized for `stride` bytes (a `str` pads a two-field tuple
    /// to 24 bytes, and nested tuples are larger still) and reused by every record move.
    fn scratch_16(&mut self, stride: i64) -> String {
        let want = stride.max(16);
        if let Some(s) = &self.sort_tmp_slot {
            if self.sort_tmp_bytes >= want {
                return s.clone();
            }
        }
        let slot = self.next_slot("sort.tmp");
        let _ = writeln!(self.allocas, "  {slot} = alloca [{want} x i8], align 8");
        self.sort_tmp_slot = Some(slot.clone());
        self.sort_tmp_bytes = want;
        slot
    }

    fn record_ptr(&mut self, cfg: &SortCfg, buf: &str, idx: &str, out: &mut String) -> String {
        let off = self.next_tmp();
        self.emit_proven_arith(
            out, &off, "mul", "nuw nsw", idx, &cfg.stride.to_string(),
            Proof::NoOverflow,
            "record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64",
        );
        let p = self.next_tmp();
        let _ = writeln!(out, "  {p} = getelementptr inbounds i8, ptr {buf}, i64 {off}");
        p
    }

    fn load_key_field(
        &mut self,
        cfg: &SortCfg,
        rec: &str,
        off: i64,
        out: &mut String,
    ) -> String {
        // Lexicographic tuple/list sorts compare directly from record fields; no scalar key load
        // is needed (and loading the first component as a scalar could over-read small tuples).
        if cfg.cmp_ty.is_some() {
            return "0".to_string();
        }
        self.load_field_of(cfg.kind.clone(), rec, off, out)
    }

    /// Loads one component of a record at a byte offset, with an explicit component kind.
    fn load_field_of(&mut self, kind: KeyKind, rec: &str, off: i64, out: &mut String) -> String {
        let p = self.next_tmp();
        let _ = writeln!(out, "  {p} = getelementptr inbounds i8, ptr {rec}, i64 {off}");
        // Aggregate kinds (a tuple holding a tuple) load with the aggregate's own type.
        if let KeyKind::Aggregate(ty) = kind {
            let v = self.next_tmp();
            let _ = writeln!(
                out,
                "  {v} = load {}, ptr {p}, align {}",
                ir_type(&ty),
                ir_align(&ty)
            );
            return v;
        }
        let v = self.next_tmp();
        let align = if kind.size() == 1 { 1 } else { 8 };
        let _ = writeln!(out, "  {v} = load {}, ptr {p}, align {align}", kind.ir());
        v
    }


    fn load_i64_field(&mut self, rec: &str, off: i64, out: &mut String) -> String {
        let p = self.next_tmp();
        let _ = writeln!(out, "  {p} = getelementptr inbounds i8, ptr {rec}, i64 {off}");
        let v = self.next_tmp();
        let _ = writeln!(out, "  {v} = load i64, ptr {p}, align 8");
        v
    }

    /// Branch-free "record `a` must be placed strictly before record `b`".
    ///
    /// Keyless sorts compare only the key. Keyed sorts add the `orig_idx` tie-break: on equal
    /// keys the lower source index wins, so the sort stays **stable** even with
    /// `reverse=True` (only the key ordering is inverted, never the source order).
    #[allow(clippy::too_many_arguments)]
    fn key_before(
        &mut self,
        cfg: &SortCfg,
        a_key: &str,
        a_rec: &str,
        b_key: &str,
        b_rec: &str,
        out: &mut String,
    ) -> String {
        let asc = !cfg.reverse;
        // Keyless tuple/list sorts and keyed tuple/list keys compare component by component
        // (Python's lexicographic order). Keyed sorts still add the `orig_idx` tie-break so equal
        // keys preserve source order (stability), including under `reverse=True`.
        if let Some(ty) = cfg.cmp_ty.clone() {
            let (less, eq) = self.cmp_component(&ty, a_rec, b_rec, 0, asc, out);
            let Some(idx_off) = cfg.idx_off else {
                return less;
            };
            let a_idx = self.load_i64_field(a_rec, idx_off, out);
            let b_idx = self.load_i64_field(b_rec, idx_off, out);
            let lower = self.next_tmp();
            let _ = writeln!(out, "  {lower} = icmp slt i64 {a_idx}, {b_idx}");
            let tie = self.next_tmp();
            let _ = writeln!(out, "  {tie} = and i1 {eq}, {lower}");
            let r = self.next_tmp();
            let _ = writeln!(out, "  {r} = or i1 {less}, {tie}");
            return r;
        }
        let strict = self.emit_less(&cfg.kind, a_key, b_key, asc, out);
        let Some(idx_off) = cfg.idx_off else {
            return strict;
        };
        let eq = self.emit_eq(&cfg.kind, a_key, b_key, out);
        let a_idx = self.load_i64_field(a_rec, idx_off, out);
        let b_idx = self.load_i64_field(b_rec, idx_off, out);
        let lower = self.next_tmp();
        let _ = writeln!(out, "  {lower} = icmp slt i64 {a_idx}, {b_idx}");
        let tie = self.next_tmp();
        let _ = writeln!(out, "  {tie} = and i1 {eq}, {lower}");
        let r = self.next_tmp();
        let _ = writeln!(out, "  {r} = or i1 {strict}, {tie}");
        r
    }

    /// "component `a` sorts before component `b`" plus "they are equal" for one element of a
    /// lexicographic tuple/list comparison. Nested tuples recurse; `list[T]` compares like Python
    /// (element-wise, then by length, so a prefix is smaller than its extension).
    fn cmp_component(
        &mut self,
        ty: &Type,
        a_rec: &str,
        b_rec: &str,
        off: i64,
        asc: bool,
        out: &mut String,
    ) -> (String, String) {
        let scalar = match ty {
            Type::Int => Some(KeyKind::Int),
            Type::Str => Some(KeyKind::Str),
            Type::Float => Some(KeyKind::Float),
            Type::Bool => Some(KeyKind::Bool),
            Type::Any => Some(KeyKind::Any),
            _ => None,
        };
        if let Some(kind) = scalar {
            let ak = self.load_field_of(kind.clone(), a_rec, off, out);
            let bk = self.load_field_of(kind.clone(), b_rec, off, out);
            let less = self.emit_less(&kind, &ak, &bk, asc, out);
            let eq = self.emit_eq(&kind, &ak, &bk, out);
            return (less, eq);
        }
        match ty {
            Type::Tuple(items) => {
                // Lexicographic: `less = less_i or (equal_so_far and less_i+1)`, accumulated
                // left to right so a later component only decides when all earlier ones tie.
                let mut running_less = "false".to_string();
                let mut all_eq = "true".to_string();
                let mut foff = off;
                for item in items {
                    let align = ir_align(item) as i64;
                    if align > 1 {
                        foff = (foff + align - 1) / align * align;
                    }
                    let (less, eq) = self.cmp_component(item, a_rec, b_rec, foff, asc, out);
                    let tied = self.next_tmp();
                    let _ = writeln!(out, "  {tied} = and i1 {all_eq}, {less}");
                    let next_less = self.next_tmp();
                    let _ = writeln!(out, "  {next_less} = or i1 {running_less}, {tied}");
                    running_less = next_less;
                    let next_eq = self.next_tmp();
                    let _ = writeln!(out, "  {next_eq} = and i1 {all_eq}, {eq}");
                    all_eq = next_eq;
                    foff += static_tuple_size(item).unwrap_or(0);
                }
                (running_less, all_eq)
            }
            Type::Array(inner) => {
                let a_vec = self.load_vec_field(a_rec, off, out);
                let b_vec = self.load_vec_field(b_rec, off, out);
                self.cmp_list_payload(inner, &a_vec, &b_vec, asc, out)
            }
            _ => ("false".to_string(), "false".to_string()),
        }
    }

    /// Loads an inline `%ArchxVec` out of a record field.
    fn load_vec_field(&mut self, rec: &str, off: i64, out: &mut String) -> String {
        let p = self.next_tmp();
        let _ = writeln!(out, "  {p} = getelementptr inbounds i8, ptr {rec}, i64 {off}");
        let v = self.next_tmp();
        let _ = writeln!(out, "  {v} = load %ArchxVec, ptr {p}, align 8");
        v
    }

    /// Python list comparison: lexicographic over the payload, then shorter-is-smaller.
    fn cmp_list_payload(
        &mut self,
        inner: &Type,
        a_vec: &str,
        b_vec: &str,
        asc: bool,
        out: &mut String,
    ) -> (String, String) {
        let a_len = self.next_tmp();
        let _ = writeln!(out, "  {a_len} = extractvalue %ArchxVec {a_vec}, 0");
        let b_len = self.next_tmp();
        let _ = writeln!(out, "  {b_len} = extractvalue %ArchxVec {b_vec}, 0");
        let a_data = self.next_tmp();
        let _ = writeln!(out, "  {a_data} = extractvalue %ArchxVec {a_vec}, 2");
        let b_data = self.next_tmp();
        let _ = writeln!(out, "  {b_data} = extractvalue %ArchxVec {b_vec}, 2");
        let stride = self.elem_stride(inner, out);

        let i_slot = self.next_slot("sort.cmp.i");
        let less_slot = self.next_slot("sort.cmp.less");
        let eq_slot = self.next_slot("sort.cmp.eq");
        let _ = writeln!(self.allocas, "  {i_slot} = alloca i64, align 8");
        let _ = writeln!(self.allocas, "  {less_slot} = alloca i1, align 1");
        let _ = writeln!(self.allocas, "  {eq_slot} = alloca i1, align 1");
        let _ = writeln!(out, "  store i64 0, ptr {i_slot}, align 8");
        let _ = writeln!(out, "  store i1 false, ptr {less_slot}, align 1");
        let _ = writeln!(out, "  store i1 true, ptr {eq_slot}, align 1");

        let cond = self.fresh_label("sort.cmp.cond");
        let body = self.fresh_label("sort.cmp.body");
        let tail = self.fresh_label("sort.cmp.tail");
        let done = self.fresh_label("sort.cmp.done");
        self.emit_br(&cond, out);
        self.start_block(&cond, out);
        let i = self.next_tmp();
        let _ = writeln!(out, "  {i} = load i64, ptr {i_slot}, align 8");
        let a_has = self.next_tmp();
        let _ = writeln!(out, "  {a_has} = icmp slt i64 {i}, {a_len}");
        let b_has = self.next_tmp();
        let _ = writeln!(out, "  {b_has} = icmp slt i64 {i}, {b_len}");
        let both = self.next_tmp();
        let _ = writeln!(out, "  {both} = and i1 {a_has}, {b_has}");
        self.emit_cond_br(&both, &body, &tail, out);

        self.start_block(&body, out);
        let a_off = self.next_tmp();
        self.emit_proven_arith(
            out, &a_off, "mul", "nuw nsw", &i, &stride.to_string(),
            Proof::NoOverflow,
            "lexicographic list compare index i < min(a_len, b_len) <= MAX_ARRAY_LEN and live allocation holds len*stride <= i64::MAX; byte offset fits i64",
        );
        let ap = self.next_tmp();
        let _ = writeln!(out, "  {ap} = getelementptr inbounds i8, ptr {a_data}, i64 {a_off}");
        let b_off = self.next_tmp();
        self.emit_proven_arith(
            out, &b_off, "mul", "nuw nsw", &i, &stride.to_string(),
            Proof::NoOverflow,
            "lexicographic list compare index i < min(a_len, b_len) <= MAX_ARRAY_LEN and live allocation holds len*stride <= i64::MAX; byte offset fits i64",
        );
        let bp = self.next_tmp();
        let _ = writeln!(out, "  {bp} = getelementptr inbounds i8, ptr {b_data}, i64 {b_off}");
        let (elem_less, elem_eq) = self.cmp_component(inner, &ap, &bp, 0, asc, out);
        // Extend the running result only while every earlier element was equal.
        let prev_eq = self.next_tmp();
        let _ = writeln!(out, "  {prev_eq} = load i1, ptr {eq_slot}, align 1");
        let prev_less = self.next_tmp();
        let _ = writeln!(out, "  {prev_less} = load i1, ptr {less_slot}, align 1");
        let new_less = self.next_tmp();
        let _ = writeln!(out, "  {new_less} = and i1 {prev_eq}, {elem_less}");
        let merged_less = self.next_tmp();
        let _ = writeln!(out, "  {merged_less} = or i1 {prev_less}, {new_less}");
        let _ = writeln!(out, "  store i1 {merged_less}, ptr {less_slot}, align 1");
        let new_eq = self.next_tmp();
        let _ = writeln!(out, "  {new_eq} = and i1 {prev_eq}, {elem_eq}");
        let _ = writeln!(out, "  store i1 {new_eq}, ptr {eq_slot}, align 1");
        let i_next = self.next_tmp();
        self.emit_proven_arith(
            out, &i_next, "add", "nsw", &i, "1",
            Proof::loop_bound("compare.i", "min(a_len,b_len) <= MAX_ARRAY_LEN"),
            "list compare loop index is guarded by i < min(a_len, b_len) <= MAX_ARRAY_LEN (2^47); i + 1 fits i64",
        );
        let _ = writeln!(out, "  store i64 {i_next}, ptr {i_slot}, align 8");
        self.emit_br(&cond, out);

        self.start_block(&tail, out);
        // One list ran out of elements: the shorter one sorts first while ascending.
        let len_less = self.next_tmp();
        let pred = if asc { "slt" } else { "sgt" };
        let _ = writeln!(out, "  {len_less} = icmp {pred} i64 {a_len}, {b_len}");
        let prev_eq2 = self.next_tmp();
        let _ = writeln!(out, "  {prev_eq2} = load i1, ptr {eq_slot}, align 1");
        let prev_less2 = self.next_tmp();
        let _ = writeln!(out, "  {prev_less2} = load i1, ptr {less_slot}, align 1");
        let tied = self.next_tmp();
        let _ = writeln!(out, "  {tied} = and i1 {prev_eq2}, {len_less}");
        let final_less = self.next_tmp();
        let _ = writeln!(out, "  {final_less} = or i1 {prev_less2}, {tied}");
        let len_eq = self.next_tmp();
        let _ = writeln!(out, "  {len_eq} = icmp eq i64 {a_len}, {b_len}");
        let final_eq = self.next_tmp();
        let _ = writeln!(out, "  {final_eq} = and i1 {prev_eq2}, {len_eq}");
        self.emit_br(&done, out);
        self.start_block(&done, out);
        (final_less, final_eq)
    }

    fn emit_eq(&mut self, kind: &KeyKind, a: &str, b: &str, out: &mut String) -> String {
        let r = self.next_tmp();
        match kind {
            KeyKind::Float => {
                let _ = writeln!(out, "  {r} = fcmp oeq double {a}, {b}");
            }
            KeyKind::Str | KeyKind::TupleStr => {
                self.used_str_eq = true;
                let _ = writeln!(
                    out,
                    "  {r} = call fastcc i1 @archx_str_eq(%ArchxStr {a}, %ArchxStr {b})"
                );
            }
            KeyKind::Int | KeyKind::TupleInt => {
                let _ = writeln!(out, "  {r} = icmp eq i64 {a}, {b}");
            }
            KeyKind::Any => {
                self.used_any_rt = true;
                let _ = writeln!(
                    out,
                    "  {r} = call fastcc i1 @archx_any_eq(%ArchxAny {a}, %ArchxAny {b})"
                );
            }
            KeyKind::Opaque | KeyKind::Aggregate(_) => {
                let _ = writeln!(out, "  {r} = and i1 true, false");
            }
            KeyKind::Bool => {
                let _ = writeln!(out, "  {r} = icmp eq i8 {a}, {b}");
            }
        }
        r
    }

    fn emit_less(&mut self, kind: &KeyKind, a: &str, b: &str, asc: bool, out: &mut String) -> String {
        let r = self.next_tmp();
        match kind {
            KeyKind::Float => {
                let pred = if asc { "olt" } else { "ogt" };
                let _ = writeln!(out, "  {r} = fcmp {pred} double {a}, {b}");
            }
            KeyKind::Str | KeyKind::TupleStr => {
                self.used_str_cmp = true;
                let c = self.next_tmp();
                let _ = writeln!(
                    out,
                    "  {c} = call fastcc i32 @archx_str_cmp(%ArchxStr {a}, %ArchxStr {b})"
                );
                let pred = if asc { "slt" } else { "sgt" };
                let _ = writeln!(out, "  {r} = icmp {pred} i32 {c}, 0");
            }
            KeyKind::Int | KeyKind::TupleInt => {
                let pred = if asc { "slt" } else { "sgt" };
                let _ = writeln!(out, "  {r} = icmp {pred} i64 {a}, {b}");
            }
            KeyKind::Any => {
                self.used_any_rt = true;
                let code = if asc { 0 } else { 1 };
                let _ = writeln!(
                    out,
                    "  {r} = call fastcc i1 @archx_any_cmp(%ArchxAny {a}, %ArchxAny {b}, i64 {code})"
                );
            }
            KeyKind::Opaque | KeyKind::Aggregate(_) => {
                let _ = writeln!(out, "  {r} = and i1 true, false");
            }
            KeyKind::Bool => {
                let au = self.next_tmp();
                let _ = writeln!(out, "  {au} = zext i8 {a} to i64");
                let bu = self.next_tmp();
                let _ = writeln!(out, "  {bu} = zext i8 {b} to i64");
                let pred = if asc { "slt" } else { "sgt" };
                let _ = writeln!(out, "  {r} = icmp {pred} i64 {au}, {bu}");
            }
        }
        r
    }

}
