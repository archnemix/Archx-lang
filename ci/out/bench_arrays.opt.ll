; ModuleID = '/tmp/bench_arrays.ll'
source_filename = "arrays.archx.lang"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-pc-linux-gnu"

%ArchxRegion = type { ptr, ptr, ptr, ptr }

@.fmt.int = private unnamed_addr constant [6 x i8] c"%lld\0A\00", align 1
@str = private unnamed_addr constant [38 x i8] c"archx runtime panic: integer overflow\00", align 1
@str.1 = private unnamed_addr constant [35 x i8] c"archx runtime panic: out of memory\00", align 1

; Function Attrs: nounwind
define noundef i32 @main(i32 %argc, ptr nocapture readnone %argv) local_unnamed_addr #0 {
entry:
  %frame.region.3.i = alloca %ArchxRegion, align 8
  %t3.i = tail call noalias align 16 dereferenceable_or_null(8000000) ptr @calloc(i64 1000000, i64 8)
  %t4.i = icmp eq ptr %t3.i, null
  br i1 %t4.i, label %calloc.oom.3.i, label %calloc.ok.2.i

calloc.oom.3.i:                                   ; preds = %entry
  tail call fastcc void @archx_oom_fail()
  unreachable

calloc.ok.2.i:                                    ; preds = %entry
  %t12.i = tail call noalias align 16 dereferenceable_or_null(8000000) ptr @calloc(i64 1000000, i64 8)
  %t13.i = icmp eq ptr %t12.i, null
  br i1 %t13.i, label %calloc.oom.7.i, label %calloc.ok.6.i

calloc.oom.7.i:                                   ; preds = %calloc.ok.2.i
  tail call fastcc void @archx_oom_fail()
  unreachable

calloc.ok.6.i:                                    ; preds = %calloc.ok.2.i
  %t21.i = tail call noalias align 16 dereferenceable_or_null(8000000) ptr @calloc(i64 1000000, i64 8)
  %t22.i = icmp eq ptr %t21.i, null
  br i1 %t22.i, label %calloc.oom.11.i, label %for.body.13.i

calloc.oom.11.i:                                  ; preds = %calloc.ok.6.i
  tail call fastcc void @archx_oom_fail()
  unreachable

for.body.13.i:                                    ; preds = %calloc.ok.6.i, %for.body.13.i
  %for.i.27.018.i = phi i64 [ %t78.i, %for.body.13.i ], [ 0, %calloc.ok.6.i ]
  %t33.i = getelementptr inbounds i64, ptr %t3.i, i64 %for.i.27.018.i
  %0 = trunc i64 %for.i.27.018.i to i32
  %1 = mul nuw nsw i32 %0, 7
  %t46.lhs.trunc.i = add nuw nsw i32 %1, 3
  %t4610.i = urem i32 %t46.lhs.trunc.i, 1000
  %t46.zext.i = zext nneg i32 %t4610.i to i64
  store i64 %t46.zext.i, ptr %t33.i, align 8
  %t56.i = getelementptr inbounds i64, ptr %t12.i, i64 %for.i.27.018.i
  %2 = mul nuw nsw i32 %0, 13
  %t69.lhs.trunc.i = add nuw nsw i32 %2, 5
  %t6911.i = urem i32 %t69.lhs.trunc.i, 1000
  %t69.zext.i = zext nneg i32 %t6911.i to i64
  store i64 %t69.zext.i, ptr %t56.i, align 8
  %t78.i = add nuw nsw i64 %for.i.27.018.i, 1
  %exitcond.not.i = icmp eq i64 %t78.i, 1000000
  br i1 %exitcond.not.i, label %for.fast.body.1.i.preheader.i, label %for.body.13.i

for.fast.body.1.i.preheader.i:                    ; preds = %for.body.13.i, %mod.ok.47.i
  %for.r.80.020.i = phi i64 [ %t142.i, %mod.ok.47.i ], [ 0, %for.body.13.i ]
  %var.checksum.79.019.i = phi i64 [ %t140.i, %mod.ok.47.i ], [ 0, %for.body.13.i ]
  br label %for.fast.body.1.i.i

