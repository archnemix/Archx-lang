; ModuleID = '/tmp/bench_nbody_float.ll'
source_filename = "nbody_float.archx.lang"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-pc-linux-gnu"

%ArchxRegion = type { ptr, ptr, ptr, ptr }

@.fmt.int = private unnamed_addr constant [6 x i8] c"%lld\0A\00", align 1
@__archx_any_loc = thread_local local_unnamed_addr global i64 0, align 8
@str = private unnamed_addr constant [38 x i8] c"archx runtime panic: integer overflow\00", align 1
@str.1 = private unnamed_addr constant [35 x i8] c"archx runtime panic: out of memory\00", align 1

; Function Attrs: nounwind
define noundef i32 @main(i32 %argc, ptr nocapture readnone %argv) local_unnamed_addr #0 {
entry:
  %frame.region.6.i1 = alloca %ArchxRegion, align 8
  %frame.region.6.i = alloca %ArchxRegion, align 8
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %frame.region.6.i)
  %.fca.1.gep.i = getelementptr inbounds %ArchxRegion, ptr %frame.region.6.i, i64 0, i32 1
  %.fca.2.gep.i = getelementptr inbounds %ArchxRegion, ptr %frame.region.6.i, i64 0, i32 2
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(32) %frame.region.6.i, i8 0, i64 32, i1 false)
  %res.i.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %frame.region.6.i, i64 800000)
  %res.i.i73 = ptrtoint ptr %res.i.i to i64
  tail call void @llvm.memset.p0.i64(ptr noundef nonnull align 16 dereferenceable(800000) %res.i.i, i8 0, i64 800000, i1 false)
  %cur.i24.i = load ptr, ptr %frame.region.6.i, align 8
  %end.i25.i = load ptr, ptr %.fca.1.gep.i, align 8
  %cur_i.i26.i = ptrtoint ptr %cur.i24.i to i64
  %end_i.i27.i = ptrtoint ptr %end.i25.i to i64
  %rem.i28.i = sub i64 %end_i.i27.i, %cur_i.i26.i
  %fits.not.i29.i = icmp slt i64 %rem.i28.i, 800000
  br i1 %fits.not.i29.i, label %fallback.i33.i, label %fast.i30.i

fast.i30.i:                                       ; preds = %entry
  %next.i31.i = getelementptr inbounds i8, ptr %cur.i24.i, i64 800000
  store ptr %next.i31.i, ptr %frame.region.6.i, align 8
  br label %archx_region_alloc.exit35.i

fallback.i33.i:                                   ; preds = %entry
  %res.i34.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %frame.region.6.i, i64 800000)
  %cur.i37.pre.i = load ptr, ptr %frame.region.6.i, align 8
  %end.i38.pre.i = load ptr, ptr %.fca.1.gep.i, align 8
  %.pre.i = ptrtoint ptr %end.i38.pre.i to i64
  br label %archx_region_alloc.exit35.i

archx_region_alloc.exit35.i:                      ; preds = %fallback.i33.i, %fast.i30.i
  %end_i.i40.pre-phi.i = phi i64 [ %end_i.i27.i, %fast.i30.i ], [ %.pre.i, %fallback.i33.i ]
  %cur.i37.i = phi ptr [ %next.i31.i, %fast.i30.i ], [ %cur.i37.pre.i, %fallback.i33.i ]
  %common.ret.op.i32.i = phi ptr [ %cur.i24.i, %fast.i30.i ], [ %res.i34.i, %fallback.i33.i ]
  %common.ret.op.i32.i85 = ptrtoint ptr %common.ret.op.i32.i to i64
  tail call void @llvm.memset.p0.i64(ptr noundef nonnull align 16 dereferenceable(800000) %common.ret.op.i32.i, i8 0, i64 800000, i1 false)
  %cur_i.i39.i = ptrtoint ptr %cur.i37.i to i64
  %rem.i41.i = sub i64 %end_i.i40.pre-phi.i, %cur_i.i39.i
  %fits.not.i42.i = icmp slt i64 %rem.i41.i, 800000
  br i1 %fits.not.i42.i, label %fallback.i46.i, label %fast.i43.i

fast.i43.i:                                       ; preds = %archx_region_alloc.exit35.i
  %next.i44.i = getelementptr inbounds i8, ptr %cur.i37.i, i64 800000
  store ptr %next.i44.i, ptr %frame.region.6.i, align 8
  br label %archx_region_alloc.exit48.i

fallback.i46.i:                                   ; preds = %archx_region_alloc.exit35.i
  %res.i47.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %frame.region.6.i, i64 800000)
  %cur.i50.pre.i = load ptr, ptr %frame.region.6.i, align 8
  %end.i51.pre.i = load ptr, ptr %.fca.1.gep.i, align 8
  %.pre121.i = ptrtoint ptr %end.i51.pre.i to i64
  br label %archx_region_alloc.exit48.i

archx_region_alloc.exit48.i:                      ; preds = %fallback.i46.i, %fast.i43.i
  %end_i.i53.pre-phi.i = phi i64 [ %end_i.i40.pre-phi.i, %fast.i43.i ], [ %.pre121.i, %fallback.i46.i ]
  %cur.i50.i = phi ptr [ %next.i44.i, %fast.i43.i ], [ %cur.i50.pre.i, %fallback.i46.i ]
  %common.ret.op.i45.i = phi ptr [ %cur.i37.i, %fast.i43.i ], [ %res.i47.i, %fallback.i46.i ]
  %common.ret.op.i45.i82 = ptrtoint ptr %common.ret.op.i45.i to i64
  tail call void @llvm.memset.p0.i64(ptr noundef nonnull align 16 dereferenceable(800000) %common.ret.op.i45.i, i8 0, i64 800000, i1 false)
  %cur_i.i52.i = ptrtoint ptr %cur.i50.i to i64
  %rem.i54.i = sub i64 %end_i.i53.pre-phi.i, %cur_i.i52.i
  %fits.not.i55.i = icmp slt i64 %rem.i54.i, 800000
  br i1 %fits.not.i55.i, label %fallback.i59.i, label %fast.i56.i

fast.i56.i:                                       ; preds = %archx_region_alloc.exit48.i
  %next.i57.i = getelementptr inbounds i8, ptr %cur.i50.i, i64 800000
  store ptr %next.i57.i, ptr %frame.region.6.i, align 8
  br label %archx_region_alloc.exit61.i

fallback.i59.i:                                   ; preds = %archx_region_alloc.exit48.i
  %res.i60.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %frame.region.6.i, i64 800000)
  %cur.i63.pre.i = load ptr, ptr %frame.region.6.i, align 8
  %end.i64.pre.i = load ptr, ptr %.fca.1.gep.i, align 8
  %.pre122.i = ptrtoint ptr %end.i64.pre.i to i64
  br label %archx_region_alloc.exit61.i

archx_region_alloc.exit61.i:                      ; preds = %fallback.i59.i, %fast.i56.i
  %end_i.i66.pre-phi.i = phi i64 [ %end_i.i53.pre-phi.i, %fast.i56.i ], [ %.pre122.i, %fallback.i59.i ]
  %cur.i63.i = phi ptr [ %next.i57.i, %fast.i56.i ], [ %cur.i63.pre.i, %fallback.i59.i ]
  %common.ret.op.i58.i = phi ptr [ %cur.i50.i, %fast.i56.i ], [ %res.i60.i, %fallback.i59.i ]
  %common.ret.op.i58.i79 = ptrtoint ptr %common.ret.op.i58.i to i64
  tail call void @llvm.memset.p0.i64(ptr noundef nonnull align 16 dereferenceable(800000) %common.ret.op.i58.i, i8 0, i64 800000, i1 false)
  %cur_i.i65.i = ptrtoint ptr %cur.i63.i to i64
  %rem.i67.i = sub i64 %end_i.i66.pre-phi.i, %cur_i.i65.i
  %fits.not.i68.i = icmp slt i64 %rem.i67.i, 800000
  br i1 %fits.not.i68.i, label %fallback.i72.i, label %fast.i69.i

fast.i69.i:                                       ; preds = %archx_region_alloc.exit61.i
  %next.i70.i = getelementptr inbounds i8, ptr %cur.i63.i, i64 800000
  store ptr %next.i70.i, ptr %frame.region.6.i, align 8
  br label %archx_region_alloc.exit74.i

fallback.i72.i:                                   ; preds = %archx_region_alloc.exit61.i
  %res.i73.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %frame.region.6.i, i64 800000)
  %cur.i76.pre.i = load ptr, ptr %frame.region.6.i, align 8
  %end.i77.pre.i = load ptr, ptr %.fca.1.gep.i, align 8
  %.pre123.i = ptrtoint ptr %end.i77.pre.i to i64
  br label %archx_region_alloc.exit74.i

archx_region_alloc.exit74.i:                      ; preds = %fallback.i72.i, %fast.i69.i
  %end_i.i79.pre-phi.i = phi i64 [ %end_i.i66.pre-phi.i, %fast.i69.i ], [ %.pre123.i, %fallback.i72.i ]
  %cur.i76.i = phi ptr [ %next.i70.i, %fast.i69.i ], [ %cur.i76.pre.i, %fallback.i72.i ]
  %common.ret.op.i71.i = phi ptr [ %cur.i63.i, %fast.i69.i ], [ %res.i73.i, %fallback.i72.i ]
  %common.ret.op.i71.i76 = ptrtoint ptr %common.ret.op.i71.i to i64
  tail call void @llvm.memset.p0.i64(ptr noundef nonnull align 16 dereferenceable(800000) %common.ret.op.i71.i, i8 0, i64 800000, i1 false)
  %cur_i.i78.i = ptrtoint ptr %cur.i76.i to i64
  %rem.i80.i = sub i64 %end_i.i79.pre-phi.i, %cur_i.i78.i
  %fits.not.i81.i = icmp slt i64 %rem.i80.i, 800000
  br i1 %fits.not.i81.i, label %fallback.i85.i, label %fast.i82.i

fast.i82.i:                                       ; preds = %archx_region_alloc.exit74.i
  %next.i83.i = getelementptr inbounds i8, ptr %cur.i76.i, i64 800000
  store ptr %next.i83.i, ptr %frame.region.6.i, align 8
  br label %archx_region_alloc.exit87.i

fallback.i85.i:                                   ; preds = %archx_region_alloc.exit74.i
  %res.i86.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %frame.region.6.i, i64 800000)
  %cur.i89.pre.i = load ptr, ptr %frame.region.6.i, align 8
  %end.i90.pre.i = load ptr, ptr %.fca.1.gep.i, align 8
  %.pre124.i = ptrtoint ptr %end.i90.pre.i to i64
  br label %archx_region_alloc.exit87.i

archx_region_alloc.exit87.i:                      ; preds = %fallback.i85.i, %fast.i82.i
  %end_i.i92.pre-phi.i = phi i64 [ %end_i.i79.pre-phi.i, %fast.i82.i ], [ %.pre124.i, %fallback.i85.i ]
  %cur.i89.i = phi ptr [ %next.i83.i, %fast.i82.i ], [ %cur.i89.pre.i, %fallback.i85.i ]
  %common.ret.op.i84.i = phi ptr [ %cur.i76.i, %fast.i82.i ], [ %res.i86.i, %fallback.i85.i ]
  %common.ret.op.i84.i74 = ptrtoint ptr %common.ret.op.i84.i to i64
  tail call void @llvm.memset.p0.i64(ptr noundef nonnull align 16 dereferenceable(800000) %common.ret.op.i84.i, i8 0, i64 800000, i1 false)
  %cur_i.i91.i = ptrtoint ptr %cur.i89.i to i64
  %rem.i93.i = sub i64 %end_i.i92.pre-phi.i, %cur_i.i91.i
  %fits.not.i94.i = icmp slt i64 %rem.i93.i, 800000
  br i1 %fits.not.i94.i, label %fallback.i98.i, label %fast.i95.i

fast.i95.i:                                       ; preds = %archx_region_alloc.exit87.i
  %next.i96.i = getelementptr inbounds i8, ptr %cur.i89.i, i64 800000
  store ptr %next.i96.i, ptr %frame.region.6.i, align 8
  br label %archx_region_alloc.exit100.i

fallback.i98.i:                                   ; preds = %archx_region_alloc.exit87.i
  %res.i99.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %frame.region.6.i, i64 800000)
  br label %archx_region_alloc.exit100.i

