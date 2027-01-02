; ModuleID = 'ci/out/arrays.ll'
source_filename = "arrays.archx.lang"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-pc-linux-gnu"

%ArchxRegion = type { ptr, ptr, ptr, ptr }

@.fmt.int = private unnamed_addr constant [6 x i8] c"%lld\0A\00", align 1
@.str.true = private unnamed_addr constant [5 x i8] c"true\00", align 1
@.fmt.int.elem = private unnamed_addr constant [5 x i8] c"%lld\00", align 1
@.fmt.sep = private unnamed_addr constant [3 x i8] c", \00", align 1
@.fmt.pstr.nl = private unnamed_addr constant [6 x i8] c"%.*s\0A\00", align 1
@.err.bounds = private unnamed_addr constant [63 x i8] c"archx runtime panic: index %lld out of bounds for length %lld\0A\00", align 1
@__archx_any_loc = thread_local local_unnamed_addr global i64 0, align 8
@str.1 = private unnamed_addr constant [2 x i8] c"]\00", align 1
@str.3 = private unnamed_addr constant [38 x i8] c"archx runtime panic: integer overflow\00", align 1
@str.4 = private unnamed_addr constant [35 x i8] c"archx runtime panic: out of memory\00", align 1

; Function Attrs: nounwind
define noundef i32 @main(i32 %argc, ptr nocapture readnone %argv) local_unnamed_addr #0 {
print.elem.5.3:
  %tmp.i = alloca [12 x i8], align 4
  %frame.region.3.i = alloca %ArchxRegion, align 8
  %putchar = tail call i32 @putchar(i32 91)
  %t25 = tail call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.int.elem, i64 10)
  %t22.1 = tail call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.sep)
  %t25.1 = tail call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.int.elem, i64 25)
  %t22.2 = tail call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.sep)
  %t25.2 = tail call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.int.elem, i64 30)
  %t22.3 = tail call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.sep)
  %t25.3 = tail call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.int.elem, i64 40)
  %puts = tail call i32 @puts(ptr nonnull dereferenceable(1) @str.1)
  %t28 = tail call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.int, i64 4)
  br label %for.body.8

for.body.8:                                       ; preds = %print.elem.5.3, %push.store.12
  %var.stack.33.sroa.20.038 = phi ptr [ null, %print.elem.5.3 ], [ %var.stack.33.sroa.20.1, %push.store.12 ]
  %for.i.34.037 = phi i64 [ 1, %print.elem.5.3 ], [ %t81, %push.store.12 ]
  %var.stack.33.sroa.0.036 = phi i64 [ 0, %print.elem.5.3 ], [ %t78, %push.store.12 ]
  %var.stack.33.sroa.10.035 = phi i64 [ 0, %print.elem.5.3 ], [ %var.stack.33.sroa.10.1, %push.store.12 ]
  %t39 = mul nuw nsw i64 %for.i.34.037, 10
  %t44 = icmp slt i64 %var.stack.33.sroa.10.035, 0
  %t46 = tail call i64 @llvm.abs.i64(i64 %var.stack.33.sroa.10.035, i1 true)
  %t47.not = icmp ult i64 %var.stack.33.sroa.0.036, %t46
  br i1 %t47.not, label %push.store.12, label %push.calc.14

push.calc.14:                                     ; preds = %for.body.8
  %t49 = icmp eq i64 %var.stack.33.sroa.10.035, 0
  %t50 = shl nuw i64 %t46, 1
  %0 = tail call i64 @llvm.smin.i64(i64 %t50, i64 140737488355328)
  %t53 = select i1 %t49, i64 4, i64 %0
  %1 = add i64 %t53, -1152921504606846976
  %t56 = icmp ult i64 %1, -2305843009213693952
  br i1 %t56, label %mul.oom.15, label %mul.ok.16

mul.oom.15:                                       ; preds = %push.calc.14
  tail call fastcc void @archx_oom_fail()
  unreachable

mul.ok.16:                                        ; preds = %push.calc.14
  %t55 = shl nsw i64 %t53, 3
  %t58 = tail call i64 @llvm.umax.i64(i64 %t55, i64 1)
  br i1 %t44, label %mul.ok.20, label %push.grow.from_heap.18

