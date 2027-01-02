; ModuleID = '/tmp/bench_composite.ll'
source_filename = "composite.archx.lang"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-pc-linux-gnu"

%ArchxRegion = type { ptr, ptr, ptr, ptr }

@.fmt.int = private unnamed_addr constant [6 x i8] c"%lld\0A\00", align 1
@.str.0 = private unnamed_addr constant [15 x i8] c"packet_header_\00", align 4
@.str.1 = private unnamed_addr constant [27 x i8] c"packet_header_payload_v2_a\00", align 4
@.str.2 = private unnamed_addr constant [27 x i8] c"packet_header_never_match!\00", align 4
@__archx_any_loc = thread_local local_unnamed_addr global i64 0, align 8
@str = private unnamed_addr constant [38 x i8] c"archx runtime panic: integer overflow\00", align 1
@str.1 = private unnamed_addr constant [35 x i8] c"archx runtime panic: out of memory\00", align 1

; Function Attrs: nounwind
define noundef i32 @main(i32 %argc, ptr nocapture readnone %argv) local_unnamed_addr #0 {
entry:
  %btmp.i.i = alloca [12 x i8], align 4
  %func.region.i = alloca %ArchxRegion, align 8
  %frame.region.4.i = alloca %ArchxRegion, align 8
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %frame.region.4.i)
  %.fca.1.gep.i = getelementptr inbounds %ArchxRegion, ptr %frame.region.4.i, i64 0, i32 1
  %.fca.2.gep.i = getelementptr inbounds %ArchxRegion, ptr %frame.region.4.i, i64 0, i32 2
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(32) %frame.region.4.i, i8 0, i64 32, i1 false)
  %res.i.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %frame.region.4.i, i64 800000)
  tail call void @llvm.memset.p0.i64(ptr noundef nonnull align 16 dereferenceable(800000) %res.i.i, i8 0, i64 800000, i1 false)
  %cur.i23.i = load ptr, ptr %frame.region.4.i, align 8
  %end.i24.i = load ptr, ptr %.fca.1.gep.i, align 8
  %cur_i.i25.i = ptrtoint ptr %cur.i23.i to i64
  %end_i.i26.i = ptrtoint ptr %end.i24.i to i64
  %rem.i27.i = sub i64 %end_i.i26.i, %cur_i.i25.i
  %fits.not.i28.i = icmp slt i64 %rem.i27.i, 800000
  br i1 %fits.not.i28.i, label %fallback.i32.i, label %fast.i29.i

fast.i29.i:                                       ; preds = %entry
  %next.i30.i = getelementptr inbounds i8, ptr %cur.i23.i, i64 800000
  store ptr %next.i30.i, ptr %frame.region.4.i, align 8
  br label %archx_region_alloc.exit34.i

fallback.i32.i:                                   ; preds = %entry
  %res.i33.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %frame.region.4.i, i64 800000)
  %cur.i36.pre.i = load ptr, ptr %frame.region.4.i, align 8
  %end.i37.pre.i = load ptr, ptr %.fca.1.gep.i, align 8
  %.pre.i = ptrtoint ptr %end.i37.pre.i to i64
  br label %archx_region_alloc.exit34.i

archx_region_alloc.exit34.i:                      ; preds = %fallback.i32.i, %fast.i29.i
  %end_i.i39.pre-phi.i = phi i64 [ %end_i.i26.i, %fast.i29.i ], [ %.pre.i, %fallback.i32.i ]
  %cur.i36.i = phi ptr [ %next.i30.i, %fast.i29.i ], [ %cur.i36.pre.i, %fallback.i32.i ]
  %common.ret.op.i31.i = phi ptr [ %cur.i23.i, %fast.i29.i ], [ %res.i33.i, %fallback.i32.i ]
  tail call void @llvm.memset.p0.i64(ptr noundef nonnull align 16 dereferenceable(800000) %common.ret.op.i31.i, i8 0, i64 800000, i1 false)
  %cur_i.i38.i = ptrtoint ptr %cur.i36.i to i64
  %rem.i40.i = sub i64 %end_i.i39.pre-phi.i, %cur_i.i38.i
  %fits.not.i41.i = icmp slt i64 %rem.i40.i, 800000
  br i1 %fits.not.i41.i, label %fallback.i45.i, label %fast.i42.i

fast.i42.i:                                       ; preds = %archx_region_alloc.exit34.i
  %next.i43.i = getelementptr inbounds i8, ptr %cur.i36.i, i64 800000
  store ptr %next.i43.i, ptr %frame.region.4.i, align 8
  br label %archx_region_alloc.exit47.i

fallback.i45.i:                                   ; preds = %archx_region_alloc.exit34.i
  %res.i46.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %frame.region.4.i, i64 800000)
  %cur.i49.pre.i = load ptr, ptr %frame.region.4.i, align 8
  %end.i50.pre.i = load ptr, ptr %.fca.1.gep.i, align 8
  %.pre114.i = ptrtoint ptr %end.i50.pre.i to i64
  br label %archx_region_alloc.exit47.i

archx_region_alloc.exit47.i:                      ; preds = %fallback.i45.i, %fast.i42.i
  %end_i.i52.pre-phi.i = phi i64 [ %end_i.i39.pre-phi.i, %fast.i42.i ], [ %.pre114.i, %fallback.i45.i ]
  %cur.i49.i = phi ptr [ %next.i43.i, %fast.i42.i ], [ %cur.i49.pre.i, %fallback.i45.i ]
  %common.ret.op.i44.i = phi ptr [ %cur.i36.i, %fast.i42.i ], [ %res.i46.i, %fallback.i45.i ]
  tail call void @llvm.memset.p0.i64(ptr noundef nonnull align 16 dereferenceable(800000) %common.ret.op.i44.i, i8 0, i64 800000, i1 false)
  %cur_i.i51.i = ptrtoint ptr %cur.i49.i to i64
  %rem.i53.i = sub i64 %end_i.i52.pre-phi.i, %cur_i.i51.i
  %fits.not.i54.i = icmp slt i64 %rem.i53.i, 800000
  br i1 %fits.not.i54.i, label %fallback.i58.i, label %fast.i55.i

fast.i55.i:                                       ; preds = %archx_region_alloc.exit47.i
  %next.i56.i = getelementptr inbounds i8, ptr %cur.i49.i, i64 800000
  store ptr %next.i56.i, ptr %frame.region.4.i, align 8
  br label %vector.ph

fallback.i58.i:                                   ; preds = %archx_region_alloc.exit47.i
  %res.i59.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %frame.region.4.i, i64 800000)
  br label %vector.ph

vector.ph:                                        ; preds = %fast.i55.i, %fallback.i58.i
  %common.ret.op.i57.i = phi ptr [ %cur.i49.i, %fast.i55.i ], [ %res.i59.i, %fallback.i58.i ]
  br label %vector.body

