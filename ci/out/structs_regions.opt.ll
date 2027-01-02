; ModuleID = 'ci/out/structs_regions.ll'
source_filename = "structs_regions.archx.lang"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-pc-linux-gnu"

%ArchxRegion = type { ptr, ptr, ptr, ptr }
%ArchxStr = type { i64, i64 }

@.fmt.int = private unnamed_addr constant [6 x i8] c"%lld\0A\00", align 1
@.fmt.pstr.nl = private unnamed_addr constant [6 x i8] c"%.*s\0A\00", align 1
@__archx_any_loc = thread_local local_unnamed_addr global i64 0, align 8
@str = private unnamed_addr constant [38 x i8] c"archx runtime panic: integer overflow\00", align 1
@str.1 = private unnamed_addr constant [35 x i8] c"archx runtime panic: out of memory\00", align 1

; Function Attrs: nounwind
define noundef i32 @main(i32 %argc, ptr nocapture readnone %argv) local_unnamed_addr #0 {
entry:
  %tmp.i = alloca [12 x i8], align 4
  %func.region.i = alloca %ArchxRegion, align 8
  %frame.region.4.i = alloca %ArchxRegion, align 8
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %frame.region.4.i)
  %.fca.1.gep.i = getelementptr inbounds %ArchxRegion, ptr %frame.region.4.i, i64 0, i32 1
  %.fca.2.gep.i = getelementptr inbounds %ArchxRegion, ptr %frame.region.4.i, i64 0, i32 2
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(32) %frame.region.4.i, i8 0, i64 32, i1 false)
  %res.i.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %frame.region.4.i, i64 256)
  %res.i.i13 = ptrtoint ptr %res.i.i to i64
  tail call void @llvm.memset.p0.i64(ptr noundef nonnull align 16 dereferenceable(256) %res.i.i, i8 0, i64 256, i1 false)
  %cur.i14.i = load ptr, ptr %frame.region.4.i, align 8
  %end.i15.i = load ptr, ptr %.fca.1.gep.i, align 8
  %cur_i.i16.i = ptrtoint ptr %cur.i14.i to i64
  %end_i.i17.i = ptrtoint ptr %end.i15.i to i64
  %rem.i18.i = sub i64 %end_i.i17.i, %cur_i.i16.i
  %fits.not.i19.i = icmp slt i64 %rem.i18.i, 256
  br i1 %fits.not.i19.i, label %fallback.i23.i, label %fast.i20.i

fast.i20.i:                                       ; preds = %entry
  %next.i21.i = getelementptr inbounds i8, ptr %cur.i14.i, i64 256
  store ptr %next.i21.i, ptr %frame.region.4.i, align 8
  br label %archx_region_alloc.exit25.i

fallback.i23.i:                                   ; preds = %entry
  %res.i24.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %frame.region.4.i, i64 256)
  %cur.i27.pre.i = load ptr, ptr %frame.region.4.i, align 8
  %end.i28.pre.i = load ptr, ptr %.fca.1.gep.i, align 8
  %.pre.i = ptrtoint ptr %end.i28.pre.i to i64
  br label %archx_region_alloc.exit25.i

archx_region_alloc.exit25.i:                      ; preds = %fallback.i23.i, %fast.i20.i
  %end_i.i30.pre-phi.i = phi i64 [ %end_i.i17.i, %fast.i20.i ], [ %.pre.i, %fallback.i23.i ]
  %cur.i27.i = phi ptr [ %next.i21.i, %fast.i20.i ], [ %cur.i27.pre.i, %fallback.i23.i ]
  %common.ret.op.i22.i = phi ptr [ %cur.i14.i, %fast.i20.i ], [ %res.i24.i, %fallback.i23.i ]
  %common.ret.op.i22.i12 = ptrtoint ptr %common.ret.op.i22.i to i64
  tail call void @llvm.memset.p0.i64(ptr noundef nonnull align 16 dereferenceable(256) %common.ret.op.i22.i, i8 0, i64 256, i1 false)
  %cur_i.i29.i = ptrtoint ptr %cur.i27.i to i64
  %rem.i31.i = sub i64 %end_i.i30.pre-phi.i, %cur_i.i29.i
  %fits.not.i32.i = icmp slt i64 %rem.i31.i, 256
  br i1 %fits.not.i32.i, label %fallback.i36.i, label %fast.i33.i

fast.i33.i:                                       ; preds = %archx_region_alloc.exit25.i
  %next.i34.i = getelementptr inbounds i8, ptr %cur.i27.i, i64 256
  store ptr %next.i34.i, ptr %frame.region.4.i, align 8
  br label %archx_region_alloc.exit38.i

fallback.i36.i:                                   ; preds = %archx_region_alloc.exit25.i
  %res.i37.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %frame.region.4.i, i64 256)
  br label %archx_region_alloc.exit38.i