mul.ok.20:                                        ; preds = %mul.ok.16
  %t64 = tail call noalias align 16 ptr @malloc(i64 %t58)
  %t65 = icmp eq ptr %t64, null
  br i1 %t65, label %alloc.oom.22, label %push.reg.copy.23

alloc.oom.22:                                     ; preds = %mul.ok.20
  tail call fastcc void @archx_oom_fail()
  unreachable

push.reg.copy.23:                                 ; preds = %mul.ok.20
  %t60 = shl nuw nsw i64 %var.stack.33.sroa.0.036, 3
  %t63 = tail call i64 @llvm.umax.i64(i64 %t60, i64 1)
  tail call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(1) %t64, ptr noundef nonnull align 8 dereferenceable(1) %var.stack.33.sroa.20.038, i64 %t63, i1 false)
  br label %push.store.12

push.grow.from_heap.18:                           ; preds = %mul.ok.16
  %t70 = tail call align 16 ptr @realloc(ptr %var.stack.33.sroa.20.038, i64 %t58)
  %t71 = icmp eq ptr %t70, null
  br i1 %t71, label %realloc.oom.26, label %push.store.12

realloc.oom.26:                                   ; preds = %push.grow.from_heap.18
  tail call fastcc void @archx_oom_fail()
  unreachable

push.store.12:                                    ; preds = %push.grow.from_heap.18, %push.reg.copy.23, %for.body.8
  %var.stack.33.sroa.10.1 = phi i64 [ %var.stack.33.sroa.10.035, %for.body.8 ], [ %t53, %push.reg.copy.23 ], [ %t53, %push.grow.from_heap.18 ]
  %var.stack.33.sroa.20.1 = phi ptr [ %var.stack.33.sroa.20.038, %for.body.8 ], [ %t64, %push.reg.copy.23 ], [ %t70, %push.grow.from_heap.18 ]
  %t77 = getelementptr inbounds i64, ptr %var.stack.33.sroa.20.1, i64 %var.stack.33.sroa.0.036
  store i64 %t39, ptr %t77, align 8
  %t78 = add nuw nsw i64 %var.stack.33.sroa.0.036, 1
  %t81 = add nuw nsw i64 %for.i.34.037, 1
  %exitcond.not = icmp eq i64 %t78, 4
  br i1 %exitcond.not, label %print.end.33, label %for.body.8

print.end.33:                                     ; preds = %push.store.12
  %t87 = getelementptr inbounds i64, ptr %var.stack.33.sroa.20.1, i64 3
  %t88 = load i64, ptr %t87, align 8
  %t90 = tail call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.int, i64 %t88)
  %putchar14 = tail call i32 @putchar(i32 91)
  %t101.pre = load i64, ptr %var.stack.33.sroa.20.1, align 8
  %t102 = tail call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.int.elem, i64 %t101.pre)
  %t99.1 = tail call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.sep)
  %t100.1 = getelementptr inbounds i64, ptr %var.stack.33.sroa.20.1, i64 1
  %t101.1 = load i64, ptr %t100.1, align 8
  %t102.1 = tail call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.int.elem, i64 %t101.1)
  %t99.2 = tail call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.sep)
  %t100.2 = getelementptr inbounds i64, ptr %var.stack.33.sroa.20.1, i64 2
  %t101.2 = load i64, ptr %t100.2, align 8
  %t102.2 = tail call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.int.elem, i64 %t101.2)
  %puts15 = tail call i32 @puts(ptr nonnull dereferenceable(1) @str.1)
  %t124 = tail call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.int, i64 300)
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %frame.region.3.i)
  %.fca.2.gep.i = getelementptr inbounds %ArchxRegion, ptr %frame.region.3.i, i64 0, i32 2
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(32) %frame.region.3.i, i8 0, i64 32, i1 false)
  %res.i.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %frame.region.3.i)
  tail call void @llvm.memset.p0.i64(ptr noundef nonnull align 16 dereferenceable(100) %res.i.i, i8 1, i64 100, i1 false)
  store i8 0, ptr %res.i.i, align 16
  %t18.i17 = getelementptr inbounds i8, ptr %res.i.i, i64 1
  store i8 0, ptr %t18.i17, align 1
  br label %overflow.ok.10.i18