vector.body:                                      ; preds = %vector.body, %vector.ph
  %index = phi i64 [ 0, %vector.ph ], [ %index.next.4, %vector.body ]
  %0 = getelementptr inbounds i64, ptr %common.ret.op.i57.i, i64 %index
  %1 = getelementptr inbounds i64, ptr %0, i64 2
  store <2 x i64> <i64 1, i64 1>, ptr %0, align 8
  store <2 x i64> <i64 1, i64 1>, ptr %1, align 8
  %index.next = add nuw nsw i64 %index, 4
  %2 = getelementptr inbounds i64, ptr %common.ret.op.i57.i, i64 %index.next
  %3 = getelementptr inbounds i64, ptr %2, i64 2
  store <2 x i64> <i64 1, i64 1>, ptr %2, align 8
  store <2 x i64> <i64 1, i64 1>, ptr %3, align 8
  %index.next.1 = add nuw nsw i64 %index, 8
  %4 = getelementptr inbounds i64, ptr %common.ret.op.i57.i, i64 %index.next.1
  %5 = getelementptr inbounds i64, ptr %4, i64 2
  store <2 x i64> <i64 1, i64 1>, ptr %4, align 8
  store <2 x i64> <i64 1, i64 1>, ptr %5, align 8
  %index.next.2 = add nuw nsw i64 %index, 12
  %6 = getelementptr inbounds i64, ptr %common.ret.op.i57.i, i64 %index.next.2
  %7 = getelementptr inbounds i64, ptr %6, i64 2
  store <2 x i64> <i64 1, i64 1>, ptr %6, align 8
  store <2 x i64> <i64 1, i64 1>, ptr %7, align 8
  %index.next.3 = add nuw nsw i64 %index, 16
  %8 = getelementptr inbounds i64, ptr %common.ret.op.i57.i, i64 %index.next.3
  %9 = getelementptr inbounds i64, ptr %8, i64 2
  store <2 x i64> <i64 1, i64 1>, ptr %8, align 8
  store <2 x i64> <i64 1, i64 1>, ptr %9, align 8
  %index.next.4 = add nuw nsw i64 %index, 20
  %10 = icmp eq i64 %index.next.4, 100000
  br i1 %10, label %fill.end.4.i, label %vector.body, !llvm.loop !53

fill.end.4.i:                                     ; preds = %vector.body
  %cur.i62.i = load ptr, ptr %frame.region.4.i, align 8
  %end.i63.i = load ptr, ptr %.fca.1.gep.i, align 8
  %cur_i.i64.i = ptrtoint ptr %cur.i62.i to i64
  %end_i.i65.i = ptrtoint ptr %end.i63.i to i64
  %rem.i66.i = sub i64 %end_i.i65.i, %cur_i.i64.i
  %fits.not.i67.i = icmp slt i64 %rem.i66.i, 800000
  br i1 %fits.not.i67.i, label %fallback.i71.i, label %fast.i68.i

fast.i68.i:                                       ; preds = %fill.end.4.i
  %next.i69.i = getelementptr inbounds i8, ptr %cur.i62.i, i64 800000
  store ptr %next.i69.i, ptr %frame.region.4.i, align 8
  br label %vector.ph57

fallback.i71.i:                                   ; preds = %fill.end.4.i
  %res.i72.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %frame.region.4.i, i64 800000)
  br label %vector.ph57

vector.ph57:                                      ; preds = %fast.i68.i, %fallback.i71.i
  %common.ret.op.i70.i = phi ptr [ %cur.i62.i, %fast.i68.i ], [ %res.i72.i, %fallback.i71.i ]
  br label %vector.body59

vector.body59:                                    ; preds = %vector.body59, %vector.ph57
  %index60 = phi i64 [ 0, %vector.ph57 ], [ %index.next61.4, %vector.body59 ]
  %11 = getelementptr inbounds i64, ptr %common.ret.op.i70.i, i64 %index60
  %12 = getelementptr inbounds i64, ptr %11, i64 2
  store <2 x i64> <i64 2, i64 2>, ptr %11, align 8
  store <2 x i64> <i64 2, i64 2>, ptr %12, align 8
  %index.next61 = add nuw nsw i64 %index60, 4
  %13 = getelementptr inbounds i64, ptr %common.ret.op.i70.i, i64 %index.next61
  %14 = getelementptr inbounds i64, ptr %13, i64 2
  store <2 x i64> <i64 2, i64 2>, ptr %13, align 8
  store <2 x i64> <i64 2, i64 2>, ptr %14, align 8
  %index.next61.1 = add nuw nsw i64 %index60, 8
  %15 = getelementptr inbounds i64, ptr %common.ret.op.i70.i, i64 %index.next61.1
  %16 = getelementptr inbounds i64, ptr %15, i64 2
  store <2 x i64> <i64 2, i64 2>, ptr %15, align 8
  store <2 x i64> <i64 2, i64 2>, ptr %16, align 8
  %index.next61.2 = add nuw nsw i64 %index60, 12
  %17 = getelementptr inbounds i64, ptr %common.ret.op.i70.i, i64 %index.next61.2
  %18 = getelementptr inbounds i64, ptr %17, i64 2
  store <2 x i64> <i64 2, i64 2>, ptr %17, align 8
  store <2 x i64> <i64 2, i64 2>, ptr %18, align 8
  %index.next61.3 = add nuw nsw i64 %index60, 16
  %19 = getelementptr inbounds i64, ptr %common.ret.op.i70.i, i64 %index.next61.3
  %20 = getelementptr inbounds i64, ptr %19, i64 2
  store <2 x i64> <i64 2, i64 2>, ptr %19, align 8
  store <2 x i64> <i64 2, i64 2>, ptr %20, align 8
  %index.next61.4 = add nuw nsw i64 %index60, 20
  %21 = icmp eq i64 %index.next61.4, 100000
  br i1 %21, label %fill.end.7.i, label %vector.body59, !llvm.loop !56

fill.end.7.i:                                     ; preds = %vector.body59
  %cur.i75.i = load ptr, ptr %frame.region.4.i, align 8
  %end.i76.i = load ptr, ptr %.fca.1.gep.i, align 8
  %cur_i.i77.i = ptrtoint ptr %cur.i75.i to i64
  %end_i.i78.i = ptrtoint ptr %end.i76.i to i64
  %rem.i79.i = sub i64 %end_i.i78.i, %cur_i.i77.i
  %fits.not.i80.i = icmp slt i64 %rem.i79.i, 800000
  br i1 %fits.not.i80.i, label %fallback.i84.i, label %fast.i81.i

fast.i81.i:                                       ; preds = %fill.end.7.i
  %next.i82.i = getelementptr inbounds i8, ptr %cur.i75.i, i64 800000
  store ptr %next.i82.i, ptr %frame.region.4.i, align 8
  br label %vector.ph64

fallback.i84.i:                                   ; preds = %fill.end.7.i
  %res.i85.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %frame.region.4.i, i64 800000)
  br label %vector.ph64

vector.ph64:                                      ; preds = %fast.i81.i, %fallback.i84.i
  %common.ret.op.i83.i = phi ptr [ %cur.i75.i, %fast.i81.i ], [ %res.i85.i, %fallback.i84.i ]
  br label %vector.body66