for.fast.cond.0.i.i:                              ; preds = %overflow.ok.10.i.i
  %t35.i.i = add nuw nsw i64 %for.i.4.023.i.i, 1
  %exitcond30.not.i.i = icmp eq i64 %t35.i.i, 1000000
  br i1 %exitcond30.not.i.i, label %archx_fn_6_arrays_8_vec_step.exit.i, label %for.fast.body.1.i.i

for.fast.body.1.i.i:                              ; preds = %for.fast.cond.0.i.i, %for.fast.body.1.i.preheader.i
  %for.i.4.023.i.i = phi i64 [ %t35.i.i, %for.fast.cond.0.i.i ], [ 0, %for.fast.body.1.i.preheader.i ]
  %t19.i.i = getelementptr inbounds i64, ptr %t3.i, i64 %for.i.4.023.i.i
  %t20.i.i = load i64, ptr %t19.i.i, align 8
  %t21.i.i = tail call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t20.i.i, i64 3)
  %t23.i.i = extractvalue { i64, i1 } %t21.i.i, 1
  br i1 %t23.i.i, label %overflow.mul.7.i.i, label %overflow.ok.8.i.i

overflow.mul.7.i.i:                               ; preds = %for.fast.body.1.i.i
  tail call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.8.i.i:                                ; preds = %for.fast.body.1.i.i
  %t22.i.i = extractvalue { i64, i1 } %t21.i.i, 0
  %t26.i.i = getelementptr inbounds i64, ptr %t12.i, i64 %for.i.4.023.i.i
  %t27.i.i = load i64, ptr %t26.i.i, align 8
  %t28.i.i = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t22.i.i, i64 %t27.i.i)
  %t30.i.i = extractvalue { i64, i1 } %t28.i.i, 1
  br i1 %t30.i.i, label %overflow.add.9.i.i, label %overflow.ok.10.i.i

overflow.add.9.i.i:                               ; preds = %overflow.ok.8.i.i
  tail call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.10.i.i:                               ; preds = %overflow.ok.8.i.i
  %t29.i.i = extractvalue { i64, i1 } %t28.i.i, 0
  %t31.i.i = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t29.i.i, i64 %for.r.80.020.i)
  %t33.i.i = extractvalue { i64, i1 } %t31.i.i, 1
  br i1 %t33.i.i, label %overflow.add.11.i.i, label %for.fast.cond.0.i.i

overflow.add.11.i.i:                              ; preds = %overflow.ok.10.i.i
  tail call fastcc void @archx_int_overflow_fail()
  unreachable

archx_fn_6_arrays_8_vec_step.exit.i:              ; preds = %for.fast.cond.0.i.i
  %t106.i = getelementptr inbounds i64, ptr %t21.i, i64 %for.r.80.020.i
  %t107.i = load i64, ptr %t106.i, align 8
  %t108.i = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.checksum.79.019.i, i64 %t107.i)
  %t110.i = extractvalue { i64, i1 } %t108.i, 1
  br i1 %t110.i, label %overflow.add.36.i, label %overflow.ok.39.i

overflow.add.36.i:                                ; preds = %archx_fn_6_arrays_8_vec_step.exit.i
  tail call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.39.i:                                 ; preds = %archx_fn_6_arrays_8_vec_step.exit.i
  %t109.i = extractvalue { i64, i1 } %t108.i, 0
  %t114.i = sub nuw nsw i64 999999, %for.r.80.020.i
  %t123.i = getelementptr inbounds i64, ptr %t21.i, i64 %t114.i
  %t124.i = load i64, ptr %t123.i, align 8
  %t125.i = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t109.i, i64 %t124.i)
  %t127.i = extractvalue { i64, i1 } %t125.i, 1
  br i1 %t127.i, label %overflow.add.44.i, label %mod.ok.47.i

overflow.add.44.i:                                ; preds = %overflow.ok.39.i
  tail call fastcc void @archx_int_overflow_fail()
  unreachable