overflow.mul.9.i:                                 ; preds = %overflow.ok.30.i
  tail call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.10.i18:                               ; preds = %overflow.ok.30.i, %print.end.33
  %t2435.i = phi i64 [ 4, %print.end.33 ], [ %t24.i, %overflow.ok.30.i ]
  %var.p.20.033.i = phi i64 [ 2, %print.end.33 ], [ %5, %overflow.ok.30.i ]
  %exitcond.not.i = icmp eq i64 %var.p.20.033.i, 10
  br i1 %exitcond.not.i, label %for.body.32.i, label %nidx.ok.12.i

nidx.ok.12.i:                                     ; preds = %overflow.ok.10.i18
  %t34.i = getelementptr inbounds i8, ptr %res.i.i, i64 %var.p.20.033.i
  %t35.i = load i8, ptr %t34.i, align 1
  %2 = and i8 %t35.i, 1
  %t36.not.i = icmp eq i8 %2, 0
  br i1 %t36.not.i, label %overflow.ok.30.i, label %overflow.ok.17.i

overflow.ok.17.i:                                 ; preds = %nidx.ok.12.i
  %t44.i = icmp sgt i64 %t2435.i, -1
  br i1 %t44.i, label %overflow.ok.24.i, label %while.body.21.i

overflow.ok.24.i:                                 ; preds = %overflow.ok.17.i, %overflow.ok.24.i
  %var.j.42.032.i = phi i64 [ %3, %overflow.ok.24.i ], [ %t2435.i, %overflow.ok.17.i ]
  %t55.i = getelementptr inbounds i8, ptr %res.i.i, i64 %var.j.42.032.i
  store i8 0, ptr %t55.i, align 1
  %3 = add nuw nsw i64 %var.j.42.032.i, %var.p.20.033.i
  %t52.i = icmp slt i64 %3, 100
  br i1 %t52.i, label %overflow.ok.24.i, label %overflow.ok.30.i

while.body.21.i:                                  ; preds = %overflow.ok.17.i, %overflow.ok.28.i
  %var.j.42.130.i = phi i64 [ %4, %overflow.ok.28.i ], [ %t2435.i, %overflow.ok.17.i ]
  %t66.i = icmp slt i64 %var.j.42.130.i, 0
  %t67.i = add nsw i64 %var.j.42.130.i, 100
  %t68.i = select i1 %t66.i, i64 %t67.i, i64 %var.j.42.130.i
  %t69.i = icmp ugt i64 %t68.i, 99
  br i1 %t69.i, label %nasgn.oob.25.i, label %overflow.ok.28.i

nasgn.oob.25.i:                                   ; preds = %while.body.21.i
  tail call fastcc void @archx_bounds_fail(i64 %var.j.42.130.i, i64 100)
  unreachable

overflow.ok.28.i:                                 ; preds = %while.body.21.i
  %t71.i = getelementptr inbounds i8, ptr %res.i.i, i64 %t68.i
  store i8 0, ptr %t71.i, align 1
  %4 = add nsw i64 %var.j.42.130.i, %var.p.20.033.i
  %t63.i = icmp slt i64 %4, 100
  br i1 %t63.i, label %while.body.21.i, label %overflow.ok.30.i

overflow.ok.30.i:                                 ; preds = %overflow.ok.28.i, %overflow.ok.24.i, %nidx.ok.12.i
  %5 = add nuw nsw i64 %var.p.20.033.i, 1
  %t23.i = tail call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %5, i64 %5)
  %t24.i = extractvalue { i64, i1 } %t23.i, 0
  %t25.i = extractvalue { i64, i1 } %t23.i, 1
  br i1 %t25.i, label %overflow.mul.9.i, label %overflow.ok.10.i18

for.body.32.i:                                    ; preds = %overflow.ok.10.i18, %for.step.33.i.1
  %for.i.83.037.i = phi i64 [ %t97.i.1, %for.step.33.i.1 ], [ 2, %overflow.ok.10.i18 ]
  %var.count.82.036.i = phi i64 [ %var.count.82.1.i.1, %for.step.33.i.1 ], [ 0, %overflow.ok.10.i18 ]
  %t89.i = getelementptr inbounds i8, ptr %res.i.i, i64 %for.i.83.037.i
  %t90.i = load i8, ptr %t89.i, align 2
  %6 = and i8 %t90.i, 1
  %t91.not.i = icmp eq i8 %6, 0
  br i1 %t91.not.i, label %for.step.33.i, label %if.then.35.i