vector.body66:                                    ; preds = %vector.body66, %vector.ph64
  %index67 = phi i64 [ 0, %vector.ph64 ], [ %index.next68.4, %vector.body66 ]
  %22 = getelementptr inbounds i64, ptr %common.ret.op.i83.i, i64 %index67
  %23 = getelementptr inbounds i64, ptr %22, i64 2
  store <2 x i64> <i64 3, i64 3>, ptr %22, align 8
  store <2 x i64> <i64 3, i64 3>, ptr %23, align 8
  %index.next68 = add nuw nsw i64 %index67, 4
  %24 = getelementptr inbounds i64, ptr %common.ret.op.i83.i, i64 %index.next68
  %25 = getelementptr inbounds i64, ptr %24, i64 2
  store <2 x i64> <i64 3, i64 3>, ptr %24, align 8
  store <2 x i64> <i64 3, i64 3>, ptr %25, align 8
  %index.next68.1 = add nuw nsw i64 %index67, 8
  %26 = getelementptr inbounds i64, ptr %common.ret.op.i83.i, i64 %index.next68.1
  %27 = getelementptr inbounds i64, ptr %26, i64 2
  store <2 x i64> <i64 3, i64 3>, ptr %26, align 8
  store <2 x i64> <i64 3, i64 3>, ptr %27, align 8
  %index.next68.2 = add nuw nsw i64 %index67, 12
  %28 = getelementptr inbounds i64, ptr %common.ret.op.i83.i, i64 %index.next68.2
  %29 = getelementptr inbounds i64, ptr %28, i64 2
  store <2 x i64> <i64 3, i64 3>, ptr %28, align 8
  store <2 x i64> <i64 3, i64 3>, ptr %29, align 8
  %index.next68.3 = add nuw nsw i64 %index67, 16
  %30 = getelementptr inbounds i64, ptr %common.ret.op.i83.i, i64 %index.next68.3
  %31 = getelementptr inbounds i64, ptr %30, i64 2
  store <2 x i64> <i64 3, i64 3>, ptr %30, align 8
  store <2 x i64> <i64 3, i64 3>, ptr %31, align 8
  %index.next68.4 = add nuw nsw i64 %index67, 20
  %32 = icmp eq i64 %index.next68.4, 100000
  br i1 %32, label %overflow.ok.16.i, label %vector.body66, !llvm.loop !57

overflow.ok.16.i:                                 ; preds = %vector.body66, %overflow.ok.16.i
  %for.i.44.098.i = phi i64 [ %t124.i, %overflow.ok.16.i ], [ 0, %vector.body66 ]
  %t51.i = mul nuw nsw i64 %for.i.44.098.i, 3
  %t49.i = getelementptr inbounds i64, ptr %res.i.i, i64 %for.i.44.098.i
  store i64 %t51.i, ptr %t49.i, align 8
  %t57.i = mul nuw nsw i64 %for.i.44.098.i, 5
  %t55.i = getelementptr inbounds i64, ptr %common.ret.op.i31.i, i64 %for.i.44.098.i
  store i64 %t57.i, ptr %t55.i, align 8
  %t63.i = mul nuw nsw i64 %for.i.44.098.i, 7
  %t61.i = getelementptr inbounds i64, ptr %common.ret.op.i44.i, i64 %for.i.44.098.i
  store i64 %t63.i, ptr %t61.i, align 8
  %t67.i = getelementptr inbounds i64, ptr %common.ret.op.i57.i, i64 %for.i.44.098.i
  %t74.lhs.trunc.i = trunc i64 %for.i.44.098.i to i32
  %t7489.i = urem i32 %t74.lhs.trunc.i, 7
  %narrow.i = add nuw nsw i32 %t7489.i, 1
  %t82.i = zext nneg i32 %narrow.i to i64
  store i64 %t82.i, ptr %t67.i, align 8
  %t86.i = getelementptr inbounds i64, ptr %common.ret.op.i70.i, i64 %for.i.44.098.i
  %t9390.i = urem i32 %t74.lhs.trunc.i, 5
  %narrow93.i = add nuw nsw i32 %t9390.i, 1
  %t101.i = zext nneg i32 %narrow93.i to i64
  store i64 %t101.i, ptr %t86.i, align 8
  %t105.i = getelementptr inbounds i64, ptr %common.ret.op.i83.i, i64 %for.i.44.098.i
  %t11291.i = urem i32 %t74.lhs.trunc.i, 3
  %narrow94.i = add nuw nsw i32 %t11291.i, 1
  %t120.i = zext nneg i32 %narrow94.i to i64
  store i64 %t120.i, ptr %t105.i, align 8
  %t124.i = add nuw nsw i64 %for.i.44.098.i, 1
  %exitcond106.not.i = icmp eq i64 %t124.i, 100000
  br i1 %exitcond106.not.i, label %mod.ok.38.i, label %overflow.ok.16.i

mod.ok.38.i:                                      ; preds = %overflow.ok.16.i, %for.step.35.i
  %for.t.125.0101.i = phi i64 [ %t189.i, %for.step.35.i ], [ 0, %overflow.ok.16.i ]
  %t135.lhs.trunc.i = trunc i64 %for.t.125.0101.i to i8
  %t13592.i = urem i8 %t135.lhs.trunc.i, 3
  %t135.zext.i = zext nneg i8 %t13592.i to i64
  %t143.i = add nsw i64 %t135.zext.i, -1
  br label %for.body.42.i

for.body.42.i:                                    ; preds = %overflow.ok.48.i, %mod.ok.38.i
  %for.i.146.099.i = phi i64 [ 0, %mod.ok.38.i ], [ %t169.i, %overflow.ok.48.i ]
  %t151.i = getelementptr inbounds i64, ptr %res.i.i, i64 %for.i.146.099.i
  %t152.i = load i64, ptr %t151.i, align 8
  %t154.i = getelementptr inbounds i64, ptr %common.ret.op.i57.i, i64 %for.i.146.099.i
  %t155.i = load i64, ptr %t154.i, align 8
  %t156.i = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t152.i, i64 %t155.i)
  %t158.i = extractvalue { i64, i1 } %t156.i, 1
  br i1 %t158.i, label %overflow.add.45.i, label %overflow.ok.46.i

overflow.add.45.i:                                ; preds = %for.body.42.i
  tail call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.46.i:                                 ; preds = %for.body.42.i
  %t157.i = extractvalue { i64, i1 } %t156.i, 0
  store i64 %t157.i, ptr %t151.i, align 8
  %t160.i = getelementptr inbounds i64, ptr %common.ret.op.i31.i, i64 %for.i.146.099.i
  %t161.i = load i64, ptr %t160.i, align 8
  %t163.i = getelementptr inbounds i64, ptr %common.ret.op.i70.i, i64 %for.i.146.099.i
  %t164.i = load i64, ptr %t163.i, align 8
  %t165.i = tail call { i64, i1 } @llvm.ssub.with.overflow.i64(i64 %t161.i, i64 %t164.i)
  %t167.i = extractvalue { i64, i1 } %t165.i, 1
  br i1 %t167.i, label %overflow.sub.47.i, label %overflow.ok.48.i

overflow.sub.47.i:                                ; preds = %overflow.ok.46.i
  tail call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.48.i:                                 ; preds = %overflow.ok.46.i
  %t166.i = extractvalue { i64, i1 } %t165.i, 0
  store i64 %t166.i, ptr %t160.i, align 8
  %t169.i = add nuw nsw i64 %for.i.146.099.i, 1
  %exitcond107.not.i = icmp eq i64 %t169.i, 100000
  br i1 %exitcond107.not.i, label %for.body.50.i, label %for.body.42.i

for.body.50.i:                                    ; preds = %overflow.ok.48.i, %overflow.ok.56.i
  %for.i.170.0100.i = phi i64 [ %t187.i, %overflow.ok.56.i ], [ 0, %overflow.ok.48.i ]
  %t175.i = getelementptr inbounds i64, ptr %common.ret.op.i44.i, i64 %for.i.170.0100.i
  %t178.i = getelementptr inbounds i64, ptr %common.ret.op.i83.i, i64 %for.i.170.0100.i
  %t179.i = load i64, ptr %t178.i, align 8
  %t180.i = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t179.i, i64 %t143.i)
  %t182.i = extractvalue { i64, i1 } %t180.i, 1
  br i1 %t182.i, label %overflow.add.53.i, label %overflow.ok.54.i

overflow.add.53.i:                                ; preds = %for.body.50.i
  tail call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.54.i:                                 ; preds = %for.body.50.i
  %t181.i = extractvalue { i64, i1 } %t180.i, 0
  %t176.i = load i64, ptr %t175.i, align 8
  %t183.i = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t176.i, i64 %t181.i)
  %t185.i = extractvalue { i64, i1 } %t183.i, 1
  br i1 %t185.i, label %overflow.add.55.i, label %overflow.ok.56.i