archx_region_alloc.exit100.i:                     ; preds = %fallback.i98.i, %fast.i95.i
  %common.ret.op.i97.i = phi ptr [ %cur.i89.i, %fast.i95.i ], [ %res.i99.i, %fallback.i98.i ]
  tail call void @llvm.memset.p0.i64(ptr noundef nonnull align 16 dereferenceable(800000) %common.ret.op.i97.i, i8 0, i64 800000, i1 false)
  %common.ret.op.i97.i72 = ptrtoint ptr %common.ret.op.i97.i to i64
  %0 = sub i64 %common.ret.op.i97.i72, %res.i.i73
  %diff.check = icmp ult i64 %0, 16
  %1 = sub i64 %common.ret.op.i84.i74, %res.i.i73
  %diff.check75 = icmp ult i64 %1, 16
  %conflict.rdx = or i1 %diff.check, %diff.check75
  %2 = sub i64 %common.ret.op.i71.i76, %res.i.i73
  %diff.check77 = icmp ult i64 %2, 16
  %conflict.rdx78 = or i1 %conflict.rdx, %diff.check77
  %3 = sub i64 %common.ret.op.i58.i79, %res.i.i73
  %diff.check80 = icmp ult i64 %3, 16
  %conflict.rdx81 = or i1 %conflict.rdx78, %diff.check80
  %4 = sub i64 %common.ret.op.i45.i82, %res.i.i73
  %diff.check83 = icmp ult i64 %4, 16
  %conflict.rdx84 = or i1 %conflict.rdx81, %diff.check83
  %5 = sub i64 %common.ret.op.i32.i85, %res.i.i73
  %diff.check86 = icmp ult i64 %5, 16
  %conflict.rdx87 = or i1 %conflict.rdx84, %diff.check86
  %6 = sub i64 %common.ret.op.i45.i82, %common.ret.op.i32.i85
  %diff.check88 = icmp ult i64 %6, 16
  %conflict.rdx89 = or i1 %conflict.rdx87, %diff.check88
  %7 = sub i64 %common.ret.op.i58.i79, %common.ret.op.i32.i85
  %diff.check90 = icmp ult i64 %7, 16
  %conflict.rdx91 = or i1 %conflict.rdx89, %diff.check90
  %8 = sub i64 %common.ret.op.i71.i76, %common.ret.op.i32.i85
  %diff.check92 = icmp ult i64 %8, 16
  %conflict.rdx93 = or i1 %conflict.rdx91, %diff.check92
  %9 = sub i64 %common.ret.op.i84.i74, %common.ret.op.i32.i85
  %diff.check94 = icmp ult i64 %9, 16
  %conflict.rdx95 = or i1 %conflict.rdx93, %diff.check94
  %10 = sub i64 %common.ret.op.i97.i72, %common.ret.op.i32.i85
  %diff.check96 = icmp ult i64 %10, 16
  %conflict.rdx97 = or i1 %conflict.rdx95, %diff.check96
  %11 = sub i64 %common.ret.op.i58.i79, %common.ret.op.i45.i82
  %diff.check98 = icmp ult i64 %11, 16
  %conflict.rdx99 = or i1 %conflict.rdx97, %diff.check98
  %12 = sub i64 %common.ret.op.i71.i76, %common.ret.op.i45.i82
  %diff.check100 = icmp ult i64 %12, 16
  %conflict.rdx101 = or i1 %conflict.rdx99, %diff.check100
  %13 = sub i64 %common.ret.op.i84.i74, %common.ret.op.i45.i82
  %diff.check102 = icmp ult i64 %13, 16
  %conflict.rdx103 = or i1 %conflict.rdx101, %diff.check102
  %14 = sub i64 %common.ret.op.i97.i72, %common.ret.op.i45.i82
  %diff.check104 = icmp ult i64 %14, 16
  %conflict.rdx105 = or i1 %conflict.rdx103, %diff.check104
  %15 = sub i64 %common.ret.op.i71.i76, %common.ret.op.i58.i79
  %diff.check106 = icmp ult i64 %15, 16
  %conflict.rdx107 = or i1 %conflict.rdx105, %diff.check106
  %16 = sub i64 %common.ret.op.i84.i74, %common.ret.op.i58.i79
  %diff.check108 = icmp ult i64 %16, 16
  %conflict.rdx109 = or i1 %conflict.rdx107, %diff.check108
  %17 = sub i64 %common.ret.op.i97.i72, %common.ret.op.i58.i79
  %diff.check110 = icmp ult i64 %17, 16
  %conflict.rdx111 = or i1 %conflict.rdx109, %diff.check110
  %18 = sub i64 %common.ret.op.i84.i74, %common.ret.op.i71.i76
  %diff.check112 = icmp ult i64 %18, 16
  %conflict.rdx113 = or i1 %conflict.rdx111, %diff.check112
  %19 = sub i64 %common.ret.op.i97.i72, %common.ret.op.i71.i76
  %diff.check114 = icmp ult i64 %19, 16
  %conflict.rdx115 = or i1 %conflict.rdx113, %diff.check114
  %20 = sub i64 %common.ret.op.i97.i72, %common.ret.op.i84.i74
  %diff.check116 = icmp ult i64 %20, 16
  %conflict.rdx117 = or i1 %conflict.rdx115, %diff.check116
  br i1 %conflict.rdx117, label %overflow.ok.7.i, label %vector.body

vector.body:                                      ; preds = %archx_region_alloc.exit100.i, %vector.body
  %index = phi i64 [ %index.next, %vector.body ], [ 0, %archx_region_alloc.exit100.i ]
  %vec.ind = phi <2 x i64> [ %vec.ind.next, %vector.body ], [ <i64 0, i64 1>, %archx_region_alloc.exit100.i ]
  %21 = add nuw nsw <2 x i64> %vec.ind, <i64 1, i64 1>
  %22 = sitofp <2 x i64> %21 to <2 x double>
  %23 = getelementptr inbounds double, ptr %res.i.i, i64 %index
  %24 = fmul <2 x double> %22, <double 1.000000e-03, double 1.000000e-03>
  store <2 x double> %24, ptr %23, align 16
  %25 = getelementptr inbounds double, ptr %common.ret.op.i32.i, i64 %index
  %26 = fmul <2 x double> %22, <double 2.000000e-03, double 2.000000e-03>
  store <2 x double> %26, ptr %25, align 8
  %27 = getelementptr inbounds double, ptr %common.ret.op.i45.i, i64 %index
  %28 = fmul <2 x double> %22, <double 5.000000e-04, double 5.000000e-04>
  store <2 x double> %28, ptr %27, align 8
  %29 = getelementptr inbounds double, ptr %common.ret.op.i58.i, i64 %index
  store <2 x double> <double 1.000000e-02, double 1.000000e-02>, ptr %29, align 8
  %30 = getelementptr inbounds double, ptr %common.ret.op.i71.i, i64 %index
  store <2 x double> <double -2.000000e-02, double -2.000000e-02>, ptr %30, align 8
  %31 = getelementptr inbounds double, ptr %common.ret.op.i84.i, i64 %index
  store <2 x double> <double 5.000000e-03, double 5.000000e-03>, ptr %31, align 8
  %32 = getelementptr inbounds double, ptr %common.ret.op.i97.i, i64 %index
  %33 = fmul <2 x double> %22, <double 1.000000e-04, double 1.000000e-04>
  %34 = fadd <2 x double> %33, <double 1.000000e+00, double 1.000000e+00>
  store <2 x double> %34, ptr %32, align 8
  %index.next = add nuw i64 %index, 2
  %vec.ind.next = add <2 x i64> %vec.ind, <i64 2, i64 2>
  %35 = icmp eq i64 %index.next, 100000
  br i1 %35, label %for.cond.12.preheader.i.preheader, label %vector.body, !llvm.loop !110

overflow.ok.7.i:                                  ; preds = %archx_region_alloc.exit100.i, %overflow.ok.7.i
  %for.i.39.0103.i = phi i64 [ %t44.i, %overflow.ok.7.i ], [ 0, %archx_region_alloc.exit100.i ]
  %t44.i = add nuw nsw i64 %for.i.39.0103.i, 1
  %t47.i = sitofp i64 %t44.i to double
  %t49.i = getelementptr inbounds double, ptr %res.i.i, i64 %for.i.39.0103.i
  %t50.i = fmul double %t47.i, 1.000000e-03
  store double %t50.i, ptr %t49.i, align 8
  %t52.i = getelementptr inbounds double, ptr %common.ret.op.i32.i, i64 %for.i.39.0103.i
  %t53.i = fmul double %t47.i, 2.000000e-03
  store double %t53.i, ptr %t52.i, align 8
  %t55.i = getelementptr inbounds double, ptr %common.ret.op.i45.i, i64 %for.i.39.0103.i
  %t56.i = fmul double %t47.i, 5.000000e-04
  store double %t56.i, ptr %t55.i, align 8
  %t58.i = getelementptr inbounds double, ptr %common.ret.op.i58.i, i64 %for.i.39.0103.i
  store double 1.000000e-02, ptr %t58.i, align 8
  %t60.i = getelementptr inbounds double, ptr %common.ret.op.i71.i, i64 %for.i.39.0103.i
  store double -2.000000e-02, ptr %t60.i, align 8
  %t63.i = getelementptr inbounds double, ptr %common.ret.op.i84.i, i64 %for.i.39.0103.i
  store double 5.000000e-03, ptr %t63.i, align 8
  %t65.i = getelementptr inbounds double, ptr %common.ret.op.i97.i, i64 %for.i.39.0103.i
  %t66.i = fmul double %t47.i, 1.000000e-04
  %t67.i = fadd double %t66.i, 1.000000e+00
  store double %t67.i, ptr %t65.i, align 8
  %exitcond.not.i = icmp eq i64 %t44.i, 100000
  br i1 %exitcond.not.i, label %for.cond.12.preheader.i.preheader, label %overflow.ok.7.i, !llvm.loop !113