if.then.35.i:                                     ; preds = %for.body.32.i
  %t93.i = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.count.82.036.i, i64 1)
  %t95.i = extractvalue { i64, i1 } %t93.i, 1
  br i1 %t95.i, label %overflow.add.38.i, label %overflow.ok.39.i

overflow.add.38.i:                                ; preds = %if.then.35.i.1, %if.then.35.i
  tail call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.39.i:                                 ; preds = %if.then.35.i
  %t94.i = extractvalue { i64, i1 } %t93.i, 0
  br label %for.step.33.i

for.step.33.i:                                    ; preds = %overflow.ok.39.i, %for.body.32.i
  %var.count.82.1.i = phi i64 [ %t94.i, %overflow.ok.39.i ], [ %var.count.82.036.i, %for.body.32.i ]
  %t97.i = or disjoint i64 %for.i.83.037.i, 1
  %t89.i.1 = getelementptr inbounds i8, ptr %res.i.i, i64 %t97.i
  %t90.i.1 = load i8, ptr %t89.i.1, align 1
  %7 = and i8 %t90.i.1, 1
  %t91.not.i.1 = icmp eq i8 %7, 0
  br i1 %t91.not.i.1, label %for.step.33.i.1, label %if.then.35.i.1

if.then.35.i.1:                                   ; preds = %for.step.33.i
  %t93.i.1 = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.count.82.1.i, i64 1)
  %t95.i.1 = extractvalue { i64, i1 } %t93.i.1, 1
  br i1 %t95.i.1, label %overflow.add.38.i, label %overflow.ok.39.i.1

overflow.ok.39.i.1:                               ; preds = %if.then.35.i.1
  %t94.i.1 = extractvalue { i64, i1 } %t93.i.1, 0
  br label %for.step.33.i.1

for.step.33.i.1:                                  ; preds = %overflow.ok.39.i.1, %for.step.33.i
  %var.count.82.1.i.1 = phi i64 [ %t94.i.1, %overflow.ok.39.i.1 ], [ %var.count.82.1.i, %for.step.33.i ]
  %t97.i.1 = add nuw nsw i64 %for.i.83.037.i, 2
  %exitcond47.not.i.1 = icmp eq i64 %t97.i.1, 100
  br i1 %exitcond47.not.i.1, label %for.end.34.i, label %for.body.32.i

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
  %t132 = tail call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.int, i64 %var.count.82.1.i.1)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %tmp.i)
  store i32 66, ptr %tmp.i, align 4
  %tmp4.i = getelementptr inbounds i8, ptr %tmp.i, i64 4
  store i64 0, ptr %tmp4.i, align 4
  %np.i = call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.pstr.nl, i32 1, ptr nonnull %tmp.i)
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %tmp.i)
  %puts16 = call i32 @puts(ptr nonnull dereferenceable(1) @.str.true)
  %t140 = call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.int, i64 5)
  %t143 = icmp sgt i64 %var.stack.33.sroa.10.1, 0
  br i1 %t143, label %drop.vec.free.42, label %archx_str_drop.exit

drop.vec.free.42:                                 ; preds = %archx_fn_6_arrays_11_sieve_count.exit
  call void @free(ptr %var.stack.33.sroa.20.1)
  br label %archx_str_drop.exit

archx_str_drop.exit:                              ; preds = %archx_fn_6_arrays_11_sieve_count.exit, %drop.vec.free.42
  ret i32 0
}

; Function Attrs: noinline nounwind
define private fastcc nonnull align 16 ptr @archx_region_alloc_slow(ptr nocapture %reg) unnamed_addr #1 {
entry:
  %blk = tail call noalias align 16 dereferenceable_or_null(65552) ptr @malloc(i64 65552)
  %isnull = icmp eq ptr %blk, null
  br i1 %isnull, label %oom, label %ok

oom:                                              ; preds = %entry
  tail call fastcc void @archx_oom_fail()
  unreachable