overflow.add.55.i:                                ; preds = %overflow.ok.54.i
  tail call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.56.i:                                 ; preds = %overflow.ok.54.i
  %t184.i = extractvalue { i64, i1 } %t183.i, 0
  store i64 %t184.i, ptr %t175.i, align 8
  %t187.i = add nuw nsw i64 %for.i.170.0100.i, 8
  %t173.i = icmp ult i64 %for.i.170.0100.i, 99992
  br i1 %t173.i, label %for.body.50.i, label %for.step.35.i

for.step.35.i:                                    ; preds = %overflow.ok.56.i
  %t189.i = add nuw nsw i64 %for.t.125.0101.i, 1
  %exitcond108.not.i = icmp eq i64 %t189.i, 120
  br i1 %exitcond108.not.i, label %foreach.body.58.i, label %mod.ok.38.i

foreach.body.58.i:                                ; preds = %for.step.35.i, %mod.ok.68.i
  %foreach.idx.191.0103.i = phi i64 [ %t239.i, %mod.ok.68.i ], [ 0, %for.step.35.i ]
  %var.acc.190.0102.i = phi i64 [ %t237.i, %mod.ok.68.i ], [ 0, %for.step.35.i ]
  %t194.i = getelementptr inbounds i64, ptr %res.i.i, i64 %foreach.idx.191.0103.i
  %t195.i = load i64, ptr %t194.i, align 8
  %t200.i = getelementptr inbounds i64, ptr %common.ret.op.i44.i, i64 %foreach.idx.191.0103.i
  %t201.i = load i64, ptr %t200.i, align 8
  %t214.i = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.acc.190.0102.i, i64 %t195.i)
  %t216.i = extractvalue { i64, i1 } %t214.i, 1
  br i1 %t216.i, label %overflow.add.61.i, label %overflow.ok.62.i

overflow.add.61.i:                                ; preds = %foreach.body.58.i
  tail call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.62.i:                                 ; preds = %foreach.body.58.i
  %t215.i = extractvalue { i64, i1 } %t214.i, 0
  %t197.i = getelementptr inbounds i64, ptr %common.ret.op.i31.i, i64 %foreach.idx.191.0103.i
  %t198.i = load i64, ptr %t197.i, align 8
  %t218.i = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t215.i, i64 %t198.i)
  %t220.i = extractvalue { i64, i1 } %t218.i, 1
  br i1 %t220.i, label %overflow.add.63.i, label %overflow.ok.64.i

overflow.add.63.i:                                ; preds = %overflow.ok.62.i
  tail call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.64.i:                                 ; preds = %overflow.ok.62.i
  %t219.i = extractvalue { i64, i1 } %t218.i, 0
  %t222.i = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t219.i, i64 %t201.i)
  %t224.i = extractvalue { i64, i1 } %t222.i, 1
  br i1 %t224.i, label %overflow.add.65.i, label %mod.ok.68.i

overflow.add.65.i:                                ; preds = %overflow.ok.64.i
  tail call fastcc void @archx_int_overflow_fail()
  unreachable

mod.ok.68.i:                                      ; preds = %overflow.ok.64.i
  %t223.i = extractvalue { i64, i1 } %t222.i, 0
  %t230.i = srem i64 %t223.i, 1000000007
  %t232.i = icmp slt i64 %t230.i, 0
  %t236.i = select i1 %t232.i, i64 1000000007, i64 0
  %t237.i = add nsw i64 %t236.i, %t230.i
  %t239.i = add nuw nsw i64 %foreach.idx.191.0103.i, 1
  %exitcond109.not.i = icmp eq i64 %t239.i, 100000
  br i1 %exitcond109.not.i, label %foreach.end.60.i, label %foreach.body.58.i

foreach.end.60.i:                                 ; preds = %mod.ok.68.i
  %t242.i = load ptr, ptr %.fca.2.gep.i, align 8
  %empty.i.i = icmp eq ptr %t242.i, null
  br i1 %empty.i.i, label %archx_fn_9_composite_12_particle_sim.exit, label %loop.i.i

loop.i.i:                                         ; preds = %foreach.end.60.i, %loop.i.i
  %cur.i87.i = phi ptr [ %next.i88.i, %loop.i.i ], [ %t242.i, %foreach.end.60.i ]
  %next.i88.i = load ptr, ptr %cur.i87.i, align 8
  tail call void @free(ptr nonnull %cur.i87.i)
  %more.not.i.i = icmp eq ptr %next.i88.i, null
  br i1 %more.not.i.i, label %archx_fn_9_composite_12_particle_sim.exit, label %loop.i.i

archx_fn_9_composite_12_particle_sim.exit:        ; preds = %loop.i.i, %foreach.end.60.i
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %frame.region.4.i)
  %t1 = tail call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.int, i64 %t237.i)
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %func.region.i)
  %.fca.1.gep.i1 = getelementptr inbounds %ArchxRegion, ptr %func.region.i, i64 0, i32 1
  %.fca.2.gep.i2 = getelementptr inbounds %ArchxRegion, ptr %func.region.i, i64 0, i32 2
  %.fca.3.gep.i = getelementptr inbounds %ArchxRegion, ptr %func.region.i, i64 0, i32 3
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(32) %func.region.i, i8 0, i64 32, i1 false)
  %btmp.i.i.4.sroa_idx = getelementptr inbounds i8, ptr %btmp.i.i, i64 4
  %btmp.i.i.1.sroa_idx = getelementptr inbounds i8, ptr %btmp.i.i, i64 1
  br label %mod.ok.5.i

mod.ok.5.i:                                       ; preds = %mod.ok.5.i.backedge, %archx_fn_9_composite_12_particle_sim.exit
  %end.i35.i = phi ptr [ null, %archx_fn_9_composite_12_particle_sim.exit ], [ %end.i35.i.be, %mod.ok.5.i.backedge ]
  %cur.i.i = phi ptr [ null, %archx_fn_9_composite_12_particle_sim.exit ], [ %cur.i.i.be, %mod.ok.5.i.backedge ]
  %var.total.0.0126.i = phi i64 [ 0, %archx_fn_9_composite_12_particle_sim.exit ], [ %t195.i16, %mod.ok.5.i.backedge ]
  %for.r.1.0125.i = phi i64 [ 0, %archx_fn_9_composite_12_particle_sim.exit ], [ %for.r.1.0125.i.be, %mod.ok.5.i.backedge ]
  %t11.i = and i64 %for.r.1.0125.i, 15
  %t19.i = or disjoint i64 %t11.i, 256
  %t23.i3 = shl nuw nsw i64 %t19.i, 3
  %a1.i.i = add nuw nsw i64 %t23.i3, 15
  %aligned.i.i = and i64 %a1.i.i, 2288
  %cur_i.i.i = ptrtoint ptr %cur.i.i to i64
  %end_i.i.i = ptrtoint ptr %end.i35.i to i64
  %rem.i.i = sub i64 %end_i.i.i, %cur_i.i.i
  %fits.not.i.i = icmp slt i64 %rem.i.i, %aligned.i.i
  br i1 %fits.not.i.i, label %fallback.i.i, label %fast.i.i

fast.i.i:                                         ; preds = %mod.ok.5.i
  %next.i.i = getelementptr inbounds i8, ptr %cur.i.i, i64 %aligned.i.i
  store ptr %next.i.i, ptr %func.region.i, align 8
  br label %archx_region_alloc.exit.i