for.cond.12.preheader.i.preheader:                ; preds = %vector.body, %overflow.ok.7.i
  %scevgep = getelementptr i8, ptr %common.ret.op.i58.i, i64 800000
  %scevgep119 = getelementptr i8, ptr %common.ret.op.i71.i, i64 800000
  %scevgep120 = getelementptr i8, ptr %common.ret.op.i84.i, i64 800000
  %scevgep121 = getelementptr i8, ptr %res.i.i, i64 800000
  %scevgep122 = getelementptr i8, ptr %common.ret.op.i32.i, i64 800000
  %scevgep123 = getelementptr i8, ptr %common.ret.op.i45.i, i64 800000
  %bound0 = icmp ult ptr %common.ret.op.i58.i, %scevgep119
  %bound1 = icmp ult ptr %common.ret.op.i71.i, %scevgep
  %found.conflict = and i1 %bound0, %bound1
  %bound0124 = icmp ult ptr %common.ret.op.i58.i, %scevgep120
  %bound1125 = icmp ult ptr %common.ret.op.i84.i, %scevgep
  %found.conflict126 = and i1 %bound0124, %bound1125
  %conflict.rdx127 = or i1 %found.conflict, %found.conflict126
  %bound0128 = icmp ult ptr %common.ret.op.i58.i, %scevgep121
  %bound1129 = icmp ult ptr %res.i.i, %scevgep
  %found.conflict130 = and i1 %bound0128, %bound1129
  %conflict.rdx131 = or i1 %conflict.rdx127, %found.conflict130
  %bound0132 = icmp ult ptr %common.ret.op.i58.i, %scevgep122
  %bound1133 = icmp ult ptr %common.ret.op.i32.i, %scevgep
  %found.conflict134 = and i1 %bound0132, %bound1133
  %conflict.rdx135 = or i1 %conflict.rdx131, %found.conflict134
  %bound0136 = icmp ult ptr %common.ret.op.i58.i, %scevgep123
  %bound1137 = icmp ult ptr %common.ret.op.i45.i, %scevgep
  %found.conflict138 = and i1 %bound0136, %bound1137
  %conflict.rdx139 = or i1 %conflict.rdx135, %found.conflict138
  %bound0140 = icmp ult ptr %common.ret.op.i71.i, %scevgep120
  %bound1141 = icmp ult ptr %common.ret.op.i84.i, %scevgep119
  %found.conflict142 = and i1 %bound0140, %bound1141
  %conflict.rdx143 = or i1 %conflict.rdx139, %found.conflict142
  %bound0144 = icmp ult ptr %common.ret.op.i71.i, %scevgep121
  %bound1145 = icmp ult ptr %res.i.i, %scevgep119
  %found.conflict146 = and i1 %bound0144, %bound1145
  %conflict.rdx147 = or i1 %conflict.rdx143, %found.conflict146
  %bound0148 = icmp ult ptr %common.ret.op.i71.i, %scevgep122
  %bound1149 = icmp ult ptr %common.ret.op.i32.i, %scevgep119
  %found.conflict150 = and i1 %bound0148, %bound1149
  %conflict.rdx151 = or i1 %conflict.rdx147, %found.conflict150
  %bound0152 = icmp ult ptr %common.ret.op.i71.i, %scevgep123
  %bound1153 = icmp ult ptr %common.ret.op.i45.i, %scevgep119
  %found.conflict154 = and i1 %bound0152, %bound1153
  %conflict.rdx155 = or i1 %conflict.rdx151, %found.conflict154
  %bound0156 = icmp ult ptr %common.ret.op.i84.i, %scevgep121
  %bound1157 = icmp ult ptr %res.i.i, %scevgep120
  %found.conflict158 = and i1 %bound0156, %bound1157
  %conflict.rdx159 = or i1 %conflict.rdx155, %found.conflict158
  %bound0160 = icmp ult ptr %common.ret.op.i84.i, %scevgep122
  %bound1161 = icmp ult ptr %common.ret.op.i32.i, %scevgep120
  %found.conflict162 = and i1 %bound0160, %bound1161
  %conflict.rdx163 = or i1 %conflict.rdx159, %found.conflict162
  %bound0164 = icmp ult ptr %common.ret.op.i84.i, %scevgep123
  %bound1165 = icmp ult ptr %common.ret.op.i45.i, %scevgep120
  %found.conflict166 = and i1 %bound0164, %bound1165
  %conflict.rdx167 = or i1 %conflict.rdx163, %found.conflict166
  %bound0168 = icmp ult ptr %res.i.i, %scevgep122
  %bound1169 = icmp ult ptr %common.ret.op.i32.i, %scevgep121
  %found.conflict170 = and i1 %bound0168, %bound1169
  %conflict.rdx171 = or i1 %conflict.rdx167, %found.conflict170
  %bound0172 = icmp ult ptr %res.i.i, %scevgep123
  %bound1173 = icmp ult ptr %common.ret.op.i45.i, %scevgep121
  %found.conflict174 = and i1 %bound0172, %bound1173
  %conflict.rdx175 = or i1 %conflict.rdx171, %found.conflict174
  %bound0176 = icmp ult ptr %common.ret.op.i32.i, %scevgep123
  %bound1177 = icmp ult ptr %common.ret.op.i45.i, %scevgep122
  %found.conflict178 = and i1 %bound0176, %bound1177
  %conflict.rdx179 = or i1 %conflict.rdx175, %found.conflict178
  br label %vector.memcheck118

vector.memcheck118:                               ; preds = %for.step.10.i, %for.cond.12.preheader.i.preheader
  %for._s.70.0105.i = phi i64 [ %t137.i, %for.step.10.i ], [ 0, %for.cond.12.preheader.i.preheader ]
  br i1 %conflict.rdx179, label %for.body.13.i, label %vector.body184

vector.body184:                                   ; preds = %vector.memcheck118, %vector.body184
  %index185 = phi i64 [ %index.next197, %vector.body184 ], [ 0, %vector.memcheck118 ]
  %36 = getelementptr inbounds double, ptr %res.i.i, i64 %index185
  %wide.load = load <2 x double>, ptr %36, align 16, !alias.scope !114, !noalias !117
  %37 = getelementptr inbounds double, ptr %common.ret.op.i32.i, i64 %index185
  %wide.load186 = load <2 x double>, ptr %37, align 8, !alias.scope !120, !noalias !121
  %38 = getelementptr inbounds double, ptr %common.ret.op.i45.i, i64 %index185
  %wide.load187 = load <2 x double>, ptr %38, align 8, !alias.scope !121
  %39 = fmul <2 x double> %wide.load, %wide.load
  %40 = fmul <2 x double> %wide.load186, %wide.load186
  %41 = fadd <2 x double> %39, %40
  %42 = fmul <2 x double> %wide.load187, %wide.load187
  %43 = fadd <2 x double> %41, %42
  %44 = fadd <2 x double> %43, <double 1.000000e+00, double 1.000000e+00>
  %45 = tail call <2 x double> @llvm.sqrt.v2f64(<2 x double> %44)
  %46 = fdiv <2 x double> <double 1.000000e-02, double 1.000000e-02>, %45
  %47 = getelementptr inbounds double, ptr %common.ret.op.i58.i, i64 %index185
  %wide.load188 = load <2 x double>, ptr %47, align 8, !alias.scope !122, !noalias !124
  %48 = fmul <2 x double> %wide.load, %46
  %49 = fsub <2 x double> %wide.load188, %48
  store <2 x double> %49, ptr %47, align 8, !alias.scope !122, !noalias !124
  %50 = getelementptr inbounds double, ptr %common.ret.op.i71.i, i64 %index185
  %wide.load189 = load <2 x double>, ptr %50, align 8, !alias.scope !127, !noalias !128
  %51 = fmul <2 x double> %wide.load186, %46
  %52 = fsub <2 x double> %wide.load189, %51
  store <2 x double> %52, ptr %50, align 8, !alias.scope !127, !noalias !128
  %53 = getelementptr inbounds double, ptr %common.ret.op.i84.i, i64 %index185
  %wide.load190 = load <2 x double>, ptr %53, align 8, !alias.scope !129, !noalias !130
  %54 = fmul <2 x double> %wide.load187, %46
  %55 = fsub <2 x double> %wide.load190, %54
  store <2 x double> %55, ptr %53, align 8, !alias.scope !129, !noalias !130
  %wide.load191 = load <2 x double>, ptr %36, align 16, !alias.scope !114, !noalias !117
  %wide.load192 = load <2 x double>, ptr %47, align 8, !alias.scope !122, !noalias !124
  %56 = fmul <2 x double> %wide.load192, <double 1.000000e-02, double 1.000000e-02>
  %57 = fadd <2 x double> %wide.load191, %56
  store <2 x double> %57, ptr %36, align 16, !alias.scope !114, !noalias !117
  %wide.load193 = load <2 x double>, ptr %37, align 8, !alias.scope !120, !noalias !121
  %wide.load194 = load <2 x double>, ptr %50, align 8, !alias.scope !127, !noalias !128
  %58 = fmul <2 x double> %wide.load194, <double 1.000000e-02, double 1.000000e-02>
  %59 = fadd <2 x double> %wide.load193, %58
  store <2 x double> %59, ptr %37, align 8, !alias.scope !120, !noalias !121
  %wide.load195 = load <2 x double>, ptr %38, align 8, !alias.scope !121
  %wide.load196 = load <2 x double>, ptr %53, align 8, !alias.scope !129, !noalias !130
  %60 = fmul <2 x double> %wide.load196, <double 1.000000e-02, double 1.000000e-02>
  %61 = fadd <2 x double> %wide.load195, %60
  store <2 x double> %61, ptr %38, align 8, !alias.scope !121
  %index.next197 = add nuw i64 %index185, 2
  %62 = icmp eq i64 %index.next197, 100000
  br i1 %62, label %for.step.10.i, label %vector.body184, !llvm.loop !131

for.body.13.i:                                    ; preds = %vector.memcheck118, %for.body.13.i
  %for.i.74.0104.i = phi i64 [ %t135.i, %for.body.13.i ], [ 0, %vector.memcheck118 ]
  %t79.i = getelementptr inbounds double, ptr %res.i.i, i64 %for.i.74.0104.i
  %t80.i = load double, ptr %t79.i, align 8
  %t82.i = getelementptr inbounds double, ptr %common.ret.op.i32.i, i64 %for.i.74.0104.i
  %t83.i = load double, ptr %t82.i, align 8
  %t85.i = getelementptr inbounds double, ptr %common.ret.op.i45.i, i64 %for.i.74.0104.i
  %t86.i = load double, ptr %t85.i, align 8
  %t87.i = fmul double %t80.i, %t80.i
  %t88.i = fmul double %t83.i, %t83.i
  %t89.i = fadd double %t87.i, %t88.i
  %t90.i = fmul double %t86.i, %t86.i
  %t91.i = fadd double %t89.i, %t90.i
  %t92.i = fadd double %t91.i, 1.000000e+00
  %t93.i = tail call double @llvm.sqrt.f64(double %t92.i)
  %t94.i = fdiv double 1.000000e-02, %t93.i
  %t96.i = getelementptr inbounds double, ptr %common.ret.op.i58.i, i64 %for.i.74.0104.i
  %t97.i = load double, ptr %t96.i, align 8
  %t98.i = fmul double %t80.i, %t94.i
  %t99.i = fsub double %t97.i, %t98.i
  store double %t99.i, ptr %t96.i, align 8
  %t101.i = getelementptr inbounds double, ptr %common.ret.op.i71.i, i64 %for.i.74.0104.i
  %t102.i = load double, ptr %t101.i, align 8
  %t103.i = fmul double %t83.i, %t94.i
  %t104.i = fsub double %t102.i, %t103.i
  store double %t104.i, ptr %t101.i, align 8
  %t106.i = getelementptr inbounds double, ptr %common.ret.op.i84.i, i64 %for.i.74.0104.i
  %t107.i = load double, ptr %t106.i, align 8
  %t108.i = fmul double %t86.i, %t94.i
  %t109.i = fsub double %t107.i, %t108.i
  store double %t109.i, ptr %t106.i, align 8
  %t112.i = load double, ptr %t79.i, align 8
  %t115.i = load double, ptr %t96.i, align 8
  %t116.i = fmul double %t115.i, 1.000000e-02
  %t117.i = fadd double %t112.i, %t116.i
  store double %t117.i, ptr %t79.i, align 8
  %t120.i = load double, ptr %t82.i, align 8
  %t123.i = load double, ptr %t101.i, align 8
  %t124.i = fmul double %t123.i, 1.000000e-02
  %t125.i = fadd double %t120.i, %t124.i
  store double %t125.i, ptr %t82.i, align 8
  %t128.i = load double, ptr %t85.i, align 8
  %t131.i = load double, ptr %t106.i, align 8
  %t132.i = fmul double %t131.i, 1.000000e-02
  %t133.i = fadd double %t128.i, %t132.i
  store double %t133.i, ptr %t85.i, align 8
  %t135.i = add nuw nsw i64 %for.i.74.0104.i, 1
  %exitcond108.not.i = icmp eq i64 %t135.i, 100000
  br i1 %exitcond108.not.i, label %for.step.10.i, label %for.body.13.i, !llvm.loop !132

for.step.10.i:                                    ; preds = %vector.body184, %for.body.13.i
  %t137.i = add nuw nsw i64 %for._s.70.0105.i, 1
  %exitcond109.not.i = icmp eq i64 %t137.i, 60
  br i1 %exitcond109.not.i, label %for.body.17.i, label %vector.memcheck118