mod.ok.47.i:                                      ; preds = %overflow.ok.39.i
  %t126.i = extractvalue { i64, i1 } %t125.i, 0
  %t133.i = srem i64 %t126.i, 1000000007
  %t135.i = icmp slt i64 %t133.i, 0
  %t139.i = select i1 %t135.i, i64 1000000007, i64 0
  %t140.i = add nsw i64 %t139.i, %t133.i
  %t142.i = add nuw nsw i64 %for.r.80.020.i, 1
  %exitcond23.not.i = icmp eq i64 %t142.i, 60
  br i1 %exitcond23.not.i, label %for.body.49.i, label %for.fast.body.1.i.preheader.i

for.body.49.i:                                    ; preds = %mod.ok.47.i, %mod.ok.55.i
  %for.i.145.022.i = phi i64 [ %t171.i, %mod.ok.55.i ], [ 0, %mod.ok.47.i ]
  %var.total.144.021.i = phi i64 [ %t169.i, %mod.ok.55.i ], [ %t140.i, %mod.ok.47.i ]
  %t152.i = getelementptr inbounds i64, ptr %t21.i, i64 %for.i.145.022.i
  %t153.i = load i64, ptr %t152.i, align 8
  %t154.i = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.total.144.021.i, i64 %t153.i)
  %t156.i = extractvalue { i64, i1 } %t154.i, 1
  br i1 %t156.i, label %overflow.add.52.i, label %mod.ok.55.i

overflow.add.52.i:                                ; preds = %for.body.49.i
  tail call fastcc void @archx_int_overflow_fail()
  unreachable

mod.ok.55.i:                                      ; preds = %for.body.49.i
  %t155.i = extractvalue { i64, i1 } %t154.i, 0
  %t162.i = srem i64 %t155.i, 1000000007
  %t164.i = icmp slt i64 %t162.i, 0
  %t168.i = select i1 %t164.i, i64 1000000007, i64 0
  %t169.i = add nsw i64 %t168.i, %t162.i
  %t171.i = add nuw nsw i64 %for.i.145.022.i, 1
  %exitcond24.not.i = icmp eq i64 %t171.i, 1000000
  br i1 %exitcond24.not.i, label %archx_fn_6_arrays_10_vec_kernel.exit, label %for.body.49.i

archx_fn_6_arrays_10_vec_kernel.exit:             ; preds = %mod.ok.55.i
  tail call void @free(ptr %t3.i)
  tail call void @free(ptr %t12.i)
  tail call void @free(ptr nonnull %t21.i)
  %t1 = tail call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.int, i64 %t169.i)
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %frame.region.3.i)
  %.fca.2.gep.i = getelementptr inbounds %ArchxRegion, ptr %frame.region.3.i, i64 0, i32 2
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(32) %frame.region.3.i, i8 0, i64 32, i1 false)
  %res.i.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %frame.region.3.i)
  tail call void @llvm.memset.p0.i64(ptr noundef nonnull align 16 dereferenceable(5000000) %res.i.i, i8 1, i64 5000000, i1 false)
  store i8 0, ptr %res.i.i, align 16
  %t18.i = getelementptr inbounds i8, ptr %res.i.i, i64 1
  store i8 0, ptr %t18.i, align 1
  br label %nidx.ok.12.i

nidx.ok.12.i:                                     ; preds = %overflow.ok.30.i.1, %archx_fn_6_arrays_10_vec_kernel.exit
  %var.p.20.033.i6 = phi i64 [ 2, %archx_fn_6_arrays_10_vec_kernel.exit ], [ %8, %overflow.ok.30.i.1 ]
  %t2435.i5 = phi i64 [ 4, %archx_fn_6_arrays_10_vec_kernel.exit ], [ %t23.i.1, %overflow.ok.30.i.1 ]
  %t34.i = getelementptr inbounds i8, ptr %res.i.i, i64 %var.p.20.033.i6
  %t35.i = load i8, ptr %t34.i, align 2
  %3 = and i8 %t35.i, 1
  %t36.not.i = icmp eq i8 %3, 0
  br i1 %t36.not.i, label %overflow.ok.30.i, label %overflow.ok.24.i