fallback.i.i:                                     ; preds = %mod.ok.5.i
  %res.i.i32 = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %func.region.i, i64 %aligned.i.i)
  br label %archx_region_alloc.exit.i

archx_region_alloc.exit.i:                        ; preds = %fallback.i.i, %fast.i.i
  %common.ret.op.i.i = phi ptr [ %cur.i.i, %fast.i.i ], [ %res.i.i32, %fallback.i.i ]
  tail call void @llvm.memset.p0.i64(ptr noundef nonnull align 16 dereferenceable(1) %common.ret.op.i.i, i8 0, i64 %t23.i3, i1 false)
  %33 = add nuw nsw i64 %t11.i, 255
  %34 = lshr i64 %33, 2
  %35 = add nuw nsw i64 %34, 1
  %xtraiter = and i64 %35, 3
  %unroll_iter = and i64 %35, 252
  br label %overflow.ok.19.i

overflow.ok.19.i:                                 ; preds = %overflow.ok.19.i, %archx_region_alloc.exit.i
  %for.k.34.0124.i = phi i64 [ 0, %archx_region_alloc.exit.i ], [ %t50.i.3, %overflow.ok.19.i ]
  %niter = phi i64 [ 0, %archx_region_alloc.exit.i ], [ %niter.next.3, %overflow.ok.19.i ]
  %t40.i4 = getelementptr inbounds i64, ptr %common.ret.op.i.i, i64 %for.k.34.0124.i
  %36 = mul nuw nsw i64 %for.k.34.0124.i, 3
  %37 = add nuw nsw i64 %36, %for.r.1.0125.i
  store i64 %37, ptr %t40.i4, align 8
  %t50.i = or disjoint i64 %for.k.34.0124.i, 4
  %t40.i4.1 = getelementptr inbounds i64, ptr %common.ret.op.i.i, i64 %t50.i
  %38 = mul nuw nsw i64 %t50.i, 3
  %39 = add nuw nsw i64 %38, %for.r.1.0125.i
  store i64 %39, ptr %t40.i4.1, align 8
  %t50.i.1 = or disjoint i64 %for.k.34.0124.i, 8
  %t40.i4.2 = getelementptr inbounds i64, ptr %common.ret.op.i.i, i64 %t50.i.1
  %40 = mul nuw nsw i64 %t50.i.1, 3
  %41 = add nuw nsw i64 %40, %for.r.1.0125.i
  store i64 %41, ptr %t40.i4.2, align 8
  %t50.i.2 = or disjoint i64 %for.k.34.0124.i, 12
  %t40.i4.3 = getelementptr inbounds i64, ptr %common.ret.op.i.i, i64 %t50.i.2
  %42 = mul nuw nsw i64 %t50.i.2, 3
  %43 = add nuw nsw i64 %42, %for.r.1.0125.i
  store i64 %43, ptr %t40.i4.3, align 8
  %t50.i.3 = add nuw nsw i64 %for.k.34.0124.i, 16
  %niter.next.3 = add nuw nsw i64 %niter, 4
  %niter.ncmp.3.not = icmp eq i64 %niter.next.3, %unroll_iter
  br i1 %niter.ncmp.3.not, label %for.end.15.i.unr-lcssa, label %overflow.ok.19.i

for.end.15.i.unr-lcssa:                           ; preds = %overflow.ok.19.i
  %lcmp.mod.not = icmp eq i64 %xtraiter, 0
  br i1 %lcmp.mod.not, label %for.end.15.i, label %overflow.ok.19.i.epil

overflow.ok.19.i.epil:                            ; preds = %for.end.15.i.unr-lcssa, %overflow.ok.19.i.epil
  %for.k.34.0124.i.epil = phi i64 [ %t50.i.epil, %overflow.ok.19.i.epil ], [ %t50.i.3, %for.end.15.i.unr-lcssa ]
  %epil.iter = phi i64 [ %epil.iter.next, %overflow.ok.19.i.epil ], [ 0, %for.end.15.i.unr-lcssa ]
  %t40.i4.epil = getelementptr inbounds i64, ptr %common.ret.op.i.i, i64 %for.k.34.0124.i.epil
  %44 = mul nuw nsw i64 %for.k.34.0124.i.epil, 3
  %45 = add nuw nsw i64 %44, %for.r.1.0125.i
  store i64 %45, ptr %t40.i4.epil, align 8
  %t50.i.epil = add nuw nsw i64 %for.k.34.0124.i.epil, 4
  %epil.iter.next = add i64 %epil.iter, 1
  %epil.iter.cmp.not = icmp eq i64 %epil.iter.next, %xtraiter
  br i1 %epil.iter.cmp.not, label %for.end.15.i, label %overflow.ok.19.i.epil, !llvm.loop !58

for.end.15.i:                                     ; preds = %overflow.ok.19.i.epil, %for.end.15.i.unr-lcssa
  %t52.i = mul nuw nsw i64 %for.r.1.0125.i, 7
  %t60.i = urem i64 %t52.i, %t19.i
  %t72.i = load i64, ptr %common.ret.op.i.i, align 8
  %t79.i = getelementptr inbounds i64, ptr %common.ret.op.i.i, i64 %t60.i
  %t80.i = load i64, ptr %t79.i, align 8
  %t81.i = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t72.i, i64 %t80.i)
  %t83.i = extractvalue { i64, i1 } %t81.i, 1
  br i1 %t83.i, label %overflow.add.28.i, label %nidx.ok.33.i

overflow.add.28.i:                                ; preds = %for.end.15.i
  tail call fastcc void @archx_int_overflow_fail()
  unreachable

nidx.ok.33.i:                                     ; preds = %for.end.15.i
  %t82.i5 = extractvalue { i64, i1 } %t81.i, 0
  %46 = getelementptr i64, ptr %common.ret.op.i.i, i64 %t11.i
  %t93.i = getelementptr i64, ptr %46, i64 255
  %t94.i = load i64, ptr %t93.i, align 8
  %t95.i = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t82.i5, i64 %t94.i)
  %t96.i = extractvalue { i64, i1 } %t95.i, 0
  %t97.i = extractvalue { i64, i1 } %t95.i, 1
  br i1 %t97.i, label %overflow.add.34.i, label %mod.ok.37.i

overflow.add.34.i:                                ; preds = %nidx.ok.33.i
  tail call fastcc void @archx_int_overflow_fail()
  unreachable

mod.ok.37.i:                                      ; preds = %nidx.ok.33.i
  %t106.i = and i64 %for.r.1.0125.i, 1
  %t114.i = icmp eq i64 %t106.i, 0
  %spec.select.i = select i1 %t114.i, i64 12385, i64 14649
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i.i)
  %bp4_32.i.i = select i1 %t114.i, i32 1752198241, i32 1635018082
  store i32 %bp4_32.i.i, ptr %btmp.i.i, align 4
  store i64 %spec.select.i, ptr %btmp.i.i.4.sroa_idx, align 4
  %btmp.i.i.1.btmp.i.i.1.btmp.i.i.1.btmp.i.1.btmp.i.1.out_sso.i.sroa.7.7.copyload.i = load i40, ptr %btmp.i.i.1.sroa_idx, align 1
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i.i)
  %t126.i = and i64 %for.r.1.0125.i, 3
  %t134.i = icmp eq i64 %t126.i, 0
  %var.l_rhs.119.sroa.5.0.i = select i1 %t134.i, i64 7016382228454465903, i64 7088494763882274674
  %bp4_32.i93.i = select i1 %t134.i, i32 1819894128, i32 1701344367
  %cur.i.i.i = load ptr, ptr %func.region.i, align 8
  %end.i.i.i = load ptr, ptr %.fca.1.gep.i1, align 8
  %cur_i.i.i.i = ptrtoint ptr %cur.i.i.i to i64
  %end_i.i.i.i = ptrtoint ptr %end.i.i.i to i64
  %rem.i.i.i = sub i64 %end_i.i.i.i, %cur_i.i.i.i
  %fits.not.i.i.i = icmp slt i64 %rem.i.i.i, 32
  br i1 %fits.not.i.i.i, label %fallback.i.i.i, label %fast.i.i.i