for.body.17.i:                                    ; preds = %for.step.10.i, %for.body.17.i
  %for.i.139.0107.i = phi i64 [ %t169.i.1, %for.body.17.i ], [ 0, %for.step.10.i ]
  %var.ke.138.0106.i = phi double [ %t167.i.1, %for.body.17.i ], [ 0.000000e+00, %for.step.10.i ]
  %t154.i = getelementptr inbounds double, ptr %common.ret.op.i58.i, i64 %for.i.139.0107.i
  %t155.i = load double, ptr %t154.i, align 8
  %t157.i = getelementptr inbounds double, ptr %common.ret.op.i71.i, i64 %for.i.139.0107.i
  %t158.i = load double, ptr %t157.i, align 8
  %t160.i = getelementptr inbounds double, ptr %common.ret.op.i84.i, i64 %for.i.139.0107.i
  %t161.i = load double, ptr %t160.i, align 8
  %t163.i = getelementptr inbounds double, ptr %common.ret.op.i97.i, i64 %for.i.139.0107.i
  %t164.i = load double, ptr %t163.i, align 8
  %t1.i.i = fmul double %t164.i, 5.000000e-01
  %t4.i.i = fmul double %t155.i, %t155.i
  %t7.i.i = fmul double %t158.i, %t158.i
  %t8.i.i = fadd double %t4.i.i, %t7.i.i
  %t11.i.i = fmul double %t161.i, %t161.i
  %t12.i.i = fadd double %t11.i.i, %t8.i.i
  %t13.i.i = fmul double %t1.i.i, %t12.i.i
  %t167.i = fadd double %var.ke.138.0106.i, %t13.i.i
  %t169.i = or disjoint i64 %for.i.139.0107.i, 1
  %t154.i.1 = getelementptr inbounds double, ptr %common.ret.op.i58.i, i64 %t169.i
  %t155.i.1 = load double, ptr %t154.i.1, align 8
  %t157.i.1 = getelementptr inbounds double, ptr %common.ret.op.i71.i, i64 %t169.i
  %t158.i.1 = load double, ptr %t157.i.1, align 8
  %t160.i.1 = getelementptr inbounds double, ptr %common.ret.op.i84.i, i64 %t169.i
  %t161.i.1 = load double, ptr %t160.i.1, align 8
  %t163.i.1 = getelementptr inbounds double, ptr %common.ret.op.i97.i, i64 %t169.i
  %t164.i.1 = load double, ptr %t163.i.1, align 8
  %t1.i.i.1 = fmul double %t164.i.1, 5.000000e-01
  %t4.i.i.1 = fmul double %t155.i.1, %t155.i.1
  %t7.i.i.1 = fmul double %t158.i.1, %t158.i.1
  %t8.i.i.1 = fadd double %t4.i.i.1, %t7.i.i.1
  %t11.i.i.1 = fmul double %t161.i.1, %t161.i.1
  %t12.i.i.1 = fadd double %t11.i.i.1, %t8.i.i.1
  %t13.i.i.1 = fmul double %t1.i.i.1, %t12.i.i.1
  %t167.i.1 = fadd double %t167.i, %t13.i.i.1
  %t169.i.1 = add nuw nsw i64 %for.i.139.0107.i, 2
  %exitcond110.not.i.1 = icmp eq i64 %t169.i.1, 100000
  br i1 %exitcond110.not.i.1, label %for.end.19.i, label %for.body.17.i

for.end.19.i:                                     ; preds = %for.body.17.i
  %t171.i = fmul double %t167.i.1, 1.000000e+02
  %t172.i = fcmp uno double %t171.i, 0.000000e+00
  br i1 %t172.i, label %ftoi.nan.20.i, label %ftoi.range.21.i

ftoi.nan.20.i:                                    ; preds = %for.end.19.i
  tail call fastcc void @archx_int_overflow_fail()
  unreachable

ftoi.range.21.i:                                  ; preds = %for.end.19.i
  %t173.i = fcmp oge double %t171.i, 0x43E0000000000000
  %t174.i = fcmp olt double %t171.i, 0xC3E0000000000000
  %t175.i = or i1 %t173.i, %t174.i
  br i1 %t175.i, label %ftoi.ovf.22.i, label %ftoi.ok.23.i

ftoi.ovf.22.i:                                    ; preds = %ftoi.range.21.i
  tail call fastcc void @archx_int_overflow_fail()
  unreachable

ftoi.ok.23.i:                                     ; preds = %ftoi.range.21.i
  %t178.i = load ptr, ptr %.fca.2.gep.i, align 8
  %empty.i.i = icmp eq ptr %t178.i, null
  br i1 %empty.i.i, label %archx_fn_11_nbody_float_17_central_field_sim.exit, label %loop.i.i

loop.i.i:                                         ; preds = %ftoi.ok.23.i, %loop.i.i
  %cur.i101.i = phi ptr [ %next.i102.i, %loop.i.i ], [ %t178.i, %ftoi.ok.23.i ]
  %next.i102.i = load ptr, ptr %cur.i101.i, align 8
  tail call void @free(ptr nonnull %cur.i101.i)
  %more.not.i.i = icmp eq ptr %next.i102.i, null
  br i1 %more.not.i.i, label %archx_fn_11_nbody_float_17_central_field_sim.exit, label %loop.i.i

archx_fn_11_nbody_float_17_central_field_sim.exit: ; preds = %loop.i.i, %ftoi.ok.23.i
  %t176.i = fptosi double %t171.i to i64
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %frame.region.6.i)
  %t1 = tail call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.int, i64 %t176.i)
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %frame.region.6.i1)
  %.fca.1.gep.i2 = getelementptr inbounds %ArchxRegion, ptr %frame.region.6.i1, i64 0, i32 1
  %.fca.2.gep.i3 = getelementptr inbounds %ArchxRegion, ptr %frame.region.6.i1, i64 0, i32 2
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(32) %frame.region.6.i1, i8 0, i64 32, i1 false)
  %res.i.i4 = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %frame.region.6.i1, i64 512)
  %res.i.i4200 = ptrtoint ptr %res.i.i4 to i64
  tail call void @llvm.memset.p0.i64(ptr noundef nonnull align 16 dereferenceable(512) %res.i.i4, i8 0, i64 512, i1 false)
  %cur.i28.i = load ptr, ptr %frame.region.6.i1, align 8
  %end.i29.i = load ptr, ptr %.fca.1.gep.i2, align 8
  %cur_i.i30.i = ptrtoint ptr %cur.i28.i to i64
  %end_i.i31.i = ptrtoint ptr %end.i29.i to i64
  %rem.i32.i = sub i64 %end_i.i31.i, %cur_i.i30.i
  %fits.not.i33.i = icmp slt i64 %rem.i32.i, 512
  br i1 %fits.not.i33.i, label %fallback.i37.i, label %fast.i34.i

fast.i34.i:                                       ; preds = %archx_fn_11_nbody_float_17_central_field_sim.exit
  %next.i35.i = getelementptr inbounds i8, ptr %cur.i28.i, i64 512
  store ptr %next.i35.i, ptr %frame.region.6.i1, align 8
  br label %archx_region_alloc.exit39.i

fallback.i37.i:                                   ; preds = %archx_fn_11_nbody_float_17_central_field_sim.exit
  %res.i38.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %frame.region.6.i1, i64 512)
  %cur.i41.pre.i = load ptr, ptr %frame.region.6.i1, align 8
  %end.i42.pre.i = load ptr, ptr %.fca.1.gep.i2, align 8
  %.pre.i71 = ptrtoint ptr %end.i42.pre.i to i64
  br label %archx_region_alloc.exit39.i

archx_region_alloc.exit39.i:                      ; preds = %fallback.i37.i, %fast.i34.i
  %end_i.i44.pre-phi.i = phi i64 [ %end_i.i31.i, %fast.i34.i ], [ %.pre.i71, %fallback.i37.i ]
  %cur.i41.i = phi ptr [ %next.i35.i, %fast.i34.i ], [ %cur.i41.pre.i, %fallback.i37.i ]
  %common.ret.op.i36.i = phi ptr [ %cur.i28.i, %fast.i34.i ], [ %res.i38.i, %fallback.i37.i ]
  %common.ret.op.i36.i214 = ptrtoint ptr %common.ret.op.i36.i to i64
  tail call void @llvm.memset.p0.i64(ptr noundef nonnull align 16 dereferenceable(512) %common.ret.op.i36.i, i8 0, i64 512, i1 false)
  %cur_i.i43.i = ptrtoint ptr %cur.i41.i to i64
  %rem.i45.i = sub i64 %end_i.i44.pre-phi.i, %cur_i.i43.i
  %fits.not.i46.i = icmp slt i64 %rem.i45.i, 512
  br i1 %fits.not.i46.i, label %fallback.i50.i, label %fast.i47.i

fast.i47.i:                                       ; preds = %archx_region_alloc.exit39.i
  %next.i48.i = getelementptr inbounds i8, ptr %cur.i41.i, i64 512
  store ptr %next.i48.i, ptr %frame.region.6.i1, align 8
  br label %archx_region_alloc.exit52.i

fallback.i50.i:                                   ; preds = %archx_region_alloc.exit39.i
  %res.i51.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %frame.region.6.i1, i64 512)
  %cur.i54.pre.i = load ptr, ptr %frame.region.6.i1, align 8
  %end.i55.pre.i = load ptr, ptr %.fca.1.gep.i2, align 8
  %.pre132.i = ptrtoint ptr %end.i55.pre.i to i64
  br label %archx_region_alloc.exit52.i

archx_region_alloc.exit52.i:                      ; preds = %fallback.i50.i, %fast.i47.i
  %end_i.i57.pre-phi.i = phi i64 [ %end_i.i44.pre-phi.i, %fast.i47.i ], [ %.pre132.i, %fallback.i50.i ]
  %cur.i54.i = phi ptr [ %next.i48.i, %fast.i47.i ], [ %cur.i54.pre.i, %fallback.i50.i ]
  %common.ret.op.i49.i = phi ptr [ %cur.i41.i, %fast.i47.i ], [ %res.i51.i, %fallback.i50.i ]
  %common.ret.op.i49.i211 = ptrtoint ptr %common.ret.op.i49.i to i64
  tail call void @llvm.memset.p0.i64(ptr noundef nonnull align 16 dereferenceable(512) %common.ret.op.i49.i, i8 0, i64 512, i1 false)
  %cur_i.i56.i = ptrtoint ptr %cur.i54.i to i64
  %rem.i58.i = sub i64 %end_i.i57.pre-phi.i, %cur_i.i56.i
  %fits.not.i59.i = icmp slt i64 %rem.i58.i, 512
  br i1 %fits.not.i59.i, label %fallback.i63.i, label %fast.i60.i

fast.i60.i:                                       ; preds = %archx_region_alloc.exit52.i
  %next.i61.i = getelementptr inbounds i8, ptr %cur.i54.i, i64 512
  store ptr %next.i61.i, ptr %frame.region.6.i1, align 8
  br label %archx_region_alloc.exit65.i

fallback.i63.i:                                   ; preds = %archx_region_alloc.exit52.i
  %res.i64.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %frame.region.6.i1, i64 512)
  %cur.i67.pre.i = load ptr, ptr %frame.region.6.i1, align 8
  %end.i68.pre.i = load ptr, ptr %.fca.1.gep.i2, align 8
  %.pre133.i = ptrtoint ptr %end.i68.pre.i to i64
  br label %archx_region_alloc.exit65.i

archx_region_alloc.exit65.i:                      ; preds = %fallback.i63.i, %fast.i60.i
  %end_i.i70.pre-phi.i = phi i64 [ %end_i.i57.pre-phi.i, %fast.i60.i ], [ %.pre133.i, %fallback.i63.i ]
  %cur.i67.i = phi ptr [ %next.i61.i, %fast.i60.i ], [ %cur.i67.pre.i, %fallback.i63.i ]
  %common.ret.op.i62.i = phi ptr [ %cur.i54.i, %fast.i60.i ], [ %res.i64.i, %fallback.i63.i ]
  %common.ret.op.i62.i208 = ptrtoint ptr %common.ret.op.i62.i to i64
  tail call void @llvm.memset.p0.i64(ptr noundef nonnull align 16 dereferenceable(512) %common.ret.op.i62.i, i8 0, i64 512, i1 false)
  %cur_i.i69.i = ptrtoint ptr %cur.i67.i to i64
  %rem.i71.i = sub i64 %end_i.i70.pre-phi.i, %cur_i.i69.i
  %fits.not.i72.i = icmp slt i64 %rem.i71.i, 512
  br i1 %fits.not.i72.i, label %fallback.i76.i, label %fast.i73.i

fast.i73.i:                                       ; preds = %archx_region_alloc.exit65.i
  %next.i74.i = getelementptr inbounds i8, ptr %cur.i67.i, i64 512
  store ptr %next.i74.i, ptr %frame.region.6.i1, align 8
  br label %archx_region_alloc.exit78.i

fallback.i76.i:                                   ; preds = %archx_region_alloc.exit65.i
  %res.i77.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %frame.region.6.i1, i64 512)
  %cur.i80.pre.i = load ptr, ptr %frame.region.6.i1, align 8
  %end.i81.pre.i = load ptr, ptr %.fca.1.gep.i2, align 8
  %.pre134.i = ptrtoint ptr %end.i81.pre.i to i64
  br label %archx_region_alloc.exit78.i