ok:                                               ; preds = %entry
  store ptr null, ptr %blk, align 16
  %cap_ptr = getelementptr inbounds i8, ptr %blk, i64 8
  store i64 65536, ptr %cap_ptr, align 8
  %tail_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i64 0, i32 3
  %old_tail = load ptr, ptr %tail_slot, align 8
  %has_tail.not = icmp eq ptr %old_tail, null
  %head_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i64 0, i32 2
  %head_slot.sink = select i1 %has_tail.not, ptr %head_slot, ptr %old_tail
  store ptr %blk, ptr %head_slot.sink, align 8
  store ptr %blk, ptr %tail_slot, align 8
  %data = getelementptr inbounds i8, ptr %blk, i64 16
  %new_cur = getelementptr inbounds i8, ptr %blk, i64 128
  %new_end = getelementptr inbounds i8, ptr %blk, i64 65552
  %end_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i64 0, i32 1
  store ptr %new_cur, ptr %reg, align 8
  store ptr %new_end, ptr %end_slot, align 8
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
  %cfits = icmp sgt i64 %ccap, 111
  br i1 %cfits, label %reuse_cand, label %drop_stale_chain

common.ret:                                       ; preds = %slow, %reuse_cand
  %common.ret.op = phi ptr [ %cdata, %reuse_cand ], [ %res, %slow ]
  ret ptr %common.ret.op

reuse_cand:                                       ; preds = %check_cand_cap
  store ptr %cand, ptr %tail_slot, align 8
  %cdata = getelementptr inbounds i8, ptr %cand, i64 16
  %ccur = getelementptr inbounds i8, ptr %cand, i64 128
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
define private fastcc void @archx_bounds_fail(i64 %idx, i64 %len) unnamed_addr #2 {
entry:
  %c = tail call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.err.bounds, i64 %idx, i64 %len)
  tail call void @exit(i32 101)
  unreachable
}

; Function Attrs: cold noreturn nounwind
define private fastcc void @archx_int_overflow_fail() unnamed_addr #2 {
entry:
  %puts = tail call i32 @puts(ptr nonnull dereferenceable(1) @str.3)
  tail call void @exit(i32 101)
  unreachable
}

; Function Attrs: cold noreturn nounwind
define private fastcc void @archx_oom_fail() unnamed_addr #2 {
entry:
  %puts = tail call i32 @puts(ptr nonnull dereferenceable(1) @str.4)
  tail call void @exit(i32 101)
  unreachable
}

; Function Attrs: nofree nounwind
declare noundef i32 @printf(ptr nocapture noundef readonly, ...) local_unnamed_addr #3

; Function Attrs: mustprogress nofree nounwind willreturn allockind("alloc,uninitialized") allocsize(0) memory(inaccessiblemem: readwrite)
declare noalias noundef ptr @malloc(i64 noundef) local_unnamed_addr #4

; Function Attrs: mustprogress nounwind willreturn allockind("realloc") allocsize(1) memory(argmem: readwrite, inaccessiblemem: readwrite)
declare noalias noundef ptr @realloc(ptr allocptr nocapture, i64 noundef) local_unnamed_addr #5

; Function Attrs: mustprogress nounwind willreturn allockind("free") memory(argmem: readwrite, inaccessiblemem: readwrite)
declare void @free(ptr allocptr nocapture noundef) local_unnamed_addr #6

; Function Attrs: mustprogress nocallback nofree nounwind willreturn memory(argmem: write)
declare void @llvm.memset.p0.i64(ptr nocapture writeonly, i8, i64, i1 immarg) #7

; Function Attrs: mustprogress nocallback nofree nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i64, i1 immarg) #8

; Function Attrs: mustprogress nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare { i64, i1 } @llvm.smul.with.overflow.i64(i64, i64) #9

; Function Attrs: mustprogress nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare { i64, i1 } @llvm.sadd.with.overflow.i64(i64, i64) #9

; Function Attrs: nofree nounwind
declare noundef i32 @putchar(i32 noundef) local_unnamed_addr #3

; Function Attrs: cold noreturn nounwind
declare void @exit(i32) local_unnamed_addr #2

; Function Attrs: nofree nounwind
declare noundef i32 @puts(ptr nocapture noundef readonly) local_unnamed_addr #3

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.abs.i64(i64, i1 immarg) #10

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.smin.i64(i64, i64) #10

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.umax.i64(i64, i64) #10

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(i64 immarg, ptr nocapture) #11

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(i64 immarg, ptr nocapture) #11