archx_region_alloc.exit38.i:                      ; preds = %fallback.i36.i, %fast.i33.i
  %common.ret.op.i35.i = phi ptr [ %cur.i27.i, %fast.i33.i ], [ %res.i37.i, %fallback.i36.i ]
  store i64 1, ptr %common.ret.op.i35.i, align 8
  %t19.1.i = getelementptr inbounds i64, ptr %common.ret.op.i35.i, i64 1
  store i64 1, ptr %t19.1.i, align 8
  %t19.2.i = getelementptr inbounds i64, ptr %common.ret.op.i35.i, i64 2
  store i64 1, ptr %t19.2.i, align 8
  %t19.3.i = getelementptr inbounds i64, ptr %common.ret.op.i35.i, i64 3
  store i64 1, ptr %t19.3.i, align 8
  %t19.4.i = getelementptr inbounds i64, ptr %common.ret.op.i35.i, i64 4
  store i64 1, ptr %t19.4.i, align 8
  %t19.5.i = getelementptr inbounds i64, ptr %common.ret.op.i35.i, i64 5
  store i64 1, ptr %t19.5.i, align 8
  %t19.6.i = getelementptr inbounds i64, ptr %common.ret.op.i35.i, i64 6
  store i64 1, ptr %t19.6.i, align 8
  %t19.7.i = getelementptr inbounds i64, ptr %common.ret.op.i35.i, i64 7
  store i64 1, ptr %t19.7.i, align 8
  %t19.8.i = getelementptr inbounds i64, ptr %common.ret.op.i35.i, i64 8
  store i64 1, ptr %t19.8.i, align 8
  %t19.9.i = getelementptr inbounds i64, ptr %common.ret.op.i35.i, i64 9
  store i64 1, ptr %t19.9.i, align 8
  %t19.10.i = getelementptr inbounds i64, ptr %common.ret.op.i35.i, i64 10
  store i64 1, ptr %t19.10.i, align 8
  %t19.11.i = getelementptr inbounds i64, ptr %common.ret.op.i35.i, i64 11
  store i64 1, ptr %t19.11.i, align 8
  %t19.12.i = getelementptr inbounds i64, ptr %common.ret.op.i35.i, i64 12
  store i64 1, ptr %t19.12.i, align 8
  %t19.13.i = getelementptr inbounds i64, ptr %common.ret.op.i35.i, i64 13
  store i64 1, ptr %t19.13.i, align 8
  %t19.14.i = getelementptr inbounds i64, ptr %common.ret.op.i35.i, i64 14
  store i64 1, ptr %t19.14.i, align 8
  %t19.15.i = getelementptr inbounds i64, ptr %common.ret.op.i35.i, i64 15
  store i64 1, ptr %t19.15.i, align 8
  %t19.16.i = getelementptr inbounds i64, ptr %common.ret.op.i35.i, i64 16
  store i64 1, ptr %t19.16.i, align 8
  %t19.17.i = getelementptr inbounds i64, ptr %common.ret.op.i35.i, i64 17
  store i64 1, ptr %t19.17.i, align 8
  %t19.18.i = getelementptr inbounds i64, ptr %common.ret.op.i35.i, i64 18
  store i64 1, ptr %t19.18.i, align 8
  %t19.19.i = getelementptr inbounds i64, ptr %common.ret.op.i35.i, i64 19
  store i64 1, ptr %t19.19.i, align 8
  %t19.20.i = getelementptr inbounds i64, ptr %common.ret.op.i35.i, i64 20
  store i64 1, ptr %t19.20.i, align 8
  %t19.21.i = getelementptr inbounds i64, ptr %common.ret.op.i35.i, i64 21
  store i64 1, ptr %t19.21.i, align 8
  %t19.22.i = getelementptr inbounds i64, ptr %common.ret.op.i35.i, i64 22
  store i64 1, ptr %t19.22.i, align 8
  %t19.23.i = getelementptr inbounds i64, ptr %common.ret.op.i35.i, i64 23
  store i64 1, ptr %t19.23.i, align 8
  %t19.24.i = getelementptr inbounds i64, ptr %common.ret.op.i35.i, i64 24
  store i64 1, ptr %t19.24.i, align 8
  %t19.25.i = getelementptr inbounds i64, ptr %common.ret.op.i35.i, i64 25
  store i64 1, ptr %t19.25.i, align 8
  %t19.26.i = getelementptr inbounds i64, ptr %common.ret.op.i35.i, i64 26
  store i64 1, ptr %t19.26.i, align 8
  %t19.27.i = getelementptr inbounds i64, ptr %common.ret.op.i35.i, i64 27
  store i64 1, ptr %t19.27.i, align 8
  %t19.28.i = getelementptr inbounds i64, ptr %common.ret.op.i35.i, i64 28
  store i64 1, ptr %t19.28.i, align 8
  %t19.29.i = getelementptr inbounds i64, ptr %common.ret.op.i35.i, i64 29
  store i64 1, ptr %t19.29.i, align 8
  %t19.30.i = getelementptr inbounds i64, ptr %common.ret.op.i35.i, i64 30
  store i64 1, ptr %t19.30.i, align 8
  %t19.31.i = getelementptr inbounds i64, ptr %common.ret.op.i35.i, i64 31
  store i64 1, ptr %t19.31.i, align 8
  %cur.i40.i = load ptr, ptr %frame.region.4.i, align 8
  %end.i41.i = load ptr, ptr %.fca.1.gep.i, align 8
  %cur_i.i42.i = ptrtoint ptr %cur.i40.i to i64
  %end_i.i43.i = ptrtoint ptr %end.i41.i to i64
  %rem.i44.i = sub i64 %end_i.i43.i, %cur_i.i42.i
  %fits.not.i45.i = icmp slt i64 %rem.i44.i, 256
  br i1 %fits.not.i45.i, label %fallback.i49.i, label %fast.i46.i

fast.i46.i:                                       ; preds = %archx_region_alloc.exit38.i
  %next.i47.i = getelementptr inbounds i8, ptr %cur.i40.i, i64 256
  store ptr %next.i47.i, ptr %frame.region.4.i, align 8
  br label %archx_region_alloc.exit51.i

fallback.i49.i:                                   ; preds = %archx_region_alloc.exit38.i
  %res.i50.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %frame.region.4.i, i64 256)
  br label %archx_region_alloc.exit51.i

archx_region_alloc.exit51.i:                      ; preds = %fallback.i49.i, %fast.i46.i
  %common.ret.op.i48.i = phi ptr [ %cur.i40.i, %fast.i46.i ], [ %res.i50.i, %fallback.i49.i ]
  store i64 2, ptr %common.ret.op.i48.i, align 8
  %t28.1.i = getelementptr inbounds i64, ptr %common.ret.op.i48.i, i64 1
  store i64 2, ptr %t28.1.i, align 8
  %t28.2.i = getelementptr inbounds i64, ptr %common.ret.op.i48.i, i64 2
  store i64 2, ptr %t28.2.i, align 8
  %t28.3.i = getelementptr inbounds i64, ptr %common.ret.op.i48.i, i64 3
  store i64 2, ptr %t28.3.i, align 8
  %t28.4.i = getelementptr inbounds i64, ptr %common.ret.op.i48.i, i64 4
  store i64 2, ptr %t28.4.i, align 8
  %t28.5.i = getelementptr inbounds i64, ptr %common.ret.op.i48.i, i64 5
  store i64 2, ptr %t28.5.i, align 8
  %t28.6.i = getelementptr inbounds i64, ptr %common.ret.op.i48.i, i64 6
  store i64 2, ptr %t28.6.i, align 8
  %t28.7.i = getelementptr inbounds i64, ptr %common.ret.op.i48.i, i64 7
  store i64 2, ptr %t28.7.i, align 8
  %t28.8.i = getelementptr inbounds i64, ptr %common.ret.op.i48.i, i64 8
  store i64 2, ptr %t28.8.i, align 8
  %t28.9.i = getelementptr inbounds i64, ptr %common.ret.op.i48.i, i64 9
  store i64 2, ptr %t28.9.i, align 8
  %t28.10.i = getelementptr inbounds i64, ptr %common.ret.op.i48.i, i64 10
  store i64 2, ptr %t28.10.i, align 8
  %t28.11.i = getelementptr inbounds i64, ptr %common.ret.op.i48.i, i64 11
  store i64 2, ptr %t28.11.i, align 8
  %t28.12.i = getelementptr inbounds i64, ptr %common.ret.op.i48.i, i64 12
  store i64 2, ptr %t28.12.i, align 8
  %t28.13.i = getelementptr inbounds i64, ptr %common.ret.op.i48.i, i64 13
  store i64 2, ptr %t28.13.i, align 8
  %t28.14.i = getelementptr inbounds i64, ptr %common.ret.op.i48.i, i64 14
  store i64 2, ptr %t28.14.i, align 8
  %t28.15.i = getelementptr inbounds i64, ptr %common.ret.op.i48.i, i64 15
  store i64 2, ptr %t28.15.i, align 8
  %t28.16.i = getelementptr inbounds i64, ptr %common.ret.op.i48.i, i64 16
  store i64 2, ptr %t28.16.i, align 8
  %t28.17.i = getelementptr inbounds i64, ptr %common.ret.op.i48.i, i64 17
  store i64 2, ptr %t28.17.i, align 8
  %t28.18.i = getelementptr inbounds i64, ptr %common.ret.op.i48.i, i64 18
  store i64 2, ptr %t28.18.i, align 8
  %t28.19.i = getelementptr inbounds i64, ptr %common.ret.op.i48.i, i64 19
  store i64 2, ptr %t28.19.i, align 8
  %t28.20.i = getelementptr inbounds i64, ptr %common.ret.op.i48.i, i64 20
  store i64 2, ptr %t28.20.i, align 8
  %t28.21.i = getelementptr inbounds i64, ptr %common.ret.op.i48.i, i64 21
  store i64 2, ptr %t28.21.i, align 8
  %t28.22.i = getelementptr inbounds i64, ptr %common.ret.op.i48.i, i64 22
  store i64 2, ptr %t28.22.i, align 8
  %t28.23.i = getelementptr inbounds i64, ptr %common.ret.op.i48.i, i64 23
  store i64 2, ptr %t28.23.i, align 8
  %t28.24.i = getelementptr inbounds i64, ptr %common.ret.op.i48.i, i64 24
  store i64 2, ptr %t28.24.i, align 8
  %t28.25.i = getelementptr inbounds i64, ptr %common.ret.op.i48.i, i64 25
  store i64 2, ptr %t28.25.i, align 8
  %t28.26.i = getelementptr inbounds i64, ptr %common.ret.op.i48.i, i64 26
  store i64 2, ptr %t28.26.i, align 8
  %t28.27.i = getelementptr inbounds i64, ptr %common.ret.op.i48.i, i64 27
  store i64 2, ptr %t28.27.i, align 8
  %t28.28.i = getelementptr inbounds i64, ptr %common.ret.op.i48.i, i64 28
  store i64 2, ptr %t28.28.i, align 8
  %t28.29.i = getelementptr inbounds i64, ptr %common.ret.op.i48.i, i64 29
  store i64 2, ptr %t28.29.i, align 8
  %t28.30.i = getelementptr inbounds i64, ptr %common.ret.op.i48.i, i64 30
  store i64 2, ptr %t28.30.i, align 8
  %t28.31.i = getelementptr inbounds i64, ptr %common.ret.op.i48.i, i64 31
  store i64 2, ptr %t28.31.i, align 8
  %0 = sub i64 %common.ret.op.i22.i12, %res.i.i13
  %diff.check = icmp ult i64 %0, 16
  br i1 %diff.check, label %overflow.ok.13.i, label %vector.body