overflow.ok.24.i:                                 ; preds = %nidx.ok.12.i, %overflow.ok.24.i
  %var.j.42.032.i = phi i64 [ %4, %overflow.ok.24.i ], [ %t2435.i5, %nidx.ok.12.i ]
  %t55.i = getelementptr inbounds i8, ptr %res.i.i, i64 %var.j.42.032.i
  store i8 0, ptr %t55.i, align 1
  %4 = add nuw nsw i64 %var.j.42.032.i, %var.p.20.033.i6
  %t52.i = icmp ult i64 %4, 5000000
  br i1 %t52.i, label %overflow.ok.24.i, label %overflow.ok.30.i

overflow.ok.30.i:                                 ; preds = %overflow.ok.24.i, %nidx.ok.12.i
  %5 = or disjoint i64 %var.p.20.033.i6, 1
  %t23.i = mul nuw nsw i64 %5, %5
  %exitcond.not = icmp eq i64 %5, 2237
  br i1 %exitcond.not, label %for.body.32.i, label %nidx.ok.12.i.1

nidx.ok.12.i.1:                                   ; preds = %overflow.ok.30.i
  %t34.i.1 = getelementptr inbounds i8, ptr %res.i.i, i64 %5
  %t35.i.1 = load i8, ptr %t34.i.1, align 1
  %6 = and i8 %t35.i.1, 1
  %t36.not.i.1 = icmp eq i8 %6, 0
  br i1 %t36.not.i.1, label %overflow.ok.30.i.1, label %overflow.ok.24.i.1

overflow.ok.24.i.1:                               ; preds = %nidx.ok.12.i.1, %overflow.ok.24.i.1
  %var.j.42.032.i.1 = phi i64 [ %7, %overflow.ok.24.i.1 ], [ %t23.i, %nidx.ok.12.i.1 ]
  %t55.i.1 = getelementptr inbounds i8, ptr %res.i.i, i64 %var.j.42.032.i.1
  store i8 0, ptr %t55.i.1, align 1
  %7 = add nuw nsw i64 %var.j.42.032.i.1, %5
  %t52.i.1 = icmp ult i64 %7, 5000000
  br i1 %t52.i.1, label %overflow.ok.24.i.1, label %overflow.ok.30.i.1

overflow.ok.30.i.1:                               ; preds = %overflow.ok.24.i.1, %nidx.ok.12.i.1
  %8 = add nuw nsw i64 %var.p.20.033.i6, 2
  %t23.i.1 = mul nuw nsw i64 %8, %8
  br label %nidx.ok.12.i

for.body.32.i:                                    ; preds = %overflow.ok.30.i, %for.step.33.i.1
  %for.i.83.037.i = phi i64 [ %t97.i.1, %for.step.33.i.1 ], [ 2, %overflow.ok.30.i ]
  %var.count.82.036.i = phi i64 [ %var.count.82.1.i.1, %for.step.33.i.1 ], [ 0, %overflow.ok.30.i ]
  %t89.i = getelementptr inbounds i8, ptr %res.i.i, i64 %for.i.83.037.i
  %t90.i = load i8, ptr %t89.i, align 2
  %9 = and i8 %t90.i, 1
  %t91.not.i = icmp eq i8 %9, 0
  br i1 %t91.not.i, label %for.step.33.i, label %if.then.35.i

if.then.35.i:                                     ; preds = %for.body.32.i
  %t93.i = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.count.82.036.i, i64 1)
  %t95.i = extractvalue { i64, i1 } %t93.i, 1
  br i1 %t95.i, label %overflow.add.38.i, label %overflow.ok.39.i1

overflow.add.38.i:                                ; preds = %if.then.35.i.1, %if.then.35.i
  tail call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.39.i1:                                ; preds = %if.then.35.i
  %t94.i = extractvalue { i64, i1 } %t93.i, 0
  br label %for.step.33.i

for.step.33.i:                                    ; preds = %overflow.ok.39.i1, %for.body.32.i
  %var.count.82.1.i = phi i64 [ %t94.i, %overflow.ok.39.i1 ], [ %var.count.82.036.i, %for.body.32.i ]
  %t97.i = or disjoint i64 %for.i.83.037.i, 1
  %t89.i.1 = getelementptr inbounds i8, ptr %res.i.i, i64 %t97.i
  %t90.i.1 = load i8, ptr %t89.i.1, align 1
  %10 = and i8 %t90.i.1, 1
  %t91.not.i.1 = icmp eq i8 %10, 0
  br i1 %t91.not.i.1, label %for.step.33.i.1, label %if.then.35.i.1