fast.i.i.i:                                       ; preds = %mod.ok.37.i
  %next.i.i.i = getelementptr inbounds i8, ptr %cur.i.i.i, i64 32
  store ptr %next.i.i.i, ptr %func.region.i, align 8
  br label %archx_str_concat.exit.i

fallback.i.i.i:                                   ; preds = %mod.ok.37.i
  %res.i.i.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %func.region.i, i64 32)
  %.pre.i31 = ptrtoint ptr %res.i.i.i to i64
  br label %archx_str_concat.exit.i

archx_str_concat.exit.i:                          ; preds = %fallback.i.i.i, %fast.i.i.i
  %rp_i.i.pre-phi.i = phi i64 [ %cur_i.i.i.i, %fast.i.i.i ], [ %.pre.i31, %fallback.i.i.i ]
  %common.ret.op.i.i.i = phi ptr [ %cur.i.i.i, %fast.i.i.i ], [ %res.i.i.i, %fallback.i.i.i ]
  tail call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(14) %common.ret.op.i.i.i, ptr noundef nonnull align 4 dereferenceable(14) @.str.0, i64 14, i1 false)
  %dst_b.i.i = getelementptr inbounds i8, ptr %common.ret.op.i.i.i, i64 14
  store i32 %bp4_32.i93.i, ptr %dst_b.i.i, align 1
  %btmp.i90.sroa.4.0.dst_b.i.sroa_idx.i = getelementptr inbounds i8, ptr %common.ret.op.i.i.i, i64 18
  store i64 %var.l_rhs.119.sroa.5.0.i, ptr %btmp.i90.sroa.4.0.dst_b.i.sroa_idx.i, align 1
  %47 = and i32 %bp4_32.i.i, 99
  %w0_eq.i.i = icmp eq i32 %47, 97
  %eq_s.i.i = icmp eq i40 %btmp.i.i.1.btmp.i.i.1.btmp.i.i.1.btmp.i.1.btmp.i.1.out_sso.i.sroa.7.7.copyload.i, 207792664684
  %or.cond.i = select i1 %w0_eq.i.i, i1 %eq_s.i.i, i1 false
  br i1 %or.cond.i, label %if.then.46.i, label %cmp_long.i57.i

if.then.46.i:                                     ; preds = %archx_str_concat.exit.i
  %t145.i = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t96.i, i64 17)
  %t147.i = extractvalue { i64, i1 } %t145.i, 1
  br i1 %t147.i, label %overflow.add.49.i, label %overflow.ok.50.i

overflow.add.49.i:                                ; preds = %if.then.46.i
  tail call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.50.i:                                 ; preds = %if.then.46.i
  %t146.i = extractvalue { i64, i1 } %t145.i, 0
  br label %cmp_long.i57.i

cmp_long.i57.i:                                   ; preds = %overflow.ok.50.i, %archx_str_concat.exit.i
  %var.s_acc.98.0.i = phi i64 [ %t146.i, %overflow.ok.50.i ], [ %t96.i, %archx_str_concat.exit.i ]
  %ap_i.i58.i = and i64 %rp_i.i.pre-phi.i, -4
  %same_ptr.i59.i = icmp eq i64 %ap_i.i58.i, ptrtoint (ptr @.str.1 to i64)
  br i1 %same_ptr.i59.i, label %if.then.51.i, label %archx_str_eq.exit68.i

archx_str_eq.exit68.i:                            ; preds = %cmp_long.i57.i
  %ap.i61.i = inttoptr i64 %ap_i.i58.i to ptr
  %ap4.i62.i = getelementptr inbounds i8, ptr %ap.i61.i, i64 4
  %bcmp.i64.i = tail call i32 @bcmp(ptr noundef nonnull dereferenceable(22) %ap4.i62.i, ptr noundef nonnull dereferenceable(22) getelementptr inbounds ([27 x i8], ptr @.str.1, i64 0, i64 4), i64 22)
  %eq_m.i65.i = icmp eq i32 %bcmp.i64.i, 0
  br i1 %eq_m.i65.i, label %if.then.51.i, label %cmp_long.i76.i

if.then.51.i:                                     ; preds = %archx_str_eq.exit68.i, %cmp_long.i57.i
  %t154.i28 = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.s_acc.98.0.i, i64 43)
  %t156.i29 = extractvalue { i64, i1 } %t154.i28, 1
  br i1 %t156.i29, label %overflow.add.54.i, label %overflow.ok.55.i

overflow.add.54.i:                                ; preds = %if.then.51.i
  tail call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.55.i:                                 ; preds = %if.then.51.i
  %t155.i30 = extractvalue { i64, i1 } %t154.i28, 0
  br label %cmp_long.i76.i

cmp_long.i76.i:                                   ; preds = %overflow.ok.55.i, %archx_str_eq.exit68.i
  %var.s_acc.98.1.ph.i = phi i64 [ %var.s_acc.98.0.i, %archx_str_eq.exit68.i ], [ %t155.i30, %overflow.ok.55.i ]
  %same_ptr.i78.i = icmp eq i64 %ap_i.i58.i, ptrtoint (ptr @.str.2 to i64)
  br i1 %same_ptr.i78.i, label %if.then.56.i, label %archx_str_eq.exit87.i

archx_str_eq.exit87.i:                            ; preds = %cmp_long.i76.i
  %ap.i80.i = inttoptr i64 %ap_i.i58.i to ptr
  %ap4.i81.i = getelementptr inbounds i8, ptr %ap.i80.i, i64 4
  %bcmp.i83.i = tail call i32 @bcmp(ptr noundef nonnull dereferenceable(22) %ap4.i81.i, ptr noundef nonnull dereferenceable(22) getelementptr inbounds ([27 x i8], ptr @.str.2, i64 0, i64 4), i64 22)
  %eq_m.i84.i = icmp eq i32 %bcmp.i83.i, 0
  br i1 %eq_m.i84.i, label %if.then.56.i, label %if.merge.58.i

if.then.56.i:                                     ; preds = %archx_str_eq.exit87.i, %cmp_long.i76.i
  %t163.i25 = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.s_acc.98.1.ph.i, i64 99)
  %t165.i26 = extractvalue { i64, i1 } %t163.i25, 1
  br i1 %t165.i26, label %overflow.add.59.i, label %overflow.ok.60.i

overflow.add.59.i:                                ; preds = %if.then.56.i
  tail call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.60.i:                                 ; preds = %if.then.56.i
  %t164.i27 = extractvalue { i64, i1 } %t163.i25, 0
  br label %if.merge.58.i

if.merge.58.i:                                    ; preds = %overflow.ok.60.i, %archx_str_eq.exit87.i
  %var.s_acc.98.2.i = phi i64 [ %t164.i27, %overflow.ok.60.i ], [ %var.s_acc.98.1.ph.i, %archx_str_eq.exit87.i ]
  %t168.i = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.total.0.0126.i, i64 %var.s_acc.98.2.i)
  %t170.i = extractvalue { i64, i1 } %t168.i, 1
  br i1 %t170.i, label %overflow.add.61.i24, label %overflow.ok.62.i6