vector.body:                                      ; preds = %archx_region_alloc.exit51.i, %vector.body
  %index = phi i64 [ %index.next, %vector.body ], [ 0, %archx_region_alloc.exit51.i ]
  %vec.ind = phi <2 x i64> [ %vec.ind.next, %vector.body ], [ <i64 0, i64 1>, %archx_region_alloc.exit51.i ]
  %1 = shl nuw nsw <2 x i64> %vec.ind, <i64 1, i64 1>
  %2 = getelementptr inbounds i64, ptr %res.i.i, i64 %index
  store <2 x i64> %1, ptr %2, align 16
  %3 = mul nuw nsw <2 x i64> %vec.ind, <i64 3, i64 3>
  %4 = getelementptr inbounds i64, ptr %common.ret.op.i22.i, i64 %index
  store <2 x i64> %3, ptr %4, align 8
  %index.next = add nuw i64 %index, 2
  %vec.ind.next = add <2 x i64> %vec.ind, <i64 2, i64 2>
  %5 = icmp eq i64 %index.next, 32
  br i1 %5, label %for.cond.20.preheader.i.preheader, label %vector.body, !llvm.loop !42

overflow.ok.13.i:                                 ; preds = %archx_region_alloc.exit51.i, %overflow.ok.13.i
  %for.i.30.056.i = phi i64 [ %t47.i.1, %overflow.ok.13.i ], [ 0, %archx_region_alloc.exit51.i ]
  %t37.i = shl nuw nsw i64 %for.i.30.056.i, 1
  %t35.i = getelementptr inbounds i64, ptr %res.i.i, i64 %for.i.30.056.i
  store i64 %t37.i, ptr %t35.i, align 16
  %t43.i = mul nuw nsw i64 %for.i.30.056.i, 3
  %t41.i = getelementptr inbounds i64, ptr %common.ret.op.i22.i, i64 %for.i.30.056.i
  store i64 %t43.i, ptr %t41.i, align 8
  %t47.i = or disjoint i64 %for.i.30.056.i, 1
  %t37.i.1 = shl nuw nsw i64 %t47.i, 1
  %t35.i.1 = getelementptr inbounds i64, ptr %res.i.i, i64 %t47.i
  store i64 %t37.i.1, ptr %t35.i.1, align 8
  %t43.i.1 = mul nuw nsw i64 %t47.i, 3
  %t41.i.1 = getelementptr inbounds i64, ptr %common.ret.op.i22.i, i64 %t47.i
  store i64 %t43.i.1, ptr %t41.i.1, align 8
  %t47.i.1 = add nuw nsw i64 %for.i.30.056.i, 2
  %exitcond.not.i.1 = icmp eq i64 %t47.i.1, 32
  br i1 %exitcond.not.i.1, label %for.cond.20.preheader.i.preheader, label %overflow.ok.13.i, !llvm.loop !45

for.cond.20.preheader.i.preheader:                ; preds = %vector.body, %overflow.ok.13.i
  br label %for.cond.20.preheader.i

for.cond.20.preheader.i:                          ; preds = %for.cond.20.preheader.i.preheader, %overflow.ok.33.7.i
  %for.t.48.059.i = phi i64 [ %t89.i, %overflow.ok.33.7.i ], [ 0, %for.cond.20.preheader.i.preheader ]
  br label %for.body.21.i

for.body.21.i:                                    ; preds = %overflow.ok.27.i, %for.cond.20.preheader.i
  %for.i.52.057.i = phi i64 [ 0, %for.cond.20.preheader.i ], [ %t75.i, %overflow.ok.27.i ]
  %t57.i = getelementptr inbounds i64, ptr %res.i.i, i64 %for.i.52.057.i
  %t58.i = load i64, ptr %t57.i, align 8
  %t60.i = getelementptr inbounds i64, ptr %common.ret.op.i35.i, i64 %for.i.52.057.i
  %t61.i = load i64, ptr %t60.i, align 8
  %t62.i = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t58.i, i64 %t61.i)
  %t64.i = extractvalue { i64, i1 } %t62.i, 1
  br i1 %t64.i, label %overflow.add.24.i, label %overflow.ok.25.i