if.then.35.i.1:                                   ; preds = %for.step.33.i
  %t93.i.1 = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.count.82.1.i, i64 1)
  %t95.i.1 = extractvalue { i64, i1 } %t93.i.1, 1
  br i1 %t95.i.1, label %overflow.add.38.i, label %overflow.ok.39.i1.1

overflow.ok.39.i1.1:                              ; preds = %if.then.35.i.1
  %t94.i.1 = extractvalue { i64, i1 } %t93.i.1, 0
  br label %for.step.33.i.1

for.step.33.i.1:                                  ; preds = %overflow.ok.39.i1.1, %for.step.33.i
  %var.count.82.1.i.1 = phi i64 [ %t94.i.1, %overflow.ok.39.i1.1 ], [ %var.count.82.1.i, %for.step.33.i ]
  %t97.i.1 = add nuw nsw i64 %for.i.83.037.i, 2
  %exitcond.not.i2.1 = icmp eq i64 %t97.i.1, 5000000
  br i1 %exitcond.not.i2.1, label %for.end.34.i, label %for.body.32.i

for.end.34.i:                                     ; preds = %for.step.33.i.1
  %t100.i = load ptr, ptr %.fca.2.gep.i, align 8
  %empty.i.i = icmp eq ptr %t100.i, null
  br i1 %empty.i.i, label %archx_fn_6_arrays_11_sieve_count.exit, label %loop.i.i

loop.i.i:                                         ; preds = %for.end.34.i, %loop.i.i
  %cur.i17.i = phi ptr [ %next.i18.i, %loop.i.i ], [ %t100.i, %for.end.34.i ]
  %next.i18.i = load ptr, ptr %cur.i17.i, align 8
  tail call void @free(ptr nonnull %cur.i17.i)
  %more.not.i.i = icmp eq ptr %next.i18.i, null
  br i1 %more.not.i.i, label %archx_fn_6_arrays_11_sieve_count.exit, label %loop.i.i

archx_fn_6_arrays_11_sieve_count.exit:            ; preds = %loop.i.i, %for.end.34.i
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %frame.region.3.i)
  %t3 = tail call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.int, i64 %var.count.82.1.i.1)
  ret i32 0
}

; Function Attrs: noinline nounwind
define private fastcc nonnull align 16 ptr @archx_region_alloc_slow(ptr nocapture %reg) unnamed_addr #1 {
entry:
  %blk = tail call noalias align 16 dereferenceable_or_null(5000016) ptr @malloc(i64 5000016)
  %isnull = icmp eq ptr %blk, null
  br i1 %isnull, label %oom, label %ok

oom:                                              ; preds = %entry
  tail call fastcc void @archx_oom_fail()
  unreachable

ok:                                               ; preds = %entry
  store ptr null, ptr %blk, align 16
  %cap_ptr = getelementptr inbounds i8, ptr %blk, i64 8
  store i64 5000000, ptr %cap_ptr, align 8
  %tail_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i64 0, i32 3
  %old_tail = load ptr, ptr %tail_slot, align 8
  %has_tail.not = icmp eq ptr %old_tail, null
  %head_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i64 0, i32 2
  %head_slot.sink = select i1 %has_tail.not, ptr %head_slot, ptr %old_tail
  store ptr %blk, ptr %head_slot.sink, align 8
  store ptr %blk, ptr %tail_slot, align 8
  %data = getelementptr inbounds i8, ptr %blk, i64 16
  %new_cur = getelementptr inbounds i8, ptr %blk, i64 5000016
  %end_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i64 0, i32 1
  store ptr %new_cur, ptr %reg, align 8
  store ptr %new_cur, ptr %end_slot, align 8
  ret ptr %data
}