overflow.add.61.i24:                              ; preds = %if.merge.58.i
  tail call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.62.i6:                                ; preds = %if.merge.58.i
  %t169.i7 = extractvalue { i64, i1 } %t168.i, 0
  %t174.i = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t169.i7, i64 9)
  %t176.i8 = extractvalue { i64, i1 } %t174.i, 1
  br i1 %t176.i8, label %overflow.add.63.i23, label %overflow.ok.64.i9

overflow.add.63.i23:                              ; preds = %overflow.ok.62.i6
  tail call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.64.i9:                                ; preds = %overflow.ok.62.i6
  %t175.i10 = extractvalue { i64, i1 } %t174.i, 0
  %t180.i11 = tail call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t175.i10, i64 26)
  %t182.i12 = extractvalue { i64, i1 } %t180.i11, 1
  br i1 %t182.i12, label %overflow.add.65.i22, label %mod.ok.68.i13

overflow.add.65.i22:                              ; preds = %overflow.ok.64.i9
  tail call fastcc void @archx_int_overflow_fail()
  unreachable

mod.ok.68.i13:                                    ; preds = %overflow.ok.64.i9
  %t181.i14 = extractvalue { i64, i1 } %t180.i11, 0
  %t188.i = srem i64 %t181.i14, 1000000007
  %t190.i = icmp slt i64 %t188.i, 0
  %t194.i15 = select i1 %t190.i, i64 1000000007, i64 0
  %t195.i16 = add nsw i64 %t194.i15, %t188.i
  %tag.i41.i = and i64 %rp_i.i.pre-phi.i, 1
  %owned.not.i42.i = icmp eq i64 %tag.i41.i, 0
  br i1 %owned.not.i42.i, label %archx_str_drop.exit46.i, label %do_free.i43.i

do_free.i43.i:                                    ; preds = %mod.ok.68.i13
  %raw.i44.i = or disjoint i64 %ap_i.i58.i, 2
  %ptr.i45.i = inttoptr i64 %raw.i44.i to ptr
  tail call void @free(ptr nonnull %ptr.i45.i)
  br label %archx_str_drop.exit46.i

archx_str_drop.exit46.i:                          ; preds = %do_free.i43.i, %mod.ok.68.i13
  %head.i.i = load ptr, ptr %.fca.2.gep.i2, align 8
  %empty.i.i17 = icmp eq ptr %head.i.i, null
  br i1 %empty.i.i17, label %archx_region_rewind_root.exit.i, label %archx_region_rewind_root.exit.thread.i

archx_region_rewind_root.exit.i:                  ; preds = %archx_str_drop.exit46.i
  %t201.i20 = add nuw nsw i64 %for.r.1.0125.i, 1
  %exitcond.not.i21 = icmp eq i64 %t201.i20, 40000
  br i1 %exitcond.not.i21, label %archx_fn_9_composite_17_arena_and_strings.exit, label %archx_region_rewind_root.exit.i.mod.ok.5.backedge.i_crit_edge

archx_region_rewind_root.exit.i.mod.ok.5.backedge.i_crit_edge: ; preds = %archx_region_rewind_root.exit.i
  %cur.i.i.pre.pre = load ptr, ptr %func.region.i, align 8
  %end.i35.i.pre.pre = load ptr, ptr %.fca.1.gep.i1, align 8
  br label %mod.ok.5.i.backedge

mod.ok.5.i.backedge:                              ; preds = %archx_region_rewind_root.exit.i.mod.ok.5.backedge.i_crit_edge, %archx_region_rewind_root.exit.thread.i
  %end.i35.i.be = phi ptr [ %end.i35.i.pre.pre, %archx_region_rewind_root.exit.i.mod.ok.5.backedge.i_crit_edge ], [ %end.i.i, %archx_region_rewind_root.exit.thread.i ]
  %cur.i.i.be = phi ptr [ %cur.i.i.pre.pre, %archx_region_rewind_root.exit.i.mod.ok.5.backedge.i_crit_edge ], [ %data.i.i, %archx_region_rewind_root.exit.thread.i ]
  %for.r.1.0125.i.be = phi i64 [ %t201.i20, %archx_region_rewind_root.exit.i.mod.ok.5.backedge.i_crit_edge ], [ %t201129.i, %archx_region_rewind_root.exit.thread.i ]
  br label %mod.ok.5.i

archx_region_rewind_root.exit.thread.i:           ; preds = %archx_str_drop.exit46.i
  %cap_ptr.i.i = getelementptr inbounds i8, ptr %head.i.i, i64 8
  %cap.i.i = load i64, ptr %cap_ptr.i.i, align 8
  %data.i.i = getelementptr inbounds i8, ptr %head.i.i, i64 16
  %end.i.i = getelementptr inbounds i8, ptr %data.i.i, i64 %cap.i.i
  store ptr %data.i.i, ptr %func.region.i, align 8
  store ptr %end.i.i, ptr %.fca.1.gep.i1, align 8
  store ptr %head.i.i, ptr %.fca.3.gep.i, align 8
  %t201129.i = add nuw nsw i64 %for.r.1.0125.i, 1
  %exitcond.not130.i = icmp eq i64 %t201129.i, 40000
  br i1 %exitcond.not130.i, label %loop.i.i18, label %mod.ok.5.i.backedge

loop.i.i18:                                       ; preds = %archx_region_rewind_root.exit.thread.i, %loop.i.i18
  %cur.i97.i = phi ptr [ %next.i98.i, %loop.i.i18 ], [ %head.i.i, %archx_region_rewind_root.exit.thread.i ]
  %next.i98.i = load ptr, ptr %cur.i97.i, align 8
  tail call void @free(ptr nonnull %cur.i97.i)
  %more.not.i.i19 = icmp eq ptr %next.i98.i, null
  br i1 %more.not.i.i19, label %archx_fn_9_composite_17_arena_and_strings.exit, label %loop.i.i18

archx_fn_9_composite_17_arena_and_strings.exit:   ; preds = %archx_region_rewind_root.exit.i, %loop.i.i18
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %func.region.i)
  %t3 = tail call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.int, i64 %t195.i16)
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

; Function Attrs: mustprogress nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare { i64, i1 } @llvm.ssub.with.overflow.i64(i64, i64) #8

; Function Attrs: cold noreturn nounwind
declare void @exit(i32) local_unnamed_addr #2

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.smax.i64(i64, i64) #9

; Function Attrs: nofree nounwind willreturn memory(argmem: read)
declare i32 @bcmp(ptr nocapture, ptr nocapture, i64) local_unnamed_addr #10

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
attributes #9 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #10 = { nofree nounwind willreturn memory(argmem: read) }
attributes #11 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }

!llvm.module.flags = !{!0, !1, !2, !3}
!archx.proofs = !{!4, !5, !6, !7, !8, !9, !10, !11, !12, !13, !14, !15, !16, !17, !18, !19, !20, !21, !22, !23, !24, !25, !26, !27, !28, !29, !30, !31, !32, !33, !34, !35, !35, !36, !36, !37, !38, !38, !39, !40, !41, !42, !43, !44, !45, !46, !47, !48, !49, !50, !51, !52}