overflow.add.24.i:                                ; preds = %for.body.21.i
  tail call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.25.i:                                 ; preds = %for.body.21.i
  %t63.i = extractvalue { i64, i1 } %t62.i, 0
  store i64 %t63.i, ptr %t57.i, align 8
  %t66.i = getelementptr inbounds i64, ptr %common.ret.op.i22.i, i64 %for.i.52.057.i
  %t67.i = load i64, ptr %t66.i, align 8
  %t69.i = getelementptr inbounds i64, ptr %common.ret.op.i48.i, i64 %for.i.52.057.i
  %t70.i = load i64, ptr %t69.i, align 8
  %t71.i = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t67.i, i64 %t70.i)
  %t73.i = extractvalue { i64, i1 } %t71.i, 1
  br i1 %t73.i, label %overflow.add.26.i, label %overflow.ok.27.i

overflow.add.26.i:                                ; preds = %overflow.ok.25.i
  tail call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.27.i:                                 ; preds = %overflow.ok.25.i
  %t72.i = extractvalue { i64, i1 } %t71.i, 0
  store i64 %t72.i, ptr %t66.i, align 8
  %t75.i = add nuw nsw i64 %for.i.52.057.i, 1
  %exitcond62.not.i = icmp eq i64 %t75.i, 32
  br i1 %exitcond62.not.i, label %for.body.29.preheader.i, label %for.body.21.i

for.body.29.preheader.i:                          ; preds = %overflow.ok.27.i
  %t82.i = load i64, ptr %common.ret.op.i35.i, align 8
  %t83.i = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t82.i, i64 1)
  %t85.i = extractvalue { i64, i1 } %t83.i, 1
  br i1 %t85.i, label %overflow.add.32.i, label %overflow.ok.33.i

overflow.add.32.i:                                ; preds = %overflow.ok.33.6.i, %overflow.ok.33.5.i, %overflow.ok.33.4.i, %overflow.ok.33.3.i, %overflow.ok.33.2.i, %overflow.ok.33.1.i, %overflow.ok.33.i, %for.body.29.preheader.i
  tail call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.33.i:                                 ; preds = %for.body.29.preheader.i
  %t84.i = extractvalue { i64, i1 } %t83.i, 0
  store i64 %t84.i, ptr %common.ret.op.i35.i, align 8
  %t82.1.i = load i64, ptr %t19.4.i, align 8
  %t83.1.i = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t82.1.i, i64 1)
  %t85.1.i = extractvalue { i64, i1 } %t83.1.i, 1
  br i1 %t85.1.i, label %overflow.add.32.i, label %overflow.ok.33.1.i

overflow.ok.33.1.i:                               ; preds = %overflow.ok.33.i
  %t84.1.i = extractvalue { i64, i1 } %t83.1.i, 0
  store i64 %t84.1.i, ptr %t19.4.i, align 8
  %t82.2.i = load i64, ptr %t19.8.i, align 8
  %t83.2.i = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t82.2.i, i64 1)
  %t85.2.i = extractvalue { i64, i1 } %t83.2.i, 1
  br i1 %t85.2.i, label %overflow.add.32.i, label %overflow.ok.33.2.i

overflow.ok.33.2.i:                               ; preds = %overflow.ok.33.1.i
  %t84.2.i = extractvalue { i64, i1 } %t83.2.i, 0
  store i64 %t84.2.i, ptr %t19.8.i, align 8
  %t82.3.i = load i64, ptr %t19.12.i, align 8
  %t83.3.i = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t82.3.i, i64 1)
  %t85.3.i = extractvalue { i64, i1 } %t83.3.i, 1
  br i1 %t85.3.i, label %overflow.add.32.i, label %overflow.ok.33.3.i

overflow.ok.33.3.i:                               ; preds = %overflow.ok.33.2.i
  %t84.3.i = extractvalue { i64, i1 } %t83.3.i, 0
  store i64 %t84.3.i, ptr %t19.12.i, align 8
  %t82.4.i = load i64, ptr %t19.16.i, align 8
  %t83.4.i = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t82.4.i, i64 1)
  %t85.4.i = extractvalue { i64, i1 } %t83.4.i, 1
  br i1 %t85.4.i, label %overflow.add.32.i, label %overflow.ok.33.4.i

overflow.ok.33.4.i:                               ; preds = %overflow.ok.33.3.i
  %t84.4.i = extractvalue { i64, i1 } %t83.4.i, 0
  store i64 %t84.4.i, ptr %t19.16.i, align 8
  %t82.5.i = load i64, ptr %t19.20.i, align 8
  %t83.5.i = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t82.5.i, i64 1)
  %t85.5.i = extractvalue { i64, i1 } %t83.5.i, 1
  br i1 %t85.5.i, label %overflow.add.32.i, label %overflow.ok.33.5.i

overflow.ok.33.5.i:                               ; preds = %overflow.ok.33.4.i
  %t84.5.i = extractvalue { i64, i1 } %t83.5.i, 0
  store i64 %t84.5.i, ptr %t19.20.i, align 8
  %t82.6.i = load i64, ptr %t19.24.i, align 8
  %t83.6.i = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t82.6.i, i64 1)
  %t85.6.i = extractvalue { i64, i1 } %t83.6.i, 1
  br i1 %t85.6.i, label %overflow.add.32.i, label %overflow.ok.33.6.i

overflow.ok.33.6.i:                               ; preds = %overflow.ok.33.5.i
  %t84.6.i = extractvalue { i64, i1 } %t83.6.i, 0
  store i64 %t84.6.i, ptr %t19.24.i, align 8
  %t82.7.i = load i64, ptr %t19.28.i, align 8
  %t83.7.i = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t82.7.i, i64 1)
  %t85.7.i = extractvalue { i64, i1 } %t83.7.i, 1
  br i1 %t85.7.i, label %overflow.add.32.i, label %overflow.ok.33.7.i

overflow.ok.33.7.i:                               ; preds = %overflow.ok.33.6.i
  %t84.7.i = extractvalue { i64, i1 } %t83.7.i, 0
  store i64 %t84.7.i, ptr %t19.28.i, align 8
  %t89.i = add nuw nsw i64 %for.t.48.059.i, 1
  %exitcond63.not.i = icmp eq i64 %t89.i, 5
  br i1 %exitcond63.not.i, label %foreach.body.35.i, label %for.cond.20.preheader.i

foreach.body.35.i:                                ; preds = %overflow.ok.33.7.i, %overflow.ok.41.i.1
  %foreach.idx.91.061.i = phi i64 [ %t116.i.1, %overflow.ok.41.i.1 ], [ 0, %overflow.ok.33.7.i ]
  %var.total.90.060.i = phi i64 [ %t113.i.1, %overflow.ok.41.i.1 ], [ 0, %overflow.ok.33.7.i ]
  %t94.i = getelementptr inbounds i64, ptr %res.i.i, i64 %foreach.idx.91.061.i
  %t95.i = load i64, ptr %t94.i, align 16
  %t97.i = getelementptr inbounds i64, ptr %common.ret.op.i22.i, i64 %foreach.idx.91.061.i
  %t98.i = load i64, ptr %t97.i, align 8
  %t109.i = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t95.i, i64 %t98.i)
  %t111.i = extractvalue { i64, i1 } %t109.i, 1
  br i1 %t111.i, label %overflow.add.38.i, label %overflow.ok.39.i