archx_region_alloc.exit78.i:                      ; preds = %fallback.i76.i, %fast.i73.i
  %end_i.i83.pre-phi.i = phi i64 [ %end_i.i70.pre-phi.i, %fast.i73.i ], [ %.pre134.i, %fallback.i76.i ]
  %cur.i80.i = phi ptr [ %next.i74.i, %fast.i73.i ], [ %cur.i80.pre.i, %fallback.i76.i ]
  %common.ret.op.i75.i = phi ptr [ %cur.i67.i, %fast.i73.i ], [ %res.i77.i, %fallback.i76.i ]
  %common.ret.op.i75.i205 = ptrtoint ptr %common.ret.op.i75.i to i64
  tail call void @llvm.memset.p0.i64(ptr noundef nonnull align 16 dereferenceable(512) %common.ret.op.i75.i, i8 0, i64 512, i1 false)
  %cur_i.i82.i = ptrtoint ptr %cur.i80.i to i64
  %rem.i84.i = sub i64 %end_i.i83.pre-phi.i, %cur_i.i82.i
  %fits.not.i85.i = icmp slt i64 %rem.i84.i, 512
  br i1 %fits.not.i85.i, label %fallback.i89.i, label %fast.i86.i

fast.i86.i:                                       ; preds = %archx_region_alloc.exit78.i
  %next.i87.i = getelementptr inbounds i8, ptr %cur.i80.i, i64 512
  store ptr %next.i87.i, ptr %frame.region.6.i1, align 8
  br label %archx_region_alloc.exit91.i

fallback.i89.i:                                   ; preds = %archx_region_alloc.exit78.i
  %res.i90.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %frame.region.6.i1, i64 512)
  %cur.i93.pre.i = load ptr, ptr %frame.region.6.i1, align 8
  %end.i94.pre.i = load ptr, ptr %.fca.1.gep.i2, align 8
  %.pre135.i = ptrtoint ptr %end.i94.pre.i to i64
  br label %archx_region_alloc.exit91.i

archx_region_alloc.exit91.i:                      ; preds = %fallback.i89.i, %fast.i86.i
  %end_i.i96.pre-phi.i = phi i64 [ %end_i.i83.pre-phi.i, %fast.i86.i ], [ %.pre135.i, %fallback.i89.i ]
  %cur.i93.i = phi ptr [ %next.i87.i, %fast.i86.i ], [ %cur.i93.pre.i, %fallback.i89.i ]
  %common.ret.op.i88.i = phi ptr [ %cur.i80.i, %fast.i86.i ], [ %res.i90.i, %fallback.i89.i ]
  %common.ret.op.i88.i202 = ptrtoint ptr %common.ret.op.i88.i to i64
  tail call void @llvm.memset.p0.i64(ptr noundef nonnull align 16 dereferenceable(512) %common.ret.op.i88.i, i8 0, i64 512, i1 false)
  %cur_i.i95.i = ptrtoint ptr %cur.i93.i to i64
  %rem.i97.i = sub i64 %end_i.i96.pre-phi.i, %cur_i.i95.i
  %fits.not.i98.i = icmp slt i64 %rem.i97.i, 512
  br i1 %fits.not.i98.i, label %fallback.i102.i, label %fast.i99.i

fast.i99.i:                                       ; preds = %archx_region_alloc.exit91.i
  %next.i100.i = getelementptr inbounds i8, ptr %cur.i93.i, i64 512
  store ptr %next.i100.i, ptr %frame.region.6.i1, align 8
  br label %archx_region_alloc.exit104.i

fallback.i102.i:                                  ; preds = %archx_region_alloc.exit91.i
  %res.i103.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %frame.region.6.i1, i64 512)
  br label %archx_region_alloc.exit104.i

archx_region_alloc.exit104.i:                     ; preds = %fallback.i102.i, %fast.i99.i
  %common.ret.op.i101.i = phi ptr [ %cur.i93.i, %fast.i99.i ], [ %res.i103.i, %fallback.i102.i ]
  tail call void @llvm.memset.p0.i64(ptr noundef nonnull align 16 dereferenceable(512) %common.ret.op.i101.i, i8 0, i64 512, i1 false)
  %common.ret.op.i101.i199 = ptrtoint ptr %common.ret.op.i101.i to i64
  %63 = sub i64 %common.ret.op.i101.i199, %res.i.i4200
  %diff.check201 = icmp ult i64 %63, 16
  %64 = sub i64 %common.ret.op.i88.i202, %res.i.i4200
  %diff.check203 = icmp ult i64 %64, 16
  %conflict.rdx204 = or i1 %diff.check201, %diff.check203
  %65 = sub i64 %common.ret.op.i75.i205, %res.i.i4200
  %diff.check206 = icmp ult i64 %65, 16
  %conflict.rdx207 = or i1 %conflict.rdx204, %diff.check206
  %66 = sub i64 %common.ret.op.i62.i208, %res.i.i4200
  %diff.check209 = icmp ult i64 %66, 16
  %conflict.rdx210 = or i1 %conflict.rdx207, %diff.check209
  %67 = sub i64 %common.ret.op.i49.i211, %res.i.i4200
  %diff.check212 = icmp ult i64 %67, 16
  %conflict.rdx213 = or i1 %conflict.rdx210, %diff.check212
  %68 = sub i64 %common.ret.op.i36.i214, %res.i.i4200
  %diff.check215 = icmp ult i64 %68, 16
  %conflict.rdx216 = or i1 %conflict.rdx213, %diff.check215
  %69 = sub i64 %common.ret.op.i49.i211, %common.ret.op.i36.i214
  %diff.check217 = icmp ult i64 %69, 16
  %conflict.rdx218 = or i1 %conflict.rdx216, %diff.check217
  %70 = sub i64 %common.ret.op.i62.i208, %common.ret.op.i36.i214
  %diff.check219 = icmp ult i64 %70, 16
  %conflict.rdx220 = or i1 %conflict.rdx218, %diff.check219
  %71 = sub i64 %common.ret.op.i75.i205, %common.ret.op.i36.i214
  %diff.check221 = icmp ult i64 %71, 16
  %conflict.rdx222 = or i1 %conflict.rdx220, %diff.check221
  %72 = sub i64 %common.ret.op.i88.i202, %common.ret.op.i36.i214
  %diff.check223 = icmp ult i64 %72, 16
  %conflict.rdx224 = or i1 %conflict.rdx222, %diff.check223
  %73 = sub i64 %common.ret.op.i101.i199, %common.ret.op.i36.i214
  %diff.check225 = icmp ult i64 %73, 16
  %conflict.rdx226 = or i1 %conflict.rdx224, %diff.check225
  %74 = sub i64 %common.ret.op.i62.i208, %common.ret.op.i49.i211
  %diff.check227 = icmp ult i64 %74, 16
  %conflict.rdx228 = or i1 %conflict.rdx226, %diff.check227
  %75 = sub i64 %common.ret.op.i75.i205, %common.ret.op.i49.i211
  %diff.check229 = icmp ult i64 %75, 16
  %conflict.rdx230 = or i1 %conflict.rdx228, %diff.check229
  %76 = sub i64 %common.ret.op.i88.i202, %common.ret.op.i49.i211
  %diff.check231 = icmp ult i64 %76, 16
  %conflict.rdx232 = or i1 %conflict.rdx230, %diff.check231
  %77 = sub i64 %common.ret.op.i101.i199, %common.ret.op.i49.i211
  %diff.check233 = icmp ult i64 %77, 16
  %conflict.rdx234 = or i1 %conflict.rdx232, %diff.check233
  %78 = sub i64 %common.ret.op.i75.i205, %common.ret.op.i62.i208
  %diff.check235 = icmp ult i64 %78, 16
  %conflict.rdx236 = or i1 %conflict.rdx234, %diff.check235
  %79 = sub i64 %common.ret.op.i88.i202, %common.ret.op.i62.i208
  %diff.check237 = icmp ult i64 %79, 16
  %conflict.rdx238 = or i1 %conflict.rdx236, %diff.check237
  %80 = sub i64 %common.ret.op.i101.i199, %common.ret.op.i62.i208
  %diff.check239 = icmp ult i64 %80, 16
  %conflict.rdx240 = or i1 %conflict.rdx238, %diff.check239
  %81 = sub i64 %common.ret.op.i88.i202, %common.ret.op.i75.i205
  %diff.check241 = icmp ult i64 %81, 16
  %conflict.rdx242 = or i1 %conflict.rdx240, %diff.check241
  %82 = sub i64 %common.ret.op.i101.i199, %common.ret.op.i75.i205
  %diff.check243 = icmp ult i64 %82, 16
  %conflict.rdx244 = or i1 %conflict.rdx242, %diff.check243
  %83 = sub i64 %common.ret.op.i101.i199, %common.ret.op.i88.i202
  %diff.check245 = icmp ult i64 %83, 16
  %conflict.rdx246 = or i1 %conflict.rdx244, %diff.check245
  br i1 %conflict.rdx246, label %overflow.ok.7.i5, label %vector.body251

vector.body251:                                   ; preds = %archx_region_alloc.exit104.i, %vector.body251
  %index252 = phi i64 [ %index.next255, %vector.body251 ], [ 0, %archx_region_alloc.exit104.i ]
  %vec.ind253 = phi <2 x i64> [ %vec.ind.next254, %vector.body251 ], [ <i64 0, i64 1>, %archx_region_alloc.exit104.i ]
  %84 = add nuw nsw <2 x i64> %vec.ind253, <i64 1, i64 1>
  %85 = sitofp <2 x i64> %84 to <2 x double>
  %86 = getelementptr inbounds double, ptr %res.i.i4, i64 %index252
  %87 = fmul <2 x double> %85, <double 1.000000e-01, double 1.000000e-01>
  store <2 x double> %87, ptr %86, align 16
  %88 = getelementptr inbounds double, ptr %common.ret.op.i36.i, i64 %index252
  %89 = fmul <2 x double> %85, <double -7.000000e-02, double -7.000000e-02>
  store <2 x double> %89, ptr %88, align 8
  %90 = getelementptr inbounds double, ptr %common.ret.op.i49.i, i64 %index252
  %91 = fmul <2 x double> %85, <double 3.000000e-02, double 3.000000e-02>
  store <2 x double> %91, ptr %90, align 8
  %92 = getelementptr inbounds double, ptr %common.ret.op.i62.i, i64 %index252
  store <2 x double> zeroinitializer, ptr %92, align 8
  %93 = getelementptr inbounds double, ptr %common.ret.op.i75.i, i64 %index252
  store <2 x double> zeroinitializer, ptr %93, align 8
  %94 = getelementptr inbounds double, ptr %common.ret.op.i88.i, i64 %index252
  store <2 x double> zeroinitializer, ptr %94, align 8
  %95 = getelementptr inbounds double, ptr %common.ret.op.i101.i, i64 %index252
  %96 = fmul <2 x double> %85, <double 1.000000e-02, double 1.000000e-02>
  %97 = fadd <2 x double> %96, <double 5.000000e-01, double 5.000000e-01>
  store <2 x double> %97, ptr %95, align 8
  %index.next255 = add nuw i64 %index252, 2
  %vec.ind.next254 = add <2 x i64> %vec.ind253, <i64 2, i64 2>
  %98 = icmp eq i64 %index.next255, 64
  br i1 %98, label %for.cond.12.preheader.i17.preheader, label %vector.body251, !llvm.loop !133

overflow.ok.7.i5:                                 ; preds = %archx_region_alloc.exit104.i, %overflow.ok.7.i5
  %for.i.39.0107.i = phi i64 [ %t44.i6, %overflow.ok.7.i5 ], [ 0, %archx_region_alloc.exit104.i ]
  %t44.i6 = add nuw nsw i64 %for.i.39.0107.i, 1
  %t47.i7 = sitofp i64 %t44.i6 to double
  %t49.i8 = getelementptr inbounds double, ptr %res.i.i4, i64 %for.i.39.0107.i
  %t50.i9 = fmul double %t47.i7, 1.000000e-01
  store double %t50.i9, ptr %t49.i8, align 8
  %t52.i10 = getelementptr inbounds double, ptr %common.ret.op.i36.i, i64 %for.i.39.0107.i
  %t54.i = fmul double %t47.i7, -7.000000e-02
  store double %t54.i, ptr %t52.i10, align 8
  %t56.i11 = getelementptr inbounds double, ptr %common.ret.op.i49.i, i64 %for.i.39.0107.i
  %t57.i = fmul double %t47.i7, 3.000000e-02
  store double %t57.i, ptr %t56.i11, align 8
  %t59.i = getelementptr inbounds double, ptr %common.ret.op.i62.i, i64 %for.i.39.0107.i
  store double 0.000000e+00, ptr %t59.i, align 8
  %t61.i = getelementptr inbounds double, ptr %common.ret.op.i75.i, i64 %for.i.39.0107.i
  store double 0.000000e+00, ptr %t61.i, align 8
  %t63.i12 = getelementptr inbounds double, ptr %common.ret.op.i88.i, i64 %for.i.39.0107.i
  store double 0.000000e+00, ptr %t63.i12, align 8
  %t65.i13 = getelementptr inbounds double, ptr %common.ret.op.i101.i, i64 %for.i.39.0107.i
  %t66.i14 = fmul double %t47.i7, 1.000000e-02
  %t67.i15 = fadd double %t66.i14, 5.000000e-01
  store double %t67.i15, ptr %t65.i13, align 8
  %exitcond.not.i16 = icmp eq i64 %t44.i6, 64
  br i1 %exitcond.not.i16, label %for.cond.12.preheader.i17.preheader, label %overflow.ok.7.i5, !llvm.loop !134