attributes #0 = { nounwind }
attributes #1 = { noinline nounwind }
attributes #2 = { cold noreturn nounwind }
attributes #3 = { nofree nounwind }
attributes #4 = { mustprogress nofree nounwind willreturn allockind("alloc,uninitialized") allocsize(0) memory(inaccessiblemem: readwrite) "alloc-family"="malloc" }
attributes #5 = { mustprogress nounwind willreturn allockind("realloc") allocsize(1) memory(argmem: readwrite, inaccessiblemem: readwrite) "alloc-family"="malloc" }
attributes #6 = { mustprogress nounwind willreturn allockind("free") memory(argmem: readwrite, inaccessiblemem: readwrite) "alloc-family"="malloc" }
attributes #7 = { mustprogress nocallback nofree nounwind willreturn memory(argmem: write) }
attributes #8 = { mustprogress nocallback nofree nounwind willreturn memory(argmem: readwrite) }
attributes #9 = { mustprogress nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #10 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #11 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }

!llvm.module.flags = !{!0, !1, !2, !3}
!archx.proofs = !{!4, !5, !6, !4, !7, !8, !9, !10, !11, !12, !13, !14, !15, !16, !17, !18, !19, !20, !21, !22, !23, !24, !25, !26, !27, !28, !29, !30, !31, !32, !33, !34, !35, !36, !37, !38, !39, !40}