overflow.add.38.i:                                ; preds = %overflow.ok.41.i, %foreach.body.35.i
  tail call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.39.i:                                 ; preds = %foreach.body.35.i
  %t110.i = extractvalue { i64, i1 } %t109.i, 0
  %t112.i = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.total.90.060.i, i64 %t110.i)
  %t114.i = extractvalue { i64, i1 } %t112.i, 1
  br i1 %t114.i, label %overflow.add.40.i, label %overflow.ok.41.i

overflow.add.40.i:                                ; preds = %overflow.ok.39.i.1, %overflow.ok.39.i
  tail call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.41.i:                                 ; preds = %overflow.ok.39.i
  %t116.i = or disjoint i64 %foreach.idx.91.061.i, 1
  %t94.i.1 = getelementptr inbounds i64, ptr %res.i.i, i64 %t116.i
  %t95.i.1 = load i64, ptr %t94.i.1, align 8
  %t97.i.1 = getelementptr inbounds i64, ptr %common.ret.op.i22.i, i64 %t116.i
  %t98.i.1 = load i64, ptr %t97.i.1, align 8
  %t109.i.1 = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t95.i.1, i64 %t98.i.1)
  %t111.i.1 = extractvalue { i64, i1 } %t109.i.1, 1
  br i1 %t111.i.1, label %overflow.add.38.i, label %overflow.ok.39.i.1

overflow.ok.39.i.1:                               ; preds = %overflow.ok.41.i
  %t113.i = extractvalue { i64, i1 } %t112.i, 0
  %t110.i.1 = extractvalue { i64, i1 } %t109.i.1, 0
  %t112.i.1 = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t113.i, i64 %t110.i.1)
  %t114.i.1 = extractvalue { i64, i1 } %t112.i.1, 1
  br i1 %t114.i.1, label %overflow.add.40.i, label %overflow.ok.41.i.1

overflow.ok.41.i.1:                               ; preds = %overflow.ok.39.i.1
  %t113.i.1 = extractvalue { i64, i1 } %t112.i.1, 0
  %t116.i.1 = add nuw nsw i64 %foreach.idx.91.061.i, 2
  %exitcond64.not.i.1 = icmp eq i64 %t116.i.1, 32
  br i1 %exitcond64.not.i.1, label %foreach.end.37.i, label %foreach.body.35.i

foreach.end.37.i:                                 ; preds = %overflow.ok.41.i.1
  %t119.i = load ptr, ptr %.fca.2.gep.i, align 8
  %empty.i.i = icmp eq ptr %t119.i, null
  br i1 %empty.i.i, label %archx_fn_15_structs_regions_7_advance.exit, label %loop.i.i

loop.i.i:                                         ; preds = %foreach.end.37.i, %loop.i.i
  %cur.i52.i = phi ptr [ %next.i53.i, %loop.i.i ], [ %t119.i, %foreach.end.37.i ]
  %next.i53.i = load ptr, ptr %cur.i52.i, align 8
  tail call void @free(ptr nonnull %cur.i52.i)
  %more.not.i.i = icmp eq ptr %next.i53.i, null
  br i1 %more.not.i.i, label %archx_fn_15_structs_regions_7_advance.exit, label %loop.i.i

archx_fn_15_structs_regions_7_advance.exit:       ; preds = %loop.i.i, %foreach.end.37.i
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %frame.region.4.i)
  %t1 = tail call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.int, i64 %t113.i.1)
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %func.region.i)
  %.fca.1.gep.i1 = getelementptr inbounds %ArchxRegion, ptr %func.region.i, i64 0, i32 1
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(32) %func.region.i, i8 0, i64 32, i1 false)
  %.fca.2.gep.i2 = getelementptr inbounds %ArchxRegion, ptr %func.region.i, i64 0, i32 2
  %res.i.i.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %func.region.i, i64 32)
  store i32 1869636978, ptr %res.i.i.i, align 16
  %atmp.i.sroa.4.0.common.ret.op.i.i.sroa_idx.i = getelementptr inbounds i8, ptr %res.i.i.i, i64 4
  store i24 3830898, ptr %atmp.i.sroa.4.0.common.ret.op.i.i.sroa_idx.i, align 4
  %dst_b.i.i = getelementptr inbounds i8, ptr %res.i.i.i, i64 7
  store i32 1701603693, ptr %dst_b.i.i, align 1
  %btmp.i.sroa.4.0.dst_b.i.sroa_idx.i = getelementptr inbounds i8, ptr %res.i.i.i, i64 11
  store i48 58709760767091, ptr %btmp.i.sroa.4.0.dst_b.i.sroa_idx.i, align 1
  %cur.i.i23.i = load ptr, ptr %func.region.i, align 8
  %end.i.i24.i = load ptr, ptr %.fca.1.gep.i1, align 8
  %cur_i.i.i25.i = ptrtoint ptr %cur.i.i23.i to i64
  %end_i.i.i26.i = ptrtoint ptr %end.i.i24.i to i64
  %rem.i.i27.i = sub i64 %end_i.i.i26.i, %cur_i.i.i25.i
  %fits.not.i.i28.i = icmp slt i64 %rem.i.i27.i, 32
  br i1 %fits.not.i.i28.i, label %fallback.i.i41.i, label %archx_str_concat.exit43.i

fallback.i.i41.i:                                 ; preds = %archx_fn_15_structs_regions_7_advance.exit
  %res.i.i42.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %func.region.i, i64 32)
  %.pre.i6 = ptrtoint ptr %res.i.i42.i to i64
  br label %archx_str_concat.exit43.i

archx_str_concat.exit43.i:                        ; preds = %fallback.i.i41.i, %archx_fn_15_structs_regions_7_advance.exit
  %rp_i.i32.pre-phi.i = phi i64 [ %.pre.i6, %fallback.i.i41.i ], [ %cur_i.i.i25.i, %archx_fn_15_structs_regions_7_advance.exit ]
  %common.ret.op.i.i31.i = phi ptr [ %res.i.i42.i, %fallback.i.i41.i ], [ %cur.i.i23.i, %archx_fn_15_structs_regions_7_advance.exit ]
  %rtagged.i33.i = or disjoint i64 %rp_i.i32.pre-phi.i, 2
  tail call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(17) %common.ret.op.i.i31.i, ptr noundef nonnull align 16 dereferenceable(17) %res.i.i.i, i64 17, i1 false)
  %dst_b.i34.i = getelementptr inbounds i8, ptr %common.ret.op.i.i31.i, i64 17
  store i24 7040826, ptr %dst_b.i34.i, align 1
  %pref32.i35.i = load i32, ptr %common.ret.op.i.i31.i, align 16
  %pref64.i36.i = zext i32 %pref32.i35.i to i64
  %pref_sh.i37.i = shl nuw i64 %pref64.i36.i, 32
  %w0_out.i38.i = or disjoint i64 %pref_sh.i37.i, 20
  %ls0.i39.i = insertvalue %ArchxStr poison, i64 %w0_out.i38.i, 0
  %ls1.i40.i = insertvalue %ArchxStr %ls0.i39.i, i64 %rtagged.i33.i, 1
  %tag.i44.i = and i64 %rtagged.i33.i, 3
  %is_reg.i.i = icmp eq i64 %tag.i44.i, 2
  br i1 %is_reg.i.i, label %dup_heap.i.i, label %archx_str_drop.exit.i