; Function Attrs: noinline nounwind
define private fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nocapture %reg) unnamed_addr #1 {
entry:
  %end_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i64 0, i32 1
  %tail_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i64 0, i32 3
  %tail = load ptr, ptr %tail_slot, align 8
  %has_tail.not = icmp eq ptr %tail, null
  %head_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i64 0, i32 2
  %cand.in = select i1 %has_tail.not, ptr %head_slot, ptr %tail
  %cand = load ptr, ptr %cand.in, align 8
  %has_cand.not = icmp eq ptr %cand, null
  br i1 %has_cand.not, label %slow, label %check_cand_cap

check_cand_cap:                                   ; preds = %entry
  %ccap_ptr = getelementptr inbounds i8, ptr %cand, i64 8
  %ccap = load i64, ptr %ccap_ptr, align 8
  %cfits = icmp sgt i64 %ccap, 4999999
  br i1 %cfits, label %reuse_cand, label %drop_stale_chain

common.ret:                                       ; preds = %slow, %reuse_cand
  %common.ret.op = phi ptr [ %cdata, %reuse_cand ], [ %res, %slow ]
  ret ptr %common.ret.op

reuse_cand:                                       ; preds = %check_cand_cap
  store ptr %cand, ptr %tail_slot, align 8
  %cdata = getelementptr inbounds i8, ptr %cand, i64 16
  %ccur = getelementptr inbounds i8, ptr %cand, i64 5000016
  %cend = getelementptr inbounds i8, ptr %cdata, i64 %ccap
  store ptr %ccur, ptr %reg, align 8
  store ptr %cend, ptr %end_slot, align 8
  br label %common.ret

drop_stale_chain:                                 ; preds = %check_cand_cap
  %head_slot.tail = select i1 %has_tail.not, ptr %head_slot, ptr %tail
  store ptr null, ptr %head_slot.tail, align 8
  br label %loop.i

loop.i:                                           ; preds = %drop_stale_chain, %loop.i
  %cur.i = phi ptr [ %next.i, %loop.i ], [ %cand, %drop_stale_chain ]
  %next.i = load ptr, ptr %cur.i, align 8
  tail call void @free(ptr nonnull %cur.i)
  %more.not.i = icmp eq ptr %next.i, null
  br i1 %more.not.i, label %slow, label %loop.i

slow:                                             ; preds = %loop.i, %entry
  %res = tail call fastcc nonnull align 16 ptr @archx_region_alloc_slow(ptr %reg)
  br label %common.ret
}

; Function Attrs: cold noreturn nounwind
define private fastcc void @archx_int_overflow_fail() unnamed_addr #2 {
entry:
  %puts = tail call i32 @puts(ptr nonnull dereferenceable(1) @str)
  tail call void @exit(i32 101)
  unreachable
}

; Function Attrs: cold noreturn nounwind
define private fastcc void @archx_oom_fail() unnamed_addr #2 {
entry:
  %puts = tail call i32 @puts(ptr nonnull dereferenceable(1) @str.1)
  tail call void @exit(i32 101)
  unreachable
}

; Function Attrs: nofree nounwind
declare noundef i32 @printf(ptr nocapture noundef readonly, ...) local_unnamed_addr #3

; Function Attrs: mustprogress nofree nounwind willreturn allockind("alloc,uninitialized") allocsize(0) memory(inaccessiblemem: readwrite)
declare noalias noundef ptr @malloc(i64 noundef) local_unnamed_addr #4

; Function Attrs: mustprogress nofree nounwind willreturn allockind("alloc,zeroed") allocsize(0,1) memory(inaccessiblemem: readwrite)
declare noalias noundef ptr @calloc(i64 noundef, i64 noundef) local_unnamed_addr #5

; Function Attrs: mustprogress nounwind willreturn allockind("free") memory(argmem: readwrite, inaccessiblemem: readwrite)
declare void @free(ptr allocptr nocapture noundef) local_unnamed_addr #6

; Function Attrs: mustprogress nocallback nofree nounwind willreturn memory(argmem: write)
declare void @llvm.memset.p0.i64(ptr nocapture writeonly, i8, i64, i1 immarg) #7

; Function Attrs: mustprogress nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare { i64, i1 } @llvm.smul.with.overflow.i64(i64, i64) #8

