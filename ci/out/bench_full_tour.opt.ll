; ModuleID = '/tmp/bench_full_tour.ll'
source_filename = "full_tour_speed.archx.lang"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-pc-linux-gnu"

%ArchxRegion = type { ptr, ptr, ptr, ptr }
%ArchxStr = type { i64, i64 }
%ArchxDictHdr = type { i64, i64, i64, ptr, ptr, ptr, ptr, i64 }
%ArchxEnum_Event = type { i64, [2 x i64] }
%ArchxAny = type { i64, i64, i64 }
%ArchxBig = type { i64, ptr }

@.str.0 = private unnamed_addr constant [22 x i8] c"   Telemetry_Channel_\00", align 4
@.str.2 = private unnamed_addr constant [19 x i8] c"absent_channel_key\00", align 4
@.str.3 = private unnamed_addr constant [16 x i8] c"match_dispatch=\00", align 4
@.fmt.pstr.nl = private unnamed_addr constant [6 x i8] c"%.*s\0A\00", align 1
@.fmt.i64s = private unnamed_addr constant [5 x i8] c"%lld\00", align 1
@__archx_any_loc = linkonce_odr thread_local local_unnamed_addr global i64 0, align 8
@.any.msg.36.0 = private unnamed_addr constant [19 x i8] c"unhashable type: '\00", align 1
@.any.trap.fmt = private unnamed_addr constant [45 x i8] c"archx runtime panic: %s:%lld:%lld: %s: %.*s\0A\00", align 1
@.any.srcfile = private unnamed_addr constant [27 x i8] c"full_tour_speed.archx.lang\00", align 1
@.any.kind.type = private unnamed_addr constant [10 x i8] c"TypeError\00", align 1
@str.1 = private unnamed_addr constant [38 x i8] c"archx runtime panic: integer overflow\00", align 1
@str.2 = private unnamed_addr constant [35 x i8] c"archx runtime panic: out of memory\00", align 1
@str.4 = private unnamed_addr constant [57 x i8] c"archx runtime panic: KeyError: key not found in dict/set\00", align 1

; Function Attrs: nounwind
define noundef i32 @main(i32 %argc, ptr nocapture readnone %argv) local_unnamed_addr #0 {
entry:
  %tmp.i1781 = alloca [12 x i8], align 4
  %sso.i.i1751 = alloca [16 x i8], align 8
  %buf.i1752 = alloca [32 x i8], align 8
  %tmp.i1720 = alloca [12 x i8], align 4
  %sso.i.i1689 = alloca [16 x i8], align 8
  %buf.i1690 = alloca [32 x i8], align 8
  %tmp.i1658 = alloca [12 x i8], align 4
  %sso.i.i.i1557 = alloca [16 x i8], align 8
  %buf.i.i1558 = alloca [32 x i8], align 8
  %sso.i.i1489 = alloca [16 x i8], align 8
  %buf.i1490 = alloca [32 x i8], align 8
  %sso.i.i1421 = alloca [16 x i8], align 8
  %buf.i1422 = alloca [32 x i8], align 8
  %sso.i.i1390 = alloca [16 x i8], align 8
  %buf.i1391 = alloca [32 x i8], align 8
  %tmp.i1359 = alloca [12 x i8], align 4
  %sso.i.i1300 = alloca [16 x i8], align 8
  %buf.i1301 = alloca [32 x i8], align 8
  %tmp.i = alloca [12 x i8], align 4
  %sso.i.i1265 = alloca [16 x i8], align 8
  %buf.i1266 = alloca [32 x i8], align 8
  %sso.i.i = alloca [16 x i8], align 8
  %buf.i = alloca [32 x i8], align 8
  %sso.i.i600.i = alloca [16 x i8], align 8
  %tmp.i.i = alloca [12 x i8], align 4
  %sbuf.i.i = alloca [64 x i8], align 8
  %sso.i.i576.i = alloca [16 x i8], align 8
  %stmp.i.i = alloca [16 x i8], align 8
  %sso.i.i544.i = alloca [16 x i8], align 8
  %buf.i545.i = alloca [32 x i8], align 8
  %sso.i.i.i = alloca [16 x i8], align 8
  %buf.i.i = alloca [32 x i8], align 8
  %atmp.i195.i = alloca [12 x i8], align 4
  %out_sso.i197.i = alloca [16 x i8], align 8
  %btmp.i147.i = alloca [12 x i8], align 4
  %btmp.i.i = alloca [12 x i8], align 4
  %out_sso.i.sroa.6.i = alloca i64, align 8
  %func.region.i = alloca %ArchxRegion, align 8
  %frame.region.4.i = alloca %ArchxRegion, align 8
  %btmp.i1080 = alloca [12 x i8], align 4
  %out_sso.i1081.sroa.6.sroa.5.sroa.0 = alloca i24, align 4
  %btmp.i1027 = alloca [12 x i8], align 4
  %atmp.i962 = alloca [12 x i8], align 4
  %btmp.i963 = alloca [12 x i8], align 4
  %out_sso.i964 = alloca [16 x i8], align 8
  %atmp.i908 = alloca [12 x i8], align 4
  %out_sso.i910 = alloca [16 x i8], align 8
  %atmp.i842 = alloca [12 x i8], align 4
  %btmp.i843 = alloca [12 x i8], align 4
  %out_sso.i844 = alloca [16 x i8], align 8
  %atmp.i788 = alloca [12 x i8], align 4
  %out_sso.i790 = alloca [16 x i8], align 8
  %atmp.i722 = alloca [12 x i8], align 4
  %btmp.i723 = alloca [12 x i8], align 4
  %out_sso.i724 = alloca [16 x i8], align 8
  %atmp.i668 = alloca [12 x i8], align 4
  %out_sso.i670 = alloca [16 x i8], align 8
  %atmp.i602 = alloca [12 x i8], align 4
  %btmp.i603 = alloca [12 x i8], align 4
  %out_sso.i604 = alloca [16 x i8], align 8
  %atmp.i548 = alloca [12 x i8], align 4
  %out_sso.i550 = alloca [16 x i8], align 8
  %btmp.i495 = alloca [12 x i8], align 4
  %out_sso.i496.sroa.6.sroa.5 = alloca i16, align 2
  %atmp.i428 = alloca [12 x i8], align 4
  %atmp.i390 = alloca [12 x i8], align 4
  %out_sso.i392 = alloca [16 x i8], align 8
  %btmp.i341 = alloca [12 x i8], align 4
  %btmp.i291 = alloca [12 x i8], align 4
  %out_sso.i292.sroa.6 = alloca i64, align 8
  %btmp.i = alloca [12 x i8], align 4
  %out_sso.i.sroa.6 = alloca i64, align 8
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %frame.region.4.i)
  %.fca.1.gep.i = getelementptr inbounds %ArchxRegion, ptr %frame.region.4.i, i64 0, i32 1
  %.fca.2.gep.i = getelementptr inbounds %ArchxRegion, ptr %frame.region.4.i, i64 0, i32 2
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(32) %frame.region.4.i, i8 0, i64 32, i1 false)
  %res.i.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %frame.region.4.i, i64 320000)
  %res.i.i2031 = ptrtoint ptr %res.i.i to i64
  tail call void @llvm.memset.p0.i64(ptr noundef nonnull align 16 dereferenceable(320000) %res.i.i, i8 0, i64 320000, i1 false)
  %cur.i18.i = load ptr, ptr %frame.region.4.i, align 8
  %end.i19.i = load ptr, ptr %.fca.1.gep.i, align 8
  %cur_i.i20.i = ptrtoint ptr %cur.i18.i to i64
  %end_i.i21.i = ptrtoint ptr %end.i19.i to i64
  %rem.i22.i = sub i64 %end_i.i21.i, %cur_i.i20.i
  %fits.not.i23.i = icmp slt i64 %rem.i22.i, 320000
  br i1 %fits.not.i23.i, label %fallback.i27.i, label %fast.i24.i

fast.i24.i:                                       ; preds = %entry
  %next.i25.i = getelementptr inbounds i8, ptr %cur.i18.i, i64 320000
  store ptr %next.i25.i, ptr %frame.region.4.i, align 8
  br label %archx_region_alloc.exit29.i

fallback.i27.i:                                   ; preds = %entry
  %res.i28.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %frame.region.4.i, i64 320000)
  %cur.i31.pre.i = load ptr, ptr %frame.region.4.i, align 8
  %end.i32.pre.i = load ptr, ptr %.fca.1.gep.i, align 8
  %.pre.i = ptrtoint ptr %end.i32.pre.i to i64
  br label %archx_region_alloc.exit29.i

archx_region_alloc.exit29.i:                      ; preds = %fallback.i27.i, %fast.i24.i
  %end_i.i34.pre-phi.i = phi i64 [ %end_i.i21.i, %fast.i24.i ], [ %.pre.i, %fallback.i27.i ]
  %cur.i31.i = phi ptr [ %next.i25.i, %fast.i24.i ], [ %cur.i31.pre.i, %fallback.i27.i ]
  %common.ret.op.i26.i = phi ptr [ %cur.i18.i, %fast.i24.i ], [ %res.i28.i, %fallback.i27.i ]
  %common.ret.op.i26.i2037 = ptrtoint ptr %common.ret.op.i26.i to i64
  tail call void @llvm.memset.p0.i64(ptr noundef nonnull align 16 dereferenceable(320000) %common.ret.op.i26.i, i8 0, i64 320000, i1 false)
  %cur_i.i33.i = ptrtoint ptr %cur.i31.i to i64
  %rem.i35.i = sub i64 %end_i.i34.pre-phi.i, %cur_i.i33.i
  %fits.not.i36.i = icmp slt i64 %rem.i35.i, 320000
  br i1 %fits.not.i36.i, label %fallback.i40.i, label %fast.i37.i

fast.i37.i:                                       ; preds = %archx_region_alloc.exit29.i
  %next.i38.i = getelementptr inbounds i8, ptr %cur.i31.i, i64 320000
  store ptr %next.i38.i, ptr %frame.region.4.i, align 8
  br label %archx_region_alloc.exit42.i

fallback.i40.i:                                   ; preds = %archx_region_alloc.exit29.i
  %res.i41.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %frame.region.4.i, i64 320000)
  %cur.i44.pre.i = load ptr, ptr %frame.region.4.i, align 8
  %end.i45.pre.i = load ptr, ptr %.fca.1.gep.i, align 8
  %.pre85.i = ptrtoint ptr %end.i45.pre.i to i64
  br label %archx_region_alloc.exit42.i

archx_region_alloc.exit42.i:                      ; preds = %fallback.i40.i, %fast.i37.i
  %end_i.i47.pre-phi.i = phi i64 [ %end_i.i34.pre-phi.i, %fast.i37.i ], [ %.pre85.i, %fallback.i40.i ]
  %cur.i44.i = phi ptr [ %next.i38.i, %fast.i37.i ], [ %cur.i44.pre.i, %fallback.i40.i ]
  %common.ret.op.i39.i = phi ptr [ %cur.i31.i, %fast.i37.i ], [ %res.i41.i, %fallback.i40.i ]
  %common.ret.op.i39.i2034 = ptrtoint ptr %common.ret.op.i39.i to i64
  tail call void @llvm.memset.p0.i64(ptr noundef nonnull align 16 dereferenceable(320000) %common.ret.op.i39.i, i8 0, i64 320000, i1 false)
  %cur_i.i46.i = ptrtoint ptr %cur.i44.i to i64
  %rem.i48.i = sub i64 %end_i.i47.pre-phi.i, %cur_i.i46.i
  %fits.not.i49.i = icmp slt i64 %rem.i48.i, 320000
  br i1 %fits.not.i49.i, label %fallback.i53.i, label %fast.i50.i

fast.i50.i:                                       ; preds = %archx_region_alloc.exit42.i
  %next.i51.i = getelementptr inbounds i8, ptr %cur.i44.i, i64 320000
  store ptr %next.i51.i, ptr %frame.region.4.i, align 8
  br label %archx_region_alloc.exit55.i

fallback.i53.i:                                   ; preds = %archx_region_alloc.exit42.i
  %res.i54.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %frame.region.4.i, i64 320000)
  %cur.i57.pre.i = load ptr, ptr %frame.region.4.i, align 8
  %end.i58.pre.i = load ptr, ptr %.fca.1.gep.i, align 8
  %.pre86.i = ptrtoint ptr %end.i58.pre.i to i64
  br label %archx_region_alloc.exit55.i

archx_region_alloc.exit55.i:                      ; preds = %fallback.i53.i, %fast.i50.i
  %end_i.i60.pre-phi.i = phi i64 [ %end_i.i47.pre-phi.i, %fast.i50.i ], [ %.pre86.i, %fallback.i53.i ]
  %cur.i57.i = phi ptr [ %next.i51.i, %fast.i50.i ], [ %cur.i57.pre.i, %fallback.i53.i ]
  %common.ret.op.i52.i = phi ptr [ %cur.i44.i, %fast.i50.i ], [ %res.i54.i, %fallback.i53.i ]
  %common.ret.op.i52.i2032 = ptrtoint ptr %common.ret.op.i52.i to i64
  tail call void @llvm.memset.p0.i64(ptr noundef nonnull align 16 dereferenceable(320000) %common.ret.op.i52.i, i8 0, i64 320000, i1 false)
  %cur_i.i59.i = ptrtoint ptr %cur.i57.i to i64
  %rem.i61.i = sub i64 %end_i.i60.pre-phi.i, %cur_i.i59.i
  %fits.not.i62.i = icmp slt i64 %rem.i61.i, 320000
  br i1 %fits.not.i62.i, label %fallback.i66.i, label %fast.i63.i

fast.i63.i:                                       ; preds = %archx_region_alloc.exit55.i
  %next.i64.i = getelementptr inbounds i8, ptr %cur.i57.i, i64 320000
  store ptr %next.i64.i, ptr %frame.region.4.i, align 8
  br label %archx_region_alloc.exit68.i

fallback.i66.i:                                   ; preds = %archx_region_alloc.exit55.i
  %res.i67.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %frame.region.4.i, i64 320000)
  br label %archx_region_alloc.exit68.i

archx_region_alloc.exit68.i:                      ; preds = %fallback.i66.i, %fast.i63.i
  %common.ret.op.i65.i = phi ptr [ %cur.i57.i, %fast.i63.i ], [ %res.i67.i, %fallback.i66.i ]
  tail call void @llvm.memset.p0.i64(ptr noundef nonnull align 16 dereferenceable(320000) %common.ret.op.i65.i, i8 0, i64 320000, i1 false)
  %common.ret.op.i65.i2030 = ptrtoint ptr %common.ret.op.i65.i to i64
  %0 = sub i64 %common.ret.op.i65.i2030, %res.i.i2031
  %diff.check = icmp ult i64 %0, 16
  %1 = sub i64 %common.ret.op.i52.i2032, %res.i.i2031
  %diff.check2033 = icmp ult i64 %1, 16
  %conflict.rdx = or i1 %diff.check, %diff.check2033
  %2 = sub i64 %common.ret.op.i39.i2034, %res.i.i2031
  %diff.check2035 = icmp ult i64 %2, 16
  %conflict.rdx2036 = or i1 %conflict.rdx, %diff.check2035
  %3 = sub i64 %common.ret.op.i26.i2037, %res.i.i2031
  %diff.check2038 = icmp ult i64 %3, 16
  %conflict.rdx2039 = or i1 %conflict.rdx2036, %diff.check2038
  %4 = sub i64 %common.ret.op.i39.i2034, %common.ret.op.i26.i2037
  %diff.check2040 = icmp ult i64 %4, 16
  %conflict.rdx2041 = or i1 %conflict.rdx2039, %diff.check2040
  %5 = sub i64 %common.ret.op.i52.i2032, %common.ret.op.i26.i2037
  %diff.check2042 = icmp ult i64 %5, 16
  %conflict.rdx2043 = or i1 %conflict.rdx2041, %diff.check2042
  %6 = sub i64 %common.ret.op.i65.i2030, %common.ret.op.i26.i2037
  %diff.check2044 = icmp ult i64 %6, 16
  %conflict.rdx2045 = or i1 %conflict.rdx2043, %diff.check2044
  %7 = sub i64 %common.ret.op.i52.i2032, %common.ret.op.i39.i2034
  %diff.check2046 = icmp ult i64 %7, 16
  %conflict.rdx2047 = or i1 %conflict.rdx2045, %diff.check2046
  %8 = sub i64 %common.ret.op.i65.i2030, %common.ret.op.i39.i2034
  %diff.check2048 = icmp ult i64 %8, 16
  %conflict.rdx2049 = or i1 %conflict.rdx2047, %diff.check2048
  %9 = sub i64 %common.ret.op.i65.i2030, %common.ret.op.i52.i2032
  %diff.check2050 = icmp ult i64 %9, 16
  %conflict.rdx2051 = or i1 %conflict.rdx2049, %diff.check2050
  br i1 %conflict.rdx2051, label %overflow.ok.7.i, label %vector.body

vector.body:                                      ; preds = %archx_region_alloc.exit68.i, %vector.body
  %index = phi i64 [ %index.next, %vector.body ], [ 0, %archx_region_alloc.exit68.i ]
  %vec.ind = phi <2 x i64> [ %vec.ind.next, %vector.body ], [ <i64 0, i64 1>, %archx_region_alloc.exit68.i ]
  %10 = add nuw nsw <2 x i64> %vec.ind, <i64 1, i64 1>
  %11 = sitofp <2 x i64> %10 to <2 x double>
  %12 = getelementptr inbounds double, ptr %res.i.i, i64 %index
  %13 = fmul <2 x double> %11, <double 1.000000e-03, double 1.000000e-03>
  store <2 x double> %13, ptr %12, align 16
  %14 = getelementptr inbounds double, ptr %common.ret.op.i26.i, i64 %index
  %15 = fmul <2 x double> %11, <double -2.000000e-03, double -2.000000e-03>
  store <2 x double> %15, ptr %14, align 8
  %16 = getelementptr inbounds double, ptr %common.ret.op.i39.i, i64 %index
  store <2 x double> <double 2.000000e-02, double 2.000000e-02>, ptr %16, align 8
  %17 = getelementptr inbounds double, ptr %common.ret.op.i52.i, i64 %index
  store <2 x double> <double -1.500000e-02, double -1.500000e-02>, ptr %17, align 8
  %18 = getelementptr inbounds double, ptr %common.ret.op.i65.i, i64 %index
  %19 = fmul <2 x double> %11, <double 2.000000e-04, double 2.000000e-04>
  %20 = fadd <2 x double> %19, <double 1.000000e+00, double 1.000000e+00>
  store <2 x double> %20, ptr %18, align 8
  %index.next = add nuw i64 %index, 2
  %vec.ind.next = add <2 x i64> %vec.ind, <i64 2, i64 2>
  %21 = icmp eq i64 %index.next, 40000
  br i1 %21, label %for.cond.12.preheader.i.preheader, label %vector.body, !llvm.loop !344

overflow.ok.7.i:                                  ; preds = %archx_region_alloc.exit68.i, %overflow.ok.7.i
  %for.i.27.071.i = phi i64 [ %t32.i, %overflow.ok.7.i ], [ 0, %archx_region_alloc.exit68.i ]
  %t32.i = add nuw nsw i64 %for.i.27.071.i, 1
  %t35.i = sitofp i64 %t32.i to double
  %t37.i = getelementptr inbounds double, ptr %res.i.i, i64 %for.i.27.071.i
  %t38.i = fmul double %t35.i, 1.000000e-03
  store double %t38.i, ptr %t37.i, align 8
  %t40.i = getelementptr inbounds double, ptr %common.ret.op.i26.i, i64 %for.i.27.071.i
  %t42.i = fmul double %t35.i, -2.000000e-03
  store double %t42.i, ptr %t40.i, align 8
  %t44.i = getelementptr inbounds double, ptr %common.ret.op.i39.i, i64 %for.i.27.071.i
  store double 2.000000e-02, ptr %t44.i, align 8
  %t46.i = getelementptr inbounds double, ptr %common.ret.op.i52.i, i64 %for.i.27.071.i
  store double -1.500000e-02, ptr %t46.i, align 8
  %t49.i = getelementptr inbounds double, ptr %common.ret.op.i65.i, i64 %for.i.27.071.i
  %t50.i = fmul double %t35.i, 2.000000e-04
  %t51.i = fadd double %t50.i, 1.000000e+00
  store double %t51.i, ptr %t49.i, align 8
  %exitcond.not.i = icmp eq i64 %t32.i, 40000
  br i1 %exitcond.not.i, label %for.cond.12.preheader.i.preheader, label %overflow.ok.7.i, !llvm.loop !347

for.cond.12.preheader.i.preheader:                ; preds = %vector.body, %overflow.ok.7.i
  %scevgep = getelementptr i8, ptr %common.ret.op.i39.i, i64 320000
  %scevgep2053 = getelementptr i8, ptr %common.ret.op.i52.i, i64 320000
  %scevgep2054 = getelementptr i8, ptr %res.i.i, i64 320000
  %scevgep2055 = getelementptr i8, ptr %common.ret.op.i26.i, i64 320000
  %bound0 = icmp ult ptr %common.ret.op.i39.i, %scevgep2053
  %bound1 = icmp ult ptr %common.ret.op.i52.i, %scevgep
  %found.conflict = and i1 %bound0, %bound1
  %bound02056 = icmp ult ptr %common.ret.op.i39.i, %scevgep2054
  %bound12057 = icmp ult ptr %res.i.i, %scevgep
  %found.conflict2058 = and i1 %bound02056, %bound12057
  %conflict.rdx2059 = or i1 %found.conflict, %found.conflict2058
  %bound02060 = icmp ult ptr %common.ret.op.i39.i, %scevgep2055
  %bound12061 = icmp ult ptr %common.ret.op.i26.i, %scevgep
  %found.conflict2062 = and i1 %bound02060, %bound12061
  %conflict.rdx2063 = or i1 %conflict.rdx2059, %found.conflict2062
  %bound02064 = icmp ult ptr %common.ret.op.i52.i, %scevgep2054
  %bound12065 = icmp ult ptr %res.i.i, %scevgep2053
  %found.conflict2066 = and i1 %bound02064, %bound12065
  %conflict.rdx2067 = or i1 %conflict.rdx2063, %found.conflict2066
  %bound02068 = icmp ult ptr %common.ret.op.i52.i, %scevgep2055
  %bound12069 = icmp ult ptr %common.ret.op.i26.i, %scevgep2053
  %found.conflict2070 = and i1 %bound02068, %bound12069
  %conflict.rdx2071 = or i1 %conflict.rdx2067, %found.conflict2070
  %bound02072 = icmp ult ptr %res.i.i, %scevgep2055
  %bound12073 = icmp ult ptr %common.ret.op.i26.i, %scevgep2054
  %found.conflict2074 = and i1 %bound02072, %bound12073
  %conflict.rdx2075 = or i1 %conflict.rdx2071, %found.conflict2074
  br label %vector.memcheck2052

vector.memcheck2052:                              ; preds = %for.step.10.i, %for.cond.12.preheader.i.preheader
  %for._s.54.073.i = phi i64 [ %t103.i, %for.step.10.i ], [ 0, %for.cond.12.preheader.i.preheader ]
  br i1 %conflict.rdx2075, label %for.body.13.i, label %vector.body2080

vector.body2080:                                  ; preds = %vector.memcheck2052, %vector.body2080
  %index2081 = phi i64 [ %index.next2089, %vector.body2080 ], [ 0, %vector.memcheck2052 ]
  %22 = getelementptr inbounds double, ptr %res.i.i, i64 %index2081
  %wide.load = load <2 x double>, ptr %22, align 16, !alias.scope !348, !noalias !351
  %23 = getelementptr inbounds double, ptr %common.ret.op.i26.i, i64 %index2081
  %wide.load2082 = load <2 x double>, ptr %23, align 8, !alias.scope !351
  %24 = fmul <2 x double> %wide.load, %wide.load
  %25 = fmul <2 x double> %wide.load2082, %wide.load2082
  %26 = fadd <2 x double> %24, %25
  %27 = fadd <2 x double> %26, <double 1.000000e+00, double 1.000000e+00>
  %28 = tail call <2 x double> @llvm.sqrt.v2f64(<2 x double> %27)
  %29 = fdiv <2 x double> <double 1.000000e-02, double 1.000000e-02>, %28
  %30 = getelementptr inbounds double, ptr %common.ret.op.i39.i, i64 %index2081
  %wide.load2083 = load <2 x double>, ptr %30, align 8, !alias.scope !353, !noalias !355
  %31 = fmul <2 x double> %wide.load, %29
  %32 = fsub <2 x double> %wide.load2083, %31
  store <2 x double> %32, ptr %30, align 8, !alias.scope !353, !noalias !355
  %33 = getelementptr inbounds double, ptr %common.ret.op.i52.i, i64 %index2081
  %wide.load2084 = load <2 x double>, ptr %33, align 8, !alias.scope !357, !noalias !358
  %34 = fmul <2 x double> %wide.load2082, %29
  %35 = fsub <2 x double> %wide.load2084, %34
  store <2 x double> %35, ptr %33, align 8, !alias.scope !357, !noalias !358
  %wide.load2085 = load <2 x double>, ptr %22, align 16, !alias.scope !348, !noalias !351
  %wide.load2086 = load <2 x double>, ptr %30, align 8, !alias.scope !353, !noalias !355
  %36 = fmul <2 x double> %wide.load2086, <double 1.000000e-02, double 1.000000e-02>
  %37 = fadd <2 x double> %wide.load2085, %36
  store <2 x double> %37, ptr %22, align 16, !alias.scope !348, !noalias !351
  %wide.load2087 = load <2 x double>, ptr %23, align 8, !alias.scope !351
  %wide.load2088 = load <2 x double>, ptr %33, align 8, !alias.scope !357, !noalias !358
  %38 = fmul <2 x double> %wide.load2088, <double 1.000000e-02, double 1.000000e-02>
  %39 = fadd <2 x double> %wide.load2087, %38
  store <2 x double> %39, ptr %23, align 8, !alias.scope !351
  %index.next2089 = add nuw i64 %index2081, 2
  %40 = icmp eq i64 %index.next2089, 40000
  br i1 %40, label %for.step.10.i, label %vector.body2080, !llvm.loop !359

for.body.13.i:                                    ; preds = %vector.memcheck2052, %for.body.13.i
  %for.i.58.072.i = phi i64 [ %t101.i, %for.body.13.i ], [ 0, %vector.memcheck2052 ]
  %t63.i = getelementptr inbounds double, ptr %res.i.i, i64 %for.i.58.072.i
  %t64.i = load double, ptr %t63.i, align 8
  %t66.i = getelementptr inbounds double, ptr %common.ret.op.i26.i, i64 %for.i.58.072.i
  %t67.i = load double, ptr %t66.i, align 8
  %t68.i = fmul double %t64.i, %t64.i
  %t69.i = fmul double %t67.i, %t67.i
  %t70.i = fadd double %t68.i, %t69.i
  %t71.i = fadd double %t70.i, 1.000000e+00
  %t72.i = tail call double @llvm.sqrt.f64(double %t71.i)
  %t73.i = fdiv double 1.000000e-02, %t72.i
  %t75.i = getelementptr inbounds double, ptr %common.ret.op.i39.i, i64 %for.i.58.072.i
  %t76.i = load double, ptr %t75.i, align 8
  %t77.i = fmul double %t64.i, %t73.i
  %t78.i = fsub double %t76.i, %t77.i
  store double %t78.i, ptr %t75.i, align 8
  %t80.i = getelementptr inbounds double, ptr %common.ret.op.i52.i, i64 %for.i.58.072.i
  %t81.i = load double, ptr %t80.i, align 8
  %t82.i = fmul double %t67.i, %t73.i
  %t83.i = fsub double %t81.i, %t82.i
  store double %t83.i, ptr %t80.i, align 8
  %t86.i = load double, ptr %t63.i, align 8
  %t89.i = load double, ptr %t75.i, align 8
  %t90.i = fmul double %t89.i, 1.000000e-02
  %t91.i = fadd double %t86.i, %t90.i
  store double %t91.i, ptr %t63.i, align 8
  %t94.i = load double, ptr %t66.i, align 8
  %t97.i = load double, ptr %t80.i, align 8
  %t98.i = fmul double %t97.i, 1.000000e-02
  %t99.i = fadd double %t94.i, %t98.i
  store double %t99.i, ptr %t66.i, align 8
  %t101.i = add nuw nsw i64 %for.i.58.072.i, 1
  %exitcond76.not.i = icmp eq i64 %t101.i, 40000
  br i1 %exitcond76.not.i, label %for.step.10.i, label %for.body.13.i, !llvm.loop !360

for.step.10.i:                                    ; preds = %vector.body2080, %for.body.13.i
  %t103.i = add nuw nsw i64 %for._s.54.073.i, 1
  %exitcond77.not.i = icmp eq i64 %t103.i, 30
  br i1 %exitcond77.not.i, label %for.body.17.i, label %vector.memcheck2052

for.body.17.i:                                    ; preds = %for.step.10.i, %for.body.17.i
  %for.i.105.075.i = phi i64 [ %t129.i.1, %for.body.17.i ], [ 0, %for.step.10.i ]
  %var.ke.104.074.i = phi double [ %t127.i.1, %for.body.17.i ], [ 0.000000e+00, %for.step.10.i ]
  %t117.i = getelementptr inbounds double, ptr %common.ret.op.i39.i, i64 %for.i.105.075.i
  %t118.i = load double, ptr %t117.i, align 8
  %t120.i = getelementptr inbounds double, ptr %common.ret.op.i52.i, i64 %for.i.105.075.i
  %t121.i = load double, ptr %t120.i, align 8
  %t123.i = getelementptr inbounds double, ptr %common.ret.op.i65.i, i64 %for.i.105.075.i
  %t124.i = load double, ptr %t123.i, align 8
  %t1.i.i = fmul double %t124.i, 5.000000e-01
  %t4.i.i = fmul double %t118.i, %t118.i
  %t7.i.i = fmul double %t121.i, %t121.i
  %t8.i.i = fadd double %t4.i.i, %t7.i.i
  %t9.i.i = fmul double %t1.i.i, %t8.i.i
  %t127.i = fadd double %var.ke.104.074.i, %t9.i.i
  %t129.i = or disjoint i64 %for.i.105.075.i, 1
  %t117.i.1 = getelementptr inbounds double, ptr %common.ret.op.i39.i, i64 %t129.i
  %t118.i.1 = load double, ptr %t117.i.1, align 8
  %t120.i.1 = getelementptr inbounds double, ptr %common.ret.op.i52.i, i64 %t129.i
  %t121.i.1 = load double, ptr %t120.i.1, align 8
  %t123.i.1 = getelementptr inbounds double, ptr %common.ret.op.i65.i, i64 %t129.i
  %t124.i.1 = load double, ptr %t123.i.1, align 8
  %t1.i.i.1 = fmul double %t124.i.1, 5.000000e-01
  %t4.i.i.1 = fmul double %t118.i.1, %t118.i.1
  %t7.i.i.1 = fmul double %t121.i.1, %t121.i.1
  %t8.i.i.1 = fadd double %t4.i.i.1, %t7.i.i.1
  %t9.i.i.1 = fmul double %t1.i.i.1, %t8.i.i.1
  %t127.i.1 = fadd double %t127.i, %t9.i.i.1
  %t129.i.1 = add nuw nsw i64 %for.i.105.075.i, 2
  %exitcond78.not.i.1 = icmp eq i64 %t129.i.1, 40000
  br i1 %exitcond78.not.i.1, label %for.end.19.i, label %for.body.17.i

for.end.19.i:                                     ; preds = %for.body.17.i
  %t131.i = fmul double %t127.i.1, 1.000000e+03
  %t132.i = fcmp uno double %t131.i, 0.000000e+00
  br i1 %t132.i, label %ftoi.nan.20.i, label %ftoi.range.21.i

ftoi.nan.20.i:                                    ; preds = %for.end.19.i
  tail call fastcc void @archx_int_overflow_fail()
  unreachable

ftoi.range.21.i:                                  ; preds = %for.end.19.i
  %t133.i = fcmp oge double %t131.i, 0x43E0000000000000
  %t134.i = fcmp olt double %t131.i, 0xC3E0000000000000
  %t135.i = or i1 %t133.i, %t134.i
  br i1 %t135.i, label %ftoi.ovf.22.i, label %ftoi.ok.23.i

ftoi.ovf.22.i:                                    ; preds = %ftoi.range.21.i
  tail call fastcc void @archx_int_overflow_fail()
  unreachable

ftoi.ok.23.i:                                     ; preds = %ftoi.range.21.i
  %t138.i = load ptr, ptr %.fca.2.gep.i, align 8
  %empty.i.i = icmp eq ptr %t138.i, null
  br i1 %empty.i.i, label %archx_fn_15_full_tour_speed_14_simulate_field.exit, label %loop.i.i

loop.i.i:                                         ; preds = %ftoi.ok.23.i, %loop.i.i
  %cur.i69.i = phi ptr [ %next.i70.i, %loop.i.i ], [ %t138.i, %ftoi.ok.23.i ]
  %next.i70.i = load ptr, ptr %cur.i69.i, align 8
  tail call void @free(ptr nonnull %cur.i69.i)
  %more.not.i.i = icmp eq ptr %next.i70.i, null
  br i1 %more.not.i.i, label %archx_fn_15_full_tour_speed_14_simulate_field.exit, label %loop.i.i

archx_fn_15_full_tour_speed_14_simulate_field.exit: ; preds = %loop.i.i, %ftoi.ok.23.i
  %t136.i = fptosi double %t131.i to i64
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %frame.region.4.i)
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %func.region.i)
  %.fca.1.gep.i1133 = getelementptr inbounds %ArchxRegion, ptr %func.region.i, i64 0, i32 1
  %.fca.2.gep.i1134 = getelementptr inbounds %ArchxRegion, ptr %func.region.i, i64 0, i32 2
  %.fca.3.gep.i = getelementptr inbounds %ArchxRegion, ptr %func.region.i, i64 0, i32 3
  %btmp4.i191.i = getelementptr inbounds i8, ptr %btmp.i147.i, i64 4
  %atmp4.i231.i = getelementptr inbounds i8, ptr %atmp.i195.i, i64 4
  %out_sso8.i223.i = getelementptr inbounds i8, ptr %out_sso.i197.i, i64 8
  %sso_dst_a.i225.i = getelementptr inbounds i8, ptr %out_sso.i197.i, i64 4
  %st8.i.i = getelementptr inbounds i8, ptr %stmp.i.i, i64 8
  %sb0.i.i = getelementptr inbounds i8, ptr %stmp.i.i, i64 4
  %t4.i.i1135 = getelementptr inbounds i8, ptr %tmp.i.i, i64 4
  %btmp4.i.i = getelementptr inbounds i8, ptr %btmp.i.i, i64 4
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(32) %func.region.i, i8 0, i64 32, i1 false)
  %sso.i.i544.i.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i544.i, i64 4
  %sso.i.i544.i.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i544.i, i64 8
  %sso.i.i576.i.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i576.i, i64 4
  %sso.i.i576.i.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i576.i, i64 8
  %sso.i.i600.i.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i600.i, i64 4
  %sso.i.i600.i.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i600.i, i64 8
  %sso.i.i.i.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i.i, i64 4
  %sso.i.i.i.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i.i, i64 8
  br label %mod.ok.5.i

mod.ok.5.i:                                       ; preds = %for.step.2.i, %archx_fn_15_full_tour_speed_14_simulate_field.exit
  %var.vocab.4.sroa.34.0838.i = phi ptr [ null, %archx_fn_15_full_tour_speed_14_simulate_field.exit ], [ %var.vocab.4.sroa.34.3.i, %for.step.2.i ]
  %var.vocab.4.sroa.17.0837.i = phi i64 [ 0, %archx_fn_15_full_tour_speed_14_simulate_field.exit ], [ %var.vocab.4.sroa.17.3.i, %for.step.2.i ]
  %var.vocab.4.sroa.0.0836.i = phi i64 [ 0, %archx_fn_15_full_tour_speed_14_simulate_field.exit ], [ %var.vocab.4.sroa.0.3.i, %for.step.2.i ]
  %t15.i = and i64 %var.vocab.4.sroa.0.0836.i, 1
  %t23.i = icmp eq i64 %t15.i, 0
  br i1 %t23.i, label %if.then.6.i, label %if.else.7.i

if.then.6.i:                                      ; preds = %mod.ok.5.i
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i.i)
  %n32.i.i = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i.i, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 %var.vocab.4.sroa.0.0836.i)
  %len.i542.i = sext i32 %n32.i.i to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i.i)
  %z.i.i.i = icmp slt i32 %n32.i.i, 1
  br i1 %z.i.i.i, label %archx_str_from_int.exit.i, label %chk_sso.i.i.i

oom.i.i.i:                                        ; preds = %alloc_heap.i.i.i
  tail call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i.i:                                    ; preds = %if.then.6.i
  %short.i.i.i = icmp ult i32 %n32.i.i, 13
  br i1 %short.i.i.i, label %pack_sso.i.i.i, label %alloc_heap.i.i.i

pack_sso.i.i.i:                                   ; preds = %chk_sso.i.i.i
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i.i, i8 0, i64 16, i1 false)
  store i32 %n32.i.i, ptr %sso.i.i.i, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i.i.4.sroa_idx, ptr nonnull align 8 %buf.i.i, i64 %len.i542.i, i1 false)
  %sso.i.i.i.0.sso.i.i.i.0.sso.i.i.i.0.sso.i.i.0.sso.i.i.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i.i = load i64, ptr %sso.i.i.i, align 8
  %sso.i.i.i.8.sso.i.i.i.8.sso.i.i.i.8.sso.i.i.8.sso.i.i.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i.i = load i64, ptr %sso.i.i.i.8.sroa_idx, align 8
  %ss0.i.i.i = insertvalue %ArchxStr poison, i64 %sso.i.i.i.0.sso.i.i.i.0.sso.i.i.i.0.sso.i.i.0.sso.i.i.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i.i, 0
  %ss1.i.i.i = insertvalue %ArchxStr %ss0.i.i.i, i64 %sso.i.i.i.8.sso.i.i.i.8.sso.i.i.i.8.sso.i.i.8.sso.i.i.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i.i, 1
  br label %archx_str_from_int.exit.i

alloc_heap.i.i.i:                                 ; preds = %chk_sso.i.i.i
  %hp.i.i.i = tail call noalias align 16 ptr @malloc(i64 %len.i542.i)
  %hnull.i.i.i = icmp eq ptr %hp.i.i.i, null
  br i1 %hnull.i.i.i, label %oom.i.i.i, label %copy_long.i.i.i

copy_long.i.i.i:                                  ; preds = %alloc_heap.i.i.i
  %hp_i.i.i.i = ptrtoint ptr %hp.i.i.i to i64
  %htagged.i.i.i = or disjoint i64 %hp_i.i.i.i, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i.i, ptr nonnull align 8 %buf.i.i, i64 %len.i542.i, i1 false)
  %pref32.i.i.i = load i32, ptr %hp.i.i.i, align 16
  %pref64.i.i.i = zext i32 %pref32.i.i.i to i64
  %pref_sh.i.i.i = shl nuw i64 %pref64.i.i.i, 32
  %w0_out.i.i.i = or disjoint i64 %pref_sh.i.i.i, %len.i542.i
  %ls0.i.i.i = insertvalue %ArchxStr poison, i64 %w0_out.i.i.i, 0
  %ls1.i.i.i = insertvalue %ArchxStr %ls0.i.i.i, i64 %htagged.i.i.i, 1
  br label %archx_str_from_int.exit.i

archx_str_from_int.exit.i:                        ; preds = %copy_long.i.i.i, %pack_sso.i.i.i, %if.then.6.i
  %common.ret.op.i.i.i = phi %ArchxStr [ %ss1.i.i.i, %pack_sso.i.i.i ], [ %ls1.i.i.i, %copy_long.i.i.i ], [ zeroinitializer, %if.then.6.i ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i.i)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %buf.i.i)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i.i)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %out_sso.i.sroa.6.i)
  %bw0.i.i = extractvalue %ArchxStr %common.ret.op.i.i.i, 0
  %bw1.i.i = extractvalue %ArchxStr %common.ret.op.i.i.i, 1
  %blen.i.i = and i64 %bw0.i.i, 4294967295
  %bz.i.i = icmp eq i64 %blen.i.i, 0
  br i1 %bz.i.i, label %archx_str_concat.exit.i, label %calc_tot.i.i

calc_tot.i.i:                                     ; preds = %archx_str_from_int.exit.i
  %tot.i.i = add nuw nsw i64 %blen.i.i, 4
  %too_big.i.i = icmp ugt i64 %blen.i.i, 2147483643
  br i1 %too_big.i.i, label %oom.i.i, label %mat_a.i.i

oom.i.i:                                          ; preds = %alloc_heap.i.i, %calc_tot.i.i
  tail call fastcc void @archx_oom_fail()
  unreachable

mat_a.i.i:                                        ; preds = %calc_tot.i.i
  %bshort.i.i = icmp ult i64 %blen.i.i, 13
  br i1 %bshort.i.i, label %build.i.i, label %build.i.thread.i

build.i.thread.i:                                 ; preds = %mat_a.i.i
  %braw.i.i = and i64 %bw1.i.i, -4
  %blptr.i.i = inttoptr i64 %braw.i.i to ptr
  br label %alloc_heap.i.i

build.i.i:                                        ; preds = %mat_a.i.i
  %bp4.i.i = lshr i64 %bw0.i.i, 32
  %bp4_32.i.i = trunc i64 %bp4.i.i to i32
  store i32 %bp4_32.i.i, ptr %btmp.i.i, align 4
  store i64 %bw1.i.i, ptr %btmp4.i.i, align 4
  %fits_sso.i.i = icmp ult i64 %blen.i.i, 9
  br i1 %fits_sso.i.i, label %build_sso.i.i, label %alloc_heap.i.i

build_sso.i.i:                                    ; preds = %build.i.i
  store i64 0, ptr %out_sso.i.sroa.6.i, align 8
  %out_sso.i.sroa.0.4.insert.insert.i = or disjoint i64 %tot.i.i, 6875711800118083584
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 8 %out_sso.i.sroa.6.i, ptr nonnull align 4 %btmp.i.i, i64 %blen.i.i, i1 false)
  %out_sso.i.sroa.6.i.0.out_sso.i.sroa.6.i.0.out_sso.i.sroa.6.i.0.out_sso.i.sroa.6.0.out_sso.i.sroa.6.0.out_sso.i.sroa.6.8.rw1.i.i = load i64, ptr %out_sso.i.sroa.6.i, align 8
  %rs0.i.i = insertvalue %ArchxStr poison, i64 %out_sso.i.sroa.0.4.insert.insert.i, 0
  %rs1.i.i = insertvalue %ArchxStr %rs0.i.i, i64 %out_sso.i.sroa.6.i.0.out_sso.i.sroa.6.i.0.out_sso.i.sroa.6.i.0.out_sso.i.sroa.6.0.out_sso.i.sroa.6.0.out_sso.i.sroa.6.8.rw1.i.i, 1
  br label %archx_str_concat.exit.i

alloc_heap.i.i:                                   ; preds = %build.i.i, %build.i.thread.i
  %bptr.i937.i = phi ptr [ %blptr.i.i, %build.i.thread.i ], [ %btmp.i.i, %build.i.i ]
  %hp.i.i = tail call noalias align 16 ptr @malloc(i64 %tot.i.i)
  %hnull.i.i = icmp eq ptr %hp.i.i, null
  br i1 %hnull.i.i, label %oom.i.i, label %copy_long.i.i

copy_long.i.i:                                    ; preds = %alloc_heap.i.i
  %hp_i.i.i = ptrtoint ptr %hp.i.i to i64
  %htagged.i.i = or disjoint i64 %hp_i.i.i, 1
  store i32 1600876404, ptr %hp.i.i, align 16
  %dst_b.i.i = getelementptr inbounds i8, ptr %hp.i.i, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %dst_b.i.i, ptr nonnull align 1 %bptr.i937.i, i64 %blen.i.i, i1 false)
  %w0_out.i.i = or disjoint i64 %tot.i.i, 6875711800118083584
  %ls0.i.i = insertvalue %ArchxStr poison, i64 %w0_out.i.i, 0
  %ls1.i.i = insertvalue %ArchxStr %ls0.i.i, i64 %htagged.i.i, 1
  br label %archx_str_concat.exit.i

archx_str_concat.exit.i:                          ; preds = %copy_long.i.i, %build_sso.i.i, %archx_str_from_int.exit.i
  %common.ret.op.i.i = phi %ArchxStr [ %rs1.i.i, %build_sso.i.i ], [ %ls1.i.i, %copy_long.i.i ], [ { i64 6875711800118083588, i64 0 }, %archx_str_from_int.exit.i ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i.i)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %out_sso.i.sroa.6.i)
  %t31.i = icmp slt i64 %var.vocab.4.sroa.17.0837.i, 0
  %t33.i = tail call i64 @llvm.abs.i64(i64 %var.vocab.4.sroa.17.0837.i, i1 true)
  %t34.not.i = icmp ult i64 %var.vocab.4.sroa.0.0836.i, %t33.i
  br i1 %t34.not.i, label %push.store.10.i, label %push.calc.12.i

push.calc.12.i:                                   ; preds = %archx_str_concat.exit.i
  %t36.i = icmp eq i64 %var.vocab.4.sroa.17.0837.i, 0
  %t37.i1146 = shl nuw i64 %t33.i, 1
  %41 = tail call i64 @llvm.smin.i64(i64 %t37.i1146, i64 140737488355328)
  %t40.i1147 = select i1 %t36.i, i64 4, i64 %41
  %42 = add i64 %t40.i1147, -576460752303423488
  %t43.i = icmp ult i64 %42, -1152921504606846976
  br i1 %t43.i, label %mul.oom.13.i, label %mul.ok.14.i

mul.oom.13.i:                                     ; preds = %push.calc.12.i
  tail call fastcc void @archx_oom_fail()
  unreachable

mul.ok.14.i:                                      ; preds = %push.calc.12.i
  %t42.i1148 = shl nsw i64 %t40.i1147, 4
  %t45.i = tail call i64 @llvm.umax.i64(i64 %t42.i1148, i64 1)
  br i1 %t31.i, label %mul.ok.18.i, label %push.grow.from_heap.16.i

mul.ok.18.i:                                      ; preds = %mul.ok.14.i
  %t51.i1150 = tail call noalias align 16 ptr @malloc(i64 %t45.i)
  %t52.i = icmp eq ptr %t51.i1150, null
  br i1 %t52.i, label %alloc.oom.20.i, label %push.reg.copy.21.i

alloc.oom.20.i:                                   ; preds = %mul.ok.18.i
  tail call fastcc void @archx_oom_fail()
  unreachable

push.reg.copy.21.i:                               ; preds = %mul.ok.18.i
  %t47.i = shl nuw nsw i64 %var.vocab.4.sroa.0.0836.i, 4
  %t50.i1151 = tail call i64 @llvm.umax.i64(i64 %t47.i, i64 1)
  tail call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(1) %t51.i1150, ptr noundef nonnull align 8 dereferenceable(1) %var.vocab.4.sroa.34.0838.i, i64 %t50.i1151, i1 false)
  br label %push.store.10.i

push.grow.from_heap.16.i:                         ; preds = %mul.ok.14.i
  %t57.i = tail call align 16 ptr @realloc(ptr %var.vocab.4.sroa.34.0838.i, i64 %t45.i)
  %t58.i = icmp eq ptr %t57.i, null
  br i1 %t58.i, label %realloc.oom.24.i, label %push.store.10.i

realloc.oom.24.i:                                 ; preds = %push.grow.from_heap.16.i
  tail call fastcc void @archx_oom_fail()
  unreachable

push.store.10.i:                                  ; preds = %push.grow.from_heap.16.i, %push.reg.copy.21.i, %archx_str_concat.exit.i
  %var.vocab.4.sroa.17.1.i = phi i64 [ %var.vocab.4.sroa.17.0837.i, %archx_str_concat.exit.i ], [ %t40.i1147, %push.reg.copy.21.i ], [ %t40.i1147, %push.grow.from_heap.16.i ]
  %var.vocab.4.sroa.34.1.i = phi ptr [ %var.vocab.4.sroa.34.0838.i, %archx_str_concat.exit.i ], [ %t51.i1150, %push.reg.copy.21.i ], [ %t57.i, %push.grow.from_heap.16.i ]
  %t64.i1149 = getelementptr inbounds %ArchxStr, ptr %var.vocab.4.sroa.34.1.i, i64 %var.vocab.4.sroa.0.0836.i
  %t26.elt.i = extractvalue %ArchxStr %common.ret.op.i.i, 0
  store i64 %t26.elt.i, ptr %t64.i1149, align 8
  %t64.repack67.i = getelementptr inbounds %ArchxStr, ptr %var.vocab.4.sroa.34.1.i, i64 %var.vocab.4.sroa.0.0836.i, i32 1
  %t26.elt68.i = extractvalue %ArchxStr %common.ret.op.i.i, 1
  store i64 %t26.elt68.i, ptr %t64.repack67.i, align 8
  %long.i.i = icmp ult i64 %blen.i.i, 13
  %tag.i.i = and i64 %bw1.i.i, 1
  %owned.not.i.i = icmp eq i64 %tag.i.i, 0
  %or.cond.i = select i1 %long.i.i, i1 true, i1 %owned.not.i.i
  br i1 %or.cond.i, label %for.step.2.i, label %for.step.2.sink.split.i

if.else.7.i:                                      ; preds = %mod.ok.5.i
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i545.i)
  %n32.i546.i = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i545.i, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 %var.vocab.4.sroa.0.0836.i)
  %len.i547.i = sext i32 %n32.i546.i to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i544.i)
  %z.i.i548.i = icmp slt i32 %n32.i546.i, 1
  br i1 %z.i.i548.i, label %archx_str_from_int.exit572.i, label %chk_sso.i.i549.i

oom.i.i564.i:                                     ; preds = %alloc_heap.i.i551.i
  tail call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i549.i:                                 ; preds = %if.else.7.i
  %short.i.i550.i = icmp ult i32 %n32.i546.i, 13
  br i1 %short.i.i550.i, label %pack_sso.i.i565.i, label %alloc_heap.i.i551.i

pack_sso.i.i565.i:                                ; preds = %chk_sso.i.i549.i
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i544.i, i8 0, i64 16, i1 false)
  store i32 %n32.i546.i, ptr %sso.i.i544.i, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i544.i.4.sroa_idx, ptr nonnull align 8 %buf.i545.i, i64 %len.i547.i, i1 false)
  %sso.i.i544.i.0.sso.i.i544.i.0.sso.i.i544.i.0.sso.i.i544.0.sso.i.i544.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i567.i = load i64, ptr %sso.i.i544.i, align 8
  %sso.i.i544.i.8.sso.i.i544.i.8.sso.i.i544.i.8.sso.i.i544.8.sso.i.i544.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i569.i = load i64, ptr %sso.i.i544.i.8.sroa_idx, align 8
  %ss0.i.i570.i = insertvalue %ArchxStr poison, i64 %sso.i.i544.i.0.sso.i.i544.i.0.sso.i.i544.i.0.sso.i.i544.0.sso.i.i544.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i567.i, 0
  %ss1.i.i571.i = insertvalue %ArchxStr %ss0.i.i570.i, i64 %sso.i.i544.i.8.sso.i.i544.i.8.sso.i.i544.i.8.sso.i.i544.8.sso.i.i544.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i569.i, 1
  br label %archx_str_from_int.exit572.i

alloc_heap.i.i551.i:                              ; preds = %chk_sso.i.i549.i
  %hp.i.i552.i = tail call noalias align 16 ptr @malloc(i64 %len.i547.i)
  %hnull.i.i553.i = icmp eq ptr %hp.i.i552.i, null
  br i1 %hnull.i.i553.i, label %oom.i.i564.i, label %copy_long.i.i554.i

copy_long.i.i554.i:                               ; preds = %alloc_heap.i.i551.i
  %hp_i.i.i555.i = ptrtoint ptr %hp.i.i552.i to i64
  %htagged.i.i556.i = or disjoint i64 %hp_i.i.i555.i, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i552.i, ptr nonnull align 8 %buf.i545.i, i64 %len.i547.i, i1 false)
  %pref32.i.i557.i = load i32, ptr %hp.i.i552.i, align 16
  %pref64.i.i558.i = zext i32 %pref32.i.i557.i to i64
  %pref_sh.i.i559.i = shl nuw i64 %pref64.i.i558.i, 32
  %w0_out.i.i560.i = or disjoint i64 %pref_sh.i.i559.i, %len.i547.i
  %ls0.i.i561.i = insertvalue %ArchxStr poison, i64 %w0_out.i.i560.i, 0
  %ls1.i.i562.i = insertvalue %ArchxStr %ls0.i.i561.i, i64 %htagged.i.i556.i, 1
  br label %archx_str_from_int.exit572.i

archx_str_from_int.exit572.i:                     ; preds = %copy_long.i.i554.i, %pack_sso.i.i565.i, %if.else.7.i
  %common.ret.op.i.i563.i = phi %ArchxStr [ %ss1.i.i571.i, %pack_sso.i.i565.i ], [ %ls1.i.i562.i, %copy_long.i.i554.i ], [ zeroinitializer, %if.else.7.i ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i544.i)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %buf.i545.i)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i147.i)
  %bw0.i149.i = extractvalue %ArchxStr %common.ret.op.i.i563.i, 0
  %bw1.i150.i = extractvalue %ArchxStr %common.ret.op.i.i563.i, 1
  %blen.i151.i = and i64 %bw0.i149.i, 4294967295
  %bz.i152.i = icmp eq i64 %blen.i151.i, 0
  br i1 %bz.i152.i, label %archx_str_concat.exit194.i, label %calc_tot.i153.i

calc_tot.i153.i:                                  ; preds = %archx_str_from_int.exit572.i
  %tot.i154.i = add nuw nsw i64 %blen.i151.i, 21
  %too_big.i155.i = icmp ugt i64 %blen.i151.i, 2147483626
  br i1 %too_big.i155.i, label %oom.i178.i, label %mat_a.i156.i

oom.i178.i:                                       ; preds = %alloc_heap.i164.i, %calc_tot.i153.i
  tail call fastcc void @archx_oom_fail()
  unreachable

mat_a.i156.i:                                     ; preds = %calc_tot.i153.i
  %bshort.i157.i = icmp ult i64 %blen.i151.i, 13
  br i1 %bshort.i157.i, label %mat_b_short.i188.i, label %mat_b_long.i158.i

mat_b_short.i188.i:                               ; preds = %mat_a.i156.i
  %bp4.i189.i = lshr i64 %bw0.i149.i, 32
  %bp4_32.i190.i = trunc i64 %bp4.i189.i to i32
  store i32 %bp4_32.i190.i, ptr %btmp.i147.i, align 4
  store i64 %bw1.i150.i, ptr %btmp4.i191.i, align 4
  br label %alloc_heap.i164.i

mat_b_long.i158.i:                                ; preds = %mat_a.i156.i
  %braw.i159.i = and i64 %bw1.i150.i, -4
  %blptr.i160.i = inttoptr i64 %braw.i159.i to ptr
  br label %alloc_heap.i164.i

alloc_heap.i164.i:                                ; preds = %mat_b_long.i158.i, %mat_b_short.i188.i
  %bptr.i162.i = phi ptr [ %btmp.i147.i, %mat_b_short.i188.i ], [ %blptr.i160.i, %mat_b_long.i158.i ]
  %hp.i165.i = tail call noalias align 16 ptr @malloc(i64 %tot.i154.i)
  %hnull.i166.i = icmp eq ptr %hp.i165.i, null
  br i1 %hnull.i166.i, label %oom.i178.i, label %copy_long.i167.i

copy_long.i167.i:                                 ; preds = %alloc_heap.i164.i
  %hp_i.i168.i = ptrtoint ptr %hp.i165.i to i64
  %htagged.i169.i = or disjoint i64 %hp_i.i168.i, 1
  tail call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(21) %hp.i165.i, ptr noundef nonnull align 4 dereferenceable(21) @.str.0, i64 21, i1 false)
  %dst_b.i170.i = getelementptr inbounds i8, ptr %hp.i165.i, i64 21
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst_b.i170.i, ptr nonnull align 1 %bptr.i162.i, i64 %blen.i151.i, i1 false)
  %w0_out.i174.i = or disjoint i64 %tot.i154.i, 6061880420251729920
  %ls0.i175.i = insertvalue %ArchxStr poison, i64 %w0_out.i174.i, 0
  %ls1.i176.i = insertvalue %ArchxStr %ls0.i175.i, i64 %htagged.i169.i, 1
  br label %archx_str_concat.exit194.i

archx_str_concat.exit194.i:                       ; preds = %copy_long.i167.i, %archx_str_from_int.exit572.i
  %common.ret.op.i177.i = phi %ArchxStr [ %ls1.i176.i, %copy_long.i167.i ], [ { i64 6061880420251729941, i64 ptrtoint (ptr @.str.0 to i64) }, %archx_str_from_int.exit572.i ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i147.i)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i195.i)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i197.i)
  %aw0.i.i = extractvalue %ArchxStr %common.ret.op.i177.i, 0
  %aw1.i.i = extractvalue %ArchxStr %common.ret.op.i177.i, 1
  %alen.i.i = and i64 %aw0.i.i, 4294967295
  %az.i.i = icmp eq i64 %alen.i.i, 0
  br i1 %az.i.i, label %archx_str_concat.exit232.thread.i, label %chk_bz.i.i

chk_bz.i.i:                                       ; preds = %archx_str_concat.exit194.i
  %tot.i199.i = add nuw nsw i64 %alen.i.i, 2
  %too_big.i200.i = icmp ugt i64 %alen.i.i, 2147483645
  br i1 %too_big.i200.i, label %oom.i221.i, label %mat_a.i201.i

oom.i221.i:                                       ; preds = %alloc_heap.i207.i, %chk_bz.i.i
  tail call fastcc void @archx_oom_fail()
  unreachable

mat_a.i201.i:                                     ; preds = %chk_bz.i.i
  %ashort.i.i = icmp ult i64 %alen.i.i, 13
  br i1 %ashort.i.i, label %mat_b.i.i, label %mat_b.i.thread.i

mat_b.i.thread.i:                                 ; preds = %mat_a.i201.i
  %araw.i.i = and i64 %aw1.i.i, -4
  %alptr.i.i = inttoptr i64 %araw.i.i to ptr
  br label %alloc_heap.i207.i

mat_b.i.i:                                        ; preds = %mat_a.i201.i
  %ap4.i.i = lshr i64 %aw0.i.i, 32
  %ap4_32.i.i = trunc i64 %ap4.i.i to i32
  store i32 %ap4_32.i.i, ptr %atmp.i195.i, align 4
  store i64 %aw1.i.i, ptr %atmp4.i231.i, align 4
  %fits_sso.i206.i = icmp ult i64 %alen.i.i, 11
  br i1 %fits_sso.i206.i, label %build_sso.i222.i, label %alloc_heap.i207.i

build_sso.i222.i:                                 ; preds = %mat_b.i.i
  %tot32.i224.i = trunc i64 %tot.i199.i to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i197.i, i8 0, i64 16, i1 false)
  store i32 %tot32.i224.i, ptr %out_sso.i197.i, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i225.i, ptr nonnull align 4 %atmp.i195.i, i64 %alen.i.i, i1 false)
  %sso_dst_b.i226.i = getelementptr inbounds i8, ptr %sso_dst_a.i225.i, i64 %alen.i.i
  store i16 8224, ptr %sso_dst_b.i226.i, align 1
  %rw0.i227.i = load i64, ptr %out_sso.i197.i, align 8
  %rw1.i228.i = load i64, ptr %out_sso8.i223.i, align 8
  %rs0.i229.i = insertvalue %ArchxStr poison, i64 %rw0.i227.i, 0
  %rs1.i230.i = insertvalue %ArchxStr %rs0.i229.i, i64 %rw1.i228.i, 1
  br label %archx_str_concat.exit232.thread.i

alloc_heap.i207.i:                                ; preds = %mat_b.i.i, %mat_b.i.thread.i
  %aptr.i738.i = phi ptr [ %alptr.i.i, %mat_b.i.thread.i ], [ %atmp.i195.i, %mat_b.i.i ]
  %hp.i208.i = tail call noalias align 16 ptr @malloc(i64 %tot.i199.i)
  %hnull.i209.i = icmp eq ptr %hp.i208.i, null
  br i1 %hnull.i209.i, label %oom.i221.i, label %archx_str_concat.exit232.i

archx_str_concat.exit232.thread.i:                ; preds = %build_sso.i222.i, %archx_str_concat.exit194.i
  %common.ret.op.i220.ph.i = phi %ArchxStr [ { i64 35321811042306, i64 0 }, %archx_str_concat.exit194.i ], [ %rs1.i230.i, %build_sso.i222.i ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i195.i)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i197.i)
  br label %archx_str_drop.exit79.i

archx_str_concat.exit232.i:                       ; preds = %alloc_heap.i207.i
  %hp_i.i211.i = ptrtoint ptr %hp.i208.i to i64
  %htagged.i212.i = or disjoint i64 %hp_i.i211.i, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i208.i, ptr nonnull align 1 %aptr.i738.i, i64 %alen.i.i, i1 false)
  %dst_b.i213.i = getelementptr inbounds i8, ptr %hp.i208.i, i64 %alen.i.i
  store i16 8224, ptr %dst_b.i213.i, align 1
  %pref32.i214.i = load i32, ptr %hp.i208.i, align 16
  %pref64.i215.i = zext i32 %pref32.i214.i to i64
  %pref_sh.i216.i = shl nuw i64 %pref64.i215.i, 32
  %w0_out.i217.i = or disjoint i64 %pref_sh.i216.i, %tot.i199.i
  %ls0.i218.i = insertvalue %ArchxStr poison, i64 %w0_out.i217.i, 0
  %ls1.i219.i = insertvalue %ArchxStr %ls0.i218.i, i64 %htagged.i212.i, 1
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i195.i)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i197.i)
  %tag.i74.i = and i64 %aw1.i.i, 1
  %owned.not.i75.i = icmp eq i64 %tag.i74.i, 0
  %or.cond751.i = select i1 %ashort.i.i, i1 true, i1 %owned.not.i75.i
  br i1 %or.cond751.i, label %archx_str_drop.exit79.i, label %do_free.i76.i

do_free.i76.i:                                    ; preds = %archx_str_concat.exit232.i
  %raw.i77.i = and i64 %aw1.i.i, -2
  %ptr.i78.i = inttoptr i64 %raw.i77.i to ptr
  tail call void @free(ptr %ptr.i78.i)
  br label %archx_str_drop.exit79.i

archx_str_drop.exit79.i:                          ; preds = %do_free.i76.i, %archx_str_concat.exit232.i, %archx_str_concat.exit232.thread.i
  %common.ret.op.i220741.i = phi %ArchxStr [ %common.ret.op.i220.ph.i, %archx_str_concat.exit232.thread.i ], [ %ls1.i219.i, %archx_str_concat.exit232.i ], [ %ls1.i219.i, %do_free.i76.i ]
  %long.i82.i = icmp ult i64 %blen.i151.i, 13
  %tag.i85.i = and i64 %bw1.i150.i, 1
  %owned.not.i86.i = icmp eq i64 %tag.i85.i, 0
  %or.cond752.i = select i1 %long.i82.i, i1 true, i1 %owned.not.i86.i
  br i1 %or.cond752.i, label %archx_str_drop.exit90.i, label %do_free.i87.i

do_free.i87.i:                                    ; preds = %archx_str_drop.exit79.i
  %raw.i88.i = and i64 %bw1.i150.i, -2
  %ptr.i89.i = inttoptr i64 %raw.i88.i to ptr
  tail call void @free(ptr %ptr.i89.i)
  br label %archx_str_drop.exit90.i

archx_str_drop.exit90.i:                          ; preds = %do_free.i87.i, %archx_str_drop.exit79.i
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %stmp.i.i)
  %sw0.i.i = extractvalue %ArchxStr %common.ret.op.i220741.i, 0
  %sw1.i.i = extractvalue %ArchxStr %common.ret.op.i220741.i, 1
  %slen.i.i = and i64 %sw0.i.i, 4294967295
  %sshort.i.i = icmp ult i64 %slen.i.i, 13
  br i1 %sshort.i.i, label %cmat.i.i, label %cmat.thread.i.i

cmat.thread.i.i:                                  ; preds = %archx_str_drop.exit90.i
  %sraw.i.i = and i64 %sw1.i.i, -4
  %sb1.i.i = inttoptr i64 %sraw.i.i to ptr
  br label %lchk.preheader.i.i

cmat.i.i:                                         ; preds = %archx_str_drop.exit90.i
  store i64 %sw0.i.i, ptr %stmp.i.i, align 8
  store i64 %sw1.i.i, ptr %st8.i.i, align 8
  %lmore20.not.i.i = icmp eq i64 %slen.i.i, 0
  br i1 %lmore20.not.i.i, label %archx_str_strip_chars.exit.i, label %lchk.preheader.i.i

lchk.preheader.i.i:                               ; preds = %cmat.i.i, %cmat.thread.i.i
  %sp31.i.i = phi ptr [ %sb1.i.i, %cmat.thread.i.i ], [ %sb0.i.i, %cmat.i.i ]
  br label %lchk.i.i

lchk.i.i:                                         ; preds = %archx_str_strip_chars_cplen.exit.i.i, %lchk.preheader.i.i
  %lo21.i.i = phi i64 [ %lo_next.i.i, %archx_str_strip_chars_cplen.exit.i.i ], [ 0, %lchk.preheader.i.i ]
  %sp_i.i.i.i = getelementptr inbounds i8, ptr %sp31.i.i, i64 %lo21.i.i
  %wc.i.i.i = load i8, ptr %sp_i.i.i.i, align 1
  switch i8 %wc.i.i.i, label %trim_r.preheader.i.i [
    i8 32, label %archx_str_strip_chars_cplen.exit.i.i
    i8 13, label %archx_str_strip_chars_cplen.exit.i.i
    i8 12, label %archx_str_strip_chars_cplen.exit.i.i
    i8 11, label %archx_str_strip_chars_cplen.exit.i.i
    i8 10, label %archx_str_strip_chars_cplen.exit.i.i
    i8 9, label %archx_str_strip_chars_cplen.exit.i.i
  ]

trim_r.preheader.i.i:                             ; preds = %lchk.i.i
  %sp_i.i.i.i.le = getelementptr inbounds i8, ptr %sp31.i.i, i64 %lo21.i.i
  %rgt22.i.i = icmp ugt i64 %slen.i.i, %lo21.i.i
  br i1 %rgt22.i.i, label %rfind.i.i, label %archx_str_strip_chars.exit.i

archx_str_strip_chars_cplen.exit.i.i:             ; preds = %lchk.i.i, %lchk.i.i, %lchk.i.i, %lchk.i.i, %lchk.i.i, %lchk.i.i
  %lo_next.i.i = add nuw nsw i64 %lo21.i.i, 1
  %exitcond.not.i.i = icmp eq i64 %lo_next.i.i, %slen.i.i
  br i1 %exitcond.not.i.i, label %archx_str_strip_chars.exit.i, label %lchk.i.i

rfind.i.i:                                        ; preds = %trim_r.preheader.i.i, %trim_r_ws.i.i
  %hi23.i.i = phi i64 [ %rstart.i.i, %trim_r_ws.i.i ], [ %slen.i.i, %trim_r.preheader.i.i ]
  %hprev.i.i = add i64 %hi23.i.i, -1
  %rptr.i.i = getelementptr inbounds i8, ptr %sp31.i.i, i64 %hprev.i.i
  %rb.i.i = load i8, ptr %rptr.i.i, align 1
  %rmask.i.i = and i8 %rb.i.i, -64
  %rcont.i.i = icmp eq i8 %rmask.i.i, -128
  %is1.i2.i.i = icmp sgt i8 %rb.i.i, -1
  br i1 %is1.i2.i.i, label %archx_str_strip_chars_cplen.exit9.i.i, label %c2.i3.i.i

c2.i3.i.i:                                        ; preds = %rfind.i.i
  %is2.i4.i.i = icmp ult i8 %rb.i.i, -32
  br i1 %is2.i4.i.i, label %archx_str_strip_chars_cplen.exit9.i.i, label %c3.i5.i.i

c3.i5.i.i:                                        ; preds = %c2.i3.i.i
  %is3.i6.i.i = icmp ult i8 %rb.i.i, -16
  %..i7.neg.i.i = select i1 %is3.i6.i.i, i64 -3, i64 -4
  br label %archx_str_strip_chars_cplen.exit9.i.i

archx_str_strip_chars_cplen.exit9.i.i:            ; preds = %c3.i5.i.i, %c2.i3.i.i, %rfind.i.i
  %common.ret.op.i8.neg.i.i = phi i64 [ %..i7.neg.i.i, %c3.i5.i.i ], [ -1, %rfind.i.i ], [ -2, %c2.i3.i.i ]
  %rstart.i.i = add i64 %common.ret.op.i8.neg.i.i, %hi23.i.i
  br i1 %rcont.i.i, label %trim_r_ws.i.i, label %rchk.i.i

rchk.i.i:                                         ; preds = %archx_str_strip_chars_cplen.exit9.i.i
  %sp_i.i10.i.i = getelementptr inbounds i8, ptr %sp31.i.i, i64 %rstart.i.i
  %wc.i11.i.i = load i8, ptr %sp_i.i10.i.i, align 1
  switch i8 %wc.i11.i.i, label %build.i578.i [
    i8 32, label %trim_r_ws.i.i
    i8 13, label %trim_r_ws.i.i
    i8 12, label %trim_r_ws.i.i
    i8 11, label %trim_r_ws.i.i
    i8 10, label %trim_r_ws.i.i
    i8 9, label %trim_r_ws.i.i
  ]

trim_r_ws.i.i:                                    ; preds = %rchk.i.i, %rchk.i.i, %rchk.i.i, %rchk.i.i, %rchk.i.i, %rchk.i.i, %archx_str_strip_chars_cplen.exit9.i.i
  %rgt.i.i = icmp ugt i64 %rstart.i.i, %lo21.i.i
  br i1 %rgt.i.i, label %rfind.i.i, label %archx_str_strip_chars.exit.i

build.i578.i:                                     ; preds = %rchk.i.i
  %nlen.i.i = sub i64 %hi23.i.i, %lo21.i.i
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i576.i)
  %z.i.i579.i = icmp slt i64 %nlen.i.i, 1
  br i1 %z.i.i579.i, label %archx_str_from_slice.exit.i.i, label %chk_big.i.i.i

chk_big.i.i.i:                                    ; preds = %build.i578.i
  %big.i.i.i = icmp ugt i64 %nlen.i.i, 2147483647
  br i1 %big.i.i.i, label %oom.i.i594.i, label %chk_sso.i.i580.i

oom.i.i594.i:                                     ; preds = %alloc_heap.i.i582.i, %chk_big.i.i.i
  tail call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i580.i:                                 ; preds = %chk_big.i.i.i
  %short.i.i581.i = icmp ult i64 %nlen.i.i, 13
  br i1 %short.i.i581.i, label %pack_sso.i.i595.i, label %alloc_heap.i.i582.i

pack_sso.i.i595.i:                                ; preds = %chk_sso.i.i580.i
  %len32.i.i.i = trunc i64 %nlen.i.i to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i576.i, i8 0, i64 16, i1 false)
  store i32 %len32.i.i.i, ptr %sso.i.i576.i, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i576.i.4.sroa_idx, ptr nonnull align 1 %sp_i.i.i.i.le, i64 %nlen.i.i, i1 false)
  %sso.i.i576.i.0.sso.i.i576.i.0.sso.i.i576.i.0.sso.i.i576.0.sso.i.i576.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i596.i = load i64, ptr %sso.i.i576.i, align 8
  %sso.i.i576.i.8.sso.i.i576.i.8.sso.i.i576.i.8.sso.i.i576.8.sso.i.i576.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i597.i = load i64, ptr %sso.i.i576.i.8.sroa_idx, align 8
  %ss0.i.i598.i = insertvalue %ArchxStr poison, i64 %sso.i.i576.i.0.sso.i.i576.i.0.sso.i.i576.i.0.sso.i.i576.0.sso.i.i576.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i596.i, 0
  %ss1.i.i599.i = insertvalue %ArchxStr %ss0.i.i598.i, i64 %sso.i.i576.i.8.sso.i.i576.i.8.sso.i.i576.i.8.sso.i.i576.8.sso.i.i576.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i597.i, 1
  br label %archx_str_from_slice.exit.i.i

alloc_heap.i.i582.i:                              ; preds = %chk_sso.i.i580.i
  %hp.i.i583.i = tail call noalias align 16 ptr @malloc(i64 %nlen.i.i)
  %hnull.i.i584.i = icmp eq ptr %hp.i.i583.i, null
  br i1 %hnull.i.i584.i, label %oom.i.i594.i, label %copy_long.i.i585.i

copy_long.i.i585.i:                               ; preds = %alloc_heap.i.i582.i
  %hp_i.i.i586.i = ptrtoint ptr %hp.i.i583.i to i64
  %htagged.i.i587.i = or disjoint i64 %hp_i.i.i586.i, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i583.i, ptr nonnull align 1 %sp_i.i.i.i.le, i64 %nlen.i.i, i1 false)
  %pref32.i.i588.i = load i32, ptr %hp.i.i583.i, align 16
  %pref64.i.i589.i = zext i32 %pref32.i.i588.i to i64
  %pref_sh.i.i590.i = shl nuw i64 %pref64.i.i589.i, 32
  %w0_out.i.i591.i = or disjoint i64 %pref_sh.i.i590.i, %nlen.i.i
  %ls0.i.i592.i = insertvalue %ArchxStr poison, i64 %w0_out.i.i591.i, 0
  %ls1.i.i593.i = insertvalue %ArchxStr %ls0.i.i592.i, i64 %htagged.i.i587.i, 1
  br label %archx_str_from_slice.exit.i.i

archx_str_from_slice.exit.i.i:                    ; preds = %copy_long.i.i585.i, %pack_sso.i.i595.i, %build.i578.i
  %common.ret.op.i16.i.i = phi %ArchxStr [ %ss1.i.i599.i, %pack_sso.i.i595.i ], [ %ls1.i.i593.i, %copy_long.i.i585.i ], [ zeroinitializer, %build.i578.i ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i576.i)
  br label %archx_str_strip_chars.exit.i

archx_str_strip_chars.exit.i:                     ; preds = %archx_str_strip_chars_cplen.exit.i.i, %trim_r_ws.i.i, %archx_str_from_slice.exit.i.i, %trim_r.preheader.i.i, %cmat.i.i
  %common.ret.op.i577.i = phi %ArchxStr [ %common.ret.op.i16.i.i, %archx_str_from_slice.exit.i.i ], [ zeroinitializer, %trim_r.preheader.i.i ], [ zeroinitializer, %cmat.i.i ], [ zeroinitializer, %trim_r_ws.i.i ], [ zeroinitializer, %archx_str_strip_chars_cplen.exit.i.i ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %stmp.i.i)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %tmp.i.i)
  call void @llvm.lifetime.start.p0(i64 64, ptr nonnull %sbuf.i.i)
  %w0.i601.i = extractvalue %ArchxStr %common.ret.op.i577.i, 0
  %w1.i602.i = extractvalue %ArchxStr %common.ret.op.i577.i, 1
  %len.i603.i = and i64 %w0.i601.i, 4294967295
  %z.i.i = icmp eq i64 %len.i603.i, 0
  br i1 %z.i.i, label %archx_str_case.exit.i, label %mat.i.i

mat.i.i:                                          ; preds = %archx_str_strip_chars.exit.i
  %short.i.i = icmp ult i64 %len.i603.i, 13
  br i1 %short.i.i, label %alloc_dst.thread.i.i, label %alloc_dst.i.i

alloc_dst.thread.i.i:                             ; preds = %mat.i.i
  %p4.i.i = lshr i64 %w0.i601.i, 32
  %p4_32.i.i = trunc i64 %p4.i.i to i32
  store i32 %p4_32.i.i, ptr %tmp.i.i, align 4
  store i64 %w1.i602.i, ptr %t4.i.i1135, align 4
  br label %iter.check

alloc_dst.i.i:                                    ; preds = %mat.i.i
  %raw.i604.i = and i64 %w1.i602.i, -4
  %lp.i.i = inttoptr i64 %raw.i604.i to ptr
  %fits.i.i = icmp ugt i64 %len.i603.i, 64
  br i1 %fits.i.i, label %use_heap.i.i, label %iter.check

use_heap.i.i:                                     ; preds = %alloc_dst.i.i
  %hp.i627.i = tail call noalias ptr @malloc(i64 %len.i603.i)
  %hn.i.i = icmp eq ptr %hp.i627.i, null
  br i1 %hn.i.i, label %oom.i628.i, label %iter.check

oom.i628.i:                                       ; preds = %use_heap.i.i
  tail call fastcc void @archx_oom_fail()
  unreachable

iter.check:                                       ; preds = %use_heap.i.i, %alloc_dst.i.i, %alloc_dst.thread.i.i
  %fits4.i.i = phi i1 [ true, %use_heap.i.i ], [ false, %alloc_dst.i.i ], [ false, %alloc_dst.thread.i.i ]
  %src3.i.i = phi ptr [ %lp.i.i, %use_heap.i.i ], [ %lp.i.i, %alloc_dst.i.i ], [ %tmp.i.i, %alloc_dst.thread.i.i ]
  %dst.i.i = phi ptr [ %hp.i627.i, %use_heap.i.i ], [ %sbuf.i.i, %alloc_dst.i.i ], [ %sbuf.i.i, %alloc_dst.thread.i.i ]
  %min.iters.check = icmp ult i64 %len.i603.i, 8
  br i1 %min.iters.check, label %loop.i.i1136.preheader, label %vector.main.loop.iter.check

vector.main.loop.iter.check:                      ; preds = %iter.check
  %min.iters.check2093 = icmp ult i64 %len.i603.i, 32
  br i1 %min.iters.check2093, label %vec.epilog.ph, label %vector.ph2094

vector.ph2094:                                    ; preds = %vector.main.loop.iter.check
  %n.mod.vf = and i64 %w0.i601.i, 31
  %n.vec = sub nsw i64 %len.i603.i, %n.mod.vf
  br label %vector.body2095

vector.body2095:                                  ; preds = %vector.body2095, %vector.ph2094
  %index2096 = phi i64 [ 0, %vector.ph2094 ], [ %index.next2099, %vector.body2095 ]
  %43 = getelementptr inbounds i8, ptr %src3.i.i, i64 %index2096
  %44 = getelementptr inbounds i8, ptr %43, i64 16
  %wide.load2097 = load <16 x i8>, ptr %43, align 1
  %wide.load2098 = load <16 x i8>, ptr %44, align 1
  %45 = add <16 x i8> %wide.load2097, <i8 -65, i8 -65, i8 -65, i8 -65, i8 -65, i8 -65, i8 -65, i8 -65, i8 -65, i8 -65, i8 -65, i8 -65, i8 -65, i8 -65, i8 -65, i8 -65>
  %46 = add <16 x i8> %wide.load2098, <i8 -65, i8 -65, i8 -65, i8 -65, i8 -65, i8 -65, i8 -65, i8 -65, i8 -65, i8 -65, i8 -65, i8 -65, i8 -65, i8 -65, i8 -65, i8 -65>
  %47 = icmp ult <16 x i8> %45, <i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26>
  %48 = icmp ult <16 x i8> %46, <i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26>
  %49 = add <16 x i8> %wide.load2097, <i8 32, i8 32, i8 32, i8 32, i8 32, i8 32, i8 32, i8 32, i8 32, i8 32, i8 32, i8 32, i8 32, i8 32, i8 32, i8 32>
  %50 = add <16 x i8> %wide.load2098, <i8 32, i8 32, i8 32, i8 32, i8 32, i8 32, i8 32, i8 32, i8 32, i8 32, i8 32, i8 32, i8 32, i8 32, i8 32, i8 32>
  %51 = select <16 x i1> %47, <16 x i8> %49, <16 x i8> %wide.load2097
  %52 = select <16 x i1> %48, <16 x i8> %50, <16 x i8> %wide.load2098
  %53 = getelementptr inbounds i8, ptr %dst.i.i, i64 %index2096
  %54 = getelementptr inbounds i8, ptr %53, i64 16
  store <16 x i8> %51, ptr %53, align 1
  store <16 x i8> %52, ptr %54, align 1
  %index.next2099 = add nuw i64 %index2096, 32
  %55 = icmp eq i64 %index.next2099, %n.vec
  br i1 %55, label %middle.block2090, label %vector.body2095, !llvm.loop !361

middle.block2090:                                 ; preds = %vector.body2095
  %cmp.n = icmp eq i64 %n.mod.vf, 0
  br i1 %cmp.n, label %finish.i.i, label %vec.epilog.iter.check

vec.epilog.iter.check:                            ; preds = %middle.block2090
  %min.epilog.iters.check = icmp ult i64 %n.mod.vf, 8
  br i1 %min.epilog.iters.check, label %loop.i.i1136.preheader, label %vec.epilog.ph

vec.epilog.ph:                                    ; preds = %vector.main.loop.iter.check, %vec.epilog.iter.check
  %vec.epilog.resume.val = phi i64 [ %n.vec, %vec.epilog.iter.check ], [ 0, %vector.main.loop.iter.check ]
  %n.mod.vf2100 = and i64 %w0.i601.i, 7
  %n.vec2101 = sub nsw i64 %len.i603.i, %n.mod.vf2100
  br label %vec.epilog.vector.body

vec.epilog.vector.body:                           ; preds = %vec.epilog.vector.body, %vec.epilog.ph
  %index2104 = phi i64 [ %vec.epilog.resume.val, %vec.epilog.ph ], [ %index.next2106, %vec.epilog.vector.body ]
  %56 = getelementptr inbounds i8, ptr %src3.i.i, i64 %index2104
  %wide.load2105 = load <8 x i8>, ptr %56, align 1
  %57 = add <8 x i8> %wide.load2105, <i8 -65, i8 -65, i8 -65, i8 -65, i8 -65, i8 -65, i8 -65, i8 -65>
  %58 = icmp ult <8 x i8> %57, <i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26>
  %59 = add <8 x i8> %wide.load2105, <i8 32, i8 32, i8 32, i8 32, i8 32, i8 32, i8 32, i8 32>
  %60 = select <8 x i1> %58, <8 x i8> %59, <8 x i8> %wide.load2105
  %61 = getelementptr inbounds i8, ptr %dst.i.i, i64 %index2104
  store <8 x i8> %60, ptr %61, align 1
  %index.next2106 = add nuw i64 %index2104, 8
  %62 = icmp eq i64 %index.next2106, %n.vec2101
  br i1 %62, label %vec.epilog.middle.block, label %vec.epilog.vector.body, !llvm.loop !362

vec.epilog.middle.block:                          ; preds = %vec.epilog.vector.body
  %cmp.n2103 = icmp eq i64 %n.mod.vf2100, 0
  br i1 %cmp.n2103, label %finish.i.i, label %loop.i.i1136.preheader

loop.i.i1136.preheader:                           ; preds = %iter.check, %vec.epilog.iter.check, %vec.epilog.middle.block
  %i.i.i.ph = phi i64 [ 0, %iter.check ], [ %n.vec, %vec.epilog.iter.check ], [ %n.vec2101, %vec.epilog.middle.block ]
  br label %loop.i.i1136

loop.i.i1136:                                     ; preds = %loop.i.i1136.preheader, %loop.i.i1136
  %i.i.i = phi i64 [ %inext.i.i, %loop.i.i1136 ], [ %i.i.i.ph, %loop.i.i1136.preheader ]
  %sp.i.i = getelementptr inbounds i8, ptr %src3.i.i, i64 %i.i.i
  %c.i.i = load i8, ptr %sp.i.i, align 1
  %hi_s.i.i = add i8 %c.i.i, -65
  %is_hi.i.i = icmp ult i8 %hi_s.i.i, 26
  %lo_c.i.i = add i8 %c.i.i, 32
  %c2.i.i = select i1 %is_hi.i.i, i8 %lo_c.i.i, i8 %c.i.i
  %dp.i.i = getelementptr inbounds i8, ptr %dst.i.i, i64 %i.i.i
  store i8 %c2.i.i, ptr %dp.i.i, align 1
  %inext.i.i = add nuw nsw i64 %i.i.i, 1
  %exitcond.not.i605.i = icmp eq i64 %inext.i.i, %len.i603.i
  br i1 %exitcond.not.i605.i, label %finish.i.i, label %loop.i.i1136, !llvm.loop !363

finish.i.i:                                       ; preds = %loop.i.i1136, %vec.epilog.middle.block, %middle.block2090
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i600.i)
  %big.i.i606.i = icmp ugt i64 %len.i603.i, 2147483647
  br i1 %big.i.i606.i, label %oom.i.i622.i, label %chk_sso.i.i607.i

oom.i.i622.i:                                     ; preds = %alloc_heap.i.i608.i, %finish.i.i
  tail call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i607.i:                                 ; preds = %finish.i.i
  br i1 %short.i.i, label %pack_sso.i.i623.i, label %alloc_heap.i.i608.i

pack_sso.i.i623.i:                                ; preds = %chk_sso.i.i607.i
  %len32.i.i624.i = trunc i64 %w0.i601.i to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i600.i, i8 0, i64 16, i1 false)
  store i32 %len32.i.i624.i, ptr %sso.i.i600.i, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i600.i.4.sroa_idx, ptr nonnull align 1 %dst.i.i, i64 %len.i603.i, i1 false)
  %sso.i.i600.i.0.sso.i.i600.i.0.sso.i.i600.i.0.sso.i.i600.0.sso.i.i600.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i625.i = load i64, ptr %sso.i.i600.i, align 8
  %sso.i.i600.i.8.sso.i.i600.i.8.sso.i.i600.i.8.sso.i.i600.8.sso.i.i600.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i626.i = load i64, ptr %sso.i.i600.i.8.sroa_idx, align 8
  br label %archx_str_from_slice.exit.i618.i

alloc_heap.i.i608.i:                              ; preds = %chk_sso.i.i607.i
  %hp.i.i609.i = tail call noalias align 16 ptr @malloc(i64 %len.i603.i)
  %hnull.i.i610.i = icmp eq ptr %hp.i.i609.i, null
  br i1 %hnull.i.i610.i, label %oom.i.i622.i, label %copy_long.i.i611.i

copy_long.i.i611.i:                               ; preds = %alloc_heap.i.i608.i
  %hp_i.i.i612.i = ptrtoint ptr %hp.i.i609.i to i64
  %htagged.i.i613.i = or disjoint i64 %hp_i.i.i612.i, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i609.i, ptr nonnull align 1 %dst.i.i, i64 %len.i603.i, i1 false)
  %pref32.i.i614.i = load i32, ptr %hp.i.i609.i, align 16
  %pref64.i.i615.i = zext i32 %pref32.i.i614.i to i64
  %pref_sh.i.i616.i = shl nuw i64 %pref64.i.i615.i, 32
  %w0_out.i.i617.i = or disjoint i64 %pref_sh.i.i616.i, %len.i603.i
  br label %archx_str_from_slice.exit.i618.i

archx_str_from_slice.exit.i618.i:                 ; preds = %copy_long.i.i611.i, %pack_sso.i.i623.i
  %sso.i.0.sso.0.sso.0.sso.0.sw0.i.pn.i.i = phi i64 [ %sso.i.i600.i.0.sso.i.i600.i.0.sso.i.i600.i.0.sso.i.i600.0.sso.i.i600.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i625.i, %pack_sso.i.i623.i ], [ %w0_out.i.i617.i, %copy_long.i.i611.i ]
  %sso.i.8.sso.8.sso.8.sso.8.sw1.i.pn.i.i = phi i64 [ %sso.i.i600.i.8.sso.i.i600.i.8.sso.i.i600.i.8.sso.i.i600.8.sso.i.i600.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i626.i, %pack_sso.i.i623.i ], [ %htagged.i.i613.i, %copy_long.i.i611.i ]
  %ss0.i.pn.i.i = insertvalue %ArchxStr undef, i64 %sso.i.0.sso.0.sso.0.sso.0.sw0.i.pn.i.i, 0
  %common.ret.op.i.i619.i = insertvalue %ArchxStr %ss0.i.pn.i.i, i64 %sso.i.8.sso.8.sso.8.sso.8.sw1.i.pn.i.i, 1
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i600.i)
  br i1 %fits4.i.i, label %do_free.i621.i, label %archx_str_case.exit.i

do_free.i621.i:                                   ; preds = %archx_str_from_slice.exit.i618.i
  call void @free(ptr nonnull %dst.i.i)
  br label %archx_str_case.exit.i

archx_str_case.exit.i:                            ; preds = %do_free.i621.i, %archx_str_from_slice.exit.i618.i, %archx_str_strip_chars.exit.i
  %common.ret.op.i620.i = phi %ArchxStr [ zeroinitializer, %archx_str_strip_chars.exit.i ], [ %common.ret.op.i.i619.i, %do_free.i621.i ], [ %common.ret.op.i.i619.i, %archx_str_from_slice.exit.i618.i ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %tmp.i.i)
  call void @llvm.lifetime.end.p0(i64 64, ptr nonnull %sbuf.i.i)
  %t82.i1137 = icmp slt i64 %var.vocab.4.sroa.17.0837.i, 0
  %t84.i = tail call i64 @llvm.abs.i64(i64 %var.vocab.4.sroa.17.0837.i, i1 true)
  %t85.not.i = icmp ult i64 %var.vocab.4.sroa.0.0836.i, %t84.i
  br i1 %t85.not.i, label %push.store.26.i, label %push.calc.28.i

push.calc.28.i:                                   ; preds = %archx_str_case.exit.i
  %t87.i = icmp eq i64 %var.vocab.4.sroa.17.0837.i, 0
  %t88.i = shl nuw i64 %t84.i, 1
  %63 = tail call i64 @llvm.smin.i64(i64 %t88.i, i64 140737488355328)
  %t91.i1138 = select i1 %t87.i, i64 4, i64 %63
  %64 = add i64 %t91.i1138, -576460752303423488
  %t94.i1139 = icmp ult i64 %64, -1152921504606846976
  br i1 %t94.i1139, label %mul.oom.29.i, label %mul.ok.30.i

mul.oom.29.i:                                     ; preds = %push.calc.28.i
  tail call fastcc void @archx_oom_fail()
  unreachable

mul.ok.30.i:                                      ; preds = %push.calc.28.i
  %t93.i = shl nsw i64 %t91.i1138, 4
  %t96.i = tail call i64 @llvm.umax.i64(i64 %t93.i, i64 1)
  br i1 %t82.i1137, label %mul.ok.34.i, label %push.grow.from_heap.32.i

mul.ok.34.i:                                      ; preds = %mul.ok.30.i
  %t102.i = tail call noalias align 16 ptr @malloc(i64 %t96.i)
  %t103.i1144 = icmp eq ptr %t102.i, null
  br i1 %t103.i1144, label %alloc.oom.36.i, label %push.reg.copy.37.i

alloc.oom.36.i:                                   ; preds = %mul.ok.34.i
  tail call fastcc void @archx_oom_fail()
  unreachable

push.reg.copy.37.i:                               ; preds = %mul.ok.34.i
  %t98.i1145 = shl nuw nsw i64 %var.vocab.4.sroa.0.0836.i, 4
  tail call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(1) %t102.i, ptr noundef nonnull align 8 dereferenceable(1) %var.vocab.4.sroa.34.0838.i, i64 %t98.i1145, i1 false)
  br label %push.store.26.i

push.grow.from_heap.32.i:                         ; preds = %mul.ok.30.i
  %t108.i = tail call align 16 ptr @realloc(ptr %var.vocab.4.sroa.34.0838.i, i64 %t96.i)
  %t109.i = icmp eq ptr %t108.i, null
  br i1 %t109.i, label %realloc.oom.40.i, label %push.store.26.i

realloc.oom.40.i:                                 ; preds = %push.grow.from_heap.32.i
  tail call fastcc void @archx_oom_fail()
  unreachable

push.store.26.i:                                  ; preds = %push.grow.from_heap.32.i, %push.reg.copy.37.i, %archx_str_case.exit.i
  %var.vocab.4.sroa.17.2.i = phi i64 [ %var.vocab.4.sroa.17.0837.i, %archx_str_case.exit.i ], [ %t91.i1138, %push.reg.copy.37.i ], [ %t91.i1138, %push.grow.from_heap.32.i ]
  %var.vocab.4.sroa.34.2.i = phi ptr [ %var.vocab.4.sroa.34.0838.i, %archx_str_case.exit.i ], [ %t102.i, %push.reg.copy.37.i ], [ %t108.i, %push.grow.from_heap.32.i ]
  %t115.i = getelementptr inbounds %ArchxStr, ptr %var.vocab.4.sroa.34.2.i, i64 %var.vocab.4.sroa.0.0836.i
  %t77.elt.i = extractvalue %ArchxStr %common.ret.op.i620.i, 0
  store i64 %t77.elt.i, ptr %t115.i, align 8
  %t115.repack65.i = getelementptr inbounds %ArchxStr, ptr %var.vocab.4.sroa.34.2.i, i64 %var.vocab.4.sroa.0.0836.i, i32 1
  %t77.elt66.i = extractvalue %ArchxStr %common.ret.op.i620.i, 1
  store i64 %t77.elt66.i, ptr %t115.repack65.i, align 8
  %long.i93.i = icmp ult i64 %len.i603.i, 13
  %tag.i96.i = and i64 %w1.i602.i, 1
  %owned.not.i97.i = icmp eq i64 %tag.i96.i, 0
  %or.cond753.i = select i1 %long.i93.i, i1 true, i1 %owned.not.i97.i
  br i1 %or.cond753.i, label %archx_str_drop.exit101.i, label %do_free.i98.i

do_free.i98.i:                                    ; preds = %push.store.26.i
  %raw.i99.i = and i64 %w1.i602.i, -2
  %ptr.i100.i = inttoptr i64 %raw.i99.i to ptr
  tail call void @free(ptr %ptr.i100.i)
  br label %archx_str_drop.exit101.i

archx_str_drop.exit101.i:                         ; preds = %do_free.i98.i, %push.store.26.i
  %tag.i107.i = and i64 %sw1.i.i, 1
  %owned.not.i108.i = icmp eq i64 %tag.i107.i, 0
  %or.cond754.i = select i1 %sshort.i.i, i1 true, i1 %owned.not.i108.i
  br i1 %or.cond754.i, label %for.step.2.i, label %for.step.2.sink.split.i

for.step.2.sink.split.i:                          ; preds = %archx_str_drop.exit101.i, %push.store.10.i
  %sw1.i.sink.i = phi i64 [ %bw1.i.i, %push.store.10.i ], [ %sw1.i.i, %archx_str_drop.exit101.i ]
  %var.vocab.4.sroa.17.3.ph.i = phi i64 [ %var.vocab.4.sroa.17.1.i, %push.store.10.i ], [ %var.vocab.4.sroa.17.2.i, %archx_str_drop.exit101.i ]
  %var.vocab.4.sroa.34.3.ph.i = phi ptr [ %var.vocab.4.sroa.34.1.i, %push.store.10.i ], [ %var.vocab.4.sroa.34.2.i, %archx_str_drop.exit101.i ]
  %raw.i110.i = and i64 %sw1.i.sink.i, -2
  %ptr.i111.i = inttoptr i64 %raw.i110.i to ptr
  tail call void @free(ptr %ptr.i111.i)
  br label %for.step.2.i

for.step.2.i:                                     ; preds = %for.step.2.sink.split.i, %archx_str_drop.exit101.i, %push.store.10.i
  %var.vocab.4.sroa.17.3.i = phi i64 [ %var.vocab.4.sroa.17.1.i, %push.store.10.i ], [ %var.vocab.4.sroa.17.2.i, %archx_str_drop.exit101.i ], [ %var.vocab.4.sroa.17.3.ph.i, %for.step.2.sink.split.i ]
  %var.vocab.4.sroa.34.3.i = phi ptr [ %var.vocab.4.sroa.34.1.i, %push.store.10.i ], [ %var.vocab.4.sroa.34.2.i, %archx_str_drop.exit101.i ], [ %var.vocab.4.sroa.34.3.ph.i, %for.step.2.sink.split.i ]
  %var.vocab.4.sroa.0.3.i = add nuw nsw i64 %var.vocab.4.sroa.0.0836.i, 1
  %exitcond.not.i1140 = icmp eq i64 %var.vocab.4.sroa.0.3.i, 512
  br i1 %exitcond.not.i1140, label %overflow.ok.42.i, label %mod.ok.5.i

overflow.ok.42.i:                                 ; preds = %for.step.2.i
  %buf.i629.i = tail call noalias dereferenceable_or_null(20) ptr @malloc(i64 20)
  %bnull.i.i = icmp eq ptr %buf.i629.i, null
  br i1 %bnull.i.i, label %oom.i641.i, label %sloop.preheader.i.i

sloop.preheader.i.i:                              ; preds = %overflow.ok.42.i
  store <16 x i8> <i8 110, i8 111, i8 104, i8 116, i8 121, i8 112, i8 95, i8 115, i8 109, i8 101, i8 116, i8 115, i8 121, i8 115, i8 95, i8 120>, ptr %buf.i629.i, align 1
  %dp.16.i.i = getelementptr inbounds i8, ptr %buf.i629.i, i64 16
  store <4 x i8> <i8 104, i8 99, i8 114, i8 97>, ptr %dp.16.i.i, align 1
  %hp.i.i630.i = tail call noalias align 16 dereferenceable_or_null(20) ptr @malloc(i64 20)
  %hnull.i.i631.i = icmp eq ptr %hp.i.i630.i, null
  br i1 %hnull.i.i631.i, label %oom.i.i640.i, label %archx_str_slice.exit.i

oom.i641.i:                                       ; preds = %overflow.ok.42.i
  tail call fastcc void @archx_oom_fail()
  unreachable

oom.i.i640.i:                                     ; preds = %sloop.preheader.i.i
  tail call fastcc void @archx_oom_fail()
  unreachable

archx_str_slice.exit.i:                           ; preds = %sloop.preheader.i.i
  tail call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(20) %hp.i.i630.i, ptr noundef nonnull align 1 dereferenceable(20) %buf.i629.i, i64 20, i1 false)
  %pref32.i.i634.i = load i32, ptr %hp.i.i630.i, align 16
  tail call void @free(ptr nonnull %buf.i629.i)
  br label %for.body.44.i

for.body.44.i:                                    ; preds = %archx_region_rewind_root.exit.i, %archx_str_slice.exit.i
  %var.checksum.129.0878.i = phi i64 [ 0, %archx_str_slice.exit.i ], [ %var.checksum.129.3.lcssa941.i, %archx_region_rewind_root.exit.i ]
  %for.r.133.0877.i = phi i64 [ 0, %archx_str_slice.exit.i ], [ %t357.i, %archx_region_rewind_root.exit.i ]
  %cur.i.i.i = load ptr, ptr %func.region.i, align 8
  %end.i.i.i = load ptr, ptr %.fca.1.gep.i1133, align 8
  %cur_i.i.i.i = ptrtoint ptr %cur.i.i.i to i64
  %end_i.i.i.i = ptrtoint ptr %end.i.i.i to i64
  %rem.i.i.i = sub i64 %end_i.i.i.i, %cur_i.i.i.i
  %fits.not.i.i.i = icmp slt i64 %rem.i.i.i, 64
  br i1 %fits.not.i.i.i, label %fallback.i.i.i, label %fast.i.i.i

fast.i.i.i:                                       ; preds = %for.body.44.i
  %next.i.i.i = getelementptr inbounds i8, ptr %cur.i.i.i, i64 64
  store ptr %next.i.i.i, ptr %func.region.i, align 8
  br label %archx_dict_new.exit.i

fallback.i.i.i:                                   ; preds = %for.body.44.i
  %res.i.i.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %func.region.i, i64 64)
  %.pre.i.i = ptrtoint ptr %res.i.i.i to i64
  %cur.i.i645.pre.i = load ptr, ptr %func.region.i, align 8
  %end.i.i646.pre.i = load ptr, ptr %.fca.1.gep.i1133, align 8
  %.pre.i1143 = ptrtoint ptr %end.i.i646.pre.i to i64
  br label %archx_dict_new.exit.i

archx_dict_new.exit.i:                            ; preds = %fallback.i.i.i, %fast.i.i.i
  %end_i.i.i648.pre-phi.i = phi i64 [ %end_i.i.i.i, %fast.i.i.i ], [ %.pre.i1143, %fallback.i.i.i ]
  %cur.i.i645.i = phi ptr [ %next.i.i.i, %fast.i.i.i ], [ %cur.i.i645.pre.i, %fallback.i.i.i ]
  %rpi.pre-phi.i.i = phi i64 [ %cur_i.i.i.i, %fast.i.i.i ], [ %.pre.i.i, %fallback.i.i.i ]
  %common.ret.op.i.i642.i = phi ptr [ %cur.i.i.i, %fast.i.i.i ], [ %res.i.i.i, %fallback.i.i.i ]
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 16 dereferenceable(64) %common.ret.op.i.i642.i, i8 0, i64 64, i1 false)
  %r_reg_gep.i.i = getelementptr inbounds %ArchxDictHdr, ptr %common.ret.op.i.i642.i, i64 0, i32 3
  store ptr %func.region.i, ptr %r_reg_gep.i.i, align 8
  %r_meta_gep.i.i = getelementptr inbounds %ArchxDictHdr, ptr %common.ret.op.i.i642.i, i64 0, i32 7
  store i64 34359742465, ptr %r_meta_gep.i.i, align 8
  %cur_i.i.i647.i = ptrtoint ptr %cur.i.i645.i to i64
  %rem.i.i649.i = sub i64 %end_i.i.i648.pre-phi.i, %cur_i.i.i647.i
  %fits.not.i.i650.i = icmp slt i64 %rem.i.i649.i, 64
  br i1 %fits.not.i.i650.i, label %fallback.i.i659.i, label %fast.i.i651.i

fast.i.i651.i:                                    ; preds = %archx_dict_new.exit.i
  %next.i.i652.i = getelementptr inbounds i8, ptr %cur.i.i645.i, i64 64
  store ptr %next.i.i652.i, ptr %func.region.i, align 8
  br label %for.fast.cond.47.preheader.i

fallback.i.i659.i:                                ; preds = %archx_dict_new.exit.i
  %res.i.i660.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %func.region.i, i64 64)
  %.pre.i661.i = ptrtoint ptr %res.i.i660.i to i64
  br label %for.fast.cond.47.preheader.i

for.fast.cond.47.preheader.i:                     ; preds = %fallback.i.i659.i, %fast.i.i651.i
  %rpi.pre-phi.i653.i = phi i64 [ %cur_i.i.i647.i, %fast.i.i651.i ], [ %.pre.i661.i, %fallback.i.i659.i ]
  %common.ret.op.i.i654.i = phi ptr [ %cur.i.i645.i, %fast.i.i651.i ], [ %res.i.i660.i, %fallback.i.i659.i ]
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 16 dereferenceable(64) %common.ret.op.i.i654.i, i8 0, i64 64, i1 false)
  %r_reg_gep.i655.i = getelementptr inbounds %ArchxDictHdr, ptr %common.ret.op.i.i654.i, i64 0, i32 3
  store ptr %func.region.i, ptr %r_reg_gep.i655.i, align 8
  %r_meta_gep.i656.i = getelementptr inbounds %ArchxDictHdr, ptr %common.ret.op.i.i654.i, i64 0, i32 7
  store i64 2048, ptr %r_meta_gep.i656.i, align 8
  %t157.i = and i64 %rpi.pre-phi.i.i, -4
  %t158.i = inttoptr i64 %t157.i to ptr
  %t159.i = getelementptr inbounds %ArchxDictHdr, ptr %t158.i, i64 0, i32 6
  %ctrl_p.i = getelementptr inbounds %ArchxDictHdr, ptr %t158.i, i64 0, i32 4
  %is_z.i.i = icmp eq i64 %t157.i, 0
  %mask_p.i.i = getelementptr inbounds %ArchxDictHdr, ptr %t158.i, i64 0, i32 2
  %keys_p.i.i = getelementptr inbounds %ArchxDictHdr, ptr %t158.i, i64 0, i32 5
  %used_p.i = getelementptr inbounds %ArchxDictHdr, ptr %t158.i, i64 0, i32 1
  br label %for.fast.body.48.i

for.fast.body.48.i:                               ; preds = %archx_dict_upsert_str.exit, %for.fast.cond.47.preheader.i
  %for.i.141.0840.i = phi i64 [ 0, %for.fast.cond.47.preheader.i ], [ %t163.i, %archx_dict_upsert_str.exit ]
  %t152.i = getelementptr inbounds %ArchxStr, ptr %var.vocab.4.sroa.34.3.i, i64 %for.i.141.0840.i
  %t153.unpack.i = load i64, ptr %t152.i, align 8
  %t153.elt62.i = getelementptr inbounds %ArchxStr, ptr %var.vocab.4.sroa.34.3.i, i64 %for.i.141.0840.i, i32 1
  %t153.unpack63.i = load i64, ptr %t153.elt62.i, align 8
  %len.i.i1812 = and i64 %t153.unpack.i, 4294967295
  %short.i.i1813 = icmp ult i64 %len.i.i1812, 13
  br i1 %short.i.i1813, label %sso_hash.i.i, label %l_body.i.preheader.i

sso_hash.i.i:                                     ; preds = %for.fast.body.48.i
  %p0_raw.i.i = lshr i64 %t153.unpack.i, 32
  %le4.i.i = icmp ult i64 %len.i.i1812, 5
  br i1 %le4.i.i, label %sso_le4.i.i, label %sso_gt4.i.i

sso_le4.i.i:                                      ; preds = %sso_hash.i.i
  %sh0.i.i = shl nuw nsw i64 %len.i.i1812, 3
  %notmask1.i.i = shl nsw i64 -1, %sh0.i.i
  %m0.i.i = xor i64 %notmask1.i.i, -1
  %p0_4.i.i = and i64 %p0_raw.i.i, %m0.i.i
  br label %sso_mix.i.i

sso_gt4.i.i:                                      ; preds = %sso_hash.i.i
  %eq12.i.i = icmp eq i64 %len.i.i1812, 12
  br i1 %eq12.i.i, label %sso_mix.i.i, label %sso_mid.i.i

sso_mid.i.i:                                      ; preds = %sso_gt4.i.i
  %rem.i.i = shl nuw nsw i64 %len.i.i1812, 3
  %sh1.i.i = add nsw i64 %rem.i.i, -32
  %notmask.i.i = shl nsw i64 -1, %sh1.i.i
  %m1.i.i = xor i64 %notmask.i.i, -1
  %p1_m.i.i = and i64 %t153.unpack63.i, %m1.i.i
  br label %sso_mix.i.i

sso_mix.i.i:                                      ; preds = %sso_mid.i.i, %sso_gt4.i.i, %sso_le4.i.i
  %p0.i.i = phi i64 [ %p0_4.i.i, %sso_le4.i.i ], [ %p0_raw.i.i, %sso_mid.i.i ], [ %p0_raw.i.i, %sso_gt4.i.i ]
  %p1.i.i = phi i64 [ 0, %sso_le4.i.i ], [ %p1_m.i.i, %sso_mid.i.i ], [ %t153.unpack63.i, %sso_gt4.i.i ]
  %a0.i.i = mul i64 %p0.i.i, -7046029254386353131
  %a1.i.i = mul i64 %p1.i.i, -4417276706812531889
  %ax.i.i = xor i64 %a1.i.i, %a0.i.i
  %s1.i10.i.i = lshr i64 %ax.i.i, 30
  %65 = xor i64 %len.i.i1812, %s1.i10.i.i
  %x1.i11.i.i = xor i64 %65, %ax.i.i
  br label %archx_hash_str.exit.i

l_body.i.preheader.i:                             ; preds = %for.fast.body.48.i
  %raw.i.i = and i64 %t153.unpack63.i, -4
  %ptr.i.i = inttoptr i64 %raw.i.i to ptr
  %seed.i.i = mul i64 %len.i.i1812, -7046029254386353131
  %66 = add nsw i64 %len.i.i1812, -8
  %67 = icmp ult i64 %66, 8
  br i1 %67, label %l_tail_cond.i.preheader.i.unr-lcssa, label %l_body.i.preheader.i.new

l_body.i.preheader.i.new:                         ; preds = %l_body.i.preheader.i
  %68 = lshr i64 %66, 3
  %69 = add nuw nsw i64 %68, 1
  %unroll_iter = and i64 %69, 4611686018427387902
  br label %l_body.i.i

l_tail_cond.i.preheader.i.unr-lcssa:              ; preds = %l_body.i.i, %l_body.i.preheader.i
  %acc_next.i.i.lcssa.ph = phi i64 [ undef, %l_body.i.preheader.i ], [ %acc_next.i.i.1, %l_body.i.i ]
  %idx_next.i.i.lcssa.ph = phi i64 [ undef, %l_body.i.preheader.i ], [ %idx_next.i.i.1, %l_body.i.i ]
  %acc.i17.i.unr = phi i64 [ %seed.i.i, %l_body.i.preheader.i ], [ %acc_next.i.i.1, %l_body.i.i ]
  %idx.i16.i.unr = phi i64 [ 0, %l_body.i.preheader.i ], [ %idx_next.i.i.1, %l_body.i.i ]
  %70 = and i64 %66, 8
  %lcmp.mod.not.not = icmp eq i64 %70, 0
  br i1 %lcmp.mod.not.not, label %l_body.i.i.epil, label %l_tail_cond.i.preheader.i

l_body.i.i.epil:                                  ; preds = %l_tail_cond.i.preheader.i.unr-lcssa
  %lp.i.i1815.epil = getelementptr inbounds i8, ptr %ptr.i.i, i64 %idx.i16.i.unr
  %lane.i.i.epil = load i64, ptr %lp.i.i1815.epil, align 4
  %lm.i.i.epil = mul i64 %lane.i.i.epil, -4417276706812531889
  %lx.i.i.epil = xor i64 %lm.i.i.epil, %acc.i17.i.unr
  %s1.i2.i.i.epil = lshr i64 %lx.i.i.epil, 30
  %x1.i3.i.i.epil = xor i64 %s1.i2.i.i.epil, %lx.i.i.epil
  %m1.i4.i.i.epil = mul i64 %x1.i3.i.i.epil, -4658895280553007687
  %s2.i5.i.i.epil = lshr i64 %m1.i4.i.i.epil, 27
  %x2.i6.i.i.epil = xor i64 %s2.i5.i.i.epil, %m1.i4.i.i.epil
  %m2.i7.i.i.epil = mul i64 %x2.i6.i.i.epil, -7723592293110705685
  %s3.i8.i.i.epil = lshr i64 %m2.i7.i.i.epil, 31
  %x3.i9.i.i.epil = xor i64 %s3.i8.i.i.epil, %m2.i7.i.i.epil
  %acc_next.i.i.epil = add i64 %x3.i9.i.i.epil, %idx.i16.i.unr
  %idx_next.i.i.epil = add nuw nsw i64 %idx.i16.i.unr, 8
  br label %l_tail_cond.i.preheader.i

l_tail_cond.i.preheader.i:                        ; preds = %l_tail_cond.i.preheader.i.unr-lcssa, %l_body.i.i.epil
  %acc_next.i.i.lcssa = phi i64 [ %acc_next.i.i.lcssa.ph, %l_tail_cond.i.preheader.i.unr-lcssa ], [ %acc_next.i.i.epil, %l_body.i.i.epil ]
  %idx_next.i.i.lcssa = phi i64 [ %idx_next.i.i.lcssa.ph, %l_tail_cond.i.preheader.i.unr-lcssa ], [ %idx_next.i.i.epil, %l_body.i.i.epil ]
  %tmore.i19.i = icmp ult i64 %idx_next.i.i.lcssa, %len.i.i1812
  br i1 %tmore.i19.i, label %l_tail_body.i.i.preheader, label %l_done.i.i

l_tail_body.i.i.preheader:                        ; preds = %l_tail_cond.i.preheader.i
  %71 = sub i64 %t153.unpack.i, %idx_next.i.i.lcssa
  %xtraiter2176 = and i64 %71, 3
  %lcmp.mod2177.not = icmp eq i64 %xtraiter2176, 0
  br i1 %lcmp.mod2177.not, label %l_tail_body.i.i.prol.loopexit, label %l_tail_body.i.i.prol

l_tail_body.i.i.prol:                             ; preds = %l_tail_body.i.i.preheader, %l_tail_body.i.i.prol
  %tacc.i21.i.prol = phi i64 [ %tacc_next.i.i.prol, %l_tail_body.i.i.prol ], [ %acc_next.i.i.lcssa, %l_tail_body.i.i.preheader ]
  %ti.i20.i.prol = phi i64 [ %ti_next.i.i.prol, %l_tail_body.i.i.prol ], [ %idx_next.i.i.lcssa, %l_tail_body.i.i.preheader ]
  %prol.iter = phi i64 [ %prol.iter.next, %l_tail_body.i.i.prol ], [ 0, %l_tail_body.i.i.preheader ]
  %tp.i.i.prol = getelementptr inbounds i8, ptr %ptr.i.i, i64 %ti.i20.i.prol
  %tb.i.i.prol = load i8, ptr %tp.i.i.prol, align 1
  %tz.i.i.prol = zext i8 %tb.i.i.prol to i64
  %tx.i.i.prol = xor i64 %tacc.i21.i.prol, %tz.i.i.prol
  %tacc_next.i.i.prol = mul i64 %tx.i.i.prol, 1099511628211
  %ti_next.i.i.prol = add nuw nsw i64 %ti.i20.i.prol, 1
  %prol.iter.next = add i64 %prol.iter, 1
  %prol.iter.cmp.not = icmp eq i64 %prol.iter.next, %xtraiter2176
  br i1 %prol.iter.cmp.not, label %l_tail_body.i.i.prol.loopexit, label %l_tail_body.i.i.prol, !llvm.loop !364

l_tail_body.i.i.prol.loopexit:                    ; preds = %l_tail_body.i.i.prol, %l_tail_body.i.i.preheader
  %tacc_next.i.i.lcssa.unr = phi i64 [ undef, %l_tail_body.i.i.preheader ], [ %tacc_next.i.i.prol, %l_tail_body.i.i.prol ]
  %tacc.i21.i.unr = phi i64 [ %acc_next.i.i.lcssa, %l_tail_body.i.i.preheader ], [ %tacc_next.i.i.prol, %l_tail_body.i.i.prol ]
  %ti.i20.i.unr = phi i64 [ %idx_next.i.i.lcssa, %l_tail_body.i.i.preheader ], [ %ti_next.i.i.prol, %l_tail_body.i.i.prol ]
  %72 = sub i64 %idx_next.i.i.lcssa, %len.i.i1812
  %73 = icmp ugt i64 %72, -4
  br i1 %73, label %l_done.i.i, label %l_tail_body.i.i.preheader.new

l_tail_body.i.i.preheader.new:                    ; preds = %l_tail_body.i.i.prol.loopexit
  %invariant.gep = getelementptr i8, ptr %ptr.i.i, i64 1
  %invariant.gep2211 = getelementptr i8, ptr %ptr.i.i, i64 2
  %invariant.gep2213 = getelementptr i8, ptr %ptr.i.i, i64 3
  br label %l_tail_body.i.i

l_body.i.i:                                       ; preds = %l_body.i.i, %l_body.i.preheader.i.new
  %acc.i17.i = phi i64 [ %seed.i.i, %l_body.i.preheader.i.new ], [ %acc_next.i.i.1, %l_body.i.i ]
  %idx.i16.i = phi i64 [ 0, %l_body.i.preheader.i.new ], [ %idx_next.i.i.1, %l_body.i.i ]
  %niter = phi i64 [ 0, %l_body.i.preheader.i.new ], [ %niter.next.1, %l_body.i.i ]
  %lp.i.i1815 = getelementptr inbounds i8, ptr %ptr.i.i, i64 %idx.i16.i
  %lane.i.i = load i64, ptr %lp.i.i1815, align 4
  %lm.i.i = mul i64 %lane.i.i, -4417276706812531889
  %lx.i.i = xor i64 %lm.i.i, %acc.i17.i
  %s1.i2.i.i = lshr i64 %lx.i.i, 30
  %x1.i3.i.i = xor i64 %s1.i2.i.i, %lx.i.i
  %m1.i4.i.i = mul i64 %x1.i3.i.i, -4658895280553007687
  %s2.i5.i.i = lshr i64 %m1.i4.i.i, 27
  %x2.i6.i.i = xor i64 %s2.i5.i.i, %m1.i4.i.i
  %m2.i7.i.i = mul i64 %x2.i6.i.i, -7723592293110705685
  %s3.i8.i.i = lshr i64 %m2.i7.i.i, 31
  %x3.i9.i.i = xor i64 %s3.i8.i.i, %m2.i7.i.i
  %acc_next.i.i = add i64 %x3.i9.i.i, %idx.i16.i
  %idx_next.i.i = or disjoint i64 %idx.i16.i, 8
  %lp.i.i1815.1 = getelementptr inbounds i8, ptr %ptr.i.i, i64 %idx_next.i.i
  %lane.i.i.1 = load i64, ptr %lp.i.i1815.1, align 4
  %lm.i.i.1 = mul i64 %lane.i.i.1, -4417276706812531889
  %lx.i.i.1 = xor i64 %lm.i.i.1, %acc_next.i.i
  %s1.i2.i.i.1 = lshr i64 %lx.i.i.1, 30
  %x1.i3.i.i.1 = xor i64 %s1.i2.i.i.1, %lx.i.i.1
  %m1.i4.i.i.1 = mul i64 %x1.i3.i.i.1, -4658895280553007687
  %s2.i5.i.i.1 = lshr i64 %m1.i4.i.i.1, 27
  %x2.i6.i.i.1 = xor i64 %s2.i5.i.i.1, %m1.i4.i.i.1
  %m2.i7.i.i.1 = mul i64 %x2.i6.i.i.1, -7723592293110705685
  %s3.i8.i.i.1 = lshr i64 %m2.i7.i.i.1, 31
  %x3.i9.i.i.1 = xor i64 %s3.i8.i.i.1, %m2.i7.i.i.1
  %acc_next.i.i.1 = add i64 %x3.i9.i.i.1, %idx_next.i.i
  %idx_next.i.i.1 = add nuw nsw i64 %idx.i16.i, 16
  %niter.next.1 = add i64 %niter, 2
  %niter.ncmp.1.not = icmp eq i64 %niter.next.1, %unroll_iter
  br i1 %niter.ncmp.1.not, label %l_tail_cond.i.preheader.i.unr-lcssa, label %l_body.i.i

l_tail_body.i.i:                                  ; preds = %l_tail_body.i.i, %l_tail_body.i.i.preheader.new
  %tacc.i21.i = phi i64 [ %tacc.i21.i.unr, %l_tail_body.i.i.preheader.new ], [ %tacc_next.i.i.3, %l_tail_body.i.i ]
  %ti.i20.i = phi i64 [ %ti.i20.i.unr, %l_tail_body.i.i.preheader.new ], [ %ti_next.i.i.3, %l_tail_body.i.i ]
  %tp.i.i = getelementptr inbounds i8, ptr %ptr.i.i, i64 %ti.i20.i
  %tb.i.i = load i8, ptr %tp.i.i, align 1
  %tz.i.i = zext i8 %tb.i.i to i64
  %tx.i.i = xor i64 %tacc.i21.i, %tz.i.i
  %tacc_next.i.i = mul i64 %tx.i.i, 1099511628211
  %gep = getelementptr i8, ptr %invariant.gep, i64 %ti.i20.i
  %tb.i.i.1 = load i8, ptr %gep, align 1
  %tz.i.i.1 = zext i8 %tb.i.i.1 to i64
  %tx.i.i.1 = xor i64 %tacc_next.i.i, %tz.i.i.1
  %tacc_next.i.i.1 = mul i64 %tx.i.i.1, 1099511628211
  %gep2212 = getelementptr i8, ptr %invariant.gep2211, i64 %ti.i20.i
  %tb.i.i.2 = load i8, ptr %gep2212, align 1
  %tz.i.i.2 = zext i8 %tb.i.i.2 to i64
  %tx.i.i.2 = xor i64 %tacc_next.i.i.1, %tz.i.i.2
  %tacc_next.i.i.2 = mul i64 %tx.i.i.2, 1099511628211
  %gep2214 = getelementptr i8, ptr %invariant.gep2213, i64 %ti.i20.i
  %tb.i.i.3 = load i8, ptr %gep2214, align 1
  %tz.i.i.3 = zext i8 %tb.i.i.3 to i64
  %tx.i.i.3 = xor i64 %tacc_next.i.i.2, %tz.i.i.3
  %tacc_next.i.i.3 = mul i64 %tx.i.i.3, 1099511628211
  %ti_next.i.i.3 = add nuw nsw i64 %ti.i20.i, 4
  %exitcond.not.i1845.3 = icmp eq i64 %ti_next.i.i.3, %len.i.i1812
  br i1 %exitcond.not.i1845.3, label %l_done.i.i, label %l_tail_body.i.i

l_done.i.i:                                       ; preds = %l_tail_body.i.i.prol.loopexit, %l_tail_body.i.i, %l_tail_cond.i.preheader.i
  %tacc.i.lcssa.i = phi i64 [ %acc_next.i.i.lcssa, %l_tail_cond.i.preheader.i ], [ %tacc_next.i.i.lcssa.unr, %l_tail_body.i.i.prol.loopexit ], [ %tacc_next.i.i.3, %l_tail_body.i.i ]
  %s1.i.i.i = lshr i64 %tacc.i.lcssa.i, 30
  %x1.i.i.i = xor i64 %s1.i.i.i, %tacc.i.lcssa.i
  br label %archx_hash_str.exit.i

archx_hash_str.exit.i:                            ; preds = %l_done.i.i, %sso_mix.i.i
  %x1.i11.i.sink.i = phi i64 [ %x1.i11.i.i, %sso_mix.i.i ], [ %x1.i.i.i, %l_done.i.i ]
  %m1.i12.i.i = mul i64 %x1.i11.i.sink.i, -4658895280553007687
  %s2.i13.i.i = lshr i64 %m1.i12.i.i, 27
  %x2.i14.i.i = xor i64 %s2.i13.i.i, %m1.i12.i.i
  %m2.i15.i.i = mul i64 %x2.i14.i.i, -7723592293110705685
  %s3.i16.i.i = lshr i64 %m2.i15.i.i, 31
  %x3.i17.i.i = xor i64 %s3.i16.i.i, %m2.i15.i.i
  %ctrl0.i = load ptr, ptr %ctrl_p.i, align 8
  %uninit.i = icmp eq ptr %ctrl0.i, null
  br i1 %uninit.i, label %probe_insert_init.i, label %chk_probe_existing.i

chk_probe_existing.i:                             ; preds = %archx_hash_str.exit.i
  br i1 %is_z.i.i, label %archx_dict_find_h_str.exit.i, label %do_probe.i.i

do_probe.i.i:                                     ; preds = %chk_probe_existing.i
  %mask.i.i1817 = load i64, ptr %mask_p.i.i, align 8
  %keys.i.i1818 = load ptr, ptr %keys_p.i.i, align 8
  %74 = getelementptr i8, ptr %ctrl0.i, i64 %mask.i.i1817
  %idx_base.i.i = getelementptr i8, ptr %74, i64 17
  %h2_64.i.i = lshr i64 %m2.i15.i.i, 57
  %h2.i.i = trunc i64 %h2_64.i.i to i8
  %h2_ins.i.i = insertelement <16 x i8> poison, i8 %h2.i.i, i64 0
  %h2_vec.i.i = shufflevector <16 x i8> %h2_ins.i.i, <16 x i8> poison, <16 x i32> zeroinitializer
  %pos0.i.i = and i64 %mask.i.i1817, %x3.i17.i.i
  %bp_i.i.i.i = and i64 %t153.unpack63.i, -4
  %bp.i.i.i = inttoptr i64 %bp_i.i.i.i to ptr
  %bp4.i.i.i = getelementptr inbounds i8, ptr %bp.i.i.i, i64 4
  %rem.i.i.i1819 = add nsw i64 %len.i.i1812, -4
  br label %probe.i.i

probe.i.i:                                        ; preds = %next_grp.i.i, %do_probe.i.i
  %pos.i.i1820 = phi i64 [ %pos0.i.i, %do_probe.i.i ], [ %pos_next.i.i, %next_grp.i.i ]
  %step.i.i = phi i64 [ 0, %do_probe.i.i ], [ %step_next.i.i1843, %next_grp.i.i ]
  %avail.i.i = phi i64 [ -1, %do_probe.i.i ], [ %avail_cur.i.i, %next_grp.i.i ]
  %gp.i.i1821 = getelementptr inbounds i8, ptr %ctrl0.i, i64 %pos.i.i1820
  %grp.i.i1822 = load <16 x i8>, ptr %gp.i.i1821, align 1
  %mcmp.i.i = icmp eq <16 x i8> %grp.i.i1822, %h2_vec.i.i
  %mbits.i.i = bitcast <16 x i1> %mcmp.i.i to i16
  %has_m.not.i23.i = icmp eq i16 %mbits.i.i, 0
  br i1 %has_m.not.i23.i, label %chk_empty.i.i, label %chk_key.i.preheader.i

chk_key.i.preheader.i:                            ; preds = %probe.i.i
  %mmask0.i.i = zext i16 %mbits.i.i to i32
  br label %chk_key.i.i

chk_key.i.i:                                      ; preds = %mbit_cont.i.i, %chk_key.i.preheader.i
  %mmask.i24.i = phi i32 [ %mmask_next.i.i, %mbit_cont.i.i ], [ %mmask0.i.i, %chk_key.i.preheader.i ]
  %tz.i6.i = call i32 @llvm.cttz.i32(i32 %mmask.i24.i, i1 true), !range !366
  %tz64.i.i1823 = zext nneg i32 %tz.i6.i to i64
  %s_add.i.i1824 = add i64 %pos.i.i1820, %tz64.i.i1823
  %slot.i.i1825 = and i64 %s_add.i.i1824, %mask.i.i1817
  %ip.i.i1826 = getelementptr inbounds i32, ptr %idx_base.i.i, i64 %slot.i.i1825
  %didx32.i.i = load i32, ptr %ip.i.i1826, align 4
  %didx.i.i1827 = zext i32 %didx32.i.i to i64
  %kp.i.i1828 = getelementptr inbounds %ArchxStr, ptr %keys.i.i1818, i64 %didx.i.i1827
  %cand_k.unpack.i.i = load i64, ptr %kp.i.i1828, align 8
  %cand_k.elt1.i.i = getelementptr inbounds %ArchxStr, ptr %keys.i.i1818, i64 %didx.i.i1827, i32 1
  %cand_k.unpack2.i.i = load i64, ptr %cand_k.elt1.i.i, align 8
  %w0_eq.i.i.i = icmp eq i64 %cand_k.unpack.i.i, %t153.unpack.i
  br i1 %w0_eq.i.i.i, label %chk_len.i.i.i, label %mbit_cont.i.i

chk_len.i.i.i:                                    ; preds = %chk_key.i.i
  br i1 %short.i.i1813, label %cmp_short.i.i.i, label %cmp_long.i.i.i

cmp_short.i.i.i:                                  ; preds = %chk_len.i.i.i
  %eq_s.i.i.i = icmp eq i64 %cand_k.unpack2.i.i, %t153.unpack63.i
  br i1 %eq_s.i.i.i, label %found.i.i, label %mbit_cont.i.i

cmp_long.i.i.i:                                   ; preds = %chk_len.i.i.i
  %ap_i.i.i.i = and i64 %cand_k.unpack2.i.i, -4
  %same_ptr.i.i.i = icmp eq i64 %ap_i.i.i.i, %bp_i.i.i.i
  br i1 %same_ptr.i.i.i, label %found.i.i, label %archx_str_eq.exit.i.i

archx_str_eq.exit.i.i:                            ; preds = %cmp_long.i.i.i
  %ap.i.i.i = inttoptr i64 %ap_i.i.i.i to ptr
  %ap4.i.i.i = getelementptr inbounds i8, ptr %ap.i.i.i, i64 4
  %bcmp.i.i.i = call i32 @bcmp(ptr nonnull %ap4.i.i.i, ptr nonnull %bp4.i.i.i, i64 %rem.i.i.i1819)
  %eq_m.i.i.i = icmp eq i32 %bcmp.i.i.i, 0
  br i1 %eq_m.i.i.i, label %found.i.i, label %mbit_cont.i.i

mbit_cont.i.i:                                    ; preds = %archx_str_eq.exit.i.i, %cmp_short.i.i.i, %chk_key.i.i
  %mm1.i.i = add nsw i32 %mmask.i24.i, -1
  %mmask_next.i.i = and i32 %mm1.i.i, %mmask.i24.i
  %has_m.not.i.i = icmp eq i32 %mmask_next.i.i, 0
  br i1 %has_m.not.i.i, label %chk_empty.i.i, label %chk_key.i.i

chk_empty.i.i:                                    ; preds = %mbit_cont.i.i, %probe.i.i
  %need_a.i.i = icmp slt i64 %avail.i.i, 0
  br i1 %need_a.i.i, label %find_a.i.i, label %after_a.i.i

find_a.i.i:                                       ; preds = %chk_empty.i.i
  %acmp.i.i = icmp slt <16 x i8> %grp.i.i1822, zeroinitializer
  %abits16.i.i = bitcast <16 x i1> %acmp.i.i to i16
  %has_a0.not.i.i = icmp eq i16 %abits16.i.i, 0
  br i1 %has_a0.not.i.i, label %after_a.i.i, label %set_a.i.i

set_a.i.i:                                        ; preds = %find_a.i.i
  %75 = call i16 @llvm.cttz.i16(i16 %abits16.i.i, i1 true), !range !367
  %atz64.i.i = zext nneg i16 %75 to i64
  %as_add.i.i = add i64 %pos.i.i1820, %atz64.i.i
  %aslot.i.i = and i64 %as_add.i.i, %mask.i.i1817
  br label %after_a.i.i

after_a.i.i:                                      ; preds = %set_a.i.i, %find_a.i.i, %chk_empty.i.i
  %avail_cur.i.i = phi i64 [ %avail.i.i, %chk_empty.i.i ], [ -1, %find_a.i.i ], [ %aslot.i.i, %set_a.i.i ]
  %ecmp.i.i = icmp eq <16 x i8> %grp.i.i1822, <i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128>
  %ebits.i.i = bitcast <16 x i1> %ecmp.i.i to i16
  %has_e.not.i.i = icmp eq i16 %ebits.i.i, 0
  br i1 %has_e.not.i.i, label %next_grp.i.i, label %not_found_avail.i.i

next_grp.i.i:                                     ; preds = %after_a.i.i
  %step_next.i.i1843 = add i64 %step.i.i, 16
  %padd.i.i1844 = add i64 %step_next.i.i1843, %pos.i.i1820
  %pos_next.i.i = and i64 %padd.i.i1844, %mask.i.i1817
  br label %probe.i.i

found.i.i:                                        ; preds = %archx_str_eq.exit.i.i, %cmp_long.i.i.i, %cmp_short.i.i.i
  %f0.i.i = insertvalue { i64, i64 } poison, i64 %didx.i.i1827, 0
  %f1.i.i = insertvalue { i64, i64 } %f0.i.i, i64 %slot.i.i1825, 1
  br label %archx_dict_find_h_str.exit.i

not_found_avail.i.i:                              ; preds = %after_a.i.i
  %nf1.i.i = insertvalue { i64, i64 } { i64 -1, i64 poison }, i64 %avail_cur.i.i, 1
  br label %archx_dict_find_h_str.exit.i

archx_dict_find_h_str.exit.i:                     ; preds = %not_found_avail.i.i, %found.i.i, %chk_probe_existing.i
  %common.ret.op.i7.i = phi { i64, i64 } [ %f1.i.i, %found.i.i ], [ %nf1.i.i, %not_found_avail.i.i ], [ { i64 -1, i64 -1 }, %chk_probe_existing.i ]
  %found_idx.i = extractvalue { i64, i64 } %common.ret.op.i7.i, 0
  %avail_slot.i = extractvalue { i64, i64 } %common.ret.op.i7.i, 1
  %exists.i = icmp sgt i64 %found_idx.i, -1
  br i1 %exists.i, label %archx_dict_upsert_str.exit, label %chk_cap.i

chk_cap.i:                                        ; preds = %archx_dict_find_h_str.exit.i
  %used0.i = load i64, ptr %used_p.i, align 8
  %mask0.i = load i64, ptr %mask_p.i.i, align 8
  %scap0.i = add i64 %mask0.i, 1
  %u1.i = shl i64 %used0.i, 3
  %lhs.i = add i64 %u1.i, 8
  %rhs.i = mul i64 %scap0.i, 7
  %full.i = icmp sgt i64 %lhs.i, %rhs.i
  br i1 %full.i, label %probe_insert_init.i, label %fast_insert_prep.i

fast_insert_prep.i:                               ; preds = %chk_cap.i
  %keys_f.i = load ptr, ptr %keys_p.i.i, align 8
  %76 = getelementptr i8, ptr %ctrl0.i, i64 %mask0.i
  br label %iput_commit.i

probe_insert_init.i:                              ; preds = %chk_cap.i, %archx_hash_str.exit.i
  call fastcc void @archx_dict_grow(ptr nonnull %t158.i)
  %ctrl.i = load ptr, ptr %ctrl_p.i, align 8
  %mask.i = load i64, ptr %mask_p.i.i, align 8
  %keys.i = load ptr, ptr %keys_p.i.i, align 8
  %scap.i = add i64 %mask.i, 1
  %77 = getelementptr i8, ptr %ctrl.i, i64 %mask.i
  %pos25.i = and i64 %mask.i, %x3.i17.i.i
  %gp26.i = getelementptr inbounds i8, ptr %ctrl.i, i64 %pos25.i
  %grp27.i = load <16 x i8>, ptr %gp26.i, align 1
  %avail_cmp28.i = icmp slt <16 x i8> %grp27.i, zeroinitializer
  %abits29.i = bitcast <16 x i1> %avail_cmp28.i to i16
  %has_a.not30.i = icmp eq i16 %abits29.i, 0
  br i1 %has_a.not30.i, label %inext.i, label %iput.i

inext.i:                                          ; preds = %probe_insert_init.i, %inext.i
  %pos32.i = phi i64 [ %pos.i, %inext.i ], [ %pos25.i, %probe_insert_init.i ]
  %step31.i = phi i64 [ %step_next.i, %inext.i ], [ 0, %probe_insert_init.i ]
  %step_next.i = add i64 %step31.i, 16
  %padd.i = add i64 %step_next.i, %pos32.i
  %pos.i = and i64 %padd.i, %mask.i
  %gp.i = getelementptr inbounds i8, ptr %ctrl.i, i64 %pos.i
  %grp.i = load <16 x i8>, ptr %gp.i, align 1
  %avail_cmp.i = icmp slt <16 x i8> %grp.i, zeroinitializer
  %abits.i = bitcast <16 x i1> %avail_cmp.i to i16
  %has_a.not.i = icmp eq i16 %abits.i, 0
  br i1 %has_a.not.i, label %inext.i, label %iput.i

iput.i:                                           ; preds = %inext.i, %probe_insert_init.i
  %pos.lcssa.i = phi i64 [ %pos25.i, %probe_insert_init.i ], [ %pos.i, %inext.i ]
  %abits.lcssa.i = phi i16 [ %abits29.i, %probe_insert_init.i ], [ %abits.i, %inext.i ]
  %78 = call i16 @llvm.cttz.i16(i16 %abits.lcssa.i, i1 true), !range !367
  %tz64.i = zext nneg i16 %78 to i64
  %s_add.i = add i64 %pos.lcssa.i, %tz64.i
  %slot_g.i = and i64 %s_add.i, %mask.i
  %u_cur.pre.i = load i64, ptr %used_p.i, align 8
  br label %iput_commit.i

iput_commit.i:                                    ; preds = %iput.i, %fast_insert_prep.i
  %u_cur.i = phi i64 [ %used0.i, %fast_insert_prep.i ], [ %u_cur.pre.i, %iput.i ]
  %slot.i = phi i64 [ %avail_slot.i, %fast_insert_prep.i ], [ %slot_g.i, %iput.i ]
  %ctrl_c.i = phi ptr [ %ctrl0.i, %fast_insert_prep.i ], [ %ctrl.i, %iput.i ]
  %scap_c.i = phi i64 [ %scap0.i, %fast_insert_prep.i ], [ %scap.i, %iput.i ]
  %.pn.i = phi ptr [ %76, %fast_insert_prep.i ], [ %77, %iput.i ]
  %keys_c.i = phi ptr [ %keys_f.i, %fast_insert_prep.i ], [ %keys.i, %iput.i ]
  %h2_c.in.i = lshr i64 %m2.i15.i.i, 57
  %h2_c.i = trunc i64 %h2_c.in.i to i8
  %idx_base_c.i = getelementptr i8, ptr %.pn.i, i64 17
  %sp_c.i = getelementptr inbounds i8, ptr %ctrl_c.i, i64 %slot.i
  %old_cb.i = load i8, ptr %sp_c.i, align 1
  %was_empty.i = icmp eq i8 %old_cb.i, -128
  %u_inc.i = zext i1 %was_empty.i to i64
  %u_new.i = add i64 %u_cur.i, %u_inc.i
  store i64 %u_new.i, ptr %used_p.i, align 8
  store i8 %h2_c.i, ptr %sp_c.i, align 1
  %mir.i.i = icmp ult i64 %slot.i, 16
  br i1 %mir.i.i, label %do_mir.i.i, label %archx_dict_set_ctrl.exit.i

do_mir.i.i:                                       ; preds = %iput_commit.i
  %79 = getelementptr i8, ptr %ctrl_c.i, i64 %scap_c.i
  %mp.i.i = getelementptr i8, ptr %79, i64 %slot.i
  store i8 %h2_c.i, ptr %mp.i.i, align 1
  br label %archx_dict_set_ctrl.exit.i

archx_dict_set_ctrl.exit.i:                       ; preds = %do_mir.i.i, %iput_commit.i
  %d_idx.i = load i64, ptr %t158.i, align 8
  %d_new.i = add i64 %d_idx.i, 1
  store i64 %d_new.i, ptr %t158.i, align 8
  %ip.i = getelementptr inbounds i32, ptr %idx_base_c.i, i64 %slot.i
  %d_idx32.i = trunc i64 %d_idx.i to i32
  store i32 %d_idx32.i, ptr %ip.i, align 4
  %tag.i.i1829 = and i64 %t153.unpack63.i, 3
  %owned.not.i.i1830 = icmp eq i64 %tag.i.i1829, 0
  %or.cond.i1831 = select i1 %short.i.i1813, i1 true, i1 %owned.not.i.i1830
  br i1 %or.cond.i1831, label %archx_str_clone.exit.i1840, label %dup_heap.i.i1832

dup_heap.i.i1832:                                 ; preds = %archx_dict_set_ctrl.exit.i
  %dst.i.i1833 = call noalias align 16 ptr @malloc(i64 %len.i.i1812)
  %isnull.i.i1834 = icmp eq ptr %dst.i.i1833, null
  br i1 %isnull.i.i1834, label %oom.i.i1842, label %copy.i.i1835

oom.i.i1842:                                      ; preds = %dup_heap.i.i1832
  call fastcc void @archx_oom_fail()
  unreachable

copy.i.i1835:                                     ; preds = %dup_heap.i.i1832
  %src_i.i.i1836 = and i64 %t153.unpack63.i, -4
  %src.i.i1837 = inttoptr i64 %src_i.i.i1836 to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i.i1833, ptr nonnull align 4 %src.i.i1837, i64 %len.i.i1812, i1 false)
  %dst_i.i.i1838 = ptrtoint ptr %dst.i.i1833 to i64
  %tagged.i.i1839 = or disjoint i64 %dst_i.i.i1838, 1
  br label %archx_str_clone.exit.i1840

archx_str_clone.exit.i1840:                       ; preds = %copy.i.i1835, %archx_dict_set_ctrl.exit.i
  %stored_k.elt2.pre-phi.i = phi i64 [ %t153.unpack63.i, %archx_dict_set_ctrl.exit.i ], [ %tagged.i.i1839, %copy.i.i1835 ]
  %kp.i = getelementptr inbounds %ArchxStr, ptr %keys_c.i, i64 %d_idx.i
  store i64 %t153.unpack.i, ptr %kp.i, align 8
  %kp.repack1.i = getelementptr inbounds %ArchxStr, ptr %keys_c.i, i64 %d_idx.i, i32 1
  store i64 %stored_k.elt2.pre-phi.i, ptr %kp.repack1.i, align 8
  br label %archx_dict_upsert_str.exit

archx_dict_upsert_str.exit:                       ; preds = %archx_dict_find_h_str.exit.i, %archx_str_clone.exit.i1840
  %found_idx.pn.i = phi i64 [ %d_idx.i, %archx_str_clone.exit.i1840 ], [ %found_idx.i, %archx_dict_find_h_str.exit.i ]
  %t160.i = load ptr, ptr %t159.i, align 8
  %t161.i = getelementptr inbounds i64, ptr %t160.i, i64 %found_idx.pn.i
  store i64 1, ptr %t161.i, align 8
  %t163.i = add nuw nsw i64 %for.i.141.0840.i, 1
  %exitcond917.not.i = icmp eq i64 %t163.i, 512
  br i1 %exitcond917.not.i, label %for.end.53.i, label %for.fast.body.48.i

for.end.53.i:                                     ; preds = %archx_dict_upsert_str.exit
  %t194.i = mul nuw nsw i64 %for.r.133.0877.i, 19
  %raw.i671.i = and i64 %rpi.pre-phi.i653.i, -4
  %hdr.i.i = inttoptr i64 %raw.i671.i to ptr
  %ctrl_p.i.i = getelementptr inbounds %ArchxDictHdr, ptr %hdr.i.i, i64 0, i32 4
  %is_z.i.i.i = icmp eq i64 %raw.i671.i, 0
  %mask_p.i.i.i = getelementptr inbounds %ArchxDictHdr, ptr %hdr.i.i, i64 0, i32 2
  %keys_p.i.i.i = getelementptr inbounds %ArchxDictHdr, ptr %hdr.i.i, i64 0, i32 5
  %used_p.i.i = getelementptr inbounds %ArchxDictHdr, ptr %hdr.i.i, i64 0, i32 1
  br label %nidx.ok.67.i

for.cond.79.preheader.i:                          ; preds = %archx_str_drop.exit123.i
  %t269.i = mul nuw nsw i64 %for.r.133.0877.i, 7
  br label %nidx.ok.90.i

nidx.ok.67.i:                                     ; preds = %archx_str_drop.exit123.i, %for.end.53.i
  %for.step.187.0851.i = phi i64 [ 0, %for.end.53.i ], [ %t260.i, %archx_str_drop.exit123.i ]
  %t192.i = mul nuw nsw i64 %for.step.187.0851.i, 73
  %t197.i = add nuw nsw i64 %t192.i, %t194.i
  %t205.i = and i64 %t197.i, 511
  %t220.i = getelementptr inbounds %ArchxStr, ptr %var.vocab.4.sroa.34.3.i, i64 %t205.i
  %t221.unpack.i = load i64, ptr %t220.i, align 8
  %80 = insertvalue %ArchxStr poison, i64 %t221.unpack.i, 0
  %t221.elt59.i = getelementptr inbounds %ArchxStr, ptr %var.vocab.4.sroa.34.3.i, i64 %t205.i, i32 1
  %t221.unpack60.i = load i64, ptr %t221.elt59.i, align 8
  %t22161.i = insertvalue %ArchxStr %80, i64 %t221.unpack60.i, 1
  %len.i663.i = and i64 %t221.unpack.i, 4294967295
  %long.i664.i = icmp ult i64 %len.i663.i, 13
  %tag.i667.i = and i64 %t221.unpack60.i, 3
  %owned.not.i668.i = icmp eq i64 %tag.i667.i, 0
  %or.cond755.i = select i1 %long.i664.i, i1 true, i1 %owned.not.i668.i
  br i1 %or.cond755.i, label %archx_str_clone.exit.i, label %dup_heap.i.i

dup_heap.i.i:                                     ; preds = %nidx.ok.67.i
  %dst.i669.i = call noalias align 16 ptr @malloc(i64 %len.i663.i)
  %isnull.i.i = icmp eq ptr %dst.i669.i, null
  br i1 %isnull.i.i, label %oom.i670.i, label %copy.i.i

oom.i670.i:                                       ; preds = %dup_heap.i.i
  call fastcc void @archx_oom_fail()
  unreachable

copy.i.i:                                         ; preds = %dup_heap.i.i
  %src_i.i.i = and i64 %t221.unpack60.i, -4
  %src.i.i = inttoptr i64 %src_i.i.i to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i669.i, ptr nonnull align 4 %src.i.i, i64 %len.i663.i, i1 false)
  %dst_i.i.i = ptrtoint ptr %dst.i669.i to i64
  %tagged.i.i = or disjoint i64 %dst_i.i.i, 1
  %out.i.i = insertvalue %ArchxStr %t22161.i, i64 %tagged.i.i, 1
  br label %archx_str_clone.exit.i

archx_str_clone.exit.i:                           ; preds = %copy.i.i, %nidx.ok.67.i
  %common.ret.op.i665.i = phi %ArchxStr [ %out.i.i, %copy.i.i ], [ %t22161.i, %nidx.ok.67.i ]
  %w0.i.i.i.i = extractvalue %ArchxStr %common.ret.op.i665.i, 0
  %w1.i.i.i.i = extractvalue %ArchxStr %common.ret.op.i665.i, 1
  %len.i.i.i.i = and i64 %w0.i.i.i.i, 4294967295
  %short.i.i.i.i = icmp ult i64 %len.i.i.i.i, 13
  br i1 %short.i.i.i.i, label %sso_hash.i.i.i.i, label %l_body.i.i.i.preheader.i

sso_hash.i.i.i.i:                                 ; preds = %archx_str_clone.exit.i
  %p0_raw.i.i.i.i = lshr i64 %w0.i.i.i.i, 32
  %le4.i.i.i.i = icmp ult i64 %len.i.i.i.i, 5
  br i1 %le4.i.i.i.i, label %sso_le4.i.i.i.i, label %sso_gt4.i.i.i.i

sso_le4.i.i.i.i:                                  ; preds = %sso_hash.i.i.i.i
  %sh0.i.i.i.i = shl nuw nsw i64 %len.i.i.i.i, 3
  %notmask1.i.i.i.i = shl nsw i64 -1, %sh0.i.i.i.i
  %m0.i.i.i.i = xor i64 %notmask1.i.i.i.i, -1
  %p0_4.i.i.i.i = and i64 %p0_raw.i.i.i.i, %m0.i.i.i.i
  br label %sso_mix.i.i.i.i

sso_gt4.i.i.i.i:                                  ; preds = %sso_hash.i.i.i.i
  %eq12.i.i.i.i = icmp eq i64 %len.i.i.i.i, 12
  br i1 %eq12.i.i.i.i, label %sso_mix.i.i.i.i, label %sso_mid.i.i.i.i

sso_mid.i.i.i.i:                                  ; preds = %sso_gt4.i.i.i.i
  %rem.i.i.i.i = shl nuw nsw i64 %len.i.i.i.i, 3
  %sh1.i.i.i.i = add nsw i64 %rem.i.i.i.i, -32
  %notmask.i.i.i.i = shl nsw i64 -1, %sh1.i.i.i.i
  %m1.i.i.i.i = xor i64 %notmask.i.i.i.i, -1
  %p1_m.i.i.i.i = and i64 %w1.i.i.i.i, %m1.i.i.i.i
  br label %sso_mix.i.i.i.i

sso_mix.i.i.i.i:                                  ; preds = %sso_mid.i.i.i.i, %sso_gt4.i.i.i.i, %sso_le4.i.i.i.i
  %p0.i.i.i.i = phi i64 [ %p0_4.i.i.i.i, %sso_le4.i.i.i.i ], [ %p0_raw.i.i.i.i, %sso_mid.i.i.i.i ], [ %p0_raw.i.i.i.i, %sso_gt4.i.i.i.i ]
  %p1.i.i.i.i = phi i64 [ 0, %sso_le4.i.i.i.i ], [ %p1_m.i.i.i.i, %sso_mid.i.i.i.i ], [ %w1.i.i.i.i, %sso_gt4.i.i.i.i ]
  %a0.i.i.i.i = mul i64 %p0.i.i.i.i, -7046029254386353131
  %a1.i.i.i.i = mul i64 %p1.i.i.i.i, -4417276706812531889
  %ax.i.i.i.i = xor i64 %a1.i.i.i.i, %a0.i.i.i.i
  %s1.i10.i.i.i.i = lshr i64 %ax.i.i.i.i, 30
  %81 = xor i64 %len.i.i.i.i, %s1.i10.i.i.i.i
  %x1.i11.i.i.i.i = xor i64 %81, %ax.i.i.i.i
  br label %archx_hash_str.exit.i.i.i

l_body.i.i.i.preheader.i:                         ; preds = %archx_str_clone.exit.i
  %raw.i.i.i.i = and i64 %w1.i.i.i.i, -4
  %ptr.i.i.i.i = inttoptr i64 %raw.i.i.i.i to ptr
  %seed.i.i.i.i = mul i64 %len.i.i.i.i, -7046029254386353131
  %82 = add nsw i64 %len.i.i.i.i, -8
  %83 = icmp ult i64 %82, 8
  br i1 %83, label %l_tail_cond.i.i.i.preheader.i.unr-lcssa, label %l_body.i.i.i.preheader.i.new

l_body.i.i.i.preheader.i.new:                     ; preds = %l_body.i.i.i.preheader.i
  %84 = lshr i64 %82, 3
  %85 = add nuw nsw i64 %84, 1
  %unroll_iter2182 = and i64 %85, 4611686018427387902
  br label %l_body.i.i.i.i

l_tail_cond.i.i.i.preheader.i.unr-lcssa:          ; preds = %l_body.i.i.i.i, %l_body.i.i.i.preheader.i
  %acc_next.i.i.i.i.lcssa.ph = phi i64 [ undef, %l_body.i.i.i.preheader.i ], [ %acc_next.i.i.i.i.1, %l_body.i.i.i.i ]
  %idx_next.i.i.i.i.lcssa.ph = phi i64 [ undef, %l_body.i.i.i.preheader.i ], [ %idx_next.i.i.i.i.1, %l_body.i.i.i.i ]
  %acc.i.i.i843.i.unr = phi i64 [ %seed.i.i.i.i, %l_body.i.i.i.preheader.i ], [ %acc_next.i.i.i.i.1, %l_body.i.i.i.i ]
  %idx.i.i.i842.i.unr = phi i64 [ 0, %l_body.i.i.i.preheader.i ], [ %idx_next.i.i.i.i.1, %l_body.i.i.i.i ]
  %86 = and i64 %82, 8
  %lcmp.mod2179.not.not = icmp eq i64 %86, 0
  br i1 %lcmp.mod2179.not.not, label %l_body.i.i.i.i.epil, label %l_tail_cond.i.i.i.preheader.i

l_body.i.i.i.i.epil:                              ; preds = %l_tail_cond.i.i.i.preheader.i.unr-lcssa
  %lp.i.i.i.i.epil = getelementptr inbounds i8, ptr %ptr.i.i.i.i, i64 %idx.i.i.i842.i.unr
  %lane.i.i.i.i.epil = load i64, ptr %lp.i.i.i.i.epil, align 4
  %lm.i.i.i.i.epil = mul i64 %lane.i.i.i.i.epil, -4417276706812531889
  %lx.i.i.i.i.epil = xor i64 %lm.i.i.i.i.epil, %acc.i.i.i843.i.unr
  %s1.i2.i.i.i.i.epil = lshr i64 %lx.i.i.i.i.epil, 30
  %x1.i3.i.i.i.i.epil = xor i64 %s1.i2.i.i.i.i.epil, %lx.i.i.i.i.epil
  %m1.i4.i.i.i.i.epil = mul i64 %x1.i3.i.i.i.i.epil, -4658895280553007687
  %s2.i5.i.i.i.i.epil = lshr i64 %m1.i4.i.i.i.i.epil, 27
  %x2.i6.i.i.i.i.epil = xor i64 %s2.i5.i.i.i.i.epil, %m1.i4.i.i.i.i.epil
  %m2.i7.i.i.i.i.epil = mul i64 %x2.i6.i.i.i.i.epil, -7723592293110705685
  %s3.i8.i.i.i.i.epil = lshr i64 %m2.i7.i.i.i.i.epil, 31
  %x3.i9.i.i.i.i.epil = xor i64 %s3.i8.i.i.i.i.epil, %m2.i7.i.i.i.i.epil
  %acc_next.i.i.i.i.epil = add i64 %x3.i9.i.i.i.i.epil, %idx.i.i.i842.i.unr
  %idx_next.i.i.i.i.epil = add nuw nsw i64 %idx.i.i.i842.i.unr, 8
  br label %l_tail_cond.i.i.i.preheader.i

l_tail_cond.i.i.i.preheader.i:                    ; preds = %l_tail_cond.i.i.i.preheader.i.unr-lcssa, %l_body.i.i.i.i.epil
  %acc_next.i.i.i.i.lcssa = phi i64 [ %acc_next.i.i.i.i.lcssa.ph, %l_tail_cond.i.i.i.preheader.i.unr-lcssa ], [ %acc_next.i.i.i.i.epil, %l_body.i.i.i.i.epil ]
  %idx_next.i.i.i.i.lcssa = phi i64 [ %idx_next.i.i.i.i.lcssa.ph, %l_tail_cond.i.i.i.preheader.i.unr-lcssa ], [ %idx_next.i.i.i.i.epil, %l_body.i.i.i.i.epil ]
  %tmore.i.i.i845.i = icmp ult i64 %idx_next.i.i.i.i.lcssa, %len.i.i.i.i
  br i1 %tmore.i.i.i845.i, label %l_tail_body.i.i.i.i.preheader, label %l_done.i.i.i.i

l_tail_body.i.i.i.i.preheader:                    ; preds = %l_tail_cond.i.i.i.preheader.i
  %87 = sub i64 %w0.i.i.i.i, %idx_next.i.i.i.i.lcssa
  %xtraiter2184 = and i64 %87, 3
  %lcmp.mod2185.not = icmp eq i64 %xtraiter2184, 0
  br i1 %lcmp.mod2185.not, label %l_tail_body.i.i.i.i.prol.loopexit, label %l_tail_body.i.i.i.i.prol

l_tail_body.i.i.i.i.prol:                         ; preds = %l_tail_body.i.i.i.i.preheader, %l_tail_body.i.i.i.i.prol
  %tacc.i.i.i847.i.prol = phi i64 [ %tacc_next.i.i.i.i.prol, %l_tail_body.i.i.i.i.prol ], [ %acc_next.i.i.i.i.lcssa, %l_tail_body.i.i.i.i.preheader ]
  %ti.i.i.i846.i.prol = phi i64 [ %ti_next.i.i.i.i.prol, %l_tail_body.i.i.i.i.prol ], [ %idx_next.i.i.i.i.lcssa, %l_tail_body.i.i.i.i.preheader ]
  %prol.iter2186 = phi i64 [ %prol.iter2186.next, %l_tail_body.i.i.i.i.prol ], [ 0, %l_tail_body.i.i.i.i.preheader ]
  %tp.i.i.i.i.prol = getelementptr inbounds i8, ptr %ptr.i.i.i.i, i64 %ti.i.i.i846.i.prol
  %tb.i.i.i.i.prol = load i8, ptr %tp.i.i.i.i.prol, align 1
  %tz.i.i.i.i.prol = zext i8 %tb.i.i.i.i.prol to i64
  %tx.i.i.i.i.prol = xor i64 %tacc.i.i.i847.i.prol, %tz.i.i.i.i.prol
  %tacc_next.i.i.i.i.prol = mul i64 %tx.i.i.i.i.prol, 1099511628211
  %ti_next.i.i.i.i.prol = add nuw nsw i64 %ti.i.i.i846.i.prol, 1
  %prol.iter2186.next = add i64 %prol.iter2186, 1
  %prol.iter2186.cmp.not = icmp eq i64 %prol.iter2186.next, %xtraiter2184
  br i1 %prol.iter2186.cmp.not, label %l_tail_body.i.i.i.i.prol.loopexit, label %l_tail_body.i.i.i.i.prol, !llvm.loop !368

l_tail_body.i.i.i.i.prol.loopexit:                ; preds = %l_tail_body.i.i.i.i.prol, %l_tail_body.i.i.i.i.preheader
  %tacc_next.i.i.i.i.lcssa.unr = phi i64 [ undef, %l_tail_body.i.i.i.i.preheader ], [ %tacc_next.i.i.i.i.prol, %l_tail_body.i.i.i.i.prol ]
  %tacc.i.i.i847.i.unr = phi i64 [ %acc_next.i.i.i.i.lcssa, %l_tail_body.i.i.i.i.preheader ], [ %tacc_next.i.i.i.i.prol, %l_tail_body.i.i.i.i.prol ]
  %ti.i.i.i846.i.unr = phi i64 [ %idx_next.i.i.i.i.lcssa, %l_tail_body.i.i.i.i.preheader ], [ %ti_next.i.i.i.i.prol, %l_tail_body.i.i.i.i.prol ]
  %88 = sub i64 %idx_next.i.i.i.i.lcssa, %len.i.i.i.i
  %89 = icmp ugt i64 %88, -4
  br i1 %89, label %l_done.i.i.i.i, label %l_tail_body.i.i.i.i.preheader.new

l_tail_body.i.i.i.i.preheader.new:                ; preds = %l_tail_body.i.i.i.i.prol.loopexit
  %invariant.gep2215 = getelementptr i8, ptr %ptr.i.i.i.i, i64 1
  %invariant.gep2217 = getelementptr i8, ptr %ptr.i.i.i.i, i64 2
  %invariant.gep2219 = getelementptr i8, ptr %ptr.i.i.i.i, i64 3
  br label %l_tail_body.i.i.i.i

l_body.i.i.i.i:                                   ; preds = %l_body.i.i.i.i, %l_body.i.i.i.preheader.i.new
  %acc.i.i.i843.i = phi i64 [ %seed.i.i.i.i, %l_body.i.i.i.preheader.i.new ], [ %acc_next.i.i.i.i.1, %l_body.i.i.i.i ]
  %idx.i.i.i842.i = phi i64 [ 0, %l_body.i.i.i.preheader.i.new ], [ %idx_next.i.i.i.i.1, %l_body.i.i.i.i ]
  %niter2183 = phi i64 [ 0, %l_body.i.i.i.preheader.i.new ], [ %niter2183.next.1, %l_body.i.i.i.i ]
  %lp.i.i.i.i = getelementptr inbounds i8, ptr %ptr.i.i.i.i, i64 %idx.i.i.i842.i
  %lane.i.i.i.i = load i64, ptr %lp.i.i.i.i, align 4
  %lm.i.i.i.i = mul i64 %lane.i.i.i.i, -4417276706812531889
  %lx.i.i.i.i = xor i64 %lm.i.i.i.i, %acc.i.i.i843.i
  %s1.i2.i.i.i.i = lshr i64 %lx.i.i.i.i, 30
  %x1.i3.i.i.i.i = xor i64 %s1.i2.i.i.i.i, %lx.i.i.i.i
  %m1.i4.i.i.i.i = mul i64 %x1.i3.i.i.i.i, -4658895280553007687
  %s2.i5.i.i.i.i = lshr i64 %m1.i4.i.i.i.i, 27
  %x2.i6.i.i.i.i = xor i64 %s2.i5.i.i.i.i, %m1.i4.i.i.i.i
  %m2.i7.i.i.i.i = mul i64 %x2.i6.i.i.i.i, -7723592293110705685
  %s3.i8.i.i.i.i = lshr i64 %m2.i7.i.i.i.i, 31
  %x3.i9.i.i.i.i = xor i64 %s3.i8.i.i.i.i, %m2.i7.i.i.i.i
  %acc_next.i.i.i.i = add i64 %x3.i9.i.i.i.i, %idx.i.i.i842.i
  %idx_next.i.i.i.i = or disjoint i64 %idx.i.i.i842.i, 8
  %lp.i.i.i.i.1 = getelementptr inbounds i8, ptr %ptr.i.i.i.i, i64 %idx_next.i.i.i.i
  %lane.i.i.i.i.1 = load i64, ptr %lp.i.i.i.i.1, align 4
  %lm.i.i.i.i.1 = mul i64 %lane.i.i.i.i.1, -4417276706812531889
  %lx.i.i.i.i.1 = xor i64 %lm.i.i.i.i.1, %acc_next.i.i.i.i
  %s1.i2.i.i.i.i.1 = lshr i64 %lx.i.i.i.i.1, 30
  %x1.i3.i.i.i.i.1 = xor i64 %s1.i2.i.i.i.i.1, %lx.i.i.i.i.1
  %m1.i4.i.i.i.i.1 = mul i64 %x1.i3.i.i.i.i.1, -4658895280553007687
  %s2.i5.i.i.i.i.1 = lshr i64 %m1.i4.i.i.i.i.1, 27
  %x2.i6.i.i.i.i.1 = xor i64 %s2.i5.i.i.i.i.1, %m1.i4.i.i.i.i.1
  %m2.i7.i.i.i.i.1 = mul i64 %x2.i6.i.i.i.i.1, -7723592293110705685
  %s3.i8.i.i.i.i.1 = lshr i64 %m2.i7.i.i.i.i.1, 31
  %x3.i9.i.i.i.i.1 = xor i64 %s3.i8.i.i.i.i.1, %m2.i7.i.i.i.i.1
  %acc_next.i.i.i.i.1 = add i64 %x3.i9.i.i.i.i.1, %idx_next.i.i.i.i
  %idx_next.i.i.i.i.1 = add nuw nsw i64 %idx.i.i.i842.i, 16
  %niter2183.next.1 = add i64 %niter2183, 2
  %niter2183.ncmp.1.not = icmp eq i64 %niter2183.next.1, %unroll_iter2182
  br i1 %niter2183.ncmp.1.not, label %l_tail_cond.i.i.i.preheader.i.unr-lcssa, label %l_body.i.i.i.i

l_tail_body.i.i.i.i:                              ; preds = %l_tail_body.i.i.i.i, %l_tail_body.i.i.i.i.preheader.new
  %tacc.i.i.i847.i = phi i64 [ %tacc.i.i.i847.i.unr, %l_tail_body.i.i.i.i.preheader.new ], [ %tacc_next.i.i.i.i.3, %l_tail_body.i.i.i.i ]
  %ti.i.i.i846.i = phi i64 [ %ti.i.i.i846.i.unr, %l_tail_body.i.i.i.i.preheader.new ], [ %ti_next.i.i.i.i.3, %l_tail_body.i.i.i.i ]
  %tp.i.i.i.i = getelementptr inbounds i8, ptr %ptr.i.i.i.i, i64 %ti.i.i.i846.i
  %tb.i.i.i.i = load i8, ptr %tp.i.i.i.i, align 1
  %tz.i.i.i.i = zext i8 %tb.i.i.i.i to i64
  %tx.i.i.i.i = xor i64 %tacc.i.i.i847.i, %tz.i.i.i.i
  %tacc_next.i.i.i.i = mul i64 %tx.i.i.i.i, 1099511628211
  %gep2216 = getelementptr i8, ptr %invariant.gep2215, i64 %ti.i.i.i846.i
  %tb.i.i.i.i.1 = load i8, ptr %gep2216, align 1
  %tz.i.i.i.i.1 = zext i8 %tb.i.i.i.i.1 to i64
  %tx.i.i.i.i.1 = xor i64 %tacc_next.i.i.i.i, %tz.i.i.i.i.1
  %tacc_next.i.i.i.i.1 = mul i64 %tx.i.i.i.i.1, 1099511628211
  %gep2218 = getelementptr i8, ptr %invariant.gep2217, i64 %ti.i.i.i846.i
  %tb.i.i.i.i.2 = load i8, ptr %gep2218, align 1
  %tz.i.i.i.i.2 = zext i8 %tb.i.i.i.i.2 to i64
  %tx.i.i.i.i.2 = xor i64 %tacc_next.i.i.i.i.1, %tz.i.i.i.i.2
  %tacc_next.i.i.i.i.2 = mul i64 %tx.i.i.i.i.2, 1099511628211
  %gep2220 = getelementptr i8, ptr %invariant.gep2219, i64 %ti.i.i.i846.i
  %tb.i.i.i.i.3 = load i8, ptr %gep2220, align 1
  %tz.i.i.i.i.3 = zext i8 %tb.i.i.i.i.3 to i64
  %tx.i.i.i.i.3 = xor i64 %tacc_next.i.i.i.i.2, %tz.i.i.i.i.3
  %tacc_next.i.i.i.i.3 = mul i64 %tx.i.i.i.i.3, 1099511628211
  %ti_next.i.i.i.i.3 = add nuw nsw i64 %ti.i.i.i846.i, 4
  %exitcond918.not.i.3 = icmp eq i64 %ti_next.i.i.i.i.3, %len.i.i.i.i
  br i1 %exitcond918.not.i.3, label %l_done.i.i.i.i, label %l_tail_body.i.i.i.i

l_done.i.i.i.i:                                   ; preds = %l_tail_body.i.i.i.i.prol.loopexit, %l_tail_body.i.i.i.i, %l_tail_cond.i.i.i.preheader.i
  %tacc.i.i.i.lcssa.i = phi i64 [ %acc_next.i.i.i.i.lcssa, %l_tail_cond.i.i.i.preheader.i ], [ %tacc_next.i.i.i.i.lcssa.unr, %l_tail_body.i.i.i.i.prol.loopexit ], [ %tacc_next.i.i.i.i.3, %l_tail_body.i.i.i.i ]
  %s1.i.i.i.i.i = lshr i64 %tacc.i.i.i.lcssa.i, 30
  %x1.i.i.i.i.i = xor i64 %s1.i.i.i.i.i, %tacc.i.i.i.lcssa.i
  br label %archx_hash_str.exit.i.i.i

archx_hash_str.exit.i.i.i:                        ; preds = %l_done.i.i.i.i, %sso_mix.i.i.i.i
  %x1.i.i.i.i.sink.i = phi i64 [ %x1.i.i.i.i.i, %l_done.i.i.i.i ], [ %x1.i11.i.i.i.i, %sso_mix.i.i.i.i ]
  %m1.i.i.i.i.i = mul i64 %x1.i.i.i.i.sink.i, -4658895280553007687
  %s2.i.i.i.i.i = lshr i64 %m1.i.i.i.i.i, 27
  %x2.i.i.i.i.i = xor i64 %s2.i.i.i.i.i, %m1.i.i.i.i.i
  %m2.i.i.i.i.i = mul i64 %x2.i.i.i.i.i, -7723592293110705685
  %s3.i.i.i.i.i = lshr i64 %m2.i.i.i.i.i, 31
  %x3.i.i.i.i.i = xor i64 %s3.i.i.i.i.i, %m2.i.i.i.i.i
  br i1 %is_z.i.i, label %archx_dict_lookup_str.exit.i, label %chk_ctrl.i.i.i.i

chk_ctrl.i.i.i.i:                                 ; preds = %archx_hash_str.exit.i.i.i
  %ctrl.i.i.i.i = load ptr, ptr %ctrl_p.i, align 8
  %c_null.i.i.i.i = icmp eq ptr %ctrl.i.i.i.i, null
  br i1 %c_null.i.i.i.i, label %archx_dict_lookup_str.exit.i, label %do_probe.i.i.i.i

do_probe.i.i.i.i:                                 ; preds = %chk_ctrl.i.i.i.i
  %mask.i.i.i.i = load i64, ptr %mask_p.i.i, align 8
  %keys.i.i.i.i = load ptr, ptr %keys_p.i.i, align 8
  %90 = getelementptr i8, ptr %ctrl.i.i.i.i, i64 %mask.i.i.i.i
  %idx_base.i.i.i.i = getelementptr i8, ptr %90, i64 17
  %h2_64.i.i.i.i = lshr i64 %m2.i.i.i.i.i, 57
  %h2.i.i.i.i = trunc i64 %h2_64.i.i.i.i to i8
  %h2_ins.i.i.i.i = insertelement <16 x i8> poison, i8 %h2.i.i.i.i, i64 0
  %h2_vec.i.i.i.i = shufflevector <16 x i8> %h2_ins.i.i.i.i, <16 x i8> poison, <16 x i32> zeroinitializer
  %pos0.i.i.i.i = and i64 %mask.i.i.i.i, %x3.i.i.i.i.i
  %bp_i.i.i.i.i.i = and i64 %w1.i.i.i.i, -4
  %bp.i.i.i.i.i = inttoptr i64 %bp_i.i.i.i.i.i to ptr
  %bp4.i.i.i.i.i = getelementptr inbounds i8, ptr %bp.i.i.i.i.i, i64 4
  %rem.i.i.i.i.i = add nsw i64 %len.i.i.i.i, -4
  br label %probe.i.i.i.i

probe.i.i.i.i:                                    ; preds = %next_grp.i.i.i.i, %do_probe.i.i.i.i
  %pos.i.i.i.i = phi i64 [ %pos0.i.i.i.i, %do_probe.i.i.i.i ], [ %pos_next.i.i.i.i, %next_grp.i.i.i.i ]
  %step.i.i.i.i = phi i64 [ 0, %do_probe.i.i.i.i ], [ %step_next.i.i.i.i, %next_grp.i.i.i.i ]
  %avail.i.i.i.i = phi i64 [ -1, %do_probe.i.i.i.i ], [ %avail_cur.i.i.i.i, %next_grp.i.i.i.i ]
  %gp.i.i.i.i = getelementptr inbounds i8, ptr %ctrl.i.i.i.i, i64 %pos.i.i.i.i
  %grp.i.i.i.i = load <16 x i8>, ptr %gp.i.i.i.i, align 1
  %mcmp.i.i.i.i = icmp eq <16 x i8> %grp.i.i.i.i, %h2_vec.i.i.i.i
  %mbits.i.i.i.i = bitcast <16 x i1> %mcmp.i.i.i.i to i16
  %has_m.not.i.i.i849.i = icmp eq i16 %mbits.i.i.i.i, 0
  br i1 %has_m.not.i.i.i849.i, label %chk_empty.i.i.i.i, label %chk_key.i.i.i.preheader.i

chk_key.i.i.i.preheader.i:                        ; preds = %probe.i.i.i.i
  %mmask0.i.i.i.i = zext i16 %mbits.i.i.i.i to i32
  br label %chk_key.i.i.i.i

chk_key.i.i.i.i:                                  ; preds = %mbit_cont.i.i.i.i, %chk_key.i.i.i.preheader.i
  %mmask.i.i.i850.i = phi i32 [ %mmask_next.i.i.i.i, %mbit_cont.i.i.i.i ], [ %mmask0.i.i.i.i, %chk_key.i.i.i.preheader.i ]
  %tz.i2.i.i.i = call i32 @llvm.cttz.i32(i32 %mmask.i.i.i850.i, i1 true), !range !366
  %tz64.i.i.i.i = zext nneg i32 %tz.i2.i.i.i to i64
  %s_add.i.i.i.i = add i64 %pos.i.i.i.i, %tz64.i.i.i.i
  %slot.i.i.i.i = and i64 %s_add.i.i.i.i, %mask.i.i.i.i
  %ip.i.i.i.i = getelementptr inbounds i32, ptr %idx_base.i.i.i.i, i64 %slot.i.i.i.i
  %didx32.i.i.i.i = load i32, ptr %ip.i.i.i.i, align 4
  %didx.i.i.i.i = zext i32 %didx32.i.i.i.i to i64
  %kp.i.i.i.i = getelementptr inbounds %ArchxStr, ptr %keys.i.i.i.i, i64 %didx.i.i.i.i
  %cand_k.unpack.i.i.i.i = load i64, ptr %kp.i.i.i.i, align 8
  %cand_k.elt1.i.i.i.i = getelementptr inbounds %ArchxStr, ptr %keys.i.i.i.i, i64 %didx.i.i.i.i, i32 1
  %cand_k.unpack2.i.i.i.i = load i64, ptr %cand_k.elt1.i.i.i.i, align 8
  %w0_eq.i.i.i.i.i = icmp eq i64 %cand_k.unpack.i.i.i.i, %w0.i.i.i.i
  br i1 %w0_eq.i.i.i.i.i, label %chk_len.i.i.i.i.i, label %mbit_cont.i.i.i.i

chk_len.i.i.i.i.i:                                ; preds = %chk_key.i.i.i.i
  br i1 %short.i.i.i.i, label %cmp_short.i.i.i.i.i, label %cmp_long.i.i.i.i.i

cmp_short.i.i.i.i.i:                              ; preds = %chk_len.i.i.i.i.i
  %eq_s.i.i.i.i.i = icmp eq i64 %cand_k.unpack2.i.i.i.i, %w1.i.i.i.i
  br i1 %eq_s.i.i.i.i.i, label %found.i.i.i.i, label %mbit_cont.i.i.i.i

cmp_long.i.i.i.i.i:                               ; preds = %chk_len.i.i.i.i.i
  %ap_i.i.i.i.i.i = and i64 %cand_k.unpack2.i.i.i.i, -4
  %same_ptr.i.i.i.i.i = icmp eq i64 %ap_i.i.i.i.i.i, %bp_i.i.i.i.i.i
  br i1 %same_ptr.i.i.i.i.i, label %found.i.i.i.i, label %archx_str_eq.exit.i.i.i.i

archx_str_eq.exit.i.i.i.i:                        ; preds = %cmp_long.i.i.i.i.i
  %ap.i.i.i.i.i = inttoptr i64 %ap_i.i.i.i.i.i to ptr
  %ap4.i.i.i.i.i = getelementptr inbounds i8, ptr %ap.i.i.i.i.i, i64 4
  %bcmp.i.i.i.i.i = call i32 @bcmp(ptr nonnull %ap4.i.i.i.i.i, ptr nonnull %bp4.i.i.i.i.i, i64 %rem.i.i.i.i.i)
  %eq_m.i.i.i.i.i = icmp eq i32 %bcmp.i.i.i.i.i, 0
  br i1 %eq_m.i.i.i.i.i, label %found.i.i.i.i, label %mbit_cont.i.i.i.i

mbit_cont.i.i.i.i:                                ; preds = %archx_str_eq.exit.i.i.i.i, %cmp_short.i.i.i.i.i, %chk_key.i.i.i.i
  %mm1.i.i.i.i = add nsw i32 %mmask.i.i.i850.i, -1
  %mmask_next.i.i.i.i = and i32 %mm1.i.i.i.i, %mmask.i.i.i850.i
  %has_m.not.i.i.i.i = icmp eq i32 %mmask_next.i.i.i.i, 0
  br i1 %has_m.not.i.i.i.i, label %chk_empty.i.i.i.i, label %chk_key.i.i.i.i

chk_empty.i.i.i.i:                                ; preds = %mbit_cont.i.i.i.i, %probe.i.i.i.i
  %need_a.i.i.i.i = icmp slt i64 %avail.i.i.i.i, 0
  br i1 %need_a.i.i.i.i, label %find_a.i.i.i.i, label %after_a.i.i.i.i

find_a.i.i.i.i:                                   ; preds = %chk_empty.i.i.i.i
  %acmp.i.i.i.i = icmp slt <16 x i8> %grp.i.i.i.i, zeroinitializer
  %abits16.i.i.i.i = bitcast <16 x i1> %acmp.i.i.i.i to i16
  %has_a0.not.i.i.i.i = icmp eq i16 %abits16.i.i.i.i, 0
  br i1 %has_a0.not.i.i.i.i, label %after_a.i.i.i.i, label %set_a.i.i.i.i

set_a.i.i.i.i:                                    ; preds = %find_a.i.i.i.i
  %91 = call i16 @llvm.cttz.i16(i16 %abits16.i.i.i.i, i1 true), !range !367
  %atz64.i.i.i.i = zext nneg i16 %91 to i64
  %as_add.i.i.i.i = add i64 %pos.i.i.i.i, %atz64.i.i.i.i
  %aslot.i.i.i.i = and i64 %as_add.i.i.i.i, %mask.i.i.i.i
  br label %after_a.i.i.i.i

after_a.i.i.i.i:                                  ; preds = %set_a.i.i.i.i, %find_a.i.i.i.i, %chk_empty.i.i.i.i
  %avail_cur.i.i.i.i = phi i64 [ %avail.i.i.i.i, %chk_empty.i.i.i.i ], [ -1, %find_a.i.i.i.i ], [ %aslot.i.i.i.i, %set_a.i.i.i.i ]
  %ecmp.i.i.i.i = icmp eq <16 x i8> %grp.i.i.i.i, <i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128>
  %ebits.i.i.i.i = bitcast <16 x i1> %ecmp.i.i.i.i to i16
  %has_e.not.i.i.i.i = icmp eq i16 %ebits.i.i.i.i, 0
  br i1 %has_e.not.i.i.i.i, label %next_grp.i.i.i.i, label %not_found_avail.i.i.i.i

next_grp.i.i.i.i:                                 ; preds = %after_a.i.i.i.i
  %step_next.i.i.i.i = add i64 %step.i.i.i.i, 16
  %padd.i.i.i.i = add i64 %step_next.i.i.i.i, %pos.i.i.i.i
  %pos_next.i.i.i.i = and i64 %padd.i.i.i.i, %mask.i.i.i.i
  br label %probe.i.i.i.i

found.i.i.i.i:                                    ; preds = %archx_str_eq.exit.i.i.i.i, %cmp_long.i.i.i.i.i, %cmp_short.i.i.i.i.i
  %f0.i.i.i.i = insertvalue { i64, i64 } poison, i64 %didx.i.i.i.i, 0
  %f1.i.i.i.i = insertvalue { i64, i64 } %f0.i.i.i.i, i64 %slot.i.i.i.i, 1
  br label %archx_dict_lookup_str.exit.i

not_found_avail.i.i.i.i:                          ; preds = %after_a.i.i.i.i
  %nf1.i.i.i.i = insertvalue { i64, i64 } { i64 -1, i64 poison }, i64 %avail_cur.i.i.i.i, 1
  br label %archx_dict_lookup_str.exit.i

archx_dict_lookup_str.exit.i:                     ; preds = %not_found_avail.i.i.i.i, %found.i.i.i.i, %chk_ctrl.i.i.i.i, %archx_hash_str.exit.i.i.i
  %common.ret.op.i3.i.i.i = phi { i64, i64 } [ %f1.i.i.i.i, %found.i.i.i.i ], [ %nf1.i.i.i.i, %not_found_avail.i.i.i.i ], [ { i64 -1, i64 -1 }, %chk_ctrl.i.i.i.i ], [ { i64 -1, i64 -1 }, %archx_hash_str.exit.i.i.i ]
  %didx.i.i = extractvalue { i64, i64 } %common.ret.op.i3.i.i.i, 0
  %t227.i = icmp sgt i64 %didx.i.i, -1
  br i1 %t227.i, label %dupd.ok.68.i, label %dupd.miss.69.i

dupd.miss.69.i:                                   ; preds = %archx_dict_lookup_str.exit.i
  call fastcc void @archx_key_fail()
  unreachable

dupd.ok.68.i:                                     ; preds = %archx_dict_lookup_str.exit.i
  %t231.i = load ptr, ptr %t159.i, align 8
  %t232.i = getelementptr inbounds i64, ptr %t231.i, i64 %didx.i.i
  %t233.i = load i64, ptr %t232.i, align 8
  %t240.i = urem i64 %for.step.187.0851.i, 5
  %t248.i = add nuw nsw i64 %t240.i, 1
  %t251.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t233.i, i64 %t248.i)
  %t253.i = extractvalue { i64, i1 } %t251.i, 1
  br i1 %t253.i, label %overflow.add.74.i, label %overflow.ok.75.i

overflow.add.74.i:                                ; preds = %dupd.ok.68.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.75.i:                                 ; preds = %dupd.ok.68.i
  %t252.i = extractvalue { i64, i1 } %t251.i, 0
  store i64 %t252.i, ptr %t232.i, align 8
  %t255.i = icmp ult i64 %for.step.187.0851.i, 64
  br i1 %t255.i, label %if.then.76.i, label %if.merge.78.i

if.then.76.i:                                     ; preds = %overflow.ok.75.i
  %m1.i.i.i = mul i64 %t205.i, -4658895280553007687
  %s2.i.i.i = lshr i64 %m1.i.i.i, 27
  %x2.i.i.i = xor i64 %s2.i.i.i, %m1.i.i.i
  %m2.i.i.i = mul i64 %x2.i.i.i, -7723592293110705685
  %s3.i.i.i = lshr i64 %m2.i.i.i, 31
  %x3.i.i.i = xor i64 %s3.i.i.i, %m2.i.i.i
  %ctrl0.i.i = load ptr, ptr %ctrl_p.i.i, align 8
  %uninit.i.i = icmp eq ptr %ctrl0.i.i, null
  br i1 %uninit.i.i, label %probe_insert_init.i.i, label %chk_probe_existing.i.i

chk_probe_existing.i.i:                           ; preds = %if.then.76.i
  br i1 %is_z.i.i.i, label %archx_dict_find_h_i64.exit.i.i, label %do_probe.i.i.i

do_probe.i.i.i:                                   ; preds = %chk_probe_existing.i.i
  %mask.i.i.i = load i64, ptr %mask_p.i.i.i, align 8
  %keys.i.i.i = load ptr, ptr %keys_p.i.i.i, align 8
  %92 = getelementptr i8, ptr %ctrl0.i.i, i64 %mask.i.i.i
  %idx_base.i.i.i = getelementptr i8, ptr %92, i64 17
  %h2_64.i.i.i = lshr i64 %m2.i.i.i, 57
  %h2.i.i.i = trunc i64 %h2_64.i.i.i to i8
  %h2_ins.i.i.i = insertelement <16 x i8> poison, i8 %h2.i.i.i, i64 0
  %h2_vec.i.i.i = shufflevector <16 x i8> %h2_ins.i.i.i, <16 x i8> poison, <16 x i32> zeroinitializer
  %pos0.i.i.i = and i64 %mask.i.i.i, %x3.i.i.i
  br label %probe.i.i.i

probe.i.i.i:                                      ; preds = %next_grp.i.i.i, %do_probe.i.i.i
  %pos.i.i.i = phi i64 [ %pos0.i.i.i, %do_probe.i.i.i ], [ %pos_next.i.i.i, %next_grp.i.i.i ]
  %step.i.i.i = phi i64 [ 0, %do_probe.i.i.i ], [ %step_next.i.i.i, %next_grp.i.i.i ]
  %avail.i.i.i = phi i64 [ -1, %do_probe.i.i.i ], [ %avail_cur.i.i.i, %next_grp.i.i.i ]
  %gp.i.i.i = getelementptr inbounds i8, ptr %ctrl0.i.i, i64 %pos.i.i.i
  %grp.i.i.i = load <16 x i8>, ptr %gp.i.i.i, align 1
  %mcmp.i.i.i = icmp eq <16 x i8> %grp.i.i.i, %h2_vec.i.i.i
  %mbits.i.i.i = bitcast <16 x i1> %mcmp.i.i.i to i16
  %has_m.not.i3.i.i = icmp eq i16 %mbits.i.i.i, 0
  br i1 %has_m.not.i3.i.i, label %chk_empty.i.i.i, label %chk_key.i.preheader.i.i

chk_key.i.preheader.i.i:                          ; preds = %probe.i.i.i
  %mmask0.i.i.i = zext i16 %mbits.i.i.i to i32
  br label %chk_key.i.i.i

chk_key.i.i.i:                                    ; preds = %mbit_cont.i.i.i, %chk_key.i.preheader.i.i
  %mmask.i4.i.i = phi i32 [ %mmask_next.i.i.i, %mbit_cont.i.i.i ], [ %mmask0.i.i.i, %chk_key.i.preheader.i.i ]
  %tz.i.i.i = call i32 @llvm.cttz.i32(i32 %mmask.i4.i.i, i1 true), !range !366
  %tz64.i.i.i = zext nneg i32 %tz.i.i.i to i64
  %s_add.i.i.i = add i64 %pos.i.i.i, %tz64.i.i.i
  %slot.i.i.i = and i64 %s_add.i.i.i, %mask.i.i.i
  %ip.i.i.i = getelementptr inbounds i32, ptr %idx_base.i.i.i, i64 %slot.i.i.i
  %didx32.i.i.i = load i32, ptr %ip.i.i.i, align 4
  %didx.i.i.i = zext i32 %didx32.i.i.i to i64
  %kp.i.i.i = getelementptr inbounds i64, ptr %keys.i.i.i, i64 %didx.i.i.i
  %cand_k.i.i.i = load i64, ptr %kp.i.i.i, align 8
  %eq.i.i.i = icmp eq i64 %cand_k.i.i.i, %t205.i
  br i1 %eq.i.i.i, label %found.i.i.i, label %mbit_cont.i.i.i

mbit_cont.i.i.i:                                  ; preds = %chk_key.i.i.i
  %mm1.i.i.i = add nsw i32 %mmask.i4.i.i, -1
  %mmask_next.i.i.i = and i32 %mm1.i.i.i, %mmask.i4.i.i
  %has_m.not.i.i.i = icmp eq i32 %mmask_next.i.i.i, 0
  br i1 %has_m.not.i.i.i, label %chk_empty.i.i.i, label %chk_key.i.i.i

chk_empty.i.i.i:                                  ; preds = %mbit_cont.i.i.i, %probe.i.i.i
  %need_a.i.i.i = icmp slt i64 %avail.i.i.i, 0
  br i1 %need_a.i.i.i, label %find_a.i.i.i, label %after_a.i.i.i

find_a.i.i.i:                                     ; preds = %chk_empty.i.i.i
  %acmp.i.i.i = icmp slt <16 x i8> %grp.i.i.i, zeroinitializer
  %abits16.i.i.i = bitcast <16 x i1> %acmp.i.i.i to i16
  %has_a0.not.i.i.i = icmp eq i16 %abits16.i.i.i, 0
  br i1 %has_a0.not.i.i.i, label %after_a.i.i.i, label %set_a.i.i.i

set_a.i.i.i:                                      ; preds = %find_a.i.i.i
  %93 = call i16 @llvm.cttz.i16(i16 %abits16.i.i.i, i1 true), !range !367
  %atz64.i.i.i = zext nneg i16 %93 to i64
  %as_add.i.i.i = add i64 %pos.i.i.i, %atz64.i.i.i
  %aslot.i.i.i = and i64 %as_add.i.i.i, %mask.i.i.i
  br label %after_a.i.i.i

after_a.i.i.i:                                    ; preds = %set_a.i.i.i, %find_a.i.i.i, %chk_empty.i.i.i
  %avail_cur.i.i.i = phi i64 [ %avail.i.i.i, %chk_empty.i.i.i ], [ -1, %find_a.i.i.i ], [ %aslot.i.i.i, %set_a.i.i.i ]
  %ecmp.i.i.i = icmp eq <16 x i8> %grp.i.i.i, <i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128>
  %ebits.i.i.i = bitcast <16 x i1> %ecmp.i.i.i to i16
  %has_e.not.i.i.i = icmp eq i16 %ebits.i.i.i, 0
  br i1 %has_e.not.i.i.i, label %next_grp.i.i.i, label %not_found_avail.i.i.i

next_grp.i.i.i:                                   ; preds = %after_a.i.i.i
  %step_next.i.i.i = add i64 %step.i.i.i, 16
  %padd.i.i.i = add i64 %step_next.i.i.i, %pos.i.i.i
  %pos_next.i.i.i = and i64 %padd.i.i.i, %mask.i.i.i
  br label %probe.i.i.i

found.i.i.i:                                      ; preds = %chk_key.i.i.i
  %f0.i.i.i = insertvalue { i64, i64 } poison, i64 %didx.i.i.i, 0
  %f1.i.i.i = insertvalue { i64, i64 } %f0.i.i.i, i64 %slot.i.i.i, 1
  br label %archx_dict_find_h_i64.exit.i.i

not_found_avail.i.i.i:                            ; preds = %after_a.i.i.i
  %nf1.i.i.i = insertvalue { i64, i64 } { i64 -1, i64 poison }, i64 %avail_cur.i.i.i, 1
  br label %archx_dict_find_h_i64.exit.i.i

archx_dict_find_h_i64.exit.i.i:                   ; preds = %not_found_avail.i.i.i, %found.i.i.i, %chk_probe_existing.i.i
  %common.ret.op.i.i672.i = phi { i64, i64 } [ %f1.i.i.i, %found.i.i.i ], [ %nf1.i.i.i, %not_found_avail.i.i.i ], [ { i64 -1, i64 -1 }, %chk_probe_existing.i.i ]
  %found_idx.i.i = extractvalue { i64, i64 } %common.ret.op.i.i672.i, 0
  %avail_slot.i.i = extractvalue { i64, i64 } %common.ret.op.i.i672.i, 1
  %exists.i.i = icmp sgt i64 %found_idx.i.i, -1
  br i1 %exists.i.i, label %if.merge.78.i, label %chk_cap.i.i

chk_cap.i.i:                                      ; preds = %archx_dict_find_h_i64.exit.i.i
  %used0.i.i = load i64, ptr %used_p.i.i, align 8
  %mask0.i.i = load i64, ptr %mask_p.i.i.i, align 8
  %scap0.i.i = add i64 %mask0.i.i, 1
  %u1.i.i = shl i64 %used0.i.i, 3
  %lhs.i.i = add i64 %u1.i.i, 8
  %rhs.i.i = mul i64 %scap0.i.i, 7
  %full.i.i = icmp sgt i64 %lhs.i.i, %rhs.i.i
  br i1 %full.i.i, label %probe_insert_init.i.i, label %fast_insert_prep.i.i

fast_insert_prep.i.i:                             ; preds = %chk_cap.i.i
  %keys_f.i.i = load ptr, ptr %keys_p.i.i.i, align 8
  %94 = getelementptr i8, ptr %ctrl0.i.i, i64 %mask0.i.i
  br label %iput_commit.i.i

probe_insert_init.i.i:                            ; preds = %chk_cap.i.i, %if.then.76.i
  call fastcc void @archx_dict_grow(ptr nonnull %hdr.i.i)
  %ctrl.i.i = load ptr, ptr %ctrl_p.i.i, align 8
  %mask.i.i = load i64, ptr %mask_p.i.i.i, align 8
  %keys.i.i = load ptr, ptr %keys_p.i.i.i, align 8
  %scap.i.i = add i64 %mask.i.i, 1
  %95 = getelementptr i8, ptr %ctrl.i.i, i64 %mask.i.i
  %pos5.i.i = and i64 %mask.i.i, %x3.i.i.i
  %gp6.i.i = getelementptr inbounds i8, ptr %ctrl.i.i, i64 %pos5.i.i
  %grp7.i.i = load <16 x i8>, ptr %gp6.i.i, align 1
  %avail_cmp8.i.i = icmp slt <16 x i8> %grp7.i.i, zeroinitializer
  %abits9.i.i = bitcast <16 x i1> %avail_cmp8.i.i to i16
  %has_a.not10.i.i = icmp eq i16 %abits9.i.i, 0
  br i1 %has_a.not10.i.i, label %inext.i674.i, label %iput.i.i

inext.i674.i:                                     ; preds = %probe_insert_init.i.i, %inext.i674.i
  %pos12.i.i = phi i64 [ %pos.i.i, %inext.i674.i ], [ %pos5.i.i, %probe_insert_init.i.i ]
  %step11.i.i = phi i64 [ %step_next.i.i, %inext.i674.i ], [ 0, %probe_insert_init.i.i ]
  %step_next.i.i = add i64 %step11.i.i, 16
  %padd.i.i = add i64 %step_next.i.i, %pos12.i.i
  %pos.i.i = and i64 %padd.i.i, %mask.i.i
  %gp.i.i = getelementptr inbounds i8, ptr %ctrl.i.i, i64 %pos.i.i
  %grp.i.i = load <16 x i8>, ptr %gp.i.i, align 1
  %avail_cmp.i.i = icmp slt <16 x i8> %grp.i.i, zeroinitializer
  %abits.i.i = bitcast <16 x i1> %avail_cmp.i.i to i16
  %has_a.not.i.i = icmp eq i16 %abits.i.i, 0
  br i1 %has_a.not.i.i, label %inext.i674.i, label %iput.i.i

iput.i.i:                                         ; preds = %inext.i674.i, %probe_insert_init.i.i
  %pos.lcssa.i.i = phi i64 [ %pos5.i.i, %probe_insert_init.i.i ], [ %pos.i.i, %inext.i674.i ]
  %abits.lcssa.i.i = phi i16 [ %abits9.i.i, %probe_insert_init.i.i ], [ %abits.i.i, %inext.i674.i ]
  %96 = call i16 @llvm.cttz.i16(i16 %abits.lcssa.i.i, i1 true), !range !367
  %tz64.i.i = zext nneg i16 %96 to i64
  %s_add.i.i = add i64 %pos.lcssa.i.i, %tz64.i.i
  %slot_g.i.i = and i64 %s_add.i.i, %mask.i.i
  %u_cur.pre.i.i = load i64, ptr %used_p.i.i, align 8
  br label %iput_commit.i.i

iput_commit.i.i:                                  ; preds = %iput.i.i, %fast_insert_prep.i.i
  %u_cur.i.i = phi i64 [ %used0.i.i, %fast_insert_prep.i.i ], [ %u_cur.pre.i.i, %iput.i.i ]
  %slot.i.i = phi i64 [ %avail_slot.i.i, %fast_insert_prep.i.i ], [ %slot_g.i.i, %iput.i.i ]
  %ctrl_c.i.i = phi ptr [ %ctrl0.i.i, %fast_insert_prep.i.i ], [ %ctrl.i.i, %iput.i.i ]
  %scap_c.i.i = phi i64 [ %scap0.i.i, %fast_insert_prep.i.i ], [ %scap.i.i, %iput.i.i ]
  %.pn.i.i = phi ptr [ %94, %fast_insert_prep.i.i ], [ %95, %iput.i.i ]
  %keys_c.i.i = phi ptr [ %keys_f.i.i, %fast_insert_prep.i.i ], [ %keys.i.i, %iput.i.i ]
  %h2_c.in.i.i = lshr i64 %m2.i.i.i, 57
  %h2_c.i.i = trunc i64 %h2_c.in.i.i to i8
  %idx_base_c.i.i = getelementptr i8, ptr %.pn.i.i, i64 17
  %sp_c.i.i = getelementptr inbounds i8, ptr %ctrl_c.i.i, i64 %slot.i.i
  %old_cb.i.i = load i8, ptr %sp_c.i.i, align 1
  %was_empty.i.i = icmp eq i8 %old_cb.i.i, -128
  %u_inc.i.i = zext i1 %was_empty.i.i to i64
  %u_new.i.i = add i64 %u_cur.i.i, %u_inc.i.i
  store i64 %u_new.i.i, ptr %used_p.i.i, align 8
  store i8 %h2_c.i.i, ptr %sp_c.i.i, align 1
  %mir.i.i.i = icmp ult i64 %slot.i.i, 16
  br i1 %mir.i.i.i, label %do_mir.i.i.i, label %archx_dict_set_ctrl.exit.i.i

do_mir.i.i.i:                                     ; preds = %iput_commit.i.i
  %97 = getelementptr i8, ptr %ctrl_c.i.i, i64 %scap_c.i.i
  %mp.i.i.i = getelementptr i8, ptr %97, i64 %slot.i.i
  store i8 %h2_c.i.i, ptr %mp.i.i.i, align 1
  br label %archx_dict_set_ctrl.exit.i.i

archx_dict_set_ctrl.exit.i.i:                     ; preds = %do_mir.i.i.i, %iput_commit.i.i
  %d_idx.i.i = load i64, ptr %hdr.i.i, align 8
  %d_new.i.i = add i64 %d_idx.i.i, 1
  store i64 %d_new.i.i, ptr %hdr.i.i, align 8
  %ip.i.i = getelementptr inbounds i32, ptr %idx_base_c.i.i, i64 %slot.i.i
  %d_idx32.i.i = trunc i64 %d_idx.i.i to i32
  store i32 %d_idx32.i.i, ptr %ip.i.i, align 4
  %kp.i.i = getelementptr inbounds i64, ptr %keys_c.i.i, i64 %d_idx.i.i
  store i64 %t205.i, ptr %kp.i.i, align 8
  br label %if.merge.78.i

if.merge.78.i:                                    ; preds = %archx_dict_set_ctrl.exit.i.i, %archx_dict_find_h_i64.exit.i.i, %overflow.ok.75.i
  %tag.i118.i = and i64 %w1.i.i.i.i, 1
  %owned.not.i119.i = icmp eq i64 %tag.i118.i, 0
  %or.cond756.i = select i1 %short.i.i.i.i, i1 true, i1 %owned.not.i119.i
  br i1 %or.cond756.i, label %archx_str_drop.exit123.i, label %do_free.i120.i

do_free.i120.i:                                   ; preds = %if.merge.78.i
  %raw.i121.i = and i64 %w1.i.i.i.i, -2
  %ptr.i122.i = inttoptr i64 %raw.i121.i to ptr
  call void @free(ptr %ptr.i122.i)
  br label %archx_str_drop.exit123.i

archx_str_drop.exit123.i:                         ; preds = %do_free.i120.i, %if.merge.78.i
  %t260.i = add nuw nsw i64 %for.step.187.0851.i, 1
  %exitcond919.not.i = icmp eq i64 %t260.i, 4096
  br i1 %exitcond919.not.i, label %for.cond.79.preheader.i, label %nidx.ok.67.i

nidx.ok.90.i:                                     ; preds = %archx_str_drop.exit134.i, %for.cond.79.preheader.i
  %for.p.261.0864.i = phi i64 [ 0, %for.cond.79.preheader.i ], [ %t315.i, %archx_str_drop.exit134.i ]
  %var.checksum.129.1863.i = phi i64 [ %var.checksum.129.0878.i, %for.cond.79.preheader.i ], [ %t311.i, %archx_str_drop.exit134.i ]
  %t267.i = mul nuw nsw i64 %for.p.261.0864.i, 131
  %t272.i = add nuw nsw i64 %t267.i, %t269.i
  %t280.i = and i64 %t272.i, 511
  %t294.i = getelementptr inbounds %ArchxStr, ptr %var.vocab.4.sroa.34.3.i, i64 %t280.i
  %t295.unpack.i = load i64, ptr %t294.i, align 8
  %98 = insertvalue %ArchxStr poison, i64 %t295.unpack.i, 0
  %t295.elt56.i = getelementptr inbounds %ArchxStr, ptr %var.vocab.4.sroa.34.3.i, i64 %t280.i, i32 1
  %t295.unpack57.i = load i64, ptr %t295.elt56.i, align 8
  %t29558.i = insertvalue %ArchxStr %98, i64 %t295.unpack57.i, 1
  %len.i675.i = and i64 %t295.unpack.i, 4294967295
  %long.i676.i = icmp ult i64 %len.i675.i, 13
  %tag.i679.i = and i64 %t295.unpack57.i, 3
  %owned.not.i680.i = icmp eq i64 %tag.i679.i, 0
  %or.cond757.i = select i1 %long.i676.i, i1 true, i1 %owned.not.i680.i
  br i1 %or.cond757.i, label %archx_str_clone.exit691.i, label %dup_heap.i681.i

dup_heap.i681.i:                                  ; preds = %nidx.ok.90.i
  %dst.i682.i = call noalias align 16 ptr @malloc(i64 %len.i675.i)
  %isnull.i683.i = icmp eq ptr %dst.i682.i, null
  br i1 %isnull.i683.i, label %oom.i690.i, label %copy.i684.i

oom.i690.i:                                       ; preds = %dup_heap.i681.i
  call fastcc void @archx_oom_fail()
  unreachable

copy.i684.i:                                      ; preds = %dup_heap.i681.i
  %src_i.i685.i = and i64 %t295.unpack57.i, -4
  %src.i686.i = inttoptr i64 %src_i.i685.i to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i682.i, ptr nonnull align 4 %src.i686.i, i64 %len.i675.i, i1 false)
  %dst_i.i687.i = ptrtoint ptr %dst.i682.i to i64
  %tagged.i688.i = or disjoint i64 %dst_i.i687.i, 1
  %out.i689.i = insertvalue %ArchxStr %t29558.i, i64 %tagged.i688.i, 1
  br label %archx_str_clone.exit691.i

archx_str_clone.exit691.i:                        ; preds = %copy.i684.i, %nidx.ok.90.i
  %common.ret.op.i677.i = phi %ArchxStr [ %out.i689.i, %copy.i684.i ], [ %t29558.i, %nidx.ok.90.i ]
  %w0.i.i.i233.i = extractvalue %ArchxStr %common.ret.op.i677.i, 0
  %w1.i.i.i234.i = extractvalue %ArchxStr %common.ret.op.i677.i, 1
  %len.i.i.i235.i = and i64 %w0.i.i.i233.i, 4294967295
  %short.i.i.i236.i = icmp ult i64 %len.i.i.i235.i, 13
  br i1 %short.i.i.i236.i, label %sso_hash.i.i.i377.i, label %l_body.i.i.i362.preheader.i

sso_hash.i.i.i377.i:                              ; preds = %archx_str_clone.exit691.i
  %p0_raw.i.i.i378.i = lshr i64 %w0.i.i.i233.i, 32
  %le4.i.i.i379.i = icmp ult i64 %len.i.i.i235.i, 5
  br i1 %le4.i.i.i379.i, label %sso_le4.i.i.i403.i, label %sso_gt4.i.i.i380.i

sso_le4.i.i.i403.i:                               ; preds = %sso_hash.i.i.i377.i
  %sh0.i.i.i404.i = shl nuw nsw i64 %len.i.i.i235.i, 3
  %notmask1.i.i.i405.i = shl nsw i64 -1, %sh0.i.i.i404.i
  %m0.i.i.i406.i = xor i64 %notmask1.i.i.i405.i, -1
  %p0_4.i.i.i407.i = and i64 %p0_raw.i.i.i378.i, %m0.i.i.i406.i
  br label %sso_mix.i.i.i388.i

sso_gt4.i.i.i380.i:                               ; preds = %sso_hash.i.i.i377.i
  %eq12.i.i.i381.i = icmp eq i64 %len.i.i.i235.i, 12
  br i1 %eq12.i.i.i381.i, label %sso_mix.i.i.i388.i, label %sso_mid.i.i.i382.i

sso_mid.i.i.i382.i:                               ; preds = %sso_gt4.i.i.i380.i
  %rem.i.i.i383.i = shl nuw nsw i64 %len.i.i.i235.i, 3
  %sh1.i.i.i384.i = add nsw i64 %rem.i.i.i383.i, -32
  %notmask.i.i.i385.i = shl nsw i64 -1, %sh1.i.i.i384.i
  %m1.i.i.i386.i = xor i64 %notmask.i.i.i385.i, -1
  %p1_m.i.i.i387.i = and i64 %w1.i.i.i234.i, %m1.i.i.i386.i
  br label %sso_mix.i.i.i388.i

sso_mix.i.i.i388.i:                               ; preds = %sso_mid.i.i.i382.i, %sso_gt4.i.i.i380.i, %sso_le4.i.i.i403.i
  %p0.i.i.i389.i = phi i64 [ %p0_4.i.i.i407.i, %sso_le4.i.i.i403.i ], [ %p0_raw.i.i.i378.i, %sso_mid.i.i.i382.i ], [ %p0_raw.i.i.i378.i, %sso_gt4.i.i.i380.i ]
  %p1.i.i.i390.i = phi i64 [ 0, %sso_le4.i.i.i403.i ], [ %p1_m.i.i.i387.i, %sso_mid.i.i.i382.i ], [ %w1.i.i.i234.i, %sso_gt4.i.i.i380.i ]
  %a0.i.i.i391.i = mul i64 %p0.i.i.i389.i, -7046029254386353131
  %a1.i.i.i392.i = mul i64 %p1.i.i.i390.i, -4417276706812531889
  %ax.i.i.i393.i = xor i64 %a1.i.i.i392.i, %a0.i.i.i391.i
  %s1.i10.i.i.i395.i = lshr i64 %ax.i.i.i393.i, 30
  %99 = xor i64 %len.i.i.i235.i, %s1.i10.i.i.i395.i
  %x1.i11.i.i.i396.i = xor i64 %99, %ax.i.i.i393.i
  br label %archx_hash_str.exit.i.i259.i

l_body.i.i.i362.preheader.i:                      ; preds = %archx_str_clone.exit691.i
  %raw.i.i.i238.i = and i64 %w1.i.i.i234.i, -4
  %ptr.i.i.i239.i = inttoptr i64 %raw.i.i.i238.i to ptr
  %seed.i.i.i240.i = mul i64 %len.i.i.i235.i, -7046029254386353131
  %100 = add nsw i64 %len.i.i.i235.i, -8
  %101 = icmp ult i64 %100, 8
  br i1 %101, label %l_tail_cond.i.i.i246.preheader.i.unr-lcssa, label %l_body.i.i.i362.preheader.i.new

l_body.i.i.i362.preheader.i.new:                  ; preds = %l_body.i.i.i362.preheader.i
  %102 = lshr i64 %100, 3
  %103 = add nuw nsw i64 %102, 1
  %unroll_iter2191 = and i64 %103, 4611686018427387902
  br label %l_body.i.i.i362.i

l_tail_cond.i.i.i246.preheader.i.unr-lcssa:       ; preds = %l_body.i.i.i362.i, %l_body.i.i.i362.preheader.i
  %acc_next.i.i.i375.i.lcssa.ph = phi i64 [ undef, %l_body.i.i.i362.preheader.i ], [ %acc_next.i.i.i375.i.1, %l_body.i.i.i362.i ]
  %idx_next.i.i.i376.i.lcssa.ph = phi i64 [ undef, %l_body.i.i.i362.preheader.i ], [ %idx_next.i.i.i376.i.1, %l_body.i.i.i362.i ]
  %acc.i.i.i243854.i.unr = phi i64 [ %seed.i.i.i240.i, %l_body.i.i.i362.preheader.i ], [ %acc_next.i.i.i375.i.1, %l_body.i.i.i362.i ]
  %idx.i.i.i242853.i.unr = phi i64 [ 0, %l_body.i.i.i362.preheader.i ], [ %idx_next.i.i.i376.i.1, %l_body.i.i.i362.i ]
  %104 = and i64 %100, 8
  %lcmp.mod2188.not.not = icmp eq i64 %104, 0
  br i1 %lcmp.mod2188.not.not, label %l_body.i.i.i362.i.epil, label %l_tail_cond.i.i.i246.preheader.i

l_body.i.i.i362.i.epil:                           ; preds = %l_tail_cond.i.i.i246.preheader.i.unr-lcssa
  %lp.i.i.i363.i.epil = getelementptr inbounds i8, ptr %ptr.i.i.i239.i, i64 %idx.i.i.i242853.i.unr
  %lane.i.i.i364.i.epil = load i64, ptr %lp.i.i.i363.i.epil, align 4
  %lm.i.i.i365.i.epil = mul i64 %lane.i.i.i364.i.epil, -4417276706812531889
  %lx.i.i.i366.i.epil = xor i64 %lm.i.i.i365.i.epil, %acc.i.i.i243854.i.unr
  %s1.i2.i.i.i367.i.epil = lshr i64 %lx.i.i.i366.i.epil, 30
  %x1.i3.i.i.i368.i.epil = xor i64 %s1.i2.i.i.i367.i.epil, %lx.i.i.i366.i.epil
  %m1.i4.i.i.i369.i.epil = mul i64 %x1.i3.i.i.i368.i.epil, -4658895280553007687
  %s2.i5.i.i.i370.i.epil = lshr i64 %m1.i4.i.i.i369.i.epil, 27
  %x2.i6.i.i.i371.i.epil = xor i64 %s2.i5.i.i.i370.i.epil, %m1.i4.i.i.i369.i.epil
  %m2.i7.i.i.i372.i.epil = mul i64 %x2.i6.i.i.i371.i.epil, -7723592293110705685
  %s3.i8.i.i.i373.i.epil = lshr i64 %m2.i7.i.i.i372.i.epil, 31
  %x3.i9.i.i.i374.i.epil = xor i64 %s3.i8.i.i.i373.i.epil, %m2.i7.i.i.i372.i.epil
  %acc_next.i.i.i375.i.epil = add i64 %x3.i9.i.i.i374.i.epil, %idx.i.i.i242853.i.unr
  %idx_next.i.i.i376.i.epil = add nuw nsw i64 %idx.i.i.i242853.i.unr, 8
  br label %l_tail_cond.i.i.i246.preheader.i

l_tail_cond.i.i.i246.preheader.i:                 ; preds = %l_tail_cond.i.i.i246.preheader.i.unr-lcssa, %l_body.i.i.i362.i.epil
  %acc_next.i.i.i375.i.lcssa = phi i64 [ %acc_next.i.i.i375.i.lcssa.ph, %l_tail_cond.i.i.i246.preheader.i.unr-lcssa ], [ %acc_next.i.i.i375.i.epil, %l_body.i.i.i362.i.epil ]
  %idx_next.i.i.i376.i.lcssa = phi i64 [ %idx_next.i.i.i376.i.lcssa.ph, %l_tail_cond.i.i.i246.preheader.i.unr-lcssa ], [ %idx_next.i.i.i376.i.epil, %l_body.i.i.i362.i.epil ]
  %tmore.i.i.i249857.i = icmp ult i64 %idx_next.i.i.i376.i.lcssa, %len.i.i.i235.i
  br i1 %tmore.i.i.i249857.i, label %l_tail_body.i.i.i355.i.preheader, label %l_done.i.i.i250.i

l_tail_body.i.i.i355.i.preheader:                 ; preds = %l_tail_cond.i.i.i246.preheader.i
  %105 = sub i64 %w0.i.i.i233.i, %idx_next.i.i.i376.i.lcssa
  %xtraiter2193 = and i64 %105, 3
  %lcmp.mod2194.not = icmp eq i64 %xtraiter2193, 0
  br i1 %lcmp.mod2194.not, label %l_tail_body.i.i.i355.i.prol.loopexit, label %l_tail_body.i.i.i355.i.prol

l_tail_body.i.i.i355.i.prol:                      ; preds = %l_tail_body.i.i.i355.i.preheader, %l_tail_body.i.i.i355.i.prol
  %tacc.i.i.i248859.i.prol = phi i64 [ %tacc_next.i.i.i360.i.prol, %l_tail_body.i.i.i355.i.prol ], [ %acc_next.i.i.i375.i.lcssa, %l_tail_body.i.i.i355.i.preheader ]
  %ti.i.i.i247858.i.prol = phi i64 [ %ti_next.i.i.i361.i.prol, %l_tail_body.i.i.i355.i.prol ], [ %idx_next.i.i.i376.i.lcssa, %l_tail_body.i.i.i355.i.preheader ]
  %prol.iter2195 = phi i64 [ %prol.iter2195.next, %l_tail_body.i.i.i355.i.prol ], [ 0, %l_tail_body.i.i.i355.i.preheader ]
  %tp.i.i.i356.i.prol = getelementptr inbounds i8, ptr %ptr.i.i.i239.i, i64 %ti.i.i.i247858.i.prol
  %tb.i.i.i357.i.prol = load i8, ptr %tp.i.i.i356.i.prol, align 1
  %tz.i.i.i358.i.prol = zext i8 %tb.i.i.i357.i.prol to i64
  %tx.i.i.i359.i.prol = xor i64 %tacc.i.i.i248859.i.prol, %tz.i.i.i358.i.prol
  %tacc_next.i.i.i360.i.prol = mul i64 %tx.i.i.i359.i.prol, 1099511628211
  %ti_next.i.i.i361.i.prol = add nuw nsw i64 %ti.i.i.i247858.i.prol, 1
  %prol.iter2195.next = add i64 %prol.iter2195, 1
  %prol.iter2195.cmp.not = icmp eq i64 %prol.iter2195.next, %xtraiter2193
  br i1 %prol.iter2195.cmp.not, label %l_tail_body.i.i.i355.i.prol.loopexit, label %l_tail_body.i.i.i355.i.prol, !llvm.loop !369

l_tail_body.i.i.i355.i.prol.loopexit:             ; preds = %l_tail_body.i.i.i355.i.prol, %l_tail_body.i.i.i355.i.preheader
  %tacc_next.i.i.i360.i.lcssa.unr = phi i64 [ undef, %l_tail_body.i.i.i355.i.preheader ], [ %tacc_next.i.i.i360.i.prol, %l_tail_body.i.i.i355.i.prol ]
  %tacc.i.i.i248859.i.unr = phi i64 [ %acc_next.i.i.i375.i.lcssa, %l_tail_body.i.i.i355.i.preheader ], [ %tacc_next.i.i.i360.i.prol, %l_tail_body.i.i.i355.i.prol ]
  %ti.i.i.i247858.i.unr = phi i64 [ %idx_next.i.i.i376.i.lcssa, %l_tail_body.i.i.i355.i.preheader ], [ %ti_next.i.i.i361.i.prol, %l_tail_body.i.i.i355.i.prol ]
  %106 = sub i64 %idx_next.i.i.i376.i.lcssa, %len.i.i.i235.i
  %107 = icmp ugt i64 %106, -4
  br i1 %107, label %l_done.i.i.i250.i, label %l_tail_body.i.i.i355.i.preheader.new

l_tail_body.i.i.i355.i.preheader.new:             ; preds = %l_tail_body.i.i.i355.i.prol.loopexit
  %invariant.gep2221 = getelementptr i8, ptr %ptr.i.i.i239.i, i64 1
  %invariant.gep2223 = getelementptr i8, ptr %ptr.i.i.i239.i, i64 2
  %invariant.gep2225 = getelementptr i8, ptr %ptr.i.i.i239.i, i64 3
  br label %l_tail_body.i.i.i355.i

l_body.i.i.i362.i:                                ; preds = %l_body.i.i.i362.i, %l_body.i.i.i362.preheader.i.new
  %acc.i.i.i243854.i = phi i64 [ %seed.i.i.i240.i, %l_body.i.i.i362.preheader.i.new ], [ %acc_next.i.i.i375.i.1, %l_body.i.i.i362.i ]
  %idx.i.i.i242853.i = phi i64 [ 0, %l_body.i.i.i362.preheader.i.new ], [ %idx_next.i.i.i376.i.1, %l_body.i.i.i362.i ]
  %niter2192 = phi i64 [ 0, %l_body.i.i.i362.preheader.i.new ], [ %niter2192.next.1, %l_body.i.i.i362.i ]
  %lp.i.i.i363.i = getelementptr inbounds i8, ptr %ptr.i.i.i239.i, i64 %idx.i.i.i242853.i
  %lane.i.i.i364.i = load i64, ptr %lp.i.i.i363.i, align 4
  %lm.i.i.i365.i = mul i64 %lane.i.i.i364.i, -4417276706812531889
  %lx.i.i.i366.i = xor i64 %lm.i.i.i365.i, %acc.i.i.i243854.i
  %s1.i2.i.i.i367.i = lshr i64 %lx.i.i.i366.i, 30
  %x1.i3.i.i.i368.i = xor i64 %s1.i2.i.i.i367.i, %lx.i.i.i366.i
  %m1.i4.i.i.i369.i = mul i64 %x1.i3.i.i.i368.i, -4658895280553007687
  %s2.i5.i.i.i370.i = lshr i64 %m1.i4.i.i.i369.i, 27
  %x2.i6.i.i.i371.i = xor i64 %s2.i5.i.i.i370.i, %m1.i4.i.i.i369.i
  %m2.i7.i.i.i372.i = mul i64 %x2.i6.i.i.i371.i, -7723592293110705685
  %s3.i8.i.i.i373.i = lshr i64 %m2.i7.i.i.i372.i, 31
  %x3.i9.i.i.i374.i = xor i64 %s3.i8.i.i.i373.i, %m2.i7.i.i.i372.i
  %acc_next.i.i.i375.i = add i64 %x3.i9.i.i.i374.i, %idx.i.i.i242853.i
  %idx_next.i.i.i376.i = or disjoint i64 %idx.i.i.i242853.i, 8
  %lp.i.i.i363.i.1 = getelementptr inbounds i8, ptr %ptr.i.i.i239.i, i64 %idx_next.i.i.i376.i
  %lane.i.i.i364.i.1 = load i64, ptr %lp.i.i.i363.i.1, align 4
  %lm.i.i.i365.i.1 = mul i64 %lane.i.i.i364.i.1, -4417276706812531889
  %lx.i.i.i366.i.1 = xor i64 %lm.i.i.i365.i.1, %acc_next.i.i.i375.i
  %s1.i2.i.i.i367.i.1 = lshr i64 %lx.i.i.i366.i.1, 30
  %x1.i3.i.i.i368.i.1 = xor i64 %s1.i2.i.i.i367.i.1, %lx.i.i.i366.i.1
  %m1.i4.i.i.i369.i.1 = mul i64 %x1.i3.i.i.i368.i.1, -4658895280553007687
  %s2.i5.i.i.i370.i.1 = lshr i64 %m1.i4.i.i.i369.i.1, 27
  %x2.i6.i.i.i371.i.1 = xor i64 %s2.i5.i.i.i370.i.1, %m1.i4.i.i.i369.i.1
  %m2.i7.i.i.i372.i.1 = mul i64 %x2.i6.i.i.i371.i.1, -7723592293110705685
  %s3.i8.i.i.i373.i.1 = lshr i64 %m2.i7.i.i.i372.i.1, 31
  %x3.i9.i.i.i374.i.1 = xor i64 %s3.i8.i.i.i373.i.1, %m2.i7.i.i.i372.i.1
  %acc_next.i.i.i375.i.1 = add i64 %x3.i9.i.i.i374.i.1, %idx_next.i.i.i376.i
  %idx_next.i.i.i376.i.1 = add nuw nsw i64 %idx.i.i.i242853.i, 16
  %niter2192.next.1 = add i64 %niter2192, 2
  %niter2192.ncmp.1.not = icmp eq i64 %niter2192.next.1, %unroll_iter2191
  br i1 %niter2192.ncmp.1.not, label %l_tail_cond.i.i.i246.preheader.i.unr-lcssa, label %l_body.i.i.i362.i

l_tail_body.i.i.i355.i:                           ; preds = %l_tail_body.i.i.i355.i, %l_tail_body.i.i.i355.i.preheader.new
  %tacc.i.i.i248859.i = phi i64 [ %tacc.i.i.i248859.i.unr, %l_tail_body.i.i.i355.i.preheader.new ], [ %tacc_next.i.i.i360.i.3, %l_tail_body.i.i.i355.i ]
  %ti.i.i.i247858.i = phi i64 [ %ti.i.i.i247858.i.unr, %l_tail_body.i.i.i355.i.preheader.new ], [ %ti_next.i.i.i361.i.3, %l_tail_body.i.i.i355.i ]
  %tp.i.i.i356.i = getelementptr inbounds i8, ptr %ptr.i.i.i239.i, i64 %ti.i.i.i247858.i
  %tb.i.i.i357.i = load i8, ptr %tp.i.i.i356.i, align 1
  %tz.i.i.i358.i = zext i8 %tb.i.i.i357.i to i64
  %tx.i.i.i359.i = xor i64 %tacc.i.i.i248859.i, %tz.i.i.i358.i
  %tacc_next.i.i.i360.i = mul i64 %tx.i.i.i359.i, 1099511628211
  %gep2222 = getelementptr i8, ptr %invariant.gep2221, i64 %ti.i.i.i247858.i
  %tb.i.i.i357.i.1 = load i8, ptr %gep2222, align 1
  %tz.i.i.i358.i.1 = zext i8 %tb.i.i.i357.i.1 to i64
  %tx.i.i.i359.i.1 = xor i64 %tacc_next.i.i.i360.i, %tz.i.i.i358.i.1
  %tacc_next.i.i.i360.i.1 = mul i64 %tx.i.i.i359.i.1, 1099511628211
  %gep2224 = getelementptr i8, ptr %invariant.gep2223, i64 %ti.i.i.i247858.i
  %tb.i.i.i357.i.2 = load i8, ptr %gep2224, align 1
  %tz.i.i.i358.i.2 = zext i8 %tb.i.i.i357.i.2 to i64
  %tx.i.i.i359.i.2 = xor i64 %tacc_next.i.i.i360.i.1, %tz.i.i.i358.i.2
  %tacc_next.i.i.i360.i.2 = mul i64 %tx.i.i.i359.i.2, 1099511628211
  %gep2226 = getelementptr i8, ptr %invariant.gep2225, i64 %ti.i.i.i247858.i
  %tb.i.i.i357.i.3 = load i8, ptr %gep2226, align 1
  %tz.i.i.i358.i.3 = zext i8 %tb.i.i.i357.i.3 to i64
  %tx.i.i.i359.i.3 = xor i64 %tacc_next.i.i.i360.i.2, %tz.i.i.i358.i.3
  %tacc_next.i.i.i360.i.3 = mul i64 %tx.i.i.i359.i.3, 1099511628211
  %ti_next.i.i.i361.i.3 = add nuw nsw i64 %ti.i.i.i247858.i, 4
  %exitcond920.not.i.3 = icmp eq i64 %ti_next.i.i.i361.i.3, %len.i.i.i235.i
  br i1 %exitcond920.not.i.3, label %l_done.i.i.i250.i, label %l_tail_body.i.i.i355.i

l_done.i.i.i250.i:                                ; preds = %l_tail_body.i.i.i355.i.prol.loopexit, %l_tail_body.i.i.i355.i, %l_tail_cond.i.i.i246.preheader.i
  %tacc.i.i.i248.lcssa.i = phi i64 [ %acc_next.i.i.i375.i.lcssa, %l_tail_cond.i.i.i246.preheader.i ], [ %tacc_next.i.i.i360.i.lcssa.unr, %l_tail_body.i.i.i355.i.prol.loopexit ], [ %tacc_next.i.i.i360.i.3, %l_tail_body.i.i.i355.i ]
  %s1.i.i.i.i251.i = lshr i64 %tacc.i.i.i248.lcssa.i, 30
  %x1.i.i.i.i252.i = xor i64 %s1.i.i.i.i251.i, %tacc.i.i.i248.lcssa.i
  br label %archx_hash_str.exit.i.i259.i

archx_hash_str.exit.i.i259.i:                     ; preds = %l_done.i.i.i250.i, %sso_mix.i.i.i388.i
  %x1.i.i.i.i252.sink.i = phi i64 [ %x1.i.i.i.i252.i, %l_done.i.i.i250.i ], [ %x1.i11.i.i.i396.i, %sso_mix.i.i.i388.i ]
  %m1.i.i.i.i253.i = mul i64 %x1.i.i.i.i252.sink.i, -4658895280553007687
  %s2.i.i.i.i254.i = lshr i64 %m1.i.i.i.i253.i, 27
  %x2.i.i.i.i255.i = xor i64 %s2.i.i.i.i254.i, %m1.i.i.i.i253.i
  %m2.i.i.i.i256.i = mul i64 %x2.i.i.i.i255.i, -7723592293110705685
  %s3.i.i.i.i257.i = lshr i64 %m2.i.i.i.i256.i, 31
  %x3.i.i.i.i258.i = xor i64 %s3.i.i.i.i257.i, %m2.i.i.i.i256.i
  br i1 %is_z.i.i, label %archx_dict_lookup_str.exit408.i, label %chk_ctrl.i.i.i263.i

chk_ctrl.i.i.i263.i:                              ; preds = %archx_hash_str.exit.i.i259.i
  %ctrl.i.i.i266.i = load ptr, ptr %ctrl_p.i, align 8
  %c_null.i.i.i267.i = icmp eq ptr %ctrl.i.i.i266.i, null
  br i1 %c_null.i.i.i267.i, label %archx_dict_lookup_str.exit408.i, label %do_probe.i.i.i268.i

do_probe.i.i.i268.i:                              ; preds = %chk_ctrl.i.i.i263.i
  %mask.i.i.i271.i = load i64, ptr %mask_p.i.i, align 8
  %keys.i.i.i272.i = load ptr, ptr %keys_p.i.i, align 8
  %108 = getelementptr i8, ptr %ctrl.i.i.i266.i, i64 %mask.i.i.i271.i
  %idx_base.i.i.i273.i = getelementptr i8, ptr %108, i64 17
  %h2_64.i.i.i274.i = lshr i64 %m2.i.i.i.i256.i, 57
  %h2.i.i.i275.i = trunc i64 %h2_64.i.i.i274.i to i8
  %h2_ins.i.i.i276.i = insertelement <16 x i8> poison, i8 %h2.i.i.i275.i, i64 0
  %h2_vec.i.i.i277.i = shufflevector <16 x i8> %h2_ins.i.i.i276.i, <16 x i8> poison, <16 x i32> zeroinitializer
  %pos0.i.i.i278.i = and i64 %mask.i.i.i271.i, %x3.i.i.i.i258.i
  %bp_i.i.i.i.i322.i = and i64 %w1.i.i.i234.i, -4
  %bp.i.i.i.i326.i = inttoptr i64 %bp_i.i.i.i.i322.i to ptr
  %bp4.i.i.i.i328.i = getelementptr inbounds i8, ptr %bp.i.i.i.i326.i, i64 4
  %rem.i.i.i.i329.i = add nsw i64 %len.i.i.i235.i, -4
  br label %probe.i.i.i279.i

probe.i.i.i279.i:                                 ; preds = %next_grp.i.i.i343.i, %do_probe.i.i.i268.i
  %pos.i.i.i280.i = phi i64 [ %pos0.i.i.i278.i, %do_probe.i.i.i268.i ], [ %pos_next.i.i.i346.i, %next_grp.i.i.i343.i ]
  %step.i.i.i281.i = phi i64 [ 0, %do_probe.i.i.i268.i ], [ %step_next.i.i.i344.i, %next_grp.i.i.i343.i ]
  %avail.i.i.i282.i = phi i64 [ -1, %do_probe.i.i.i268.i ], [ %avail_cur.i.i.i337.i, %next_grp.i.i.i343.i ]
  %gp.i.i.i283.i = getelementptr inbounds i8, ptr %ctrl.i.i.i266.i, i64 %pos.i.i.i280.i
  %grp.i.i.i284.i = load <16 x i8>, ptr %gp.i.i.i283.i, align 1
  %mcmp.i.i.i285.i = icmp eq <16 x i8> %grp.i.i.i284.i, %h2_vec.i.i.i277.i
  %mbits.i.i.i286.i = bitcast <16 x i1> %mcmp.i.i.i285.i to i16
  %has_m.not.i.i.i290861.i = icmp eq i16 %mbits.i.i.i286.i, 0
  br i1 %has_m.not.i.i.i290861.i, label %chk_empty.i.i.i334.i, label %chk_key.i.i.i291.preheader.i

chk_key.i.i.i291.preheader.i:                     ; preds = %probe.i.i.i279.i
  %mmask0.i.i.i287.i = zext i16 %mbits.i.i.i286.i to i32
  br label %chk_key.i.i.i291.i

chk_key.i.i.i291.i:                               ; preds = %mbit_cont.i.i.i308.i, %chk_key.i.i.i291.preheader.i
  %mmask.i.i.i289862.i = phi i32 [ %mmask_next.i.i.i310.i, %mbit_cont.i.i.i308.i ], [ %mmask0.i.i.i287.i, %chk_key.i.i.i291.preheader.i ]
  %tz.i2.i.i292.i = call i32 @llvm.cttz.i32(i32 %mmask.i.i.i289862.i, i1 true), !range !366
  %tz64.i.i.i293.i = zext nneg i32 %tz.i2.i.i292.i to i64
  %s_add.i.i.i294.i = add i64 %pos.i.i.i280.i, %tz64.i.i.i293.i
  %slot.i.i.i295.i = and i64 %s_add.i.i.i294.i, %mask.i.i.i271.i
  %ip.i.i.i296.i = getelementptr inbounds i32, ptr %idx_base.i.i.i273.i, i64 %slot.i.i.i295.i
  %didx32.i.i.i297.i = load i32, ptr %ip.i.i.i296.i, align 4
  %didx.i.i.i298.i = zext i32 %didx32.i.i.i297.i to i64
  %kp.i.i.i299.i = getelementptr inbounds %ArchxStr, ptr %keys.i.i.i272.i, i64 %didx.i.i.i298.i
  %cand_k.unpack.i.i.i300.i = load i64, ptr %kp.i.i.i299.i, align 8
  %cand_k.elt1.i.i.i301.i = getelementptr inbounds %ArchxStr, ptr %keys.i.i.i272.i, i64 %didx.i.i.i298.i, i32 1
  %cand_k.unpack2.i.i.i302.i = load i64, ptr %cand_k.elt1.i.i.i301.i, align 8
  %w0_eq.i.i.i.i305.i = icmp eq i64 %cand_k.unpack.i.i.i300.i, %w0.i.i.i233.i
  br i1 %w0_eq.i.i.i.i305.i, label %chk_len.i.i.i.i316.i, label %mbit_cont.i.i.i308.i

chk_len.i.i.i.i316.i:                             ; preds = %chk_key.i.i.i291.i
  br i1 %short.i.i.i236.i, label %cmp_short.i.i.i.i332.i, label %cmp_long.i.i.i.i320.i

cmp_short.i.i.i.i332.i:                           ; preds = %chk_len.i.i.i.i316.i
  %eq_s.i.i.i.i333.i = icmp eq i64 %cand_k.unpack2.i.i.i302.i, %w1.i.i.i234.i
  br i1 %eq_s.i.i.i.i333.i, label %found.i.i.i311.i, label %mbit_cont.i.i.i308.i

cmp_long.i.i.i.i320.i:                            ; preds = %chk_len.i.i.i.i316.i
  %ap_i.i.i.i.i321.i = and i64 %cand_k.unpack2.i.i.i302.i, -4
  %same_ptr.i.i.i.i323.i = icmp eq i64 %ap_i.i.i.i.i321.i, %bp_i.i.i.i.i322.i
  br i1 %same_ptr.i.i.i.i323.i, label %found.i.i.i311.i, label %archx_str_eq.exit.i.i.i306.i

archx_str_eq.exit.i.i.i306.i:                     ; preds = %cmp_long.i.i.i.i320.i
  %ap.i.i.i.i325.i = inttoptr i64 %ap_i.i.i.i.i321.i to ptr
  %ap4.i.i.i.i327.i = getelementptr inbounds i8, ptr %ap.i.i.i.i325.i, i64 4
  %bcmp.i.i.i.i330.i = call i32 @bcmp(ptr nonnull %ap4.i.i.i.i327.i, ptr nonnull %bp4.i.i.i.i328.i, i64 %rem.i.i.i.i329.i)
  %eq_m.i.i.i.i331.i = icmp eq i32 %bcmp.i.i.i.i330.i, 0
  br i1 %eq_m.i.i.i.i331.i, label %found.i.i.i311.i, label %mbit_cont.i.i.i308.i

mbit_cont.i.i.i308.i:                             ; preds = %archx_str_eq.exit.i.i.i306.i, %cmp_short.i.i.i.i332.i, %chk_key.i.i.i291.i
  %mm1.i.i.i309.i = add nsw i32 %mmask.i.i.i289862.i, -1
  %mmask_next.i.i.i310.i = and i32 %mm1.i.i.i309.i, %mmask.i.i.i289862.i
  %has_m.not.i.i.i290.i = icmp eq i32 %mmask_next.i.i.i310.i, 0
  br i1 %has_m.not.i.i.i290.i, label %chk_empty.i.i.i334.i, label %chk_key.i.i.i291.i

chk_empty.i.i.i334.i:                             ; preds = %mbit_cont.i.i.i308.i, %probe.i.i.i279.i
  %need_a.i.i.i335.i = icmp slt i64 %avail.i.i.i282.i, 0
  br i1 %need_a.i.i.i335.i, label %find_a.i.i.i347.i, label %after_a.i.i.i336.i

find_a.i.i.i347.i:                                ; preds = %chk_empty.i.i.i334.i
  %acmp.i.i.i348.i = icmp slt <16 x i8> %grp.i.i.i284.i, zeroinitializer
  %abits16.i.i.i349.i = bitcast <16 x i1> %acmp.i.i.i348.i to i16
  %has_a0.not.i.i.i350.i = icmp eq i16 %abits16.i.i.i349.i, 0
  br i1 %has_a0.not.i.i.i350.i, label %after_a.i.i.i336.i, label %set_a.i.i.i351.i

set_a.i.i.i351.i:                                 ; preds = %find_a.i.i.i347.i
  %109 = call i16 @llvm.cttz.i16(i16 %abits16.i.i.i349.i, i1 true), !range !367
  %atz64.i.i.i352.i = zext nneg i16 %109 to i64
  %as_add.i.i.i353.i = add i64 %pos.i.i.i280.i, %atz64.i.i.i352.i
  %aslot.i.i.i354.i = and i64 %as_add.i.i.i353.i, %mask.i.i.i271.i
  br label %after_a.i.i.i336.i

after_a.i.i.i336.i:                               ; preds = %set_a.i.i.i351.i, %find_a.i.i.i347.i, %chk_empty.i.i.i334.i
  %avail_cur.i.i.i337.i = phi i64 [ %avail.i.i.i282.i, %chk_empty.i.i.i334.i ], [ -1, %find_a.i.i.i347.i ], [ %aslot.i.i.i354.i, %set_a.i.i.i351.i ]
  %ecmp.i.i.i338.i = icmp eq <16 x i8> %grp.i.i.i284.i, <i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128>
  %ebits.i.i.i339.i = bitcast <16 x i1> %ecmp.i.i.i338.i to i16
  %has_e.not.i.i.i340.i = icmp eq i16 %ebits.i.i.i339.i, 0
  br i1 %has_e.not.i.i.i340.i, label %next_grp.i.i.i343.i, label %not_found_avail.i.i.i341.i

next_grp.i.i.i343.i:                              ; preds = %after_a.i.i.i336.i
  %step_next.i.i.i344.i = add i64 %step.i.i.i281.i, 16
  %padd.i.i.i345.i = add i64 %step_next.i.i.i344.i, %pos.i.i.i280.i
  %pos_next.i.i.i346.i = and i64 %padd.i.i.i345.i, %mask.i.i.i271.i
  br label %probe.i.i.i279.i

found.i.i.i311.i:                                 ; preds = %archx_str_eq.exit.i.i.i306.i, %cmp_long.i.i.i.i320.i, %cmp_short.i.i.i.i332.i
  %f0.i.i.i312.i = insertvalue { i64, i64 } poison, i64 %didx.i.i.i298.i, 0
  %f1.i.i.i313.i = insertvalue { i64, i64 } %f0.i.i.i312.i, i64 %slot.i.i.i295.i, 1
  br label %archx_dict_lookup_str.exit408.i

not_found_avail.i.i.i341.i:                       ; preds = %after_a.i.i.i336.i
  %nf1.i.i.i342.i = insertvalue { i64, i64 } { i64 -1, i64 poison }, i64 %avail_cur.i.i.i337.i, 1
  br label %archx_dict_lookup_str.exit408.i

archx_dict_lookup_str.exit408.i:                  ; preds = %not_found_avail.i.i.i341.i, %found.i.i.i311.i, %chk_ctrl.i.i.i263.i, %archx_hash_str.exit.i.i259.i
  %common.ret.op.i3.i.i314.i = phi { i64, i64 } [ %f1.i.i.i313.i, %found.i.i.i311.i ], [ %nf1.i.i.i342.i, %not_found_avail.i.i.i341.i ], [ { i64 -1, i64 -1 }, %chk_ctrl.i.i.i263.i ], [ { i64 -1, i64 -1 }, %archx_hash_str.exit.i.i259.i ]
  %didx.i315.i = extractvalue { i64, i64 } %common.ret.op.i3.i.i314.i, 0
  %t302.i = icmp sgt i64 %didx.i315.i, -1
  br i1 %t302.i, label %dget2.hit.91.i, label %dget2.merge.95.i

dget2.hit.91.i:                                   ; preds = %archx_dict_lookup_str.exit408.i
  %t306.i = load ptr, ptr %t159.i, align 8
  %t307.i = getelementptr inbounds i64, ptr %t306.i, i64 %didx.i315.i
  %t308.i = load i64, ptr %t307.i, align 8
  br label %dget2.merge.95.i

dget2.merge.95.i:                                 ; preds = %dget2.hit.91.i, %archx_dict_lookup_str.exit408.i
  %t309.i = phi i64 [ %t308.i, %dget2.hit.91.i ], [ 0, %archx_dict_lookup_str.exit408.i ]
  %t310.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.checksum.129.1863.i, i64 %t309.i)
  %t312.i = extractvalue { i64, i1 } %t310.i, 1
  br i1 %t312.i, label %overflow.add.96.i, label %overflow.ok.97.i

overflow.add.96.i:                                ; preds = %dget2.merge.95.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.97.i:                                 ; preds = %dget2.merge.95.i
  %t311.i = extractvalue { i64, i1 } %t310.i, 0
  %tag.i129.i = and i64 %w1.i.i.i234.i, 1
  %owned.not.i130.i = icmp eq i64 %tag.i129.i, 0
  %or.cond758.i = select i1 %short.i.i.i236.i, i1 true, i1 %owned.not.i130.i
  br i1 %or.cond758.i, label %archx_str_drop.exit134.i, label %do_free.i131.i

do_free.i131.i:                                   ; preds = %overflow.ok.97.i
  %raw.i132.i = and i64 %w1.i.i.i234.i, -2
  %ptr.i133.i = inttoptr i64 %raw.i132.i to ptr
  call void @free(ptr %ptr.i133.i)
  br label %archx_str_drop.exit134.i

archx_str_drop.exit134.i:                         ; preds = %do_free.i131.i, %overflow.ok.97.i
  %t315.i = add nuw nsw i64 %for.p.261.0864.i, 1
  %exitcond921.not.i = icmp eq i64 %t315.i, 1024
  br i1 %exitcond921.not.i, label %l_done.i.i.i419.i, label %nidx.ok.90.i

l_done.i.i.i419.i:                                ; preds = %archx_str_drop.exit134.i
  br i1 %is_z.i.i, label %archx_dict_lookup_str.exit541.i, label %chk_ctrl.i.i.i432.i

chk_ctrl.i.i.i432.i:                              ; preds = %l_done.i.i.i419.i
  %ctrl.i.i.i435.i = load ptr, ptr %ctrl_p.i, align 8
  %c_null.i.i.i436.i = icmp eq ptr %ctrl.i.i.i435.i, null
  br i1 %c_null.i.i.i436.i, label %archx_dict_lookup_str.exit541.i, label %do_probe.i.i.i437.i

do_probe.i.i.i437.i:                              ; preds = %chk_ctrl.i.i.i432.i
  %mask.i.i.i440.i = load i64, ptr %mask_p.i.i, align 8
  %keys.i.i.i441.i = load ptr, ptr %keys_p.i.i, align 8
  %110 = getelementptr i8, ptr %ctrl.i.i.i435.i, i64 %mask.i.i.i440.i
  %idx_base.i.i.i442.i = getelementptr i8, ptr %110, i64 17
  %pos0.i.i.i447.i = and i64 %mask.i.i.i440.i, 7840821588020221045
  br label %probe.i.i.i448.i

probe.i.i.i448.i:                                 ; preds = %next_grp.i.i.i507.i, %do_probe.i.i.i437.i
  %pos.i.i.i449.i = phi i64 [ %pos0.i.i.i447.i, %do_probe.i.i.i437.i ], [ %pos_next.i.i.i510.i, %next_grp.i.i.i507.i ]
  %step.i.i.i450.i = phi i64 [ 0, %do_probe.i.i.i437.i ], [ %step_next.i.i.i508.i, %next_grp.i.i.i507.i ]
  %avail.i.i.i451.i = phi i64 [ -1, %do_probe.i.i.i437.i ], [ %avail_cur.i.i.i501.i, %next_grp.i.i.i507.i ]
  %gp.i.i.i452.i = getelementptr inbounds i8, ptr %ctrl.i.i.i435.i, i64 %pos.i.i.i449.i
  %grp.i.i.i453.i = load <16 x i8>, ptr %gp.i.i.i452.i, align 1
  %mcmp.i.i.i454.i = icmp eq <16 x i8> %grp.i.i.i453.i, <i8 54, i8 54, i8 54, i8 54, i8 54, i8 54, i8 54, i8 54, i8 54, i8 54, i8 54, i8 54, i8 54, i8 54, i8 54, i8 54>
  %mbits.i.i.i455.i = bitcast <16 x i1> %mcmp.i.i.i454.i to i16
  %has_m.not.i.i.i459871.i = icmp eq i16 %mbits.i.i.i455.i, 0
  br i1 %has_m.not.i.i.i459871.i, label %chk_empty.i.i.i498.i, label %chk_key.i.i.i460.preheader.i

chk_key.i.i.i460.preheader.i:                     ; preds = %probe.i.i.i448.i
  %mmask0.i.i.i456.i = zext i16 %mbits.i.i.i455.i to i32
  br label %chk_key.i.i.i460.i

chk_key.i.i.i460.i:                               ; preds = %mbit_cont.i.i.i476.i, %chk_key.i.i.i460.preheader.i
  %mmask.i.i.i458872.i = phi i32 [ %mmask_next.i.i.i478.i, %mbit_cont.i.i.i476.i ], [ %mmask0.i.i.i456.i, %chk_key.i.i.i460.preheader.i ]
  %tz.i2.i.i461.i = call i32 @llvm.cttz.i32(i32 %mmask.i.i.i458872.i, i1 true), !range !366
  %tz64.i.i.i462.i = zext nneg i32 %tz.i2.i.i461.i to i64
  %s_add.i.i.i463.i = add i64 %pos.i.i.i449.i, %tz64.i.i.i462.i
  %slot.i.i.i464.i = and i64 %s_add.i.i.i463.i, %mask.i.i.i440.i
  %ip.i.i.i465.i = getelementptr inbounds i32, ptr %idx_base.i.i.i442.i, i64 %slot.i.i.i464.i
  %didx32.i.i.i466.i = load i32, ptr %ip.i.i.i465.i, align 4
  %didx.i.i.i467.i = zext i32 %didx32.i.i.i466.i to i64
  %kp.i.i.i468.i = getelementptr inbounds %ArchxStr, ptr %keys.i.i.i441.i, i64 %didx.i.i.i467.i
  %cand_k.unpack.i.i.i469.i = load i64, ptr %kp.i.i.i468.i, align 8
  %w0_eq.i.i.i.i473.i = icmp eq i64 %cand_k.unpack.i.i.i469.i, 7310294788903796754
  br i1 %w0_eq.i.i.i.i473.i, label %cmp_long.i.i.i.i487.i, label %mbit_cont.i.i.i476.i

cmp_long.i.i.i.i487.i:                            ; preds = %chk_key.i.i.i460.i
  %cand_k.elt1.i.i.i470.i = getelementptr inbounds %ArchxStr, ptr %keys.i.i.i441.i, i64 %didx.i.i.i467.i, i32 1
  %cand_k.unpack2.i.i.i471.i = load i64, ptr %cand_k.elt1.i.i.i470.i, align 8
  %ap_i.i.i.i.i488.i = and i64 %cand_k.unpack2.i.i.i471.i, -4
  %same_ptr.i.i.i.i489.i = icmp eq i64 %ap_i.i.i.i.i488.i, ptrtoint (ptr @.str.2 to i64)
  br i1 %same_ptr.i.i.i.i489.i, label %found.i.i.i479.i, label %archx_str_eq.exit.i.i.i474.i

archx_str_eq.exit.i.i.i474.i:                     ; preds = %cmp_long.i.i.i.i487.i
  %ap.i.i.i.i491.i = inttoptr i64 %ap_i.i.i.i.i488.i to ptr
  %ap4.i.i.i.i492.i = getelementptr inbounds i8, ptr %ap.i.i.i.i491.i, i64 4
  %bcmp.i.i.i.i494.i = call i32 @bcmp(ptr noundef nonnull dereferenceable(14) %ap4.i.i.i.i492.i, ptr noundef nonnull dereferenceable(14) getelementptr inbounds ([19 x i8], ptr @.str.2, i64 0, i64 4), i64 14)
  %eq_m.i.i.i.i495.i = icmp eq i32 %bcmp.i.i.i.i494.i, 0
  br i1 %eq_m.i.i.i.i495.i, label %found.i.i.i479.i, label %mbit_cont.i.i.i476.i

mbit_cont.i.i.i476.i:                             ; preds = %archx_str_eq.exit.i.i.i474.i, %chk_key.i.i.i460.i
  %mm1.i.i.i477.i = add nsw i32 %mmask.i.i.i458872.i, -1
  %mmask_next.i.i.i478.i = and i32 %mm1.i.i.i477.i, %mmask.i.i.i458872.i
  %has_m.not.i.i.i459.i = icmp eq i32 %mmask_next.i.i.i478.i, 0
  br i1 %has_m.not.i.i.i459.i, label %chk_empty.i.i.i498.i, label %chk_key.i.i.i460.i

chk_empty.i.i.i498.i:                             ; preds = %mbit_cont.i.i.i476.i, %probe.i.i.i448.i
  %need_a.i.i.i499.i = icmp slt i64 %avail.i.i.i451.i, 0
  br i1 %need_a.i.i.i499.i, label %find_a.i.i.i511.i, label %after_a.i.i.i500.i

find_a.i.i.i511.i:                                ; preds = %chk_empty.i.i.i498.i
  %acmp.i.i.i512.i = icmp slt <16 x i8> %grp.i.i.i453.i, zeroinitializer
  %abits16.i.i.i513.i = bitcast <16 x i1> %acmp.i.i.i512.i to i16
  %has_a0.not.i.i.i514.i = icmp eq i16 %abits16.i.i.i513.i, 0
  br i1 %has_a0.not.i.i.i514.i, label %after_a.i.i.i500.i, label %set_a.i.i.i515.i

set_a.i.i.i515.i:                                 ; preds = %find_a.i.i.i511.i
  %111 = call i16 @llvm.cttz.i16(i16 %abits16.i.i.i513.i, i1 true), !range !367
  %atz64.i.i.i516.i = zext nneg i16 %111 to i64
  %as_add.i.i.i517.i = add i64 %pos.i.i.i449.i, %atz64.i.i.i516.i
  %aslot.i.i.i518.i = and i64 %as_add.i.i.i517.i, %mask.i.i.i440.i
  br label %after_a.i.i.i500.i

after_a.i.i.i500.i:                               ; preds = %set_a.i.i.i515.i, %find_a.i.i.i511.i, %chk_empty.i.i.i498.i
  %avail_cur.i.i.i501.i = phi i64 [ %avail.i.i.i451.i, %chk_empty.i.i.i498.i ], [ -1, %find_a.i.i.i511.i ], [ %aslot.i.i.i518.i, %set_a.i.i.i515.i ]
  %ecmp.i.i.i502.i = icmp eq <16 x i8> %grp.i.i.i453.i, <i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128>
  %ebits.i.i.i503.i = bitcast <16 x i1> %ecmp.i.i.i502.i to i16
  %has_e.not.i.i.i504.i = icmp eq i16 %ebits.i.i.i503.i, 0
  br i1 %has_e.not.i.i.i504.i, label %next_grp.i.i.i507.i, label %not_found_avail.i.i.i505.i

next_grp.i.i.i507.i:                              ; preds = %after_a.i.i.i500.i
  %step_next.i.i.i508.i = add i64 %step.i.i.i450.i, 16
  %padd.i.i.i509.i = add i64 %step_next.i.i.i508.i, %pos.i.i.i449.i
  %pos_next.i.i.i510.i = and i64 %padd.i.i.i509.i, %mask.i.i.i440.i
  br label %probe.i.i.i448.i

found.i.i.i479.i:                                 ; preds = %archx_str_eq.exit.i.i.i474.i, %cmp_long.i.i.i.i487.i
  %f0.i.i.i480.i = insertvalue { i64, i64 } poison, i64 %didx.i.i.i467.i, 0
  %f1.i.i.i481.i = insertvalue { i64, i64 } %f0.i.i.i480.i, i64 %slot.i.i.i464.i, 1
  br label %archx_dict_lookup_str.exit541.i

not_found_avail.i.i.i505.i:                       ; preds = %after_a.i.i.i500.i
  %nf1.i.i.i506.i = insertvalue { i64, i64 } { i64 -1, i64 poison }, i64 %avail_cur.i.i.i501.i, 1
  br label %archx_dict_lookup_str.exit541.i

archx_dict_lookup_str.exit541.i:                  ; preds = %not_found_avail.i.i.i505.i, %found.i.i.i479.i, %chk_ctrl.i.i.i432.i, %l_done.i.i.i419.i
  %common.ret.op.i3.i.i482.i = phi { i64, i64 } [ %f1.i.i.i481.i, %found.i.i.i479.i ], [ %nf1.i.i.i506.i, %not_found_avail.i.i.i505.i ], [ { i64 -1, i64 -1 }, %chk_ctrl.i.i.i432.i ], [ { i64 -1, i64 -1 }, %l_done.i.i.i419.i ]
  %didx.i483.i = extractvalue { i64, i64 } %common.ret.op.i3.i.i482.i, 0
  %t318.i = icmp slt i64 %didx.i483.i, 0
  br i1 %t318.i, label %if.then.98.i, label %if.merge.100.i

if.then.98.i:                                     ; preds = %archx_dict_lookup_str.exit541.i
  br i1 %is_z.i.i.i, label %dlen.done.103.i, label %dlen.load.102.i

dlen.load.102.i:                                  ; preds = %if.then.98.i
  %t324.i = load i64, ptr %hdr.i.i, align 8
  br label %dlen.done.103.i

dlen.done.103.i:                                  ; preds = %dlen.load.102.i, %if.then.98.i
  %t325.i = phi i64 [ %t324.i, %dlen.load.102.i ], [ 0, %if.then.98.i ]
  %t326.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t311.i, i64 %t325.i)
  %t328.i = extractvalue { i64, i1 } %t326.i, 1
  br i1 %t328.i, label %overflow.add.104.i, label %overflow.ok.105.i

overflow.add.104.i:                               ; preds = %dlen.done.103.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.105.i:                                ; preds = %dlen.done.103.i
  %t327.i = extractvalue { i64, i1 } %t326.i, 0
  br label %if.merge.100.i

if.merge.100.i:                                   ; preds = %overflow.ok.105.i, %archx_dict_lookup_str.exit541.i
  %var.checksum.129.2.i = phi i64 [ %t327.i, %overflow.ok.105.i ], [ %t311.i, %archx_dict_lookup_str.exit541.i ]
  br i1 %is_z.i.i, label %archx_dict_drop_s_i.exit.i, label %dlen.done.108.i

dlen.done.108.i:                                  ; preds = %if.merge.100.i
  %t333.i = load i64, ptr %t158.i, align 8
  %t337873.i = icmp sgt i64 %t333.i, 0
  br i1 %t337873.i, label %foritems.body.110.lr.ph.i, label %archx_dict_drop_s_i.exit.i

foritems.body.110.lr.ph.i:                        ; preds = %dlen.done.108.i
  %t343.i = load ptr, ptr %t159.i, align 8
  br label %foritems.body.110.i

foritems.body.110.i:                              ; preds = %overflow.ok.114.i, %foritems.body.110.lr.ph.i
  %foritems.idx.335.0875.i = phi i64 [ 0, %foritems.body.110.lr.ph.i ], [ %t353.i, %overflow.ok.114.i ]
  %var.checksum.129.3874.i = phi i64 [ %var.checksum.129.2.i, %foritems.body.110.lr.ph.i ], [ %t350.i, %overflow.ok.114.i ]
  %t346.i = getelementptr inbounds i64, ptr %t343.i, i64 %foritems.idx.335.0875.i
  %t347.i = load i64, ptr %t346.i, align 8
  %t349.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.checksum.129.3874.i, i64 %t347.i)
  %t351.i = extractvalue { i64, i1 } %t349.i, 1
  br i1 %t351.i, label %overflow.add.113.i, label %overflow.ok.114.i

overflow.add.113.i:                               ; preds = %foritems.body.110.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.114.i:                                ; preds = %foritems.body.110.i
  %t350.i = extractvalue { i64, i1 } %t349.i, 0
  %t353.i = add nuw nsw i64 %foritems.idx.335.0875.i, 1
  %exitcond922.not.i = icmp eq i64 %t353.i, %t333.i
  br i1 %exitcond922.not.i, label %body.i.i, label %foritems.body.110.i

body.i.i:                                         ; preds = %overflow.ok.114.i
  %keys.i697.i = load ptr, ptr %keys_p.i.i, align 8
  br label %d_elem.i.i

d_elem.i.i:                                       ; preds = %body.i.i, %archx_str_drop.exit.i.i
  %storemerge5.i.i = phi i64 [ %inext.i699.i, %archx_str_drop.exit.i.i ], [ 0, %body.i.i ]
  %t0.i.i = getelementptr inbounds %ArchxStr, ptr %keys.i697.i, i64 %storemerge5.i.i
  %t1.unpack.i.i = load i64, ptr %t0.i.i, align 8
  %t1.elt1.i.i = getelementptr inbounds %ArchxStr, ptr %keys.i697.i, i64 %storemerge5.i.i, i32 1
  %t1.unpack2.i.i = load i64, ptr %t1.elt1.i.i, align 8
  %len.i.i.i = and i64 %t1.unpack.i.i, 4294967295
  %long.i.i.i = icmp ult i64 %len.i.i.i, 13
  %tag.i.i.i = and i64 %t1.unpack2.i.i, 1
  %owned.not.i.i.i = icmp eq i64 %tag.i.i.i, 0
  %or.cond.i.i = select i1 %long.i.i.i, i1 true, i1 %owned.not.i.i.i
  br i1 %or.cond.i.i, label %archx_str_drop.exit.i.i, label %do_free.i.i.i

do_free.i.i.i:                                    ; preds = %d_elem.i.i
  %raw.i.i.i = and i64 %t1.unpack2.i.i, -2
  %ptr.i.i.i = inttoptr i64 %raw.i.i.i to ptr
  call void @free(ptr %ptr.i.i.i)
  br label %archx_str_drop.exit.i.i

archx_str_drop.exit.i.i:                          ; preds = %do_free.i.i.i, %d_elem.i.i
  %inext.i699.i = add nuw nsw i64 %storemerge5.i.i, 1
  %exitcond.not.i700.i = icmp eq i64 %inext.i699.i, %t333.i
  br i1 %exitcond.not.i700.i, label %archx_dict_drop_s_i.exit.i, label %d_elem.i.i

archx_dict_drop_s_i.exit.i:                       ; preds = %archx_str_drop.exit.i.i, %dlen.done.108.i, %if.merge.100.i
  %var.checksum.129.3.lcssa941.i = phi i64 [ %var.checksum.129.2.i, %if.merge.100.i ], [ %var.checksum.129.2.i, %dlen.done.108.i ], [ %t350.i, %archx_str_drop.exit.i.i ]
  %head.i.i = load ptr, ptr %.fca.2.gep.i1134, align 8
  %empty.i.i1141 = icmp eq ptr %head.i.i, null
  br i1 %empty.i.i1141, label %archx_region_rewind_root.exit.i, label %rewind.i.i

rewind.i.i:                                       ; preds = %archx_dict_drop_s_i.exit.i
  %cap_ptr.i.i = getelementptr inbounds i8, ptr %head.i.i, i64 8
  %cap.i.i = load i64, ptr %cap_ptr.i.i, align 8
  %data.i.i = getelementptr inbounds i8, ptr %head.i.i, i64 16
  %end.i.i = getelementptr inbounds i8, ptr %data.i.i, i64 %cap.i.i
  store ptr %data.i.i, ptr %func.region.i, align 8
  store ptr %end.i.i, ptr %.fca.1.gep.i1133, align 8
  store ptr %head.i.i, ptr %.fca.3.gep.i, align 8
  br label %archx_region_rewind_root.exit.i

archx_region_rewind_root.exit.i:                  ; preds = %rewind.i.i, %archx_dict_drop_s_i.exit.i
  %t357.i = add nuw nsw i64 %for.r.133.0877.i, 1
  %exitcond923.not.i = icmp eq i64 %t357.i, 60
  br i1 %exitcond923.not.i, label %overflow.ok.136.i, label %for.body.44.i

overflow.ok.136.i:                                ; preds = %archx_region_rewind_root.exit.i
  %t430.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.checksum.129.3.lcssa941.i, i64 225)
  %t432.i = extractvalue { i64, i1 } %t430.i, 1
  br i1 %t432.i, label %overflow.add.137.i, label %overflow.ok.138.i

overflow.add.137.i:                               ; preds = %overflow.ok.136.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.138.i:                                ; preds = %overflow.ok.136.i
  %dst.i708.i = call noalias align 16 dereferenceable_or_null(20) ptr @malloc(i64 20)
  %isnull.i709.i = icmp eq ptr %dst.i708.i, null
  br i1 %isnull.i709.i, label %oom.i717.i, label %loop.i719.preheader.i

oom.i717.i:                                       ; preds = %overflow.ok.138.i
  call fastcc void @archx_oom_fail()
  unreachable

loop.i719.preheader.i:                            ; preds = %overflow.ok.138.i
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(20) %dst.i708.i, ptr noundef nonnull align 16 dereferenceable(20) %hp.i.i630.i, i64 20, i1 false)
  br label %loop.i719.i

loop.i719.i:                                      ; preds = %archx_str_drop.exit.i729.i, %loop.i719.preheader.i
  %i.i720.i = phi i64 [ %inext.i730.i, %archx_str_drop.exit.i729.i ], [ 0, %loop.i719.preheader.i ]
  %ep.i.i = getelementptr inbounds %ArchxStr, ptr %var.vocab.4.sroa.34.3.i, i64 %i.i720.i
  %t0.unpack.i.i = load i64, ptr %ep.i.i, align 8
  %t0.elt1.i.i = getelementptr inbounds %ArchxStr, ptr %var.vocab.4.sroa.34.3.i, i64 %i.i720.i, i32 1
  %t0.unpack2.i.i = load i64, ptr %t0.elt1.i.i, align 8
  %len.i.i721.i = and i64 %t0.unpack.i.i, 4294967295
  %long.i.i722.i = icmp ult i64 %len.i.i721.i, 13
  %tag.i.i723.i = and i64 %t0.unpack2.i.i, 1
  %owned.not.i.i724.i = icmp eq i64 %tag.i.i723.i, 0
  %or.cond.i725.i = select i1 %long.i.i722.i, i1 true, i1 %owned.not.i.i724.i
  br i1 %or.cond.i725.i, label %archx_str_drop.exit.i729.i, label %do_free.i.i726.i

do_free.i.i726.i:                                 ; preds = %loop.i719.i
  %raw.i.i727.i = and i64 %t0.unpack2.i.i, -2
  %ptr.i.i728.i = inttoptr i64 %raw.i.i727.i to ptr
  call void @free(ptr %ptr.i.i728.i)
  br label %archx_str_drop.exit.i729.i

archx_str_drop.exit.i729.i:                       ; preds = %do_free.i.i726.i, %loop.i719.i
  %inext.i730.i = add nuw nsw i64 %i.i720.i, 1
  %exitcond.not.i731.i = icmp eq i64 %i.i720.i, 511
  br i1 %exitcond.not.i731.i, label %check.free.i.i, label %loop.i719.i

check.free.i.i:                                   ; preds = %archx_str_drop.exit.i729.i
  %is_heap.i.i = icmp sgt i64 %var.vocab.4.sroa.17.3.i, 0
  br i1 %is_heap.i.i, label %do.free.i.i, label %archx_str_drop.exit145.i

do.free.i.i:                                      ; preds = %check.free.i.i
  call void @free(ptr nonnull %var.vocab.4.sroa.34.3.i)
  br label %archx_str_drop.exit145.i

archx_str_drop.exit145.i:                         ; preds = %do.free.i.i, %check.free.i.i
  call void @free(ptr %hp.i.i630.i)
  %t441.i = load ptr, ptr %.fca.2.gep.i1134, align 8
  %empty.i732.i = icmp eq ptr %t441.i, null
  br i1 %empty.i732.i, label %archx_fn_15_full_tour_speed_21_dict_and_slicing_tour.exit, label %loop.i733.i

loop.i733.i:                                      ; preds = %archx_str_drop.exit145.i, %loop.i733.i
  %cur.i.i = phi ptr [ %next.i.i, %loop.i733.i ], [ %t441.i, %archx_str_drop.exit145.i ]
  %next.i.i = load ptr, ptr %cur.i.i, align 8
  call void @free(ptr nonnull %cur.i.i)
  %more.not.i.i1142 = icmp eq ptr %next.i.i, null
  br i1 %more.not.i.i1142, label %archx_fn_15_full_tour_speed_21_dict_and_slicing_tour.exit, label %loop.i733.i

archx_fn_15_full_tour_speed_21_dict_and_slicing_tour.exit: ; preds = %loop.i733.i, %archx_str_drop.exit145.i
  %t431.i = extractvalue { i64, i1 } %t430.i, 0
  %pref64.i.i635.i = zext i32 %pref32.i.i634.i to i64
  %pref_sh.i.i636.i = shl nuw i64 %pref64.i.i635.i, 32
  %w0_out.i.i637.i = or disjoint i64 %pref_sh.i.i636.i, 20
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %func.region.i)
  %t7 = call noalias align 16 dereferenceable_or_null(512) ptr @calloc(i64 64, i64 8)
  %t8 = icmp eq ptr %t7, null
  br i1 %t8, label %calloc.oom.1, label %vector.body2111

vector.body2111:                                  ; preds = %archx_fn_15_full_tour_speed_21_dict_and_slicing_tour.exit, %vector.body2111
  %index2112 = phi i64 [ %index.next2115.1, %vector.body2111 ], [ 0, %archx_fn_15_full_tour_speed_21_dict_and_slicing_tour.exit ]
  %vec.ind2113 = phi <2 x i16> [ %vec.ind.next2114.1, %vector.body2111 ], [ <i16 0, i16 1>, %archx_fn_15_full_tour_speed_21_dict_and_slicing_tour.exit ]
  %112 = getelementptr inbounds i64, ptr %t7, i64 %index2112
  %113 = mul nuw nsw <2 x i16> %vec.ind2113, <i16 37, i16 37>
  %114 = add nuw nsw <2 x i16> %113, <i16 11, i16 11>
  %115 = urem <2 x i16> %114, <i16 97, i16 97>
  %116 = add nuw nsw <2 x i16> %115, <i16 8, i16 8>
  %117 = zext nneg <2 x i16> %116 to <2 x i64>
  store <2 x i64> %117, ptr %112, align 16
  %index.next2115 = or disjoint i64 %index2112, 2
  %118 = getelementptr inbounds i64, ptr %t7, i64 %index.next2115
  %119 = mul <2 x i16> %vec.ind2113, <i16 37, i16 37>
  %120 = add <2 x i16> %119, <i16 85, i16 85>
  %121 = urem <2 x i16> %120, <i16 97, i16 97>
  %122 = add nuw nsw <2 x i16> %121, <i16 8, i16 8>
  %123 = zext nneg <2 x i16> %122 to <2 x i64>
  store <2 x i64> %123, ptr %118, align 16
  %index.next2115.1 = add nuw nsw i64 %index2112, 4
  %vec.ind.next2114.1 = add <2 x i16> %vec.ind2113, <i16 4, i16 4>
  %124 = icmp eq i64 %index.next2115.1, 64
  br i1 %124, label %for.end.5, label %vector.body2111, !llvm.loop !370

calloc.oom.1:                                     ; preds = %archx_fn_15_full_tour_speed_21_dict_and_slicing_tour.exit
  call fastcc void @archx_oom_fail()
  unreachable

for.end.5:                                        ; preds = %vector.body2111
  %t4.i = load i64, ptr %t7, align 16
  br label %foreach.body.5.i

foreach.body.5.i:                                 ; preds = %overflow.ok.15.i.1, %for.end.5
  %var.lo.5.015.i = phi i64 [ %t4.i, %for.end.5 ], [ %spec.select.i.1, %overflow.ok.15.i.1 ]
  %foreach.idx.15.014.i = phi i64 [ 0, %for.end.5 ], [ %t35.i1155.1, %overflow.ok.15.i.1 ]
  %var.total.12.013.i = phi i64 [ 0, %for.end.5 ], [ %t32.i1154.1, %overflow.ok.15.i.1 ]
  %var.hi.11.012.i = phi i64 [ %t4.i, %for.end.5 ], [ %var.hi.11.1.i.1, %overflow.ok.15.i.1 ]
  %t19.i = getelementptr inbounds i64, ptr %t7, i64 %foreach.idx.15.014.i
  %t20.i = load i64, ptr %t19.i, align 16
  %t31.i1152 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.total.12.013.i, i64 %t20.i)
  %t33.i1153 = extractvalue { i64, i1 } %t31.i1152, 1
  br i1 %t33.i1153, label %overflow.add.14.i, label %overflow.ok.15.i

overflow.add.14.i:                                ; preds = %overflow.ok.15.i, %foreach.body.5.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.15.i:                                 ; preds = %foreach.body.5.i
  %t32.i1154 = extractvalue { i64, i1 } %t31.i1152, 0
  %t35.i1155 = or disjoint i64 %foreach.idx.15.014.i, 1
  %t19.i.1 = getelementptr inbounds i64, ptr %t7, i64 %t35.i1155
  %t20.i.1 = load i64, ptr %t19.i.1, align 8
  %t31.i1152.1 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t32.i1154, i64 %t20.i.1)
  %t33.i1153.1 = extractvalue { i64, i1 } %t31.i1152.1, 1
  br i1 %t33.i1153.1, label %overflow.add.14.i, label %overflow.ok.15.i.1

overflow.ok.15.i.1:                               ; preds = %overflow.ok.15.i
  %spec.select.i = call i64 @llvm.smin.i64(i64 %t20.i, i64 %var.lo.5.015.i)
  %var.hi.11.1.i = call i64 @llvm.smax.i64(i64 %t20.i, i64 %var.hi.11.012.i)
  %var.hi.11.1.i.1 = call i64 @llvm.smax.i64(i64 %t20.i.1, i64 %var.hi.11.1.i)
  %spec.select.i.1 = call i64 @llvm.smin.i64(i64 %t20.i.1, i64 %spec.select.i)
  %t32.i1154.1 = extractvalue { i64, i1 } %t31.i1152.1, 0
  %t35.i1155.1 = add nuw nsw i64 %foreach.idx.15.014.i, 2
  %exitcond.not.i1156.1 = icmp eq i64 %t35.i1155.1, 64
  br i1 %exitcond.not.i1156.1, label %enum.body.1.i, label %foreach.body.5.i

enum.body.1.i:                                    ; preds = %overflow.ok.15.i.1, %enum.step.2.i.3
  %enum.pos.2.03.i = phi i64 [ %t19.i1160.3, %enum.step.2.i.3 ], [ 0, %overflow.ok.15.i.1 ]
  %t5.i = getelementptr inbounds i64, ptr %t7, i64 %enum.pos.2.03.i
  %t6.i = load i64, ptr %t5.i, align 16
  %t8.not.i = icmp slt i64 %t6.i, 95
  br i1 %t8.not.i, label %enum.step.2.i, label %overflow.ok.8.i

overflow.ok.8.i:                                  ; preds = %enum.step.2.i.2, %enum.step.2.i.1, %enum.step.2.i, %enum.body.1.i
  %enum.pos.2.03.i.lcssa = phi i64 [ %enum.pos.2.03.i, %enum.body.1.i ], [ %t19.i1160, %enum.step.2.i ], [ %t19.i1160.1, %enum.step.2.i.1 ], [ %t19.i1160.2, %enum.step.2.i.2 ]
  %t6.i.lcssa = phi i64 [ %t6.i, %enum.body.1.i ], [ %t6.i.1, %enum.step.2.i ], [ %t6.i.2, %enum.step.2.i.1 ], [ %t6.i.3, %enum.step.2.i.2 ]
  %t10.i = mul nuw nsw i64 %enum.pos.2.03.i.lcssa, 1000
  %t13.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t10.i, i64 %t6.i.lcssa)
  %t15.i1158 = extractvalue { i64, i1 } %t13.i, 1
  br i1 %t15.i1158, label %overflow.add.9.i, label %overflow.ok.10.i

overflow.add.9.i:                                 ; preds = %overflow.ok.8.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.10.i:                                 ; preds = %overflow.ok.8.i
  %t14.i = extractvalue { i64, i1 } %t13.i, 0
  %t17.i = insertvalue { i1, i64 } { i1 true, i64 undef }, i64 %t14.i, 1
  br label %archx_fn_15_full_tour_speed_10_find_spike.exit

enum.step.2.i:                                    ; preds = %enum.body.1.i
  %t19.i1160 = or disjoint i64 %enum.pos.2.03.i, 1
  %t5.i.1 = getelementptr inbounds i64, ptr %t7, i64 %t19.i1160
  %t6.i.1 = load i64, ptr %t5.i.1, align 8
  %t8.not.i.1 = icmp slt i64 %t6.i.1, 95
  br i1 %t8.not.i.1, label %enum.step.2.i.1, label %overflow.ok.8.i

enum.step.2.i.1:                                  ; preds = %enum.step.2.i
  %t19.i1160.1 = or disjoint i64 %enum.pos.2.03.i, 2
  %t5.i.2 = getelementptr inbounds i64, ptr %t7, i64 %t19.i1160.1
  %t6.i.2 = load i64, ptr %t5.i.2, align 16
  %t8.not.i.2 = icmp slt i64 %t6.i.2, 95
  br i1 %t8.not.i.2, label %enum.step.2.i.2, label %overflow.ok.8.i

enum.step.2.i.2:                                  ; preds = %enum.step.2.i.1
  %t19.i1160.2 = or disjoint i64 %enum.pos.2.03.i, 3
  %t5.i.3 = getelementptr inbounds i64, ptr %t7, i64 %t19.i1160.2
  %t6.i.3 = load i64, ptr %t5.i.3, align 8
  %t8.not.i.3 = icmp slt i64 %t6.i.3, 95
  br i1 %t8.not.i.3, label %enum.step.2.i.3, label %overflow.ok.8.i

enum.step.2.i.3:                                  ; preds = %enum.step.2.i.2
  %t19.i1160.3 = add nuw nsw i64 %enum.pos.2.03.i, 4
  %exitcond.not.i1161.3 = icmp eq i64 %t19.i1160.3, 64
  br i1 %exitcond.not.i1161.3, label %archx_fn_15_full_tour_speed_10_find_spike.exit, label %enum.body.1.i

archx_fn_15_full_tour_speed_10_find_spike.exit:   ; preds = %enum.step.2.i.3, %overflow.ok.10.i
  %common.ret.op.i1159 = phi { i1, i64 } [ %t17.i, %overflow.ok.10.i ], [ zeroinitializer, %enum.step.2.i.3 ]
  br label %enum.body.1.i1162

enum.body.1.i1162:                                ; preds = %enum.step.2.i1176.3, %archx_fn_15_full_tour_speed_10_find_spike.exit
  %enum.pos.2.03.i1163 = phi i64 [ 0, %archx_fn_15_full_tour_speed_10_find_spike.exit ], [ %t19.i1177.3, %enum.step.2.i1176.3 ]
  %t5.i1164 = getelementptr inbounds i64, ptr %t7, i64 %enum.pos.2.03.i1163
  %t6.i1165 = load i64, ptr %t5.i1164, align 16
  %t8.not.i1166 = icmp slt i64 %t6.i1165, 999
  br i1 %t8.not.i1166, label %enum.step.2.i1176, label %overflow.ok.8.i1167

overflow.ok.8.i1167:                              ; preds = %enum.step.2.i1176.2, %enum.step.2.i1176.1, %enum.step.2.i1176, %enum.body.1.i1162
  %enum.pos.2.03.i1163.lcssa = phi i64 [ %enum.pos.2.03.i1163, %enum.body.1.i1162 ], [ %t19.i1177, %enum.step.2.i1176 ], [ %t19.i1177.1, %enum.step.2.i1176.1 ], [ %t19.i1177.2, %enum.step.2.i1176.2 ]
  %t6.i1165.lcssa = phi i64 [ %t6.i1165, %enum.body.1.i1162 ], [ %t6.i1165.1, %enum.step.2.i1176 ], [ %t6.i1165.2, %enum.step.2.i1176.1 ], [ %t6.i1165.3, %enum.step.2.i1176.2 ]
  %t10.i1168 = mul nuw nsw i64 %enum.pos.2.03.i1163.lcssa, 1000
  %t13.i1169 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t10.i1168, i64 %t6.i1165.lcssa)
  %t15.i1170 = extractvalue { i64, i1 } %t13.i1169, 1
  br i1 %t15.i1170, label %overflow.add.9.i1175, label %overflow.ok.10.i1171

overflow.add.9.i1175:                             ; preds = %overflow.ok.8.i1167
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.10.i1171:                             ; preds = %overflow.ok.8.i1167
  %t14.i1172 = extractvalue { i64, i1 } %t13.i1169, 0
  %t17.i1173 = insertvalue { i1, i64 } { i1 true, i64 undef }, i64 %t14.i1172, 1
  br label %archx_fn_15_full_tour_speed_10_find_spike.exit1179

enum.step.2.i1176:                                ; preds = %enum.body.1.i1162
  %t19.i1177 = or disjoint i64 %enum.pos.2.03.i1163, 1
  %t5.i1164.1 = getelementptr inbounds i64, ptr %t7, i64 %t19.i1177
  %t6.i1165.1 = load i64, ptr %t5.i1164.1, align 8
  %t8.not.i1166.1 = icmp slt i64 %t6.i1165.1, 999
  br i1 %t8.not.i1166.1, label %enum.step.2.i1176.1, label %overflow.ok.8.i1167

enum.step.2.i1176.1:                              ; preds = %enum.step.2.i1176
  %t19.i1177.1 = or disjoint i64 %enum.pos.2.03.i1163, 2
  %t5.i1164.2 = getelementptr inbounds i64, ptr %t7, i64 %t19.i1177.1
  %t6.i1165.2 = load i64, ptr %t5.i1164.2, align 16
  %t8.not.i1166.2 = icmp slt i64 %t6.i1165.2, 999
  br i1 %t8.not.i1166.2, label %enum.step.2.i1176.2, label %overflow.ok.8.i1167

enum.step.2.i1176.2:                              ; preds = %enum.step.2.i1176.1
  %t19.i1177.2 = or disjoint i64 %enum.pos.2.03.i1163, 3
  %t5.i1164.3 = getelementptr inbounds i64, ptr %t7, i64 %t19.i1177.2
  %t6.i1165.3 = load i64, ptr %t5.i1164.3, align 8
  %t8.not.i1166.3 = icmp slt i64 %t6.i1165.3, 999
  br i1 %t8.not.i1166.3, label %enum.step.2.i1176.3, label %overflow.ok.8.i1167

enum.step.2.i1176.3:                              ; preds = %enum.step.2.i1176.2
  %t19.i1177.3 = add nuw nsw i64 %enum.pos.2.03.i1163, 4
  %exitcond.not.i1178.3 = icmp eq i64 %t19.i1177.3, 64
  br i1 %exitcond.not.i1178.3, label %archx_fn_15_full_tour_speed_10_find_spike.exit1179, label %enum.body.1.i1162

archx_fn_15_full_tour_speed_10_find_spike.exit1179: ; preds = %enum.step.2.i1176.3, %overflow.ok.10.i1171
  %common.ret.op.i1174 = phi { i1, i64 } [ %t17.i1173, %overflow.ok.10.i1171 ], [ zeroinitializer, %enum.step.2.i1176.3 ]
  %t49 = extractvalue { i1, i64 } %common.ret.op.i1159, 0
  br i1 %t49, label %ifexpr.then.12, label %ifexpr.merge.14

ifexpr.then.12:                                   ; preds = %archx_fn_15_full_tour_speed_10_find_spike.exit1179
  %t50 = extractvalue { i1, i64 } %common.ret.op.i1159, 1
  %t51 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t50, i64 1)
  %t53 = extractvalue { i64, i1 } %t51, 1
  br i1 %t53, label %overflow.add.15, label %overflow.ok.16

overflow.add.15:                                  ; preds = %ifexpr.then.12
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.16:                                   ; preds = %ifexpr.then.12
  %t52 = extractvalue { i64, i1 } %t51, 0
  br label %ifexpr.merge.14

ifexpr.merge.14:                                  ; preds = %archx_fn_15_full_tour_speed_10_find_spike.exit1179, %overflow.ok.16
  %ifexpr.res.54.0 = phi i64 [ %t52, %overflow.ok.16 ], [ -1, %archx_fn_15_full_tour_speed_10_find_spike.exit1179 ]
  %t48.fca.0.extract = extractvalue { i1, i64 } %common.ret.op.i1174, 0
  br i1 %t48.fca.0.extract, label %pat.opt.some.22, label %match.end.19

pat.opt.some.22:                                  ; preds = %ifexpr.merge.14
  %t48.fca.1.extract = extractvalue { i1, i64 } %common.ret.op.i1174, 1
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i)
  %n32.i = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 %t48.fca.1.extract)
  %len.i1180 = sext i32 %n32.i to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i)
  %z.i.i1181 = icmp slt i32 %n32.i, 1
  br i1 %z.i.i1181, label %archx_str_from_int.exit, label %chk_sso.i.i

oom.i.i1193:                                      ; preds = %alloc_heap.i.i1183
  call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i:                                      ; preds = %pat.opt.some.22
  %short.i.i1182 = icmp ult i32 %n32.i, 13
  br i1 %short.i.i1182, label %pack_sso.i.i, label %alloc_heap.i.i1183

pack_sso.i.i:                                     ; preds = %chk_sso.i.i
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i, i8 0, i64 16, i1 false)
  store i32 %n32.i, ptr %sso.i.i, align 8
  %sso.i.i.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i.4.sroa_idx, ptr nonnull align 8 %buf.i, i64 %len.i1180, i1 false)
  %sso.i.i.0.sso.i.i.0.sso.i.i.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i = load i64, ptr %sso.i.i, align 8
  %sso.i.i.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i, i64 8
  %sso.i.i.8.sso.i.i.8.sso.i.i.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i = load i64, ptr %sso.i.i.8.sroa_idx, align 8
  %ss0.i.i = insertvalue %ArchxStr poison, i64 %sso.i.i.0.sso.i.i.0.sso.i.i.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i, 0
  %ss1.i.i = insertvalue %ArchxStr %ss0.i.i, i64 %sso.i.i.8.sso.i.i.8.sso.i.i.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i, 1
  br label %archx_str_from_int.exit

alloc_heap.i.i1183:                               ; preds = %chk_sso.i.i
  %hp.i.i1184 = call noalias align 16 ptr @malloc(i64 %len.i1180)
  %hnull.i.i1185 = icmp eq ptr %hp.i.i1184, null
  br i1 %hnull.i.i1185, label %oom.i.i1193, label %copy_long.i.i1186

copy_long.i.i1186:                                ; preds = %alloc_heap.i.i1183
  %hp_i.i.i1187 = ptrtoint ptr %hp.i.i1184 to i64
  %htagged.i.i1188 = or disjoint i64 %hp_i.i.i1187, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i1184, ptr nonnull align 8 %buf.i, i64 %len.i1180, i1 false)
  %pref32.i.i = load i32, ptr %hp.i.i1184, align 16
  %pref64.i.i = zext i32 %pref32.i.i to i64
  %pref_sh.i.i = shl nuw i64 %pref64.i.i, 32
  %w0_out.i.i1189 = or disjoint i64 %pref_sh.i.i, %len.i1180
  %ls0.i.i1190 = insertvalue %ArchxStr poison, i64 %w0_out.i.i1189, 0
  %ls1.i.i1191 = insertvalue %ArchxStr %ls0.i.i1190, i64 %htagged.i.i1188, 1
  br label %archx_str_from_int.exit

archx_str_from_int.exit:                          ; preds = %pat.opt.some.22, %pack_sso.i.i, %copy_long.i.i1186
  %common.ret.op.i.i1192 = phi %ArchxStr [ %ss1.i.i, %pack_sso.i.i ], [ %ls1.i.i1191, %copy_long.i.i1186 ], [ zeroinitializer, %pat.opt.some.22 ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %buf.i)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %out_sso.i.sroa.6)
  %bw0.i = extractvalue %ArchxStr %common.ret.op.i.i1192, 0
  %bw1.i = extractvalue %ArchxStr %common.ret.op.i.i1192, 1
  %blen.i = and i64 %bw0.i, 4294967295
  %bz.i = icmp eq i64 %blen.i, 0
  br i1 %bz.i, label %archx_str_concat.exit.thread, label %calc_tot.i

archx_str_concat.exit.thread:                     ; preds = %archx_str_from_int.exit
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %out_sso.i.sroa.6)
  br label %match.end.19

calc_tot.i:                                       ; preds = %archx_str_from_int.exit
  %tot.i = add nuw nsw i64 %blen.i, 4
  %too_big.i = icmp ugt i64 %blen.i, 2147483643
  br i1 %too_big.i, label %oom.i, label %mat_a.i

oom.i:                                            ; preds = %alloc_heap.i, %calc_tot.i
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i:                                          ; preds = %calc_tot.i
  %bshort.i = icmp ult i64 %blen.i, 13
  br i1 %bshort.i, label %build.i, label %build.i.thread

build.i.thread:                                   ; preds = %mat_a.i
  %braw.i = and i64 %bw1.i, -4
  %blptr.i = inttoptr i64 %braw.i to ptr
  br label %alloc_heap.i

build.i:                                          ; preds = %mat_a.i
  %bp4.i = lshr i64 %bw0.i, 32
  %bp4_32.i = trunc i64 %bp4.i to i32
  store i32 %bp4_32.i, ptr %btmp.i, align 4
  %btmp4.i = getelementptr inbounds i8, ptr %btmp.i, i64 4
  store i64 %bw1.i, ptr %btmp4.i, align 4
  %fits_sso.i = icmp ult i64 %blen.i, 9
  br i1 %fits_sso.i, label %archx_str_concat.exit.thread1976, label %alloc_heap.i

archx_str_concat.exit.thread1976:                 ; preds = %build.i
  store i64 0, ptr %out_sso.i.sroa.6, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 8 %out_sso.i.sroa.6, ptr nonnull align 4 %btmp.i, i64 %blen.i, i1 false)
  %out_sso.i.sroa.6.0.out_sso.i.sroa.6.0.out_sso.i.sroa.6.0.out_sso.i.sroa.6.8.rw1.i = load i64, ptr %out_sso.i.sroa.6, align 8
  %out_sso.i.sroa.0.4.insert.insert.pn1978 = or disjoint i64 %tot.i, 6875977890521939968
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %out_sso.i.sroa.6)
  br label %match.end.19

alloc_heap.i:                                     ; preds = %build.i.thread, %build.i
  %bptr.i1975 = phi ptr [ %blptr.i, %build.i.thread ], [ %btmp.i, %build.i ]
  %hp.i = call noalias align 16 ptr @malloc(i64 %tot.i)
  %hnull.i = icmp eq ptr %hp.i, null
  br i1 %hnull.i, label %oom.i, label %archx_str_concat.exit

archx_str_concat.exit:                            ; preds = %alloc_heap.i
  %hp_i.i = ptrtoint ptr %hp.i to i64
  %htagged.i = or disjoint i64 %hp_i.i, 1
  store i32 1600938358, ptr %hp.i, align 16
  %dst_b.i = getelementptr inbounds i8, ptr %hp.i, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %dst_b.i, ptr nonnull align 1 %bptr.i1975, i64 %blen.i, i1 false)
  %out_sso.i.sroa.0.4.insert.insert.pn = or disjoint i64 %tot.i, 6875977890521939968
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %out_sso.i.sroa.6)
  %tag.i = and i64 %bw1.i, 1
  %owned.not.i = icmp eq i64 %tag.i, 0
  %or.cond = select i1 %bshort.i, i1 true, i1 %owned.not.i
  br i1 %or.cond, label %match.end.19, label %do_free.i

do_free.i:                                        ; preds = %archx_str_concat.exit
  %raw.i = and i64 %bw1.i, -2
  %ptr.i = inttoptr i64 %raw.i to ptr
  call void @free(ptr %ptr.i)
  br label %match.end.19

match.end.19:                                     ; preds = %archx_str_concat.exit.thread1976, %do_free.i, %archx_str_concat.exit, %archx_str_concat.exit.thread, %ifexpr.merge.14
  %var.miss_label.61.sroa.7.0 = phi i64 [ 121, %ifexpr.merge.14 ], [ 0, %archx_str_concat.exit.thread ], [ %htagged.i, %archx_str_concat.exit ], [ %htagged.i, %do_free.i ], [ %out_sso.i.sroa.6.0.out_sso.i.sroa.6.0.out_sso.i.sroa.6.0.out_sso.i.sroa.6.8.rw1.i, %archx_str_concat.exit.thread1976 ]
  %var.miss_label.61.sroa.0.0 = phi i64 [ 8390326386350358533, %ifexpr.merge.14 ], [ 6875977890521939972, %archx_str_concat.exit.thread ], [ %out_sso.i.sroa.0.4.insert.insert.pn, %archx_str_concat.exit ], [ %out_sso.i.sroa.0.4.insert.insert.pn, %do_free.i ], [ %out_sso.i.sroa.0.4.insert.insert.pn1978, %archx_str_concat.exit.thread1976 ]
  br label %mod.ok.5.i1195

mod.ok.5.i1195:                                   ; preds = %for.step.2.i1200, %match.end.19
  %var.acc.0.039.i = phi i64 [ 0, %match.end.19 ], [ %var.acc.0.1.i, %for.step.2.i1200 ]
  %for.i.1.038.i = phi i64 [ 0, %match.end.19 ], [ %t148.i, %for.step.2.i1200 ]
  %t11.lhs.trunc.i = trunc i64 %for.i.1.038.i to i32
  %t1124.i = urem i32 %t11.lhs.trunc.i, 5
  %125 = mul nuw nsw i32 %t11.lhs.trunc.i, 17
  %t31.lhs.trunc.i = add nuw nsw i32 %125, 3
  %t3125.i = urem i32 %t31.lhs.trunc.i, 40
  %t31.zext.i = zext nneg i32 %t3125.i to i64
  switch i32 %t1124.i, label %archx_fn_15_full_tour_speed_10_make_event.exit.i [
    i32 0, label %pat.int.ok.2.i.i
    i32 1, label %pat.int.ok.4.i.i
    i32 2, label %pat.int.ok.6.i.i
    i32 3, label %pat.int.ok.8.i.i
  ]

pat.int.ok.2.i.i:                                 ; preds = %mod.ok.5.i1195
  %t5.fca.1.0.insert.i.i = insertvalue %ArchxEnum_Event { i64 0, [2 x i64] poison }, i64 %t31.zext.i, 1, 0
  %t5.fca.1.1.insert.i.i = insertvalue %ArchxEnum_Event %t5.fca.1.0.insert.i.i, i64 0, 1, 1
  br label %archx_fn_15_full_tour_speed_10_make_event.exit.i

pat.int.ok.4.i.i:                                 ; preds = %mod.ok.5.i1195
  %126 = mul nuw nsw i32 %t11.lhs.trunc.i, 13
  %t51.lhs.trunc.i = add nuw nsw i32 %126, 7
  %t5126.i = urem i32 %t51.lhs.trunc.i, 25
  %t51.zext.i = zext nneg i32 %t5126.i to i64
  %t11.fca.1.0.insert.i.i = insertvalue %ArchxEnum_Event { i64 1, [2 x i64] poison }, i64 %t31.zext.i, 1, 0
  %t11.fca.1.1.insert.i.i = insertvalue %ArchxEnum_Event %t11.fca.1.0.insert.i.i, i64 %t51.zext.i, 1, 1
  br label %archx_fn_15_full_tour_speed_10_make_event.exit.i

pat.int.ok.6.i.i:                                 ; preds = %mod.ok.5.i1195
  %t16.fca.1.0.insert.i.i = insertvalue %ArchxEnum_Event { i64 2, [2 x i64] poison }, i64 %t31.zext.i, 1, 0
  %t16.fca.1.1.insert.i.i = insertvalue %ArchxEnum_Event %t16.fca.1.0.insert.i.i, i64 0, 1, 1
  br label %archx_fn_15_full_tour_speed_10_make_event.exit.i

pat.int.ok.8.i.i:                                 ; preds = %mod.ok.5.i1195
  %t21.fca.1.0.insert.i.i = insertvalue %ArchxEnum_Event { i64 3, [2 x i64] poison }, i64 %t31.zext.i, 1, 0
  %t21.fca.1.1.insert.i.i = insertvalue %ArchxEnum_Event %t21.fca.1.0.insert.i.i, i64 0, 1, 1
  br label %archx_fn_15_full_tour_speed_10_make_event.exit.i

archx_fn_15_full_tour_speed_10_make_event.exit.i: ; preds = %pat.int.ok.8.i.i, %pat.int.ok.6.i.i, %pat.int.ok.4.i.i, %pat.int.ok.2.i.i, %mod.ok.5.i1195
  %common.ret.op.i.i1196 = phi %ArchxEnum_Event [ %t5.fca.1.1.insert.i.i, %pat.int.ok.2.i.i ], [ %t11.fca.1.1.insert.i.i, %pat.int.ok.4.i.i ], [ %t16.fca.1.1.insert.i.i, %pat.int.ok.6.i.i ], [ %t21.fca.1.1.insert.i.i, %pat.int.ok.8.i.i ], [ { i64 4, [2 x i64] zeroinitializer }, %mod.ok.5.i1195 ]
  %t59.fca.0.extract.i = extractvalue %ArchxEnum_Event %common.ret.op.i.i1196, 0
  %t59.fca.1.0.extract.i = extractvalue %ArchxEnum_Event %common.ret.op.i.i1196, 1, 0
  %t59.fca.1.1.extract.i = extractvalue %ArchxEnum_Event %common.ret.op.i.i1196, 1, 1
  %t63.i1197 = icmp eq i64 %t59.fca.0.extract.i, 0
  %t69.i1198 = icmp sgt i64 %t59.fca.1.0.extract.i, 20
  %or.cond.i1199 = select i1 %t63.i1197, i1 %t69.i1198, i1 false
  br i1 %or.cond.i1199, label %match.body.21.i, label %match.next.19.i

match.body.21.i:                                  ; preds = %archx_fn_15_full_tour_speed_10_make_event.exit.i
  %t71.i1213 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t59.fca.1.0.extract.i, i64 %t59.fca.1.0.extract.i)
  %t73.i1214 = extractvalue { i64, i1 } %t71.i1213, 1
  br i1 %t73.i1214, label %overflow.mul.23.i, label %overflow.ok.24.i

overflow.mul.23.i:                                ; preds = %match.body.21.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.24.i:                                 ; preds = %match.body.21.i
  %t72.i1215 = extractvalue { i64, i1 } %t71.i1213, 0
  %t74.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t72.i1215, i64 7)
  %t76.i1216 = extractvalue { i64, i1 } %t74.i, 1
  br i1 %t76.i1216, label %overflow.add.25.i, label %overflow.ok.26.i

overflow.add.25.i:                                ; preds = %overflow.ok.24.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.26.i:                                 ; preds = %overflow.ok.24.i
  %t75.i1217 = extractvalue { i64, i1 } %t74.i, 0
  %t77.i1218 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.acc.0.039.i, i64 %t75.i1217)
  %t79.i = extractvalue { i64, i1 } %t77.i1218, 1
  br i1 %t79.i, label %overflow.add.27.i, label %overflow.ok.28.i

overflow.add.27.i:                                ; preds = %overflow.ok.26.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.28.i:                                 ; preds = %overflow.ok.26.i
  %t78.i1219 = extractvalue { i64, i1 } %t77.i1218, 0
  br label %for.step.2.i1200

match.next.19.i:                                  ; preds = %archx_fn_15_full_tour_speed_10_make_event.exit.i
  br i1 %t63.i1197, label %pat.enum.ok.30.i, label %match.next.29.i

pat.enum.ok.30.i:                                 ; preds = %match.next.19.i
  %t89.i1208 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t59.fca.1.0.extract.i, i64 3)
  %t91.i1209 = extractvalue { i64, i1 } %t89.i1208, 1
  br i1 %t91.i1209, label %overflow.mul.31.i, label %overflow.ok.34.i

overflow.mul.31.i:                                ; preds = %pat.enum.ok.30.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.34.i:                                 ; preds = %pat.enum.ok.30.i
  %t90.i1210 = extractvalue { i64, i1 } %t89.i1208, 0
  %t9227.i = add nsw i64 %t90.i1210, 1
  %t95.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.acc.0.039.i, i64 %t9227.i)
  %t97.i1211 = extractvalue { i64, i1 } %t95.i, 1
  br i1 %t97.i1211, label %overflow.add.35.i, label %overflow.ok.36.i

overflow.add.35.i:                                ; preds = %overflow.ok.34.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.36.i:                                 ; preds = %overflow.ok.34.i
  %t96.i1212 = extractvalue { i64, i1 } %t95.i, 0
  br label %for.step.2.i1200

match.next.29.i:                                  ; preds = %match.next.19.i
  switch i64 %t59.fca.0.extract.i, label %for.step.2.i1200 [
    i64 1, label %pat.enum.ok.38.i
    i64 2, label %pat.or.ok.44.i
    i64 3, label %pat.or.ok.44.i
    i64 4, label %pat.enum.ok.54.i
  ]

pat.enum.ok.38.i:                                 ; preds = %match.next.29.i
  %t111.i = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t59.fca.1.0.extract.i, i64 %t59.fca.1.1.extract.i)
  %t113.i = extractvalue { i64, i1 } %t111.i, 1
  br i1 %t113.i, label %overflow.mul.39.i, label %overflow.ok.40.i

overflow.mul.39.i:                                ; preds = %pat.enum.ok.38.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.40.i:                                 ; preds = %pat.enum.ok.38.i
  %t112.i = extractvalue { i64, i1 } %t111.i, 0
  %t114.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.acc.0.039.i, i64 %t112.i)
  %t116.i = extractvalue { i64, i1 } %t114.i, 1
  br i1 %t116.i, label %overflow.add.41.i, label %overflow.ok.42.i1206

overflow.add.41.i:                                ; preds = %overflow.ok.40.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.42.i1206:                             ; preds = %overflow.ok.40.i
  %t115.i1207 = extractvalue { i64, i1 } %t114.i, 0
  br label %for.step.2.i1200

pat.or.ok.44.i:                                   ; preds = %match.next.29.i, %match.next.29.i
  %127 = add i64 %t59.fca.1.0.extract.i, -2305843009213693952
  %t133.i1202 = icmp ult i64 %127, -4611686018427387904
  br i1 %t133.i1202, label %overflow.mul.48.i, label %overflow.ok.51.i

overflow.mul.48.i:                                ; preds = %pat.or.ok.44.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.51.i:                                 ; preds = %pat.or.ok.44.i
  %t132.i1203 = shl nsw i64 %t59.fca.1.0.extract.i, 2
  %t134.i1204 = or disjoint i64 %t132.i1203, 2
  %t137.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.acc.0.039.i, i64 %t134.i1204)
  %t139.i = extractvalue { i64, i1 } %t137.i, 1
  br i1 %t139.i, label %overflow.add.52.i, label %overflow.ok.53.i

overflow.add.52.i:                                ; preds = %overflow.ok.51.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.53.i:                                 ; preds = %overflow.ok.51.i
  %t138.i1205 = extractvalue { i64, i1 } %t137.i, 0
  br label %for.step.2.i1200

pat.enum.ok.54.i:                                 ; preds = %match.next.29.i
  %t144.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.acc.0.039.i, i64 1)
  %t146.i = extractvalue { i64, i1 } %t144.i, 1
  br i1 %t146.i, label %overflow.add.55.i, label %overflow.ok.56.i

overflow.add.55.i:                                ; preds = %pat.enum.ok.54.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.56.i:                                 ; preds = %pat.enum.ok.54.i
  %t145.i = extractvalue { i64, i1 } %t144.i, 0
  br label %for.step.2.i1200

for.step.2.i1200:                                 ; preds = %overflow.ok.56.i, %overflow.ok.53.i, %overflow.ok.42.i1206, %match.next.29.i, %overflow.ok.36.i, %overflow.ok.28.i
  %var.acc.0.1.i = phi i64 [ %t78.i1219, %overflow.ok.28.i ], [ %t96.i1212, %overflow.ok.36.i ], [ %t115.i1207, %overflow.ok.42.i1206 ], [ %t138.i1205, %overflow.ok.53.i ], [ %t145.i, %overflow.ok.56.i ], [ %var.acc.0.039.i, %match.next.29.i ]
  %t148.i = add nuw nsw i64 %for.i.1.038.i, 1
  %exitcond.not.i1201 = icmp eq i64 %t148.i, 200000
  br i1 %exitcond.not.i1201, label %archx_fn_15_full_tour_speed_15_dispatch_events.exit, label %mod.ok.5.i1195

archx_fn_15_full_tour_speed_15_dispatch_events.exit: ; preds = %for.step.2.i1200
  %t3.i = call noalias align 16 dereferenceable_or_null(16000) ptr @calloc(i64 2000, i64 8)
  %t4.i1220 = icmp eq ptr %t3.i, null
  br i1 %t4.i1220, label %calloc.oom.3.i, label %overflow.ok.9.i

calloc.oom.3.i:                                   ; preds = %archx_fn_15_full_tour_speed_15_dispatch_events.exit
  call fastcc void @archx_oom_fail()
  unreachable

overflow.ok.9.i:                                  ; preds = %archx_fn_15_full_tour_speed_15_dispatch_events.exit, %overflow.ok.9.i
  %for.i.9.0112.i = phi i64 [ %t22.i.4, %overflow.ok.9.i ], [ 0, %archx_fn_15_full_tour_speed_15_dispatch_events.exit ]
  %t18.i = mul nuw nsw i64 %for.i.9.0112.i, %for.i.9.0112.i
  %t15.i1221 = getelementptr inbounds i64, ptr %t3.i, i64 %for.i.9.0112.i
  store i64 %t18.i, ptr %t15.i1221, align 8
  %t22.i = add nuw nsw i64 %for.i.9.0112.i, 1
  %t18.i.1 = mul nuw nsw i64 %t22.i, %t22.i
  %t15.i1221.1 = getelementptr inbounds i64, ptr %t3.i, i64 %t22.i
  store i64 %t18.i.1, ptr %t15.i1221.1, align 8
  %t22.i.1 = add nuw nsw i64 %for.i.9.0112.i, 2
  %t18.i.2 = mul nuw nsw i64 %t22.i.1, %t22.i.1
  %t15.i1221.2 = getelementptr inbounds i64, ptr %t3.i, i64 %t22.i.1
  store i64 %t18.i.2, ptr %t15.i1221.2, align 8
  %t22.i.2 = add nuw nsw i64 %for.i.9.0112.i, 3
  %t18.i.3 = mul nuw nsw i64 %t22.i.2, %t22.i.2
  %t15.i1221.3 = getelementptr inbounds i64, ptr %t3.i, i64 %t22.i.2
  store i64 %t18.i.3, ptr %t15.i1221.3, align 8
  %t22.i.3 = add nuw nsw i64 %for.i.9.0112.i, 4
  %t18.i.4 = mul nuw nsw i64 %t22.i.3, %t22.i.3
  %t15.i1221.4 = getelementptr inbounds i64, ptr %t3.i, i64 %t22.i.3
  store i64 %t18.i.4, ptr %t15.i1221.4, align 8
  %t22.i.4 = add nuw nsw i64 %for.i.9.0112.i, 5
  %exitcond.not.i1222.4 = icmp eq i64 %t22.i.4, 2000
  br i1 %exitcond.not.i1222.4, label %foreach.body.11.i, label %overflow.ok.9.i

foreach.body.11.i:                                ; preds = %overflow.ok.9.i, %foreach.step.12.i.1
  %var.acc.23.0114.i = phi i64 [ %var.acc.23.1.i.1, %foreach.step.12.i.1 ], [ 0, %overflow.ok.9.i ]
  %foreach.idx.26.0113.i = phi i64 [ %t53.i.1, %foreach.step.12.i.1 ], [ 0, %overflow.ok.9.i ]
  %t30.i = getelementptr inbounds i64, ptr %t3.i, i64 %foreach.idx.26.0113.i
  %t31.i1223 = load i64, ptr %t30.i, align 16
  %t45.i1224 = and i64 %t31.i1223, 1
  %t46.i1225 = icmp eq i64 %t45.i1224, 0
  br i1 %t46.i1225, label %if.then.16.i, label %foreach.step.12.i

if.then.16.i:                                     ; preds = %foreach.body.11.i
  %t49.i1262 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.acc.23.0114.i, i64 %t31.i1223)
  %t51.i1263 = extractvalue { i64, i1 } %t49.i1262, 1
  br i1 %t51.i1263, label %overflow.add.19.i, label %overflow.ok.20.i

overflow.add.19.i:                                ; preds = %if.then.16.i.1, %if.then.16.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.20.i:                                 ; preds = %if.then.16.i
  %t50.i1264 = extractvalue { i64, i1 } %t49.i1262, 0
  br label %foreach.step.12.i

foreach.step.12.i:                                ; preds = %overflow.ok.20.i, %foreach.body.11.i
  %var.acc.23.1.i = phi i64 [ %t50.i1264, %overflow.ok.20.i ], [ %var.acc.23.0114.i, %foreach.body.11.i ]
  %t53.i = or disjoint i64 %foreach.idx.26.0113.i, 1
  %t30.i.1 = getelementptr inbounds i64, ptr %t3.i, i64 %t53.i
  %t31.i1223.1 = load i64, ptr %t30.i.1, align 8
  %t45.i1224.1 = and i64 %t31.i1223.1, 1
  %t46.i1225.1 = icmp eq i64 %t45.i1224.1, 0
  br i1 %t46.i1225.1, label %if.then.16.i.1, label %foreach.step.12.i.1

if.then.16.i.1:                                   ; preds = %foreach.step.12.i
  %t49.i1262.1 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.acc.23.1.i, i64 %t31.i1223.1)
  %t51.i1263.1 = extractvalue { i64, i1 } %t49.i1262.1, 1
  br i1 %t51.i1263.1, label %overflow.add.19.i, label %overflow.ok.20.i.1

overflow.ok.20.i.1:                               ; preds = %if.then.16.i.1
  %t50.i1264.1 = extractvalue { i64, i1 } %t49.i1262.1, 0
  br label %foreach.step.12.i.1

foreach.step.12.i.1:                              ; preds = %overflow.ok.20.i.1, %foreach.step.12.i
  %var.acc.23.1.i.1 = phi i64 [ %t50.i1264.1, %overflow.ok.20.i.1 ], [ %var.acc.23.1.i, %foreach.step.12.i ]
  %t53.i.1 = add nuw nsw i64 %foreach.idx.26.0113.i, 2
  %exitcond195.not.i.1 = icmp eq i64 %t53.i.1, 2000
  br i1 %exitcond195.not.i.1, label %mod.ok.26.i, label %foreach.body.11.i

mod.ok.26.i:                                      ; preds = %foreach.step.12.i.1, %for.step.23.i.1
  %for.x.54.0116.i = phi i64 [ %t79.i1227.1, %for.step.23.i.1 ], [ 0, %foreach.step.12.i.1 ]
  %var.acc.23.2115.i = phi i64 [ %var.acc.23.3.i.1, %for.step.23.i.1 ], [ %var.acc.23.1.i.1, %foreach.step.12.i.1 ]
  %t64.lhs.trunc.i = trunc i64 %for.x.54.0116.i to i16
  %t6477.i = urem i16 %t64.lhs.trunc.i, 3
  %t72.i1226 = icmp eq i16 %t6477.i, 0
  br i1 %t72.i1226, label %if.then.27.i, label %for.step.23.i

if.then.27.i:                                     ; preds = %mod.ok.26.i
  %t75.i1259 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.acc.23.2115.i, i64 %for.x.54.0116.i)
  %t77.i1260 = extractvalue { i64, i1 } %t75.i1259, 1
  br i1 %t77.i1260, label %overflow.add.30.i, label %overflow.ok.31.i

overflow.add.30.i:                                ; preds = %if.then.27.i.1, %if.then.27.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.31.i:                                 ; preds = %if.then.27.i
  %t76.i1261 = extractvalue { i64, i1 } %t75.i1259, 0
  br label %for.step.23.i

for.step.23.i:                                    ; preds = %overflow.ok.31.i, %mod.ok.26.i
  %var.acc.23.3.i = phi i64 [ %t76.i1261, %overflow.ok.31.i ], [ %var.acc.23.2115.i, %mod.ok.26.i ]
  %t79.i1227 = or disjoint i64 %for.x.54.0116.i, 1
  %t64.lhs.trunc.i.1 = trunc i64 %t79.i1227 to i16
  %t6477.i.1 = urem i16 %t64.lhs.trunc.i.1, 3
  %t72.i1226.1 = icmp eq i16 %t6477.i.1, 0
  br i1 %t72.i1226.1, label %if.then.27.i.1, label %for.step.23.i.1

if.then.27.i.1:                                   ; preds = %for.step.23.i
  %t75.i1259.1 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.acc.23.3.i, i64 %t79.i1227)
  %t77.i1260.1 = extractvalue { i64, i1 } %t75.i1259.1, 1
  br i1 %t77.i1260.1, label %overflow.add.30.i, label %overflow.ok.31.i.1

overflow.ok.31.i.1:                               ; preds = %if.then.27.i.1
  %t76.i1261.1 = extractvalue { i64, i1 } %t75.i1259.1, 0
  br label %for.step.23.i.1

for.step.23.i.1:                                  ; preds = %overflow.ok.31.i.1, %for.step.23.i
  %var.acc.23.3.i.1 = phi i64 [ %t76.i1261.1, %overflow.ok.31.i.1 ], [ %var.acc.23.3.i, %for.step.23.i ]
  %t79.i1227.1 = add nuw nsw i64 %for.x.54.0116.i, 2
  %exitcond196.not.i.1 = icmp eq i64 %t79.i1227.1, 2000
  br i1 %exitcond196.not.i.1, label %mul.ok.33.i, label %mod.ok.26.i

mul.ok.33.i:                                      ; preds = %for.step.23.i.1
  %t94.i1228 = call noalias align 16 dereferenceable_or_null(16008) ptr @malloc(i64 16008)
  %t95.i1229 = icmp eq ptr %t94.i1228, null
  br i1 %t95.i1229, label %alloc.oom.35.i, label %for.body.37.peel.next.i

for.body.37.peel.next.i:                          ; preds = %mul.ok.33.i
  store i64 0, ptr %t94.i1228, align 16
  br label %for.body.37.i

alloc.oom.35.i:                                   ; preds = %mul.ok.33.i
  call fastcc void @archx_oom_fail()
  unreachable

for.body.37.i:                                    ; preds = %push.store.43.i, %for.body.37.peel.next.i
  %for.x.100.0120.i = phi i64 [ %t149.i, %push.store.43.i ], [ 1, %for.body.37.peel.next.i ]
  %comp.out.81.sroa.8.0118.i = phi i64 [ %comp.out.81.sroa.8.1.i, %push.store.43.i ], [ 2001, %for.body.37.peel.next.i ]
  %comp.out.81.sroa.16.0117.i = phi ptr [ %comp.out.81.sroa.16.1.i, %push.store.43.i ], [ %t94.i1228, %for.body.37.peel.next.i ]
  %t105.i = shl nuw nsw i64 %for.x.100.0120.i, 1
  %t112.i1230 = icmp slt i64 %comp.out.81.sroa.8.0118.i, 0
  %t114.i1231 = call i64 @llvm.abs.i64(i64 %comp.out.81.sroa.8.0118.i, i1 true)
  %t115.not.i = icmp ult i64 %for.x.100.0120.i, %t114.i1231
  br i1 %t115.not.i, label %push.store.43.i, label %push.calc.45.i

push.calc.45.i:                                   ; preds = %for.body.37.i
  %t117.i1232 = icmp eq i64 %comp.out.81.sroa.8.0118.i, 0
  %t118.i1233 = shl nuw i64 %t114.i1231, 1
  %128 = call i64 @llvm.smin.i64(i64 %t118.i1233, i64 140737488355328)
  %t121.i1234 = select i1 %t117.i1232, i64 4, i64 %128
  %129 = add i64 %t121.i1234, -1152921504606846976
  %t124.i1235 = icmp ult i64 %129, -2305843009213693952
  br i1 %t124.i1235, label %mul.oom.46.i, label %mul.ok.47.i

mul.oom.46.i:                                     ; preds = %push.calc.45.i
  call fastcc void @archx_oom_fail()
  unreachable

mul.ok.47.i:                                      ; preds = %push.calc.45.i
  %t123.i1236 = shl nsw i64 %t121.i1234, 3
  %t126.i = call i64 @llvm.umax.i64(i64 %t123.i1236, i64 1)
  br i1 %t112.i1230, label %mul.ok.51.i, label %push.grow.from_heap.49.i

mul.ok.51.i:                                      ; preds = %mul.ok.47.i
  %t132.i1257 = call noalias align 16 ptr @malloc(i64 %t126.i)
  %t133.i1258 = icmp eq ptr %t132.i1257, null
  br i1 %t133.i1258, label %alloc.oom.53.i, label %push.reg.copy.54.i

alloc.oom.53.i:                                   ; preds = %mul.ok.51.i
  call fastcc void @archx_oom_fail()
  unreachable

push.reg.copy.54.i:                               ; preds = %mul.ok.51.i
  %t128.i = shl nuw nsw i64 %for.x.100.0120.i, 3
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(1) %t132.i1257, ptr noundef nonnull align 8 dereferenceable(1) %comp.out.81.sroa.16.0117.i, i64 %t128.i, i1 false)
  br label %push.store.43.i

push.grow.from_heap.49.i:                         ; preds = %mul.ok.47.i
  %t138.i1237 = call align 16 ptr @realloc(ptr %comp.out.81.sroa.16.0117.i, i64 %t126.i)
  %t139.i1238 = icmp eq ptr %t138.i1237, null
  br i1 %t139.i1238, label %realloc.oom.57.i, label %push.store.43.i

realloc.oom.57.i:                                 ; preds = %push.grow.from_heap.49.i
  call fastcc void @archx_oom_fail()
  unreachable

push.store.43.i:                                  ; preds = %push.grow.from_heap.49.i, %push.reg.copy.54.i, %for.body.37.i
  %comp.out.81.sroa.16.1.i = phi ptr [ %comp.out.81.sroa.16.0117.i, %for.body.37.i ], [ %t132.i1257, %push.reg.copy.54.i ], [ %t138.i1237, %push.grow.from_heap.49.i ]
  %comp.out.81.sroa.8.1.i = phi i64 [ %comp.out.81.sroa.8.0118.i, %for.body.37.i ], [ %t121.i1234, %push.reg.copy.54.i ], [ %t121.i1234, %push.grow.from_heap.49.i ]
  %t145.i1239 = getelementptr inbounds i64, ptr %comp.out.81.sroa.16.1.i, i64 %for.x.100.0120.i
  store i64 %t105.i, ptr %t145.i1239, align 8
  %t149.i = add nuw nsw i64 %for.x.100.0120.i, 1
  %exitcond197.not.i = icmp eq i64 %t149.i, 2000
  br i1 %exitcond197.not.i, label %vector.ph2118, label %for.body.37.i, !llvm.loop !371

vector.ph2118:                                    ; preds = %push.store.43.i
  %t155.i1240 = load i64, ptr %comp.out.81.sroa.16.1.i, align 8
  %minmax.ident.splatinsert = insertelement <2 x i64> poison, i64 %t155.i1240, i64 0
  %minmax.ident.splat = shufflevector <2 x i64> %minmax.ident.splatinsert, <2 x i64> poison, <2 x i32> zeroinitializer
  br label %vector.body2120

vector.body2120:                                  ; preds = %vector.body2120, %vector.ph2118
  %index2121 = phi i64 [ 0, %vector.ph2118 ], [ %index.next2125, %vector.body2120 ]
  %vec.phi = phi <2 x i64> [ %minmax.ident.splat, %vector.ph2118 ], [ %132, %vector.body2120 ]
  %vec.phi2122 = phi <2 x i64> [ %minmax.ident.splat, %vector.ph2118 ], [ %133, %vector.body2120 ]
  %offset.idx = or disjoint i64 %index2121, 1
  %130 = getelementptr inbounds i64, ptr %comp.out.81.sroa.16.1.i, i64 %offset.idx
  %131 = getelementptr inbounds i64, ptr %130, i64 2
  %wide.load2123 = load <2 x i64>, ptr %130, align 8
  %wide.load2124 = load <2 x i64>, ptr %131, align 8
  %132 = call <2 x i64> @llvm.smax.v2i64(<2 x i64> %wide.load2123, <2 x i64> %vec.phi)
  %133 = call <2 x i64> @llvm.smax.v2i64(<2 x i64> %wide.load2124, <2 x i64> %vec.phi2122)
  %index.next2125 = add nuw i64 %index2121, 4
  %134 = icmp eq i64 %index.next2125, 1996
  br i1 %134, label %mm.body.61.i, label %vector.body2120, !llvm.loop !373

mm.body.61.i:                                     ; preds = %vector.body2120
  %rdx.minmax = call <2 x i64> @llvm.smax.v2i64(<2 x i64> %132, <2 x i64> %133)
  %135 = call i64 @llvm.vector.reduce.smax.v2i64(<2 x i64> %rdx.minmax)
  %t160.i1241 = getelementptr inbounds i64, ptr %comp.out.81.sroa.16.1.i, i64 1997
  %t161.i1242 = load i64, ptr %t160.i1241, align 8
  %t164.i = call i64 @llvm.smax.i64(i64 %t161.i1242, i64 %135)
  %t160.i1241.1 = getelementptr inbounds i64, ptr %comp.out.81.sroa.16.1.i, i64 1998
  %t161.i1242.1 = load i64, ptr %t160.i1241.1, align 8
  %t164.i.1 = call i64 @llvm.smax.i64(i64 %t161.i1242.1, i64 %t164.i)
  %t160.i1241.2 = getelementptr inbounds i64, ptr %comp.out.81.sroa.16.1.i, i64 1999
  %t161.i1242.2 = load i64, ptr %t160.i1241.2, align 8
  %t164.i.2 = call i64 @llvm.smax.i64(i64 %t161.i1242.2, i64 %t164.i.1)
  %t168.i = icmp sgt i64 %comp.out.81.sroa.8.1.i, 0
  br i1 %t168.i, label %drop.vec.free.63.i, label %drop.vec.done.64.i

drop.vec.free.63.i:                               ; preds = %mm.body.61.i
  call void @free(ptr nonnull %comp.out.81.sroa.16.1.i)
  br label %drop.vec.done.64.i

drop.vec.done.64.i:                               ; preds = %drop.vec.free.63.i, %mm.body.61.i
  %t170.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.acc.23.3.i.1, i64 %t164.i.2)
  %t171.i = extractvalue { i64, i1 } %t170.i, 0
  %t172.i = extractvalue { i64, i1 } %t170.i, 1
  br i1 %t172.i, label %overflow.add.65.i, label %mul.ok.68.i

overflow.add.65.i:                                ; preds = %drop.vec.done.64.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

mul.ok.68.i:                                      ; preds = %drop.vec.done.64.i
  %t187.i = call noalias align 16 dereferenceable_or_null(16008) ptr @malloc(i64 16008)
  %t188.i = icmp eq ptr %t187.i, null
  br i1 %t188.i, label %alloc.oom.70.i, label %overflow.ok.76.peel.next.i

overflow.ok.76.peel.next.i:                       ; preds = %mul.ok.68.i
  store i64 1, ptr %t187.i, align 16
  br label %overflow.ok.76.i

alloc.oom.70.i:                                   ; preds = %mul.ok.68.i
  call fastcc void @archx_oom_fail()
  unreachable

overflow.ok.76.i:                                 ; preds = %push.store.80.i, %overflow.ok.76.peel.next.i
  %for.x.193.0127.i = phi i64 [ %t245.i, %push.store.80.i ], [ 1, %overflow.ok.76.peel.next.i ]
  %comp.out.174.sroa.8.0125.i = phi i64 [ %comp.out.174.sroa.8.1.i, %push.store.80.i ], [ 2001, %overflow.ok.76.peel.next.i ]
  %comp.out.174.sroa.16.0124.i = phi ptr [ %comp.out.174.sroa.16.1.i, %push.store.80.i ], [ %t187.i, %overflow.ok.76.peel.next.i ]
  %t198.i = mul nuw nsw i64 %for.x.193.0127.i, 3
  %t201.i = add nuw nsw i64 %t198.i, 1
  %t208.i = icmp slt i64 %comp.out.174.sroa.8.0125.i, 0
  %t210.i = call i64 @llvm.abs.i64(i64 %comp.out.174.sroa.8.0125.i, i1 true)
  %t211.not.i = icmp ult i64 %for.x.193.0127.i, %t210.i
  br i1 %t211.not.i, label %push.store.80.i, label %push.calc.82.i

push.calc.82.i:                                   ; preds = %overflow.ok.76.i
  %t213.i = icmp eq i64 %comp.out.174.sroa.8.0125.i, 0
  %t214.i = shl nuw i64 %t210.i, 1
  %136 = call i64 @llvm.smin.i64(i64 %t214.i, i64 140737488355328)
  %t217.i = select i1 %t213.i, i64 4, i64 %136
  %137 = add i64 %t217.i, -1152921504606846976
  %t220.i1243 = icmp ult i64 %137, -2305843009213693952
  br i1 %t220.i1243, label %mul.oom.83.i, label %mul.ok.84.i

mul.oom.83.i:                                     ; preds = %push.calc.82.i
  call fastcc void @archx_oom_fail()
  unreachable

mul.ok.84.i:                                      ; preds = %push.calc.82.i
  %t219.i = shl nsw i64 %t217.i, 3
  %t222.i = call i64 @llvm.umax.i64(i64 %t219.i, i64 1)
  br i1 %t208.i, label %mul.ok.88.i, label %push.grow.from_heap.86.i

mul.ok.88.i:                                      ; preds = %mul.ok.84.i
  %t228.i = call noalias align 16 ptr @malloc(i64 %t222.i)
  %t229.i = icmp eq ptr %t228.i, null
  br i1 %t229.i, label %alloc.oom.90.i, label %push.reg.copy.91.i

alloc.oom.90.i:                                   ; preds = %mul.ok.88.i
  call fastcc void @archx_oom_fail()
  unreachable

push.reg.copy.91.i:                               ; preds = %mul.ok.88.i
  %t224.i = shl nuw nsw i64 %for.x.193.0127.i, 3
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(1) %t228.i, ptr noundef nonnull align 8 dereferenceable(1) %comp.out.174.sroa.16.0124.i, i64 %t224.i, i1 false)
  br label %push.store.80.i

push.grow.from_heap.86.i:                         ; preds = %mul.ok.84.i
  %t234.i = call align 16 ptr @realloc(ptr %comp.out.174.sroa.16.0124.i, i64 %t222.i)
  %t235.i = icmp eq ptr %t234.i, null
  br i1 %t235.i, label %realloc.oom.94.i, label %push.store.80.i

realloc.oom.94.i:                                 ; preds = %push.grow.from_heap.86.i
  call fastcc void @archx_oom_fail()
  unreachable

push.store.80.i:                                  ; preds = %push.grow.from_heap.86.i, %push.reg.copy.91.i, %overflow.ok.76.i
  %comp.out.174.sroa.16.1.i = phi ptr [ %comp.out.174.sroa.16.0124.i, %overflow.ok.76.i ], [ %t228.i, %push.reg.copy.91.i ], [ %t234.i, %push.grow.from_heap.86.i ]
  %comp.out.174.sroa.8.1.i = phi i64 [ %comp.out.174.sroa.8.0125.i, %overflow.ok.76.i ], [ %t217.i, %push.reg.copy.91.i ], [ %t217.i, %push.grow.from_heap.86.i ]
  %t241.i = getelementptr inbounds i64, ptr %comp.out.174.sroa.16.1.i, i64 %for.x.193.0127.i
  store i64 %t201.i, ptr %t241.i, align 8
  %t245.i = add nuw nsw i64 %for.x.193.0127.i, 1
  %exitcond200.not.i = icmp eq i64 %t245.i, 2000
  br i1 %exitcond200.not.i, label %vector.ph2128, label %overflow.ok.76.i, !llvm.loop !374

vector.ph2128:                                    ; preds = %push.store.80.i
  %t251.i1244 = load i64, ptr %comp.out.174.sroa.16.1.i, align 8
  %minmax.ident.splatinsert2134 = insertelement <2 x i64> poison, i64 %t251.i1244, i64 0
  %minmax.ident.splat2135 = shufflevector <2 x i64> %minmax.ident.splatinsert2134, <2 x i64> poison, <2 x i32> zeroinitializer
  br label %vector.body2130

vector.body2130:                                  ; preds = %vector.body2130, %vector.ph2128
  %index2131 = phi i64 [ 0, %vector.ph2128 ], [ %index.next2139, %vector.body2130 ]
  %vec.phi2132 = phi <2 x i64> [ %minmax.ident.splat2135, %vector.ph2128 ], [ %140, %vector.body2130 ]
  %vec.phi2133 = phi <2 x i64> [ %minmax.ident.splat2135, %vector.ph2128 ], [ %141, %vector.body2130 ]
  %offset.idx2136 = or disjoint i64 %index2131, 1
  %138 = getelementptr inbounds i64, ptr %comp.out.174.sroa.16.1.i, i64 %offset.idx2136
  %139 = getelementptr inbounds i64, ptr %138, i64 2
  %wide.load2137 = load <2 x i64>, ptr %138, align 8
  %wide.load2138 = load <2 x i64>, ptr %139, align 8
  %140 = call <2 x i64> @llvm.smin.v2i64(<2 x i64> %wide.load2137, <2 x i64> %vec.phi2132)
  %141 = call <2 x i64> @llvm.smin.v2i64(<2 x i64> %wide.load2138, <2 x i64> %vec.phi2133)
  %index.next2139 = add nuw i64 %index2131, 4
  %142 = icmp eq i64 %index.next2139, 1996
  br i1 %142, label %mm.body.98.i, label %vector.body2130, !llvm.loop !375

mm.body.98.i:                                     ; preds = %vector.body2130
  %rdx.minmax2140 = call <2 x i64> @llvm.smin.v2i64(<2 x i64> %140, <2 x i64> %141)
  %143 = call i64 @llvm.vector.reduce.smin.v2i64(<2 x i64> %rdx.minmax2140)
  %t256.i = getelementptr inbounds i64, ptr %comp.out.174.sroa.16.1.i, i64 1997
  %t257.i = load i64, ptr %t256.i, align 8
  %t260.i1245 = call i64 @llvm.smin.i64(i64 %t257.i, i64 %143)
  %t256.i.1 = getelementptr inbounds i64, ptr %comp.out.174.sroa.16.1.i, i64 1998
  %t257.i.1 = load i64, ptr %t256.i.1, align 8
  %t260.i1245.1 = call i64 @llvm.smin.i64(i64 %t257.i.1, i64 %t260.i1245)
  %t256.i.2 = getelementptr inbounds i64, ptr %comp.out.174.sroa.16.1.i, i64 1999
  %t257.i.2 = load i64, ptr %t256.i.2, align 8
  %t260.i1245.2 = call i64 @llvm.smin.i64(i64 %t257.i.2, i64 %t260.i1245.1)
  %t264.i = icmp sgt i64 %comp.out.174.sroa.8.1.i, 0
  br i1 %t264.i, label %drop.vec.free.100.i, label %drop.vec.done.101.i

drop.vec.free.100.i:                              ; preds = %mm.body.98.i
  call void @free(ptr nonnull %comp.out.174.sroa.16.1.i)
  br label %drop.vec.done.101.i

drop.vec.done.101.i:                              ; preds = %drop.vec.free.100.i, %mm.body.98.i
  %t266.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t171.i, i64 %t260.i1245.2)
  %t268.i = extractvalue { i64, i1 } %t266.i, 1
  br i1 %t268.i, label %overflow.add.102.i, label %for.cond.104.preheader.i

for.cond.104.preheader.i:                         ; preds = %drop.vec.done.101.i
  %t267.i1246 = extractvalue { i64, i1 } %t266.i, 0
  %t297.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t267.i1246, i64 2)
  %t299.i = extractvalue { i64, i1 } %t297.i, 1
  br i1 %t299.i, label %overflow.add.126.i, label %repeat.ok.128.i

overflow.add.102.i:                               ; preds = %drop.vec.done.101.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.add.126.i:                               ; preds = %for.cond.104.preheader.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

repeat.ok.128.i:                                  ; preds = %for.cond.104.preheader.i
  %t303.i = call noalias align 16 dereferenceable_or_null(16000) ptr @calloc(i64 2000, i64 8)
  %t304.i = icmp eq ptr %t303.i, null
  br i1 %t304.i, label %calloc.oom.131.i, label %repeat.ok.132.i

calloc.oom.131.i:                                 ; preds = %repeat.ok.128.i
  call fastcc void @archx_oom_fail()
  unreachable

repeat.ok.132.i:                                  ; preds = %repeat.ok.128.i
  %t312.i1247 = call noalias align 16 dereferenceable_or_null(16000) ptr @calloc(i64 2000, i64 8)
  %t313.i = icmp eq ptr %t312.i1247, null
  br i1 %t313.i, label %calloc.oom.135.i, label %vector.body2146

vector.body2146:                                  ; preds = %repeat.ok.132.i, %vector.body2146
  %index2147 = phi i64 [ %index.next2151.1, %vector.body2146 ], [ 0, %repeat.ok.132.i ]
  %vec.ind2148 = phi <2 x i64> [ %vec.ind.next2150.1, %vector.body2146 ], [ <i64 0, i64 1>, %repeat.ok.132.i ]
  %step.add = add <2 x i64> %vec.ind2148, <i64 2, i64 2>
  %144 = getelementptr inbounds i64, ptr %t303.i, i64 %index2147
  %145 = getelementptr inbounds i64, ptr %144, i64 2
  store <2 x i64> %vec.ind2148, ptr %144, align 16
  store <2 x i64> %step.add, ptr %145, align 16
  %146 = sub nuw nsw <2 x i64> <i64 2000, i64 2000>, %vec.ind2148
  %147 = sub <2 x i64> <i64 1998, i64 1998>, %vec.ind2148
  %148 = getelementptr inbounds i64, ptr %t312.i1247, i64 %index2147
  %149 = getelementptr inbounds i64, ptr %148, i64 2
  store <2 x i64> %146, ptr %148, align 16
  store <2 x i64> %147, ptr %149, align 16
  %index.next2151 = or disjoint i64 %index2147, 4
  %vec.ind.next2150 = add <2 x i64> %vec.ind2148, <i64 4, i64 4>
  %step.add.1 = add <2 x i64> %vec.ind2148, <i64 6, i64 6>
  %150 = getelementptr inbounds i64, ptr %t303.i, i64 %index.next2151
  %151 = getelementptr inbounds i64, ptr %150, i64 2
  store <2 x i64> %vec.ind.next2150, ptr %150, align 16
  store <2 x i64> %step.add.1, ptr %151, align 16
  %152 = sub <2 x i64> <i64 1996, i64 1996>, %vec.ind2148
  %153 = sub <2 x i64> <i64 1994, i64 1994>, %vec.ind2148
  %154 = getelementptr inbounds i64, ptr %t312.i1247, i64 %index.next2151
  %155 = getelementptr inbounds i64, ptr %154, i64 2
  store <2 x i64> %152, ptr %154, align 16
  store <2 x i64> %153, ptr %155, align 16
  %index.next2151.1 = add nuw nsw i64 %index2147, 8
  %vec.ind.next2150.1 = add <2 x i64> %vec.ind2148, <i64 8, i64 8>
  %156 = icmp eq i64 %index.next2151.1, 2000
  br i1 %156, label %zip.cond.142.preheader.i, label %vector.body2146, !llvm.loop !376

calloc.oom.135.i:                                 ; preds = %repeat.ok.132.i
  call fastcc void @archx_oom_fail()
  unreachable

zip.cond.142.preheader.i:                         ; preds = %vector.body2146
  %var.acc.23.6133.i = extractvalue { i64, i1 } %t297.i, 0
  br label %zip.body.143.i

zip.cond.142.i:                                   ; preds = %overflow.ok.147.i
  %t355.i = add nuw nsw i64 %zip.idx.341.0134.i, 1
  %var.acc.23.6.i = extractvalue { i64, i1 } %t352.i, 0
  %exitcond204.not.i = icmp eq i64 %t355.i, 2000
  br i1 %exitcond204.not.i, label %repeat.ok.150.i, label %zip.body.143.i

zip.body.143.i:                                   ; preds = %zip.cond.142.i, %zip.cond.142.preheader.i
  %var.acc.23.6135.i = phi i64 [ %var.acc.23.6133.i, %zip.cond.142.preheader.i ], [ %var.acc.23.6.i, %zip.cond.142.i ]
  %zip.idx.341.0134.i = phi i64 [ 0, %zip.cond.142.preheader.i ], [ %t355.i, %zip.cond.142.i ]
  %t344.i = getelementptr inbounds i64, ptr %t303.i, i64 %zip.idx.341.0134.i
  %t345.i = load i64, ptr %t344.i, align 8
  %t346.i1250 = getelementptr inbounds i64, ptr %t312.i1247, i64 %zip.idx.341.0134.i
  %t347.i1251 = load i64, ptr %t346.i1250, align 8
  %t349.i1252 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t345.i, i64 %t347.i1251)
  %t351.i1253 = extractvalue { i64, i1 } %t349.i1252, 1
  br i1 %t351.i1253, label %overflow.mul.146.i, label %overflow.ok.147.i

overflow.mul.146.i:                               ; preds = %zip.body.143.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.147.i:                                ; preds = %zip.body.143.i
  %t350.i1254 = extractvalue { i64, i1 } %t349.i1252, 0
  %t352.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.acc.23.6135.i, i64 %t350.i1254)
  %t354.i = extractvalue { i64, i1 } %t352.i, 1
  br i1 %t354.i, label %overflow.add.148.i, label %zip.cond.142.i

overflow.add.148.i:                               ; preds = %overflow.ok.147.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

repeat.ok.150.i:                                  ; preds = %zip.cond.142.i
  %t359.i = call noalias align 16 dereferenceable_or_null(16000) ptr @calloc(i64 2000, i64 8)
  %t360.i = icmp eq ptr %t359.i, null
  br i1 %t360.i, label %calloc.oom.153.i, label %for.body.155.i

calloc.oom.153.i:                                 ; preds = %repeat.ok.150.i
  call fastcc void @archx_oom_fail()
  unreachable

for.body.155.i:                                   ; preds = %repeat.ok.150.i, %for.body.155.i
  %for.i.365.0136.i = phi i64 [ %t390.i.1, %for.body.155.i ], [ 0, %repeat.ok.150.i ]
  %t371.i = getelementptr inbounds i64, ptr %t359.i, i64 %for.i.365.0136.i
  %157 = trunc i64 %for.i.365.0136.i to i32
  %t381.lhs.trunc.i = mul nuw nsw i32 %157, 37
  %t38178.i = urem i32 %t381.lhs.trunc.i, 997
  %t381.zext.i = zext nneg i32 %t38178.i to i64
  store i64 %t381.zext.i, ptr %t371.i, align 16
  %t390.i = or disjoint i64 %for.i.365.0136.i, 1
  %t371.i.1 = getelementptr inbounds i64, ptr %t359.i, i64 %t390.i
  %158 = trunc i64 %t390.i to i32
  %t381.lhs.trunc.i.1 = mul nuw nsw i32 %158, 37
  %t38178.i.1 = urem i32 %t381.lhs.trunc.i.1, 997
  %t381.zext.i.1 = zext nneg i32 %t38178.i.1 to i64
  store i64 %t381.zext.i.1, ptr %t371.i.1, align 8
  %t390.i.1 = add nuw nsw i64 %for.i.365.0136.i, 2
  %exitcond205.not.i.1 = icmp eq i64 %t390.i.1, 2000
  br i1 %exitcond205.not.i.1, label %mul.ok.163.i, label %for.body.155.i

mul.ok.163.i:                                     ; preds = %for.body.155.i
  %t398.i = call noalias align 16 dereferenceable_or_null(16000) ptr @malloc(i64 16000)
  %t399.i = icmp eq ptr %t398.i, null
  br i1 %t399.i, label %alloc.oom.165.i, label %alloc.ok.164.i

alloc.oom.165.i:                                  ; preds = %mul.ok.163.i
  call fastcc void @archx_oom_fail()
  unreachable

alloc.ok.164.i:                                   ; preds = %mul.ok.163.i
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(16000) %t398.i, ptr noundef nonnull align 16 dereferenceable(16000) %t359.i, i64 16000, i1 false)
  %t407.i = call noalias align 16 dereferenceable_or_null(16000) ptr @malloc(i64 16000)
  %t408.i = icmp eq ptr %t407.i, null
  br i1 %t408.i, label %alloc.oom.169.i, label %alloc.ok.168.i

alloc.oom.169.i:                                  ; preds = %alloc.ok.164.i
  call fastcc void @archx_oom_fail()
  unreachable

alloc.ok.168.i:                                   ; preds = %alloc.ok.164.i
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(16000) %t407.i, ptr noundef nonnull align 16 dereferenceable(16000) %t359.i, i64 16000, i1 false)
  br label %sort.ins.outer.body.171.i

sort.ins.outer.170.loopexit.i:                    ; preds = %sort.ins.place.179.i, %sort.ins.outer.body.171.i
  %t411.i = icmp slt i64 %sort.ins.run.409.0144.i, 1984
  br i1 %t411.i, label %sort.ins.outer.body.171.i, label %sort.pass.body.182.i

sort.ins.outer.body.171.i:                        ; preds = %sort.ins.outer.170.loopexit.i, %alloc.ok.168.i
  %sort.ins.run.409.0144.i = phi i64 [ 0, %alloc.ok.168.i ], [ %t414.i, %sort.ins.outer.170.loopexit.i ]
  %159 = call i64 @llvm.smin.i64(i64 %sort.ins.run.409.0144.i, i64 1984)
  %t414.i = add nsw i64 %159, 16
  %sort.ins.i.415.0141.i = add nsw i64 %sort.ins.run.409.0144.i, 1
  %t418142.i = icmp slt i64 %sort.ins.i.415.0141.i, %t414.i
  br i1 %t418142.i, label %sort.ins.body.174.i, label %sort.ins.outer.170.loopexit.i

sort.ins.body.174.i:                              ; preds = %sort.ins.outer.body.171.i, %sort.ins.place.179.i
  %sort.ins.i.415.0143.i = phi i64 [ %sort.ins.i.415.0.i, %sort.ins.place.179.i ], [ %sort.ins.i.415.0141.i, %sort.ins.outer.body.171.i ]
  %t420.i = shl nuw nsw i64 %sort.ins.i.415.0143.i, 3
  %t421.i = getelementptr inbounds i8, ptr %t407.i, i64 %t420.i
  %sort.tmp.419.sroa.0.0.copyload32.i = load i64, ptr %t421.i, align 8
  %t424.not137.i = icmp sgt i64 %sort.ins.i.415.0143.i, %sort.ins.run.409.0144.i
  br i1 %t424.not137.i, label %sort.ins.check.177.i, label %sort.ins.place.179.i

sort.ins.check.177.i:                             ; preds = %sort.ins.body.174.i, %sort.ins.shift.178.i
  %sort.ins.j.422.0138.i = phi i64 [ %t425.i, %sort.ins.shift.178.i ], [ %sort.ins.i.415.0143.i, %sort.ins.body.174.i ]
  %t425.i = add nsw i64 %sort.ins.j.422.0138.i, -1
  %t426.i = shl nuw nsw i64 %t425.i, 3
  %t427.i = getelementptr inbounds i8, ptr %t407.i, i64 %t426.i
  %t431.i1255 = load i64, ptr %t427.i, align 8
  %t432.not.i = icmp slt i64 %sort.tmp.419.sroa.0.0.copyload32.i, %t431.i1255
  br i1 %t432.not.i, label %sort.ins.shift.178.i, label %sort.ins.place.179.loopexit.i

sort.ins.shift.178.i:                             ; preds = %sort.ins.check.177.i
  %t434.i = shl nuw nsw i64 %sort.ins.j.422.0138.i, 3
  %t435.i = getelementptr inbounds i8, ptr %t407.i, i64 %t434.i
  store i64 %t431.i1255, ptr %t435.i, align 8
  %t424.not.i = icmp sgt i64 %t425.i, %sort.ins.run.409.0144.i
  br i1 %t424.not.i, label %sort.ins.check.177.i, label %sort.ins.place.179.loopexit.i

sort.ins.place.179.loopexit.i:                    ; preds = %sort.ins.shift.178.i, %sort.ins.check.177.i
  %sort.ins.j.422.0.lcssa.ph.i = phi i64 [ %sort.ins.run.409.0144.i, %sort.ins.shift.178.i ], [ %sort.ins.j.422.0138.i, %sort.ins.check.177.i ]
  %.pre.i1256 = shl nuw nsw i64 %sort.ins.j.422.0.lcssa.ph.i, 3
  br label %sort.ins.place.179.i

sort.ins.place.179.i:                             ; preds = %sort.ins.place.179.loopexit.i, %sort.ins.body.174.i
  %t437.pre-phi.i = phi i64 [ %.pre.i1256, %sort.ins.place.179.loopexit.i ], [ %t420.i, %sort.ins.body.174.i ]
  %t438.i = getelementptr inbounds i8, ptr %t407.i, i64 %t437.pre-phi.i
  store i64 %sort.tmp.419.sroa.0.0.copyload32.i, ptr %t438.i, align 8
  %sort.ins.i.415.0.i = add nsw i64 %sort.ins.i.415.0143.i, 1
  %exitcond206.not.i = icmp eq i64 %sort.ins.i.415.0.i, %t414.i
  br i1 %exitcond206.not.i, label %sort.ins.outer.170.loopexit.i, label %sort.ins.body.174.i

sort.pass.body.182.i:                             ; preds = %sort.ins.outer.170.loopexit.i, %sort.run.done.189.i
  %sort.flip.442.0147.i = phi i1 [ %t525.i, %sort.run.done.189.i ], [ true, %sort.ins.outer.170.loopexit.i ]
  %sort.width.441.0146.i = phi i64 [ %t523.i, %sort.run.done.189.i ], [ 16, %sort.ins.outer.170.loopexit.i ]
  %t446.i = select i1 %sort.flip.442.0147.i, ptr %t407.i, ptr %t398.i
  %t447.i = select i1 %sort.flip.442.0147.i, ptr %t398.i, ptr %t407.i
  %t523.i = shl nuw nsw i64 %sort.width.441.0146.i, 1
  br label %sort.run.body.187.i

sort.run.body.187.i:                              ; preds = %sort.run.next.188.i, %sort.pass.body.182.i
  %sort.lo.448.0145.i = phi i64 [ 0, %sort.pass.body.182.i ], [ %t524.i, %sort.run.next.188.i ]
  %t451.i = add nuw nsw i64 %sort.lo.448.0145.i, %sort.width.441.0146.i
  %t453.i = call i64 @llvm.smin.i64(i64 %t451.i, i64 2000)
  %t454.i = add nuw nsw i64 %t451.i, %sort.width.441.0146.i
  %t456.i = call i64 @llvm.smin.i64(i64 %t454.i, i64 2000)
  br label %sort.m.head.190.i

sort.m.head.190.i:                                ; preds = %sort.m.store.194.i, %sort.run.body.187.i
  %sort.m.i.457.0.i = phi i64 [ %sort.lo.448.0145.i, %sort.run.body.187.i ], [ %sort.m.i.457.1.i, %sort.m.store.194.i ]
  %sort.m.j.458.0.i = phi i64 [ %t453.i, %sort.run.body.187.i ], [ %sort.m.j.458.1.i, %sort.m.store.194.i ]
  %sort.m.k.459.0.i = phi i64 [ %sort.lo.448.0145.i, %sort.run.body.187.i ], [ %t507.i, %sort.m.store.194.i ]
  %t463.i = icmp uge i64 %sort.m.k.459.0.i, %t456.i
  %t464.i = icmp sge i64 %sort.m.i.457.0.i, %t453.i
  %t465.i = icmp sge i64 %sort.m.j.458.0.i, %t456.i
  %t466.i = or i1 %t464.i, %t463.i
  %t467.i = or i1 %t465.i, %t466.i
  br i1 %t467.i, label %sort.m.drain.195.i, label %sort.m.cmp.191.i

sort.m.cmp.191.i:                                 ; preds = %sort.m.head.190.i
  %t468.i = shl nuw nsw i64 %sort.m.i.457.0.i, 3
  %t469.i = getelementptr inbounds i8, ptr %t446.i, i64 %t468.i
  %t471.i = load i64, ptr %t469.i, align 8
  %t472.i = shl nuw nsw i64 %sort.m.j.458.0.i, 3
  %t473.i = getelementptr inbounds i8, ptr %t446.i, i64 %t472.i
  %t475.i = load i64, ptr %t473.i, align 8
  %t476.i = icmp slt i64 %t475.i, %t471.i
  %t484.i = shl nuw nsw i64 %sort.m.k.459.0.i, 3
  %t485.i = getelementptr inbounds i8, ptr %t447.i, i64 %t484.i
  br i1 %t476.i, label %sort.m.r.192.i, label %sort.m.l.193.i

sort.m.l.193.i:                                   ; preds = %sort.m.cmp.191.i
  store i64 %t471.i, ptr %t485.i, align 8
  %t481.i = add nsw i64 %sort.m.i.457.0.i, 1
  br label %sort.m.store.194.i

sort.m.r.192.i:                                   ; preds = %sort.m.cmp.191.i
  store i64 %t475.i, ptr %t485.i, align 8
  %t486.i = add nsw i64 %sort.m.j.458.0.i, 1
  br label %sort.m.store.194.i

sort.m.drain.195.i:                               ; preds = %sort.m.head.190.i
  %t489.not.i = or i1 %t464.i, %t465.i
  br i1 %t489.not.i, label %sort.m.end2.200.i, label %sort.m.cmp2.199.i

sort.m.cmp2.199.i:                                ; preds = %sort.m.drain.195.i
  %t492.i = shl nuw nsw i64 %sort.m.i.457.0.i, 3
  %t493.i = getelementptr inbounds i8, ptr %t446.i, i64 %t492.i
  %t495.i = load i64, ptr %t493.i, align 8
  %t496.i = shl nuw nsw i64 %sort.m.j.458.0.i, 3
  %t497.i = getelementptr inbounds i8, ptr %t446.i, i64 %t496.i
  %t499.i = load i64, ptr %t497.i, align 8
  %t500.i = icmp slt i64 %t499.i, %t495.i
  %t504.i = shl nuw nsw i64 %sort.m.k.459.0.i, 3
  %t505.i = getelementptr inbounds i8, ptr %t447.i, i64 %t504.i
  br i1 %t500.i, label %sort.m.r2.196.i, label %sort.m.l2.197.i

sort.m.l2.197.i:                                  ; preds = %sort.m.cmp2.199.i
  store i64 %t495.i, ptr %t505.i, align 8
  %t503.i = add nsw i64 %sort.m.i.457.0.i, 1
  br label %sort.m.store.194.i

sort.m.r2.196.i:                                  ; preds = %sort.m.cmp2.199.i
  store i64 %t499.i, ptr %t505.i, align 8
  %t506.i = add nsw i64 %sort.m.j.458.0.i, 1
  br label %sort.m.store.194.i

sort.m.store.194.i:                               ; preds = %sort.m.r2.196.i, %sort.m.l2.197.i, %sort.m.r.192.i, %sort.m.l.193.i
  %sort.m.i.457.1.i = phi i64 [ %sort.m.i.457.0.i, %sort.m.r2.196.i ], [ %t503.i, %sort.m.l2.197.i ], [ %sort.m.i.457.0.i, %sort.m.r.192.i ], [ %t481.i, %sort.m.l.193.i ]
  %sort.m.j.458.1.i = phi i64 [ %t506.i, %sort.m.r2.196.i ], [ %sort.m.j.458.0.i, %sort.m.l2.197.i ], [ %t486.i, %sort.m.r.192.i ], [ %sort.m.j.458.0.i, %sort.m.l.193.i ]
  %t507.i = add nuw nsw i64 %sort.m.k.459.0.i, 1
  br label %sort.m.head.190.i

sort.m.end2.200.i:                                ; preds = %sort.m.drain.195.i
  br i1 %t464.i, label %sort.m.tail.r.202.i, label %sort.cpy.204.i

sort.cpy.204.i:                                   ; preds = %sort.m.end2.200.i
  %t508.i = sub nsw i64 %t453.i, %sort.m.i.457.0.i
  br label %sort.run.next.188.sink.split.i

sort.m.tail.r.202.i:                              ; preds = %sort.m.end2.200.i
  %t521.not.i = icmp eq i64 %t456.i, %sort.m.j.458.0.i
  br i1 %t521.not.i, label %sort.run.next.188.i, label %sort.cpy.206.i

sort.cpy.206.i:                                   ; preds = %sort.m.tail.r.202.i
  %t515.i = sub nsw i64 %t456.i, %sort.m.j.458.0.i
  br label %sort.run.next.188.sink.split.i

sort.run.next.188.sink.split.i:                   ; preds = %sort.cpy.206.i, %sort.cpy.204.i
  %t515.sink.i = phi i64 [ %t515.i, %sort.cpy.206.i ], [ %t508.i, %sort.cpy.204.i ]
  %sort.m.j.458.0.sink.i = phi i64 [ %sort.m.j.458.0.i, %sort.cpy.206.i ], [ %sort.m.i.457.0.i, %sort.cpy.204.i ]
  %t520.i = shl nuw nsw i64 %t515.sink.i, 3
  %t518.i = shl nuw nsw i64 %sort.m.k.459.0.i, 3
  %t519.i = getelementptr inbounds i8, ptr %t447.i, i64 %t518.i
  %t516.i = shl nuw nsw i64 %sort.m.j.458.0.sink.i, 3
  %t517.i = getelementptr inbounds i8, ptr %t446.i, i64 %t516.i
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 8 %t519.i, ptr nonnull align 8 %t517.i, i64 %t520.i, i1 false)
  br label %sort.run.next.188.i

sort.run.next.188.i:                              ; preds = %sort.run.next.188.sink.split.i, %sort.m.tail.r.202.i
  %t524.i = add nuw nsw i64 %sort.lo.448.0145.i, %t523.i
  %t450.i = icmp ult i64 %t524.i, 2000
  br i1 %t450.i, label %sort.run.body.187.i, label %sort.run.done.189.i

sort.run.done.189.i:                              ; preds = %sort.run.next.188.i
  %t525.i = xor i1 %sort.flip.442.0147.i, true
  %t444.i = icmp ult i64 %sort.width.441.0146.i, 1000
  br i1 %t444.i, label %sort.pass.body.182.i, label %sort.finish.185.i

sort.finish.185.i:                                ; preds = %sort.run.done.189.i
  call void @free(ptr %t407.i)
  %t536.i = call noalias align 16 dereferenceable_or_null(16000) ptr @malloc(i64 16000)
  %t537.i = icmp eq ptr %t536.i, null
  br i1 %t537.i, label %alloc.oom.211.i, label %alloc.ok.210.i

alloc.oom.211.i:                                  ; preds = %sort.finish.185.i
  call fastcc void @archx_oom_fail()
  unreachable

alloc.ok.210.i:                                   ; preds = %sort.finish.185.i
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(16000) %t536.i, ptr noundef nonnull align 16 dereferenceable(16000) %t359.i, i64 16000, i1 false)
  %t545.i = call noalias align 16 dereferenceable_or_null(16000) ptr @malloc(i64 16000)
  %t546.i = icmp eq ptr %t545.i, null
  br i1 %t546.i, label %alloc.oom.215.i, label %alloc.ok.214.i

alloc.oom.215.i:                                  ; preds = %alloc.ok.210.i
  call fastcc void @archx_oom_fail()
  unreachable

alloc.ok.214.i:                                   ; preds = %alloc.ok.210.i
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(16000) %t545.i, ptr noundef nonnull align 16 dereferenceable(16000) %t359.i, i64 16000, i1 false)
  br label %sort.ins.outer.body.217.i

sort.ins.outer.216.loopexit.i:                    ; preds = %sort.ins.place.225.i, %sort.ins.outer.body.217.i
  %t549.i = icmp slt i64 %sort.ins.run.547.0155.i, 1984
  br i1 %t549.i, label %sort.ins.outer.body.217.i, label %sort.pass.body.228.i

sort.ins.outer.body.217.i:                        ; preds = %sort.ins.outer.216.loopexit.i, %alloc.ok.214.i
  %sort.ins.run.547.0155.i = phi i64 [ 0, %alloc.ok.214.i ], [ %t552.i, %sort.ins.outer.216.loopexit.i ]
  %160 = call i64 @llvm.smin.i64(i64 %sort.ins.run.547.0155.i, i64 1984)
  %t552.i = add nsw i64 %160, 16
  %sort.ins.i.553.0152.i = add nsw i64 %sort.ins.run.547.0155.i, 1
  %t556153.i = icmp slt i64 %sort.ins.i.553.0152.i, %t552.i
  br i1 %t556153.i, label %sort.ins.body.220.i, label %sort.ins.outer.216.loopexit.i

sort.ins.body.220.i:                              ; preds = %sort.ins.outer.body.217.i, %sort.ins.place.225.i
  %sort.ins.i.553.0154.i = phi i64 [ %sort.ins.i.553.0.i, %sort.ins.place.225.i ], [ %sort.ins.i.553.0152.i, %sort.ins.outer.body.217.i ]
  %t557.i = shl nuw nsw i64 %sort.ins.i.553.0154.i, 3
  %t558.i = getelementptr inbounds i8, ptr %t545.i, i64 %t557.i
  %sort.tmp.419.sroa.0.0.copyload34.i = load i64, ptr %t558.i, align 8
  %t561.not148.i = icmp sgt i64 %sort.ins.i.553.0154.i, %sort.ins.run.547.0155.i
  br i1 %t561.not148.i, label %sort.ins.check.223.i, label %sort.ins.place.225.i

sort.ins.check.223.i:                             ; preds = %sort.ins.body.220.i, %sort.ins.shift.224.i
  %sort.ins.j.559.0149.i = phi i64 [ %t562.i, %sort.ins.shift.224.i ], [ %sort.ins.i.553.0154.i, %sort.ins.body.220.i ]
  %t562.i = add nsw i64 %sort.ins.j.559.0149.i, -1
  %t563.i = shl nuw nsw i64 %t562.i, 3
  %t564.i = getelementptr inbounds i8, ptr %t545.i, i64 %t563.i
  %t568.i = load i64, ptr %t564.i, align 8
  %t569.not.i = icmp sgt i64 %sort.tmp.419.sroa.0.0.copyload34.i, %t568.i
  br i1 %t569.not.i, label %sort.ins.shift.224.i, label %sort.ins.place.225.loopexit.i

sort.ins.shift.224.i:                             ; preds = %sort.ins.check.223.i
  %t571.i = shl nuw nsw i64 %sort.ins.j.559.0149.i, 3
  %t572.i = getelementptr inbounds i8, ptr %t545.i, i64 %t571.i
  store i64 %t568.i, ptr %t572.i, align 8
  %t561.not.i = icmp sgt i64 %t562.i, %sort.ins.run.547.0155.i
  br i1 %t561.not.i, label %sort.ins.check.223.i, label %sort.ins.place.225.loopexit.i

sort.ins.place.225.loopexit.i:                    ; preds = %sort.ins.shift.224.i, %sort.ins.check.223.i
  %sort.ins.j.559.0.lcssa.ph.i = phi i64 [ %sort.ins.run.547.0155.i, %sort.ins.shift.224.i ], [ %sort.ins.j.559.0149.i, %sort.ins.check.223.i ]
  %.pre214.i = shl nuw nsw i64 %sort.ins.j.559.0.lcssa.ph.i, 3
  br label %sort.ins.place.225.i

sort.ins.place.225.i:                             ; preds = %sort.ins.place.225.loopexit.i, %sort.ins.body.220.i
  %t574.pre-phi.i = phi i64 [ %.pre214.i, %sort.ins.place.225.loopexit.i ], [ %t557.i, %sort.ins.body.220.i ]
  %t575.i = getelementptr inbounds i8, ptr %t545.i, i64 %t574.pre-phi.i
  store i64 %sort.tmp.419.sroa.0.0.copyload34.i, ptr %t575.i, align 8
  %sort.ins.i.553.0.i = add nsw i64 %sort.ins.i.553.0154.i, 1
  %exitcond207.not.i = icmp eq i64 %sort.ins.i.553.0.i, %t552.i
  br i1 %exitcond207.not.i, label %sort.ins.outer.216.loopexit.i, label %sort.ins.body.220.i

sort.pass.body.228.i:                             ; preds = %sort.ins.outer.216.loopexit.i, %sort.run.done.235.i
  %sort.flip.579.0158.i = phi i1 [ %t662.i, %sort.run.done.235.i ], [ true, %sort.ins.outer.216.loopexit.i ]
  %sort.width.578.0157.i = phi i64 [ %t660.i, %sort.run.done.235.i ], [ 16, %sort.ins.outer.216.loopexit.i ]
  %t583.i = select i1 %sort.flip.579.0158.i, ptr %t545.i, ptr %t536.i
  %t584.i = select i1 %sort.flip.579.0158.i, ptr %t536.i, ptr %t545.i
  %t660.i = shl nuw nsw i64 %sort.width.578.0157.i, 1
  br label %sort.run.body.233.i

sort.run.body.233.i:                              ; preds = %sort.run.next.234.i, %sort.pass.body.228.i
  %sort.lo.585.0156.i = phi i64 [ 0, %sort.pass.body.228.i ], [ %t661.i, %sort.run.next.234.i ]
  %t588.i = add nuw nsw i64 %sort.lo.585.0156.i, %sort.width.578.0157.i
  %t590.i = call i64 @llvm.smin.i64(i64 %t588.i, i64 2000)
  %t591.i = add nuw nsw i64 %t588.i, %sort.width.578.0157.i
  %t593.i = call i64 @llvm.smin.i64(i64 %t591.i, i64 2000)
  br label %sort.m.head.236.i

sort.m.head.236.i:                                ; preds = %sort.m.store.240.i, %sort.run.body.233.i
  %sort.m.i.594.0.i = phi i64 [ %sort.lo.585.0156.i, %sort.run.body.233.i ], [ %sort.m.i.594.1.i, %sort.m.store.240.i ]
  %sort.m.j.595.0.i = phi i64 [ %t590.i, %sort.run.body.233.i ], [ %sort.m.j.595.1.i, %sort.m.store.240.i ]
  %sort.m.k.596.0.i = phi i64 [ %sort.lo.585.0156.i, %sort.run.body.233.i ], [ %t644.i, %sort.m.store.240.i ]
  %t600.i = icmp uge i64 %sort.m.k.596.0.i, %t593.i
  %t601.i = icmp sge i64 %sort.m.i.594.0.i, %t590.i
  %t602.i = icmp sge i64 %sort.m.j.595.0.i, %t593.i
  %t603.i = or i1 %t601.i, %t600.i
  %t604.i = or i1 %t602.i, %t603.i
  br i1 %t604.i, label %sort.m.drain.241.i, label %sort.m.cmp.237.i

sort.m.cmp.237.i:                                 ; preds = %sort.m.head.236.i
  %t605.i = shl nuw nsw i64 %sort.m.i.594.0.i, 3
  %t606.i = getelementptr inbounds i8, ptr %t583.i, i64 %t605.i
  %t608.i = load i64, ptr %t606.i, align 8
  %t609.i = shl nuw nsw i64 %sort.m.j.595.0.i, 3
  %t610.i = getelementptr inbounds i8, ptr %t583.i, i64 %t609.i
  %t612.i = load i64, ptr %t610.i, align 8
  %t613.i = icmp sgt i64 %t612.i, %t608.i
  %t621.i = shl nuw nsw i64 %sort.m.k.596.0.i, 3
  %t622.i = getelementptr inbounds i8, ptr %t584.i, i64 %t621.i
  br i1 %t613.i, label %sort.m.r.238.i, label %sort.m.l.239.i

sort.m.l.239.i:                                   ; preds = %sort.m.cmp.237.i
  store i64 %t608.i, ptr %t622.i, align 8
  %t618.i = add nsw i64 %sort.m.i.594.0.i, 1
  br label %sort.m.store.240.i

sort.m.r.238.i:                                   ; preds = %sort.m.cmp.237.i
  store i64 %t612.i, ptr %t622.i, align 8
  %t623.i = add nsw i64 %sort.m.j.595.0.i, 1
  br label %sort.m.store.240.i

sort.m.drain.241.i:                               ; preds = %sort.m.head.236.i
  %t626.not.i = or i1 %t601.i, %t602.i
  br i1 %t626.not.i, label %sort.m.end2.246.i, label %sort.m.cmp2.245.i

sort.m.cmp2.245.i:                                ; preds = %sort.m.drain.241.i
  %t629.i = shl nuw nsw i64 %sort.m.i.594.0.i, 3
  %t630.i = getelementptr inbounds i8, ptr %t583.i, i64 %t629.i
  %t632.i = load i64, ptr %t630.i, align 8
  %t633.i = shl nuw nsw i64 %sort.m.j.595.0.i, 3
  %t634.i = getelementptr inbounds i8, ptr %t583.i, i64 %t633.i
  %t636.i = load i64, ptr %t634.i, align 8
  %t637.i = icmp sgt i64 %t636.i, %t632.i
  %t641.i = shl nuw nsw i64 %sort.m.k.596.0.i, 3
  %t642.i = getelementptr inbounds i8, ptr %t584.i, i64 %t641.i
  br i1 %t637.i, label %sort.m.r2.242.i, label %sort.m.l2.243.i

sort.m.l2.243.i:                                  ; preds = %sort.m.cmp2.245.i
  store i64 %t632.i, ptr %t642.i, align 8
  %t640.i = add nsw i64 %sort.m.i.594.0.i, 1
  br label %sort.m.store.240.i

sort.m.r2.242.i:                                  ; preds = %sort.m.cmp2.245.i
  store i64 %t636.i, ptr %t642.i, align 8
  %t643.i = add nsw i64 %sort.m.j.595.0.i, 1
  br label %sort.m.store.240.i

sort.m.store.240.i:                               ; preds = %sort.m.r2.242.i, %sort.m.l2.243.i, %sort.m.r.238.i, %sort.m.l.239.i
  %sort.m.i.594.1.i = phi i64 [ %sort.m.i.594.0.i, %sort.m.r2.242.i ], [ %t640.i, %sort.m.l2.243.i ], [ %sort.m.i.594.0.i, %sort.m.r.238.i ], [ %t618.i, %sort.m.l.239.i ]
  %sort.m.j.595.1.i = phi i64 [ %t643.i, %sort.m.r2.242.i ], [ %sort.m.j.595.0.i, %sort.m.l2.243.i ], [ %t623.i, %sort.m.r.238.i ], [ %sort.m.j.595.0.i, %sort.m.l.239.i ]
  %t644.i = add nuw nsw i64 %sort.m.k.596.0.i, 1
  br label %sort.m.head.236.i

sort.m.end2.246.i:                                ; preds = %sort.m.drain.241.i
  br i1 %t601.i, label %sort.m.tail.r.248.i, label %sort.cpy.250.i

sort.cpy.250.i:                                   ; preds = %sort.m.end2.246.i
  %t645.i = sub nsw i64 %t590.i, %sort.m.i.594.0.i
  br label %sort.run.next.234.sink.split.i

sort.m.tail.r.248.i:                              ; preds = %sort.m.end2.246.i
  %t658.not.i = icmp eq i64 %t593.i, %sort.m.j.595.0.i
  br i1 %t658.not.i, label %sort.run.next.234.i, label %sort.cpy.252.i

sort.cpy.252.i:                                   ; preds = %sort.m.tail.r.248.i
  %t652.i = sub nsw i64 %t593.i, %sort.m.j.595.0.i
  br label %sort.run.next.234.sink.split.i

sort.run.next.234.sink.split.i:                   ; preds = %sort.cpy.252.i, %sort.cpy.250.i
  %t652.sink.i = phi i64 [ %t652.i, %sort.cpy.252.i ], [ %t645.i, %sort.cpy.250.i ]
  %sort.m.j.595.0.sink.i = phi i64 [ %sort.m.j.595.0.i, %sort.cpy.252.i ], [ %sort.m.i.594.0.i, %sort.cpy.250.i ]
  %t657.i = shl nuw nsw i64 %t652.sink.i, 3
  %t655.i = shl nuw nsw i64 %sort.m.k.596.0.i, 3
  %t656.i = getelementptr inbounds i8, ptr %t584.i, i64 %t655.i
  %t653.i = shl nuw nsw i64 %sort.m.j.595.0.sink.i, 3
  %t654.i = getelementptr inbounds i8, ptr %t583.i, i64 %t653.i
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 8 %t656.i, ptr nonnull align 8 %t654.i, i64 %t657.i, i1 false)
  br label %sort.run.next.234.i

sort.run.next.234.i:                              ; preds = %sort.run.next.234.sink.split.i, %sort.m.tail.r.248.i
  %t661.i = add nuw nsw i64 %sort.lo.585.0156.i, %t660.i
  %t587.i = icmp ult i64 %t661.i, 2000
  br i1 %t587.i, label %sort.run.body.233.i, label %sort.run.done.235.i

sort.run.done.235.i:                              ; preds = %sort.run.next.234.i
  %t662.i = xor i1 %sort.flip.579.0158.i, true
  %t581.i = icmp ult i64 %sort.width.578.0157.i, 1000
  br i1 %t581.i, label %sort.pass.body.228.i, label %sort.finish.231.i

sort.finish.231.i:                                ; preds = %sort.run.done.235.i
  call void @free(ptr %t545.i)
  %t673.i = call noalias align 16 dereferenceable_or_null(16000) ptr @malloc(i64 16000)
  %t674.i = icmp eq ptr %t673.i, null
  br i1 %t674.i, label %alloc.oom.257.i, label %alloc.ok.256.i

alloc.oom.257.i:                                  ; preds = %sort.finish.231.i
  call fastcc void @archx_oom_fail()
  unreachable

alloc.ok.256.i:                                   ; preds = %sort.finish.231.i
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(16000) %t673.i, ptr noundef nonnull align 16 dereferenceable(16000) %t359.i, i64 16000, i1 false)
  %t683.i = call noalias align 16 dereferenceable_or_null(32000) ptr @malloc(i64 32000)
  %t684.i = icmp eq ptr %t683.i, null
  br i1 %t684.i, label %alloc.oom.261.i, label %sort.fill.body.263.i

alloc.oom.261.i:                                  ; preds = %alloc.ok.256.i
  call fastcc void @archx_oom_fail()
  unreachable

sort.fill.body.263.i:                             ; preds = %alloc.ok.256.i, %overflow.ok.266.i.1
  %sort.fill.i.685.0159.i = phi i64 [ %t697.i.1, %overflow.ok.266.i.1 ], [ 0, %alloc.ok.256.i ]
  %t688.i = getelementptr inbounds i64, ptr %t673.i, i64 %sort.fill.i.685.0159.i
  %t689.i = load i64, ptr %t688.i, align 16
  %t690.i = call { i64, i1 } @llvm.ssub.with.overflow.i64(i64 0, i64 %t689.i)
  %t692.i = extractvalue { i64, i1 } %t690.i, 1
  br i1 %t692.i, label %overflow.neg.265.i, label %overflow.ok.266.i

overflow.neg.265.i:                               ; preds = %overflow.ok.266.i, %sort.fill.body.263.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.266.i:                                ; preds = %sort.fill.body.263.i
  %t691.i = extractvalue { i64, i1 } %t690.i, 0
  %t693.i = shl nuw nsw i64 %sort.fill.i.685.0159.i, 4
  %t694.i = getelementptr inbounds i8, ptr %t683.i, i64 %t693.i
  store i64 %t691.i, ptr %t694.i, align 16
  %t696.i = getelementptr inbounds i8, ptr %t694.i, i64 8
  store i64 %sort.fill.i.685.0159.i, ptr %t696.i, align 8
  %t697.i = or disjoint i64 %sort.fill.i.685.0159.i, 1
  %t688.i.1 = getelementptr inbounds i64, ptr %t673.i, i64 %t697.i
  %t689.i.1 = load i64, ptr %t688.i.1, align 8
  %t690.i.1 = call { i64, i1 } @llvm.ssub.with.overflow.i64(i64 0, i64 %t689.i.1)
  %t692.i.1 = extractvalue { i64, i1 } %t690.i.1, 1
  br i1 %t692.i.1, label %overflow.neg.265.i, label %overflow.ok.266.i.1

overflow.ok.266.i.1:                              ; preds = %overflow.ok.266.i
  %t691.i.1 = extractvalue { i64, i1 } %t690.i.1, 0
  %t693.i.1 = shl nuw nsw i64 %t697.i, 4
  %t694.i.1 = getelementptr inbounds i8, ptr %t683.i, i64 %t693.i.1
  store i64 %t691.i.1, ptr %t694.i.1, align 16
  %t696.i.1 = getelementptr inbounds i8, ptr %t694.i.1, i64 8
  store i64 %t697.i, ptr %t696.i.1, align 8
  %t697.i.1 = add nuw nsw i64 %sort.fill.i.685.0159.i, 2
  %exitcond208.not.i.1 = icmp eq i64 %t697.i.1, 2000
  br i1 %exitcond208.not.i.1, label %sort.fill.end.264.i, label %sort.fill.body.263.i

sort.fill.end.264.i:                              ; preds = %overflow.ok.266.i.1
  %t699.i = call noalias align 16 dereferenceable_or_null(32000) ptr @malloc(i64 32000)
  %t700.i = icmp eq ptr %t699.i, null
  br i1 %t700.i, label %alloc.oom.268.i, label %alloc.ok.267.i

alloc.oom.268.i:                                  ; preds = %sort.fill.end.264.i
  call fastcc void @archx_oom_fail()
  unreachable

alloc.ok.267.i:                                   ; preds = %sort.fill.end.264.i
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(32000) %t699.i, ptr noundef nonnull align 16 dereferenceable(32000) %t683.i, i64 32000, i1 false)
  br label %sort.ins.outer.body.270.i

sort.ins.outer.269.loopexit.i:                    ; preds = %sort.ins.place.278.i, %sort.ins.outer.body.270.i
  %t703.i = icmp slt i64 %sort.ins.run.701.0167.i, 1984
  br i1 %t703.i, label %sort.ins.outer.body.270.i, label %sort.pass.body.281.i

sort.ins.outer.body.270.i:                        ; preds = %sort.ins.outer.269.loopexit.i, %alloc.ok.267.i
  %sort.ins.run.701.0167.i = phi i64 [ 0, %alloc.ok.267.i ], [ %t706.i, %sort.ins.outer.269.loopexit.i ]
  %161 = call i64 @llvm.smin.i64(i64 %sort.ins.run.701.0167.i, i64 1984)
  %t706.i = add nsw i64 %161, 16
  %sort.ins.i.707.0164.i = add nsw i64 %sort.ins.run.701.0167.i, 1
  %t710165.i = icmp slt i64 %sort.ins.i.707.0164.i, %t706.i
  br i1 %t710165.i, label %sort.ins.body.273.i, label %sort.ins.outer.269.loopexit.i

sort.ins.body.273.i:                              ; preds = %sort.ins.outer.body.270.i, %sort.ins.place.278.i
  %sort.ins.i.707.0166.i = phi i64 [ %sort.ins.i.707.0.i, %sort.ins.place.278.i ], [ %sort.ins.i.707.0164.i, %sort.ins.outer.body.270.i ]
  %t711.i = shl nuw nsw i64 %sort.ins.i.707.0166.i, 4
  %t712.i = getelementptr inbounds i8, ptr %t699.i, i64 %t711.i
  %sort.tmp.419.sroa.0.0.copyload.i = load i64, ptr %t712.i, align 16
  %sort.tmp.419.sroa.12.0.t712.sroa_idx.i = getelementptr inbounds i8, ptr %t712.i, i64 8
  %sort.tmp.419.sroa.12.0.copyload.i = load i64, ptr %sort.tmp.419.sroa.12.0.t712.sroa_idx.i, align 8
  %t715.not160.i = icmp sgt i64 %sort.ins.i.707.0166.i, %sort.ins.run.701.0167.i
  br i1 %t715.not160.i, label %sort.ins.check.276.i, label %sort.ins.place.278.i

sort.ins.check.276.i:                             ; preds = %sort.ins.body.273.i, %sort.ins.shift.277.i
  %sort.ins.j.713.0161.i = phi i64 [ %t716.i, %sort.ins.shift.277.i ], [ %sort.ins.i.707.0166.i, %sort.ins.body.273.i ]
  %t716.i = add nsw i64 %sort.ins.j.713.0161.i, -1
  %t717.i = shl nuw nsw i64 %t716.i, 4
  %t718.i = getelementptr inbounds i8, ptr %t699.i, i64 %t717.i
  %t722.i = load i64, ptr %t718.i, align 16
  %t723.i = icmp slt i64 %sort.tmp.419.sroa.0.0.copyload.i, %t722.i
  %t724.i = icmp eq i64 %sort.tmp.419.sroa.0.0.copyload.i, %t722.i
  %t727.i = getelementptr inbounds i8, ptr %t718.i, i64 8
  %t728.i = load i64, ptr %t727.i, align 8
  %t729.i = icmp slt i64 %sort.tmp.419.sroa.12.0.copyload.i, %t728.i
  %t730.i = and i1 %t724.i, %t729.i
  %t731.i = or i1 %t723.i, %t730.i
  br i1 %t731.i, label %sort.ins.shift.277.i, label %sort.ins.place.278.loopexit.i

sort.ins.shift.277.i:                             ; preds = %sort.ins.check.276.i
  %t733.i = shl nuw nsw i64 %sort.ins.j.713.0161.i, 4
  %t734.i = getelementptr inbounds i8, ptr %t699.i, i64 %t733.i
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(16) %t734.i, ptr noundef nonnull align 16 dereferenceable(16) %t718.i, i64 16, i1 false)
  %t715.not.i = icmp sgt i64 %t716.i, %sort.ins.run.701.0167.i
  br i1 %t715.not.i, label %sort.ins.check.276.i, label %sort.ins.place.278.loopexit.i

sort.ins.place.278.loopexit.i:                    ; preds = %sort.ins.shift.277.i, %sort.ins.check.276.i
  %sort.ins.j.713.0.lcssa.ph.i = phi i64 [ %sort.ins.run.701.0167.i, %sort.ins.shift.277.i ], [ %sort.ins.j.713.0161.i, %sort.ins.check.276.i ]
  %.pre215.i = shl nuw nsw i64 %sort.ins.j.713.0.lcssa.ph.i, 4
  br label %sort.ins.place.278.i

sort.ins.place.278.i:                             ; preds = %sort.ins.place.278.loopexit.i, %sort.ins.body.273.i
  %t736.pre-phi.i = phi i64 [ %.pre215.i, %sort.ins.place.278.loopexit.i ], [ %t711.i, %sort.ins.body.273.i ]
  %t737.i = getelementptr inbounds i8, ptr %t699.i, i64 %t736.pre-phi.i
  store i64 %sort.tmp.419.sroa.0.0.copyload.i, ptr %t737.i, align 16
  %sort.tmp.419.sroa.12.0.t737.sroa_idx.i = getelementptr inbounds i8, ptr %t737.i, i64 8
  store i64 %sort.tmp.419.sroa.12.0.copyload.i, ptr %sort.tmp.419.sroa.12.0.t737.sroa_idx.i, align 8
  %sort.ins.i.707.0.i = add nsw i64 %sort.ins.i.707.0166.i, 1
  %exitcond209.not.i = icmp eq i64 %sort.ins.i.707.0.i, %t706.i
  br i1 %exitcond209.not.i, label %sort.ins.outer.269.loopexit.i, label %sort.ins.body.273.i

sort.pass.body.281.i:                             ; preds = %sort.ins.outer.269.loopexit.i, %sort.run.done.288.i
  %sort.flip.741.0170.i = phi i1 [ %t840.i, %sort.run.done.288.i ], [ true, %sort.ins.outer.269.loopexit.i ]
  %sort.width.740.0169.i = phi i64 [ %t838.i, %sort.run.done.288.i ], [ 16, %sort.ins.outer.269.loopexit.i ]
  %t745.i = select i1 %sort.flip.741.0170.i, ptr %t699.i, ptr %t683.i
  %t746.i = select i1 %sort.flip.741.0170.i, ptr %t683.i, ptr %t699.i
  %t838.i = shl nuw nsw i64 %sort.width.740.0169.i, 1
  br label %sort.run.body.286.i

sort.run.body.286.i:                              ; preds = %sort.run.next.287.i, %sort.pass.body.281.i
  %sort.lo.747.0168.i = phi i64 [ 0, %sort.pass.body.281.i ], [ %t839.i, %sort.run.next.287.i ]
  %t750.i = add nuw nsw i64 %sort.lo.747.0168.i, %sort.width.740.0169.i
  %t752.i = call i64 @llvm.smin.i64(i64 %t750.i, i64 2000)
  %t753.i = add nuw nsw i64 %t750.i, %sort.width.740.0169.i
  %t755.i = call i64 @llvm.smin.i64(i64 %t753.i, i64 2000)
  br label %sort.m.head.289.i

sort.m.head.289.i:                                ; preds = %sort.m.store.293.i, %sort.run.body.286.i
  %sort.m.i.756.0.i = phi i64 [ %sort.lo.747.0168.i, %sort.run.body.286.i ], [ %sort.m.i.756.1.i, %sort.m.store.293.i ]
  %sort.m.j.757.0.i = phi i64 [ %t752.i, %sort.run.body.286.i ], [ %sort.m.j.757.1.i, %sort.m.store.293.i ]
  %sort.m.k.758.0.i = phi i64 [ %sort.lo.747.0168.i, %sort.run.body.286.i ], [ %t822.i, %sort.m.store.293.i ]
  %t762.i = icmp uge i64 %sort.m.k.758.0.i, %t755.i
  %t763.i = icmp sge i64 %sort.m.i.756.0.i, %t752.i
  %t764.i = icmp sge i64 %sort.m.j.757.0.i, %t755.i
  %t765.i = or i1 %t763.i, %t762.i
  %t766.i = or i1 %t764.i, %t765.i
  br i1 %t766.i, label %sort.m.drain.294.i, label %sort.m.cmp.290.i

sort.m.cmp.290.i:                                 ; preds = %sort.m.head.289.i
  %t767.i = shl nuw nsw i64 %sort.m.i.756.0.i, 4
  %t768.i = getelementptr inbounds i8, ptr %t745.i, i64 %t767.i
  %t770.i = load i64, ptr %t768.i, align 16
  %t771.i = shl nuw nsw i64 %sort.m.j.757.0.i, 4
  %t772.i = getelementptr inbounds i8, ptr %t745.i, i64 %t771.i
  %t774.i = load i64, ptr %t772.i, align 16
  %t775.i = icmp slt i64 %t774.i, %t770.i
  %t776.i = icmp eq i64 %t774.i, %t770.i
  %t777.i = getelementptr inbounds i8, ptr %t772.i, i64 8
  %t778.i = load i64, ptr %t777.i, align 8
  %t779.i = getelementptr inbounds i8, ptr %t768.i, i64 8
  %t780.i = load i64, ptr %t779.i, align 8
  %t781.i = icmp slt i64 %t778.i, %t780.i
  %t782.i = and i1 %t776.i, %t781.i
  %t783.i = or i1 %t775.i, %t782.i
  %t791.i = shl nuw nsw i64 %sort.m.k.758.0.i, 4
  %t792.i = getelementptr inbounds i8, ptr %t746.i, i64 %t791.i
  br i1 %t783.i, label %sort.m.r.291.i, label %sort.m.l.292.i

sort.m.l.292.i:                                   ; preds = %sort.m.cmp.290.i
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(16) %t792.i, ptr noundef nonnull align 16 dereferenceable(16) %t768.i, i64 16, i1 false)
  %t788.i = add nsw i64 %sort.m.i.756.0.i, 1
  br label %sort.m.store.293.i

sort.m.r.291.i:                                   ; preds = %sort.m.cmp.290.i
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(16) %t792.i, ptr noundef nonnull align 16 dereferenceable(16) %t772.i, i64 16, i1 false)
  %t793.i = add nsw i64 %sort.m.j.757.0.i, 1
  br label %sort.m.store.293.i

sort.m.drain.294.i:                               ; preds = %sort.m.head.289.i
  %t796.not.i = or i1 %t763.i, %t764.i
  br i1 %t796.not.i, label %sort.m.end2.299.i, label %sort.m.cmp2.298.i

sort.m.cmp2.298.i:                                ; preds = %sort.m.drain.294.i
  %t799.i = shl nuw nsw i64 %sort.m.i.756.0.i, 4
  %t800.i = getelementptr inbounds i8, ptr %t745.i, i64 %t799.i
  %t802.i = load i64, ptr %t800.i, align 16
  %t803.i = shl nuw nsw i64 %sort.m.j.757.0.i, 4
  %t804.i = getelementptr inbounds i8, ptr %t745.i, i64 %t803.i
  %t806.i = load i64, ptr %t804.i, align 16
  %t807.i = icmp slt i64 %t806.i, %t802.i
  %t808.i = icmp eq i64 %t806.i, %t802.i
  %t809.i = getelementptr inbounds i8, ptr %t804.i, i64 8
  %t810.i = load i64, ptr %t809.i, align 8
  %t811.i = getelementptr inbounds i8, ptr %t800.i, i64 8
  %t812.i = load i64, ptr %t811.i, align 8
  %t813.i = icmp slt i64 %t810.i, %t812.i
  %t814.i = and i1 %t808.i, %t813.i
  %t815.i = or i1 %t807.i, %t814.i
  %t819.i = shl nuw nsw i64 %sort.m.k.758.0.i, 4
  %t820.i = getelementptr inbounds i8, ptr %t746.i, i64 %t819.i
  br i1 %t815.i, label %sort.m.r2.295.i, label %sort.m.l2.296.i

sort.m.l2.296.i:                                  ; preds = %sort.m.cmp2.298.i
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(16) %t820.i, ptr noundef nonnull align 16 dereferenceable(16) %t800.i, i64 16, i1 false)
  %t818.i = add nsw i64 %sort.m.i.756.0.i, 1
  br label %sort.m.store.293.i

sort.m.r2.295.i:                                  ; preds = %sort.m.cmp2.298.i
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(16) %t820.i, ptr noundef nonnull align 16 dereferenceable(16) %t804.i, i64 16, i1 false)
  %t821.i = add nsw i64 %sort.m.j.757.0.i, 1
  br label %sort.m.store.293.i

sort.m.store.293.i:                               ; preds = %sort.m.r2.295.i, %sort.m.l2.296.i, %sort.m.r.291.i, %sort.m.l.292.i
  %sort.m.i.756.1.i = phi i64 [ %sort.m.i.756.0.i, %sort.m.r2.295.i ], [ %t818.i, %sort.m.l2.296.i ], [ %sort.m.i.756.0.i, %sort.m.r.291.i ], [ %t788.i, %sort.m.l.292.i ]
  %sort.m.j.757.1.i = phi i64 [ %t821.i, %sort.m.r2.295.i ], [ %sort.m.j.757.0.i, %sort.m.l2.296.i ], [ %t793.i, %sort.m.r.291.i ], [ %sort.m.j.757.0.i, %sort.m.l.292.i ]
  %t822.i = add nuw nsw i64 %sort.m.k.758.0.i, 1
  br label %sort.m.head.289.i

sort.m.end2.299.i:                                ; preds = %sort.m.drain.294.i
  br i1 %t763.i, label %sort.m.tail.r.301.i, label %sort.cpy.303.i

sort.cpy.303.i:                                   ; preds = %sort.m.end2.299.i
  %t823.i = sub nsw i64 %t752.i, %sort.m.i.756.0.i
  br label %sort.run.next.287.sink.split.i

sort.m.tail.r.301.i:                              ; preds = %sort.m.end2.299.i
  %t836.not.i = icmp eq i64 %t755.i, %sort.m.j.757.0.i
  br i1 %t836.not.i, label %sort.run.next.287.i, label %sort.cpy.305.i

sort.cpy.305.i:                                   ; preds = %sort.m.tail.r.301.i
  %t830.i = sub nsw i64 %t755.i, %sort.m.j.757.0.i
  br label %sort.run.next.287.sink.split.i

sort.run.next.287.sink.split.i:                   ; preds = %sort.cpy.305.i, %sort.cpy.303.i
  %t830.sink.i = phi i64 [ %t830.i, %sort.cpy.305.i ], [ %t823.i, %sort.cpy.303.i ]
  %sort.m.j.757.0.sink.i = phi i64 [ %sort.m.j.757.0.i, %sort.cpy.305.i ], [ %sort.m.i.756.0.i, %sort.cpy.303.i ]
  %t835.i = shl nuw nsw i64 %t830.sink.i, 4
  %t833.i = shl nuw nsw i64 %sort.m.k.758.0.i, 4
  %t834.i = getelementptr inbounds i8, ptr %t746.i, i64 %t833.i
  %t831.i = shl nuw nsw i64 %sort.m.j.757.0.sink.i, 4
  %t832.i = getelementptr inbounds i8, ptr %t745.i, i64 %t831.i
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %t834.i, ptr nonnull align 16 %t832.i, i64 %t835.i, i1 false)
  br label %sort.run.next.287.i

sort.run.next.287.i:                              ; preds = %sort.run.next.287.sink.split.i, %sort.m.tail.r.301.i
  %t839.i = add nuw nsw i64 %sort.lo.747.0168.i, %t838.i
  %t749.i = icmp ult i64 %t839.i, 2000
  br i1 %t749.i, label %sort.run.body.286.i, label %sort.run.done.288.i

sort.run.done.288.i:                              ; preds = %sort.run.next.287.i
  %t840.i = xor i1 %sort.flip.741.0170.i, true
  %t743.i = icmp ult i64 %sort.width.740.0169.i, 1000
  br i1 %t743.i, label %sort.pass.body.281.i, label %sort.finish.284.i

sort.finish.284.i:                                ; preds = %sort.run.done.288.i
  call void @free(ptr %t699.i)
  %t844.i = call noalias align 16 dereferenceable_or_null(16000) ptr @malloc(i64 16000)
  %t845.i = icmp eq ptr %t844.i, null
  br i1 %t845.i, label %alloc.oom.308.i, label %alloc.ok.307.i

alloc.oom.308.i:                                  ; preds = %sort.finish.284.i
  call fastcc void @archx_oom_fail()
  unreachable

alloc.ok.307.i:                                   ; preds = %sort.finish.284.i
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(16000) %t844.i, ptr noundef nonnull align 16 dereferenceable(16000) %t673.i, i64 16000, i1 false)
  %invariant.gep.i = getelementptr inbounds i8, ptr %t683.i, i64 8
  br label %sort.gather.body.310.i

sort.gather.body.310.i:                           ; preds = %sort.gather.body.310.i, %alloc.ok.307.i
  %sort.gather.i.846.0171.i = phi i64 [ 0, %alloc.ok.307.i ], [ %t857.i.1, %sort.gather.body.310.i ]
  %t849.i = shl nuw nsw i64 %sort.gather.i.846.0171.i, 4
  %gep.i = getelementptr inbounds i8, ptr %invariant.gep.i, i64 %t849.i
  %t852.i = load i64, ptr %gep.i, align 8
  %t853.i = shl nuw nsw i64 %t852.i, 3
  %t854.i = getelementptr inbounds i8, ptr %t844.i, i64 %t853.i
  %t855.i = shl nuw nsw i64 %sort.gather.i.846.0171.i, 3
  %t856.i = getelementptr inbounds i8, ptr %t673.i, i64 %t855.i
  %162 = load i64, ptr %t854.i, align 8
  store i64 %162, ptr %t856.i, align 16
  %t857.i = or disjoint i64 %sort.gather.i.846.0171.i, 1
  %t849.i.1 = shl nuw nsw i64 %t857.i, 4
  %gep.i.1 = getelementptr inbounds i8, ptr %invariant.gep.i, i64 %t849.i.1
  %t852.i.1 = load i64, ptr %gep.i.1, align 8
  %t853.i.1 = shl nuw nsw i64 %t852.i.1, 3
  %t854.i.1 = getelementptr inbounds i8, ptr %t844.i, i64 %t853.i.1
  %t855.i.1 = shl nuw nsw i64 %t857.i, 3
  %t856.i.1 = getelementptr inbounds i8, ptr %t673.i, i64 %t855.i.1
  %163 = load i64, ptr %t854.i.1, align 8
  store i64 %163, ptr %t856.i.1, align 8
  %t857.i.1 = add nuw nsw i64 %sort.gather.i.846.0171.i, 2
  %exitcond210.not.i.1 = icmp eq i64 %t857.i.1, 2000
  br i1 %exitcond210.not.i.1, label %sort.gather.end.311.i, label %sort.gather.body.310.i

sort.gather.end.311.i:                            ; preds = %sort.gather.body.310.i
  call void @free(ptr nonnull %t844.i)
  call void @free(ptr nonnull %t683.i)
  %t866.i = call noalias align 16 dereferenceable_or_null(16000) ptr @malloc(i64 16000)
  %t867.i = icmp eq ptr %t866.i, null
  br i1 %t867.i, label %alloc.oom.315.i, label %alloc.ok.314.i

alloc.oom.315.i:                                  ; preds = %sort.gather.end.311.i
  call fastcc void @archx_oom_fail()
  unreachable

alloc.ok.314.i:                                   ; preds = %sort.gather.end.311.i
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(16000) %t866.i, ptr noundef nonnull align 16 dereferenceable(16000) %t359.i, i64 16000, i1 false)
  %t875.i = call noalias align 16 dereferenceable_or_null(16000) ptr @malloc(i64 16000)
  %t876.i = icmp eq ptr %t875.i, null
  br i1 %t876.i, label %alloc.oom.319.i, label %alloc.ok.318.i

alloc.oom.319.i:                                  ; preds = %alloc.ok.314.i
  call fastcc void @archx_oom_fail()
  unreachable

alloc.ok.318.i:                                   ; preds = %alloc.ok.314.i
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(16000) %t875.i, ptr noundef nonnull align 16 dereferenceable(16000) %t359.i, i64 16000, i1 false)
  br label %sort.ins.outer.body.321.i

sort.ins.outer.320.loopexit.i:                    ; preds = %sort.ins.place.329.i, %sort.ins.outer.body.321.i
  %t879.i = icmp slt i64 %sort.ins.run.877.0179.i, 1984
  br i1 %t879.i, label %sort.ins.outer.body.321.i, label %sort.pass.body.332.i

sort.ins.outer.body.321.i:                        ; preds = %sort.ins.outer.320.loopexit.i, %alloc.ok.318.i
  %sort.ins.run.877.0179.i = phi i64 [ 0, %alloc.ok.318.i ], [ %t882.i, %sort.ins.outer.320.loopexit.i ]
  %164 = call i64 @llvm.smin.i64(i64 %sort.ins.run.877.0179.i, i64 1984)
  %t882.i = add nsw i64 %164, 16
  %sort.ins.i.883.0176.i = add nsw i64 %sort.ins.run.877.0179.i, 1
  %t886177.i = icmp slt i64 %sort.ins.i.883.0176.i, %t882.i
  br i1 %t886177.i, label %sort.ins.body.324.i, label %sort.ins.outer.320.loopexit.i

sort.ins.body.324.i:                              ; preds = %sort.ins.outer.body.321.i, %sort.ins.place.329.i
  %sort.ins.i.883.0178.i = phi i64 [ %sort.ins.i.883.0.i, %sort.ins.place.329.i ], [ %sort.ins.i.883.0176.i, %sort.ins.outer.body.321.i ]
  %t887.i = shl nuw nsw i64 %sort.ins.i.883.0178.i, 3
  %t888.i = getelementptr inbounds i8, ptr %t875.i, i64 %t887.i
  %sort.tmp.419.sroa.0.0.copyload36.i = load i64, ptr %t888.i, align 8
  %t891.not172.i = icmp sgt i64 %sort.ins.i.883.0178.i, %sort.ins.run.877.0179.i
  br i1 %t891.not172.i, label %sort.ins.check.327.i, label %sort.ins.place.329.i

sort.ins.check.327.i:                             ; preds = %sort.ins.body.324.i, %sort.ins.shift.328.i
  %sort.ins.j.889.0173.i = phi i64 [ %t892.i, %sort.ins.shift.328.i ], [ %sort.ins.i.883.0178.i, %sort.ins.body.324.i ]
  %t892.i = add nsw i64 %sort.ins.j.889.0173.i, -1
  %t893.i = shl nuw nsw i64 %t892.i, 3
  %t894.i = getelementptr inbounds i8, ptr %t875.i, i64 %t893.i
  %t898.i = load i64, ptr %t894.i, align 8
  %t899.not.i = icmp slt i64 %sort.tmp.419.sroa.0.0.copyload36.i, %t898.i
  br i1 %t899.not.i, label %sort.ins.shift.328.i, label %sort.ins.place.329.loopexit.i

sort.ins.shift.328.i:                             ; preds = %sort.ins.check.327.i
  %t901.i = shl nuw nsw i64 %sort.ins.j.889.0173.i, 3
  %t902.i = getelementptr inbounds i8, ptr %t875.i, i64 %t901.i
  store i64 %t898.i, ptr %t902.i, align 8
  %t891.not.i = icmp sgt i64 %t892.i, %sort.ins.run.877.0179.i
  br i1 %t891.not.i, label %sort.ins.check.327.i, label %sort.ins.place.329.loopexit.i

sort.ins.place.329.loopexit.i:                    ; preds = %sort.ins.shift.328.i, %sort.ins.check.327.i
  %sort.ins.j.889.0.lcssa.ph.i = phi i64 [ %sort.ins.run.877.0179.i, %sort.ins.shift.328.i ], [ %sort.ins.j.889.0173.i, %sort.ins.check.327.i ]
  %.pre216.i = shl nuw nsw i64 %sort.ins.j.889.0.lcssa.ph.i, 3
  br label %sort.ins.place.329.i

sort.ins.place.329.i:                             ; preds = %sort.ins.place.329.loopexit.i, %sort.ins.body.324.i
  %t904.pre-phi.i = phi i64 [ %.pre216.i, %sort.ins.place.329.loopexit.i ], [ %t887.i, %sort.ins.body.324.i ]
  %t905.i = getelementptr inbounds i8, ptr %t875.i, i64 %t904.pre-phi.i
  store i64 %sort.tmp.419.sroa.0.0.copyload36.i, ptr %t905.i, align 8
  %sort.ins.i.883.0.i = add nsw i64 %sort.ins.i.883.0178.i, 1
  %exitcond211.not.i = icmp eq i64 %sort.ins.i.883.0.i, %t882.i
  br i1 %exitcond211.not.i, label %sort.ins.outer.320.loopexit.i, label %sort.ins.body.324.i

sort.pass.body.332.i:                             ; preds = %sort.ins.outer.320.loopexit.i, %sort.run.done.339.i
  %sort.flip.909.0182.i = phi i1 [ %t992.i, %sort.run.done.339.i ], [ true, %sort.ins.outer.320.loopexit.i ]
  %sort.width.908.0181.i = phi i64 [ %t990.i, %sort.run.done.339.i ], [ 16, %sort.ins.outer.320.loopexit.i ]
  %t913.i = select i1 %sort.flip.909.0182.i, ptr %t875.i, ptr %t866.i
  %t914.i = select i1 %sort.flip.909.0182.i, ptr %t866.i, ptr %t875.i
  %t990.i = shl nuw nsw i64 %sort.width.908.0181.i, 1
  br label %sort.run.body.337.i

sort.run.body.337.i:                              ; preds = %sort.run.next.338.i, %sort.pass.body.332.i
  %sort.lo.915.0180.i = phi i64 [ 0, %sort.pass.body.332.i ], [ %t991.i, %sort.run.next.338.i ]
  %t918.i = add nuw nsw i64 %sort.lo.915.0180.i, %sort.width.908.0181.i
  %t920.i = call i64 @llvm.smin.i64(i64 %t918.i, i64 2000)
  %t921.i = add nuw nsw i64 %t918.i, %sort.width.908.0181.i
  %t923.i = call i64 @llvm.smin.i64(i64 %t921.i, i64 2000)
  br label %sort.m.head.340.i

sort.m.head.340.i:                                ; preds = %sort.m.store.344.i, %sort.run.body.337.i
  %sort.m.i.924.0.i = phi i64 [ %sort.lo.915.0180.i, %sort.run.body.337.i ], [ %sort.m.i.924.1.i, %sort.m.store.344.i ]
  %sort.m.j.925.0.i = phi i64 [ %t920.i, %sort.run.body.337.i ], [ %sort.m.j.925.1.i, %sort.m.store.344.i ]
  %sort.m.k.926.0.i = phi i64 [ %sort.lo.915.0180.i, %sort.run.body.337.i ], [ %t974.i, %sort.m.store.344.i ]
  %t930.i = icmp uge i64 %sort.m.k.926.0.i, %t923.i
  %t931.i = icmp sge i64 %sort.m.i.924.0.i, %t920.i
  %t932.i = icmp sge i64 %sort.m.j.925.0.i, %t923.i
  %t933.i = or i1 %t931.i, %t930.i
  %t934.i = or i1 %t932.i, %t933.i
  br i1 %t934.i, label %sort.m.drain.345.i, label %sort.m.cmp.341.i

sort.m.cmp.341.i:                                 ; preds = %sort.m.head.340.i
  %t935.i = shl nuw nsw i64 %sort.m.i.924.0.i, 3
  %t936.i = getelementptr inbounds i8, ptr %t913.i, i64 %t935.i
  %t938.i = load i64, ptr %t936.i, align 8
  %t939.i = shl nuw nsw i64 %sort.m.j.925.0.i, 3
  %t940.i = getelementptr inbounds i8, ptr %t913.i, i64 %t939.i
  %t942.i = load i64, ptr %t940.i, align 8
  %t943.i = icmp slt i64 %t942.i, %t938.i
  %t951.i = shl nuw nsw i64 %sort.m.k.926.0.i, 3
  %t952.i = getelementptr inbounds i8, ptr %t914.i, i64 %t951.i
  br i1 %t943.i, label %sort.m.r.342.i, label %sort.m.l.343.i

sort.m.l.343.i:                                   ; preds = %sort.m.cmp.341.i
  store i64 %t938.i, ptr %t952.i, align 8
  %t948.i = add nsw i64 %sort.m.i.924.0.i, 1
  br label %sort.m.store.344.i

sort.m.r.342.i:                                   ; preds = %sort.m.cmp.341.i
  store i64 %t942.i, ptr %t952.i, align 8
  %t953.i = add nsw i64 %sort.m.j.925.0.i, 1
  br label %sort.m.store.344.i

sort.m.drain.345.i:                               ; preds = %sort.m.head.340.i
  %t956.not.i = or i1 %t931.i, %t932.i
  br i1 %t956.not.i, label %sort.m.end2.350.i, label %sort.m.cmp2.349.i

sort.m.cmp2.349.i:                                ; preds = %sort.m.drain.345.i
  %t959.i = shl nuw nsw i64 %sort.m.i.924.0.i, 3
  %t960.i = getelementptr inbounds i8, ptr %t913.i, i64 %t959.i
  %t962.i = load i64, ptr %t960.i, align 8
  %t963.i = shl nuw nsw i64 %sort.m.j.925.0.i, 3
  %t964.i = getelementptr inbounds i8, ptr %t913.i, i64 %t963.i
  %t966.i = load i64, ptr %t964.i, align 8
  %t967.i = icmp slt i64 %t966.i, %t962.i
  %t971.i = shl nuw nsw i64 %sort.m.k.926.0.i, 3
  %t972.i = getelementptr inbounds i8, ptr %t914.i, i64 %t971.i
  br i1 %t967.i, label %sort.m.r2.346.i, label %sort.m.l2.347.i

sort.m.l2.347.i:                                  ; preds = %sort.m.cmp2.349.i
  store i64 %t962.i, ptr %t972.i, align 8
  %t970.i = add nsw i64 %sort.m.i.924.0.i, 1
  br label %sort.m.store.344.i

sort.m.r2.346.i:                                  ; preds = %sort.m.cmp2.349.i
  store i64 %t966.i, ptr %t972.i, align 8
  %t973.i = add nsw i64 %sort.m.j.925.0.i, 1
  br label %sort.m.store.344.i

sort.m.store.344.i:                               ; preds = %sort.m.r2.346.i, %sort.m.l2.347.i, %sort.m.r.342.i, %sort.m.l.343.i
  %sort.m.i.924.1.i = phi i64 [ %sort.m.i.924.0.i, %sort.m.r2.346.i ], [ %t970.i, %sort.m.l2.347.i ], [ %sort.m.i.924.0.i, %sort.m.r.342.i ], [ %t948.i, %sort.m.l.343.i ]
  %sort.m.j.925.1.i = phi i64 [ %t973.i, %sort.m.r2.346.i ], [ %sort.m.j.925.0.i, %sort.m.l2.347.i ], [ %t953.i, %sort.m.r.342.i ], [ %sort.m.j.925.0.i, %sort.m.l.343.i ]
  %t974.i = add nuw nsw i64 %sort.m.k.926.0.i, 1
  br label %sort.m.head.340.i

sort.m.end2.350.i:                                ; preds = %sort.m.drain.345.i
  br i1 %t931.i, label %sort.m.tail.r.352.i, label %sort.cpy.354.i

sort.cpy.354.i:                                   ; preds = %sort.m.end2.350.i
  %t975.i = sub nsw i64 %t920.i, %sort.m.i.924.0.i
  br label %sort.run.next.338.sink.split.i

sort.m.tail.r.352.i:                              ; preds = %sort.m.end2.350.i
  %t988.not.i = icmp eq i64 %t923.i, %sort.m.j.925.0.i
  br i1 %t988.not.i, label %sort.run.next.338.i, label %sort.cpy.356.i

sort.cpy.356.i:                                   ; preds = %sort.m.tail.r.352.i
  %t982.i = sub nsw i64 %t923.i, %sort.m.j.925.0.i
  br label %sort.run.next.338.sink.split.i

sort.run.next.338.sink.split.i:                   ; preds = %sort.cpy.356.i, %sort.cpy.354.i
  %t982.sink.i = phi i64 [ %t982.i, %sort.cpy.356.i ], [ %t975.i, %sort.cpy.354.i ]
  %sort.m.j.925.0.sink.i = phi i64 [ %sort.m.j.925.0.i, %sort.cpy.356.i ], [ %sort.m.i.924.0.i, %sort.cpy.354.i ]
  %t987.i = shl nuw nsw i64 %t982.sink.i, 3
  %t985.i = shl nuw nsw i64 %sort.m.k.926.0.i, 3
  %t986.i = getelementptr inbounds i8, ptr %t914.i, i64 %t985.i
  %t983.i = shl nuw nsw i64 %sort.m.j.925.0.sink.i, 3
  %t984.i = getelementptr inbounds i8, ptr %t913.i, i64 %t983.i
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 8 %t986.i, ptr nonnull align 8 %t984.i, i64 %t987.i, i1 false)
  br label %sort.run.next.338.i

sort.run.next.338.i:                              ; preds = %sort.run.next.338.sink.split.i, %sort.m.tail.r.352.i
  %t991.i = add nuw nsw i64 %sort.lo.915.0180.i, %t990.i
  %t917.i = icmp ult i64 %t991.i, 2000
  br i1 %t917.i, label %sort.run.body.337.i, label %sort.run.done.339.i

sort.run.done.339.i:                              ; preds = %sort.run.next.338.i
  %t992.i = xor i1 %sort.flip.909.0182.i, true
  %t911.i = icmp ult i64 %sort.width.908.0181.i, 1000
  br i1 %t911.i, label %sort.pass.body.332.i, label %sort.finish.335.i

sort.finish.335.i:                                ; preds = %sort.run.done.339.i
  call void @free(ptr %t875.i)
  br label %for.fast.body.359.i

for.fast.body.359.i:                              ; preds = %overflow.ok.372.i, %sort.finish.335.i
  %for.i.996.0184.i = phi i64 [ 0, %sort.finish.335.i ], [ %t1041.i, %overflow.ok.372.i ]
  %var.acc.23.7183.i = phi i64 [ %var.acc.23.6.i, %sort.finish.335.i ], [ %t1038.i, %overflow.ok.372.i ]
  %t1014.i = getelementptr inbounds i64, ptr %t398.i, i64 %for.i.996.0184.i
  %t1015.i = load i64, ptr %t1014.i, align 8
  %t1018.i = getelementptr inbounds i64, ptr %t536.i, i64 %for.i.996.0184.i
  %t1019.i = load i64, ptr %t1018.i, align 8
  %t1020.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t1015.i, i64 %t1019.i)
  %t1022.i = extractvalue { i64, i1 } %t1020.i, 1
  br i1 %t1022.i, label %overflow.add.365.i, label %overflow.ok.366.i

overflow.add.365.i:                               ; preds = %for.fast.body.359.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.366.i:                                ; preds = %for.fast.body.359.i
  %t1021.i = extractvalue { i64, i1 } %t1020.i, 0
  %t1025.i = getelementptr inbounds i64, ptr %t673.i, i64 %for.i.996.0184.i
  %t1026.i = load i64, ptr %t1025.i, align 8
  %t1027.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t1021.i, i64 %t1026.i)
  %t1029.i = extractvalue { i64, i1 } %t1027.i, 1
  br i1 %t1029.i, label %overflow.add.367.i, label %overflow.ok.368.i

overflow.add.367.i:                               ; preds = %overflow.ok.366.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.368.i:                                ; preds = %overflow.ok.366.i
  %t1028.i = extractvalue { i64, i1 } %t1027.i, 0
  %t1032.i = getelementptr inbounds i64, ptr %t866.i, i64 %for.i.996.0184.i
  %t1033.i = load i64, ptr %t1032.i, align 8
  %t1034.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t1028.i, i64 %t1033.i)
  %t1036.i = extractvalue { i64, i1 } %t1034.i, 1
  br i1 %t1036.i, label %overflow.add.369.i, label %overflow.ok.370.i

overflow.add.369.i:                               ; preds = %overflow.ok.368.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.370.i:                                ; preds = %overflow.ok.368.i
  %t1035.i = extractvalue { i64, i1 } %t1034.i, 0
  %t1037.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.acc.23.7183.i, i64 %t1035.i)
  %t1039.i = extractvalue { i64, i1 } %t1037.i, 1
  br i1 %t1039.i, label %overflow.add.371.i, label %overflow.ok.372.i

overflow.add.371.i:                               ; preds = %overflow.ok.370.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.372.i:                                ; preds = %overflow.ok.370.i
  %t1038.i = extractvalue { i64, i1 } %t1037.i, 0
  %t1041.i = add nuw nsw i64 %for.i.996.0184.i, 1
  %exitcond212.not.i = icmp eq i64 %t1041.i, 8
  br i1 %exitcond212.not.i, label %mod.ok.394.i, label %for.fast.body.359.i

mod.ok.394.i:                                     ; preds = %overflow.ok.372.i, %overflow.ok.396.i
  %foreach.idx.1097.0186.i = phi i64 [ %t1122.i, %overflow.ok.396.i ], [ 0, %overflow.ok.372.i ]
  %var.acc.23.10185.i = phi i64 [ %t1119.i, %overflow.ok.396.i ], [ %t1038.i, %overflow.ok.372.i ]
  %t1101.i = getelementptr inbounds i64, ptr %t673.i, i64 %foreach.idx.1097.0186.i
  %t1102.i = load i64, ptr %t1101.i, align 8
  %t1110.i = srem i64 %t1102.i, 7
  %t1112.i = icmp slt i64 %t1110.i, 0
  %t1116.i = select i1 %t1112.i, i64 7, i64 0
  %t1117.i = add nsw i64 %t1116.i, %t1110.i
  %t1118.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.acc.23.10185.i, i64 %t1117.i)
  %t1120.i = extractvalue { i64, i1 } %t1118.i, 1
  br i1 %t1120.i, label %overflow.add.395.i, label %overflow.ok.396.i

overflow.add.395.i:                               ; preds = %mod.ok.394.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.396.i:                                ; preds = %mod.ok.394.i
  %t1119.i = extractvalue { i64, i1 } %t1118.i, 0
  %t1122.i = add nuw nsw i64 %foreach.idx.1097.0186.i, 1
  %exitcond213.not.i = icmp eq i64 %t1122.i, 2000
  br i1 %exitcond213.not.i, label %archx_fn_15_full_tour_speed_13_pipeline_tour.exit, label %mod.ok.394.i

archx_fn_15_full_tour_speed_13_pipeline_tour.exit: ; preds = %overflow.ok.396.i
  call void @free(ptr %t3.i)
  call void @free(ptr %t303.i)
  call void @free(ptr %t312.i1247)
  call void @free(ptr %t359.i)
  call void @free(ptr %t398.i)
  call void @free(ptr %t536.i)
  call void @free(ptr nonnull %t673.i)
  call void @free(ptr %t866.i)
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i1266)
  %n32.i1267 = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i1266, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 %t136.i)
  %len.i1268 = sext i32 %n32.i1267 to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i1265)
  %z.i.i1269 = icmp slt i32 %n32.i1267, 1
  br i1 %z.i.i1269, label %archx_str_from_int.exit1293, label %chk_sso.i.i1270

oom.i.i1285:                                      ; preds = %alloc_heap.i.i1272
  call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i1270:                                  ; preds = %archx_fn_15_full_tour_speed_13_pipeline_tour.exit
  %short.i.i1271 = icmp ult i32 %n32.i1267, 13
  br i1 %short.i.i1271, label %pack_sso.i.i1286, label %alloc_heap.i.i1272

pack_sso.i.i1286:                                 ; preds = %chk_sso.i.i1270
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i1265, i8 0, i64 16, i1 false)
  store i32 %n32.i1267, ptr %sso.i.i1265, align 8
  %sso.i.i1265.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i1265, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i1265.4.sroa_idx, ptr nonnull align 8 %buf.i1266, i64 %len.i1268, i1 false)
  %sso.i.i1265.0.sso.i.i1265.0.sso.i.i1265.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1288 = load i64, ptr %sso.i.i1265, align 8
  %sso.i.i1265.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i1265, i64 8
  %sso.i.i1265.8.sso.i.i1265.8.sso.i.i1265.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i1290 = load i64, ptr %sso.i.i1265.8.sroa_idx, align 8
  %ss0.i.i1291 = insertvalue %ArchxStr poison, i64 %sso.i.i1265.0.sso.i.i1265.0.sso.i.i1265.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1288, 0
  %ss1.i.i1292 = insertvalue %ArchxStr %ss0.i.i1291, i64 %sso.i.i1265.8.sso.i.i1265.8.sso.i.i1265.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i1290, 1
  br label %archx_str_from_int.exit1293

alloc_heap.i.i1272:                               ; preds = %chk_sso.i.i1270
  %hp.i.i1273 = call noalias align 16 ptr @malloc(i64 %len.i1268)
  %hnull.i.i1274 = icmp eq ptr %hp.i.i1273, null
  br i1 %hnull.i.i1274, label %oom.i.i1285, label %copy_long.i.i1275

copy_long.i.i1275:                                ; preds = %alloc_heap.i.i1272
  %hp_i.i.i1276 = ptrtoint ptr %hp.i.i1273 to i64
  %htagged.i.i1277 = or disjoint i64 %hp_i.i.i1276, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i1273, ptr nonnull align 8 %buf.i1266, i64 %len.i1268, i1 false)
  %pref32.i.i1278 = load i32, ptr %hp.i.i1273, align 16
  %pref64.i.i1279 = zext i32 %pref32.i.i1278 to i64
  %pref_sh.i.i1280 = shl nuw i64 %pref64.i.i1279, 32
  %w0_out.i.i1281 = or disjoint i64 %pref_sh.i.i1280, %len.i1268
  %ls0.i.i1282 = insertvalue %ArchxStr poison, i64 %w0_out.i.i1281, 0
  %ls1.i.i1283 = insertvalue %ArchxStr %ls0.i.i1282, i64 %htagged.i.i1277, 1
  br label %archx_str_from_int.exit1293

archx_str_from_int.exit1293:                      ; preds = %archx_fn_15_full_tour_speed_13_pipeline_tour.exit, %pack_sso.i.i1286, %copy_long.i.i1275
  %common.ret.op.i.i1284 = phi %ArchxStr [ %ss1.i.i1292, %pack_sso.i.i1286 ], [ %ls1.i.i1283, %copy_long.i.i1275 ], [ zeroinitializer, %archx_fn_15_full_tour_speed_13_pipeline_tour.exit ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i1265)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %buf.i1266)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i291)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %out_sso.i292.sroa.6)
  %bw0.i293 = extractvalue %ArchxStr %common.ret.op.i.i1284, 0
  %bw1.i294 = extractvalue %ArchxStr %common.ret.op.i.i1284, 1
  %blen.i295 = and i64 %bw0.i293, 4294967295
  %bz.i296 = icmp eq i64 %blen.i295, 0
  br i1 %bz.i296, label %archx_str_concat.exit339, label %calc_tot.i297

calc_tot.i297:                                    ; preds = %archx_str_from_int.exit1293
  %tot.i298 = add nuw nsw i64 %blen.i295, 4
  %too_big.i299 = icmp ugt i64 %blen.i295, 2147483643
  br i1 %too_big.i299, label %oom.i323, label %mat_a.i300

oom.i323:                                         ; preds = %alloc_heap.i309, %calc_tot.i297
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i300:                                       ; preds = %calc_tot.i297
  %bshort.i302 = icmp ult i64 %blen.i295, 13
  br i1 %bshort.i302, label %build.i306, label %build.i306.thread

build.i306.thread:                                ; preds = %mat_a.i300
  %braw.i304 = and i64 %bw1.i294, -4
  %blptr.i305 = inttoptr i64 %braw.i304 to ptr
  br label %alloc_heap.i309

build.i306:                                       ; preds = %mat_a.i300
  %bp4.i334 = lshr i64 %bw0.i293, 32
  %bp4_32.i335 = trunc i64 %bp4.i334 to i32
  store i32 %bp4_32.i335, ptr %btmp.i291, align 4
  %btmp4.i336 = getelementptr inbounds i8, ptr %btmp.i291, i64 4
  store i64 %bw1.i294, ptr %btmp4.i336, align 4
  %fits_sso.i308 = icmp ult i64 %blen.i295, 9
  br i1 %fits_sso.i308, label %build_sso.i324, label %alloc_heap.i309

build_sso.i324:                                   ; preds = %build.i306
  store i64 0, ptr %out_sso.i292.sroa.6, align 8
  %out_sso.i292.sroa.0.4.insert.insert = or disjoint i64 %tot.i298, 4426309951417221120
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 8 %out_sso.i292.sroa.6, ptr nonnull align 4 %btmp.i291, i64 %blen.i295, i1 false)
  %out_sso.i292.sroa.6.0.out_sso.i292.sroa.6.0.out_sso.i292.sroa.6.0.out_sso.i292.sroa.6.8.rw1.i330 = load i64, ptr %out_sso.i292.sroa.6, align 8
  %rs0.i331 = insertvalue %ArchxStr poison, i64 %out_sso.i292.sroa.0.4.insert.insert, 0
  %rs1.i332 = insertvalue %ArchxStr %rs0.i331, i64 %out_sso.i292.sroa.6.0.out_sso.i292.sroa.6.0.out_sso.i292.sroa.6.0.out_sso.i292.sroa.6.8.rw1.i330, 1
  br label %archx_str_concat.exit339

alloc_heap.i309:                                  ; preds = %build.i306.thread, %build.i306
  %bptr.i3071984 = phi ptr [ %blptr.i305, %build.i306.thread ], [ %btmp.i291, %build.i306 ]
  %hp.i310 = call noalias align 16 ptr @malloc(i64 %tot.i298)
  %hnull.i311 = icmp eq ptr %hp.i310, null
  br i1 %hnull.i311, label %oom.i323, label %copy_long.i312

copy_long.i312:                                   ; preds = %alloc_heap.i309
  %hp_i.i313 = ptrtoint ptr %hp.i310 to i64
  %htagged.i314 = or disjoint i64 %hp_i.i313, 1
  store i32 1030580595, ptr %hp.i310, align 16
  %dst_b.i315 = getelementptr inbounds i8, ptr %hp.i310, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %dst_b.i315, ptr nonnull align 1 %bptr.i3071984, i64 %blen.i295, i1 false)
  %w0_out.i319 = or disjoint i64 %tot.i298, 4426309951417221120
  %ls0.i320 = insertvalue %ArchxStr poison, i64 %w0_out.i319, 0
  %ls1.i321 = insertvalue %ArchxStr %ls0.i320, i64 %htagged.i314, 1
  br label %archx_str_concat.exit339

archx_str_concat.exit339:                         ; preds = %archx_str_from_int.exit1293, %build_sso.i324, %copy_long.i312
  %common.ret.op.i322 = phi %ArchxStr [ %rs1.i332, %build_sso.i324 ], [ %ls1.i321, %copy_long.i312 ], [ { i64 4426309951417221124, i64 0 }, %archx_str_from_int.exit1293 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i291)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %out_sso.i292.sroa.6)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %tmp.i)
  %w0.i1295 = extractvalue %ArchxStr %common.ret.op.i322, 0
  %w1.i1296 = extractvalue %ArchxStr %common.ret.op.i322, 1
  %len.i1297 = and i64 %w0.i1295, 4294967295
  %short.i = icmp ult i64 %len.i1297, 13
  br i1 %short.i, label %emit.i, label %emit.thread.i

emit.thread.i:                                    ; preds = %archx_str_concat.exit339
  %raw.i1298 = and i64 %w1.i1296, -4
  %lptr.i = inttoptr i64 %raw.i1298 to ptr
  br label %chk_nul.i

emit.i:                                           ; preds = %archx_str_concat.exit339
  %p4.i = lshr i64 %w0.i1295, 32
  %p4_32.i = trunc i64 %p4.i to i32
  store i32 %p4_32.i, ptr %tmp.i, align 4
  %tmp4.i = getelementptr inbounds i8, ptr %tmp.i, i64 4
  store i64 %w1.i1296, ptr %tmp4.i, align 4
  %pos.not.i = icmp eq i64 %len.i1297, 0
  br i1 %pos.not.i, label %do_nl.i, label %chk_nul.i

chk_nul.i:                                        ; preds = %emit.i, %emit.thread.i
  %data3.i = phi ptr [ %lptr.i, %emit.thread.i ], [ %tmp.i, %emit.i ]
  %nul.i = call ptr @memchr(ptr nonnull %data3.i, i32 0, i64 %len.i1297)
  %has_nul.not.i = icmp eq ptr %nul.i, null
  br i1 %has_nul.not.i, label %fast_printf.i, label %byte_loop.i

fast_printf.i:                                    ; preds = %chk_nul.i
  %len32.i = trunc i64 %w0.i1295 to i32
  %np.i = call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.pstr.nl, i32 %len32.i, ptr nonnull %data3.i)
  br label %archx_str_print.exit

byte_loop.i:                                      ; preds = %chk_nul.i, %byte_loop.i
  %bi.i = phi i64 [ %bnext.i, %byte_loop.i ], [ 0, %chk_nul.i ]
  %bp.i = getelementptr inbounds i8, ptr %data3.i, i64 %bi.i
  %ch8.i = load i8, ptr %bp.i, align 1
  %ch32.i = zext i8 %ch8.i to i32
  %pc.i = call i32 @putchar(i32 %ch32.i)
  %bnext.i = add nuw nsw i64 %bi.i, 1
  %exitcond.not.i1299 = icmp eq i64 %bnext.i, %len.i1297
  br i1 %exitcond.not.i1299, label %do_nl.i, label %byte_loop.i

do_nl.i:                                          ; preds = %byte_loop.i, %emit.i
  %nc.i = call i32 @putchar(i32 10)
  br label %archx_str_print.exit

archx_str_print.exit:                             ; preds = %fast_printf.i, %do_nl.i
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %tmp.i)
  %tag.i22 = and i64 %w1.i1296, 1
  %owned.not.i23 = icmp eq i64 %tag.i22, 0
  %or.cond1878 = select i1 %short.i, i1 true, i1 %owned.not.i23
  br i1 %or.cond1878, label %archx_str_drop.exit27, label %do_free.i24

do_free.i24:                                      ; preds = %archx_str_print.exit
  %raw.i25 = and i64 %w1.i1296, -2
  %ptr.i26 = inttoptr i64 %raw.i25 to ptr
  call void @free(ptr %ptr.i26)
  br label %archx_str_drop.exit27

archx_str_drop.exit27:                            ; preds = %archx_str_print.exit, %do_free.i24
  %long.i30 = icmp ult i64 %blen.i295, 13
  %tag.i33 = and i64 %bw1.i294, 1
  %owned.not.i34 = icmp eq i64 %tag.i33, 0
  %or.cond1879 = select i1 %long.i30, i1 true, i1 %owned.not.i34
  br i1 %or.cond1879, label %archx_str_drop.exit38, label %do_free.i35

do_free.i35:                                      ; preds = %archx_str_drop.exit27
  %raw.i36 = and i64 %bw1.i294, -2
  %ptr.i37 = inttoptr i64 %raw.i36 to ptr
  call void @free(ptr %ptr.i37)
  br label %archx_str_drop.exit38

archx_str_drop.exit38:                            ; preds = %archx_str_drop.exit27, %do_free.i35
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i1301)
  %n32.i1302 = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i1301, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 %t431.i)
  %len.i1303 = sext i32 %n32.i1302 to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i1300)
  %z.i.i1304 = icmp slt i32 %n32.i1302, 1
  br i1 %z.i.i1304, label %archx_str_from_int.exit1328, label %chk_sso.i.i1305

oom.i.i1320:                                      ; preds = %alloc_heap.i.i1307
  call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i1305:                                  ; preds = %archx_str_drop.exit38
  %short.i.i1306 = icmp ult i32 %n32.i1302, 13
  br i1 %short.i.i1306, label %pack_sso.i.i1321, label %alloc_heap.i.i1307

pack_sso.i.i1321:                                 ; preds = %chk_sso.i.i1305
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i1300, i8 0, i64 16, i1 false)
  store i32 %n32.i1302, ptr %sso.i.i1300, align 8
  %sso.i.i1300.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i1300, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i1300.4.sroa_idx, ptr nonnull align 8 %buf.i1301, i64 %len.i1303, i1 false)
  %sso.i.i1300.0.sso.i.i1300.0.sso.i.i1300.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1323 = load i64, ptr %sso.i.i1300, align 8
  %sso.i.i1300.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i1300, i64 8
  %sso.i.i1300.8.sso.i.i1300.8.sso.i.i1300.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i1325 = load i64, ptr %sso.i.i1300.8.sroa_idx, align 8
  %ss0.i.i1326 = insertvalue %ArchxStr poison, i64 %sso.i.i1300.0.sso.i.i1300.0.sso.i.i1300.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1323, 0
  %ss1.i.i1327 = insertvalue %ArchxStr %ss0.i.i1326, i64 %sso.i.i1300.8.sso.i.i1300.8.sso.i.i1300.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i1325, 1
  br label %archx_str_from_int.exit1328

alloc_heap.i.i1307:                               ; preds = %chk_sso.i.i1305
  %hp.i.i1308 = call noalias align 16 ptr @malloc(i64 %len.i1303)
  %hnull.i.i1309 = icmp eq ptr %hp.i.i1308, null
  br i1 %hnull.i.i1309, label %oom.i.i1320, label %copy_long.i.i1310

copy_long.i.i1310:                                ; preds = %alloc_heap.i.i1307
  %hp_i.i.i1311 = ptrtoint ptr %hp.i.i1308 to i64
  %htagged.i.i1312 = or disjoint i64 %hp_i.i.i1311, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i1308, ptr nonnull align 8 %buf.i1301, i64 %len.i1303, i1 false)
  %pref32.i.i1313 = load i32, ptr %hp.i.i1308, align 16
  %pref64.i.i1314 = zext i32 %pref32.i.i1313 to i64
  %pref_sh.i.i1315 = shl nuw i64 %pref64.i.i1314, 32
  %w0_out.i.i1316 = or disjoint i64 %pref_sh.i.i1315, %len.i1303
  %ls0.i.i1317 = insertvalue %ArchxStr poison, i64 %w0_out.i.i1316, 0
  %ls1.i.i1318 = insertvalue %ArchxStr %ls0.i.i1317, i64 %htagged.i.i1312, 1
  br label %archx_str_from_int.exit1328

archx_str_from_int.exit1328:                      ; preds = %archx_str_drop.exit38, %pack_sso.i.i1321, %copy_long.i.i1310
  %common.ret.op.i.i1319 = phi %ArchxStr [ %ss1.i.i1327, %pack_sso.i.i1321 ], [ %ls1.i.i1318, %copy_long.i.i1310 ], [ zeroinitializer, %archx_str_drop.exit38 ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i1300)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %buf.i1301)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i341)
  %bw0.i343 = extractvalue %ArchxStr %common.ret.op.i.i1319, 0
  %bw1.i344 = extractvalue %ArchxStr %common.ret.op.i.i1319, 1
  %blen.i345 = and i64 %bw0.i343, 4294967295
  %bz.i346 = icmp eq i64 %blen.i345, 0
  br i1 %bz.i346, label %archx_str_concat.exit389, label %calc_tot.i347

calc_tot.i347:                                    ; preds = %archx_str_from_int.exit1328
  %tot.i348 = add nuw nsw i64 %blen.i345, 11
  %too_big.i349 = icmp ugt i64 %blen.i345, 2147483636
  br i1 %too_big.i349, label %oom.i373, label %mat_a.i350

oom.i373:                                         ; preds = %alloc_heap.i359, %calc_tot.i347
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i350:                                       ; preds = %calc_tot.i347
  %bshort.i352 = icmp ult i64 %blen.i345, 13
  br i1 %bshort.i352, label %build.i356, label %build.i356.thread

build.i356.thread:                                ; preds = %mat_a.i350
  %braw.i354 = and i64 %bw1.i344, -4
  %blptr.i355 = inttoptr i64 %braw.i354 to ptr
  br label %alloc_heap.i359

build.i356:                                       ; preds = %mat_a.i350
  %bp4.i384 = lshr i64 %bw0.i343, 32
  %bp4_32.i385 = trunc i64 %bp4.i384 to i32
  store i32 %bp4_32.i385, ptr %btmp.i341, align 4
  %btmp4.i386 = getelementptr inbounds i8, ptr %btmp.i341, i64 4
  store i64 %bw1.i344, ptr %btmp4.i386, align 4
  %fits_sso.i358 = icmp eq i64 %blen.i345, 1
  br i1 %fits_sso.i358, label %build_sso.i374, label %alloc_heap.i359

build_sso.i374:                                   ; preds = %build.i356
  %165 = load i8, ptr %btmp.i341, align 4
  %out_sso.i342.sroa.6.sroa.5.0.insert.ext = zext i8 %165 to i64
  %out_sso.i342.sroa.6.sroa.5.0.insert.shift = shl nuw i64 %out_sso.i342.sroa.6.sroa.5.0.insert.ext, 56
  %out_sso.i342.sroa.6.sroa.0.0.insert.insert = or disjoint i64 %out_sso.i342.sroa.6.sroa.5.0.insert.shift, 17281451224232799
  %rs1.i382 = insertvalue %ArchxStr { i64 8386662809311641612, i64 poison }, i64 %out_sso.i342.sroa.6.sroa.0.0.insert.insert, 1
  br label %archx_str_concat.exit389

alloc_heap.i359:                                  ; preds = %build.i356.thread, %build.i356
  %bptr.i3571987 = phi ptr [ %blptr.i355, %build.i356.thread ], [ %btmp.i341, %build.i356 ]
  %hp.i360 = call noalias align 16 ptr @malloc(i64 %tot.i348)
  %hnull.i361 = icmp eq ptr %hp.i360, null
  br i1 %hnull.i361, label %oom.i373, label %copy_long.i362

copy_long.i362:                                   ; preds = %alloc_heap.i359
  %hp_i.i363 = ptrtoint ptr %hp.i360 to i64
  %htagged.i364 = or disjoint i64 %hp_i.i363, 1
  store i32 1952672100, ptr %hp.i360, align 16
  %atmp.i340.sroa.5.0.hp.i360.sroa_idx = getelementptr inbounds i8, ptr %hp.i360, i64 4
  store i56 17281451224232799, ptr %atmp.i340.sroa.5.0.hp.i360.sroa_idx, align 4
  %dst_b.i365 = getelementptr inbounds i8, ptr %hp.i360, i64 11
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst_b.i365, ptr nonnull align 1 %bptr.i3571987, i64 %blen.i345, i1 false)
  %w0_out.i369 = or disjoint i64 %tot.i348, 8386662809311641600
  %ls0.i370 = insertvalue %ArchxStr poison, i64 %w0_out.i369, 0
  %ls1.i371 = insertvalue %ArchxStr %ls0.i370, i64 %htagged.i364, 1
  br label %archx_str_concat.exit389

archx_str_concat.exit389:                         ; preds = %archx_str_from_int.exit1328, %build_sso.i374, %copy_long.i362
  %common.ret.op.i372 = phi %ArchxStr [ %rs1.i382, %build_sso.i374 ], [ %ls1.i371, %copy_long.i362 ], [ { i64 8386662809311641611, i64 17281451224232799 }, %archx_str_from_int.exit1328 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i341)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i390)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i392)
  %aw0.i = extractvalue %ArchxStr %common.ret.op.i372, 0
  %aw1.i = extractvalue %ArchxStr %common.ret.op.i372, 1
  %alen.i = and i64 %aw0.i, 4294967295
  %az.i = icmp eq i64 %alen.i, 0
  br i1 %az.i, label %archx_str_concat.exit427, label %chk_bz.i

chk_bz.i:                                         ; preds = %archx_str_concat.exit389
  %tot.i394 = add nuw nsw i64 %alen.i, 1
  %too_big.i395 = icmp ugt i64 %alen.i, 2147483646
  br i1 %too_big.i395, label %oom.i416, label %mat_a.i396

oom.i416:                                         ; preds = %alloc_heap.i402, %chk_bz.i
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i396:                                       ; preds = %chk_bz.i
  %ashort.i = icmp ult i64 %alen.i, 13
  br i1 %ashort.i, label %mat_b.i, label %mat_b.i.thread

mat_b.i.thread:                                   ; preds = %mat_a.i396
  %araw.i = and i64 %aw1.i, -4
  %alptr.i = inttoptr i64 %araw.i to ptr
  br label %alloc_heap.i402

mat_b.i:                                          ; preds = %mat_a.i396
  %ap4.i = lshr i64 %aw0.i, 32
  %ap4_32.i = trunc i64 %ap4.i to i32
  store i32 %ap4_32.i, ptr %atmp.i390, align 4
  %atmp4.i426 = getelementptr inbounds i8, ptr %atmp.i390, i64 4
  store i64 %aw1.i, ptr %atmp4.i426, align 4
  %fits_sso.i401.not = icmp eq i64 %alen.i, 12
  br i1 %fits_sso.i401.not, label %alloc_heap.i402, label %build_sso.i417

build_sso.i417:                                   ; preds = %mat_b.i
  %out_sso8.i418 = getelementptr inbounds i8, ptr %out_sso.i392, i64 8
  %tot32.i419 = trunc i64 %tot.i394 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i392, i8 0, i64 16, i1 false)
  store i32 %tot32.i419, ptr %out_sso.i392, align 8
  %sso_dst_a.i420 = getelementptr inbounds i8, ptr %out_sso.i392, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i420, ptr nonnull align 4 %atmp.i390, i64 %alen.i, i1 false)
  %sso_dst_b.i421 = getelementptr inbounds i8, ptr %sso_dst_a.i420, i64 %alen.i
  store i8 44, ptr %sso_dst_b.i421, align 1
  %rw0.i422 = load i64, ptr %out_sso.i392, align 8
  %rw1.i423 = load i64, ptr %out_sso8.i418, align 8
  %rs0.i424 = insertvalue %ArchxStr poison, i64 %rw0.i422, 0
  %rs1.i425 = insertvalue %ArchxStr %rs0.i424, i64 %rw1.i423, 1
  br label %archx_str_concat.exit427

alloc_heap.i402:                                  ; preds = %mat_b.i.thread, %mat_b.i
  %aptr.i1864 = phi ptr [ %alptr.i, %mat_b.i.thread ], [ %atmp.i390, %mat_b.i ]
  %hp.i403 = call noalias align 16 ptr @malloc(i64 %tot.i394)
  %hnull.i404 = icmp eq ptr %hp.i403, null
  br i1 %hnull.i404, label %oom.i416, label %copy_long.i405

copy_long.i405:                                   ; preds = %alloc_heap.i402
  %hp_i.i406 = ptrtoint ptr %hp.i403 to i64
  %htagged.i407 = or disjoint i64 %hp_i.i406, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i403, ptr nonnull align 1 %aptr.i1864, i64 %alen.i, i1 false)
  %dst_b.i408 = getelementptr inbounds i8, ptr %hp.i403, i64 %alen.i
  store i8 44, ptr %dst_b.i408, align 1
  %pref32.i409 = load i32, ptr %hp.i403, align 16
  %pref64.i410 = zext i32 %pref32.i409 to i64
  %pref_sh.i411 = shl nuw i64 %pref64.i410, 32
  %w0_out.i412 = or disjoint i64 %pref_sh.i411, %tot.i394
  %ls0.i413 = insertvalue %ArchxStr poison, i64 %w0_out.i412, 0
  %ls1.i414 = insertvalue %ArchxStr %ls0.i413, i64 %htagged.i407, 1
  br label %archx_str_concat.exit427

archx_str_concat.exit427:                         ; preds = %archx_str_concat.exit389, %build_sso.i417, %copy_long.i405
  %common.ret.op.i415 = phi %ArchxStr [ %rs1.i425, %build_sso.i417 ], [ %ls1.i414, %copy_long.i405 ], [ { i64 188978561025, i64 0 }, %archx_str_concat.exit389 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i390)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i392)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i428)
  %aw0.i431 = extractvalue %ArchxStr %common.ret.op.i415, 0
  %aw1.i432 = extractvalue %ArchxStr %common.ret.op.i415, 1
  %alen.i435 = and i64 %aw0.i431, 4294967295
  %az.i437 = icmp eq i64 %alen.i435, 0
  br i1 %az.i437, label %dup_heap.i, label %calc_tot.i440

dup_heap.i:                                       ; preds = %archx_str_concat.exit427
  %dst.i = call noalias align 16 dereferenceable_or_null(20) ptr @malloc(i64 20)
  %isnull.i = icmp eq ptr %dst.i, null
  br i1 %isnull.i, label %oom.i1339, label %archx_str_clone.exit

oom.i1339:                                        ; preds = %dup_heap.i
  call fastcc void @archx_oom_fail()
  unreachable

archx_str_clone.exit:                             ; preds = %dup_heap.i
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(20) %dst.i, ptr noundef nonnull align 16 dereferenceable(20) %dst.i708.i, i64 20, i1 false)
  br label %archx_str_concat.exit493

calc_tot.i440:                                    ; preds = %archx_str_concat.exit427
  %tot.i441 = add nuw nsw i64 %alen.i435, 20
  %too_big.i442 = icmp ugt i64 %alen.i435, 2147483627
  br i1 %too_big.i442, label %oom.i471, label %mat_a.i443

oom.i471:                                         ; preds = %alloc_heap.i457, %calc_tot.i440
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i443:                                       ; preds = %calc_tot.i440
  %ashort.i444 = icmp ult i64 %alen.i435, 13
  br i1 %ashort.i444, label %mat_a_short.i485, label %mat_a_long.i445

mat_a_short.i485:                                 ; preds = %mat_a.i443
  %ap4.i486 = lshr i64 %aw0.i431, 32
  %ap4_32.i487 = trunc i64 %ap4.i486 to i32
  store i32 %ap4_32.i487, ptr %atmp.i428, align 4
  %atmp4.i488 = getelementptr inbounds i8, ptr %atmp.i428, i64 4
  store i64 %aw1.i432, ptr %atmp4.i488, align 4
  br label %alloc_heap.i457

mat_a_long.i445:                                  ; preds = %mat_a.i443
  %araw.i446 = and i64 %aw1.i432, -4
  %alptr.i447 = inttoptr i64 %araw.i446 to ptr
  br label %alloc_heap.i457

alloc_heap.i457:                                  ; preds = %mat_a_short.i485, %mat_a_long.i445
  %aptr.i449 = phi ptr [ %atmp.i428, %mat_a_short.i485 ], [ %alptr.i447, %mat_a_long.i445 ]
  %hp.i458 = call noalias align 16 ptr @malloc(i64 %tot.i441)
  %hnull.i459 = icmp eq ptr %hp.i458, null
  br i1 %hnull.i459, label %oom.i471, label %copy_long.i460

copy_long.i460:                                   ; preds = %alloc_heap.i457
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i458, ptr nonnull align 1 %aptr.i449, i64 %alen.i435, i1 false)
  %dst_b.i463 = getelementptr inbounds i8, ptr %hp.i458, i64 %alen.i435
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 1 dereferenceable(20) %dst_b.i463, ptr noundef nonnull align 16 dereferenceable(20) %dst.i708.i, i64 20, i1 false)
  %pref32.i464 = load i32, ptr %hp.i458, align 16
  %pref64.i465 = zext i32 %pref32.i464 to i64
  %pref_sh.i466 = shl nuw i64 %pref64.i465, 32
  %w0_out.i467 = or disjoint i64 %pref_sh.i466, %tot.i441
  br label %archx_str_concat.exit493

archx_str_concat.exit493:                         ; preds = %archx_str_clone.exit, %copy_long.i460
  %w0_out.i.i637.i.pn = phi i64 [ %w0_out.i.i637.i, %archx_str_clone.exit ], [ %w0_out.i467, %copy_long.i460 ]
  %tagged.i.pn.in.in = phi ptr [ %dst.i, %archx_str_clone.exit ], [ %hp.i458, %copy_long.i460 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i428)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %tmp.i1359)
  %len.i1362 = and i64 %w0_out.i.i637.i.pn, 4294967295
  %short.i1363 = icmp ult i64 %len.i1362, 13
  br i1 %short.i1363, label %emit.i1384, label %chk_nul.i1367

emit.i1384:                                       ; preds = %archx_str_concat.exit493
  %tagged.i.pn.in = ptrtoint ptr %tagged.i.pn.in.in to i64
  %tagged.i.pn = or disjoint i64 %tagged.i.pn.in, 1
  %p4.i1385 = lshr i64 %w0_out.i.i637.i.pn, 32
  %p4_32.i1386 = trunc i64 %p4.i1385 to i32
  store i32 %p4_32.i1386, ptr %tmp.i1359, align 4
  %tmp4.i1387 = getelementptr inbounds i8, ptr %tmp.i1359, i64 4
  store i64 %tagged.i.pn, ptr %tmp4.i1387, align 4
  %pos.not.i1388 = icmp eq i64 %len.i1362, 0
  br i1 %pos.not.i1388, label %do_nl.i1379, label %chk_nul.i1367

chk_nul.i1367:                                    ; preds = %archx_str_concat.exit493, %emit.i1384
  %data3.i1368 = phi ptr [ %tmp.i1359, %emit.i1384 ], [ %tagged.i.pn.in.in, %archx_str_concat.exit493 ]
  %nul.i1369 = call ptr @memchr(ptr nonnull %data3.i1368, i32 0, i64 %len.i1362)
  %has_nul.not.i1370 = icmp eq ptr %nul.i1369, null
  br i1 %has_nul.not.i1370, label %fast_printf.i1381, label %byte_loop.i1371

fast_printf.i1381:                                ; preds = %chk_nul.i1367
  %len32.i1382 = trunc i64 %w0_out.i.i637.i.pn to i32
  %np.i1383 = call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.pstr.nl, i32 %len32.i1382, ptr nonnull %data3.i1368)
  br label %archx_str_print.exit1389

byte_loop.i1371:                                  ; preds = %chk_nul.i1367, %byte_loop.i1371
  %bi.i1372 = phi i64 [ %bnext.i1377, %byte_loop.i1371 ], [ 0, %chk_nul.i1367 ]
  %bp.i1373 = getelementptr inbounds i8, ptr %data3.i1368, i64 %bi.i1372
  %ch8.i1374 = load i8, ptr %bp.i1373, align 1
  %ch32.i1375 = zext i8 %ch8.i1374 to i32
  %pc.i1376 = call i32 @putchar(i32 %ch32.i1375)
  %bnext.i1377 = add nuw nsw i64 %bi.i1372, 1
  %exitcond.not.i1378 = icmp eq i64 %bnext.i1377, %len.i1362
  br i1 %exitcond.not.i1378, label %do_nl.i1379, label %byte_loop.i1371

do_nl.i1379:                                      ; preds = %byte_loop.i1371, %emit.i1384
  %nc.i1380 = call i32 @putchar(i32 10)
  br label %archx_str_print.exit1389

archx_str_print.exit1389:                         ; preds = %fast_printf.i1381, %do_nl.i1379
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %tmp.i1359)
  br i1 %short.i1363, label %archx_str_drop.exit49, label %do_free.i46

do_free.i46:                                      ; preds = %archx_str_print.exit1389
  call void @free(ptr %tagged.i.pn.in.in)
  br label %archx_str_drop.exit49

archx_str_drop.exit49:                            ; preds = %archx_str_print.exit1389, %do_free.i46
  %long.i52 = icmp ult i64 %alen.i435, 13
  %tag.i55 = and i64 %aw1.i432, 1
  %owned.not.i56 = icmp eq i64 %tag.i55, 0
  %or.cond1881 = select i1 %long.i52, i1 true, i1 %owned.not.i56
  br i1 %or.cond1881, label %archx_str_drop.exit60, label %do_free.i57

do_free.i57:                                      ; preds = %archx_str_drop.exit49
  %raw.i58 = and i64 %aw1.i432, -2
  %ptr.i59 = inttoptr i64 %raw.i58 to ptr
  call void @free(ptr %ptr.i59)
  br label %archx_str_drop.exit60

archx_str_drop.exit60:                            ; preds = %archx_str_drop.exit49, %do_free.i57
  %long.i63 = icmp ult i64 %alen.i, 13
  %tag.i66 = and i64 %aw1.i, 1
  %owned.not.i67 = icmp eq i64 %tag.i66, 0
  %or.cond1882 = select i1 %long.i63, i1 true, i1 %owned.not.i67
  br i1 %or.cond1882, label %archx_str_drop.exit71, label %do_free.i68

do_free.i68:                                      ; preds = %archx_str_drop.exit60
  %raw.i69 = and i64 %aw1.i, -2
  %ptr.i70 = inttoptr i64 %raw.i69 to ptr
  call void @free(ptr %ptr.i70)
  br label %archx_str_drop.exit71

archx_str_drop.exit71:                            ; preds = %archx_str_drop.exit60, %do_free.i68
  %long.i74 = icmp ult i64 %blen.i345, 13
  %tag.i77 = and i64 %bw1.i344, 1
  %owned.not.i78 = icmp eq i64 %tag.i77, 0
  %or.cond1883 = select i1 %long.i74, i1 true, i1 %owned.not.i78
  br i1 %or.cond1883, label %archx_str_drop.exit82, label %do_free.i79

do_free.i79:                                      ; preds = %archx_str_drop.exit71
  %raw.i80 = and i64 %bw1.i344, -2
  %ptr.i81 = inttoptr i64 %raw.i80 to ptr
  call void @free(ptr %ptr.i81)
  br label %archx_str_drop.exit82

archx_str_drop.exit82:                            ; preds = %archx_str_drop.exit71, %do_free.i79
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i1391)
  %n32.i1392 = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i1391, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 %spec.select.i.1)
  %len.i1393 = sext i32 %n32.i1392 to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i1390)
  %z.i.i1394 = icmp slt i32 %n32.i1392, 1
  br i1 %z.i.i1394, label %archx_str_from_int.exit1418, label %chk_sso.i.i1395

oom.i.i1410:                                      ; preds = %alloc_heap.i.i1397
  call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i1395:                                  ; preds = %archx_str_drop.exit82
  %short.i.i1396 = icmp ult i32 %n32.i1392, 13
  br i1 %short.i.i1396, label %pack_sso.i.i1411, label %alloc_heap.i.i1397

pack_sso.i.i1411:                                 ; preds = %chk_sso.i.i1395
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i1390, i8 0, i64 16, i1 false)
  store i32 %n32.i1392, ptr %sso.i.i1390, align 8
  %sso.i.i1390.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i1390, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i1390.4.sroa_idx, ptr nonnull align 8 %buf.i1391, i64 %len.i1393, i1 false)
  %sso.i.i1390.0.sso.i.i1390.0.sso.i.i1390.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1413 = load i64, ptr %sso.i.i1390, align 8
  %sso.i.i1390.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i1390, i64 8
  %sso.i.i1390.8.sso.i.i1390.8.sso.i.i1390.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i1415 = load i64, ptr %sso.i.i1390.8.sroa_idx, align 8
  %ss0.i.i1416 = insertvalue %ArchxStr poison, i64 %sso.i.i1390.0.sso.i.i1390.0.sso.i.i1390.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1413, 0
  %ss1.i.i1417 = insertvalue %ArchxStr %ss0.i.i1416, i64 %sso.i.i1390.8.sso.i.i1390.8.sso.i.i1390.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i1415, 1
  br label %archx_str_from_int.exit1418

alloc_heap.i.i1397:                               ; preds = %chk_sso.i.i1395
  %hp.i.i1398 = call noalias align 16 ptr @malloc(i64 %len.i1393)
  %hnull.i.i1399 = icmp eq ptr %hp.i.i1398, null
  br i1 %hnull.i.i1399, label %oom.i.i1410, label %copy_long.i.i1400

copy_long.i.i1400:                                ; preds = %alloc_heap.i.i1397
  %hp_i.i.i1401 = ptrtoint ptr %hp.i.i1398 to i64
  %htagged.i.i1402 = or disjoint i64 %hp_i.i.i1401, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i1398, ptr nonnull align 8 %buf.i1391, i64 %len.i1393, i1 false)
  %pref32.i.i1403 = load i32, ptr %hp.i.i1398, align 16
  %pref64.i.i1404 = zext i32 %pref32.i.i1403 to i64
  %pref_sh.i.i1405 = shl nuw i64 %pref64.i.i1404, 32
  %w0_out.i.i1406 = or disjoint i64 %pref_sh.i.i1405, %len.i1393
  %ls0.i.i1407 = insertvalue %ArchxStr poison, i64 %w0_out.i.i1406, 0
  %ls1.i.i1408 = insertvalue %ArchxStr %ls0.i.i1407, i64 %htagged.i.i1402, 1
  br label %archx_str_from_int.exit1418

archx_str_from_int.exit1418:                      ; preds = %archx_str_drop.exit82, %pack_sso.i.i1411, %copy_long.i.i1400
  %common.ret.op.i.i1409 = phi %ArchxStr [ %ss1.i.i1417, %pack_sso.i.i1411 ], [ %ls1.i.i1408, %copy_long.i.i1400 ], [ zeroinitializer, %archx_str_drop.exit82 ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i1390)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %buf.i1391)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i495)
  call void @llvm.lifetime.start.p0(i64 2, ptr nonnull %out_sso.i496.sroa.6.sroa.5)
  %bw0.i497 = extractvalue %ArchxStr %common.ret.op.i.i1409, 0
  %bw1.i498 = extractvalue %ArchxStr %common.ret.op.i.i1409, 1
  %blen.i499 = and i64 %bw0.i497, 4294967295
  %bz.i501 = icmp eq i64 %blen.i499, 0
  br i1 %bz.i501, label %archx_str_concat.exit547, label %calc_tot.i502

calc_tot.i502:                                    ; preds = %archx_str_from_int.exit1418
  %tot.i503 = add nuw nsw i64 %blen.i499, 10
  %too_big.i504 = icmp ugt i64 %blen.i499, 2147483637
  br i1 %too_big.i504, label %oom.i531, label %mat_a.i505

oom.i531:                                         ; preds = %alloc_heap.i517, %calc_tot.i502
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i505:                                       ; preds = %calc_tot.i502
  %bshort.i510 = icmp ult i64 %blen.i499, 13
  br i1 %bshort.i510, label %build.i514, label %build.i514.thread

build.i514.thread:                                ; preds = %mat_a.i505
  %braw.i512 = and i64 %bw1.i498, -4
  %blptr.i513 = inttoptr i64 %braw.i512 to ptr
  br label %alloc_heap.i517

build.i514:                                       ; preds = %mat_a.i505
  %bp4.i542 = lshr i64 %bw0.i497, 32
  %bp4_32.i543 = trunc i64 %bp4.i542 to i32
  store i32 %bp4_32.i543, ptr %btmp.i495, align 4
  %btmp4.i544 = getelementptr inbounds i8, ptr %btmp.i495, i64 4
  store i64 %bw1.i498, ptr %btmp4.i544, align 4
  %fits_sso.i516 = icmp ult i64 %blen.i499, 3
  br i1 %fits_sso.i516, label %build_sso.i532, label %alloc_heap.i517

build_sso.i532:                                   ; preds = %build.i514
  store i16 0, ptr %out_sso.i496.sroa.6.sroa.5, align 2
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 2 %out_sso.i496.sroa.6.sroa.5, ptr nonnull align 4 %btmp.i495, i64 %blen.i499, i1 false)
  %out_sso.i496.sroa.0.sroa.0.0.insert.insert = or disjoint i64 %tot.i503, 7813874494564466688
  %out_sso.i496.sroa.6.sroa.5.0.out_sso.i496.sroa.6.sroa.5.0.out_sso.i496.sroa.6.sroa.5.0.out_sso.i496.sroa.6.sroa.5.0.out_sso.i496.sroa.6.8.rw1.i538 = load i16, ptr %out_sso.i496.sroa.6.sroa.5, align 2
  %out_sso.i496.sroa.6.sroa.5.0.insert.ext = zext i16 %out_sso.i496.sroa.6.sroa.5.0.out_sso.i496.sroa.6.sroa.5.0.out_sso.i496.sroa.6.sroa.5.0.out_sso.i496.sroa.6.sroa.5.0.out_sso.i496.sroa.6.8.rw1.i538 to i64
  %out_sso.i496.sroa.6.sroa.5.0.insert.shift = shl nuw i64 %out_sso.i496.sroa.6.sroa.5.0.insert.ext, 48
  %out_sso.i496.sroa.6.sroa.0.0.insert.insert = or disjoint i64 %out_sso.i496.sroa.6.sroa.5.0.insert.shift, 67570311847781
  %rs0.i539 = insertvalue %ArchxStr poison, i64 %out_sso.i496.sroa.0.sroa.0.0.insert.insert, 0
  %rs1.i540 = insertvalue %ArchxStr %rs0.i539, i64 %out_sso.i496.sroa.6.sroa.0.0.insert.insert, 1
  br label %archx_str_concat.exit547

alloc_heap.i517:                                  ; preds = %build.i514.thread, %build.i514
  %bptr.i5151990 = phi ptr [ %blptr.i513, %build.i514.thread ], [ %btmp.i495, %build.i514 ]
  %hp.i518 = call noalias align 16 ptr @malloc(i64 %tot.i503)
  %hnull.i519 = icmp eq ptr %hp.i518, null
  br i1 %hnull.i519, label %oom.i531, label %copy_long.i520

copy_long.i520:                                   ; preds = %alloc_heap.i517
  %hp_i.i521 = ptrtoint ptr %hp.i518 to i64
  %htagged.i522 = or disjoint i64 %hp_i.i521, 1
  store i32 1819309428, ptr %hp.i518, align 16
  %atmp.i494.sroa.5.0.hp.i518.sroa_idx = getelementptr inbounds i8, ptr %hp.i518, i64 4
  store i48 67570311847781, ptr %atmp.i494.sroa.5.0.hp.i518.sroa_idx, align 4
  %dst_b.i523 = getelementptr inbounds i8, ptr %hp.i518, i64 10
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 2 %dst_b.i523, ptr nonnull align 1 %bptr.i5151990, i64 %blen.i499, i1 false)
  %w0_out.i527 = or disjoint i64 %tot.i503, 7813874494564466688
  %ls0.i528 = insertvalue %ArchxStr poison, i64 %w0_out.i527, 0
  %ls1.i529 = insertvalue %ArchxStr %ls0.i528, i64 %htagged.i522, 1
  br label %archx_str_concat.exit547

archx_str_concat.exit547:                         ; preds = %archx_str_from_int.exit1418, %build_sso.i532, %copy_long.i520
  %common.ret.op.i530 = phi %ArchxStr [ %rs1.i540, %build_sso.i532 ], [ %ls1.i529, %copy_long.i520 ], [ { i64 7813874494564466698, i64 67570311847781 }, %archx_str_from_int.exit1418 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i495)
  call void @llvm.lifetime.end.p0(i64 2, ptr nonnull %out_sso.i496.sroa.6.sroa.5)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i548)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i550)
  %aw0.i551 = extractvalue %ArchxStr %common.ret.op.i530, 0
  %aw1.i552 = extractvalue %ArchxStr %common.ret.op.i530, 1
  %alen.i553 = and i64 %aw0.i551, 4294967295
  %az.i554 = icmp eq i64 %alen.i553, 0
  br i1 %az.i554, label %archx_str_concat.exit601, label %chk_bz.i555

chk_bz.i555:                                      ; preds = %archx_str_concat.exit547
  %tot.i557 = add nuw nsw i64 %alen.i553, 1
  %too_big.i558 = icmp ugt i64 %alen.i553, 2147483646
  br i1 %too_big.i558, label %oom.i585, label %mat_a.i559

oom.i585:                                         ; preds = %alloc_heap.i571, %chk_bz.i555
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i559:                                       ; preds = %chk_bz.i555
  %ashort.i560 = icmp ult i64 %alen.i553, 13
  br i1 %ashort.i560, label %mat_b.i564, label %mat_b.i564.thread

mat_b.i564.thread:                                ; preds = %mat_a.i559
  %araw.i562 = and i64 %aw1.i552, -4
  %alptr.i563 = inttoptr i64 %araw.i562 to ptr
  br label %alloc_heap.i571

mat_b.i564:                                       ; preds = %mat_a.i559
  %ap4.i596 = lshr i64 %aw0.i551, 32
  %ap4_32.i597 = trunc i64 %ap4.i596 to i32
  store i32 %ap4_32.i597, ptr %atmp.i548, align 4
  %atmp4.i598 = getelementptr inbounds i8, ptr %atmp.i548, i64 4
  store i64 %aw1.i552, ptr %atmp4.i598, align 4
  %fits_sso.i570.not = icmp eq i64 %alen.i553, 12
  br i1 %fits_sso.i570.not, label %alloc_heap.i571, label %build_sso.i586

build_sso.i586:                                   ; preds = %mat_b.i564
  %out_sso8.i587 = getelementptr inbounds i8, ptr %out_sso.i550, i64 8
  %tot32.i588 = trunc i64 %tot.i557 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i550, i8 0, i64 16, i1 false)
  store i32 %tot32.i588, ptr %out_sso.i550, align 8
  %sso_dst_a.i589 = getelementptr inbounds i8, ptr %out_sso.i550, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i589, ptr nonnull align 4 %atmp.i548, i64 %alen.i553, i1 false)
  %sso_dst_b.i590 = getelementptr inbounds i8, ptr %sso_dst_a.i589, i64 %alen.i553
  store i8 44, ptr %sso_dst_b.i590, align 1
  %rw0.i591 = load i64, ptr %out_sso.i550, align 8
  %rw1.i592 = load i64, ptr %out_sso8.i587, align 8
  %rs0.i593 = insertvalue %ArchxStr poison, i64 %rw0.i591, 0
  %rs1.i594 = insertvalue %ArchxStr %rs0.i593, i64 %rw1.i592, 1
  br label %archx_str_concat.exit601

alloc_heap.i571:                                  ; preds = %mat_b.i564.thread, %mat_b.i564
  %aptr.i5651867 = phi ptr [ %alptr.i563, %mat_b.i564.thread ], [ %atmp.i548, %mat_b.i564 ]
  %hp.i572 = call noalias align 16 ptr @malloc(i64 %tot.i557)
  %hnull.i573 = icmp eq ptr %hp.i572, null
  br i1 %hnull.i573, label %oom.i585, label %copy_long.i574

copy_long.i574:                                   ; preds = %alloc_heap.i571
  %hp_i.i575 = ptrtoint ptr %hp.i572 to i64
  %htagged.i576 = or disjoint i64 %hp_i.i575, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i572, ptr nonnull align 1 %aptr.i5651867, i64 %alen.i553, i1 false)
  %dst_b.i577 = getelementptr inbounds i8, ptr %hp.i572, i64 %alen.i553
  store i8 44, ptr %dst_b.i577, align 1
  %pref32.i578 = load i32, ptr %hp.i572, align 16
  %pref64.i579 = zext i32 %pref32.i578 to i64
  %pref_sh.i580 = shl nuw i64 %pref64.i579, 32
  %w0_out.i581 = or disjoint i64 %pref_sh.i580, %tot.i557
  %ls0.i582 = insertvalue %ArchxStr poison, i64 %w0_out.i581, 0
  %ls1.i583 = insertvalue %ArchxStr %ls0.i582, i64 %htagged.i576, 1
  br label %archx_str_concat.exit601

archx_str_concat.exit601:                         ; preds = %archx_str_concat.exit547, %build_sso.i586, %copy_long.i574
  %common.ret.op.i584 = phi %ArchxStr [ %rs1.i594, %build_sso.i586 ], [ %ls1.i583, %copy_long.i574 ], [ { i64 188978561025, i64 0 }, %archx_str_concat.exit547 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i548)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i550)
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i1422)
  %n32.i1423 = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i1422, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 %var.hi.11.1.i.1)
  %len.i1424 = sext i32 %n32.i1423 to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i1421)
  %z.i.i1425 = icmp slt i32 %n32.i1423, 1
  br i1 %z.i.i1425, label %archx_str_from_int.exit1449, label %chk_sso.i.i1426

oom.i.i1441:                                      ; preds = %alloc_heap.i.i1428
  call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i1426:                                  ; preds = %archx_str_concat.exit601
  %short.i.i1427 = icmp ult i32 %n32.i1423, 13
  br i1 %short.i.i1427, label %pack_sso.i.i1442, label %alloc_heap.i.i1428

pack_sso.i.i1442:                                 ; preds = %chk_sso.i.i1426
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i1421, i8 0, i64 16, i1 false)
  store i32 %n32.i1423, ptr %sso.i.i1421, align 8
  %sso.i.i1421.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i1421, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i1421.4.sroa_idx, ptr nonnull align 8 %buf.i1422, i64 %len.i1424, i1 false)
  %sso.i.i1421.0.sso.i.i1421.0.sso.i.i1421.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1444 = load i64, ptr %sso.i.i1421, align 8
  %sso.i.i1421.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i1421, i64 8
  %sso.i.i1421.8.sso.i.i1421.8.sso.i.i1421.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i1446 = load i64, ptr %sso.i.i1421.8.sroa_idx, align 8
  %ss0.i.i1447 = insertvalue %ArchxStr poison, i64 %sso.i.i1421.0.sso.i.i1421.0.sso.i.i1421.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1444, 0
  %ss1.i.i1448 = insertvalue %ArchxStr %ss0.i.i1447, i64 %sso.i.i1421.8.sso.i.i1421.8.sso.i.i1421.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i1446, 1
  br label %archx_str_from_int.exit1449

alloc_heap.i.i1428:                               ; preds = %chk_sso.i.i1426
  %hp.i.i1429 = call noalias align 16 ptr @malloc(i64 %len.i1424)
  %hnull.i.i1430 = icmp eq ptr %hp.i.i1429, null
  br i1 %hnull.i.i1430, label %oom.i.i1441, label %copy_long.i.i1431

copy_long.i.i1431:                                ; preds = %alloc_heap.i.i1428
  %hp_i.i.i1432 = ptrtoint ptr %hp.i.i1429 to i64
  %htagged.i.i1433 = or disjoint i64 %hp_i.i.i1432, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i1429, ptr nonnull align 8 %buf.i1422, i64 %len.i1424, i1 false)
  %pref32.i.i1434 = load i32, ptr %hp.i.i1429, align 16
  %pref64.i.i1435 = zext i32 %pref32.i.i1434 to i64
  %pref_sh.i.i1436 = shl nuw i64 %pref64.i.i1435, 32
  %w0_out.i.i1437 = or disjoint i64 %pref_sh.i.i1436, %len.i1424
  %ls0.i.i1438 = insertvalue %ArchxStr poison, i64 %w0_out.i.i1437, 0
  %ls1.i.i1439 = insertvalue %ArchxStr %ls0.i.i1438, i64 %htagged.i.i1433, 1
  br label %archx_str_from_int.exit1449

archx_str_from_int.exit1449:                      ; preds = %archx_str_concat.exit601, %pack_sso.i.i1442, %copy_long.i.i1431
  %common.ret.op.i.i1440 = phi %ArchxStr [ %ss1.i.i1448, %pack_sso.i.i1442 ], [ %ls1.i.i1439, %copy_long.i.i1431 ], [ zeroinitializer, %archx_str_concat.exit601 ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i1421)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %buf.i1422)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i602)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i603)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i604)
  %aw0.i605 = extractvalue %ArchxStr %common.ret.op.i584, 0
  %aw1.i606 = extractvalue %ArchxStr %common.ret.op.i584, 1
  %bw0.i607 = extractvalue %ArchxStr %common.ret.op.i.i1440, 0
  %bw1.i608 = extractvalue %ArchxStr %common.ret.op.i.i1440, 1
  %alen.i609 = and i64 %aw0.i605, 4294967295
  %blen.i610 = and i64 %bw0.i607, 4294967295
  %az.i611 = icmp eq i64 %alen.i609, 0
  br i1 %az.i611, label %ret_b_clone.i665, label %chk_bz.i612

ret_b_clone.i665:                                 ; preds = %archx_str_from_int.exit1449
  %long.i1452 = icmp ult i64 %blen.i610, 13
  %tag.i1456 = and i64 %bw1.i608, 3
  %owned.not.i1457 = icmp eq i64 %tag.i1456, 0
  %or.cond1884 = select i1 %long.i1452, i1 true, i1 %owned.not.i1457
  br i1 %or.cond1884, label %archx_str_concat.exit667, label %dup_heap.i1458

dup_heap.i1458:                                   ; preds = %ret_b_clone.i665
  %dst.i1459 = call noalias align 16 ptr @malloc(i64 %blen.i610)
  %isnull.i1460 = icmp eq ptr %dst.i1459, null
  br i1 %isnull.i1460, label %oom.i1467, label %copy.i1461

oom.i1467:                                        ; preds = %dup_heap.i1458
  call fastcc void @archx_oom_fail()
  unreachable

copy.i1461:                                       ; preds = %dup_heap.i1458
  %src_i.i1462 = and i64 %bw1.i608, -4
  %src.i1463 = inttoptr i64 %src_i.i1462 to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i1459, ptr nonnull align 4 %src.i1463, i64 %blen.i610, i1 false)
  %dst_i.i1464 = ptrtoint ptr %dst.i1459 to i64
  %tagged.i1465 = or disjoint i64 %dst_i.i1464, 1
  %out.i1466 = insertvalue %ArchxStr %common.ret.op.i.i1440, i64 %tagged.i1465, 1
  br label %archx_str_concat.exit667

chk_bz.i612:                                      ; preds = %archx_str_from_int.exit1449
  %bz.i613 = icmp eq i64 %blen.i610, 0
  br i1 %bz.i613, label %ret_a_clone.i663, label %calc_tot.i614

ret_a_clone.i663:                                 ; preds = %chk_bz.i612
  %long.i1471 = icmp ult i64 %alen.i609, 13
  %tag.i1475 = and i64 %aw1.i606, 3
  %owned.not.i1476 = icmp eq i64 %tag.i1475, 0
  %or.cond1885 = select i1 %long.i1471, i1 true, i1 %owned.not.i1476
  br i1 %or.cond1885, label %archx_str_concat.exit667, label %dup_heap.i1477

dup_heap.i1477:                                   ; preds = %ret_a_clone.i663
  %dst.i1478 = call noalias align 16 ptr @malloc(i64 %alen.i609)
  %isnull.i1479 = icmp eq ptr %dst.i1478, null
  br i1 %isnull.i1479, label %oom.i1486, label %copy.i1480

oom.i1486:                                        ; preds = %dup_heap.i1477
  call fastcc void @archx_oom_fail()
  unreachable

copy.i1480:                                       ; preds = %dup_heap.i1477
  %src_i.i1481 = and i64 %aw1.i606, -4
  %src.i1482 = inttoptr i64 %src_i.i1481 to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i1478, ptr nonnull align 4 %src.i1482, i64 %alen.i609, i1 false)
  %dst_i.i1483 = ptrtoint ptr %dst.i1478 to i64
  %tagged.i1484 = or disjoint i64 %dst_i.i1483, 1
  %out.i1485 = insertvalue %ArchxStr %common.ret.op.i584, i64 %tagged.i1484, 1
  br label %archx_str_concat.exit667

calc_tot.i614:                                    ; preds = %chk_bz.i612
  %tot.i615 = add nuw nsw i64 %blen.i610, %alen.i609
  %too_big.i616 = icmp ugt i64 %tot.i615, 2147483647
  br i1 %too_big.i616, label %oom.i645, label %mat_a.i617

oom.i645:                                         ; preds = %alloc_heap.i631, %calc_tot.i614
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i617:                                       ; preds = %calc_tot.i614
  %ashort.i618 = icmp ult i64 %alen.i609, 13
  br i1 %ashort.i618, label %mat_a_short.i659, label %mat_a_long.i619

mat_a_short.i659:                                 ; preds = %mat_a.i617
  %ap4.i660 = lshr i64 %aw0.i605, 32
  %ap4_32.i661 = trunc i64 %ap4.i660 to i32
  store i32 %ap4_32.i661, ptr %atmp.i602, align 4
  %atmp4.i662 = getelementptr inbounds i8, ptr %atmp.i602, i64 4
  store i64 %aw1.i606, ptr %atmp4.i662, align 4
  br label %mat_b.i622

mat_a_long.i619:                                  ; preds = %mat_a.i617
  %araw.i620 = and i64 %aw1.i606, -4
  %alptr.i621 = inttoptr i64 %araw.i620 to ptr
  br label %mat_b.i622

mat_b.i622:                                       ; preds = %mat_a_long.i619, %mat_a_short.i659
  %aptr.i623 = phi ptr [ %atmp.i602, %mat_a_short.i659 ], [ %alptr.i621, %mat_a_long.i619 ]
  %bshort.i624 = icmp ult i64 %blen.i610, 13
  br i1 %bshort.i624, label %mat_b_short.i655, label %mat_b_long.i625

mat_b_short.i655:                                 ; preds = %mat_b.i622
  %bp4.i656 = lshr i64 %bw0.i607, 32
  %bp4_32.i657 = trunc i64 %bp4.i656 to i32
  store i32 %bp4_32.i657, ptr %btmp.i603, align 4
  %btmp4.i658 = getelementptr inbounds i8, ptr %btmp.i603, i64 4
  store i64 %bw1.i608, ptr %btmp4.i658, align 4
  br label %build.i628

mat_b_long.i625:                                  ; preds = %mat_b.i622
  %braw.i626 = and i64 %bw1.i608, -4
  %blptr.i627 = inttoptr i64 %braw.i626 to ptr
  br label %build.i628

build.i628:                                       ; preds = %mat_b_long.i625, %mat_b_short.i655
  %bptr.i629 = phi ptr [ %btmp.i603, %mat_b_short.i655 ], [ %blptr.i627, %mat_b_long.i625 ]
  %fits_sso.i630 = icmp ult i64 %tot.i615, 13
  br i1 %fits_sso.i630, label %build_sso.i646, label %alloc_heap.i631

build_sso.i646:                                   ; preds = %build.i628
  %out_sso8.i647 = getelementptr inbounds i8, ptr %out_sso.i604, i64 8
  %tot32.i648 = trunc i64 %tot.i615 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i604, i8 0, i64 16, i1 false)
  store i32 %tot32.i648, ptr %out_sso.i604, align 8
  %sso_dst_a.i649 = getelementptr inbounds i8, ptr %out_sso.i604, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i649, ptr nonnull align 1 %aptr.i623, i64 %alen.i609, i1 false)
  %sso_dst_b.i650 = getelementptr inbounds i8, ptr %sso_dst_a.i649, i64 %alen.i609
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %sso_dst_b.i650, ptr nonnull align 1 %bptr.i629, i64 %blen.i610, i1 false)
  %rw0.i651 = load i64, ptr %out_sso.i604, align 8
  %rw1.i652 = load i64, ptr %out_sso8.i647, align 8
  %rs0.i653 = insertvalue %ArchxStr poison, i64 %rw0.i651, 0
  %rs1.i654 = insertvalue %ArchxStr %rs0.i653, i64 %rw1.i652, 1
  br label %archx_str_concat.exit667

alloc_heap.i631:                                  ; preds = %build.i628
  %hp.i632 = call noalias align 16 ptr @malloc(i64 %tot.i615)
  %hnull.i633 = icmp eq ptr %hp.i632, null
  br i1 %hnull.i633, label %oom.i645, label %copy_long.i634

copy_long.i634:                                   ; preds = %alloc_heap.i631
  %hp_i.i635 = ptrtoint ptr %hp.i632 to i64
  %htagged.i636 = or disjoint i64 %hp_i.i635, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i632, ptr nonnull align 1 %aptr.i623, i64 %alen.i609, i1 false)
  %dst_b.i637 = getelementptr inbounds i8, ptr %hp.i632, i64 %alen.i609
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst_b.i637, ptr nonnull align 1 %bptr.i629, i64 %blen.i610, i1 false)
  %pref32.i638 = load i32, ptr %hp.i632, align 16
  %pref64.i639 = zext i32 %pref32.i638 to i64
  %pref_sh.i640 = shl nuw i64 %pref64.i639, 32
  %w0_out.i641 = or disjoint i64 %pref_sh.i640, %tot.i615
  %ls0.i642 = insertvalue %ArchxStr poison, i64 %w0_out.i641, 0
  %ls1.i643 = insertvalue %ArchxStr %ls0.i642, i64 %htagged.i636, 1
  br label %archx_str_concat.exit667

archx_str_concat.exit667:                         ; preds = %copy.i1480, %ret_a_clone.i663, %copy.i1461, %ret_b_clone.i665, %build_sso.i646, %copy_long.i634
  %common.ret.op.i644 = phi %ArchxStr [ %rs1.i654, %build_sso.i646 ], [ %ls1.i643, %copy_long.i634 ], [ %out.i1466, %copy.i1461 ], [ %common.ret.op.i.i1440, %ret_b_clone.i665 ], [ %out.i1485, %copy.i1480 ], [ %common.ret.op.i584, %ret_a_clone.i663 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i602)
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i603)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i604)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i668)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i670)
  %aw0.i671 = extractvalue %ArchxStr %common.ret.op.i644, 0
  %aw1.i672 = extractvalue %ArchxStr %common.ret.op.i644, 1
  %alen.i673 = and i64 %aw0.i671, 4294967295
  %az.i674 = icmp eq i64 %alen.i673, 0
  br i1 %az.i674, label %archx_str_concat.exit721, label %chk_bz.i675

chk_bz.i675:                                      ; preds = %archx_str_concat.exit667
  %tot.i677 = add nuw nsw i64 %alen.i673, 1
  %too_big.i678 = icmp ugt i64 %alen.i673, 2147483646
  br i1 %too_big.i678, label %oom.i705, label %mat_a.i679

oom.i705:                                         ; preds = %alloc_heap.i691, %chk_bz.i675
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i679:                                       ; preds = %chk_bz.i675
  %ashort.i680 = icmp ult i64 %alen.i673, 13
  br i1 %ashort.i680, label %mat_b.i684, label %mat_b.i684.thread

mat_b.i684.thread:                                ; preds = %mat_a.i679
  %araw.i682 = and i64 %aw1.i672, -4
  %alptr.i683 = inttoptr i64 %araw.i682 to ptr
  br label %alloc_heap.i691

mat_b.i684:                                       ; preds = %mat_a.i679
  %ap4.i716 = lshr i64 %aw0.i671, 32
  %ap4_32.i717 = trunc i64 %ap4.i716 to i32
  store i32 %ap4_32.i717, ptr %atmp.i668, align 4
  %atmp4.i718 = getelementptr inbounds i8, ptr %atmp.i668, i64 4
  store i64 %aw1.i672, ptr %atmp4.i718, align 4
  %fits_sso.i690.not = icmp eq i64 %alen.i673, 12
  br i1 %fits_sso.i690.not, label %alloc_heap.i691, label %build_sso.i706

build_sso.i706:                                   ; preds = %mat_b.i684
  %out_sso8.i707 = getelementptr inbounds i8, ptr %out_sso.i670, i64 8
  %tot32.i708 = trunc i64 %tot.i677 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i670, i8 0, i64 16, i1 false)
  store i32 %tot32.i708, ptr %out_sso.i670, align 8
  %sso_dst_a.i709 = getelementptr inbounds i8, ptr %out_sso.i670, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i709, ptr nonnull align 4 %atmp.i668, i64 %alen.i673, i1 false)
  %sso_dst_b.i710 = getelementptr inbounds i8, ptr %sso_dst_a.i709, i64 %alen.i673
  store i8 44, ptr %sso_dst_b.i710, align 1
  %rw0.i711 = load i64, ptr %out_sso.i670, align 8
  %rw1.i712 = load i64, ptr %out_sso8.i707, align 8
  %rs0.i713 = insertvalue %ArchxStr poison, i64 %rw0.i711, 0
  %rs1.i714 = insertvalue %ArchxStr %rs0.i713, i64 %rw1.i712, 1
  br label %archx_str_concat.exit721

alloc_heap.i691:                                  ; preds = %mat_b.i684.thread, %mat_b.i684
  %aptr.i6851870 = phi ptr [ %alptr.i683, %mat_b.i684.thread ], [ %atmp.i668, %mat_b.i684 ]
  %hp.i692 = call noalias align 16 ptr @malloc(i64 %tot.i677)
  %hnull.i693 = icmp eq ptr %hp.i692, null
  br i1 %hnull.i693, label %oom.i705, label %copy_long.i694

copy_long.i694:                                   ; preds = %alloc_heap.i691
  %hp_i.i695 = ptrtoint ptr %hp.i692 to i64
  %htagged.i696 = or disjoint i64 %hp_i.i695, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i692, ptr nonnull align 1 %aptr.i6851870, i64 %alen.i673, i1 false)
  %dst_b.i697 = getelementptr inbounds i8, ptr %hp.i692, i64 %alen.i673
  store i8 44, ptr %dst_b.i697, align 1
  %pref32.i698 = load i32, ptr %hp.i692, align 16
  %pref64.i699 = zext i32 %pref32.i698 to i64
  %pref_sh.i700 = shl nuw i64 %pref64.i699, 32
  %w0_out.i701 = or disjoint i64 %pref_sh.i700, %tot.i677
  %ls0.i702 = insertvalue %ArchxStr poison, i64 %w0_out.i701, 0
  %ls1.i703 = insertvalue %ArchxStr %ls0.i702, i64 %htagged.i696, 1
  br label %archx_str_concat.exit721

archx_str_concat.exit721:                         ; preds = %archx_str_concat.exit667, %build_sso.i706, %copy_long.i694
  %common.ret.op.i704 = phi %ArchxStr [ %rs1.i714, %build_sso.i706 ], [ %ls1.i703, %copy_long.i694 ], [ { i64 188978561025, i64 0 }, %archx_str_concat.exit667 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i668)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i670)
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i1490)
  %n32.i1491 = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i1490, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 %t32.i1154.1)
  %len.i1492 = sext i32 %n32.i1491 to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i1489)
  %z.i.i1493 = icmp slt i32 %n32.i1491, 1
  br i1 %z.i.i1493, label %archx_str_from_int.exit1517, label %chk_sso.i.i1494

oom.i.i1509:                                      ; preds = %alloc_heap.i.i1496
  call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i1494:                                  ; preds = %archx_str_concat.exit721
  %short.i.i1495 = icmp ult i32 %n32.i1491, 13
  br i1 %short.i.i1495, label %pack_sso.i.i1510, label %alloc_heap.i.i1496

pack_sso.i.i1510:                                 ; preds = %chk_sso.i.i1494
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i1489, i8 0, i64 16, i1 false)
  store i32 %n32.i1491, ptr %sso.i.i1489, align 8
  %sso.i.i1489.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i1489, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i1489.4.sroa_idx, ptr nonnull align 8 %buf.i1490, i64 %len.i1492, i1 false)
  %sso.i.i1489.0.sso.i.i1489.0.sso.i.i1489.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1512 = load i64, ptr %sso.i.i1489, align 8
  %sso.i.i1489.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i1489, i64 8
  %sso.i.i1489.8.sso.i.i1489.8.sso.i.i1489.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i1514 = load i64, ptr %sso.i.i1489.8.sroa_idx, align 8
  %ss0.i.i1515 = insertvalue %ArchxStr poison, i64 %sso.i.i1489.0.sso.i.i1489.0.sso.i.i1489.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1512, 0
  %ss1.i.i1516 = insertvalue %ArchxStr %ss0.i.i1515, i64 %sso.i.i1489.8.sso.i.i1489.8.sso.i.i1489.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i1514, 1
  br label %archx_str_from_int.exit1517

alloc_heap.i.i1496:                               ; preds = %chk_sso.i.i1494
  %hp.i.i1497 = call noalias align 16 ptr @malloc(i64 %len.i1492)
  %hnull.i.i1498 = icmp eq ptr %hp.i.i1497, null
  br i1 %hnull.i.i1498, label %oom.i.i1509, label %copy_long.i.i1499

copy_long.i.i1499:                                ; preds = %alloc_heap.i.i1496
  %hp_i.i.i1500 = ptrtoint ptr %hp.i.i1497 to i64
  %htagged.i.i1501 = or disjoint i64 %hp_i.i.i1500, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i1497, ptr nonnull align 8 %buf.i1490, i64 %len.i1492, i1 false)
  %pref32.i.i1502 = load i32, ptr %hp.i.i1497, align 16
  %pref64.i.i1503 = zext i32 %pref32.i.i1502 to i64
  %pref_sh.i.i1504 = shl nuw i64 %pref64.i.i1503, 32
  %w0_out.i.i1505 = or disjoint i64 %pref_sh.i.i1504, %len.i1492
  %ls0.i.i1506 = insertvalue %ArchxStr poison, i64 %w0_out.i.i1505, 0
  %ls1.i.i1507 = insertvalue %ArchxStr %ls0.i.i1506, i64 %htagged.i.i1501, 1
  br label %archx_str_from_int.exit1517

archx_str_from_int.exit1517:                      ; preds = %archx_str_concat.exit721, %pack_sso.i.i1510, %copy_long.i.i1499
  %common.ret.op.i.i1508 = phi %ArchxStr [ %ss1.i.i1516, %pack_sso.i.i1510 ], [ %ls1.i.i1507, %copy_long.i.i1499 ], [ zeroinitializer, %archx_str_concat.exit721 ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i1489)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %buf.i1490)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i722)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i723)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i724)
  %aw0.i725 = extractvalue %ArchxStr %common.ret.op.i704, 0
  %aw1.i726 = extractvalue %ArchxStr %common.ret.op.i704, 1
  %bw0.i727 = extractvalue %ArchxStr %common.ret.op.i.i1508, 0
  %bw1.i728 = extractvalue %ArchxStr %common.ret.op.i.i1508, 1
  %alen.i729 = and i64 %aw0.i725, 4294967295
  %blen.i730 = and i64 %bw0.i727, 4294967295
  %az.i731 = icmp eq i64 %alen.i729, 0
  br i1 %az.i731, label %ret_b_clone.i785, label %chk_bz.i732

ret_b_clone.i785:                                 ; preds = %archx_str_from_int.exit1517
  %long.i1520 = icmp ult i64 %blen.i730, 13
  %tag.i1524 = and i64 %bw1.i728, 3
  %owned.not.i1525 = icmp eq i64 %tag.i1524, 0
  %or.cond1886 = select i1 %long.i1520, i1 true, i1 %owned.not.i1525
  br i1 %or.cond1886, label %archx_str_concat.exit787, label %dup_heap.i1526

dup_heap.i1526:                                   ; preds = %ret_b_clone.i785
  %dst.i1527 = call noalias align 16 ptr @malloc(i64 %blen.i730)
  %isnull.i1528 = icmp eq ptr %dst.i1527, null
  br i1 %isnull.i1528, label %oom.i1535, label %copy.i1529

oom.i1535:                                        ; preds = %dup_heap.i1526
  call fastcc void @archx_oom_fail()
  unreachable

copy.i1529:                                       ; preds = %dup_heap.i1526
  %src_i.i1530 = and i64 %bw1.i728, -4
  %src.i1531 = inttoptr i64 %src_i.i1530 to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i1527, ptr nonnull align 4 %src.i1531, i64 %blen.i730, i1 false)
  %dst_i.i1532 = ptrtoint ptr %dst.i1527 to i64
  %tagged.i1533 = or disjoint i64 %dst_i.i1532, 1
  %out.i1534 = insertvalue %ArchxStr %common.ret.op.i.i1508, i64 %tagged.i1533, 1
  br label %archx_str_concat.exit787

chk_bz.i732:                                      ; preds = %archx_str_from_int.exit1517
  %bz.i733 = icmp eq i64 %blen.i730, 0
  br i1 %bz.i733, label %ret_a_clone.i783, label %calc_tot.i734

ret_a_clone.i783:                                 ; preds = %chk_bz.i732
  %long.i1539 = icmp ult i64 %alen.i729, 13
  %tag.i1543 = and i64 %aw1.i726, 3
  %owned.not.i1544 = icmp eq i64 %tag.i1543, 0
  %or.cond1887 = select i1 %long.i1539, i1 true, i1 %owned.not.i1544
  br i1 %or.cond1887, label %archx_str_concat.exit787, label %dup_heap.i1545

dup_heap.i1545:                                   ; preds = %ret_a_clone.i783
  %dst.i1546 = call noalias align 16 ptr @malloc(i64 %alen.i729)
  %isnull.i1547 = icmp eq ptr %dst.i1546, null
  br i1 %isnull.i1547, label %oom.i1554, label %copy.i1548

oom.i1554:                                        ; preds = %dup_heap.i1545
  call fastcc void @archx_oom_fail()
  unreachable

copy.i1548:                                       ; preds = %dup_heap.i1545
  %src_i.i1549 = and i64 %aw1.i726, -4
  %src.i1550 = inttoptr i64 %src_i.i1549 to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i1546, ptr nonnull align 4 %src.i1550, i64 %alen.i729, i1 false)
  %dst_i.i1551 = ptrtoint ptr %dst.i1546 to i64
  %tagged.i1552 = or disjoint i64 %dst_i.i1551, 1
  %out.i1553 = insertvalue %ArchxStr %common.ret.op.i704, i64 %tagged.i1552, 1
  br label %archx_str_concat.exit787

calc_tot.i734:                                    ; preds = %chk_bz.i732
  %tot.i735 = add nuw nsw i64 %blen.i730, %alen.i729
  %too_big.i736 = icmp ugt i64 %tot.i735, 2147483647
  br i1 %too_big.i736, label %oom.i765, label %mat_a.i737

oom.i765:                                         ; preds = %alloc_heap.i751, %calc_tot.i734
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i737:                                       ; preds = %calc_tot.i734
  %ashort.i738 = icmp ult i64 %alen.i729, 13
  br i1 %ashort.i738, label %mat_a_short.i779, label %mat_a_long.i739

mat_a_short.i779:                                 ; preds = %mat_a.i737
  %ap4.i780 = lshr i64 %aw0.i725, 32
  %ap4_32.i781 = trunc i64 %ap4.i780 to i32
  store i32 %ap4_32.i781, ptr %atmp.i722, align 4
  %atmp4.i782 = getelementptr inbounds i8, ptr %atmp.i722, i64 4
  store i64 %aw1.i726, ptr %atmp4.i782, align 4
  br label %mat_b.i742

mat_a_long.i739:                                  ; preds = %mat_a.i737
  %araw.i740 = and i64 %aw1.i726, -4
  %alptr.i741 = inttoptr i64 %araw.i740 to ptr
  br label %mat_b.i742

mat_b.i742:                                       ; preds = %mat_a_long.i739, %mat_a_short.i779
  %aptr.i743 = phi ptr [ %atmp.i722, %mat_a_short.i779 ], [ %alptr.i741, %mat_a_long.i739 ]
  %bshort.i744 = icmp ult i64 %blen.i730, 13
  br i1 %bshort.i744, label %mat_b_short.i775, label %mat_b_long.i745

mat_b_short.i775:                                 ; preds = %mat_b.i742
  %bp4.i776 = lshr i64 %bw0.i727, 32
  %bp4_32.i777 = trunc i64 %bp4.i776 to i32
  store i32 %bp4_32.i777, ptr %btmp.i723, align 4
  %btmp4.i778 = getelementptr inbounds i8, ptr %btmp.i723, i64 4
  store i64 %bw1.i728, ptr %btmp4.i778, align 4
  br label %build.i748

mat_b_long.i745:                                  ; preds = %mat_b.i742
  %braw.i746 = and i64 %bw1.i728, -4
  %blptr.i747 = inttoptr i64 %braw.i746 to ptr
  br label %build.i748

build.i748:                                       ; preds = %mat_b_long.i745, %mat_b_short.i775
  %bptr.i749 = phi ptr [ %btmp.i723, %mat_b_short.i775 ], [ %blptr.i747, %mat_b_long.i745 ]
  %fits_sso.i750 = icmp ult i64 %tot.i735, 13
  br i1 %fits_sso.i750, label %build_sso.i766, label %alloc_heap.i751

build_sso.i766:                                   ; preds = %build.i748
  %out_sso8.i767 = getelementptr inbounds i8, ptr %out_sso.i724, i64 8
  %tot32.i768 = trunc i64 %tot.i735 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i724, i8 0, i64 16, i1 false)
  store i32 %tot32.i768, ptr %out_sso.i724, align 8
  %sso_dst_a.i769 = getelementptr inbounds i8, ptr %out_sso.i724, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i769, ptr nonnull align 1 %aptr.i743, i64 %alen.i729, i1 false)
  %sso_dst_b.i770 = getelementptr inbounds i8, ptr %sso_dst_a.i769, i64 %alen.i729
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %sso_dst_b.i770, ptr nonnull align 1 %bptr.i749, i64 %blen.i730, i1 false)
  %rw0.i771 = load i64, ptr %out_sso.i724, align 8
  %rw1.i772 = load i64, ptr %out_sso8.i767, align 8
  %rs0.i773 = insertvalue %ArchxStr poison, i64 %rw0.i771, 0
  %rs1.i774 = insertvalue %ArchxStr %rs0.i773, i64 %rw1.i772, 1
  br label %archx_str_concat.exit787

alloc_heap.i751:                                  ; preds = %build.i748
  %hp.i752 = call noalias align 16 ptr @malloc(i64 %tot.i735)
  %hnull.i753 = icmp eq ptr %hp.i752, null
  br i1 %hnull.i753, label %oom.i765, label %copy_long.i754

copy_long.i754:                                   ; preds = %alloc_heap.i751
  %hp_i.i755 = ptrtoint ptr %hp.i752 to i64
  %htagged.i756 = or disjoint i64 %hp_i.i755, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i752, ptr nonnull align 1 %aptr.i743, i64 %alen.i729, i1 false)
  %dst_b.i757 = getelementptr inbounds i8, ptr %hp.i752, i64 %alen.i729
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst_b.i757, ptr nonnull align 1 %bptr.i749, i64 %blen.i730, i1 false)
  %pref32.i758 = load i32, ptr %hp.i752, align 16
  %pref64.i759 = zext i32 %pref32.i758 to i64
  %pref_sh.i760 = shl nuw i64 %pref64.i759, 32
  %w0_out.i761 = or disjoint i64 %pref_sh.i760, %tot.i735
  %ls0.i762 = insertvalue %ArchxStr poison, i64 %w0_out.i761, 0
  %ls1.i763 = insertvalue %ArchxStr %ls0.i762, i64 %htagged.i756, 1
  br label %archx_str_concat.exit787

archx_str_concat.exit787:                         ; preds = %copy.i1548, %ret_a_clone.i783, %copy.i1529, %ret_b_clone.i785, %build_sso.i766, %copy_long.i754
  %common.ret.op.i764 = phi %ArchxStr [ %rs1.i774, %build_sso.i766 ], [ %ls1.i763, %copy_long.i754 ], [ %out.i1534, %copy.i1529 ], [ %common.ret.op.i.i1508, %ret_b_clone.i785 ], [ %out.i1553, %copy.i1548 ], [ %common.ret.op.i704, %ret_a_clone.i783 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i722)
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i723)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i724)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i788)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i790)
  %aw0.i791 = extractvalue %ArchxStr %common.ret.op.i764, 0
  %aw1.i792 = extractvalue %ArchxStr %common.ret.op.i764, 1
  %alen.i793 = and i64 %aw0.i791, 4294967295
  %az.i794 = icmp eq i64 %alen.i793, 0
  br i1 %az.i794, label %archx_str_concat.exit841, label %chk_bz.i795

chk_bz.i795:                                      ; preds = %archx_str_concat.exit787
  %tot.i797 = add nuw nsw i64 %alen.i793, 1
  %too_big.i798 = icmp ugt i64 %alen.i793, 2147483646
  br i1 %too_big.i798, label %oom.i825, label %mat_a.i799

oom.i825:                                         ; preds = %alloc_heap.i811, %chk_bz.i795
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i799:                                       ; preds = %chk_bz.i795
  %ashort.i800 = icmp ult i64 %alen.i793, 13
  br i1 %ashort.i800, label %mat_b.i804, label %mat_b.i804.thread

mat_b.i804.thread:                                ; preds = %mat_a.i799
  %araw.i802 = and i64 %aw1.i792, -4
  %alptr.i803 = inttoptr i64 %araw.i802 to ptr
  br label %alloc_heap.i811

mat_b.i804:                                       ; preds = %mat_a.i799
  %ap4.i836 = lshr i64 %aw0.i791, 32
  %ap4_32.i837 = trunc i64 %ap4.i836 to i32
  store i32 %ap4_32.i837, ptr %atmp.i788, align 4
  %atmp4.i838 = getelementptr inbounds i8, ptr %atmp.i788, i64 4
  store i64 %aw1.i792, ptr %atmp4.i838, align 4
  %fits_sso.i810.not = icmp eq i64 %alen.i793, 12
  br i1 %fits_sso.i810.not, label %alloc_heap.i811, label %build_sso.i826

build_sso.i826:                                   ; preds = %mat_b.i804
  %out_sso8.i827 = getelementptr inbounds i8, ptr %out_sso.i790, i64 8
  %tot32.i828 = trunc i64 %tot.i797 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i790, i8 0, i64 16, i1 false)
  store i32 %tot32.i828, ptr %out_sso.i790, align 8
  %sso_dst_a.i829 = getelementptr inbounds i8, ptr %out_sso.i790, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i829, ptr nonnull align 4 %atmp.i788, i64 %alen.i793, i1 false)
  %sso_dst_b.i830 = getelementptr inbounds i8, ptr %sso_dst_a.i829, i64 %alen.i793
  store i8 44, ptr %sso_dst_b.i830, align 1
  %rw0.i831 = load i64, ptr %out_sso.i790, align 8
  %rw1.i832 = load i64, ptr %out_sso8.i827, align 8
  %rs0.i833 = insertvalue %ArchxStr poison, i64 %rw0.i831, 0
  %rs1.i834 = insertvalue %ArchxStr %rs0.i833, i64 %rw1.i832, 1
  br label %archx_str_concat.exit841

alloc_heap.i811:                                  ; preds = %mat_b.i804.thread, %mat_b.i804
  %aptr.i8051873 = phi ptr [ %alptr.i803, %mat_b.i804.thread ], [ %atmp.i788, %mat_b.i804 ]
  %hp.i812 = call noalias align 16 ptr @malloc(i64 %tot.i797)
  %hnull.i813 = icmp eq ptr %hp.i812, null
  br i1 %hnull.i813, label %oom.i825, label %copy_long.i814

copy_long.i814:                                   ; preds = %alloc_heap.i811
  %hp_i.i815 = ptrtoint ptr %hp.i812 to i64
  %htagged.i816 = or disjoint i64 %hp_i.i815, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i812, ptr nonnull align 1 %aptr.i8051873, i64 %alen.i793, i1 false)
  %dst_b.i817 = getelementptr inbounds i8, ptr %hp.i812, i64 %alen.i793
  store i8 44, ptr %dst_b.i817, align 1
  %pref32.i818 = load i32, ptr %hp.i812, align 16
  %pref64.i819 = zext i32 %pref32.i818 to i64
  %pref_sh.i820 = shl nuw i64 %pref64.i819, 32
  %w0_out.i821 = or disjoint i64 %pref_sh.i820, %tot.i797
  %ls0.i822 = insertvalue %ArchxStr poison, i64 %w0_out.i821, 0
  %ls1.i823 = insertvalue %ArchxStr %ls0.i822, i64 %htagged.i816, 1
  br label %archx_str_concat.exit841

archx_str_concat.exit841:                         ; preds = %archx_str_concat.exit787, %build_sso.i826, %copy_long.i814
  %common.ret.op.i824 = phi %ArchxStr [ %rs1.i834, %build_sso.i826 ], [ %ls1.i823, %copy_long.i814 ], [ { i64 188978561025, i64 0 }, %archx_str_concat.exit787 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i788)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i790)
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i.i1558)
  %n32.i.i1559 = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i.i1558, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 %ifexpr.res.54.0)
  %len.i.i = sext i32 %n32.i.i1559 to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i.i1557)
  %z.i.i.i1560 = icmp slt i32 %n32.i.i1559, 1
  br i1 %z.i.i.i1560, label %archx_any_to_str.exit, label %chk_sso.i.i.i1561

oom.i.i.i1577:                                    ; preds = %alloc_heap.i.i.i1563
  call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i.i1561:                                ; preds = %archx_str_concat.exit841
  %short.i.i.i1562 = icmp ult i32 %n32.i.i1559, 13
  br i1 %short.i.i.i1562, label %pack_sso.i.i.i1578, label %alloc_heap.i.i.i1563

pack_sso.i.i.i1578:                               ; preds = %chk_sso.i.i.i1561
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i.i1557, i8 0, i64 16, i1 false)
  store i32 %n32.i.i1559, ptr %sso.i.i.i1557, align 8
  %sso.i.i.i1557.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i.i1557, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i.i1557.4.sroa_idx, ptr nonnull align 8 %buf.i.i1558, i64 %len.i.i, i1 false)
  %sso.i.i.i1557.0.sso.i.i.i1557.0.sso.i.i.i1557.0.sso.i.i.0.sso.i.i.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i.i1579 = load i64, ptr %sso.i.i.i1557, align 8
  %sso.i.i.i1557.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i.i1557, i64 8
  %sso.i.i.i1557.8.sso.i.i.i1557.8.sso.i.i.i1557.8.sso.i.i.8.sso.i.i.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i.i1580 = load i64, ptr %sso.i.i.i1557.8.sroa_idx, align 8
  %ss0.i.i.i1581 = insertvalue %ArchxStr poison, i64 %sso.i.i.i1557.0.sso.i.i.i1557.0.sso.i.i.i1557.0.sso.i.i.0.sso.i.i.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i.i1579, 0
  %ss1.i.i.i1582 = insertvalue %ArchxStr %ss0.i.i.i1581, i64 %sso.i.i.i1557.8.sso.i.i.i1557.8.sso.i.i.i1557.8.sso.i.i.8.sso.i.i.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i.i1580, 1
  br label %archx_any_to_str.exit

alloc_heap.i.i.i1563:                             ; preds = %chk_sso.i.i.i1561
  %hp.i.i.i1564 = call noalias align 16 ptr @malloc(i64 %len.i.i)
  %hnull.i.i.i1565 = icmp eq ptr %hp.i.i.i1564, null
  br i1 %hnull.i.i.i1565, label %oom.i.i.i1577, label %copy_long.i.i.i1566

copy_long.i.i.i1566:                              ; preds = %alloc_heap.i.i.i1563
  %hp_i.i.i.i1567 = ptrtoint ptr %hp.i.i.i1564 to i64
  %htagged.i.i.i1568 = or disjoint i64 %hp_i.i.i.i1567, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i.i1564, ptr nonnull align 8 %buf.i.i1558, i64 %len.i.i, i1 false)
  %pref32.i.i.i1569 = load i32, ptr %hp.i.i.i1564, align 16
  %pref64.i.i.i1570 = zext i32 %pref32.i.i.i1569 to i64
  %pref_sh.i.i.i1571 = shl nuw i64 %pref64.i.i.i1570, 32
  %w0_out.i.i.i1572 = or disjoint i64 %pref_sh.i.i.i1571, %len.i.i
  %ls0.i.i.i1573 = insertvalue %ArchxStr poison, i64 %w0_out.i.i.i1572, 0
  %ls1.i.i.i1574 = insertvalue %ArchxStr %ls0.i.i.i1573, i64 %htagged.i.i.i1568, 1
  br label %archx_any_to_str.exit

archx_any_to_str.exit:                            ; preds = %archx_str_concat.exit841, %pack_sso.i.i.i1578, %copy_long.i.i.i1566
  %common.ret.op.i.i.i1576 = phi %ArchxStr [ %ss1.i.i.i1582, %pack_sso.i.i.i1578 ], [ %ls1.i.i.i1574, %copy_long.i.i.i1566 ], [ zeroinitializer, %archx_str_concat.exit841 ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i.i1557)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %buf.i.i1558)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i842)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i843)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i844)
  %aw0.i845 = extractvalue %ArchxStr %common.ret.op.i824, 0
  %aw1.i846 = extractvalue %ArchxStr %common.ret.op.i824, 1
  %bw0.i847 = extractvalue %ArchxStr %common.ret.op.i.i.i1576, 0
  %bw1.i848 = extractvalue %ArchxStr %common.ret.op.i.i.i1576, 1
  %alen.i849 = and i64 %aw0.i845, 4294967295
  %blen.i850 = and i64 %bw0.i847, 4294967295
  %az.i851 = icmp eq i64 %alen.i849, 0
  br i1 %az.i851, label %ret_b_clone.i905, label %chk_bz.i852

ret_b_clone.i905:                                 ; preds = %archx_any_to_str.exit
  %long.i1585 = icmp ult i64 %blen.i850, 13
  %tag.i1589 = and i64 %bw1.i848, 3
  %owned.not.i1590 = icmp eq i64 %tag.i1589, 0
  %or.cond1888 = select i1 %long.i1585, i1 true, i1 %owned.not.i1590
  br i1 %or.cond1888, label %archx_str_concat.exit907, label %dup_heap.i1591

dup_heap.i1591:                                   ; preds = %ret_b_clone.i905
  %dst.i1592 = call noalias align 16 ptr @malloc(i64 %blen.i850)
  %isnull.i1593 = icmp eq ptr %dst.i1592, null
  br i1 %isnull.i1593, label %oom.i1600, label %copy.i1594

oom.i1600:                                        ; preds = %dup_heap.i1591
  call fastcc void @archx_oom_fail()
  unreachable

copy.i1594:                                       ; preds = %dup_heap.i1591
  %src_i.i1595 = and i64 %bw1.i848, -4
  %src.i1596 = inttoptr i64 %src_i.i1595 to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i1592, ptr nonnull align 4 %src.i1596, i64 %blen.i850, i1 false)
  %dst_i.i1597 = ptrtoint ptr %dst.i1592 to i64
  %tagged.i1598 = or disjoint i64 %dst_i.i1597, 1
  %out.i1599 = insertvalue %ArchxStr %common.ret.op.i.i.i1576, i64 %tagged.i1598, 1
  br label %archx_str_concat.exit907

chk_bz.i852:                                      ; preds = %archx_any_to_str.exit
  %bz.i853 = icmp eq i64 %blen.i850, 0
  br i1 %bz.i853, label %ret_a_clone.i903, label %calc_tot.i854

ret_a_clone.i903:                                 ; preds = %chk_bz.i852
  %long.i1604 = icmp ult i64 %alen.i849, 13
  %tag.i1608 = and i64 %aw1.i846, 3
  %owned.not.i1609 = icmp eq i64 %tag.i1608, 0
  %or.cond1889 = select i1 %long.i1604, i1 true, i1 %owned.not.i1609
  br i1 %or.cond1889, label %archx_str_concat.exit907, label %dup_heap.i1610

dup_heap.i1610:                                   ; preds = %ret_a_clone.i903
  %dst.i1611 = call noalias align 16 ptr @malloc(i64 %alen.i849)
  %isnull.i1612 = icmp eq ptr %dst.i1611, null
  br i1 %isnull.i1612, label %oom.i1619, label %copy.i1613

oom.i1619:                                        ; preds = %dup_heap.i1610
  call fastcc void @archx_oom_fail()
  unreachable

copy.i1613:                                       ; preds = %dup_heap.i1610
  %src_i.i1614 = and i64 %aw1.i846, -4
  %src.i1615 = inttoptr i64 %src_i.i1614 to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i1611, ptr nonnull align 4 %src.i1615, i64 %alen.i849, i1 false)
  %dst_i.i1616 = ptrtoint ptr %dst.i1611 to i64
  %tagged.i1617 = or disjoint i64 %dst_i.i1616, 1
  %out.i1618 = insertvalue %ArchxStr %common.ret.op.i824, i64 %tagged.i1617, 1
  br label %archx_str_concat.exit907

calc_tot.i854:                                    ; preds = %chk_bz.i852
  %tot.i855 = add nuw nsw i64 %blen.i850, %alen.i849
  %too_big.i856 = icmp ugt i64 %tot.i855, 2147483647
  br i1 %too_big.i856, label %oom.i885, label %mat_a.i857

oom.i885:                                         ; preds = %alloc_heap.i871, %calc_tot.i854
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i857:                                       ; preds = %calc_tot.i854
  %ashort.i858 = icmp ult i64 %alen.i849, 13
  br i1 %ashort.i858, label %mat_a_short.i899, label %mat_a_long.i859

mat_a_short.i899:                                 ; preds = %mat_a.i857
  %ap4.i900 = lshr i64 %aw0.i845, 32
  %ap4_32.i901 = trunc i64 %ap4.i900 to i32
  store i32 %ap4_32.i901, ptr %atmp.i842, align 4
  %atmp4.i902 = getelementptr inbounds i8, ptr %atmp.i842, i64 4
  store i64 %aw1.i846, ptr %atmp4.i902, align 4
  br label %mat_b.i862

mat_a_long.i859:                                  ; preds = %mat_a.i857
  %araw.i860 = and i64 %aw1.i846, -4
  %alptr.i861 = inttoptr i64 %araw.i860 to ptr
  br label %mat_b.i862

mat_b.i862:                                       ; preds = %mat_a_long.i859, %mat_a_short.i899
  %aptr.i863 = phi ptr [ %atmp.i842, %mat_a_short.i899 ], [ %alptr.i861, %mat_a_long.i859 ]
  %bshort.i864 = icmp ult i64 %blen.i850, 13
  br i1 %bshort.i864, label %mat_b_short.i895, label %mat_b_long.i865

mat_b_short.i895:                                 ; preds = %mat_b.i862
  %bp4.i896 = lshr i64 %bw0.i847, 32
  %bp4_32.i897 = trunc i64 %bp4.i896 to i32
  store i32 %bp4_32.i897, ptr %btmp.i843, align 4
  %btmp4.i898 = getelementptr inbounds i8, ptr %btmp.i843, i64 4
  store i64 %bw1.i848, ptr %btmp4.i898, align 4
  br label %build.i868

mat_b_long.i865:                                  ; preds = %mat_b.i862
  %braw.i866 = and i64 %bw1.i848, -4
  %blptr.i867 = inttoptr i64 %braw.i866 to ptr
  br label %build.i868

build.i868:                                       ; preds = %mat_b_long.i865, %mat_b_short.i895
  %bptr.i869 = phi ptr [ %btmp.i843, %mat_b_short.i895 ], [ %blptr.i867, %mat_b_long.i865 ]
  %fits_sso.i870 = icmp ult i64 %tot.i855, 13
  br i1 %fits_sso.i870, label %build_sso.i886, label %alloc_heap.i871

build_sso.i886:                                   ; preds = %build.i868
  %out_sso8.i887 = getelementptr inbounds i8, ptr %out_sso.i844, i64 8
  %tot32.i888 = trunc i64 %tot.i855 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i844, i8 0, i64 16, i1 false)
  store i32 %tot32.i888, ptr %out_sso.i844, align 8
  %sso_dst_a.i889 = getelementptr inbounds i8, ptr %out_sso.i844, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i889, ptr nonnull align 1 %aptr.i863, i64 %alen.i849, i1 false)
  %sso_dst_b.i890 = getelementptr inbounds i8, ptr %sso_dst_a.i889, i64 %alen.i849
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %sso_dst_b.i890, ptr nonnull align 1 %bptr.i869, i64 %blen.i850, i1 false)
  %rw0.i891 = load i64, ptr %out_sso.i844, align 8
  %rw1.i892 = load i64, ptr %out_sso8.i887, align 8
  %rs0.i893 = insertvalue %ArchxStr poison, i64 %rw0.i891, 0
  %rs1.i894 = insertvalue %ArchxStr %rs0.i893, i64 %rw1.i892, 1
  br label %archx_str_concat.exit907

alloc_heap.i871:                                  ; preds = %build.i868
  %hp.i872 = call noalias align 16 ptr @malloc(i64 %tot.i855)
  %hnull.i873 = icmp eq ptr %hp.i872, null
  br i1 %hnull.i873, label %oom.i885, label %copy_long.i874

copy_long.i874:                                   ; preds = %alloc_heap.i871
  %hp_i.i875 = ptrtoint ptr %hp.i872 to i64
  %htagged.i876 = or disjoint i64 %hp_i.i875, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i872, ptr nonnull align 1 %aptr.i863, i64 %alen.i849, i1 false)
  %dst_b.i877 = getelementptr inbounds i8, ptr %hp.i872, i64 %alen.i849
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst_b.i877, ptr nonnull align 1 %bptr.i869, i64 %blen.i850, i1 false)
  %pref32.i878 = load i32, ptr %hp.i872, align 16
  %pref64.i879 = zext i32 %pref32.i878 to i64
  %pref_sh.i880 = shl nuw i64 %pref64.i879, 32
  %w0_out.i881 = or disjoint i64 %pref_sh.i880, %tot.i855
  %ls0.i882 = insertvalue %ArchxStr poison, i64 %w0_out.i881, 0
  %ls1.i883 = insertvalue %ArchxStr %ls0.i882, i64 %htagged.i876, 1
  br label %archx_str_concat.exit907

archx_str_concat.exit907:                         ; preds = %copy.i1613, %ret_a_clone.i903, %copy.i1594, %ret_b_clone.i905, %build_sso.i886, %copy_long.i874
  %common.ret.op.i884 = phi %ArchxStr [ %rs1.i894, %build_sso.i886 ], [ %ls1.i883, %copy_long.i874 ], [ %out.i1599, %copy.i1594 ], [ %common.ret.op.i.i.i1576, %ret_b_clone.i905 ], [ %out.i1618, %copy.i1613 ], [ %common.ret.op.i824, %ret_a_clone.i903 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i842)
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i843)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i844)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i908)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i910)
  %aw0.i911 = extractvalue %ArchxStr %common.ret.op.i884, 0
  %aw1.i912 = extractvalue %ArchxStr %common.ret.op.i884, 1
  %alen.i913 = and i64 %aw0.i911, 4294967295
  %az.i914 = icmp eq i64 %alen.i913, 0
  br i1 %az.i914, label %archx_str_concat.exit961, label %chk_bz.i915

chk_bz.i915:                                      ; preds = %archx_str_concat.exit907
  %tot.i917 = add nuw nsw i64 %alen.i913, 1
  %too_big.i918 = icmp ugt i64 %alen.i913, 2147483646
  br i1 %too_big.i918, label %oom.i945, label %mat_a.i919

oom.i945:                                         ; preds = %alloc_heap.i931, %chk_bz.i915
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i919:                                       ; preds = %chk_bz.i915
  %ashort.i920 = icmp ult i64 %alen.i913, 13
  br i1 %ashort.i920, label %mat_b.i924, label %mat_b.i924.thread

mat_b.i924.thread:                                ; preds = %mat_a.i919
  %araw.i922 = and i64 %aw1.i912, -4
  %alptr.i923 = inttoptr i64 %araw.i922 to ptr
  br label %alloc_heap.i931

mat_b.i924:                                       ; preds = %mat_a.i919
  %ap4.i956 = lshr i64 %aw0.i911, 32
  %ap4_32.i957 = trunc i64 %ap4.i956 to i32
  store i32 %ap4_32.i957, ptr %atmp.i908, align 4
  %atmp4.i958 = getelementptr inbounds i8, ptr %atmp.i908, i64 4
  store i64 %aw1.i912, ptr %atmp4.i958, align 4
  %fits_sso.i930.not = icmp eq i64 %alen.i913, 12
  br i1 %fits_sso.i930.not, label %alloc_heap.i931, label %build_sso.i946

build_sso.i946:                                   ; preds = %mat_b.i924
  %out_sso8.i947 = getelementptr inbounds i8, ptr %out_sso.i910, i64 8
  %tot32.i948 = trunc i64 %tot.i917 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i910, i8 0, i64 16, i1 false)
  store i32 %tot32.i948, ptr %out_sso.i910, align 8
  %sso_dst_a.i949 = getelementptr inbounds i8, ptr %out_sso.i910, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i949, ptr nonnull align 4 %atmp.i908, i64 %alen.i913, i1 false)
  %sso_dst_b.i950 = getelementptr inbounds i8, ptr %sso_dst_a.i949, i64 %alen.i913
  store i8 44, ptr %sso_dst_b.i950, align 1
  %rw0.i951 = load i64, ptr %out_sso.i910, align 8
  %rw1.i952 = load i64, ptr %out_sso8.i947, align 8
  %rs0.i953 = insertvalue %ArchxStr poison, i64 %rw0.i951, 0
  %rs1.i954 = insertvalue %ArchxStr %rs0.i953, i64 %rw1.i952, 1
  br label %archx_str_concat.exit961

alloc_heap.i931:                                  ; preds = %mat_b.i924.thread, %mat_b.i924
  %aptr.i9251876 = phi ptr [ %alptr.i923, %mat_b.i924.thread ], [ %atmp.i908, %mat_b.i924 ]
  %hp.i932 = call noalias align 16 ptr @malloc(i64 %tot.i917)
  %hnull.i933 = icmp eq ptr %hp.i932, null
  br i1 %hnull.i933, label %oom.i945, label %copy_long.i934

copy_long.i934:                                   ; preds = %alloc_heap.i931
  %hp_i.i935 = ptrtoint ptr %hp.i932 to i64
  %htagged.i936 = or disjoint i64 %hp_i.i935, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i932, ptr nonnull align 1 %aptr.i9251876, i64 %alen.i913, i1 false)
  %dst_b.i937 = getelementptr inbounds i8, ptr %hp.i932, i64 %alen.i913
  store i8 44, ptr %dst_b.i937, align 1
  %pref32.i938 = load i32, ptr %hp.i932, align 16
  %pref64.i939 = zext i32 %pref32.i938 to i64
  %pref_sh.i940 = shl nuw i64 %pref64.i939, 32
  %w0_out.i941 = or disjoint i64 %pref_sh.i940, %tot.i917
  %ls0.i942 = insertvalue %ArchxStr poison, i64 %w0_out.i941, 0
  %ls1.i943 = insertvalue %ArchxStr %ls0.i942, i64 %htagged.i936, 1
  br label %archx_str_concat.exit961

archx_str_concat.exit961:                         ; preds = %archx_str_concat.exit907, %build_sso.i946, %copy_long.i934
  %common.ret.op.i944 = phi %ArchxStr [ %rs1.i954, %build_sso.i946 ], [ %ls1.i943, %copy_long.i934 ], [ { i64 188978561025, i64 0 }, %archx_str_concat.exit907 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i908)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i910)
  %t96.fca.0.insert = insertvalue %ArchxStr poison, i64 %var.miss_label.61.sroa.0.0, 0
  %t96.fca.1.insert = insertvalue %ArchxStr %t96.fca.0.insert, i64 %var.miss_label.61.sroa.7.0, 1
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i962)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i963)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i964)
  %aw0.i965 = extractvalue %ArchxStr %common.ret.op.i944, 0
  %aw1.i966 = extractvalue %ArchxStr %common.ret.op.i944, 1
  %alen.i967 = and i64 %aw0.i965, 4294967295
  %blen.i968 = and i64 %var.miss_label.61.sroa.0.0, 4294967295
  %az.i969 = icmp eq i64 %alen.i967, 0
  br i1 %az.i969, label %ret_b_clone.i1023, label %chk_bz.i970

ret_b_clone.i1023:                                ; preds = %archx_str_concat.exit961
  %long.i1623 = icmp ult i64 %blen.i968, 13
  %tag.i1626 = and i64 %var.miss_label.61.sroa.7.0, 3
  %owned.not.i1627 = icmp eq i64 %tag.i1626, 0
  %or.cond1890 = select i1 %long.i1623, i1 true, i1 %owned.not.i1627
  br i1 %or.cond1890, label %archx_str_concat.exit1025, label %dup_heap.i1628

dup_heap.i1628:                                   ; preds = %ret_b_clone.i1023
  %dst.i1629 = call noalias align 16 ptr @malloc(i64 %blen.i968)
  %isnull.i1630 = icmp eq ptr %dst.i1629, null
  br i1 %isnull.i1630, label %oom.i1637, label %copy.i1631

oom.i1637:                                        ; preds = %dup_heap.i1628
  call fastcc void @archx_oom_fail()
  unreachable

copy.i1631:                                       ; preds = %dup_heap.i1628
  %src_i.i1632 = and i64 %var.miss_label.61.sroa.7.0, -4
  %src.i1633 = inttoptr i64 %src_i.i1632 to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i1629, ptr nonnull align 4 %src.i1633, i64 %blen.i968, i1 false)
  %dst_i.i1634 = ptrtoint ptr %dst.i1629 to i64
  %tagged.i1635 = or disjoint i64 %dst_i.i1634, 1
  %out.i1636 = insertvalue %ArchxStr %t96.fca.1.insert, i64 %tagged.i1635, 1
  br label %archx_str_concat.exit1025

chk_bz.i970:                                      ; preds = %archx_str_concat.exit961
  %bz.i971 = icmp eq i64 %blen.i968, 0
  br i1 %bz.i971, label %ret_a_clone.i1021, label %calc_tot.i972

ret_a_clone.i1021:                                ; preds = %chk_bz.i970
  %long.i1641 = icmp ult i64 %alen.i967, 13
  %tag.i1645 = and i64 %aw1.i966, 3
  %owned.not.i1646 = icmp eq i64 %tag.i1645, 0
  %or.cond1891 = select i1 %long.i1641, i1 true, i1 %owned.not.i1646
  br i1 %or.cond1891, label %archx_str_concat.exit1025, label %dup_heap.i1647

dup_heap.i1647:                                   ; preds = %ret_a_clone.i1021
  %dst.i1648 = call noalias align 16 ptr @malloc(i64 %alen.i967)
  %isnull.i1649 = icmp eq ptr %dst.i1648, null
  br i1 %isnull.i1649, label %oom.i1656, label %copy.i1650

oom.i1656:                                        ; preds = %dup_heap.i1647
  call fastcc void @archx_oom_fail()
  unreachable

copy.i1650:                                       ; preds = %dup_heap.i1647
  %src_i.i1651 = and i64 %aw1.i966, -4
  %src.i1652 = inttoptr i64 %src_i.i1651 to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i1648, ptr nonnull align 4 %src.i1652, i64 %alen.i967, i1 false)
  %dst_i.i1653 = ptrtoint ptr %dst.i1648 to i64
  %tagged.i1654 = or disjoint i64 %dst_i.i1653, 1
  %out.i1655 = insertvalue %ArchxStr %common.ret.op.i944, i64 %tagged.i1654, 1
  br label %archx_str_concat.exit1025

calc_tot.i972:                                    ; preds = %chk_bz.i970
  %tot.i973 = add nuw nsw i64 %alen.i967, %blen.i968
  %too_big.i974 = icmp ugt i64 %tot.i973, 2147483647
  br i1 %too_big.i974, label %oom.i1003, label %mat_a.i975

oom.i1003:                                        ; preds = %alloc_heap.i989, %calc_tot.i972
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i975:                                       ; preds = %calc_tot.i972
  %ashort.i976 = icmp ult i64 %alen.i967, 13
  br i1 %ashort.i976, label %mat_a_short.i1017, label %mat_a_long.i977

mat_a_short.i1017:                                ; preds = %mat_a.i975
  %ap4.i1018 = lshr i64 %aw0.i965, 32
  %ap4_32.i1019 = trunc i64 %ap4.i1018 to i32
  store i32 %ap4_32.i1019, ptr %atmp.i962, align 4
  %atmp4.i1020 = getelementptr inbounds i8, ptr %atmp.i962, i64 4
  store i64 %aw1.i966, ptr %atmp4.i1020, align 4
  br label %mat_b.i980

mat_a_long.i977:                                  ; preds = %mat_a.i975
  %araw.i978 = and i64 %aw1.i966, -4
  %alptr.i979 = inttoptr i64 %araw.i978 to ptr
  br label %mat_b.i980

mat_b.i980:                                       ; preds = %mat_a_long.i977, %mat_a_short.i1017
  %aptr.i981 = phi ptr [ %atmp.i962, %mat_a_short.i1017 ], [ %alptr.i979, %mat_a_long.i977 ]
  %bshort.i982 = icmp ult i64 %blen.i968, 13
  br i1 %bshort.i982, label %mat_b_short.i1013, label %mat_b_long.i983

mat_b_short.i1013:                                ; preds = %mat_b.i980
  %bp4.i1014 = lshr i64 %var.miss_label.61.sroa.0.0, 32
  %bp4_32.i1015 = trunc i64 %bp4.i1014 to i32
  store i32 %bp4_32.i1015, ptr %btmp.i963, align 4
  %btmp4.i1016 = getelementptr inbounds i8, ptr %btmp.i963, i64 4
  store i64 %var.miss_label.61.sroa.7.0, ptr %btmp4.i1016, align 4
  br label %build.i986

mat_b_long.i983:                                  ; preds = %mat_b.i980
  %braw.i984 = and i64 %var.miss_label.61.sroa.7.0, -4
  %blptr.i985 = inttoptr i64 %braw.i984 to ptr
  br label %build.i986

build.i986:                                       ; preds = %mat_b_long.i983, %mat_b_short.i1013
  %bptr.i987 = phi ptr [ %btmp.i963, %mat_b_short.i1013 ], [ %blptr.i985, %mat_b_long.i983 ]
  %fits_sso.i988 = icmp ult i64 %tot.i973, 13
  br i1 %fits_sso.i988, label %build_sso.i1004, label %alloc_heap.i989

build_sso.i1004:                                  ; preds = %build.i986
  %out_sso8.i1005 = getelementptr inbounds i8, ptr %out_sso.i964, i64 8
  %tot32.i1006 = trunc i64 %tot.i973 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i964, i8 0, i64 16, i1 false)
  store i32 %tot32.i1006, ptr %out_sso.i964, align 8
  %sso_dst_a.i1007 = getelementptr inbounds i8, ptr %out_sso.i964, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i1007, ptr nonnull align 1 %aptr.i981, i64 %alen.i967, i1 false)
  %sso_dst_b.i1008 = getelementptr inbounds i8, ptr %sso_dst_a.i1007, i64 %alen.i967
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %sso_dst_b.i1008, ptr nonnull align 1 %bptr.i987, i64 %blen.i968, i1 false)
  %rw0.i1009 = load i64, ptr %out_sso.i964, align 8
  %rw1.i1010 = load i64, ptr %out_sso8.i1005, align 8
  %rs0.i1011 = insertvalue %ArchxStr poison, i64 %rw0.i1009, 0
  %rs1.i1012 = insertvalue %ArchxStr %rs0.i1011, i64 %rw1.i1010, 1
  br label %archx_str_concat.exit1025

alloc_heap.i989:                                  ; preds = %build.i986
  %hp.i990 = call noalias align 16 ptr @malloc(i64 %tot.i973)
  %hnull.i991 = icmp eq ptr %hp.i990, null
  br i1 %hnull.i991, label %oom.i1003, label %copy_long.i992

copy_long.i992:                                   ; preds = %alloc_heap.i989
  %hp_i.i993 = ptrtoint ptr %hp.i990 to i64
  %htagged.i994 = or disjoint i64 %hp_i.i993, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i990, ptr nonnull align 1 %aptr.i981, i64 %alen.i967, i1 false)
  %dst_b.i995 = getelementptr inbounds i8, ptr %hp.i990, i64 %alen.i967
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst_b.i995, ptr nonnull align 1 %bptr.i987, i64 %blen.i968, i1 false)
  %pref32.i996 = load i32, ptr %hp.i990, align 16
  %pref64.i997 = zext i32 %pref32.i996 to i64
  %pref_sh.i998 = shl nuw i64 %pref64.i997, 32
  %w0_out.i999 = or disjoint i64 %pref_sh.i998, %tot.i973
  %ls0.i1000 = insertvalue %ArchxStr poison, i64 %w0_out.i999, 0
  %ls1.i1001 = insertvalue %ArchxStr %ls0.i1000, i64 %htagged.i994, 1
  br label %archx_str_concat.exit1025

archx_str_concat.exit1025:                        ; preds = %copy.i1650, %ret_a_clone.i1021, %copy.i1631, %ret_b_clone.i1023, %build_sso.i1004, %copy_long.i992
  %common.ret.op.i1002 = phi %ArchxStr [ %rs1.i1012, %build_sso.i1004 ], [ %ls1.i1001, %copy_long.i992 ], [ %out.i1636, %copy.i1631 ], [ %t96.fca.1.insert, %ret_b_clone.i1023 ], [ %out.i1655, %copy.i1650 ], [ %common.ret.op.i944, %ret_a_clone.i1021 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i962)
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i963)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i964)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %tmp.i1658)
  %w0.i1659 = extractvalue %ArchxStr %common.ret.op.i1002, 0
  %w1.i1660 = extractvalue %ArchxStr %common.ret.op.i1002, 1
  %len.i1661 = and i64 %w0.i1659, 4294967295
  %short.i1662 = icmp ult i64 %len.i1661, 13
  br i1 %short.i1662, label %emit.i1683, label %emit.thread.i1663

emit.thread.i1663:                                ; preds = %archx_str_concat.exit1025
  %raw.i1664 = and i64 %w1.i1660, -4
  %lptr.i1665 = inttoptr i64 %raw.i1664 to ptr
  br label %chk_nul.i1666

emit.i1683:                                       ; preds = %archx_str_concat.exit1025
  %p4.i1684 = lshr i64 %w0.i1659, 32
  %p4_32.i1685 = trunc i64 %p4.i1684 to i32
  store i32 %p4_32.i1685, ptr %tmp.i1658, align 4
  %tmp4.i1686 = getelementptr inbounds i8, ptr %tmp.i1658, i64 4
  store i64 %w1.i1660, ptr %tmp4.i1686, align 4
  %pos.not.i1687 = icmp eq i64 %len.i1661, 0
  br i1 %pos.not.i1687, label %do_nl.i1678, label %chk_nul.i1666

chk_nul.i1666:                                    ; preds = %emit.i1683, %emit.thread.i1663
  %data3.i1667 = phi ptr [ %lptr.i1665, %emit.thread.i1663 ], [ %tmp.i1658, %emit.i1683 ]
  %nul.i1668 = call ptr @memchr(ptr nonnull %data3.i1667, i32 0, i64 %len.i1661)
  %has_nul.not.i1669 = icmp eq ptr %nul.i1668, null
  br i1 %has_nul.not.i1669, label %fast_printf.i1680, label %byte_loop.i1670

fast_printf.i1680:                                ; preds = %chk_nul.i1666
  %len32.i1681 = trunc i64 %w0.i1659 to i32
  %np.i1682 = call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.pstr.nl, i32 %len32.i1681, ptr nonnull %data3.i1667)
  br label %archx_str_print.exit1688

byte_loop.i1670:                                  ; preds = %chk_nul.i1666, %byte_loop.i1670
  %bi.i1671 = phi i64 [ %bnext.i1676, %byte_loop.i1670 ], [ 0, %chk_nul.i1666 ]
  %bp.i1672 = getelementptr inbounds i8, ptr %data3.i1667, i64 %bi.i1671
  %ch8.i1673 = load i8, ptr %bp.i1672, align 1
  %ch32.i1674 = zext i8 %ch8.i1673 to i32
  %pc.i1675 = call i32 @putchar(i32 %ch32.i1674)
  %bnext.i1676 = add nuw nsw i64 %bi.i1671, 1
  %exitcond.not.i1677 = icmp eq i64 %bnext.i1676, %len.i1661
  br i1 %exitcond.not.i1677, label %do_nl.i1678, label %byte_loop.i1670

do_nl.i1678:                                      ; preds = %byte_loop.i1670, %emit.i1683
  %nc.i1679 = call i32 @putchar(i32 10)
  br label %archx_str_print.exit1688

archx_str_print.exit1688:                         ; preds = %fast_printf.i1680, %do_nl.i1678
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %tmp.i1658)
  %tag.i88 = and i64 %w1.i1660, 1
  %owned.not.i89 = icmp eq i64 %tag.i88, 0
  %or.cond1892 = select i1 %short.i1662, i1 true, i1 %owned.not.i89
  br i1 %or.cond1892, label %archx_str_drop.exit93, label %do_free.i90

do_free.i90:                                      ; preds = %archx_str_print.exit1688
  %raw.i91 = and i64 %w1.i1660, -2
  %ptr.i92 = inttoptr i64 %raw.i91 to ptr
  call void @free(ptr %ptr.i92)
  br label %archx_str_drop.exit93

archx_str_drop.exit93:                            ; preds = %archx_str_print.exit1688, %do_free.i90
  %long.i96 = icmp ult i64 %alen.i967, 13
  %tag.i99 = and i64 %aw1.i966, 1
  %owned.not.i100 = icmp eq i64 %tag.i99, 0
  %or.cond1893 = select i1 %long.i96, i1 true, i1 %owned.not.i100
  br i1 %or.cond1893, label %archx_str_drop.exit104, label %do_free.i101

do_free.i101:                                     ; preds = %archx_str_drop.exit93
  %raw.i102 = and i64 %aw1.i966, -2
  %ptr.i103 = inttoptr i64 %raw.i102 to ptr
  call void @free(ptr %ptr.i103)
  br label %archx_str_drop.exit104

archx_str_drop.exit104:                           ; preds = %archx_str_drop.exit93, %do_free.i101
  %long.i107 = icmp ult i64 %alen.i913, 13
  %tag.i110 = and i64 %aw1.i912, 1
  %owned.not.i111 = icmp eq i64 %tag.i110, 0
  %or.cond1894 = select i1 %long.i107, i1 true, i1 %owned.not.i111
  br i1 %or.cond1894, label %archx_str_drop.exit115, label %do_free.i112

do_free.i112:                                     ; preds = %archx_str_drop.exit104
  %raw.i113 = and i64 %aw1.i912, -2
  %ptr.i114 = inttoptr i64 %raw.i113 to ptr
  call void @free(ptr %ptr.i114)
  br label %archx_str_drop.exit115

archx_str_drop.exit115:                           ; preds = %archx_str_drop.exit104, %do_free.i112
  %long.i118 = icmp ult i64 %blen.i850, 13
  %tag.i121 = and i64 %bw1.i848, 1
  %owned.not.i122 = icmp eq i64 %tag.i121, 0
  %or.cond1895 = select i1 %long.i118, i1 true, i1 %owned.not.i122
  br i1 %or.cond1895, label %archx_str_drop.exit126, label %do_free.i123

do_free.i123:                                     ; preds = %archx_str_drop.exit115
  %raw.i124 = and i64 %bw1.i848, -2
  %ptr.i125 = inttoptr i64 %raw.i124 to ptr
  call void @free(ptr %ptr.i125)
  br label %archx_str_drop.exit126

archx_str_drop.exit126:                           ; preds = %archx_str_drop.exit115, %do_free.i123
  %long.i129 = icmp ult i64 %alen.i849, 13
  %tag.i132 = and i64 %aw1.i846, 1
  %owned.not.i133 = icmp eq i64 %tag.i132, 0
  %or.cond1896 = select i1 %long.i129, i1 true, i1 %owned.not.i133
  br i1 %or.cond1896, label %archx_str_drop.exit137, label %do_free.i134

do_free.i134:                                     ; preds = %archx_str_drop.exit126
  %raw.i135 = and i64 %aw1.i846, -2
  %ptr.i136 = inttoptr i64 %raw.i135 to ptr
  call void @free(ptr %ptr.i136)
  br label %archx_str_drop.exit137

archx_str_drop.exit137:                           ; preds = %archx_str_drop.exit126, %do_free.i134
  %long.i140 = icmp ult i64 %alen.i793, 13
  %tag.i143 = and i64 %aw1.i792, 1
  %owned.not.i144 = icmp eq i64 %tag.i143, 0
  %or.cond1897 = select i1 %long.i140, i1 true, i1 %owned.not.i144
  br i1 %or.cond1897, label %archx_str_drop.exit148, label %do_free.i145

do_free.i145:                                     ; preds = %archx_str_drop.exit137
  %raw.i146 = and i64 %aw1.i792, -2
  %ptr.i147 = inttoptr i64 %raw.i146 to ptr
  call void @free(ptr %ptr.i147)
  br label %archx_str_drop.exit148

archx_str_drop.exit148:                           ; preds = %archx_str_drop.exit137, %do_free.i145
  %long.i151 = icmp ult i64 %blen.i730, 13
  %tag.i154 = and i64 %bw1.i728, 1
  %owned.not.i155 = icmp eq i64 %tag.i154, 0
  %or.cond1898 = select i1 %long.i151, i1 true, i1 %owned.not.i155
  br i1 %or.cond1898, label %archx_str_drop.exit159, label %do_free.i156

do_free.i156:                                     ; preds = %archx_str_drop.exit148
  %raw.i157 = and i64 %bw1.i728, -2
  %ptr.i158 = inttoptr i64 %raw.i157 to ptr
  call void @free(ptr %ptr.i158)
  br label %archx_str_drop.exit159

archx_str_drop.exit159:                           ; preds = %archx_str_drop.exit148, %do_free.i156
  %long.i162 = icmp ult i64 %alen.i729, 13
  %tag.i165 = and i64 %aw1.i726, 1
  %owned.not.i166 = icmp eq i64 %tag.i165, 0
  %or.cond1899 = select i1 %long.i162, i1 true, i1 %owned.not.i166
  br i1 %or.cond1899, label %archx_str_drop.exit170, label %do_free.i167

do_free.i167:                                     ; preds = %archx_str_drop.exit159
  %raw.i168 = and i64 %aw1.i726, -2
  %ptr.i169 = inttoptr i64 %raw.i168 to ptr
  call void @free(ptr %ptr.i169)
  br label %archx_str_drop.exit170

archx_str_drop.exit170:                           ; preds = %archx_str_drop.exit159, %do_free.i167
  %long.i173 = icmp ult i64 %alen.i673, 13
  %tag.i176 = and i64 %aw1.i672, 1
  %owned.not.i177 = icmp eq i64 %tag.i176, 0
  %or.cond1900 = select i1 %long.i173, i1 true, i1 %owned.not.i177
  br i1 %or.cond1900, label %archx_str_drop.exit181, label %do_free.i178

do_free.i178:                                     ; preds = %archx_str_drop.exit170
  %raw.i179 = and i64 %aw1.i672, -2
  %ptr.i180 = inttoptr i64 %raw.i179 to ptr
  call void @free(ptr %ptr.i180)
  br label %archx_str_drop.exit181

archx_str_drop.exit181:                           ; preds = %archx_str_drop.exit170, %do_free.i178
  %long.i184 = icmp ult i64 %blen.i610, 13
  %tag.i187 = and i64 %bw1.i608, 1
  %owned.not.i188 = icmp eq i64 %tag.i187, 0
  %or.cond1901 = select i1 %long.i184, i1 true, i1 %owned.not.i188
  br i1 %or.cond1901, label %archx_str_drop.exit192, label %do_free.i189

do_free.i189:                                     ; preds = %archx_str_drop.exit181
  %raw.i190 = and i64 %bw1.i608, -2
  %ptr.i191 = inttoptr i64 %raw.i190 to ptr
  call void @free(ptr %ptr.i191)
  br label %archx_str_drop.exit192

archx_str_drop.exit192:                           ; preds = %archx_str_drop.exit181, %do_free.i189
  %long.i195 = icmp ult i64 %alen.i609, 13
  %tag.i198 = and i64 %aw1.i606, 1
  %owned.not.i199 = icmp eq i64 %tag.i198, 0
  %or.cond1902 = select i1 %long.i195, i1 true, i1 %owned.not.i199
  br i1 %or.cond1902, label %archx_str_drop.exit203, label %do_free.i200

do_free.i200:                                     ; preds = %archx_str_drop.exit192
  %raw.i201 = and i64 %aw1.i606, -2
  %ptr.i202 = inttoptr i64 %raw.i201 to ptr
  call void @free(ptr %ptr.i202)
  br label %archx_str_drop.exit203

archx_str_drop.exit203:                           ; preds = %archx_str_drop.exit192, %do_free.i200
  %long.i206 = icmp ult i64 %alen.i553, 13
  %tag.i209 = and i64 %aw1.i552, 1
  %owned.not.i210 = icmp eq i64 %tag.i209, 0
  %or.cond1903 = select i1 %long.i206, i1 true, i1 %owned.not.i210
  br i1 %or.cond1903, label %archx_str_drop.exit214, label %do_free.i211

do_free.i211:                                     ; preds = %archx_str_drop.exit203
  %raw.i212 = and i64 %aw1.i552, -2
  %ptr.i213 = inttoptr i64 %raw.i212 to ptr
  call void @free(ptr %ptr.i213)
  br label %archx_str_drop.exit214

archx_str_drop.exit214:                           ; preds = %archx_str_drop.exit203, %do_free.i211
  %long.i217 = icmp ult i64 %blen.i499, 13
  %tag.i220 = and i64 %bw1.i498, 1
  %owned.not.i221 = icmp eq i64 %tag.i220, 0
  %or.cond1904 = select i1 %long.i217, i1 true, i1 %owned.not.i221
  br i1 %or.cond1904, label %archx_str_drop.exit225, label %do_free.i222

do_free.i222:                                     ; preds = %archx_str_drop.exit214
  %raw.i223 = and i64 %bw1.i498, -2
  %ptr.i224 = inttoptr i64 %raw.i223 to ptr
  call void @free(ptr %ptr.i224)
  br label %archx_str_drop.exit225

archx_str_drop.exit225:                           ; preds = %archx_str_drop.exit214, %do_free.i222
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i1690)
  %n32.i1691 = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i1690, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 %var.acc.0.1.i)
  %len.i1692 = sext i32 %n32.i1691 to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i1689)
  %z.i.i1693 = icmp slt i32 %n32.i1691, 1
  br i1 %z.i.i1693, label %archx_str_from_int.exit1717, label %chk_sso.i.i1694

oom.i.i1709:                                      ; preds = %alloc_heap.i.i1696
  call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i1694:                                  ; preds = %archx_str_drop.exit225
  %short.i.i1695 = icmp ult i32 %n32.i1691, 13
  br i1 %short.i.i1695, label %pack_sso.i.i1710, label %alloc_heap.i.i1696

pack_sso.i.i1710:                                 ; preds = %chk_sso.i.i1694
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i1689, i8 0, i64 16, i1 false)
  store i32 %n32.i1691, ptr %sso.i.i1689, align 8
  %sso.i.i1689.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i1689, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i1689.4.sroa_idx, ptr nonnull align 8 %buf.i1690, i64 %len.i1692, i1 false)
  %sso.i.i1689.0.sso.i.i1689.0.sso.i.i1689.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1712 = load i64, ptr %sso.i.i1689, align 8
  %sso.i.i1689.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i1689, i64 8
  %sso.i.i1689.8.sso.i.i1689.8.sso.i.i1689.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i1714 = load i64, ptr %sso.i.i1689.8.sroa_idx, align 8
  %ss0.i.i1715 = insertvalue %ArchxStr poison, i64 %sso.i.i1689.0.sso.i.i1689.0.sso.i.i1689.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1712, 0
  %ss1.i.i1716 = insertvalue %ArchxStr %ss0.i.i1715, i64 %sso.i.i1689.8.sso.i.i1689.8.sso.i.i1689.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i1714, 1
  br label %archx_str_from_int.exit1717

alloc_heap.i.i1696:                               ; preds = %chk_sso.i.i1694
  %hp.i.i1697 = call noalias align 16 ptr @malloc(i64 %len.i1692)
  %hnull.i.i1698 = icmp eq ptr %hp.i.i1697, null
  br i1 %hnull.i.i1698, label %oom.i.i1709, label %copy_long.i.i1699

copy_long.i.i1699:                                ; preds = %alloc_heap.i.i1696
  %hp_i.i.i1700 = ptrtoint ptr %hp.i.i1697 to i64
  %htagged.i.i1701 = or disjoint i64 %hp_i.i.i1700, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i1697, ptr nonnull align 8 %buf.i1690, i64 %len.i1692, i1 false)
  %pref32.i.i1702 = load i32, ptr %hp.i.i1697, align 16
  %pref64.i.i1703 = zext i32 %pref32.i.i1702 to i64
  %pref_sh.i.i1704 = shl nuw i64 %pref64.i.i1703, 32
  %w0_out.i.i1705 = or disjoint i64 %pref_sh.i.i1704, %len.i1692
  %ls0.i.i1706 = insertvalue %ArchxStr poison, i64 %w0_out.i.i1705, 0
  %ls1.i.i1707 = insertvalue %ArchxStr %ls0.i.i1706, i64 %htagged.i.i1701, 1
  br label %archx_str_from_int.exit1717

archx_str_from_int.exit1717:                      ; preds = %archx_str_drop.exit225, %pack_sso.i.i1710, %copy_long.i.i1699
  %common.ret.op.i.i1708 = phi %ArchxStr [ %ss1.i.i1716, %pack_sso.i.i1710 ], [ %ls1.i.i1707, %copy_long.i.i1699 ], [ zeroinitializer, %archx_str_drop.exit225 ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i1689)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %buf.i1690)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i1027)
  %bw0.i1029 = extractvalue %ArchxStr %common.ret.op.i.i1708, 0
  %bw1.i1030 = extractvalue %ArchxStr %common.ret.op.i.i1708, 1
  %blen.i1031 = and i64 %bw0.i1029, 4294967295
  %bz.i1033 = icmp eq i64 %blen.i1031, 0
  br i1 %bz.i1033, label %archx_str_concat.exit1078, label %calc_tot.i1034

calc_tot.i1034:                                   ; preds = %archx_str_from_int.exit1717
  %tot.i1035 = add nuw nsw i64 %blen.i1031, 15
  %too_big.i1036 = icmp ugt i64 %blen.i1031, 2147483632
  br i1 %too_big.i1036, label %oom.i1062, label %mat_a.i1037

oom.i1062:                                        ; preds = %alloc_heap.i1048, %calc_tot.i1034
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i1037:                                      ; preds = %calc_tot.i1034
  %bshort.i1041 = icmp ult i64 %blen.i1031, 13
  br i1 %bshort.i1041, label %mat_b_short.i1072, label %mat_b_long.i1042

mat_b_short.i1072:                                ; preds = %mat_a.i1037
  %bp4.i1073 = lshr i64 %bw0.i1029, 32
  %bp4_32.i1074 = trunc i64 %bp4.i1073 to i32
  store i32 %bp4_32.i1074, ptr %btmp.i1027, align 4
  %btmp4.i1075 = getelementptr inbounds i8, ptr %btmp.i1027, i64 4
  store i64 %bw1.i1030, ptr %btmp4.i1075, align 4
  br label %alloc_heap.i1048

mat_b_long.i1042:                                 ; preds = %mat_a.i1037
  %braw.i1043 = and i64 %bw1.i1030, -4
  %blptr.i1044 = inttoptr i64 %braw.i1043 to ptr
  br label %alloc_heap.i1048

alloc_heap.i1048:                                 ; preds = %mat_b_short.i1072, %mat_b_long.i1042
  %bptr.i1046 = phi ptr [ %btmp.i1027, %mat_b_short.i1072 ], [ %blptr.i1044, %mat_b_long.i1042 ]
  %hp.i1049 = call noalias align 16 ptr @malloc(i64 %tot.i1035)
  %hnull.i1050 = icmp eq ptr %hp.i1049, null
  br i1 %hnull.i1050, label %oom.i1062, label %copy_long.i1051

copy_long.i1051:                                  ; preds = %alloc_heap.i1048
  %hp_i.i1052 = ptrtoint ptr %hp.i1049 to i64
  %htagged.i1053 = or disjoint i64 %hp_i.i1052, 1
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(15) %hp.i1049, ptr noundef nonnull align 4 dereferenceable(15) @.str.3, i64 15, i1 false)
  %dst_b.i1054 = getelementptr inbounds i8, ptr %hp.i1049, i64 15
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst_b.i1054, ptr nonnull align 1 %bptr.i1046, i64 %blen.i1031, i1 false)
  %w0_out.i1058 = or disjoint i64 %tot.i1035, 7166460027832631296
  %ls0.i1059 = insertvalue %ArchxStr poison, i64 %w0_out.i1058, 0
  %ls1.i1060 = insertvalue %ArchxStr %ls0.i1059, i64 %htagged.i1053, 1
  br label %archx_str_concat.exit1078

archx_str_concat.exit1078:                        ; preds = %archx_str_from_int.exit1717, %copy_long.i1051
  %common.ret.op.i1061 = phi %ArchxStr [ %ls1.i1060, %copy_long.i1051 ], [ { i64 7166460027832631311, i64 ptrtoint (ptr @.str.3 to i64) }, %archx_str_from_int.exit1717 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i1027)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %tmp.i1720)
  %w0.i1721 = extractvalue %ArchxStr %common.ret.op.i1061, 0
  %w1.i1722 = extractvalue %ArchxStr %common.ret.op.i1061, 1
  %len.i1723 = and i64 %w0.i1721, 4294967295
  %short.i1724 = icmp ult i64 %len.i1723, 13
  br i1 %short.i1724, label %emit.i1745, label %emit.thread.i1725

emit.thread.i1725:                                ; preds = %archx_str_concat.exit1078
  %raw.i1726 = and i64 %w1.i1722, -4
  %lptr.i1727 = inttoptr i64 %raw.i1726 to ptr
  br label %chk_nul.i1728

emit.i1745:                                       ; preds = %archx_str_concat.exit1078
  %p4.i1746 = lshr i64 %w0.i1721, 32
  %p4_32.i1747 = trunc i64 %p4.i1746 to i32
  store i32 %p4_32.i1747, ptr %tmp.i1720, align 4
  %tmp4.i1748 = getelementptr inbounds i8, ptr %tmp.i1720, i64 4
  store i64 %w1.i1722, ptr %tmp4.i1748, align 4
  %pos.not.i1749 = icmp eq i64 %len.i1723, 0
  br i1 %pos.not.i1749, label %do_nl.i1740, label %chk_nul.i1728

chk_nul.i1728:                                    ; preds = %emit.i1745, %emit.thread.i1725
  %data3.i1729 = phi ptr [ %lptr.i1727, %emit.thread.i1725 ], [ %tmp.i1720, %emit.i1745 ]
  %nul.i1730 = call ptr @memchr(ptr nonnull %data3.i1729, i32 0, i64 %len.i1723)
  %has_nul.not.i1731 = icmp eq ptr %nul.i1730, null
  br i1 %has_nul.not.i1731, label %fast_printf.i1742, label %byte_loop.i1732

fast_printf.i1742:                                ; preds = %chk_nul.i1728
  %len32.i1743 = trunc i64 %w0.i1721 to i32
  %np.i1744 = call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.pstr.nl, i32 %len32.i1743, ptr nonnull %data3.i1729)
  br label %archx_str_print.exit1750

byte_loop.i1732:                                  ; preds = %chk_nul.i1728, %byte_loop.i1732
  %bi.i1733 = phi i64 [ %bnext.i1738, %byte_loop.i1732 ], [ 0, %chk_nul.i1728 ]
  %bp.i1734 = getelementptr inbounds i8, ptr %data3.i1729, i64 %bi.i1733
  %ch8.i1735 = load i8, ptr %bp.i1734, align 1
  %ch32.i1736 = zext i8 %ch8.i1735 to i32
  %pc.i1737 = call i32 @putchar(i32 %ch32.i1736)
  %bnext.i1738 = add nuw nsw i64 %bi.i1733, 1
  %exitcond.not.i1739 = icmp eq i64 %bnext.i1738, %len.i1723
  br i1 %exitcond.not.i1739, label %do_nl.i1740, label %byte_loop.i1732

do_nl.i1740:                                      ; preds = %byte_loop.i1732, %emit.i1745
  %nc.i1741 = call i32 @putchar(i32 10)
  br label %archx_str_print.exit1750

archx_str_print.exit1750:                         ; preds = %fast_printf.i1742, %do_nl.i1740
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %tmp.i1720)
  %tag.i231 = and i64 %w1.i1722, 1
  %owned.not.i232 = icmp eq i64 %tag.i231, 0
  %or.cond1905 = select i1 %short.i1724, i1 true, i1 %owned.not.i232
  br i1 %or.cond1905, label %archx_str_drop.exit236, label %do_free.i233

do_free.i233:                                     ; preds = %archx_str_print.exit1750
  %raw.i234 = and i64 %w1.i1722, -2
  %ptr.i235 = inttoptr i64 %raw.i234 to ptr
  call void @free(ptr %ptr.i235)
  br label %archx_str_drop.exit236

archx_str_drop.exit236:                           ; preds = %archx_str_print.exit1750, %do_free.i233
  %long.i239 = icmp ult i64 %blen.i1031, 13
  %tag.i242 = and i64 %bw1.i1030, 1
  %owned.not.i243 = icmp eq i64 %tag.i242, 0
  %or.cond1906 = select i1 %long.i239, i1 true, i1 %owned.not.i243
  br i1 %or.cond1906, label %archx_str_drop.exit247, label %do_free.i244

do_free.i244:                                     ; preds = %archx_str_drop.exit236
  %raw.i245 = and i64 %bw1.i1030, -2
  %ptr.i246 = inttoptr i64 %raw.i245 to ptr
  call void @free(ptr %ptr.i246)
  br label %archx_str_drop.exit247

archx_str_drop.exit247:                           ; preds = %archx_str_drop.exit236, %do_free.i244
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i1752)
  %n32.i1753 = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i1752, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 %t1119.i)
  %len.i1754 = sext i32 %n32.i1753 to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i1751)
  %z.i.i1755 = icmp slt i32 %n32.i1753, 1
  br i1 %z.i.i1755, label %archx_str_from_int.exit1779, label %chk_sso.i.i1756

oom.i.i1771:                                      ; preds = %alloc_heap.i.i1758
  call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i1756:                                  ; preds = %archx_str_drop.exit247
  %short.i.i1757 = icmp ult i32 %n32.i1753, 13
  br i1 %short.i.i1757, label %pack_sso.i.i1772, label %alloc_heap.i.i1758

pack_sso.i.i1772:                                 ; preds = %chk_sso.i.i1756
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i1751, i8 0, i64 16, i1 false)
  store i32 %n32.i1753, ptr %sso.i.i1751, align 8
  %sso.i.i1751.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i1751, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i1751.4.sroa_idx, ptr nonnull align 8 %buf.i1752, i64 %len.i1754, i1 false)
  %sso.i.i1751.0.sso.i.i1751.0.sso.i.i1751.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1774 = load i64, ptr %sso.i.i1751, align 8
  %sso.i.i1751.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i1751, i64 8
  %sso.i.i1751.8.sso.i.i1751.8.sso.i.i1751.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i1776 = load i64, ptr %sso.i.i1751.8.sroa_idx, align 8
  %ss0.i.i1777 = insertvalue %ArchxStr poison, i64 %sso.i.i1751.0.sso.i.i1751.0.sso.i.i1751.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1774, 0
  %ss1.i.i1778 = insertvalue %ArchxStr %ss0.i.i1777, i64 %sso.i.i1751.8.sso.i.i1751.8.sso.i.i1751.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i1776, 1
  br label %archx_str_from_int.exit1779

alloc_heap.i.i1758:                               ; preds = %chk_sso.i.i1756
  %hp.i.i1759 = call noalias align 16 ptr @malloc(i64 %len.i1754)
  %hnull.i.i1760 = icmp eq ptr %hp.i.i1759, null
  br i1 %hnull.i.i1760, label %oom.i.i1771, label %copy_long.i.i1761

copy_long.i.i1761:                                ; preds = %alloc_heap.i.i1758
  %hp_i.i.i1762 = ptrtoint ptr %hp.i.i1759 to i64
  %htagged.i.i1763 = or disjoint i64 %hp_i.i.i1762, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i1759, ptr nonnull align 8 %buf.i1752, i64 %len.i1754, i1 false)
  %pref32.i.i1764 = load i32, ptr %hp.i.i1759, align 16
  %pref64.i.i1765 = zext i32 %pref32.i.i1764 to i64
  %pref_sh.i.i1766 = shl nuw i64 %pref64.i.i1765, 32
  %w0_out.i.i1767 = or disjoint i64 %pref_sh.i.i1766, %len.i1754
  %ls0.i.i1768 = insertvalue %ArchxStr poison, i64 %w0_out.i.i1767, 0
  %ls1.i.i1769 = insertvalue %ArchxStr %ls0.i.i1768, i64 %htagged.i.i1763, 1
  br label %archx_str_from_int.exit1779

archx_str_from_int.exit1779:                      ; preds = %archx_str_drop.exit247, %pack_sso.i.i1772, %copy_long.i.i1761
  %common.ret.op.i.i1770 = phi %ArchxStr [ %ss1.i.i1778, %pack_sso.i.i1772 ], [ %ls1.i.i1769, %copy_long.i.i1761 ], [ zeroinitializer, %archx_str_drop.exit247 ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i1751)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %buf.i1752)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i1080)
  %bw0.i1082 = extractvalue %ArchxStr %common.ret.op.i.i1770, 0
  %bw1.i1083 = extractvalue %ArchxStr %common.ret.op.i.i1770, 1
  %blen.i1084 = and i64 %bw0.i1082, 4294967295
  %bz.i1086 = icmp eq i64 %blen.i1084, 0
  br i1 %bz.i1086, label %archx_str_concat.exit1132, label %calc_tot.i1087

calc_tot.i1087:                                   ; preds = %archx_str_from_int.exit1779
  %tot.i1088 = add nuw nsw i64 %blen.i1084, 9
  %too_big.i1089 = icmp ugt i64 %blen.i1084, 2147483638
  br i1 %too_big.i1089, label %oom.i1116, label %mat_a.i1090

oom.i1116:                                        ; preds = %alloc_heap.i1102, %calc_tot.i1087
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i1090:                                      ; preds = %calc_tot.i1087
  %bshort.i1095 = icmp ult i64 %blen.i1084, 13
  br i1 %bshort.i1095, label %build.i1099, label %build.i1099.thread

build.i1099.thread:                               ; preds = %mat_a.i1090
  %braw.i1097 = and i64 %bw1.i1083, -4
  %blptr.i1098 = inttoptr i64 %braw.i1097 to ptr
  br label %alloc_heap.i1102

build.i1099:                                      ; preds = %mat_a.i1090
  %bp4.i1127 = lshr i64 %bw0.i1082, 32
  %bp4_32.i1128 = trunc i64 %bp4.i1127 to i32
  store i32 %bp4_32.i1128, ptr %btmp.i1080, align 4
  %btmp4.i1129 = getelementptr inbounds i8, ptr %btmp.i1080, i64 4
  store i64 %bw1.i1083, ptr %btmp4.i1129, align 4
  %fits_sso.i1101 = icmp ult i64 %blen.i1084, 4
  br i1 %fits_sso.i1101, label %build_sso.i1117, label %alloc_heap.i1102

build_sso.i1117:                                  ; preds = %build.i1099
  store i24 0, ptr %out_sso.i1081.sroa.6.sroa.5.sroa.0, align 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %out_sso.i1081.sroa.6.sroa.5.sroa.0, ptr nonnull align 4 %btmp.i1080, i64 %blen.i1084, i1 false)
  %out_sso.i1081.sroa.0.sroa.0.0.insert.insert = or disjoint i64 %tot.i1088, 7309458124979568640
  %out_sso.i1081.sroa.6.sroa.5.sroa.0.0.out_sso.i1081.sroa.6.sroa.5.sroa.0.0.out_sso.i1081.sroa.6.sroa.5.sroa.0.0.out_sso.i1081.sroa.6.sroa.5.sroa.0.0.out_sso.i1081.sroa.6.sroa.5.0.out_sso.i1081.sroa.6.8.rw1.i1123 = load i24, ptr %out_sso.i1081.sroa.6.sroa.5.sroa.0, align 4
  %out_sso.i1081.sroa.6.sroa.5.0.insert.ext = zext i24 %out_sso.i1081.sroa.6.sroa.5.sroa.0.0.out_sso.i1081.sroa.6.sroa.5.sroa.0.0.out_sso.i1081.sroa.6.sroa.5.sroa.0.0.out_sso.i1081.sroa.6.sroa.5.sroa.0.0.out_sso.i1081.sroa.6.sroa.5.0.out_sso.i1081.sroa.6.8.rw1.i1123 to i64
  %out_sso.i1081.sroa.6.sroa.5.0.insert.shift = shl nuw i64 %out_sso.i1081.sroa.6.sroa.5.0.insert.ext, 40
  %out_sso.i1081.sroa.6.sroa.0.0.insert.insert = or disjoint i64 %out_sso.i1081.sroa.6.sroa.5.0.insert.shift, 263694739820
  %rs0.i1124 = insertvalue %ArchxStr poison, i64 %out_sso.i1081.sroa.0.sroa.0.0.insert.insert, 0
  %rs1.i1125 = insertvalue %ArchxStr %rs0.i1124, i64 %out_sso.i1081.sroa.6.sroa.0.0.insert.insert, 1
  br label %archx_str_concat.exit1132

alloc_heap.i1102:                                 ; preds = %build.i1099.thread, %build.i1099
  %bptr.i11001993 = phi ptr [ %blptr.i1098, %build.i1099.thread ], [ %btmp.i1080, %build.i1099 ]
  %hp.i1103 = call noalias align 16 ptr @malloc(i64 %tot.i1088)
  %hnull.i1104 = icmp eq ptr %hp.i1103, null
  br i1 %hnull.i1104, label %oom.i1116, label %copy_long.i1105

copy_long.i1105:                                  ; preds = %alloc_heap.i1102
  %hp_i.i1106 = ptrtoint ptr %hp.i1103 to i64
  %htagged.i1107 = or disjoint i64 %hp_i.i1106, 1
  store i32 1701865840, ptr %hp.i1103, align 16
  %atmp.i1079.sroa.5.0.hp.i1103.sroa_idx = getelementptr inbounds i8, ptr %hp.i1103, i64 4
  store i40 263694739820, ptr %atmp.i1079.sroa.5.0.hp.i1103.sroa_idx, align 4
  %dst_b.i1108 = getelementptr inbounds i8, ptr %hp.i1103, i64 9
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst_b.i1108, ptr nonnull align 1 %bptr.i11001993, i64 %blen.i1084, i1 false)
  %w0_out.i1112 = or disjoint i64 %tot.i1088, 7309458124979568640
  %ls0.i1113 = insertvalue %ArchxStr poison, i64 %w0_out.i1112, 0
  %ls1.i1114 = insertvalue %ArchxStr %ls0.i1113, i64 %htagged.i1107, 1
  br label %archx_str_concat.exit1132

archx_str_concat.exit1132:                        ; preds = %archx_str_from_int.exit1779, %build_sso.i1117, %copy_long.i1105
  %common.ret.op.i1115 = phi %ArchxStr [ %rs1.i1125, %build_sso.i1117 ], [ %ls1.i1114, %copy_long.i1105 ], [ { i64 7309458124979568649, i64 263694739820 }, %archx_str_from_int.exit1779 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i1080)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %tmp.i1781)
  %w0.i1782 = extractvalue %ArchxStr %common.ret.op.i1115, 0
  %w1.i1783 = extractvalue %ArchxStr %common.ret.op.i1115, 1
  %len.i1784 = and i64 %w0.i1782, 4294967295
  %short.i1785 = icmp ult i64 %len.i1784, 13
  br i1 %short.i1785, label %emit.i1806, label %emit.thread.i1786

emit.thread.i1786:                                ; preds = %archx_str_concat.exit1132
  %raw.i1787 = and i64 %w1.i1783, -4
  %lptr.i1788 = inttoptr i64 %raw.i1787 to ptr
  br label %chk_nul.i1789

emit.i1806:                                       ; preds = %archx_str_concat.exit1132
  %p4.i1807 = lshr i64 %w0.i1782, 32
  %p4_32.i1808 = trunc i64 %p4.i1807 to i32
  store i32 %p4_32.i1808, ptr %tmp.i1781, align 4
  %tmp4.i1809 = getelementptr inbounds i8, ptr %tmp.i1781, i64 4
  store i64 %w1.i1783, ptr %tmp4.i1809, align 4
  %pos.not.i1810 = icmp eq i64 %len.i1784, 0
  br i1 %pos.not.i1810, label %do_nl.i1801, label %chk_nul.i1789

chk_nul.i1789:                                    ; preds = %emit.i1806, %emit.thread.i1786
  %data3.i1790 = phi ptr [ %lptr.i1788, %emit.thread.i1786 ], [ %tmp.i1781, %emit.i1806 ]
  %nul.i1791 = call ptr @memchr(ptr nonnull %data3.i1790, i32 0, i64 %len.i1784)
  %has_nul.not.i1792 = icmp eq ptr %nul.i1791, null
  br i1 %has_nul.not.i1792, label %fast_printf.i1803, label %byte_loop.i1793

fast_printf.i1803:                                ; preds = %chk_nul.i1789
  %len32.i1804 = trunc i64 %w0.i1782 to i32
  %np.i1805 = call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.pstr.nl, i32 %len32.i1804, ptr nonnull %data3.i1790)
  br label %archx_str_print.exit1811

byte_loop.i1793:                                  ; preds = %chk_nul.i1789, %byte_loop.i1793
  %bi.i1794 = phi i64 [ %bnext.i1799, %byte_loop.i1793 ], [ 0, %chk_nul.i1789 ]
  %bp.i1795 = getelementptr inbounds i8, ptr %data3.i1790, i64 %bi.i1794
  %ch8.i1796 = load i8, ptr %bp.i1795, align 1
  %ch32.i1797 = zext i8 %ch8.i1796 to i32
  %pc.i1798 = call i32 @putchar(i32 %ch32.i1797)
  %bnext.i1799 = add nuw nsw i64 %bi.i1794, 1
  %exitcond.not.i1800 = icmp eq i64 %bnext.i1799, %len.i1784
  br i1 %exitcond.not.i1800, label %do_nl.i1801, label %byte_loop.i1793

do_nl.i1801:                                      ; preds = %byte_loop.i1793, %emit.i1806
  %nc.i1802 = call i32 @putchar(i32 10)
  br label %archx_str_print.exit1811

archx_str_print.exit1811:                         ; preds = %fast_printf.i1803, %do_nl.i1801
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %tmp.i1781)
  %tag.i253 = and i64 %w1.i1783, 1
  %owned.not.i254 = icmp eq i64 %tag.i253, 0
  %or.cond1907 = select i1 %short.i1785, i1 true, i1 %owned.not.i254
  br i1 %or.cond1907, label %archx_str_drop.exit258, label %do_free.i255

do_free.i255:                                     ; preds = %archx_str_print.exit1811
  %raw.i256 = and i64 %w1.i1783, -2
  %ptr.i257 = inttoptr i64 %raw.i256 to ptr
  call void @free(ptr %ptr.i257)
  br label %archx_str_drop.exit258

archx_str_drop.exit258:                           ; preds = %archx_str_print.exit1811, %do_free.i255
  %long.i261 = icmp ult i64 %blen.i1084, 13
  %tag.i264 = and i64 %bw1.i1083, 1
  %owned.not.i265 = icmp eq i64 %tag.i264, 0
  %or.cond1908 = select i1 %long.i261, i1 true, i1 %owned.not.i265
  br i1 %or.cond1908, label %archx_str_drop.exit280, label %do_free.i266

do_free.i266:                                     ; preds = %archx_str_drop.exit258
  %raw.i267 = and i64 %bw1.i1083, -2
  %ptr.i268 = inttoptr i64 %raw.i267 to ptr
  call void @free(ptr %ptr.i268)
  br label %archx_str_drop.exit280

archx_str_drop.exit280:                           ; preds = %do_free.i266, %archx_str_drop.exit258
  call void @free(ptr %dst.i708.i)
  call void @free(ptr %t7)
  %long.i282 = icmp ult i64 %blen.i968, 13
  %tag.i284 = and i64 %var.miss_label.61.sroa.7.0, 1
  %owned.not.i285 = icmp eq i64 %tag.i284, 0
  %or.cond1909 = select i1 %long.i282, i1 true, i1 %owned.not.i285
  br i1 %or.cond1909, label %archx_str_drop.exit289, label %do_free.i286

do_free.i286:                                     ; preds = %archx_str_drop.exit280
  %raw.i287 = and i64 %var.miss_label.61.sroa.7.0, -2
  %ptr.i288 = inttoptr i64 %raw.i287 to ptr
  call void @free(ptr %ptr.i288)
  br label %archx_str_drop.exit289

archx_str_drop.exit289:                           ; preds = %archx_str_drop.exit280, %do_free.i286
  ret i32 0
}

; Function Attrs: noinline nounwind
define private fastcc nonnull align 16 ptr @archx_region_alloc_slow(ptr nocapture %reg, i64 %aligned) unnamed_addr #1 {
entry:
  %body_sz = tail call i64 @llvm.smax.i64(i64 %aligned, i64 65536)
  %ovf_chk = icmp sgt i64 %aligned, 9223372036854775791
  br i1 %ovf_chk, label %oom, label %do_malloc

do_malloc:                                        ; preds = %entry
  %tot = add nuw nsw i64 %body_sz, 16
  %blk = tail call noalias align 16 ptr @malloc(i64 %tot)
  %isnull = icmp eq ptr %blk, null
  br i1 %isnull, label %oom, label %ok

oom:                                              ; preds = %do_malloc, %entry
  tail call fastcc void @archx_oom_fail()
  unreachable

ok:                                               ; preds = %do_malloc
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
  %puts = tail call i32 @puts(ptr nonnull dereferenceable(1) @str.1)
  tail call void @exit(i32 101)
  unreachable
}

; Function Attrs: cold noreturn nounwind
define private fastcc void @archx_oom_fail() unnamed_addr #2 {
entry:
  %puts = tail call i32 @puts(ptr nonnull dereferenceable(1) @str.2)
  tail call void @exit(i32 101)
  unreachable
}

; Function Attrs: nofree nounwind
declare noundef i32 @printf(ptr nocapture noundef readonly, ...) local_unnamed_addr #3

; Function Attrs: mustprogress nofree nounwind willreturn allockind("alloc,uninitialized") allocsize(0) memory(inaccessiblemem: readwrite)
declare noalias noundef ptr @malloc(i64 noundef) local_unnamed_addr #4

; Function Attrs: mustprogress nofree nounwind willreturn allockind("alloc,zeroed") allocsize(0,1) memory(inaccessiblemem: readwrite)
declare noalias noundef ptr @calloc(i64 noundef, i64 noundef) local_unnamed_addr #5

; Function Attrs: mustprogress nounwind willreturn allockind("realloc") allocsize(1) memory(argmem: readwrite, inaccessiblemem: readwrite)
declare noalias noundef ptr @realloc(ptr allocptr nocapture, i64 noundef) local_unnamed_addr #6

; Function Attrs: mustprogress nounwind willreturn allockind("free") memory(argmem: readwrite, inaccessiblemem: readwrite)
declare void @free(ptr allocptr nocapture noundef) local_unnamed_addr #7

; Function Attrs: mustprogress nocallback nofree nounwind willreturn memory(argmem: write)
declare void @llvm.memset.p0.i64(ptr nocapture writeonly, i8, i64, i1 immarg) #8

; Function Attrs: mustprogress nocallback nofree nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i64, i1 immarg) #9

; Function Attrs: mustprogress nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare { i64, i1 } @llvm.smul.with.overflow.i64(i64, i64) #10

; Function Attrs: mustprogress nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare { i64, i1 } @llvm.sadd.with.overflow.i64(i64, i64) #10

; Function Attrs: mustprogress nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare { i64, i1 } @llvm.ssub.with.overflow.i64(i64, i64) #10

; Function Attrs: mustprogress nofree nounwind willreturn memory(argmem: read)
declare ptr @memchr(ptr nocapture, i32, i64) local_unnamed_addr #11

; Function Attrs: nofree nounwind
declare noundef i32 @putchar(i32 noundef) local_unnamed_addr #3

; Function Attrs: cold noreturn nounwind
declare void @exit(i32) local_unnamed_addr #2

; Function Attrs: nofree nounwind
declare noundef i32 @sprintf(ptr noalias nocapture noundef writeonly, ptr nocapture noundef readonly, ...) local_unnamed_addr #3

; Function Attrs: mustprogress nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare double @llvm.sqrt.f64(double) #10

; Function Attrs: mustprogress nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.fptosi.sat.i64.f64(double) #10

; Function Attrs: noinline nounwind
define private fastcc void @archx_dict_grow(ptr nocapture %hdr) unnamed_addr #1 {
entry:
  %sso.i71.i.i.i.i = alloca [16 x i8], align 8
  %btmp.i35.i.i.i = alloca [12 x i8], align 4
  %mask_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i64 0, i32 2
  %reg_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i64 0, i32 3
  %ctrl_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i64 0, i32 4
  %keys_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i64 0, i32 5
  %vals_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i64 0, i32 6
  %meta_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i64 0, i32 7
  %len = load i64, ptr %hdr, align 8
  %old_mask = load i64, ptr %mask_p, align 8
  %reg = load ptr, ptr %reg_p, align 8
  %old_ctrl = load ptr, ptr %ctrl_p, align 8
  %old_keys = load ptr, ptr %keys_p, align 8
  %old_vals = load ptr, ptr %vals_p, align 8
  %meta = load i64, ptr %meta_p, align 8
  %ksz_sh = lshr i64 %meta, 8
  %ksz = and i64 %ksz_sh, 16777215
  %vsz = lshr i64 %meta, 32
  %uninit = icmp eq ptr %old_ctrl, null
  %old_scap = shl i64 %old_mask, 1
  %dbl_scap = add i64 %old_scap, 2
  %new_scap = select i1 %uninit, i64 16, i64 %dbl_scap
  %new_mask = add i64 %new_scap, -1
  %sc7 = mul i64 %new_scap, 7
  %new_dcap = lshr i64 %sc7, 3
  %c_mul = mul i64 %new_scap, 5
  %ctrl_bytes = add i64 %c_mul, 16
  %ctrl_init_len = add i64 %new_scap, 16
  %k_bytes = mul i64 %ksz, %new_dcap
  %v_bytes = mul i64 %new_dcap, %vsz
  %has_vals.not = icmp ult i64 %meta, 4294967296
  %in_reg.not = icmp eq ptr %reg, null
  br i1 %in_reg.not, label %grow_heap, label %grow_reg

grow_reg:                                         ; preds = %entry
  %z.i21 = icmp slt i64 %ctrl_bytes, 1
  %sz.i22 = select i1 %z.i21, i64 16, i64 %ctrl_bytes
  %too_big.i23 = icmp sgt i64 %sz.i22, 9223372036854775776
  br i1 %too_big.i23, label %oom.i39, label %align_ok.i24

oom.i39:                                          ; preds = %grow_reg
  tail call fastcc void @archx_oom_fail()
  unreachable

align_ok.i24:                                     ; preds = %grow_reg
  %a1.i25 = add nuw nsw i64 %sz.i22, 15
  %aligned.i26 = and i64 %a1.i25, -16
  %end_slot.i27 = getelementptr inbounds %ArchxRegion, ptr %reg, i64 0, i32 1
  %cur.i28 = load ptr, ptr %reg, align 8
  %end.i29 = load ptr, ptr %end_slot.i27, align 8
  %cur_i.i30 = ptrtoint ptr %cur.i28 to i64
  %end_i.i31 = ptrtoint ptr %end.i29 to i64
  %rem.i32 = sub i64 %end_i.i31, %cur_i.i30
  %fits.not.i33 = icmp slt i64 %rem.i32, %aligned.i26
  br i1 %fits.not.i33, label %fallback.i37, label %fast.i34

fast.i34:                                         ; preds = %align_ok.i24
  %next.i35 = getelementptr inbounds i8, ptr %cur.i28, i64 %aligned.i26
  store ptr %next.i35, ptr %reg, align 8
  br label %archx_region_alloc.exit40

fallback.i37:                                     ; preds = %align_ok.i24
  %res.i38 = tail call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %reg, i64 %aligned.i26)
  br label %archx_region_alloc.exit40

archx_region_alloc.exit40:                        ; preds = %fast.i34, %fallback.i37
  %common.ret.op.i36 = phi ptr [ %cur.i28, %fast.i34 ], [ %res.i38, %fallback.i37 ]
  %z.i1 = icmp slt i64 %k_bytes, 1
  %sz.i2 = select i1 %z.i1, i64 16, i64 %k_bytes
  %too_big.i3 = icmp sgt i64 %sz.i2, 9223372036854775776
  br i1 %too_big.i3, label %oom.i19, label %align_ok.i4

oom.i19:                                          ; preds = %archx_region_alloc.exit40
  tail call fastcc void @archx_oom_fail()
  unreachable

align_ok.i4:                                      ; preds = %archx_region_alloc.exit40
  %a1.i5 = add nuw nsw i64 %sz.i2, 15
  %aligned.i6 = and i64 %a1.i5, -16
  %cur.i8 = load ptr, ptr %reg, align 8
  %end.i9 = load ptr, ptr %end_slot.i27, align 8
  %cur_i.i10 = ptrtoint ptr %cur.i8 to i64
  %end_i.i11 = ptrtoint ptr %end.i9 to i64
  %rem.i12 = sub i64 %end_i.i11, %cur_i.i10
  %fits.not.i13 = icmp slt i64 %rem.i12, %aligned.i6
  br i1 %fits.not.i13, label %fallback.i17, label %fast.i14

fast.i14:                                         ; preds = %align_ok.i4
  %next.i15 = getelementptr inbounds i8, ptr %cur.i8, i64 %aligned.i6
  store ptr %next.i15, ptr %reg, align 8
  br label %archx_region_alloc.exit20

fallback.i17:                                     ; preds = %align_ok.i4
  %res.i18 = tail call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %reg, i64 %aligned.i6)
  br label %archx_region_alloc.exit20

archx_region_alloc.exit20:                        ; preds = %fast.i14, %fallback.i17
  %common.ret.op.i16 = phi ptr [ %cur.i8, %fast.i14 ], [ %res.i18, %fallback.i17 ]
  %has_old_k = icmp sgt i64 %len, 0
  br i1 %has_old_k, label %rk_copy, label %rk_done

rk_copy:                                          ; preds = %archx_region_alloc.exit20
  %old_kb = mul i64 %ksz, %len
  tail call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %common.ret.op.i16, ptr nonnull align 8 %old_keys, i64 %old_kb, i1 false)
  br label %rk_done

rk_done:                                          ; preds = %rk_copy, %archx_region_alloc.exit20
  br i1 %has_vals.not, label %alloc_done, label %rv_alloc

rv_alloc:                                         ; preds = %rk_done
  %z.i = icmp slt i64 %v_bytes, 1
  %sz.i = select i1 %z.i, i64 16, i64 %v_bytes
  %too_big.i = icmp sgt i64 %sz.i, 9223372036854775776
  br i1 %too_big.i, label %oom.i, label %align_ok.i

oom.i:                                            ; preds = %rv_alloc
  tail call fastcc void @archx_oom_fail()
  unreachable

align_ok.i:                                       ; preds = %rv_alloc
  %a1.i = add nuw nsw i64 %sz.i, 15
  %aligned.i = and i64 %a1.i, -16
  %cur.i = load ptr, ptr %reg, align 8
  %end.i = load ptr, ptr %end_slot.i27, align 8
  %cur_i.i = ptrtoint ptr %cur.i to i64
  %end_i.i = ptrtoint ptr %end.i to i64
  %rem.i = sub i64 %end_i.i, %cur_i.i
  %fits.not.i = icmp slt i64 %rem.i, %aligned.i
  br i1 %fits.not.i, label %fallback.i, label %fast.i

fast.i:                                           ; preds = %align_ok.i
  %next.i = getelementptr inbounds i8, ptr %cur.i, i64 %aligned.i
  store ptr %next.i, ptr %reg, align 8
  br label %archx_region_alloc.exit

fallback.i:                                       ; preds = %align_ok.i
  %res.i = tail call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %reg, i64 %aligned.i)
  br label %archx_region_alloc.exit

archx_region_alloc.exit:                          ; preds = %fast.i, %fallback.i
  %common.ret.op.i = phi ptr [ %cur.i, %fast.i ], [ %res.i, %fallback.i ]
  br i1 %has_old_k, label %alloc_done.thread, label %alloc_done.thread82

alloc_done.thread82:                              ; preds = %archx_region_alloc.exit
  tail call void @llvm.memset.p0.i64(ptr nonnull align 16 %common.ret.op.i36, i8 -128, i64 %ctrl_init_len, i1 false)
  br label %rehash_done

alloc_done.thread:                                ; preds = %archx_region_alloc.exit
  %old_vb = mul i64 %vsz, %len
  tail call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %common.ret.op.i, ptr nonnull align 1 %old_vals, i64 %old_vb, i1 false)
  tail call void @llvm.memset.p0.i64(ptr nonnull align 16 %common.ret.op.i36, i8 -128, i64 %ctrl_init_len, i1 false)
  br label %rehash_item.lr.ph

grow_heap:                                        ; preds = %entry
  %hc = tail call noalias align 16 ptr @malloc(i64 %ctrl_bytes)
  %hc_null = icmp eq ptr %hc, null
  br i1 %hc_null, label %oom, label %hk_do

hk_do:                                            ; preds = %grow_heap
  %hk = tail call ptr @realloc(ptr %old_keys, i64 %k_bytes)
  %hk_null = icmp eq ptr %hk, null
  br i1 %hk_null, label %oom, label %hv_chk

hv_chk:                                           ; preds = %hk_do
  br i1 %has_vals.not, label %hfree_old, label %hv_do

hv_do:                                            ; preds = %hv_chk
  %hv = tail call ptr @realloc(ptr %old_vals, i64 %v_bytes)
  %hv_null = icmp eq ptr %hv, null
  br i1 %hv_null, label %oom, label %hfree_old

hfree_old:                                        ; preds = %hv_chk, %hv_do
  %hv_phi = phi ptr [ %hv, %hv_do ], [ null, %hv_chk ]
  tail call void @free(ptr %old_ctrl)
  br label %alloc_done

oom:                                              ; preds = %hv_do, %hk_do, %grow_heap
  tail call fastcc void @archx_oom_fail()
  unreachable

alloc_done:                                       ; preds = %rk_done, %hfree_old
  %new_ctrl = phi ptr [ %hc, %hfree_old ], [ %common.ret.op.i36, %rk_done ]
  %new_keys = phi ptr [ %hk, %hfree_old ], [ %common.ret.op.i16, %rk_done ]
  %new_vals = phi ptr [ %hv_phi, %hfree_old ], [ null, %rk_done ]
  tail call void @llvm.memset.p0.i64(ptr nonnull align 16 %new_ctrl, i8 -128, i64 %ctrl_init_len, i1 false)
  %more57 = icmp sgt i64 %len, 0
  br i1 %more57, label %rehash_item.lr.ph, label %rehash_done

rehash_item.lr.ph:                                ; preds = %alloc_done.thread, %alloc_done
  %new_vals80 = phi ptr [ %common.ret.op.i, %alloc_done.thread ], [ %new_vals, %alloc_done ]
  %new_keys78 = phi ptr [ %common.ret.op.i16, %alloc_done.thread ], [ %new_keys, %alloc_done ]
  %new_ctrl75 = phi ptr [ %common.ret.op.i36, %alloc_done.thread ], [ %new_ctrl, %alloc_done ]
  %idx_base81 = getelementptr inbounds i8, ptr %new_ctrl75, i64 %ctrl_init_len
  %trunc = trunc i64 %meta to i8
  %0 = getelementptr i8, ptr %new_ctrl75, i64 %new_scap
  br label %rehash_item

rehash_item:                                      ; preds = %rehash_item.lr.ph, %archx_dict_set_ctrl.exit
  %i58 = phi i64 [ 0, %rehash_item.lr.ph ], [ %i_next, %archx_dict_set_ctrl.exit ]
  switch i8 %trunc, label %k_any.i [
    i8 0, label %k_i64.i
    i8 3, label %k_big.i
    i8 1, label %k_str.i
  ]

k_i64.i:                                          ; preds = %rehash_item
  %pi.i = getelementptr inbounds i64, ptr %new_keys78, i64 %i58
  %vi.i = load i64, ptr %pi.i, align 8
  %s1.i.i = lshr i64 %vi.i, 30
  %x1.i.i = xor i64 %s1.i.i, %vi.i
  %m1.i.i = mul i64 %x1.i.i, -4658895280553007687
  %s2.i.i = lshr i64 %m1.i.i, 27
  %x2.i.i = xor i64 %s2.i.i, %m1.i.i
  %m2.i.i = mul i64 %x2.i.i, -7723592293110705685
  %s3.i.i = lshr i64 %m2.i.i, 31
  %x3.i.i = xor i64 %s3.i.i, %m2.i.i
  br label %archx_dict_key_hash_at.exit

k_any.i:                                          ; preds = %rehash_item
  %pa.i = getelementptr inbounds %ArchxAny, ptr %new_keys78, i64 %i58
  %va.unpack.i = load i64, ptr %pa.i, align 8
  %va.elt7.i = getelementptr inbounds %ArchxAny, ptr %new_keys78, i64 %i58, i32 1
  %va.unpack8.i = load i64, ptr %va.elt7.i, align 8
  %va.elt9.i = getelementptr inbounds %ArchxAny, ptr %new_keys78, i64 %i58, i32 2
  %va.unpack10.i = load i64, ptr %va.elt9.i, align 8
  %is0.i.i = icmp eq i64 %va.unpack.i, 0
  br i1 %is0.i.i, label %archx_dict_key_hash_at.exit, label %chk_int.i.i

chk_int.i.i:                                      ; preds = %k_any.i
  %le2.i.i = icmp ult i64 %va.unpack.i, 3
  br i1 %le2.i.i, label %h_i64.i.i, label %chk_flt.i.i

h_i64.i.i:                                        ; preds = %chk_int.i.i
  %s1.i33.i.i = lshr i64 %va.unpack8.i, 30
  %x1.i34.i.i = xor i64 %s1.i33.i.i, %va.unpack8.i
  %m1.i35.i.i = mul i64 %x1.i34.i.i, -4658895280553007687
  %s2.i36.i.i = lshr i64 %m1.i35.i.i, 27
  %x2.i37.i.i = xor i64 %s2.i36.i.i, %m1.i35.i.i
  %m2.i38.i.i = mul i64 %x2.i37.i.i, -7723592293110705685
  %s3.i39.i.i = lshr i64 %m2.i38.i.i, 31
  %x3.i40.i.i = xor i64 %s3.i39.i.i, %m2.i38.i.i
  br label %archx_dict_key_hash_at.exit

chk_flt.i.i:                                      ; preds = %chk_int.i.i
  switch i64 %va.unpack.i, label %chk_bz.i44.i.i.i.loopexit88 [
    i64 3, label %h_flt.i.i
    i64 4, label %h_str.i.i
    i64 8, label %h_big.i.i
    i64 9, label %h_fn.i.i
    i64 12, label %boxed.24.i.i.i.i
    i64 11, label %user.23.i.i.i.i
    i64 10, label %chk_bz.i44.i.i.i.loopexit96
    i64 6, label %chk_bz.i44.i.i.i
    i64 5, label %chk_bz.i44.i.i.i.loopexit
  ]

h_flt.i.i:                                        ; preds = %chk_flt.i.i
  %fv.i.i = bitcast i64 %va.unpack8.i to double
  %iv.i.i = tail call i64 @llvm.fptosi.sat.i64.f64(double %fv.i.i)
  %back.i.i = sitofp i64 %iv.i.i to double
  %exact.i.i = fcmp oeq double %fv.i.i, %back.i.i
  %hkey.i.i = select i1 %exact.i.i, i64 %iv.i.i, i64 %va.unpack8.i
  %s1.i25.i.i = lshr i64 %hkey.i.i, 30
  %x1.i26.i.i = xor i64 %s1.i25.i.i, %hkey.i.i
  %m1.i27.i.i = mul i64 %x1.i26.i.i, -4658895280553007687
  %s2.i28.i.i = lshr i64 %m1.i27.i.i, 27
  %x2.i29.i.i = xor i64 %s2.i28.i.i, %m1.i27.i.i
  %m2.i30.i.i = mul i64 %x2.i29.i.i, -7723592293110705685
  %s3.i31.i.i = lshr i64 %m2.i30.i.i, 31
  %x3.i32.i.i = xor i64 %s3.i31.i.i, %m2.i30.i.i
  br label %archx_dict_key_hash_at.exit

h_str.i.i:                                        ; preds = %chk_flt.i.i
  %len.i.i.i = and i64 %va.unpack8.i, 4294967295
  %short.i.i.i = icmp ult i64 %len.i.i.i, 13
  br i1 %short.i.i.i, label %sso_hash.i.i.i, label %l_body.i.preheader.i.i

sso_hash.i.i.i:                                   ; preds = %h_str.i.i
  %p0_raw.i.i.i = lshr i64 %va.unpack8.i, 32
  %le4.i.i.i = icmp ult i64 %len.i.i.i, 5
  br i1 %le4.i.i.i, label %sso_le4.i.i.i, label %sso_gt4.i.i.i

sso_le4.i.i.i:                                    ; preds = %sso_hash.i.i.i
  %sh0.i.i.i = shl nuw nsw i64 %len.i.i.i, 3
  %notmask1.i.i.i = shl nsw i64 -1, %sh0.i.i.i
  %m0.i.i.i = xor i64 %notmask1.i.i.i, -1
  %p0_4.i.i.i = and i64 %p0_raw.i.i.i, %m0.i.i.i
  br label %sso_mix.i.i.i

sso_gt4.i.i.i:                                    ; preds = %sso_hash.i.i.i
  %eq12.i.i.i = icmp eq i64 %len.i.i.i, 12
  br i1 %eq12.i.i.i, label %sso_mix.i.i.i, label %sso_mid.i.i.i

sso_mid.i.i.i:                                    ; preds = %sso_gt4.i.i.i
  %rem.i.i.i = shl nuw nsw i64 %len.i.i.i, 3
  %sh1.i.i.i = add nsw i64 %rem.i.i.i, -32
  %notmask.i.i.i = shl nsw i64 -1, %sh1.i.i.i
  %m1.i41.i.i = xor i64 %notmask.i.i.i, -1
  %p1_m.i.i.i = and i64 %va.unpack10.i, %m1.i41.i.i
  br label %sso_mix.i.i.i

sso_mix.i.i.i:                                    ; preds = %sso_mid.i.i.i, %sso_gt4.i.i.i, %sso_le4.i.i.i
  %p0.i.i.i = phi i64 [ %p0_4.i.i.i, %sso_le4.i.i.i ], [ %p0_raw.i.i.i, %sso_mid.i.i.i ], [ %p0_raw.i.i.i, %sso_gt4.i.i.i ]
  %p1.i.i.i = phi i64 [ 0, %sso_le4.i.i.i ], [ %p1_m.i.i.i, %sso_mid.i.i.i ], [ %va.unpack10.i, %sso_gt4.i.i.i ]
  %a0.i.i.i = mul i64 %p0.i.i.i, -7046029254386353131
  %a1.i.i.i = mul i64 %p1.i.i.i, -4417276706812531889
  %ax.i.i.i = xor i64 %a1.i.i.i, %a0.i.i.i
  %s1.i10.i.i.i = lshr i64 %ax.i.i.i, 30
  %1 = xor i64 %len.i.i.i, %s1.i10.i.i.i
  %x1.i11.i.i.i = xor i64 %1, %ax.i.i.i
  %m1.i12.i.i.i = mul i64 %x1.i11.i.i.i, -4658895280553007687
  %s2.i13.i.i.i = lshr i64 %m1.i12.i.i.i, 27
  %x2.i14.i.i.i = xor i64 %s2.i13.i.i.i, %m1.i12.i.i.i
  %m2.i15.i.i.i = mul i64 %x2.i14.i.i.i, -7723592293110705685
  %s3.i16.i.i.i = lshr i64 %m2.i15.i.i.i, 31
  %x3.i17.i.i.i = xor i64 %s3.i16.i.i.i, %m2.i15.i.i.i
  br label %archx_dict_key_hash_at.exit

l_body.i.preheader.i.i:                           ; preds = %h_str.i.i
  %raw.i.i.i = and i64 %va.unpack10.i, -4
  %ptr.i.i.i = inttoptr i64 %raw.i.i.i to ptr
  %seed.i.i.i = mul i64 %len.i.i.i, -7046029254386353131
  %2 = add nsw i64 %len.i.i.i, -8
  %3 = icmp ult i64 %2, 8
  br i1 %3, label %l_tail_cond.i.preheader.i.i.unr-lcssa, label %l_body.i.preheader.i.i.new

l_body.i.preheader.i.i.new:                       ; preds = %l_body.i.preheader.i.i
  %4 = lshr i64 %2, 3
  %5 = add nuw nsw i64 %4, 1
  %unroll_iter125 = and i64 %5, 4611686018427387902
  br label %l_body.i.i.i

l_tail_cond.i.preheader.i.i.unr-lcssa:            ; preds = %l_body.i.i.i, %l_body.i.preheader.i.i
  %acc_next.i.i.i.lcssa.ph = phi i64 [ undef, %l_body.i.preheader.i.i ], [ %acc_next.i.i.i.1, %l_body.i.i.i ]
  %idx_next.i.i.i.lcssa.ph = phi i64 [ undef, %l_body.i.preheader.i.i ], [ %idx_next.i.i.i.1, %l_body.i.i.i ]
  %acc.i51.i.i.unr = phi i64 [ %seed.i.i.i, %l_body.i.preheader.i.i ], [ %acc_next.i.i.i.1, %l_body.i.i.i ]
  %idx.i50.i.i.unr = phi i64 [ 0, %l_body.i.preheader.i.i ], [ %idx_next.i.i.i.1, %l_body.i.i.i ]
  %6 = and i64 %2, 8
  %lcmp.mod122.not.not = icmp eq i64 %6, 0
  br i1 %lcmp.mod122.not.not, label %l_body.i.i.i.epil, label %l_tail_cond.i.preheader.i.i

l_body.i.i.i.epil:                                ; preds = %l_tail_cond.i.preheader.i.i.unr-lcssa
  %lp.i.i.i.epil = getelementptr inbounds i8, ptr %ptr.i.i.i, i64 %idx.i50.i.i.unr
  %lane.i.i.i.epil = load i64, ptr %lp.i.i.i.epil, align 4
  %lm.i.i.i.epil = mul i64 %lane.i.i.i.epil, -4417276706812531889
  %lx.i.i.i.epil = xor i64 %lm.i.i.i.epil, %acc.i51.i.i.unr
  %s1.i2.i.i.i.epil = lshr i64 %lx.i.i.i.epil, 30
  %x1.i3.i.i.i.epil = xor i64 %s1.i2.i.i.i.epil, %lx.i.i.i.epil
  %m1.i4.i.i.i.epil = mul i64 %x1.i3.i.i.i.epil, -4658895280553007687
  %s2.i5.i.i.i.epil = lshr i64 %m1.i4.i.i.i.epil, 27
  %x2.i6.i.i.i.epil = xor i64 %s2.i5.i.i.i.epil, %m1.i4.i.i.i.epil
  %m2.i7.i.i.i.epil = mul i64 %x2.i6.i.i.i.epil, -7723592293110705685
  %s3.i8.i.i.i.epil = lshr i64 %m2.i7.i.i.i.epil, 31
  %x3.i9.i.i.i.epil = xor i64 %s3.i8.i.i.i.epil, %m2.i7.i.i.i.epil
  %acc_next.i.i.i.epil = add i64 %x3.i9.i.i.i.epil, %idx.i50.i.i.unr
  %idx_next.i.i.i.epil = add nuw nsw i64 %idx.i50.i.i.unr, 8
  br label %l_tail_cond.i.preheader.i.i

l_tail_cond.i.preheader.i.i:                      ; preds = %l_tail_cond.i.preheader.i.i.unr-lcssa, %l_body.i.i.i.epil
  %acc_next.i.i.i.lcssa = phi i64 [ %acc_next.i.i.i.lcssa.ph, %l_tail_cond.i.preheader.i.i.unr-lcssa ], [ %acc_next.i.i.i.epil, %l_body.i.i.i.epil ]
  %idx_next.i.i.i.lcssa = phi i64 [ %idx_next.i.i.i.lcssa.ph, %l_tail_cond.i.preheader.i.i.unr-lcssa ], [ %idx_next.i.i.i.epil, %l_body.i.i.i.epil ]
  %tmore.i54.i.i = icmp ult i64 %idx_next.i.i.i.lcssa, %len.i.i.i
  br i1 %tmore.i54.i.i, label %l_tail_body.i.i.i.preheader, label %l_done.i.i.i

l_tail_body.i.i.i.preheader:                      ; preds = %l_tail_cond.i.preheader.i.i
  %7 = sub i64 %va.unpack8.i, %idx_next.i.i.i.lcssa
  %xtraiter127 = and i64 %7, 3
  %lcmp.mod128.not = icmp eq i64 %xtraiter127, 0
  br i1 %lcmp.mod128.not, label %l_tail_body.i.i.i.prol.loopexit, label %l_tail_body.i.i.i.prol

l_tail_body.i.i.i.prol:                           ; preds = %l_tail_body.i.i.i.preheader, %l_tail_body.i.i.i.prol
  %tacc.i56.i.i.prol = phi i64 [ %tacc_next.i.i.i.prol, %l_tail_body.i.i.i.prol ], [ %acc_next.i.i.i.lcssa, %l_tail_body.i.i.i.preheader ]
  %ti.i55.i.i.prol = phi i64 [ %ti_next.i.i.i.prol, %l_tail_body.i.i.i.prol ], [ %idx_next.i.i.i.lcssa, %l_tail_body.i.i.i.preheader ]
  %prol.iter129 = phi i64 [ %prol.iter129.next, %l_tail_body.i.i.i.prol ], [ 0, %l_tail_body.i.i.i.preheader ]
  %tp.i.i.i.prol = getelementptr inbounds i8, ptr %ptr.i.i.i, i64 %ti.i55.i.i.prol
  %tb.i.i.i.prol = load i8, ptr %tp.i.i.i.prol, align 1
  %tz.i.i.i.prol = zext i8 %tb.i.i.i.prol to i64
  %tx.i.i.i.prol = xor i64 %tacc.i56.i.i.prol, %tz.i.i.i.prol
  %tacc_next.i.i.i.prol = mul i64 %tx.i.i.i.prol, 1099511628211
  %ti_next.i.i.i.prol = add nuw nsw i64 %ti.i55.i.i.prol, 1
  %prol.iter129.next = add i64 %prol.iter129, 1
  %prol.iter129.cmp.not = icmp eq i64 %prol.iter129.next, %xtraiter127
  br i1 %prol.iter129.cmp.not, label %l_tail_body.i.i.i.prol.loopexit, label %l_tail_body.i.i.i.prol, !llvm.loop !377

l_tail_body.i.i.i.prol.loopexit:                  ; preds = %l_tail_body.i.i.i.prol, %l_tail_body.i.i.i.preheader
  %tacc_next.i.i.i.lcssa.unr = phi i64 [ undef, %l_tail_body.i.i.i.preheader ], [ %tacc_next.i.i.i.prol, %l_tail_body.i.i.i.prol ]
  %tacc.i56.i.i.unr = phi i64 [ %acc_next.i.i.i.lcssa, %l_tail_body.i.i.i.preheader ], [ %tacc_next.i.i.i.prol, %l_tail_body.i.i.i.prol ]
  %ti.i55.i.i.unr = phi i64 [ %idx_next.i.i.i.lcssa, %l_tail_body.i.i.i.preheader ], [ %ti_next.i.i.i.prol, %l_tail_body.i.i.i.prol ]
  %8 = sub i64 %idx_next.i.i.i.lcssa, %len.i.i.i
  %9 = icmp ugt i64 %8, -4
  br i1 %9, label %l_done.i.i.i, label %l_tail_body.i.i.i.preheader.new

l_tail_body.i.i.i.preheader.new:                  ; preds = %l_tail_body.i.i.i.prol.loopexit
  %invariant.gep149 = getelementptr i8, ptr %ptr.i.i.i, i64 1
  %invariant.gep151 = getelementptr i8, ptr %ptr.i.i.i, i64 2
  %invariant.gep153 = getelementptr i8, ptr %ptr.i.i.i, i64 3
  br label %l_tail_body.i.i.i

l_body.i.i.i:                                     ; preds = %l_body.i.i.i, %l_body.i.preheader.i.i.new
  %acc.i51.i.i = phi i64 [ %seed.i.i.i, %l_body.i.preheader.i.i.new ], [ %acc_next.i.i.i.1, %l_body.i.i.i ]
  %idx.i50.i.i = phi i64 [ 0, %l_body.i.preheader.i.i.new ], [ %idx_next.i.i.i.1, %l_body.i.i.i ]
  %niter126 = phi i64 [ 0, %l_body.i.preheader.i.i.new ], [ %niter126.next.1, %l_body.i.i.i ]
  %lp.i.i.i = getelementptr inbounds i8, ptr %ptr.i.i.i, i64 %idx.i50.i.i
  %lane.i.i.i = load i64, ptr %lp.i.i.i, align 4
  %lm.i.i.i = mul i64 %lane.i.i.i, -4417276706812531889
  %lx.i.i.i = xor i64 %lm.i.i.i, %acc.i51.i.i
  %s1.i2.i.i.i = lshr i64 %lx.i.i.i, 30
  %x1.i3.i.i.i = xor i64 %s1.i2.i.i.i, %lx.i.i.i
  %m1.i4.i.i.i = mul i64 %x1.i3.i.i.i, -4658895280553007687
  %s2.i5.i.i.i = lshr i64 %m1.i4.i.i.i, 27
  %x2.i6.i.i.i = xor i64 %s2.i5.i.i.i, %m1.i4.i.i.i
  %m2.i7.i.i.i = mul i64 %x2.i6.i.i.i, -7723592293110705685
  %s3.i8.i.i.i = lshr i64 %m2.i7.i.i.i, 31
  %x3.i9.i.i.i = xor i64 %s3.i8.i.i.i, %m2.i7.i.i.i
  %acc_next.i.i.i = add i64 %x3.i9.i.i.i, %idx.i50.i.i
  %idx_next.i.i.i = or disjoint i64 %idx.i50.i.i, 8
  %lp.i.i.i.1 = getelementptr inbounds i8, ptr %ptr.i.i.i, i64 %idx_next.i.i.i
  %lane.i.i.i.1 = load i64, ptr %lp.i.i.i.1, align 4
  %lm.i.i.i.1 = mul i64 %lane.i.i.i.1, -4417276706812531889
  %lx.i.i.i.1 = xor i64 %lm.i.i.i.1, %acc_next.i.i.i
  %s1.i2.i.i.i.1 = lshr i64 %lx.i.i.i.1, 30
  %x1.i3.i.i.i.1 = xor i64 %s1.i2.i.i.i.1, %lx.i.i.i.1
  %m1.i4.i.i.i.1 = mul i64 %x1.i3.i.i.i.1, -4658895280553007687
  %s2.i5.i.i.i.1 = lshr i64 %m1.i4.i.i.i.1, 27
  %x2.i6.i.i.i.1 = xor i64 %s2.i5.i.i.i.1, %m1.i4.i.i.i.1
  %m2.i7.i.i.i.1 = mul i64 %x2.i6.i.i.i.1, -7723592293110705685
  %s3.i8.i.i.i.1 = lshr i64 %m2.i7.i.i.i.1, 31
  %x3.i9.i.i.i.1 = xor i64 %s3.i8.i.i.i.1, %m2.i7.i.i.i.1
  %acc_next.i.i.i.1 = add i64 %x3.i9.i.i.i.1, %idx_next.i.i.i
  %idx_next.i.i.i.1 = add nuw nsw i64 %idx.i50.i.i, 16
  %niter126.next.1 = add i64 %niter126, 2
  %niter126.ncmp.1.not = icmp eq i64 %niter126.next.1, %unroll_iter125
  br i1 %niter126.ncmp.1.not, label %l_tail_cond.i.preheader.i.i.unr-lcssa, label %l_body.i.i.i

l_tail_body.i.i.i:                                ; preds = %l_tail_body.i.i.i, %l_tail_body.i.i.i.preheader.new
  %tacc.i56.i.i = phi i64 [ %tacc.i56.i.i.unr, %l_tail_body.i.i.i.preheader.new ], [ %tacc_next.i.i.i.3, %l_tail_body.i.i.i ]
  %ti.i55.i.i = phi i64 [ %ti.i55.i.i.unr, %l_tail_body.i.i.i.preheader.new ], [ %ti_next.i.i.i.3, %l_tail_body.i.i.i ]
  %tp.i.i.i = getelementptr inbounds i8, ptr %ptr.i.i.i, i64 %ti.i55.i.i
  %tb.i.i.i = load i8, ptr %tp.i.i.i, align 1
  %tz.i.i.i = zext i8 %tb.i.i.i to i64
  %tx.i.i.i = xor i64 %tacc.i56.i.i, %tz.i.i.i
  %tacc_next.i.i.i = mul i64 %tx.i.i.i, 1099511628211
  %gep150 = getelementptr i8, ptr %invariant.gep149, i64 %ti.i55.i.i
  %tb.i.i.i.1 = load i8, ptr %gep150, align 1
  %tz.i.i.i.1 = zext i8 %tb.i.i.i.1 to i64
  %tx.i.i.i.1 = xor i64 %tacc_next.i.i.i, %tz.i.i.i.1
  %tacc_next.i.i.i.1 = mul i64 %tx.i.i.i.1, 1099511628211
  %gep152 = getelementptr i8, ptr %invariant.gep151, i64 %ti.i55.i.i
  %tb.i.i.i.2 = load i8, ptr %gep152, align 1
  %tz.i.i.i.2 = zext i8 %tb.i.i.i.2 to i64
  %tx.i.i.i.2 = xor i64 %tacc_next.i.i.i.1, %tz.i.i.i.2
  %tacc_next.i.i.i.2 = mul i64 %tx.i.i.i.2, 1099511628211
  %gep154 = getelementptr i8, ptr %invariant.gep153, i64 %ti.i55.i.i
  %tb.i.i.i.3 = load i8, ptr %gep154, align 1
  %tz.i.i.i.3 = zext i8 %tb.i.i.i.3 to i64
  %tx.i.i.i.3 = xor i64 %tacc_next.i.i.i.2, %tz.i.i.i.3
  %tacc_next.i.i.i.3 = mul i64 %tx.i.i.i.3, 1099511628211
  %ti_next.i.i.i.3 = add nuw nsw i64 %ti.i55.i.i, 4
  %exitcond.not.i.i.3 = icmp eq i64 %ti_next.i.i.i.3, %len.i.i.i
  br i1 %exitcond.not.i.i.3, label %l_done.i.i.i, label %l_tail_body.i.i.i

l_done.i.i.i:                                     ; preds = %l_tail_body.i.i.i.prol.loopexit, %l_tail_body.i.i.i, %l_tail_cond.i.preheader.i.i
  %tacc.i.lcssa.i.i = phi i64 [ %acc_next.i.i.i.lcssa, %l_tail_cond.i.preheader.i.i ], [ %tacc_next.i.i.i.lcssa.unr, %l_tail_body.i.i.i.prol.loopexit ], [ %tacc_next.i.i.i.3, %l_tail_body.i.i.i ]
  %s1.i.i.i.i = lshr i64 %tacc.i.lcssa.i.i, 30
  %x1.i.i.i.i = xor i64 %s1.i.i.i.i, %tacc.i.lcssa.i.i
  %m1.i.i.i.i = mul i64 %x1.i.i.i.i, -4658895280553007687
  %s2.i.i.i.i = lshr i64 %m1.i.i.i.i, 27
  %x2.i.i.i.i = xor i64 %s2.i.i.i.i, %m1.i.i.i.i
  %m2.i.i.i.i = mul i64 %x2.i.i.i.i, -7723592293110705685
  %s3.i.i.i.i = lshr i64 %m2.i.i.i.i, 31
  %x3.i.i.i.i = xor i64 %s3.i.i.i.i, %m2.i.i.i.i
  br label %archx_dict_key_hash_at.exit

h_big.i.i:                                        ; preds = %chk_flt.i.i
  %bhp.i.i = inttoptr i64 %va.unpack10.i to ptr
  %bhz.i.i = icmp eq i64 %va.unpack10.i, 0
  br i1 %bhz.i.i, label %h_big_small.i.i, label %h_big_heap.i.i

h_big_small.i.i:                                  ; preds = %h_big.i.i
  %s1.i17.i.i = lshr i64 %va.unpack8.i, 30
  %x1.i18.i.i = xor i64 %s1.i17.i.i, %va.unpack8.i
  %m1.i19.i.i = mul i64 %x1.i18.i.i, -4658895280553007687
  %s2.i20.i.i = lshr i64 %m1.i19.i.i, 27
  %x2.i21.i.i = xor i64 %s2.i20.i.i, %m1.i19.i.i
  %m2.i22.i.i = mul i64 %x2.i21.i.i, -7723592293110705685
  %s3.i23.i.i = lshr i64 %m2.i22.i.i, 31
  %x3.i24.i.i = xor i64 %s3.i23.i.i, %m2.i22.i.i
  br label %archx_dict_key_hash_at.exit

h_big_heap.i.i:                                   ; preds = %h_big.i.i
  %bl.i.i = load i64, ptr %bhp.i.i, align 8
  %blneg.i.i = icmp slt i64 %bl.i.i, 0
  %blen.i.i = tail call i64 @llvm.abs.i64(i64 %bl.i.i, i1 false)
  %is1.i.i = icmp eq i64 %blen.i.i, 1
  br i1 %is1.i.i, label %h_big_one.i.i, label %h_big_many.i.i

h_big_one.i.i:                                    ; preds = %h_big_heap.i.i
  %l1p.i.i = getelementptr i64, ptr %bhp.i.i, i64 1
  %l1.i.i = load i64, ptr %l1p.i.i, align 8
  %l1n.i.i = sub i64 0, %l1.i.i
  %l1s.i.i = select i1 %blneg.i.i, i64 %l1n.i.i, i64 %l1.i.i
  %s1.i9.i.i = lshr i64 %l1s.i.i, 30
  %x1.i10.i.i = xor i64 %s1.i9.i.i, %l1s.i.i
  %m1.i11.i.i = mul i64 %x1.i10.i.i, -4658895280553007687
  %s2.i12.i.i = lshr i64 %m1.i11.i.i, 27
  %x2.i13.i.i = xor i64 %s2.i12.i.i, %m1.i11.i.i
  %m2.i14.i.i = mul i64 %x2.i13.i.i, -7723592293110705685
  %s3.i15.i.i = lshr i64 %m2.i14.i.i, 31
  %x3.i16.i.i = xor i64 %s3.i15.i.i, %m2.i14.i.i
  br label %archx_dict_key_hash_at.exit

h_big_many.i.i:                                   ; preds = %h_big_heap.i.i
  %more46.i.i = icmp sgt i64 %blen.i.i, 0
  br i1 %more46.i.i, label %h_big_body.i.i.preheader, label %h_big_fin.i.i

h_big_body.i.i.preheader:                         ; preds = %h_big_many.i.i
  %xtraiter118 = and i64 %blen.i.i, 3
  %lcmp.mod119.not = icmp eq i64 %xtraiter118, 0
  br i1 %lcmp.mod119.not, label %h_big_body.i.i.prol.loopexit, label %h_big_body.i.i.prol

h_big_body.i.i.prol:                              ; preds = %h_big_body.i.i.preheader, %h_big_body.i.i.prol
  %hbiv48.i.i.prol = phi i64 [ %inext.i.i.prol, %h_big_body.i.i.prol ], [ %blen.i.i, %h_big_body.i.i.preheader ]
  %hx4547.i.i.prol = phi i64 [ %hx.i.i.prol, %h_big_body.i.i.prol ], [ %blen.i.i, %h_big_body.i.i.preheader ]
  %prol.iter120 = phi i64 [ %prol.iter120.next, %h_big_body.i.i.prol ], [ 0, %h_big_body.i.i.preheader ]
  %lp.i22.i.prol = getelementptr i64, ptr %bhp.i.i, i64 %hbiv48.i.i.prol
  %lv.i.i.prol = load i64, ptr %lp.i22.i.prol, align 8
  %hm.i.i.prol = mul i64 %hx4547.i.i.prol, 1000003
  %hx.i.i.prol = xor i64 %hm.i.i.prol, %lv.i.i.prol
  %inext.i.i.prol = add nsw i64 %hbiv48.i.i.prol, -1
  %prol.iter120.next = add i64 %prol.iter120, 1
  %prol.iter120.cmp.not = icmp eq i64 %prol.iter120.next, %xtraiter118
  br i1 %prol.iter120.cmp.not, label %h_big_body.i.i.prol.loopexit, label %h_big_body.i.i.prol, !llvm.loop !378

h_big_body.i.i.prol.loopexit:                     ; preds = %h_big_body.i.i.prol, %h_big_body.i.i.preheader
  %hbiv48.i.i.unr = phi i64 [ %blen.i.i, %h_big_body.i.i.preheader ], [ %inext.i.i.prol, %h_big_body.i.i.prol ]
  %hx4547.i.i.unr = phi i64 [ %blen.i.i, %h_big_body.i.i.preheader ], [ %hx.i.i.prol, %h_big_body.i.i.prol ]
  %hx.i.i.lcssa.unr = phi i64 [ undef, %h_big_body.i.i.preheader ], [ %hx.i.i.prol, %h_big_body.i.i.prol ]
  %10 = icmp ult i64 %blen.i.i, 4
  br i1 %10, label %h_big_fin.i.i, label %h_big_body.i.i.preheader.new

h_big_body.i.i.preheader.new:                     ; preds = %h_big_body.i.i.prol.loopexit
  %invariant.gep145 = getelementptr i64, ptr %bhp.i.i, i64 -1
  %invariant.gep147 = getelementptr i64, ptr %bhp.i.i, i64 -2
  br label %h_big_body.i.i

h_big_body.i.i:                                   ; preds = %h_big_body.i.i, %h_big_body.i.i.preheader.new
  %hbiv48.i.i = phi i64 [ %hbiv48.i.i.unr, %h_big_body.i.i.preheader.new ], [ %inext.i.i.3, %h_big_body.i.i ]
  %hx4547.i.i = phi i64 [ %hx4547.i.i.unr, %h_big_body.i.i.preheader.new ], [ %hx.i.i.3, %h_big_body.i.i ]
  %lp.i22.i = getelementptr i64, ptr %bhp.i.i, i64 %hbiv48.i.i
  %lv.i.i = load i64, ptr %lp.i22.i, align 8
  %hm.i.i = mul i64 %hx4547.i.i, 1000003
  %hx.i.i = xor i64 %hm.i.i, %lv.i.i
  %gep146 = getelementptr i64, ptr %invariant.gep145, i64 %hbiv48.i.i
  %lv.i.i.1 = load i64, ptr %gep146, align 8
  %hm.i.i.1 = mul i64 %hx.i.i, 1000003
  %hx.i.i.1 = xor i64 %hm.i.i.1, %lv.i.i.1
  %gep148 = getelementptr i64, ptr %invariant.gep147, i64 %hbiv48.i.i
  %lv.i.i.2 = load i64, ptr %gep148, align 8
  %hm.i.i.2 = mul i64 %hx.i.i.1, 1000003
  %hx.i.i.2 = xor i64 %hm.i.i.2, %lv.i.i.2
  %inext.i.i.2 = add nsw i64 %hbiv48.i.i, -3
  %lp.i22.i.3 = getelementptr i64, ptr %bhp.i.i, i64 %inext.i.i.2
  %lv.i.i.3 = load i64, ptr %lp.i22.i.3, align 8
  %hm.i.i.3 = mul i64 %hx.i.i.2, 1000003
  %hx.i.i.3 = xor i64 %hm.i.i.3, %lv.i.i.3
  %inext.i.i.3 = add nsw i64 %hbiv48.i.i, -4
  %more.i.i.3 = icmp ugt i64 %inext.i.i.2, 1
  br i1 %more.i.i.3, label %h_big_body.i.i, label %h_big_fin.i.i

h_big_fin.i.i:                                    ; preds = %h_big_body.i.i.prol.loopexit, %h_big_body.i.i, %h_big_many.i.i
  %hx45.lcssa.i.i = phi i64 [ %blen.i.i, %h_big_many.i.i ], [ %hx.i.i.lcssa.unr, %h_big_body.i.i.prol.loopexit ], [ %hx.i.i.3, %h_big_body.i.i ]
  %hbfn.i.i = sub i64 0, %hx45.lcssa.i.i
  %hbfs.i.i = select i1 %blneg.i.i, i64 %hbfn.i.i, i64 %hx45.lcssa.i.i
  %s1.i1.i.i = lshr i64 %hbfs.i.i, 30
  %x1.i2.i.i = xor i64 %s1.i1.i.i, %hbfs.i.i
  %m1.i3.i.i = mul i64 %x1.i2.i.i, -4658895280553007687
  %s2.i4.i.i = lshr i64 %m1.i3.i.i, 27
  %x2.i5.i.i = xor i64 %s2.i4.i.i, %m1.i3.i.i
  %m2.i6.i.i = mul i64 %x2.i5.i.i, -7723592293110705685
  %s3.i7.i.i = lshr i64 %m2.i6.i.i, 31
  %x3.i8.i.i = xor i64 %s3.i7.i.i, %m2.i6.i.i
  br label %archx_dict_key_hash_at.exit

h_fn.i.i:                                         ; preds = %chk_flt.i.i
  %s1.i.i13.i = lshr i64 %va.unpack8.i, 30
  %x1.i.i14.i = xor i64 %s1.i.i13.i, %va.unpack8.i
  %m1.i.i15.i = mul i64 %x1.i.i14.i, -4658895280553007687
  %s2.i.i16.i = lshr i64 %m1.i.i15.i, 27
  %x2.i.i17.i = xor i64 %s2.i.i16.i, %m1.i.i15.i
  %m2.i.i18.i = mul i64 %x2.i.i17.i, -7723592293110705685
  %s3.i.i19.i = lshr i64 %m2.i.i18.i, 31
  %x3.i.i20.i = xor i64 %s3.i.i19.i, %m2.i.i18.i
  br label %archx_dict_key_hash_at.exit

user.23.i.i.i.i:                                  ; preds = %chk_flt.i.i
  switch i64 %va.unpack10.i, label %dflt.i.i.i.i.i [
    i64 6865216694069055284, label %chk_bz.i44.i.i.i
    i64 3710760107145743978, label %n1.i.i.i.i.i
  ]

n1.i.i.i.i.i:                                     ; preds = %user.23.i.i.i.i
  br label %chk_bz.i44.i.i.i

dflt.i.i.i.i.i:                                   ; preds = %user.23.i.i.i.i
  br label %chk_bz.i44.i.i.i

boxed.24.i.i.i.i:                                 ; preds = %chk_flt.i.i
  %atn28.i.i.i.i = inttoptr i64 %va.unpack10.i to ptr
  %atn29.i.i.i.i = getelementptr inbounds { ptr, ptr, i64, i64, i64 }, ptr %atn28.i.i.i.i, i64 0, i32 1
  %atn30.i.i.i.i = load ptr, ptr %atn29.i.i.i.i, align 8
  %atn31.i.i.i.i = getelementptr inbounds { ptr, ptr, i64, i64, i64 }, ptr %atn28.i.i.i.i, i64 0, i32 2
  %atn32.i.i.i.i = load i64, ptr %atn31.i.i.i.i, align 8
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i71.i.i.i.i)
  %z.i.i.i.i.i = icmp slt i64 %atn32.i.i.i.i, 1
  br i1 %z.i.i.i.i.i, label %archx_str_from_slice.exit.i.i.i.i, label %chk_big.i.i.i.i.i

chk_big.i.i.i.i.i:                                ; preds = %boxed.24.i.i.i.i
  %big.i.i.i.i.i = icmp ugt i64 %atn32.i.i.i.i, 2147483647
  br i1 %big.i.i.i.i.i, label %oom.i.i.i.i.i, label %chk_sso.i.i.i.i.i

oom.i.i.i.i.i:                                    ; preds = %alloc_heap.i.i.i.i.i, %chk_big.i.i.i.i.i
  tail call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i.i.i.i:                                ; preds = %chk_big.i.i.i.i.i
  %short.i.i.i.i.i = icmp ult i64 %atn32.i.i.i.i, 13
  br i1 %short.i.i.i.i.i, label %pack_sso.i.i.i.i.i, label %alloc_heap.i.i.i.i.i

pack_sso.i.i.i.i.i:                               ; preds = %chk_sso.i.i.i.i.i
  %len32.i.i.i.i.i = trunc i64 %atn32.i.i.i.i to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i71.i.i.i.i, i8 0, i64 16, i1 false)
  store i32 %len32.i.i.i.i.i, ptr %sso.i71.i.i.i.i, align 8
  %sso.i71.i.i.i.i.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i71.i.i.i.i, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i71.i.i.i.i.4.sroa_idx, ptr nonnull align 1 %atn30.i.i.i.i, i64 %atn32.i.i.i.i, i1 false)
  %sso.i71.i.i.i.i.0.sso.i71.i.i.i.i.0.sso.i71.i.i.i.i.0.sso.i71.i.i.i.0.sso.i71.i.i.i.0.sso.i71.i.i.0.sso.i71.i.i.0.sso.i71.i.0.sso.i71.i.0.sso.i71.0.sso.i71.0.sso.0.sso.0.sso.0.sw0.i75.i.i.i.i = load i64, ptr %sso.i71.i.i.i.i, align 8
  %sso.i71.i.i.i.i.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i71.i.i.i.i, i64 8
  %sso.i71.i.i.i.i.8.sso.i71.i.i.i.i.8.sso.i71.i.i.i.i.8.sso.i71.i.i.i.8.sso.i71.i.i.i.8.sso.i71.i.i.8.sso.i71.i.i.8.sso.i71.i.8.sso.i71.i.8.sso.i71.8.sso.i71.8.sso.8.sso.8.sso.8.sw1.i76.i.i.i.i = load i64, ptr %sso.i71.i.i.i.i.8.sroa_idx, align 8
  %ss0.i77.i.i.i.i = insertvalue %ArchxStr poison, i64 %sso.i71.i.i.i.i.0.sso.i71.i.i.i.i.0.sso.i71.i.i.i.i.0.sso.i71.i.i.i.0.sso.i71.i.i.i.0.sso.i71.i.i.0.sso.i71.i.i.0.sso.i71.i.0.sso.i71.i.0.sso.i71.0.sso.i71.0.sso.0.sso.0.sso.0.sw0.i75.i.i.i.i, 0
  %ss1.i78.i.i.i.i = insertvalue %ArchxStr %ss0.i77.i.i.i.i, i64 %sso.i71.i.i.i.i.8.sso.i71.i.i.i.i.8.sso.i71.i.i.i.i.8.sso.i71.i.i.i.8.sso.i71.i.i.i.8.sso.i71.i.i.8.sso.i71.i.i.8.sso.i71.i.8.sso.i71.i.8.sso.i71.8.sso.i71.8.sso.8.sso.8.sso.8.sw1.i76.i.i.i.i, 1
  br label %archx_str_from_slice.exit.i.i.i.i

alloc_heap.i.i.i.i.i:                             ; preds = %chk_sso.i.i.i.i.i
  %hp.i.i.i.i.i = tail call noalias align 16 ptr @malloc(i64 %atn32.i.i.i.i)
  %hnull.i.i.i.i.i = icmp eq ptr %hp.i.i.i.i.i, null
  br i1 %hnull.i.i.i.i.i, label %oom.i.i.i.i.i, label %copy_long.i.i.i.i.i

copy_long.i.i.i.i.i:                              ; preds = %alloc_heap.i.i.i.i.i
  %hp_i.i.i.i.i.i = ptrtoint ptr %hp.i.i.i.i.i to i64
  %htagged.i.i.i.i.i = or disjoint i64 %hp_i.i.i.i.i.i, 1
  tail call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i.i.i.i, ptr nonnull align 1 %atn30.i.i.i.i, i64 %atn32.i.i.i.i, i1 false)
  %pref32.i.i.i.i.i = load i32, ptr %hp.i.i.i.i.i, align 16
  %pref64.i.i.i.i.i = zext i32 %pref32.i.i.i.i.i to i64
  %pref_sh.i.i.i.i.i = shl nuw i64 %pref64.i.i.i.i.i, 32
  %w0_out.i.i.i.i.i = or disjoint i64 %pref_sh.i.i.i.i.i, %atn32.i.i.i.i
  %ls0.i.i.i.i.i = insertvalue %ArchxStr poison, i64 %w0_out.i.i.i.i.i, 0
  %ls1.i.i.i.i.i = insertvalue %ArchxStr %ls0.i.i.i.i.i, i64 %htagged.i.i.i.i.i, 1
  br label %archx_str_from_slice.exit.i.i.i.i

archx_str_from_slice.exit.i.i.i.i:                ; preds = %copy_long.i.i.i.i.i, %pack_sso.i.i.i.i.i, %boxed.24.i.i.i.i
  %common.ret.op.i72.i.i.i.i = phi %ArchxStr [ %ss1.i78.i.i.i.i, %pack_sso.i.i.i.i.i ], [ %ls1.i.i.i.i.i, %copy_long.i.i.i.i.i ], [ zeroinitializer, %boxed.24.i.i.i.i ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i71.i.i.i.i)
  br label %chk_bz.i44.i.i.i

chk_bz.i44.i.i.i.loopexit88:                      ; preds = %chk_flt.i.i
  br label %chk_bz.i44.i.i.i

chk_bz.i44.i.i.i.loopexit96:                      ; preds = %chk_flt.i.i
  br label %chk_bz.i44.i.i.i

chk_bz.i44.i.i.i.loopexit:                        ; preds = %chk_flt.i.i
  br label %chk_bz.i44.i.i.i

chk_bz.i44.i.i.i:                                 ; preds = %chk_flt.i.i, %chk_bz.i44.i.i.i.loopexit, %chk_bz.i44.i.i.i.loopexit96, %chk_bz.i44.i.i.i.loopexit88, %archx_str_from_slice.exit.i.i.i.i, %dflt.i.i.i.i.i, %n1.i.i.i.i.i, %user.23.i.i.i.i
  %common.ret.op.i115.i.i.i = phi %ArchxStr [ %common.ret.op.i72.i.i.i.i, %archx_str_from_slice.exit.i.i.i.i ], [ { i64 7954894355544670213, i64 116 }, %n1.i.i.i.i.i ], [ { i64 7307761574242942982, i64 29795 }, %dflt.i.i.i.i.i ], [ { i64 8747238705518870532, i64 0 }, %user.23.i.i.i.i ], [ { i64 32762641894080515, i64 0 }, %chk_bz.i44.i.i.i.loopexit88 ], [ { i64 7813874494564466693, i64 101 }, %chk_bz.i44.i.i.i.loopexit96 ], [ { i64 8391166443298750468, i64 0 }, %chk_bz.i44.i.i.i.loopexit ], [ { i64 8386662809311641604, i64 0 }, %chk_flt.i.i ]
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i35.i.i.i)
  %bw0.i39.i.i.i = extractvalue %ArchxStr %common.ret.op.i115.i.i.i, 0
  %bw1.i40.i.i.i = extractvalue %ArchxStr %common.ret.op.i115.i.i.i, 1
  %blen.i42.i.i.i = and i64 %bw0.i39.i.i.i, 4294967295
  %bz.i45.i.i.i = icmp eq i64 %blen.i42.i.i.i, 0
  br i1 %bz.i45.i.i.i, label %ret_a_clone.i95.i.i.i, label %calc_tot.i46.i.i.i

ret_a_clone.i95.i.i.i:                            ; preds = %chk_bz.i44.i.i.i
  %dst.i128.i.i.i = tail call noalias align 16 dereferenceable_or_null(18) ptr @malloc(i64 18)
  %isnull.i129.i.i.i = icmp eq ptr %dst.i128.i.i.i, null
  br i1 %isnull.i129.i.i.i, label %oom.i137.i.i.i, label %mat_a.i.thread.i.i.i

oom.i137.i.i.i:                                   ; preds = %ret_a_clone.i95.i.i.i
  tail call fastcc void @archx_oom_fail()
  unreachable

mat_a.i.thread.i.i.i:                             ; preds = %ret_a_clone.i95.i.i.i
  tail call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(18) %dst.i128.i.i.i, ptr noundef nonnull align 1 dereferenceable(18) @.any.msg.36.0, i64 18, i1 false)
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i35.i.i.i)
  br label %alloc_heap.i.i.i.i

calc_tot.i46.i.i.i:                               ; preds = %chk_bz.i44.i.i.i
  %tot.i47.i.i.i = add nuw nsw i64 %blen.i42.i.i.i, 18
  %too_big.i48.i.i.i = icmp ugt i64 %blen.i42.i.i.i, 2147483629
  br i1 %too_big.i48.i.i.i, label %oom.i77.i.i.i, label %mat_b.i54.i.i.i

oom.i77.i.i.i:                                    ; preds = %alloc_heap.i63.i.i.i, %calc_tot.i46.i.i.i
  tail call fastcc void @archx_oom_fail()
  unreachable

mat_b.i54.i.i.i:                                  ; preds = %calc_tot.i46.i.i.i
  %bshort.i56.i.i.i = icmp ult i64 %blen.i42.i.i.i, 13
  br i1 %bshort.i56.i.i.i, label %mat_b_short.i87.i.i.i, label %mat_b_long.i57.i.i.i

mat_b_short.i87.i.i.i:                            ; preds = %mat_b.i54.i.i.i
  %bp4.i88.i.i.i = lshr i64 %bw0.i39.i.i.i, 32
  %bp4_32.i89.i.i.i = trunc i64 %bp4.i88.i.i.i to i32
  store i32 %bp4_32.i89.i.i.i, ptr %btmp.i35.i.i.i, align 4
  %btmp4.i90.i.i.i = getelementptr inbounds i8, ptr %btmp.i35.i.i.i, i64 4
  store i64 %bw1.i40.i.i.i, ptr %btmp4.i90.i.i.i, align 4
  br label %alloc_heap.i63.i.i.i

mat_b_long.i57.i.i.i:                             ; preds = %mat_b.i54.i.i.i
  %braw.i58.i.i.i = and i64 %bw1.i40.i.i.i, -4
  %blptr.i59.i.i.i = inttoptr i64 %braw.i58.i.i.i to ptr
  br label %alloc_heap.i63.i.i.i

alloc_heap.i63.i.i.i:                             ; preds = %mat_b_long.i57.i.i.i, %mat_b_short.i87.i.i.i
  %bptr.i61.i.i.i = phi ptr [ %btmp.i35.i.i.i, %mat_b_short.i87.i.i.i ], [ %blptr.i59.i.i.i, %mat_b_long.i57.i.i.i ]
  %hp.i64.i.i.i = tail call noalias align 16 ptr @malloc(i64 %tot.i47.i.i.i)
  %hnull.i65.i.i.i = icmp eq ptr %hp.i64.i.i.i, null
  br i1 %hnull.i65.i.i.i, label %oom.i77.i.i.i, label %archx_str_drop.exit33.i.i.i

archx_str_drop.exit33.i.i.i:                      ; preds = %alloc_heap.i63.i.i.i
  tail call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(18) %hp.i64.i.i.i, ptr noundef nonnull align 1 dereferenceable(18) @.any.msg.36.0, i64 18, i1 false)
  %dst_b.i69.i.i.i = getelementptr inbounds i8, ptr %hp.i64.i.i.i, i64 18
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 2 %dst_b.i69.i.i.i, ptr nonnull align 1 %bptr.i61.i.i.i, i64 %blen.i42.i.i.i, i1 false)
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i35.i.i.i)
  %tag.i17.i.i.i = and i64 %bw1.i40.i.i.i, 1
  %owned.not.i18.i.i.i = icmp eq i64 %tag.i17.i.i.i, 0
  %or.cond.i.i.i = select i1 %bshort.i56.i.i.i, i1 true, i1 %owned.not.i18.i.i.i
  br i1 %or.cond.i.i.i, label %archx_str_drop.exit22.i.i.i, label %do_free.i19.i.i.i

do_free.i19.i.i.i:                                ; preds = %archx_str_drop.exit33.i.i.i
  %raw.i20.i.i.i = and i64 %bw1.i40.i.i.i, -2
  %ptr.i21.i.i.i = inttoptr i64 %raw.i20.i.i.i to ptr
  tail call void @free(ptr %ptr.i21.i.i.i)
  br label %archx_str_drop.exit22.i.i.i

archx_str_drop.exit22.i.i.i:                      ; preds = %do_free.i19.i.i.i, %archx_str_drop.exit33.i.i.i
  %too_big.i.i.i.i = icmp eq i64 %blen.i42.i.i.i, 2147483629
  br i1 %too_big.i.i.i.i, label %oom.i.i.i.i, label %mat_a.i.i.i.i

oom.i.i.i.i:                                      ; preds = %alloc_heap.i.i.i.i, %archx_str_drop.exit22.i.i.i
  tail call fastcc void @archx_oom_fail()
  unreachable

mat_a.i.i.i.i:                                    ; preds = %archx_str_drop.exit22.i.i.i
  %tot.i.i.i.i = add nuw nsw i64 %blen.i42.i.i.i, 19
  br label %alloc_heap.i.i.i.i

alloc_heap.i.i.i.i:                               ; preds = %mat_a.i.i.i.i, %mat_a.i.thread.i.i.i
  %alen.i202209224.i.i.i = phi i64 [ 18, %mat_a.i.thread.i.i.i ], [ %tot.i47.i.i.i, %mat_a.i.i.i.i ]
  %tot.i213220.i.i.i = phi i64 [ 19, %mat_a.i.thread.i.i.i ], [ %tot.i.i.i.i, %mat_a.i.i.i.i ]
  %aptr.i184.i.i.i = phi ptr [ %dst.i128.i.i.i, %mat_a.i.thread.i.i.i ], [ %hp.i64.i.i.i, %mat_a.i.i.i.i ]
  %hp.i.i.i.i = tail call noalias align 16 ptr @malloc(i64 %tot.i213220.i.i.i)
  %hnull.i.i.i.i = icmp eq ptr %hp.i.i.i.i, null
  br i1 %hnull.i.i.i.i, label %oom.i.i.i.i, label %archx_any_error_msg.exit.i.i

archx_any_error_msg.exit.i.i:                     ; preds = %alloc_heap.i.i.i.i
  tail call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(1) %hp.i.i.i.i, ptr noundef nonnull align 16 dereferenceable(1) %aptr.i184.i.i.i, i64 %alen.i202209224.i.i.i, i1 false)
  %dst_b.i.i.i.i = getelementptr inbounds i8, ptr %hp.i.i.i.i, i64 %alen.i202209224.i.i.i
  store i8 39, ptr %dst_b.i.i.i.i, align 1
  tail call void @free(ptr nonnull %aptr.i184.i.i.i)
  %loc.i.i.i = load i64, ptr @__archx_any_loc, align 8
  %col.i.i.i = and i64 %loc.i.i.i, 4294967295
  %line.i.i.i = lshr i64 %loc.i.i.i, 32
  %len32.i.i.i = trunc i64 %tot.i213220.i.i.i to i32
  %r.i.i.i = tail call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.any.trap.fmt, ptr nonnull @.any.srcfile, i64 %line.i.i.i, i64 %col.i.i.i, ptr nonnull @.any.kind.type, i32 %len32.i.i.i, ptr nonnull %hp.i.i.i.i)
  tail call void @exit(i32 101)
  unreachable

k_str.i:                                          ; preds = %rehash_item
  %ps.i = getelementptr inbounds %ArchxStr, ptr %new_keys78, i64 %i58
  %vs.unpack.i = load i64, ptr %ps.i, align 8
  %vs.elt1.i = getelementptr inbounds %ArchxStr, ptr %new_keys78, i64 %i58, i32 1
  %vs.unpack2.i = load i64, ptr %vs.elt1.i, align 8
  %len.i.i = and i64 %vs.unpack.i, 4294967295
  %short.i.i = icmp ult i64 %len.i.i, 13
  br i1 %short.i.i, label %sso_hash.i.i, label %l_body.i.preheader.i

sso_hash.i.i:                                     ; preds = %k_str.i
  %p0_raw.i.i = lshr i64 %vs.unpack.i, 32
  %le4.i.i = icmp ult i64 %len.i.i, 5
  br i1 %le4.i.i, label %sso_le4.i.i, label %sso_gt4.i.i

sso_le4.i.i:                                      ; preds = %sso_hash.i.i
  %sh0.i.i = shl nuw nsw i64 %len.i.i, 3
  %notmask1.i.i = shl nsw i64 -1, %sh0.i.i
  %m0.i.i = xor i64 %notmask1.i.i, -1
  %p0_4.i.i = and i64 %p0_raw.i.i, %m0.i.i
  br label %sso_mix.i.i

sso_gt4.i.i:                                      ; preds = %sso_hash.i.i
  %eq12.i.i = icmp eq i64 %len.i.i, 12
  br i1 %eq12.i.i, label %sso_mix.i.i, label %sso_mid.i.i

sso_mid.i.i:                                      ; preds = %sso_gt4.i.i
  %rem.i.i = shl nuw nsw i64 %len.i.i, 3
  %sh1.i.i = add nsw i64 %rem.i.i, -32
  %notmask.i.i = shl nsw i64 -1, %sh1.i.i
  %m1.i12.i = xor i64 %notmask.i.i, -1
  %p1_m.i.i = and i64 %vs.unpack2.i, %m1.i12.i
  br label %sso_mix.i.i

sso_mix.i.i:                                      ; preds = %sso_mid.i.i, %sso_gt4.i.i, %sso_le4.i.i
  %p0.i.i = phi i64 [ %p0_4.i.i, %sso_le4.i.i ], [ %p0_raw.i.i, %sso_mid.i.i ], [ %p0_raw.i.i, %sso_gt4.i.i ]
  %p1.i.i = phi i64 [ 0, %sso_le4.i.i ], [ %p1_m.i.i, %sso_mid.i.i ], [ %vs.unpack2.i, %sso_gt4.i.i ]
  %a0.i.i = mul i64 %p0.i.i, -7046029254386353131
  %a1.i.i = mul i64 %p1.i.i, -4417276706812531889
  %ax.i.i = xor i64 %a1.i.i, %a0.i.i
  %s1.i10.i.i = lshr i64 %ax.i.i, 30
  %11 = xor i64 %len.i.i, %s1.i10.i.i
  %x1.i11.i.i = xor i64 %11, %ax.i.i
  %m1.i12.i.i = mul i64 %x1.i11.i.i, -4658895280553007687
  %s2.i13.i.i = lshr i64 %m1.i12.i.i, 27
  %x2.i14.i.i = xor i64 %s2.i13.i.i, %m1.i12.i.i
  %m2.i15.i.i = mul i64 %x2.i14.i.i, -7723592293110705685
  %s3.i16.i.i = lshr i64 %m2.i15.i.i, 31
  %x3.i17.i.i = xor i64 %s3.i16.i.i, %m2.i15.i.i
  br label %archx_dict_key_hash_at.exit

l_body.i.preheader.i:                             ; preds = %k_str.i
  %raw.i.i = and i64 %vs.unpack2.i, -4
  %ptr.i.i = inttoptr i64 %raw.i.i to ptr
  %seed.i.i = mul i64 %len.i.i, -7046029254386353131
  %12 = add nsw i64 %len.i.i, -8
  %13 = icmp ult i64 %12, 8
  br i1 %13, label %l_tail_cond.i.preheader.i.unr-lcssa, label %l_body.i.preheader.i.new

l_body.i.preheader.i.new:                         ; preds = %l_body.i.preheader.i
  %14 = lshr i64 %12, 3
  %15 = add nuw nsw i64 %14, 1
  %unroll_iter = and i64 %15, 4611686018427387902
  br label %l_body.i.i

l_tail_cond.i.preheader.i.unr-lcssa:              ; preds = %l_body.i.i, %l_body.i.preheader.i
  %acc_next.i.i.lcssa.ph = phi i64 [ undef, %l_body.i.preheader.i ], [ %acc_next.i.i.1, %l_body.i.i ]
  %idx_next.i.i.lcssa.ph = phi i64 [ undef, %l_body.i.preheader.i ], [ %idx_next.i.i.1, %l_body.i.i ]
  %acc.i37.i.unr = phi i64 [ %seed.i.i, %l_body.i.preheader.i ], [ %acc_next.i.i.1, %l_body.i.i ]
  %idx.i36.i.unr = phi i64 [ 0, %l_body.i.preheader.i ], [ %idx_next.i.i.1, %l_body.i.i ]
  %16 = and i64 %12, 8
  %lcmp.mod.not.not = icmp eq i64 %16, 0
  br i1 %lcmp.mod.not.not, label %l_body.i.i.epil, label %l_tail_cond.i.preheader.i

l_body.i.i.epil:                                  ; preds = %l_tail_cond.i.preheader.i.unr-lcssa
  %lp.i.i.epil = getelementptr inbounds i8, ptr %ptr.i.i, i64 %idx.i36.i.unr
  %lane.i.i.epil = load i64, ptr %lp.i.i.epil, align 4
  %lm.i.i.epil = mul i64 %lane.i.i.epil, -4417276706812531889
  %lx.i.i.epil = xor i64 %lm.i.i.epil, %acc.i37.i.unr
  %s1.i2.i.i.epil = lshr i64 %lx.i.i.epil, 30
  %x1.i3.i.i.epil = xor i64 %s1.i2.i.i.epil, %lx.i.i.epil
  %m1.i4.i.i.epil = mul i64 %x1.i3.i.i.epil, -4658895280553007687
  %s2.i5.i.i.epil = lshr i64 %m1.i4.i.i.epil, 27
  %x2.i6.i.i.epil = xor i64 %s2.i5.i.i.epil, %m1.i4.i.i.epil
  %m2.i7.i.i.epil = mul i64 %x2.i6.i.i.epil, -7723592293110705685
  %s3.i8.i.i.epil = lshr i64 %m2.i7.i.i.epil, 31
  %x3.i9.i.i.epil = xor i64 %s3.i8.i.i.epil, %m2.i7.i.i.epil
  %acc_next.i.i.epil = add i64 %x3.i9.i.i.epil, %idx.i36.i.unr
  %idx_next.i.i.epil = add nuw nsw i64 %idx.i36.i.unr, 8
  br label %l_tail_cond.i.preheader.i

l_tail_cond.i.preheader.i:                        ; preds = %l_tail_cond.i.preheader.i.unr-lcssa, %l_body.i.i.epil
  %acc_next.i.i.lcssa = phi i64 [ %acc_next.i.i.lcssa.ph, %l_tail_cond.i.preheader.i.unr-lcssa ], [ %acc_next.i.i.epil, %l_body.i.i.epil ]
  %idx_next.i.i.lcssa = phi i64 [ %idx_next.i.i.lcssa.ph, %l_tail_cond.i.preheader.i.unr-lcssa ], [ %idx_next.i.i.epil, %l_body.i.i.epil ]
  %tmore.i39.i = icmp ult i64 %idx_next.i.i.lcssa, %len.i.i
  br i1 %tmore.i39.i, label %l_tail_body.i.i.preheader, label %l_done.i.i

l_tail_body.i.i.preheader:                        ; preds = %l_tail_cond.i.preheader.i
  %17 = sub i64 %vs.unpack.i, %idx_next.i.i.lcssa
  %xtraiter113 = and i64 %17, 3
  %lcmp.mod114.not = icmp eq i64 %xtraiter113, 0
  br i1 %lcmp.mod114.not, label %l_tail_body.i.i.prol.loopexit, label %l_tail_body.i.i.prol

l_tail_body.i.i.prol:                             ; preds = %l_tail_body.i.i.preheader, %l_tail_body.i.i.prol
  %tacc.i41.i.prol = phi i64 [ %tacc_next.i.i.prol, %l_tail_body.i.i.prol ], [ %acc_next.i.i.lcssa, %l_tail_body.i.i.preheader ]
  %ti.i40.i.prol = phi i64 [ %ti_next.i.i.prol, %l_tail_body.i.i.prol ], [ %idx_next.i.i.lcssa, %l_tail_body.i.i.preheader ]
  %prol.iter = phi i64 [ %prol.iter.next, %l_tail_body.i.i.prol ], [ 0, %l_tail_body.i.i.preheader ]
  %tp.i.i.prol = getelementptr inbounds i8, ptr %ptr.i.i, i64 %ti.i40.i.prol
  %tb.i.i.prol = load i8, ptr %tp.i.i.prol, align 1
  %tz.i.i.prol = zext i8 %tb.i.i.prol to i64
  %tx.i.i.prol = xor i64 %tacc.i41.i.prol, %tz.i.i.prol
  %tacc_next.i.i.prol = mul i64 %tx.i.i.prol, 1099511628211
  %ti_next.i.i.prol = add nuw nsw i64 %ti.i40.i.prol, 1
  %prol.iter.next = add i64 %prol.iter, 1
  %prol.iter.cmp.not = icmp eq i64 %prol.iter.next, %xtraiter113
  br i1 %prol.iter.cmp.not, label %l_tail_body.i.i.prol.loopexit, label %l_tail_body.i.i.prol, !llvm.loop !379

l_tail_body.i.i.prol.loopexit:                    ; preds = %l_tail_body.i.i.prol, %l_tail_body.i.i.preheader
  %tacc_next.i.i.lcssa.unr = phi i64 [ undef, %l_tail_body.i.i.preheader ], [ %tacc_next.i.i.prol, %l_tail_body.i.i.prol ]
  %tacc.i41.i.unr = phi i64 [ %acc_next.i.i.lcssa, %l_tail_body.i.i.preheader ], [ %tacc_next.i.i.prol, %l_tail_body.i.i.prol ]
  %ti.i40.i.unr = phi i64 [ %idx_next.i.i.lcssa, %l_tail_body.i.i.preheader ], [ %ti_next.i.i.prol, %l_tail_body.i.i.prol ]
  %18 = sub i64 %idx_next.i.i.lcssa, %len.i.i
  %19 = icmp ugt i64 %18, -4
  br i1 %19, label %l_done.i.i, label %l_tail_body.i.i.preheader.new

l_tail_body.i.i.preheader.new:                    ; preds = %l_tail_body.i.i.prol.loopexit
  %invariant.gep = getelementptr i8, ptr %ptr.i.i, i64 1
  %invariant.gep137 = getelementptr i8, ptr %ptr.i.i, i64 2
  %invariant.gep139 = getelementptr i8, ptr %ptr.i.i, i64 3
  br label %l_tail_body.i.i

l_body.i.i:                                       ; preds = %l_body.i.i, %l_body.i.preheader.i.new
  %acc.i37.i = phi i64 [ %seed.i.i, %l_body.i.preheader.i.new ], [ %acc_next.i.i.1, %l_body.i.i ]
  %idx.i36.i = phi i64 [ 0, %l_body.i.preheader.i.new ], [ %idx_next.i.i.1, %l_body.i.i ]
  %niter = phi i64 [ 0, %l_body.i.preheader.i.new ], [ %niter.next.1, %l_body.i.i ]
  %lp.i.i = getelementptr inbounds i8, ptr %ptr.i.i, i64 %idx.i36.i
  %lane.i.i = load i64, ptr %lp.i.i, align 4
  %lm.i.i = mul i64 %lane.i.i, -4417276706812531889
  %lx.i.i = xor i64 %lm.i.i, %acc.i37.i
  %s1.i2.i.i = lshr i64 %lx.i.i, 30
  %x1.i3.i.i = xor i64 %s1.i2.i.i, %lx.i.i
  %m1.i4.i.i = mul i64 %x1.i3.i.i, -4658895280553007687
  %s2.i5.i.i = lshr i64 %m1.i4.i.i, 27
  %x2.i6.i.i = xor i64 %s2.i5.i.i, %m1.i4.i.i
  %m2.i7.i.i = mul i64 %x2.i6.i.i, -7723592293110705685
  %s3.i8.i.i = lshr i64 %m2.i7.i.i, 31
  %x3.i9.i.i = xor i64 %s3.i8.i.i, %m2.i7.i.i
  %acc_next.i.i = add i64 %x3.i9.i.i, %idx.i36.i
  %idx_next.i.i = or disjoint i64 %idx.i36.i, 8
  %lp.i.i.1 = getelementptr inbounds i8, ptr %ptr.i.i, i64 %idx_next.i.i
  %lane.i.i.1 = load i64, ptr %lp.i.i.1, align 4
  %lm.i.i.1 = mul i64 %lane.i.i.1, -4417276706812531889
  %lx.i.i.1 = xor i64 %lm.i.i.1, %acc_next.i.i
  %s1.i2.i.i.1 = lshr i64 %lx.i.i.1, 30
  %x1.i3.i.i.1 = xor i64 %s1.i2.i.i.1, %lx.i.i.1
  %m1.i4.i.i.1 = mul i64 %x1.i3.i.i.1, -4658895280553007687
  %s2.i5.i.i.1 = lshr i64 %m1.i4.i.i.1, 27
  %x2.i6.i.i.1 = xor i64 %s2.i5.i.i.1, %m1.i4.i.i.1
  %m2.i7.i.i.1 = mul i64 %x2.i6.i.i.1, -7723592293110705685
  %s3.i8.i.i.1 = lshr i64 %m2.i7.i.i.1, 31
  %x3.i9.i.i.1 = xor i64 %s3.i8.i.i.1, %m2.i7.i.i.1
  %acc_next.i.i.1 = add i64 %x3.i9.i.i.1, %idx_next.i.i
  %idx_next.i.i.1 = add nuw nsw i64 %idx.i36.i, 16
  %niter.next.1 = add i64 %niter, 2
  %niter.ncmp.1.not = icmp eq i64 %niter.next.1, %unroll_iter
  br i1 %niter.ncmp.1.not, label %l_tail_cond.i.preheader.i.unr-lcssa, label %l_body.i.i

l_tail_body.i.i:                                  ; preds = %l_tail_body.i.i, %l_tail_body.i.i.preheader.new
  %tacc.i41.i = phi i64 [ %tacc.i41.i.unr, %l_tail_body.i.i.preheader.new ], [ %tacc_next.i.i.3, %l_tail_body.i.i ]
  %ti.i40.i = phi i64 [ %ti.i40.i.unr, %l_tail_body.i.i.preheader.new ], [ %ti_next.i.i.3, %l_tail_body.i.i ]
  %tp.i.i = getelementptr inbounds i8, ptr %ptr.i.i, i64 %ti.i40.i
  %tb.i.i = load i8, ptr %tp.i.i, align 1
  %tz.i.i = zext i8 %tb.i.i to i64
  %tx.i.i = xor i64 %tacc.i41.i, %tz.i.i
  %tacc_next.i.i = mul i64 %tx.i.i, 1099511628211
  %gep = getelementptr i8, ptr %invariant.gep, i64 %ti.i40.i
  %tb.i.i.1 = load i8, ptr %gep, align 1
  %tz.i.i.1 = zext i8 %tb.i.i.1 to i64
  %tx.i.i.1 = xor i64 %tacc_next.i.i, %tz.i.i.1
  %tacc_next.i.i.1 = mul i64 %tx.i.i.1, 1099511628211
  %gep138 = getelementptr i8, ptr %invariant.gep137, i64 %ti.i40.i
  %tb.i.i.2 = load i8, ptr %gep138, align 1
  %tz.i.i.2 = zext i8 %tb.i.i.2 to i64
  %tx.i.i.2 = xor i64 %tacc_next.i.i.1, %tz.i.i.2
  %tacc_next.i.i.2 = mul i64 %tx.i.i.2, 1099511628211
  %gep140 = getelementptr i8, ptr %invariant.gep139, i64 %ti.i40.i
  %tb.i.i.3 = load i8, ptr %gep140, align 1
  %tz.i.i.3 = zext i8 %tb.i.i.3 to i64
  %tx.i.i.3 = xor i64 %tacc_next.i.i.2, %tz.i.i.3
  %tacc_next.i.i.3 = mul i64 %tx.i.i.3, 1099511628211
  %ti_next.i.i.3 = add nuw nsw i64 %ti.i40.i, 4
  %exitcond.not.i.3 = icmp eq i64 %ti_next.i.i.3, %len.i.i
  br i1 %exitcond.not.i.3, label %l_done.i.i, label %l_tail_body.i.i

l_done.i.i:                                       ; preds = %l_tail_body.i.i.prol.loopexit, %l_tail_body.i.i, %l_tail_cond.i.preheader.i
  %tacc.i.lcssa.i = phi i64 [ %acc_next.i.i.lcssa, %l_tail_cond.i.preheader.i ], [ %tacc_next.i.i.lcssa.unr, %l_tail_body.i.i.prol.loopexit ], [ %tacc_next.i.i.3, %l_tail_body.i.i ]
  %s1.i.i.i = lshr i64 %tacc.i.lcssa.i, 30
  %x1.i.i.i = xor i64 %s1.i.i.i, %tacc.i.lcssa.i
  %m1.i.i.i = mul i64 %x1.i.i.i, -4658895280553007687
  %s2.i.i.i = lshr i64 %m1.i.i.i, 27
  %x2.i.i.i = xor i64 %s2.i.i.i, %m1.i.i.i
  %m2.i.i.i = mul i64 %x2.i.i.i, -7723592293110705685
  %s3.i.i.i = lshr i64 %m2.i.i.i, 31
  %x3.i.i.i = xor i64 %s3.i.i.i, %m2.i.i.i
  br label %archx_dict_key_hash_at.exit

k_big.i:                                          ; preds = %rehash_item
  %pb.i = getelementptr inbounds %ArchxBig, ptr %new_keys78, i64 %i58
  %vb.unpack.i = load i64, ptr %pb.i, align 8
  %vb.elt4.i = getelementptr inbounds %ArchxBig, ptr %new_keys78, i64 %i58, i32 1
  %vb.unpack5.i = load ptr, ptr %vb.elt4.i, align 8
  %isnull.i.i = icmp eq ptr %vb.unpack5.i, null
  br i1 %isnull.i.i, label %archx_bigint_hash.exit.i, label %h_heap.i.i

h_heap.i.i:                                       ; preds = %k_big.i
  %ln.i.i = load i64, ptr %vb.unpack5.i, align 8
  %neg.i.i = icmp slt i64 %ln.i.i, 0
  %n.i.i = tail call i64 @llvm.abs.i64(i64 %ln.i.i, i1 false)
  %is1.i23.i = icmp eq i64 %n.i.i, 1
  br i1 %is1.i23.i, label %h_one.i.i, label %h_many.i.i

h_one.i.i:                                        ; preds = %h_heap.i.i
  %lp.i33.i = getelementptr i64, ptr %vb.unpack5.i, i64 1
  %lv.i34.i = load i64, ptr %lp.i33.i, align 8
  %nv.i.i = sub i64 0, %lv.i34.i
  %signed.i.i = select i1 %neg.i.i, i64 %nv.i.i, i64 %lv.i34.i
  br label %archx_bigint_hash.exit.i

h_many.i.i:                                       ; preds = %h_heap.i.i
  %more18.i.i = icmp sgt i64 %n.i.i, 0
  br i1 %more18.i.i, label %h_body.i.i.preheader, label %h_done.i.i

h_body.i.i.preheader:                             ; preds = %h_many.i.i
  %xtraiter115 = and i64 %n.i.i, 3
  %lcmp.mod116.not = icmp eq i64 %xtraiter115, 0
  br i1 %lcmp.mod116.not, label %h_body.i.i.prol.loopexit, label %h_body.i.i.prol

h_body.i.i.prol:                                  ; preds = %h_body.i.i.preheader, %h_body.i.i.prol
  %iv20.i.i.prol = phi i64 [ %im1.i.i.prol, %h_body.i.i.prol ], [ %n.i.i, %h_body.i.i.preheader ]
  %x1719.i.i.prol = phi i64 [ %x.i.i.prol, %h_body.i.i.prol ], [ %n.i.i, %h_body.i.i.preheader ]
  %prol.iter117 = phi i64 [ %prol.iter117.next, %h_body.i.i.prol ], [ 0, %h_body.i.i.preheader ]
  %lp2.i.i.prol = getelementptr i64, ptr %vb.unpack5.i, i64 %iv20.i.i.prol
  %lv2.i.i.prol = load i64, ptr %lp2.i.i.prol, align 8
  %m.i.i.prol = mul i64 %x1719.i.i.prol, 1000003
  %x.i.i.prol = xor i64 %m.i.i.prol, %lv2.i.i.prol
  %im1.i.i.prol = add nsw i64 %iv20.i.i.prol, -1
  %prol.iter117.next = add i64 %prol.iter117, 1
  %prol.iter117.cmp.not = icmp eq i64 %prol.iter117.next, %xtraiter115
  br i1 %prol.iter117.cmp.not, label %h_body.i.i.prol.loopexit, label %h_body.i.i.prol, !llvm.loop !380

h_body.i.i.prol.loopexit:                         ; preds = %h_body.i.i.prol, %h_body.i.i.preheader
  %iv20.i.i.unr = phi i64 [ %n.i.i, %h_body.i.i.preheader ], [ %im1.i.i.prol, %h_body.i.i.prol ]
  %x1719.i.i.unr = phi i64 [ %n.i.i, %h_body.i.i.preheader ], [ %x.i.i.prol, %h_body.i.i.prol ]
  %x.i.i.lcssa.unr = phi i64 [ undef, %h_body.i.i.preheader ], [ %x.i.i.prol, %h_body.i.i.prol ]
  %20 = icmp ult i64 %n.i.i, 4
  br i1 %20, label %h_done.i.i, label %h_body.i.i.preheader.new

h_body.i.i.preheader.new:                         ; preds = %h_body.i.i.prol.loopexit
  %invariant.gep141 = getelementptr i64, ptr %vb.unpack5.i, i64 -1
  %invariant.gep143 = getelementptr i64, ptr %vb.unpack5.i, i64 -2
  br label %h_body.i.i

h_body.i.i:                                       ; preds = %h_body.i.i, %h_body.i.i.preheader.new
  %iv20.i.i = phi i64 [ %iv20.i.i.unr, %h_body.i.i.preheader.new ], [ %im1.i.i.3, %h_body.i.i ]
  %x1719.i.i = phi i64 [ %x1719.i.i.unr, %h_body.i.i.preheader.new ], [ %x.i.i.3, %h_body.i.i ]
  %lp2.i.i = getelementptr i64, ptr %vb.unpack5.i, i64 %iv20.i.i
  %lv2.i.i = load i64, ptr %lp2.i.i, align 8
  %m.i.i = mul i64 %x1719.i.i, 1000003
  %x.i.i = xor i64 %m.i.i, %lv2.i.i
  %gep142 = getelementptr i64, ptr %invariant.gep141, i64 %iv20.i.i
  %lv2.i.i.1 = load i64, ptr %gep142, align 8
  %m.i.i.1 = mul i64 %x.i.i, 1000003
  %x.i.i.1 = xor i64 %m.i.i.1, %lv2.i.i.1
  %gep144 = getelementptr i64, ptr %invariant.gep143, i64 %iv20.i.i
  %lv2.i.i.2 = load i64, ptr %gep144, align 8
  %m.i.i.2 = mul i64 %x.i.i.1, 1000003
  %x.i.i.2 = xor i64 %m.i.i.2, %lv2.i.i.2
  %im1.i.i.2 = add nsw i64 %iv20.i.i, -3
  %lp2.i.i.3 = getelementptr i64, ptr %vb.unpack5.i, i64 %im1.i.i.2
  %lv2.i.i.3 = load i64, ptr %lp2.i.i.3, align 8
  %m.i.i.3 = mul i64 %x.i.i.2, 1000003
  %x.i.i.3 = xor i64 %m.i.i.3, %lv2.i.i.3
  %im1.i.i.3 = add nsw i64 %iv20.i.i, -4
  %more.i32.i.3 = icmp ugt i64 %im1.i.i.2, 1
  br i1 %more.i32.i.3, label %h_body.i.i, label %h_done.i.i

h_done.i.i:                                       ; preds = %h_body.i.i.prol.loopexit, %h_body.i.i, %h_many.i.i
  %af.i.i = phi i64 [ %n.i.i, %h_many.i.i ], [ %x.i.i.lcssa.unr, %h_body.i.i.prol.loopexit ], [ %x.i.i.3, %h_body.i.i ]
  %nacc.i.i = sub i64 0, %af.i.i
  %f.i.i = select i1 %neg.i.i, i64 %nacc.i.i, i64 %af.i.i
  br label %archx_bigint_hash.exit.i

archx_bigint_hash.exit.i:                         ; preds = %h_done.i.i, %h_one.i.i, %k_big.i
  %f.sink24.i.i = phi i64 [ %f.i.i, %h_done.i.i ], [ %signed.i.i, %h_one.i.i ], [ %vb.unpack.i, %k_big.i ]
  %s1.i.i24.i = lshr i64 %f.sink24.i.i, 30
  %x1.i.i25.i = xor i64 %s1.i.i24.i, %f.sink24.i.i
  %m1.i.i26.i = mul i64 %x1.i.i25.i, -4658895280553007687
  %s2.i.i27.i = lshr i64 %m1.i.i26.i, 27
  %x2.i.i28.i = xor i64 %s2.i.i27.i, %m1.i.i26.i
  %m2.i.i29.i = mul i64 %x2.i.i28.i, -7723592293110705685
  %s3.i.i30.i = lshr i64 %m2.i.i29.i, 31
  %x3.i.i31.i = xor i64 %s3.i.i30.i, %m2.i.i29.i
  br label %archx_dict_key_hash_at.exit

archx_dict_key_hash_at.exit:                      ; preds = %k_i64.i, %k_any.i, %h_i64.i.i, %h_flt.i.i, %sso_mix.i.i.i, %l_done.i.i.i, %h_big_small.i.i, %h_big_one.i.i, %h_big_fin.i.i, %h_fn.i.i, %sso_mix.i.i, %l_done.i.i, %archx_bigint_hash.exit.i
  %common.ret.op.i41 = phi i64 [ %x3.i.i, %k_i64.i ], [ %x3.i.i31.i, %archx_bigint_hash.exit.i ], [ %x3.i40.i.i, %h_i64.i.i ], [ %x3.i32.i.i, %h_flt.i.i ], [ %x3.i24.i.i, %h_big_small.i.i ], [ %x3.i16.i.i, %h_big_one.i.i ], [ %x3.i8.i.i, %h_big_fin.i.i ], [ %x3.i.i20.i, %h_fn.i.i ], [ 5871781006564002453, %k_any.i ], [ %x3.i17.i.i.i, %sso_mix.i.i.i ], [ %x3.i.i.i.i, %l_done.i.i.i ], [ %x3.i17.i.i, %sso_mix.i.i ], [ %x3.i.i.i, %l_done.i.i ]
  %h2_64 = lshr i64 %common.ret.op.i41, 57
  %h2 = trunc i64 %h2_64 to i8
  %pos48 = and i64 %common.ret.op.i41, %new_mask
  %gp49 = getelementptr inbounds i8, ptr %new_ctrl75, i64 %pos48
  %grp50 = load <16 x i8>, ptr %gp49, align 1
  %ecmp51 = icmp eq <16 x i8> %grp50, <i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128>
  %ebits52 = bitcast <16 x i1> %ecmp51 to i16
  %has_e.not53 = icmp eq i16 %ebits52, 0
  br i1 %has_e.not53, label %rprobe_next, label %rehash_put

rprobe_next:                                      ; preds = %archx_dict_key_hash_at.exit, %rprobe_next
  %pos55 = phi i64 [ %pos, %rprobe_next ], [ %pos48, %archx_dict_key_hash_at.exit ]
  %step54 = phi i64 [ %step_next, %rprobe_next ], [ 0, %archx_dict_key_hash_at.exit ]
  %step_next = add i64 %step54, 16
  %padd = add i64 %step_next, %pos55
  %pos = and i64 %padd, %new_mask
  %gp = getelementptr inbounds i8, ptr %new_ctrl75, i64 %pos
  %grp = load <16 x i8>, ptr %gp, align 1
  %ecmp = icmp eq <16 x i8> %grp, <i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128>
  %ebits = bitcast <16 x i1> %ecmp to i16
  %has_e.not = icmp eq i16 %ebits, 0
  br i1 %has_e.not, label %rprobe_next, label %rehash_put

rehash_put:                                       ; preds = %rprobe_next, %archx_dict_key_hash_at.exit
  %pos.lcssa = phi i64 [ %pos48, %archx_dict_key_hash_at.exit ], [ %pos, %rprobe_next ]
  %ebits.lcssa = phi i16 [ %ebits52, %archx_dict_key_hash_at.exit ], [ %ebits, %rprobe_next ]
  %21 = tail call i16 @llvm.cttz.i16(i16 %ebits.lcssa, i1 true), !range !367
  %tz64 = zext nneg i16 %21 to i64
  %s_add = add i64 %pos.lcssa, %tz64
  %slot = and i64 %s_add, %new_mask
  %p.i = getelementptr inbounds i8, ptr %new_ctrl75, i64 %slot
  store i8 %h2, ptr %p.i, align 1
  %mir.i = icmp ult i64 %slot, 16
  br i1 %mir.i, label %do_mir.i, label %archx_dict_set_ctrl.exit

do_mir.i:                                         ; preds = %rehash_put
  %mp.i = getelementptr i8, ptr %0, i64 %slot
  store i8 %h2, ptr %mp.i, align 1
  br label %archx_dict_set_ctrl.exit

archx_dict_set_ctrl.exit:                         ; preds = %rehash_put, %do_mir.i
  %ip = getelementptr inbounds i32, ptr %idx_base81, i64 %slot
  %i32v = trunc i64 %i58 to i32
  store i32 %i32v, ptr %ip, align 4
  %i_next = add nuw nsw i64 %i58, 1
  %exitcond.not = icmp eq i64 %i_next, %len
  br i1 %exitcond.not, label %rehash_done, label %rehash_item

rehash_done:                                      ; preds = %archx_dict_set_ctrl.exit, %alloc_done.thread82, %alloc_done
  %new_vals79 = phi ptr [ %new_vals, %alloc_done ], [ %common.ret.op.i, %alloc_done.thread82 ], [ %new_vals80, %archx_dict_set_ctrl.exit ]
  %new_keys77 = phi ptr [ %new_keys, %alloc_done ], [ %common.ret.op.i16, %alloc_done.thread82 ], [ %new_keys78, %archx_dict_set_ctrl.exit ]
  %new_ctrl76 = phi ptr [ %new_ctrl, %alloc_done ], [ %common.ret.op.i36, %alloc_done.thread82 ], [ %new_ctrl75, %archx_dict_set_ctrl.exit ]
  %used_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i64 0, i32 1
  store i64 %len, ptr %used_p, align 8
  store i64 %new_mask, ptr %mask_p, align 8
  store ptr %new_ctrl76, ptr %ctrl_p, align 8
  store ptr %new_keys77, ptr %keys_p, align 8
  store ptr %new_vals79, ptr %vals_p, align 8
  ret void
}

; Function Attrs: cold noreturn nounwind
define private fastcc void @archx_key_fail() unnamed_addr #2 {
entry:
  %puts = tail call i32 @puts(ptr nonnull dereferenceable(1) @str.4)
  tail call void @exit(i32 101)
  unreachable
}

; Function Attrs: mustprogress nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i32 @llvm.cttz.i32(i32, i1 immarg) #10

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.umax.i64(i64, i64) #12

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.abs.i64(i64, i1 immarg) #12

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.smin.i64(i64, i64) #12

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.smax.i64(i64, i64) #12

; Function Attrs: nofree nounwind willreturn memory(argmem: read)
declare i32 @bcmp(ptr nocapture, ptr nocapture, i64) local_unnamed_addr #13

; Function Attrs: nofree nounwind
declare noundef i32 @puts(ptr nocapture noundef readonly) local_unnamed_addr #3

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i16 @llvm.cttz.i16(i16, i1 immarg) #12

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(i64 immarg, ptr nocapture) #14

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(i64 immarg, ptr nocapture) #14

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare <2 x i64> @llvm.smax.v2i64(<2 x i64>, <2 x i64>) #12

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.vector.reduce.smax.v2i64(<2 x i64>) #12

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare <2 x i64> @llvm.smin.v2i64(<2 x i64>, <2 x i64>) #12

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.vector.reduce.smin.v2i64(<2 x i64>) #12

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare <2 x double> @llvm.sqrt.v2f64(<2 x double>) #12

attributes #0 = { nounwind }
attributes #1 = { noinline nounwind }
attributes #2 = { cold noreturn nounwind }
attributes #3 = { nofree nounwind }
attributes #4 = { mustprogress nofree nounwind willreturn allockind("alloc,uninitialized") allocsize(0) memory(inaccessiblemem: readwrite) "alloc-family"="malloc" }
attributes #5 = { mustprogress nofree nounwind willreturn allockind("alloc,zeroed") allocsize(0,1) memory(inaccessiblemem: readwrite) "alloc-family"="malloc" }
attributes #6 = { mustprogress nounwind willreturn allockind("realloc") allocsize(1) memory(argmem: readwrite, inaccessiblemem: readwrite) "alloc-family"="malloc" }
attributes #7 = { mustprogress nounwind willreturn allockind("free") memory(argmem: readwrite, inaccessiblemem: readwrite) "alloc-family"="malloc" }
attributes #8 = { mustprogress nocallback nofree nounwind willreturn memory(argmem: write) }
attributes #9 = { mustprogress nocallback nofree nounwind willreturn memory(argmem: readwrite) }
attributes #10 = { mustprogress nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #11 = { mustprogress nofree nounwind willreturn memory(argmem: read) }
attributes #12 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #13 = { nofree nounwind willreturn memory(argmem: read) }
attributes #14 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }

!llvm.module.flags = !{!0, !1, !2, !3}
!archx.proofs = !{!4, !5, !6, !7, !8, !9, !10, !11, !12, !13, !14, !15, !16, !17, !18, !19, !20, !21, !22, !23, !24, !25, !26, !27, !28, !29, !30, !31, !32, !33, !34, !34, !35, !35, !36, !37, !38, !39, !40, !41, !42, !43, !44, !45, !46, !47, !48, !49, !50, !51, !52, !53, !54, !55, !56, !57, !58, !59, !60, !61, !62, !63, !64, !65, !66, !67, !68, !69, !70, !71, !72, !73, !74, !75, !76, !77, !78, !79, !80, !81, !82, !83, !84, !85, !86, !87, !88, !89, !90, !91, !92, !93, !94, !95, !96, !97, !98, !99, !100, !101, !102, !103, !104, !105, !106, !107, !108, !109, !110, !111, !112, !113, !114, !115, !116, !117, !118, !119, !120, !121, !122, !123, !124, !125, !126, !127, !128, !129, !130, !131, !132, !133, !134, !135, !136, !137, !138, !139, !140, !141, !142, !143, !144, !145, !146, !147, !148, !149, !150, !151, !152, !153, !154, !155, !156, !157, !158, !159, !160, !161, !162, !163, !164, !165, !166, !167, !168, !169, !170, !171, !172, !173, !174, !175, !176, !177, !178, !179, !180, !181, !182, !183, !184, !185, !186, !187, !188, !189, !190, !191, !192, !193, !194, !195, !196, !197, !198, !199, !200, !201, !202, !203, !204, !205, !206, !207, !208, !209, !210, !211, !212, !213, !214, !215, !216, !217, !218, !219, !220, !221, !222, !223, !224, !225, !226, !227, !228, !229, !230, !231, !232, !233, !234, !235, !236, !237, !238, !239, !240, !241, !242, !243, !244, !245, !246, !247, !248, !249, !250, !251, !252, !253, !254, !255, !256, !257, !258, !259, !260, !261, !262, !263, !264, !265, !266, !267, !268, !269, !270, !271, !272, !273, !274, !275, !276, !277, !278, !279, !280, !281, !282, !283, !284, !285, !286, !287, !288, !289, !290, !291, !292, !293, !294, !295, !296, !297, !298, !299, !300, !301, !302, !303, !304, !305, !306, !307, !308, !309, !310, !311, !312, !313, !314, !315, !316, !317, !318, !319, !320, !321, !322, !323, !324, !325, !326, !327, !328, !329, !330, !331, !332, !333, !334, !335, !336, !337, !338, !339, !340, !341, !342, !343}

!0 = !{i32 1, !"archx.dialect", !"native"}
!1 = !{i32 1, !"archx.directive_version", !"1"}
!2 = !{i32 1, !"archx.wrapping", !"false"}
!3 = !{i32 1, !"archx.safety_optouts", !"none"}
!4 = !{!"function", !"archx_fn_15_full_tour_speed_14_simulate_field", !"value", !"%t1", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"35", !"detail", !"allocation element count is bounded by MAX_ARRAY_LEN (2^47) and constant element size 8 <= 24; product fits i64"}
!5 = !{!"function", !"archx_fn_15_full_tour_speed_14_simulate_field", !"value", !"%t5", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"35", !"detail", !"escape analysis proved non-escaping SoA plane `float` does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free"}
!6 = !{!"function", !"archx_fn_15_full_tour_speed_14_simulate_field", !"value", !"%t6", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"35", !"detail", !"fill count is validated by emit_repeat_count_check in [0, MAX_ARRAY_LEN] (2^47); count << 3 fits i64"}
!7 = !{!"function", !"archx_fn_15_full_tour_speed_14_simulate_field", !"value", !"%t7", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"35", !"detail", !"allocation element count is bounded by MAX_ARRAY_LEN (2^47) and constant element size 8 <= 24; product fits i64"}
!8 = !{!"function", !"archx_fn_15_full_tour_speed_14_simulate_field", !"value", !"%t10", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"35", !"detail", !"escape analysis proved non-escaping SoA plane `float` does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free"}
!9 = !{!"function", !"archx_fn_15_full_tour_speed_14_simulate_field", !"value", !"%t11", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"35", !"detail", !"fill count is validated by emit_repeat_count_check in [0, MAX_ARRAY_LEN] (2^47); count << 3 fits i64"}
!10 = !{!"function", !"archx_fn_15_full_tour_speed_14_simulate_field", !"value", !"%t10", !"kind", !"disjoint", !"site", !"alias", !"line", !"35", !"detail", !"SoA plane pointers %t5 and %t10 are results of separate live allocations and cannot overlap"}
!11 = !{!"function", !"archx_fn_15_full_tour_speed_14_simulate_field", !"value", !"%t12", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"35", !"detail", !"allocation element count is bounded by MAX_ARRAY_LEN (2^47) and constant element size 8 <= 24; product fits i64"}
!12 = !{!"function", !"archx_fn_15_full_tour_speed_14_simulate_field", !"value", !"%t15", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"35", !"detail", !"escape analysis proved non-escaping SoA plane `float` does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free"}
!13 = !{!"function", !"archx_fn_15_full_tour_speed_14_simulate_field", !"value", !"%t16", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"35", !"detail", !"fill count is validated by emit_repeat_count_check in [0, MAX_ARRAY_LEN] (2^47); count << 3 fits i64"}
!14 = !{!"function", !"archx_fn_15_full_tour_speed_14_simulate_field", !"value", !"%t15", !"kind", !"disjoint", !"site", !"alias", !"line", !"35", !"detail", !"SoA plane pointers %t10 and %t15 are results of separate live allocations and cannot overlap"}
!15 = !{!"function", !"archx_fn_15_full_tour_speed_14_simulate_field", !"value", !"%t17", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"35", !"detail", !"allocation element count is bounded by MAX_ARRAY_LEN (2^47) and constant element size 8 <= 24; product fits i64"}
!16 = !{!"function", !"archx_fn_15_full_tour_speed_14_simulate_field", !"value", !"%t20", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"35", !"detail", !"escape analysis proved non-escaping SoA plane `float` does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free"}
!17 = !{!"function", !"archx_fn_15_full_tour_speed_14_simulate_field", !"value", !"%t21", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"35", !"detail", !"fill count is validated by emit_repeat_count_check in [0, MAX_ARRAY_LEN] (2^47); count << 3 fits i64"}
!18 = !{!"function", !"archx_fn_15_full_tour_speed_14_simulate_field", !"value", !"%t20", !"kind", !"disjoint", !"site", !"alias", !"line", !"35", !"detail", !"SoA plane pointers %t15 and %t20 are results of separate live allocations and cannot overlap"}
!19 = !{!"function", !"archx_fn_15_full_tour_speed_14_simulate_field", !"value", !"%t22", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"35", !"detail", !"allocation element count is bounded by MAX_ARRAY_LEN (2^47) and constant element size 8 <= 24; product fits i64"}
!20 = !{!"function", !"archx_fn_15_full_tour_speed_14_simulate_field", !"value", !"%t25", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"35", !"detail", !"escape analysis proved non-escaping SoA plane `float` does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free"}
!21 = !{!"function", !"archx_fn_15_full_tour_speed_14_simulate_field", !"value", !"%t26", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"35", !"detail", !"fill count is validated by emit_repeat_count_check in [0, MAX_ARRAY_LEN] (2^47); count << 3 fits i64"}
!22 = !{!"function", !"archx_fn_15_full_tour_speed_14_simulate_field", !"value", !"%t25", !"kind", !"disjoint", !"site", !"alias", !"line", !"35", !"detail", !"SoA plane pointers %t20 and %t25 are results of separate live allocations and cannot overlap"}
!23 = !{!"function", !"archx_fn_15_full_tour_speed_14_simulate_field", !"value", !"binding:bodies:35:5", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"35", !"detail", !"escape analysis proved binding `bodies` of type `list[Body]` never escapes its frame; its initializer performed 5 implicit frame-region allocation(s) instead of heap malloc/free"}
!24 = !{!"function", !"archx_fn_15_full_tour_speed_14_simulate_field", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"38", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!25 = !{!"function", !"archx_fn_15_full_tour_speed_14_simulate_field", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"39", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!26 = !{!"function", !"archx_fn_15_full_tour_speed_14_simulate_field", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"40", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!27 = !{!"function", !"archx_fn_15_full_tour_speed_14_simulate_field", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"41", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!28 = !{!"function", !"archx_fn_15_full_tour_speed_14_simulate_field", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"42", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!29 = !{!"function", !"archx_fn_15_full_tour_speed_14_simulate_field", !"value", !"%t53", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"36", !"detail", !"for-loop step for `i`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!30 = !{!"function", !"archx_fn_15_full_tour_speed_14_simulate_field", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"47", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!31 = !{!"function", !"archx_fn_15_full_tour_speed_14_simulate_field", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"48", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!32 = !{!"function", !"archx_fn_15_full_tour_speed_14_simulate_field", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"51", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!33 = !{!"function", !"archx_fn_15_full_tour_speed_14_simulate_field", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"52", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!34 = !{!"function", !"archx_fn_15_full_tour_speed_14_simulate_field", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"53", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!35 = !{!"function", !"archx_fn_15_full_tour_speed_14_simulate_field", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"54", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!36 = !{!"function", !"archx_fn_15_full_tour_speed_14_simulate_field", !"value", !"%t101", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"46", !"detail", !"for-loop step for `i`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!37 = !{!"function", !"archx_fn_15_full_tour_speed_14_simulate_field", !"value", !"%t103", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"45", !"detail", !"for-loop step for `_s`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!38 = !{!"function", !"archx_fn_15_full_tour_speed_14_simulate_field", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"58", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!39 = !{!"function", !"archx_fn_15_full_tour_speed_14_simulate_field", !"value", !"%t129", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"57", !"detail", !"for-loop step for `i`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!40 = !{!"function", !"archx_fn_15_full_tour_speed_21_dict_and_slicing_tour", !"value", !"%t32", !"kind", !"range", !"site", !"arithmetic", !"line", !"66", !"detail", !"ArchxVec capacity is in [-MAX_ARRAY_LEN, MAX_ARRAY_LEN] (heap capacity or negative region marker); negation fits i64"}
!41 = !{!"function", !"archx_fn_15_full_tour_speed_21_dict_and_slicing_tour", !"value", !"%t51", !"kind", !"aligned", !"site", !"allocation", !"line", !"66", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!42 = !{!"function", !"archx_fn_15_full_tour_speed_21_dict_and_slicing_tour", !"value", !"%t51", !"kind", !"noalias", !"site", !"allocation", !"line", !"66", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!43 = !{!"function", !"archx_fn_15_full_tour_speed_21_dict_and_slicing_tour", !"value", !"%t51", !"kind", !"nonnull", !"site", !"allocation", !"line", !"66", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!44 = !{!"function", !"archx_fn_15_full_tour_speed_21_dict_and_slicing_tour", !"value", !"%t57", !"kind", !"aligned", !"site", !"allocation", !"line", !"66", !"detail", !"realloc preserves the 16-byte Archx allocation alignment (declared align 16)"}
!45 = !{!"function", !"archx_fn_15_full_tour_speed_21_dict_and_slicing_tour", !"value", !"%t57", !"kind", !"nonnull", !"site", !"allocation", !"line", !"66", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!46 = !{!"function", !"archx_fn_15_full_tour_speed_21_dict_and_slicing_tour", !"value", !"%t65", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"66", !"detail", !"live ArchxVec length is bounded by MAX_ARRAY_LEN (2^47); len + 1 fits i64"}
!47 = !{!"function", !"archx_fn_15_full_tour_speed_21_dict_and_slicing_tour", !"value", !"%t83", !"kind", !"range", !"site", !"arithmetic", !"line", !"69", !"detail", !"ArchxVec capacity is in [-MAX_ARRAY_LEN, MAX_ARRAY_LEN] (heap capacity or negative region marker); negation fits i64"}
!48 = !{!"function", !"archx_fn_15_full_tour_speed_21_dict_and_slicing_tour", !"value", !"%t102", !"kind", !"aligned", !"site", !"allocation", !"line", !"69", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!49 = !{!"function", !"archx_fn_15_full_tour_speed_21_dict_and_slicing_tour", !"value", !"%t102", !"kind", !"noalias", !"site", !"allocation", !"line", !"69", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!50 = !{!"function", !"archx_fn_15_full_tour_speed_21_dict_and_slicing_tour", !"value", !"%t102", !"kind", !"nonnull", !"site", !"allocation", !"line", !"69", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!51 = !{!"function", !"archx_fn_15_full_tour_speed_21_dict_and_slicing_tour", !"value", !"%t108", !"kind", !"aligned", !"site", !"allocation", !"line", !"69", !"detail", !"realloc preserves the 16-byte Archx allocation alignment (declared align 16)"}
!52 = !{!"function", !"archx_fn_15_full_tour_speed_21_dict_and_slicing_tour", !"value", !"%t108", !"kind", !"nonnull", !"site", !"allocation", !"line", !"69", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!53 = !{!"function", !"archx_fn_15_full_tour_speed_21_dict_and_slicing_tour", !"value", !"%t116", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"69", !"detail", !"live ArchxVec length is bounded by MAX_ARRAY_LEN (2^47); len + 1 fits i64"}
!54 = !{!"function", !"archx_fn_15_full_tour_speed_21_dict_and_slicing_tour", !"value", !"%t120", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"64", !"detail", !"for-loop step for `i`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!55 = !{!"function", !"archx_fn_15_full_tour_speed_21_dict_and_slicing_tour", !"value", !"bounds:vocab[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"80", !"detail", !"for-loop induction variable `i` is bounded by `len(vocab)`; the array length does not change in the loop body"}
!56 = !{!"function", !"archx_fn_15_full_tour_speed_21_dict_and_slicing_tour", !"value", !"%t163", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"79", !"detail", !"for-loop step: induction variable `i` is guarded by `i < end` with step 1, so i + 1 <= end <= i64::MAX; step counter increments are non-negative"}
!57 = !{!"function", !"archx_fn_15_full_tour_speed_21_dict_and_slicing_tour", !"value", !"%t186", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"79", !"detail", !"for-loop slow-path step: induction variable `i` is guarded by `i < end` with step 1; i + 1 fits i64"}
!58 = !{!"function", !"archx_fn_15_full_tour_speed_21_dict_and_slicing_tour", !"value", !"%t192", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"82", !"detail", !"*: [0, 4095] * [73, 73] => [0, 298935] fits i64"}
!59 = !{!"function", !"archx_fn_15_full_tour_speed_21_dict_and_slicing_tour", !"value", !"%t260", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"81", !"detail", !"for-loop step for `step`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!60 = !{!"function", !"archx_fn_15_full_tour_speed_21_dict_and_slicing_tour", !"value", !"%t267", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"88", !"detail", !"*: [0, 1023] * [131, 131] => [0, 134013] fits i64"}
!61 = !{!"function", !"archx_fn_15_full_tour_speed_21_dict_and_slicing_tour", !"value", !"%t315", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"87", !"detail", !"for-loop step for `p`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!62 = !{!"function", !"archx_fn_15_full_tour_speed_21_dict_and_slicing_tour", !"value", !"%t353", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"92", !"detail", !"container iteration index is guarded by `index < len` with len <= MAX_ARRAY_LEN (2^47); index + 1 is non-negative and fits i64"}
!63 = !{!"function", !"archx_fn_15_full_tour_speed_21_dict_and_slicing_tour", !"value", !"%t357", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"75", !"detail", !"for-loop step for `r`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!64 = !{!"function", !"archx_fn_15_full_tour_speed_21_dict_and_slicing_tour", !"value", !"%t359", !"kind", !"aligned", !"site", !"stack-promote", !"line", !"95", !"detail", !"non-escaping list[int] with constant count 8 (64 bytes <= 4096) is promoted to an align-16 stack alloca; negative region-marker capacity prevents free/realloc of stack storage"}
!65 = !{!"function", !"archx_fn_15_full_tour_speed_21_dict_and_slicing_tour", !"value", !"%t381", !"kind", !"aligned", !"site", !"allocation", !"line", !"96", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!66 = !{!"function", !"archx_fn_15_full_tour_speed_21_dict_and_slicing_tour", !"value", !"%t381", !"kind", !"noalias", !"site", !"allocation", !"line", !"96", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!67 = !{!"function", !"archx_fn_15_full_tour_speed_21_dict_and_slicing_tour", !"value", !"%t381", !"kind", !"nonnull", !"site", !"allocation", !"line", !"96", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!68 = !{!"function", !"archx_fn_15_full_tour_speed_21_dict_and_slicing_tour", !"value", !"%t394", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"96", !"detail", !"slice copy loop index is guarded by i < cnt and cnt is derived from a live array length <= MAX_ARRAY_LEN (2^47); i + 1 fits i64"}
!69 = !{!"function", !"archx_fn_15_full_tour_speed_14_analyze_series", !"value", !"%t35", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"105", !"detail", !"foreach index is guarded by `index < len(iterable)` with length <= MAX_ARRAY_LEN (2^47); index + 1 fits i64"}
!70 = !{!"function", !"archx_fn_15_full_tour_speed_10_find_spike", !"value", !"%t19", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"115", !"detail", !"foreach index is guarded by `index < len(iterable)` with length <= MAX_ARRAY_LEN (2^47); index + 1 fits i64"}
!71 = !{!"function", !"archx_fn_15_full_tour_speed_15_dispatch_events", !"value", !"%t148", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"137", !"detail", !"for-loop step for `i`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!72 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t3", !"kind", !"aligned", !"site", !"allocation", !"line", !"157", !"detail", !"calloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!73 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t3", !"kind", !"noalias", !"site", !"allocation", !"line", !"157", !"detail", !"the calloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!74 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t3", !"kind", !"nonnull", !"site", !"allocation", !"line", !"157", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!75 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"bounds:squares[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"159", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `squares` has length `n`"}
!76 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t22", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"158", !"detail", !"for-loop step for `i`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!77 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t53", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"161", !"detail", !"foreach index is guarded by `index < len(iterable)` with length <= MAX_ARRAY_LEN (2^47); index + 1 fits i64"}
!78 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t79", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"164", !"detail", !"for-loop step for `x`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!79 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t94", !"kind", !"aligned", !"site", !"allocation", !"line", !"167", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!80 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t94", !"kind", !"noalias", !"site", !"allocation", !"line", !"167", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!81 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t94", !"kind", !"nonnull", !"site", !"allocation", !"line", !"167", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!82 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t113", !"kind", !"range", !"site", !"arithmetic", !"line", !"167", !"detail", !"ArchxVec capacity is in [-MAX_ARRAY_LEN, MAX_ARRAY_LEN] (heap capacity or negative region marker); negation fits i64"}
!83 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t132", !"kind", !"aligned", !"site", !"allocation", !"line", !"167", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!84 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t132", !"kind", !"noalias", !"site", !"allocation", !"line", !"167", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!85 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t132", !"kind", !"nonnull", !"site", !"allocation", !"line", !"167", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!86 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t138", !"kind", !"aligned", !"site", !"allocation", !"line", !"167", !"detail", !"realloc preserves the 16-byte Archx allocation alignment (declared align 16)"}
!87 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t138", !"kind", !"nonnull", !"site", !"allocation", !"line", !"167", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!88 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t146", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"167", !"detail", !"live ArchxVec length is bounded by MAX_ARRAY_LEN (2^47); len + 1 fits i64"}
!89 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t149", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"167", !"detail", !"for-loop step for `x`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!90 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t165", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"167", !"detail", !"comprehension fold index is guarded by i < len <= MAX_ARRAY_LEN (2^47); i + 1 is non-negative and fits i64"}
!91 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t187", !"kind", !"aligned", !"site", !"allocation", !"line", !"168", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!92 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t187", !"kind", !"noalias", !"site", !"allocation", !"line", !"168", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!93 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t187", !"kind", !"nonnull", !"site", !"allocation", !"line", !"168", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!94 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t209", !"kind", !"range", !"site", !"arithmetic", !"line", !"168", !"detail", !"ArchxVec capacity is in [-MAX_ARRAY_LEN, MAX_ARRAY_LEN] (heap capacity or negative region marker); negation fits i64"}
!95 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t228", !"kind", !"aligned", !"site", !"allocation", !"line", !"168", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!96 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t228", !"kind", !"noalias", !"site", !"allocation", !"line", !"168", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!97 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t228", !"kind", !"nonnull", !"site", !"allocation", !"line", !"168", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!98 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t234", !"kind", !"aligned", !"site", !"allocation", !"line", !"168", !"detail", !"realloc preserves the 16-byte Archx allocation alignment (declared align 16)"}
!99 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t234", !"kind", !"nonnull", !"site", !"allocation", !"line", !"168", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!100 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t242", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"168", !"detail", !"live ArchxVec length is bounded by MAX_ARRAY_LEN (2^47); len + 1 fits i64"}
!101 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t245", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"168", !"detail", !"for-loop step for `x`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!102 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t261", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"168", !"detail", !"comprehension fold index is guarded by i < len <= MAX_ARRAY_LEN (2^47); i + 1 is non-negative and fits i64"}
!103 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t278", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"169", !"detail", !"for-loop step for `x`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!104 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t294", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"171", !"detail", !"for-loop step for `x`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!105 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t303", !"kind", !"aligned", !"site", !"allocation", !"line", !"174", !"detail", !"calloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!106 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t303", !"kind", !"noalias", !"site", !"allocation", !"line", !"174", !"detail", !"the calloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!107 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t303", !"kind", !"nonnull", !"site", !"allocation", !"line", !"174", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!108 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t312", !"kind", !"aligned", !"site", !"allocation", !"line", !"175", !"detail", !"calloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!109 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t312", !"kind", !"noalias", !"site", !"allocation", !"line", !"175", !"detail", !"the calloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!110 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t312", !"kind", !"nonnull", !"site", !"allocation", !"line", !"175", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!111 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"bounds:left[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"177", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `left` has length `n`"}
!112 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"bounds:right[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"178", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `right` has length `n`"}
!113 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t334", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"176", !"detail", !"for-loop step for `i`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!114 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t355", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"179", !"detail", !"zip/tuple-unpack loop index is guarded by i < min_len and min_len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64"}
!115 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t359", !"kind", !"aligned", !"site", !"allocation", !"line", !"182", !"detail", !"calloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!116 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t359", !"kind", !"noalias", !"site", !"allocation", !"line", !"182", !"detail", !"the calloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!117 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t359", !"kind", !"nonnull", !"site", !"allocation", !"line", !"182", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!118 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"bounds:raw[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"184", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `raw` has length `n`"}
!119 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t390", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"183", !"detail", !"for-loop step for `i`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!120 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t398", !"kind", !"aligned", !"site", !"allocation", !"line", !"185", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!121 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t398", !"kind", !"noalias", !"site", !"allocation", !"line", !"185", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!122 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t398", !"kind", !"nonnull", !"site", !"allocation", !"line", !"185", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!123 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t406", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"185", !"detail", !"sort buffer byte size: the array/record length is a live collection length <= MAX_ARRAY_LEN (2^47) and the stride is its element/record width; successful allocation/construction keeps len*stride <= i64::MAX"}
!124 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t407", !"kind", !"aligned", !"site", !"allocation", !"line", !"185", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!125 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t407", !"kind", !"noalias", !"site", !"allocation", !"line", !"185", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!126 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t407", !"kind", !"nonnull", !"site", !"allocation", !"line", !"185", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!127 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t412", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"185", !"detail", !"insertion-sort run start is guarded by run < len <= MAX_ARRAY_LEN (2^47); run + RUN_LEN fits i64"}
!128 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t416", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"185", !"detail", !"insertion-sort run start is guarded by run < len <= MAX_ARRAY_LEN (2^47); run + 1 fits i64"}
!129 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t420", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"185", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!130 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t425", !"kind", !"range", !"site", !"arithmetic", !"line", !"185", !"detail", !"the check block runs only when j > run >= 0, so j >= 1; j - 1 fits i64"}
!131 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t426", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"185", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!132 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t434", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"185", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!133 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t437", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"185", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!134 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t440", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"185", !"detail", !"insertion-sort cursor is guarded by cur < run_end <= len <= MAX_ARRAY_LEN (2^47); cur + 1 fits i64"}
!135 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t451", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"185", !"detail", !"merge pass: lo < len <= MAX_ARRAY_LEN and width < len <= MAX_ARRAY_LEN, so lo + width < 2^48 fits i64"}
!136 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t454", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"185", !"detail", !"merge pass: mid_raw < 2^48 and width < len <= MAX_ARRAY_LEN (2^47), so hi_raw < 3*2^47 fits i64"}
!137 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t468", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"185", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!138 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t472", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"185", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!139 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t477", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"185", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!140 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t479", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"185", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!141 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t481", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"185", !"detail", !"merge cursor i < mid <= len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64"}
!142 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t482", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"185", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!143 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t484", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"185", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!144 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t486", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"185", !"detail", !"merge cursor j < hi <= len <= MAX_ARRAY_LEN (2^47); j + 1 fits i64"}
!145 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t492", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"185", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!146 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t496", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"185", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!147 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t501", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"185", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!148 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t503", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"185", !"detail", !"drain merge cursor i2 < mid <= len <= MAX_ARRAY_LEN (2^47); i2 + 1 fits i64"}
!149 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t504", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"185", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!150 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t506", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"185", !"detail", !"drain merge cursor j2 < hi <= len <= MAX_ARRAY_LEN (2^47); j2 + 1 fits i64"}
!151 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t507", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"185", !"detail", !"merge output cursor k < hi <= len <= MAX_ARRAY_LEN (2^47); k + 1 fits i64"}
!152 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t508", !"kind", !"range", !"site", !"arithmetic", !"line", !"185", !"detail", !"tail-left drain runs when i < mid <= len <= MAX_ARRAY_LEN (2^47); mid - i is non-negative and fits i64"}
!153 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t509", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"185", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!154 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t511", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"185", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!155 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t513", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"185", !"detail", !"tail copy count <= len <= MAX_ARRAY_LEN (2^47) and stride is the record element width; count*stride <= live buffer size <= i64::MAX"}
!156 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t515", !"kind", !"range", !"site", !"arithmetic", !"line", !"185", !"detail", !"tail-right drain runs when j < hi <= len <= MAX_ARRAY_LEN (2^47); hi - j is non-negative and fits i64"}
!157 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t516", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"185", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!158 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t518", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"185", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!159 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t520", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"185", !"detail", !"tail copy count <= len <= MAX_ARRAY_LEN (2^47) and stride is the record element width; count*stride <= live buffer size <= i64::MAX"}
!160 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t523", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"185", !"detail", !"merge pass width starts at RUN_LEN and doubles only while width < len <= MAX_ARRAY_LEN (2^47); 2*width < 2^48 fits i64"}
!161 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t524", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"185", !"detail", !"merge pass: lo2 < len <= MAX_ARRAY_LEN and step = 2*width < 2^48, so lo2 + step < 3*2^47 fits i64"}
!162 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t526", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"185", !"detail", !"merge pass width < len <= MAX_ARRAY_LEN (2^47) at pass entry; 2*width < 2^48 fits i64"}
!163 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t536", !"kind", !"aligned", !"site", !"allocation", !"line", !"186", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!164 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t536", !"kind", !"noalias", !"site", !"allocation", !"line", !"186", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!165 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t536", !"kind", !"nonnull", !"site", !"allocation", !"line", !"186", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!166 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t544", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"186", !"detail", !"sort buffer byte size: the array/record length is a live collection length <= MAX_ARRAY_LEN (2^47) and the stride is its element/record width; successful allocation/construction keeps len*stride <= i64::MAX"}
!167 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t545", !"kind", !"aligned", !"site", !"allocation", !"line", !"186", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!168 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t545", !"kind", !"noalias", !"site", !"allocation", !"line", !"186", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!169 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t545", !"kind", !"nonnull", !"site", !"allocation", !"line", !"186", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!170 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t550", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"186", !"detail", !"insertion-sort run start is guarded by run < len <= MAX_ARRAY_LEN (2^47); run + RUN_LEN fits i64"}
!171 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t554", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"186", !"detail", !"insertion-sort run start is guarded by run < len <= MAX_ARRAY_LEN (2^47); run + 1 fits i64"}
!172 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t557", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"186", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!173 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t562", !"kind", !"range", !"site", !"arithmetic", !"line", !"186", !"detail", !"the check block runs only when j > run >= 0, so j >= 1; j - 1 fits i64"}
!174 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t563", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"186", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!175 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t571", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"186", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!176 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t574", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"186", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!177 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t577", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"186", !"detail", !"insertion-sort cursor is guarded by cur < run_end <= len <= MAX_ARRAY_LEN (2^47); cur + 1 fits i64"}
!178 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t588", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"186", !"detail", !"merge pass: lo < len <= MAX_ARRAY_LEN and width < len <= MAX_ARRAY_LEN, so lo + width < 2^48 fits i64"}
!179 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t591", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"186", !"detail", !"merge pass: mid_raw < 2^48 and width < len <= MAX_ARRAY_LEN (2^47), so hi_raw < 3*2^47 fits i64"}
!180 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t605", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"186", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!181 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t609", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"186", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!182 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t614", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"186", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!183 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t616", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"186", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!184 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t618", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"186", !"detail", !"merge cursor i < mid <= len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64"}
!185 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t619", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"186", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!186 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t621", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"186", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!187 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t623", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"186", !"detail", !"merge cursor j < hi <= len <= MAX_ARRAY_LEN (2^47); j + 1 fits i64"}
!188 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t629", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"186", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!189 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t633", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"186", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!190 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t638", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"186", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!191 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t640", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"186", !"detail", !"drain merge cursor i2 < mid <= len <= MAX_ARRAY_LEN (2^47); i2 + 1 fits i64"}
!192 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t641", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"186", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!193 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t643", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"186", !"detail", !"drain merge cursor j2 < hi <= len <= MAX_ARRAY_LEN (2^47); j2 + 1 fits i64"}
!194 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t644", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"186", !"detail", !"merge output cursor k < hi <= len <= MAX_ARRAY_LEN (2^47); k + 1 fits i64"}
!195 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t645", !"kind", !"range", !"site", !"arithmetic", !"line", !"186", !"detail", !"tail-left drain runs when i < mid <= len <= MAX_ARRAY_LEN (2^47); mid - i is non-negative and fits i64"}
!196 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t646", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"186", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!197 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t648", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"186", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!198 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t650", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"186", !"detail", !"tail copy count <= len <= MAX_ARRAY_LEN (2^47) and stride is the record element width; count*stride <= live buffer size <= i64::MAX"}
!199 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t652", !"kind", !"range", !"site", !"arithmetic", !"line", !"186", !"detail", !"tail-right drain runs when j < hi <= len <= MAX_ARRAY_LEN (2^47); hi - j is non-negative and fits i64"}
!200 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t653", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"186", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!201 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t655", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"186", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!202 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t657", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"186", !"detail", !"tail copy count <= len <= MAX_ARRAY_LEN (2^47) and stride is the record element width; count*stride <= live buffer size <= i64::MAX"}
!203 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t660", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"186", !"detail", !"merge pass width starts at RUN_LEN and doubles only while width < len <= MAX_ARRAY_LEN (2^47); 2*width < 2^48 fits i64"}
!204 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t661", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"186", !"detail", !"merge pass: lo2 < len <= MAX_ARRAY_LEN and step = 2*width < 2^48, so lo2 + step < 3*2^47 fits i64"}
!205 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t663", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"186", !"detail", !"merge pass width < len <= MAX_ARRAY_LEN (2^47) at pass entry; 2*width < 2^48 fits i64"}
!206 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t673", !"kind", !"aligned", !"site", !"allocation", !"line", !"187", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!207 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t673", !"kind", !"noalias", !"site", !"allocation", !"line", !"187", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!208 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t673", !"kind", !"nonnull", !"site", !"allocation", !"line", !"187", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!209 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t682", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"187", !"detail", !"sort buffer byte size: the array/record length is a live collection length <= MAX_ARRAY_LEN (2^47) and the stride is its element/record width; successful allocation/construction keeps len*stride <= i64::MAX"}
!210 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t683", !"kind", !"aligned", !"site", !"allocation", !"line", !"187", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!211 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t683", !"kind", !"noalias", !"site", !"allocation", !"line", !"187", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!212 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t683", !"kind", !"nonnull", !"site", !"allocation", !"line", !"187", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!213 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t693", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"187", !"detail", !"keyed-sort fill index i < len <= MAX_ARRAY_LEN (2^47) and rec_bytes <= 24; i*rec_bytes fits i64"}
!214 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t697", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"187", !"detail", !"keyed-sort fill loop index is guarded by i < len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64"}
!215 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t698", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"187", !"detail", !"sort buffer byte size: the array/record length is a live collection length <= MAX_ARRAY_LEN (2^47) and the stride is its element/record width; successful allocation/construction keeps len*stride <= i64::MAX"}
!216 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t699", !"kind", !"aligned", !"site", !"allocation", !"line", !"187", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!217 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t699", !"kind", !"noalias", !"site", !"allocation", !"line", !"187", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!218 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t699", !"kind", !"nonnull", !"site", !"allocation", !"line", !"187", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!219 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t704", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"187", !"detail", !"insertion-sort run start is guarded by run < len <= MAX_ARRAY_LEN (2^47); run + RUN_LEN fits i64"}
!220 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t708", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"187", !"detail", !"insertion-sort run start is guarded by run < len <= MAX_ARRAY_LEN (2^47); run + 1 fits i64"}
!221 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t711", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"187", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!222 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t716", !"kind", !"range", !"site", !"arithmetic", !"line", !"187", !"detail", !"the check block runs only when j > run >= 0, so j >= 1; j - 1 fits i64"}
!223 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t717", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"187", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!224 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t733", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"187", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!225 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t736", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"187", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!226 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t739", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"187", !"detail", !"insertion-sort cursor is guarded by cur < run_end <= len <= MAX_ARRAY_LEN (2^47); cur + 1 fits i64"}
!227 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t750", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"187", !"detail", !"merge pass: lo < len <= MAX_ARRAY_LEN and width < len <= MAX_ARRAY_LEN, so lo + width < 2^48 fits i64"}
!228 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t753", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"187", !"detail", !"merge pass: mid_raw < 2^48 and width < len <= MAX_ARRAY_LEN (2^47), so hi_raw < 3*2^47 fits i64"}
!229 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t767", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"187", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!230 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t771", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"187", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!231 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t784", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"187", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!232 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t786", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"187", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!233 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t788", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"187", !"detail", !"merge cursor i < mid <= len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64"}
!234 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t789", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"187", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!235 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t791", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"187", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!236 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t793", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"187", !"detail", !"merge cursor j < hi <= len <= MAX_ARRAY_LEN (2^47); j + 1 fits i64"}
!237 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t799", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"187", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!238 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t803", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"187", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!239 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t816", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"187", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!240 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t818", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"187", !"detail", !"drain merge cursor i2 < mid <= len <= MAX_ARRAY_LEN (2^47); i2 + 1 fits i64"}
!241 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t819", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"187", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!242 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t821", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"187", !"detail", !"drain merge cursor j2 < hi <= len <= MAX_ARRAY_LEN (2^47); j2 + 1 fits i64"}
!243 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t822", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"187", !"detail", !"merge output cursor k < hi <= len <= MAX_ARRAY_LEN (2^47); k + 1 fits i64"}
!244 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t823", !"kind", !"range", !"site", !"arithmetic", !"line", !"187", !"detail", !"tail-left drain runs when i < mid <= len <= MAX_ARRAY_LEN (2^47); mid - i is non-negative and fits i64"}
!245 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t824", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"187", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!246 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t826", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"187", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!247 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t828", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"187", !"detail", !"tail copy count <= len <= MAX_ARRAY_LEN (2^47) and stride is the record element width; count*stride <= live buffer size <= i64::MAX"}
!248 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t830", !"kind", !"range", !"site", !"arithmetic", !"line", !"187", !"detail", !"tail-right drain runs when j < hi <= len <= MAX_ARRAY_LEN (2^47); hi - j is non-negative and fits i64"}
!249 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t831", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"187", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!250 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t833", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"187", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!251 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t835", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"187", !"detail", !"tail copy count <= len <= MAX_ARRAY_LEN (2^47) and stride is the record element width; count*stride <= live buffer size <= i64::MAX"}
!252 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t838", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"187", !"detail", !"merge pass width starts at RUN_LEN and doubles only while width < len <= MAX_ARRAY_LEN (2^47); 2*width < 2^48 fits i64"}
!253 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t839", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"187", !"detail", !"merge pass: lo2 < len <= MAX_ARRAY_LEN and step = 2*width < 2^48, so lo2 + step < 3*2^47 fits i64"}
!254 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t841", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"187", !"detail", !"merge pass width < len <= MAX_ARRAY_LEN (2^47) at pass entry; 2*width < 2^48 fits i64"}
!255 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t843", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"187", !"detail", !"sort buffer byte size: the array/record length is a live collection length <= MAX_ARRAY_LEN (2^47) and the stride is its element/record width; successful allocation/construction keeps len*stride <= i64::MAX"}
!256 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t844", !"kind", !"aligned", !"site", !"allocation", !"line", !"187", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!257 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t844", !"kind", !"noalias", !"site", !"allocation", !"line", !"187", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!258 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t844", !"kind", !"nonnull", !"site", !"allocation", !"line", !"187", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!259 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t849", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"187", !"detail", !"keyed-sort gather index gi < len <= MAX_ARRAY_LEN (2^47) and rec_bytes <= 24; gi*rec_bytes fits i64"}
!260 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t853", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"187", !"detail", !"gather source orig is an original index stored in [0, len) and live allocation len*elem_bytes <= i64::MAX; byte offset fits i64"}
!261 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t855", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"187", !"detail", !"gather destination gi < len and live allocation len*elem_bytes <= i64::MAX; byte offset fits i64"}
!262 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t857", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"187", !"detail", !"keyed-sort gather loop index is guarded by gi < len <= MAX_ARRAY_LEN (2^47); gi + 1 fits i64"}
!263 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t866", !"kind", !"aligned", !"site", !"allocation", !"line", !"188", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!264 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t866", !"kind", !"noalias", !"site", !"allocation", !"line", !"188", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!265 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t866", !"kind", !"nonnull", !"site", !"allocation", !"line", !"188", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!266 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t874", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"188", !"detail", !"sort buffer byte size: the array/record length is a live collection length <= MAX_ARRAY_LEN (2^47) and the stride is its element/record width; successful allocation/construction keeps len*stride <= i64::MAX"}
!267 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t875", !"kind", !"aligned", !"site", !"allocation", !"line", !"188", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!268 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t875", !"kind", !"noalias", !"site", !"allocation", !"line", !"188", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!269 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t875", !"kind", !"nonnull", !"site", !"allocation", !"line", !"188", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!270 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t880", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"188", !"detail", !"insertion-sort run start is guarded by run < len <= MAX_ARRAY_LEN (2^47); run + RUN_LEN fits i64"}
!271 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t884", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"188", !"detail", !"insertion-sort run start is guarded by run < len <= MAX_ARRAY_LEN (2^47); run + 1 fits i64"}
!272 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t887", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"188", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!273 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t892", !"kind", !"range", !"site", !"arithmetic", !"line", !"188", !"detail", !"the check block runs only when j > run >= 0, so j >= 1; j - 1 fits i64"}
!274 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t893", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"188", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!275 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t901", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"188", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!276 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t904", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"188", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!277 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t907", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"188", !"detail", !"insertion-sort cursor is guarded by cur < run_end <= len <= MAX_ARRAY_LEN (2^47); cur + 1 fits i64"}
!278 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t918", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"188", !"detail", !"merge pass: lo < len <= MAX_ARRAY_LEN and width < len <= MAX_ARRAY_LEN, so lo + width < 2^48 fits i64"}
!279 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t921", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"188", !"detail", !"merge pass: mid_raw < 2^48 and width < len <= MAX_ARRAY_LEN (2^47), so hi_raw < 3*2^47 fits i64"}
!280 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t935", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"188", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!281 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t939", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"188", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!282 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t944", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"188", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!283 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t946", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"188", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!284 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t948", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"188", !"detail", !"merge cursor i < mid <= len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64"}
!285 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t949", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"188", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!286 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t951", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"188", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!287 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t953", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"188", !"detail", !"merge cursor j < hi <= len <= MAX_ARRAY_LEN (2^47); j + 1 fits i64"}
!288 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t959", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"188", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!289 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t963", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"188", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!290 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t968", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"188", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!291 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t970", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"188", !"detail", !"drain merge cursor i2 < mid <= len <= MAX_ARRAY_LEN (2^47); i2 + 1 fits i64"}
!292 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t971", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"188", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!293 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t973", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"188", !"detail", !"drain merge cursor j2 < hi <= len <= MAX_ARRAY_LEN (2^47); j2 + 1 fits i64"}
!294 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t974", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"188", !"detail", !"merge output cursor k < hi <= len <= MAX_ARRAY_LEN (2^47); k + 1 fits i64"}
!295 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t975", !"kind", !"range", !"site", !"arithmetic", !"line", !"188", !"detail", !"tail-left drain runs when i < mid <= len <= MAX_ARRAY_LEN (2^47); mid - i is non-negative and fits i64"}
!296 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t976", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"188", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!297 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t978", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"188", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!298 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t980", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"188", !"detail", !"tail copy count <= len <= MAX_ARRAY_LEN (2^47) and stride is the record element width; count*stride <= live buffer size <= i64::MAX"}
!299 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t982", !"kind", !"range", !"site", !"arithmetic", !"line", !"188", !"detail", !"tail-right drain runs when j < hi <= len <= MAX_ARRAY_LEN (2^47); hi - j is non-negative and fits i64"}
!300 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t983", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"188", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!301 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t985", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"188", !"detail", !"record index is in [0, len] of a live sort buffer and the live allocation holds len*stride <= i64::MAX; byte offset fits i64"}
!302 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t987", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"188", !"detail", !"tail copy count <= len <= MAX_ARRAY_LEN (2^47) and stride is the record element width; count*stride <= live buffer size <= i64::MAX"}
!303 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t990", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"188", !"detail", !"merge pass width starts at RUN_LEN and doubles only while width < len <= MAX_ARRAY_LEN (2^47); 2*width < 2^48 fits i64"}
!304 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t991", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"188", !"detail", !"merge pass: lo2 < len <= MAX_ARRAY_LEN and step = 2*width < 2^48, so lo2 + step < 3*2^47 fits i64"}
!305 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t993", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"188", !"detail", !"merge pass width < len <= MAX_ARRAY_LEN (2^47) at pass entry; 2*width < 2^48 fits i64"}
!306 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"bounds:asc[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"190", !"detail", !"for-loop induction variable `i` is bounded by `len(asc)`; the array length does not change in the loop body"}
!307 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"bounds:desc[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"190", !"detail", !"for-loop induction variable `i` is bounded by `len(desc)`; the array length does not change in the loop body"}
!308 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"bounds:by_neg[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"190", !"detail", !"for-loop induction variable `i` is bounded by `len(by_neg)`; the array length does not change in the loop body"}
!309 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"bounds:inplace[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"190", !"detail", !"for-loop induction variable `i` is bounded by `len(inplace)`; the array length does not change in the loop body"}
!310 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t1041", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"189", !"detail", !"for-loop step: induction variable `i` is guarded by `i < end` with step 1, so i + 1 <= end <= i64::MAX; step counter increments are non-negative"}
!311 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t1094", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"189", !"detail", !"for-loop slow-path step: induction variable `i` is guarded by `i < end` with step 1; i + 1 fits i64"}
!312 = !{!"function", !"archx_fn_15_full_tour_speed_13_pipeline_tour", !"value", !"%t1122", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"191", !"detail", !"foreach index is guarded by `index < len(iterable)` with length <= MAX_ARRAY_LEN (2^47); index + 1 fits i64"}
!313 = !{!"function", !"main", !"value", !"repeat_count:64", !"kind", !"range", !"site", !"repeat-check-elided", !"line", !"201", !"detail", !"constant repeat count 64 lies in [0, MAX_ARRAY_LEN]"}
!314 = !{!"function", !"main", !"value", !"%t7", !"kind", !"aligned", !"site", !"allocation", !"line", !"201", !"detail", !"calloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!315 = !{!"function", !"main", !"value", !"%t7", !"kind", !"noalias", !"site", !"allocation", !"line", !"201", !"detail", !"the calloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!316 = !{!"function", !"main", !"value", !"%t7", !"kind", !"nonnull", !"site", !"allocation", !"line", !"201", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!317 = !{!"function", !"main", !"value", !"bounds:series[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"203", !"detail", !"for-loop induction variable `i` lies in [0, 64) and the known array length 64 satisfies 64 <= 64"}
!318 = !{!"function", !"main", !"value", !"%t21", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"203", !"detail", !"*: [0, 63] * [37, 37] => [0, 2331] fits i64"}
!319 = !{!"function", !"main", !"value", !"%t42", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"202", !"detail", !"for-loop step for `i`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!320 = !{!"function", !"archx_vec_clone_s", !"value", !"%t5", !"kind", !"aligned", !"site", !"allocation", !"line", !"63", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!321 = !{!"function", !"archx_vec_clone_s", !"value", !"%t5", !"kind", !"noalias", !"site", !"allocation", !"line", !"63", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!322 = !{!"function", !"archx_vec_clone_s", !"value", !"%t5", !"kind", !"nonnull", !"site", !"allocation", !"line", !"63", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!323 = !{!"function", !"archx_vec_clone_s", !"value", !"%inext", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"", !"detail", !"ownership helper loop index is guarded by i < len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64"}
!324 = !{!"function", !"archx_dict_drop_s_i", !"value", !"%inext", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"", !"detail", !"dict helper loop index is guarded by i < len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64"}
!325 = !{!"function", !"archx_vec_drop_s", !"value", !"%inext", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"", !"detail", !"ownership helper loop index is guarded by i < len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64"}
!326 = !{!"function", !"archx_vec_drop_y", !"value", !"%inext", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"", !"detail", !"ownership helper loop index is guarded by i < len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64"}
!327 = !{!"function", !"archx_dict_drop_y_y", !"value", !"%inext", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"", !"detail", !"dict helper loop index is guarded by i < len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64"}
!328 = !{!"function", !"archx_set_drop_y", !"value", !"%inext", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"", !"detail", !"dict helper loop index is guarded by i < len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64"}
!329 = !{!"function", !"archx_region_alloc_slow", !"value", !"%tot", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"region allocator overflow guard (body_sz <= i64::MAX - 16) dominates body_sz + 16"}
!330 = !{!"function", !"archx_region_alloc", !"value", !"%a1", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"region allocator overflow guard (sz <= i64::MAX - 15) dominates sz + 15"}
!331 = !{!"function", !"archx_str_eq", !"value", !"%rem", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"long-string branch proves len > 12 and len <= 2^32-1; len - 4 is non-negative and fits i64"}
!332 = !{!"function", !"archx_str_print", !"value", !"%bnext", !"kind", !"loop-bound", !"site", !"runtime", !"line", !"", !"detail", !"string print loop index bi < 32-bit string length len <= 2^32-1; bi + 1 fits i64"}
!333 = !{!"function", !"archx_str_concat", !"value", !"%tot", !"kind", !"no-overflow", !"site", !"runtime", !"line", !"", !"detail", !"32-bit masked string lengths <= 2^32-1; alen + blen <= 2^33-2 fits signed i64"}
!334 = !{!"function", !"archx_str_concat", !"value", !"%pref_sh", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"archx_str_concat: zero-extended small prefix/byte shifted left 32 fits u64/i64"}
!335 = !{!"function", !"archx_str_from_slice", !"value", !"%pref_sh", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"archx_str_from_slice: zero-extended small prefix/byte shifted left 32 fits u64/i64"}
!336 = !{!"function", !"archx_fmt_float_buf", !"value", !"%iv1", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"float-format scratch counters are bounded by the fixed 80-byte buffer and digit counts; increments fit i64"}
!337 = !{!"function", !"archx_fmt_float_buf", !"value", !"%dv1", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"float-format scratch counters are bounded by the fixed 80-byte buffer and digit counts; increments fit i64"}
!338 = !{!"function", !"archx_fmt_float_buf", !"value", !"%kv1", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"float-format scratch counters are bounded by the fixed 80-byte buffer and digit counts; increments fit i64"}
!339 = !{!"function", !"archx_fmt_float_buf", !"value", !"%adn1", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"float-format scratch counters are bounded by the fixed 80-byte buffer and digit counts; increments fit i64"}
!340 = !{!"function", !"archx_fmt_float_buf", !"value", !"%adn2", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"float-format scratch counters are bounded by the fixed 80-byte buffer and digit counts; increments fit i64"}
!341 = !{!"function", !"archx_str_case", !"value", !"%inext", !"kind", !"loop-bound", !"site", !"runtime", !"line", !"", !"detail", !"case-conversion loop index i < string length <= 2^32-1; i + 1 fits i64"}
!342 = !{!"function", !"archx_str_slice", !"value", !"%inext", !"kind", !"loop-bound", !"site", !"runtime", !"line", !"", !"detail", !"slice copy loop index i < cnt <= MAX_STR_LEN (2^31-1); i + 1 fits i64"}
!343 = !{!"function", !"archx_dict_grow", !"value", !"%i_next", !"kind", !"loop-bound", !"site", !"runtime", !"line", !"", !"detail", !"dict rehash loop index i < dense length; live container lengths <= MAX_ARRAY_LEN (2^47)"}
!344 = distinct !{!344, !345, !346}
!345 = !{!"llvm.loop.isvectorized", i32 1}
!346 = !{!"llvm.loop.unroll.runtime.disable"}
!347 = distinct !{!347, !345}
!348 = !{!349}
!349 = distinct !{!349, !350}
!350 = distinct !{!350, !"LVerDomain"}
!351 = !{!352}
!352 = distinct !{!352, !350}
!353 = !{!354}
!354 = distinct !{!354, !350}
!355 = !{!356, !349, !352}
!356 = distinct !{!356, !350}
!357 = !{!356}
!358 = !{!349, !352}
!359 = distinct !{!359, !345, !346}
!360 = distinct !{!360, !345}
!361 = distinct !{!361, !345, !346}
!362 = distinct !{!362, !345, !346}
!363 = distinct !{!363, !346, !345}
!364 = distinct !{!364, !365}
!365 = !{!"llvm.loop.unroll.disable"}
!366 = !{i32 0, i32 33}
!367 = !{i16 0, i16 17}
!368 = distinct !{!368, !365}
!369 = distinct !{!369, !365}
!370 = distinct !{!370, !345, !346}
!371 = distinct !{!371, !372}
!372 = !{!"llvm.loop.peeled.count", i32 1}
!373 = distinct !{!373, !345, !346}
!374 = distinct !{!374, !372}
!375 = distinct !{!375, !345, !346}
!376 = distinct !{!376, !345, !346}
!377 = distinct !{!377, !365}
!378 = distinct !{!378, !365}
!379 = distinct !{!379, !365}
!380 = distinct !{!380, !365}