dup_heap.i.i:                                     ; preds = %archx_str_concat.exit43.i
  %dst.i.i = tail call noalias align 16 dereferenceable_or_null(20) ptr @malloc(i64 20)
  %isnull.i.i = icmp eq ptr %dst.i.i, null
  br i1 %isnull.i.i, label %oom.i.i, label %copy.i.i

oom.i.i:                                          ; preds = %dup_heap.i.i
  tail call fastcc void @archx_oom_fail()
  unreachable

copy.i.i:                                         ; preds = %dup_heap.i.i
  %src_i.i.i = and i64 %rp_i.i32.pre-phi.i, -4
  %src.i.i = inttoptr i64 %src_i.i.i to ptr
  tail call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(20) %dst.i.i, ptr noundef nonnull align 4 dereferenceable(20) %src.i.i, i64 20, i1 false)
  %dst_i.i.i = ptrtoint ptr %dst.i.i to i64
  %tagged.i.i = or disjoint i64 %dst_i.i.i, 1
  %out.i.i = insertvalue %ArchxStr %ls1.i40.i, i64 %tagged.i.i, 1
  br label %archx_str_drop.exit.i

archx_str_drop.exit.i:                            ; preds = %copy.i.i, %archx_str_concat.exit43.i
  %common.ret.op.i.i = phi %ArchxStr [ %out.i.i, %copy.i.i ], [ %ls1.i40.i, %archx_str_concat.exit43.i ]
  %t36.i = load ptr, ptr %.fca.2.gep.i2, align 8
  %empty.i45.i = icmp eq ptr %t36.i, null
  br i1 %empty.i45.i, label %archx_fn_15_structs_regions_13_format_report.exit, label %loop.i.i4

loop.i.i4:                                        ; preds = %archx_str_drop.exit.i, %loop.i.i4
  %cur.i.i = phi ptr [ %next.i.i, %loop.i.i4 ], [ %t36.i, %archx_str_drop.exit.i ]
  %next.i.i = load ptr, ptr %cur.i.i, align 8
  tail call void @free(ptr nonnull %cur.i.i)
  %more.not.i.i5 = icmp eq ptr %next.i.i, null
  br i1 %more.not.i.i5, label %archx_fn_15_structs_regions_13_format_report.exit, label %loop.i.i4

archx_fn_15_structs_regions_13_format_report.exit: ; preds = %loop.i.i4, %archx_str_drop.exit.i
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %func.region.i)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %tmp.i)
  %w0.i7 = extractvalue %ArchxStr %common.ret.op.i.i, 0
  %w1.i8 = extractvalue %ArchxStr %common.ret.op.i.i, 1
  %len.i9 = and i64 %w0.i7, 4294967295
  %short.i = icmp ult i64 %len.i9, 13
  br i1 %short.i, label %emit.i, label %emit.thread.i

emit.thread.i:                                    ; preds = %archx_fn_15_structs_regions_13_format_report.exit
  %raw.i10 = and i64 %w1.i8, -4
  %lptr.i = inttoptr i64 %raw.i10 to ptr
  br label %chk_nul.i

emit.i:                                           ; preds = %archx_fn_15_structs_regions_13_format_report.exit
  %p4.i = lshr i64 %w0.i7, 32
  %p4_32.i = trunc i64 %p4.i to i32
  store i32 %p4_32.i, ptr %tmp.i, align 4
  %tmp4.i = getelementptr inbounds i8, ptr %tmp.i, i64 4
  store i64 %w1.i8, ptr %tmp4.i, align 4
  %pos.not.i = icmp eq i64 %len.i9, 0
  br i1 %pos.not.i, label %do_nl.i, label %chk_nul.i

chk_nul.i:                                        ; preds = %emit.i, %emit.thread.i
  %data3.i = phi ptr [ %lptr.i, %emit.thread.i ], [ %tmp.i, %emit.i ]
  %nul.i = call ptr @memchr(ptr nonnull %data3.i, i32 0, i64 %len.i9)
  %has_nul.not.i = icmp eq ptr %nul.i, null
  br i1 %has_nul.not.i, label %fast_printf.i, label %byte_loop.i

fast_printf.i:                                    ; preds = %chk_nul.i
  %len32.i = trunc i64 %w0.i7 to i32
  %np.i = call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.pstr.nl, i32 %len32.i, ptr nonnull %data3.i)
  br label %archx_str_print.exit

byte_loop.i:                                      ; preds = %chk_nul.i, %byte_loop.i
  %bi.i = phi i64 [ %bnext.i, %byte_loop.i ], [ 0, %chk_nul.i ]
  %bp.i = getelementptr inbounds i8, ptr %data3.i, i64 %bi.i
  %ch8.i = load i8, ptr %bp.i, align 1
  %ch32.i = zext i8 %ch8.i to i32
  %pc.i = tail call i32 @putchar(i32 %ch32.i)
  %bnext.i = add nuw nsw i64 %bi.i, 1
  %exitcond.not.i11 = icmp eq i64 %bnext.i, %len.i9
  br i1 %exitcond.not.i11, label %do_nl.i, label %byte_loop.i

do_nl.i:                                          ; preds = %byte_loop.i, %emit.i
  %nc.i = tail call i32 @putchar(i32 10)
  br label %archx_str_print.exit

archx_str_print.exit:                             ; preds = %fast_printf.i, %do_nl.i
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %tmp.i)
  %tag.i = and i64 %w1.i8, 1
  %owned.not.i = icmp eq i64 %tag.i, 0
  %or.cond = select i1 %short.i, i1 true, i1 %owned.not.i
  br i1 %or.cond, label %archx_str_drop.exit, label %do_free.i

do_free.i:                                        ; preds = %archx_str_print.exit
  %raw.i = and i64 %w1.i8, -2
  %ptr.i = inttoptr i64 %raw.i to ptr
  call void @free(ptr %ptr.i)
  br label %archx_str_drop.exit

archx_str_drop.exit:                              ; preds = %archx_str_print.exit, %do_free.i
  ret i32 0
}

; Function Attrs: noinline nounwind
define private fastcc nonnull align 16 ptr @archx_region_alloc_slow(ptr nocapture %reg, i64 %aligned) unnamed_addr #1 {
entry:
  %body_sz = tail call i64 @llvm.smax.i64(i64 %aligned, i64 65536)
  %tot = add nuw nsw i64 %body_sz, 16
  %blk = tail call noalias align 16 ptr @malloc(i64 %tot)
  %isnull = icmp eq ptr %blk, null
  br i1 %isnull, label %oom, label %ok

