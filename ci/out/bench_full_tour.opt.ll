; ModuleID = '/tmp/bench_full_tour.ll'
source_filename = "full_tour_speed.archx.lang"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-pc-linux-gnu"

%ArchxRegion = type { ptr, ptr, ptr, ptr }
%ArchxStr = type { i64, i64 }
%ArchxEnum_Event = type { i64, [2 x i64] }
%ArchxAny = type { i64, i64, i64 }

@.str.0 = private unnamed_addr constant [22 x i8] c"   Telemetry_Channel_\00", align 4
@.str.2 = private unnamed_addr constant [19 x i8] c"absent_channel_key\00", align 4
@.str.3 = private unnamed_addr constant [16 x i8] c"match_dispatch=\00", align 4
@.fmt.pstr.nl = private unnamed_addr constant [6 x i8] c"%.*s\0A\00", align 1
@.fmt.i64s = private unnamed_addr constant [5 x i8] c"%lld\00", align 1
@.any.unhash = private unnamed_addr constant [36 x i8] c"mutable list/dict/set is unhashable\00", align 1
@.err.type = private unnamed_addr constant [36 x i8] c"archx runtime panic: TypeError: %s\0A\00", align 1
@str.1 = private unnamed_addr constant [38 x i8] c"archx runtime panic: integer overflow\00", align 1
@str.2 = private unnamed_addr constant [35 x i8] c"archx runtime panic: out of memory\00", align 1
@str.4 = private unnamed_addr constant [57 x i8] c"archx runtime panic: KeyError: key not found in dict/set\00", align 1

; Function Attrs: nounwind
define noundef i32 @main(i32 %argc, ptr readnone captures(none) %argv) local_unnamed_addr #0 {
entry:
  %tmp.i1784 = alloca [12 x i8], align 4
  %sso.i.i1754 = alloca [16 x i8], align 8
  %buf.i1755 = alloca [32 x i8], align 8
  %tmp.i1723 = alloca [12 x i8], align 4
  %sso.i.i1692 = alloca [16 x i8], align 8
  %buf.i1693 = alloca [32 x i8], align 8
  %tmp.i1661 = alloca [12 x i8], align 4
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
  %sso.i.i603.i = alloca [16 x i8], align 8
  %tmp.i604.i = alloca [12 x i8], align 4
  %sbuf.i.i = alloca [64 x i8], align 8
  %sso.i.i574.i = alloca [16 x i8], align 8
  %tmp.i.i = alloca [12 x i8], align 4
  %sso.i.i542.i = alloca [16 x i8], align 8
  %buf.i543.i = alloca [32 x i8], align 8
  %sso.i.i.i = alloca [16 x i8], align 8
  %buf.i.i = alloca [32 x i8], align 8
  %atmp.i195.i = alloca [12 x i8], align 4
  %out_sso.i197.i = alloca [16 x i8], align 8
  %btmp.i147.i = alloca [12 x i8], align 4
  %btmp.i.i = alloca [12 x i8], align 4
  %out_sso.i.sroa.6.i = alloca i64, align 8
  %func.region.i = alloca %ArchxRegion, align 8
  %btmp.i1084 = alloca [12 x i8], align 4
  %out_sso.i1085.sroa.6.sroa.5.sroa.0 = alloca i24, align 4
  %btmp.i1031 = alloca [12 x i8], align 4
  %atmp.i964 = alloca [12 x i8], align 4
  %btmp.i965 = alloca [12 x i8], align 4
  %out_sso.i966 = alloca [16 x i8], align 8
  %atmp.i910 = alloca [12 x i8], align 4
  %out_sso.i912 = alloca [16 x i8], align 8
  %atmp.i844 = alloca [12 x i8], align 4
  %btmp.i845 = alloca [12 x i8], align 4
  %out_sso.i846 = alloca [16 x i8], align 8
  %atmp.i790 = alloca [12 x i8], align 4
  %out_sso.i792 = alloca [16 x i8], align 8
  %atmp.i724 = alloca [12 x i8], align 4
  %btmp.i725 = alloca [12 x i8], align 4
  %out_sso.i726 = alloca [16 x i8], align 8
  %atmp.i670 = alloca [12 x i8], align 4
  %out_sso.i672 = alloca [16 x i8], align 8
  %atmp.i604 = alloca [12 x i8], align 4
  %btmp.i605 = alloca [12 x i8], align 4
  %out_sso.i606 = alloca [16 x i8], align 8
  %atmp.i550 = alloca [12 x i8], align 4
  %out_sso.i552 = alloca [16 x i8], align 8
  %btmp.i497 = alloca [12 x i8], align 4
  %out_sso.i498.sroa.6.sroa.5 = alloca i16, align 2
  %atmp.i430 = alloca [12 x i8], align 4
  %atmp.i392 = alloca [12 x i8], align 4
  %out_sso.i394 = alloca [16 x i8], align 8
  %btmp.i343 = alloca [12 x i8], align 4
  %btmp.i293 = alloca [12 x i8], align 4
  %out_sso.i294.sroa.6 = alloca i64, align 8
  %btmp.i = alloca [12 x i8], align 4
  %out_sso.i.sroa.6 = alloca i64, align 8
  %t3.i = tail call noalias align 16 dereferenceable_or_null(320000) ptr @calloc(i64 40000, i64 8)
  %t4.i = icmp eq ptr %t3.i, null
  br i1 %t4.i, label %calloc.oom.3.i, label %calloc.ok.2.i

calloc.oom.3.i:                                   ; preds = %entry
  tail call fastcc void @archx_oom_fail()
  unreachable

calloc.ok.2.i:                                    ; preds = %entry
  %t7.i = tail call noalias align 16 dereferenceable_or_null(320000) ptr @calloc(i64 40000, i64 8)
  %t8.i = icmp eq ptr %t7.i, null
  br i1 %t8.i, label %calloc.oom.5.i, label %calloc.ok.4.i

calloc.oom.5.i:                                   ; preds = %calloc.ok.2.i
  tail call fastcc void @archx_oom_fail()
  unreachable

calloc.ok.4.i:                                    ; preds = %calloc.ok.2.i
  %t11.i = tail call noalias align 16 dereferenceable_or_null(320000) ptr @calloc(i64 40000, i64 8)
  %t12.i = icmp eq ptr %t11.i, null
  br i1 %t12.i, label %calloc.oom.7.i, label %calloc.ok.6.i

calloc.oom.7.i:                                   ; preds = %calloc.ok.4.i
  tail call fastcc void @archx_oom_fail()
  unreachable

calloc.ok.6.i:                                    ; preds = %calloc.ok.4.i
  %t15.i = tail call noalias align 16 dereferenceable_or_null(320000) ptr @calloc(i64 40000, i64 8)
  %t16.i = icmp eq ptr %t15.i, null
  br i1 %t16.i, label %calloc.oom.9.i, label %calloc.ok.8.i

calloc.oom.9.i:                                   ; preds = %calloc.ok.6.i
  tail call fastcc void @archx_oom_fail()
  unreachable

calloc.ok.8.i:                                    ; preds = %calloc.ok.6.i
  %t19.i = tail call noalias align 16 dereferenceable_or_null(320000) ptr @calloc(i64 40000, i64 8)
  %t20.i = icmp eq ptr %t19.i, null
  br i1 %t20.i, label %calloc.oom.11.i, label %vector.body

vector.body:                                      ; preds = %calloc.ok.8.i, %vector.body
  %index = phi i64 [ %index.next, %vector.body ], [ 0, %calloc.ok.8.i ]
  %vec.ind = phi <2 x i64> [ %vec.ind.next, %vector.body ], [ <i64 0, i64 1>, %calloc.ok.8.i ]
  %0 = add nuw nsw <2 x i64> %vec.ind, splat (i64 1)
  %1 = uitofp nneg <2 x i64> %0 to <2 x double>
  %2 = getelementptr inbounds nuw double, ptr %t3.i, i64 %index
  %3 = fmul <2 x double> %1, splat (double 1.000000e-03)
  store <2 x double> %3, ptr %2, align 16
  %4 = getelementptr inbounds nuw double, ptr %t7.i, i64 %index
  %5 = fmul <2 x double> %1, splat (double -2.000000e-03)
  store <2 x double> %5, ptr %4, align 16
  %6 = getelementptr inbounds nuw double, ptr %t11.i, i64 %index
  store <2 x double> splat (double 2.000000e-02), ptr %6, align 16
  %7 = getelementptr inbounds nuw double, ptr %t15.i, i64 %index
  store <2 x double> splat (double -1.500000e-02), ptr %7, align 16
  %8 = getelementptr inbounds nuw double, ptr %t19.i, i64 %index
  %9 = fmul <2 x double> %1, splat (double 2.000000e-04)
  %10 = fadd <2 x double> %9, splat (double 1.000000e+00)
  store <2 x double> %10, ptr %8, align 16
  %index.next = add nuw i64 %index, 2
  %vec.ind.next = add <2 x i64> %vec.ind, splat (i64 2)
  %11 = icmp eq i64 %index.next, 40000
  br i1 %11, label %vector.ph2021, label %vector.body, !llvm.loop !4

calloc.oom.11.i:                                  ; preds = %calloc.ok.8.i
  tail call fastcc void @archx_oom_fail()
  unreachable

vector.ph2021:                                    ; preds = %vector.body, %for.step.20.i
  %for._s.48.019.i = phi i64 [ %t97.i, %for.step.20.i ], [ 0, %vector.body ]
  br label %vector.body2022

vector.body2022:                                  ; preds = %vector.body2022, %vector.ph2021
  %index2023 = phi i64 [ 0, %vector.ph2021 ], [ %index.next2027, %vector.body2022 ]
  %12 = getelementptr inbounds nuw double, ptr %t3.i, i64 %index2023
  %wide.load = load <2 x double>, ptr %12, align 16
  %13 = getelementptr inbounds nuw double, ptr %t7.i, i64 %index2023
  %wide.load2024 = load <2 x double>, ptr %13, align 16
  %14 = fmul <2 x double> %wide.load, %wide.load
  %15 = fmul <2 x double> %wide.load2024, %wide.load2024
  %16 = fadd <2 x double> %14, %15
  %17 = fadd <2 x double> %16, splat (double 1.000000e+00)
  %18 = tail call <2 x double> @llvm.sqrt.v2f64(<2 x double> %17)
  %19 = fdiv <2 x double> splat (double 1.000000e-02), %18
  %20 = getelementptr inbounds nuw double, ptr %t11.i, i64 %index2023
  %wide.load2025 = load <2 x double>, ptr %20, align 16
  %21 = fmul <2 x double> %wide.load, %19
  %22 = fsub <2 x double> %wide.load2025, %21
  store <2 x double> %22, ptr %20, align 16
  %23 = getelementptr inbounds nuw double, ptr %t15.i, i64 %index2023
  %wide.load2026 = load <2 x double>, ptr %23, align 16
  %24 = fmul <2 x double> %wide.load2024, %19
  %25 = fsub <2 x double> %wide.load2026, %24
  store <2 x double> %25, ptr %23, align 16
  %26 = fmul <2 x double> %22, splat (double 1.000000e-02)
  %27 = fadd <2 x double> %wide.load, %26
  store <2 x double> %27, ptr %12, align 16
  %28 = fmul <2 x double> %25, splat (double 1.000000e-02)
  %29 = fadd <2 x double> %wide.load2024, %28
  store <2 x double> %29, ptr %13, align 16
  %index.next2027 = add nuw i64 %index2023, 2
  %30 = icmp eq i64 %index.next2027, 40000
  br i1 %30, label %for.step.20.i, label %vector.body2022, !llvm.loop !7

for.step.20.i:                                    ; preds = %vector.body2022
  %t97.i = add nuw nsw i64 %for._s.48.019.i, 1
  %exitcond23.not.i = icmp eq i64 %t97.i, 30
  br i1 %exitcond23.not.i, label %for.body.27.i, label %vector.ph2021

for.body.27.i:                                    ; preds = %for.step.20.i, %for.body.27.i
  %for.i.99.021.i = phi i64 [ %t123.i.1, %for.body.27.i ], [ 0, %for.step.20.i ]
  %var.ke.98.020.i = phi double [ %t121.i.1, %for.body.27.i ], [ 0.000000e+00, %for.step.20.i ]
  %t111.i = getelementptr inbounds nuw double, ptr %t11.i, i64 %for.i.99.021.i
  %t112.i = load double, ptr %t111.i, align 16
  %t114.i = getelementptr inbounds nuw double, ptr %t15.i, i64 %for.i.99.021.i
  %t115.i = load double, ptr %t114.i, align 16
  %t117.i = getelementptr inbounds nuw double, ptr %t19.i, i64 %for.i.99.021.i
  %t118.i = load double, ptr %t117.i, align 16
  %t1.i.i = fmul double %t118.i, 5.000000e-01
  %t4.i.i = fmul double %t112.i, %t112.i
  %t7.i.i = fmul double %t115.i, %t115.i
  %t8.i.i = fadd double %t4.i.i, %t7.i.i
  %t9.i.i = fmul double %t1.i.i, %t8.i.i
  %t121.i = fadd double %var.ke.98.020.i, %t9.i.i
  %t123.i = or disjoint i64 %for.i.99.021.i, 1
  %t111.i.1 = getelementptr inbounds nuw double, ptr %t11.i, i64 %t123.i
  %t112.i.1 = load double, ptr %t111.i.1, align 8
  %t114.i.1 = getelementptr inbounds nuw double, ptr %t15.i, i64 %t123.i
  %t115.i.1 = load double, ptr %t114.i.1, align 8
  %t117.i.1 = getelementptr inbounds nuw double, ptr %t19.i, i64 %t123.i
  %t118.i.1 = load double, ptr %t117.i.1, align 8
  %t1.i.i.1 = fmul double %t118.i.1, 5.000000e-01
  %t4.i.i.1 = fmul double %t112.i.1, %t112.i.1
  %t7.i.i.1 = fmul double %t115.i.1, %t115.i.1
  %t8.i.i.1 = fadd double %t4.i.i.1, %t7.i.i.1
  %t9.i.i.1 = fmul double %t1.i.i.1, %t8.i.i.1
  %t121.i.1 = fadd double %t121.i, %t9.i.i.1
  %t123.i.1 = add nuw nsw i64 %for.i.99.021.i, 2
  %exitcond24.not.i.1 = icmp eq i64 %t123.i.1, 40000
  br i1 %exitcond24.not.i.1, label %archx_fn_15_full_tour_speed_14_simulate_field.exit, label %for.body.27.i

archx_fn_15_full_tour_speed_14_simulate_field.exit: ; preds = %for.body.27.i
  %t125.i = fmul double %t121.i.1, 1.000000e+03
  %t126.i = tail call i64 @llvm.fptosi.sat.i64.f64(double %t125.i)
  tail call void @free(ptr nonnull %t19.i)
  tail call void @free(ptr nonnull %t15.i)
  tail call void @free(ptr nonnull %t11.i)
  tail call void @free(ptr nonnull %t7.i)
  tail call void @free(ptr nonnull %t3.i)
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %func.region.i)
  %.fca.1.gep.i = getelementptr inbounds nuw i8, ptr %func.region.i, i64 8
  %.fca.2.gep.i = getelementptr inbounds nuw i8, ptr %func.region.i, i64 16
  %.fca.3.gep.i = getelementptr inbounds nuw i8, ptr %func.region.i, i64 24
  %btmp4.i191.i = getelementptr inbounds nuw i8, ptr %btmp.i147.i, i64 4
  %atmp4.i231.i = getelementptr inbounds nuw i8, ptr %atmp.i195.i, i64 4
  %out_sso8.i223.i = getelementptr inbounds nuw i8, ptr %out_sso.i197.i, i64 8
  %sso_dst_a.i225.i = getelementptr inbounds nuw i8, ptr %out_sso.i197.i, i64 4
  %t4.i.i1137 = getelementptr inbounds nuw i8, ptr %tmp.i.i, i64 4
  %t4.i638.i = getelementptr inbounds nuw i8, ptr %tmp.i604.i, i64 4
  %btmp4.i.i = getelementptr inbounds nuw i8, ptr %btmp.i.i, i64 4
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(32) %func.region.i, i8 0, i64 32, i1 false)
  %sso.i.i542.i.4.sroa_idx = getelementptr inbounds nuw i8, ptr %sso.i.i542.i, i64 4
  %sso.i.i542.i.8.sroa_idx = getelementptr inbounds nuw i8, ptr %sso.i.i542.i, i64 8
  %sso.i.i574.i.4.sroa_idx = getelementptr inbounds nuw i8, ptr %sso.i.i574.i, i64 4
  %sso.i.i574.i.8.sroa_idx = getelementptr inbounds nuw i8, ptr %sso.i.i574.i, i64 8
  %sso.i.i603.i.4.sroa_idx = getelementptr inbounds nuw i8, ptr %sso.i.i603.i, i64 4
  %sso.i.i603.i.8.sroa_idx = getelementptr inbounds nuw i8, ptr %sso.i.i603.i, i64 8
  %sso.i.i.i.4.sroa_idx = getelementptr inbounds nuw i8, ptr %sso.i.i.i, i64 4
  %sso.i.i.i.8.sroa_idx = getelementptr inbounds nuw i8, ptr %sso.i.i.i, i64 8
  br label %mod.ok.5.i

mod.ok.5.i:                                       ; preds = %for.step.2.i, %archx_fn_15_full_tour_speed_14_simulate_field.exit
  %var.vocab.4.sroa.34.0869.i = phi ptr [ null, %archx_fn_15_full_tour_speed_14_simulate_field.exit ], [ %var.vocab.4.sroa.34.3.i, %for.step.2.i ]
  %var.vocab.4.sroa.17.0868.i = phi i64 [ 0, %archx_fn_15_full_tour_speed_14_simulate_field.exit ], [ %var.vocab.4.sroa.17.3.i, %for.step.2.i ]
  %var.vocab.4.sroa.0.0867.i = phi i64 [ 0, %archx_fn_15_full_tour_speed_14_simulate_field.exit ], [ %var.vocab.4.sroa.0.3.i, %for.step.2.i ]
  %t15.i1138 = and i64 %var.vocab.4.sroa.0.0867.i, 1
  %t23.i = icmp eq i64 %t15.i1138, 0
  br i1 %t23.i, label %if.then.6.i, label %if.else.7.i

if.then.6.i:                                      ; preds = %mod.ok.5.i
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i.i)
  %n32.i.i = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i.i, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 %var.vocab.4.sroa.0.0867.i)
  %len.i540.i = sext i32 %n32.i.i to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i.i)
  %z.i.i.i = icmp slt i32 %n32.i.i, 1
  br i1 %z.i.i.i, label %archx_str_from_int.exit.i, label %chk_sso.i.i.i

oom.i.i.i:                                        ; preds = %alloc_heap.i.i.i
  tail call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i.i:                                    ; preds = %if.then.6.i
  %short.i.i.i = icmp samesign ult i32 %n32.i.i, 13
  br i1 %short.i.i.i, label %pack_sso.i.i.i, label %alloc_heap.i.i.i

pack_sso.i.i.i:                                   ; preds = %chk_sso.i.i.i
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i.i, i8 0, i64 16, i1 false)
  store i32 %n32.i.i, ptr %sso.i.i.i, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i.i.4.sroa_idx, ptr nonnull readonly align 8 %buf.i.i, i64 %len.i540.i, i1 false)
  %sso.i.i.i.0.sso.i.i.i.0.sso.i.i.i.0.sso.i.i.0.sso.i.i.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i.i = load i64, ptr %sso.i.i.i, align 8
  %sso.i.i.i.8.sso.i.i.i.8.sso.i.i.i.8.sso.i.i.8.sso.i.i.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i.i = load i64, ptr %sso.i.i.i.8.sroa_idx, align 8
  %ss0.i.i.i = insertvalue %ArchxStr poison, i64 %sso.i.i.i.0.sso.i.i.i.0.sso.i.i.i.0.sso.i.i.0.sso.i.i.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i.i, 0
  %ss1.i.i.i = insertvalue %ArchxStr %ss0.i.i.i, i64 %sso.i.i.i.8.sso.i.i.i.8.sso.i.i.i.8.sso.i.i.8.sso.i.i.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i.i, 1
  br label %archx_str_from_int.exit.i

alloc_heap.i.i.i:                                 ; preds = %chk_sso.i.i.i
  %hp.i.i.i = tail call noalias align 16 ptr @malloc(i64 %len.i540.i)
  %hnull.i.i.i = icmp eq ptr %hp.i.i.i, null
  br i1 %hnull.i.i.i, label %oom.i.i.i, label %copy_long.i.i.i

copy_long.i.i.i:                                  ; preds = %alloc_heap.i.i.i
  %hp_i.i.i.i = ptrtoint ptr %hp.i.i.i to i64
  %htagged.i.i.i = or disjoint i64 %hp_i.i.i.i, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i.i, ptr nonnull readonly align 8 %buf.i.i, i64 %len.i540.i, i1 false)
  %pref32.i.i.i = load i32, ptr %hp.i.i.i, align 16
  %pref64.i.i.i = zext i32 %pref32.i.i.i to i64
  %pref_sh.i.i.i = shl nuw i64 %pref64.i.i.i, 32
  %w0_out.i.i.i = or disjoint i64 %pref_sh.i.i.i, %len.i540.i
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
  %too_big.i.i = icmp samesign ugt i64 %blen.i.i, 2147483643
  br i1 %too_big.i.i, label %oom.i.i, label %mat_a.i.i

oom.i.i:                                          ; preds = %alloc_heap.i.i, %calc_tot.i.i
  tail call fastcc void @archx_oom_fail()
  unreachable

mat_a.i.i:                                        ; preds = %calc_tot.i.i
  %bshort.i.i = icmp samesign ult i64 %blen.i.i, 13
  br i1 %bshort.i.i, label %build.i.i, label %build.i.thread.i

build.i.thread.i:                                 ; preds = %mat_a.i.i
  %braw.i.i = and i64 %bw1.i.i, -4
  %blptr.i.i = inttoptr i64 %braw.i.i to ptr
  br label %alloc_heap.i.i

build.i.i:                                        ; preds = %mat_a.i.i
  %bp4.i.i = lshr i64 %bw0.i.i, 32
  %bp4_32.i.i = trunc nuw i64 %bp4.i.i to i32
  store i32 %bp4_32.i.i, ptr %btmp.i.i, align 4
  store i64 %bw1.i.i, ptr %btmp4.i.i, align 4
  %fits_sso.i.i = icmp samesign ult i64 %blen.i.i, 9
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
  %bptr.i958.i = phi ptr [ %blptr.i.i, %build.i.thread.i ], [ %btmp.i.i, %build.i.i ]
  %hp.i.i = tail call noalias align 16 ptr @malloc(i64 %tot.i.i)
  %hnull.i.i = icmp eq ptr %hp.i.i, null
  br i1 %hnull.i.i, label %oom.i.i, label %copy_long.i.i

copy_long.i.i:                                    ; preds = %alloc_heap.i.i
  %hp_i.i.i = ptrtoint ptr %hp.i.i to i64
  %htagged.i.i = or disjoint i64 %hp_i.i.i, 1
  store i32 1600876404, ptr %hp.i.i, align 16
  %dst_b.i.i = getelementptr inbounds nuw i8, ptr %hp.i.i, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %dst_b.i.i, ptr nonnull align 1 %bptr.i958.i, i64 %blen.i.i, i1 false)
  %w0_out.i.i = or disjoint i64 %tot.i.i, 6875711800118083584
  %ls0.i.i = insertvalue %ArchxStr poison, i64 %w0_out.i.i, 0
  %ls1.i.i = insertvalue %ArchxStr %ls0.i.i, i64 %htagged.i.i, 1
  br label %archx_str_concat.exit.i

archx_str_concat.exit.i:                          ; preds = %copy_long.i.i, %build_sso.i.i, %archx_str_from_int.exit.i
  %common.ret.op.i.i = phi %ArchxStr [ %rs1.i.i, %build_sso.i.i ], [ %ls1.i.i, %copy_long.i.i ], [ { i64 6875711800118083588, i64 0 }, %archx_str_from_int.exit.i ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i.i)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %out_sso.i.sroa.6.i)
  %t31.i1143 = icmp slt i64 %var.vocab.4.sroa.17.0868.i, 0
  %t33.i = tail call i64 @llvm.abs.i64(i64 %var.vocab.4.sroa.17.0868.i, i1 true)
  %t34.not.i = icmp samesign ult i64 %var.vocab.4.sroa.0.0867.i, %t33.i
  br i1 %t34.not.i, label %push.store.10.i, label %push.calc.12.i

push.calc.12.i:                                   ; preds = %archx_str_concat.exit.i
  %t36.i1144 = icmp eq i64 %var.vocab.4.sroa.17.0868.i, 0
  %t37.i = shl nuw i64 %t33.i, 1
  %31 = tail call i64 @llvm.smin.i64(i64 %t37.i, i64 140737488355328)
  %t40.i1145 = select i1 %t36.i1144, i64 4, i64 %31
  %32 = add i64 %t40.i1145, -576460752303423488
  %t43.i1146 = icmp ult i64 %32, -1152921504606846976
  br i1 %t43.i1146, label %mul.oom.13.i, label %mul.ok.14.i

mul.oom.13.i:                                     ; preds = %push.calc.12.i
  tail call fastcc void @archx_oom_fail()
  unreachable

mul.ok.14.i:                                      ; preds = %push.calc.12.i
  %t42.i = shl nsw i64 %t40.i1145, 4
  %t45.i1147 = tail call i64 @llvm.umax.i64(i64 %t42.i, i64 1)
  br i1 %t31.i1143, label %mul.ok.18.i, label %push.grow.from_heap.16.i

mul.ok.18.i:                                      ; preds = %mul.ok.14.i
  %t51.i = tail call noalias align 16 ptr @malloc(i64 %t45.i1147)
  %t52.i = icmp eq ptr %t51.i, null
  br i1 %t52.i, label %alloc.oom.20.i, label %push.reg.copy.21.i

alloc.oom.20.i:                                   ; preds = %mul.ok.18.i
  tail call fastcc void @archx_oom_fail()
  unreachable

push.reg.copy.21.i:                               ; preds = %mul.ok.18.i
  %t47.i = shl nuw nsw i64 %var.vocab.4.sroa.0.0867.i, 4
  %t50.i = tail call i64 @llvm.umax.i64(i64 %t47.i, i64 1)
  tail call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(1) %t51.i, ptr noundef nonnull align 8 dereferenceable(1) %var.vocab.4.sroa.34.0869.i, i64 %t50.i, i1 false)
  br label %push.store.10.i

push.grow.from_heap.16.i:                         ; preds = %mul.ok.14.i
  %t57.i1148 = tail call align 16 ptr @realloc(ptr %var.vocab.4.sroa.34.0869.i, i64 %t45.i1147)
  %t58.i1149 = icmp eq ptr %t57.i1148, null
  br i1 %t58.i1149, label %realloc.oom.24.i, label %push.store.10.i

realloc.oom.24.i:                                 ; preds = %push.grow.from_heap.16.i
  tail call fastcc void @archx_oom_fail()
  unreachable

push.store.10.i:                                  ; preds = %push.grow.from_heap.16.i, %push.reg.copy.21.i, %archx_str_concat.exit.i
  %var.vocab.4.sroa.17.1.i = phi i64 [ %var.vocab.4.sroa.17.0868.i, %archx_str_concat.exit.i ], [ %t40.i1145, %push.reg.copy.21.i ], [ %t40.i1145, %push.grow.from_heap.16.i ]
  %var.vocab.4.sroa.34.1.i = phi ptr [ %var.vocab.4.sroa.34.0869.i, %archx_str_concat.exit.i ], [ %t51.i, %push.reg.copy.21.i ], [ %t57.i1148, %push.grow.from_heap.16.i ]
  %t64.i1150 = getelementptr inbounds nuw %ArchxStr, ptr %var.vocab.4.sroa.34.1.i, i64 %var.vocab.4.sroa.0.0867.i
  %t26.elt.i = extractvalue %ArchxStr %common.ret.op.i.i, 0
  store i64 %t26.elt.i, ptr %t64.i1150, align 8
  %t64.repack67.i = getelementptr inbounds nuw i8, ptr %t64.i1150, i64 8
  %t26.elt68.i = extractvalue %ArchxStr %common.ret.op.i.i, 1
  store i64 %t26.elt68.i, ptr %t64.repack67.i, align 8
  %long.i.i = icmp samesign ult i64 %blen.i.i, 13
  %tag.i.i = and i64 %bw1.i.i, 1
  %owned.not.i.i = icmp eq i64 %tag.i.i, 0
  %or.cond.i = select i1 %long.i.i, i1 true, i1 %owned.not.i.i
  br i1 %or.cond.i, label %for.step.2.i, label %for.step.2.sink.split.i

if.else.7.i:                                      ; preds = %mod.ok.5.i
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i543.i)
  %n32.i544.i = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i543.i, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 %var.vocab.4.sroa.0.0867.i)
  %len.i545.i = sext i32 %n32.i544.i to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i542.i)
  %z.i.i546.i = icmp slt i32 %n32.i544.i, 1
  br i1 %z.i.i546.i, label %archx_str_from_int.exit570.i, label %chk_sso.i.i547.i

oom.i.i562.i:                                     ; preds = %alloc_heap.i.i549.i
  tail call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i547.i:                                 ; preds = %if.else.7.i
  %short.i.i548.i = icmp samesign ult i32 %n32.i544.i, 13
  br i1 %short.i.i548.i, label %pack_sso.i.i563.i, label %alloc_heap.i.i549.i

pack_sso.i.i563.i:                                ; preds = %chk_sso.i.i547.i
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i542.i, i8 0, i64 16, i1 false)
  store i32 %n32.i544.i, ptr %sso.i.i542.i, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i542.i.4.sroa_idx, ptr nonnull readonly align 8 %buf.i543.i, i64 %len.i545.i, i1 false)
  %sso.i.i542.i.0.sso.i.i542.i.0.sso.i.i542.i.0.sso.i.i542.0.sso.i.i542.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i565.i = load i64, ptr %sso.i.i542.i, align 8
  %sso.i.i542.i.8.sso.i.i542.i.8.sso.i.i542.i.8.sso.i.i542.8.sso.i.i542.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i567.i = load i64, ptr %sso.i.i542.i.8.sroa_idx, align 8
  %ss0.i.i568.i = insertvalue %ArchxStr poison, i64 %sso.i.i542.i.0.sso.i.i542.i.0.sso.i.i542.i.0.sso.i.i542.0.sso.i.i542.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i565.i, 0
  %ss1.i.i569.i = insertvalue %ArchxStr %ss0.i.i568.i, i64 %sso.i.i542.i.8.sso.i.i542.i.8.sso.i.i542.i.8.sso.i.i542.8.sso.i.i542.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i567.i, 1
  br label %archx_str_from_int.exit570.i

alloc_heap.i.i549.i:                              ; preds = %chk_sso.i.i547.i
  %hp.i.i550.i = tail call noalias align 16 ptr @malloc(i64 %len.i545.i)
  %hnull.i.i551.i = icmp eq ptr %hp.i.i550.i, null
  br i1 %hnull.i.i551.i, label %oom.i.i562.i, label %copy_long.i.i552.i

copy_long.i.i552.i:                               ; preds = %alloc_heap.i.i549.i
  %hp_i.i.i553.i = ptrtoint ptr %hp.i.i550.i to i64
  %htagged.i.i554.i = or disjoint i64 %hp_i.i.i553.i, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i550.i, ptr nonnull readonly align 8 %buf.i543.i, i64 %len.i545.i, i1 false)
  %pref32.i.i555.i = load i32, ptr %hp.i.i550.i, align 16
  %pref64.i.i556.i = zext i32 %pref32.i.i555.i to i64
  %pref_sh.i.i557.i = shl nuw i64 %pref64.i.i556.i, 32
  %w0_out.i.i558.i = or disjoint i64 %pref_sh.i.i557.i, %len.i545.i
  %ls0.i.i559.i = insertvalue %ArchxStr poison, i64 %w0_out.i.i558.i, 0
  %ls1.i.i560.i = insertvalue %ArchxStr %ls0.i.i559.i, i64 %htagged.i.i554.i, 1
  br label %archx_str_from_int.exit570.i

archx_str_from_int.exit570.i:                     ; preds = %copy_long.i.i552.i, %pack_sso.i.i563.i, %if.else.7.i
  %common.ret.op.i.i561.i = phi %ArchxStr [ %ss1.i.i569.i, %pack_sso.i.i563.i ], [ %ls1.i.i560.i, %copy_long.i.i552.i ], [ zeroinitializer, %if.else.7.i ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i542.i)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %buf.i543.i)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i147.i)
  %bw0.i149.i = extractvalue %ArchxStr %common.ret.op.i.i561.i, 0
  %bw1.i150.i = extractvalue %ArchxStr %common.ret.op.i.i561.i, 1
  %blen.i151.i = and i64 %bw0.i149.i, 4294967295
  %bz.i152.i = icmp eq i64 %blen.i151.i, 0
  br i1 %bz.i152.i, label %archx_str_concat.exit194.i, label %calc_tot.i153.i

calc_tot.i153.i:                                  ; preds = %archx_str_from_int.exit570.i
  %tot.i154.i = add nuw nsw i64 %blen.i151.i, 21
  %too_big.i155.i = icmp samesign ugt i64 %blen.i151.i, 2147483626
  br i1 %too_big.i155.i, label %oom.i178.i, label %mat_a.i156.i

oom.i178.i:                                       ; preds = %alloc_heap.i164.i, %calc_tot.i153.i
  tail call fastcc void @archx_oom_fail()
  unreachable

mat_a.i156.i:                                     ; preds = %calc_tot.i153.i
  %bshort.i157.i = icmp samesign ult i64 %blen.i151.i, 13
  br i1 %bshort.i157.i, label %mat_b_short.i188.i, label %mat_b_long.i158.i

mat_b_short.i188.i:                               ; preds = %mat_a.i156.i
  %bp4.i189.i = lshr i64 %bw0.i149.i, 32
  %bp4_32.i190.i = trunc nuw i64 %bp4.i189.i to i32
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
  %dst_b.i170.i = getelementptr inbounds nuw i8, ptr %hp.i165.i, i64 21
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst_b.i170.i, ptr nonnull align 1 %bptr.i162.i, i64 %blen.i151.i, i1 false)
  %w0_out.i174.i = or disjoint i64 %tot.i154.i, 6061880420251729920
  %ls0.i175.i = insertvalue %ArchxStr poison, i64 %w0_out.i174.i, 0
  %ls1.i176.i = insertvalue %ArchxStr %ls0.i175.i, i64 %htagged.i169.i, 1
  br label %archx_str_concat.exit194.i

archx_str_concat.exit194.i:                       ; preds = %copy_long.i167.i, %archx_str_from_int.exit570.i
  %common.ret.op.i177.i = phi %ArchxStr [ %ls1.i176.i, %copy_long.i167.i ], [ { i64 6061880420251729941, i64 ptrtoint (ptr @.str.0 to i64) }, %archx_str_from_int.exit570.i ]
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
  %too_big.i200.i = icmp samesign ugt i64 %alen.i.i, 2147483645
  br i1 %too_big.i200.i, label %oom.i221.i, label %mat_a.i201.i

oom.i221.i:                                       ; preds = %alloc_heap.i207.i, %chk_bz.i.i
  tail call fastcc void @archx_oom_fail()
  unreachable

mat_a.i201.i:                                     ; preds = %chk_bz.i.i
  %ashort.i.i = icmp samesign ult i64 %alen.i.i, 13
  br i1 %ashort.i.i, label %mat_b.i.i, label %mat_b.i.thread.i

mat_b.i.thread.i:                                 ; preds = %mat_a.i201.i
  %araw.i.i = and i64 %aw1.i.i, -4
  %alptr.i.i = inttoptr i64 %araw.i.i to ptr
  br label %alloc_heap.i207.i

mat_b.i.i:                                        ; preds = %mat_a.i201.i
  %ap4.i.i = lshr i64 %aw0.i.i, 32
  %ap4_32.i.i = trunc nuw i64 %ap4.i.i to i32
  store i32 %ap4_32.i.i, ptr %atmp.i195.i, align 4
  store i64 %aw1.i.i, ptr %atmp4.i231.i, align 4
  %fits_sso.i206.i = icmp samesign ult i64 %alen.i.i, 11
  br i1 %fits_sso.i206.i, label %build_sso.i222.i, label %alloc_heap.i207.i

build_sso.i222.i:                                 ; preds = %mat_b.i.i
  %tot32.i224.i = trunc nuw nsw i64 %tot.i199.i to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i197.i, i8 0, i64 16, i1 false)
  store i32 %tot32.i224.i, ptr %out_sso.i197.i, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i225.i, ptr nonnull align 4 %atmp.i195.i, i64 %alen.i.i, i1 false)
  %sso_dst_b.i226.i = getelementptr inbounds nuw i8, ptr %sso_dst_a.i225.i, i64 %alen.i.i
  store i16 8224, ptr %sso_dst_b.i226.i, align 1
  %rw0.i227.i = load i64, ptr %out_sso.i197.i, align 8
  %rw1.i228.i = load i64, ptr %out_sso8.i223.i, align 8
  %rs0.i229.i = insertvalue %ArchxStr poison, i64 %rw0.i227.i, 0
  %rs1.i230.i = insertvalue %ArchxStr %rs0.i229.i, i64 %rw1.i228.i, 1
  br label %archx_str_concat.exit232.thread.i

alloc_heap.i207.i:                                ; preds = %mat_b.i.i, %mat_b.i.thread.i
  %aptr.i767.i = phi ptr [ %alptr.i.i, %mat_b.i.thread.i ], [ %atmp.i195.i, %mat_b.i.i ]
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
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i208.i, ptr nonnull align 1 %aptr.i767.i, i64 %alen.i.i, i1 false)
  %dst_b.i213.i = getelementptr inbounds nuw i8, ptr %hp.i208.i, i64 %alen.i.i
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
  %or.cond780.i = select i1 %ashort.i.i, i1 true, i1 %owned.not.i75.i
  br i1 %or.cond780.i, label %archx_str_drop.exit79.i, label %do_free.i76.i

do_free.i76.i:                                    ; preds = %archx_str_concat.exit232.i
  %raw.i77.i = and i64 %aw1.i.i, -2
  %ptr.i78.i = inttoptr i64 %raw.i77.i to ptr
  tail call void @free(ptr %ptr.i78.i)
  br label %archx_str_drop.exit79.i

archx_str_drop.exit79.i:                          ; preds = %do_free.i76.i, %archx_str_concat.exit232.i, %archx_str_concat.exit232.thread.i
  %common.ret.op.i220770.i = phi %ArchxStr [ %common.ret.op.i220.ph.i, %archx_str_concat.exit232.thread.i ], [ %ls1.i219.i, %archx_str_concat.exit232.i ], [ %ls1.i219.i, %do_free.i76.i ]
  %long.i82.i = icmp samesign ult i64 %blen.i151.i, 13
  %tag.i85.i = and i64 %bw1.i150.i, 1
  %owned.not.i86.i = icmp eq i64 %tag.i85.i, 0
  %or.cond781.i = select i1 %long.i82.i, i1 true, i1 %owned.not.i86.i
  br i1 %or.cond781.i, label %archx_str_drop.exit90.i, label %do_free.i87.i

do_free.i87.i:                                    ; preds = %archx_str_drop.exit79.i
  %raw.i88.i = and i64 %bw1.i150.i, -2
  %ptr.i89.i = inttoptr i64 %raw.i88.i to ptr
  tail call void @free(ptr %ptr.i89.i)
  br label %archx_str_drop.exit90.i

archx_str_drop.exit90.i:                          ; preds = %do_free.i87.i, %archx_str_drop.exit79.i
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %tmp.i.i)
  %w0.i575.i = extractvalue %ArchxStr %common.ret.op.i220770.i, 0
  %w1.i576.i = extractvalue %ArchxStr %common.ret.op.i220770.i, 1
  %len.i577.i = and i64 %w0.i575.i, 4294967295
  %short.i.i = icmp samesign ult i64 %len.i577.i, 13
  br i1 %short.i.i, label %trim_l_pre.i.i, label %trim_l_pre.thread.i.i

trim_l_pre.thread.i.i:                            ; preds = %archx_str_drop.exit90.i
  %raw.i578.i = and i64 %w1.i576.i, -4
  %lp.i.i = inttoptr i64 %raw.i578.i to ptr
  br label %trim_l_chk.preheader.i.i

trim_l_pre.i.i:                                   ; preds = %archx_str_drop.exit90.i
  %p4.i.i = lshr i64 %w0.i575.i, 32
  %p4_32.i.i = trunc nuw i64 %p4.i.i to i32
  store i32 %p4_32.i.i, ptr %tmp.i.i, align 4
  store i64 %w1.i576.i, ptr %t4.i.i1137, align 4
  %lo_lt4.not.i.i = icmp eq i64 %len.i577.i, 0
  br i1 %lo_lt4.not.i.i, label %archx_str_strip.exit.i, label %trim_l_chk.preheader.i.i

trim_l_chk.preheader.i.i:                         ; preds = %trim_l_pre.i.i, %trim_l_pre.thread.i.i
  %data15.i.i = phi ptr [ %lp.i.i, %trim_l_pre.thread.i.i ], [ %tmp.i.i, %trim_l_pre.i.i ]
  br label %trim_l_chk.i.i

trim_l_chk.i.i:                                   ; preds = %trim_l_ws.i.i, %trim_l_chk.preheader.i.i
  %lo5.i.i = phi i64 [ %lo_next.i.i, %trim_l_ws.i.i ], [ 0, %trim_l_chk.preheader.i.i ]
  %lp_c.i.i = getelementptr inbounds nuw i8, ptr %data15.i.i, i64 %lo5.i.i
  %lc.i.i = load i8, ptr %lp_c.i.i, align 1
  switch i8 %lc.i.i, label %trim_r.preheader.i.i [
    i8 32, label %trim_l_ws.i.i
    i8 13, label %trim_l_ws.i.i
    i8 12, label %trim_l_ws.i.i
    i8 11, label %trim_l_ws.i.i
    i8 10, label %trim_l_ws.i.i
    i8 9, label %trim_l_ws.i.i
  ]

trim_r.preheader.i.i:                             ; preds = %trim_l_chk.i.i
  %lp_c.i.i.le = getelementptr inbounds nuw i8, ptr %data15.i.i, i64 %lo5.i.i
  %hi_gt6.i.i = icmp samesign ugt i64 %len.i577.i, %lo5.i.i
  br i1 %hi_gt6.i.i, label %trim_r_chk.i.i, label %archx_str_strip.exit.i

trim_l_ws.i.i:                                    ; preds = %trim_l_chk.i.i, %trim_l_chk.i.i, %trim_l_chk.i.i, %trim_l_chk.i.i, %trim_l_chk.i.i, %trim_l_chk.i.i
  %lo_next.i.i = add nuw nsw i64 %lo5.i.i, 1
  %exitcond.not.i.i = icmp eq i64 %lo_next.i.i, %len.i577.i
  br i1 %exitcond.not.i.i, label %archx_str_strip.exit.i, label %trim_l_chk.i.i

trim_r_chk.i.i:                                   ; preds = %trim_r.preheader.i.i, %trim_r.backedge.i.i
  %hi7.i.i = phi i64 [ %hi_prev.i.i, %trim_r.backedge.i.i ], [ %len.i577.i, %trim_r.preheader.i.i ]
  %hi_prev.i.i = add nsw i64 %hi7.i.i, -1
  %rp_c.i.i = getelementptr inbounds nuw i8, ptr %data15.i.i, i64 %hi_prev.i.i
  %rc.i.i = load i8, ptr %rp_c.i.i, align 1
  switch i8 %rc.i.i, label %build.i580.i [
    i8 32, label %trim_r.backedge.i.i
    i8 13, label %trim_r.backedge.i.i
    i8 12, label %trim_r.backedge.i.i
    i8 11, label %trim_r.backedge.i.i
    i8 10, label %trim_r.backedge.i.i
    i8 9, label %trim_r.backedge.i.i
  ]

trim_r.backedge.i.i:                              ; preds = %trim_r_chk.i.i, %trim_r_chk.i.i, %trim_r_chk.i.i, %trim_r_chk.i.i, %trim_r_chk.i.i, %trim_r_chk.i.i
  %hi_gt.i.i = icmp ugt i64 %hi_prev.i.i, %lo5.i.i
  br i1 %hi_gt.i.i, label %trim_r_chk.i.i, label %archx_str_strip.exit.i

build.i580.i:                                     ; preds = %trim_r_chk.i.i
  %nlen.i.i = sub nuw nsw i64 %hi7.i.i, %lo5.i.i
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i574.i)
  %z.i.i581.i = icmp slt i64 %nlen.i.i, 1
  br i1 %z.i.i581.i, label %archx_str_from_slice.exit.i.i, label %chk_big.i.i.i

chk_big.i.i.i:                                    ; preds = %build.i580.i
  %big.i.i.i = icmp samesign ugt i64 %nlen.i.i, 2147483647
  br i1 %big.i.i.i, label %oom.i.i597.i, label %chk_sso.i.i582.i

oom.i.i597.i:                                     ; preds = %alloc_heap.i.i584.i, %chk_big.i.i.i
  tail call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i582.i:                                 ; preds = %chk_big.i.i.i
  %short.i.i583.i = icmp samesign ult i64 %nlen.i.i, 13
  br i1 %short.i.i583.i, label %pack_sso.i.i598.i, label %alloc_heap.i.i584.i

pack_sso.i.i598.i:                                ; preds = %chk_sso.i.i582.i
  %len32.i.i.i = trunc nuw nsw i64 %nlen.i.i to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i574.i, i8 0, i64 16, i1 false)
  store i32 %len32.i.i.i, ptr %sso.i.i574.i, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i574.i.4.sroa_idx, ptr nonnull readonly align 1 %lp_c.i.i.le, i64 %nlen.i.i, i1 false)
  %sso.i.i574.i.0.sso.i.i574.i.0.sso.i.i574.i.0.sso.i.i574.0.sso.i.i574.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i599.i = load i64, ptr %sso.i.i574.i, align 8
  %sso.i.i574.i.8.sso.i.i574.i.8.sso.i.i574.i.8.sso.i.i574.8.sso.i.i574.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i600.i = load i64, ptr %sso.i.i574.i.8.sroa_idx, align 8
  %ss0.i.i601.i = insertvalue %ArchxStr poison, i64 %sso.i.i574.i.0.sso.i.i574.i.0.sso.i.i574.i.0.sso.i.i574.0.sso.i.i574.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i599.i, 0
  %ss1.i.i602.i = insertvalue %ArchxStr %ss0.i.i601.i, i64 %sso.i.i574.i.8.sso.i.i574.i.8.sso.i.i574.i.8.sso.i.i574.8.sso.i.i574.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i600.i, 1
  br label %archx_str_from_slice.exit.i.i

alloc_heap.i.i584.i:                              ; preds = %chk_sso.i.i582.i
  %hp.i.i585.i = tail call noalias align 16 ptr @malloc(i64 %nlen.i.i)
  %hnull.i.i586.i = icmp eq ptr %hp.i.i585.i, null
  br i1 %hnull.i.i586.i, label %oom.i.i597.i, label %copy_long.i.i587.i

copy_long.i.i587.i:                               ; preds = %alloc_heap.i.i584.i
  %hp_i.i.i588.i = ptrtoint ptr %hp.i.i585.i to i64
  %htagged.i.i589.i = or disjoint i64 %hp_i.i.i588.i, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i585.i, ptr nonnull readonly align 1 %lp_c.i.i.le, i64 %nlen.i.i, i1 false)
  %pref32.i.i590.i = load i32, ptr %hp.i.i585.i, align 16
  %pref64.i.i591.i = zext i32 %pref32.i.i590.i to i64
  %pref_sh.i.i592.i = shl nuw i64 %pref64.i.i591.i, 32
  %w0_out.i.i593.i = or disjoint i64 %pref_sh.i.i592.i, %nlen.i.i
  %ls0.i.i594.i = insertvalue %ArchxStr poison, i64 %w0_out.i.i593.i, 0
  %ls1.i.i595.i = insertvalue %ArchxStr %ls0.i.i594.i, i64 %htagged.i.i589.i, 1
  br label %archx_str_from_slice.exit.i.i

archx_str_from_slice.exit.i.i:                    ; preds = %copy_long.i.i587.i, %pack_sso.i.i598.i, %build.i580.i
  %common.ret.op.i.i596.i = phi %ArchxStr [ %ss1.i.i602.i, %pack_sso.i.i598.i ], [ %ls1.i.i595.i, %copy_long.i.i587.i ], [ zeroinitializer, %build.i580.i ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i574.i)
  br label %archx_str_strip.exit.i

archx_str_strip.exit.i:                           ; preds = %trim_l_ws.i.i, %trim_r.backedge.i.i, %archx_str_from_slice.exit.i.i, %trim_r.preheader.i.i, %trim_l_pre.i.i
  %common.ret.op.i579.i = phi %ArchxStr [ %common.ret.op.i.i596.i, %archx_str_from_slice.exit.i.i ], [ zeroinitializer, %trim_r.preheader.i.i ], [ zeroinitializer, %trim_l_pre.i.i ], [ zeroinitializer, %trim_r.backedge.i.i ], [ zeroinitializer, %trim_l_ws.i.i ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %tmp.i.i)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %tmp.i604.i)
  call void @llvm.lifetime.start.p0(i64 64, ptr nonnull %sbuf.i.i)
  %w0.i605.i = extractvalue %ArchxStr %common.ret.op.i579.i, 0
  %w1.i606.i = extractvalue %ArchxStr %common.ret.op.i579.i, 1
  %len.i607.i = and i64 %w0.i605.i, 4294967295
  %z.i.i = icmp eq i64 %len.i607.i, 0
  br i1 %z.i.i, label %archx_str_case.exit.i, label %mat.i.i

mat.i.i:                                          ; preds = %archx_str_strip.exit.i
  %short.i608.i = icmp samesign ult i64 %len.i607.i, 13
  br i1 %short.i608.i, label %alloc_dst.thread.i.i, label %alloc_dst.i.i

alloc_dst.thread.i.i:                             ; preds = %mat.i.i
  %p4.i636.i = lshr i64 %w0.i605.i, 32
  %p4_32.i637.i = trunc nuw i64 %p4.i636.i to i32
  store i32 %p4_32.i637.i, ptr %tmp.i604.i, align 4
  store i64 %w1.i606.i, ptr %t4.i638.i, align 4
  br label %iter.check

alloc_dst.i.i:                                    ; preds = %mat.i.i
  %raw.i609.i = and i64 %w1.i606.i, -4
  %lp.i610.i = inttoptr i64 %raw.i609.i to ptr
  %fits.i.i = icmp samesign ugt i64 %len.i607.i, 64
  br i1 %fits.i.i, label %use_heap.i.i, label %iter.check

use_heap.i.i:                                     ; preds = %alloc_dst.i.i
  %hp.i634.i = tail call noalias ptr @malloc(i64 %len.i607.i)
  %hn.i.i = icmp eq ptr %hp.i634.i, null
  br i1 %hn.i.i, label %oom.i635.i, label %iter.check

oom.i635.i:                                       ; preds = %use_heap.i.i
  tail call fastcc void @archx_oom_fail()
  unreachable

iter.check:                                       ; preds = %use_heap.i.i, %alloc_dst.i.i, %alloc_dst.thread.i.i
  %fits4.i.i = phi i1 [ true, %use_heap.i.i ], [ false, %alloc_dst.i.i ], [ false, %alloc_dst.thread.i.i ]
  %src3.i.i = phi ptr [ %lp.i610.i, %use_heap.i.i ], [ %lp.i610.i, %alloc_dst.i.i ], [ %tmp.i604.i, %alloc_dst.thread.i.i ]
  %dst.i.i = phi ptr [ %hp.i634.i, %use_heap.i.i ], [ %sbuf.i.i, %alloc_dst.i.i ], [ %sbuf.i.i, %alloc_dst.thread.i.i ]
  %min.iters.check = icmp samesign ult i64 %len.i607.i, 8
  br i1 %min.iters.check, label %loop.i.i.preheader, label %vector.main.loop.iter.check

vector.main.loop.iter.check:                      ; preds = %iter.check
  %min.iters.check2032 = icmp samesign ult i64 %len.i607.i, 32
  br i1 %min.iters.check2032, label %vec.epilog.ph, label %vector.ph2033

vector.ph2033:                                    ; preds = %vector.main.loop.iter.check
  %n.vec = and i64 %w0.i605.i, 4294967264
  br label %vector.body2034

vector.body2034:                                  ; preds = %vector.body2034, %vector.ph2033
  %index2035 = phi i64 [ 0, %vector.ph2033 ], [ %index.next2038, %vector.body2034 ]
  %33 = getelementptr inbounds nuw i8, ptr %src3.i.i, i64 %index2035
  %34 = getelementptr inbounds nuw i8, ptr %33, i64 16
  %wide.load2036 = load <16 x i8>, ptr %33, align 1
  %wide.load2037 = load <16 x i8>, ptr %34, align 1
  %35 = add <16 x i8> %wide.load2036, splat (i8 -65)
  %36 = add <16 x i8> %wide.load2037, splat (i8 -65)
  %37 = icmp ult <16 x i8> %35, splat (i8 26)
  %38 = icmp ult <16 x i8> %36, splat (i8 26)
  %39 = add <16 x i8> %wide.load2036, splat (i8 32)
  %40 = add <16 x i8> %wide.load2037, splat (i8 32)
  %41 = select <16 x i1> %37, <16 x i8> %39, <16 x i8> %wide.load2036
  %42 = select <16 x i1> %38, <16 x i8> %40, <16 x i8> %wide.load2037
  %43 = getelementptr inbounds nuw i8, ptr %dst.i.i, i64 %index2035
  %44 = getelementptr inbounds nuw i8, ptr %43, i64 16
  store <16 x i8> %41, ptr %43, align 1
  store <16 x i8> %42, ptr %44, align 1
  %index.next2038 = add nuw i64 %index2035, 32
  %45 = icmp eq i64 %index.next2038, %n.vec
  br i1 %45, label %middle.block2039, label %vector.body2034, !llvm.loop !8

middle.block2039:                                 ; preds = %vector.body2034
  %cmp.n = icmp eq i64 %len.i607.i, %n.vec
  br i1 %cmp.n, label %chk_big.i.i612.i, label %vec.epilog.iter.check

vec.epilog.iter.check:                            ; preds = %middle.block2039
  %n.vec.remaining = and i64 %w0.i605.i, 24
  %min.epilog.iters.check = icmp eq i64 %n.vec.remaining, 0
  br i1 %min.epilog.iters.check, label %loop.i.i.preheader, label %vec.epilog.ph

vec.epilog.ph:                                    ; preds = %vec.epilog.iter.check, %vector.main.loop.iter.check
  %vec.epilog.resume.val = phi i64 [ %n.vec, %vec.epilog.iter.check ], [ 0, %vector.main.loop.iter.check ]
  %n.vec2041 = and i64 %w0.i605.i, 4294967288
  br label %vec.epilog.vector.body

vec.epilog.vector.body:                           ; preds = %vec.epilog.vector.body, %vec.epilog.ph
  %index2042 = phi i64 [ %vec.epilog.resume.val, %vec.epilog.ph ], [ %index.next2044, %vec.epilog.vector.body ]
  %46 = getelementptr inbounds nuw i8, ptr %src3.i.i, i64 %index2042
  %wide.load2043 = load <8 x i8>, ptr %46, align 1
  %47 = add <8 x i8> %wide.load2043, splat (i8 -65)
  %48 = icmp ult <8 x i8> %47, splat (i8 26)
  %49 = add <8 x i8> %wide.load2043, splat (i8 32)
  %50 = select <8 x i1> %48, <8 x i8> %49, <8 x i8> %wide.load2043
  %51 = getelementptr inbounds nuw i8, ptr %dst.i.i, i64 %index2042
  store <8 x i8> %50, ptr %51, align 1
  %index.next2044 = add nuw i64 %index2042, 8
  %52 = icmp eq i64 %index.next2044, %n.vec2041
  br i1 %52, label %vec.epilog.middle.block, label %vec.epilog.vector.body, !llvm.loop !9

vec.epilog.middle.block:                          ; preds = %vec.epilog.vector.body
  %cmp.n2045 = icmp eq i64 %len.i607.i, %n.vec2041
  br i1 %cmp.n2045, label %chk_big.i.i612.i, label %loop.i.i.preheader

loop.i.i.preheader:                               ; preds = %vec.epilog.iter.check, %vec.epilog.middle.block, %iter.check
  %i.i.i.ph = phi i64 [ 0, %iter.check ], [ %n.vec, %vec.epilog.iter.check ], [ %n.vec2041, %vec.epilog.middle.block ]
  br label %loop.i.i

loop.i.i:                                         ; preds = %loop.i.i.preheader, %loop.i.i
  %i.i.i = phi i64 [ %inext.i.i, %loop.i.i ], [ %i.i.i.ph, %loop.i.i.preheader ]
  %sp.i.i = getelementptr inbounds nuw i8, ptr %src3.i.i, i64 %i.i.i
  %c.i.i = load i8, ptr %sp.i.i, align 1
  %hi_s.i.i = add i8 %c.i.i, -65
  %is_hi.i.i = icmp ult i8 %hi_s.i.i, 26
  %lo_c.i.i = add i8 %c.i.i, 32
  %c2.i.i = select i1 %is_hi.i.i, i8 %lo_c.i.i, i8 %c.i.i
  %dp.i.i = getelementptr inbounds nuw i8, ptr %dst.i.i, i64 %i.i.i
  store i8 %c2.i.i, ptr %dp.i.i, align 1
  %inext.i.i = add nuw nsw i64 %i.i.i, 1
  %exitcond.not.i611.i = icmp eq i64 %inext.i.i, %len.i607.i
  br i1 %exitcond.not.i611.i, label %chk_big.i.i612.i, label %loop.i.i, !llvm.loop !10

chk_big.i.i612.i:                                 ; preds = %loop.i.i, %vec.epilog.middle.block, %middle.block2039
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i603.i)
  %big.i.i613.i = icmp samesign ugt i64 %len.i607.i, 2147483647
  br i1 %big.i.i613.i, label %oom.i.i629.i, label %chk_sso.i.i614.i

oom.i.i629.i:                                     ; preds = %alloc_heap.i.i615.i, %chk_big.i.i612.i
  tail call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i614.i:                                 ; preds = %chk_big.i.i612.i
  br i1 %short.i608.i, label %pack_sso.i.i630.i, label %alloc_heap.i.i615.i

pack_sso.i.i630.i:                                ; preds = %chk_sso.i.i614.i
  %len32.i.i631.i = trunc i64 %w0.i605.i to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i603.i, i8 0, i64 16, i1 false)
  store i32 %len32.i.i631.i, ptr %sso.i.i603.i, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i603.i.4.sroa_idx, ptr nonnull readonly align 1 %dst.i.i, i64 %len.i607.i, i1 false)
  %sso.i.i603.i.0.sso.i.i603.i.0.sso.i.i603.i.0.sso.i.i603.0.sso.i.i603.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i632.i = load i64, ptr %sso.i.i603.i, align 8
  %sso.i.i603.i.8.sso.i.i603.i.8.sso.i.i603.i.8.sso.i.i603.8.sso.i.i603.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i633.i = load i64, ptr %sso.i.i603.i.8.sroa_idx, align 8
  br label %archx_str_from_slice.exit.i625.i

alloc_heap.i.i615.i:                              ; preds = %chk_sso.i.i614.i
  %hp.i.i616.i = tail call noalias align 16 ptr @malloc(i64 %len.i607.i)
  %hnull.i.i617.i = icmp eq ptr %hp.i.i616.i, null
  br i1 %hnull.i.i617.i, label %oom.i.i629.i, label %copy_long.i.i618.i

copy_long.i.i618.i:                               ; preds = %alloc_heap.i.i615.i
  %hp_i.i.i619.i = ptrtoint ptr %hp.i.i616.i to i64
  %htagged.i.i620.i = or disjoint i64 %hp_i.i.i619.i, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i616.i, ptr nonnull readonly align 1 %dst.i.i, i64 %len.i607.i, i1 false)
  %pref32.i.i621.i = load i32, ptr %hp.i.i616.i, align 16
  %pref64.i.i622.i = zext i32 %pref32.i.i621.i to i64
  %pref_sh.i.i623.i = shl nuw i64 %pref64.i.i622.i, 32
  %w0_out.i.i624.i = or disjoint i64 %pref_sh.i.i623.i, %len.i607.i
  br label %archx_str_from_slice.exit.i625.i

archx_str_from_slice.exit.i625.i:                 ; preds = %copy_long.i.i618.i, %pack_sso.i.i630.i
  %sso.i.0.sso.0.sso.0.sso.0.sw0.i.pn.i.i = phi i64 [ %sso.i.i603.i.0.sso.i.i603.i.0.sso.i.i603.i.0.sso.i.i603.0.sso.i.i603.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i632.i, %pack_sso.i.i630.i ], [ %w0_out.i.i624.i, %copy_long.i.i618.i ]
  %sso.i.8.sso.8.sso.8.sso.8.sw1.i.pn.i.i = phi i64 [ %sso.i.i603.i.8.sso.i.i603.i.8.sso.i.i603.i.8.sso.i.i603.8.sso.i.i603.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i633.i, %pack_sso.i.i630.i ], [ %htagged.i.i620.i, %copy_long.i.i618.i ]
  %ss0.i.pn.i.i = insertvalue %ArchxStr poison, i64 %sso.i.0.sso.0.sso.0.sso.0.sw0.i.pn.i.i, 0
  %common.ret.op.i.i626.i = insertvalue %ArchxStr %ss0.i.pn.i.i, i64 %sso.i.8.sso.8.sso.8.sso.8.sw1.i.pn.i.i, 1
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i603.i)
  br i1 %fits4.i.i, label %do_free.i628.i, label %archx_str_case.exit.i

do_free.i628.i:                                   ; preds = %archx_str_from_slice.exit.i625.i
  call void @free(ptr nonnull %dst.i.i)
  br label %archx_str_case.exit.i

archx_str_case.exit.i:                            ; preds = %do_free.i628.i, %archx_str_from_slice.exit.i625.i, %archx_str_strip.exit.i
  %common.ret.op.i627.i = phi %ArchxStr [ zeroinitializer, %archx_str_strip.exit.i ], [ %common.ret.op.i.i626.i, %do_free.i628.i ], [ %common.ret.op.i.i626.i, %archx_str_from_slice.exit.i625.i ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %tmp.i604.i)
  call void @llvm.lifetime.end.p0(i64 64, ptr nonnull %sbuf.i.i)
  %t82.i = icmp slt i64 %var.vocab.4.sroa.17.0868.i, 0
  %t84.i1139 = tail call i64 @llvm.abs.i64(i64 %var.vocab.4.sroa.17.0868.i, i1 true)
  %t85.not.i = icmp samesign ult i64 %var.vocab.4.sroa.0.0867.i, %t84.i1139
  br i1 %t85.not.i, label %push.store.26.i, label %push.calc.28.i

push.calc.28.i:                                   ; preds = %archx_str_case.exit.i
  %t87.i = icmp eq i64 %var.vocab.4.sroa.17.0868.i, 0
  %t88.i = shl nuw i64 %t84.i1139, 1
  %53 = tail call i64 @llvm.smin.i64(i64 %t88.i, i64 140737488355328)
  %t91.i = select i1 %t87.i, i64 4, i64 %53
  %54 = add i64 %t91.i, -576460752303423488
  %t94.i = icmp ult i64 %54, -1152921504606846976
  br i1 %t94.i, label %mul.oom.29.i, label %mul.ok.30.i

mul.oom.29.i:                                     ; preds = %push.calc.28.i
  tail call fastcc void @archx_oom_fail()
  unreachable

mul.ok.30.i:                                      ; preds = %push.calc.28.i
  %t93.i1140 = shl nsw i64 %t91.i, 4
  %t96.i = tail call i64 @llvm.umax.i64(i64 %t93.i1140, i64 1)
  br i1 %t82.i, label %mul.ok.34.i, label %push.grow.from_heap.32.i

mul.ok.34.i:                                      ; preds = %mul.ok.30.i
  %t102.i = tail call noalias align 16 ptr @malloc(i64 %t96.i)
  %t103.i = icmp eq ptr %t102.i, null
  br i1 %t103.i, label %alloc.oom.36.i, label %push.reg.copy.37.i

alloc.oom.36.i:                                   ; preds = %mul.ok.34.i
  tail call fastcc void @archx_oom_fail()
  unreachable

push.reg.copy.37.i:                               ; preds = %mul.ok.34.i
  %t98.i = shl nuw nsw i64 %var.vocab.4.sroa.0.0867.i, 4
  tail call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(1) %t102.i, ptr noundef nonnull align 8 dereferenceable(1) %var.vocab.4.sroa.34.0869.i, i64 %t98.i, i1 false)
  br label %push.store.26.i

push.grow.from_heap.32.i:                         ; preds = %mul.ok.30.i
  %t108.i = tail call align 16 ptr @realloc(ptr %var.vocab.4.sroa.34.0869.i, i64 %t96.i)
  %t109.i = icmp eq ptr %t108.i, null
  br i1 %t109.i, label %realloc.oom.40.i, label %push.store.26.i

realloc.oom.40.i:                                 ; preds = %push.grow.from_heap.32.i
  tail call fastcc void @archx_oom_fail()
  unreachable

push.store.26.i:                                  ; preds = %push.grow.from_heap.32.i, %push.reg.copy.37.i, %archx_str_case.exit.i
  %var.vocab.4.sroa.17.2.i = phi i64 [ %var.vocab.4.sroa.17.0868.i, %archx_str_case.exit.i ], [ %t91.i, %push.reg.copy.37.i ], [ %t91.i, %push.grow.from_heap.32.i ]
  %var.vocab.4.sroa.34.2.i = phi ptr [ %var.vocab.4.sroa.34.0869.i, %archx_str_case.exit.i ], [ %t102.i, %push.reg.copy.37.i ], [ %t108.i, %push.grow.from_heap.32.i ]
  %t115.i1141 = getelementptr inbounds nuw %ArchxStr, ptr %var.vocab.4.sroa.34.2.i, i64 %var.vocab.4.sroa.0.0867.i
  %t77.elt.i = extractvalue %ArchxStr %common.ret.op.i627.i, 0
  store i64 %t77.elt.i, ptr %t115.i1141, align 8
  %t115.repack65.i = getelementptr inbounds nuw i8, ptr %t115.i1141, i64 8
  %t77.elt66.i = extractvalue %ArchxStr %common.ret.op.i627.i, 1
  store i64 %t77.elt66.i, ptr %t115.repack65.i, align 8
  %long.i93.i = icmp samesign ult i64 %len.i607.i, 13
  %tag.i96.i = and i64 %w1.i606.i, 1
  %owned.not.i97.i = icmp eq i64 %tag.i96.i, 0
  %or.cond782.i = select i1 %long.i93.i, i1 true, i1 %owned.not.i97.i
  br i1 %or.cond782.i, label %archx_str_drop.exit101.i, label %do_free.i98.i

do_free.i98.i:                                    ; preds = %push.store.26.i
  %raw.i99.i = and i64 %w1.i606.i, -2
  %ptr.i100.i = inttoptr i64 %raw.i99.i to ptr
  tail call void @free(ptr %ptr.i100.i)
  br label %archx_str_drop.exit101.i

archx_str_drop.exit101.i:                         ; preds = %do_free.i98.i, %push.store.26.i
  %tag.i107.i = and i64 %w1.i576.i, 1
  %owned.not.i108.i = icmp eq i64 %tag.i107.i, 0
  %or.cond783.i = select i1 %short.i.i, i1 true, i1 %owned.not.i108.i
  br i1 %or.cond783.i, label %for.step.2.i, label %for.step.2.sink.split.i

for.step.2.sink.split.i:                          ; preds = %archx_str_drop.exit101.i, %push.store.10.i
  %w1.i576.sink.i = phi i64 [ %bw1.i.i, %push.store.10.i ], [ %w1.i576.i, %archx_str_drop.exit101.i ]
  %var.vocab.4.sroa.17.3.ph.i = phi i64 [ %var.vocab.4.sroa.17.1.i, %push.store.10.i ], [ %var.vocab.4.sroa.17.2.i, %archx_str_drop.exit101.i ]
  %var.vocab.4.sroa.34.3.ph.i = phi ptr [ %var.vocab.4.sroa.34.1.i, %push.store.10.i ], [ %var.vocab.4.sroa.34.2.i, %archx_str_drop.exit101.i ]
  %raw.i110.i = and i64 %w1.i576.sink.i, -2
  %ptr.i111.i = inttoptr i64 %raw.i110.i to ptr
  tail call void @free(ptr %ptr.i111.i)
  br label %for.step.2.i

for.step.2.i:                                     ; preds = %for.step.2.sink.split.i, %archx_str_drop.exit101.i, %push.store.10.i
  %var.vocab.4.sroa.17.3.i = phi i64 [ %var.vocab.4.sroa.17.1.i, %push.store.10.i ], [ %var.vocab.4.sroa.17.2.i, %archx_str_drop.exit101.i ], [ %var.vocab.4.sroa.17.3.ph.i, %for.step.2.sink.split.i ]
  %var.vocab.4.sroa.34.3.i = phi ptr [ %var.vocab.4.sroa.34.1.i, %push.store.10.i ], [ %var.vocab.4.sroa.34.2.i, %archx_str_drop.exit101.i ], [ %var.vocab.4.sroa.34.3.ph.i, %for.step.2.sink.split.i ]
  %var.vocab.4.sroa.0.3.i = add nuw nsw i64 %var.vocab.4.sroa.0.0867.i, 1
  %exitcond.not.i1142 = icmp eq i64 %var.vocab.4.sroa.0.3.i, 512
  br i1 %exitcond.not.i1142, label %overflow.ok.42.i, label %mod.ok.5.i

overflow.ok.42.i:                                 ; preds = %for.step.2.i
  %buf.i639.i = tail call noalias dereferenceable_or_null(20) ptr @malloc(i64 20)
  %bnull.i.i = icmp eq ptr %buf.i639.i, null
  br i1 %bnull.i.i, label %oom.i651.i, label %sloop.preheader.i.i

sloop.preheader.i.i:                              ; preds = %overflow.ok.42.i
  store <16 x i8> <i8 110, i8 111, i8 104, i8 116, i8 121, i8 112, i8 95, i8 115, i8 109, i8 101, i8 116, i8 115, i8 121, i8 115, i8 95, i8 120>, ptr %buf.i639.i, align 1
  %dp.16.i.i = getelementptr inbounds nuw i8, ptr %buf.i639.i, i64 16
  store <4 x i8> <i8 104, i8 99, i8 114, i8 97>, ptr %dp.16.i.i, align 1
  %hp.i.i640.i = tail call noalias align 16 dereferenceable_or_null(20) ptr @malloc(i64 20)
  %hnull.i.i641.i = icmp eq ptr %hp.i.i640.i, null
  br i1 %hnull.i.i641.i, label %oom.i.i650.i, label %archx_str_slice.exit.i

oom.i651.i:                                       ; preds = %overflow.ok.42.i
  tail call fastcc void @archx_oom_fail()
  unreachable

oom.i.i650.i:                                     ; preds = %sloop.preheader.i.i
  tail call fastcc void @archx_oom_fail()
  unreachable

archx_str_slice.exit.i:                           ; preds = %sloop.preheader.i.i
  tail call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(20) %hp.i.i640.i, ptr noundef nonnull readonly align 1 dereferenceable(20) %buf.i639.i, i64 20, i1 false)
  %pref32.i.i644.i = load i32, ptr %hp.i.i640.i, align 16
  tail call void @free(ptr nonnull %buf.i639.i)
  br label %for.body.44.i

for.body.44.i:                                    ; preds = %archx_region_rewind_root.exit.i, %archx_str_slice.exit.i
  %var.checksum.129.0903.i = phi i64 [ 0, %archx_str_slice.exit.i ], [ %var.checksum.129.3.lcssa968.i, %archx_region_rewind_root.exit.i ]
  %for.r.133.0902.i = phi i64 [ 0, %archx_str_slice.exit.i ], [ %t352.i, %archx_region_rewind_root.exit.i ]
  %cur.i.i.i = load ptr, ptr %func.region.i, align 8
  %end.i.i.i = load ptr, ptr %.fca.1.gep.i, align 8
  %cur_i.i.i.i = ptrtoint ptr %cur.i.i.i to i64
  %end_i.i.i.i = ptrtoint ptr %end.i.i.i to i64
  %rem.i.i.i = sub i64 %end_i.i.i.i, %cur_i.i.i.i
  %fits.not.i.i.i = icmp slt i64 %rem.i.i.i, 64
  br i1 %fits.not.i.i.i, label %fallback.i.i.i, label %fast.i.i.i

fast.i.i.i:                                       ; preds = %for.body.44.i
  %next.i.i.i = getelementptr inbounds nuw i8, ptr %cur.i.i.i, i64 64
  store ptr %next.i.i.i, ptr %func.region.i, align 8
  br label %archx_dict_new.exit.i

fallback.i.i.i:                                   ; preds = %for.body.44.i
  %res.i.i.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %func.region.i, i64 64)
  %.pre.i.i = ptrtoint ptr %res.i.i.i to i64
  %cur.i.i654.pre.i = load ptr, ptr %func.region.i, align 8
  %end.i.i655.pre.i = load ptr, ptr %.fca.1.gep.i, align 8
  %.pre.i = ptrtoint ptr %end.i.i655.pre.i to i64
  br label %archx_dict_new.exit.i

archx_dict_new.exit.i:                            ; preds = %fallback.i.i.i, %fast.i.i.i
  %end_i.i.i657.pre-phi.i = phi i64 [ %end_i.i.i.i, %fast.i.i.i ], [ %.pre.i, %fallback.i.i.i ]
  %cur.i.i654.i = phi ptr [ %next.i.i.i, %fast.i.i.i ], [ %cur.i.i654.pre.i, %fallback.i.i.i ]
  %rpi.pre-phi.i.i = phi i64 [ %cur_i.i.i.i, %fast.i.i.i ], [ %.pre.i.i, %fallback.i.i.i ]
  %common.ret.op.i.i652.i = phi ptr [ %cur.i.i.i, %fast.i.i.i ], [ %res.i.i.i, %fallback.i.i.i ]
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 16 dereferenceable(64) %common.ret.op.i.i652.i, i8 0, i64 64, i1 false)
  %r_reg_gep.i.i = getelementptr inbounds nuw i8, ptr %common.ret.op.i.i652.i, i64 24
  store ptr %func.region.i, ptr %r_reg_gep.i.i, align 8
  %r_meta_gep.i.i = getelementptr inbounds nuw i8, ptr %common.ret.op.i.i652.i, i64 56
  store i64 34359742465, ptr %r_meta_gep.i.i, align 8
  %cur_i.i.i656.i = ptrtoint ptr %cur.i.i654.i to i64
  %rem.i.i658.i = sub i64 %end_i.i.i657.pre-phi.i, %cur_i.i.i656.i
  %fits.not.i.i659.i = icmp slt i64 %rem.i.i658.i, 64
  br i1 %fits.not.i.i659.i, label %fallback.i.i667.i, label %fast.i.i660.i

fast.i.i660.i:                                    ; preds = %archx_dict_new.exit.i
  %next.i.i661.i = getelementptr inbounds nuw i8, ptr %cur.i.i654.i, i64 64
  store ptr %next.i.i661.i, ptr %func.region.i, align 8
  br label %for.fast.cond.47.preheader.i

fallback.i.i667.i:                                ; preds = %archx_dict_new.exit.i
  %res.i.i668.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %func.region.i, i64 64)
  %.pre.i669.i = ptrtoint ptr %res.i.i668.i to i64
  br label %for.fast.cond.47.preheader.i

for.fast.cond.47.preheader.i:                     ; preds = %fallback.i.i667.i, %fast.i.i660.i
  %rpi.pre-phi.i662.i = phi i64 [ %cur_i.i.i656.i, %fast.i.i660.i ], [ %.pre.i669.i, %fallback.i.i667.i ]
  %common.ret.op.i.i663.i = phi ptr [ %cur.i.i654.i, %fast.i.i660.i ], [ %res.i.i668.i, %fallback.i.i667.i ]
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 16 dereferenceable(64) %common.ret.op.i.i663.i, i8 0, i64 64, i1 false)
  %r_reg_gep.i664.i = getelementptr inbounds nuw i8, ptr %common.ret.op.i.i663.i, i64 24
  store ptr %func.region.i, ptr %r_reg_gep.i664.i, align 8
  %r_meta_gep.i665.i = getelementptr inbounds nuw i8, ptr %common.ret.op.i.i663.i, i64 56
  store i64 2048, ptr %r_meta_gep.i665.i, align 8
  %t157.i = and i64 %rpi.pre-phi.i.i, -4
  %t158.i = inttoptr i64 %t157.i to ptr
  %t159.i = getelementptr inbounds nuw i8, ptr %t158.i, i64 48
  %ctrl_p.i = getelementptr inbounds nuw i8, ptr %t158.i, i64 32
  %is_z.i.i = icmp eq i64 %t157.i, 0
  %mask_p.i.i = getelementptr inbounds nuw i8, ptr %t158.i, i64 16
  %keys_p.i.i = getelementptr inbounds nuw i8, ptr %t158.i, i64 40
  %used_p.i = getelementptr inbounds nuw i8, ptr %t158.i, i64 8
  br label %for.fast.body.48.i

for.fast.body.48.i:                               ; preds = %archx_dict_upsert_str.exit, %for.fast.cond.47.preheader.i
  %for.i.141.0871.i = phi i64 [ 0, %for.fast.cond.47.preheader.i ], [ %t163.i, %archx_dict_upsert_str.exit ]
  %t152.i = getelementptr inbounds nuw %ArchxStr, ptr %var.vocab.4.sroa.34.3.i, i64 %for.i.141.0871.i
  %t153.unpack.i = load i64, ptr %t152.i, align 8
  %t153.elt62.i = getelementptr inbounds nuw i8, ptr %t152.i, i64 8
  %t153.unpack63.i = load i64, ptr %t153.elt62.i, align 8
  %len.i.i1815 = and i64 %t153.unpack.i, 4294967295
  %short.i.i1816 = icmp samesign ult i64 %len.i.i1815, 13
  br i1 %short.i.i1816, label %sso_hash.i.i, label %long_hash.i.i

sso_hash.i.i:                                     ; preds = %for.fast.body.48.i
  %p0_raw.i.i = lshr i64 %t153.unpack.i, 32
  %le4.i.i = icmp samesign ult i64 %len.i.i1815, 5
  br i1 %le4.i.i, label %sso_le4.i.i, label %sso_gt4.i.i

sso_le4.i.i:                                      ; preds = %sso_hash.i.i
  %sh0.i.i = shl nuw nsw i64 %len.i.i1815, 3
  %notmask1.i.i = shl nsw i64 -1, %sh0.i.i
  %m0.i.i = xor i64 %notmask1.i.i, -1
  %p0_4.i.i = and i64 %p0_raw.i.i, %m0.i.i
  br label %sso_mix.i.i

sso_gt4.i.i:                                      ; preds = %sso_hash.i.i
  %eq12.i.i = icmp eq i64 %len.i.i1815, 12
  br i1 %eq12.i.i, label %sso_mix.i.i, label %sso_mid.i.i

sso_mid.i.i:                                      ; preds = %sso_gt4.i.i
  %rem.i.i = shl nuw nsw i64 %len.i.i1815, 3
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
  %55 = xor i64 %len.i.i1815, %s1.i10.i.i
  %x1.i11.i.i = xor i64 %55, %ax.i.i
  br label %archx_hash_str.exit.i

long_hash.i.i:                                    ; preds = %for.fast.body.48.i
  %raw.i.i = and i64 %t153.unpack63.i, -4
  %ptr.i.i = inttoptr i64 %raw.i.i to ptr
  %seed.i.i = mul i64 %len.i.i1815, -7046029254386353131
  %56 = add nsw i64 %len.i.i1815, -8
  %57 = icmp ult i64 %56, 8
  br i1 %57, label %l_tail_cond.i.preheader.i.unr-lcssa, label %long_hash.i.i.new

long_hash.i.i.new:                                ; preds = %long_hash.i.i
  %58 = lshr i64 %56, 3
  %59 = add nuw nsw i64 %58, 1
  %unroll_iter = and i64 %59, 4611686018427387902
  br label %l_body.i.i

l_tail_cond.i.preheader.i.unr-lcssa:              ; preds = %l_body.i.i, %long_hash.i.i
  %acc_next.i.i.lcssa.ph = phi i64 [ poison, %long_hash.i.i ], [ %acc_next.i.i.1, %l_body.i.i ]
  %idx_next.i.i.lcssa.ph = phi i64 [ poison, %long_hash.i.i ], [ %idx_next.i.i.1, %l_body.i.i ]
  %acc.i16.i.unr = phi i64 [ %seed.i.i, %long_hash.i.i ], [ %acc_next.i.i.1, %l_body.i.i ]
  %idx.i15.i.unr = phi i64 [ 0, %long_hash.i.i ], [ %idx_next.i.i.1, %l_body.i.i ]
  %60 = and i64 %56, 8
  %lcmp.mod.not.not = icmp eq i64 %60, 0
  br i1 %lcmp.mod.not.not, label %l_body.i.i.epil, label %l_tail_cond.i.preheader.i

l_body.i.i.epil:                                  ; preds = %l_tail_cond.i.preheader.i.unr-lcssa
  %lp.i.i1818.epil = getelementptr inbounds nuw i8, ptr %ptr.i.i, i64 %idx.i15.i.unr
  %lane.i.i.epil = load i64, ptr %lp.i.i1818.epil, align 4
  %lm.i.i.epil = mul i64 %lane.i.i.epil, -4417276706812531889
  %lx.i.i.epil = xor i64 %lm.i.i.epil, %acc.i16.i.unr
  %s1.i2.i.i.epil = lshr i64 %lx.i.i.epil, 30
  %x1.i3.i.i.epil = xor i64 %s1.i2.i.i.epil, %lx.i.i.epil
  %m1.i4.i.i.epil = mul i64 %x1.i3.i.i.epil, -4658895280553007687
  %s2.i5.i.i.epil = lshr i64 %m1.i4.i.i.epil, 27
  %x2.i6.i.i.epil = xor i64 %s2.i5.i.i.epil, %m1.i4.i.i.epil
  %m2.i7.i.i.epil = mul i64 %x2.i6.i.i.epil, -7723592293110705685
  %s3.i8.i.i.epil = lshr i64 %m2.i7.i.i.epil, 31
  %x3.i9.i.i.epil = xor i64 %s3.i8.i.i.epil, %m2.i7.i.i.epil
  %acc_next.i.i.epil = add i64 %x3.i9.i.i.epil, %idx.i15.i.unr
  %idx_next.i.i.epil = add nuw nsw i64 %idx.i15.i.unr, 8
  br label %l_tail_cond.i.preheader.i

l_tail_cond.i.preheader.i:                        ; preds = %l_tail_cond.i.preheader.i.unr-lcssa, %l_body.i.i.epil
  %acc_next.i.i.lcssa = phi i64 [ %acc_next.i.i.lcssa.ph, %l_tail_cond.i.preheader.i.unr-lcssa ], [ %acc_next.i.i.epil, %l_body.i.i.epil ]
  %idx_next.i.i.lcssa = phi i64 [ %idx_next.i.i.lcssa.ph, %l_tail_cond.i.preheader.i.unr-lcssa ], [ %idx_next.i.i.epil, %l_body.i.i.epil ]
  %tmore.i17.i = icmp samesign ult i64 %idx_next.i.i.lcssa, %len.i.i1815
  br i1 %tmore.i17.i, label %l_tail_body.i.i.preheader, label %l_done.i.i

l_tail_body.i.i.preheader:                        ; preds = %l_tail_cond.i.preheader.i
  %61 = sub i64 %t153.unpack.i, %idx_next.i.i.lcssa
  %xtraiter2111 = and i64 %61, 3
  %lcmp.mod2112.not = icmp eq i64 %xtraiter2111, 0
  br i1 %lcmp.mod2112.not, label %l_tail_body.i.i.prol.loopexit, label %l_tail_body.i.i.prol

l_tail_body.i.i.prol:                             ; preds = %l_tail_body.i.i.preheader, %l_tail_body.i.i.prol
  %tacc.i19.i.prol = phi i64 [ %tacc_next.i.i.prol, %l_tail_body.i.i.prol ], [ %acc_next.i.i.lcssa, %l_tail_body.i.i.preheader ]
  %ti.i18.i.prol = phi i64 [ %ti_next.i.i.prol, %l_tail_body.i.i.prol ], [ %idx_next.i.i.lcssa, %l_tail_body.i.i.preheader ]
  %prol.iter = phi i64 [ %prol.iter.next, %l_tail_body.i.i.prol ], [ 0, %l_tail_body.i.i.preheader ]
  %tp.i.i.prol = getelementptr inbounds nuw i8, ptr %ptr.i.i, i64 %ti.i18.i.prol
  %tb.i.i.prol = load i8, ptr %tp.i.i.prol, align 1
  %tz.i.i.prol = zext i8 %tb.i.i.prol to i64
  %tx.i.i.prol = xor i64 %tacc.i19.i.prol, %tz.i.i.prol
  %tacc_next.i.i.prol = mul i64 %tx.i.i.prol, 1099511628211
  %ti_next.i.i.prol = add nuw nsw i64 %ti.i18.i.prol, 1
  %prol.iter.next = add i64 %prol.iter, 1
  %prol.iter.cmp.not = icmp eq i64 %prol.iter.next, %xtraiter2111
  br i1 %prol.iter.cmp.not, label %l_tail_body.i.i.prol.loopexit, label %l_tail_body.i.i.prol, !llvm.loop !11

l_tail_body.i.i.prol.loopexit:                    ; preds = %l_tail_body.i.i.prol, %l_tail_body.i.i.preheader
  %tacc.i19.i.unr = phi i64 [ %acc_next.i.i.lcssa, %l_tail_body.i.i.preheader ], [ %tacc_next.i.i.prol, %l_tail_body.i.i.prol ]
  %ti.i18.i.unr = phi i64 [ %idx_next.i.i.lcssa, %l_tail_body.i.i.preheader ], [ %ti_next.i.i.prol, %l_tail_body.i.i.prol ]
  %tacc_next.i.i.lcssa.unr = phi i64 [ poison, %l_tail_body.i.i.preheader ], [ %tacc_next.i.i.prol, %l_tail_body.i.i.prol ]
  %62 = sub i64 %idx_next.i.i.lcssa, %len.i.i1815
  %63 = icmp ugt i64 %62, -4
  br i1 %63, label %l_done.i.i, label %l_tail_body.i.i.preheader.new

l_tail_body.i.i.preheader.new:                    ; preds = %l_tail_body.i.i.prol.loopexit
  %invariant.gep = getelementptr i8, ptr %ptr.i.i, i64 1
  %invariant.gep2142 = getelementptr i8, ptr %ptr.i.i, i64 2
  %invariant.gep2144 = getelementptr i8, ptr %ptr.i.i, i64 3
  br label %l_tail_body.i.i

l_body.i.i:                                       ; preds = %l_body.i.i, %long_hash.i.i.new
  %acc.i16.i = phi i64 [ %seed.i.i, %long_hash.i.i.new ], [ %acc_next.i.i.1, %l_body.i.i ]
  %idx.i15.i = phi i64 [ 0, %long_hash.i.i.new ], [ %idx_next.i.i.1, %l_body.i.i ]
  %niter = phi i64 [ 0, %long_hash.i.i.new ], [ %niter.next.1, %l_body.i.i ]
  %lp.i.i1818 = getelementptr inbounds nuw i8, ptr %ptr.i.i, i64 %idx.i15.i
  %lane.i.i = load i64, ptr %lp.i.i1818, align 4
  %lm.i.i = mul i64 %lane.i.i, -4417276706812531889
  %lx.i.i = xor i64 %lm.i.i, %acc.i16.i
  %s1.i2.i.i = lshr i64 %lx.i.i, 30
  %x1.i3.i.i = xor i64 %s1.i2.i.i, %lx.i.i
  %m1.i4.i.i = mul i64 %x1.i3.i.i, -4658895280553007687
  %s2.i5.i.i = lshr i64 %m1.i4.i.i, 27
  %x2.i6.i.i = xor i64 %s2.i5.i.i, %m1.i4.i.i
  %m2.i7.i.i = mul i64 %x2.i6.i.i, -7723592293110705685
  %s3.i8.i.i = lshr i64 %m2.i7.i.i, 31
  %x3.i9.i.i = xor i64 %s3.i8.i.i, %m2.i7.i.i
  %acc_next.i.i = add i64 %x3.i9.i.i, %idx.i15.i
  %idx_next.i.i = or disjoint i64 %idx.i15.i, 8
  %lp.i.i1818.1 = getelementptr inbounds nuw i8, ptr %ptr.i.i, i64 %idx_next.i.i
  %lane.i.i.1 = load i64, ptr %lp.i.i1818.1, align 4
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
  %idx_next.i.i.1 = add nuw nsw i64 %idx.i15.i, 16
  %niter.next.1 = add i64 %niter, 2
  %niter.ncmp.1.not = icmp eq i64 %niter.next.1, %unroll_iter
  br i1 %niter.ncmp.1.not, label %l_tail_cond.i.preheader.i.unr-lcssa, label %l_body.i.i

l_tail_body.i.i:                                  ; preds = %l_tail_body.i.i, %l_tail_body.i.i.preheader.new
  %tacc.i19.i = phi i64 [ %tacc.i19.i.unr, %l_tail_body.i.i.preheader.new ], [ %tacc_next.i.i.3, %l_tail_body.i.i ]
  %ti.i18.i = phi i64 [ %ti.i18.i.unr, %l_tail_body.i.i.preheader.new ], [ %ti_next.i.i.3, %l_tail_body.i.i ]
  %tp.i.i = getelementptr inbounds nuw i8, ptr %ptr.i.i, i64 %ti.i18.i
  %tb.i.i = load i8, ptr %tp.i.i, align 1
  %tz.i.i = zext i8 %tb.i.i to i64
  %tx.i.i = xor i64 %tacc.i19.i, %tz.i.i
  %tacc_next.i.i = mul i64 %tx.i.i, 1099511628211
  %gep = getelementptr i8, ptr %invariant.gep, i64 %ti.i18.i
  %tb.i.i.1 = load i8, ptr %gep, align 1
  %tz.i.i.1 = zext i8 %tb.i.i.1 to i64
  %tx.i.i.1 = xor i64 %tacc_next.i.i, %tz.i.i.1
  %tacc_next.i.i.1 = mul i64 %tx.i.i.1, 1099511628211
  %gep2143 = getelementptr i8, ptr %invariant.gep2142, i64 %ti.i18.i
  %tb.i.i.2 = load i8, ptr %gep2143, align 1
  %tz.i.i.2 = zext i8 %tb.i.i.2 to i64
  %tx.i.i.2 = xor i64 %tacc_next.i.i.1, %tz.i.i.2
  %tacc_next.i.i.2 = mul i64 %tx.i.i.2, 1099511628211
  %gep2145 = getelementptr i8, ptr %invariant.gep2144, i64 %ti.i18.i
  %tb.i.i.3 = load i8, ptr %gep2145, align 1
  %tz.i.i.3 = zext i8 %tb.i.i.3 to i64
  %tx.i.i.3 = xor i64 %tacc_next.i.i.2, %tz.i.i.3
  %tacc_next.i.i.3 = mul i64 %tx.i.i.3, 1099511628211
  %ti_next.i.i.3 = add nuw nsw i64 %ti.i18.i, 4
  %tmore.i.i.3 = icmp samesign ult i64 %ti_next.i.i.3, %len.i.i1815
  br i1 %tmore.i.i.3, label %l_tail_body.i.i, label %l_done.i.i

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
  %mask.i.i1820 = load i64, ptr %mask_p.i.i, align 8
  %keys.i.i1821 = load ptr, ptr %keys_p.i.i, align 8
  %64 = getelementptr i8, ptr %ctrl0.i, i64 %mask.i.i1820
  %idx_base.i.i = getelementptr i8, ptr %64, i64 17
  %h2_64.i.i = lshr i64 %m2.i15.i.i, 57
  %h2.i.i = trunc nuw nsw i64 %h2_64.i.i to i8
  %h2_ins.i.i = insertelement <16 x i8> poison, i8 %h2.i.i, i64 0
  %h2_vec.i.i = shufflevector <16 x i8> %h2_ins.i.i, <16 x i8> poison, <16 x i32> zeroinitializer
  %bp_i.i.i.i = and i64 %t153.unpack63.i, -4
  %bp.i.i.i = inttoptr i64 %bp_i.i.i.i to ptr
  %bp4.i.i.i = getelementptr inbounds nuw i8, ptr %bp.i.i.i, i64 4
  %rem.i.i.i1822 = add nsw i64 %len.i.i1815, -4
  br label %probe.i.i

probe.i.i:                                        ; preds = %next_grp.i.i, %do_probe.i.i
  %h.pn.i.i = phi i64 [ %x3.i17.i.i, %do_probe.i.i ], [ %padd.i.i1847, %next_grp.i.i ]
  %step.i.i = phi i64 [ 0, %do_probe.i.i ], [ %step_next.i.i1846, %next_grp.i.i ]
  %avail.i.i = phi i64 [ -1, %do_probe.i.i ], [ %avail_cur.i.i, %next_grp.i.i ]
  %pos.i.i1823 = and i64 %h.pn.i.i, %mask.i.i1820
  %gp.i.i1824 = getelementptr inbounds i8, ptr %ctrl0.i, i64 %pos.i.i1823
  %grp.i.i1825 = load <16 x i8>, ptr %gp.i.i1824, align 1
  %mcmp.i.i = icmp eq <16 x i8> %grp.i.i1825, %h2_vec.i.i
  %mbits.i.i = bitcast <16 x i1> %mcmp.i.i to i16
  %has_m.not.i20.i = icmp eq i16 %mbits.i.i, 0
  br i1 %has_m.not.i20.i, label %chk_empty.i.i, label %chk_key.i.preheader.i

chk_key.i.preheader.i:                            ; preds = %probe.i.i
  %mmask0.i.i = zext i16 %mbits.i.i to i32
  br label %chk_key.i.i

chk_key.i.i:                                      ; preds = %mbit_cont.i.i, %chk_key.i.preheader.i
  %mmask.i21.i = phi i32 [ %mmask_next.i.i, %mbit_cont.i.i ], [ %mmask0.i.i, %chk_key.i.preheader.i ]
  %tz.i6.i = call range(i32 0, 33) i32 @llvm.cttz.i32(i32 %mmask.i21.i, i1 true)
  %tz64.i.i1826 = zext nneg i32 %tz.i6.i to i64
  %s_add.i.i1827 = add i64 %pos.i.i1823, %tz64.i.i1826
  %slot.i.i1828 = and i64 %s_add.i.i1827, %mask.i.i1820
  %ip.i.i1829 = getelementptr inbounds i32, ptr %idx_base.i.i, i64 %slot.i.i1828
  %didx32.i.i = load i32, ptr %ip.i.i1829, align 4
  %didx.i.i = zext i32 %didx32.i.i to i64
  %kp.i.i1830 = getelementptr inbounds nuw %ArchxStr, ptr %keys.i.i1821, i64 %didx.i.i
  %cand_k.unpack.i.i = load i64, ptr %kp.i.i1830, align 8
  %cand_k.elt1.i.i = getelementptr inbounds nuw i8, ptr %kp.i.i1830, i64 8
  %cand_k.unpack2.i.i = load i64, ptr %cand_k.elt1.i.i, align 8
  %w0_eq.i.i.i = icmp eq i64 %cand_k.unpack.i.i, %t153.unpack.i
  br i1 %w0_eq.i.i.i, label %chk_len.i.i.i, label %mbit_cont.i.i

chk_len.i.i.i:                                    ; preds = %chk_key.i.i
  br i1 %short.i.i1816, label %cmp_short.i.i.i, label %cmp_long.i.i.i

cmp_short.i.i.i:                                  ; preds = %chk_len.i.i.i
  %eq_s.i.i.i = icmp eq i64 %cand_k.unpack2.i.i, %t153.unpack63.i
  br i1 %eq_s.i.i.i, label %found.i.i, label %mbit_cont.i.i

cmp_long.i.i.i:                                   ; preds = %chk_len.i.i.i
  %ap_i.i.i.i = and i64 %cand_k.unpack2.i.i, -4
  %same_ptr.i.i.i = icmp eq i64 %ap_i.i.i.i, %bp_i.i.i.i
  br i1 %same_ptr.i.i.i, label %found.i.i, label %archx_str_eq.exit.i.i

archx_str_eq.exit.i.i:                            ; preds = %cmp_long.i.i.i
  %ap.i.i.i = inttoptr i64 %ap_i.i.i.i to ptr
  %ap4.i.i.i = getelementptr inbounds nuw i8, ptr %ap.i.i.i, i64 4
  %bcmp.i.i.i = call i32 @bcmp(ptr nonnull %ap4.i.i.i, ptr nonnull %bp4.i.i.i, i64 %rem.i.i.i1822)
  %eq_m.i.i.i = icmp eq i32 %bcmp.i.i.i, 0
  br i1 %eq_m.i.i.i, label %found.i.i, label %mbit_cont.i.i

mbit_cont.i.i:                                    ; preds = %archx_str_eq.exit.i.i, %cmp_short.i.i.i, %chk_key.i.i
  %mm1.i.i = add nsw i32 %mmask.i21.i, -1
  %mmask_next.i.i = and i32 %mm1.i.i, %mmask.i21.i
  %has_m.not.i.i = icmp eq i32 %mmask_next.i.i, 0
  br i1 %has_m.not.i.i, label %chk_empty.i.i, label %chk_key.i.i

chk_empty.i.i:                                    ; preds = %mbit_cont.i.i, %probe.i.i
  %need_a.i.i = icmp slt i64 %avail.i.i, 0
  br i1 %need_a.i.i, label %find_a.i.i, label %after_a.i.i

find_a.i.i:                                       ; preds = %chk_empty.i.i
  %acmp.i.i = icmp slt <16 x i8> %grp.i.i1825, zeroinitializer
  %abits16.i.i = bitcast <16 x i1> %acmp.i.i to i16
  %has_a0.not.i.i = icmp eq i16 %abits16.i.i, 0
  br i1 %has_a0.not.i.i, label %after_a.i.i, label %set_a.i.i

set_a.i.i:                                        ; preds = %find_a.i.i
  %65 = call range(i16 0, 17) i16 @llvm.cttz.i16(i16 %abits16.i.i, i1 true)
  %atz64.i.i = zext nneg i16 %65 to i64
  %as_add.i.i = add i64 %pos.i.i1823, %atz64.i.i
  %aslot.i.i = and i64 %as_add.i.i, %mask.i.i1820
  br label %after_a.i.i

after_a.i.i:                                      ; preds = %set_a.i.i, %find_a.i.i, %chk_empty.i.i
  %avail_cur.i.i = phi i64 [ %avail.i.i, %chk_empty.i.i ], [ -1, %find_a.i.i ], [ %aslot.i.i, %set_a.i.i ]
  %ecmp.i.i = icmp eq <16 x i8> %grp.i.i1825, splat (i8 -128)
  %ebits.i.i = bitcast <16 x i1> %ecmp.i.i to i16
  %has_e.not.i.i = icmp eq i16 %ebits.i.i, 0
  br i1 %has_e.not.i.i, label %next_grp.i.i, label %not_found_avail.i.i

next_grp.i.i:                                     ; preds = %after_a.i.i
  %step_next.i.i1846 = add i64 %step.i.i, 16
  %padd.i.i1847 = add i64 %step_next.i.i1846, %pos.i.i1823
  br label %probe.i.i

found.i.i:                                        ; preds = %archx_str_eq.exit.i.i, %cmp_long.i.i.i, %cmp_short.i.i.i
  %f0.i.i = insertvalue { i64, i64 } poison, i64 %didx.i.i, 0
  %f1.i.i = insertvalue { i64, i64 } %f0.i.i, i64 %slot.i.i1828, 1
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
  %66 = getelementptr i8, ptr %ctrl0.i, i64 %mask0.i
  br label %iput_commit.i

probe_insert_init.i:                              ; preds = %chk_cap.i, %archx_hash_str.exit.i
  call fastcc void @archx_dict_grow(ptr nonnull %t158.i)
  %ctrl.i = load ptr, ptr %ctrl_p.i, align 8
  %mask.i = load i64, ptr %mask_p.i.i, align 8
  %keys.i = load ptr, ptr %keys_p.i.i, align 8
  %scap.i = add i64 %mask.i, 1
  %67 = getelementptr i8, ptr %ctrl.i, i64 %mask.i
  %pos22.i = and i64 %mask.i, %x3.i17.i.i
  %gp23.i = getelementptr inbounds i8, ptr %ctrl.i, i64 %pos22.i
  %grp24.i = load <16 x i8>, ptr %gp23.i, align 1
  %avail_cmp25.i = icmp slt <16 x i8> %grp24.i, zeroinitializer
  %abits26.i = bitcast <16 x i1> %avail_cmp25.i to i16
  %has_a.not27.i = icmp eq i16 %abits26.i, 0
  br i1 %has_a.not27.i, label %inext.i, label %iput.i

inext.i:                                          ; preds = %probe_insert_init.i, %inext.i
  %pos29.i = phi i64 [ %pos.i, %inext.i ], [ %pos22.i, %probe_insert_init.i ]
  %step28.i = phi i64 [ %step_next.i, %inext.i ], [ 0, %probe_insert_init.i ]
  %step_next.i = add i64 %step28.i, 16
  %padd.i = add i64 %step_next.i, %pos29.i
  %pos.i = and i64 %padd.i, %mask.i
  %gp.i = getelementptr inbounds i8, ptr %ctrl.i, i64 %pos.i
  %grp.i = load <16 x i8>, ptr %gp.i, align 1
  %avail_cmp.i = icmp slt <16 x i8> %grp.i, zeroinitializer
  %abits.i = bitcast <16 x i1> %avail_cmp.i to i16
  %has_a.not.i = icmp eq i16 %abits.i, 0
  br i1 %has_a.not.i, label %inext.i, label %iput.i

iput.i:                                           ; preds = %inext.i, %probe_insert_init.i
  %pos.lcssa.i = phi i64 [ %pos22.i, %probe_insert_init.i ], [ %pos.i, %inext.i ]
  %abits.lcssa.i = phi i16 [ %abits26.i, %probe_insert_init.i ], [ %abits.i, %inext.i ]
  %68 = call range(i16 0, 17) i16 @llvm.cttz.i16(i16 %abits.lcssa.i, i1 true)
  %tz64.i = zext nneg i16 %68 to i64
  %s_add.i = add i64 %pos.lcssa.i, %tz64.i
  %slot_g.i = and i64 %s_add.i, %mask.i
  %u_cur.pre.i = load i64, ptr %used_p.i, align 8
  br label %iput_commit.i

iput_commit.i:                                    ; preds = %iput.i, %fast_insert_prep.i
  %u_cur.i = phi i64 [ %used0.i, %fast_insert_prep.i ], [ %u_cur.pre.i, %iput.i ]
  %slot.i = phi i64 [ %avail_slot.i, %fast_insert_prep.i ], [ %slot_g.i, %iput.i ]
  %ctrl_c.i = phi ptr [ %ctrl0.i, %fast_insert_prep.i ], [ %ctrl.i, %iput.i ]
  %scap_c.i = phi i64 [ %scap0.i, %fast_insert_prep.i ], [ %scap.i, %iput.i ]
  %.pn.i = phi ptr [ %66, %fast_insert_prep.i ], [ %67, %iput.i ]
  %keys_c.i = phi ptr [ %keys_f.i, %fast_insert_prep.i ], [ %keys.i, %iput.i ]
  %h2_c.in.i = lshr i64 %m2.i15.i.i, 57
  %h2_c.i = trunc nuw nsw i64 %h2_c.in.i to i8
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
  %69 = getelementptr i8, ptr %ctrl_c.i, i64 %scap_c.i
  %mp.i.i = getelementptr i8, ptr %69, i64 %slot.i
  store i8 %h2_c.i, ptr %mp.i.i, align 1
  br label %archx_dict_set_ctrl.exit.i

archx_dict_set_ctrl.exit.i:                       ; preds = %do_mir.i.i, %iput_commit.i
  %d_idx.i = load i64, ptr %t158.i, align 8
  %d_new.i = add i64 %d_idx.i, 1
  store i64 %d_new.i, ptr %t158.i, align 8
  %ip.i = getelementptr inbounds i32, ptr %idx_base_c.i, i64 %slot.i
  %d_idx32.i = trunc i64 %d_idx.i to i32
  store i32 %d_idx32.i, ptr %ip.i, align 4
  %tag.i.i1831 = and i64 %t153.unpack63.i, 3
  %owned.not.i.i1832 = icmp eq i64 %tag.i.i1831, 0
  %or.cond.i1833 = select i1 %short.i.i1816, i1 true, i1 %owned.not.i.i1832
  br i1 %or.cond.i1833, label %archx_str_clone.exit.i1843, label %dup_heap.i.i1834

dup_heap.i.i1834:                                 ; preds = %archx_dict_set_ctrl.exit.i
  %dst.i.i1835 = call noalias align 16 ptr @malloc(i64 %len.i.i1815)
  %isnull.i.i1836 = icmp eq ptr %dst.i.i1835, null
  br i1 %isnull.i.i1836, label %oom.i.i1845, label %copy.i.i1837

oom.i.i1845:                                      ; preds = %dup_heap.i.i1834
  call fastcc void @archx_oom_fail()
  unreachable

copy.i.i1837:                                     ; preds = %dup_heap.i.i1834
  %src_i.i.i1838 = and i64 %t153.unpack63.i, -4
  %src.i.i1839 = inttoptr i64 %src_i.i.i1838 to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i.i1835, ptr nonnull align 4 %src.i.i1839, i64 %len.i.i1815, i1 false)
  %dst_i.i.i1840 = ptrtoint ptr %dst.i.i1835 to i64
  %tagged.i.i1841 = or disjoint i64 %dst_i.i.i1840, 1
  br label %archx_str_clone.exit.i1843

archx_str_clone.exit.i1843:                       ; preds = %copy.i.i1837, %archx_dict_set_ctrl.exit.i
  %stored_k.elt2.pre-phi.i = phi i64 [ %t153.unpack63.i, %archx_dict_set_ctrl.exit.i ], [ %tagged.i.i1841, %copy.i.i1837 ]
  %kp.i = getelementptr inbounds %ArchxStr, ptr %keys_c.i, i64 %d_idx.i
  store i64 %t153.unpack.i, ptr %kp.i, align 8
  %kp.repack1.i = getelementptr inbounds nuw i8, ptr %kp.i, i64 8
  store i64 %stored_k.elt2.pre-phi.i, ptr %kp.repack1.i, align 8
  br label %archx_dict_upsert_str.exit

archx_dict_upsert_str.exit:                       ; preds = %archx_dict_find_h_str.exit.i, %archx_str_clone.exit.i1843
  %found_idx.pn.i = phi i64 [ %d_idx.i, %archx_str_clone.exit.i1843 ], [ %found_idx.i, %archx_dict_find_h_str.exit.i ]
  %t160.i = load ptr, ptr %t159.i, align 8
  %t161.i = getelementptr inbounds i64, ptr %t160.i, i64 %found_idx.pn.i
  store i64 1, ptr %t161.i, align 8
  %t163.i = add nuw nsw i64 %for.i.141.0871.i, 1
  %exitcond940.not.i = icmp eq i64 %t163.i, 512
  br i1 %exitcond940.not.i, label %for.end.53.i, label %for.fast.body.48.i

for.end.53.i:                                     ; preds = %archx_dict_upsert_str.exit
  %t193.i = mul nuw nsw i64 %for.r.133.0902.i, 19
  %raw.i681.i = and i64 %rpi.pre-phi.i662.i, -4
  %hdr.i.i = inttoptr i64 %raw.i681.i to ptr
  %ctrl_p.i.i = getelementptr inbounds nuw i8, ptr %hdr.i.i, i64 32
  %is_z.i.i.i = icmp eq i64 %raw.i681.i, 0
  %mask_p.i.i.i = getelementptr inbounds nuw i8, ptr %hdr.i.i, i64 16
  %keys_p.i.i.i = getelementptr inbounds nuw i8, ptr %hdr.i.i, i64 40
  %used_p.i.i = getelementptr inbounds nuw i8, ptr %hdr.i.i, i64 8
  br label %idx.ok.68.i

for.cond.81.preheader.i:                          ; preds = %archx_str_drop.exit123.i
  %t267.i = mul nuw nsw i64 %for.r.133.0902.i, 7
  br label %idx.ok.93.i

idx.ok.68.i:                                      ; preds = %archx_str_drop.exit123.i, %for.end.53.i
  %for.step.184.0879.i = phi i64 [ 0, %for.end.53.i ], [ %t256.i, %archx_str_drop.exit123.i ]
  %t189.i = mul nuw nsw i64 %for.step.184.0879.i, 73
  %t196.i = add nuw nsw i64 %t189.i, %t193.i
  %t204.i = and i64 %t196.i, 511
  %t216.i = getelementptr inbounds nuw %ArchxStr, ptr %var.vocab.4.sroa.34.3.i, i64 %t204.i
  %t217.unpack.i = load i64, ptr %t216.i, align 8
  %70 = insertvalue %ArchxStr poison, i64 %t217.unpack.i, 0
  %t217.elt59.i = getelementptr inbounds nuw i8, ptr %t216.i, i64 8
  %t217.unpack60.i = load i64, ptr %t217.elt59.i, align 8
  %t21761.i = insertvalue %ArchxStr %70, i64 %t217.unpack60.i, 1
  %len.i672.i = and i64 %t217.unpack.i, 4294967295
  %long.i673.i = icmp samesign ult i64 %len.i672.i, 13
  %tag.i677.i = and i64 %t217.unpack60.i, 3
  %owned.not.i678.i = icmp eq i64 %tag.i677.i, 0
  %or.cond784.i = select i1 %long.i673.i, i1 true, i1 %owned.not.i678.i
  br i1 %or.cond784.i, label %archx_str_clone.exit.i, label %dup_heap.i.i

dup_heap.i.i:                                     ; preds = %idx.ok.68.i
  %dst.i679.i = call noalias align 16 ptr @malloc(i64 %len.i672.i)
  %isnull.i.i = icmp eq ptr %dst.i679.i, null
  br i1 %isnull.i.i, label %oom.i680.i, label %copy.i.i

oom.i680.i:                                       ; preds = %dup_heap.i.i
  call fastcc void @archx_oom_fail()
  unreachable

copy.i.i:                                         ; preds = %dup_heap.i.i
  %src_i.i.i = and i64 %t217.unpack60.i, -4
  %src.i.i = inttoptr i64 %src_i.i.i to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i679.i, ptr nonnull align 4 %src.i.i, i64 %len.i672.i, i1 false)
  %dst_i.i.i = ptrtoint ptr %dst.i679.i to i64
  %tagged.i.i = or disjoint i64 %dst_i.i.i, 1
  %out.i.i = insertvalue %ArchxStr %t21761.i, i64 %tagged.i.i, 1
  br label %archx_str_clone.exit.i

archx_str_clone.exit.i:                           ; preds = %copy.i.i, %idx.ok.68.i
  %common.ret.op.i674.i = phi %ArchxStr [ %out.i.i, %copy.i.i ], [ %t21761.i, %idx.ok.68.i ]
  %w0.i.i.i.i = extractvalue %ArchxStr %common.ret.op.i674.i, 0
  %w1.i.i.i.i = extractvalue %ArchxStr %common.ret.op.i674.i, 1
  %len.i.i.i.i = and i64 %w0.i.i.i.i, 4294967295
  %short.i.i.i.i = icmp samesign ult i64 %len.i.i.i.i, 13
  br i1 %short.i.i.i.i, label %sso_hash.i.i.i.i, label %long_hash.i.i.i.i

sso_hash.i.i.i.i:                                 ; preds = %archx_str_clone.exit.i
  %p0_raw.i.i.i.i = lshr i64 %w0.i.i.i.i, 32
  %le4.i.i.i.i = icmp samesign ult i64 %len.i.i.i.i, 5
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
  %71 = xor i64 %len.i.i.i.i, %s1.i10.i.i.i.i
  %x1.i11.i.i.i.i = xor i64 %71, %ax.i.i.i.i
  br label %archx_hash_str.exit.i.i.i

long_hash.i.i.i.i:                                ; preds = %archx_str_clone.exit.i
  %raw.i.i.i.i = and i64 %w1.i.i.i.i, -4
  %ptr.i.i.i.i = inttoptr i64 %raw.i.i.i.i to ptr
  %seed.i.i.i.i = mul i64 %len.i.i.i.i, -7046029254386353131
  %72 = add nsw i64 %len.i.i.i.i, -8
  %73 = icmp ult i64 %72, 8
  br i1 %73, label %l_tail_cond.i.i.i.preheader.i.unr-lcssa, label %long_hash.i.i.i.i.new

long_hash.i.i.i.i.new:                            ; preds = %long_hash.i.i.i.i
  %74 = lshr i64 %72, 3
  %75 = add nuw nsw i64 %74, 1
  %unroll_iter2117 = and i64 %75, 4611686018427387902
  br label %l_body.i.i.i.i

l_tail_cond.i.i.i.preheader.i.unr-lcssa:          ; preds = %l_body.i.i.i.i, %long_hash.i.i.i.i
  %acc_next.i.i.i.i.lcssa.ph = phi i64 [ poison, %long_hash.i.i.i.i ], [ %acc_next.i.i.i.i.1, %l_body.i.i.i.i ]
  %idx_next.i.i.i.i.lcssa.ph = phi i64 [ poison, %long_hash.i.i.i.i ], [ %idx_next.i.i.i.i.1, %l_body.i.i.i.i ]
  %acc.i.i.i873.i.unr = phi i64 [ %seed.i.i.i.i, %long_hash.i.i.i.i ], [ %acc_next.i.i.i.i.1, %l_body.i.i.i.i ]
  %idx.i.i.i872.i.unr = phi i64 [ 0, %long_hash.i.i.i.i ], [ %idx_next.i.i.i.i.1, %l_body.i.i.i.i ]
  %76 = and i64 %72, 8
  %lcmp.mod2114.not.not = icmp eq i64 %76, 0
  br i1 %lcmp.mod2114.not.not, label %l_body.i.i.i.i.epil, label %l_tail_cond.i.i.i.preheader.i

l_body.i.i.i.i.epil:                              ; preds = %l_tail_cond.i.i.i.preheader.i.unr-lcssa
  %lp.i.i.i.i.epil = getelementptr inbounds nuw i8, ptr %ptr.i.i.i.i, i64 %idx.i.i.i872.i.unr
  %lane.i.i.i.i.epil = load i64, ptr %lp.i.i.i.i.epil, align 4
  %lm.i.i.i.i.epil = mul i64 %lane.i.i.i.i.epil, -4417276706812531889
  %lx.i.i.i.i.epil = xor i64 %lm.i.i.i.i.epil, %acc.i.i.i873.i.unr
  %s1.i2.i.i.i.i.epil = lshr i64 %lx.i.i.i.i.epil, 30
  %x1.i3.i.i.i.i.epil = xor i64 %s1.i2.i.i.i.i.epil, %lx.i.i.i.i.epil
  %m1.i4.i.i.i.i.epil = mul i64 %x1.i3.i.i.i.i.epil, -4658895280553007687
  %s2.i5.i.i.i.i.epil = lshr i64 %m1.i4.i.i.i.i.epil, 27
  %x2.i6.i.i.i.i.epil = xor i64 %s2.i5.i.i.i.i.epil, %m1.i4.i.i.i.i.epil
  %m2.i7.i.i.i.i.epil = mul i64 %x2.i6.i.i.i.i.epil, -7723592293110705685
  %s3.i8.i.i.i.i.epil = lshr i64 %m2.i7.i.i.i.i.epil, 31
  %x3.i9.i.i.i.i.epil = xor i64 %s3.i8.i.i.i.i.epil, %m2.i7.i.i.i.i.epil
  %acc_next.i.i.i.i.epil = add i64 %x3.i9.i.i.i.i.epil, %idx.i.i.i872.i.unr
  %idx_next.i.i.i.i.epil = add nuw nsw i64 %idx.i.i.i872.i.unr, 8
  br label %l_tail_cond.i.i.i.preheader.i

l_tail_cond.i.i.i.preheader.i:                    ; preds = %l_tail_cond.i.i.i.preheader.i.unr-lcssa, %l_body.i.i.i.i.epil
  %acc_next.i.i.i.i.lcssa = phi i64 [ %acc_next.i.i.i.i.lcssa.ph, %l_tail_cond.i.i.i.preheader.i.unr-lcssa ], [ %acc_next.i.i.i.i.epil, %l_body.i.i.i.i.epil ]
  %idx_next.i.i.i.i.lcssa = phi i64 [ %idx_next.i.i.i.i.lcssa.ph, %l_tail_cond.i.i.i.preheader.i.unr-lcssa ], [ %idx_next.i.i.i.i.epil, %l_body.i.i.i.i.epil ]
  %tmore.i.i.i874.i = icmp samesign ult i64 %idx_next.i.i.i.i.lcssa, %len.i.i.i.i
  br i1 %tmore.i.i.i874.i, label %l_tail_body.i.i.i.i.preheader, label %l_done.i.i.i.i

l_tail_body.i.i.i.i.preheader:                    ; preds = %l_tail_cond.i.i.i.preheader.i
  %77 = sub i64 %w0.i.i.i.i, %idx_next.i.i.i.i.lcssa
  %xtraiter2119 = and i64 %77, 3
  %lcmp.mod2120.not = icmp eq i64 %xtraiter2119, 0
  br i1 %lcmp.mod2120.not, label %l_tail_body.i.i.i.i.prol.loopexit, label %l_tail_body.i.i.i.i.prol

l_tail_body.i.i.i.i.prol:                         ; preds = %l_tail_body.i.i.i.i.preheader, %l_tail_body.i.i.i.i.prol
  %tacc.i.i.i876.i.prol = phi i64 [ %tacc_next.i.i.i.i.prol, %l_tail_body.i.i.i.i.prol ], [ %acc_next.i.i.i.i.lcssa, %l_tail_body.i.i.i.i.preheader ]
  %ti.i.i.i875.i.prol = phi i64 [ %ti_next.i.i.i.i.prol, %l_tail_body.i.i.i.i.prol ], [ %idx_next.i.i.i.i.lcssa, %l_tail_body.i.i.i.i.preheader ]
  %prol.iter2121 = phi i64 [ %prol.iter2121.next, %l_tail_body.i.i.i.i.prol ], [ 0, %l_tail_body.i.i.i.i.preheader ]
  %tp.i.i.i.i.prol = getelementptr inbounds nuw i8, ptr %ptr.i.i.i.i, i64 %ti.i.i.i875.i.prol
  %tb.i.i.i.i.prol = load i8, ptr %tp.i.i.i.i.prol, align 1
  %tz.i.i.i.i.prol = zext i8 %tb.i.i.i.i.prol to i64
  %tx.i.i.i.i.prol = xor i64 %tacc.i.i.i876.i.prol, %tz.i.i.i.i.prol
  %tacc_next.i.i.i.i.prol = mul i64 %tx.i.i.i.i.prol, 1099511628211
  %ti_next.i.i.i.i.prol = add nuw nsw i64 %ti.i.i.i875.i.prol, 1
  %prol.iter2121.next = add i64 %prol.iter2121, 1
  %prol.iter2121.cmp.not = icmp eq i64 %prol.iter2121.next, %xtraiter2119
  br i1 %prol.iter2121.cmp.not, label %l_tail_body.i.i.i.i.prol.loopexit, label %l_tail_body.i.i.i.i.prol, !llvm.loop !13

l_tail_body.i.i.i.i.prol.loopexit:                ; preds = %l_tail_body.i.i.i.i.prol, %l_tail_body.i.i.i.i.preheader
  %tacc.i.i.i876.i.unr = phi i64 [ %acc_next.i.i.i.i.lcssa, %l_tail_body.i.i.i.i.preheader ], [ %tacc_next.i.i.i.i.prol, %l_tail_body.i.i.i.i.prol ]
  %ti.i.i.i875.i.unr = phi i64 [ %idx_next.i.i.i.i.lcssa, %l_tail_body.i.i.i.i.preheader ], [ %ti_next.i.i.i.i.prol, %l_tail_body.i.i.i.i.prol ]
  %tacc_next.i.i.i.i.lcssa.unr = phi i64 [ poison, %l_tail_body.i.i.i.i.preheader ], [ %tacc_next.i.i.i.i.prol, %l_tail_body.i.i.i.i.prol ]
  %78 = sub i64 %idx_next.i.i.i.i.lcssa, %len.i.i.i.i
  %79 = icmp ugt i64 %78, -4
  br i1 %79, label %l_done.i.i.i.i, label %l_tail_body.i.i.i.i.preheader.new

l_tail_body.i.i.i.i.preheader.new:                ; preds = %l_tail_body.i.i.i.i.prol.loopexit
  %invariant.gep2146 = getelementptr i8, ptr %ptr.i.i.i.i, i64 1
  %invariant.gep2148 = getelementptr i8, ptr %ptr.i.i.i.i, i64 2
  %invariant.gep2150 = getelementptr i8, ptr %ptr.i.i.i.i, i64 3
  br label %l_tail_body.i.i.i.i

l_body.i.i.i.i:                                   ; preds = %l_body.i.i.i.i, %long_hash.i.i.i.i.new
  %acc.i.i.i873.i = phi i64 [ %seed.i.i.i.i, %long_hash.i.i.i.i.new ], [ %acc_next.i.i.i.i.1, %l_body.i.i.i.i ]
  %idx.i.i.i872.i = phi i64 [ 0, %long_hash.i.i.i.i.new ], [ %idx_next.i.i.i.i.1, %l_body.i.i.i.i ]
  %niter2118 = phi i64 [ 0, %long_hash.i.i.i.i.new ], [ %niter2118.next.1, %l_body.i.i.i.i ]
  %lp.i.i.i.i = getelementptr inbounds nuw i8, ptr %ptr.i.i.i.i, i64 %idx.i.i.i872.i
  %lane.i.i.i.i = load i64, ptr %lp.i.i.i.i, align 4
  %lm.i.i.i.i = mul i64 %lane.i.i.i.i, -4417276706812531889
  %lx.i.i.i.i = xor i64 %lm.i.i.i.i, %acc.i.i.i873.i
  %s1.i2.i.i.i.i = lshr i64 %lx.i.i.i.i, 30
  %x1.i3.i.i.i.i = xor i64 %s1.i2.i.i.i.i, %lx.i.i.i.i
  %m1.i4.i.i.i.i = mul i64 %x1.i3.i.i.i.i, -4658895280553007687
  %s2.i5.i.i.i.i = lshr i64 %m1.i4.i.i.i.i, 27
  %x2.i6.i.i.i.i = xor i64 %s2.i5.i.i.i.i, %m1.i4.i.i.i.i
  %m2.i7.i.i.i.i = mul i64 %x2.i6.i.i.i.i, -7723592293110705685
  %s3.i8.i.i.i.i = lshr i64 %m2.i7.i.i.i.i, 31
  %x3.i9.i.i.i.i = xor i64 %s3.i8.i.i.i.i, %m2.i7.i.i.i.i
  %acc_next.i.i.i.i = add i64 %x3.i9.i.i.i.i, %idx.i.i.i872.i
  %idx_next.i.i.i.i = or disjoint i64 %idx.i.i.i872.i, 8
  %lp.i.i.i.i.1 = getelementptr inbounds nuw i8, ptr %ptr.i.i.i.i, i64 %idx_next.i.i.i.i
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
  %idx_next.i.i.i.i.1 = add nuw nsw i64 %idx.i.i.i872.i, 16
  %niter2118.next.1 = add i64 %niter2118, 2
  %niter2118.ncmp.1.not = icmp eq i64 %niter2118.next.1, %unroll_iter2117
  br i1 %niter2118.ncmp.1.not, label %l_tail_cond.i.i.i.preheader.i.unr-lcssa, label %l_body.i.i.i.i

l_tail_body.i.i.i.i:                              ; preds = %l_tail_body.i.i.i.i, %l_tail_body.i.i.i.i.preheader.new
  %tacc.i.i.i876.i = phi i64 [ %tacc.i.i.i876.i.unr, %l_tail_body.i.i.i.i.preheader.new ], [ %tacc_next.i.i.i.i.3, %l_tail_body.i.i.i.i ]
  %ti.i.i.i875.i = phi i64 [ %ti.i.i.i875.i.unr, %l_tail_body.i.i.i.i.preheader.new ], [ %ti_next.i.i.i.i.3, %l_tail_body.i.i.i.i ]
  %tp.i.i.i.i = getelementptr inbounds nuw i8, ptr %ptr.i.i.i.i, i64 %ti.i.i.i875.i
  %tb.i.i.i.i = load i8, ptr %tp.i.i.i.i, align 1
  %tz.i.i.i.i = zext i8 %tb.i.i.i.i to i64
  %tx.i.i.i.i = xor i64 %tacc.i.i.i876.i, %tz.i.i.i.i
  %tacc_next.i.i.i.i = mul i64 %tx.i.i.i.i, 1099511628211
  %gep2147 = getelementptr i8, ptr %invariant.gep2146, i64 %ti.i.i.i875.i
  %tb.i.i.i.i.1 = load i8, ptr %gep2147, align 1
  %tz.i.i.i.i.1 = zext i8 %tb.i.i.i.i.1 to i64
  %tx.i.i.i.i.1 = xor i64 %tacc_next.i.i.i.i, %tz.i.i.i.i.1
  %tacc_next.i.i.i.i.1 = mul i64 %tx.i.i.i.i.1, 1099511628211
  %gep2149 = getelementptr i8, ptr %invariant.gep2148, i64 %ti.i.i.i875.i
  %tb.i.i.i.i.2 = load i8, ptr %gep2149, align 1
  %tz.i.i.i.i.2 = zext i8 %tb.i.i.i.i.2 to i64
  %tx.i.i.i.i.2 = xor i64 %tacc_next.i.i.i.i.1, %tz.i.i.i.i.2
  %tacc_next.i.i.i.i.2 = mul i64 %tx.i.i.i.i.2, 1099511628211
  %gep2151 = getelementptr i8, ptr %invariant.gep2150, i64 %ti.i.i.i875.i
  %tb.i.i.i.i.3 = load i8, ptr %gep2151, align 1
  %tz.i.i.i.i.3 = zext i8 %tb.i.i.i.i.3 to i64
  %tx.i.i.i.i.3 = xor i64 %tacc_next.i.i.i.i.2, %tz.i.i.i.i.3
  %tacc_next.i.i.i.i.3 = mul i64 %tx.i.i.i.i.3, 1099511628211
  %ti_next.i.i.i.i.3 = add nuw nsw i64 %ti.i.i.i875.i, 4
  %tmore.i.i.i.i.3 = icmp samesign ult i64 %ti_next.i.i.i.i.3, %len.i.i.i.i
  br i1 %tmore.i.i.i.i.3, label %l_tail_body.i.i.i.i, label %l_done.i.i.i.i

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
  br i1 %is_z.i.i, label %dupd.miss.71.i, label %chk_ctrl.i.i.i.i

chk_ctrl.i.i.i.i:                                 ; preds = %archx_hash_str.exit.i.i.i
  %ctrl.i.i.i.i = load ptr, ptr %ctrl_p.i, align 8
  %c_null.i.i.i.i = icmp eq ptr %ctrl.i.i.i.i, null
  br i1 %c_null.i.i.i.i, label %dupd.miss.71.i, label %do_probe.i.i.i.i

do_probe.i.i.i.i:                                 ; preds = %chk_ctrl.i.i.i.i
  %mask.i.i.i.i = load i64, ptr %mask_p.i.i, align 8
  %keys.i.i.i.i = load ptr, ptr %keys_p.i.i, align 8
  %80 = getelementptr i8, ptr %ctrl.i.i.i.i, i64 %mask.i.i.i.i
  %idx_base.i.i.i.i = getelementptr i8, ptr %80, i64 17
  %h2_64.i.i.i.i = lshr i64 %m2.i.i.i.i.i, 57
  %h2.i.i.i.i = trunc nuw nsw i64 %h2_64.i.i.i.i to i8
  %h2_ins.i.i.i.i = insertelement <16 x i8> poison, i8 %h2.i.i.i.i, i64 0
  %h2_vec.i.i.i.i = shufflevector <16 x i8> %h2_ins.i.i.i.i, <16 x i8> poison, <16 x i32> zeroinitializer
  %bp_i.i.i.i.i.i = and i64 %w1.i.i.i.i, -4
  %bp.i.i.i.i.i = inttoptr i64 %bp_i.i.i.i.i.i to ptr
  %bp4.i.i.i.i.i = getelementptr inbounds nuw i8, ptr %bp.i.i.i.i.i, i64 4
  %rem.i.i.i.i.i = add nsw i64 %len.i.i.i.i, -4
  br label %probe.i.i.i.i

probe.i.i.i.i:                                    ; preds = %next_grp.i.i.i.i, %do_probe.i.i.i.i
  %h.pn.i.i.i.i = phi i64 [ %x3.i.i.i.i.i, %do_probe.i.i.i.i ], [ %padd.i.i.i.i, %next_grp.i.i.i.i ]
  %step.i.i.i.i = phi i64 [ 0, %do_probe.i.i.i.i ], [ %step_next.i.i.i.i, %next_grp.i.i.i.i ]
  %avail.i.i.i.i = phi i64 [ -1, %do_probe.i.i.i.i ], [ %avail_cur.i.i.i.i, %next_grp.i.i.i.i ]
  %pos.i.i.i.i = and i64 %h.pn.i.i.i.i, %mask.i.i.i.i
  %gp.i.i.i.i = getelementptr inbounds i8, ptr %ctrl.i.i.i.i, i64 %pos.i.i.i.i
  %grp.i.i.i.i = load <16 x i8>, ptr %gp.i.i.i.i, align 1
  %mcmp.i.i.i.i = icmp eq <16 x i8> %grp.i.i.i.i, %h2_vec.i.i.i.i
  %mbits.i.i.i.i = bitcast <16 x i1> %mcmp.i.i.i.i to i16
  %has_m.not.i.i.i877.i = icmp eq i16 %mbits.i.i.i.i, 0
  br i1 %has_m.not.i.i.i877.i, label %chk_empty.i.i.i.i, label %chk_key.i.i.i.preheader.i

chk_key.i.i.i.preheader.i:                        ; preds = %probe.i.i.i.i
  %mmask0.i.i.i.i = zext i16 %mbits.i.i.i.i to i32
  br label %chk_key.i.i.i.i

chk_key.i.i.i.i:                                  ; preds = %mbit_cont.i.i.i.i, %chk_key.i.i.i.preheader.i
  %mmask.i.i.i878.i = phi i32 [ %mmask_next.i.i.i.i, %mbit_cont.i.i.i.i ], [ %mmask0.i.i.i.i, %chk_key.i.i.i.preheader.i ]
  %tz.i2.i.i.i = call range(i32 0, 33) i32 @llvm.cttz.i32(i32 %mmask.i.i.i878.i, i1 true)
  %tz64.i.i.i.i = zext nneg i32 %tz.i2.i.i.i to i64
  %s_add.i.i.i.i = add i64 %pos.i.i.i.i, %tz64.i.i.i.i
  %slot.i.i.i.i = and i64 %s_add.i.i.i.i, %mask.i.i.i.i
  %ip.i.i.i.i = getelementptr inbounds i32, ptr %idx_base.i.i.i.i, i64 %slot.i.i.i.i
  %didx32.i.i.i.i = load i32, ptr %ip.i.i.i.i, align 4
  %didx.i.i.i.i = zext i32 %didx32.i.i.i.i to i64
  %kp.i.i.i.i = getelementptr inbounds nuw %ArchxStr, ptr %keys.i.i.i.i, i64 %didx.i.i.i.i
  %cand_k.unpack.i.i.i.i = load i64, ptr %kp.i.i.i.i, align 8
  %cand_k.elt1.i.i.i.i = getelementptr inbounds nuw i8, ptr %kp.i.i.i.i, i64 8
  %cand_k.unpack2.i.i.i.i = load i64, ptr %cand_k.elt1.i.i.i.i, align 8
  %w0_eq.i.i.i.i.i = icmp eq i64 %cand_k.unpack.i.i.i.i, %w0.i.i.i.i
  br i1 %w0_eq.i.i.i.i.i, label %chk_len.i.i.i.i.i, label %mbit_cont.i.i.i.i

chk_len.i.i.i.i.i:                                ; preds = %chk_key.i.i.i.i
  br i1 %short.i.i.i.i, label %cmp_short.i.i.i.i.i, label %cmp_long.i.i.i.i.i

cmp_short.i.i.i.i.i:                              ; preds = %chk_len.i.i.i.i.i
  %eq_s.i.i.i.i.i = icmp eq i64 %cand_k.unpack2.i.i.i.i, %w1.i.i.i.i
  br i1 %eq_s.i.i.i.i.i, label %dupd.ok.70.i, label %mbit_cont.i.i.i.i

cmp_long.i.i.i.i.i:                               ; preds = %chk_len.i.i.i.i.i
  %ap_i.i.i.i.i.i = and i64 %cand_k.unpack2.i.i.i.i, -4
  %same_ptr.i.i.i.i.i = icmp eq i64 %ap_i.i.i.i.i.i, %bp_i.i.i.i.i.i
  br i1 %same_ptr.i.i.i.i.i, label %dupd.ok.70.i, label %archx_str_eq.exit.i.i.i.i

archx_str_eq.exit.i.i.i.i:                        ; preds = %cmp_long.i.i.i.i.i
  %ap.i.i.i.i.i = inttoptr i64 %ap_i.i.i.i.i.i to ptr
  %ap4.i.i.i.i.i = getelementptr inbounds nuw i8, ptr %ap.i.i.i.i.i, i64 4
  %bcmp.i.i.i.i.i = call i32 @bcmp(ptr nonnull %ap4.i.i.i.i.i, ptr nonnull %bp4.i.i.i.i.i, i64 %rem.i.i.i.i.i)
  %eq_m.i.i.i.i.i = icmp eq i32 %bcmp.i.i.i.i.i, 0
  br i1 %eq_m.i.i.i.i.i, label %dupd.ok.70.i, label %mbit_cont.i.i.i.i

mbit_cont.i.i.i.i:                                ; preds = %archx_str_eq.exit.i.i.i.i, %cmp_short.i.i.i.i.i, %chk_key.i.i.i.i
  %mm1.i.i.i.i = add nsw i32 %mmask.i.i.i878.i, -1
  %mmask_next.i.i.i.i = and i32 %mm1.i.i.i.i, %mmask.i.i.i878.i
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
  %81 = call range(i16 0, 17) i16 @llvm.cttz.i16(i16 %abits16.i.i.i.i, i1 true)
  %atz64.i.i.i.i = zext nneg i16 %81 to i64
  %as_add.i.i.i.i = add i64 %pos.i.i.i.i, %atz64.i.i.i.i
  %aslot.i.i.i.i = and i64 %as_add.i.i.i.i, %mask.i.i.i.i
  br label %after_a.i.i.i.i

after_a.i.i.i.i:                                  ; preds = %set_a.i.i.i.i, %find_a.i.i.i.i, %chk_empty.i.i.i.i
  %avail_cur.i.i.i.i = phi i64 [ %avail.i.i.i.i, %chk_empty.i.i.i.i ], [ -1, %find_a.i.i.i.i ], [ %aslot.i.i.i.i, %set_a.i.i.i.i ]
  %ecmp.i.i.i.i = icmp eq <16 x i8> %grp.i.i.i.i, splat (i8 -128)
  %ebits.i.i.i.i = bitcast <16 x i1> %ecmp.i.i.i.i to i16
  %has_e.not.i.i.i.i = icmp eq i16 %ebits.i.i.i.i, 0
  br i1 %has_e.not.i.i.i.i, label %next_grp.i.i.i.i, label %dupd.miss.71.i

next_grp.i.i.i.i:                                 ; preds = %after_a.i.i.i.i
  %step_next.i.i.i.i = add i64 %step.i.i.i.i, 16
  %padd.i.i.i.i = add i64 %step_next.i.i.i.i, %pos.i.i.i.i
  br label %probe.i.i.i.i

dupd.miss.71.i:                                   ; preds = %chk_ctrl.i.i.i.i, %archx_hash_str.exit.i.i.i, %after_a.i.i.i.i
  call fastcc void @archx_key_fail()
  unreachable

dupd.ok.70.i:                                     ; preds = %archx_str_eq.exit.i.i.i.i, %cmp_long.i.i.i.i.i, %cmp_short.i.i.i.i.i
  %t227.i = load ptr, ptr %t159.i, align 8
  %t228.i = getelementptr inbounds nuw i64, ptr %t227.i, i64 %didx.i.i.i.i
  %t229.i = load i64, ptr %t228.i, align 8
  %t236.i = urem i64 %for.step.184.0879.i, 5
  %t244.i = add nuw nsw i64 %t236.i, 1
  %t247.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t229.i, i64 %t244.i)
  %t249.i = extractvalue { i64, i1 } %t247.i, 1
  br i1 %t249.i, label %overflow.add.76.i, label %overflow.ok.77.i

overflow.add.76.i:                                ; preds = %dupd.ok.70.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.77.i:                                 ; preds = %dupd.ok.70.i
  %t248.i = extractvalue { i64, i1 } %t247.i, 0
  store i64 %t248.i, ptr %t228.i, align 8
  %t251.i = icmp samesign ult i64 %for.step.184.0879.i, 64
  br i1 %t251.i, label %if.then.78.i, label %if.merge.80.i

if.then.78.i:                                     ; preds = %overflow.ok.77.i
  %m1.i.i.i = mul i64 %t204.i, -4658895280553007687
  %s2.i.i.i = lshr i64 %m1.i.i.i, 27
  %x2.i.i.i = xor i64 %s2.i.i.i, %m1.i.i.i
  %m2.i.i.i = mul i64 %x2.i.i.i, -7723592293110705685
  %s3.i.i.i = lshr i64 %m2.i.i.i, 31
  %x3.i.i.i = xor i64 %s3.i.i.i, %m2.i.i.i
  %ctrl0.i.i = load ptr, ptr %ctrl_p.i.i, align 8
  %uninit.i.i = icmp eq ptr %ctrl0.i.i, null
  br i1 %uninit.i.i, label %probe_insert_init.i.i, label %chk_probe_existing.i.i

chk_probe_existing.i.i:                           ; preds = %if.then.78.i
  br i1 %is_z.i.i.i, label %archx_dict_find_h_i64.exit.i.i, label %do_probe.i.i.i

do_probe.i.i.i:                                   ; preds = %chk_probe_existing.i.i
  %mask.i.i.i = load i64, ptr %mask_p.i.i.i, align 8
  %keys.i.i.i = load ptr, ptr %keys_p.i.i.i, align 8
  %82 = getelementptr i8, ptr %ctrl0.i.i, i64 %mask.i.i.i
  %idx_base.i.i.i = getelementptr i8, ptr %82, i64 17
  %h2_64.i.i.i = lshr i64 %m2.i.i.i, 57
  %h2.i.i.i = trunc nuw nsw i64 %h2_64.i.i.i to i8
  %h2_ins.i.i.i = insertelement <16 x i8> poison, i8 %h2.i.i.i, i64 0
  %h2_vec.i.i.i = shufflevector <16 x i8> %h2_ins.i.i.i, <16 x i8> poison, <16 x i32> zeroinitializer
  br label %probe.i.i.i

probe.i.i.i:                                      ; preds = %next_grp.i.i.i, %do_probe.i.i.i
  %h.pn.i.i.i = phi i64 [ %x3.i.i.i, %do_probe.i.i.i ], [ %padd.i.i.i, %next_grp.i.i.i ]
  %step.i.i.i = phi i64 [ 0, %do_probe.i.i.i ], [ %step_next.i.i.i, %next_grp.i.i.i ]
  %avail.i.i.i = phi i64 [ -1, %do_probe.i.i.i ], [ %avail_cur.i.i.i, %next_grp.i.i.i ]
  %pos.i.i.i = and i64 %h.pn.i.i.i, %mask.i.i.i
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
  %tz.i.i.i = call range(i32 0, 33) i32 @llvm.cttz.i32(i32 %mmask.i4.i.i, i1 true)
  %tz64.i.i.i = zext nneg i32 %tz.i.i.i to i64
  %s_add.i.i.i = add i64 %pos.i.i.i, %tz64.i.i.i
  %slot.i.i.i = and i64 %s_add.i.i.i, %mask.i.i.i
  %ip.i.i.i = getelementptr inbounds i32, ptr %idx_base.i.i.i, i64 %slot.i.i.i
  %didx32.i.i.i = load i32, ptr %ip.i.i.i, align 4
  %didx.i.i.i = zext i32 %didx32.i.i.i to i64
  %kp.i.i.i = getelementptr inbounds nuw i64, ptr %keys.i.i.i, i64 %didx.i.i.i
  %cand_k.i.i.i = load i64, ptr %kp.i.i.i, align 8
  %eq.i.i.i = icmp eq i64 %cand_k.i.i.i, %t204.i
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
  %83 = call range(i16 0, 17) i16 @llvm.cttz.i16(i16 %abits16.i.i.i, i1 true)
  %atz64.i.i.i = zext nneg i16 %83 to i64
  %as_add.i.i.i = add i64 %pos.i.i.i, %atz64.i.i.i
  %aslot.i.i.i = and i64 %as_add.i.i.i, %mask.i.i.i
  br label %after_a.i.i.i

after_a.i.i.i:                                    ; preds = %set_a.i.i.i, %find_a.i.i.i, %chk_empty.i.i.i
  %avail_cur.i.i.i = phi i64 [ %avail.i.i.i, %chk_empty.i.i.i ], [ -1, %find_a.i.i.i ], [ %aslot.i.i.i, %set_a.i.i.i ]
  %ecmp.i.i.i = icmp eq <16 x i8> %grp.i.i.i, splat (i8 -128)
  %ebits.i.i.i = bitcast <16 x i1> %ecmp.i.i.i to i16
  %has_e.not.i.i.i = icmp eq i16 %ebits.i.i.i, 0
  br i1 %has_e.not.i.i.i, label %next_grp.i.i.i, label %not_found_avail.i.i.i

next_grp.i.i.i:                                   ; preds = %after_a.i.i.i
  %step_next.i.i.i = add i64 %step.i.i.i, 16
  %padd.i.i.i = add i64 %step_next.i.i.i, %pos.i.i.i
  br label %probe.i.i.i

found.i.i.i:                                      ; preds = %chk_key.i.i.i
  %f0.i.i.i = insertvalue { i64, i64 } poison, i64 %didx.i.i.i, 0
  %f1.i.i.i = insertvalue { i64, i64 } %f0.i.i.i, i64 %slot.i.i.i, 1
  br label %archx_dict_find_h_i64.exit.i.i

not_found_avail.i.i.i:                            ; preds = %after_a.i.i.i
  %nf1.i.i.i = insertvalue { i64, i64 } { i64 -1, i64 poison }, i64 %avail_cur.i.i.i, 1
  br label %archx_dict_find_h_i64.exit.i.i

archx_dict_find_h_i64.exit.i.i:                   ; preds = %not_found_avail.i.i.i, %found.i.i.i, %chk_probe_existing.i.i
  %common.ret.op.i.i682.i = phi { i64, i64 } [ %f1.i.i.i, %found.i.i.i ], [ %nf1.i.i.i, %not_found_avail.i.i.i ], [ { i64 -1, i64 -1 }, %chk_probe_existing.i.i ]
  %found_idx.i.i = extractvalue { i64, i64 } %common.ret.op.i.i682.i, 0
  %avail_slot.i.i = extractvalue { i64, i64 } %common.ret.op.i.i682.i, 1
  %exists.i.i = icmp sgt i64 %found_idx.i.i, -1
  br i1 %exists.i.i, label %if.merge.80.i, label %chk_cap.i.i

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
  %84 = getelementptr i8, ptr %ctrl0.i.i, i64 %mask0.i.i
  br label %iput_commit.i.i

probe_insert_init.i.i:                            ; preds = %chk_cap.i.i, %if.then.78.i
  call fastcc void @archx_dict_grow(ptr nonnull %hdr.i.i)
  %ctrl.i.i = load ptr, ptr %ctrl_p.i.i, align 8
  %mask.i.i = load i64, ptr %mask_p.i.i.i, align 8
  %keys.i.i = load ptr, ptr %keys_p.i.i.i, align 8
  %scap.i.i = add i64 %mask.i.i, 1
  %85 = getelementptr i8, ptr %ctrl.i.i, i64 %mask.i.i
  %pos5.i.i = and i64 %mask.i.i, %x3.i.i.i
  %gp6.i.i = getelementptr inbounds i8, ptr %ctrl.i.i, i64 %pos5.i.i
  %grp7.i.i = load <16 x i8>, ptr %gp6.i.i, align 1
  %avail_cmp8.i.i = icmp slt <16 x i8> %grp7.i.i, zeroinitializer
  %abits9.i.i = bitcast <16 x i1> %avail_cmp8.i.i to i16
  %has_a.not10.i.i = icmp eq i16 %abits9.i.i, 0
  br i1 %has_a.not10.i.i, label %inext.i684.i, label %iput.i.i

inext.i684.i:                                     ; preds = %probe_insert_init.i.i, %inext.i684.i
  %pos12.i.i = phi i64 [ %pos.i.i, %inext.i684.i ], [ %pos5.i.i, %probe_insert_init.i.i ]
  %step11.i.i = phi i64 [ %step_next.i.i, %inext.i684.i ], [ 0, %probe_insert_init.i.i ]
  %step_next.i.i = add i64 %step11.i.i, 16
  %padd.i.i = add i64 %step_next.i.i, %pos12.i.i
  %pos.i.i = and i64 %padd.i.i, %mask.i.i
  %gp.i.i = getelementptr inbounds i8, ptr %ctrl.i.i, i64 %pos.i.i
  %grp.i.i = load <16 x i8>, ptr %gp.i.i, align 1
  %avail_cmp.i.i = icmp slt <16 x i8> %grp.i.i, zeroinitializer
  %abits.i.i = bitcast <16 x i1> %avail_cmp.i.i to i16
  %has_a.not.i.i = icmp eq i16 %abits.i.i, 0
  br i1 %has_a.not.i.i, label %inext.i684.i, label %iput.i.i

iput.i.i:                                         ; preds = %inext.i684.i, %probe_insert_init.i.i
  %pos.lcssa.i.i = phi i64 [ %pos5.i.i, %probe_insert_init.i.i ], [ %pos.i.i, %inext.i684.i ]
  %abits.lcssa.i.i = phi i16 [ %abits9.i.i, %probe_insert_init.i.i ], [ %abits.i.i, %inext.i684.i ]
  %86 = call range(i16 0, 17) i16 @llvm.cttz.i16(i16 %abits.lcssa.i.i, i1 true)
  %tz64.i.i = zext nneg i16 %86 to i64
  %s_add.i.i = add i64 %pos.lcssa.i.i, %tz64.i.i
  %slot_g.i.i = and i64 %s_add.i.i, %mask.i.i
  %u_cur.pre.i.i = load i64, ptr %used_p.i.i, align 8
  br label %iput_commit.i.i

iput_commit.i.i:                                  ; preds = %iput.i.i, %fast_insert_prep.i.i
  %u_cur.i.i = phi i64 [ %used0.i.i, %fast_insert_prep.i.i ], [ %u_cur.pre.i.i, %iput.i.i ]
  %slot.i.i = phi i64 [ %avail_slot.i.i, %fast_insert_prep.i.i ], [ %slot_g.i.i, %iput.i.i ]
  %ctrl_c.i.i = phi ptr [ %ctrl0.i.i, %fast_insert_prep.i.i ], [ %ctrl.i.i, %iput.i.i ]
  %scap_c.i.i = phi i64 [ %scap0.i.i, %fast_insert_prep.i.i ], [ %scap.i.i, %iput.i.i ]
  %.pn.i.i = phi ptr [ %84, %fast_insert_prep.i.i ], [ %85, %iput.i.i ]
  %keys_c.i.i = phi ptr [ %keys_f.i.i, %fast_insert_prep.i.i ], [ %keys.i.i, %iput.i.i ]
  %h2_c.in.i.i = lshr i64 %m2.i.i.i, 57
  %h2_c.i.i = trunc nuw nsw i64 %h2_c.in.i.i to i8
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
  %87 = getelementptr i8, ptr %ctrl_c.i.i, i64 %scap_c.i.i
  %mp.i.i.i = getelementptr i8, ptr %87, i64 %slot.i.i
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
  store i64 %t204.i, ptr %kp.i.i, align 8
  br label %if.merge.80.i

if.merge.80.i:                                    ; preds = %archx_dict_set_ctrl.exit.i.i, %archx_dict_find_h_i64.exit.i.i, %overflow.ok.77.i
  %tag.i118.i = and i64 %w1.i.i.i.i, 1
  %owned.not.i119.i = icmp eq i64 %tag.i118.i, 0
  %or.cond785.i = select i1 %short.i.i.i.i, i1 true, i1 %owned.not.i119.i
  br i1 %or.cond785.i, label %archx_str_drop.exit123.i, label %do_free.i120.i

do_free.i120.i:                                   ; preds = %if.merge.80.i
  %raw.i121.i = and i64 %w1.i.i.i.i, -2
  %ptr.i122.i = inttoptr i64 %raw.i121.i to ptr
  call void @free(ptr %ptr.i122.i)
  br label %archx_str_drop.exit123.i

archx_str_drop.exit123.i:                         ; preds = %do_free.i120.i, %if.merge.80.i
  %t256.i = add nuw nsw i64 %for.step.184.0879.i, 1
  %exitcond941.not.i = icmp eq i64 %t256.i, 4096
  br i1 %exitcond941.not.i, label %for.cond.81.preheader.i, label %idx.ok.68.i

idx.ok.93.i:                                      ; preds = %archx_str_drop.exit134.i, %for.cond.81.preheader.i
  %for.p.257.0889.i = phi i64 [ 0, %for.cond.81.preheader.i ], [ %t310.i, %archx_str_drop.exit134.i ]
  %var.checksum.129.1888.i = phi i64 [ %var.checksum.129.0903.i, %for.cond.81.preheader.i ], [ %t306.i, %archx_str_drop.exit134.i ]
  %t263.i = mul nuw nsw i64 %for.p.257.0889.i, 131
  %t270.i = add nuw nsw i64 %t263.i, %t267.i
  %t278.i = and i64 %t270.i, 511
  %t289.i = getelementptr inbounds nuw %ArchxStr, ptr %var.vocab.4.sroa.34.3.i, i64 %t278.i
  %t290.unpack.i = load i64, ptr %t289.i, align 8
  %88 = insertvalue %ArchxStr poison, i64 %t290.unpack.i, 0
  %t290.elt56.i = getelementptr inbounds nuw i8, ptr %t289.i, i64 8
  %t290.unpack57.i = load i64, ptr %t290.elt56.i, align 8
  %t29058.i = insertvalue %ArchxStr %88, i64 %t290.unpack57.i, 1
  %len.i686.i = and i64 %t290.unpack.i, 4294967295
  %long.i687.i = icmp samesign ult i64 %len.i686.i, 13
  %tag.i691.i = and i64 %t290.unpack57.i, 3
  %owned.not.i692.i = icmp eq i64 %tag.i691.i, 0
  %or.cond786.i = select i1 %long.i687.i, i1 true, i1 %owned.not.i692.i
  br i1 %or.cond786.i, label %archx_str_clone.exit703.i, label %dup_heap.i693.i

dup_heap.i693.i:                                  ; preds = %idx.ok.93.i
  %dst.i694.i = call noalias align 16 ptr @malloc(i64 %len.i686.i)
  %isnull.i695.i = icmp eq ptr %dst.i694.i, null
  br i1 %isnull.i695.i, label %oom.i702.i, label %copy.i696.i

oom.i702.i:                                       ; preds = %dup_heap.i693.i
  call fastcc void @archx_oom_fail()
  unreachable

copy.i696.i:                                      ; preds = %dup_heap.i693.i
  %src_i.i697.i = and i64 %t290.unpack57.i, -4
  %src.i698.i = inttoptr i64 %src_i.i697.i to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i694.i, ptr nonnull align 4 %src.i698.i, i64 %len.i686.i, i1 false)
  %dst_i.i699.i = ptrtoint ptr %dst.i694.i to i64
  %tagged.i700.i = or disjoint i64 %dst_i.i699.i, 1
  %out.i701.i = insertvalue %ArchxStr %t29058.i, i64 %tagged.i700.i, 1
  br label %archx_str_clone.exit703.i

archx_str_clone.exit703.i:                        ; preds = %copy.i696.i, %idx.ok.93.i
  %common.ret.op.i688.i = phi %ArchxStr [ %out.i701.i, %copy.i696.i ], [ %t29058.i, %idx.ok.93.i ]
  %w0.i.i.i233.i = extractvalue %ArchxStr %common.ret.op.i688.i, 0
  %w1.i.i.i234.i = extractvalue %ArchxStr %common.ret.op.i688.i, 1
  %len.i.i.i235.i = and i64 %w0.i.i.i233.i, 4294967295
  %short.i.i.i236.i = icmp samesign ult i64 %len.i.i.i235.i, 13
  br i1 %short.i.i.i236.i, label %sso_hash.i.i.i376.i, label %long_hash.i.i.i237.i

sso_hash.i.i.i376.i:                              ; preds = %archx_str_clone.exit703.i
  %p0_raw.i.i.i377.i = lshr i64 %w0.i.i.i233.i, 32
  %le4.i.i.i378.i = icmp samesign ult i64 %len.i.i.i235.i, 5
  br i1 %le4.i.i.i378.i, label %sso_le4.i.i.i402.i, label %sso_gt4.i.i.i379.i

sso_le4.i.i.i402.i:                               ; preds = %sso_hash.i.i.i376.i
  %sh0.i.i.i403.i = shl nuw nsw i64 %len.i.i.i235.i, 3
  %notmask1.i.i.i404.i = shl nsw i64 -1, %sh0.i.i.i403.i
  %m0.i.i.i405.i = xor i64 %notmask1.i.i.i404.i, -1
  %p0_4.i.i.i406.i = and i64 %p0_raw.i.i.i377.i, %m0.i.i.i405.i
  br label %sso_mix.i.i.i387.i

sso_gt4.i.i.i379.i:                               ; preds = %sso_hash.i.i.i376.i
  %eq12.i.i.i380.i = icmp eq i64 %len.i.i.i235.i, 12
  br i1 %eq12.i.i.i380.i, label %sso_mix.i.i.i387.i, label %sso_mid.i.i.i381.i

sso_mid.i.i.i381.i:                               ; preds = %sso_gt4.i.i.i379.i
  %rem.i.i.i382.i = shl nuw nsw i64 %len.i.i.i235.i, 3
  %sh1.i.i.i383.i = add nsw i64 %rem.i.i.i382.i, -32
  %notmask.i.i.i384.i = shl nsw i64 -1, %sh1.i.i.i383.i
  %m1.i.i.i385.i = xor i64 %notmask.i.i.i384.i, -1
  %p1_m.i.i.i386.i = and i64 %w1.i.i.i234.i, %m1.i.i.i385.i
  br label %sso_mix.i.i.i387.i

sso_mix.i.i.i387.i:                               ; preds = %sso_mid.i.i.i381.i, %sso_gt4.i.i.i379.i, %sso_le4.i.i.i402.i
  %p0.i.i.i388.i = phi i64 [ %p0_4.i.i.i406.i, %sso_le4.i.i.i402.i ], [ %p0_raw.i.i.i377.i, %sso_mid.i.i.i381.i ], [ %p0_raw.i.i.i377.i, %sso_gt4.i.i.i379.i ]
  %p1.i.i.i389.i = phi i64 [ 0, %sso_le4.i.i.i402.i ], [ %p1_m.i.i.i386.i, %sso_mid.i.i.i381.i ], [ %w1.i.i.i234.i, %sso_gt4.i.i.i379.i ]
  %a0.i.i.i390.i = mul i64 %p0.i.i.i388.i, -7046029254386353131
  %a1.i.i.i391.i = mul i64 %p1.i.i.i389.i, -4417276706812531889
  %ax.i.i.i392.i = xor i64 %a1.i.i.i391.i, %a0.i.i.i390.i
  %s1.i10.i.i.i394.i = lshr i64 %ax.i.i.i392.i, 30
  %89 = xor i64 %len.i.i.i235.i, %s1.i10.i.i.i394.i
  %x1.i11.i.i.i395.i = xor i64 %89, %ax.i.i.i392.i
  br label %archx_hash_str.exit.i.i259.i

long_hash.i.i.i237.i:                             ; preds = %archx_str_clone.exit703.i
  %raw.i.i.i238.i = and i64 %w1.i.i.i234.i, -4
  %ptr.i.i.i239.i = inttoptr i64 %raw.i.i.i238.i to ptr
  %seed.i.i.i240.i = mul i64 %len.i.i.i235.i, -7046029254386353131
  %90 = add nsw i64 %len.i.i.i235.i, -8
  %91 = icmp ult i64 %90, 8
  br i1 %91, label %l_tail_cond.i.i.i246.preheader.i.unr-lcssa, label %long_hash.i.i.i237.i.new

long_hash.i.i.i237.i.new:                         ; preds = %long_hash.i.i.i237.i
  %92 = lshr i64 %90, 3
  %93 = add nuw nsw i64 %92, 1
  %unroll_iter2126 = and i64 %93, 4611686018427387902
  br label %l_body.i.i.i361.i

l_tail_cond.i.i.i246.preheader.i.unr-lcssa:       ; preds = %l_body.i.i.i361.i, %long_hash.i.i.i237.i
  %acc_next.i.i.i374.i.lcssa.ph = phi i64 [ poison, %long_hash.i.i.i237.i ], [ %acc_next.i.i.i374.i.1, %l_body.i.i.i361.i ]
  %idx_next.i.i.i375.i.lcssa.ph = phi i64 [ poison, %long_hash.i.i.i237.i ], [ %idx_next.i.i.i375.i.1, %l_body.i.i.i361.i ]
  %acc.i.i.i243881.i.unr = phi i64 [ %seed.i.i.i240.i, %long_hash.i.i.i237.i ], [ %acc_next.i.i.i374.i.1, %l_body.i.i.i361.i ]
  %idx.i.i.i242880.i.unr = phi i64 [ 0, %long_hash.i.i.i237.i ], [ %idx_next.i.i.i375.i.1, %l_body.i.i.i361.i ]
  %94 = and i64 %90, 8
  %lcmp.mod2123.not.not = icmp eq i64 %94, 0
  br i1 %lcmp.mod2123.not.not, label %l_body.i.i.i361.i.epil, label %l_tail_cond.i.i.i246.preheader.i

l_body.i.i.i361.i.epil:                           ; preds = %l_tail_cond.i.i.i246.preheader.i.unr-lcssa
  %lp.i.i.i362.i.epil = getelementptr inbounds nuw i8, ptr %ptr.i.i.i239.i, i64 %idx.i.i.i242880.i.unr
  %lane.i.i.i363.i.epil = load i64, ptr %lp.i.i.i362.i.epil, align 4
  %lm.i.i.i364.i.epil = mul i64 %lane.i.i.i363.i.epil, -4417276706812531889
  %lx.i.i.i365.i.epil = xor i64 %lm.i.i.i364.i.epil, %acc.i.i.i243881.i.unr
  %s1.i2.i.i.i366.i.epil = lshr i64 %lx.i.i.i365.i.epil, 30
  %x1.i3.i.i.i367.i.epil = xor i64 %s1.i2.i.i.i366.i.epil, %lx.i.i.i365.i.epil
  %m1.i4.i.i.i368.i.epil = mul i64 %x1.i3.i.i.i367.i.epil, -4658895280553007687
  %s2.i5.i.i.i369.i.epil = lshr i64 %m1.i4.i.i.i368.i.epil, 27
  %x2.i6.i.i.i370.i.epil = xor i64 %s2.i5.i.i.i369.i.epil, %m1.i4.i.i.i368.i.epil
  %m2.i7.i.i.i371.i.epil = mul i64 %x2.i6.i.i.i370.i.epil, -7723592293110705685
  %s3.i8.i.i.i372.i.epil = lshr i64 %m2.i7.i.i.i371.i.epil, 31
  %x3.i9.i.i.i373.i.epil = xor i64 %s3.i8.i.i.i372.i.epil, %m2.i7.i.i.i371.i.epil
  %acc_next.i.i.i374.i.epil = add i64 %x3.i9.i.i.i373.i.epil, %idx.i.i.i242880.i.unr
  %idx_next.i.i.i375.i.epil = add nuw nsw i64 %idx.i.i.i242880.i.unr, 8
  br label %l_tail_cond.i.i.i246.preheader.i

l_tail_cond.i.i.i246.preheader.i:                 ; preds = %l_tail_cond.i.i.i246.preheader.i.unr-lcssa, %l_body.i.i.i361.i.epil
  %acc_next.i.i.i374.i.lcssa = phi i64 [ %acc_next.i.i.i374.i.lcssa.ph, %l_tail_cond.i.i.i246.preheader.i.unr-lcssa ], [ %acc_next.i.i.i374.i.epil, %l_body.i.i.i361.i.epil ]
  %idx_next.i.i.i375.i.lcssa = phi i64 [ %idx_next.i.i.i375.i.lcssa.ph, %l_tail_cond.i.i.i246.preheader.i.unr-lcssa ], [ %idx_next.i.i.i375.i.epil, %l_body.i.i.i361.i.epil ]
  %tmore.i.i.i249882.i = icmp samesign ult i64 %idx_next.i.i.i375.i.lcssa, %len.i.i.i235.i
  br i1 %tmore.i.i.i249882.i, label %l_tail_body.i.i.i354.i.preheader, label %l_done.i.i.i250.i

l_tail_body.i.i.i354.i.preheader:                 ; preds = %l_tail_cond.i.i.i246.preheader.i
  %95 = sub i64 %w0.i.i.i233.i, %idx_next.i.i.i375.i.lcssa
  %xtraiter2128 = and i64 %95, 3
  %lcmp.mod2129.not = icmp eq i64 %xtraiter2128, 0
  br i1 %lcmp.mod2129.not, label %l_tail_body.i.i.i354.i.prol.loopexit, label %l_tail_body.i.i.i354.i.prol

l_tail_body.i.i.i354.i.prol:                      ; preds = %l_tail_body.i.i.i354.i.preheader, %l_tail_body.i.i.i354.i.prol
  %tacc.i.i.i248884.i.prol = phi i64 [ %tacc_next.i.i.i359.i.prol, %l_tail_body.i.i.i354.i.prol ], [ %acc_next.i.i.i374.i.lcssa, %l_tail_body.i.i.i354.i.preheader ]
  %ti.i.i.i247883.i.prol = phi i64 [ %ti_next.i.i.i360.i.prol, %l_tail_body.i.i.i354.i.prol ], [ %idx_next.i.i.i375.i.lcssa, %l_tail_body.i.i.i354.i.preheader ]
  %prol.iter2130 = phi i64 [ %prol.iter2130.next, %l_tail_body.i.i.i354.i.prol ], [ 0, %l_tail_body.i.i.i354.i.preheader ]
  %tp.i.i.i355.i.prol = getelementptr inbounds nuw i8, ptr %ptr.i.i.i239.i, i64 %ti.i.i.i247883.i.prol
  %tb.i.i.i356.i.prol = load i8, ptr %tp.i.i.i355.i.prol, align 1
  %tz.i.i.i357.i.prol = zext i8 %tb.i.i.i356.i.prol to i64
  %tx.i.i.i358.i.prol = xor i64 %tacc.i.i.i248884.i.prol, %tz.i.i.i357.i.prol
  %tacc_next.i.i.i359.i.prol = mul i64 %tx.i.i.i358.i.prol, 1099511628211
  %ti_next.i.i.i360.i.prol = add nuw nsw i64 %ti.i.i.i247883.i.prol, 1
  %prol.iter2130.next = add i64 %prol.iter2130, 1
  %prol.iter2130.cmp.not = icmp eq i64 %prol.iter2130.next, %xtraiter2128
  br i1 %prol.iter2130.cmp.not, label %l_tail_body.i.i.i354.i.prol.loopexit, label %l_tail_body.i.i.i354.i.prol, !llvm.loop !14

l_tail_body.i.i.i354.i.prol.loopexit:             ; preds = %l_tail_body.i.i.i354.i.prol, %l_tail_body.i.i.i354.i.preheader
  %tacc.i.i.i248884.i.unr = phi i64 [ %acc_next.i.i.i374.i.lcssa, %l_tail_body.i.i.i354.i.preheader ], [ %tacc_next.i.i.i359.i.prol, %l_tail_body.i.i.i354.i.prol ]
  %ti.i.i.i247883.i.unr = phi i64 [ %idx_next.i.i.i375.i.lcssa, %l_tail_body.i.i.i354.i.preheader ], [ %ti_next.i.i.i360.i.prol, %l_tail_body.i.i.i354.i.prol ]
  %tacc_next.i.i.i359.i.lcssa.unr = phi i64 [ poison, %l_tail_body.i.i.i354.i.preheader ], [ %tacc_next.i.i.i359.i.prol, %l_tail_body.i.i.i354.i.prol ]
  %96 = sub i64 %idx_next.i.i.i375.i.lcssa, %len.i.i.i235.i
  %97 = icmp ugt i64 %96, -4
  br i1 %97, label %l_done.i.i.i250.i, label %l_tail_body.i.i.i354.i.preheader.new

l_tail_body.i.i.i354.i.preheader.new:             ; preds = %l_tail_body.i.i.i354.i.prol.loopexit
  %invariant.gep2152 = getelementptr i8, ptr %ptr.i.i.i239.i, i64 1
  %invariant.gep2154 = getelementptr i8, ptr %ptr.i.i.i239.i, i64 2
  %invariant.gep2156 = getelementptr i8, ptr %ptr.i.i.i239.i, i64 3
  br label %l_tail_body.i.i.i354.i

l_body.i.i.i361.i:                                ; preds = %l_body.i.i.i361.i, %long_hash.i.i.i237.i.new
  %acc.i.i.i243881.i = phi i64 [ %seed.i.i.i240.i, %long_hash.i.i.i237.i.new ], [ %acc_next.i.i.i374.i.1, %l_body.i.i.i361.i ]
  %idx.i.i.i242880.i = phi i64 [ 0, %long_hash.i.i.i237.i.new ], [ %idx_next.i.i.i375.i.1, %l_body.i.i.i361.i ]
  %niter2127 = phi i64 [ 0, %long_hash.i.i.i237.i.new ], [ %niter2127.next.1, %l_body.i.i.i361.i ]
  %lp.i.i.i362.i = getelementptr inbounds nuw i8, ptr %ptr.i.i.i239.i, i64 %idx.i.i.i242880.i
  %lane.i.i.i363.i = load i64, ptr %lp.i.i.i362.i, align 4
  %lm.i.i.i364.i = mul i64 %lane.i.i.i363.i, -4417276706812531889
  %lx.i.i.i365.i = xor i64 %lm.i.i.i364.i, %acc.i.i.i243881.i
  %s1.i2.i.i.i366.i = lshr i64 %lx.i.i.i365.i, 30
  %x1.i3.i.i.i367.i = xor i64 %s1.i2.i.i.i366.i, %lx.i.i.i365.i
  %m1.i4.i.i.i368.i = mul i64 %x1.i3.i.i.i367.i, -4658895280553007687
  %s2.i5.i.i.i369.i = lshr i64 %m1.i4.i.i.i368.i, 27
  %x2.i6.i.i.i370.i = xor i64 %s2.i5.i.i.i369.i, %m1.i4.i.i.i368.i
  %m2.i7.i.i.i371.i = mul i64 %x2.i6.i.i.i370.i, -7723592293110705685
  %s3.i8.i.i.i372.i = lshr i64 %m2.i7.i.i.i371.i, 31
  %x3.i9.i.i.i373.i = xor i64 %s3.i8.i.i.i372.i, %m2.i7.i.i.i371.i
  %acc_next.i.i.i374.i = add i64 %x3.i9.i.i.i373.i, %idx.i.i.i242880.i
  %idx_next.i.i.i375.i = or disjoint i64 %idx.i.i.i242880.i, 8
  %lp.i.i.i362.i.1 = getelementptr inbounds nuw i8, ptr %ptr.i.i.i239.i, i64 %idx_next.i.i.i375.i
  %lane.i.i.i363.i.1 = load i64, ptr %lp.i.i.i362.i.1, align 4
  %lm.i.i.i364.i.1 = mul i64 %lane.i.i.i363.i.1, -4417276706812531889
  %lx.i.i.i365.i.1 = xor i64 %lm.i.i.i364.i.1, %acc_next.i.i.i374.i
  %s1.i2.i.i.i366.i.1 = lshr i64 %lx.i.i.i365.i.1, 30
  %x1.i3.i.i.i367.i.1 = xor i64 %s1.i2.i.i.i366.i.1, %lx.i.i.i365.i.1
  %m1.i4.i.i.i368.i.1 = mul i64 %x1.i3.i.i.i367.i.1, -4658895280553007687
  %s2.i5.i.i.i369.i.1 = lshr i64 %m1.i4.i.i.i368.i.1, 27
  %x2.i6.i.i.i370.i.1 = xor i64 %s2.i5.i.i.i369.i.1, %m1.i4.i.i.i368.i.1
  %m2.i7.i.i.i371.i.1 = mul i64 %x2.i6.i.i.i370.i.1, -7723592293110705685
  %s3.i8.i.i.i372.i.1 = lshr i64 %m2.i7.i.i.i371.i.1, 31
  %x3.i9.i.i.i373.i.1 = xor i64 %s3.i8.i.i.i372.i.1, %m2.i7.i.i.i371.i.1
  %acc_next.i.i.i374.i.1 = add i64 %x3.i9.i.i.i373.i.1, %idx_next.i.i.i375.i
  %idx_next.i.i.i375.i.1 = add nuw nsw i64 %idx.i.i.i242880.i, 16
  %niter2127.next.1 = add i64 %niter2127, 2
  %niter2127.ncmp.1.not = icmp eq i64 %niter2127.next.1, %unroll_iter2126
  br i1 %niter2127.ncmp.1.not, label %l_tail_cond.i.i.i246.preheader.i.unr-lcssa, label %l_body.i.i.i361.i

l_tail_body.i.i.i354.i:                           ; preds = %l_tail_body.i.i.i354.i, %l_tail_body.i.i.i354.i.preheader.new
  %tacc.i.i.i248884.i = phi i64 [ %tacc.i.i.i248884.i.unr, %l_tail_body.i.i.i354.i.preheader.new ], [ %tacc_next.i.i.i359.i.3, %l_tail_body.i.i.i354.i ]
  %ti.i.i.i247883.i = phi i64 [ %ti.i.i.i247883.i.unr, %l_tail_body.i.i.i354.i.preheader.new ], [ %ti_next.i.i.i360.i.3, %l_tail_body.i.i.i354.i ]
  %tp.i.i.i355.i = getelementptr inbounds nuw i8, ptr %ptr.i.i.i239.i, i64 %ti.i.i.i247883.i
  %tb.i.i.i356.i = load i8, ptr %tp.i.i.i355.i, align 1
  %tz.i.i.i357.i = zext i8 %tb.i.i.i356.i to i64
  %tx.i.i.i358.i = xor i64 %tacc.i.i.i248884.i, %tz.i.i.i357.i
  %tacc_next.i.i.i359.i = mul i64 %tx.i.i.i358.i, 1099511628211
  %gep2153 = getelementptr i8, ptr %invariant.gep2152, i64 %ti.i.i.i247883.i
  %tb.i.i.i356.i.1 = load i8, ptr %gep2153, align 1
  %tz.i.i.i357.i.1 = zext i8 %tb.i.i.i356.i.1 to i64
  %tx.i.i.i358.i.1 = xor i64 %tacc_next.i.i.i359.i, %tz.i.i.i357.i.1
  %tacc_next.i.i.i359.i.1 = mul i64 %tx.i.i.i358.i.1, 1099511628211
  %gep2155 = getelementptr i8, ptr %invariant.gep2154, i64 %ti.i.i.i247883.i
  %tb.i.i.i356.i.2 = load i8, ptr %gep2155, align 1
  %tz.i.i.i357.i.2 = zext i8 %tb.i.i.i356.i.2 to i64
  %tx.i.i.i358.i.2 = xor i64 %tacc_next.i.i.i359.i.1, %tz.i.i.i357.i.2
  %tacc_next.i.i.i359.i.2 = mul i64 %tx.i.i.i358.i.2, 1099511628211
  %gep2157 = getelementptr i8, ptr %invariant.gep2156, i64 %ti.i.i.i247883.i
  %tb.i.i.i356.i.3 = load i8, ptr %gep2157, align 1
  %tz.i.i.i357.i.3 = zext i8 %tb.i.i.i356.i.3 to i64
  %tx.i.i.i358.i.3 = xor i64 %tacc_next.i.i.i359.i.2, %tz.i.i.i357.i.3
  %tacc_next.i.i.i359.i.3 = mul i64 %tx.i.i.i358.i.3, 1099511628211
  %ti_next.i.i.i360.i.3 = add nuw nsw i64 %ti.i.i.i247883.i, 4
  %tmore.i.i.i249.i.3 = icmp samesign ult i64 %ti_next.i.i.i360.i.3, %len.i.i.i235.i
  br i1 %tmore.i.i.i249.i.3, label %l_tail_body.i.i.i354.i, label %l_done.i.i.i250.i

l_done.i.i.i250.i:                                ; preds = %l_tail_body.i.i.i354.i.prol.loopexit, %l_tail_body.i.i.i354.i, %l_tail_cond.i.i.i246.preheader.i
  %tacc.i.i.i248.lcssa.i = phi i64 [ %acc_next.i.i.i374.i.lcssa, %l_tail_cond.i.i.i246.preheader.i ], [ %tacc_next.i.i.i359.i.lcssa.unr, %l_tail_body.i.i.i354.i.prol.loopexit ], [ %tacc_next.i.i.i359.i.3, %l_tail_body.i.i.i354.i ]
  %s1.i.i.i.i251.i = lshr i64 %tacc.i.i.i248.lcssa.i, 30
  %x1.i.i.i.i252.i = xor i64 %s1.i.i.i.i251.i, %tacc.i.i.i248.lcssa.i
  br label %archx_hash_str.exit.i.i259.i

archx_hash_str.exit.i.i259.i:                     ; preds = %l_done.i.i.i250.i, %sso_mix.i.i.i387.i
  %x1.i.i.i.i252.sink.i = phi i64 [ %x1.i.i.i.i252.i, %l_done.i.i.i250.i ], [ %x1.i11.i.i.i395.i, %sso_mix.i.i.i387.i ]
  %ctrl.i.i.i266.i = load ptr, ptr %ctrl_p.i, align 8
  %c_null.i.i.i267.i = icmp eq ptr %ctrl.i.i.i266.i, null
  br i1 %c_null.i.i.i267.i, label %dget2.merge.99.i, label %do_probe.i.i.i268.i

do_probe.i.i.i268.i:                              ; preds = %archx_hash_str.exit.i.i259.i
  %m1.i.i.i.i253.i = mul i64 %x1.i.i.i.i252.sink.i, -4658895280553007687
  %s2.i.i.i.i254.i = lshr i64 %m1.i.i.i.i253.i, 27
  %x2.i.i.i.i255.i = xor i64 %s2.i.i.i.i254.i, %m1.i.i.i.i253.i
  %m2.i.i.i.i256.i = mul i64 %x2.i.i.i.i255.i, -7723592293110705685
  %s3.i.i.i.i257.i = lshr i64 %m2.i.i.i.i256.i, 31
  %x3.i.i.i.i258.i = xor i64 %s3.i.i.i.i257.i, %m2.i.i.i.i256.i
  %mask.i.i.i271.i = load i64, ptr %mask_p.i.i, align 8
  %keys.i.i.i272.i = load ptr, ptr %keys_p.i.i, align 8
  %98 = getelementptr i8, ptr %ctrl.i.i.i266.i, i64 %mask.i.i.i271.i
  %idx_base.i.i.i273.i = getelementptr i8, ptr %98, i64 17
  %h2_64.i.i.i274.i = lshr i64 %m2.i.i.i.i256.i, 57
  %h2.i.i.i275.i = trunc nuw nsw i64 %h2_64.i.i.i274.i to i8
  %h2_ins.i.i.i276.i = insertelement <16 x i8> poison, i8 %h2.i.i.i275.i, i64 0
  %h2_vec.i.i.i277.i = shufflevector <16 x i8> %h2_ins.i.i.i276.i, <16 x i8> poison, <16 x i32> zeroinitializer
  %bp_i.i.i.i.i322.i = and i64 %w1.i.i.i234.i, -4
  %bp.i.i.i.i326.i = inttoptr i64 %bp_i.i.i.i.i322.i to ptr
  %bp4.i.i.i.i328.i = getelementptr inbounds nuw i8, ptr %bp.i.i.i.i326.i, i64 4
  %rem.i.i.i.i329.i = add nsw i64 %len.i.i.i235.i, -4
  br label %probe.i.i.i278.i

probe.i.i.i278.i:                                 ; preds = %next_grp.i.i.i343.i, %do_probe.i.i.i268.i
  %h.pn.i.i.i279.i = phi i64 [ %x3.i.i.i.i258.i, %do_probe.i.i.i268.i ], [ %padd.i.i.i345.i, %next_grp.i.i.i343.i ]
  %step.i.i.i280.i = phi i64 [ 0, %do_probe.i.i.i268.i ], [ %step_next.i.i.i344.i, %next_grp.i.i.i343.i ]
  %avail.i.i.i281.i = phi i64 [ -1, %do_probe.i.i.i268.i ], [ %avail_cur.i.i.i337.i, %next_grp.i.i.i343.i ]
  %pos.i.i.i282.i = and i64 %h.pn.i.i.i279.i, %mask.i.i.i271.i
  %gp.i.i.i283.i = getelementptr inbounds i8, ptr %ctrl.i.i.i266.i, i64 %pos.i.i.i282.i
  %grp.i.i.i284.i = load <16 x i8>, ptr %gp.i.i.i283.i, align 1
  %mcmp.i.i.i285.i = icmp eq <16 x i8> %grp.i.i.i284.i, %h2_vec.i.i.i277.i
  %mbits.i.i.i286.i = bitcast <16 x i1> %mcmp.i.i.i285.i to i16
  %has_m.not.i.i.i290886.i = icmp eq i16 %mbits.i.i.i286.i, 0
  br i1 %has_m.not.i.i.i290886.i, label %chk_empty.i.i.i334.i, label %chk_key.i.i.i291.preheader.i

chk_key.i.i.i291.preheader.i:                     ; preds = %probe.i.i.i278.i
  %mmask0.i.i.i287.i = zext i16 %mbits.i.i.i286.i to i32
  br label %chk_key.i.i.i291.i

chk_key.i.i.i291.i:                               ; preds = %mbit_cont.i.i.i308.i, %chk_key.i.i.i291.preheader.i
  %mmask.i.i.i289887.i = phi i32 [ %mmask_next.i.i.i310.i, %mbit_cont.i.i.i308.i ], [ %mmask0.i.i.i287.i, %chk_key.i.i.i291.preheader.i ]
  %tz.i2.i.i292.i = call range(i32 0, 33) i32 @llvm.cttz.i32(i32 %mmask.i.i.i289887.i, i1 true)
  %tz64.i.i.i293.i = zext nneg i32 %tz.i2.i.i292.i to i64
  %s_add.i.i.i294.i = add i64 %pos.i.i.i282.i, %tz64.i.i.i293.i
  %slot.i.i.i295.i = and i64 %s_add.i.i.i294.i, %mask.i.i.i271.i
  %ip.i.i.i296.i = getelementptr inbounds i32, ptr %idx_base.i.i.i273.i, i64 %slot.i.i.i295.i
  %didx32.i.i.i297.i = load i32, ptr %ip.i.i.i296.i, align 4
  %didx.i.i.i298.i = zext i32 %didx32.i.i.i297.i to i64
  %kp.i.i.i299.i = getelementptr inbounds nuw %ArchxStr, ptr %keys.i.i.i272.i, i64 %didx.i.i.i298.i
  %cand_k.unpack.i.i.i300.i = load i64, ptr %kp.i.i.i299.i, align 8
  %cand_k.elt1.i.i.i301.i = getelementptr inbounds nuw i8, ptr %kp.i.i.i299.i, i64 8
  %cand_k.unpack2.i.i.i302.i = load i64, ptr %cand_k.elt1.i.i.i301.i, align 8
  %w0_eq.i.i.i.i305.i = icmp eq i64 %cand_k.unpack.i.i.i300.i, %w0.i.i.i233.i
  br i1 %w0_eq.i.i.i.i305.i, label %chk_len.i.i.i.i316.i, label %mbit_cont.i.i.i308.i

chk_len.i.i.i.i316.i:                             ; preds = %chk_key.i.i.i291.i
  br i1 %short.i.i.i236.i, label %cmp_short.i.i.i.i332.i, label %cmp_long.i.i.i.i320.i

cmp_short.i.i.i.i332.i:                           ; preds = %chk_len.i.i.i.i316.i
  %eq_s.i.i.i.i333.i = icmp eq i64 %cand_k.unpack2.i.i.i302.i, %w1.i.i.i234.i
  br i1 %eq_s.i.i.i.i333.i, label %dget2.hit.95.i, label %mbit_cont.i.i.i308.i

cmp_long.i.i.i.i320.i:                            ; preds = %chk_len.i.i.i.i316.i
  %ap_i.i.i.i.i321.i = and i64 %cand_k.unpack2.i.i.i302.i, -4
  %same_ptr.i.i.i.i323.i = icmp eq i64 %ap_i.i.i.i.i321.i, %bp_i.i.i.i.i322.i
  br i1 %same_ptr.i.i.i.i323.i, label %dget2.hit.95.i, label %archx_str_eq.exit.i.i.i306.i

archx_str_eq.exit.i.i.i306.i:                     ; preds = %cmp_long.i.i.i.i320.i
  %ap.i.i.i.i325.i = inttoptr i64 %ap_i.i.i.i.i321.i to ptr
  %ap4.i.i.i.i327.i = getelementptr inbounds nuw i8, ptr %ap.i.i.i.i325.i, i64 4
  %bcmp.i.i.i.i330.i = call i32 @bcmp(ptr nonnull %ap4.i.i.i.i327.i, ptr nonnull %bp4.i.i.i.i328.i, i64 %rem.i.i.i.i329.i)
  %eq_m.i.i.i.i331.i = icmp eq i32 %bcmp.i.i.i.i330.i, 0
  br i1 %eq_m.i.i.i.i331.i, label %dget2.hit.95.i, label %mbit_cont.i.i.i308.i

mbit_cont.i.i.i308.i:                             ; preds = %archx_str_eq.exit.i.i.i306.i, %cmp_short.i.i.i.i332.i, %chk_key.i.i.i291.i
  %mm1.i.i.i309.i = add nsw i32 %mmask.i.i.i289887.i, -1
  %mmask_next.i.i.i310.i = and i32 %mm1.i.i.i309.i, %mmask.i.i.i289887.i
  %has_m.not.i.i.i290.i = icmp eq i32 %mmask_next.i.i.i310.i, 0
  br i1 %has_m.not.i.i.i290.i, label %chk_empty.i.i.i334.i, label %chk_key.i.i.i291.i

chk_empty.i.i.i334.i:                             ; preds = %mbit_cont.i.i.i308.i, %probe.i.i.i278.i
  %need_a.i.i.i335.i = icmp slt i64 %avail.i.i.i281.i, 0
  br i1 %need_a.i.i.i335.i, label %find_a.i.i.i346.i, label %after_a.i.i.i336.i

find_a.i.i.i346.i:                                ; preds = %chk_empty.i.i.i334.i
  %acmp.i.i.i347.i = icmp slt <16 x i8> %grp.i.i.i284.i, zeroinitializer
  %abits16.i.i.i348.i = bitcast <16 x i1> %acmp.i.i.i347.i to i16
  %has_a0.not.i.i.i349.i = icmp eq i16 %abits16.i.i.i348.i, 0
  br i1 %has_a0.not.i.i.i349.i, label %after_a.i.i.i336.i, label %set_a.i.i.i350.i

set_a.i.i.i350.i:                                 ; preds = %find_a.i.i.i346.i
  %99 = call range(i16 0, 17) i16 @llvm.cttz.i16(i16 %abits16.i.i.i348.i, i1 true)
  %atz64.i.i.i351.i = zext nneg i16 %99 to i64
  %as_add.i.i.i352.i = add i64 %pos.i.i.i282.i, %atz64.i.i.i351.i
  %aslot.i.i.i353.i = and i64 %as_add.i.i.i352.i, %mask.i.i.i271.i
  br label %after_a.i.i.i336.i

after_a.i.i.i336.i:                               ; preds = %set_a.i.i.i350.i, %find_a.i.i.i346.i, %chk_empty.i.i.i334.i
  %avail_cur.i.i.i337.i = phi i64 [ %avail.i.i.i281.i, %chk_empty.i.i.i334.i ], [ -1, %find_a.i.i.i346.i ], [ %aslot.i.i.i353.i, %set_a.i.i.i350.i ]
  %ecmp.i.i.i338.i = icmp eq <16 x i8> %grp.i.i.i284.i, splat (i8 -128)
  %ebits.i.i.i339.i = bitcast <16 x i1> %ecmp.i.i.i338.i to i16
  %has_e.not.i.i.i340.i = icmp eq i16 %ebits.i.i.i339.i, 0
  br i1 %has_e.not.i.i.i340.i, label %next_grp.i.i.i343.i, label %dget2.merge.99.i

next_grp.i.i.i343.i:                              ; preds = %after_a.i.i.i336.i
  %step_next.i.i.i344.i = add i64 %step.i.i.i280.i, 16
  %padd.i.i.i345.i = add i64 %step_next.i.i.i344.i, %pos.i.i.i282.i
  br label %probe.i.i.i278.i

dget2.hit.95.i:                                   ; preds = %archx_str_eq.exit.i.i.i306.i, %cmp_long.i.i.i.i320.i, %cmp_short.i.i.i.i332.i
  %t301.i = load ptr, ptr %t159.i, align 8
  %t302.i = getelementptr inbounds nuw i64, ptr %t301.i, i64 %didx.i.i.i298.i
  %t303.i = load i64, ptr %t302.i, align 8
  br label %dget2.merge.99.i

dget2.merge.99.i:                                 ; preds = %after_a.i.i.i336.i, %dget2.hit.95.i, %archx_hash_str.exit.i.i259.i
  %t304.i = phi i64 [ %t303.i, %dget2.hit.95.i ], [ 0, %archx_hash_str.exit.i.i259.i ], [ 0, %after_a.i.i.i336.i ]
  %t305.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.checksum.129.1888.i, i64 %t304.i)
  %t307.i = extractvalue { i64, i1 } %t305.i, 1
  br i1 %t307.i, label %overflow.add.100.i, label %overflow.ok.101.i

overflow.add.100.i:                               ; preds = %dget2.merge.99.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.101.i:                                ; preds = %dget2.merge.99.i
  %t306.i = extractvalue { i64, i1 } %t305.i, 0
  %tag.i129.i = and i64 %w1.i.i.i234.i, 1
  %owned.not.i130.i = icmp eq i64 %tag.i129.i, 0
  %or.cond787.i = select i1 %short.i.i.i236.i, i1 true, i1 %owned.not.i130.i
  br i1 %or.cond787.i, label %archx_str_drop.exit134.i, label %do_free.i131.i

do_free.i131.i:                                   ; preds = %overflow.ok.101.i
  %raw.i132.i = and i64 %w1.i.i.i234.i, -2
  %ptr.i133.i = inttoptr i64 %raw.i132.i to ptr
  call void @free(ptr %ptr.i133.i)
  br label %archx_str_drop.exit134.i

archx_str_drop.exit134.i:                         ; preds = %do_free.i131.i, %overflow.ok.101.i
  %t310.i = add nuw nsw i64 %for.p.257.0889.i, 1
  %exitcond942.not.i = icmp eq i64 %t310.i, 1024
  br i1 %exitcond942.not.i, label %l_done.i.i.i418.i, label %idx.ok.93.i

l_done.i.i.i418.i:                                ; preds = %archx_str_drop.exit134.i
  %ctrl.i.i.i434.i = load ptr, ptr %ctrl_p.i, align 8
  %c_null.i.i.i435.i = icmp eq ptr %ctrl.i.i.i434.i, null
  br i1 %c_null.i.i.i435.i, label %if.then.102.critedge.i, label %do_probe.i.i.i436.i

do_probe.i.i.i436.i:                              ; preds = %l_done.i.i.i418.i
  %mask.i.i.i439.i = load i64, ptr %mask_p.i.i, align 8
  %keys.i.i.i440.i = load ptr, ptr %keys_p.i.i, align 8
  %100 = getelementptr i8, ptr %ctrl.i.i.i434.i, i64 %mask.i.i.i439.i
  %idx_base.i.i.i441.i = getelementptr i8, ptr %100, i64 17
  br label %probe.i.i.i446.i

probe.i.i.i446.i:                                 ; preds = %next_grp.i.i.i506.i, %do_probe.i.i.i436.i
  %h.pn.i.i.i447.i = phi i64 [ 7840821588020221045, %do_probe.i.i.i436.i ], [ %padd.i.i.i508.i, %next_grp.i.i.i506.i ]
  %step.i.i.i448.i = phi i64 [ 0, %do_probe.i.i.i436.i ], [ %step_next.i.i.i507.i, %next_grp.i.i.i506.i ]
  %avail.i.i.i449.i = phi i64 [ -1, %do_probe.i.i.i436.i ], [ %avail_cur.i.i.i500.i, %next_grp.i.i.i506.i ]
  %pos.i.i.i450.i = and i64 %h.pn.i.i.i447.i, %mask.i.i.i439.i
  %gp.i.i.i451.i = getelementptr inbounds i8, ptr %ctrl.i.i.i434.i, i64 %pos.i.i.i450.i
  %grp.i.i.i452.i = load <16 x i8>, ptr %gp.i.i.i451.i, align 1
  %mcmp.i.i.i453.i = icmp eq <16 x i8> %grp.i.i.i452.i, splat (i8 54)
  %mbits.i.i.i454.i = bitcast <16 x i1> %mcmp.i.i.i453.i to i16
  %has_m.not.i.i.i458896.i = icmp eq i16 %mbits.i.i.i454.i, 0
  br i1 %has_m.not.i.i.i458896.i, label %chk_empty.i.i.i497.i, label %chk_key.i.i.i459.preheader.i

chk_key.i.i.i459.preheader.i:                     ; preds = %probe.i.i.i446.i
  %mmask0.i.i.i455.i = zext i16 %mbits.i.i.i454.i to i32
  br label %chk_key.i.i.i459.i

chk_key.i.i.i459.i:                               ; preds = %mbit_cont.i.i.i475.i, %chk_key.i.i.i459.preheader.i
  %mmask.i.i.i457897.i = phi i32 [ %mmask_next.i.i.i477.i, %mbit_cont.i.i.i475.i ], [ %mmask0.i.i.i455.i, %chk_key.i.i.i459.preheader.i ]
  %tz.i2.i.i460.i = call range(i32 0, 33) i32 @llvm.cttz.i32(i32 %mmask.i.i.i457897.i, i1 true)
  %tz64.i.i.i461.i = zext nneg i32 %tz.i2.i.i460.i to i64
  %s_add.i.i.i462.i = add i64 %pos.i.i.i450.i, %tz64.i.i.i461.i
  %slot.i.i.i463.i = and i64 %s_add.i.i.i462.i, %mask.i.i.i439.i
  %ip.i.i.i464.i = getelementptr inbounds i32, ptr %idx_base.i.i.i441.i, i64 %slot.i.i.i463.i
  %didx32.i.i.i465.i = load i32, ptr %ip.i.i.i464.i, align 4
  %didx.i.i.i466.i = zext i32 %didx32.i.i.i465.i to i64
  %kp.i.i.i467.i = getelementptr inbounds nuw %ArchxStr, ptr %keys.i.i.i440.i, i64 %didx.i.i.i466.i
  %cand_k.unpack.i.i.i468.i = load i64, ptr %kp.i.i.i467.i, align 8
  %w0_eq.i.i.i.i472.i = icmp eq i64 %cand_k.unpack.i.i.i468.i, 7310294788903796754
  br i1 %w0_eq.i.i.i.i472.i, label %cmp_long.i.i.i.i486.i, label %mbit_cont.i.i.i475.i

cmp_long.i.i.i.i486.i:                            ; preds = %chk_key.i.i.i459.i
  %cand_k.elt1.i.i.i469.i = getelementptr inbounds nuw i8, ptr %kp.i.i.i467.i, i64 8
  %cand_k.unpack2.i.i.i470.i = load i64, ptr %cand_k.elt1.i.i.i469.i, align 8
  %ap_i.i.i.i.i487.i = and i64 %cand_k.unpack2.i.i.i470.i, -4
  %same_ptr.i.i.i.i488.i = icmp eq i64 %ap_i.i.i.i.i487.i, ptrtoint (ptr @.str.2 to i64)
  br i1 %same_ptr.i.i.i.i488.i, label %if.merge.104.i, label %archx_str_eq.exit.i.i.i473.i

archx_str_eq.exit.i.i.i473.i:                     ; preds = %cmp_long.i.i.i.i486.i
  %ap.i.i.i.i490.i = inttoptr i64 %ap_i.i.i.i.i487.i to ptr
  %ap4.i.i.i.i491.i = getelementptr inbounds nuw i8, ptr %ap.i.i.i.i490.i, i64 4
  %bcmp.i.i.i.i493.i = call i32 @bcmp(ptr noundef nonnull dereferenceable(14) %ap4.i.i.i.i491.i, ptr noundef nonnull dereferenceable(14) getelementptr inbounds nuw (i8, ptr @.str.2, i64 4), i64 14)
  %eq_m.i.i.i.i494.i = icmp eq i32 %bcmp.i.i.i.i493.i, 0
  br i1 %eq_m.i.i.i.i494.i, label %if.merge.104.i, label %mbit_cont.i.i.i475.i

mbit_cont.i.i.i475.i:                             ; preds = %archx_str_eq.exit.i.i.i473.i, %chk_key.i.i.i459.i
  %mm1.i.i.i476.i = add nsw i32 %mmask.i.i.i457897.i, -1
  %mmask_next.i.i.i477.i = and i32 %mm1.i.i.i476.i, %mmask.i.i.i457897.i
  %has_m.not.i.i.i458.i = icmp eq i32 %mmask_next.i.i.i477.i, 0
  br i1 %has_m.not.i.i.i458.i, label %chk_empty.i.i.i497.i, label %chk_key.i.i.i459.i

chk_empty.i.i.i497.i:                             ; preds = %mbit_cont.i.i.i475.i, %probe.i.i.i446.i
  %need_a.i.i.i498.i = icmp slt i64 %avail.i.i.i449.i, 0
  br i1 %need_a.i.i.i498.i, label %find_a.i.i.i509.i, label %after_a.i.i.i499.i

find_a.i.i.i509.i:                                ; preds = %chk_empty.i.i.i497.i
  %acmp.i.i.i510.i = icmp slt <16 x i8> %grp.i.i.i452.i, zeroinitializer
  %abits16.i.i.i511.i = bitcast <16 x i1> %acmp.i.i.i510.i to i16
  %has_a0.not.i.i.i512.i = icmp eq i16 %abits16.i.i.i511.i, 0
  br i1 %has_a0.not.i.i.i512.i, label %after_a.i.i.i499.i, label %set_a.i.i.i513.i

set_a.i.i.i513.i:                                 ; preds = %find_a.i.i.i509.i
  %101 = call range(i16 0, 17) i16 @llvm.cttz.i16(i16 %abits16.i.i.i511.i, i1 true)
  %atz64.i.i.i514.i = zext nneg i16 %101 to i64
  %as_add.i.i.i515.i = add i64 %pos.i.i.i450.i, %atz64.i.i.i514.i
  %aslot.i.i.i516.i = and i64 %as_add.i.i.i515.i, %mask.i.i.i439.i
  br label %after_a.i.i.i499.i

after_a.i.i.i499.i:                               ; preds = %set_a.i.i.i513.i, %find_a.i.i.i509.i, %chk_empty.i.i.i497.i
  %avail_cur.i.i.i500.i = phi i64 [ %avail.i.i.i449.i, %chk_empty.i.i.i497.i ], [ -1, %find_a.i.i.i509.i ], [ %aslot.i.i.i516.i, %set_a.i.i.i513.i ]
  %ecmp.i.i.i501.i = icmp eq <16 x i8> %grp.i.i.i452.i, splat (i8 -128)
  %ebits.i.i.i502.i = bitcast <16 x i1> %ecmp.i.i.i501.i to i16
  %has_e.not.i.i.i503.i = icmp eq i16 %ebits.i.i.i502.i, 0
  br i1 %has_e.not.i.i.i503.i, label %next_grp.i.i.i506.i, label %if.then.102.critedge.i

next_grp.i.i.i506.i:                              ; preds = %after_a.i.i.i499.i
  %step_next.i.i.i507.i = add i64 %step.i.i.i448.i, 16
  %padd.i.i.i508.i = add i64 %step_next.i.i.i507.i, %pos.i.i.i450.i
  br label %probe.i.i.i446.i

if.then.102.critedge.i:                           ; preds = %after_a.i.i.i499.i, %l_done.i.i.i418.i
  br i1 %is_z.i.i.i, label %dlen.done.107.i, label %dlen.load.106.i

dlen.load.106.i:                                  ; preds = %if.then.102.critedge.i
  %t319.i = load i64, ptr %hdr.i.i, align 8
  br label %dlen.done.107.i

dlen.done.107.i:                                  ; preds = %dlen.load.106.i, %if.then.102.critedge.i
  %t320.i = phi i64 [ %t319.i, %dlen.load.106.i ], [ 0, %if.then.102.critedge.i ]
  %t321.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t306.i, i64 %t320.i)
  %t323.i = extractvalue { i64, i1 } %t321.i, 1
  br i1 %t323.i, label %overflow.add.108.i, label %overflow.ok.109.i

overflow.add.108.i:                               ; preds = %dlen.done.107.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.109.i:                                ; preds = %dlen.done.107.i
  %t322.i = extractvalue { i64, i1 } %t321.i, 0
  br label %if.merge.104.i

if.merge.104.i:                                   ; preds = %archx_str_eq.exit.i.i.i473.i, %cmp_long.i.i.i.i486.i, %overflow.ok.109.i
  %var.checksum.129.2.i = phi i64 [ %t322.i, %overflow.ok.109.i ], [ %t306.i, %cmp_long.i.i.i.i486.i ], [ %t306.i, %archx_str_eq.exit.i.i.i473.i ]
  %t328.i = load i64, ptr %t158.i, align 8
  %t332898.i = icmp sgt i64 %t328.i, 0
  br i1 %t332898.i, label %foritems.body.114.lr.ph.i, label %archx_dict_drop_s_i.exit.i

foritems.body.114.lr.ph.i:                        ; preds = %if.merge.104.i
  %t338.i = load ptr, ptr %t159.i, align 8
  br label %foritems.body.114.i

foritems.body.114.i:                              ; preds = %overflow.ok.118.i, %foritems.body.114.lr.ph.i
  %foritems.idx.330.0900.i = phi i64 [ 0, %foritems.body.114.lr.ph.i ], [ %t348.i, %overflow.ok.118.i ]
  %var.checksum.129.3899.i = phi i64 [ %var.checksum.129.2.i, %foritems.body.114.lr.ph.i ], [ %t345.i, %overflow.ok.118.i ]
  %t341.i = getelementptr inbounds nuw i64, ptr %t338.i, i64 %foritems.idx.330.0900.i
  %t342.i = load i64, ptr %t341.i, align 8
  %t344.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.checksum.129.3899.i, i64 %t342.i)
  %t346.i = extractvalue { i64, i1 } %t344.i, 1
  br i1 %t346.i, label %overflow.add.117.i, label %overflow.ok.118.i

overflow.add.117.i:                               ; preds = %foritems.body.114.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.118.i:                                ; preds = %foritems.body.114.i
  %t345.i = extractvalue { i64, i1 } %t344.i, 0
  %t348.i = add nuw nsw i64 %foritems.idx.330.0900.i, 1
  %exitcond943.not.i = icmp eq i64 %t348.i, %t328.i
  br i1 %exitcond943.not.i, label %foritems.end.116.i, label %foritems.body.114.i

foritems.end.116.i:                               ; preds = %overflow.ok.118.i
  %keys.i709.i = load ptr, ptr %keys_p.i.i, align 8
  br label %d_elem.i.i

d_elem.i.i:                                       ; preds = %foritems.end.116.i, %archx_str_drop.exit.i.i
  %storemerge5.i.i = phi i64 [ %inext.i712.i, %archx_str_drop.exit.i.i ], [ 0, %foritems.end.116.i ]
  %t0.i.i = getelementptr inbounds nuw %ArchxStr, ptr %keys.i709.i, i64 %storemerge5.i.i
  %t1.unpack.i.i = load i64, ptr %t0.i.i, align 8
  %t1.elt1.i.i = getelementptr inbounds nuw i8, ptr %t0.i.i, i64 8
  %t1.unpack2.i.i = load i64, ptr %t1.elt1.i.i, align 8
  %len.i.i.i = and i64 %t1.unpack.i.i, 4294967295
  %long.i.i.i = icmp samesign ult i64 %len.i.i.i, 13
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
  %inext.i712.i = add nuw nsw i64 %storemerge5.i.i, 1
  %exitcond.not.i713.i = icmp eq i64 %inext.i712.i, %t328.i
  br i1 %exitcond.not.i713.i, label %archx_dict_drop_s_i.exit.i, label %d_elem.i.i

archx_dict_drop_s_i.exit.i:                       ; preds = %archx_str_drop.exit.i.i, %if.merge.104.i
  %var.checksum.129.3.lcssa968.i = phi i64 [ %var.checksum.129.2.i, %if.merge.104.i ], [ %t345.i, %archx_str_drop.exit.i.i ]
  %head.i.i = load ptr, ptr %.fca.2.gep.i, align 8
  %empty.i.i = icmp eq ptr %head.i.i, null
  br i1 %empty.i.i, label %archx_region_rewind_root.exit.i, label %rewind.i.i

rewind.i.i:                                       ; preds = %archx_dict_drop_s_i.exit.i
  %cap_ptr.i.i = getelementptr inbounds nuw i8, ptr %head.i.i, i64 8
  %cap.i.i = load i64, ptr %cap_ptr.i.i, align 8
  %data.i.i = getelementptr inbounds nuw i8, ptr %head.i.i, i64 16
  %end.i.i = getelementptr inbounds i8, ptr %data.i.i, i64 %cap.i.i
  store ptr %data.i.i, ptr %func.region.i, align 8
  store ptr %end.i.i, ptr %.fca.1.gep.i, align 8
  store ptr %head.i.i, ptr %.fca.3.gep.i, align 8
  br label %archx_region_rewind_root.exit.i

archx_region_rewind_root.exit.i:                  ; preds = %rewind.i.i, %archx_dict_drop_s_i.exit.i
  %t352.i = add nuw nsw i64 %for.r.133.0902.i, 1
  %exitcond944.not.i = icmp eq i64 %t352.i, 60
  br i1 %exitcond944.not.i, label %overflow.ok.142.i, label %for.body.44.i

overflow.ok.142.i:                                ; preds = %archx_region_rewind_root.exit.i
  %t426.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.checksum.129.3.lcssa968.i, i64 225)
  %t428.i = extractvalue { i64, i1 } %t426.i, 1
  br i1 %t428.i, label %overflow.add.143.i, label %overflow.ok.144.i

overflow.add.143.i:                               ; preds = %overflow.ok.142.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.144.i:                                ; preds = %overflow.ok.142.i
  %dst.i735.i = call noalias align 16 dereferenceable_or_null(20) ptr @malloc(i64 20)
  %isnull.i736.i = icmp eq ptr %dst.i735.i, null
  br i1 %isnull.i736.i, label %oom.i743.i, label %loop.i748.preheader.i

oom.i743.i:                                       ; preds = %overflow.ok.144.i
  call fastcc void @archx_oom_fail()
  unreachable

loop.i748.preheader.i:                            ; preds = %overflow.ok.144.i
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(20) %dst.i735.i, ptr noundef nonnull align 16 dereferenceable(20) %hp.i.i640.i, i64 20, i1 false)
  call void @free(ptr %hp.i.i640.i)
  br label %loop.i748.i

loop.i748.i:                                      ; preds = %archx_str_drop.exit.i758.i, %loop.i748.preheader.i
  %i.i749.i = phi i64 [ %inext.i759.i, %archx_str_drop.exit.i758.i ], [ 0, %loop.i748.preheader.i ]
  %ep.i.i = getelementptr inbounds nuw %ArchxStr, ptr %var.vocab.4.sroa.34.3.i, i64 %i.i749.i
  %t0.unpack.i.i = load i64, ptr %ep.i.i, align 8
  %t0.elt1.i.i = getelementptr inbounds nuw i8, ptr %ep.i.i, i64 8
  %t0.unpack2.i.i = load i64, ptr %t0.elt1.i.i, align 8
  %len.i.i750.i = and i64 %t0.unpack.i.i, 4294967295
  %long.i.i751.i = icmp samesign ult i64 %len.i.i750.i, 13
  %tag.i.i752.i = and i64 %t0.unpack2.i.i, 1
  %owned.not.i.i753.i = icmp eq i64 %tag.i.i752.i, 0
  %or.cond.i754.i = select i1 %long.i.i751.i, i1 true, i1 %owned.not.i.i753.i
  br i1 %or.cond.i754.i, label %archx_str_drop.exit.i758.i, label %do_free.i.i755.i

do_free.i.i755.i:                                 ; preds = %loop.i748.i
  %raw.i.i756.i = and i64 %t0.unpack2.i.i, -2
  %ptr.i.i757.i = inttoptr i64 %raw.i.i756.i to ptr
  call void @free(ptr %ptr.i.i757.i)
  br label %archx_str_drop.exit.i758.i

archx_str_drop.exit.i758.i:                       ; preds = %do_free.i.i755.i, %loop.i748.i
  %inext.i759.i = add nuw nsw i64 %i.i749.i, 1
  %exitcond.not.i760.i = icmp eq i64 %i.i749.i, 511
  br i1 %exitcond.not.i760.i, label %check.free.i.i, label %loop.i748.i

check.free.i.i:                                   ; preds = %archx_str_drop.exit.i758.i
  %is_heap.i.i = icmp sgt i64 %var.vocab.4.sroa.17.3.i, 0
  br i1 %is_heap.i.i, label %do.free.i.i, label %archx_vec_drop_s.exit.i

do.free.i.i:                                      ; preds = %check.free.i.i
  call void @free(ptr nonnull %var.vocab.4.sroa.34.3.i)
  br label %archx_vec_drop_s.exit.i

archx_vec_drop_s.exit.i:                          ; preds = %do.free.i.i, %check.free.i.i
  %t437.i = load ptr, ptr %.fca.2.gep.i, align 8
  %empty.i761.i = icmp eq ptr %t437.i, null
  br i1 %empty.i761.i, label %archx_fn_15_full_tour_speed_21_dict_and_slicing_tour.exit, label %loop.i762.i

loop.i762.i:                                      ; preds = %archx_vec_drop_s.exit.i, %loop.i762.i
  %cur.i.i = phi ptr [ %next.i.i, %loop.i762.i ], [ %t437.i, %archx_vec_drop_s.exit.i ]
  %next.i.i = load ptr, ptr %cur.i.i, align 8
  call void @free(ptr nonnull %cur.i.i)
  %more.not.i.i = icmp eq ptr %next.i.i, null
  br i1 %more.not.i.i, label %archx_fn_15_full_tour_speed_21_dict_and_slicing_tour.exit, label %loop.i762.i

archx_fn_15_full_tour_speed_21_dict_and_slicing_tour.exit: ; preds = %loop.i762.i, %archx_vec_drop_s.exit.i
  %t427.i = extractvalue { i64, i1 } %t426.i, 0
  %pref64.i.i645.i = zext i32 %pref32.i.i644.i to i64
  %pref_sh.i.i646.i = shl nuw i64 %pref64.i.i645.i, 32
  %w0_out.i.i647.i = or disjoint i64 %pref_sh.i.i646.i, 20
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %func.region.i)
  %t7 = call noalias align 16 dereferenceable_or_null(512) ptr @calloc(i64 64, i64 8)
  %t8 = icmp eq ptr %t7, null
  br i1 %t8, label %calloc.oom.1, label %vector.body2049

vector.body2049:                                  ; preds = %archx_fn_15_full_tour_speed_21_dict_and_slicing_tour.exit, %vector.body2049
  %index2050 = phi i64 [ %index.next2052, %vector.body2049 ], [ 0, %archx_fn_15_full_tour_speed_21_dict_and_slicing_tour.exit ]
  %vec.ind2051 = phi <2 x i16> [ %vec.ind.next2053, %vector.body2049 ], [ <i16 0, i16 1>, %archx_fn_15_full_tour_speed_21_dict_and_slicing_tour.exit ]
  %102 = getelementptr inbounds nuw i64, ptr %t7, i64 %index2050
  %103 = mul nuw nsw <2 x i16> %vec.ind2051, splat (i16 37)
  %104 = mul <2 x i16> %vec.ind2051, splat (i16 37)
  %105 = add nuw nsw <2 x i16> %103, splat (i16 11)
  %106 = add <2 x i16> %104, splat (i16 85)
  %107 = urem <2 x i16> %105, splat (i16 97)
  %108 = urem <2 x i16> %106, splat (i16 97)
  %109 = add nuw nsw <2 x i16> %107, splat (i16 8)
  %110 = add nuw nsw <2 x i16> %108, splat (i16 8)
  %111 = zext nneg <2 x i16> %109 to <2 x i64>
  %112 = zext nneg <2 x i16> %110 to <2 x i64>
  %113 = getelementptr inbounds nuw i8, ptr %102, i64 16
  store <2 x i64> %111, ptr %102, align 16
  store <2 x i64> %112, ptr %113, align 16
  %index.next2052 = add nuw i64 %index2050, 4
  %vec.ind.next2053 = add <2 x i16> %vec.ind2051, splat (i16 4)
  %114 = icmp eq i64 %index.next2052, 64
  br i1 %114, label %for.end.5, label %vector.body2049, !llvm.loop !15

calloc.oom.1:                                     ; preds = %archx_fn_15_full_tour_speed_21_dict_and_slicing_tour.exit
  call fastcc void @archx_oom_fail()
  unreachable

for.end.5:                                        ; preds = %vector.body2049
  %t4.i1151 = load i64, ptr %t7, align 16
  %invariant.gep2158 = getelementptr inbounds i8, ptr %t7, i64 8
  br label %foreach.body.5.i

foreach.body.5.i:                                 ; preds = %overflow.ok.15.i.1, %for.end.5
  %var.lo.5.015.i = phi i64 [ %t4.i1151, %for.end.5 ], [ %spec.select.i.1, %overflow.ok.15.i.1 ]
  %foreach.idx.15.014.i = phi i64 [ 0, %for.end.5 ], [ %t35.i.1, %overflow.ok.15.i.1 ]
  %var.total.12.013.i = phi i64 [ 0, %for.end.5 ], [ %t32.i1156.1, %overflow.ok.15.i.1 ]
  %var.hi.11.012.i = phi i64 [ %t4.i1151, %for.end.5 ], [ %var.hi.11.1.i.1, %overflow.ok.15.i.1 ]
  %t19.i1152 = getelementptr inbounds nuw i64, ptr %t7, i64 %foreach.idx.15.014.i
  %t20.i1153 = load i64, ptr %t19.i1152, align 16
  %t31.i1154 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.total.12.013.i, i64 %t20.i1153)
  %t33.i1155 = extractvalue { i64, i1 } %t31.i1154, 1
  br i1 %t33.i1155, label %overflow.add.14.i, label %overflow.ok.15.i

overflow.add.14.i:                                ; preds = %overflow.ok.15.i, %foreach.body.5.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.15.i:                                 ; preds = %foreach.body.5.i
  %t32.i1156 = extractvalue { i64, i1 } %t31.i1154, 0
  %gep2159 = getelementptr inbounds i64, ptr %invariant.gep2158, i64 %foreach.idx.15.014.i
  %t20.i1153.1 = load i64, ptr %gep2159, align 8
  %t31.i1154.1 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t32.i1156, i64 %t20.i1153.1)
  %t33.i1155.1 = extractvalue { i64, i1 } %t31.i1154.1, 1
  br i1 %t33.i1155.1, label %overflow.add.14.i, label %overflow.ok.15.i.1

overflow.ok.15.i.1:                               ; preds = %overflow.ok.15.i
  %spec.select.i = call i64 @llvm.smin.i64(i64 %t20.i1153, i64 %var.lo.5.015.i)
  %var.hi.11.1.i = call i64 @llvm.smax.i64(i64 %t20.i1153, i64 %var.hi.11.012.i)
  %var.hi.11.1.i.1 = call i64 @llvm.smax.i64(i64 %t20.i1153.1, i64 %var.hi.11.1.i)
  %spec.select.i.1 = call i64 @llvm.smin.i64(i64 %t20.i1153.1, i64 %spec.select.i)
  %t32.i1156.1 = extractvalue { i64, i1 } %t31.i1154.1, 0
  %t35.i.1 = add nuw nsw i64 %foreach.idx.15.014.i, 2
  %exitcond.not.i1157.1 = icmp eq i64 %t35.i.1, 64
  br i1 %exitcond.not.i1157.1, label %enum.body.1.i, label %foreach.body.5.i

enum.body.1.i:                                    ; preds = %overflow.ok.15.i.1, %enum.step.2.i.3
  %enum.pos.2.03.i = phi i64 [ %t19.i1161.3, %enum.step.2.i.3 ], [ 0, %overflow.ok.15.i.1 ]
  %t5.i = getelementptr inbounds nuw i64, ptr %t7, i64 %enum.pos.2.03.i
  %t6.i = load i64, ptr %t5.i, align 16
  %t8.not.i = icmp slt i64 %t6.i, 95
  br i1 %t8.not.i, label %enum.step.2.i, label %overflow.ok.8.i

overflow.ok.8.i:                                  ; preds = %enum.step.2.i.2, %enum.step.2.i.1, %enum.step.2.i, %enum.body.1.i
  %enum.pos.2.03.i.lcssa = phi i64 [ %enum.pos.2.03.i, %enum.body.1.i ], [ %t19.i1161, %enum.step.2.i ], [ %t19.i1161.1, %enum.step.2.i.1 ], [ %t19.i1161.2, %enum.step.2.i.2 ]
  %t6.i.lcssa = phi i64 [ %t6.i, %enum.body.1.i ], [ %t6.i.1, %enum.step.2.i ], [ %t6.i.2, %enum.step.2.i.1 ], [ %t6.i.3, %enum.step.2.i.2 ]
  %t10.i = mul nuw nsw i64 %enum.pos.2.03.i.lcssa, 1000
  %t13.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t10.i, i64 %t6.i.lcssa)
  %t15.i1159 = extractvalue { i64, i1 } %t13.i, 1
  br i1 %t15.i1159, label %overflow.add.9.i, label %overflow.ok.10.i

overflow.add.9.i:                                 ; preds = %overflow.ok.8.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.10.i:                                 ; preds = %overflow.ok.8.i
  %t14.i = extractvalue { i64, i1 } %t13.i, 0
  %t17.i = insertvalue { i1, i64 } { i1 true, i64 undef }, i64 %t14.i, 1
  br label %archx_fn_15_full_tour_speed_10_find_spike.exit

enum.step.2.i:                                    ; preds = %enum.body.1.i
  %t19.i1161 = or disjoint i64 %enum.pos.2.03.i, 1
  %t5.i.1 = getelementptr inbounds nuw i64, ptr %t7, i64 %t19.i1161
  %t6.i.1 = load i64, ptr %t5.i.1, align 8
  %t8.not.i.1 = icmp slt i64 %t6.i.1, 95
  br i1 %t8.not.i.1, label %enum.step.2.i.1, label %overflow.ok.8.i

enum.step.2.i.1:                                  ; preds = %enum.step.2.i
  %t19.i1161.1 = or disjoint i64 %enum.pos.2.03.i, 2
  %t5.i.2 = getelementptr inbounds nuw i64, ptr %t7, i64 %t19.i1161.1
  %t6.i.2 = load i64, ptr %t5.i.2, align 16
  %t8.not.i.2 = icmp slt i64 %t6.i.2, 95
  br i1 %t8.not.i.2, label %enum.step.2.i.2, label %overflow.ok.8.i

enum.step.2.i.2:                                  ; preds = %enum.step.2.i.1
  %t19.i1161.2 = or disjoint i64 %enum.pos.2.03.i, 3
  %t5.i.3 = getelementptr inbounds nuw i64, ptr %t7, i64 %t19.i1161.2
  %t6.i.3 = load i64, ptr %t5.i.3, align 8
  %t8.not.i.3 = icmp slt i64 %t6.i.3, 95
  br i1 %t8.not.i.3, label %enum.step.2.i.3, label %overflow.ok.8.i

enum.step.2.i.3:                                  ; preds = %enum.step.2.i.2
  %t19.i1161.3 = add nuw nsw i64 %enum.pos.2.03.i, 4
  %exitcond.not.i1162.3 = icmp eq i64 %t19.i1161.3, 64
  br i1 %exitcond.not.i1162.3, label %archx_fn_15_full_tour_speed_10_find_spike.exit, label %enum.body.1.i

archx_fn_15_full_tour_speed_10_find_spike.exit:   ; preds = %enum.step.2.i.3, %overflow.ok.10.i
  %common.ret.op.i1160 = phi { i1, i64 } [ %t17.i, %overflow.ok.10.i ], [ zeroinitializer, %enum.step.2.i.3 ]
  br label %enum.body.1.i1163

enum.body.1.i1163:                                ; preds = %enum.step.2.i1177.3, %archx_fn_15_full_tour_speed_10_find_spike.exit
  %enum.pos.2.03.i1164 = phi i64 [ 0, %archx_fn_15_full_tour_speed_10_find_spike.exit ], [ %t19.i1178.3, %enum.step.2.i1177.3 ]
  %t5.i1165 = getelementptr inbounds nuw i64, ptr %t7, i64 %enum.pos.2.03.i1164
  %t6.i1166 = load i64, ptr %t5.i1165, align 16
  %t8.not.i1167 = icmp slt i64 %t6.i1166, 999
  br i1 %t8.not.i1167, label %enum.step.2.i1177, label %overflow.ok.8.i1168

overflow.ok.8.i1168:                              ; preds = %enum.step.2.i1177.2, %enum.step.2.i1177.1, %enum.step.2.i1177, %enum.body.1.i1163
  %enum.pos.2.03.i1164.lcssa = phi i64 [ %enum.pos.2.03.i1164, %enum.body.1.i1163 ], [ %t19.i1178, %enum.step.2.i1177 ], [ %t19.i1178.1, %enum.step.2.i1177.1 ], [ %t19.i1178.2, %enum.step.2.i1177.2 ]
  %t6.i1166.lcssa = phi i64 [ %t6.i1166, %enum.body.1.i1163 ], [ %t6.i1166.1, %enum.step.2.i1177 ], [ %t6.i1166.2, %enum.step.2.i1177.1 ], [ %t6.i1166.3, %enum.step.2.i1177.2 ]
  %t10.i1169 = mul nuw nsw i64 %enum.pos.2.03.i1164.lcssa, 1000
  %t13.i1170 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t10.i1169, i64 %t6.i1166.lcssa)
  %t15.i1171 = extractvalue { i64, i1 } %t13.i1170, 1
  br i1 %t15.i1171, label %overflow.add.9.i1176, label %overflow.ok.10.i1172

overflow.add.9.i1176:                             ; preds = %overflow.ok.8.i1168
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.10.i1172:                             ; preds = %overflow.ok.8.i1168
  %t14.i1173 = extractvalue { i64, i1 } %t13.i1170, 0
  %t17.i1174 = insertvalue { i1, i64 } { i1 true, i64 undef }, i64 %t14.i1173, 1
  br label %archx_fn_15_full_tour_speed_10_find_spike.exit1180

enum.step.2.i1177:                                ; preds = %enum.body.1.i1163
  %t19.i1178 = or disjoint i64 %enum.pos.2.03.i1164, 1
  %t5.i1165.1 = getelementptr inbounds nuw i64, ptr %t7, i64 %t19.i1178
  %t6.i1166.1 = load i64, ptr %t5.i1165.1, align 8
  %t8.not.i1167.1 = icmp slt i64 %t6.i1166.1, 999
  br i1 %t8.not.i1167.1, label %enum.step.2.i1177.1, label %overflow.ok.8.i1168

enum.step.2.i1177.1:                              ; preds = %enum.step.2.i1177
  %t19.i1178.1 = or disjoint i64 %enum.pos.2.03.i1164, 2
  %t5.i1165.2 = getelementptr inbounds nuw i64, ptr %t7, i64 %t19.i1178.1
  %t6.i1166.2 = load i64, ptr %t5.i1165.2, align 16
  %t8.not.i1167.2 = icmp slt i64 %t6.i1166.2, 999
  br i1 %t8.not.i1167.2, label %enum.step.2.i1177.2, label %overflow.ok.8.i1168

enum.step.2.i1177.2:                              ; preds = %enum.step.2.i1177.1
  %t19.i1178.2 = or disjoint i64 %enum.pos.2.03.i1164, 3
  %t5.i1165.3 = getelementptr inbounds nuw i64, ptr %t7, i64 %t19.i1178.2
  %t6.i1166.3 = load i64, ptr %t5.i1165.3, align 8
  %t8.not.i1167.3 = icmp slt i64 %t6.i1166.3, 999
  br i1 %t8.not.i1167.3, label %enum.step.2.i1177.3, label %overflow.ok.8.i1168

enum.step.2.i1177.3:                              ; preds = %enum.step.2.i1177.2
  %t19.i1178.3 = add nuw nsw i64 %enum.pos.2.03.i1164, 4
  %exitcond.not.i1179.3 = icmp eq i64 %t19.i1178.3, 64
  br i1 %exitcond.not.i1179.3, label %archx_fn_15_full_tour_speed_10_find_spike.exit1180, label %enum.body.1.i1163

archx_fn_15_full_tour_speed_10_find_spike.exit1180: ; preds = %enum.step.2.i1177.3, %overflow.ok.10.i1172
  %common.ret.op.i1175 = phi { i1, i64 } [ %t17.i1174, %overflow.ok.10.i1172 ], [ zeroinitializer, %enum.step.2.i1177.3 ]
  %t51 = extractvalue { i1, i64 } %common.ret.op.i1160, 0
  br i1 %t51, label %ifexpr.then.14, label %ifexpr.merge.16

ifexpr.then.14:                                   ; preds = %archx_fn_15_full_tour_speed_10_find_spike.exit1180
  %t52 = extractvalue { i1, i64 } %common.ret.op.i1160, 1
  %t53 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t52, i64 1)
  %t55 = extractvalue { i64, i1 } %t53, 1
  br i1 %t55, label %overflow.add.17, label %overflow.ok.18

overflow.add.17:                                  ; preds = %ifexpr.then.14
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.18:                                   ; preds = %ifexpr.then.14
  %t54 = extractvalue { i64, i1 } %t53, 0
  br label %ifexpr.merge.16

ifexpr.merge.16:                                  ; preds = %archx_fn_15_full_tour_speed_10_find_spike.exit1180, %overflow.ok.18
  %ifexpr.res.56.0 = phi i64 [ %t54, %overflow.ok.18 ], [ -1, %archx_fn_15_full_tour_speed_10_find_spike.exit1180 ]
  %t50.fca.0.extract = extractvalue { i1, i64 } %common.ret.op.i1175, 0
  br i1 %t50.fca.0.extract, label %pat.opt.some.24, label %match.end.21

pat.opt.some.24:                                  ; preds = %ifexpr.merge.16
  %t50.fca.1.extract = extractvalue { i1, i64 } %common.ret.op.i1175, 1
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i)
  %n32.i = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 %t50.fca.1.extract)
  %len.i1181 = sext i32 %n32.i to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i)
  %z.i.i1182 = icmp slt i32 %n32.i, 1
  br i1 %z.i.i1182, label %archx_str_from_int.exit, label %chk_sso.i.i

oom.i.i1194:                                      ; preds = %alloc_heap.i.i1184
  call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i:                                      ; preds = %pat.opt.some.24
  %short.i.i1183 = icmp samesign ult i32 %n32.i, 13
  br i1 %short.i.i1183, label %pack_sso.i.i, label %alloc_heap.i.i1184

pack_sso.i.i:                                     ; preds = %chk_sso.i.i
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i, i8 0, i64 16, i1 false)
  store i32 %n32.i, ptr %sso.i.i, align 8
  %sso.i.i.4.sroa_idx = getelementptr inbounds nuw i8, ptr %sso.i.i, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i.4.sroa_idx, ptr nonnull readonly align 8 %buf.i, i64 %len.i1181, i1 false)
  %sso.i.i.0.sso.i.i.0.sso.i.i.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i = load i64, ptr %sso.i.i, align 8
  %sso.i.i.8.sroa_idx = getelementptr inbounds nuw i8, ptr %sso.i.i, i64 8
  %sso.i.i.8.sso.i.i.8.sso.i.i.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i = load i64, ptr %sso.i.i.8.sroa_idx, align 8
  %ss0.i.i = insertvalue %ArchxStr poison, i64 %sso.i.i.0.sso.i.i.0.sso.i.i.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i, 0
  %ss1.i.i = insertvalue %ArchxStr %ss0.i.i, i64 %sso.i.i.8.sso.i.i.8.sso.i.i.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i, 1
  br label %archx_str_from_int.exit

alloc_heap.i.i1184:                               ; preds = %chk_sso.i.i
  %hp.i.i1185 = call noalias align 16 ptr @malloc(i64 %len.i1181)
  %hnull.i.i1186 = icmp eq ptr %hp.i.i1185, null
  br i1 %hnull.i.i1186, label %oom.i.i1194, label %copy_long.i.i1187

copy_long.i.i1187:                                ; preds = %alloc_heap.i.i1184
  %hp_i.i.i1188 = ptrtoint ptr %hp.i.i1185 to i64
  %htagged.i.i1189 = or disjoint i64 %hp_i.i.i1188, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i1185, ptr nonnull readonly align 8 %buf.i, i64 %len.i1181, i1 false)
  %pref32.i.i = load i32, ptr %hp.i.i1185, align 16
  %pref64.i.i = zext i32 %pref32.i.i to i64
  %pref_sh.i.i = shl nuw i64 %pref64.i.i, 32
  %w0_out.i.i1190 = or disjoint i64 %pref_sh.i.i, %len.i1181
  %ls0.i.i1191 = insertvalue %ArchxStr poison, i64 %w0_out.i.i1190, 0
  %ls1.i.i1192 = insertvalue %ArchxStr %ls0.i.i1191, i64 %htagged.i.i1189, 1
  br label %archx_str_from_int.exit

archx_str_from_int.exit:                          ; preds = %pat.opt.some.24, %pack_sso.i.i, %copy_long.i.i1187
  %common.ret.op.i.i1193 = phi %ArchxStr [ %ss1.i.i, %pack_sso.i.i ], [ %ls1.i.i1192, %copy_long.i.i1187 ], [ zeroinitializer, %pat.opt.some.24 ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %buf.i)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %out_sso.i.sroa.6)
  %bw0.i = extractvalue %ArchxStr %common.ret.op.i.i1193, 0
  %bw1.i = extractvalue %ArchxStr %common.ret.op.i.i1193, 1
  %blen.i = and i64 %bw0.i, 4294967295
  %bz.i = icmp eq i64 %blen.i, 0
  br i1 %bz.i, label %archx_str_concat.exit.thread, label %calc_tot.i

archx_str_concat.exit.thread:                     ; preds = %archx_str_from_int.exit
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %out_sso.i.sroa.6)
  br label %match.end.21

calc_tot.i:                                       ; preds = %archx_str_from_int.exit
  %tot.i = add nuw nsw i64 %blen.i, 4
  %too_big.i = icmp samesign ugt i64 %blen.i, 2147483643
  br i1 %too_big.i, label %oom.i, label %mat_a.i

oom.i:                                            ; preds = %alloc_heap.i, %calc_tot.i
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i:                                          ; preds = %calc_tot.i
  %bshort.i = icmp samesign ult i64 %blen.i, 13
  br i1 %bshort.i, label %build.i, label %build.i.thread

build.i.thread:                                   ; preds = %mat_a.i
  %braw.i = and i64 %bw1.i, -4
  %blptr.i = inttoptr i64 %braw.i to ptr
  br label %alloc_heap.i

build.i:                                          ; preds = %mat_a.i
  %bp4.i = lshr i64 %bw0.i, 32
  %bp4_32.i = trunc nuw i64 %bp4.i to i32
  store i32 %bp4_32.i, ptr %btmp.i, align 4
  %btmp4.i = getelementptr inbounds nuw i8, ptr %btmp.i, i64 4
  store i64 %bw1.i, ptr %btmp4.i, align 4
  %fits_sso.i = icmp samesign ult i64 %blen.i, 9
  br i1 %fits_sso.i, label %archx_str_concat.exit.thread1972, label %alloc_heap.i

archx_str_concat.exit.thread1972:                 ; preds = %build.i
  store i64 0, ptr %out_sso.i.sroa.6, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 8 %out_sso.i.sroa.6, ptr nonnull align 4 %btmp.i, i64 %blen.i, i1 false)
  %out_sso.i.sroa.6.0.out_sso.i.sroa.6.0.out_sso.i.sroa.6.0.out_sso.i.sroa.6.8.rw1.i = load i64, ptr %out_sso.i.sroa.6, align 8
  %out_sso.i.sroa.0.4.insert.insert.pn1974 = or disjoint i64 %tot.i, 6875977890521939968
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %out_sso.i.sroa.6)
  br label %match.end.21

alloc_heap.i:                                     ; preds = %build.i.thread, %build.i
  %bptr.i1971 = phi ptr [ %blptr.i, %build.i.thread ], [ %btmp.i, %build.i ]
  %hp.i = call noalias align 16 ptr @malloc(i64 %tot.i)
  %hnull.i = icmp eq ptr %hp.i, null
  br i1 %hnull.i, label %oom.i, label %archx_str_concat.exit

archx_str_concat.exit:                            ; preds = %alloc_heap.i
  %hp_i.i = ptrtoint ptr %hp.i to i64
  %htagged.i = or disjoint i64 %hp_i.i, 1
  store i32 1600938358, ptr %hp.i, align 16
  %dst_b.i = getelementptr inbounds nuw i8, ptr %hp.i, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %dst_b.i, ptr nonnull align 1 %bptr.i1971, i64 %blen.i, i1 false)
  %out_sso.i.sroa.0.4.insert.insert.pn = or disjoint i64 %tot.i, 6875977890521939968
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %out_sso.i.sroa.6)
  %tag.i = and i64 %bw1.i, 1
  %owned.not.i = icmp eq i64 %tag.i, 0
  %or.cond = select i1 %bshort.i, i1 true, i1 %owned.not.i
  br i1 %or.cond, label %match.end.21, label %do_free.i

do_free.i:                                        ; preds = %archx_str_concat.exit
  %raw.i = and i64 %bw1.i, -2
  %ptr.i = inttoptr i64 %raw.i to ptr
  call void @free(ptr %ptr.i)
  br label %match.end.21

match.end.21:                                     ; preds = %archx_str_concat.exit.thread1972, %do_free.i, %archx_str_concat.exit, %archx_str_concat.exit.thread, %ifexpr.merge.16
  %var.miss_label.63.sroa.7.0 = phi i64 [ 121, %ifexpr.merge.16 ], [ 0, %archx_str_concat.exit.thread ], [ %htagged.i, %archx_str_concat.exit ], [ %htagged.i, %do_free.i ], [ %out_sso.i.sroa.6.0.out_sso.i.sroa.6.0.out_sso.i.sroa.6.0.out_sso.i.sroa.6.8.rw1.i, %archx_str_concat.exit.thread1972 ]
  %var.miss_label.63.sroa.0.0 = phi i64 [ 8390326386350358533, %ifexpr.merge.16 ], [ 6875977890521939972, %archx_str_concat.exit.thread ], [ %out_sso.i.sroa.0.4.insert.insert.pn, %archx_str_concat.exit ], [ %out_sso.i.sroa.0.4.insert.insert.pn, %do_free.i ], [ %out_sso.i.sroa.0.4.insert.insert.pn1974, %archx_str_concat.exit.thread1972 ]
  br label %mod.ok.5.i1196

mod.ok.5.i1196:                                   ; preds = %for.step.2.i1201, %match.end.21
  %var.acc.0.039.i = phi i64 [ 0, %match.end.21 ], [ %var.acc.0.1.i, %for.step.2.i1201 ]
  %for.i.1.038.i = phi i64 [ 0, %match.end.21 ], [ %t148.i, %for.step.2.i1201 ]
  %t11.lhs.trunc.i = trunc nuw nsw i64 %for.i.1.038.i to i32
  %t1124.i = urem i32 %t11.lhs.trunc.i, 5
  %115 = mul nuw nsw i32 %t11.lhs.trunc.i, 17
  %t31.lhs.trunc.i = add nuw nsw i32 %115, 3
  %t3125.i = urem i32 %t31.lhs.trunc.i, 40
  %t31.zext.i = zext nneg i32 %t3125.i to i64
  switch i32 %t1124.i, label %archx_fn_15_full_tour_speed_10_make_event.exit.i [
    i32 0, label %pat.int.ok.2.i.i
    i32 1, label %pat.int.ok.4.i.i
    i32 2, label %pat.int.ok.6.i.i
    i32 3, label %pat.int.ok.8.i.i
  ]

pat.int.ok.2.i.i:                                 ; preds = %mod.ok.5.i1196
  %t5.fca.1.0.insert.i.i = insertvalue %ArchxEnum_Event { i64 0, [2 x i64] poison }, i64 %t31.zext.i, 1, 0
  %t5.fca.1.1.insert.i.i = insertvalue %ArchxEnum_Event %t5.fca.1.0.insert.i.i, i64 0, 1, 1
  br label %archx_fn_15_full_tour_speed_10_make_event.exit.i

pat.int.ok.4.i.i:                                 ; preds = %mod.ok.5.i1196
  %116 = mul nuw nsw i32 %t11.lhs.trunc.i, 13
  %t51.lhs.trunc.i = add nuw nsw i32 %116, 7
  %t5126.i = urem i32 %t51.lhs.trunc.i, 25
  %t51.zext.i = zext nneg i32 %t5126.i to i64
  %t11.fca.1.0.insert.i.i = insertvalue %ArchxEnum_Event { i64 1, [2 x i64] poison }, i64 %t31.zext.i, 1, 0
  %t11.fca.1.1.insert.i.i = insertvalue %ArchxEnum_Event %t11.fca.1.0.insert.i.i, i64 %t51.zext.i, 1, 1
  br label %archx_fn_15_full_tour_speed_10_make_event.exit.i

pat.int.ok.6.i.i:                                 ; preds = %mod.ok.5.i1196
  %t16.fca.1.0.insert.i.i = insertvalue %ArchxEnum_Event { i64 2, [2 x i64] poison }, i64 %t31.zext.i, 1, 0
  %t16.fca.1.1.insert.i.i = insertvalue %ArchxEnum_Event %t16.fca.1.0.insert.i.i, i64 0, 1, 1
  br label %archx_fn_15_full_tour_speed_10_make_event.exit.i

pat.int.ok.8.i.i:                                 ; preds = %mod.ok.5.i1196
  %t21.fca.1.0.insert.i.i = insertvalue %ArchxEnum_Event { i64 3, [2 x i64] poison }, i64 %t31.zext.i, 1, 0
  %t21.fca.1.1.insert.i.i = insertvalue %ArchxEnum_Event %t21.fca.1.0.insert.i.i, i64 0, 1, 1
  br label %archx_fn_15_full_tour_speed_10_make_event.exit.i

archx_fn_15_full_tour_speed_10_make_event.exit.i: ; preds = %pat.int.ok.8.i.i, %pat.int.ok.6.i.i, %pat.int.ok.4.i.i, %pat.int.ok.2.i.i, %mod.ok.5.i1196
  %common.ret.op.i.i1197 = phi %ArchxEnum_Event [ %t5.fca.1.1.insert.i.i, %pat.int.ok.2.i.i ], [ %t11.fca.1.1.insert.i.i, %pat.int.ok.4.i.i ], [ %t16.fca.1.1.insert.i.i, %pat.int.ok.6.i.i ], [ %t21.fca.1.1.insert.i.i, %pat.int.ok.8.i.i ], [ { i64 4, [2 x i64] zeroinitializer }, %mod.ok.5.i1196 ]
  %t59.fca.0.extract.i = extractvalue %ArchxEnum_Event %common.ret.op.i.i1197, 0
  %t59.fca.1.0.extract.i = extractvalue %ArchxEnum_Event %common.ret.op.i.i1197, 1, 0
  %t59.fca.1.1.extract.i = extractvalue %ArchxEnum_Event %common.ret.op.i.i1197, 1, 1
  %t63.i1198 = icmp eq i64 %t59.fca.0.extract.i, 0
  %t69.i1199 = icmp sgt i64 %t59.fca.1.0.extract.i, 20
  %or.cond.i1200 = select i1 %t63.i1198, i1 %t69.i1199, i1 false
  br i1 %or.cond.i1200, label %match.body.21.i, label %match.next.19.i

match.body.21.i:                                  ; preds = %archx_fn_15_full_tour_speed_10_make_event.exit.i
  %t71.i1212 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t59.fca.1.0.extract.i, i64 %t59.fca.1.0.extract.i)
  %t73.i = extractvalue { i64, i1 } %t71.i1212, 1
  br i1 %t73.i, label %overflow.mul.23.i, label %overflow.ok.24.i

overflow.mul.23.i:                                ; preds = %match.body.21.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.24.i:                                 ; preds = %match.body.21.i
  %t72.i1213 = extractvalue { i64, i1 } %t71.i1212, 0
  %t74.i1214 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t72.i1213, i64 7)
  %t76.i1215 = extractvalue { i64, i1 } %t74.i1214, 1
  br i1 %t76.i1215, label %overflow.add.25.i, label %overflow.ok.26.i

overflow.add.25.i:                                ; preds = %overflow.ok.24.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.26.i:                                 ; preds = %overflow.ok.24.i
  %t75.i1216 = extractvalue { i64, i1 } %t74.i1214, 0
  %t77.i1217 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.acc.0.039.i, i64 %t75.i1216)
  %t79.i = extractvalue { i64, i1 } %t77.i1217, 1
  br i1 %t79.i, label %overflow.add.27.i, label %overflow.ok.28.i

overflow.add.27.i:                                ; preds = %overflow.ok.26.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.28.i:                                 ; preds = %overflow.ok.26.i
  %t78.i = extractvalue { i64, i1 } %t77.i1217, 0
  br label %for.step.2.i1201

match.next.19.i:                                  ; preds = %archx_fn_15_full_tour_speed_10_make_event.exit.i
  br i1 %t63.i1198, label %pat.enum.ok.30.i, label %match.next.29.i

pat.enum.ok.30.i:                                 ; preds = %match.next.19.i
  %t89.i = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t59.fca.1.0.extract.i, i64 3)
  %t91.i1208 = extractvalue { i64, i1 } %t89.i, 1
  br i1 %t91.i1208, label %overflow.mul.31.i, label %overflow.ok.34.i

overflow.mul.31.i:                                ; preds = %pat.enum.ok.30.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.34.i:                                 ; preds = %pat.enum.ok.30.i
  %t90.i = extractvalue { i64, i1 } %t89.i, 0
  %t9227.i = add nsw i64 %t90.i, 1
  %t95.i1209 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.acc.0.039.i, i64 %t9227.i)
  %t97.i1210 = extractvalue { i64, i1 } %t95.i1209, 1
  br i1 %t97.i1210, label %overflow.add.35.i, label %overflow.ok.36.i

overflow.add.35.i:                                ; preds = %overflow.ok.34.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.36.i:                                 ; preds = %overflow.ok.34.i
  %t96.i1211 = extractvalue { i64, i1 } %t95.i1209, 0
  br label %for.step.2.i1201

match.next.29.i:                                  ; preds = %match.next.19.i
  switch i64 %t59.fca.0.extract.i, label %for.step.2.i1201 [
    i64 1, label %pat.enum.ok.38.i
    i64 2, label %pat.or.ok.44.i
    i64 3, label %pat.or.ok.44.i
    i64 4, label %pat.enum.ok.54.i
  ]

pat.enum.ok.38.i:                                 ; preds = %match.next.29.i
  %t111.i1203 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t59.fca.1.0.extract.i, i64 %t59.fca.1.1.extract.i)
  %t113.i = extractvalue { i64, i1 } %t111.i1203, 1
  br i1 %t113.i, label %overflow.mul.39.i, label %overflow.ok.40.i

overflow.mul.39.i:                                ; preds = %pat.enum.ok.38.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.40.i:                                 ; preds = %pat.enum.ok.38.i
  %t112.i1204 = extractvalue { i64, i1 } %t111.i1203, 0
  %t114.i1205 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.acc.0.039.i, i64 %t112.i1204)
  %t116.i = extractvalue { i64, i1 } %t114.i1205, 1
  br i1 %t116.i, label %overflow.add.41.i, label %overflow.ok.42.i1206

overflow.add.41.i:                                ; preds = %overflow.ok.40.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.42.i1206:                             ; preds = %overflow.ok.40.i
  %t115.i1207 = extractvalue { i64, i1 } %t114.i1205, 0
  br label %for.step.2.i1201

pat.or.ok.44.i:                                   ; preds = %match.next.29.i, %match.next.29.i
  %117 = add i64 %t59.fca.1.0.extract.i, -2305843009213693952
  %t133.i = icmp ult i64 %117, -4611686018427387904
  br i1 %t133.i, label %overflow.mul.48.i, label %overflow.ok.51.i

overflow.mul.48.i:                                ; preds = %pat.or.ok.44.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.51.i:                                 ; preds = %pat.or.ok.44.i
  %t132.i = shl nsw i64 %t59.fca.1.0.extract.i, 2
  %t134.i = or disjoint i64 %t132.i, 2
  %t137.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.acc.0.039.i, i64 %t134.i)
  %t139.i = extractvalue { i64, i1 } %t137.i, 1
  br i1 %t139.i, label %overflow.add.52.i, label %overflow.ok.53.i

overflow.add.52.i:                                ; preds = %overflow.ok.51.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.53.i:                                 ; preds = %overflow.ok.51.i
  %t138.i = extractvalue { i64, i1 } %t137.i, 0
  br label %for.step.2.i1201

pat.enum.ok.54.i:                                 ; preds = %match.next.29.i
  %t144.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.acc.0.039.i, i64 1)
  %t146.i = extractvalue { i64, i1 } %t144.i, 1
  br i1 %t146.i, label %overflow.add.55.i, label %overflow.ok.56.i

overflow.add.55.i:                                ; preds = %pat.enum.ok.54.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.56.i:                                 ; preds = %pat.enum.ok.54.i
  %t145.i = extractvalue { i64, i1 } %t144.i, 0
  br label %for.step.2.i1201

for.step.2.i1201:                                 ; preds = %overflow.ok.56.i, %overflow.ok.53.i, %overflow.ok.42.i1206, %match.next.29.i, %overflow.ok.36.i, %overflow.ok.28.i
  %var.acc.0.1.i = phi i64 [ %t78.i, %overflow.ok.28.i ], [ %t96.i1211, %overflow.ok.36.i ], [ %t115.i1207, %overflow.ok.42.i1206 ], [ %t138.i, %overflow.ok.53.i ], [ %t145.i, %overflow.ok.56.i ], [ %var.acc.0.039.i, %match.next.29.i ]
  %t148.i = add nuw nsw i64 %for.i.1.038.i, 1
  %exitcond.not.i1202 = icmp eq i64 %t148.i, 200000
  br i1 %exitcond.not.i1202, label %archx_fn_15_full_tour_speed_15_dispatch_events.exit, label %mod.ok.5.i1196

archx_fn_15_full_tour_speed_15_dispatch_events.exit: ; preds = %for.step.2.i1201
  %t3.i1218 = call noalias align 16 dereferenceable_or_null(16000) ptr @calloc(i64 2000, i64 8)
  %t4.i1219 = icmp eq ptr %t3.i1218, null
  br i1 %t4.i1219, label %calloc.oom.3.i1264, label %overflow.ok.9.i

calloc.oom.3.i1264:                               ; preds = %archx_fn_15_full_tour_speed_15_dispatch_events.exit
  call fastcc void @archx_oom_fail()
  unreachable

overflow.ok.9.i:                                  ; preds = %archx_fn_15_full_tour_speed_15_dispatch_events.exit, %overflow.ok.9.i
  %for.i.9.0113.i = phi i64 [ %t22.i.4, %overflow.ok.9.i ], [ 0, %archx_fn_15_full_tour_speed_15_dispatch_events.exit ]
  %t18.i = mul nuw nsw i64 %for.i.9.0113.i, %for.i.9.0113.i
  %t15.i1220 = getelementptr inbounds nuw i64, ptr %t3.i1218, i64 %for.i.9.0113.i
  store i64 %t18.i, ptr %t15.i1220, align 8
  %t22.i = add nuw nsw i64 %for.i.9.0113.i, 1
  %t18.i.1 = mul nuw nsw i64 %t22.i, %t22.i
  %t15.i1220.1 = getelementptr inbounds nuw i64, ptr %t3.i1218, i64 %t22.i
  store i64 %t18.i.1, ptr %t15.i1220.1, align 8
  %t22.i.1 = add nuw nsw i64 %for.i.9.0113.i, 2
  %t18.i.2 = mul nuw nsw i64 %t22.i.1, %t22.i.1
  %t15.i1220.2 = getelementptr inbounds nuw i64, ptr %t3.i1218, i64 %t22.i.1
  store i64 %t18.i.2, ptr %t15.i1220.2, align 8
  %t22.i.2 = add nuw nsw i64 %for.i.9.0113.i, 3
  %t18.i.3 = mul nuw nsw i64 %t22.i.2, %t22.i.2
  %t15.i1220.3 = getelementptr inbounds nuw i64, ptr %t3.i1218, i64 %t22.i.2
  store i64 %t18.i.3, ptr %t15.i1220.3, align 8
  %t22.i.3 = add nuw nsw i64 %for.i.9.0113.i, 4
  %t18.i.4 = mul nuw nsw i64 %t22.i.3, %t22.i.3
  %t15.i1220.4 = getelementptr inbounds nuw i64, ptr %t3.i1218, i64 %t22.i.3
  store i64 %t18.i.4, ptr %t15.i1220.4, align 8
  %t22.i.4 = add nuw nsw i64 %for.i.9.0113.i, 5
  %exitcond.not.i1221.4 = icmp eq i64 %t22.i.4, 2000
  br i1 %exitcond.not.i1221.4, label %foreach.body.11.i.preheader, label %overflow.ok.9.i

foreach.body.11.i.preheader:                      ; preds = %overflow.ok.9.i
  %invariant.gep2160 = getelementptr inbounds i8, ptr %t3.i1218, i64 8
  br label %foreach.body.11.i

foreach.body.11.i:                                ; preds = %foreach.step.12.i.1, %foreach.body.11.i.preheader
  %var.acc.23.0115.i = phi i64 [ 0, %foreach.body.11.i.preheader ], [ %var.acc.23.1.i.1, %foreach.step.12.i.1 ]
  %foreach.idx.26.0114.i = phi i64 [ 0, %foreach.body.11.i.preheader ], [ %t53.i.1, %foreach.step.12.i.1 ]
  %t30.i = getelementptr inbounds nuw i64, ptr %t3.i1218, i64 %foreach.idx.26.0114.i
  %t31.i1222 = load i64, ptr %t30.i, align 16
  %t45.i1223 = and i64 %t31.i1222, 1
  %t46.i = icmp eq i64 %t45.i1223, 0
  br i1 %t46.i, label %if.then.16.i, label %foreach.step.12.i

if.then.16.i:                                     ; preds = %foreach.body.11.i
  %t49.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.acc.23.0115.i, i64 %t31.i1222)
  %t51.i1262 = extractvalue { i64, i1 } %t49.i, 1
  br i1 %t51.i1262, label %overflow.add.19.i, label %overflow.ok.20.i

overflow.add.19.i:                                ; preds = %if.then.16.i.1, %if.then.16.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.20.i:                                 ; preds = %if.then.16.i
  %t50.i1263 = extractvalue { i64, i1 } %t49.i, 0
  br label %foreach.step.12.i

foreach.step.12.i:                                ; preds = %overflow.ok.20.i, %foreach.body.11.i
  %var.acc.23.1.i = phi i64 [ %t50.i1263, %overflow.ok.20.i ], [ %var.acc.23.0115.i, %foreach.body.11.i ]
  %gep2161 = getelementptr inbounds i64, ptr %invariant.gep2160, i64 %foreach.idx.26.0114.i
  %t31.i1222.1 = load i64, ptr %gep2161, align 8
  %t45.i1223.1 = and i64 %t31.i1222.1, 1
  %t46.i.1 = icmp eq i64 %t45.i1223.1, 0
  br i1 %t46.i.1, label %if.then.16.i.1, label %foreach.step.12.i.1

if.then.16.i.1:                                   ; preds = %foreach.step.12.i
  %t49.i.1 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.acc.23.1.i, i64 %t31.i1222.1)
  %t51.i1262.1 = extractvalue { i64, i1 } %t49.i.1, 1
  br i1 %t51.i1262.1, label %overflow.add.19.i, label %overflow.ok.20.i.1

overflow.ok.20.i.1:                               ; preds = %if.then.16.i.1
  %t50.i1263.1 = extractvalue { i64, i1 } %t49.i.1, 0
  br label %foreach.step.12.i.1

foreach.step.12.i.1:                              ; preds = %overflow.ok.20.i.1, %foreach.step.12.i
  %var.acc.23.1.i.1 = phi i64 [ %t50.i1263.1, %overflow.ok.20.i.1 ], [ %var.acc.23.1.i, %foreach.step.12.i ]
  %t53.i.1 = add nuw nsw i64 %foreach.idx.26.0114.i, 2
  %exitcond199.not.i.1 = icmp eq i64 %t53.i.1, 2000
  br i1 %exitcond199.not.i.1, label %mod.ok.26.i, label %foreach.body.11.i

mod.ok.26.i:                                      ; preds = %foreach.step.12.i.1, %for.step.23.i.1
  %for.x.54.0117.i = phi i64 [ %t79.i1225.1, %for.step.23.i.1 ], [ 0, %foreach.step.12.i.1 ]
  %var.acc.23.2116.i = phi i64 [ %var.acc.23.3.i.1, %for.step.23.i.1 ], [ %var.acc.23.1.i.1, %foreach.step.12.i.1 ]
  %t64.lhs.trunc.i = trunc nuw nsw i64 %for.x.54.0117.i to i16
  %t6478.i = urem i16 %t64.lhs.trunc.i, 3
  %t72.i1224 = icmp eq i16 %t6478.i, 0
  br i1 %t72.i1224, label %if.then.27.i, label %for.step.23.i

if.then.27.i:                                     ; preds = %mod.ok.26.i
  %t75.i1259 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.acc.23.2116.i, i64 %for.x.54.0117.i)
  %t77.i1260 = extractvalue { i64, i1 } %t75.i1259, 1
  br i1 %t77.i1260, label %overflow.add.30.i, label %overflow.ok.31.i

overflow.add.30.i:                                ; preds = %if.then.27.i.1, %if.then.27.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.31.i:                                 ; preds = %if.then.27.i
  %t76.i1261 = extractvalue { i64, i1 } %t75.i1259, 0
  br label %for.step.23.i

for.step.23.i:                                    ; preds = %overflow.ok.31.i, %mod.ok.26.i
  %var.acc.23.3.i = phi i64 [ %t76.i1261, %overflow.ok.31.i ], [ %var.acc.23.2116.i, %mod.ok.26.i ]
  %t79.i1225 = or disjoint i64 %for.x.54.0117.i, 1
  %t64.lhs.trunc.i.1 = trunc nuw nsw i64 %t79.i1225 to i16
  %t6478.i.1 = urem i16 %t64.lhs.trunc.i.1, 3
  %t72.i1224.1 = icmp eq i16 %t6478.i.1, 0
  br i1 %t72.i1224.1, label %if.then.27.i.1, label %for.step.23.i.1

if.then.27.i.1:                                   ; preds = %for.step.23.i
  %t75.i1259.1 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.acc.23.3.i, i64 %t79.i1225)
  %t77.i1260.1 = extractvalue { i64, i1 } %t75.i1259.1, 1
  br i1 %t77.i1260.1, label %overflow.add.30.i, label %overflow.ok.31.i.1

overflow.ok.31.i.1:                               ; preds = %if.then.27.i.1
  %t76.i1261.1 = extractvalue { i64, i1 } %t75.i1259.1, 0
  br label %for.step.23.i.1

for.step.23.i.1:                                  ; preds = %overflow.ok.31.i.1, %for.step.23.i
  %var.acc.23.3.i.1 = phi i64 [ %t76.i1261.1, %overflow.ok.31.i.1 ], [ %var.acc.23.3.i, %for.step.23.i ]
  %t79.i1225.1 = add nuw nsw i64 %for.x.54.0117.i, 2
  %exitcond200.not.i.1 = icmp eq i64 %t79.i1225.1, 2000
  br i1 %exitcond200.not.i.1, label %mul.ok.33.i, label %mod.ok.26.i

mul.ok.33.i:                                      ; preds = %for.step.23.i.1
  %t94.i1226 = call noalias align 16 dereferenceable_or_null(16008) ptr @malloc(i64 16008)
  %t95.i1227 = icmp eq ptr %t94.i1226, null
  br i1 %t95.i1227, label %alloc.oom.35.i, label %for.body.37.peel.next.i

for.body.37.peel.next.i:                          ; preds = %mul.ok.33.i
  store i64 0, ptr %t94.i1226, align 16
  br label %for.body.37.i

alloc.oom.35.i:                                   ; preds = %mul.ok.33.i
  call fastcc void @archx_oom_fail()
  unreachable

for.body.37.i:                                    ; preds = %push.store.43.i, %for.body.37.peel.next.i
  %for.x.100.0121.i = phi i64 [ %t149.i, %push.store.43.i ], [ 1, %for.body.37.peel.next.i ]
  %comp.out.81.sroa.8.0119.i = phi i64 [ %comp.out.81.sroa.8.1.i, %push.store.43.i ], [ 2001, %for.body.37.peel.next.i ]
  %comp.out.81.sroa.16.0118.i = phi ptr [ %comp.out.81.sroa.16.1.i, %push.store.43.i ], [ %t94.i1226, %for.body.37.peel.next.i ]
  %t105.i = shl nuw nsw i64 %for.x.100.0121.i, 1
  %t112.i1228 = icmp slt i64 %comp.out.81.sroa.8.0119.i, 0
  %t114.i1229 = call i64 @llvm.abs.i64(i64 %comp.out.81.sroa.8.0119.i, i1 true)
  %t115.not.i = icmp samesign ult i64 %for.x.100.0121.i, %t114.i1229
  br i1 %t115.not.i, label %push.store.43.i, label %push.calc.45.i

push.calc.45.i:                                   ; preds = %for.body.37.i
  %t117.i1230 = icmp eq i64 %comp.out.81.sroa.8.0119.i, 0
  %t118.i1231 = shl nuw i64 %t114.i1229, 1
  %118 = call i64 @llvm.smin.i64(i64 %t118.i1231, i64 140737488355328)
  %t121.i1232 = select i1 %t117.i1230, i64 4, i64 %118
  %119 = add i64 %t121.i1232, -1152921504606846976
  %t124.i = icmp ult i64 %119, -2305843009213693952
  br i1 %t124.i, label %mul.oom.46.i, label %mul.ok.47.i

mul.oom.46.i:                                     ; preds = %push.calc.45.i
  call fastcc void @archx_oom_fail()
  unreachable

mul.ok.47.i:                                      ; preds = %push.calc.45.i
  %t123.i1233 = shl nsw i64 %t121.i1232, 3
  %t126.i1234 = call i64 @llvm.umax.i64(i64 %t123.i1233, i64 1)
  br i1 %t112.i1228, label %mul.ok.51.i, label %push.grow.from_heap.49.i

mul.ok.51.i:                                      ; preds = %mul.ok.47.i
  %t132.i1257 = call noalias align 16 ptr @malloc(i64 %t126.i1234)
  %t133.i1258 = icmp eq ptr %t132.i1257, null
  br i1 %t133.i1258, label %alloc.oom.53.i, label %push.reg.copy.54.i

alloc.oom.53.i:                                   ; preds = %mul.ok.51.i
  call fastcc void @archx_oom_fail()
  unreachable

push.reg.copy.54.i:                               ; preds = %mul.ok.51.i
  %t128.i = shl nuw nsw i64 %for.x.100.0121.i, 3
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(1) %t132.i1257, ptr noundef nonnull align 8 dereferenceable(1) %comp.out.81.sroa.16.0118.i, i64 %t128.i, i1 false)
  br label %push.store.43.i

push.grow.from_heap.49.i:                         ; preds = %mul.ok.47.i
  %t138.i1235 = call align 16 ptr @realloc(ptr %comp.out.81.sroa.16.0118.i, i64 %t126.i1234)
  %t139.i1236 = icmp eq ptr %t138.i1235, null
  br i1 %t139.i1236, label %realloc.oom.57.i, label %push.store.43.i

realloc.oom.57.i:                                 ; preds = %push.grow.from_heap.49.i
  call fastcc void @archx_oom_fail()
  unreachable

push.store.43.i:                                  ; preds = %push.grow.from_heap.49.i, %push.reg.copy.54.i, %for.body.37.i
  %comp.out.81.sroa.16.1.i = phi ptr [ %comp.out.81.sroa.16.0118.i, %for.body.37.i ], [ %t132.i1257, %push.reg.copy.54.i ], [ %t138.i1235, %push.grow.from_heap.49.i ]
  %comp.out.81.sroa.8.1.i = phi i64 [ %comp.out.81.sroa.8.0119.i, %for.body.37.i ], [ %t121.i1232, %push.reg.copy.54.i ], [ %t121.i1232, %push.grow.from_heap.49.i ]
  %t145.i1237 = getelementptr inbounds nuw i64, ptr %comp.out.81.sroa.16.1.i, i64 %for.x.100.0121.i
  store i64 %t105.i, ptr %t145.i1237, align 8
  %t149.i = add nuw nsw i64 %for.x.100.0121.i, 1
  %exitcond201.not.i = icmp eq i64 %t149.i, 2000
  br i1 %exitcond201.not.i, label %vector.ph2057, label %for.body.37.i, !llvm.loop !16

vector.ph2057:                                    ; preds = %push.store.43.i
  %t155.i1238 = load i64, ptr %comp.out.81.sroa.16.1.i, align 8
  %broadcast.splatinsert = insertelement <2 x i64> poison, i64 %t155.i1238, i64 0
  %broadcast.splat = shufflevector <2 x i64> %broadcast.splatinsert, <2 x i64> poison, <2 x i32> zeroinitializer
  br label %vector.body2058

vector.body2058:                                  ; preds = %vector.body2058, %vector.ph2057
  %index2059 = phi i64 [ 0, %vector.ph2057 ], [ %index.next2063, %vector.body2058 ]
  %vec.phi = phi <2 x i64> [ %broadcast.splat, %vector.ph2057 ], [ %123, %vector.body2058 ]
  %vec.phi2060 = phi <2 x i64> [ %broadcast.splat, %vector.ph2057 ], [ %124, %vector.body2058 ]
  %120 = getelementptr inbounds nuw i64, ptr %comp.out.81.sroa.16.1.i, i64 %index2059
  %121 = getelementptr inbounds nuw i8, ptr %120, i64 8
  %122 = getelementptr inbounds nuw i8, ptr %120, i64 24
  %wide.load2061 = load <2 x i64>, ptr %121, align 8
  %wide.load2062 = load <2 x i64>, ptr %122, align 8
  %123 = call <2 x i64> @llvm.smax.v2i64(<2 x i64> %wide.load2061, <2 x i64> %vec.phi)
  %124 = call <2 x i64> @llvm.smax.v2i64(<2 x i64> %wide.load2062, <2 x i64> %vec.phi2060)
  %index.next2063 = add nuw i64 %index2059, 4
  %125 = icmp eq i64 %index.next2063, 1996
  br i1 %125, label %mm.body.61.i, label %vector.body2058, !llvm.loop !18

mm.body.61.i:                                     ; preds = %vector.body2058
  %rdx.minmax = call <2 x i64> @llvm.smax.v2i64(<2 x i64> %123, <2 x i64> %124)
  %126 = call i64 @llvm.vector.reduce.smax.v2i64(<2 x i64> %rdx.minmax)
  %t160.i1239 = getelementptr inbounds nuw i8, ptr %comp.out.81.sroa.16.1.i, i64 15976
  %t161.i1240 = load i64, ptr %t160.i1239, align 8
  %t164.i = call i64 @llvm.smax.i64(i64 %t161.i1240, i64 %126)
  %t160.i1239.1 = getelementptr inbounds nuw i8, ptr %comp.out.81.sroa.16.1.i, i64 15984
  %t161.i1240.1 = load i64, ptr %t160.i1239.1, align 8
  %t164.i.1 = call i64 @llvm.smax.i64(i64 %t161.i1240.1, i64 %t164.i)
  %t160.i1239.2 = getelementptr inbounds nuw i8, ptr %comp.out.81.sroa.16.1.i, i64 15992
  %t161.i1240.2 = load i64, ptr %t160.i1239.2, align 8
  %t164.i.2 = call i64 @llvm.smax.i64(i64 %t161.i1240.2, i64 %t164.i.1)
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
  %for.x.193.0128.i = phi i64 [ %t245.i, %push.store.80.i ], [ 1, %overflow.ok.76.peel.next.i ]
  %comp.out.174.sroa.8.0126.i = phi i64 [ %comp.out.174.sroa.8.1.i, %push.store.80.i ], [ 2001, %overflow.ok.76.peel.next.i ]
  %comp.out.174.sroa.16.0125.i = phi ptr [ %comp.out.174.sroa.16.1.i, %push.store.80.i ], [ %t187.i, %overflow.ok.76.peel.next.i ]
  %t198.i = mul nuw nsw i64 %for.x.193.0128.i, 3
  %t201.i = add nuw nsw i64 %t198.i, 1
  %t208.i = icmp slt i64 %comp.out.174.sroa.8.0126.i, 0
  %t210.i = call i64 @llvm.abs.i64(i64 %comp.out.174.sroa.8.0126.i, i1 true)
  %t211.not.i = icmp samesign ult i64 %for.x.193.0128.i, %t210.i
  br i1 %t211.not.i, label %push.store.80.i, label %push.calc.82.i

push.calc.82.i:                                   ; preds = %overflow.ok.76.i
  %t213.i = icmp eq i64 %comp.out.174.sroa.8.0126.i, 0
  %t214.i = shl nuw i64 %t210.i, 1
  %127 = call i64 @llvm.smin.i64(i64 %t214.i, i64 140737488355328)
  %t217.i = select i1 %t213.i, i64 4, i64 %127
  %128 = add i64 %t217.i, -1152921504606846976
  %t220.i = icmp ult i64 %128, -2305843009213693952
  br i1 %t220.i, label %mul.oom.83.i, label %mul.ok.84.i

mul.oom.83.i:                                     ; preds = %push.calc.82.i
  call fastcc void @archx_oom_fail()
  unreachable

mul.ok.84.i:                                      ; preds = %push.calc.82.i
  %t219.i = shl nsw i64 %t217.i, 3
  %t222.i = call i64 @llvm.umax.i64(i64 %t219.i, i64 1)
  br i1 %t208.i, label %mul.ok.88.i, label %push.grow.from_heap.86.i

mul.ok.88.i:                                      ; preds = %mul.ok.84.i
  %t228.i1255 = call noalias align 16 ptr @malloc(i64 %t222.i)
  %t229.i1256 = icmp eq ptr %t228.i1255, null
  br i1 %t229.i1256, label %alloc.oom.90.i, label %push.reg.copy.91.i

alloc.oom.90.i:                                   ; preds = %mul.ok.88.i
  call fastcc void @archx_oom_fail()
  unreachable

push.reg.copy.91.i:                               ; preds = %mul.ok.88.i
  %t224.i = shl nuw nsw i64 %for.x.193.0128.i, 3
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(1) %t228.i1255, ptr noundef nonnull align 8 dereferenceable(1) %comp.out.174.sroa.16.0125.i, i64 %t224.i, i1 false)
  br label %push.store.80.i

push.grow.from_heap.86.i:                         ; preds = %mul.ok.84.i
  %t234.i = call align 16 ptr @realloc(ptr %comp.out.174.sroa.16.0125.i, i64 %t222.i)
  %t235.i = icmp eq ptr %t234.i, null
  br i1 %t235.i, label %realloc.oom.94.i, label %push.store.80.i

realloc.oom.94.i:                                 ; preds = %push.grow.from_heap.86.i
  call fastcc void @archx_oom_fail()
  unreachable

push.store.80.i:                                  ; preds = %push.grow.from_heap.86.i, %push.reg.copy.91.i, %overflow.ok.76.i
  %comp.out.174.sroa.16.1.i = phi ptr [ %comp.out.174.sroa.16.0125.i, %overflow.ok.76.i ], [ %t228.i1255, %push.reg.copy.91.i ], [ %t234.i, %push.grow.from_heap.86.i ]
  %comp.out.174.sroa.8.1.i = phi i64 [ %comp.out.174.sroa.8.0126.i, %overflow.ok.76.i ], [ %t217.i, %push.reg.copy.91.i ], [ %t217.i, %push.grow.from_heap.86.i ]
  %t241.i = getelementptr inbounds nuw i64, ptr %comp.out.174.sroa.16.1.i, i64 %for.x.193.0128.i
  store i64 %t201.i, ptr %t241.i, align 8
  %t245.i = add nuw nsw i64 %for.x.193.0128.i, 1
  %exitcond204.not.i = icmp eq i64 %t245.i, 2000
  br i1 %exitcond204.not.i, label %vector.ph2067, label %overflow.ok.76.i, !llvm.loop !19

vector.ph2067:                                    ; preds = %push.store.80.i
  %t251.i1241 = load i64, ptr %comp.out.174.sroa.16.1.i, align 8
  %broadcast.splatinsert2068 = insertelement <2 x i64> poison, i64 %t251.i1241, i64 0
  %broadcast.splat2069 = shufflevector <2 x i64> %broadcast.splatinsert2068, <2 x i64> poison, <2 x i32> zeroinitializer
  br label %vector.body2070

vector.body2070:                                  ; preds = %vector.body2070, %vector.ph2067
  %index2071 = phi i64 [ 0, %vector.ph2067 ], [ %index.next2077, %vector.body2070 ]
  %vec.phi2072 = phi <2 x i64> [ %broadcast.splat2069, %vector.ph2067 ], [ %132, %vector.body2070 ]
  %vec.phi2073 = phi <2 x i64> [ %broadcast.splat2069, %vector.ph2067 ], [ %133, %vector.body2070 ]
  %129 = getelementptr inbounds nuw i64, ptr %comp.out.174.sroa.16.1.i, i64 %index2071
  %130 = getelementptr inbounds nuw i8, ptr %129, i64 8
  %131 = getelementptr inbounds nuw i8, ptr %129, i64 24
  %wide.load2075 = load <2 x i64>, ptr %130, align 8
  %wide.load2076 = load <2 x i64>, ptr %131, align 8
  %132 = call <2 x i64> @llvm.smin.v2i64(<2 x i64> %wide.load2075, <2 x i64> %vec.phi2072)
  %133 = call <2 x i64> @llvm.smin.v2i64(<2 x i64> %wide.load2076, <2 x i64> %vec.phi2073)
  %index.next2077 = add nuw i64 %index2071, 4
  %134 = icmp eq i64 %index.next2077, 1996
  br i1 %134, label %mm.body.98.i, label %vector.body2070, !llvm.loop !20

mm.body.98.i:                                     ; preds = %vector.body2070
  %rdx.minmax2079 = call <2 x i64> @llvm.smin.v2i64(<2 x i64> %132, <2 x i64> %133)
  %135 = call i64 @llvm.vector.reduce.smin.v2i64(<2 x i64> %rdx.minmax2079)
  %t256.i1242 = getelementptr inbounds nuw i8, ptr %comp.out.174.sroa.16.1.i, i64 15976
  %t257.i = load i64, ptr %t256.i1242, align 8
  %t260.i = call i64 @llvm.smin.i64(i64 %t257.i, i64 %135)
  %t256.i1242.1 = getelementptr inbounds nuw i8, ptr %comp.out.174.sroa.16.1.i, i64 15984
  %t257.i.1 = load i64, ptr %t256.i1242.1, align 8
  %t260.i.1 = call i64 @llvm.smin.i64(i64 %t257.i.1, i64 %t260.i)
  %t256.i1242.2 = getelementptr inbounds nuw i8, ptr %comp.out.174.sroa.16.1.i, i64 15992
  %t257.i.2 = load i64, ptr %t256.i1242.2, align 8
  %t260.i.2 = call i64 @llvm.smin.i64(i64 %t257.i.2, i64 %t260.i.1)
  %t264.i = icmp sgt i64 %comp.out.174.sroa.8.1.i, 0
  br i1 %t264.i, label %drop.vec.free.100.i, label %drop.vec.done.101.i

drop.vec.free.100.i:                              ; preds = %mm.body.98.i
  call void @free(ptr nonnull %comp.out.174.sroa.16.1.i)
  br label %drop.vec.done.101.i

drop.vec.done.101.i:                              ; preds = %drop.vec.free.100.i, %mm.body.98.i
  %t266.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t171.i, i64 %t260.i.2)
  %t268.i = extractvalue { i64, i1 } %t266.i, 1
  br i1 %t268.i, label %overflow.add.102.i, label %for.cond.104.preheader.i

for.cond.104.preheader.i:                         ; preds = %drop.vec.done.101.i
  %t267.i1243 = extractvalue { i64, i1 } %t266.i, 0
  %t297.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t267.i1243, i64 2)
  %t299.i = extractvalue { i64, i1 } %t297.i, 1
  br i1 %t299.i, label %overflow.add.126.i, label %repeat.ok.128.i

overflow.add.102.i:                               ; preds = %drop.vec.done.101.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.add.126.i:                               ; preds = %for.cond.104.preheader.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

repeat.ok.128.i:                                  ; preds = %for.cond.104.preheader.i
  %t303.i1244 = call noalias align 16 dereferenceable_or_null(16000) ptr @calloc(i64 2000, i64 8)
  %t304.i1245 = icmp eq ptr %t303.i1244, null
  br i1 %t304.i1245, label %calloc.oom.131.i, label %repeat.ok.132.i

calloc.oom.131.i:                                 ; preds = %repeat.ok.128.i
  call fastcc void @archx_oom_fail()
  unreachable

repeat.ok.132.i:                                  ; preds = %repeat.ok.128.i
  %t312.i = call noalias align 16 dereferenceable_or_null(16000) ptr @calloc(i64 2000, i64 8)
  %t313.i = icmp eq ptr %t312.i, null
  br i1 %t313.i, label %calloc.oom.135.i, label %vector.body2084

vector.body2084:                                  ; preds = %repeat.ok.132.i, %vector.body2084
  %index2085 = phi i64 [ %index.next2088.1, %vector.body2084 ], [ 0, %repeat.ok.132.i ]
  %vec.ind2086 = phi <2 x i64> [ %vec.ind.next2089.1, %vector.body2084 ], [ <i64 0, i64 1>, %repeat.ok.132.i ]
  %step.add2087 = add <2 x i64> %vec.ind2086, splat (i64 2)
  %136 = getelementptr inbounds nuw i64, ptr %t303.i1244, i64 %index2085
  %137 = getelementptr inbounds nuw i8, ptr %136, i64 16
  store <2 x i64> %vec.ind2086, ptr %136, align 16
  store <2 x i64> %step.add2087, ptr %137, align 16
  %138 = sub nuw nsw <2 x i64> splat (i64 2000), %vec.ind2086
  %139 = sub <2 x i64> splat (i64 1998), %vec.ind2086
  %140 = getelementptr inbounds nuw i64, ptr %t312.i, i64 %index2085
  %141 = getelementptr inbounds nuw i8, ptr %140, i64 16
  store <2 x i64> %138, ptr %140, align 16
  store <2 x i64> %139, ptr %141, align 16
  %index.next2088 = or disjoint i64 %index2085, 4
  %vec.ind.next2089 = add <2 x i64> %vec.ind2086, splat (i64 4)
  %step.add2087.1 = add <2 x i64> %vec.ind2086, splat (i64 6)
  %142 = getelementptr inbounds nuw i64, ptr %t303.i1244, i64 %index.next2088
  %143 = getelementptr inbounds nuw i8, ptr %142, i64 16
  store <2 x i64> %vec.ind.next2089, ptr %142, align 16
  store <2 x i64> %step.add2087.1, ptr %143, align 16
  %144 = sub <2 x i64> splat (i64 1996), %vec.ind2086
  %145 = sub <2 x i64> splat (i64 1994), %vec.ind2086
  %146 = getelementptr inbounds nuw i64, ptr %t312.i, i64 %index.next2088
  %147 = getelementptr inbounds nuw i8, ptr %146, i64 16
  store <2 x i64> %144, ptr %146, align 16
  store <2 x i64> %145, ptr %147, align 16
  %index.next2088.1 = add nuw nsw i64 %index2085, 8
  %vec.ind.next2089.1 = add <2 x i64> %vec.ind2086, splat (i64 8)
  %148 = icmp eq i64 %index.next2088.1, 2000
  br i1 %148, label %zip.cond.142.preheader.i, label %vector.body2084, !llvm.loop !21

calloc.oom.135.i:                                 ; preds = %repeat.ok.132.i
  call fastcc void @archx_oom_fail()
  unreachable

zip.cond.142.preheader.i:                         ; preds = %vector.body2084
  %var.acc.23.6134.i = extractvalue { i64, i1 } %t297.i, 0
  br label %zip.body.143.i

zip.cond.142.i:                                   ; preds = %overflow.ok.147.i
  %t355.i = or disjoint i64 %zip.idx.341.0135.i, 1
  %t344.i1247.1 = getelementptr inbounds nuw i64, ptr %t303.i1244, i64 %t355.i
  %t345.i1248.1 = load i64, ptr %t344.i1247.1, align 8
  %t346.i1249.1 = getelementptr inbounds nuw i64, ptr %t312.i, i64 %t355.i
  %t347.i.1 = load i64, ptr %t346.i1249.1, align 8
  %t349.i.1 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t345.i1248.1, i64 %t347.i.1)
  %t351.i.1 = extractvalue { i64, i1 } %t349.i.1, 1
  br i1 %t351.i.1, label %overflow.mul.146.i, label %overflow.ok.147.i.1

overflow.ok.147.i.1:                              ; preds = %zip.cond.142.i
  %var.acc.23.6.i = extractvalue { i64, i1 } %t352.i1250, 0
  %t350.i.1 = extractvalue { i64, i1 } %t349.i.1, 0
  %t352.i1250.1 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.acc.23.6.i, i64 %t350.i.1)
  %t354.i.1 = extractvalue { i64, i1 } %t352.i1250.1, 1
  br i1 %t354.i.1, label %overflow.add.148.i, label %zip.cond.142.i.1

zip.cond.142.i.1:                                 ; preds = %overflow.ok.147.i.1
  %t355.i.1 = add nuw nsw i64 %zip.idx.341.0135.i, 2
  %var.acc.23.6.i.1 = extractvalue { i64, i1 } %t352.i1250.1, 0
  %exitcond208.not.i.1 = icmp eq i64 %t355.i.1, 2000
  br i1 %exitcond208.not.i.1, label %repeat.ok.150.i, label %zip.body.143.i

zip.body.143.i:                                   ; preds = %zip.cond.142.i.1, %zip.cond.142.preheader.i
  %var.acc.23.6136.i = phi i64 [ %var.acc.23.6134.i, %zip.cond.142.preheader.i ], [ %var.acc.23.6.i.1, %zip.cond.142.i.1 ]
  %zip.idx.341.0135.i = phi i64 [ 0, %zip.cond.142.preheader.i ], [ %t355.i.1, %zip.cond.142.i.1 ]
  %t344.i1247 = getelementptr inbounds nuw i64, ptr %t303.i1244, i64 %zip.idx.341.0135.i
  %t345.i1248 = load i64, ptr %t344.i1247, align 16
  %t346.i1249 = getelementptr inbounds nuw i64, ptr %t312.i, i64 %zip.idx.341.0135.i
  %t347.i = load i64, ptr %t346.i1249, align 16
  %t349.i = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t345.i1248, i64 %t347.i)
  %t351.i = extractvalue { i64, i1 } %t349.i, 1
  br i1 %t351.i, label %overflow.mul.146.i, label %overflow.ok.147.i

overflow.mul.146.i:                               ; preds = %zip.cond.142.i, %zip.body.143.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.147.i:                                ; preds = %zip.body.143.i
  %t350.i = extractvalue { i64, i1 } %t349.i, 0
  %t352.i1250 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.acc.23.6136.i, i64 %t350.i)
  %t354.i = extractvalue { i64, i1 } %t352.i1250, 1
  br i1 %t354.i, label %overflow.add.148.i, label %zip.cond.142.i

overflow.add.148.i:                               ; preds = %overflow.ok.147.i.1, %overflow.ok.147.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

repeat.ok.150.i:                                  ; preds = %zip.cond.142.i.1
  %t359.i = call noalias align 16 dereferenceable_or_null(16000) ptr @calloc(i64 2000, i64 8)
  %t360.i = icmp eq ptr %t359.i, null
  br i1 %t360.i, label %calloc.oom.153.i, label %for.body.155.i

calloc.oom.153.i:                                 ; preds = %repeat.ok.150.i
  call fastcc void @archx_oom_fail()
  unreachable

for.body.155.i:                                   ; preds = %repeat.ok.150.i, %for.body.155.i
  %for.i.365.0137.i = phi i64 [ %t390.i.1, %for.body.155.i ], [ 0, %repeat.ok.150.i ]
  %t371.i = getelementptr inbounds nuw i64, ptr %t359.i, i64 %for.i.365.0137.i
  %149 = trunc nuw nsw i64 %for.i.365.0137.i to i32
  %t381.lhs.trunc.i = mul nuw nsw i32 %149, 37
  %t38179.i = urem i32 %t381.lhs.trunc.i, 997
  %t381.zext.i = zext nneg i32 %t38179.i to i64
  store i64 %t381.zext.i, ptr %t371.i, align 16
  %t390.i = or disjoint i64 %for.i.365.0137.i, 1
  %t371.i.1 = getelementptr inbounds nuw i64, ptr %t359.i, i64 %t390.i
  %150 = trunc nuw nsw i64 %t390.i to i32
  %t381.lhs.trunc.i.1 = mul nuw nsw i32 %150, 37
  %t38179.i.1 = urem i32 %t381.lhs.trunc.i.1, 997
  %t381.zext.i.1 = zext nneg i32 %t38179.i.1 to i64
  store i64 %t381.zext.i.1, ptr %t371.i.1, align 8
  %t390.i.1 = add nuw nsw i64 %for.i.365.0137.i, 2
  %exitcond209.not.i.1 = icmp eq i64 %t390.i.1, 2000
  br i1 %exitcond209.not.i.1, label %mul.ok.163.i, label %for.body.155.i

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
  %t411.i = icmp slt i64 %sort.ins.run.409.0145.i, 1984
  br i1 %t411.i, label %sort.ins.outer.body.171.i, label %sort.pass.body.182.i

sort.ins.outer.body.171.i:                        ; preds = %sort.ins.outer.170.loopexit.i, %alloc.ok.168.i
  %sort.ins.run.409.0145.i = phi i64 [ 0, %alloc.ok.168.i ], [ %t414.i, %sort.ins.outer.170.loopexit.i ]
  %151 = call i64 @llvm.smin.i64(i64 %sort.ins.run.409.0145.i, i64 1984)
  %t414.i = add nsw i64 %151, 16
  %sort.ins.i.415.0142.i = add nsw i64 %sort.ins.run.409.0145.i, 1
  %t418143.i = icmp slt i64 %sort.ins.i.415.0142.i, %t414.i
  br i1 %t418143.i, label %sort.ins.body.174.i, label %sort.ins.outer.170.loopexit.i

sort.ins.body.174.i:                              ; preds = %sort.ins.outer.body.171.i, %sort.ins.place.179.i
  %sort.ins.i.415.0144.i = phi i64 [ %sort.ins.i.415.0.i, %sort.ins.place.179.i ], [ %sort.ins.i.415.0142.i, %sort.ins.outer.body.171.i ]
  %t420.i = shl nuw nsw i64 %sort.ins.i.415.0144.i, 3
  %t421.i = getelementptr inbounds nuw i8, ptr %t407.i, i64 %t420.i
  %sort.tmp.419.sroa.0.0.copyload32.i = load i64, ptr %t421.i, align 8
  %t424.not138.i = icmp sgt i64 %sort.ins.i.415.0144.i, %sort.ins.run.409.0145.i
  br i1 %t424.not138.i, label %sort.ins.check.177.i, label %sort.ins.place.179.i

sort.ins.check.177.i:                             ; preds = %sort.ins.body.174.i, %sort.ins.shift.178.i
  %sort.ins.j.422.0139.i = phi i64 [ %t425.i, %sort.ins.shift.178.i ], [ %sort.ins.i.415.0144.i, %sort.ins.body.174.i ]
  %t425.i = add nsw i64 %sort.ins.j.422.0139.i, -1
  %t426.i1252 = shl nuw nsw i64 %t425.i, 3
  %t427.i1253 = getelementptr inbounds nuw i8, ptr %t407.i, i64 %t426.i1252
  %t431.i = load i64, ptr %t427.i1253, align 8
  %t432.not.i = icmp slt i64 %sort.tmp.419.sroa.0.0.copyload32.i, %t431.i
  br i1 %t432.not.i, label %sort.ins.shift.178.i, label %sort.ins.place.179.loopexit.i

sort.ins.shift.178.i:                             ; preds = %sort.ins.check.177.i
  %t434.i = shl nuw nsw i64 %sort.ins.j.422.0139.i, 3
  %t435.i = getelementptr inbounds nuw i8, ptr %t407.i, i64 %t434.i
  store i64 %t431.i, ptr %t435.i, align 8
  %t424.not.i = icmp sgt i64 %t425.i, %sort.ins.run.409.0145.i
  br i1 %t424.not.i, label %sort.ins.check.177.i, label %sort.ins.place.179.loopexit.i

sort.ins.place.179.loopexit.i:                    ; preds = %sort.ins.shift.178.i, %sort.ins.check.177.i
  %sort.ins.j.422.0.lcssa.ph.i = phi i64 [ %sort.ins.run.409.0145.i, %sort.ins.shift.178.i ], [ %sort.ins.j.422.0139.i, %sort.ins.check.177.i ]
  %.pre.i1254 = shl nuw nsw i64 %sort.ins.j.422.0.lcssa.ph.i, 3
  br label %sort.ins.place.179.i

sort.ins.place.179.i:                             ; preds = %sort.ins.place.179.loopexit.i, %sort.ins.body.174.i
  %t437.pre-phi.i = phi i64 [ %.pre.i1254, %sort.ins.place.179.loopexit.i ], [ %t420.i, %sort.ins.body.174.i ]
  %t438.i = getelementptr inbounds nuw i8, ptr %t407.i, i64 %t437.pre-phi.i
  store i64 %sort.tmp.419.sroa.0.0.copyload32.i, ptr %t438.i, align 8
  %sort.ins.i.415.0.i = add nsw i64 %sort.ins.i.415.0144.i, 1
  %exitcond210.not.i = icmp eq i64 %sort.ins.i.415.0.i, %t414.i
  br i1 %exitcond210.not.i, label %sort.ins.outer.170.loopexit.i, label %sort.ins.body.174.i

sort.pass.body.182.i:                             ; preds = %sort.ins.outer.170.loopexit.i, %sort.run.done.189.i
  %sort.flip.442.0148.i = phi i1 [ %t525.i, %sort.run.done.189.i ], [ true, %sort.ins.outer.170.loopexit.i ]
  %sort.width.441.0147.i = phi i64 [ %invariant.op.i1251, %sort.run.done.189.i ], [ 16, %sort.ins.outer.170.loopexit.i ]
  %t446.i = select i1 %sort.flip.442.0148.i, ptr %t407.i, ptr %t398.i
  %t447.i = select i1 %sort.flip.442.0148.i, ptr %t398.i, ptr %t407.i
  %invariant.op.i1251 = shl i64 %sort.width.441.0147.i, 1
  br label %sort.run.body.187.i

sort.run.body.187.i:                              ; preds = %sort.run.next.188.i, %sort.pass.body.182.i
  %sort.lo.448.0146.i = phi i64 [ 0, %sort.pass.body.182.i ], [ %t454.reass.i, %sort.run.next.188.i ]
  %t451.i = add nuw nsw i64 %sort.lo.448.0146.i, %sort.width.441.0147.i
  %t453.i = call i64 @llvm.smin.i64(i64 %t451.i, i64 2000)
  %t454.reass.i = add nuw nsw i64 %sort.lo.448.0146.i, %invariant.op.i1251
  %t456.i = call i64 @llvm.smin.i64(i64 %t454.reass.i, i64 2000)
  br label %sort.m.head.190.i

sort.m.head.190.i:                                ; preds = %sort.m.store.194.i, %sort.run.body.187.i
  %sort.m.i.457.0.i = phi i64 [ %sort.lo.448.0146.i, %sort.run.body.187.i ], [ %sort.m.i.457.1.i, %sort.m.store.194.i ]
  %sort.m.j.458.0.i = phi i64 [ %t453.i, %sort.run.body.187.i ], [ %sort.m.j.458.1.i, %sort.m.store.194.i ]
  %sort.m.k.459.0.i = phi i64 [ %sort.lo.448.0146.i, %sort.run.body.187.i ], [ %t507.i, %sort.m.store.194.i ]
  %t463.i = icmp samesign uge i64 %sort.m.k.459.0.i, %t456.i
  %t464.i = icmp sge i64 %sort.m.i.457.0.i, %t453.i
  %t465.i = icmp sge i64 %sort.m.j.458.0.i, %t456.i
  %t466.i = or i1 %t464.i, %t463.i
  %t467.i = or i1 %t465.i, %t466.i
  br i1 %t467.i, label %sort.m.drain.195.i, label %sort.m.cmp.191.i

sort.m.cmp.191.i:                                 ; preds = %sort.m.head.190.i
  %t468.i = shl nuw nsw i64 %sort.m.i.457.0.i, 3
  %t469.i = getelementptr inbounds nuw i8, ptr %t446.i, i64 %t468.i
  %t471.i = load i64, ptr %t469.i, align 8
  %t472.i = shl nuw nsw i64 %sort.m.j.458.0.i, 3
  %t473.i = getelementptr inbounds nuw i8, ptr %t446.i, i64 %t472.i
  %t475.i = load i64, ptr %t473.i, align 8
  %t476.i = icmp slt i64 %t475.i, %t471.i
  %t484.i = shl nuw nsw i64 %sort.m.k.459.0.i, 3
  %t485.i = getelementptr inbounds nuw i8, ptr %t447.i, i64 %t484.i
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
  %t493.i = getelementptr inbounds nuw i8, ptr %t446.i, i64 %t492.i
  %t495.i = load i64, ptr %t493.i, align 8
  %t496.i = shl nuw nsw i64 %sort.m.j.458.0.i, 3
  %t497.i = getelementptr inbounds nuw i8, ptr %t446.i, i64 %t496.i
  %t499.i = load i64, ptr %t497.i, align 8
  %t500.i = icmp slt i64 %t499.i, %t495.i
  %t504.i = shl nuw nsw i64 %sort.m.k.459.0.i, 3
  %t505.i = getelementptr inbounds nuw i8, ptr %t447.i, i64 %t504.i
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
  %t519.i = getelementptr inbounds nuw i8, ptr %t447.i, i64 %t518.i
  %t516.i = shl nuw nsw i64 %sort.m.j.458.0.sink.i, 3
  %t517.i = getelementptr inbounds nuw i8, ptr %t446.i, i64 %t516.i
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 8 %t519.i, ptr nonnull align 8 %t517.i, i64 %t520.i, i1 false)
  br label %sort.run.next.188.i

sort.run.next.188.i:                              ; preds = %sort.run.next.188.sink.split.i, %sort.m.tail.r.202.i
  %t450.i = icmp samesign ult i64 %t454.reass.i, 2000
  br i1 %t450.i, label %sort.run.body.187.i, label %sort.run.done.189.i

sort.run.done.189.i:                              ; preds = %sort.run.next.188.i
  %t525.i = xor i1 %sort.flip.442.0148.i, true
  %t444.i = icmp ult i64 %sort.width.441.0147.i, 1000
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
  %t549.i = icmp slt i64 %sort.ins.run.547.0156.i, 1984
  br i1 %t549.i, label %sort.ins.outer.body.217.i, label %sort.pass.body.228.i

sort.ins.outer.body.217.i:                        ; preds = %sort.ins.outer.216.loopexit.i, %alloc.ok.214.i
  %sort.ins.run.547.0156.i = phi i64 [ 0, %alloc.ok.214.i ], [ %t552.i, %sort.ins.outer.216.loopexit.i ]
  %152 = call i64 @llvm.smin.i64(i64 %sort.ins.run.547.0156.i, i64 1984)
  %t552.i = add nsw i64 %152, 16
  %sort.ins.i.553.0153.i = add nsw i64 %sort.ins.run.547.0156.i, 1
  %t556154.i = icmp slt i64 %sort.ins.i.553.0153.i, %t552.i
  br i1 %t556154.i, label %sort.ins.body.220.i, label %sort.ins.outer.216.loopexit.i

sort.ins.body.220.i:                              ; preds = %sort.ins.outer.body.217.i, %sort.ins.place.225.i
  %sort.ins.i.553.0155.i = phi i64 [ %sort.ins.i.553.0.i, %sort.ins.place.225.i ], [ %sort.ins.i.553.0153.i, %sort.ins.outer.body.217.i ]
  %t557.i = shl nuw nsw i64 %sort.ins.i.553.0155.i, 3
  %t558.i = getelementptr inbounds nuw i8, ptr %t545.i, i64 %t557.i
  %sort.tmp.419.sroa.0.0.copyload34.i = load i64, ptr %t558.i, align 8
  %t561.not149.i = icmp sgt i64 %sort.ins.i.553.0155.i, %sort.ins.run.547.0156.i
  br i1 %t561.not149.i, label %sort.ins.check.223.i, label %sort.ins.place.225.i

sort.ins.check.223.i:                             ; preds = %sort.ins.body.220.i, %sort.ins.shift.224.i
  %sort.ins.j.559.0150.i = phi i64 [ %t562.i, %sort.ins.shift.224.i ], [ %sort.ins.i.553.0155.i, %sort.ins.body.220.i ]
  %t562.i = add nsw i64 %sort.ins.j.559.0150.i, -1
  %t563.i = shl nuw nsw i64 %t562.i, 3
  %t564.i = getelementptr inbounds nuw i8, ptr %t545.i, i64 %t563.i
  %t568.i = load i64, ptr %t564.i, align 8
  %t569.not.i = icmp sgt i64 %sort.tmp.419.sroa.0.0.copyload34.i, %t568.i
  br i1 %t569.not.i, label %sort.ins.shift.224.i, label %sort.ins.place.225.loopexit.i

sort.ins.shift.224.i:                             ; preds = %sort.ins.check.223.i
  %t571.i = shl nuw nsw i64 %sort.ins.j.559.0150.i, 3
  %t572.i = getelementptr inbounds nuw i8, ptr %t545.i, i64 %t571.i
  store i64 %t568.i, ptr %t572.i, align 8
  %t561.not.i = icmp sgt i64 %t562.i, %sort.ins.run.547.0156.i
  br i1 %t561.not.i, label %sort.ins.check.223.i, label %sort.ins.place.225.loopexit.i

sort.ins.place.225.loopexit.i:                    ; preds = %sort.ins.shift.224.i, %sort.ins.check.223.i
  %sort.ins.j.559.0.lcssa.ph.i = phi i64 [ %sort.ins.run.547.0156.i, %sort.ins.shift.224.i ], [ %sort.ins.j.559.0150.i, %sort.ins.check.223.i ]
  %.pre218.i = shl nuw nsw i64 %sort.ins.j.559.0.lcssa.ph.i, 3
  br label %sort.ins.place.225.i

sort.ins.place.225.i:                             ; preds = %sort.ins.place.225.loopexit.i, %sort.ins.body.220.i
  %t574.pre-phi.i = phi i64 [ %.pre218.i, %sort.ins.place.225.loopexit.i ], [ %t557.i, %sort.ins.body.220.i ]
  %t575.i = getelementptr inbounds nuw i8, ptr %t545.i, i64 %t574.pre-phi.i
  store i64 %sort.tmp.419.sroa.0.0.copyload34.i, ptr %t575.i, align 8
  %sort.ins.i.553.0.i = add nsw i64 %sort.ins.i.553.0155.i, 1
  %exitcond211.not.i = icmp eq i64 %sort.ins.i.553.0.i, %t552.i
  br i1 %exitcond211.not.i, label %sort.ins.outer.216.loopexit.i, label %sort.ins.body.220.i

sort.pass.body.228.i:                             ; preds = %sort.ins.outer.216.loopexit.i, %sort.run.done.235.i
  %sort.flip.579.0160.i = phi i1 [ %t662.i, %sort.run.done.235.i ], [ true, %sort.ins.outer.216.loopexit.i ]
  %sort.width.578.0159.i = phi i64 [ %invariant.op157.i, %sort.run.done.235.i ], [ 16, %sort.ins.outer.216.loopexit.i ]
  %t583.i = select i1 %sort.flip.579.0160.i, ptr %t545.i, ptr %t536.i
  %t584.i = select i1 %sort.flip.579.0160.i, ptr %t536.i, ptr %t545.i
  %invariant.op157.i = shl i64 %sort.width.578.0159.i, 1
  br label %sort.run.body.233.i

sort.run.body.233.i:                              ; preds = %sort.run.next.234.i, %sort.pass.body.228.i
  %sort.lo.585.0158.i = phi i64 [ 0, %sort.pass.body.228.i ], [ %t591.reass.i, %sort.run.next.234.i ]
  %t588.i = add nuw nsw i64 %sort.lo.585.0158.i, %sort.width.578.0159.i
  %t590.i = call i64 @llvm.smin.i64(i64 %t588.i, i64 2000)
  %t591.reass.i = add nuw nsw i64 %sort.lo.585.0158.i, %invariant.op157.i
  %t593.i = call i64 @llvm.smin.i64(i64 %t591.reass.i, i64 2000)
  br label %sort.m.head.236.i

sort.m.head.236.i:                                ; preds = %sort.m.store.240.i, %sort.run.body.233.i
  %sort.m.i.594.0.i = phi i64 [ %sort.lo.585.0158.i, %sort.run.body.233.i ], [ %sort.m.i.594.1.i, %sort.m.store.240.i ]
  %sort.m.j.595.0.i = phi i64 [ %t590.i, %sort.run.body.233.i ], [ %sort.m.j.595.1.i, %sort.m.store.240.i ]
  %sort.m.k.596.0.i = phi i64 [ %sort.lo.585.0158.i, %sort.run.body.233.i ], [ %t644.i, %sort.m.store.240.i ]
  %t600.i = icmp samesign uge i64 %sort.m.k.596.0.i, %t593.i
  %t601.i = icmp sge i64 %sort.m.i.594.0.i, %t590.i
  %t602.i = icmp sge i64 %sort.m.j.595.0.i, %t593.i
  %t603.i = or i1 %t601.i, %t600.i
  %t604.i = or i1 %t602.i, %t603.i
  br i1 %t604.i, label %sort.m.drain.241.i, label %sort.m.cmp.237.i

sort.m.cmp.237.i:                                 ; preds = %sort.m.head.236.i
  %t605.i = shl nuw nsw i64 %sort.m.i.594.0.i, 3
  %t606.i = getelementptr inbounds nuw i8, ptr %t583.i, i64 %t605.i
  %t608.i = load i64, ptr %t606.i, align 8
  %t609.i = shl nuw nsw i64 %sort.m.j.595.0.i, 3
  %t610.i = getelementptr inbounds nuw i8, ptr %t583.i, i64 %t609.i
  %t612.i = load i64, ptr %t610.i, align 8
  %t613.i = icmp sgt i64 %t612.i, %t608.i
  %t621.i = shl nuw nsw i64 %sort.m.k.596.0.i, 3
  %t622.i = getelementptr inbounds nuw i8, ptr %t584.i, i64 %t621.i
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
  %t630.i = getelementptr inbounds nuw i8, ptr %t583.i, i64 %t629.i
  %t632.i = load i64, ptr %t630.i, align 8
  %t633.i = shl nuw nsw i64 %sort.m.j.595.0.i, 3
  %t634.i = getelementptr inbounds nuw i8, ptr %t583.i, i64 %t633.i
  %t636.i = load i64, ptr %t634.i, align 8
  %t637.i = icmp sgt i64 %t636.i, %t632.i
  %t641.i = shl nuw nsw i64 %sort.m.k.596.0.i, 3
  %t642.i = getelementptr inbounds nuw i8, ptr %t584.i, i64 %t641.i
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
  %t656.i = getelementptr inbounds nuw i8, ptr %t584.i, i64 %t655.i
  %t653.i = shl nuw nsw i64 %sort.m.j.595.0.sink.i, 3
  %t654.i = getelementptr inbounds nuw i8, ptr %t583.i, i64 %t653.i
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 8 %t656.i, ptr nonnull align 8 %t654.i, i64 %t657.i, i1 false)
  br label %sort.run.next.234.i

sort.run.next.234.i:                              ; preds = %sort.run.next.234.sink.split.i, %sort.m.tail.r.248.i
  %t587.i = icmp samesign ult i64 %t591.reass.i, 2000
  br i1 %t587.i, label %sort.run.body.233.i, label %sort.run.done.235.i

sort.run.done.235.i:                              ; preds = %sort.run.next.234.i
  %t662.i = xor i1 %sort.flip.579.0160.i, true
  %t581.i = icmp ult i64 %sort.width.578.0159.i, 1000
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
  %sort.fill.i.685.0161.i = phi i64 [ %t697.i.1, %overflow.ok.266.i.1 ], [ 0, %alloc.ok.256.i ]
  %t688.i = getelementptr inbounds nuw i64, ptr %t673.i, i64 %sort.fill.i.685.0161.i
  %t689.i = load i64, ptr %t688.i, align 16
  %t690.i = call { i64, i1 } @llvm.ssub.with.overflow.i64(i64 0, i64 %t689.i)
  %t692.i = extractvalue { i64, i1 } %t690.i, 1
  br i1 %t692.i, label %overflow.neg.265.i, label %overflow.ok.266.i

overflow.neg.265.i:                               ; preds = %overflow.ok.266.i, %sort.fill.body.263.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.266.i:                                ; preds = %sort.fill.body.263.i
  %t691.i = extractvalue { i64, i1 } %t690.i, 0
  %t693.i = shl nuw nsw i64 %sort.fill.i.685.0161.i, 4
  %t694.i = getelementptr inbounds nuw i8, ptr %t683.i, i64 %t693.i
  store i64 %t691.i, ptr %t694.i, align 16
  %t696.i = getelementptr inbounds nuw i8, ptr %t694.i, i64 8
  store i64 %sort.fill.i.685.0161.i, ptr %t696.i, align 8
  %t697.i = or disjoint i64 %sort.fill.i.685.0161.i, 1
  %t688.i.1 = getelementptr inbounds nuw i64, ptr %t673.i, i64 %t697.i
  %t689.i.1 = load i64, ptr %t688.i.1, align 8
  %t690.i.1 = call { i64, i1 } @llvm.ssub.with.overflow.i64(i64 0, i64 %t689.i.1)
  %t692.i.1 = extractvalue { i64, i1 } %t690.i.1, 1
  br i1 %t692.i.1, label %overflow.neg.265.i, label %overflow.ok.266.i.1

overflow.ok.266.i.1:                              ; preds = %overflow.ok.266.i
  %t691.i.1 = extractvalue { i64, i1 } %t690.i.1, 0
  %t693.i.1 = shl nuw nsw i64 %t697.i, 4
  %t694.i.1 = getelementptr inbounds nuw i8, ptr %t683.i, i64 %t693.i.1
  store i64 %t691.i.1, ptr %t694.i.1, align 16
  %t696.i.1 = getelementptr inbounds nuw i8, ptr %t694.i.1, i64 8
  store i64 %t697.i, ptr %t696.i.1, align 8
  %t697.i.1 = add nuw nsw i64 %sort.fill.i.685.0161.i, 2
  %exitcond212.not.i.1 = icmp eq i64 %t697.i.1, 2000
  br i1 %exitcond212.not.i.1, label %sort.fill.end.264.i, label %sort.fill.body.263.i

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
  %t703.i = icmp slt i64 %sort.ins.run.701.0169.i, 1984
  br i1 %t703.i, label %sort.ins.outer.body.270.i, label %sort.pass.body.281.i

sort.ins.outer.body.270.i:                        ; preds = %sort.ins.outer.269.loopexit.i, %alloc.ok.267.i
  %sort.ins.run.701.0169.i = phi i64 [ 0, %alloc.ok.267.i ], [ %t706.i, %sort.ins.outer.269.loopexit.i ]
  %153 = call i64 @llvm.smin.i64(i64 %sort.ins.run.701.0169.i, i64 1984)
  %t706.i = add nsw i64 %153, 16
  %sort.ins.i.707.0166.i = add nsw i64 %sort.ins.run.701.0169.i, 1
  %t710167.i = icmp slt i64 %sort.ins.i.707.0166.i, %t706.i
  br i1 %t710167.i, label %sort.ins.body.273.i, label %sort.ins.outer.269.loopexit.i

sort.ins.body.273.i:                              ; preds = %sort.ins.outer.body.270.i, %sort.ins.place.278.i
  %sort.ins.i.707.0168.i = phi i64 [ %sort.ins.i.707.0.i, %sort.ins.place.278.i ], [ %sort.ins.i.707.0166.i, %sort.ins.outer.body.270.i ]
  %t711.i = shl nuw nsw i64 %sort.ins.i.707.0168.i, 4
  %t712.i = getelementptr inbounds nuw i8, ptr %t699.i, i64 %t711.i
  %sort.tmp.419.sroa.0.0.copyload.i = load i64, ptr %t712.i, align 16
  %sort.tmp.419.sroa.12.0.t712.sroa_idx.i = getelementptr inbounds nuw i8, ptr %t712.i, i64 8
  %sort.tmp.419.sroa.12.0.copyload.i = load i64, ptr %sort.tmp.419.sroa.12.0.t712.sroa_idx.i, align 8
  %t715.not162.i = icmp sgt i64 %sort.ins.i.707.0168.i, %sort.ins.run.701.0169.i
  br i1 %t715.not162.i, label %sort.ins.check.276.i, label %sort.ins.place.278.i

sort.ins.check.276.i:                             ; preds = %sort.ins.body.273.i, %sort.ins.shift.277.i
  %sort.ins.j.713.0163.i = phi i64 [ %t716.i, %sort.ins.shift.277.i ], [ %sort.ins.i.707.0168.i, %sort.ins.body.273.i ]
  %t716.i = add nsw i64 %sort.ins.j.713.0163.i, -1
  %t717.i = shl nuw nsw i64 %t716.i, 4
  %t718.i = getelementptr inbounds nuw i8, ptr %t699.i, i64 %t717.i
  %t722.i = load i64, ptr %t718.i, align 16
  %t723.i = icmp sge i64 %sort.tmp.419.sroa.0.0.copyload.i, %t722.i
  %t724.i = icmp ne i64 %sort.tmp.419.sroa.0.0.copyload.i, %t722.i
  %t727.i = getelementptr inbounds nuw i8, ptr %t718.i, i64 8
  %t728.i = load i64, ptr %t727.i, align 8
  %t729.i = icmp sge i64 %sort.tmp.419.sroa.12.0.copyload.i, %t728.i
  %t730.not77.i = or i1 %t724.i, %t729.i
  %t731.not.i = and i1 %t723.i, %t730.not77.i
  br i1 %t731.not.i, label %sort.ins.place.278.loopexit.i, label %sort.ins.shift.277.i

sort.ins.shift.277.i:                             ; preds = %sort.ins.check.276.i
  %t733.i = shl nuw nsw i64 %sort.ins.j.713.0163.i, 4
  %t734.i = getelementptr inbounds nuw i8, ptr %t699.i, i64 %t733.i
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(16) %t734.i, ptr noundef nonnull align 16 dereferenceable(16) %t718.i, i64 16, i1 false)
  %t715.not.i = icmp sgt i64 %t716.i, %sort.ins.run.701.0169.i
  br i1 %t715.not.i, label %sort.ins.check.276.i, label %sort.ins.place.278.loopexit.i

sort.ins.place.278.loopexit.i:                    ; preds = %sort.ins.shift.277.i, %sort.ins.check.276.i
  %sort.ins.j.713.0.lcssa.ph.i = phi i64 [ %sort.ins.run.701.0169.i, %sort.ins.shift.277.i ], [ %sort.ins.j.713.0163.i, %sort.ins.check.276.i ]
  %.pre219.i = shl nuw nsw i64 %sort.ins.j.713.0.lcssa.ph.i, 4
  br label %sort.ins.place.278.i

sort.ins.place.278.i:                             ; preds = %sort.ins.place.278.loopexit.i, %sort.ins.body.273.i
  %t736.pre-phi.i = phi i64 [ %.pre219.i, %sort.ins.place.278.loopexit.i ], [ %t711.i, %sort.ins.body.273.i ]
  %t737.i = getelementptr inbounds nuw i8, ptr %t699.i, i64 %t736.pre-phi.i
  store i64 %sort.tmp.419.sroa.0.0.copyload.i, ptr %t737.i, align 16
  %sort.tmp.419.sroa.12.0.t737.sroa_idx.i = getelementptr inbounds nuw i8, ptr %t737.i, i64 8
  store i64 %sort.tmp.419.sroa.12.0.copyload.i, ptr %sort.tmp.419.sroa.12.0.t737.sroa_idx.i, align 8
  %sort.ins.i.707.0.i = add nsw i64 %sort.ins.i.707.0168.i, 1
  %exitcond213.not.i = icmp eq i64 %sort.ins.i.707.0.i, %t706.i
  br i1 %exitcond213.not.i, label %sort.ins.outer.269.loopexit.i, label %sort.ins.body.273.i

sort.pass.body.281.i:                             ; preds = %sort.ins.outer.269.loopexit.i, %sort.run.done.288.i
  %sort.flip.741.0173.i = phi i1 [ %t840.i, %sort.run.done.288.i ], [ true, %sort.ins.outer.269.loopexit.i ]
  %sort.width.740.0172.i = phi i64 [ %invariant.op170.i, %sort.run.done.288.i ], [ 16, %sort.ins.outer.269.loopexit.i ]
  %t745.i = select i1 %sort.flip.741.0173.i, ptr %t699.i, ptr %t683.i
  %t746.i = select i1 %sort.flip.741.0173.i, ptr %t683.i, ptr %t699.i
  %invariant.op170.i = shl i64 %sort.width.740.0172.i, 1
  br label %sort.run.body.286.i

sort.run.body.286.i:                              ; preds = %sort.run.next.287.i, %sort.pass.body.281.i
  %sort.lo.747.0171.i = phi i64 [ 0, %sort.pass.body.281.i ], [ %t753.reass.i, %sort.run.next.287.i ]
  %t750.i = add nuw nsw i64 %sort.lo.747.0171.i, %sort.width.740.0172.i
  %t752.i = call i64 @llvm.smin.i64(i64 %t750.i, i64 2000)
  %t753.reass.i = add nuw nsw i64 %sort.lo.747.0171.i, %invariant.op170.i
  %t755.i = call i64 @llvm.smin.i64(i64 %t753.reass.i, i64 2000)
  br label %sort.m.head.289.i

sort.m.head.289.i:                                ; preds = %sort.m.store.293.i, %sort.run.body.286.i
  %sort.m.i.756.0.i = phi i64 [ %sort.lo.747.0171.i, %sort.run.body.286.i ], [ %sort.m.i.756.1.i, %sort.m.store.293.i ]
  %sort.m.j.757.0.i = phi i64 [ %t752.i, %sort.run.body.286.i ], [ %sort.m.j.757.1.i, %sort.m.store.293.i ]
  %sort.m.k.758.0.i = phi i64 [ %sort.lo.747.0171.i, %sort.run.body.286.i ], [ %t822.i, %sort.m.store.293.i ]
  %t762.i = icmp samesign uge i64 %sort.m.k.758.0.i, %t755.i
  %t763.i = icmp sge i64 %sort.m.i.756.0.i, %t752.i
  %t764.i = icmp sge i64 %sort.m.j.757.0.i, %t755.i
  %t765.i = or i1 %t763.i, %t762.i
  %t766.i = or i1 %t764.i, %t765.i
  br i1 %t766.i, label %sort.m.drain.294.i, label %sort.m.cmp.290.i

sort.m.cmp.290.i:                                 ; preds = %sort.m.head.289.i
  %t767.i = shl nuw nsw i64 %sort.m.i.756.0.i, 4
  %t768.i = getelementptr inbounds nuw i8, ptr %t745.i, i64 %t767.i
  %t770.i = load i64, ptr %t768.i, align 16
  %t771.i = shl nuw nsw i64 %sort.m.j.757.0.i, 4
  %t772.i = getelementptr inbounds nuw i8, ptr %t745.i, i64 %t771.i
  %t774.i = load i64, ptr %t772.i, align 16
  %t775.i = icmp slt i64 %t774.i, %t770.i
  %t776.i = icmp eq i64 %t774.i, %t770.i
  %t777.i = getelementptr inbounds nuw i8, ptr %t772.i, i64 8
  %t778.i = load i64, ptr %t777.i, align 8
  %t779.i = getelementptr inbounds nuw i8, ptr %t768.i, i64 8
  %t780.i = load i64, ptr %t779.i, align 8
  %t781.i = icmp slt i64 %t778.i, %t780.i
  %t782.i = and i1 %t776.i, %t781.i
  %t783.i = or i1 %t775.i, %t782.i
  %t791.i = shl nuw nsw i64 %sort.m.k.758.0.i, 4
  %t792.i = getelementptr inbounds nuw i8, ptr %t746.i, i64 %t791.i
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
  %t800.i = getelementptr inbounds nuw i8, ptr %t745.i, i64 %t799.i
  %t802.i = load i64, ptr %t800.i, align 16
  %t803.i = shl nuw nsw i64 %sort.m.j.757.0.i, 4
  %t804.i = getelementptr inbounds nuw i8, ptr %t745.i, i64 %t803.i
  %t806.i = load i64, ptr %t804.i, align 16
  %t807.i = icmp slt i64 %t806.i, %t802.i
  %t808.i = icmp eq i64 %t806.i, %t802.i
  %t809.i = getelementptr inbounds nuw i8, ptr %t804.i, i64 8
  %t810.i = load i64, ptr %t809.i, align 8
  %t811.i = getelementptr inbounds nuw i8, ptr %t800.i, i64 8
  %t812.i = load i64, ptr %t811.i, align 8
  %t813.i = icmp slt i64 %t810.i, %t812.i
  %t814.i = and i1 %t808.i, %t813.i
  %t815.i = or i1 %t807.i, %t814.i
  %t819.i = shl nuw nsw i64 %sort.m.k.758.0.i, 4
  %t820.i = getelementptr inbounds nuw i8, ptr %t746.i, i64 %t819.i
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
  %t834.i = getelementptr inbounds nuw i8, ptr %t746.i, i64 %t833.i
  %t831.i = shl nuw nsw i64 %sort.m.j.757.0.sink.i, 4
  %t832.i = getelementptr inbounds nuw i8, ptr %t745.i, i64 %t831.i
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %t834.i, ptr nonnull align 16 %t832.i, i64 %t835.i, i1 false)
  br label %sort.run.next.287.i

sort.run.next.287.i:                              ; preds = %sort.run.next.287.sink.split.i, %sort.m.tail.r.301.i
  %t749.i = icmp samesign ult i64 %t753.reass.i, 2000
  br i1 %t749.i, label %sort.run.body.286.i, label %sort.run.done.288.i

sort.run.done.288.i:                              ; preds = %sort.run.next.287.i
  %t840.i = xor i1 %sort.flip.741.0173.i, true
  %t743.i = icmp ult i64 %sort.width.740.0172.i, 1000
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
  %invariant.gep.i = getelementptr inbounds nuw i8, ptr %t683.i, i64 8
  br label %sort.gather.body.310.i

sort.gather.body.310.i:                           ; preds = %sort.gather.body.310.i, %alloc.ok.307.i
  %sort.gather.i.846.0174.i = phi i64 [ 0, %alloc.ok.307.i ], [ %t857.i.1, %sort.gather.body.310.i ]
  %t849.i = shl nuw nsw i64 %sort.gather.i.846.0174.i, 4
  %gep.i = getelementptr inbounds nuw i8, ptr %invariant.gep.i, i64 %t849.i
  %t852.i = load i64, ptr %gep.i, align 8
  %t853.i = shl nuw nsw i64 %t852.i, 3
  %t854.i = getelementptr inbounds nuw i8, ptr %t844.i, i64 %t853.i
  %t855.i = shl nuw nsw i64 %sort.gather.i.846.0174.i, 3
  %t856.i = getelementptr inbounds nuw i8, ptr %t673.i, i64 %t855.i
  %154 = load i64, ptr %t854.i, align 16
  store i64 %154, ptr %t856.i, align 16
  %t857.i = or disjoint i64 %sort.gather.i.846.0174.i, 1
  %t849.i.1 = shl nuw nsw i64 %t857.i, 4
  %gep.i.1 = getelementptr inbounds nuw i8, ptr %invariant.gep.i, i64 %t849.i.1
  %t852.i.1 = load i64, ptr %gep.i.1, align 8
  %t853.i.1 = shl nuw nsw i64 %t852.i.1, 3
  %t854.i.1 = getelementptr inbounds nuw i8, ptr %t844.i, i64 %t853.i.1
  %t855.i.1 = shl nuw nsw i64 %t857.i, 3
  %t856.i.1 = getelementptr inbounds nuw i8, ptr %t673.i, i64 %t855.i.1
  %155 = load i64, ptr %t854.i.1, align 16
  store i64 %155, ptr %t856.i.1, align 8
  %t857.i.1 = add nuw nsw i64 %sort.gather.i.846.0174.i, 2
  %exitcond214.not.i.1 = icmp eq i64 %t857.i.1, 2000
  br i1 %exitcond214.not.i.1, label %sort.gather.end.311.i, label %sort.gather.body.310.i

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
  %t879.i = icmp slt i64 %sort.ins.run.877.0182.i, 1984
  br i1 %t879.i, label %sort.ins.outer.body.321.i, label %sort.pass.body.332.i

sort.ins.outer.body.321.i:                        ; preds = %sort.ins.outer.320.loopexit.i, %alloc.ok.318.i
  %sort.ins.run.877.0182.i = phi i64 [ 0, %alloc.ok.318.i ], [ %t882.i, %sort.ins.outer.320.loopexit.i ]
  %156 = call i64 @llvm.smin.i64(i64 %sort.ins.run.877.0182.i, i64 1984)
  %t882.i = add nsw i64 %156, 16
  %sort.ins.i.883.0179.i = add nsw i64 %sort.ins.run.877.0182.i, 1
  %t886180.i = icmp slt i64 %sort.ins.i.883.0179.i, %t882.i
  br i1 %t886180.i, label %sort.ins.body.324.i, label %sort.ins.outer.320.loopexit.i

sort.ins.body.324.i:                              ; preds = %sort.ins.outer.body.321.i, %sort.ins.place.329.i
  %sort.ins.i.883.0181.i = phi i64 [ %sort.ins.i.883.0.i, %sort.ins.place.329.i ], [ %sort.ins.i.883.0179.i, %sort.ins.outer.body.321.i ]
  %t887.i = shl nuw nsw i64 %sort.ins.i.883.0181.i, 3
  %t888.i = getelementptr inbounds nuw i8, ptr %t875.i, i64 %t887.i
  %sort.tmp.419.sroa.0.0.copyload36.i = load i64, ptr %t888.i, align 8
  %t891.not175.i = icmp sgt i64 %sort.ins.i.883.0181.i, %sort.ins.run.877.0182.i
  br i1 %t891.not175.i, label %sort.ins.check.327.i, label %sort.ins.place.329.i

sort.ins.check.327.i:                             ; preds = %sort.ins.body.324.i, %sort.ins.shift.328.i
  %sort.ins.j.889.0176.i = phi i64 [ %t892.i, %sort.ins.shift.328.i ], [ %sort.ins.i.883.0181.i, %sort.ins.body.324.i ]
  %t892.i = add nsw i64 %sort.ins.j.889.0176.i, -1
  %t893.i = shl nuw nsw i64 %t892.i, 3
  %t894.i = getelementptr inbounds nuw i8, ptr %t875.i, i64 %t893.i
  %t898.i = load i64, ptr %t894.i, align 8
  %t899.not.i = icmp slt i64 %sort.tmp.419.sroa.0.0.copyload36.i, %t898.i
  br i1 %t899.not.i, label %sort.ins.shift.328.i, label %sort.ins.place.329.loopexit.i

sort.ins.shift.328.i:                             ; preds = %sort.ins.check.327.i
  %t901.i = shl nuw nsw i64 %sort.ins.j.889.0176.i, 3
  %t902.i = getelementptr inbounds nuw i8, ptr %t875.i, i64 %t901.i
  store i64 %t898.i, ptr %t902.i, align 8
  %t891.not.i = icmp sgt i64 %t892.i, %sort.ins.run.877.0182.i
  br i1 %t891.not.i, label %sort.ins.check.327.i, label %sort.ins.place.329.loopexit.i

sort.ins.place.329.loopexit.i:                    ; preds = %sort.ins.shift.328.i, %sort.ins.check.327.i
  %sort.ins.j.889.0.lcssa.ph.i = phi i64 [ %sort.ins.run.877.0182.i, %sort.ins.shift.328.i ], [ %sort.ins.j.889.0176.i, %sort.ins.check.327.i ]
  %.pre220.i = shl nuw nsw i64 %sort.ins.j.889.0.lcssa.ph.i, 3
  br label %sort.ins.place.329.i

sort.ins.place.329.i:                             ; preds = %sort.ins.place.329.loopexit.i, %sort.ins.body.324.i
  %t904.pre-phi.i = phi i64 [ %.pre220.i, %sort.ins.place.329.loopexit.i ], [ %t887.i, %sort.ins.body.324.i ]
  %t905.i = getelementptr inbounds nuw i8, ptr %t875.i, i64 %t904.pre-phi.i
  store i64 %sort.tmp.419.sroa.0.0.copyload36.i, ptr %t905.i, align 8
  %sort.ins.i.883.0.i = add nsw i64 %sort.ins.i.883.0181.i, 1
  %exitcond215.not.i = icmp eq i64 %sort.ins.i.883.0.i, %t882.i
  br i1 %exitcond215.not.i, label %sort.ins.outer.320.loopexit.i, label %sort.ins.body.324.i

sort.pass.body.332.i:                             ; preds = %sort.ins.outer.320.loopexit.i, %sort.run.done.339.i
  %sort.flip.909.0186.i = phi i1 [ %t992.i, %sort.run.done.339.i ], [ true, %sort.ins.outer.320.loopexit.i ]
  %sort.width.908.0185.i = phi i64 [ %invariant.op183.i, %sort.run.done.339.i ], [ 16, %sort.ins.outer.320.loopexit.i ]
  %t913.i = select i1 %sort.flip.909.0186.i, ptr %t875.i, ptr %t866.i
  %t914.i = select i1 %sort.flip.909.0186.i, ptr %t866.i, ptr %t875.i
  %invariant.op183.i = shl i64 %sort.width.908.0185.i, 1
  br label %sort.run.body.337.i

sort.run.body.337.i:                              ; preds = %sort.run.next.338.i, %sort.pass.body.332.i
  %sort.lo.915.0184.i = phi i64 [ 0, %sort.pass.body.332.i ], [ %t921.reass.i, %sort.run.next.338.i ]
  %t918.i = add nuw nsw i64 %sort.lo.915.0184.i, %sort.width.908.0185.i
  %t920.i = call i64 @llvm.smin.i64(i64 %t918.i, i64 2000)
  %t921.reass.i = add nuw nsw i64 %sort.lo.915.0184.i, %invariant.op183.i
  %t923.i = call i64 @llvm.smin.i64(i64 %t921.reass.i, i64 2000)
  br label %sort.m.head.340.i

sort.m.head.340.i:                                ; preds = %sort.m.store.344.i, %sort.run.body.337.i
  %sort.m.i.924.0.i = phi i64 [ %sort.lo.915.0184.i, %sort.run.body.337.i ], [ %sort.m.i.924.1.i, %sort.m.store.344.i ]
  %sort.m.j.925.0.i = phi i64 [ %t920.i, %sort.run.body.337.i ], [ %sort.m.j.925.1.i, %sort.m.store.344.i ]
  %sort.m.k.926.0.i = phi i64 [ %sort.lo.915.0184.i, %sort.run.body.337.i ], [ %t974.i, %sort.m.store.344.i ]
  %t930.i = icmp samesign uge i64 %sort.m.k.926.0.i, %t923.i
  %t931.i = icmp sge i64 %sort.m.i.924.0.i, %t920.i
  %t932.i = icmp sge i64 %sort.m.j.925.0.i, %t923.i
  %t933.i = or i1 %t931.i, %t930.i
  %t934.i = or i1 %t932.i, %t933.i
  br i1 %t934.i, label %sort.m.drain.345.i, label %sort.m.cmp.341.i

sort.m.cmp.341.i:                                 ; preds = %sort.m.head.340.i
  %t935.i = shl nuw nsw i64 %sort.m.i.924.0.i, 3
  %t936.i = getelementptr inbounds nuw i8, ptr %t913.i, i64 %t935.i
  %t938.i = load i64, ptr %t936.i, align 8
  %t939.i = shl nuw nsw i64 %sort.m.j.925.0.i, 3
  %t940.i = getelementptr inbounds nuw i8, ptr %t913.i, i64 %t939.i
  %t942.i = load i64, ptr %t940.i, align 8
  %t943.i = icmp slt i64 %t942.i, %t938.i
  %t951.i = shl nuw nsw i64 %sort.m.k.926.0.i, 3
  %t952.i = getelementptr inbounds nuw i8, ptr %t914.i, i64 %t951.i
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
  %t960.i = getelementptr inbounds nuw i8, ptr %t913.i, i64 %t959.i
  %t962.i = load i64, ptr %t960.i, align 8
  %t963.i = shl nuw nsw i64 %sort.m.j.925.0.i, 3
  %t964.i = getelementptr inbounds nuw i8, ptr %t913.i, i64 %t963.i
  %t966.i = load i64, ptr %t964.i, align 8
  %t967.i = icmp slt i64 %t966.i, %t962.i
  %t971.i = shl nuw nsw i64 %sort.m.k.926.0.i, 3
  %t972.i = getelementptr inbounds nuw i8, ptr %t914.i, i64 %t971.i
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
  %t986.i = getelementptr inbounds nuw i8, ptr %t914.i, i64 %t985.i
  %t983.i = shl nuw nsw i64 %sort.m.j.925.0.sink.i, 3
  %t984.i = getelementptr inbounds nuw i8, ptr %t913.i, i64 %t983.i
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 8 %t986.i, ptr nonnull align 8 %t984.i, i64 %t987.i, i1 false)
  br label %sort.run.next.338.i

sort.run.next.338.i:                              ; preds = %sort.run.next.338.sink.split.i, %sort.m.tail.r.352.i
  %t917.i = icmp samesign ult i64 %t921.reass.i, 2000
  br i1 %t917.i, label %sort.run.body.337.i, label %sort.run.done.339.i

sort.run.done.339.i:                              ; preds = %sort.run.next.338.i
  %t992.i = xor i1 %sort.flip.909.0186.i, true
  %t911.i = icmp ult i64 %sort.width.908.0185.i, 1000
  br i1 %t911.i, label %sort.pass.body.332.i, label %sort.finish.335.i

sort.finish.335.i:                                ; preds = %sort.run.done.339.i
  call void @free(ptr %t875.i)
  br label %for.fast.body.359.i

for.fast.body.359.i:                              ; preds = %overflow.ok.372.i, %sort.finish.335.i
  %for.i.996.0188.i = phi i64 [ 0, %sort.finish.335.i ], [ %t1041.i, %overflow.ok.372.i ]
  %var.acc.23.7187.i = phi i64 [ %var.acc.23.6.i.1, %sort.finish.335.i ], [ %t1038.i, %overflow.ok.372.i ]
  %t1014.i = getelementptr inbounds nuw i64, ptr %t398.i, i64 %for.i.996.0188.i
  %t1015.i = load i64, ptr %t1014.i, align 8
  %t1018.i = getelementptr inbounds nuw i64, ptr %t536.i, i64 %for.i.996.0188.i
  %t1019.i = load i64, ptr %t1018.i, align 8
  %t1020.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t1015.i, i64 %t1019.i)
  %t1022.i = extractvalue { i64, i1 } %t1020.i, 1
  br i1 %t1022.i, label %overflow.add.365.i, label %overflow.ok.366.i

overflow.add.365.i:                               ; preds = %for.fast.body.359.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.366.i:                                ; preds = %for.fast.body.359.i
  %t1021.i = extractvalue { i64, i1 } %t1020.i, 0
  %t1025.i = getelementptr inbounds nuw i64, ptr %t673.i, i64 %for.i.996.0188.i
  %t1026.i = load i64, ptr %t1025.i, align 8
  %t1027.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t1021.i, i64 %t1026.i)
  %t1029.i = extractvalue { i64, i1 } %t1027.i, 1
  br i1 %t1029.i, label %overflow.add.367.i, label %overflow.ok.368.i

overflow.add.367.i:                               ; preds = %overflow.ok.366.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.368.i:                                ; preds = %overflow.ok.366.i
  %t1028.i = extractvalue { i64, i1 } %t1027.i, 0
  %t1032.i = getelementptr inbounds nuw i64, ptr %t866.i, i64 %for.i.996.0188.i
  %t1033.i = load i64, ptr %t1032.i, align 8
  %t1034.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t1028.i, i64 %t1033.i)
  %t1036.i = extractvalue { i64, i1 } %t1034.i, 1
  br i1 %t1036.i, label %overflow.add.369.i, label %overflow.ok.370.i

overflow.add.369.i:                               ; preds = %overflow.ok.368.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.370.i:                                ; preds = %overflow.ok.368.i
  %t1035.i = extractvalue { i64, i1 } %t1034.i, 0
  %t1037.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.acc.23.7187.i, i64 %t1035.i)
  %t1039.i = extractvalue { i64, i1 } %t1037.i, 1
  br i1 %t1039.i, label %overflow.add.371.i, label %overflow.ok.372.i

overflow.add.371.i:                               ; preds = %overflow.ok.370.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.372.i:                                ; preds = %overflow.ok.370.i
  %t1038.i = extractvalue { i64, i1 } %t1037.i, 0
  %t1041.i = add nuw nsw i64 %for.i.996.0188.i, 1
  %exitcond216.not.i = icmp eq i64 %t1041.i, 8
  br i1 %exitcond216.not.i, label %mod.ok.394.i, label %for.fast.body.359.i

mod.ok.394.i:                                     ; preds = %overflow.ok.372.i, %overflow.ok.396.i
  %foreach.idx.1085.0190.i = phi i64 [ %t1110.i, %overflow.ok.396.i ], [ 0, %overflow.ok.372.i ]
  %var.acc.23.10189.i = phi i64 [ %t1107.i, %overflow.ok.396.i ], [ %t1038.i, %overflow.ok.372.i ]
  %t1089.i = getelementptr inbounds nuw i64, ptr %t673.i, i64 %foreach.idx.1085.0190.i
  %t1090.i = load i64, ptr %t1089.i, align 8
  %t1098.i = srem i64 %t1090.i, 7
  %t1100.i = icmp slt i64 %t1098.i, 0
  %t1104.i = select i1 %t1100.i, i64 7, i64 0
  %t1105.i = add nsw i64 %t1104.i, %t1098.i
  %t1106.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.acc.23.10189.i, i64 %t1105.i)
  %t1108.i = extractvalue { i64, i1 } %t1106.i, 1
  br i1 %t1108.i, label %overflow.add.395.i, label %overflow.ok.396.i

overflow.add.395.i:                               ; preds = %mod.ok.394.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.396.i:                                ; preds = %mod.ok.394.i
  %t1107.i = extractvalue { i64, i1 } %t1106.i, 0
  %t1110.i = add nuw nsw i64 %foreach.idx.1085.0190.i, 1
  %exitcond217.not.i = icmp eq i64 %t1110.i, 2000
  br i1 %exitcond217.not.i, label %archx_fn_15_full_tour_speed_13_pipeline_tour.exit, label %mod.ok.394.i

archx_fn_15_full_tour_speed_13_pipeline_tour.exit: ; preds = %overflow.ok.396.i
  call void @free(ptr %t866.i)
  call void @free(ptr nonnull %t673.i)
  call void @free(ptr %t536.i)
  call void @free(ptr %t398.i)
  call void @free(ptr %t359.i)
  call void @free(ptr %t312.i)
  call void @free(ptr %t303.i1244)
  call void @free(ptr %t3.i1218)
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i1266)
  %n32.i1267 = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i1266, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 %t126.i)
  %len.i1268 = sext i32 %n32.i1267 to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i1265)
  %z.i.i1269 = icmp slt i32 %n32.i1267, 1
  br i1 %z.i.i1269, label %archx_str_from_int.exit1293, label %chk_sso.i.i1270

oom.i.i1285:                                      ; preds = %alloc_heap.i.i1272
  call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i1270:                                  ; preds = %archx_fn_15_full_tour_speed_13_pipeline_tour.exit
  %short.i.i1271 = icmp samesign ult i32 %n32.i1267, 13
  br i1 %short.i.i1271, label %pack_sso.i.i1286, label %alloc_heap.i.i1272

pack_sso.i.i1286:                                 ; preds = %chk_sso.i.i1270
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i1265, i8 0, i64 16, i1 false)
  store i32 %n32.i1267, ptr %sso.i.i1265, align 8
  %sso.i.i1265.4.sroa_idx = getelementptr inbounds nuw i8, ptr %sso.i.i1265, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i1265.4.sroa_idx, ptr nonnull readonly align 8 %buf.i1266, i64 %len.i1268, i1 false)
  %sso.i.i1265.0.sso.i.i1265.0.sso.i.i1265.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1288 = load i64, ptr %sso.i.i1265, align 8
  %sso.i.i1265.8.sroa_idx = getelementptr inbounds nuw i8, ptr %sso.i.i1265, i64 8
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
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i1273, ptr nonnull readonly align 8 %buf.i1266, i64 %len.i1268, i1 false)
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
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i293)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %out_sso.i294.sroa.6)
  %bw0.i295 = extractvalue %ArchxStr %common.ret.op.i.i1284, 0
  %bw1.i296 = extractvalue %ArchxStr %common.ret.op.i.i1284, 1
  %blen.i297 = and i64 %bw0.i295, 4294967295
  %bz.i298 = icmp eq i64 %blen.i297, 0
  br i1 %bz.i298, label %archx_str_concat.exit341, label %calc_tot.i299

calc_tot.i299:                                    ; preds = %archx_str_from_int.exit1293
  %tot.i300 = add nuw nsw i64 %blen.i297, 4
  %too_big.i301 = icmp samesign ugt i64 %blen.i297, 2147483643
  br i1 %too_big.i301, label %oom.i325, label %mat_a.i302

oom.i325:                                         ; preds = %alloc_heap.i311, %calc_tot.i299
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i302:                                       ; preds = %calc_tot.i299
  %bshort.i304 = icmp samesign ult i64 %blen.i297, 13
  br i1 %bshort.i304, label %build.i308, label %build.i308.thread

build.i308.thread:                                ; preds = %mat_a.i302
  %braw.i306 = and i64 %bw1.i296, -4
  %blptr.i307 = inttoptr i64 %braw.i306 to ptr
  br label %alloc_heap.i311

build.i308:                                       ; preds = %mat_a.i302
  %bp4.i336 = lshr i64 %bw0.i295, 32
  %bp4_32.i337 = trunc nuw i64 %bp4.i336 to i32
  store i32 %bp4_32.i337, ptr %btmp.i293, align 4
  %btmp4.i338 = getelementptr inbounds nuw i8, ptr %btmp.i293, i64 4
  store i64 %bw1.i296, ptr %btmp4.i338, align 4
  %fits_sso.i310 = icmp samesign ult i64 %blen.i297, 9
  br i1 %fits_sso.i310, label %build_sso.i326, label %alloc_heap.i311

build_sso.i326:                                   ; preds = %build.i308
  store i64 0, ptr %out_sso.i294.sroa.6, align 8
  %out_sso.i294.sroa.0.4.insert.insert = or disjoint i64 %tot.i300, 4426309951417221120
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 8 %out_sso.i294.sroa.6, ptr nonnull align 4 %btmp.i293, i64 %blen.i297, i1 false)
  %out_sso.i294.sroa.6.0.out_sso.i294.sroa.6.0.out_sso.i294.sroa.6.0.out_sso.i294.sroa.6.8.rw1.i332 = load i64, ptr %out_sso.i294.sroa.6, align 8
  %rs0.i333 = insertvalue %ArchxStr poison, i64 %out_sso.i294.sroa.0.4.insert.insert, 0
  %rs1.i334 = insertvalue %ArchxStr %rs0.i333, i64 %out_sso.i294.sroa.6.0.out_sso.i294.sroa.6.0.out_sso.i294.sroa.6.0.out_sso.i294.sroa.6.8.rw1.i332, 1
  br label %archx_str_concat.exit341

alloc_heap.i311:                                  ; preds = %build.i308.thread, %build.i308
  %bptr.i3091980 = phi ptr [ %blptr.i307, %build.i308.thread ], [ %btmp.i293, %build.i308 ]
  %hp.i312 = call noalias align 16 ptr @malloc(i64 %tot.i300)
  %hnull.i313 = icmp eq ptr %hp.i312, null
  br i1 %hnull.i313, label %oom.i325, label %copy_long.i314

copy_long.i314:                                   ; preds = %alloc_heap.i311
  %hp_i.i315 = ptrtoint ptr %hp.i312 to i64
  %htagged.i316 = or disjoint i64 %hp_i.i315, 1
  store i32 1030580595, ptr %hp.i312, align 16
  %dst_b.i317 = getelementptr inbounds nuw i8, ptr %hp.i312, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %dst_b.i317, ptr nonnull align 1 %bptr.i3091980, i64 %blen.i297, i1 false)
  %w0_out.i321 = or disjoint i64 %tot.i300, 4426309951417221120
  %ls0.i322 = insertvalue %ArchxStr poison, i64 %w0_out.i321, 0
  %ls1.i323 = insertvalue %ArchxStr %ls0.i322, i64 %htagged.i316, 1
  br label %archx_str_concat.exit341

archx_str_concat.exit341:                         ; preds = %archx_str_from_int.exit1293, %build_sso.i326, %copy_long.i314
  %common.ret.op.i324 = phi %ArchxStr [ %rs1.i334, %build_sso.i326 ], [ %ls1.i323, %copy_long.i314 ], [ { i64 4426309951417221124, i64 0 }, %archx_str_from_int.exit1293 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i293)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %out_sso.i294.sroa.6)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %tmp.i)
  %w0.i1295 = extractvalue %ArchxStr %common.ret.op.i324, 0
  %w1.i1296 = extractvalue %ArchxStr %common.ret.op.i324, 1
  %len.i1297 = and i64 %w0.i1295, 4294967295
  %short.i = icmp samesign ult i64 %len.i1297, 13
  br i1 %short.i, label %emit.i, label %emit.thread.i

emit.thread.i:                                    ; preds = %archx_str_concat.exit341
  %raw.i1298 = and i64 %w1.i1296, -4
  %lptr.i = inttoptr i64 %raw.i1298 to ptr
  br label %chk_nul.i

emit.i:                                           ; preds = %archx_str_concat.exit341
  %p4.i = lshr i64 %w0.i1295, 32
  %p4_32.i = trunc nuw i64 %p4.i to i32
  store i32 %p4_32.i, ptr %tmp.i, align 4
  %tmp4.i = getelementptr inbounds nuw i8, ptr %tmp.i, i64 4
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
  %bp.i = getelementptr inbounds nuw i8, ptr %data3.i, i64 %bi.i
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
  %or.cond1880 = select i1 %short.i, i1 true, i1 %owned.not.i23
  br i1 %or.cond1880, label %archx_str_drop.exit27, label %do_free.i24

do_free.i24:                                      ; preds = %archx_str_print.exit
  %raw.i25 = and i64 %w1.i1296, -2
  %ptr.i26 = inttoptr i64 %raw.i25 to ptr
  call void @free(ptr %ptr.i26)
  br label %archx_str_drop.exit27

archx_str_drop.exit27:                            ; preds = %archx_str_print.exit, %do_free.i24
  %long.i30 = icmp samesign ult i64 %blen.i297, 13
  %tag.i33 = and i64 %bw1.i296, 1
  %owned.not.i34 = icmp eq i64 %tag.i33, 0
  %or.cond1881 = select i1 %long.i30, i1 true, i1 %owned.not.i34
  br i1 %or.cond1881, label %archx_str_drop.exit38, label %do_free.i35

do_free.i35:                                      ; preds = %archx_str_drop.exit27
  %raw.i36 = and i64 %bw1.i296, -2
  %ptr.i37 = inttoptr i64 %raw.i36 to ptr
  call void @free(ptr %ptr.i37)
  br label %archx_str_drop.exit38

archx_str_drop.exit38:                            ; preds = %archx_str_drop.exit27, %do_free.i35
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i1301)
  %n32.i1302 = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i1301, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 %t427.i)
  %len.i1303 = sext i32 %n32.i1302 to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i1300)
  %z.i.i1304 = icmp slt i32 %n32.i1302, 1
  br i1 %z.i.i1304, label %archx_str_from_int.exit1328, label %chk_sso.i.i1305

oom.i.i1320:                                      ; preds = %alloc_heap.i.i1307
  call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i1305:                                  ; preds = %archx_str_drop.exit38
  %short.i.i1306 = icmp samesign ult i32 %n32.i1302, 13
  br i1 %short.i.i1306, label %pack_sso.i.i1321, label %alloc_heap.i.i1307

pack_sso.i.i1321:                                 ; preds = %chk_sso.i.i1305
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i1300, i8 0, i64 16, i1 false)
  store i32 %n32.i1302, ptr %sso.i.i1300, align 8
  %sso.i.i1300.4.sroa_idx = getelementptr inbounds nuw i8, ptr %sso.i.i1300, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i1300.4.sroa_idx, ptr nonnull readonly align 8 %buf.i1301, i64 %len.i1303, i1 false)
  %sso.i.i1300.0.sso.i.i1300.0.sso.i.i1300.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1323 = load i64, ptr %sso.i.i1300, align 8
  %sso.i.i1300.8.sroa_idx = getelementptr inbounds nuw i8, ptr %sso.i.i1300, i64 8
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
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i1308, ptr nonnull readonly align 8 %buf.i1301, i64 %len.i1303, i1 false)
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
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i343)
  %bw0.i345 = extractvalue %ArchxStr %common.ret.op.i.i1319, 0
  %bw1.i346 = extractvalue %ArchxStr %common.ret.op.i.i1319, 1
  %blen.i347 = and i64 %bw0.i345, 4294967295
  %bz.i348 = icmp eq i64 %blen.i347, 0
  br i1 %bz.i348, label %archx_str_concat.exit391, label %calc_tot.i349

calc_tot.i349:                                    ; preds = %archx_str_from_int.exit1328
  %tot.i350 = add nuw nsw i64 %blen.i347, 11
  %too_big.i351 = icmp samesign ugt i64 %blen.i347, 2147483636
  br i1 %too_big.i351, label %oom.i375, label %mat_a.i352

oom.i375:                                         ; preds = %alloc_heap.i361, %calc_tot.i349
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i352:                                       ; preds = %calc_tot.i349
  %bshort.i354 = icmp samesign ult i64 %blen.i347, 13
  br i1 %bshort.i354, label %build.i358, label %build.i358.thread

build.i358.thread:                                ; preds = %mat_a.i352
  %braw.i356 = and i64 %bw1.i346, -4
  %blptr.i357 = inttoptr i64 %braw.i356 to ptr
  br label %alloc_heap.i361

build.i358:                                       ; preds = %mat_a.i352
  %bp4.i386 = lshr i64 %bw0.i345, 32
  %bp4_32.i387 = trunc nuw i64 %bp4.i386 to i32
  store i32 %bp4_32.i387, ptr %btmp.i343, align 4
  %btmp4.i388 = getelementptr inbounds nuw i8, ptr %btmp.i343, i64 4
  store i64 %bw1.i346, ptr %btmp4.i388, align 4
  %fits_sso.i360 = icmp eq i64 %blen.i347, 1
  br i1 %fits_sso.i360, label %build_sso.i376, label %alloc_heap.i361

build_sso.i376:                                   ; preds = %build.i358
  %157 = load i8, ptr %btmp.i343, align 4
  %out_sso.i344.sroa.6.sroa.5.0.insert.ext = zext i8 %157 to i64
  %out_sso.i344.sroa.6.sroa.5.0.insert.shift = shl nuw i64 %out_sso.i344.sroa.6.sroa.5.0.insert.ext, 56
  %out_sso.i344.sroa.6.sroa.0.0.insert.insert = or disjoint i64 %out_sso.i344.sroa.6.sroa.5.0.insert.shift, 17281451224232799
  %rs1.i384 = insertvalue %ArchxStr { i64 8386662809311641612, i64 poison }, i64 %out_sso.i344.sroa.6.sroa.0.0.insert.insert, 1
  br label %archx_str_concat.exit391

alloc_heap.i361:                                  ; preds = %build.i358.thread, %build.i358
  %bptr.i3591983 = phi ptr [ %blptr.i357, %build.i358.thread ], [ %btmp.i343, %build.i358 ]
  %hp.i362 = call noalias align 16 ptr @malloc(i64 %tot.i350)
  %hnull.i363 = icmp eq ptr %hp.i362, null
  br i1 %hnull.i363, label %oom.i375, label %copy_long.i364

copy_long.i364:                                   ; preds = %alloc_heap.i361
  %hp_i.i365 = ptrtoint ptr %hp.i362 to i64
  %htagged.i366 = or disjoint i64 %hp_i.i365, 1
  store i32 1952672100, ptr %hp.i362, align 16
  %atmp.i342.sroa.5.0.hp.i362.sroa_idx = getelementptr inbounds nuw i8, ptr %hp.i362, i64 4
  store i56 17281451224232799, ptr %atmp.i342.sroa.5.0.hp.i362.sroa_idx, align 4
  %dst_b.i367 = getelementptr inbounds nuw i8, ptr %hp.i362, i64 11
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst_b.i367, ptr nonnull align 1 %bptr.i3591983, i64 %blen.i347, i1 false)
  %w0_out.i371 = or disjoint i64 %tot.i350, 8386662809311641600
  %ls0.i372 = insertvalue %ArchxStr poison, i64 %w0_out.i371, 0
  %ls1.i373 = insertvalue %ArchxStr %ls0.i372, i64 %htagged.i366, 1
  br label %archx_str_concat.exit391

archx_str_concat.exit391:                         ; preds = %archx_str_from_int.exit1328, %build_sso.i376, %copy_long.i364
  %common.ret.op.i374 = phi %ArchxStr [ %rs1.i384, %build_sso.i376 ], [ %ls1.i373, %copy_long.i364 ], [ { i64 8386662809311641611, i64 17281451224232799 }, %archx_str_from_int.exit1328 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i343)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i392)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i394)
  %aw0.i = extractvalue %ArchxStr %common.ret.op.i374, 0
  %aw1.i = extractvalue %ArchxStr %common.ret.op.i374, 1
  %alen.i = and i64 %aw0.i, 4294967295
  %az.i = icmp eq i64 %alen.i, 0
  br i1 %az.i, label %archx_str_concat.exit429, label %chk_bz.i

chk_bz.i:                                         ; preds = %archx_str_concat.exit391
  %tot.i396 = add nuw nsw i64 %alen.i, 1
  %too_big.i397 = icmp samesign ugt i64 %alen.i, 2147483646
  br i1 %too_big.i397, label %oom.i418, label %mat_a.i398

oom.i418:                                         ; preds = %alloc_heap.i404, %chk_bz.i
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i398:                                       ; preds = %chk_bz.i
  %ashort.i = icmp samesign ult i64 %alen.i, 13
  br i1 %ashort.i, label %mat_b.i, label %mat_b.i.thread

mat_b.i.thread:                                   ; preds = %mat_a.i398
  %araw.i = and i64 %aw1.i, -4
  %alptr.i = inttoptr i64 %araw.i to ptr
  br label %alloc_heap.i404

mat_b.i:                                          ; preds = %mat_a.i398
  %ap4.i = lshr i64 %aw0.i, 32
  %ap4_32.i = trunc nuw i64 %ap4.i to i32
  store i32 %ap4_32.i, ptr %atmp.i392, align 4
  %atmp4.i428 = getelementptr inbounds nuw i8, ptr %atmp.i392, i64 4
  store i64 %aw1.i, ptr %atmp4.i428, align 4
  %fits_sso.i403.not = icmp eq i64 %alen.i, 12
  br i1 %fits_sso.i403.not, label %alloc_heap.i404, label %build_sso.i419

build_sso.i419:                                   ; preds = %mat_b.i
  %out_sso8.i420 = getelementptr inbounds nuw i8, ptr %out_sso.i394, i64 8
  %tot32.i421 = trunc nuw nsw i64 %tot.i396 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i394, i8 0, i64 16, i1 false)
  store i32 %tot32.i421, ptr %out_sso.i394, align 8
  %sso_dst_a.i422 = getelementptr inbounds nuw i8, ptr %out_sso.i394, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i422, ptr nonnull align 4 %atmp.i392, i64 %alen.i, i1 false)
  %sso_dst_b.i423 = getelementptr inbounds nuw i8, ptr %sso_dst_a.i422, i64 %alen.i
  store i8 44, ptr %sso_dst_b.i423, align 1
  %rw0.i424 = load i64, ptr %out_sso.i394, align 8
  %rw1.i425 = load i64, ptr %out_sso8.i420, align 8
  %rs0.i426 = insertvalue %ArchxStr poison, i64 %rw0.i424, 0
  %rs1.i427 = insertvalue %ArchxStr %rs0.i426, i64 %rw1.i425, 1
  br label %archx_str_concat.exit429

alloc_heap.i404:                                  ; preds = %mat_b.i.thread, %mat_b.i
  %aptr.i1866 = phi ptr [ %alptr.i, %mat_b.i.thread ], [ %atmp.i392, %mat_b.i ]
  %hp.i405 = call noalias align 16 ptr @malloc(i64 %tot.i396)
  %hnull.i406 = icmp eq ptr %hp.i405, null
  br i1 %hnull.i406, label %oom.i418, label %copy_long.i407

copy_long.i407:                                   ; preds = %alloc_heap.i404
  %hp_i.i408 = ptrtoint ptr %hp.i405 to i64
  %htagged.i409 = or disjoint i64 %hp_i.i408, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i405, ptr nonnull align 1 %aptr.i1866, i64 %alen.i, i1 false)
  %dst_b.i410 = getelementptr inbounds nuw i8, ptr %hp.i405, i64 %alen.i
  store i8 44, ptr %dst_b.i410, align 1
  %pref32.i411 = load i32, ptr %hp.i405, align 16
  %pref64.i412 = zext i32 %pref32.i411 to i64
  %pref_sh.i413 = shl nuw i64 %pref64.i412, 32
  %w0_out.i414 = or disjoint i64 %pref_sh.i413, %tot.i396
  %ls0.i415 = insertvalue %ArchxStr poison, i64 %w0_out.i414, 0
  %ls1.i416 = insertvalue %ArchxStr %ls0.i415, i64 %htagged.i409, 1
  br label %archx_str_concat.exit429

archx_str_concat.exit429:                         ; preds = %archx_str_concat.exit391, %build_sso.i419, %copy_long.i407
  %common.ret.op.i417 = phi %ArchxStr [ %rs1.i427, %build_sso.i419 ], [ %ls1.i416, %copy_long.i407 ], [ { i64 188978561025, i64 0 }, %archx_str_concat.exit391 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i392)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i394)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i430)
  %aw0.i433 = extractvalue %ArchxStr %common.ret.op.i417, 0
  %aw1.i434 = extractvalue %ArchxStr %common.ret.op.i417, 1
  %alen.i437 = and i64 %aw0.i433, 4294967295
  %az.i439 = icmp eq i64 %alen.i437, 0
  br i1 %az.i439, label %dup_heap.i, label %calc_tot.i442

dup_heap.i:                                       ; preds = %archx_str_concat.exit429
  %dst.i = call noalias align 16 dereferenceable_or_null(20) ptr @malloc(i64 20)
  %isnull.i = icmp eq ptr %dst.i, null
  br i1 %isnull.i, label %oom.i1339, label %archx_str_clone.exit

oom.i1339:                                        ; preds = %dup_heap.i
  call fastcc void @archx_oom_fail()
  unreachable

archx_str_clone.exit:                             ; preds = %dup_heap.i
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(20) %dst.i, ptr noundef nonnull align 16 dereferenceable(20) %dst.i735.i, i64 20, i1 false)
  br label %archx_str_concat.exit495

calc_tot.i442:                                    ; preds = %archx_str_concat.exit429
  %tot.i443 = add nuw nsw i64 %alen.i437, 20
  %too_big.i444 = icmp samesign ugt i64 %alen.i437, 2147483627
  br i1 %too_big.i444, label %oom.i473, label %mat_a.i445

oom.i473:                                         ; preds = %alloc_heap.i459, %calc_tot.i442
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i445:                                       ; preds = %calc_tot.i442
  %ashort.i446 = icmp samesign ult i64 %alen.i437, 13
  br i1 %ashort.i446, label %mat_a_short.i487, label %mat_a_long.i447

mat_a_short.i487:                                 ; preds = %mat_a.i445
  %ap4.i488 = lshr i64 %aw0.i433, 32
  %ap4_32.i489 = trunc nuw i64 %ap4.i488 to i32
  store i32 %ap4_32.i489, ptr %atmp.i430, align 4
  %atmp4.i490 = getelementptr inbounds nuw i8, ptr %atmp.i430, i64 4
  store i64 %aw1.i434, ptr %atmp4.i490, align 4
  br label %alloc_heap.i459

mat_a_long.i447:                                  ; preds = %mat_a.i445
  %araw.i448 = and i64 %aw1.i434, -4
  %alptr.i449 = inttoptr i64 %araw.i448 to ptr
  br label %alloc_heap.i459

alloc_heap.i459:                                  ; preds = %mat_a_short.i487, %mat_a_long.i447
  %aptr.i451 = phi ptr [ %atmp.i430, %mat_a_short.i487 ], [ %alptr.i449, %mat_a_long.i447 ]
  %hp.i460 = call noalias align 16 ptr @malloc(i64 %tot.i443)
  %hnull.i461 = icmp eq ptr %hp.i460, null
  br i1 %hnull.i461, label %oom.i473, label %copy_long.i462

copy_long.i462:                                   ; preds = %alloc_heap.i459
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i460, ptr nonnull align 1 %aptr.i451, i64 %alen.i437, i1 false)
  %dst_b.i465 = getelementptr inbounds nuw i8, ptr %hp.i460, i64 %alen.i437
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 1 dereferenceable(20) %dst_b.i465, ptr noundef nonnull align 16 dereferenceable(20) %dst.i735.i, i64 20, i1 false)
  %pref32.i466 = load i32, ptr %hp.i460, align 16
  %pref64.i467 = zext i32 %pref32.i466 to i64
  %pref_sh.i468 = shl nuw i64 %pref64.i467, 32
  %w0_out.i469 = or disjoint i64 %pref_sh.i468, %tot.i443
  br label %archx_str_concat.exit495

archx_str_concat.exit495:                         ; preds = %archx_str_clone.exit, %copy_long.i462
  %w0_out.i.i647.i.pn = phi i64 [ %w0_out.i.i647.i, %archx_str_clone.exit ], [ %w0_out.i469, %copy_long.i462 ]
  %tagged.i.pn.in.in = phi ptr [ %dst.i, %archx_str_clone.exit ], [ %hp.i460, %copy_long.i462 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i430)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %tmp.i1359)
  %len.i1362 = and i64 %w0_out.i.i647.i.pn, 4294967295
  %short.i1363 = icmp samesign ult i64 %len.i1362, 13
  br i1 %short.i1363, label %emit.i1384, label %chk_nul.i1367

emit.i1384:                                       ; preds = %archx_str_concat.exit495
  %tagged.i.pn.in = ptrtoint ptr %tagged.i.pn.in.in to i64
  %tagged.i.pn = or disjoint i64 %tagged.i.pn.in, 1
  %p4.i1385 = lshr i64 %w0_out.i.i647.i.pn, 32
  %p4_32.i1386 = trunc nuw i64 %p4.i1385 to i32
  store i32 %p4_32.i1386, ptr %tmp.i1359, align 4
  %tmp4.i1387 = getelementptr inbounds nuw i8, ptr %tmp.i1359, i64 4
  store i64 %tagged.i.pn, ptr %tmp4.i1387, align 4
  %pos.not.i1388 = icmp eq i64 %len.i1362, 0
  br i1 %pos.not.i1388, label %do_nl.i1379, label %chk_nul.i1367

chk_nul.i1367:                                    ; preds = %archx_str_concat.exit495, %emit.i1384
  %data3.i1368 = phi ptr [ %tmp.i1359, %emit.i1384 ], [ %tagged.i.pn.in.in, %archx_str_concat.exit495 ]
  %nul.i1369 = call ptr @memchr(ptr nonnull %data3.i1368, i32 0, i64 %len.i1362)
  %has_nul.not.i1370 = icmp eq ptr %nul.i1369, null
  br i1 %has_nul.not.i1370, label %fast_printf.i1381, label %byte_loop.i1371

fast_printf.i1381:                                ; preds = %chk_nul.i1367
  %len32.i1382 = trunc i64 %w0_out.i.i647.i.pn to i32
  %np.i1383 = call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.pstr.nl, i32 %len32.i1382, ptr nonnull %data3.i1368)
  br label %archx_str_print.exit1389

byte_loop.i1371:                                  ; preds = %chk_nul.i1367, %byte_loop.i1371
  %bi.i1372 = phi i64 [ %bnext.i1377, %byte_loop.i1371 ], [ 0, %chk_nul.i1367 ]
  %bp.i1373 = getelementptr inbounds nuw i8, ptr %data3.i1368, i64 %bi.i1372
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
  call void @free(ptr nonnull %tagged.i.pn.in.in)
  br label %archx_str_drop.exit49

archx_str_drop.exit49:                            ; preds = %archx_str_print.exit1389, %do_free.i46
  %long.i52 = icmp samesign ult i64 %alen.i437, 13
  %tag.i55 = and i64 %aw1.i434, 1
  %owned.not.i56 = icmp eq i64 %tag.i55, 0
  %or.cond1883 = select i1 %long.i52, i1 true, i1 %owned.not.i56
  br i1 %or.cond1883, label %archx_str_drop.exit60, label %do_free.i57

do_free.i57:                                      ; preds = %archx_str_drop.exit49
  %raw.i58 = and i64 %aw1.i434, -2
  %ptr.i59 = inttoptr i64 %raw.i58 to ptr
  call void @free(ptr %ptr.i59)
  br label %archx_str_drop.exit60

archx_str_drop.exit60:                            ; preds = %archx_str_drop.exit49, %do_free.i57
  %long.i63 = icmp samesign ult i64 %alen.i, 13
  %tag.i66 = and i64 %aw1.i, 1
  %owned.not.i67 = icmp eq i64 %tag.i66, 0
  %or.cond1884 = select i1 %long.i63, i1 true, i1 %owned.not.i67
  br i1 %or.cond1884, label %archx_str_drop.exit71, label %do_free.i68

do_free.i68:                                      ; preds = %archx_str_drop.exit60
  %raw.i69 = and i64 %aw1.i, -2
  %ptr.i70 = inttoptr i64 %raw.i69 to ptr
  call void @free(ptr %ptr.i70)
  br label %archx_str_drop.exit71

archx_str_drop.exit71:                            ; preds = %archx_str_drop.exit60, %do_free.i68
  %long.i74 = icmp samesign ult i64 %blen.i347, 13
  %tag.i77 = and i64 %bw1.i346, 1
  %owned.not.i78 = icmp eq i64 %tag.i77, 0
  %or.cond1885 = select i1 %long.i74, i1 true, i1 %owned.not.i78
  br i1 %or.cond1885, label %archx_str_drop.exit82, label %do_free.i79

do_free.i79:                                      ; preds = %archx_str_drop.exit71
  %raw.i80 = and i64 %bw1.i346, -2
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
  %short.i.i1396 = icmp samesign ult i32 %n32.i1392, 13
  br i1 %short.i.i1396, label %pack_sso.i.i1411, label %alloc_heap.i.i1397

pack_sso.i.i1411:                                 ; preds = %chk_sso.i.i1395
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i1390, i8 0, i64 16, i1 false)
  store i32 %n32.i1392, ptr %sso.i.i1390, align 8
  %sso.i.i1390.4.sroa_idx = getelementptr inbounds nuw i8, ptr %sso.i.i1390, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i1390.4.sroa_idx, ptr nonnull readonly align 8 %buf.i1391, i64 %len.i1393, i1 false)
  %sso.i.i1390.0.sso.i.i1390.0.sso.i.i1390.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1413 = load i64, ptr %sso.i.i1390, align 8
  %sso.i.i1390.8.sroa_idx = getelementptr inbounds nuw i8, ptr %sso.i.i1390, i64 8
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
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i1398, ptr nonnull readonly align 8 %buf.i1391, i64 %len.i1393, i1 false)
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
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i497)
  call void @llvm.lifetime.start.p0(i64 2, ptr nonnull %out_sso.i498.sroa.6.sroa.5)
  %bw0.i499 = extractvalue %ArchxStr %common.ret.op.i.i1409, 0
  %bw1.i500 = extractvalue %ArchxStr %common.ret.op.i.i1409, 1
  %blen.i501 = and i64 %bw0.i499, 4294967295
  %bz.i503 = icmp eq i64 %blen.i501, 0
  br i1 %bz.i503, label %archx_str_concat.exit549, label %calc_tot.i504

calc_tot.i504:                                    ; preds = %archx_str_from_int.exit1418
  %tot.i505 = add nuw nsw i64 %blen.i501, 10
  %too_big.i506 = icmp samesign ugt i64 %blen.i501, 2147483637
  br i1 %too_big.i506, label %oom.i533, label %mat_a.i507

oom.i533:                                         ; preds = %alloc_heap.i519, %calc_tot.i504
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i507:                                       ; preds = %calc_tot.i504
  %bshort.i512 = icmp samesign ult i64 %blen.i501, 13
  br i1 %bshort.i512, label %build.i516, label %build.i516.thread

build.i516.thread:                                ; preds = %mat_a.i507
  %braw.i514 = and i64 %bw1.i500, -4
  %blptr.i515 = inttoptr i64 %braw.i514 to ptr
  br label %alloc_heap.i519

build.i516:                                       ; preds = %mat_a.i507
  %bp4.i544 = lshr i64 %bw0.i499, 32
  %bp4_32.i545 = trunc nuw i64 %bp4.i544 to i32
  store i32 %bp4_32.i545, ptr %btmp.i497, align 4
  %btmp4.i546 = getelementptr inbounds nuw i8, ptr %btmp.i497, i64 4
  store i64 %bw1.i500, ptr %btmp4.i546, align 4
  %fits_sso.i518 = icmp samesign ult i64 %blen.i501, 3
  br i1 %fits_sso.i518, label %build_sso.i534, label %alloc_heap.i519

build_sso.i534:                                   ; preds = %build.i516
  store i16 0, ptr %out_sso.i498.sroa.6.sroa.5, align 2
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 2 %out_sso.i498.sroa.6.sroa.5, ptr nonnull align 4 %btmp.i497, i64 %blen.i501, i1 false)
  %out_sso.i498.sroa.0.sroa.0.0.insert.insert = or disjoint i64 %tot.i505, 7813874494564466688
  %out_sso.i498.sroa.6.sroa.5.0.out_sso.i498.sroa.6.sroa.5.0.out_sso.i498.sroa.6.sroa.5.0.out_sso.i498.sroa.6.sroa.5.0.out_sso.i498.sroa.6.8.rw1.i540 = load i16, ptr %out_sso.i498.sroa.6.sroa.5, align 2
  %out_sso.i498.sroa.6.sroa.5.0.insert.ext = zext i16 %out_sso.i498.sroa.6.sroa.5.0.out_sso.i498.sroa.6.sroa.5.0.out_sso.i498.sroa.6.sroa.5.0.out_sso.i498.sroa.6.sroa.5.0.out_sso.i498.sroa.6.8.rw1.i540 to i64
  %out_sso.i498.sroa.6.sroa.5.0.insert.shift = shl nuw i64 %out_sso.i498.sroa.6.sroa.5.0.insert.ext, 48
  %out_sso.i498.sroa.6.sroa.0.0.insert.insert = or disjoint i64 %out_sso.i498.sroa.6.sroa.5.0.insert.shift, 67570311847781
  %rs0.i541 = insertvalue %ArchxStr poison, i64 %out_sso.i498.sroa.0.sroa.0.0.insert.insert, 0
  %rs1.i542 = insertvalue %ArchxStr %rs0.i541, i64 %out_sso.i498.sroa.6.sroa.0.0.insert.insert, 1
  br label %archx_str_concat.exit549

alloc_heap.i519:                                  ; preds = %build.i516.thread, %build.i516
  %bptr.i5171986 = phi ptr [ %blptr.i515, %build.i516.thread ], [ %btmp.i497, %build.i516 ]
  %hp.i520 = call noalias align 16 ptr @malloc(i64 %tot.i505)
  %hnull.i521 = icmp eq ptr %hp.i520, null
  br i1 %hnull.i521, label %oom.i533, label %copy_long.i522

copy_long.i522:                                   ; preds = %alloc_heap.i519
  %hp_i.i523 = ptrtoint ptr %hp.i520 to i64
  %htagged.i524 = or disjoint i64 %hp_i.i523, 1
  store i32 1819309428, ptr %hp.i520, align 16
  %atmp.i496.sroa.5.0.hp.i520.sroa_idx = getelementptr inbounds nuw i8, ptr %hp.i520, i64 4
  store i48 67570311847781, ptr %atmp.i496.sroa.5.0.hp.i520.sroa_idx, align 4
  %dst_b.i525 = getelementptr inbounds nuw i8, ptr %hp.i520, i64 10
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 2 %dst_b.i525, ptr nonnull align 1 %bptr.i5171986, i64 %blen.i501, i1 false)
  %w0_out.i529 = or disjoint i64 %tot.i505, 7813874494564466688
  %ls0.i530 = insertvalue %ArchxStr poison, i64 %w0_out.i529, 0
  %ls1.i531 = insertvalue %ArchxStr %ls0.i530, i64 %htagged.i524, 1
  br label %archx_str_concat.exit549

archx_str_concat.exit549:                         ; preds = %archx_str_from_int.exit1418, %build_sso.i534, %copy_long.i522
  %common.ret.op.i532 = phi %ArchxStr [ %rs1.i542, %build_sso.i534 ], [ %ls1.i531, %copy_long.i522 ], [ { i64 7813874494564466698, i64 67570311847781 }, %archx_str_from_int.exit1418 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i497)
  call void @llvm.lifetime.end.p0(i64 2, ptr nonnull %out_sso.i498.sroa.6.sroa.5)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i550)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i552)
  %aw0.i553 = extractvalue %ArchxStr %common.ret.op.i532, 0
  %aw1.i554 = extractvalue %ArchxStr %common.ret.op.i532, 1
  %alen.i555 = and i64 %aw0.i553, 4294967295
  %az.i556 = icmp eq i64 %alen.i555, 0
  br i1 %az.i556, label %archx_str_concat.exit603, label %chk_bz.i557

chk_bz.i557:                                      ; preds = %archx_str_concat.exit549
  %tot.i559 = add nuw nsw i64 %alen.i555, 1
  %too_big.i560 = icmp samesign ugt i64 %alen.i555, 2147483646
  br i1 %too_big.i560, label %oom.i587, label %mat_a.i561

oom.i587:                                         ; preds = %alloc_heap.i573, %chk_bz.i557
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i561:                                       ; preds = %chk_bz.i557
  %ashort.i562 = icmp samesign ult i64 %alen.i555, 13
  br i1 %ashort.i562, label %mat_b.i566, label %mat_b.i566.thread

mat_b.i566.thread:                                ; preds = %mat_a.i561
  %araw.i564 = and i64 %aw1.i554, -4
  %alptr.i565 = inttoptr i64 %araw.i564 to ptr
  br label %alloc_heap.i573

mat_b.i566:                                       ; preds = %mat_a.i561
  %ap4.i598 = lshr i64 %aw0.i553, 32
  %ap4_32.i599 = trunc nuw i64 %ap4.i598 to i32
  store i32 %ap4_32.i599, ptr %atmp.i550, align 4
  %atmp4.i600 = getelementptr inbounds nuw i8, ptr %atmp.i550, i64 4
  store i64 %aw1.i554, ptr %atmp4.i600, align 4
  %fits_sso.i572.not = icmp eq i64 %alen.i555, 12
  br i1 %fits_sso.i572.not, label %alloc_heap.i573, label %build_sso.i588

build_sso.i588:                                   ; preds = %mat_b.i566
  %out_sso8.i589 = getelementptr inbounds nuw i8, ptr %out_sso.i552, i64 8
  %tot32.i590 = trunc nuw nsw i64 %tot.i559 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i552, i8 0, i64 16, i1 false)
  store i32 %tot32.i590, ptr %out_sso.i552, align 8
  %sso_dst_a.i591 = getelementptr inbounds nuw i8, ptr %out_sso.i552, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i591, ptr nonnull align 4 %atmp.i550, i64 %alen.i555, i1 false)
  %sso_dst_b.i592 = getelementptr inbounds nuw i8, ptr %sso_dst_a.i591, i64 %alen.i555
  store i8 44, ptr %sso_dst_b.i592, align 1
  %rw0.i593 = load i64, ptr %out_sso.i552, align 8
  %rw1.i594 = load i64, ptr %out_sso8.i589, align 8
  %rs0.i595 = insertvalue %ArchxStr poison, i64 %rw0.i593, 0
  %rs1.i596 = insertvalue %ArchxStr %rs0.i595, i64 %rw1.i594, 1
  br label %archx_str_concat.exit603

alloc_heap.i573:                                  ; preds = %mat_b.i566.thread, %mat_b.i566
  %aptr.i5671869 = phi ptr [ %alptr.i565, %mat_b.i566.thread ], [ %atmp.i550, %mat_b.i566 ]
  %hp.i574 = call noalias align 16 ptr @malloc(i64 %tot.i559)
  %hnull.i575 = icmp eq ptr %hp.i574, null
  br i1 %hnull.i575, label %oom.i587, label %copy_long.i576

copy_long.i576:                                   ; preds = %alloc_heap.i573
  %hp_i.i577 = ptrtoint ptr %hp.i574 to i64
  %htagged.i578 = or disjoint i64 %hp_i.i577, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i574, ptr nonnull align 1 %aptr.i5671869, i64 %alen.i555, i1 false)
  %dst_b.i579 = getelementptr inbounds nuw i8, ptr %hp.i574, i64 %alen.i555
  store i8 44, ptr %dst_b.i579, align 1
  %pref32.i580 = load i32, ptr %hp.i574, align 16
  %pref64.i581 = zext i32 %pref32.i580 to i64
  %pref_sh.i582 = shl nuw i64 %pref64.i581, 32
  %w0_out.i583 = or disjoint i64 %pref_sh.i582, %tot.i559
  %ls0.i584 = insertvalue %ArchxStr poison, i64 %w0_out.i583, 0
  %ls1.i585 = insertvalue %ArchxStr %ls0.i584, i64 %htagged.i578, 1
  br label %archx_str_concat.exit603

archx_str_concat.exit603:                         ; preds = %archx_str_concat.exit549, %build_sso.i588, %copy_long.i576
  %common.ret.op.i586 = phi %ArchxStr [ %rs1.i596, %build_sso.i588 ], [ %ls1.i585, %copy_long.i576 ], [ { i64 188978561025, i64 0 }, %archx_str_concat.exit549 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i550)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i552)
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i1422)
  %n32.i1423 = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i1422, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 %var.hi.11.1.i.1)
  %len.i1424 = sext i32 %n32.i1423 to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i1421)
  %z.i.i1425 = icmp slt i32 %n32.i1423, 1
  br i1 %z.i.i1425, label %archx_str_from_int.exit1449, label %chk_sso.i.i1426

oom.i.i1441:                                      ; preds = %alloc_heap.i.i1428
  call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i1426:                                  ; preds = %archx_str_concat.exit603
  %short.i.i1427 = icmp samesign ult i32 %n32.i1423, 13
  br i1 %short.i.i1427, label %pack_sso.i.i1442, label %alloc_heap.i.i1428

pack_sso.i.i1442:                                 ; preds = %chk_sso.i.i1426
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i1421, i8 0, i64 16, i1 false)
  store i32 %n32.i1423, ptr %sso.i.i1421, align 8
  %sso.i.i1421.4.sroa_idx = getelementptr inbounds nuw i8, ptr %sso.i.i1421, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i1421.4.sroa_idx, ptr nonnull readonly align 8 %buf.i1422, i64 %len.i1424, i1 false)
  %sso.i.i1421.0.sso.i.i1421.0.sso.i.i1421.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1444 = load i64, ptr %sso.i.i1421, align 8
  %sso.i.i1421.8.sroa_idx = getelementptr inbounds nuw i8, ptr %sso.i.i1421, i64 8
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
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i1429, ptr nonnull readonly align 8 %buf.i1422, i64 %len.i1424, i1 false)
  %pref32.i.i1434 = load i32, ptr %hp.i.i1429, align 16
  %pref64.i.i1435 = zext i32 %pref32.i.i1434 to i64
  %pref_sh.i.i1436 = shl nuw i64 %pref64.i.i1435, 32
  %w0_out.i.i1437 = or disjoint i64 %pref_sh.i.i1436, %len.i1424
  %ls0.i.i1438 = insertvalue %ArchxStr poison, i64 %w0_out.i.i1437, 0
  %ls1.i.i1439 = insertvalue %ArchxStr %ls0.i.i1438, i64 %htagged.i.i1433, 1
  br label %archx_str_from_int.exit1449

archx_str_from_int.exit1449:                      ; preds = %archx_str_concat.exit603, %pack_sso.i.i1442, %copy_long.i.i1431
  %common.ret.op.i.i1440 = phi %ArchxStr [ %ss1.i.i1448, %pack_sso.i.i1442 ], [ %ls1.i.i1439, %copy_long.i.i1431 ], [ zeroinitializer, %archx_str_concat.exit603 ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i1421)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %buf.i1422)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i604)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i605)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i606)
  %aw0.i607 = extractvalue %ArchxStr %common.ret.op.i586, 0
  %aw1.i608 = extractvalue %ArchxStr %common.ret.op.i586, 1
  %bw0.i609 = extractvalue %ArchxStr %common.ret.op.i.i1440, 0
  %bw1.i610 = extractvalue %ArchxStr %common.ret.op.i.i1440, 1
  %alen.i611 = and i64 %aw0.i607, 4294967295
  %blen.i612 = and i64 %bw0.i609, 4294967295
  %az.i613 = icmp eq i64 %alen.i611, 0
  br i1 %az.i613, label %ret_b_clone.i667, label %chk_bz.i614

ret_b_clone.i667:                                 ; preds = %archx_str_from_int.exit1449
  %long.i1452 = icmp samesign ult i64 %blen.i612, 13
  %tag.i1456 = and i64 %bw1.i610, 3
  %owned.not.i1457 = icmp eq i64 %tag.i1456, 0
  %or.cond1886 = select i1 %long.i1452, i1 true, i1 %owned.not.i1457
  br i1 %or.cond1886, label %archx_str_concat.exit669, label %dup_heap.i1458

dup_heap.i1458:                                   ; preds = %ret_b_clone.i667
  %dst.i1459 = call noalias align 16 ptr @malloc(i64 %blen.i612)
  %isnull.i1460 = icmp eq ptr %dst.i1459, null
  br i1 %isnull.i1460, label %oom.i1467, label %copy.i1461

oom.i1467:                                        ; preds = %dup_heap.i1458
  call fastcc void @archx_oom_fail()
  unreachable

copy.i1461:                                       ; preds = %dup_heap.i1458
  %src_i.i1462 = and i64 %bw1.i610, -4
  %src.i1463 = inttoptr i64 %src_i.i1462 to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i1459, ptr nonnull align 4 %src.i1463, i64 %blen.i612, i1 false)
  %dst_i.i1464 = ptrtoint ptr %dst.i1459 to i64
  %tagged.i1465 = or disjoint i64 %dst_i.i1464, 1
  %out.i1466 = insertvalue %ArchxStr %common.ret.op.i.i1440, i64 %tagged.i1465, 1
  br label %archx_str_concat.exit669

chk_bz.i614:                                      ; preds = %archx_str_from_int.exit1449
  %bz.i615 = icmp eq i64 %blen.i612, 0
  br i1 %bz.i615, label %ret_a_clone.i665, label %calc_tot.i616

ret_a_clone.i665:                                 ; preds = %chk_bz.i614
  %long.i1471 = icmp samesign ult i64 %alen.i611, 13
  %tag.i1475 = and i64 %aw1.i608, 3
  %owned.not.i1476 = icmp eq i64 %tag.i1475, 0
  %or.cond1887 = select i1 %long.i1471, i1 true, i1 %owned.not.i1476
  br i1 %or.cond1887, label %archx_str_concat.exit669, label %dup_heap.i1477

dup_heap.i1477:                                   ; preds = %ret_a_clone.i665
  %dst.i1478 = call noalias align 16 ptr @malloc(i64 %alen.i611)
  %isnull.i1479 = icmp eq ptr %dst.i1478, null
  br i1 %isnull.i1479, label %oom.i1486, label %copy.i1480

oom.i1486:                                        ; preds = %dup_heap.i1477
  call fastcc void @archx_oom_fail()
  unreachable

copy.i1480:                                       ; preds = %dup_heap.i1477
  %src_i.i1481 = and i64 %aw1.i608, -4
  %src.i1482 = inttoptr i64 %src_i.i1481 to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i1478, ptr nonnull align 4 %src.i1482, i64 %alen.i611, i1 false)
  %dst_i.i1483 = ptrtoint ptr %dst.i1478 to i64
  %tagged.i1484 = or disjoint i64 %dst_i.i1483, 1
  %out.i1485 = insertvalue %ArchxStr %common.ret.op.i586, i64 %tagged.i1484, 1
  br label %archx_str_concat.exit669

calc_tot.i616:                                    ; preds = %chk_bz.i614
  %tot.i617 = add nuw nsw i64 %blen.i612, %alen.i611
  %too_big.i618 = icmp samesign ugt i64 %tot.i617, 2147483647
  br i1 %too_big.i618, label %oom.i647, label %mat_a.i619

oom.i647:                                         ; preds = %alloc_heap.i633, %calc_tot.i616
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i619:                                       ; preds = %calc_tot.i616
  %ashort.i620 = icmp samesign ult i64 %alen.i611, 13
  br i1 %ashort.i620, label %mat_a_short.i661, label %mat_a_long.i621

mat_a_short.i661:                                 ; preds = %mat_a.i619
  %ap4.i662 = lshr i64 %aw0.i607, 32
  %ap4_32.i663 = trunc nuw i64 %ap4.i662 to i32
  store i32 %ap4_32.i663, ptr %atmp.i604, align 4
  %atmp4.i664 = getelementptr inbounds nuw i8, ptr %atmp.i604, i64 4
  store i64 %aw1.i608, ptr %atmp4.i664, align 4
  br label %mat_b.i624

mat_a_long.i621:                                  ; preds = %mat_a.i619
  %araw.i622 = and i64 %aw1.i608, -4
  %alptr.i623 = inttoptr i64 %araw.i622 to ptr
  br label %mat_b.i624

mat_b.i624:                                       ; preds = %mat_a_long.i621, %mat_a_short.i661
  %aptr.i625 = phi ptr [ %atmp.i604, %mat_a_short.i661 ], [ %alptr.i623, %mat_a_long.i621 ]
  %bshort.i626 = icmp samesign ult i64 %blen.i612, 13
  br i1 %bshort.i626, label %mat_b_short.i657, label %mat_b_long.i627

mat_b_short.i657:                                 ; preds = %mat_b.i624
  %bp4.i658 = lshr i64 %bw0.i609, 32
  %bp4_32.i659 = trunc nuw i64 %bp4.i658 to i32
  store i32 %bp4_32.i659, ptr %btmp.i605, align 4
  %btmp4.i660 = getelementptr inbounds nuw i8, ptr %btmp.i605, i64 4
  store i64 %bw1.i610, ptr %btmp4.i660, align 4
  br label %build.i630

mat_b_long.i627:                                  ; preds = %mat_b.i624
  %braw.i628 = and i64 %bw1.i610, -4
  %blptr.i629 = inttoptr i64 %braw.i628 to ptr
  br label %build.i630

build.i630:                                       ; preds = %mat_b_long.i627, %mat_b_short.i657
  %bptr.i631 = phi ptr [ %btmp.i605, %mat_b_short.i657 ], [ %blptr.i629, %mat_b_long.i627 ]
  %fits_sso.i632 = icmp samesign ult i64 %tot.i617, 13
  br i1 %fits_sso.i632, label %build_sso.i648, label %alloc_heap.i633

build_sso.i648:                                   ; preds = %build.i630
  %out_sso8.i649 = getelementptr inbounds nuw i8, ptr %out_sso.i606, i64 8
  %tot32.i650 = trunc nuw nsw i64 %tot.i617 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i606, i8 0, i64 16, i1 false)
  store i32 %tot32.i650, ptr %out_sso.i606, align 8
  %sso_dst_a.i651 = getelementptr inbounds nuw i8, ptr %out_sso.i606, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i651, ptr nonnull align 1 %aptr.i625, i64 %alen.i611, i1 false)
  %sso_dst_b.i652 = getelementptr inbounds nuw i8, ptr %sso_dst_a.i651, i64 %alen.i611
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %sso_dst_b.i652, ptr nonnull align 1 %bptr.i631, i64 %blen.i612, i1 false)
  %rw0.i653 = load i64, ptr %out_sso.i606, align 8
  %rw1.i654 = load i64, ptr %out_sso8.i649, align 8
  %rs0.i655 = insertvalue %ArchxStr poison, i64 %rw0.i653, 0
  %rs1.i656 = insertvalue %ArchxStr %rs0.i655, i64 %rw1.i654, 1
  br label %archx_str_concat.exit669

alloc_heap.i633:                                  ; preds = %build.i630
  %hp.i634 = call noalias align 16 ptr @malloc(i64 %tot.i617)
  %hnull.i635 = icmp eq ptr %hp.i634, null
  br i1 %hnull.i635, label %oom.i647, label %copy_long.i636

copy_long.i636:                                   ; preds = %alloc_heap.i633
  %hp_i.i637 = ptrtoint ptr %hp.i634 to i64
  %htagged.i638 = or disjoint i64 %hp_i.i637, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i634, ptr nonnull align 1 %aptr.i625, i64 %alen.i611, i1 false)
  %dst_b.i639 = getelementptr inbounds nuw i8, ptr %hp.i634, i64 %alen.i611
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst_b.i639, ptr nonnull align 1 %bptr.i631, i64 %blen.i612, i1 false)
  %pref32.i640 = load i32, ptr %hp.i634, align 16
  %pref64.i641 = zext i32 %pref32.i640 to i64
  %pref_sh.i642 = shl nuw i64 %pref64.i641, 32
  %w0_out.i643 = or disjoint i64 %pref_sh.i642, %tot.i617
  %ls0.i644 = insertvalue %ArchxStr poison, i64 %w0_out.i643, 0
  %ls1.i645 = insertvalue %ArchxStr %ls0.i644, i64 %htagged.i638, 1
  br label %archx_str_concat.exit669

archx_str_concat.exit669:                         ; preds = %copy.i1480, %ret_a_clone.i665, %copy.i1461, %ret_b_clone.i667, %build_sso.i648, %copy_long.i636
  %common.ret.op.i646 = phi %ArchxStr [ %rs1.i656, %build_sso.i648 ], [ %ls1.i645, %copy_long.i636 ], [ %out.i1466, %copy.i1461 ], [ %common.ret.op.i.i1440, %ret_b_clone.i667 ], [ %out.i1485, %copy.i1480 ], [ %common.ret.op.i586, %ret_a_clone.i665 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i604)
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i605)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i606)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i670)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i672)
  %aw0.i673 = extractvalue %ArchxStr %common.ret.op.i646, 0
  %aw1.i674 = extractvalue %ArchxStr %common.ret.op.i646, 1
  %alen.i675 = and i64 %aw0.i673, 4294967295
  %az.i676 = icmp eq i64 %alen.i675, 0
  br i1 %az.i676, label %archx_str_concat.exit723, label %chk_bz.i677

chk_bz.i677:                                      ; preds = %archx_str_concat.exit669
  %tot.i679 = add nuw nsw i64 %alen.i675, 1
  %too_big.i680 = icmp samesign ugt i64 %alen.i675, 2147483646
  br i1 %too_big.i680, label %oom.i707, label %mat_a.i681

oom.i707:                                         ; preds = %alloc_heap.i693, %chk_bz.i677
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i681:                                       ; preds = %chk_bz.i677
  %ashort.i682 = icmp samesign ult i64 %alen.i675, 13
  br i1 %ashort.i682, label %mat_b.i686, label %mat_b.i686.thread

mat_b.i686.thread:                                ; preds = %mat_a.i681
  %araw.i684 = and i64 %aw1.i674, -4
  %alptr.i685 = inttoptr i64 %araw.i684 to ptr
  br label %alloc_heap.i693

mat_b.i686:                                       ; preds = %mat_a.i681
  %ap4.i718 = lshr i64 %aw0.i673, 32
  %ap4_32.i719 = trunc nuw i64 %ap4.i718 to i32
  store i32 %ap4_32.i719, ptr %atmp.i670, align 4
  %atmp4.i720 = getelementptr inbounds nuw i8, ptr %atmp.i670, i64 4
  store i64 %aw1.i674, ptr %atmp4.i720, align 4
  %fits_sso.i692.not = icmp eq i64 %alen.i675, 12
  br i1 %fits_sso.i692.not, label %alloc_heap.i693, label %build_sso.i708

build_sso.i708:                                   ; preds = %mat_b.i686
  %out_sso8.i709 = getelementptr inbounds nuw i8, ptr %out_sso.i672, i64 8
  %tot32.i710 = trunc nuw nsw i64 %tot.i679 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i672, i8 0, i64 16, i1 false)
  store i32 %tot32.i710, ptr %out_sso.i672, align 8
  %sso_dst_a.i711 = getelementptr inbounds nuw i8, ptr %out_sso.i672, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i711, ptr nonnull align 4 %atmp.i670, i64 %alen.i675, i1 false)
  %sso_dst_b.i712 = getelementptr inbounds nuw i8, ptr %sso_dst_a.i711, i64 %alen.i675
  store i8 44, ptr %sso_dst_b.i712, align 1
  %rw0.i713 = load i64, ptr %out_sso.i672, align 8
  %rw1.i714 = load i64, ptr %out_sso8.i709, align 8
  %rs0.i715 = insertvalue %ArchxStr poison, i64 %rw0.i713, 0
  %rs1.i716 = insertvalue %ArchxStr %rs0.i715, i64 %rw1.i714, 1
  br label %archx_str_concat.exit723

alloc_heap.i693:                                  ; preds = %mat_b.i686.thread, %mat_b.i686
  %aptr.i6871872 = phi ptr [ %alptr.i685, %mat_b.i686.thread ], [ %atmp.i670, %mat_b.i686 ]
  %hp.i694 = call noalias align 16 ptr @malloc(i64 %tot.i679)
  %hnull.i695 = icmp eq ptr %hp.i694, null
  br i1 %hnull.i695, label %oom.i707, label %copy_long.i696

copy_long.i696:                                   ; preds = %alloc_heap.i693
  %hp_i.i697 = ptrtoint ptr %hp.i694 to i64
  %htagged.i698 = or disjoint i64 %hp_i.i697, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i694, ptr nonnull align 1 %aptr.i6871872, i64 %alen.i675, i1 false)
  %dst_b.i699 = getelementptr inbounds nuw i8, ptr %hp.i694, i64 %alen.i675
  store i8 44, ptr %dst_b.i699, align 1
  %pref32.i700 = load i32, ptr %hp.i694, align 16
  %pref64.i701 = zext i32 %pref32.i700 to i64
  %pref_sh.i702 = shl nuw i64 %pref64.i701, 32
  %w0_out.i703 = or disjoint i64 %pref_sh.i702, %tot.i679
  %ls0.i704 = insertvalue %ArchxStr poison, i64 %w0_out.i703, 0
  %ls1.i705 = insertvalue %ArchxStr %ls0.i704, i64 %htagged.i698, 1
  br label %archx_str_concat.exit723

archx_str_concat.exit723:                         ; preds = %archx_str_concat.exit669, %build_sso.i708, %copy_long.i696
  %common.ret.op.i706 = phi %ArchxStr [ %rs1.i716, %build_sso.i708 ], [ %ls1.i705, %copy_long.i696 ], [ { i64 188978561025, i64 0 }, %archx_str_concat.exit669 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i670)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i672)
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i1490)
  %n32.i1491 = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i1490, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 %t32.i1156.1)
  %len.i1492 = sext i32 %n32.i1491 to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i1489)
  %z.i.i1493 = icmp slt i32 %n32.i1491, 1
  br i1 %z.i.i1493, label %archx_str_from_int.exit1517, label %chk_sso.i.i1494

oom.i.i1509:                                      ; preds = %alloc_heap.i.i1496
  call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i1494:                                  ; preds = %archx_str_concat.exit723
  %short.i.i1495 = icmp samesign ult i32 %n32.i1491, 13
  br i1 %short.i.i1495, label %pack_sso.i.i1510, label %alloc_heap.i.i1496

pack_sso.i.i1510:                                 ; preds = %chk_sso.i.i1494
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i1489, i8 0, i64 16, i1 false)
  store i32 %n32.i1491, ptr %sso.i.i1489, align 8
  %sso.i.i1489.4.sroa_idx = getelementptr inbounds nuw i8, ptr %sso.i.i1489, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i1489.4.sroa_idx, ptr nonnull readonly align 8 %buf.i1490, i64 %len.i1492, i1 false)
  %sso.i.i1489.0.sso.i.i1489.0.sso.i.i1489.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1512 = load i64, ptr %sso.i.i1489, align 8
  %sso.i.i1489.8.sroa_idx = getelementptr inbounds nuw i8, ptr %sso.i.i1489, i64 8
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
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i1497, ptr nonnull readonly align 8 %buf.i1490, i64 %len.i1492, i1 false)
  %pref32.i.i1502 = load i32, ptr %hp.i.i1497, align 16
  %pref64.i.i1503 = zext i32 %pref32.i.i1502 to i64
  %pref_sh.i.i1504 = shl nuw i64 %pref64.i.i1503, 32
  %w0_out.i.i1505 = or disjoint i64 %pref_sh.i.i1504, %len.i1492
  %ls0.i.i1506 = insertvalue %ArchxStr poison, i64 %w0_out.i.i1505, 0
  %ls1.i.i1507 = insertvalue %ArchxStr %ls0.i.i1506, i64 %htagged.i.i1501, 1
  br label %archx_str_from_int.exit1517

archx_str_from_int.exit1517:                      ; preds = %archx_str_concat.exit723, %pack_sso.i.i1510, %copy_long.i.i1499
  %common.ret.op.i.i1508 = phi %ArchxStr [ %ss1.i.i1516, %pack_sso.i.i1510 ], [ %ls1.i.i1507, %copy_long.i.i1499 ], [ zeroinitializer, %archx_str_concat.exit723 ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i1489)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %buf.i1490)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i724)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i725)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i726)
  %aw0.i727 = extractvalue %ArchxStr %common.ret.op.i706, 0
  %aw1.i728 = extractvalue %ArchxStr %common.ret.op.i706, 1
  %bw0.i729 = extractvalue %ArchxStr %common.ret.op.i.i1508, 0
  %bw1.i730 = extractvalue %ArchxStr %common.ret.op.i.i1508, 1
  %alen.i731 = and i64 %aw0.i727, 4294967295
  %blen.i732 = and i64 %bw0.i729, 4294967295
  %az.i733 = icmp eq i64 %alen.i731, 0
  br i1 %az.i733, label %ret_b_clone.i787, label %chk_bz.i734

ret_b_clone.i787:                                 ; preds = %archx_str_from_int.exit1517
  %long.i1520 = icmp samesign ult i64 %blen.i732, 13
  %tag.i1524 = and i64 %bw1.i730, 3
  %owned.not.i1525 = icmp eq i64 %tag.i1524, 0
  %or.cond1888 = select i1 %long.i1520, i1 true, i1 %owned.not.i1525
  br i1 %or.cond1888, label %archx_str_concat.exit789, label %dup_heap.i1526

dup_heap.i1526:                                   ; preds = %ret_b_clone.i787
  %dst.i1527 = call noalias align 16 ptr @malloc(i64 %blen.i732)
  %isnull.i1528 = icmp eq ptr %dst.i1527, null
  br i1 %isnull.i1528, label %oom.i1535, label %copy.i1529

oom.i1535:                                        ; preds = %dup_heap.i1526
  call fastcc void @archx_oom_fail()
  unreachable

copy.i1529:                                       ; preds = %dup_heap.i1526
  %src_i.i1530 = and i64 %bw1.i730, -4
  %src.i1531 = inttoptr i64 %src_i.i1530 to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i1527, ptr nonnull align 4 %src.i1531, i64 %blen.i732, i1 false)
  %dst_i.i1532 = ptrtoint ptr %dst.i1527 to i64
  %tagged.i1533 = or disjoint i64 %dst_i.i1532, 1
  %out.i1534 = insertvalue %ArchxStr %common.ret.op.i.i1508, i64 %tagged.i1533, 1
  br label %archx_str_concat.exit789

chk_bz.i734:                                      ; preds = %archx_str_from_int.exit1517
  %bz.i735 = icmp eq i64 %blen.i732, 0
  br i1 %bz.i735, label %ret_a_clone.i785, label %calc_tot.i736

ret_a_clone.i785:                                 ; preds = %chk_bz.i734
  %long.i1539 = icmp samesign ult i64 %alen.i731, 13
  %tag.i1543 = and i64 %aw1.i728, 3
  %owned.not.i1544 = icmp eq i64 %tag.i1543, 0
  %or.cond1889 = select i1 %long.i1539, i1 true, i1 %owned.not.i1544
  br i1 %or.cond1889, label %archx_str_concat.exit789, label %dup_heap.i1545

dup_heap.i1545:                                   ; preds = %ret_a_clone.i785
  %dst.i1546 = call noalias align 16 ptr @malloc(i64 %alen.i731)
  %isnull.i1547 = icmp eq ptr %dst.i1546, null
  br i1 %isnull.i1547, label %oom.i1554, label %copy.i1548

oom.i1554:                                        ; preds = %dup_heap.i1545
  call fastcc void @archx_oom_fail()
  unreachable

copy.i1548:                                       ; preds = %dup_heap.i1545
  %src_i.i1549 = and i64 %aw1.i728, -4
  %src.i1550 = inttoptr i64 %src_i.i1549 to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i1546, ptr nonnull align 4 %src.i1550, i64 %alen.i731, i1 false)
  %dst_i.i1551 = ptrtoint ptr %dst.i1546 to i64
  %tagged.i1552 = or disjoint i64 %dst_i.i1551, 1
  %out.i1553 = insertvalue %ArchxStr %common.ret.op.i706, i64 %tagged.i1552, 1
  br label %archx_str_concat.exit789

calc_tot.i736:                                    ; preds = %chk_bz.i734
  %tot.i737 = add nuw nsw i64 %blen.i732, %alen.i731
  %too_big.i738 = icmp samesign ugt i64 %tot.i737, 2147483647
  br i1 %too_big.i738, label %oom.i767, label %mat_a.i739

oom.i767:                                         ; preds = %alloc_heap.i753, %calc_tot.i736
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i739:                                       ; preds = %calc_tot.i736
  %ashort.i740 = icmp samesign ult i64 %alen.i731, 13
  br i1 %ashort.i740, label %mat_a_short.i781, label %mat_a_long.i741

mat_a_short.i781:                                 ; preds = %mat_a.i739
  %ap4.i782 = lshr i64 %aw0.i727, 32
  %ap4_32.i783 = trunc nuw i64 %ap4.i782 to i32
  store i32 %ap4_32.i783, ptr %atmp.i724, align 4
  %atmp4.i784 = getelementptr inbounds nuw i8, ptr %atmp.i724, i64 4
  store i64 %aw1.i728, ptr %atmp4.i784, align 4
  br label %mat_b.i744

mat_a_long.i741:                                  ; preds = %mat_a.i739
  %araw.i742 = and i64 %aw1.i728, -4
  %alptr.i743 = inttoptr i64 %araw.i742 to ptr
  br label %mat_b.i744

mat_b.i744:                                       ; preds = %mat_a_long.i741, %mat_a_short.i781
  %aptr.i745 = phi ptr [ %atmp.i724, %mat_a_short.i781 ], [ %alptr.i743, %mat_a_long.i741 ]
  %bshort.i746 = icmp samesign ult i64 %blen.i732, 13
  br i1 %bshort.i746, label %mat_b_short.i777, label %mat_b_long.i747

mat_b_short.i777:                                 ; preds = %mat_b.i744
  %bp4.i778 = lshr i64 %bw0.i729, 32
  %bp4_32.i779 = trunc nuw i64 %bp4.i778 to i32
  store i32 %bp4_32.i779, ptr %btmp.i725, align 4
  %btmp4.i780 = getelementptr inbounds nuw i8, ptr %btmp.i725, i64 4
  store i64 %bw1.i730, ptr %btmp4.i780, align 4
  br label %build.i750

mat_b_long.i747:                                  ; preds = %mat_b.i744
  %braw.i748 = and i64 %bw1.i730, -4
  %blptr.i749 = inttoptr i64 %braw.i748 to ptr
  br label %build.i750

build.i750:                                       ; preds = %mat_b_long.i747, %mat_b_short.i777
  %bptr.i751 = phi ptr [ %btmp.i725, %mat_b_short.i777 ], [ %blptr.i749, %mat_b_long.i747 ]
  %fits_sso.i752 = icmp samesign ult i64 %tot.i737, 13
  br i1 %fits_sso.i752, label %build_sso.i768, label %alloc_heap.i753

build_sso.i768:                                   ; preds = %build.i750
  %out_sso8.i769 = getelementptr inbounds nuw i8, ptr %out_sso.i726, i64 8
  %tot32.i770 = trunc nuw nsw i64 %tot.i737 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i726, i8 0, i64 16, i1 false)
  store i32 %tot32.i770, ptr %out_sso.i726, align 8
  %sso_dst_a.i771 = getelementptr inbounds nuw i8, ptr %out_sso.i726, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i771, ptr nonnull align 1 %aptr.i745, i64 %alen.i731, i1 false)
  %sso_dst_b.i772 = getelementptr inbounds nuw i8, ptr %sso_dst_a.i771, i64 %alen.i731
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %sso_dst_b.i772, ptr nonnull align 1 %bptr.i751, i64 %blen.i732, i1 false)
  %rw0.i773 = load i64, ptr %out_sso.i726, align 8
  %rw1.i774 = load i64, ptr %out_sso8.i769, align 8
  %rs0.i775 = insertvalue %ArchxStr poison, i64 %rw0.i773, 0
  %rs1.i776 = insertvalue %ArchxStr %rs0.i775, i64 %rw1.i774, 1
  br label %archx_str_concat.exit789

alloc_heap.i753:                                  ; preds = %build.i750
  %hp.i754 = call noalias align 16 ptr @malloc(i64 %tot.i737)
  %hnull.i755 = icmp eq ptr %hp.i754, null
  br i1 %hnull.i755, label %oom.i767, label %copy_long.i756

copy_long.i756:                                   ; preds = %alloc_heap.i753
  %hp_i.i757 = ptrtoint ptr %hp.i754 to i64
  %htagged.i758 = or disjoint i64 %hp_i.i757, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i754, ptr nonnull align 1 %aptr.i745, i64 %alen.i731, i1 false)
  %dst_b.i759 = getelementptr inbounds nuw i8, ptr %hp.i754, i64 %alen.i731
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst_b.i759, ptr nonnull align 1 %bptr.i751, i64 %blen.i732, i1 false)
  %pref32.i760 = load i32, ptr %hp.i754, align 16
  %pref64.i761 = zext i32 %pref32.i760 to i64
  %pref_sh.i762 = shl nuw i64 %pref64.i761, 32
  %w0_out.i763 = or disjoint i64 %pref_sh.i762, %tot.i737
  %ls0.i764 = insertvalue %ArchxStr poison, i64 %w0_out.i763, 0
  %ls1.i765 = insertvalue %ArchxStr %ls0.i764, i64 %htagged.i758, 1
  br label %archx_str_concat.exit789

archx_str_concat.exit789:                         ; preds = %copy.i1548, %ret_a_clone.i785, %copy.i1529, %ret_b_clone.i787, %build_sso.i768, %copy_long.i756
  %common.ret.op.i766 = phi %ArchxStr [ %rs1.i776, %build_sso.i768 ], [ %ls1.i765, %copy_long.i756 ], [ %out.i1534, %copy.i1529 ], [ %common.ret.op.i.i1508, %ret_b_clone.i787 ], [ %out.i1553, %copy.i1548 ], [ %common.ret.op.i706, %ret_a_clone.i785 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i724)
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i725)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i726)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i790)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i792)
  %aw0.i793 = extractvalue %ArchxStr %common.ret.op.i766, 0
  %aw1.i794 = extractvalue %ArchxStr %common.ret.op.i766, 1
  %alen.i795 = and i64 %aw0.i793, 4294967295
  %az.i796 = icmp eq i64 %alen.i795, 0
  br i1 %az.i796, label %archx_str_concat.exit843, label %chk_bz.i797

chk_bz.i797:                                      ; preds = %archx_str_concat.exit789
  %tot.i799 = add nuw nsw i64 %alen.i795, 1
  %too_big.i800 = icmp samesign ugt i64 %alen.i795, 2147483646
  br i1 %too_big.i800, label %oom.i827, label %mat_a.i801

oom.i827:                                         ; preds = %alloc_heap.i813, %chk_bz.i797
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i801:                                       ; preds = %chk_bz.i797
  %ashort.i802 = icmp samesign ult i64 %alen.i795, 13
  br i1 %ashort.i802, label %mat_b.i806, label %mat_b.i806.thread

mat_b.i806.thread:                                ; preds = %mat_a.i801
  %araw.i804 = and i64 %aw1.i794, -4
  %alptr.i805 = inttoptr i64 %araw.i804 to ptr
  br label %alloc_heap.i813

mat_b.i806:                                       ; preds = %mat_a.i801
  %ap4.i838 = lshr i64 %aw0.i793, 32
  %ap4_32.i839 = trunc nuw i64 %ap4.i838 to i32
  store i32 %ap4_32.i839, ptr %atmp.i790, align 4
  %atmp4.i840 = getelementptr inbounds nuw i8, ptr %atmp.i790, i64 4
  store i64 %aw1.i794, ptr %atmp4.i840, align 4
  %fits_sso.i812.not = icmp eq i64 %alen.i795, 12
  br i1 %fits_sso.i812.not, label %alloc_heap.i813, label %build_sso.i828

build_sso.i828:                                   ; preds = %mat_b.i806
  %out_sso8.i829 = getelementptr inbounds nuw i8, ptr %out_sso.i792, i64 8
  %tot32.i830 = trunc nuw nsw i64 %tot.i799 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i792, i8 0, i64 16, i1 false)
  store i32 %tot32.i830, ptr %out_sso.i792, align 8
  %sso_dst_a.i831 = getelementptr inbounds nuw i8, ptr %out_sso.i792, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i831, ptr nonnull align 4 %atmp.i790, i64 %alen.i795, i1 false)
  %sso_dst_b.i832 = getelementptr inbounds nuw i8, ptr %sso_dst_a.i831, i64 %alen.i795
  store i8 44, ptr %sso_dst_b.i832, align 1
  %rw0.i833 = load i64, ptr %out_sso.i792, align 8
  %rw1.i834 = load i64, ptr %out_sso8.i829, align 8
  %rs0.i835 = insertvalue %ArchxStr poison, i64 %rw0.i833, 0
  %rs1.i836 = insertvalue %ArchxStr %rs0.i835, i64 %rw1.i834, 1
  br label %archx_str_concat.exit843

alloc_heap.i813:                                  ; preds = %mat_b.i806.thread, %mat_b.i806
  %aptr.i8071875 = phi ptr [ %alptr.i805, %mat_b.i806.thread ], [ %atmp.i790, %mat_b.i806 ]
  %hp.i814 = call noalias align 16 ptr @malloc(i64 %tot.i799)
  %hnull.i815 = icmp eq ptr %hp.i814, null
  br i1 %hnull.i815, label %oom.i827, label %copy_long.i816

copy_long.i816:                                   ; preds = %alloc_heap.i813
  %hp_i.i817 = ptrtoint ptr %hp.i814 to i64
  %htagged.i818 = or disjoint i64 %hp_i.i817, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i814, ptr nonnull align 1 %aptr.i8071875, i64 %alen.i795, i1 false)
  %dst_b.i819 = getelementptr inbounds nuw i8, ptr %hp.i814, i64 %alen.i795
  store i8 44, ptr %dst_b.i819, align 1
  %pref32.i820 = load i32, ptr %hp.i814, align 16
  %pref64.i821 = zext i32 %pref32.i820 to i64
  %pref_sh.i822 = shl nuw i64 %pref64.i821, 32
  %w0_out.i823 = or disjoint i64 %pref_sh.i822, %tot.i799
  %ls0.i824 = insertvalue %ArchxStr poison, i64 %w0_out.i823, 0
  %ls1.i825 = insertvalue %ArchxStr %ls0.i824, i64 %htagged.i818, 1
  br label %archx_str_concat.exit843

archx_str_concat.exit843:                         ; preds = %archx_str_concat.exit789, %build_sso.i828, %copy_long.i816
  %common.ret.op.i826 = phi %ArchxStr [ %rs1.i836, %build_sso.i828 ], [ %ls1.i825, %copy_long.i816 ], [ { i64 188978561025, i64 0 }, %archx_str_concat.exit789 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i790)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i792)
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i.i1558)
  %n32.i.i1560 = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i.i1558, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 %ifexpr.res.56.0)
  %len.i.i = sext i32 %n32.i.i1560 to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i.i1557)
  %z.i.i.i1561 = icmp slt i32 %n32.i.i1560, 1
  br i1 %z.i.i.i1561, label %archx_any_to_str.exit, label %chk_sso.i.i.i1562

oom.i.i.i1578:                                    ; preds = %alloc_heap.i.i.i1564
  call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i.i1562:                                ; preds = %archx_str_concat.exit843
  %short.i.i.i1563 = icmp samesign ult i32 %n32.i.i1560, 13
  br i1 %short.i.i.i1563, label %pack_sso.i.i.i1579, label %alloc_heap.i.i.i1564

pack_sso.i.i.i1579:                               ; preds = %chk_sso.i.i.i1562
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i.i1557, i8 0, i64 16, i1 false)
  store i32 %n32.i.i1560, ptr %sso.i.i.i1557, align 8
  %sso.i.i.i1557.4.sroa_idx = getelementptr inbounds nuw i8, ptr %sso.i.i.i1557, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i.i1557.4.sroa_idx, ptr nonnull readonly align 8 %buf.i.i1558, i64 %len.i.i, i1 false)
  %sso.i.i.i1557.0.sso.i.i.i1557.0.sso.i.i.i1557.0.sso.i.i.0.sso.i.i.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i.i1580 = load i64, ptr %sso.i.i.i1557, align 8
  %sso.i.i.i1557.8.sroa_idx = getelementptr inbounds nuw i8, ptr %sso.i.i.i1557, i64 8
  %sso.i.i.i1557.8.sso.i.i.i1557.8.sso.i.i.i1557.8.sso.i.i.8.sso.i.i.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i.i1581 = load i64, ptr %sso.i.i.i1557.8.sroa_idx, align 8
  %ss0.i.i.i1582 = insertvalue %ArchxStr poison, i64 %sso.i.i.i1557.0.sso.i.i.i1557.0.sso.i.i.i1557.0.sso.i.i.0.sso.i.i.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i.i1580, 0
  %ss1.i.i.i1583 = insertvalue %ArchxStr %ss0.i.i.i1582, i64 %sso.i.i.i1557.8.sso.i.i.i1557.8.sso.i.i.i1557.8.sso.i.i.8.sso.i.i.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i.i1581, 1
  br label %archx_any_to_str.exit

alloc_heap.i.i.i1564:                             ; preds = %chk_sso.i.i.i1562
  %hp.i.i.i1565 = call noalias align 16 ptr @malloc(i64 %len.i.i)
  %hnull.i.i.i1566 = icmp eq ptr %hp.i.i.i1565, null
  br i1 %hnull.i.i.i1566, label %oom.i.i.i1578, label %copy_long.i.i.i1567

copy_long.i.i.i1567:                              ; preds = %alloc_heap.i.i.i1564
  %hp_i.i.i.i1568 = ptrtoint ptr %hp.i.i.i1565 to i64
  %htagged.i.i.i1569 = or disjoint i64 %hp_i.i.i.i1568, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i.i1565, ptr nonnull readonly align 8 %buf.i.i1558, i64 %len.i.i, i1 false)
  %pref32.i.i.i1570 = load i32, ptr %hp.i.i.i1565, align 16
  %pref64.i.i.i1571 = zext i32 %pref32.i.i.i1570 to i64
  %pref_sh.i.i.i1572 = shl nuw i64 %pref64.i.i.i1571, 32
  %w0_out.i.i.i1573 = or disjoint i64 %pref_sh.i.i.i1572, %len.i.i
  %ls0.i.i.i1574 = insertvalue %ArchxStr poison, i64 %w0_out.i.i.i1573, 0
  %ls1.i.i.i1575 = insertvalue %ArchxStr %ls0.i.i.i1574, i64 %htagged.i.i.i1569, 1
  br label %archx_any_to_str.exit

archx_any_to_str.exit:                            ; preds = %archx_str_concat.exit843, %pack_sso.i.i.i1579, %copy_long.i.i.i1567
  %common.ret.op.i.i.i1577 = phi %ArchxStr [ %ss1.i.i.i1583, %pack_sso.i.i.i1579 ], [ %ls1.i.i.i1575, %copy_long.i.i.i1567 ], [ zeroinitializer, %archx_str_concat.exit843 ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i.i1557)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %buf.i.i1558)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i844)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i845)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i846)
  %aw0.i847 = extractvalue %ArchxStr %common.ret.op.i826, 0
  %aw1.i848 = extractvalue %ArchxStr %common.ret.op.i826, 1
  %bw0.i849 = extractvalue %ArchxStr %common.ret.op.i.i.i1577, 0
  %bw1.i850 = extractvalue %ArchxStr %common.ret.op.i.i.i1577, 1
  %alen.i851 = and i64 %aw0.i847, 4294967295
  %blen.i852 = and i64 %bw0.i849, 4294967295
  %az.i853 = icmp eq i64 %alen.i851, 0
  br i1 %az.i853, label %ret_b_clone.i907, label %chk_bz.i854

ret_b_clone.i907:                                 ; preds = %archx_any_to_str.exit
  %long.i1586 = icmp samesign ult i64 %blen.i852, 13
  %tag.i1590 = and i64 %bw1.i850, 3
  %owned.not.i1591 = icmp eq i64 %tag.i1590, 0
  %or.cond1890 = select i1 %long.i1586, i1 true, i1 %owned.not.i1591
  br i1 %or.cond1890, label %archx_str_concat.exit909, label %dup_heap.i1592

dup_heap.i1592:                                   ; preds = %ret_b_clone.i907
  %dst.i1593 = call noalias align 16 ptr @malloc(i64 %blen.i852)
  %isnull.i1594 = icmp eq ptr %dst.i1593, null
  br i1 %isnull.i1594, label %oom.i1601, label %copy.i1595

oom.i1601:                                        ; preds = %dup_heap.i1592
  call fastcc void @archx_oom_fail()
  unreachable

copy.i1595:                                       ; preds = %dup_heap.i1592
  %src_i.i1596 = and i64 %bw1.i850, -4
  %src.i1597 = inttoptr i64 %src_i.i1596 to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i1593, ptr nonnull align 4 %src.i1597, i64 %blen.i852, i1 false)
  %dst_i.i1598 = ptrtoint ptr %dst.i1593 to i64
  %tagged.i1599 = or disjoint i64 %dst_i.i1598, 1
  %out.i1600 = insertvalue %ArchxStr %common.ret.op.i.i.i1577, i64 %tagged.i1599, 1
  br label %archx_str_concat.exit909

chk_bz.i854:                                      ; preds = %archx_any_to_str.exit
  %bz.i855 = icmp eq i64 %blen.i852, 0
  br i1 %bz.i855, label %ret_a_clone.i905, label %calc_tot.i856

ret_a_clone.i905:                                 ; preds = %chk_bz.i854
  %long.i1605 = icmp samesign ult i64 %alen.i851, 13
  %tag.i1609 = and i64 %aw1.i848, 3
  %owned.not.i1610 = icmp eq i64 %tag.i1609, 0
  %or.cond1891 = select i1 %long.i1605, i1 true, i1 %owned.not.i1610
  br i1 %or.cond1891, label %archx_str_concat.exit909, label %dup_heap.i1611

dup_heap.i1611:                                   ; preds = %ret_a_clone.i905
  %dst.i1612 = call noalias align 16 ptr @malloc(i64 %alen.i851)
  %isnull.i1613 = icmp eq ptr %dst.i1612, null
  br i1 %isnull.i1613, label %oom.i1620, label %copy.i1614

oom.i1620:                                        ; preds = %dup_heap.i1611
  call fastcc void @archx_oom_fail()
  unreachable

copy.i1614:                                       ; preds = %dup_heap.i1611
  %src_i.i1615 = and i64 %aw1.i848, -4
  %src.i1616 = inttoptr i64 %src_i.i1615 to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i1612, ptr nonnull align 4 %src.i1616, i64 %alen.i851, i1 false)
  %dst_i.i1617 = ptrtoint ptr %dst.i1612 to i64
  %tagged.i1618 = or disjoint i64 %dst_i.i1617, 1
  %out.i1619 = insertvalue %ArchxStr %common.ret.op.i826, i64 %tagged.i1618, 1
  br label %archx_str_concat.exit909

calc_tot.i856:                                    ; preds = %chk_bz.i854
  %tot.i857 = add nuw nsw i64 %blen.i852, %alen.i851
  %too_big.i858 = icmp samesign ugt i64 %tot.i857, 2147483647
  br i1 %too_big.i858, label %oom.i887, label %mat_a.i859

oom.i887:                                         ; preds = %alloc_heap.i873, %calc_tot.i856
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i859:                                       ; preds = %calc_tot.i856
  %ashort.i860 = icmp samesign ult i64 %alen.i851, 13
  br i1 %ashort.i860, label %mat_a_short.i901, label %mat_a_long.i861

mat_a_short.i901:                                 ; preds = %mat_a.i859
  %ap4.i902 = lshr i64 %aw0.i847, 32
  %ap4_32.i903 = trunc nuw i64 %ap4.i902 to i32
  store i32 %ap4_32.i903, ptr %atmp.i844, align 4
  %atmp4.i904 = getelementptr inbounds nuw i8, ptr %atmp.i844, i64 4
  store i64 %aw1.i848, ptr %atmp4.i904, align 4
  br label %mat_b.i864

mat_a_long.i861:                                  ; preds = %mat_a.i859
  %araw.i862 = and i64 %aw1.i848, -4
  %alptr.i863 = inttoptr i64 %araw.i862 to ptr
  br label %mat_b.i864

mat_b.i864:                                       ; preds = %mat_a_long.i861, %mat_a_short.i901
  %aptr.i865 = phi ptr [ %atmp.i844, %mat_a_short.i901 ], [ %alptr.i863, %mat_a_long.i861 ]
  %bshort.i866 = icmp samesign ult i64 %blen.i852, 13
  br i1 %bshort.i866, label %mat_b_short.i897, label %mat_b_long.i867

mat_b_short.i897:                                 ; preds = %mat_b.i864
  %bp4.i898 = lshr i64 %bw0.i849, 32
  %bp4_32.i899 = trunc nuw i64 %bp4.i898 to i32
  store i32 %bp4_32.i899, ptr %btmp.i845, align 4
  %btmp4.i900 = getelementptr inbounds nuw i8, ptr %btmp.i845, i64 4
  store i64 %bw1.i850, ptr %btmp4.i900, align 4
  br label %build.i870

mat_b_long.i867:                                  ; preds = %mat_b.i864
  %braw.i868 = and i64 %bw1.i850, -4
  %blptr.i869 = inttoptr i64 %braw.i868 to ptr
  br label %build.i870

build.i870:                                       ; preds = %mat_b_long.i867, %mat_b_short.i897
  %bptr.i871 = phi ptr [ %btmp.i845, %mat_b_short.i897 ], [ %blptr.i869, %mat_b_long.i867 ]
  %fits_sso.i872 = icmp samesign ult i64 %tot.i857, 13
  br i1 %fits_sso.i872, label %build_sso.i888, label %alloc_heap.i873

build_sso.i888:                                   ; preds = %build.i870
  %out_sso8.i889 = getelementptr inbounds nuw i8, ptr %out_sso.i846, i64 8
  %tot32.i890 = trunc nuw nsw i64 %tot.i857 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i846, i8 0, i64 16, i1 false)
  store i32 %tot32.i890, ptr %out_sso.i846, align 8
  %sso_dst_a.i891 = getelementptr inbounds nuw i8, ptr %out_sso.i846, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i891, ptr nonnull align 1 %aptr.i865, i64 %alen.i851, i1 false)
  %sso_dst_b.i892 = getelementptr inbounds nuw i8, ptr %sso_dst_a.i891, i64 %alen.i851
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %sso_dst_b.i892, ptr nonnull align 1 %bptr.i871, i64 %blen.i852, i1 false)
  %rw0.i893 = load i64, ptr %out_sso.i846, align 8
  %rw1.i894 = load i64, ptr %out_sso8.i889, align 8
  %rs0.i895 = insertvalue %ArchxStr poison, i64 %rw0.i893, 0
  %rs1.i896 = insertvalue %ArchxStr %rs0.i895, i64 %rw1.i894, 1
  br label %archx_str_concat.exit909

alloc_heap.i873:                                  ; preds = %build.i870
  %hp.i874 = call noalias align 16 ptr @malloc(i64 %tot.i857)
  %hnull.i875 = icmp eq ptr %hp.i874, null
  br i1 %hnull.i875, label %oom.i887, label %copy_long.i876

copy_long.i876:                                   ; preds = %alloc_heap.i873
  %hp_i.i877 = ptrtoint ptr %hp.i874 to i64
  %htagged.i878 = or disjoint i64 %hp_i.i877, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i874, ptr nonnull align 1 %aptr.i865, i64 %alen.i851, i1 false)
  %dst_b.i879 = getelementptr inbounds nuw i8, ptr %hp.i874, i64 %alen.i851
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst_b.i879, ptr nonnull align 1 %bptr.i871, i64 %blen.i852, i1 false)
  %pref32.i880 = load i32, ptr %hp.i874, align 16
  %pref64.i881 = zext i32 %pref32.i880 to i64
  %pref_sh.i882 = shl nuw i64 %pref64.i881, 32
  %w0_out.i883 = or disjoint i64 %pref_sh.i882, %tot.i857
  %ls0.i884 = insertvalue %ArchxStr poison, i64 %w0_out.i883, 0
  %ls1.i885 = insertvalue %ArchxStr %ls0.i884, i64 %htagged.i878, 1
  br label %archx_str_concat.exit909

archx_str_concat.exit909:                         ; preds = %copy.i1614, %ret_a_clone.i905, %copy.i1595, %ret_b_clone.i907, %build_sso.i888, %copy_long.i876
  %common.ret.op.i886 = phi %ArchxStr [ %rs1.i896, %build_sso.i888 ], [ %ls1.i885, %copy_long.i876 ], [ %out.i1600, %copy.i1595 ], [ %common.ret.op.i.i.i1577, %ret_b_clone.i907 ], [ %out.i1619, %copy.i1614 ], [ %common.ret.op.i826, %ret_a_clone.i905 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i844)
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i845)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i846)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i910)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i912)
  %aw0.i913 = extractvalue %ArchxStr %common.ret.op.i886, 0
  %aw1.i914 = extractvalue %ArchxStr %common.ret.op.i886, 1
  %alen.i915 = and i64 %aw0.i913, 4294967295
  %az.i916 = icmp eq i64 %alen.i915, 0
  br i1 %az.i916, label %archx_str_concat.exit963, label %chk_bz.i917

chk_bz.i917:                                      ; preds = %archx_str_concat.exit909
  %tot.i919 = add nuw nsw i64 %alen.i915, 1
  %too_big.i920 = icmp samesign ugt i64 %alen.i915, 2147483646
  br i1 %too_big.i920, label %oom.i947, label %mat_a.i921

oom.i947:                                         ; preds = %alloc_heap.i933, %chk_bz.i917
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i921:                                       ; preds = %chk_bz.i917
  %ashort.i922 = icmp samesign ult i64 %alen.i915, 13
  br i1 %ashort.i922, label %mat_b.i926, label %mat_b.i926.thread

mat_b.i926.thread:                                ; preds = %mat_a.i921
  %araw.i924 = and i64 %aw1.i914, -4
  %alptr.i925 = inttoptr i64 %araw.i924 to ptr
  br label %alloc_heap.i933

mat_b.i926:                                       ; preds = %mat_a.i921
  %ap4.i958 = lshr i64 %aw0.i913, 32
  %ap4_32.i959 = trunc nuw i64 %ap4.i958 to i32
  store i32 %ap4_32.i959, ptr %atmp.i910, align 4
  %atmp4.i960 = getelementptr inbounds nuw i8, ptr %atmp.i910, i64 4
  store i64 %aw1.i914, ptr %atmp4.i960, align 4
  %fits_sso.i932.not = icmp eq i64 %alen.i915, 12
  br i1 %fits_sso.i932.not, label %alloc_heap.i933, label %build_sso.i948

build_sso.i948:                                   ; preds = %mat_b.i926
  %out_sso8.i949 = getelementptr inbounds nuw i8, ptr %out_sso.i912, i64 8
  %tot32.i950 = trunc nuw nsw i64 %tot.i919 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i912, i8 0, i64 16, i1 false)
  store i32 %tot32.i950, ptr %out_sso.i912, align 8
  %sso_dst_a.i951 = getelementptr inbounds nuw i8, ptr %out_sso.i912, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i951, ptr nonnull align 4 %atmp.i910, i64 %alen.i915, i1 false)
  %sso_dst_b.i952 = getelementptr inbounds nuw i8, ptr %sso_dst_a.i951, i64 %alen.i915
  store i8 44, ptr %sso_dst_b.i952, align 1
  %rw0.i953 = load i64, ptr %out_sso.i912, align 8
  %rw1.i954 = load i64, ptr %out_sso8.i949, align 8
  %rs0.i955 = insertvalue %ArchxStr poison, i64 %rw0.i953, 0
  %rs1.i956 = insertvalue %ArchxStr %rs0.i955, i64 %rw1.i954, 1
  br label %archx_str_concat.exit963

alloc_heap.i933:                                  ; preds = %mat_b.i926.thread, %mat_b.i926
  %aptr.i9271878 = phi ptr [ %alptr.i925, %mat_b.i926.thread ], [ %atmp.i910, %mat_b.i926 ]
  %hp.i934 = call noalias align 16 ptr @malloc(i64 %tot.i919)
  %hnull.i935 = icmp eq ptr %hp.i934, null
  br i1 %hnull.i935, label %oom.i947, label %copy_long.i936

copy_long.i936:                                   ; preds = %alloc_heap.i933
  %hp_i.i937 = ptrtoint ptr %hp.i934 to i64
  %htagged.i938 = or disjoint i64 %hp_i.i937, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i934, ptr nonnull align 1 %aptr.i9271878, i64 %alen.i915, i1 false)
  %dst_b.i939 = getelementptr inbounds nuw i8, ptr %hp.i934, i64 %alen.i915
  store i8 44, ptr %dst_b.i939, align 1
  %pref32.i940 = load i32, ptr %hp.i934, align 16
  %pref64.i941 = zext i32 %pref32.i940 to i64
  %pref_sh.i942 = shl nuw i64 %pref64.i941, 32
  %w0_out.i943 = or disjoint i64 %pref_sh.i942, %tot.i919
  %ls0.i944 = insertvalue %ArchxStr poison, i64 %w0_out.i943, 0
  %ls1.i945 = insertvalue %ArchxStr %ls0.i944, i64 %htagged.i938, 1
  br label %archx_str_concat.exit963

archx_str_concat.exit963:                         ; preds = %archx_str_concat.exit909, %build_sso.i948, %copy_long.i936
  %common.ret.op.i946 = phi %ArchxStr [ %rs1.i956, %build_sso.i948 ], [ %ls1.i945, %copy_long.i936 ], [ { i64 188978561025, i64 0 }, %archx_str_concat.exit909 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i910)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i912)
  %t98.fca.0.insert = insertvalue %ArchxStr poison, i64 %var.miss_label.63.sroa.0.0, 0
  %t98.fca.1.insert = insertvalue %ArchxStr %t98.fca.0.insert, i64 %var.miss_label.63.sroa.7.0, 1
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i964)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i965)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i966)
  %aw0.i967 = extractvalue %ArchxStr %common.ret.op.i946, 0
  %aw1.i968 = extractvalue %ArchxStr %common.ret.op.i946, 1
  %alen.i971 = and i64 %aw0.i967, 4294967295
  %blen.i972 = and i64 %var.miss_label.63.sroa.0.0, 4294967295
  %az.i973 = icmp eq i64 %alen.i971, 0
  br i1 %az.i973, label %ret_b_clone.i1027, label %chk_bz.i974

ret_b_clone.i1027:                                ; preds = %archx_str_concat.exit963
  %long.i1625 = icmp samesign ult i64 %blen.i972, 13
  %tag.i1629 = and i64 %var.miss_label.63.sroa.7.0, 3
  %owned.not.i1630 = icmp eq i64 %tag.i1629, 0
  %or.cond1892 = select i1 %long.i1625, i1 true, i1 %owned.not.i1630
  br i1 %or.cond1892, label %archx_str_concat.exit1029, label %dup_heap.i1631

dup_heap.i1631:                                   ; preds = %ret_b_clone.i1027
  %dst.i1632 = call noalias align 16 ptr @malloc(i64 %blen.i972)
  %isnull.i1633 = icmp eq ptr %dst.i1632, null
  br i1 %isnull.i1633, label %oom.i1640, label %copy.i1634

oom.i1640:                                        ; preds = %dup_heap.i1631
  call fastcc void @archx_oom_fail()
  unreachable

copy.i1634:                                       ; preds = %dup_heap.i1631
  %src_i.i1635 = and i64 %var.miss_label.63.sroa.7.0, -4
  %src.i1636 = inttoptr i64 %src_i.i1635 to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i1632, ptr nonnull align 4 %src.i1636, i64 %blen.i972, i1 false)
  %dst_i.i1637 = ptrtoint ptr %dst.i1632 to i64
  %tagged.i1638 = or disjoint i64 %dst_i.i1637, 1
  %out.i1639 = insertvalue %ArchxStr %t98.fca.1.insert, i64 %tagged.i1638, 1
  br label %archx_str_concat.exit1029

chk_bz.i974:                                      ; preds = %archx_str_concat.exit963
  %bz.i975 = icmp eq i64 %blen.i972, 0
  br i1 %bz.i975, label %ret_a_clone.i1025, label %calc_tot.i976

ret_a_clone.i1025:                                ; preds = %chk_bz.i974
  %long.i1644 = icmp samesign ult i64 %alen.i971, 13
  %tag.i1648 = and i64 %aw1.i968, 3
  %owned.not.i1649 = icmp eq i64 %tag.i1648, 0
  %or.cond1893 = select i1 %long.i1644, i1 true, i1 %owned.not.i1649
  br i1 %or.cond1893, label %archx_str_concat.exit1029, label %dup_heap.i1650

dup_heap.i1650:                                   ; preds = %ret_a_clone.i1025
  %dst.i1651 = call noalias align 16 ptr @malloc(i64 %alen.i971)
  %isnull.i1652 = icmp eq ptr %dst.i1651, null
  br i1 %isnull.i1652, label %oom.i1659, label %copy.i1653

oom.i1659:                                        ; preds = %dup_heap.i1650
  call fastcc void @archx_oom_fail()
  unreachable

copy.i1653:                                       ; preds = %dup_heap.i1650
  %src_i.i1654 = and i64 %aw1.i968, -4
  %src.i1655 = inttoptr i64 %src_i.i1654 to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i1651, ptr nonnull align 4 %src.i1655, i64 %alen.i971, i1 false)
  %dst_i.i1656 = ptrtoint ptr %dst.i1651 to i64
  %tagged.i1657 = or disjoint i64 %dst_i.i1656, 1
  %out.i1658 = insertvalue %ArchxStr %common.ret.op.i946, i64 %tagged.i1657, 1
  br label %archx_str_concat.exit1029

calc_tot.i976:                                    ; preds = %chk_bz.i974
  %tot.i977 = add nuw nsw i64 %alen.i971, %blen.i972
  %too_big.i978 = icmp samesign ugt i64 %tot.i977, 2147483647
  br i1 %too_big.i978, label %oom.i1007, label %mat_a.i979

oom.i1007:                                        ; preds = %alloc_heap.i993, %calc_tot.i976
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i979:                                       ; preds = %calc_tot.i976
  %ashort.i980 = icmp samesign ult i64 %alen.i971, 13
  br i1 %ashort.i980, label %mat_a_short.i1021, label %mat_a_long.i981

mat_a_short.i1021:                                ; preds = %mat_a.i979
  %ap4.i1022 = lshr i64 %aw0.i967, 32
  %ap4_32.i1023 = trunc nuw i64 %ap4.i1022 to i32
  store i32 %ap4_32.i1023, ptr %atmp.i964, align 4
  %atmp4.i1024 = getelementptr inbounds nuw i8, ptr %atmp.i964, i64 4
  store i64 %aw1.i968, ptr %atmp4.i1024, align 4
  br label %mat_b.i984

mat_a_long.i981:                                  ; preds = %mat_a.i979
  %araw.i982 = and i64 %aw1.i968, -4
  %alptr.i983 = inttoptr i64 %araw.i982 to ptr
  br label %mat_b.i984

mat_b.i984:                                       ; preds = %mat_a_long.i981, %mat_a_short.i1021
  %aptr.i985 = phi ptr [ %atmp.i964, %mat_a_short.i1021 ], [ %alptr.i983, %mat_a_long.i981 ]
  %bshort.i986 = icmp samesign ult i64 %blen.i972, 13
  br i1 %bshort.i986, label %mat_b_short.i1017, label %mat_b_long.i987

mat_b_short.i1017:                                ; preds = %mat_b.i984
  %bp4.i1018 = lshr i64 %var.miss_label.63.sroa.0.0, 32
  %bp4_32.i1019 = trunc nuw nsw i64 %bp4.i1018 to i32
  store i32 %bp4_32.i1019, ptr %btmp.i965, align 4
  %btmp4.i1020 = getelementptr inbounds nuw i8, ptr %btmp.i965, i64 4
  store i64 %var.miss_label.63.sroa.7.0, ptr %btmp4.i1020, align 4
  br label %build.i990

mat_b_long.i987:                                  ; preds = %mat_b.i984
  %braw.i988 = and i64 %var.miss_label.63.sroa.7.0, -4
  %blptr.i989 = inttoptr i64 %braw.i988 to ptr
  br label %build.i990

build.i990:                                       ; preds = %mat_b_long.i987, %mat_b_short.i1017
  %bptr.i991 = phi ptr [ %btmp.i965, %mat_b_short.i1017 ], [ %blptr.i989, %mat_b_long.i987 ]
  %fits_sso.i992 = icmp samesign ult i64 %tot.i977, 13
  br i1 %fits_sso.i992, label %build_sso.i1008, label %alloc_heap.i993

build_sso.i1008:                                  ; preds = %build.i990
  %out_sso8.i1009 = getelementptr inbounds nuw i8, ptr %out_sso.i966, i64 8
  %tot32.i1010 = trunc nuw nsw i64 %tot.i977 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i966, i8 0, i64 16, i1 false)
  store i32 %tot32.i1010, ptr %out_sso.i966, align 8
  %sso_dst_a.i1011 = getelementptr inbounds nuw i8, ptr %out_sso.i966, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i1011, ptr nonnull align 1 %aptr.i985, i64 %alen.i971, i1 false)
  %sso_dst_b.i1012 = getelementptr inbounds nuw i8, ptr %sso_dst_a.i1011, i64 %alen.i971
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %sso_dst_b.i1012, ptr nonnull align 1 %bptr.i991, i64 %blen.i972, i1 false)
  %rw0.i1013 = load i64, ptr %out_sso.i966, align 8
  %rw1.i1014 = load i64, ptr %out_sso8.i1009, align 8
  %rs0.i1015 = insertvalue %ArchxStr poison, i64 %rw0.i1013, 0
  %rs1.i1016 = insertvalue %ArchxStr %rs0.i1015, i64 %rw1.i1014, 1
  br label %archx_str_concat.exit1029

alloc_heap.i993:                                  ; preds = %build.i990
  %hp.i994 = call noalias align 16 ptr @malloc(i64 %tot.i977)
  %hnull.i995 = icmp eq ptr %hp.i994, null
  br i1 %hnull.i995, label %oom.i1007, label %copy_long.i996

copy_long.i996:                                   ; preds = %alloc_heap.i993
  %hp_i.i997 = ptrtoint ptr %hp.i994 to i64
  %htagged.i998 = or disjoint i64 %hp_i.i997, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i994, ptr nonnull align 1 %aptr.i985, i64 %alen.i971, i1 false)
  %dst_b.i999 = getelementptr inbounds nuw i8, ptr %hp.i994, i64 %alen.i971
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst_b.i999, ptr nonnull align 1 %bptr.i991, i64 %blen.i972, i1 false)
  %pref32.i1000 = load i32, ptr %hp.i994, align 16
  %pref64.i1001 = zext i32 %pref32.i1000 to i64
  %pref_sh.i1002 = shl nuw i64 %pref64.i1001, 32
  %w0_out.i1003 = or disjoint i64 %pref_sh.i1002, %tot.i977
  %ls0.i1004 = insertvalue %ArchxStr poison, i64 %w0_out.i1003, 0
  %ls1.i1005 = insertvalue %ArchxStr %ls0.i1004, i64 %htagged.i998, 1
  br label %archx_str_concat.exit1029

archx_str_concat.exit1029:                        ; preds = %copy.i1653, %ret_a_clone.i1025, %copy.i1634, %ret_b_clone.i1027, %build_sso.i1008, %copy_long.i996
  %common.ret.op.i1006 = phi %ArchxStr [ %rs1.i1016, %build_sso.i1008 ], [ %ls1.i1005, %copy_long.i996 ], [ %out.i1639, %copy.i1634 ], [ %t98.fca.1.insert, %ret_b_clone.i1027 ], [ %out.i1658, %copy.i1653 ], [ %common.ret.op.i946, %ret_a_clone.i1025 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i964)
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i965)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i966)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %tmp.i1661)
  %w0.i1662 = extractvalue %ArchxStr %common.ret.op.i1006, 0
  %w1.i1663 = extractvalue %ArchxStr %common.ret.op.i1006, 1
  %len.i1664 = and i64 %w0.i1662, 4294967295
  %short.i1665 = icmp samesign ult i64 %len.i1664, 13
  br i1 %short.i1665, label %emit.i1686, label %emit.thread.i1666

emit.thread.i1666:                                ; preds = %archx_str_concat.exit1029
  %raw.i1667 = and i64 %w1.i1663, -4
  %lptr.i1668 = inttoptr i64 %raw.i1667 to ptr
  br label %chk_nul.i1669

emit.i1686:                                       ; preds = %archx_str_concat.exit1029
  %p4.i1687 = lshr i64 %w0.i1662, 32
  %p4_32.i1688 = trunc nuw i64 %p4.i1687 to i32
  store i32 %p4_32.i1688, ptr %tmp.i1661, align 4
  %tmp4.i1689 = getelementptr inbounds nuw i8, ptr %tmp.i1661, i64 4
  store i64 %w1.i1663, ptr %tmp4.i1689, align 4
  %pos.not.i1690 = icmp eq i64 %len.i1664, 0
  br i1 %pos.not.i1690, label %do_nl.i1681, label %chk_nul.i1669

chk_nul.i1669:                                    ; preds = %emit.i1686, %emit.thread.i1666
  %data3.i1670 = phi ptr [ %lptr.i1668, %emit.thread.i1666 ], [ %tmp.i1661, %emit.i1686 ]
  %nul.i1671 = call ptr @memchr(ptr nonnull %data3.i1670, i32 0, i64 %len.i1664)
  %has_nul.not.i1672 = icmp eq ptr %nul.i1671, null
  br i1 %has_nul.not.i1672, label %fast_printf.i1683, label %byte_loop.i1673

fast_printf.i1683:                                ; preds = %chk_nul.i1669
  %len32.i1684 = trunc i64 %w0.i1662 to i32
  %np.i1685 = call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.pstr.nl, i32 %len32.i1684, ptr nonnull %data3.i1670)
  br label %archx_str_print.exit1691

byte_loop.i1673:                                  ; preds = %chk_nul.i1669, %byte_loop.i1673
  %bi.i1674 = phi i64 [ %bnext.i1679, %byte_loop.i1673 ], [ 0, %chk_nul.i1669 ]
  %bp.i1675 = getelementptr inbounds nuw i8, ptr %data3.i1670, i64 %bi.i1674
  %ch8.i1676 = load i8, ptr %bp.i1675, align 1
  %ch32.i1677 = zext i8 %ch8.i1676 to i32
  %pc.i1678 = call i32 @putchar(i32 %ch32.i1677)
  %bnext.i1679 = add nuw nsw i64 %bi.i1674, 1
  %exitcond.not.i1680 = icmp eq i64 %bnext.i1679, %len.i1664
  br i1 %exitcond.not.i1680, label %do_nl.i1681, label %byte_loop.i1673

do_nl.i1681:                                      ; preds = %byte_loop.i1673, %emit.i1686
  %nc.i1682 = call i32 @putchar(i32 10)
  br label %archx_str_print.exit1691

archx_str_print.exit1691:                         ; preds = %fast_printf.i1683, %do_nl.i1681
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %tmp.i1661)
  %tag.i88 = and i64 %w1.i1663, 1
  %owned.not.i89 = icmp eq i64 %tag.i88, 0
  %or.cond1894 = select i1 %short.i1665, i1 true, i1 %owned.not.i89
  br i1 %or.cond1894, label %archx_str_drop.exit93, label %do_free.i90

do_free.i90:                                      ; preds = %archx_str_print.exit1691
  %raw.i91 = and i64 %w1.i1663, -2
  %ptr.i92 = inttoptr i64 %raw.i91 to ptr
  call void @free(ptr %ptr.i92)
  br label %archx_str_drop.exit93

archx_str_drop.exit93:                            ; preds = %archx_str_print.exit1691, %do_free.i90
  %long.i96 = icmp samesign ult i64 %alen.i971, 13
  %tag.i99 = and i64 %aw1.i968, 1
  %owned.not.i100 = icmp eq i64 %tag.i99, 0
  %or.cond1895 = select i1 %long.i96, i1 true, i1 %owned.not.i100
  br i1 %or.cond1895, label %archx_str_drop.exit104, label %do_free.i101

do_free.i101:                                     ; preds = %archx_str_drop.exit93
  %raw.i102 = and i64 %aw1.i968, -2
  %ptr.i103 = inttoptr i64 %raw.i102 to ptr
  call void @free(ptr %ptr.i103)
  br label %archx_str_drop.exit104

archx_str_drop.exit104:                           ; preds = %archx_str_drop.exit93, %do_free.i101
  %long.i107 = icmp samesign ult i64 %alen.i915, 13
  %tag.i110 = and i64 %aw1.i914, 1
  %owned.not.i111 = icmp eq i64 %tag.i110, 0
  %or.cond1896 = select i1 %long.i107, i1 true, i1 %owned.not.i111
  br i1 %or.cond1896, label %archx_str_drop.exit115, label %do_free.i112

do_free.i112:                                     ; preds = %archx_str_drop.exit104
  %raw.i113 = and i64 %aw1.i914, -2
  %ptr.i114 = inttoptr i64 %raw.i113 to ptr
  call void @free(ptr %ptr.i114)
  br label %archx_str_drop.exit115

archx_str_drop.exit115:                           ; preds = %archx_str_drop.exit104, %do_free.i112
  %long.i118 = icmp samesign ult i64 %blen.i852, 13
  %tag.i121 = and i64 %bw1.i850, 1
  %owned.not.i122 = icmp eq i64 %tag.i121, 0
  %or.cond1897 = select i1 %long.i118, i1 true, i1 %owned.not.i122
  br i1 %or.cond1897, label %archx_str_drop.exit126, label %do_free.i123

do_free.i123:                                     ; preds = %archx_str_drop.exit115
  %raw.i124 = and i64 %bw1.i850, -2
  %ptr.i125 = inttoptr i64 %raw.i124 to ptr
  call void @free(ptr %ptr.i125)
  br label %archx_str_drop.exit126

archx_str_drop.exit126:                           ; preds = %archx_str_drop.exit115, %do_free.i123
  %long.i129 = icmp samesign ult i64 %alen.i851, 13
  %tag.i132 = and i64 %aw1.i848, 1
  %owned.not.i133 = icmp eq i64 %tag.i132, 0
  %or.cond1898 = select i1 %long.i129, i1 true, i1 %owned.not.i133
  br i1 %or.cond1898, label %archx_str_drop.exit137, label %do_free.i134

do_free.i134:                                     ; preds = %archx_str_drop.exit126
  %raw.i135 = and i64 %aw1.i848, -2
  %ptr.i136 = inttoptr i64 %raw.i135 to ptr
  call void @free(ptr %ptr.i136)
  br label %archx_str_drop.exit137

archx_str_drop.exit137:                           ; preds = %archx_str_drop.exit126, %do_free.i134
  %long.i140 = icmp samesign ult i64 %alen.i795, 13
  %tag.i143 = and i64 %aw1.i794, 1
  %owned.not.i144 = icmp eq i64 %tag.i143, 0
  %or.cond1899 = select i1 %long.i140, i1 true, i1 %owned.not.i144
  br i1 %or.cond1899, label %archx_str_drop.exit148, label %do_free.i145

do_free.i145:                                     ; preds = %archx_str_drop.exit137
  %raw.i146 = and i64 %aw1.i794, -2
  %ptr.i147 = inttoptr i64 %raw.i146 to ptr
  call void @free(ptr %ptr.i147)
  br label %archx_str_drop.exit148

archx_str_drop.exit148:                           ; preds = %archx_str_drop.exit137, %do_free.i145
  %long.i151 = icmp samesign ult i64 %blen.i732, 13
  %tag.i154 = and i64 %bw1.i730, 1
  %owned.not.i155 = icmp eq i64 %tag.i154, 0
  %or.cond1900 = select i1 %long.i151, i1 true, i1 %owned.not.i155
  br i1 %or.cond1900, label %archx_str_drop.exit159, label %do_free.i156

do_free.i156:                                     ; preds = %archx_str_drop.exit148
  %raw.i157 = and i64 %bw1.i730, -2
  %ptr.i158 = inttoptr i64 %raw.i157 to ptr
  call void @free(ptr %ptr.i158)
  br label %archx_str_drop.exit159

archx_str_drop.exit159:                           ; preds = %archx_str_drop.exit148, %do_free.i156
  %long.i162 = icmp samesign ult i64 %alen.i731, 13
  %tag.i165 = and i64 %aw1.i728, 1
  %owned.not.i166 = icmp eq i64 %tag.i165, 0
  %or.cond1901 = select i1 %long.i162, i1 true, i1 %owned.not.i166
  br i1 %or.cond1901, label %archx_str_drop.exit170, label %do_free.i167

do_free.i167:                                     ; preds = %archx_str_drop.exit159
  %raw.i168 = and i64 %aw1.i728, -2
  %ptr.i169 = inttoptr i64 %raw.i168 to ptr
  call void @free(ptr %ptr.i169)
  br label %archx_str_drop.exit170

archx_str_drop.exit170:                           ; preds = %archx_str_drop.exit159, %do_free.i167
  %long.i173 = icmp samesign ult i64 %alen.i675, 13
  %tag.i176 = and i64 %aw1.i674, 1
  %owned.not.i177 = icmp eq i64 %tag.i176, 0
  %or.cond1902 = select i1 %long.i173, i1 true, i1 %owned.not.i177
  br i1 %or.cond1902, label %archx_str_drop.exit181, label %do_free.i178

do_free.i178:                                     ; preds = %archx_str_drop.exit170
  %raw.i179 = and i64 %aw1.i674, -2
  %ptr.i180 = inttoptr i64 %raw.i179 to ptr
  call void @free(ptr %ptr.i180)
  br label %archx_str_drop.exit181

archx_str_drop.exit181:                           ; preds = %archx_str_drop.exit170, %do_free.i178
  %long.i184 = icmp samesign ult i64 %blen.i612, 13
  %tag.i187 = and i64 %bw1.i610, 1
  %owned.not.i188 = icmp eq i64 %tag.i187, 0
  %or.cond1903 = select i1 %long.i184, i1 true, i1 %owned.not.i188
  br i1 %or.cond1903, label %archx_str_drop.exit192, label %do_free.i189

do_free.i189:                                     ; preds = %archx_str_drop.exit181
  %raw.i190 = and i64 %bw1.i610, -2
  %ptr.i191 = inttoptr i64 %raw.i190 to ptr
  call void @free(ptr %ptr.i191)
  br label %archx_str_drop.exit192

archx_str_drop.exit192:                           ; preds = %archx_str_drop.exit181, %do_free.i189
  %long.i195 = icmp samesign ult i64 %alen.i611, 13
  %tag.i198 = and i64 %aw1.i608, 1
  %owned.not.i199 = icmp eq i64 %tag.i198, 0
  %or.cond1904 = select i1 %long.i195, i1 true, i1 %owned.not.i199
  br i1 %or.cond1904, label %archx_str_drop.exit203, label %do_free.i200

do_free.i200:                                     ; preds = %archx_str_drop.exit192
  %raw.i201 = and i64 %aw1.i608, -2
  %ptr.i202 = inttoptr i64 %raw.i201 to ptr
  call void @free(ptr %ptr.i202)
  br label %archx_str_drop.exit203

archx_str_drop.exit203:                           ; preds = %archx_str_drop.exit192, %do_free.i200
  %long.i206 = icmp samesign ult i64 %alen.i555, 13
  %tag.i209 = and i64 %aw1.i554, 1
  %owned.not.i210 = icmp eq i64 %tag.i209, 0
  %or.cond1905 = select i1 %long.i206, i1 true, i1 %owned.not.i210
  br i1 %or.cond1905, label %archx_str_drop.exit214, label %do_free.i211

do_free.i211:                                     ; preds = %archx_str_drop.exit203
  %raw.i212 = and i64 %aw1.i554, -2
  %ptr.i213 = inttoptr i64 %raw.i212 to ptr
  call void @free(ptr %ptr.i213)
  br label %archx_str_drop.exit214

archx_str_drop.exit214:                           ; preds = %archx_str_drop.exit203, %do_free.i211
  %long.i217 = icmp samesign ult i64 %blen.i501, 13
  %tag.i220 = and i64 %bw1.i500, 1
  %owned.not.i221 = icmp eq i64 %tag.i220, 0
  %or.cond1906 = select i1 %long.i217, i1 true, i1 %owned.not.i221
  br i1 %or.cond1906, label %archx_str_drop.exit225, label %do_free.i222

do_free.i222:                                     ; preds = %archx_str_drop.exit214
  %raw.i223 = and i64 %bw1.i500, -2
  %ptr.i224 = inttoptr i64 %raw.i223 to ptr
  call void @free(ptr %ptr.i224)
  br label %archx_str_drop.exit225

archx_str_drop.exit225:                           ; preds = %archx_str_drop.exit214, %do_free.i222
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i1693)
  %n32.i1694 = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i1693, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 %var.acc.0.1.i)
  %len.i1695 = sext i32 %n32.i1694 to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i1692)
  %z.i.i1696 = icmp slt i32 %n32.i1694, 1
  br i1 %z.i.i1696, label %archx_str_from_int.exit1720, label %chk_sso.i.i1697

oom.i.i1712:                                      ; preds = %alloc_heap.i.i1699
  call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i1697:                                  ; preds = %archx_str_drop.exit225
  %short.i.i1698 = icmp samesign ult i32 %n32.i1694, 13
  br i1 %short.i.i1698, label %pack_sso.i.i1713, label %alloc_heap.i.i1699

pack_sso.i.i1713:                                 ; preds = %chk_sso.i.i1697
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i1692, i8 0, i64 16, i1 false)
  store i32 %n32.i1694, ptr %sso.i.i1692, align 8
  %sso.i.i1692.4.sroa_idx = getelementptr inbounds nuw i8, ptr %sso.i.i1692, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i1692.4.sroa_idx, ptr nonnull readonly align 8 %buf.i1693, i64 %len.i1695, i1 false)
  %sso.i.i1692.0.sso.i.i1692.0.sso.i.i1692.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1715 = load i64, ptr %sso.i.i1692, align 8
  %sso.i.i1692.8.sroa_idx = getelementptr inbounds nuw i8, ptr %sso.i.i1692, i64 8
  %sso.i.i1692.8.sso.i.i1692.8.sso.i.i1692.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i1717 = load i64, ptr %sso.i.i1692.8.sroa_idx, align 8
  %ss0.i.i1718 = insertvalue %ArchxStr poison, i64 %sso.i.i1692.0.sso.i.i1692.0.sso.i.i1692.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1715, 0
  %ss1.i.i1719 = insertvalue %ArchxStr %ss0.i.i1718, i64 %sso.i.i1692.8.sso.i.i1692.8.sso.i.i1692.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i1717, 1
  br label %archx_str_from_int.exit1720

alloc_heap.i.i1699:                               ; preds = %chk_sso.i.i1697
  %hp.i.i1700 = call noalias align 16 ptr @malloc(i64 %len.i1695)
  %hnull.i.i1701 = icmp eq ptr %hp.i.i1700, null
  br i1 %hnull.i.i1701, label %oom.i.i1712, label %copy_long.i.i1702

copy_long.i.i1702:                                ; preds = %alloc_heap.i.i1699
  %hp_i.i.i1703 = ptrtoint ptr %hp.i.i1700 to i64
  %htagged.i.i1704 = or disjoint i64 %hp_i.i.i1703, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i1700, ptr nonnull readonly align 8 %buf.i1693, i64 %len.i1695, i1 false)
  %pref32.i.i1705 = load i32, ptr %hp.i.i1700, align 16
  %pref64.i.i1706 = zext i32 %pref32.i.i1705 to i64
  %pref_sh.i.i1707 = shl nuw i64 %pref64.i.i1706, 32
  %w0_out.i.i1708 = or disjoint i64 %pref_sh.i.i1707, %len.i1695
  %ls0.i.i1709 = insertvalue %ArchxStr poison, i64 %w0_out.i.i1708, 0
  %ls1.i.i1710 = insertvalue %ArchxStr %ls0.i.i1709, i64 %htagged.i.i1704, 1
  br label %archx_str_from_int.exit1720

archx_str_from_int.exit1720:                      ; preds = %archx_str_drop.exit225, %pack_sso.i.i1713, %copy_long.i.i1702
  %common.ret.op.i.i1711 = phi %ArchxStr [ %ss1.i.i1719, %pack_sso.i.i1713 ], [ %ls1.i.i1710, %copy_long.i.i1702 ], [ zeroinitializer, %archx_str_drop.exit225 ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i1692)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %buf.i1693)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i1031)
  %bw0.i1033 = extractvalue %ArchxStr %common.ret.op.i.i1711, 0
  %bw1.i1034 = extractvalue %ArchxStr %common.ret.op.i.i1711, 1
  %blen.i1035 = and i64 %bw0.i1033, 4294967295
  %bz.i1037 = icmp eq i64 %blen.i1035, 0
  br i1 %bz.i1037, label %archx_str_concat.exit1082, label %calc_tot.i1038

calc_tot.i1038:                                   ; preds = %archx_str_from_int.exit1720
  %tot.i1039 = add nuw nsw i64 %blen.i1035, 15
  %too_big.i1040 = icmp samesign ugt i64 %blen.i1035, 2147483632
  br i1 %too_big.i1040, label %oom.i1066, label %mat_a.i1041

oom.i1066:                                        ; preds = %alloc_heap.i1052, %calc_tot.i1038
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i1041:                                      ; preds = %calc_tot.i1038
  %bshort.i1045 = icmp samesign ult i64 %blen.i1035, 13
  br i1 %bshort.i1045, label %mat_b_short.i1076, label %mat_b_long.i1046

mat_b_short.i1076:                                ; preds = %mat_a.i1041
  %bp4.i1077 = lshr i64 %bw0.i1033, 32
  %bp4_32.i1078 = trunc nuw i64 %bp4.i1077 to i32
  store i32 %bp4_32.i1078, ptr %btmp.i1031, align 4
  %btmp4.i1079 = getelementptr inbounds nuw i8, ptr %btmp.i1031, i64 4
  store i64 %bw1.i1034, ptr %btmp4.i1079, align 4
  br label %alloc_heap.i1052

mat_b_long.i1046:                                 ; preds = %mat_a.i1041
  %braw.i1047 = and i64 %bw1.i1034, -4
  %blptr.i1048 = inttoptr i64 %braw.i1047 to ptr
  br label %alloc_heap.i1052

alloc_heap.i1052:                                 ; preds = %mat_b_short.i1076, %mat_b_long.i1046
  %bptr.i1050 = phi ptr [ %btmp.i1031, %mat_b_short.i1076 ], [ %blptr.i1048, %mat_b_long.i1046 ]
  %hp.i1053 = call noalias align 16 ptr @malloc(i64 %tot.i1039)
  %hnull.i1054 = icmp eq ptr %hp.i1053, null
  br i1 %hnull.i1054, label %oom.i1066, label %copy_long.i1055

copy_long.i1055:                                  ; preds = %alloc_heap.i1052
  %hp_i.i1056 = ptrtoint ptr %hp.i1053 to i64
  %htagged.i1057 = or disjoint i64 %hp_i.i1056, 1
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(15) %hp.i1053, ptr noundef nonnull align 4 dereferenceable(15) @.str.3, i64 15, i1 false)
  %dst_b.i1058 = getelementptr inbounds nuw i8, ptr %hp.i1053, i64 15
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst_b.i1058, ptr nonnull align 1 %bptr.i1050, i64 %blen.i1035, i1 false)
  %w0_out.i1062 = or disjoint i64 %tot.i1039, 7166460027832631296
  %ls0.i1063 = insertvalue %ArchxStr poison, i64 %w0_out.i1062, 0
  %ls1.i1064 = insertvalue %ArchxStr %ls0.i1063, i64 %htagged.i1057, 1
  br label %archx_str_concat.exit1082

archx_str_concat.exit1082:                        ; preds = %archx_str_from_int.exit1720, %copy_long.i1055
  %common.ret.op.i1065 = phi %ArchxStr [ %ls1.i1064, %copy_long.i1055 ], [ { i64 7166460027832631311, i64 ptrtoint (ptr @.str.3 to i64) }, %archx_str_from_int.exit1720 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i1031)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %tmp.i1723)
  %w0.i1724 = extractvalue %ArchxStr %common.ret.op.i1065, 0
  %w1.i1725 = extractvalue %ArchxStr %common.ret.op.i1065, 1
  %len.i1726 = and i64 %w0.i1724, 4294967295
  %short.i1727 = icmp samesign ult i64 %len.i1726, 13
  br i1 %short.i1727, label %emit.i1748, label %emit.thread.i1728

emit.thread.i1728:                                ; preds = %archx_str_concat.exit1082
  %raw.i1729 = and i64 %w1.i1725, -4
  %lptr.i1730 = inttoptr i64 %raw.i1729 to ptr
  br label %chk_nul.i1731

emit.i1748:                                       ; preds = %archx_str_concat.exit1082
  %p4.i1749 = lshr i64 %w0.i1724, 32
  %p4_32.i1750 = trunc nuw i64 %p4.i1749 to i32
  store i32 %p4_32.i1750, ptr %tmp.i1723, align 4
  %tmp4.i1751 = getelementptr inbounds nuw i8, ptr %tmp.i1723, i64 4
  store i64 %w1.i1725, ptr %tmp4.i1751, align 4
  %pos.not.i1752 = icmp eq i64 %len.i1726, 0
  br i1 %pos.not.i1752, label %do_nl.i1743, label %chk_nul.i1731

chk_nul.i1731:                                    ; preds = %emit.i1748, %emit.thread.i1728
  %data3.i1732 = phi ptr [ %lptr.i1730, %emit.thread.i1728 ], [ %tmp.i1723, %emit.i1748 ]
  %nul.i1733 = call ptr @memchr(ptr nonnull %data3.i1732, i32 0, i64 %len.i1726)
  %has_nul.not.i1734 = icmp eq ptr %nul.i1733, null
  br i1 %has_nul.not.i1734, label %fast_printf.i1745, label %byte_loop.i1735

fast_printf.i1745:                                ; preds = %chk_nul.i1731
  %len32.i1746 = trunc i64 %w0.i1724 to i32
  %np.i1747 = call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.pstr.nl, i32 %len32.i1746, ptr nonnull %data3.i1732)
  br label %archx_str_print.exit1753

byte_loop.i1735:                                  ; preds = %chk_nul.i1731, %byte_loop.i1735
  %bi.i1736 = phi i64 [ %bnext.i1741, %byte_loop.i1735 ], [ 0, %chk_nul.i1731 ]
  %bp.i1737 = getelementptr inbounds nuw i8, ptr %data3.i1732, i64 %bi.i1736
  %ch8.i1738 = load i8, ptr %bp.i1737, align 1
  %ch32.i1739 = zext i8 %ch8.i1738 to i32
  %pc.i1740 = call i32 @putchar(i32 %ch32.i1739)
  %bnext.i1741 = add nuw nsw i64 %bi.i1736, 1
  %exitcond.not.i1742 = icmp eq i64 %bnext.i1741, %len.i1726
  br i1 %exitcond.not.i1742, label %do_nl.i1743, label %byte_loop.i1735

do_nl.i1743:                                      ; preds = %byte_loop.i1735, %emit.i1748
  %nc.i1744 = call i32 @putchar(i32 10)
  br label %archx_str_print.exit1753

archx_str_print.exit1753:                         ; preds = %fast_printf.i1745, %do_nl.i1743
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %tmp.i1723)
  %tag.i231 = and i64 %w1.i1725, 1
  %owned.not.i232 = icmp eq i64 %tag.i231, 0
  %or.cond1907 = select i1 %short.i1727, i1 true, i1 %owned.not.i232
  br i1 %or.cond1907, label %archx_str_drop.exit236, label %do_free.i233

do_free.i233:                                     ; preds = %archx_str_print.exit1753
  %raw.i234 = and i64 %w1.i1725, -2
  %ptr.i235 = inttoptr i64 %raw.i234 to ptr
  call void @free(ptr %ptr.i235)
  br label %archx_str_drop.exit236

archx_str_drop.exit236:                           ; preds = %archx_str_print.exit1753, %do_free.i233
  %long.i239 = icmp samesign ult i64 %blen.i1035, 13
  %tag.i242 = and i64 %bw1.i1034, 1
  %owned.not.i243 = icmp eq i64 %tag.i242, 0
  %or.cond1908 = select i1 %long.i239, i1 true, i1 %owned.not.i243
  br i1 %or.cond1908, label %archx_str_drop.exit247, label %do_free.i244

do_free.i244:                                     ; preds = %archx_str_drop.exit236
  %raw.i245 = and i64 %bw1.i1034, -2
  %ptr.i246 = inttoptr i64 %raw.i245 to ptr
  call void @free(ptr %ptr.i246)
  br label %archx_str_drop.exit247

archx_str_drop.exit247:                           ; preds = %archx_str_drop.exit236, %do_free.i244
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i1755)
  %n32.i1756 = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i1755, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 %t1107.i)
  %len.i1757 = sext i32 %n32.i1756 to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i1754)
  %z.i.i1758 = icmp slt i32 %n32.i1756, 1
  br i1 %z.i.i1758, label %archx_str_from_int.exit1782, label %chk_sso.i.i1759

oom.i.i1774:                                      ; preds = %alloc_heap.i.i1761
  call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i1759:                                  ; preds = %archx_str_drop.exit247
  %short.i.i1760 = icmp samesign ult i32 %n32.i1756, 13
  br i1 %short.i.i1760, label %pack_sso.i.i1775, label %alloc_heap.i.i1761

pack_sso.i.i1775:                                 ; preds = %chk_sso.i.i1759
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i1754, i8 0, i64 16, i1 false)
  store i32 %n32.i1756, ptr %sso.i.i1754, align 8
  %sso.i.i1754.4.sroa_idx = getelementptr inbounds nuw i8, ptr %sso.i.i1754, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i1754.4.sroa_idx, ptr nonnull readonly align 8 %buf.i1755, i64 %len.i1757, i1 false)
  %sso.i.i1754.0.sso.i.i1754.0.sso.i.i1754.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1777 = load i64, ptr %sso.i.i1754, align 8
  %sso.i.i1754.8.sroa_idx = getelementptr inbounds nuw i8, ptr %sso.i.i1754, i64 8
  %sso.i.i1754.8.sso.i.i1754.8.sso.i.i1754.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i1779 = load i64, ptr %sso.i.i1754.8.sroa_idx, align 8
  %ss0.i.i1780 = insertvalue %ArchxStr poison, i64 %sso.i.i1754.0.sso.i.i1754.0.sso.i.i1754.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1777, 0
  %ss1.i.i1781 = insertvalue %ArchxStr %ss0.i.i1780, i64 %sso.i.i1754.8.sso.i.i1754.8.sso.i.i1754.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i1779, 1
  br label %archx_str_from_int.exit1782

alloc_heap.i.i1761:                               ; preds = %chk_sso.i.i1759
  %hp.i.i1762 = call noalias align 16 ptr @malloc(i64 %len.i1757)
  %hnull.i.i1763 = icmp eq ptr %hp.i.i1762, null
  br i1 %hnull.i.i1763, label %oom.i.i1774, label %copy_long.i.i1764

copy_long.i.i1764:                                ; preds = %alloc_heap.i.i1761
  %hp_i.i.i1765 = ptrtoint ptr %hp.i.i1762 to i64
  %htagged.i.i1766 = or disjoint i64 %hp_i.i.i1765, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i1762, ptr nonnull readonly align 8 %buf.i1755, i64 %len.i1757, i1 false)
  %pref32.i.i1767 = load i32, ptr %hp.i.i1762, align 16
  %pref64.i.i1768 = zext i32 %pref32.i.i1767 to i64
  %pref_sh.i.i1769 = shl nuw i64 %pref64.i.i1768, 32
  %w0_out.i.i1770 = or disjoint i64 %pref_sh.i.i1769, %len.i1757
  %ls0.i.i1771 = insertvalue %ArchxStr poison, i64 %w0_out.i.i1770, 0
  %ls1.i.i1772 = insertvalue %ArchxStr %ls0.i.i1771, i64 %htagged.i.i1766, 1
  br label %archx_str_from_int.exit1782

archx_str_from_int.exit1782:                      ; preds = %archx_str_drop.exit247, %pack_sso.i.i1775, %copy_long.i.i1764
  %common.ret.op.i.i1773 = phi %ArchxStr [ %ss1.i.i1781, %pack_sso.i.i1775 ], [ %ls1.i.i1772, %copy_long.i.i1764 ], [ zeroinitializer, %archx_str_drop.exit247 ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i1754)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %buf.i1755)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i1084)
  %bw0.i1086 = extractvalue %ArchxStr %common.ret.op.i.i1773, 0
  %bw1.i1087 = extractvalue %ArchxStr %common.ret.op.i.i1773, 1
  %blen.i1088 = and i64 %bw0.i1086, 4294967295
  %bz.i1090 = icmp eq i64 %blen.i1088, 0
  br i1 %bz.i1090, label %archx_str_concat.exit1136, label %calc_tot.i1091

calc_tot.i1091:                                   ; preds = %archx_str_from_int.exit1782
  %tot.i1092 = add nuw nsw i64 %blen.i1088, 9
  %too_big.i1093 = icmp samesign ugt i64 %blen.i1088, 2147483638
  br i1 %too_big.i1093, label %oom.i1120, label %mat_a.i1094

oom.i1120:                                        ; preds = %alloc_heap.i1106, %calc_tot.i1091
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i1094:                                      ; preds = %calc_tot.i1091
  %bshort.i1099 = icmp samesign ult i64 %blen.i1088, 13
  br i1 %bshort.i1099, label %build.i1103, label %build.i1103.thread

build.i1103.thread:                               ; preds = %mat_a.i1094
  %braw.i1101 = and i64 %bw1.i1087, -4
  %blptr.i1102 = inttoptr i64 %braw.i1101 to ptr
  br label %alloc_heap.i1106

build.i1103:                                      ; preds = %mat_a.i1094
  %bp4.i1131 = lshr i64 %bw0.i1086, 32
  %bp4_32.i1132 = trunc nuw i64 %bp4.i1131 to i32
  store i32 %bp4_32.i1132, ptr %btmp.i1084, align 4
  %btmp4.i1133 = getelementptr inbounds nuw i8, ptr %btmp.i1084, i64 4
  store i64 %bw1.i1087, ptr %btmp4.i1133, align 4
  %fits_sso.i1105 = icmp samesign ult i64 %blen.i1088, 4
  br i1 %fits_sso.i1105, label %build_sso.i1121, label %alloc_heap.i1106

build_sso.i1121:                                  ; preds = %build.i1103
  store i24 0, ptr %out_sso.i1085.sroa.6.sroa.5.sroa.0, align 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %out_sso.i1085.sroa.6.sroa.5.sroa.0, ptr nonnull align 4 %btmp.i1084, i64 %blen.i1088, i1 false)
  %out_sso.i1085.sroa.0.sroa.0.0.insert.insert = or disjoint i64 %tot.i1092, 7309458124979568640
  %out_sso.i1085.sroa.6.sroa.5.sroa.0.0.out_sso.i1085.sroa.6.sroa.5.sroa.0.0.out_sso.i1085.sroa.6.sroa.5.sroa.0.0.out_sso.i1085.sroa.6.sroa.5.sroa.0.0.out_sso.i1085.sroa.6.sroa.5.0.out_sso.i1085.sroa.6.8.rw1.i1127 = load i24, ptr %out_sso.i1085.sroa.6.sroa.5.sroa.0, align 4
  %out_sso.i1085.sroa.6.sroa.5.0.insert.ext = zext i24 %out_sso.i1085.sroa.6.sroa.5.sroa.0.0.out_sso.i1085.sroa.6.sroa.5.sroa.0.0.out_sso.i1085.sroa.6.sroa.5.sroa.0.0.out_sso.i1085.sroa.6.sroa.5.sroa.0.0.out_sso.i1085.sroa.6.sroa.5.0.out_sso.i1085.sroa.6.8.rw1.i1127 to i64
  %out_sso.i1085.sroa.6.sroa.5.0.insert.shift = shl nuw i64 %out_sso.i1085.sroa.6.sroa.5.0.insert.ext, 40
  %out_sso.i1085.sroa.6.sroa.0.0.insert.insert = or disjoint i64 %out_sso.i1085.sroa.6.sroa.5.0.insert.shift, 263694739820
  %rs0.i1128 = insertvalue %ArchxStr poison, i64 %out_sso.i1085.sroa.0.sroa.0.0.insert.insert, 0
  %rs1.i1129 = insertvalue %ArchxStr %rs0.i1128, i64 %out_sso.i1085.sroa.6.sroa.0.0.insert.insert, 1
  br label %archx_str_concat.exit1136

alloc_heap.i1106:                                 ; preds = %build.i1103.thread, %build.i1103
  %bptr.i11041989 = phi ptr [ %blptr.i1102, %build.i1103.thread ], [ %btmp.i1084, %build.i1103 ]
  %hp.i1107 = call noalias align 16 ptr @malloc(i64 %tot.i1092)
  %hnull.i1108 = icmp eq ptr %hp.i1107, null
  br i1 %hnull.i1108, label %oom.i1120, label %copy_long.i1109

copy_long.i1109:                                  ; preds = %alloc_heap.i1106
  %hp_i.i1110 = ptrtoint ptr %hp.i1107 to i64
  %htagged.i1111 = or disjoint i64 %hp_i.i1110, 1
  store i32 1701865840, ptr %hp.i1107, align 16
  %atmp.i1083.sroa.5.0.hp.i1107.sroa_idx = getelementptr inbounds nuw i8, ptr %hp.i1107, i64 4
  store i40 263694739820, ptr %atmp.i1083.sroa.5.0.hp.i1107.sroa_idx, align 4
  %dst_b.i1112 = getelementptr inbounds nuw i8, ptr %hp.i1107, i64 9
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst_b.i1112, ptr nonnull align 1 %bptr.i11041989, i64 %blen.i1088, i1 false)
  %w0_out.i1116 = or disjoint i64 %tot.i1092, 7309458124979568640
  %ls0.i1117 = insertvalue %ArchxStr poison, i64 %w0_out.i1116, 0
  %ls1.i1118 = insertvalue %ArchxStr %ls0.i1117, i64 %htagged.i1111, 1
  br label %archx_str_concat.exit1136

archx_str_concat.exit1136:                        ; preds = %archx_str_from_int.exit1782, %build_sso.i1121, %copy_long.i1109
  %common.ret.op.i1119 = phi %ArchxStr [ %rs1.i1129, %build_sso.i1121 ], [ %ls1.i1118, %copy_long.i1109 ], [ { i64 7309458124979568649, i64 263694739820 }, %archx_str_from_int.exit1782 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i1084)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %tmp.i1784)
  %w0.i1785 = extractvalue %ArchxStr %common.ret.op.i1119, 0
  %w1.i1786 = extractvalue %ArchxStr %common.ret.op.i1119, 1
  %len.i1787 = and i64 %w0.i1785, 4294967295
  %short.i1788 = icmp samesign ult i64 %len.i1787, 13
  br i1 %short.i1788, label %emit.i1809, label %emit.thread.i1789

emit.thread.i1789:                                ; preds = %archx_str_concat.exit1136
  %raw.i1790 = and i64 %w1.i1786, -4
  %lptr.i1791 = inttoptr i64 %raw.i1790 to ptr
  br label %chk_nul.i1792

emit.i1809:                                       ; preds = %archx_str_concat.exit1136
  %p4.i1810 = lshr i64 %w0.i1785, 32
  %p4_32.i1811 = trunc nuw i64 %p4.i1810 to i32
  store i32 %p4_32.i1811, ptr %tmp.i1784, align 4
  %tmp4.i1812 = getelementptr inbounds nuw i8, ptr %tmp.i1784, i64 4
  store i64 %w1.i1786, ptr %tmp4.i1812, align 4
  %pos.not.i1813 = icmp eq i64 %len.i1787, 0
  br i1 %pos.not.i1813, label %do_nl.i1804, label %chk_nul.i1792

chk_nul.i1792:                                    ; preds = %emit.i1809, %emit.thread.i1789
  %data3.i1793 = phi ptr [ %lptr.i1791, %emit.thread.i1789 ], [ %tmp.i1784, %emit.i1809 ]
  %nul.i1794 = call ptr @memchr(ptr nonnull %data3.i1793, i32 0, i64 %len.i1787)
  %has_nul.not.i1795 = icmp eq ptr %nul.i1794, null
  br i1 %has_nul.not.i1795, label %fast_printf.i1806, label %byte_loop.i1796

fast_printf.i1806:                                ; preds = %chk_nul.i1792
  %len32.i1807 = trunc i64 %w0.i1785 to i32
  %np.i1808 = call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.pstr.nl, i32 %len32.i1807, ptr nonnull %data3.i1793)
  br label %archx_str_print.exit1814

byte_loop.i1796:                                  ; preds = %chk_nul.i1792, %byte_loop.i1796
  %bi.i1797 = phi i64 [ %bnext.i1802, %byte_loop.i1796 ], [ 0, %chk_nul.i1792 ]
  %bp.i1798 = getelementptr inbounds nuw i8, ptr %data3.i1793, i64 %bi.i1797
  %ch8.i1799 = load i8, ptr %bp.i1798, align 1
  %ch32.i1800 = zext i8 %ch8.i1799 to i32
  %pc.i1801 = call i32 @putchar(i32 %ch32.i1800)
  %bnext.i1802 = add nuw nsw i64 %bi.i1797, 1
  %exitcond.not.i1803 = icmp eq i64 %bnext.i1802, %len.i1787
  br i1 %exitcond.not.i1803, label %do_nl.i1804, label %byte_loop.i1796

do_nl.i1804:                                      ; preds = %byte_loop.i1796, %emit.i1809
  %nc.i1805 = call i32 @putchar(i32 10)
  br label %archx_str_print.exit1814

archx_str_print.exit1814:                         ; preds = %fast_printf.i1806, %do_nl.i1804
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %tmp.i1784)
  %tag.i253 = and i64 %w1.i1786, 1
  %owned.not.i254 = icmp eq i64 %tag.i253, 0
  %or.cond1909 = select i1 %short.i1788, i1 true, i1 %owned.not.i254
  br i1 %or.cond1909, label %archx_str_drop.exit258, label %do_free.i255

do_free.i255:                                     ; preds = %archx_str_print.exit1814
  %raw.i256 = and i64 %w1.i1786, -2
  %ptr.i257 = inttoptr i64 %raw.i256 to ptr
  call void @free(ptr %ptr.i257)
  br label %archx_str_drop.exit258

archx_str_drop.exit258:                           ; preds = %archx_str_print.exit1814, %do_free.i255
  %long.i261 = icmp samesign ult i64 %blen.i1088, 13
  %tag.i264 = and i64 %bw1.i1087, 1
  %owned.not.i265 = icmp eq i64 %tag.i264, 0
  %or.cond1910 = select i1 %long.i261, i1 true, i1 %owned.not.i265
  br i1 %or.cond1910, label %archx_str_drop.exit269, label %do_free.i266

do_free.i266:                                     ; preds = %archx_str_drop.exit258
  %raw.i267 = and i64 %bw1.i1087, -2
  %ptr.i268 = inttoptr i64 %raw.i267 to ptr
  call void @free(ptr %ptr.i268)
  br label %archx_str_drop.exit269

archx_str_drop.exit269:                           ; preds = %archx_str_drop.exit258, %do_free.i266
  %long.i272 = icmp samesign ult i64 %blen.i972, 13
  %tag.i275 = and i64 %var.miss_label.63.sroa.7.0, 1
  %owned.not.i276 = icmp eq i64 %tag.i275, 0
  %or.cond1911 = select i1 %long.i272, i1 true, i1 %owned.not.i276
  br i1 %or.cond1911, label %archx_str_drop.exit291, label %do_free.i277

do_free.i277:                                     ; preds = %archx_str_drop.exit269
  %raw.i278 = and i64 %var.miss_label.63.sroa.7.0, -2
  %ptr.i279 = inttoptr i64 %raw.i278 to ptr
  call void @free(ptr %ptr.i279)
  br label %archx_str_drop.exit291

archx_str_drop.exit291:                           ; preds = %do_free.i277, %archx_str_drop.exit269
  call void @free(ptr %t7)
  call void @free(ptr %dst.i735.i)
  ret i32 0
}

; Function Attrs: nofree noinline nounwind
define private fastcc noalias nonnull align 16 ptr @archx_region_alloc_slow(ptr nonnull captures(none) %reg, i64 range(i64 0, -15) %aligned) unnamed_addr #1 {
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
  %cap_ptr = getelementptr inbounds nuw i8, ptr %blk, i64 8
  store i64 %body_sz, ptr %cap_ptr, align 8
  %tail_slot = getelementptr inbounds nuw i8, ptr %reg, i64 24
  %old_tail = load ptr, ptr %tail_slot, align 8
  %has_tail.not = icmp eq ptr %old_tail, null
  br i1 %has_tail.not, label %link_head, label %link_tail

link_tail:                                        ; preds = %ok
  store ptr %blk, ptr %old_tail, align 8
  br label %finish

link_head:                                        ; preds = %ok
  %head_slot = getelementptr inbounds nuw i8, ptr %reg, i64 16
  store ptr %blk, ptr %head_slot, align 8
  br label %finish

finish:                                           ; preds = %link_head, %link_tail
  store ptr %blk, ptr %tail_slot, align 8
  %data = getelementptr inbounds nuw i8, ptr %blk, i64 16
  %new_cur = getelementptr inbounds i8, ptr %data, i64 %aligned
  %new_end = getelementptr inbounds nuw i8, ptr %data, i64 %body_sz
  %end_slot = getelementptr inbounds nuw i8, ptr %reg, i64 8
  store ptr %new_cur, ptr %reg, align 8
  store ptr %new_end, ptr %end_slot, align 8
  ret ptr %data
}

; Function Attrs: noinline nounwind
define private fastcc noalias nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull captures(none) %reg, i64 range(i64 0, -15) %aligned) unnamed_addr #2 {
entry:
  %end_slot = getelementptr inbounds nuw i8, ptr %reg, i64 8
  %tail_slot = getelementptr inbounds nuw i8, ptr %reg, i64 24
  %tail = load ptr, ptr %tail_slot, align 8
  %has_tail.not = icmp eq ptr %tail, null
  %head_slot = getelementptr inbounds nuw i8, ptr %reg, i64 16
  %cand.in = select i1 %has_tail.not, ptr %head_slot, ptr %tail
  %cand = load ptr, ptr %cand.in, align 8
  %has_cand.not = icmp eq ptr %cand, null
  br i1 %has_cand.not, label %slow, label %check_cand_cap

check_cand_cap:                                   ; preds = %entry
  %ccap_ptr = getelementptr inbounds nuw i8, ptr %cand, i64 8
  %ccap = load i64, ptr %ccap_ptr, align 8
  %cfits.not = icmp slt i64 %ccap, %aligned
  br i1 %cfits.not, label %drop_stale_chain, label %reuse_cand

common.ret:                                       ; preds = %slow, %reuse_cand
  %common.ret.op = phi ptr [ %cdata, %reuse_cand ], [ %res, %slow ]
  ret ptr %common.ret.op

reuse_cand:                                       ; preds = %check_cand_cap
  store ptr %cand, ptr %tail_slot, align 8
  %cdata = getelementptr inbounds nuw i8, ptr %cand, i64 16
  %ccur = getelementptr inbounds i8, ptr %cdata, i64 %aligned
  %cend = getelementptr inbounds i8, ptr %cdata, i64 %ccap
  store ptr %ccur, ptr %reg, align 8
  store ptr %cend, ptr %end_slot, align 8
  br label %common.ret

drop_stale_chain:                                 ; preds = %check_cand_cap
  br i1 %has_tail.not, label %unlink_from_head, label %unlink_from_tail

unlink_from_tail:                                 ; preds = %drop_stale_chain
  store ptr null, ptr %tail, align 8
  br label %loop.i.preheader

unlink_from_head:                                 ; preds = %drop_stale_chain
  store ptr null, ptr %head_slot, align 8
  br label %loop.i.preheader

loop.i.preheader:                                 ; preds = %unlink_from_head, %unlink_from_tail
  br label %loop.i

loop.i:                                           ; preds = %loop.i.preheader, %loop.i
  %cur.i = phi ptr [ %next.i, %loop.i ], [ %cand, %loop.i.preheader ]
  %next.i = load ptr, ptr %cur.i, align 8
  tail call void @free(ptr nonnull %cur.i)
  %more.not.i = icmp eq ptr %next.i, null
  br i1 %more.not.i, label %slow, label %loop.i

slow:                                             ; preds = %loop.i, %entry
  %res = tail call fastcc nonnull align 16 ptr @archx_region_alloc_slow(ptr %reg, i64 %aligned)
  br label %common.ret
}

; Function Attrs: cold nofree noreturn nounwind
define private fastcc void @archx_int_overflow_fail() unnamed_addr #3 {
entry:
  %puts = tail call i32 @puts(ptr nonnull dereferenceable(1) @str.1)
  tail call void @exit(i32 101)
  unreachable
}

; Function Attrs: cold nofree noreturn nounwind
define private fastcc void @archx_oom_fail() unnamed_addr #3 {
entry:
  %puts = tail call i32 @puts(ptr nonnull dereferenceable(1) @str.2)
  tail call void @exit(i32 101)
  unreachable
}

; Function Attrs: nofree nounwind
declare noundef i32 @printf(ptr noundef readonly captures(none), ...) local_unnamed_addr #4

; Function Attrs: mustprogress nofree nounwind willreturn allockind("alloc,uninitialized") allocsize(0) memory(inaccessiblemem: readwrite)
declare noalias noundef ptr @malloc(i64 noundef) local_unnamed_addr #5

; Function Attrs: mustprogress nofree nounwind willreturn allockind("alloc,zeroed") allocsize(0,1) memory(inaccessiblemem: readwrite)
declare noalias noundef ptr @calloc(i64 noundef, i64 noundef) local_unnamed_addr #6

; Function Attrs: mustprogress nounwind willreturn allockind("realloc") allocsize(1) memory(argmem: readwrite, inaccessiblemem: readwrite)
declare noalias noundef ptr @realloc(ptr allocptr captures(none), i64 noundef) local_unnamed_addr #7

; Function Attrs: mustprogress nounwind willreturn allockind("free") memory(argmem: readwrite, inaccessiblemem: readwrite)
declare void @free(ptr allocptr noundef captures(none)) local_unnamed_addr #8

; Function Attrs: mustprogress nocallback nofree nounwind willreturn memory(argmem: write)
declare void @llvm.memset.p0.i64(ptr writeonly captures(none), i8, i64, i1 immarg) #9

; Function Attrs: mustprogress nocallback nofree nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias writeonly captures(none), ptr noalias readonly captures(none), i64, i1 immarg) #10

; Function Attrs: mustprogress nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare { i64, i1 } @llvm.smul.with.overflow.i64(i64, i64) #11

; Function Attrs: mustprogress nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare { i64, i1 } @llvm.sadd.with.overflow.i64(i64, i64) #11

; Function Attrs: mustprogress nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare { i64, i1 } @llvm.ssub.with.overflow.i64(i64, i64) #11

; Function Attrs: mustprogress nocallback nofree nounwind willreturn memory(argmem: read)
declare ptr @memchr(ptr captures(none), i32, i64) local_unnamed_addr #12

; Function Attrs: nofree nounwind
declare noundef i32 @putchar(i32 noundef) local_unnamed_addr #4

; Function Attrs: cold nofree noreturn nounwind
declare void @exit(i32) local_unnamed_addr #3

; Function Attrs: nofree nounwind
declare noundef i32 @sprintf(ptr noalias noundef writeonly captures(none), ptr noundef readonly captures(none), ...) local_unnamed_addr #4

; Function Attrs: mustprogress nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.fptosi.sat.i64.f64(double) #11

; Function Attrs: noinline nounwind
define private fastcc void @archx_dict_grow(ptr captures(none) %hdr) unnamed_addr #2 {
entry:
  %mask_p = getelementptr inbounds nuw i8, ptr %hdr, i64 16
  %reg_p = getelementptr inbounds nuw i8, ptr %hdr, i64 24
  %ctrl_p = getelementptr inbounds nuw i8, ptr %hdr, i64 32
  %keys_p = getelementptr inbounds nuw i8, ptr %hdr, i64 40
  %vals_p = getelementptr inbounds nuw i8, ptr %hdr, i64 48
  %meta_p = getelementptr inbounds nuw i8, ptr %hdr, i64 56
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
  %end_slot.i27 = getelementptr inbounds nuw i8, ptr %reg, i64 8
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
  br i1 %has_old_k, label %alloc_done.thread, label %alloc_done.thread67

alloc_done.thread67:                              ; preds = %archx_region_alloc.exit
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
  %more51 = icmp sgt i64 %len, 0
  br i1 %more51, label %rehash_item.lr.ph, label %rehash_done

rehash_item.lr.ph:                                ; preds = %alloc_done.thread, %alloc_done
  %new_vals65 = phi ptr [ %common.ret.op.i, %alloc_done.thread ], [ %new_vals, %alloc_done ]
  %new_keys63 = phi ptr [ %common.ret.op.i16, %alloc_done.thread ], [ %new_keys, %alloc_done ]
  %new_ctrl60 = phi ptr [ %common.ret.op.i36, %alloc_done.thread ], [ %new_ctrl, %alloc_done ]
  %idx_base66 = getelementptr inbounds i8, ptr %new_ctrl60, i64 %ctrl_init_len
  %trunc.i = trunc i64 %meta to i8
  %0 = getelementptr i8, ptr %new_ctrl60, i64 %new_scap
  br label %rehash_item

rehash_item:                                      ; preds = %rehash_item.lr.ph, %archx_dict_set_ctrl.exit
  %i52 = phi i64 [ 0, %rehash_item.lr.ph ], [ %i_next, %archx_dict_set_ctrl.exit ]
  switch i8 %trunc.i, label %k_any.i [
    i8 0, label %k_i64.i
    i8 1, label %k_str.i
  ]

k_i64.i:                                          ; preds = %rehash_item
  %pi.i = getelementptr inbounds nuw i64, ptr %new_keys63, i64 %i52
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
  %pa.i = getelementptr inbounds nuw %ArchxAny, ptr %new_keys63, i64 %i52
  %va.unpack.i = load i64, ptr %pa.i, align 8
  %va.elt4.i = getelementptr inbounds nuw i8, ptr %pa.i, i64 8
  %va.unpack5.i = load i64, ptr %va.elt4.i, align 8
  %va.elt6.i = getelementptr inbounds nuw i8, ptr %pa.i, i64 16
  %va.unpack7.i = load i64, ptr %va.elt6.i, align 8
  %is0.i.i = icmp eq i64 %va.unpack.i, 0
  br i1 %is0.i.i, label %archx_dict_key_hash_at.exit, label %chk_int.i.i

chk_int.i.i:                                      ; preds = %k_any.i
  %le2.i.i = icmp ult i64 %va.unpack.i, 3
  br i1 %le2.i.i, label %h_i64.i.i, label %chk_flt.i.i

h_i64.i.i:                                        ; preds = %chk_int.i.i
  %s1.i25.i.i = lshr i64 %va.unpack5.i, 30
  %x1.i26.i.i = xor i64 %s1.i25.i.i, %va.unpack5.i
  %m1.i27.i.i = mul i64 %x1.i26.i.i, -4658895280553007687
  %s2.i28.i.i = lshr i64 %m1.i27.i.i, 27
  %x2.i29.i.i = xor i64 %s2.i28.i.i, %m1.i27.i.i
  %m2.i30.i.i = mul i64 %x2.i29.i.i, -7723592293110705685
  %s3.i31.i.i = lshr i64 %m2.i30.i.i, 31
  %x3.i32.i.i = xor i64 %s3.i31.i.i, %m2.i30.i.i
  br label %archx_dict_key_hash_at.exit

chk_flt.i.i:                                      ; preds = %chk_int.i.i
  switch i64 %va.unpack.i, label %unhash.i.i [
    i64 3, label %h_flt.i.i
    i64 4, label %h_str.i.i
    i64 8, label %h_big.i.i
  ]

h_flt.i.i:                                        ; preds = %chk_flt.i.i
  %fv.i.i = bitcast i64 %va.unpack5.i to double
  %iv.i.i = tail call i64 @llvm.fptosi.sat.i64.f64(double %fv.i.i)
  %back.i.i = sitofp i64 %iv.i.i to double
  %exact.i.i = fcmp oeq double %fv.i.i, %back.i.i
  %hkey.i.i = select i1 %exact.i.i, i64 %iv.i.i, i64 %va.unpack5.i
  %s1.i17.i.i = lshr i64 %hkey.i.i, 30
  %x1.i18.i.i = xor i64 %s1.i17.i.i, %hkey.i.i
  %m1.i19.i.i = mul i64 %x1.i18.i.i, -4658895280553007687
  %s2.i20.i.i = lshr i64 %m1.i19.i.i, 27
  %x2.i21.i.i = xor i64 %s2.i20.i.i, %m1.i19.i.i
  %m2.i22.i.i = mul i64 %x2.i21.i.i, -7723592293110705685
  %s3.i23.i.i = lshr i64 %m2.i22.i.i, 31
  %x3.i24.i.i = xor i64 %s3.i23.i.i, %m2.i22.i.i
  br label %archx_dict_key_hash_at.exit

h_str.i.i:                                        ; preds = %chk_flt.i.i
  %len.i.i.i = and i64 %va.unpack5.i, 4294967295
  %short.i.i.i = icmp samesign ult i64 %len.i.i.i, 13
  br i1 %short.i.i.i, label %sso_hash.i.i.i, label %long_hash.i.i.i

sso_hash.i.i.i:                                   ; preds = %h_str.i.i
  %p0_raw.i.i.i = lshr i64 %va.unpack5.i, 32
  %le4.i.i.i = icmp samesign ult i64 %len.i.i.i, 5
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
  %m1.i33.i.i = xor i64 %notmask.i.i.i, -1
  %p1_m.i.i.i = and i64 %va.unpack7.i, %m1.i33.i.i
  br label %sso_mix.i.i.i

sso_mix.i.i.i:                                    ; preds = %sso_mid.i.i.i, %sso_gt4.i.i.i, %sso_le4.i.i.i
  %p0.i.i.i = phi i64 [ %p0_4.i.i.i, %sso_le4.i.i.i ], [ %p0_raw.i.i.i, %sso_mid.i.i.i ], [ %p0_raw.i.i.i, %sso_gt4.i.i.i ]
  %p1.i.i.i = phi i64 [ 0, %sso_le4.i.i.i ], [ %p1_m.i.i.i, %sso_mid.i.i.i ], [ %va.unpack7.i, %sso_gt4.i.i.i ]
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

long_hash.i.i.i:                                  ; preds = %h_str.i.i
  %raw.i.i.i = and i64 %va.unpack7.i, -4
  %ptr.i.i.i = inttoptr i64 %raw.i.i.i to ptr
  %seed.i.i.i = mul i64 %len.i.i.i, -7046029254386353131
  %2 = add nsw i64 %len.i.i.i, -8
  %3 = icmp ult i64 %2, 8
  br i1 %3, label %l_tail_cond.i.preheader.i.i.unr-lcssa, label %long_hash.i.i.i.new

long_hash.i.i.i.new:                              ; preds = %long_hash.i.i.i
  %4 = lshr i64 %2, 3
  %5 = add nuw nsw i64 %4, 1
  %unroll_iter90 = and i64 %5, 4611686018427387902
  br label %l_body.i.i.i

l_tail_cond.i.preheader.i.i.unr-lcssa:            ; preds = %l_body.i.i.i, %long_hash.i.i.i
  %acc_next.i.i.i.lcssa.ph = phi i64 [ poison, %long_hash.i.i.i ], [ %acc_next.i.i.i.1, %l_body.i.i.i ]
  %idx_next.i.i.i.lcssa.ph = phi i64 [ poison, %long_hash.i.i.i ], [ %idx_next.i.i.i.1, %l_body.i.i.i ]
  %acc.i39.i.i.unr = phi i64 [ %seed.i.i.i, %long_hash.i.i.i ], [ %acc_next.i.i.i.1, %l_body.i.i.i ]
  %idx.i38.i.i.unr = phi i64 [ 0, %long_hash.i.i.i ], [ %idx_next.i.i.i.1, %l_body.i.i.i ]
  %6 = and i64 %2, 8
  %lcmp.mod87.not.not = icmp eq i64 %6, 0
  br i1 %lcmp.mod87.not.not, label %l_body.i.i.i.epil, label %l_tail_cond.i.preheader.i.i

l_body.i.i.i.epil:                                ; preds = %l_tail_cond.i.preheader.i.i.unr-lcssa
  %lp.i.i.i.epil = getelementptr inbounds nuw i8, ptr %ptr.i.i.i, i64 %idx.i38.i.i.unr
  %lane.i.i.i.epil = load i64, ptr %lp.i.i.i.epil, align 4
  %lm.i.i.i.epil = mul i64 %lane.i.i.i.epil, -4417276706812531889
  %lx.i.i.i.epil = xor i64 %lm.i.i.i.epil, %acc.i39.i.i.unr
  %s1.i2.i.i.i.epil = lshr i64 %lx.i.i.i.epil, 30
  %x1.i3.i.i.i.epil = xor i64 %s1.i2.i.i.i.epil, %lx.i.i.i.epil
  %m1.i4.i.i.i.epil = mul i64 %x1.i3.i.i.i.epil, -4658895280553007687
  %s2.i5.i.i.i.epil = lshr i64 %m1.i4.i.i.i.epil, 27
  %x2.i6.i.i.i.epil = xor i64 %s2.i5.i.i.i.epil, %m1.i4.i.i.i.epil
  %m2.i7.i.i.i.epil = mul i64 %x2.i6.i.i.i.epil, -7723592293110705685
  %s3.i8.i.i.i.epil = lshr i64 %m2.i7.i.i.i.epil, 31
  %x3.i9.i.i.i.epil = xor i64 %s3.i8.i.i.i.epil, %m2.i7.i.i.i.epil
  %acc_next.i.i.i.epil = add i64 %x3.i9.i.i.i.epil, %idx.i38.i.i.unr
  %idx_next.i.i.i.epil = add nuw nsw i64 %idx.i38.i.i.unr, 8
  br label %l_tail_cond.i.preheader.i.i

l_tail_cond.i.preheader.i.i:                      ; preds = %l_tail_cond.i.preheader.i.i.unr-lcssa, %l_body.i.i.i.epil
  %acc_next.i.i.i.lcssa = phi i64 [ %acc_next.i.i.i.lcssa.ph, %l_tail_cond.i.preheader.i.i.unr-lcssa ], [ %acc_next.i.i.i.epil, %l_body.i.i.i.epil ]
  %idx_next.i.i.i.lcssa = phi i64 [ %idx_next.i.i.i.lcssa.ph, %l_tail_cond.i.preheader.i.i.unr-lcssa ], [ %idx_next.i.i.i.epil, %l_body.i.i.i.epil ]
  %tmore.i40.i.i = icmp samesign ult i64 %idx_next.i.i.i.lcssa, %len.i.i.i
  br i1 %tmore.i40.i.i, label %l_tail_body.i.i.i.preheader, label %l_done.i.i.i

l_tail_body.i.i.i.preheader:                      ; preds = %l_tail_cond.i.preheader.i.i
  %7 = sub i64 %va.unpack5.i, %idx_next.i.i.i.lcssa
  %xtraiter92 = and i64 %7, 3
  %lcmp.mod93.not = icmp eq i64 %xtraiter92, 0
  br i1 %lcmp.mod93.not, label %l_tail_body.i.i.i.prol.loopexit, label %l_tail_body.i.i.i.prol

l_tail_body.i.i.i.prol:                           ; preds = %l_tail_body.i.i.i.preheader, %l_tail_body.i.i.i.prol
  %tacc.i42.i.i.prol = phi i64 [ %tacc_next.i.i.i.prol, %l_tail_body.i.i.i.prol ], [ %acc_next.i.i.i.lcssa, %l_tail_body.i.i.i.preheader ]
  %ti.i41.i.i.prol = phi i64 [ %ti_next.i.i.i.prol, %l_tail_body.i.i.i.prol ], [ %idx_next.i.i.i.lcssa, %l_tail_body.i.i.i.preheader ]
  %prol.iter94 = phi i64 [ %prol.iter94.next, %l_tail_body.i.i.i.prol ], [ 0, %l_tail_body.i.i.i.preheader ]
  %tp.i.i.i.prol = getelementptr inbounds nuw i8, ptr %ptr.i.i.i, i64 %ti.i41.i.i.prol
  %tb.i.i.i.prol = load i8, ptr %tp.i.i.i.prol, align 1
  %tz.i.i.i.prol = zext i8 %tb.i.i.i.prol to i64
  %tx.i.i.i.prol = xor i64 %tacc.i42.i.i.prol, %tz.i.i.i.prol
  %tacc_next.i.i.i.prol = mul i64 %tx.i.i.i.prol, 1099511628211
  %ti_next.i.i.i.prol = add nuw nsw i64 %ti.i41.i.i.prol, 1
  %prol.iter94.next = add i64 %prol.iter94, 1
  %prol.iter94.cmp.not = icmp eq i64 %prol.iter94.next, %xtraiter92
  br i1 %prol.iter94.cmp.not, label %l_tail_body.i.i.i.prol.loopexit, label %l_tail_body.i.i.i.prol, !llvm.loop !22

l_tail_body.i.i.i.prol.loopexit:                  ; preds = %l_tail_body.i.i.i.prol, %l_tail_body.i.i.i.preheader
  %tacc.i42.i.i.unr = phi i64 [ %acc_next.i.i.i.lcssa, %l_tail_body.i.i.i.preheader ], [ %tacc_next.i.i.i.prol, %l_tail_body.i.i.i.prol ]
  %ti.i41.i.i.unr = phi i64 [ %idx_next.i.i.i.lcssa, %l_tail_body.i.i.i.preheader ], [ %ti_next.i.i.i.prol, %l_tail_body.i.i.i.prol ]
  %tacc_next.i.i.i.lcssa.unr = phi i64 [ poison, %l_tail_body.i.i.i.preheader ], [ %tacc_next.i.i.i.prol, %l_tail_body.i.i.i.prol ]
  %8 = sub i64 %idx_next.i.i.i.lcssa, %len.i.i.i
  %9 = icmp ugt i64 %8, -4
  br i1 %9, label %l_done.i.i.i, label %l_tail_body.i.i.i.preheader.new

l_tail_body.i.i.i.preheader.new:                  ; preds = %l_tail_body.i.i.i.prol.loopexit
  %invariant.gep105 = getelementptr i8, ptr %ptr.i.i.i, i64 1
  %invariant.gep107 = getelementptr i8, ptr %ptr.i.i.i, i64 2
  %invariant.gep109 = getelementptr i8, ptr %ptr.i.i.i, i64 3
  br label %l_tail_body.i.i.i

l_body.i.i.i:                                     ; preds = %l_body.i.i.i, %long_hash.i.i.i.new
  %acc.i39.i.i = phi i64 [ %seed.i.i.i, %long_hash.i.i.i.new ], [ %acc_next.i.i.i.1, %l_body.i.i.i ]
  %idx.i38.i.i = phi i64 [ 0, %long_hash.i.i.i.new ], [ %idx_next.i.i.i.1, %l_body.i.i.i ]
  %niter91 = phi i64 [ 0, %long_hash.i.i.i.new ], [ %niter91.next.1, %l_body.i.i.i ]
  %lp.i.i.i = getelementptr inbounds nuw i8, ptr %ptr.i.i.i, i64 %idx.i38.i.i
  %lane.i.i.i = load i64, ptr %lp.i.i.i, align 4
  %lm.i.i.i = mul i64 %lane.i.i.i, -4417276706812531889
  %lx.i.i.i = xor i64 %lm.i.i.i, %acc.i39.i.i
  %s1.i2.i.i.i = lshr i64 %lx.i.i.i, 30
  %x1.i3.i.i.i = xor i64 %s1.i2.i.i.i, %lx.i.i.i
  %m1.i4.i.i.i = mul i64 %x1.i3.i.i.i, -4658895280553007687
  %s2.i5.i.i.i = lshr i64 %m1.i4.i.i.i, 27
  %x2.i6.i.i.i = xor i64 %s2.i5.i.i.i, %m1.i4.i.i.i
  %m2.i7.i.i.i = mul i64 %x2.i6.i.i.i, -7723592293110705685
  %s3.i8.i.i.i = lshr i64 %m2.i7.i.i.i, 31
  %x3.i9.i.i.i = xor i64 %s3.i8.i.i.i, %m2.i7.i.i.i
  %acc_next.i.i.i = add i64 %x3.i9.i.i.i, %idx.i38.i.i
  %idx_next.i.i.i = or disjoint i64 %idx.i38.i.i, 8
  %lp.i.i.i.1 = getelementptr inbounds nuw i8, ptr %ptr.i.i.i, i64 %idx_next.i.i.i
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
  %idx_next.i.i.i.1 = add nuw nsw i64 %idx.i38.i.i, 16
  %niter91.next.1 = add i64 %niter91, 2
  %niter91.ncmp.1.not = icmp eq i64 %niter91.next.1, %unroll_iter90
  br i1 %niter91.ncmp.1.not, label %l_tail_cond.i.preheader.i.i.unr-lcssa, label %l_body.i.i.i

l_tail_body.i.i.i:                                ; preds = %l_tail_body.i.i.i, %l_tail_body.i.i.i.preheader.new
  %tacc.i42.i.i = phi i64 [ %tacc.i42.i.i.unr, %l_tail_body.i.i.i.preheader.new ], [ %tacc_next.i.i.i.3, %l_tail_body.i.i.i ]
  %ti.i41.i.i = phi i64 [ %ti.i41.i.i.unr, %l_tail_body.i.i.i.preheader.new ], [ %ti_next.i.i.i.3, %l_tail_body.i.i.i ]
  %tp.i.i.i = getelementptr inbounds nuw i8, ptr %ptr.i.i.i, i64 %ti.i41.i.i
  %tb.i.i.i = load i8, ptr %tp.i.i.i, align 1
  %tz.i.i.i = zext i8 %tb.i.i.i to i64
  %tx.i.i.i = xor i64 %tacc.i42.i.i, %tz.i.i.i
  %tacc_next.i.i.i = mul i64 %tx.i.i.i, 1099511628211
  %gep106 = getelementptr i8, ptr %invariant.gep105, i64 %ti.i41.i.i
  %tb.i.i.i.1 = load i8, ptr %gep106, align 1
  %tz.i.i.i.1 = zext i8 %tb.i.i.i.1 to i64
  %tx.i.i.i.1 = xor i64 %tacc_next.i.i.i, %tz.i.i.i.1
  %tacc_next.i.i.i.1 = mul i64 %tx.i.i.i.1, 1099511628211
  %gep108 = getelementptr i8, ptr %invariant.gep107, i64 %ti.i41.i.i
  %tb.i.i.i.2 = load i8, ptr %gep108, align 1
  %tz.i.i.i.2 = zext i8 %tb.i.i.i.2 to i64
  %tx.i.i.i.2 = xor i64 %tacc_next.i.i.i.1, %tz.i.i.i.2
  %tacc_next.i.i.i.2 = mul i64 %tx.i.i.i.2, 1099511628211
  %gep110 = getelementptr i8, ptr %invariant.gep109, i64 %ti.i41.i.i
  %tb.i.i.i.3 = load i8, ptr %gep110, align 1
  %tz.i.i.i.3 = zext i8 %tb.i.i.i.3 to i64
  %tx.i.i.i.3 = xor i64 %tacc_next.i.i.i.2, %tz.i.i.i.3
  %tacc_next.i.i.i.3 = mul i64 %tx.i.i.i.3, 1099511628211
  %ti_next.i.i.i.3 = add nuw nsw i64 %ti.i41.i.i, 4
  %tmore.i.i.i.3 = icmp samesign ult i64 %ti_next.i.i.i.3, %len.i.i.i
  br i1 %tmore.i.i.i.3, label %l_tail_body.i.i.i, label %l_done.i.i.i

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
  %bhp.i.i = inttoptr i64 %va.unpack7.i to ptr
  %bhz.i.i = icmp eq i64 %va.unpack7.i, 0
  br i1 %bhz.i.i, label %h_big_small.i.i, label %h_big_heap.i.i

h_big_small.i.i:                                  ; preds = %h_big.i.i
  %s1.i9.i.i = lshr i64 %va.unpack5.i, 30
  %x1.i10.i.i = xor i64 %s1.i9.i.i, %va.unpack5.i
  %m1.i11.i.i = mul i64 %x1.i10.i.i, -4658895280553007687
  %s2.i12.i.i = lshr i64 %m1.i11.i.i, 27
  %x2.i13.i.i = xor i64 %s2.i12.i.i, %m1.i11.i.i
  %m2.i14.i.i = mul i64 %x2.i13.i.i, -7723592293110705685
  %s3.i15.i.i = lshr i64 %m2.i14.i.i, 31
  %x3.i16.i.i = xor i64 %s3.i15.i.i, %m2.i14.i.i
  br label %archx_dict_key_hash_at.exit

h_big_heap.i.i:                                   ; preds = %h_big.i.i
  %bl.i.i = load i64, ptr %bhp.i.i, align 8
  %blneg.i.i = icmp slt i64 %bl.i.i, 0
  %blen.i.i = tail call i64 @llvm.abs.i64(i64 %bl.i.i, i1 false)
  %is1.i.i = icmp eq i64 %blen.i.i, 1
  br i1 %is1.i.i, label %h_big_one.i.i, label %h_big_many.i.i

h_big_one.i.i:                                    ; preds = %h_big_heap.i.i
  %l1p.i.i = getelementptr i8, ptr %bhp.i.i, i64 8
  %l1.i.i = load i64, ptr %l1p.i.i, align 8
  %l1n.i.i = sub i64 0, %l1.i.i
  %l1s.i.i = select i1 %blneg.i.i, i64 %l1n.i.i, i64 %l1.i.i
  %s1.i1.i.i = lshr i64 %l1s.i.i, 30
  %x1.i2.i.i = xor i64 %s1.i1.i.i, %l1s.i.i
  %m1.i3.i.i = mul i64 %x1.i2.i.i, -4658895280553007687
  %s2.i4.i.i = lshr i64 %m1.i3.i.i, 27
  %x2.i5.i.i = xor i64 %s2.i4.i.i, %m1.i3.i.i
  %m2.i6.i.i = mul i64 %x2.i5.i.i, -7723592293110705685
  %s3.i7.i.i = lshr i64 %m2.i6.i.i, 31
  %x3.i8.i.i = xor i64 %s3.i7.i.i, %m2.i6.i.i
  br label %archx_dict_key_hash_at.exit

h_big_many.i.i:                                   ; preds = %h_big_heap.i.i
  %more35.i.i = icmp sgt i64 %blen.i.i, 0
  br i1 %more35.i.i, label %h_big_body.i.i.preheader, label %h_big_fin.i.i

h_big_body.i.i.preheader:                         ; preds = %h_big_many.i.i
  %xtraiter83 = and i64 %blen.i.i, 3
  %lcmp.mod84.not = icmp eq i64 %xtraiter83, 0
  br i1 %lcmp.mod84.not, label %h_big_body.i.i.prol.loopexit, label %h_big_body.i.i.prol

h_big_body.i.i.prol:                              ; preds = %h_big_body.i.i.preheader, %h_big_body.i.i.prol
  %hbiv37.i.i.prol = phi i64 [ %inext.i.i.prol, %h_big_body.i.i.prol ], [ %blen.i.i, %h_big_body.i.i.preheader ]
  %hx3436.i.i.prol = phi i64 [ %hx.i.i.prol, %h_big_body.i.i.prol ], [ %blen.i.i, %h_big_body.i.i.preheader ]
  %prol.iter85 = phi i64 [ %prol.iter85.next, %h_big_body.i.i.prol ], [ 0, %h_big_body.i.i.preheader ]
  %lp.i19.i.prol = getelementptr i64, ptr %bhp.i.i, i64 %hbiv37.i.i.prol
  %lv.i.i.prol = load i64, ptr %lp.i19.i.prol, align 8
  %hm.i.i.prol = mul i64 %hx3436.i.i.prol, 1000003
  %hx.i.i.prol = xor i64 %hm.i.i.prol, %lv.i.i.prol
  %inext.i.i.prol = add nsw i64 %hbiv37.i.i.prol, -1
  %prol.iter85.next = add i64 %prol.iter85, 1
  %prol.iter85.cmp.not = icmp eq i64 %prol.iter85.next, %xtraiter83
  br i1 %prol.iter85.cmp.not, label %h_big_body.i.i.prol.loopexit, label %h_big_body.i.i.prol, !llvm.loop !23

h_big_body.i.i.prol.loopexit:                     ; preds = %h_big_body.i.i.prol, %h_big_body.i.i.preheader
  %hbiv37.i.i.unr = phi i64 [ %blen.i.i, %h_big_body.i.i.preheader ], [ %inext.i.i.prol, %h_big_body.i.i.prol ]
  %hx3436.i.i.unr = phi i64 [ %blen.i.i, %h_big_body.i.i.preheader ], [ %hx.i.i.prol, %h_big_body.i.i.prol ]
  %hx.i.i.lcssa.unr = phi i64 [ poison, %h_big_body.i.i.preheader ], [ %hx.i.i.prol, %h_big_body.i.i.prol ]
  %10 = icmp ult i64 %blen.i.i, 4
  br i1 %10, label %h_big_fin.i.i, label %h_big_body.i.i.preheader.new

h_big_body.i.i.preheader.new:                     ; preds = %h_big_body.i.i.prol.loopexit
  %invariant.gep101 = getelementptr i8, ptr %bhp.i.i, i64 -8
  %invariant.gep103 = getelementptr i8, ptr %bhp.i.i, i64 -16
  br label %h_big_body.i.i

h_big_body.i.i:                                   ; preds = %h_big_body.i.i, %h_big_body.i.i.preheader.new
  %hbiv37.i.i = phi i64 [ %hbiv37.i.i.unr, %h_big_body.i.i.preheader.new ], [ %inext.i.i.3, %h_big_body.i.i ]
  %hx3436.i.i = phi i64 [ %hx3436.i.i.unr, %h_big_body.i.i.preheader.new ], [ %hx.i.i.3, %h_big_body.i.i ]
  %lp.i19.i = getelementptr i64, ptr %bhp.i.i, i64 %hbiv37.i.i
  %lv.i.i = load i64, ptr %lp.i19.i, align 8
  %hm.i.i = mul i64 %hx3436.i.i, 1000003
  %hx.i.i = xor i64 %hm.i.i, %lv.i.i
  %gep102 = getelementptr i64, ptr %invariant.gep101, i64 %hbiv37.i.i
  %lv.i.i.1 = load i64, ptr %gep102, align 8
  %hm.i.i.1 = mul i64 %hx.i.i, 1000003
  %hx.i.i.1 = xor i64 %hm.i.i.1, %lv.i.i.1
  %gep104 = getelementptr i64, ptr %invariant.gep103, i64 %hbiv37.i.i
  %lv.i.i.2 = load i64, ptr %gep104, align 8
  %hm.i.i.2 = mul i64 %hx.i.i.1, 1000003
  %hx.i.i.2 = xor i64 %hm.i.i.2, %lv.i.i.2
  %inext.i.i.2 = add nsw i64 %hbiv37.i.i, -3
  %lp.i19.i.3 = getelementptr i64, ptr %bhp.i.i, i64 %inext.i.i.2
  %lv.i.i.3 = load i64, ptr %lp.i19.i.3, align 8
  %hm.i.i.3 = mul i64 %hx.i.i.2, 1000003
  %hx.i.i.3 = xor i64 %hm.i.i.3, %lv.i.i.3
  %inext.i.i.3 = add nsw i64 %hbiv37.i.i, -4
  %more.i.i.3 = icmp samesign ugt i64 %inext.i.i.2, 1
  br i1 %more.i.i.3, label %h_big_body.i.i, label %h_big_fin.i.i

h_big_fin.i.i:                                    ; preds = %h_big_body.i.i.prol.loopexit, %h_big_body.i.i, %h_big_many.i.i
  %hx34.lcssa.i.i = phi i64 [ %blen.i.i, %h_big_many.i.i ], [ %hx.i.i.lcssa.unr, %h_big_body.i.i.prol.loopexit ], [ %hx.i.i.3, %h_big_body.i.i ]
  %hbfn.i.i = sub i64 0, %hx34.lcssa.i.i
  %hbfs.i.i = select i1 %blneg.i.i, i64 %hbfn.i.i, i64 %hx34.lcssa.i.i
  %s1.i.i10.i = lshr i64 %hbfs.i.i, 30
  %x1.i.i11.i = xor i64 %s1.i.i10.i, %hbfs.i.i
  %m1.i.i12.i = mul i64 %x1.i.i11.i, -4658895280553007687
  %s2.i.i13.i = lshr i64 %m1.i.i12.i, 27
  %x2.i.i14.i = xor i64 %s2.i.i13.i, %m1.i.i12.i
  %m2.i.i15.i = mul i64 %x2.i.i14.i, -7723592293110705685
  %s3.i.i16.i = lshr i64 %m2.i.i15.i, 31
  %x3.i.i17.i = xor i64 %s3.i.i16.i, %m2.i.i15.i
  br label %archx_dict_key_hash_at.exit

unhash.i.i:                                       ; preds = %chk_flt.i.i
  tail call fastcc void @archx_type_fail()
  unreachable

k_str.i:                                          ; preds = %rehash_item
  %ps.i = getelementptr inbounds nuw %ArchxStr, ptr %new_keys63, i64 %i52
  %vs.unpack.i = load i64, ptr %ps.i, align 8
  %vs.elt1.i = getelementptr inbounds nuw i8, ptr %ps.i, i64 8
  %vs.unpack2.i = load i64, ptr %vs.elt1.i, align 8
  %len.i.i = and i64 %vs.unpack.i, 4294967295
  %short.i.i = icmp samesign ult i64 %len.i.i, 13
  br i1 %short.i.i, label %sso_hash.i.i, label %long_hash.i.i

sso_hash.i.i:                                     ; preds = %k_str.i
  %p0_raw.i.i = lshr i64 %vs.unpack.i, 32
  %le4.i.i = icmp samesign ult i64 %len.i.i, 5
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
  %m1.i9.i = xor i64 %notmask.i.i, -1
  %p1_m.i.i = and i64 %vs.unpack2.i, %m1.i9.i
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

long_hash.i.i:                                    ; preds = %k_str.i
  %raw.i.i = and i64 %vs.unpack2.i, -4
  %ptr.i.i = inttoptr i64 %raw.i.i to ptr
  %seed.i.i = mul i64 %len.i.i, -7046029254386353131
  %12 = add nsw i64 %len.i.i, -8
  %13 = icmp ult i64 %12, 8
  br i1 %13, label %l_tail_cond.i.preheader.i.unr-lcssa, label %long_hash.i.i.new

long_hash.i.i.new:                                ; preds = %long_hash.i.i
  %14 = lshr i64 %12, 3
  %15 = add nuw nsw i64 %14, 1
  %unroll_iter = and i64 %15, 4611686018427387902
  br label %l_body.i.i

l_tail_cond.i.preheader.i.unr-lcssa:              ; preds = %l_body.i.i, %long_hash.i.i
  %acc_next.i.i.lcssa.ph = phi i64 [ poison, %long_hash.i.i ], [ %acc_next.i.i.1, %l_body.i.i ]
  %idx_next.i.i.lcssa.ph = phi i64 [ poison, %long_hash.i.i ], [ %idx_next.i.i.1, %l_body.i.i ]
  %acc.i21.i.unr = phi i64 [ %seed.i.i, %long_hash.i.i ], [ %acc_next.i.i.1, %l_body.i.i ]
  %idx.i20.i.unr = phi i64 [ 0, %long_hash.i.i ], [ %idx_next.i.i.1, %l_body.i.i ]
  %16 = and i64 %12, 8
  %lcmp.mod.not.not = icmp eq i64 %16, 0
  br i1 %lcmp.mod.not.not, label %l_body.i.i.epil, label %l_tail_cond.i.preheader.i

l_body.i.i.epil:                                  ; preds = %l_tail_cond.i.preheader.i.unr-lcssa
  %lp.i.i.epil = getelementptr inbounds nuw i8, ptr %ptr.i.i, i64 %idx.i20.i.unr
  %lane.i.i.epil = load i64, ptr %lp.i.i.epil, align 4
  %lm.i.i.epil = mul i64 %lane.i.i.epil, -4417276706812531889
  %lx.i.i.epil = xor i64 %lm.i.i.epil, %acc.i21.i.unr
  %s1.i2.i.i.epil = lshr i64 %lx.i.i.epil, 30
  %x1.i3.i.i.epil = xor i64 %s1.i2.i.i.epil, %lx.i.i.epil
  %m1.i4.i.i.epil = mul i64 %x1.i3.i.i.epil, -4658895280553007687
  %s2.i5.i.i.epil = lshr i64 %m1.i4.i.i.epil, 27
  %x2.i6.i.i.epil = xor i64 %s2.i5.i.i.epil, %m1.i4.i.i.epil
  %m2.i7.i.i.epil = mul i64 %x2.i6.i.i.epil, -7723592293110705685
  %s3.i8.i.i.epil = lshr i64 %m2.i7.i.i.epil, 31
  %x3.i9.i.i.epil = xor i64 %s3.i8.i.i.epil, %m2.i7.i.i.epil
  %acc_next.i.i.epil = add i64 %x3.i9.i.i.epil, %idx.i20.i.unr
  %idx_next.i.i.epil = add nuw nsw i64 %idx.i20.i.unr, 8
  br label %l_tail_cond.i.preheader.i

l_tail_cond.i.preheader.i:                        ; preds = %l_tail_cond.i.preheader.i.unr-lcssa, %l_body.i.i.epil
  %acc_next.i.i.lcssa = phi i64 [ %acc_next.i.i.lcssa.ph, %l_tail_cond.i.preheader.i.unr-lcssa ], [ %acc_next.i.i.epil, %l_body.i.i.epil ]
  %idx_next.i.i.lcssa = phi i64 [ %idx_next.i.i.lcssa.ph, %l_tail_cond.i.preheader.i.unr-lcssa ], [ %idx_next.i.i.epil, %l_body.i.i.epil ]
  %tmore.i22.i = icmp samesign ult i64 %idx_next.i.i.lcssa, %len.i.i
  br i1 %tmore.i22.i, label %l_tail_body.i.i.preheader, label %l_done.i.i

l_tail_body.i.i.preheader:                        ; preds = %l_tail_cond.i.preheader.i
  %17 = sub i64 %vs.unpack.i, %idx_next.i.i.lcssa
  %xtraiter81 = and i64 %17, 3
  %lcmp.mod82.not = icmp eq i64 %xtraiter81, 0
  br i1 %lcmp.mod82.not, label %l_tail_body.i.i.prol.loopexit, label %l_tail_body.i.i.prol

l_tail_body.i.i.prol:                             ; preds = %l_tail_body.i.i.preheader, %l_tail_body.i.i.prol
  %tacc.i24.i.prol = phi i64 [ %tacc_next.i.i.prol, %l_tail_body.i.i.prol ], [ %acc_next.i.i.lcssa, %l_tail_body.i.i.preheader ]
  %ti.i23.i.prol = phi i64 [ %ti_next.i.i.prol, %l_tail_body.i.i.prol ], [ %idx_next.i.i.lcssa, %l_tail_body.i.i.preheader ]
  %prol.iter = phi i64 [ %prol.iter.next, %l_tail_body.i.i.prol ], [ 0, %l_tail_body.i.i.preheader ]
  %tp.i.i.prol = getelementptr inbounds nuw i8, ptr %ptr.i.i, i64 %ti.i23.i.prol
  %tb.i.i.prol = load i8, ptr %tp.i.i.prol, align 1
  %tz.i.i.prol = zext i8 %tb.i.i.prol to i64
  %tx.i.i.prol = xor i64 %tacc.i24.i.prol, %tz.i.i.prol
  %tacc_next.i.i.prol = mul i64 %tx.i.i.prol, 1099511628211
  %ti_next.i.i.prol = add nuw nsw i64 %ti.i23.i.prol, 1
  %prol.iter.next = add i64 %prol.iter, 1
  %prol.iter.cmp.not = icmp eq i64 %prol.iter.next, %xtraiter81
  br i1 %prol.iter.cmp.not, label %l_tail_body.i.i.prol.loopexit, label %l_tail_body.i.i.prol, !llvm.loop !24

l_tail_body.i.i.prol.loopexit:                    ; preds = %l_tail_body.i.i.prol, %l_tail_body.i.i.preheader
  %tacc.i24.i.unr = phi i64 [ %acc_next.i.i.lcssa, %l_tail_body.i.i.preheader ], [ %tacc_next.i.i.prol, %l_tail_body.i.i.prol ]
  %ti.i23.i.unr = phi i64 [ %idx_next.i.i.lcssa, %l_tail_body.i.i.preheader ], [ %ti_next.i.i.prol, %l_tail_body.i.i.prol ]
  %tacc_next.i.i.lcssa.unr = phi i64 [ poison, %l_tail_body.i.i.preheader ], [ %tacc_next.i.i.prol, %l_tail_body.i.i.prol ]
  %18 = sub i64 %idx_next.i.i.lcssa, %len.i.i
  %19 = icmp ugt i64 %18, -4
  br i1 %19, label %l_done.i.i, label %l_tail_body.i.i.preheader.new

l_tail_body.i.i.preheader.new:                    ; preds = %l_tail_body.i.i.prol.loopexit
  %invariant.gep = getelementptr i8, ptr %ptr.i.i, i64 1
  %invariant.gep97 = getelementptr i8, ptr %ptr.i.i, i64 2
  %invariant.gep99 = getelementptr i8, ptr %ptr.i.i, i64 3
  br label %l_tail_body.i.i

l_body.i.i:                                       ; preds = %l_body.i.i, %long_hash.i.i.new
  %acc.i21.i = phi i64 [ %seed.i.i, %long_hash.i.i.new ], [ %acc_next.i.i.1, %l_body.i.i ]
  %idx.i20.i = phi i64 [ 0, %long_hash.i.i.new ], [ %idx_next.i.i.1, %l_body.i.i ]
  %niter = phi i64 [ 0, %long_hash.i.i.new ], [ %niter.next.1, %l_body.i.i ]
  %lp.i.i = getelementptr inbounds nuw i8, ptr %ptr.i.i, i64 %idx.i20.i
  %lane.i.i = load i64, ptr %lp.i.i, align 4
  %lm.i.i = mul i64 %lane.i.i, -4417276706812531889
  %lx.i.i = xor i64 %lm.i.i, %acc.i21.i
  %s1.i2.i.i = lshr i64 %lx.i.i, 30
  %x1.i3.i.i = xor i64 %s1.i2.i.i, %lx.i.i
  %m1.i4.i.i = mul i64 %x1.i3.i.i, -4658895280553007687
  %s2.i5.i.i = lshr i64 %m1.i4.i.i, 27
  %x2.i6.i.i = xor i64 %s2.i5.i.i, %m1.i4.i.i
  %m2.i7.i.i = mul i64 %x2.i6.i.i, -7723592293110705685
  %s3.i8.i.i = lshr i64 %m2.i7.i.i, 31
  %x3.i9.i.i = xor i64 %s3.i8.i.i, %m2.i7.i.i
  %acc_next.i.i = add i64 %x3.i9.i.i, %idx.i20.i
  %idx_next.i.i = or disjoint i64 %idx.i20.i, 8
  %lp.i.i.1 = getelementptr inbounds nuw i8, ptr %ptr.i.i, i64 %idx_next.i.i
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
  %idx_next.i.i.1 = add nuw nsw i64 %idx.i20.i, 16
  %niter.next.1 = add i64 %niter, 2
  %niter.ncmp.1.not = icmp eq i64 %niter.next.1, %unroll_iter
  br i1 %niter.ncmp.1.not, label %l_tail_cond.i.preheader.i.unr-lcssa, label %l_body.i.i

l_tail_body.i.i:                                  ; preds = %l_tail_body.i.i, %l_tail_body.i.i.preheader.new
  %tacc.i24.i = phi i64 [ %tacc.i24.i.unr, %l_tail_body.i.i.preheader.new ], [ %tacc_next.i.i.3, %l_tail_body.i.i ]
  %ti.i23.i = phi i64 [ %ti.i23.i.unr, %l_tail_body.i.i.preheader.new ], [ %ti_next.i.i.3, %l_tail_body.i.i ]
  %tp.i.i = getelementptr inbounds nuw i8, ptr %ptr.i.i, i64 %ti.i23.i
  %tb.i.i = load i8, ptr %tp.i.i, align 1
  %tz.i.i = zext i8 %tb.i.i to i64
  %tx.i.i = xor i64 %tacc.i24.i, %tz.i.i
  %tacc_next.i.i = mul i64 %tx.i.i, 1099511628211
  %gep = getelementptr i8, ptr %invariant.gep, i64 %ti.i23.i
  %tb.i.i.1 = load i8, ptr %gep, align 1
  %tz.i.i.1 = zext i8 %tb.i.i.1 to i64
  %tx.i.i.1 = xor i64 %tacc_next.i.i, %tz.i.i.1
  %tacc_next.i.i.1 = mul i64 %tx.i.i.1, 1099511628211
  %gep98 = getelementptr i8, ptr %invariant.gep97, i64 %ti.i23.i
  %tb.i.i.2 = load i8, ptr %gep98, align 1
  %tz.i.i.2 = zext i8 %tb.i.i.2 to i64
  %tx.i.i.2 = xor i64 %tacc_next.i.i.1, %tz.i.i.2
  %tacc_next.i.i.2 = mul i64 %tx.i.i.2, 1099511628211
  %gep100 = getelementptr i8, ptr %invariant.gep99, i64 %ti.i23.i
  %tb.i.i.3 = load i8, ptr %gep100, align 1
  %tz.i.i.3 = zext i8 %tb.i.i.3 to i64
  %tx.i.i.3 = xor i64 %tacc_next.i.i.2, %tz.i.i.3
  %tacc_next.i.i.3 = mul i64 %tx.i.i.3, 1099511628211
  %ti_next.i.i.3 = add nuw nsw i64 %ti.i23.i, 4
  %tmore.i.i.3 = icmp samesign ult i64 %ti_next.i.i.3, %len.i.i
  br i1 %tmore.i.i.3, label %l_tail_body.i.i, label %l_done.i.i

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

archx_dict_key_hash_at.exit:                      ; preds = %k_i64.i, %k_any.i, %h_i64.i.i, %h_flt.i.i, %sso_mix.i.i.i, %l_done.i.i.i, %h_big_small.i.i, %h_big_one.i.i, %h_big_fin.i.i, %sso_mix.i.i, %l_done.i.i
  %common.ret.op.i41 = phi i64 [ %x3.i.i, %k_i64.i ], [ %x3.i32.i.i, %h_i64.i.i ], [ %x3.i24.i.i, %h_flt.i.i ], [ %x3.i16.i.i, %h_big_small.i.i ], [ %x3.i8.i.i, %h_big_one.i.i ], [ %x3.i.i17.i, %h_big_fin.i.i ], [ 5871781006564002453, %k_any.i ], [ %x3.i17.i.i.i, %sso_mix.i.i.i ], [ %x3.i.i.i.i, %l_done.i.i.i ], [ %x3.i17.i.i, %sso_mix.i.i ], [ %x3.i.i.i, %l_done.i.i ]
  %h2_64 = lshr i64 %common.ret.op.i41, 57
  %h2 = trunc nuw nsw i64 %h2_64 to i8
  %pos42 = and i64 %common.ret.op.i41, %new_mask
  %gp43 = getelementptr inbounds i8, ptr %new_ctrl60, i64 %pos42
  %grp44 = load <16 x i8>, ptr %gp43, align 1
  %ecmp45 = icmp eq <16 x i8> %grp44, splat (i8 -128)
  %ebits46 = bitcast <16 x i1> %ecmp45 to i16
  %has_e.not47 = icmp eq i16 %ebits46, 0
  br i1 %has_e.not47, label %rprobe_next, label %rehash_put

rprobe_next:                                      ; preds = %archx_dict_key_hash_at.exit, %rprobe_next
  %pos49 = phi i64 [ %pos, %rprobe_next ], [ %pos42, %archx_dict_key_hash_at.exit ]
  %step48 = phi i64 [ %step_next, %rprobe_next ], [ 0, %archx_dict_key_hash_at.exit ]
  %step_next = add i64 %step48, 16
  %padd = add i64 %step_next, %pos49
  %pos = and i64 %padd, %new_mask
  %gp = getelementptr inbounds i8, ptr %new_ctrl60, i64 %pos
  %grp = load <16 x i8>, ptr %gp, align 1
  %ecmp = icmp eq <16 x i8> %grp, splat (i8 -128)
  %ebits = bitcast <16 x i1> %ecmp to i16
  %has_e.not = icmp eq i16 %ebits, 0
  br i1 %has_e.not, label %rprobe_next, label %rehash_put

rehash_put:                                       ; preds = %rprobe_next, %archx_dict_key_hash_at.exit
  %pos.lcssa = phi i64 [ %pos42, %archx_dict_key_hash_at.exit ], [ %pos, %rprobe_next ]
  %ebits.lcssa = phi i16 [ %ebits46, %archx_dict_key_hash_at.exit ], [ %ebits, %rprobe_next ]
  %20 = tail call range(i16 0, 17) i16 @llvm.cttz.i16(i16 %ebits.lcssa, i1 true)
  %tz64 = zext nneg i16 %20 to i64
  %s_add = add i64 %pos.lcssa, %tz64
  %slot = and i64 %s_add, %new_mask
  %p.i = getelementptr inbounds i8, ptr %new_ctrl60, i64 %slot
  store i8 %h2, ptr %p.i, align 1
  %mir.i = icmp ult i64 %slot, 16
  br i1 %mir.i, label %do_mir.i, label %archx_dict_set_ctrl.exit

do_mir.i:                                         ; preds = %rehash_put
  %mp.i = getelementptr i8, ptr %0, i64 %slot
  store i8 %h2, ptr %mp.i, align 1
  br label %archx_dict_set_ctrl.exit

archx_dict_set_ctrl.exit:                         ; preds = %rehash_put, %do_mir.i
  %ip = getelementptr inbounds i32, ptr %idx_base66, i64 %slot
  %i32v = trunc i64 %i52 to i32
  store i32 %i32v, ptr %ip, align 4
  %i_next = add nuw nsw i64 %i52, 1
  %exitcond.not = icmp eq i64 %i_next, %len
  br i1 %exitcond.not, label %rehash_done, label %rehash_item

rehash_done:                                      ; preds = %archx_dict_set_ctrl.exit, %alloc_done.thread67, %alloc_done
  %new_vals64 = phi ptr [ %new_vals, %alloc_done ], [ %common.ret.op.i, %alloc_done.thread67 ], [ %new_vals65, %archx_dict_set_ctrl.exit ]
  %new_keys62 = phi ptr [ %new_keys, %alloc_done ], [ %common.ret.op.i16, %alloc_done.thread67 ], [ %new_keys63, %archx_dict_set_ctrl.exit ]
  %new_ctrl61 = phi ptr [ %new_ctrl, %alloc_done ], [ %common.ret.op.i36, %alloc_done.thread67 ], [ %new_ctrl60, %archx_dict_set_ctrl.exit ]
  %used_p = getelementptr inbounds nuw i8, ptr %hdr, i64 8
  store i64 %len, ptr %used_p, align 8
  store i64 %new_mask, ptr %mask_p, align 8
  store ptr %new_ctrl61, ptr %ctrl_p, align 8
  store ptr %new_keys62, ptr %keys_p, align 8
  store ptr %new_vals64, ptr %vals_p, align 8
  ret void
}

; Function Attrs: cold nofree noreturn nounwind
define private fastcc void @archx_key_fail() unnamed_addr #3 {
entry:
  %puts = tail call i32 @puts(ptr nonnull dereferenceable(1) @str.4)
  tail call void @exit(i32 101)
  unreachable
}

; Function Attrs: cold nofree noreturn nounwind
define private fastcc void @archx_type_fail() unnamed_addr #3 {
entry:
  %c = tail call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.err.type, ptr nonnull @.any.unhash)
  tail call void @exit(i32 101)
  unreachable
}

; Function Attrs: mustprogress nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i32 @llvm.cttz.i32(i32, i1 immarg) #11

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.umax.i64(i64, i64) #13

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.abs.i64(i64, i1 immarg) #13

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.smin.i64(i64, i64) #13

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.smax.i64(i64, i64) #13

; Function Attrs: nocallback nofree nounwind willreturn memory(argmem: read)
declare i32 @bcmp(ptr captures(none), ptr captures(none), i64) local_unnamed_addr #14

; Function Attrs: nofree nounwind
declare noundef i32 @puts(ptr noundef readonly captures(none)) local_unnamed_addr #4

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i16 @llvm.cttz.i16(i16, i1 immarg) #13

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(i64 immarg, ptr captures(none)) #15

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(i64 immarg, ptr captures(none)) #15

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare <2 x i64> @llvm.smax.v2i64(<2 x i64>, <2 x i64>) #13

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.vector.reduce.smax.v2i64(<2 x i64>) #13

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare <2 x i64> @llvm.smin.v2i64(<2 x i64>, <2 x i64>) #13

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.vector.reduce.smin.v2i64(<2 x i64>) #13

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare <2 x double> @llvm.sqrt.v2f64(<2 x double>) #13

attributes #0 = { nounwind }
attributes #1 = { nofree noinline nounwind }
attributes #2 = { noinline nounwind }
attributes #3 = { cold nofree noreturn nounwind }
attributes #4 = { nofree nounwind }
attributes #5 = { mustprogress nofree nounwind willreturn allockind("alloc,uninitialized") allocsize(0) memory(inaccessiblemem: readwrite) "alloc-family"="malloc" }
attributes #6 = { mustprogress nofree nounwind willreturn allockind("alloc,zeroed") allocsize(0,1) memory(inaccessiblemem: readwrite) "alloc-family"="malloc" }
attributes #7 = { mustprogress nounwind willreturn allockind("realloc") allocsize(1) memory(argmem: readwrite, inaccessiblemem: readwrite) "alloc-family"="malloc" }
attributes #8 = { mustprogress nounwind willreturn allockind("free") memory(argmem: readwrite, inaccessiblemem: readwrite) "alloc-family"="malloc" }
attributes #9 = { mustprogress nocallback nofree nounwind willreturn memory(argmem: write) }
attributes #10 = { mustprogress nocallback nofree nounwind willreturn memory(argmem: readwrite) }
attributes #11 = { mustprogress nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #12 = { mustprogress nocallback nofree nounwind willreturn memory(argmem: read) }
attributes #13 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #14 = { nocallback nofree nounwind willreturn memory(argmem: read) }
attributes #15 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }

!llvm.module.flags = !{!0, !1, !2, !3}

!0 = !{i32 1, !"archx.dialect", !"native"}
!1 = !{i32 1, !"archx.directive_version", !"1"}
!2 = !{i32 1, !"archx.wrapping", !"false"}
!3 = !{i32 1, !"archx.safety_optouts", !"none"}
!4 = distinct !{!4, !5, !6}
!5 = !{!"llvm.loop.isvectorized", i32 1}
!6 = !{!"llvm.loop.unroll.runtime.disable"}
!7 = distinct !{!7, !5, !6}
!8 = distinct !{!8, !5, !6}
!9 = distinct !{!9, !5, !6}
!10 = distinct !{!10, !6, !5}
!11 = distinct !{!11, !12}
!12 = !{!"llvm.loop.unroll.disable"}
!13 = distinct !{!13, !12}
!14 = distinct !{!14, !12}
!15 = distinct !{!15, !5, !6}
!16 = distinct !{!16, !17}
!17 = !{!"llvm.loop.peeled.count", i32 1}
!18 = distinct !{!18, !5, !6}
!19 = distinct !{!19, !17}
!20 = distinct !{!20, !5, !6}
!21 = distinct !{!21, !5, !6}
!22 = distinct !{!22, !12}
!23 = distinct !{!23, !12}
!24 = distinct !{!24, !12}