for.cond.12.preheader.i17.preheader:              ; preds = %vector.body251, %overflow.ok.7.i5
  %scevgep257 = getelementptr i8, ptr %res.i.i4, i64 512
  %scevgep258 = getelementptr i8, ptr %common.ret.op.i36.i, i64 512
  %scevgep259 = getelementptr i8, ptr %common.ret.op.i49.i, i64 512
  %scevgep260 = getelementptr i8, ptr %common.ret.op.i62.i, i64 512
  %scevgep261 = getelementptr i8, ptr %common.ret.op.i75.i, i64 512
  %scevgep262 = getelementptr i8, ptr %common.ret.op.i88.i, i64 512
  %bound0263 = icmp ult ptr %res.i.i4, %scevgep258
  %bound1264 = icmp ult ptr %common.ret.op.i36.i, %scevgep257
  %found.conflict265 = and i1 %bound0263, %bound1264
  %bound0266 = icmp ult ptr %res.i.i4, %scevgep259
  %bound1267 = icmp ult ptr %common.ret.op.i49.i, %scevgep257
  %found.conflict268 = and i1 %bound0266, %bound1267
  %conflict.rdx269 = or i1 %found.conflict265, %found.conflict268
  %bound0270 = icmp ult ptr %res.i.i4, %scevgep260
  %bound1271 = icmp ult ptr %common.ret.op.i62.i, %scevgep257
  %found.conflict272 = and i1 %bound0270, %bound1271
  %conflict.rdx273 = or i1 %conflict.rdx269, %found.conflict272
  %bound0274 = icmp ult ptr %res.i.i4, %scevgep261
  %bound1275 = icmp ult ptr %common.ret.op.i75.i, %scevgep257
  %found.conflict276 = and i1 %bound0274, %bound1275
  %conflict.rdx277 = or i1 %conflict.rdx273, %found.conflict276
  %bound0278 = icmp ult ptr %res.i.i4, %scevgep262
  %bound1279 = icmp ult ptr %common.ret.op.i88.i, %scevgep257
  %found.conflict280 = and i1 %bound0278, %bound1279
  %conflict.rdx281 = or i1 %conflict.rdx277, %found.conflict280
  %bound0282 = icmp ult ptr %common.ret.op.i36.i, %scevgep259
  %bound1283 = icmp ult ptr %common.ret.op.i49.i, %scevgep258
  %found.conflict284 = and i1 %bound0282, %bound1283
  %conflict.rdx285 = or i1 %conflict.rdx281, %found.conflict284
  %bound0286 = icmp ult ptr %common.ret.op.i36.i, %scevgep260
  %bound1287 = icmp ult ptr %common.ret.op.i62.i, %scevgep258
  %found.conflict288 = and i1 %bound0286, %bound1287
  %conflict.rdx289 = or i1 %conflict.rdx285, %found.conflict288
  %bound0290 = icmp ult ptr %common.ret.op.i36.i, %scevgep261
  %bound1291 = icmp ult ptr %common.ret.op.i75.i, %scevgep258
  %found.conflict292 = and i1 %bound0290, %bound1291
  %conflict.rdx293 = or i1 %conflict.rdx289, %found.conflict292
  %bound0294 = icmp ult ptr %common.ret.op.i36.i, %scevgep262
  %bound1295 = icmp ult ptr %common.ret.op.i88.i, %scevgep258
  %found.conflict296 = and i1 %bound0294, %bound1295
  %conflict.rdx297 = or i1 %conflict.rdx293, %found.conflict296
  %bound0298 = icmp ult ptr %common.ret.op.i49.i, %scevgep260
  %bound1299 = icmp ult ptr %common.ret.op.i62.i, %scevgep259
  %found.conflict300 = and i1 %bound0298, %bound1299
  %conflict.rdx301 = or i1 %conflict.rdx297, %found.conflict300
  %bound0302 = icmp ult ptr %common.ret.op.i49.i, %scevgep261
  %bound1303 = icmp ult ptr %common.ret.op.i75.i, %scevgep259
  %found.conflict304 = and i1 %bound0302, %bound1303
  %conflict.rdx305 = or i1 %conflict.rdx301, %found.conflict304
  %bound0306 = icmp ult ptr %common.ret.op.i49.i, %scevgep262
  %bound1307 = icmp ult ptr %common.ret.op.i88.i, %scevgep259
  %found.conflict308 = and i1 %bound0306, %bound1307
  %conflict.rdx309 = or i1 %conflict.rdx305, %found.conflict308
  br label %for.cond.12.preheader.i17

for.cond.12.preheader.i17:                        ; preds = %for.cond.12.preheader.i17.preheader, %for.step.10.i59
  %for._s.70.0114.i = phi i64 [ %t178.i60, %for.step.10.i59 ], [ 0, %for.cond.12.preheader.i17.preheader ]
  br label %for.body.13.i18

for.body.13.i18:                                  ; preds = %for.end.19.i42, %for.cond.12.preheader.i17
  %for.i.74.0112.i = phi i64 [ 0, %for.cond.12.preheader.i17 ], [ %t146.i, %for.end.19.i42 ]
  %t79.i19 = getelementptr inbounds double, ptr %res.i.i4, i64 %for.i.74.0112.i
  %t80.i20 = load double, ptr %t79.i19, align 8
  %t82.i21 = getelementptr inbounds double, ptr %common.ret.op.i36.i, i64 %for.i.74.0112.i
  %t83.i22 = load double, ptr %t82.i21, align 8
  %t85.i23 = getelementptr inbounds double, ptr %common.ret.op.i49.i, i64 %for.i.74.0112.i
  %t86.i24 = load double, ptr %t85.i23, align 8
  %99 = insertelement <2 x double> poison, double %t86.i24, i64 0
  %100 = insertelement <2 x double> %99, double %t83.i22, i64 1
  br label %for.body.17.i25

for.body.17.i25:                                  ; preds = %for.body.17.i25, %for.body.13.i18
  %for.j.90.0111.i = phi i64 [ 0, %for.body.13.i18 ], [ %t129.i, %for.body.17.i25 ]
  %var.dvx.87.0108.i = phi double [ 0.000000e+00, %for.body.13.i18 ], [ %t121.i, %for.body.17.i25 ]
  %101 = phi <2 x double> [ zeroinitializer, %for.body.13.i18 ], [ %111, %for.body.17.i25 ]
  %t95.i = getelementptr inbounds double, ptr %res.i.i4, i64 %for.j.90.0111.i
  %t96.i26 = load double, ptr %t95.i, align 8
  %t97.i27 = fsub double %t96.i26, %t80.i20
  %t99.i28 = getelementptr inbounds double, ptr %common.ret.op.i36.i, i64 %for.j.90.0111.i
  %t100.i = load double, ptr %t99.i28, align 8
  %t103.i30 = getelementptr inbounds double, ptr %common.ret.op.i49.i, i64 %for.j.90.0111.i
  %t104.i31 = load double, ptr %t103.i30, align 8
  %t106.i32 = fmul double %t97.i27, %t97.i27
  %t113.i = getelementptr inbounds double, ptr %common.ret.op.i101.i, i64 %for.j.90.0111.i
  %t114.i = load double, ptr %t113.i, align 8
  %t115.i36 = fmul double %t114.i, 5.000000e-03
  %102 = insertelement <2 x double> poison, double %t104.i31, i64 0
  %103 = insertelement <2 x double> %102, double %t100.i, i64 1
  %104 = fsub <2 x double> %103, %100
  %105 = fmul <2 x double> %104, %104
  %106 = extractelement <2 x double> %105, i64 1
  %t108.i34 = fadd double %t106.i32, %106
  %107 = extractelement <2 x double> %105, i64 0
  %t110.i = fadd double %t108.i34, %107
  %t111.i = fadd double %t110.i, 5.000000e-02
  %t116.i37 = tail call double @llvm.sqrt.f64(double %t111.i)
  %t117.i38 = fmul double %t111.i, %t116.i37
  %t118.i = fdiv double %t115.i36, %t117.i38
  %t120.i39 = fmul double %t97.i27, %t118.i
  %t121.i = fadd double %var.dvx.87.0108.i, %t120.i39
  %108 = insertelement <2 x double> poison, double %t118.i, i64 0
  %109 = shufflevector <2 x double> %108, <2 x double> poison, <2 x i32> zeroinitializer
  %110 = fmul <2 x double> %104, %109
  %111 = fadd <2 x double> %101, %110
  %t129.i = add nuw nsw i64 %for.j.90.0111.i, 1
  %exitcond117.not.i = icmp eq i64 %t129.i, 64
  br i1 %exitcond117.not.i, label %for.end.19.i42, label %for.body.17.i25

for.end.19.i42:                                   ; preds = %for.body.17.i25
  %t131.i43 = getelementptr inbounds double, ptr %common.ret.op.i62.i, i64 %for.i.74.0112.i
  %t132.i44 = load double, ptr %t131.i43, align 8
  %t134.i = fadd double %t121.i, %t132.i44
  store double %t134.i, ptr %t131.i43, align 8
  %t136.i = getelementptr inbounds double, ptr %common.ret.op.i75.i, i64 %for.i.74.0112.i
  %t137.i45 = load double, ptr %t136.i, align 8
  %112 = extractelement <2 x double> %111, i64 1
  %t139.i = fadd double %112, %t137.i45
  store double %t139.i, ptr %t136.i, align 8
  %t141.i = getelementptr inbounds double, ptr %common.ret.op.i88.i, i64 %for.i.74.0112.i
  %t142.i = load double, ptr %t141.i, align 8
  %113 = extractelement <2 x double> %111, i64 0
  %t144.i = fadd double %113, %t142.i
  store double %t144.i, ptr %t141.i, align 8
  %t146.i = add nuw nsw i64 %for.i.74.0112.i, 1
  %exitcond118.not.i = icmp eq i64 %t146.i, 64
  br i1 %exitcond118.not.i, label %vector.memcheck256, label %for.body.13.i18

vector.memcheck256:                               ; preds = %for.end.19.i42
  br i1 %conflict.rdx309, label %for.body.21.i, label %vector.body314

vector.body314:                                   ; preds = %vector.memcheck256, %vector.body314
  %index315 = phi i64 [ %index.next322, %vector.body314 ], [ 0, %vector.memcheck256 ]
  %114 = getelementptr inbounds double, ptr %res.i.i4, i64 %index315
  %wide.load316 = load <2 x double>, ptr %114, align 16, !alias.scope !135, !noalias !138
  %115 = getelementptr inbounds double, ptr %common.ret.op.i62.i, i64 %index315
  %wide.load317 = load <2 x double>, ptr %115, align 8, !alias.scope !144
  %116 = fmul <2 x double> %wide.load317, <double 5.000000e-03, double 5.000000e-03>
  %117 = fadd <2 x double> %wide.load316, %116
  store <2 x double> %117, ptr %114, align 16, !alias.scope !135, !noalias !138
  %118 = getelementptr inbounds double, ptr %common.ret.op.i36.i, i64 %index315
  %wide.load318 = load <2 x double>, ptr %118, align 8, !alias.scope !145, !noalias !146
  %119 = getelementptr inbounds double, ptr %common.ret.op.i75.i, i64 %index315
  %wide.load319 = load <2 x double>, ptr %119, align 8, !alias.scope !147
  %120 = fmul <2 x double> %wide.load319, <double 5.000000e-03, double 5.000000e-03>
  %121 = fadd <2 x double> %wide.load318, %120
  store <2 x double> %121, ptr %118, align 8, !alias.scope !145, !noalias !146
  %122 = getelementptr inbounds double, ptr %common.ret.op.i49.i, i64 %index315
  %wide.load320 = load <2 x double>, ptr %122, align 8, !alias.scope !148, !noalias !149
  %123 = getelementptr inbounds double, ptr %common.ret.op.i88.i, i64 %index315
  %wide.load321 = load <2 x double>, ptr %123, align 8, !alias.scope !150
  %124 = fmul <2 x double> %wide.load321, <double 5.000000e-03, double 5.000000e-03>
  %125 = fadd <2 x double> %wide.load320, %124
  store <2 x double> %125, ptr %122, align 8, !alias.scope !148, !noalias !149
  %index.next322 = add nuw i64 %index315, 2
  %126 = icmp eq i64 %index.next322, 64
  br i1 %126, label %for.step.10.i59, label %vector.body314, !llvm.loop !151