oom:                                              ; preds = %entry
  tail call fastcc void @archx_oom_fail()
  unreachable

ok:                                               ; preds = %entry
  store ptr null, ptr %blk, align 16
  %cap_ptr = getelementptr inbounds i8, ptr %blk, i64 8
  store i64 %body_sz, ptr %cap_ptr, align 8
  %tail_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i64 0, i32 3
  %old_tail = load ptr, ptr %tail_slot, align 8
  %has_tail.not = icmp eq ptr %old_tail, null
  %head_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i64 0, i32 2
  %head_slot.sink = select i1 %has_tail.not, ptr %head_slot, ptr %old_tail
  store ptr %blk, ptr %head_slot.sink, align 8
  store ptr %blk, ptr %tail_slot, align 8
  %data = getelementptr inbounds i8, ptr %blk, i64 16
  %new_cur = getelementptr inbounds i8, ptr %data, i64 %aligned
  %new_end = getelementptr inbounds i8, ptr %data, i64 %body_sz
  %end_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i64 0, i32 1
  store ptr %new_cur, ptr %reg, align 8
  store ptr %new_end, ptr %end_slot, align 8
  ret ptr %data
}

; Function Attrs: noinline nounwind
define private fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nocapture %reg, i64 %aligned) unnamed_addr #1 {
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
  %cfits.not = icmp slt i64 %ccap, %aligned
  br i1 %cfits.not, label %drop_stale_chain, label %reuse_cand

common.ret:                                       ; preds = %slow, %reuse_cand
  %common.ret.op = phi ptr [ %cdata, %reuse_cand ], [ %res, %slow ]
  ret ptr %common.ret.op

reuse_cand:                                       ; preds = %check_cand_cap
  store ptr %cand, ptr %tail_slot, align 8
  %cdata = getelementptr inbounds i8, ptr %cand, i64 16
  %ccur = getelementptr inbounds i8, ptr %cdata, i64 %aligned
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
  %res = tail call fastcc nonnull align 16 ptr @archx_region_alloc_slow(ptr %reg, i64 %aligned)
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

; Function Attrs: mustprogress nounwind willreturn allockind("free") memory(argmem: readwrite, inaccessiblemem: readwrite)
declare void @free(ptr allocptr nocapture noundef) local_unnamed_addr #5

; Function Attrs: mustprogress nocallback nofree nounwind willreturn memory(argmem: write)
declare void @llvm.memset.p0.i64(ptr nocapture writeonly, i8, i64, i1 immarg) #6

; Function Attrs: mustprogress nocallback nofree nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i64, i1 immarg) #7

; Function Attrs: mustprogress nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare { i64, i1 } @llvm.sadd.with.overflow.i64(i64, i64) #8

; Function Attrs: mustprogress nofree nounwind willreturn memory(argmem: read)
declare ptr @memchr(ptr nocapture, i32, i64) local_unnamed_addr #9

; Function Attrs: nofree nounwind
declare noundef i32 @putchar(i32 noundef) local_unnamed_addr #3

; Function Attrs: cold noreturn nounwind
declare void @exit(i32) local_unnamed_addr #2

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.smax.i64(i64, i64) #10

; Function Attrs: nofree nounwind
declare noundef i32 @puts(ptr nocapture noundef readonly) local_unnamed_addr #3

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(i64 immarg, ptr nocapture) #11

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(i64 immarg, ptr nocapture) #11

attributes #0 = { nounwind }
attributes #1 = { noinline nounwind }
attributes #2 = { cold noreturn nounwind }
attributes #3 = { nofree nounwind }
attributes #4 = { mustprogress nofree nounwind willreturn allockind("alloc,uninitialized") allocsize(0) memory(inaccessiblemem: readwrite) "alloc-family"="malloc" }
attributes #5 = { mustprogress nounwind willreturn allockind("free") memory(argmem: readwrite, inaccessiblemem: readwrite) "alloc-family"="malloc" }
attributes #6 = { mustprogress nocallback nofree nounwind willreturn memory(argmem: write) }
attributes #7 = { mustprogress nocallback nofree nounwind willreturn memory(argmem: readwrite) }
attributes #8 = { mustprogress nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #9 = { mustprogress nofree nounwind willreturn memory(argmem: read) }
attributes #10 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #11 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }

!llvm.module.flags = !{!0, !1, !2, !3}
!archx.proofs = !{!4, !5, !6, !7, !8, !9, !10, !11, !12, !13, !14, !15, !16, !17, !18, !19, !20, !21, !22, !23, !23, !24, !24, !25, !26, !27, !28, !29, !30, !31, !32, !33, !34, !35, !36, !37, !38, !39, !40, !41}