!0 = !{i32 1, !"archx.dialect", !"native"}
!1 = !{i32 1, !"archx.directive_version", !"1"}
!2 = !{i32 1, !"archx.wrapping", !"false"}
!3 = !{i32 1, !"archx.safety_optouts", !"none"}
!4 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"%t1", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"19", !"detail", !"allocation element count is bounded by MAX_ARRAY_LEN (2^47) and constant element size 8 <= 24; product fits i64"}
!5 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"%t5", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"19", !"detail", !"escape analysis proved non-escaping SoA plane `int` does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free"}
!6 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"%t6", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"19", !"detail", !"fill count is validated by emit_repeat_count_check in [0, MAX_ARRAY_LEN] (2^47); count << 3 fits i64"}
!7 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"%t7", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"19", !"detail", !"allocation element count is bounded by MAX_ARRAY_LEN (2^47) and constant element size 8 <= 24; product fits i64"}
!8 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"%t10", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"19", !"detail", !"escape analysis proved non-escaping SoA plane `int` does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free"}
!9 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"%t11", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"19", !"detail", !"fill count is validated by emit_repeat_count_check in [0, MAX_ARRAY_LEN] (2^47); count << 3 fits i64"}
!10 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"%t10", !"kind", !"disjoint", !"site", !"alias", !"line", !"19", !"detail", !"SoA plane pointers %t5 and %t10 are results of separate live allocations and cannot overlap"}
!11 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"%t12", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"19", !"detail", !"allocation element count is bounded by MAX_ARRAY_LEN (2^47) and constant element size 8 <= 24; product fits i64"}
!12 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"%t15", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"19", !"detail", !"escape analysis proved non-escaping SoA plane `int` does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free"}
!13 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"%t16", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"19", !"detail", !"fill count is validated by emit_repeat_count_check in [0, MAX_ARRAY_LEN] (2^47); count << 3 fits i64"}
!14 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"%t15", !"kind", !"disjoint", !"site", !"alias", !"line", !"19", !"detail", !"SoA plane pointers %t10 and %t15 are results of separate live allocations and cannot overlap"}
!15 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"%t17", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"19", !"detail", !"allocation element count is bounded by MAX_ARRAY_LEN (2^47) and constant element size 8 <= 24; product fits i64"}
!16 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"%t20", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"19", !"detail", !"escape analysis proved non-escaping SoA plane `int` does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free"}
!17 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"%t23", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"19", !"detail", !"fill loop index fi is in [0, %arg.n) and count <= MAX_ARRAY_LEN (2^47); fi + 1 fits i64"}
!18 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"%t20", !"kind", !"disjoint", !"site", !"alias", !"line", !"19", !"detail", !"SoA plane pointers %t15 and %t20 are results of separate live allocations and cannot overlap"}
!19 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"%t26", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"19", !"detail", !"allocation element count is bounded by MAX_ARRAY_LEN (2^47) and constant element size 8 <= 24; product fits i64"}
!20 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"%t29", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"19", !"detail", !"escape analysis proved non-escaping SoA plane `int` does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free"}
!21 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"%t32", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"19", !"detail", !"fill loop index fi is in [0, %arg.n) and count <= MAX_ARRAY_LEN (2^47); fi + 1 fits i64"}
!22 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"%t29", !"kind", !"disjoint", !"site", !"alias", !"line", !"19", !"detail", !"SoA plane pointers %t20 and %t29 are results of separate live allocations and cannot overlap"}
!23 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"%t35", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"19", !"detail", !"allocation element count is bounded by MAX_ARRAY_LEN (2^47) and constant element size 8 <= 24; product fits i64"}
!24 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"%t38", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"19", !"detail", !"escape analysis proved non-escaping SoA plane `int` does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free"}
!25 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"%t41", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"19", !"detail", !"fill loop index fi is in [0, %arg.n) and count <= MAX_ARRAY_LEN (2^47); fi + 1 fits i64"}
!26 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"%t38", !"kind", !"disjoint", !"site", !"alias", !"line", !"19", !"detail", !"SoA plane pointers %t29 and %t38 are results of separate live allocations and cannot overlap"}
!27 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"binding:bodies:19:5", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"19", !"detail", !"escape analysis proved binding `bodies` of type `list[Body]` never escapes its frame; its initializer performed 6 implicit frame-region allocation(s) instead of heap malloc/free"}
!28 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"22", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!29 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"23", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!30 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"24", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!31 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"25", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!32 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"26", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!33 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"27", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!34 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"%t124", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"21", !"detail", !"for-loop step for `i`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!35 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"32", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!36 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"33", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!37 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"%t169", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"31", !"detail", !"for-loop step for `i`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!38 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"35", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!39 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"%t187", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"34", !"detail", !"for-loop step for `i`: positive constant step 8 with i < end and bounded end keeps i + step within i64"}
!40 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"%t189", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"29", !"detail", !"for-loop step for `t`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!41 = !{!"function", !"archx_fn_9_composite_12_particle_sim", !"value", !"%t239", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"38", !"detail", !"SoA foreach index is guarded by `index < len` and len <= MAX_ARRAY_LEN (2^47); index + 1 fits i64"}
!42 = !{!"function", !"archx_fn_9_composite_17_arena_and_strings", !"value", !"%t28", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"47", !"detail", !"escape analysis proved non-escaping list[int] repeat with dynamic count does not outlive its frame; the buffer is bump-allocated in the explicit lexical region instead of malloc and has no free"}
!43 = !{!"function", !"archx_fn_9_composite_17_arena_and_strings", !"value", !"%t29", !"kind", !"range", !"site", !"arithmetic", !"line", !"47", !"detail", !"emit_repeat_count_check guarantees 0 <= count <= MAX_ARRAY_LEN (2^47), so -count fits i64"}
!44 = !{!"function", !"archx_fn_9_composite_17_arena_and_strings", !"value", !"%t30", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"47", !"detail", !"fill count is validated by emit_repeat_count_check in [0, MAX_ARRAY_LEN] (2^47); count << 3 fits i64"}
!45 = !{!"function", !"archx_fn_9_composite_17_arena_and_strings", !"value", !"bounds:buf[k]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"49", !"detail", !"for-loop induction variable `k` lies in [0, sz) and array `buf` has length `sz`"}
!46 = !{!"function", !"archx_fn_9_composite_17_arena_and_strings", !"value", !"%t50", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"48", !"detail", !"for-loop step for `k`: positive constant step 4 with i < end and bounded end keeps i + step within i64"}
!47 = !{!"function", !"archx_fn_9_composite_17_arena_and_strings", !"value", !"%t201", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"44", !"detail", !"for-loop step for `r`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!48 = !{!"function", !"archx_region_alloc_slow", !"value", !"%tot", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"region allocator overflow guard (body_sz <= i64::MAX - 16) dominates body_sz + 16"}
!49 = !{!"function", !"archx_region_alloc", !"value", !"%a1", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"region allocator overflow guard (sz <= i64::MAX - 15) dominates sz + 15"}
!50 = !{!"function", !"archx_str_eq", !"value", !"%rem", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"long-string branch proves len > 12 and len <= 2^32-1; len - 4 is non-negative and fits i64"}
!51 = !{!"function", !"archx_str_concat", !"value", !"%tot", !"kind", !"no-overflow", !"site", !"runtime", !"line", !"", !"detail", !"32-bit masked string lengths <= 2^32-1; alen + blen <= 2^33-2 fits signed i64"}
!52 = !{!"function", !"archx_str_concat", !"value", !"%pref_sh", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"archx_str_concat: zero-extended small prefix/byte shifted left 32 fits u64/i64"}
!53 = distinct !{!53, !54, !55}
!54 = !{!"llvm.loop.isvectorized", i32 1}
!55 = !{!"llvm.loop.unroll.runtime.disable"}
!56 = distinct !{!56, !54, !55}
!57 = distinct !{!57, !54, !55}
!58 = distinct !{!58, !59}
!59 = !{!"llvm.loop.unroll.disable"}