for.body.21.i:                                    ; preds = %vector.memcheck256, %for.body.21.i
  %for.i.147.0113.i = phi i64 [ %t176.i58, %for.body.21.i ], [ 0, %vector.memcheck256 ]
  %t152.i = getelementptr inbounds double, ptr %res.i.i4, i64 %for.i.147.0113.i
  %t153.i = load double, ptr %t152.i, align 8
  %t155.i46 = getelementptr inbounds double, ptr %common.ret.op.i62.i, i64 %for.i.147.0113.i
  %t156.i = load double, ptr %t155.i46, align 8
  %t157.i47 = fmul double %t156.i, 5.000000e-03
  %t158.i48 = fadd double %t153.i, %t157.i47
  store double %t158.i48, ptr %t152.i, align 8
  %t160.i49 = getelementptr inbounds double, ptr %common.ret.op.i36.i, i64 %for.i.147.0113.i
  %t161.i50 = load double, ptr %t160.i49, align 8
  %t163.i51 = getelementptr inbounds double, ptr %common.ret.op.i75.i, i64 %for.i.147.0113.i
  %t164.i52 = load double, ptr %t163.i51, align 8
  %t165.i = fmul double %t164.i52, 5.000000e-03
  %t166.i = fadd double %t161.i50, %t165.i
  store double %t166.i, ptr %t160.i49, align 8
  %t168.i = getelementptr inbounds double, ptr %common.ret.op.i49.i, i64 %for.i.147.0113.i
  %t169.i53 = load double, ptr %t168.i, align 8
  %t171.i54 = getelementptr inbounds double, ptr %common.ret.op.i88.i, i64 %for.i.147.0113.i
  %t172.i55 = load double, ptr %t171.i54, align 8
  %t173.i56 = fmul double %t172.i55, 5.000000e-03
  %t174.i57 = fadd double %t169.i53, %t173.i56
  store double %t174.i57, ptr %t168.i, align 8
  %t176.i58 = add nuw nsw i64 %for.i.147.0113.i, 1
  %exitcond119.not.i = icmp eq i64 %t176.i58, 64
  br i1 %exitcond119.not.i, label %for.step.10.i59, label %for.body.21.i, !llvm.loop !152

for.step.10.i59:                                  ; preds = %vector.body314, %for.body.21.i
  %t178.i60 = add nuw nsw i64 %for._s.70.0114.i, 1
  %exitcond120.not.i = icmp eq i64 %t178.i60, 2000
  br i1 %exitcond120.not.i, label %for.body.25.i, label %for.cond.12.preheader.i17

for.body.25.i:                                    ; preds = %for.step.10.i59, %for.body.25.i
  %for.i.180.0116.i = phi i64 [ %t210.i.1, %for.body.25.i ], [ 0, %for.step.10.i59 ]
  %var.ke.179.0115.i = phi double [ %t208.i.1, %for.body.25.i ], [ 0.000000e+00, %for.step.10.i59 ]
  %t195.i = getelementptr inbounds double, ptr %common.ret.op.i62.i, i64 %for.i.180.0116.i
  %t196.i = load double, ptr %t195.i, align 8
  %t198.i = getelementptr inbounds double, ptr %common.ret.op.i75.i, i64 %for.i.180.0116.i
  %t199.i = load double, ptr %t198.i, align 8
  %t201.i = getelementptr inbounds double, ptr %common.ret.op.i88.i, i64 %for.i.180.0116.i
  %t202.i = load double, ptr %t201.i, align 8
  %t204.i = getelementptr inbounds double, ptr %common.ret.op.i101.i, i64 %for.i.180.0116.i
  %t205.i = load double, ptr %t204.i, align 8
  %t1.i.i61 = fmul double %t205.i, 5.000000e-01
  %t4.i.i62 = fmul double %t196.i, %t196.i
  %t7.i.i63 = fmul double %t199.i, %t199.i
  %t8.i.i64 = fadd double %t4.i.i62, %t7.i.i63
  %t11.i.i65 = fmul double %t202.i, %t202.i
  %t12.i.i66 = fadd double %t11.i.i65, %t8.i.i64
  %t13.i.i67 = fmul double %t1.i.i61, %t12.i.i66
  %t208.i = fadd double %var.ke.179.0115.i, %t13.i.i67
  %t210.i = or disjoint i64 %for.i.180.0116.i, 1
  %t195.i.1 = getelementptr inbounds double, ptr %common.ret.op.i62.i, i64 %t210.i
  %t196.i.1 = load double, ptr %t195.i.1, align 8
  %t198.i.1 = getelementptr inbounds double, ptr %common.ret.op.i75.i, i64 %t210.i
  %t199.i.1 = load double, ptr %t198.i.1, align 8
  %t201.i.1 = getelementptr inbounds double, ptr %common.ret.op.i88.i, i64 %t210.i
  %t202.i.1 = load double, ptr %t201.i.1, align 8
  %t204.i.1 = getelementptr inbounds double, ptr %common.ret.op.i101.i, i64 %t210.i
  %t205.i.1 = load double, ptr %t204.i.1, align 8
  %t1.i.i61.1 = fmul double %t205.i.1, 5.000000e-01
  %t4.i.i62.1 = fmul double %t196.i.1, %t196.i.1
  %t7.i.i63.1 = fmul double %t199.i.1, %t199.i.1
  %t8.i.i64.1 = fadd double %t4.i.i62.1, %t7.i.i63.1
  %t11.i.i65.1 = fmul double %t202.i.1, %t202.i.1
  %t12.i.i66.1 = fadd double %t11.i.i65.1, %t8.i.i64.1
  %t13.i.i67.1 = fmul double %t1.i.i61.1, %t12.i.i66.1
  %t208.i.1 = fadd double %t208.i, %t13.i.i67.1
  %t210.i.1 = add nuw nsw i64 %for.i.180.0116.i, 2
  %exitcond121.not.i.1 = icmp eq i64 %t210.i.1, 64
  br i1 %exitcond121.not.i.1, label %for.end.27.i, label %for.body.25.i

for.end.27.i:                                     ; preds = %for.body.25.i
  %t212.i = fmul double %t208.i.1, 1.000000e+04
  %t213.i = fcmp uno double %t212.i, 0.000000e+00
  br i1 %t213.i, label %ftoi.nan.28.i, label %ftoi.range.29.i

ftoi.nan.28.i:                                    ; preds = %for.end.27.i
  tail call fastcc void @archx_int_overflow_fail()
  unreachable

ftoi.range.29.i:                                  ; preds = %for.end.27.i
  %t214.i = fcmp oge double %t212.i, 0x43E0000000000000
  %t215.i = fcmp olt double %t212.i, 0xC3E0000000000000
  %t216.i = or i1 %t214.i, %t215.i
  br i1 %t216.i, label %ftoi.ovf.30.i, label %ftoi.ok.31.i

ftoi.ovf.30.i:                                    ; preds = %ftoi.range.29.i
  tail call fastcc void @archx_int_overflow_fail()
  unreachable

ftoi.ok.31.i:                                     ; preds = %ftoi.range.29.i
  %t219.i = load ptr, ptr %.fca.2.gep.i3, align 8
  %empty.i.i68 = icmp eq ptr %t219.i, null
  br i1 %empty.i.i68, label %archx_fn_11_nbody_float_14_pairwise_nbody.exit, label %loop.i.i69

loop.i.i69:                                       ; preds = %ftoi.ok.31.i, %loop.i.i69
  %cur.i105.i = phi ptr [ %next.i106.i, %loop.i.i69 ], [ %t219.i, %ftoi.ok.31.i ]
  %next.i106.i = load ptr, ptr %cur.i105.i, align 8
  tail call void @free(ptr nonnull %cur.i105.i)
  %more.not.i.i70 = icmp eq ptr %next.i106.i, null
  br i1 %more.not.i.i70, label %archx_fn_11_nbody_float_14_pairwise_nbody.exit, label %loop.i.i69

archx_fn_11_nbody_float_14_pairwise_nbody.exit:   ; preds = %loop.i.i69, %ftoi.ok.31.i
  %t217.i = fptosi double %t212.i to i64
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %frame.region.6.i1)
  %t3 = tail call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.int, i64 %t217.i)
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

; Function Attrs: cold noreturn nounwind
declare void @exit(i32) local_unnamed_addr #2

; Function Attrs: mustprogress nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare double @llvm.sqrt.f64(double) #7

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.smax.i64(i64, i64) #8

; Function Attrs: nofree nounwind
declare noundef i32 @puts(ptr nocapture noundef readonly) local_unnamed_addr #3

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(i64 immarg, ptr nocapture) #9

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(i64 immarg, ptr nocapture) #9

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare <2 x double> @llvm.sqrt.v2f64(<2 x double>) #8

attributes #0 = { nounwind }
attributes #1 = { noinline nounwind }
attributes #2 = { cold noreturn nounwind }
attributes #3 = { nofree nounwind }
attributes #4 = { mustprogress nofree nounwind willreturn allockind("alloc,uninitialized") allocsize(0) memory(inaccessiblemem: readwrite) "alloc-family"="malloc" }
attributes #5 = { mustprogress nounwind willreturn allockind("free") memory(argmem: readwrite, inaccessiblemem: readwrite) "alloc-family"="malloc" }
attributes #6 = { mustprogress nocallback nofree nounwind willreturn memory(argmem: write) }
attributes #7 = { mustprogress nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #8 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #9 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }

!llvm.module.flags = !{!0, !1, !2, !3}
!archx.proofs = !{!4, !5, !6, !7, !8, !9, !10, !11, !12, !13, !14, !15, !16, !17, !18, !19, !20, !21, !22, !23, !24, !25, !26, !27, !28, !29, !30, !31, !32, !33, !34, !35, !36, !37, !38, !39, !40, !41, !42, !43, !44, !45, !46, !46, !47, !47, !48, !48, !49, !50, !51, !52, !53, !54, !55, !56, !57, !58, !59, !60, !61, !62, !63, !64, !65, !66, !67, !68, !69, !70, !71, !72, !73, !74, !75, !76, !77, !78, !79, !80, !81, !82, !83, !84, !85, !86, !87, !88, !89, !90, !91, !92, !93, !94, !95, !96, !97, !98, !99, !100, !101, !101, !102, !102, !103, !103, !104, !105, !106, !107, !108, !109}

