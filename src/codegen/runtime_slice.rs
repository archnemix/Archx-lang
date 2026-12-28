//! Slice runtime helpers: bounds normalization (`@archx_slice_bounds`) and SSO/heap string
//! slicing (`@archx_str_slice`), emitted under the reference fixpoint in `runtime_hash_any`.
use super::*;

impl Codegen {
    pub(super) fn emit_slice_runtime(&self, out: &mut String) {
        let block_start = out.len();
        out.push_str(
            r#"
define private fastcc { i64, i64 } @archx_slice_bounds(i64 %len, i64 %start, i1 %has_start, i64 %stop, i1 %has_stop, i64 %step) {
entry:
  %z = icmp eq i64 %step, 0
  br i1 %z, label %zero_step, label %chk_dir
zero_step:
  call void @archx_zero_step_fail()
  unreachable
chk_dir:
  %pos = icmp sgt i64 %step, 0
  br i1 %pos, label %pos_step, label %neg_step

pos_step:
  br i1 %has_start, label %ps_has, label %ps_def
ps_def:
  br label %ps_done
ps_has:
  %ps_neg = icmp slt i64 %start, 0
  %ps_adj = add i64 %start, %len
  %ps_s0 = select i1 %ps_neg, i64 %ps_adj, i64 %start
  %ps_lt0 = icmp slt i64 %ps_s0, 0
  %ps_s1 = select i1 %ps_lt0, i64 0, i64 %ps_s0
  %ps_gtl = icmp sgt i64 %ps_s1, %len
  %ps_s2 = select i1 %ps_gtl, i64 %len, i64 %ps_s1
  br label %ps_done
ps_done:
  %s_pos = phi i64 [ 0, %ps_def ], [ %ps_s2, %ps_has ]
  br i1 %has_stop, label %pe_has, label %pe_def
pe_def:
  br label %pe_done
pe_has:
  %pe_neg = icmp slt i64 %stop, 0
  %pe_adj = add i64 %stop, %len
  %pe_e0 = select i1 %pe_neg, i64 %pe_adj, i64 %stop
  %pe_lt0 = icmp slt i64 %pe_e0, 0
  %pe_e1 = select i1 %pe_lt0, i64 0, i64 %pe_e0
  %pe_gtl = icmp sgt i64 %pe_e1, %len
  %pe_e2 = select i1 %pe_gtl, i64 %len, i64 %pe_e1
  br label %pe_done
pe_done:
  %e_pos = phi i64 [ %len, %pe_def ], [ %pe_e2, %pe_has ]
  %p_has_cnt = icmp sgt i64 %e_pos, %s_pos
  br i1 %p_has_cnt, label %p_calc, label %p_empty
p_calc:
  %p_diff = sub i64 %e_pos, %s_pos
  %p_dm1 = sub i64 %p_diff, 1
  %p_div = sdiv i64 %p_dm1, %step
  %p_cnt = add i64 %p_div, 1
  br label %finish
p_empty:
  br label %finish

neg_step:
  %len_m1 = sub i64 %len, 1
  br i1 %has_start, label %ns_has, label %ns_def
ns_def:
  br label %ns_done
ns_has:
  %ns_neg = icmp slt i64 %start, 0
  %ns_adj = add i64 %start, %len
  %ns_s0 = select i1 %ns_neg, i64 %ns_adj, i64 %start
  %ns_lt0 = icmp slt i64 %ns_s0, 0
  %ns_s1 = select i1 %ns_lt0, i64 -1, i64 %ns_s0
  %ns_gel = icmp sge i64 %ns_s1, %len
  %ns_s2 = select i1 %ns_gel, i64 %len_m1, i64 %ns_s1
  br label %ns_done
ns_done:
  %s_neg = phi i64 [ %len_m1, %ns_def ], [ %ns_s2, %ns_has ]
  br i1 %has_stop, label %ne_has, label %ne_def
ne_def:
  br label %ne_done
ne_has:
  %ne_neg = icmp slt i64 %stop, 0
  %ne_adj = add i64 %stop, %len
  %ne_e0 = select i1 %ne_neg, i64 %ne_adj, i64 %stop
  %ne_lt0 = icmp slt i64 %ne_e0, 0
  %ne_e1 = select i1 %ne_lt0, i64 -1, i64 %ne_e0
  %ne_gel = icmp sge i64 %ne_e1, %len
  %ne_e2 = select i1 %ne_gel, i64 %len_m1, i64 %ne_e1
  br label %ne_done
ne_done:
  %e_neg = phi i64 [ -1, %ne_def ], [ %ne_e2, %ne_has ]
  %n_has_cnt = icmp sgt i64 %s_neg, %e_neg
  br i1 %n_has_cnt, label %n_calc, label %n_empty
n_calc:
  %n_diff = sub i64 %s_neg, %e_neg
  %n_dm1 = sub i64 %n_diff, 1
  %abs_step = sub i64 0, %step
  %n_div = udiv i64 %n_dm1, %abs_step
  %n_cnt = add i64 %n_div, 1
  br label %finish
n_empty:
  br label %finish

finish:
  %out_s = phi i64 [ %s_pos, %p_calc ], [ %s_pos, %p_empty ], [ %s_neg, %n_calc ], [ %s_neg, %n_empty ]
  %out_c = phi i64 [ %p_cnt, %p_calc ], [ 0, %p_empty ], [ %n_cnt, %n_calc ], [ 0, %n_empty ]
  %r0 = insertvalue { i64, i64 } poison, i64 %out_s, 0
  %r1 = insertvalue { i64, i64 } %r0, i64 %out_c, 1
  ret { i64, i64 } %r1
}

"#,
        );
        if self.used_str_slice {
            out.push_str(
                r#"
define private fastcc %ArchxStr @archx_str_slice(%ArchxStr %s, i64 %start, i1 %has_start, i64 %stop, i1 %has_stop, i64 %step, ptr %reg) {
entry:
  %sso = alloca [16 x i8], align 8
  %w0 = extractvalue %ArchxStr %s, 0
  %w1 = extractvalue %ArchxStr %s, 1
  %len = and i64 %w0, 4294967295
  %bnds = call fastcc { i64, i64 } @archx_slice_bounds(i64 %len, i64 %start, i1 %has_start, i64 %stop, i1 %has_stop, i64 %step)
  %s_idx = extractvalue { i64, i64 } %bnds, 0
  %cnt = extractvalue { i64, i64 } %bnds, 1
  %empty = icmp sle i64 %cnt, 0
  br i1 %empty, label %ret_empty, label %get_ptr
ret_empty:
  ret %ArchxStr zeroinitializer
get_ptr:
  %is_sso = icmp ule i64 %len, 12
  br i1 %is_sso, label %from_sso, label %from_ptr
from_sso:
  store i64 %w0, ptr %sso, align 8
  %sso8 = getelementptr inbounds i8, ptr %sso, i64 8
  store i64 %w1, ptr %sso8, align 8
  %sso_p = getelementptr inbounds i8, ptr %sso, i64 4
  br label %have_ptr
from_ptr:
  %raw = and i64 %w1, -4
  %heap_p = inttoptr i64 %raw to ptr
  br label %have_ptr
have_ptr:
  %base = phi ptr [ %sso_p, %from_sso ], [ %heap_p, %from_ptr ]
  %unit = icmp eq i64 %step, 1
  br i1 %unit, label %contig, label %strided
contig:
  %sub_p = getelementptr inbounds i8, ptr %base, i64 %s_idx
  %res_c = call fastcc %ArchxStr @archx_str_from_slice(ptr %sub_p, i64 %cnt, ptr %reg)
  ret %ArchxStr %res_c
strided:
  %buf = call noalias ptr @malloc(i64 %cnt)
  %bnull = icmp eq ptr %buf, null
  br i1 %bnull, label %oom, label %sloop_pre
oom:
  call void @archx_oom_fail()
  unreachable
sloop_pre:
  br label %sloop
sloop:
  %i = phi i64 [ 0, %sloop_pre ], [ %inext, %sloop ]
  %cur = phi i64 [ %s_idx, %sloop_pre ], [ %curnext, %sloop ]
  %sp = getelementptr inbounds i8, ptr %base, i64 %cur
  %ch = load i8, ptr %sp, align 1
  %dp = getelementptr inbounds i8, ptr %buf, i64 %i
  store i8 %ch, ptr %dp, align 1
  %inext = add nuw nsw i64 %i, 1 ; archx.proof kind=loop-bound value=%inext site=runtime detail=slice copy loop index i < cnt <= MAX_STR_LEN (2^31-1); i + 1 fits i64
  %curnext = add i64 %cur, %step
  %more = icmp slt i64 %inext, %cnt
  br i1 %more, label %sloop, label %sdone
sdone:
  %res_s = call fastcc %ArchxStr @archx_str_from_slice(ptr %buf, i64 %cnt, ptr %reg)
  call void @free(ptr %buf)
  ret %ArchxStr %res_s
}
"#,
            );
            if self.is_compat() {
                let old = "zero_step:\n  call void @archx_zero_step_fail()\n  unreachable";
                let n = "slice step cannot be zero".len();
                let new = format!(
                    "zero_step:\n  call fastcc void @archx_exc_raise_cstr(i64 9, ptr @.exc.msg.slicestep, i64 {n})\n  ret {{ i64, i64 }} zeroinitializer"
                );
                let seg = out[block_start..].replacen(old, &new, 1);
                out.truncate(block_start);
                out.push_str(&seg);
            }
        }
    }

}