; Function Attrs: mustprogress nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare { i64, i1 } @llvm.sadd.with.overflow.i64(i64, i64) #8

; Function Attrs: cold noreturn nounwind
declare void @exit(i32) local_unnamed_addr #2

; Function Attrs: nofree nounwind
declare noundef i32 @puts(ptr nocapture noundef readonly) local_unnamed_addr #3

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(i64 immarg, ptr nocapture) #9

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(i64 immarg, ptr nocapture) #9

attributes #0 = { nounwind }
attributes #1 = { noinline nounwind }
attributes #2 = { cold noreturn nounwind }
attributes #3 = { nofree nounwind }
attributes #4 = { mustprogress nofree nounwind willreturn allockind("alloc,uninitialized") allocsize(0) memory(inaccessiblemem: readwrite) "alloc-family"="malloc" }
attributes #5 = { mustprogress nofree nounwind willreturn allockind("alloc,zeroed") allocsize(0,1) memory(inaccessiblemem: readwrite) "alloc-family"="malloc" }
attributes #6 = { mustprogress nounwind willreturn allockind("free") memory(argmem: readwrite, inaccessiblemem: readwrite) "alloc-family"="malloc" }
attributes #7 = { mustprogress nocallback nofree nounwind willreturn memory(argmem: write) }
attributes #8 = { mustprogress nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #9 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }

!llvm.module.flags = !{!0, !1, !2, !3}
!archx.proofs = !{!4, !5, !6, !7, !4, !8, !9, !10, !11, !12, !13, !14, !15, !16, !17, !18, !19, !20, !21, !22, !23, !24, !25, !26, !27, !28, !29, !30, !31, !32, !33, !34}