!0 = !{i32 1, !"archx.dialect", !"native"}
!1 = !{i32 1, !"archx.directive_version", !"1"}
!2 = !{i32 1, !"archx.wrapping", !"false"}
!3 = !{i32 1, !"archx.safety_optouts", !"none"}
!4 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"%t3", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"19", !"detail", !"allocation element count is bounded by MAX_ARRAY_LEN (2^47) and constant element size 8 <= 24; product fits i64"}
!5 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"%t7", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"19", !"detail", !"escape analysis proved non-escaping SoA plane `float` does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free"}
!6 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"%t8", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"19", !"detail", !"fill count is validated by emit_repeat_count_check in [0, MAX_ARRAY_LEN] (2^47); count << 3 fits i64"}
!7 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"%t9", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"19", !"detail", !"allocation element count is bounded by MAX_ARRAY_LEN (2^47) and constant element size 8 <= 24; product fits i64"}
!8 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"%t12", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"19", !"detail", !"escape analysis proved non-escaping SoA plane `float` does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free"}
!9 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"%t13", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"19", !"detail", !"fill count is validated by emit_repeat_count_check in [0, MAX_ARRAY_LEN] (2^47); count << 3 fits i64"}
!10 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"%t12", !"kind", !"disjoint", !"site", !"alias", !"line", !"19", !"detail", !"SoA plane pointers %t7 and %t12 are results of separate live allocations and cannot overlap"}
!11 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"%t14", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"19", !"detail", !"allocation element count is bounded by MAX_ARRAY_LEN (2^47) and constant element size 8 <= 24; product fits i64"}
!12 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"%t17", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"19", !"detail", !"escape analysis proved non-escaping SoA plane `float` does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free"}
!13 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"%t18", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"19", !"detail", !"fill count is validated by emit_repeat_count_check in [0, MAX_ARRAY_LEN] (2^47); count << 3 fits i64"}
!14 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"%t17", !"kind", !"disjoint", !"site", !"alias", !"line", !"19", !"detail", !"SoA plane pointers %t12 and %t17 are results of separate live allocations and cannot overlap"}
!15 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"%t19", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"19", !"detail", !"allocation element count is bounded by MAX_ARRAY_LEN (2^47) and constant element size 8 <= 24; product fits i64"}
!16 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"%t22", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"19", !"detail", !"escape analysis proved non-escaping SoA plane `float` does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free"}
!17 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"%t23", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"19", !"detail", !"fill count is validated by emit_repeat_count_check in [0, MAX_ARRAY_LEN] (2^47); count << 3 fits i64"}
!18 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"%t22", !"kind", !"disjoint", !"site", !"alias", !"line", !"19", !"detail", !"SoA plane pointers %t17 and %t22 are results of separate live allocations and cannot overlap"}
!19 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"%t24", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"19", !"detail", !"allocation element count is bounded by MAX_ARRAY_LEN (2^47) and constant element size 8 <= 24; product fits i64"}
!20 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"%t27", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"19", !"detail", !"escape analysis proved non-escaping SoA plane `float` does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free"}
!21 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"%t28", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"19", !"detail", !"fill count is validated by emit_repeat_count_check in [0, MAX_ARRAY_LEN] (2^47); count << 3 fits i64"}
!22 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"%t27", !"kind", !"disjoint", !"site", !"alias", !"line", !"19", !"detail", !"SoA plane pointers %t22 and %t27 are results of separate live allocations and cannot overlap"}
!23 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"%t29", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"19", !"detail", !"allocation element count is bounded by MAX_ARRAY_LEN (2^47) and constant element size 8 <= 24; product fits i64"}
!24 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"%t32", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"19", !"detail", !"escape analysis proved non-escaping SoA plane `float` does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free"}
!25 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"%t33", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"19", !"detail", !"fill count is validated by emit_repeat_count_check in [0, MAX_ARRAY_LEN] (2^47); count << 3 fits i64"}
!26 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"%t32", !"kind", !"disjoint", !"site", !"alias", !"line", !"19", !"detail", !"SoA plane pointers %t27 and %t32 are results of separate live allocations and cannot overlap"}
!27 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"%t34", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"19", !"detail", !"allocation element count is bounded by MAX_ARRAY_LEN (2^47) and constant element size 8 <= 24; product fits i64"}
!28 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"%t37", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"19", !"detail", !"escape analysis proved non-escaping SoA plane `float` does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free"}
!29 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"%t38", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"19", !"detail", !"fill count is validated by emit_repeat_count_check in [0, MAX_ARRAY_LEN] (2^47); count << 3 fits i64"}
!30 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"%t37", !"kind", !"disjoint", !"site", !"alias", !"line", !"19", !"detail", !"SoA plane pointers %t32 and %t37 are results of separate live allocations and cannot overlap"}
!31 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"binding:bodies:19:5", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"19", !"detail", !"escape analysis proved binding `bodies` of type `list[Body]` never escapes its frame; its initializer performed 7 implicit frame-region allocation(s) instead of heap malloc/free"}
!32 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"23", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!33 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"24", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!34 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"25", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!35 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"26", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!36 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"27", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!37 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"28", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!38 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"29", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!39 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"%t69", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"21", !"detail", !"for-loop step for `i`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!40 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"34", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!41 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"35", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!42 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"36", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!43 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"39", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!44 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"40", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!45 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"41", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!46 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"42", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!47 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"43", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!48 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"44", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!49 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"%t135", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"33", !"detail", !"for-loop step for `i`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!50 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"%t137", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"32", !"detail", !"for-loop step for `_s`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!51 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"48", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!52 = !{!"function", !"archx_fn_11_nbody_float_17_central_field_sim", !"value", !"%t169", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"47", !"detail", !"for-loop step for `i`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!53 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"%t3", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"52", !"detail", !"allocation element count is bounded by MAX_ARRAY_LEN (2^47) and constant element size 8 <= 24; product fits i64"}
!54 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"%t7", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"52", !"detail", !"escape analysis proved non-escaping SoA plane `float` does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free"}
!55 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"%t8", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"52", !"detail", !"fill count is validated by emit_repeat_count_check in [0, MAX_ARRAY_LEN] (2^47); count << 3 fits i64"}
!56 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"%t9", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"52", !"detail", !"allocation element count is bounded by MAX_ARRAY_LEN (2^47) and constant element size 8 <= 24; product fits i64"}
!57 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"%t12", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"52", !"detail", !"escape analysis proved non-escaping SoA plane `float` does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free"}
!58 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"%t13", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"52", !"detail", !"fill count is validated by emit_repeat_count_check in [0, MAX_ARRAY_LEN] (2^47); count << 3 fits i64"}
!59 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"%t12", !"kind", !"disjoint", !"site", !"alias", !"line", !"52", !"detail", !"SoA plane pointers %t7 and %t12 are results of separate live allocations and cannot overlap"}
!60 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"%t14", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"52", !"detail", !"allocation element count is bounded by MAX_ARRAY_LEN (2^47) and constant element size 8 <= 24; product fits i64"}
!61 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"%t17", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"52", !"detail", !"escape analysis proved non-escaping SoA plane `float` does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free"}
!62 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"%t18", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"52", !"detail", !"fill count is validated by emit_repeat_count_check in [0, MAX_ARRAY_LEN] (2^47); count << 3 fits i64"}
!63 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"%t17", !"kind", !"disjoint", !"site", !"alias", !"line", !"52", !"detail", !"SoA plane pointers %t12 and %t17 are results of separate live allocations and cannot overlap"}
!64 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"%t19", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"52", !"detail", !"allocation element count is bounded by MAX_ARRAY_LEN (2^47) and constant element size 8 <= 24; product fits i64"}
!65 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"%t22", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"52", !"detail", !"escape analysis proved non-escaping SoA plane `float` does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free"}
!66 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"%t23", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"52", !"detail", !"fill count is validated by emit_repeat_count_check in [0, MAX_ARRAY_LEN] (2^47); count << 3 fits i64"}
!67 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"%t22", !"kind", !"disjoint", !"site", !"alias", !"line", !"52", !"detail", !"SoA plane pointers %t17 and %t22 are results of separate live allocations and cannot overlap"}
!68 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"%t24", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"52", !"detail", !"allocation element count is bounded by MAX_ARRAY_LEN (2^47) and constant element size 8 <= 24; product fits i64"}
!69 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"%t27", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"52", !"detail", !"escape analysis proved non-escaping SoA plane `float` does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free"}
!70 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"%t28", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"52", !"detail", !"fill count is validated by emit_repeat_count_check in [0, MAX_ARRAY_LEN] (2^47); count << 3 fits i64"}
!71 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"%t27", !"kind", !"disjoint", !"site", !"alias", !"line", !"52", !"detail", !"SoA plane pointers %t22 and %t27 are results of separate live allocations and cannot overlap"}
!72 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"%t29", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"52", !"detail", !"allocation element count is bounded by MAX_ARRAY_LEN (2^47) and constant element size 8 <= 24; product fits i64"}
!73 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"%t32", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"52", !"detail", !"escape analysis proved non-escaping SoA plane `float` does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free"}
!74 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"%t33", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"52", !"detail", !"fill count is validated by emit_repeat_count_check in [0, MAX_ARRAY_LEN] (2^47); count << 3 fits i64"}
!75 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"%t32", !"kind", !"disjoint", !"site", !"alias", !"line", !"52", !"detail", !"SoA plane pointers %t27 and %t32 are results of separate live allocations and cannot overlap"}
!76 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"%t34", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"52", !"detail", !"allocation element count is bounded by MAX_ARRAY_LEN (2^47) and constant element size 8 <= 24; product fits i64"}
!77 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"%t37", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"52", !"detail", !"escape analysis proved non-escaping SoA plane `float` does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free"}
!78 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"%t38", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"52", !"detail", !"fill count is validated by emit_repeat_count_check in [0, MAX_ARRAY_LEN] (2^47); count << 3 fits i64"}
!79 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"%t37", !"kind", !"disjoint", !"site", !"alias", !"line", !"52", !"detail", !"SoA plane pointers %t32 and %t37 are results of separate live allocations and cannot overlap"}
!80 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"binding:bodies:52:5", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"52", !"detail", !"escape analysis proved binding `bodies` of type `list[Body]` never escapes its frame; its initializer performed 7 implicit frame-region allocation(s) instead of heap malloc/free"}
!81 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"56", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!82 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"57", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!83 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"58", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!84 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"59", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!85 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"60", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!86 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"61", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!87 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"62", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!88 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"%t69", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"54", !"detail", !"for-loop step for `i`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!89 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"67", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!90 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"68", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!91 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"69", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!92 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"bounds:bodies[j]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"74", !"detail", !"for-loop induction variable `j` lies in [0, n) and array `bodies` has length `n`"}
!93 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"bounds:bodies[j]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"75", !"detail", !"for-loop induction variable `j` lies in [0, n) and array `bodies` has length `n`"}
!94 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"bounds:bodies[j]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"76", !"detail", !"for-loop induction variable `j` lies in [0, n) and array `bodies` has length `n`"}
!95 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"bounds:bodies[j]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"78", !"detail", !"for-loop induction variable `j` lies in [0, n) and array `bodies` has length `n`"}
!96 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"%t129", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"73", !"detail", !"for-loop step for `j`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!97 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"82", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!98 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"83", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!99 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"84", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!100 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"%t146", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"66", !"detail", !"for-loop step for `i`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!101 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"86", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!102 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"87", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!103 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"88", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!104 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"%t176", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"85", !"detail", !"for-loop step for `i`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!105 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"%t178", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"65", !"detail", !"for-loop step for `_s`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!106 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"92", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!107 = !{!"function", !"archx_fn_11_nbody_float_14_pairwise_nbody", !"value", !"%t210", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"91", !"detail", !"for-loop step for `i`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!108 = !{!"function", !"archx_region_alloc_slow", !"value", !"%tot", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"region allocator overflow guard (body_sz <= i64::MAX - 16) dominates body_sz + 16"}
!109 = !{!"function", !"archx_region_alloc", !"value", !"%a1", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"region allocator overflow guard (sz <= i64::MAX - 15) dominates sz + 15"}
!110 = distinct !{!110, !111, !112}
!111 = !{!"llvm.loop.isvectorized", i32 1}
!112 = !{!"llvm.loop.unroll.runtime.disable"}
!113 = distinct !{!113, !111}
!114 = !{!115}
!115 = distinct !{!115, !116}
!116 = distinct !{!116, !"LVerDomain"}
!117 = !{!118, !119}
!118 = distinct !{!118, !116}
!119 = distinct !{!119, !116}
!120 = !{!118}
!121 = !{!119}
!122 = !{!123}
!123 = distinct !{!123, !116}
!124 = !{!125, !126, !115, !118, !119}
!125 = distinct !{!125, !116}
!126 = distinct !{!126, !116}
!127 = !{!125}
!128 = !{!126, !115, !118, !119}
!129 = !{!126}
!130 = !{!115, !118, !119}
!131 = distinct !{!131, !111, !112}
!132 = distinct !{!132, !111}
!133 = distinct !{!133, !111, !112}
!134 = distinct !{!134, !111}
!135 = !{!136}
!136 = distinct !{!136, !137}
!137 = distinct !{!137, !"LVerDomain"}
!138 = !{!139, !140, !141, !142, !143}
!139 = distinct !{!139, !137}
!140 = distinct !{!140, !137}
!141 = distinct !{!141, !137}
!142 = distinct !{!142, !137}
!143 = distinct !{!143, !137}
!144 = !{!141}
!145 = !{!139}
!146 = !{!140, !141, !142, !143}
!147 = !{!142}
!148 = !{!140}
!149 = !{!141, !142, !143}
!150 = !{!143}
!151 = distinct !{!151, !111, !112}
!152 = distinct !{!152, !111}