!0 = !{i32 1, !"archx.dialect", !"native"}
!1 = !{i32 1, !"archx.directive_version", !"1"}
!2 = !{i32 1, !"archx.wrapping", !"false"}
!3 = !{i32 1, !"archx.safety_optouts", !"none"}
!4 = !{!"function", !"archx_fn_15_structs_regions_7_advance", !"value", !"%t1", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"12", !"detail", !"allocation element count is bounded by MAX_ARRAY_LEN (2^47) and constant element size 8 <= 24; product fits i64"}
!5 = !{!"function", !"archx_fn_15_structs_regions_7_advance", !"value", !"%t5", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"12", !"detail", !"escape analysis proved non-escaping SoA plane `int` does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free"}
!6 = !{!"function", !"archx_fn_15_structs_regions_7_advance", !"value", !"%t6", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"12", !"detail", !"fill count is validated by emit_repeat_count_check in [0, MAX_ARRAY_LEN] (2^47); count << 3 fits i64"}
!7 = !{!"function", !"archx_fn_15_structs_regions_7_advance", !"value", !"%t7", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"12", !"detail", !"allocation element count is bounded by MAX_ARRAY_LEN (2^47) and constant element size 8 <= 24; product fits i64"}
!8 = !{!"function", !"archx_fn_15_structs_regions_7_advance", !"value", !"%t10", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"12", !"detail", !"escape analysis proved non-escaping SoA plane `int` does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free"}
!9 = !{!"function", !"archx_fn_15_structs_regions_7_advance", !"value", !"%t11", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"12", !"detail", !"fill count is validated by emit_repeat_count_check in [0, MAX_ARRAY_LEN] (2^47); count << 3 fits i64"}
!10 = !{!"function", !"archx_fn_15_structs_regions_7_advance", !"value", !"%t10", !"kind", !"disjoint", !"site", !"alias", !"line", !"12", !"detail", !"SoA plane pointers %t5 and %t10 are results of separate live allocations and cannot overlap"}
!11 = !{!"function", !"archx_fn_15_structs_regions_7_advance", !"value", !"%t12", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"12", !"detail", !"allocation element count is bounded by MAX_ARRAY_LEN (2^47) and constant element size 8 <= 24; product fits i64"}
!12 = !{!"function", !"archx_fn_15_structs_regions_7_advance", !"value", !"%t15", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"12", !"detail", !"escape analysis proved non-escaping SoA plane `int` does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free"}
!13 = !{!"function", !"archx_fn_15_structs_regions_7_advance", !"value", !"%t18", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"12", !"detail", !"fill loop index fi is in [0, %arg.n) and count <= MAX_ARRAY_LEN (2^47); fi + 1 fits i64"}
!14 = !{!"function", !"archx_fn_15_structs_regions_7_advance", !"value", !"%t15", !"kind", !"disjoint", !"site", !"alias", !"line", !"12", !"detail", !"SoA plane pointers %t10 and %t15 are results of separate live allocations and cannot overlap"}
!15 = !{!"function", !"archx_fn_15_structs_regions_7_advance", !"value", !"%t21", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"12", !"detail", !"allocation element count is bounded by MAX_ARRAY_LEN (2^47) and constant element size 8 <= 24; product fits i64"}
!16 = !{!"function", !"archx_fn_15_structs_regions_7_advance", !"value", !"%t24", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"12", !"detail", !"escape analysis proved non-escaping SoA plane `int` does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free"}
!17 = !{!"function", !"archx_fn_15_structs_regions_7_advance", !"value", !"%t27", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"12", !"detail", !"fill loop index fi is in [0, %arg.n) and count <= MAX_ARRAY_LEN (2^47); fi + 1 fits i64"}
!18 = !{!"function", !"archx_fn_15_structs_regions_7_advance", !"value", !"%t24", !"kind", !"disjoint", !"site", !"alias", !"line", !"12", !"detail", !"SoA plane pointers %t15 and %t24 are results of separate live allocations and cannot overlap"}
!19 = !{!"function", !"archx_fn_15_structs_regions_7_advance", !"value", !"binding:bodies:12:5", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"12", !"detail", !"escape analysis proved binding `bodies` of type `list[Body]` never escapes its frame; its initializer performed 4 implicit frame-region allocation(s) instead of heap malloc/free"}
!20 = !{!"function", !"archx_fn_15_structs_regions_7_advance", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"14", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!21 = !{!"function", !"archx_fn_15_structs_regions_7_advance", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"15", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!22 = !{!"function", !"archx_fn_15_structs_regions_7_advance", !"value", !"%t47", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"13", !"detail", !"for-loop step for `i`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!23 = !{!"function", !"archx_fn_15_structs_regions_7_advance", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"19", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!24 = !{!"function", !"archx_fn_15_structs_regions_7_advance", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"20", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!25 = !{!"function", !"archx_fn_15_structs_regions_7_advance", !"value", !"%t75", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"18", !"detail", !"for-loop step for `i`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!26 = !{!"function", !"archx_fn_15_structs_regions_7_advance", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"22", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!27 = !{!"function", !"archx_fn_15_structs_regions_7_advance", !"value", !"%t87", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"21", !"detail", !"for-loop step for `i`: positive constant step 4 with i < end and bounded end keeps i + step within i64"}
!28 = !{!"function", !"archx_fn_15_structs_regions_7_advance", !"value", !"%t89", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"17", !"detail", !"for-loop step for `t`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!29 = !{!"function", !"archx_fn_15_structs_regions_7_advance", !"value", !"%t116", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"25", !"detail", !"SoA foreach index is guarded by `index < len` and len <= MAX_ARRAY_LEN (2^47); index + 1 fits i64"}
!30 = !{!"function", !"archx_fn_15_structs_regions_13_format_report", !"value", !"repeat_count:64", !"kind", !"range", !"site", !"repeat-check-elided", !"line", !"31", !"detail", !"constant repeat count 64 lies in [0, MAX_ARRAY_LEN]"}
!31 = !{!"function", !"archx_fn_15_structs_regions_13_format_report", !"value", !"%t1", !"kind", !"aligned", !"site", !"stack-promote", !"line", !"31", !"detail", !"non-escaping list[int] with constant count 64 (512 bytes <= 4096) is promoted to an align-16 stack alloca; negative region-marker capacity prevents free/realloc of stack storage"}
!32 = !{!"function", !"archx_fn_15_structs_regions_13_format_report", !"value", !"%t4", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"31", !"detail", !"fill loop index fi is in [0, 64) and count <= MAX_ARRAY_LEN (2^47); fi + 1 fits i64"}
!33 = !{!"function", !"archx_fn_15_structs_regions_13_format_report", !"value", !"bounds:scratch[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"33", !"detail", !"for-loop induction variable `i` lies in [0, 64) and the known array length 64 satisfies 64 <= 64"}
!34 = !{!"function", !"archx_fn_15_structs_regions_13_format_report", !"value", !"%t18", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"32", !"detail", !"for-loop step for `i`: positive constant step 2 with i < end and bounded end keeps i + step within i64"}
!35 = !{!"function", !"archx_fn_15_structs_regions_13_format_report", !"value", !"bounds:scratch[0]", !"kind", !"range", !"site", !"bounds-elided", !"line", !"35", !"detail", !"constant index 0 lies in [0, 64) of known-length array `scratch`"}
!36 = !{!"function", !"archx_fn_15_structs_regions_13_format_report", !"value", !"%t33", !"kind", !"noalias", !"site", !"return-promote", !"line", !"36", !"detail", !"return of `str` from an active region promotes the value first: region-tagged strings (tag 2) and negative-capacity lists/composites are deep-cloned to fresh heap-owned storage before the region slab is rewound, so the returned value cannot alias the reclaimed region"}
!37 = !{!"function", !"archx_region_alloc_slow", !"value", !"%tot", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"region allocator overflow guard (body_sz <= i64::MAX - 16) dominates body_sz + 16"}
!38 = !{!"function", !"archx_region_alloc", !"value", !"%a1", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"region allocator overflow guard (sz <= i64::MAX - 15) dominates sz + 15"}
!39 = !{!"function", !"archx_str_print", !"value", !"%bnext", !"kind", !"loop-bound", !"site", !"runtime", !"line", !"", !"detail", !"string print loop index bi < 32-bit string length len <= 2^32-1; bi + 1 fits i64"}
!40 = !{!"function", !"archx_str_concat", !"value", !"%tot", !"kind", !"no-overflow", !"site", !"runtime", !"line", !"", !"detail", !"32-bit masked string lengths <= 2^32-1; alen + blen <= 2^33-2 fits signed i64"}
!41 = !{!"function", !"archx_str_concat", !"value", !"%pref_sh", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"archx_str_concat: zero-extended small prefix/byte shifted left 32 fits u64/i64"}
!42 = distinct !{!42, !43, !44}
!43 = !{!"llvm.loop.isvectorized", i32 1}
!44 = !{!"llvm.loop.unroll.runtime.disable"}
!45 = distinct !{!45, !43}