!0 = !{i32 1, !"archx.dialect", !"native"}
!1 = !{i32 1, !"archx.directive_version", !"1"}
!2 = !{i32 1, !"archx.wrapping", !"false"}
!3 = !{i32 1, !"archx.safety_optouts", !"none"}
!4 = !{!"function", !"archx_fn_6_arrays_8_vec_step", !"value", !"bounds:dst[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"10", !"detail", !"for-loop induction variable `i` is bounded by `len(dst)`; the array length does not change in the loop body"}
!5 = !{!"function", !"archx_fn_6_arrays_8_vec_step", !"value", !"bounds:a[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"10", !"detail", !"for-loop induction variable `i` is bounded by `len(a)`; the array length does not change in the loop body"}
!6 = !{!"function", !"archx_fn_6_arrays_8_vec_step", !"value", !"bounds:b[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"10", !"detail", !"for-loop induction variable `i` is bounded by `len(b)`; the array length does not change in the loop body"}
!7 = !{!"function", !"archx_fn_6_arrays_8_vec_step", !"value", !"%t35", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"9", !"detail", !"for-loop step: induction variable `i` is guarded by `i < end` with step 1, so i + 1 <= end <= i64::MAX; step counter increments are non-negative"}
!8 = !{!"function", !"archx_fn_6_arrays_8_vec_step", !"value", !"%t70", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"9", !"detail", !"for-loop slow-path step: induction variable `i` is guarded by `i < end` with step 1; i + 1 fits i64"}
!9 = !{!"function", !"archx_fn_6_arrays_10_vec_kernel", !"value", !"%t3", !"kind", !"aligned", !"site", !"allocation", !"line", !"13", !"detail", !"calloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!10 = !{!"function", !"archx_fn_6_arrays_10_vec_kernel", !"value", !"%t3", !"kind", !"noalias", !"site", !"allocation", !"line", !"13", !"detail", !"the calloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!11 = !{!"function", !"archx_fn_6_arrays_10_vec_kernel", !"value", !"%t3", !"kind", !"nonnull", !"site", !"allocation", !"line", !"13", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!12 = !{!"function", !"archx_fn_6_arrays_10_vec_kernel", !"value", !"%t12", !"kind", !"aligned", !"site", !"allocation", !"line", !"14", !"detail", !"calloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!13 = !{!"function", !"archx_fn_6_arrays_10_vec_kernel", !"value", !"%t12", !"kind", !"noalias", !"site", !"allocation", !"line", !"14", !"detail", !"the calloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!14 = !{!"function", !"archx_fn_6_arrays_10_vec_kernel", !"value", !"%t12", !"kind", !"nonnull", !"site", !"allocation", !"line", !"14", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!15 = !{!"function", !"archx_fn_6_arrays_10_vec_kernel", !"value", !"%t21", !"kind", !"aligned", !"site", !"allocation", !"line", !"15", !"detail", !"calloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!16 = !{!"function", !"archx_fn_6_arrays_10_vec_kernel", !"value", !"%t21", !"kind", !"noalias", !"site", !"allocation", !"line", !"15", !"detail", !"the calloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!17 = !{!"function", !"archx_fn_6_arrays_10_vec_kernel", !"value", !"%t21", !"kind", !"nonnull", !"site", !"allocation", !"line", !"15", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!18 = !{!"function", !"archx_fn_6_arrays_10_vec_kernel", !"value", !"bounds:a[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"18", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `a` has length `n`"}
!19 = !{!"function", !"archx_fn_6_arrays_10_vec_kernel", !"value", !"bounds:b[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"19", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `b` has length `n`"}
!20 = !{!"function", !"archx_fn_6_arrays_10_vec_kernel", !"value", !"%t78", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"17", !"detail", !"for-loop step for `i`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!21 = !{!"function", !"archx_fn_6_arrays_10_vec_kernel", !"value", !"%t142", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"22", !"detail", !"for-loop step for `r`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!22 = !{!"function", !"archx_fn_6_arrays_10_vec_kernel", !"value", !"bounds:dst[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"29", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `dst` has length `n`"}
!23 = !{!"function", !"archx_fn_6_arrays_10_vec_kernel", !"value", !"%t171", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"28", !"detail", !"for-loop step for `i`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!24 = !{!"function", !"archx_fn_6_arrays_11_sieve_count", !"value", !"%t4", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"33", !"detail", !"escape analysis proved non-escaping list[bool] repeat with dynamic count does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free"}
!25 = !{!"function", !"archx_fn_6_arrays_11_sieve_count", !"value", !"%t5", !"kind", !"range", !"site", !"arithmetic", !"line", !"33", !"detail", !"emit_repeat_count_check guarantees 0 <= count <= MAX_ARRAY_LEN (2^47), so -count fits i64"}
!26 = !{!"function", !"archx_fn_6_arrays_11_sieve_count", !"value", !"%t9", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"33", !"detail", !"escape analysis proved binding `is_prime` of type `list[bool]` never escapes its frame; its initializer performed 1 implicit frame-region allocation(s) instead of heap malloc/free"}
!27 = !{!"function", !"archx_fn_6_arrays_11_sieve_count", !"value", !"bounds:is_prime[j]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"42", !"detail", !"for-loop induction variable `j` lies in [0, limit) and array `is_prime` has length `limit`"}
!28 = !{!"function", !"archx_fn_6_arrays_11_sieve_count", !"value", !"bounds:is_prime[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"48", !"detail", !"for-loop induction variable `i` lies in [0, limit) and array `is_prime` has length `limit`"}
!29 = !{!"function", !"archx_fn_6_arrays_11_sieve_count", !"value", !"%t97", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"47", !"detail", !"for-loop step for `i`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!30 = !{!"function", !"archx_vec_clone_i", !"value", !"%t5", !"kind", !"aligned", !"site", !"allocation", !"line", !"", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!31 = !{!"function", !"archx_vec_clone_i", !"value", !"%t5", !"kind", !"noalias", !"site", !"allocation", !"line", !"", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!32 = !{!"function", !"archx_vec_clone_i", !"value", !"%t5", !"kind", !"nonnull", !"site", !"allocation", !"line", !"", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!33 = !{!"function", !"archx_region_alloc_slow", !"value", !"%tot", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"region allocator overflow guard (body_sz <= i64::MAX - 16) dominates body_sz + 16"}
!34 = !{!"function", !"archx_region_alloc", !"value", !"%a1", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"region allocator overflow guard (sz <= i64::MAX - 15) dominates sz + 15"}