!0 = !{i32 1, !"archx.dialect", !"native"}
!1 = !{i32 1, !"archx.directive_version", !"1"}
!2 = !{i32 1, !"archx.wrapping", !"false"}
!3 = !{i32 1, !"archx.safety_optouts", !"none"}
!4 = !{!"function", !"archx_fn_6_arrays_3_dot", !"value", !"bounds:a[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"7", !"detail", !"for-loop induction variable `i` is bounded by `len(a)`; the array length does not change in the loop body"}
!5 = !{!"function", !"archx_fn_6_arrays_3_dot", !"value", !"bounds:b[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"7", !"detail", !"for-loop induction variable `i` is bounded by `len(b)`; the array length does not change in the loop body"}
!6 = !{!"function", !"archx_fn_6_arrays_3_dot", !"value", !"%t24", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"6", !"detail", !"for-loop step: induction variable `i` is guarded by `i < end` with step 1, so i + 1 <= end <= i64::MAX; step counter increments are non-negative"}
!7 = !{!"function", !"archx_fn_6_arrays_3_dot", !"value", !"%t48", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"6", !"detail", !"for-loop slow-path step: induction variable `i` is guarded by `i < end` with step 1; i + 1 fits i64"}
!8 = !{!"function", !"archx_fn_6_arrays_11_sieve_count", !"value", !"%t4", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"11", !"detail", !"escape analysis proved non-escaping list[bool] repeat with dynamic count does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free"}
!9 = !{!"function", !"archx_fn_6_arrays_11_sieve_count", !"value", !"%t5", !"kind", !"range", !"site", !"arithmetic", !"line", !"11", !"detail", !"emit_repeat_count_check guarantees 0 <= count <= MAX_ARRAY_LEN (2^47), so -count fits i64"}
!10 = !{!"function", !"archx_fn_6_arrays_11_sieve_count", !"value", !"%t9", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"11", !"detail", !"escape analysis proved binding `is_prime` of type `list[bool]` never escapes its frame; its initializer performed 1 implicit frame-region allocation(s) instead of heap malloc/free"}
!11 = !{!"function", !"archx_fn_6_arrays_11_sieve_count", !"value", !"bounds:is_prime[j]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"20", !"detail", !"for-loop induction variable `j` lies in [0, limit) and array `is_prime` has length `limit`"}
!12 = !{!"function", !"archx_fn_6_arrays_11_sieve_count", !"value", !"bounds:is_prime[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"26", !"detail", !"for-loop induction variable `i` lies in [0, limit) and array `is_prime` has length `limit`"}
!13 = !{!"function", !"archx_fn_6_arrays_11_sieve_count", !"value", !"%t97", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"25", !"detail", !"for-loop step for `i`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!14 = !{!"function", !"main", !"value", !"%t1", !"kind", !"aligned", !"site", !"stack-promote", !"line", !"41", !"detail", !"non-escaping list[int] with constant count 4 (32 bytes <= 4096) is promoted to an align-16 stack alloca; negative region-marker capacity prevents free/realloc of stack storage"}
!15 = !{!"function", !"main", !"value", !"bounds:nums[1]", !"kind", !"range", !"site", !"bounds-elided", !"line", !"42", !"detail", !"constant index 1 lies in [0, 4) of known-length array `nums`"}
!16 = !{!"function", !"main", !"value", !"%t26", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"43", !"detail", !"list print loop index is guarded by pi < len and live list lengths are <= MAX_ARRAY_LEN (2^47); pi + 1 fits i64"}
!17 = !{!"function", !"main", !"value", !"%t39", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"48", !"detail", !"*: [0, 4] * [10, 10] => [0, 40] fits i64"}
!18 = !{!"function", !"main", !"value", !"%t45", !"kind", !"range", !"site", !"arithmetic", !"line", !"48", !"detail", !"ArchxVec capacity is in [-MAX_ARRAY_LEN, MAX_ARRAY_LEN] (heap capacity or negative region marker); negation fits i64"}
!19 = !{!"function", !"main", !"value", !"%t64", !"kind", !"aligned", !"site", !"allocation", !"line", !"48", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!20 = !{!"function", !"main", !"value", !"%t64", !"kind", !"noalias", !"site", !"allocation", !"line", !"48", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!21 = !{!"function", !"main", !"value", !"%t64", !"kind", !"nonnull", !"site", !"allocation", !"line", !"48", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!22 = !{!"function", !"main", !"value", !"%t70", !"kind", !"aligned", !"site", !"allocation", !"line", !"48", !"detail", !"realloc preserves the 16-byte Archx allocation alignment (declared align 16)"}
!23 = !{!"function", !"main", !"value", !"%t70", !"kind", !"nonnull", !"site", !"allocation", !"line", !"48", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!24 = !{!"function", !"main", !"value", !"%t78", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"48", !"detail", !"live ArchxVec length is bounded by MAX_ARRAY_LEN (2^47); len + 1 fits i64"}
!25 = !{!"function", !"main", !"value", !"%t81", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"47", !"detail", !"for-loop step for `i`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!26 = !{!"function", !"main", !"value", !"%t85", !"kind", !"range", !"site", !"arithmetic", !"line", !"49", !"detail", !"pop's empty-check branch guarantees len > 0 and live lengths are <= MAX_ARRAY_LEN; len - 1 fits i64"}
!27 = !{!"function", !"main", !"value", !"%t103", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"51", !"detail", !"list print loop index is guarded by pi < len and live list lengths are <= MAX_ARRAY_LEN (2^47); pi + 1 fits i64"}
!28 = !{!"function", !"main", !"value", !"%t105", !"kind", !"aligned", !"site", !"allocation", !"line", !"53", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!29 = !{!"function", !"main", !"value", !"%t105", !"kind", !"noalias", !"site", !"allocation", !"line", !"53", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!30 = !{!"function", !"main", !"value", !"%t105", !"kind", !"nonnull", !"site", !"allocation", !"line", !"53", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!31 = !{!"function", !"main", !"value", !"%t114", !"kind", !"aligned", !"site", !"allocation", !"line", !"53", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!32 = !{!"function", !"main", !"value", !"%t114", !"kind", !"noalias", !"site", !"allocation", !"line", !"53", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!33 = !{!"function", !"main", !"value", !"%t114", !"kind", !"nonnull", !"site", !"allocation", !"line", !"53", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!34 = !{!"function", !"archx_vec_clone_i", !"value", !"%t5", !"kind", !"aligned", !"site", !"allocation", !"line", !"46", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!35 = !{!"function", !"archx_vec_clone_i", !"value", !"%t5", !"kind", !"noalias", !"site", !"allocation", !"line", !"46", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!36 = !{!"function", !"archx_vec_clone_i", !"value", !"%t5", !"kind", !"nonnull", !"site", !"allocation", !"line", !"46", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!37 = !{!"function", !"archx_region_alloc_slow", !"value", !"%tot", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"region allocator overflow guard (body_sz <= i64::MAX - 16) dominates body_sz + 16"}
!38 = !{!"function", !"archx_region_alloc", !"value", !"%a1", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"region allocator overflow guard (sz <= i64::MAX - 15) dominates sz + 15"}
!39 = !{!"function", !"archx_str_eq", !"value", !"%rem", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"long-string branch proves len > 12 and len <= 2^32-1; len - 4 is non-negative and fits i64"}
!40 = !{!"function", !"archx_str_print", !"value", !"%bnext", !"kind", !"loop-bound", !"site", !"runtime", !"line", !"", !"detail", !"string print loop index bi < 32-bit string length len <= 2^32-1; bi + 1 fits i64"}
