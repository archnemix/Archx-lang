; ModuleID = 'ci/out/pythonic.ll'
source_filename = "pythonic.archx.lang"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-pc-linux-gnu"

%ArchxRegion = type { ptr, ptr, ptr, ptr }
%ArchxStr = type { i64, i64 }

@.fmt.gprec = private unnamed_addr constant [5 x i8] c"%.*g\00", align 1
@.str.0 = private unnamed_addr constant [31 x i8] c"  fast pythonic native archx  \00", align 4
@.fmt.pstr.nl = private unnamed_addr constant [6 x i8] c"%.*s\0A\00", align 1
@.fmt.pstr = private unnamed_addr constant [5 x i8] c"%.*s\00", align 1
@.err.bounds = private unnamed_addr constant [63 x i8] c"archx runtime panic: index %lld out of bounds for length %lld\0A\00", align 1
@archx_sub_c5 = private unnamed_addr constant [770 x i8] c"\05\02\06\05\06\02\07\04\04\03\03\05\05\06\02\08\01\07\09\01\04\06\00\05\02\08\06\08\03\05\07\08\00\09\02\02\05\06\05\04\04\05\07\06\07\02\04\02\09\07\02\00\09\00\07\03\06\02\00\07\05\00\02\04\06\01\01\04\09\09\00\08\04\06\06\03\09\09\08\09\05\03\03\07\09\08\03\07\03\08\05\05\09\00\05\02\07\06\01\08\03\07\02\06\08\07\03\00\01\05\04\01\00\01\01\09\08\04\00\05\01\03\01\09\09\01\01\05\05\00\06\06\05\02\01\05\08\05\07\01\07\07\07\06\02\07\09\07\01\00\07\04\06\03\03\05\09\09\06\09\06\04\04\03\07\03\00\02\08\07\07\04\08\00\06\05\06\04\07\08\07\04\02\07\02\09\05\07\03\06\07\07\00\03\07\04\02\05\02\08\09\04\00\09\07\04\02\09\02\03\08\01\03\07\07\02\02\04\03\08\07\00\03\05\07\09\00\08\09\06\01\06\00\05\01\01\00\06\00\01\00\06\00\08\06\03\08\05\04\03\09\08\02\08\03\02\09\00\06\03\09\01\03\04\02\03\08\00\02\07\05\03\03\03\05\07\04\04\08\06\02\02\02\03\03\03\00\07\01\09\04\07\00\01\07\00\01\08\06\02\00\09\07\03\09\01\00\02\07\04\03\09\04\06\02\05\03\00\08\04\03\01\00\05\05\01\01\06\08\03\02\05\05\03\09\05\01\00\08\07\06\02\07\04\01\00\09\06\08\07\04\01\07\05\07\04\02\05\04\02\03\03\06\05\06\01\04\00\08\00\09\00\04\09\08\09\01\03\09\01\04\05\09\09\09\09\00\07\09\02\01\00\08\04\07\02\01\01\00\04\04\04\05\06\05\04\05\00\03\09\02\03\05\05\04\02\09\04\01\09\05\01\07\02\05\04\09\01\03\09\04\02\06\00\01\03\00\06\05\09\03\00\07\08\01\08\06\07\06\08\06\06\05\05\08\05\06\06\02\00\01\07\01\01\09\05\05\06\05\08\03\02\06\02\01\04\07\00\08\09\03\05\08\03\05\01\07\01\03\00\00\04\01\05\01\06\09\06\01\03\07\02\07\09\03\03\07\04\02\01\03\07\08\03\04\08\09\04\06\05\03\05\01\09\00\04\07\08\03\06\00\00\00\05\00\03\02\07\00\03\07\08\09\09\06\05\00\06\03\06\08\01\07\08\08\06\03\00\01\02\08\09\08\04\08\07\06\01\07\01\08\05\04\08\07\02\05\04\00\04\01\01\03\00\09\01\03\01\07\00\00\03\06\02\01\08\07\08\01\08\07\00\01\00\06\09\07\04\07\07\08\09\03\06\09\07\09\03\09\05\05\03\00\01\07\06\05\06\06\02\09\00\03\07\07\01\07\05\04\04\05\09\06\04\06\05\06\09\07\09\07\03\02\09\09\05\03\06\01\06\03\06\03\08\09\09\02\05\06\08\01\05\07\08\00\02\00\07\02\07\00\05\05\07\06\00\00\05\02\08\06\05\08\05\05\02\04\04\06\07\04\02\03\04\01\06\02\00\08\09\05\00\05\06\03\02\07\03\01\02\02\08\06\08\02\09\07\08\06\05\06\07\01\04\04\05\06\04\02\01\04\08\05\04\06\05\06\00\04\09\04\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00"
@archx_sub_bnd = private unnamed_addr constant [751 x i8] c"\02\01\08\02\03\06\03\02\07\06\06\07\02\03\01\09\05\08\09\00\02\03\05\02\01\04\03\09\06\07\03\04\05\04\01\06\02\08\02\02\07\07\03\08\03\01\02\06\09\03\01\05\04\05\08\01\03\01\05\08\02\00\01\02\08\05\00\07\09\04\00\04\02\03\08\06\09\04\09\09\07\06\06\08\04\09\06\08\01\09\07\07\04\05\02\06\03\08\00\09\06\03\01\03\09\08\01\05\05\02\07\00\05\05\05\04\04\02\05\07\05\06\05\09\09\05\05\07\02\00\03\08\02\06\05\02\09\07\08\05\08\08\03\03\06\08\09\08\00\05\03\02\08\06\06\07\09\04\08\04\03\02\07\06\08\01\00\01\09\08\03\02\04\00\08\02\03\07\03\09\03\02\06\03\06\09\07\08\01\08\08\03\05\06\03\02\06\02\01\09\04\02\05\09\03\02\06\04\06\01\09\05\06\08\03\01\01\07\01\09\03\05\06\07\08\04\00\09\04\08\00\03\05\07\05\00\00\03\05\00\00\03\00\04\08\01\09\02\07\06\04\04\01\09\01\06\04\00\08\06\09\05\01\02\06\01\04\00\06\08\07\06\06\06\07\03\02\02\04\03\01\01\06\06\06\01\05\08\05\04\07\03\05\05\03\05\00\04\03\01\05\09\08\06\09\00\00\06\03\07\06\04\02\03\06\07\01\00\04\07\06\00\05\07\07\05\00\03\09\01\06\07\07\06\09\07\00\00\09\03\03\06\03\07\00\05\04\03\09\03\07\05\08\07\03\02\06\02\02\06\06\01\08\02\08\00\02\00\04\05\04\00\07\04\09\09\05\06\09\00\07\07\09\09\09\04\05\08\04\06\00\00\04\07\03\06\05\00\00\02\02\07\02\08\02\07\02\05\06\04\06\06\07\02\02\06\04\07\05\09\07\05\03\06\02\07\09\05\06\04\02\01\03\05\05\01\00\08\07\09\01\05\03\09\00\04\08\03\03\04\03\08\07\02\09\02\03\03\01\05\05\08\05\05\09\07\02\08\02\09\01\01\03\06\00\07\03\00\09\09\06\02\09\06\07\05\08\05\01\00\00\07\05\07\00\08\04\08\05\06\03\06\08\09\06\06\03\02\06\05\06\03\09\01\02\09\04\02\08\07\06\07\05\04\00\07\03\09\01\03\00\00\05\02\05\01\06\03\05\06\03\09\09\04\08\02\00\08\01\03\09\05\03\04\04\08\01\05\00\01\09\04\04\02\09\03\08\05\08\00\09\02\02\09\03\06\02\02\00\07\05\05\01\05\09\05\06\05\03\00\05\01\03\06\00\09\03\09\00\09\03\05\00\00\08\09\03\07\08\03\09\09\01\08\09\08\09\06\09\07\07\01\05\05\03\08\02\03\03\06\04\05\06\08\08\05\08\02\02\07\07\04\03\02\08\02\08\09\08\09\08\01\06\09\09\07\01\08\00\08\01\08\01\09\09\04\06\02\03\09\05\07\03\04\00\01\05\03\06\03\05\07\07\03\03\00\05\02\01\04\08\02\09\07\02\01\02\02\08\03\02\06\01\07\00\03\01\00\09\09\02\05\02\08\01\06\08\06\00\01\01\04\03\04\06\09\03\04\08\02\08\08\00\02\07\02\03\02\06\00\02\09\02\02\08\02\03\00\07\04\02"
@.fmt.i64s = private unnamed_addr constant [5 x i8] c"%lld\00", align 1
@__archx_any_loc = thread_local local_unnamed_addr global i64 0, align 8
@str.1 = private unnamed_addr constant [35 x i8] c"archx runtime panic: out of memory\00", align 1

; Function Attrs: nounwind
define noundef i32 @main(i32 %argc, ptr nocapture readnone %argv) local_unnamed_addr #0 {
entry:
  %sso.i1115 = alloca [16 x i8], align 8
  %sso.i1073 = alloca [16 x i8], align 8
  %sso.i1030 = alloca [16 x i8], align 8
  %sso.i989 = alloca [16 x i8], align 8
  %sso.i959 = alloca [16 x i8], align 8
  %sso.i = alloca [16 x i8], align 8
  %tmp.i896 = alloca [12 x i8], align 4
  %buf.i854 = alloca [32 x i8], align 8
  %buf.i812 = alloca [32 x i8], align 8
  %buf.i807 = alloca [64 x i8], align 8
  %tmp.i774 = alloca [12 x i8], align 4
  %tmp.i755 = alloca [12 x i8], align 4
  %tmp.i736 = alloca [12 x i8], align 4
  %tmp.i717 = alloca [12 x i8], align 4
  %sso.i.i682 = alloca [16 x i8], align 8
  %tmp.i683 = alloca [12 x i8], align 4
  %sbuf.i = alloca [64 x i8], align 8
  %sso.i.i = alloca [16 x i8], align 8
  %tmp.i673 = alloca [12 x i8], align 4
  %tmp.i = alloca [12 x i8], align 4
  %buf.i635 = alloca [64 x i8], align 8
  %buf.i = alloca [32 x i8], align 8
  %atmp.i548 = alloca [12 x i8], align 4
  %btmp.i549 = alloca [12 x i8], align 4
  %out_sso.i550 = alloca [16 x i8], align 8
  %atmp.i483 = alloca [12 x i8], align 4
  %out_sso.i485 = alloca [16 x i8], align 8
  %atmp.i401 = alloca [12 x i8], align 4
  %btmp.i402 = alloca [12 x i8], align 4
  %out_sso.i403 = alloca [16 x i8], align 8
  %atmp.i335 = alloca [12 x i8], align 4
  %btmp.i287 = alloca [12 x i8], align 4
  %out_sso.i288.sroa.6.sroa.5.sroa.0 = alloca i56, align 8
  %atmp.i220 = alloca [12 x i8], align 4
  %btmp.i221 = alloca [12 x i8], align 4
  %out_sso.i222 = alloca [16 x i8], align 8
  %atmp.i182 = alloca [12 x i8], align 4
  %out_sso.i184 = alloca [16 x i8], align 8
  %btmp.i = alloca [12 x i8], align 4
  %out_sso.i.sroa.6.sroa.5 = alloca i32, align 4
  %func.region = alloca %ArchxRegion, align 8
  %frame.region.82 = alloca %ArchxRegion, align 8
  %.fca.1.gep = getelementptr inbounds %ArchxRegion, ptr %frame.region.82, i64 0, i32 1
  %.fca.2.gep = getelementptr inbounds %ArchxRegion, ptr %frame.region.82, i64 0, i32 2
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(32) %frame.region.82, i8 0, i64 32, i1 false)
  %.fca.1.gep19 = getelementptr inbounds %ArchxRegion, ptr %func.region, i64 0, i32 1
  %.fca.2.gep20 = getelementptr inbounds %ArchxRegion, ptr %func.region, i64 0, i32 2
  %.fca.3.gep21 = getelementptr inbounds %ArchxRegion, ptr %func.region, i64 0, i32 3
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(32) %func.region, i8 0, i64 32, i1 false)
  br label %for.body.1

enum.cond.20.preheader:                           ; preds = %push.store.5
  %btmp4.i = getelementptr inbounds i8, ptr %btmp.i, i64 4
  %atmp4.i218 = getelementptr inbounds i8, ptr %atmp.i182, i64 4
  %out_sso8.i210 = getelementptr inbounds i8, ptr %out_sso.i184, i64 8
  %sso_dst_a.i212 = getelementptr inbounds i8, ptr %out_sso.i184, i64 4
  %atmp4.i280 = getelementptr inbounds i8, ptr %atmp.i220, i64 4
  %btmp4.i276 = getelementptr inbounds i8, ptr %btmp.i221, i64 4
  %out_sso8.i265 = getelementptr inbounds i8, ptr %out_sso.i222, i64 8
  %sso_dst_a.i267 = getelementptr inbounds i8, ptr %out_sso.i222, i64 4
  %tmp4.i = getelementptr inbounds i8, ptr %tmp.i, i64 4
  %sso.i.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i, i64 4
  %sso.i.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i, i64 8
  %sso.i959.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i959, i64 4
  %sso.i959.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i959, i64 8
  br label %archx_method_8_pythonic_5_Stats_3_add.exit

for.body.1:                                       ; preds = %entry, %push.store.5
  %var.samples.7.sroa.18.01260 = phi ptr [ null, %entry ], [ %var.samples.7.sroa.18.1, %push.store.5 ]
  %var.samples.7.sroa.9.01259 = phi i64 [ 0, %entry ], [ %var.samples.7.sroa.9.1, %push.store.5 ]
  %var.samples.7.sroa.0.01258 = phi i64 [ 0, %entry ], [ %t53, %push.store.5 ]
  %for.i.8.01257 = phi i64 [ 1, %entry ], [ %t56, %push.store.5 ]
  %t13 = sitofp i64 %for.i.8.01257 to double
  %t14 = fmul double %t13, 1.500000e+00
  %t19 = icmp slt i64 %var.samples.7.sroa.9.01259, 0
  %t21 = tail call i64 @llvm.abs.i64(i64 %var.samples.7.sroa.9.01259, i1 true)
  %t22.not = icmp ult i64 %var.samples.7.sroa.0.01258, %t21
  br i1 %t22.not, label %push.store.5, label %push.calc.7

push.calc.7:                                      ; preds = %for.body.1
  %t24 = icmp eq i64 %var.samples.7.sroa.9.01259, 0
  %t25 = shl nuw i64 %t21, 1
  %0 = tail call i64 @llvm.smin.i64(i64 %t25, i64 140737488355328)
  %t28 = select i1 %t24, i64 4, i64 %0
  %1 = add i64 %t28, -1152921504606846976
  %t31 = icmp ult i64 %1, -2305843009213693952
  br i1 %t31, label %mul.oom.8, label %mul.ok.9

mul.oom.8:                                        ; preds = %push.calc.7
  tail call fastcc void @archx_oom_fail()
  unreachable

mul.ok.9:                                         ; preds = %push.calc.7
  %t30 = shl nsw i64 %t28, 3
  %t33 = tail call i64 @llvm.umax.i64(i64 %t30, i64 1)
  br i1 %t19, label %mul.ok.13, label %push.grow.from_heap.11

mul.ok.13:                                        ; preds = %mul.ok.9
  %t39 = tail call noalias align 16 ptr @malloc(i64 %t33)
  %t40 = icmp eq ptr %t39, null
  br i1 %t40, label %alloc.oom.15, label %push.reg.copy.16

alloc.oom.15:                                     ; preds = %mul.ok.13
  tail call fastcc void @archx_oom_fail()
  unreachable

push.reg.copy.16:                                 ; preds = %mul.ok.13
  %t35 = shl nuw nsw i64 %var.samples.7.sroa.0.01258, 3
  %t38 = tail call i64 @llvm.umax.i64(i64 %t35, i64 1)
  tail call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(1) %t39, ptr noundef nonnull align 8 dereferenceable(1) %var.samples.7.sroa.18.01260, i64 %t38, i1 false)
  br label %push.store.5

push.grow.from_heap.11:                           ; preds = %mul.ok.9
  %t45 = tail call align 16 ptr @realloc(ptr %var.samples.7.sroa.18.01260, i64 %t33)
  %t46 = icmp eq ptr %t45, null
  br i1 %t46, label %realloc.oom.19, label %push.store.5

realloc.oom.19:                                   ; preds = %push.grow.from_heap.11
  tail call fastcc void @archx_oom_fail()
  unreachable

push.store.5:                                     ; preds = %push.grow.from_heap.11, %push.reg.copy.16, %for.body.1
  %var.samples.7.sroa.9.1 = phi i64 [ %var.samples.7.sroa.9.01259, %for.body.1 ], [ %t28, %push.reg.copy.16 ], [ %t28, %push.grow.from_heap.11 ]
  %var.samples.7.sroa.18.1 = phi ptr [ %var.samples.7.sroa.18.01260, %for.body.1 ], [ %t39, %push.reg.copy.16 ], [ %t45, %push.grow.from_heap.11 ]
  %t52 = getelementptr inbounds double, ptr %var.samples.7.sroa.18.1, i64 %var.samples.7.sroa.0.01258
  store double %t14, ptr %t52, align 8
  %t53 = add nuw nsw i64 %var.samples.7.sroa.0.01258, 1
  %t56 = add nuw nsw i64 %for.i.8.01257, 1
  %exitcond.not = icmp eq i64 %t53, 5
  br i1 %exitcond.not, label %enum.cond.20.preheader, label %for.body.1

archx_method_8_pythonic_5_Stats_3_add.exit:       ; preds = %enum.step.22, %enum.cond.20.preheader
  %enum.pos.60.01263 = phi i64 [ 0, %enum.cond.20.preheader ], [ %t63, %enum.step.22 ]
  %var.stats.2.sroa.4.01261 = phi double [ 0.000000e+00, %enum.cond.20.preheader ], [ %t7.i, %enum.step.22 ]
  %t63 = add nuw nsw i64 %enum.pos.60.01263, 1
  %t64 = getelementptr inbounds double, ptr %var.samples.7.sroa.18.1, i64 %enum.pos.60.01263
  %t65 = load double, ptr %t64, align 8
  %t7.i = fadd double %var.stats.2.sroa.4.01261, %t65
  %t70 = icmp eq i64 %enum.pos.60.01263, 4
  br i1 %t70, label %if.then.24, label %enum.step.22

if.then.24:                                       ; preds = %archx_method_8_pythonic_5_Stats_3_add.exit
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i)
  %n32.i = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 %t63)
  %len.i632 = sext i32 %n32.i to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i)
  %z.i942 = icmp slt i32 %n32.i, 1
  br i1 %z.i942, label %archx_str_from_slice.exit, label %chk_sso.i

oom.i958:                                         ; preds = %build_long.i944
  call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i:                                        ; preds = %if.then.24
  %short.i943 = icmp ult i32 %n32.i, 13
  br i1 %short.i943, label %pack_sso.i, label %build_long.i944

pack_sso.i:                                       ; preds = %chk_sso.i
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i, i8 0, i64 16, i1 false)
  store i32 %n32.i, ptr %sso.i, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.4.sroa_idx, ptr nonnull align 8 %buf.i, i64 %len.i632, i1 false)
  %sso.i.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i = load i64, ptr %sso.i, align 8
  %sso.i.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i = load i64, ptr %sso.i.8.sroa_idx, align 8
  %ss0.i = insertvalue %ArchxStr poison, i64 %sso.i.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i, 0
  %ss1.i = insertvalue %ArchxStr %ss0.i, i64 %sso.i.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i, 1
  br label %archx_str_from_slice.exit

build_long.i944:                                  ; preds = %chk_sso.i
  %hp.i945 = call noalias align 16 ptr @malloc(i64 %len.i632)
  %hnull.i946 = icmp eq ptr %hp.i945, null
  br i1 %hnull.i946, label %oom.i958, label %tag_heap.i947

tag_heap.i947:                                    ; preds = %build_long.i944
  %hp_i.i948 = ptrtoint ptr %hp.i945 to i64
  %htagged.i949 = or disjoint i64 %hp_i.i948, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i945, ptr nonnull align 8 %buf.i, i64 %len.i632, i1 false)
  %pref32.i951 = load i32, ptr %hp.i945, align 16
  %pref64.i952 = zext i32 %pref32.i951 to i64
  %pref_sh.i953 = shl nuw i64 %pref64.i952, 32
  %w0_out.i954 = or disjoint i64 %pref_sh.i953, %len.i632
  %ls0.i955 = insertvalue %ArchxStr poison, i64 %w0_out.i954, 0
  %ls1.i956 = insertvalue %ArchxStr %ls0.i955, i64 %htagged.i949, 1
  br label %archx_str_from_slice.exit

archx_str_from_slice.exit:                        ; preds = %if.then.24, %pack_sso.i, %tag_heap.i947
  %common.ret.op.i957 = phi %ArchxStr [ %ss1.i, %pack_sso.i ], [ %ls1.i956, %tag_heap.i947 ], [ zeroinitializer, %if.then.24 ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %buf.i)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i)
  call void @llvm.lifetime.start.p0(i64 4, ptr nonnull %out_sso.i.sroa.6.sroa.5)
  %bw0.i = extractvalue %ArchxStr %common.ret.op.i957, 0
  %bw1.i = extractvalue %ArchxStr %common.ret.op.i957, 1
  %blen.i = and i64 %bw0.i, 4294967295
  %bz.i = icmp eq i64 %blen.i, 0
  br i1 %bz.i, label %archx_str_concat.exit, label %calc_tot.i

calc_tot.i:                                       ; preds = %archx_str_from_slice.exit
  %tot.i = add nuw nsw i64 %blen.i, 8
  %too_big.i = icmp ugt i64 %blen.i, 2147483639
  br i1 %too_big.i, label %oom.i, label %mat_a.i

oom.i:                                            ; preds = %build_long.i, %calc_tot.i
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i:                                          ; preds = %calc_tot.i
  %bshort.i = icmp ult i64 %blen.i, 13
  br i1 %bshort.i, label %build.i, label %build.i.thread

build.i.thread:                                   ; preds = %mat_a.i
  %braw.i = and i64 %bw1.i, -4
  %blptr.i = inttoptr i64 %braw.i to ptr
  br label %build_long.i

build.i:                                          ; preds = %mat_a.i
  %bp4.i = lshr i64 %bw0.i, 32
  %bp4_32.i = trunc i64 %bp4.i to i32
  store i32 %bp4_32.i, ptr %btmp.i, align 4
  store i64 %bw1.i, ptr %btmp4.i, align 4
  %fits_sso.i = icmp ult i64 %blen.i, 5
  br i1 %fits_sso.i, label %build_sso.i, label %build_long.i

build_sso.i:                                      ; preds = %build.i
  store i32 0, ptr %out_sso.i.sroa.6.sroa.5, align 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %out_sso.i.sroa.6.sroa.5, ptr nonnull align 4 %btmp.i, i64 %blen.i, i1 false)
  %out_sso.i.sroa.0.sroa.0.0.insert.insert = or disjoint i64 %tot.i, 8101238451258523648
  %out_sso.i.sroa.6.sroa.5.0.out_sso.i.sroa.6.sroa.5.0.out_sso.i.sroa.6.sroa.5.0.out_sso.i.sroa.6.sroa.5.0.out_sso.i.sroa.6.8.rw1.i = load i32, ptr %out_sso.i.sroa.6.sroa.5, align 4
  %out_sso.i.sroa.6.sroa.5.0.insert.ext = zext i32 %out_sso.i.sroa.6.sroa.5.0.out_sso.i.sroa.6.sroa.5.0.out_sso.i.sroa.6.sroa.5.0.out_sso.i.sroa.6.sroa.5.0.out_sso.i.sroa.6.8.rw1.i to i64
  %out_sso.i.sroa.6.sroa.5.0.insert.shift = shl nuw i64 %out_sso.i.sroa.6.sroa.5.0.insert.ext, 32
  %out_sso.i.sroa.6.sroa.0.0.insert.insert = or disjoint i64 %out_sso.i.sroa.6.sroa.5.0.insert.shift, 589325676
  %rs0.i = insertvalue %ArchxStr poison, i64 %out_sso.i.sroa.0.sroa.0.0.insert.insert, 0
  %rs1.i = insertvalue %ArchxStr %rs0.i, i64 %out_sso.i.sroa.6.sroa.0.0.insert.insert, 1
  br label %archx_str_concat.exit

build_long.i:                                     ; preds = %build.i.thread, %build.i
  %bptr.i1319 = phi ptr [ %blptr.i, %build.i.thread ], [ %btmp.i, %build.i ]
  %hp.i = call noalias align 16 ptr @malloc(i64 %tot.i)
  %hnull.i = icmp eq ptr %hp.i, null
  br i1 %hnull.i, label %oom.i, label %tag_heap.i

tag_heap.i:                                       ; preds = %build_long.i
  %hp_i.i = ptrtoint ptr %hp.i to i64
  %htagged.i = or disjoint i64 %hp_i.i, 1
  store i32 1886216563, ptr %hp.i, align 16
  %atmp.i.sroa.5.0.hp.i.sroa_idx = getelementptr inbounds i8, ptr %hp.i, i64 4
  store i32 589325676, ptr %atmp.i.sroa.5.0.hp.i.sroa_idx, align 4
  %dst_b.i = getelementptr inbounds i8, ptr %hp.i, i64 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 8 %dst_b.i, ptr nonnull align 1 %bptr.i1319, i64 %blen.i, i1 false)
  %w0_out.i = or disjoint i64 %tot.i, 8101238451258523648
  %ls0.i = insertvalue %ArchxStr poison, i64 %w0_out.i, 0
  %ls1.i = insertvalue %ArchxStr %ls0.i, i64 %htagged.i, 1
  br label %archx_str_concat.exit

archx_str_concat.exit:                            ; preds = %archx_str_from_slice.exit, %build_sso.i, %tag_heap.i
  %common.ret.op.i181 = phi %ArchxStr [ %rs1.i, %build_sso.i ], [ %ls1.i, %tag_heap.i ], [ { i64 8101238451258523656, i64 589325676 }, %archx_str_from_slice.exit ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i)
  call void @llvm.lifetime.end.p0(i64 4, ptr nonnull %out_sso.i.sroa.6.sroa.5)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i182)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i184)
  %aw0.i = extractvalue %ArchxStr %common.ret.op.i181, 0
  %aw1.i = extractvalue %ArchxStr %common.ret.op.i181, 1
  %alen.i = and i64 %aw0.i, 4294967295
  %az.i = icmp eq i64 %alen.i, 0
  br i1 %az.i, label %archx_str_concat.exit219, label %chk_bz.i

chk_bz.i:                                         ; preds = %archx_str_concat.exit
  %tot.i186 = add nuw nsw i64 %alen.i, 3
  %too_big.i187 = icmp ugt i64 %alen.i, 2147483644
  br i1 %too_big.i187, label %oom.i208, label %mat_a.i188

oom.i208:                                         ; preds = %build_long.i194, %chk_bz.i
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i188:                                       ; preds = %chk_bz.i
  %ashort.i = icmp ult i64 %alen.i, 13
  br i1 %ashort.i, label %mat_b.i, label %mat_b.i.thread

mat_b.i.thread:                                   ; preds = %mat_a.i188
  %araw.i = and i64 %aw1.i, -4
  %alptr.i = inttoptr i64 %araw.i to ptr
  br label %build_long.i194

mat_b.i:                                          ; preds = %mat_a.i188
  %ap4.i = lshr i64 %aw0.i, 32
  %ap4_32.i = trunc i64 %ap4.i to i32
  store i32 %ap4_32.i, ptr %atmp.i182, align 4
  store i64 %aw1.i, ptr %atmp4.i218, align 4
  %fits_sso.i193 = icmp ult i64 %alen.i, 10
  br i1 %fits_sso.i193, label %build_sso.i209, label %build_long.i194

build_sso.i209:                                   ; preds = %mat_b.i
  %tot32.i211 = trunc i64 %tot.i186 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i184, i8 0, i64 16, i1 false)
  store i32 %tot32.i211, ptr %out_sso.i184, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i212, ptr nonnull align 4 %atmp.i182, i64 %alen.i, i1 false)
  %sso_dst_b.i213 = getelementptr inbounds i8, ptr %sso_dst_a.i212, i64 %alen.i
  store i24 2112800, ptr %sso_dst_b.i213, align 1
  %rw0.i214 = load i64, ptr %out_sso.i184, align 8
  %rw1.i215 = load i64, ptr %out_sso8.i210, align 8
  %rs0.i216 = insertvalue %ArchxStr poison, i64 %rw0.i214, 0
  %rs1.i217 = insertvalue %ArchxStr %rs0.i216, i64 %rw1.i215, 1
  br label %archx_str_concat.exit219

build_long.i194:                                  ; preds = %mat_b.i.thread, %mat_b.i
  %aptr.i1167 = phi ptr [ %alptr.i, %mat_b.i.thread ], [ %atmp.i182, %mat_b.i ]
  %hp.i195 = call noalias align 16 ptr @malloc(i64 %tot.i186)
  %hnull.i196 = icmp eq ptr %hp.i195, null
  br i1 %hnull.i196, label %oom.i208, label %tag_heap.i197

tag_heap.i197:                                    ; preds = %build_long.i194
  %hp_i.i198 = ptrtoint ptr %hp.i195 to i64
  %htagged.i199 = or disjoint i64 %hp_i.i198, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i195, ptr nonnull align 1 %aptr.i1167, i64 %alen.i, i1 false)
  %dst_b.i200 = getelementptr inbounds i8, ptr %hp.i195, i64 %alen.i
  store i24 2112800, ptr %dst_b.i200, align 1
  %pref32.i201 = load i32, ptr %hp.i195, align 16
  %pref64.i202 = zext i32 %pref32.i201 to i64
  %pref_sh.i203 = shl nuw i64 %pref64.i202, 32
  %w0_out.i204 = or disjoint i64 %pref_sh.i203, %tot.i186
  %ls0.i205 = insertvalue %ArchxStr poison, i64 %w0_out.i204, 0
  %ls1.i206 = insertvalue %ArchxStr %ls0.i205, i64 %htagged.i199, 1
  br label %archx_str_concat.exit219

archx_str_concat.exit219:                         ; preds = %archx_str_concat.exit, %build_sso.i209, %tag_heap.i197
  %common.ret.op.i207 = phi %ArchxStr [ %rs1.i217, %build_sso.i209 ], [ %ls1.i206, %tag_heap.i197 ], [ { i64 9074406902988803, i64 0 }, %archx_str_concat.exit ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i182)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i184)
  call void @llvm.lifetime.start.p0(i64 64, ptr nonnull %buf.i635)
  %len.i636 = call fastcc i64 @archx_fmt_float_buf(double %t65, ptr nonnull %buf.i635)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i959)
  %z.i960 = icmp slt i64 %len.i636, 1
  br i1 %z.i960, label %archx_str_from_slice.exit988, label %chk_big.i961

chk_big.i961:                                     ; preds = %archx_str_concat.exit219
  %big.i962 = icmp ugt i64 %len.i636, 2147483647
  br i1 %big.i962, label %oom.i979, label %chk_sso.i963

oom.i979:                                         ; preds = %build_long.i965, %chk_big.i961
  call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i963:                                     ; preds = %chk_big.i961
  %short.i964 = icmp ult i64 %len.i636, 13
  br i1 %short.i964, label %pack_sso.i980, label %build_long.i965

pack_sso.i980:                                    ; preds = %chk_sso.i963
  %len32.i982 = trunc i64 %len.i636 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i959, i8 0, i64 16, i1 false)
  store i32 %len32.i982, ptr %sso.i959, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i959.4.sroa_idx, ptr nonnull align 8 %buf.i635, i64 %len.i636, i1 false)
  %sso.i959.0.sso.i959.0.sso.i959.0.sso.0.sso.0.sso.0.sw0.i984 = load i64, ptr %sso.i959, align 8
  %sso.i959.8.sso.i959.8.sso.i959.8.sso.8.sso.8.sso.8.sw1.i985 = load i64, ptr %sso.i959.8.sroa_idx, align 8
  %ss0.i986 = insertvalue %ArchxStr poison, i64 %sso.i959.0.sso.i959.0.sso.i959.0.sso.0.sso.0.sso.0.sw0.i984, 0
  %ss1.i987 = insertvalue %ArchxStr %ss0.i986, i64 %sso.i959.8.sso.i959.8.sso.i959.8.sso.8.sso.8.sso.8.sw1.i985, 1
  br label %archx_str_from_slice.exit988

build_long.i965:                                  ; preds = %chk_sso.i963
  %hp.i966 = call noalias align 16 ptr @malloc(i64 %len.i636)
  %hnull.i967 = icmp eq ptr %hp.i966, null
  br i1 %hnull.i967, label %oom.i979, label %tag_heap.i968

tag_heap.i968:                                    ; preds = %build_long.i965
  %hp_i.i969 = ptrtoint ptr %hp.i966 to i64
  %htagged.i970 = or disjoint i64 %hp_i.i969, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i966, ptr nonnull align 8 %buf.i635, i64 %len.i636, i1 false)
  %pref32.i972 = load i32, ptr %hp.i966, align 16
  %pref64.i973 = zext i32 %pref32.i972 to i64
  %pref_sh.i974 = shl nuw i64 %pref64.i973, 32
  %w0_out.i975 = or disjoint i64 %pref_sh.i974, %len.i636
  %ls0.i976 = insertvalue %ArchxStr poison, i64 %w0_out.i975, 0
  %ls1.i977 = insertvalue %ArchxStr %ls0.i976, i64 %htagged.i970, 1
  br label %archx_str_from_slice.exit988

archx_str_from_slice.exit988:                     ; preds = %archx_str_concat.exit219, %pack_sso.i980, %tag_heap.i968
  %common.ret.op.i978 = phi %ArchxStr [ %ss1.i987, %pack_sso.i980 ], [ %ls1.i977, %tag_heap.i968 ], [ zeroinitializer, %archx_str_concat.exit219 ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i959)
  call void @llvm.lifetime.end.p0(i64 64, ptr nonnull %buf.i635)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i220)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i221)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i222)
  %aw0.i223 = extractvalue %ArchxStr %common.ret.op.i207, 0
  %aw1.i224 = extractvalue %ArchxStr %common.ret.op.i207, 1
  %bw0.i225 = extractvalue %ArchxStr %common.ret.op.i978, 0
  %bw1.i226 = extractvalue %ArchxStr %common.ret.op.i978, 1
  %alen.i227 = and i64 %aw0.i223, 4294967295
  %blen.i228 = and i64 %bw0.i225, 4294967295
  %az.i229 = icmp eq i64 %alen.i227, 0
  br i1 %az.i229, label %ret_b.i283, label %chk_bz.i230

ret_b.i283:                                       ; preds = %archx_str_from_slice.exit988
  %long.i640 = icmp ult i64 %blen.i228, 13
  %tag.i644 = and i64 %bw1.i226, 3
  %owned.not.i645 = icmp eq i64 %tag.i644, 0
  %or.cond = select i1 %long.i640, i1 true, i1 %owned.not.i645
  br i1 %or.cond, label %archx_str_concat.exit285, label %dup_heap.i

dup_heap.i:                                       ; preds = %ret_b.i283
  %dst.i = call noalias align 16 ptr @malloc(i64 %blen.i228)
  %isnull.i = icmp eq ptr %dst.i, null
  br i1 %isnull.i, label %oom.i646, label %copy.i

oom.i646:                                         ; preds = %dup_heap.i
  call fastcc void @archx_oom_fail()
  unreachable

copy.i:                                           ; preds = %dup_heap.i
  %src_i.i = and i64 %bw1.i226, -4
  %src.i = inttoptr i64 %src_i.i to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i, ptr nonnull align 4 %src.i, i64 %blen.i228, i1 false)
  %dst_i.i = ptrtoint ptr %dst.i to i64
  %tagged.i = or disjoint i64 %dst_i.i, 1
  %out.i = insertvalue %ArchxStr %common.ret.op.i978, i64 %tagged.i, 1
  br label %archx_str_concat.exit285

chk_bz.i230:                                      ; preds = %archx_str_from_slice.exit988
  %bz.i231 = icmp eq i64 %blen.i228, 0
  br i1 %bz.i231, label %ret_a.i281, label %calc_tot.i232

ret_a.i281:                                       ; preds = %chk_bz.i230
  %long.i649 = icmp ult i64 %alen.i227, 13
  %tag.i653 = and i64 %aw1.i224, 3
  %owned.not.i654 = icmp eq i64 %tag.i653, 0
  %or.cond1188 = select i1 %long.i649, i1 true, i1 %owned.not.i654
  br i1 %or.cond1188, label %archx_str_concat.exit285, label %dup_heap.i655

dup_heap.i655:                                    ; preds = %ret_a.i281
  %dst.i656 = call noalias align 16 ptr @malloc(i64 %alen.i227)
  %isnull.i657 = icmp eq ptr %dst.i656, null
  br i1 %isnull.i657, label %oom.i664, label %copy.i658

oom.i664:                                         ; preds = %dup_heap.i655
  call fastcc void @archx_oom_fail()
  unreachable

copy.i658:                                        ; preds = %dup_heap.i655
  %src_i.i659 = and i64 %aw1.i224, -4
  %src.i660 = inttoptr i64 %src_i.i659 to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i656, ptr nonnull align 4 %src.i660, i64 %alen.i227, i1 false)
  %dst_i.i661 = ptrtoint ptr %dst.i656 to i64
  %tagged.i662 = or disjoint i64 %dst_i.i661, 1
  %out.i663 = insertvalue %ArchxStr %common.ret.op.i207, i64 %tagged.i662, 1
  br label %archx_str_concat.exit285

calc_tot.i232:                                    ; preds = %chk_bz.i230
  %tot.i233 = add nuw nsw i64 %blen.i228, %alen.i227
  %too_big.i234 = icmp ugt i64 %tot.i233, 2147483647
  br i1 %too_big.i234, label %oom.i263, label %mat_a.i235

oom.i263:                                         ; preds = %build_long.i249, %calc_tot.i232
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i235:                                       ; preds = %calc_tot.i232
  %ashort.i236 = icmp ult i64 %alen.i227, 13
  br i1 %ashort.i236, label %mat_a_short.i277, label %mat_a_long.i237

mat_a_short.i277:                                 ; preds = %mat_a.i235
  %ap4.i278 = lshr i64 %aw0.i223, 32
  %ap4_32.i279 = trunc i64 %ap4.i278 to i32
  store i32 %ap4_32.i279, ptr %atmp.i220, align 4
  store i64 %aw1.i224, ptr %atmp4.i280, align 4
  br label %mat_b.i240

mat_a_long.i237:                                  ; preds = %mat_a.i235
  %araw.i238 = and i64 %aw1.i224, -4
  %alptr.i239 = inttoptr i64 %araw.i238 to ptr
  br label %mat_b.i240

mat_b.i240:                                       ; preds = %mat_a_long.i237, %mat_a_short.i277
  %aptr.i241 = phi ptr [ %atmp.i220, %mat_a_short.i277 ], [ %alptr.i239, %mat_a_long.i237 ]
  %bshort.i242 = icmp ult i64 %blen.i228, 13
  br i1 %bshort.i242, label %mat_b_short.i273, label %mat_b_long.i243

mat_b_short.i273:                                 ; preds = %mat_b.i240
  %bp4.i274 = lshr i64 %bw0.i225, 32
  %bp4_32.i275 = trunc i64 %bp4.i274 to i32
  store i32 %bp4_32.i275, ptr %btmp.i221, align 4
  store i64 %bw1.i226, ptr %btmp4.i276, align 4
  br label %build.i246

mat_b_long.i243:                                  ; preds = %mat_b.i240
  %braw.i244 = and i64 %bw1.i226, -4
  %blptr.i245 = inttoptr i64 %braw.i244 to ptr
  br label %build.i246

build.i246:                                       ; preds = %mat_b_long.i243, %mat_b_short.i273
  %bptr.i247 = phi ptr [ %btmp.i221, %mat_b_short.i273 ], [ %blptr.i245, %mat_b_long.i243 ]
  %fits_sso.i248 = icmp ult i64 %tot.i233, 13
  br i1 %fits_sso.i248, label %build_sso.i264, label %build_long.i249

build_sso.i264:                                   ; preds = %build.i246
  %tot32.i266 = trunc i64 %tot.i233 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i222, i8 0, i64 16, i1 false)
  store i32 %tot32.i266, ptr %out_sso.i222, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i267, ptr nonnull align 1 %aptr.i241, i64 %alen.i227, i1 false)
  %sso_dst_b.i268 = getelementptr inbounds i8, ptr %sso_dst_a.i267, i64 %alen.i227
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %sso_dst_b.i268, ptr nonnull align 1 %bptr.i247, i64 %blen.i228, i1 false)
  %rw0.i269 = load i64, ptr %out_sso.i222, align 8
  %rw1.i270 = load i64, ptr %out_sso8.i265, align 8
  %rs0.i271 = insertvalue %ArchxStr poison, i64 %rw0.i269, 0
  %rs1.i272 = insertvalue %ArchxStr %rs0.i271, i64 %rw1.i270, 1
  br label %archx_str_concat.exit285

build_long.i249:                                  ; preds = %build.i246
  %hp.i250 = call noalias align 16 ptr @malloc(i64 %tot.i233)
  %hnull.i251 = icmp eq ptr %hp.i250, null
  br i1 %hnull.i251, label %oom.i263, label %tag_heap.i252

tag_heap.i252:                                    ; preds = %build_long.i249
  %hp_i.i253 = ptrtoint ptr %hp.i250 to i64
  %htagged.i254 = or disjoint i64 %hp_i.i253, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i250, ptr nonnull align 1 %aptr.i241, i64 %alen.i227, i1 false)
  %dst_b.i255 = getelementptr inbounds i8, ptr %hp.i250, i64 %alen.i227
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst_b.i255, ptr nonnull align 1 %bptr.i247, i64 %blen.i228, i1 false)
  %pref32.i256 = load i32, ptr %hp.i250, align 16
  %pref64.i257 = zext i32 %pref32.i256 to i64
  %pref_sh.i258 = shl nuw i64 %pref64.i257, 32
  %w0_out.i259 = or disjoint i64 %pref_sh.i258, %tot.i233
  %ls0.i260 = insertvalue %ArchxStr poison, i64 %w0_out.i259, 0
  %ls1.i261 = insertvalue %ArchxStr %ls0.i260, i64 %htagged.i254, 1
  br label %archx_str_concat.exit285

archx_str_concat.exit285:                         ; preds = %copy.i658, %ret_a.i281, %copy.i, %ret_b.i283, %build_sso.i264, %tag_heap.i252
  %common.ret.op.i262 = phi %ArchxStr [ %rs1.i272, %build_sso.i264 ], [ %ls1.i261, %tag_heap.i252 ], [ %out.i, %copy.i ], [ %common.ret.op.i978, %ret_b.i283 ], [ %out.i663, %copy.i658 ], [ %common.ret.op.i207, %ret_a.i281 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i220)
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i221)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i222)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %tmp.i)
  %w0.i666 = extractvalue %ArchxStr %common.ret.op.i262, 0
  %w1.i667 = extractvalue %ArchxStr %common.ret.op.i262, 1
  %len.i668 = and i64 %w0.i666, 4294967295
  %short.i = icmp ult i64 %len.i668, 13
  br i1 %short.i, label %emit.i, label %emit.thread.i

emit.thread.i:                                    ; preds = %archx_str_concat.exit285
  %raw.i669 = and i64 %w1.i667, -4
  %lptr.i = inttoptr i64 %raw.i669 to ptr
  br label %chk_nul.i

emit.i:                                           ; preds = %archx_str_concat.exit285
  %p4.i = lshr i64 %w0.i666, 32
  %p4_32.i = trunc i64 %p4.i to i32
  store i32 %p4_32.i, ptr %tmp.i, align 4
  store i64 %w1.i667, ptr %tmp4.i, align 4
  %pos.not.i = icmp eq i64 %len.i668, 0
  br i1 %pos.not.i, label %chk_nl.i, label %chk_nul.i

chk_nul.i:                                        ; preds = %emit.i, %emit.thread.i
  %data3.i = phi ptr [ %lptr.i, %emit.thread.i ], [ %tmp.i, %emit.i ]
  %nul.i = call ptr @memchr(ptr nonnull %data3.i, i32 0, i64 %len.i668)
  %has_nul.not.i = icmp eq ptr %nul.i, null
  br i1 %has_nul.not.i, label %fast_printf.i, label %byte_loop.i

fast_printf.i:                                    ; preds = %chk_nul.i
  %len32.i = trunc i64 %w0.i666 to i32
  %np.i = call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.pstr.nl, i32 %len32.i, ptr nonnull %data3.i)
  br label %archx_str_print.exit

byte_loop.i:                                      ; preds = %chk_nul.i, %byte_loop.i
  %bi.i = phi i64 [ %bnext.i, %byte_loop.i ], [ 0, %chk_nul.i ]
  %bp.i = getelementptr inbounds i8, ptr %data3.i, i64 %bi.i
  %ch8.i = load i8, ptr %bp.i, align 1
  %ch32.i = zext i8 %ch8.i to i32
  %pc.i = call i32 @putchar(i32 %ch32.i)
  %bnext.i = add nuw nsw i64 %bi.i, 1
  %exitcond.not.i = icmp eq i64 %bnext.i, %len.i668
  br i1 %exitcond.not.i, label %chk_nl.i, label %byte_loop.i

chk_nl.i:                                         ; preds = %byte_loop.i, %emit.i
  %nc.i = call i32 @putchar(i32 10)
  br label %archx_str_print.exit

archx_str_print.exit:                             ; preds = %fast_printf.i, %chk_nl.i
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %tmp.i)
  %tag.i = and i64 %w1.i667, 1
  %owned.not.i = icmp eq i64 %tag.i, 0
  %or.cond1189 = select i1 %short.i, i1 true, i1 %owned.not.i
  br i1 %or.cond1189, label %archx_str_drop.exit, label %do_free.i

do_free.i:                                        ; preds = %archx_str_print.exit
  %raw.i = and i64 %w1.i667, -2
  %ptr.i = inttoptr i64 %raw.i to ptr
  call void @free(ptr %ptr.i)
  br label %archx_str_drop.exit

archx_str_drop.exit:                              ; preds = %archx_str_print.exit, %do_free.i
  %long.i29 = icmp ult i64 %blen.i228, 13
  %tag.i32 = and i64 %bw1.i226, 1
  %owned.not.i33 = icmp eq i64 %tag.i32, 0
  %or.cond1190 = select i1 %long.i29, i1 true, i1 %owned.not.i33
  br i1 %or.cond1190, label %archx_str_drop.exit37, label %do_free.i34

do_free.i34:                                      ; preds = %archx_str_drop.exit
  %raw.i35 = and i64 %bw1.i226, -2
  %ptr.i36 = inttoptr i64 %raw.i35 to ptr
  call void @free(ptr %ptr.i36)
  br label %archx_str_drop.exit37

archx_str_drop.exit37:                            ; preds = %archx_str_drop.exit, %do_free.i34
  %long.i40 = icmp ult i64 %alen.i227, 13
  %tag.i43 = and i64 %aw1.i224, 1
  %owned.not.i44 = icmp eq i64 %tag.i43, 0
  %or.cond1191 = select i1 %long.i40, i1 true, i1 %owned.not.i44
  br i1 %or.cond1191, label %archx_str_drop.exit48, label %do_free.i45

do_free.i45:                                      ; preds = %archx_str_drop.exit37
  %raw.i46 = and i64 %aw1.i224, -2
  %ptr.i47 = inttoptr i64 %raw.i46 to ptr
  call void @free(ptr %ptr.i47)
  br label %archx_str_drop.exit48

archx_str_drop.exit48:                            ; preds = %archx_str_drop.exit37, %do_free.i45
  %long.i51 = icmp ult i64 %alen.i, 13
  %tag.i54 = and i64 %aw1.i, 1
  %owned.not.i55 = icmp eq i64 %tag.i54, 0
  %or.cond1192 = select i1 %long.i51, i1 true, i1 %owned.not.i55
  br i1 %or.cond1192, label %archx_str_drop.exit59, label %do_free.i56

do_free.i56:                                      ; preds = %archx_str_drop.exit48
  %raw.i57 = and i64 %aw1.i, -2
  %ptr.i58 = inttoptr i64 %raw.i57 to ptr
  call void @free(ptr %ptr.i58)
  br label %archx_str_drop.exit59

archx_str_drop.exit59:                            ; preds = %archx_str_drop.exit48, %do_free.i56
  %long.i62 = icmp ult i64 %blen.i, 13
  %tag.i65 = and i64 %bw1.i, 1
  %owned.not.i66 = icmp eq i64 %tag.i65, 0
  %or.cond1193 = select i1 %long.i62, i1 true, i1 %owned.not.i66
  br i1 %or.cond1193, label %enum.step.22, label %do_free.i67

do_free.i67:                                      ; preds = %archx_str_drop.exit59
  %raw.i68 = and i64 %bw1.i, -2
  %ptr.i69 = inttoptr i64 %raw.i68 to ptr
  call void @free(ptr %ptr.i69)
  br label %enum.step.22

enum.step.22:                                     ; preds = %do_free.i67, %archx_str_drop.exit59, %archx_method_8_pythonic_5_Stats_3_add.exit
  %exitcond1296.not = icmp eq i64 %t63, 5
  br i1 %exitcond1296.not, label %rfind.i, label %archx_method_8_pythonic_5_Stats_3_add.exit

rfind.i:                                          ; preds = %enum.step.22, %trim_r_ws.i
  %hi21.i = phi i64 [ %rstart.i, %trim_r_ws.i ], [ 30, %enum.step.22 ]
  %gep.i = getelementptr i8, ptr getelementptr ([31 x i8], ptr @.str.0, i64 -1, i64 30), i64 %hi21.i
  %rb.i = load i8, ptr %gep.i, align 1
  %rmask.i = and i8 %rb.i, -64
  %rcont.i = icmp eq i8 %rmask.i, -128
  %is1.i2.i = icmp sgt i8 %rb.i, -1
  br i1 %is1.i2.i, label %archx_str_strip_chars_cplen.exit9.i, label %c2.i3.i

c2.i3.i:                                          ; preds = %rfind.i
  %is2.i4.i = icmp ult i8 %rb.i, -32
  br i1 %is2.i4.i, label %archx_str_strip_chars_cplen.exit9.i, label %c3.i5.i

c3.i5.i:                                          ; preds = %c2.i3.i
  %is3.i6.i = icmp ult i8 %rb.i, -16
  %..i7.neg.i = select i1 %is3.i6.i, i64 -3, i64 -4
  br label %archx_str_strip_chars_cplen.exit9.i

archx_str_strip_chars_cplen.exit9.i:              ; preds = %c3.i5.i, %c2.i3.i, %rfind.i
  %common.ret.op.i8.neg.i = phi i64 [ %..i7.neg.i, %c3.i5.i ], [ -1, %rfind.i ], [ -2, %c2.i3.i ]
  %rstart.i = add i64 %common.ret.op.i8.neg.i, %hi21.i
  br i1 %rcont.i, label %trim_r_ws.i, label %rchk.i

rchk.i:                                           ; preds = %archx_str_strip_chars_cplen.exit9.i
  %sp_i.i10.i = getelementptr inbounds i8, ptr @.str.0, i64 %rstart.i
  %wc.i11.i = load i8, ptr %sp_i.i10.i, align 1
  switch i8 %wc.i11.i, label %build.i671 [
    i8 32, label %trim_r_ws.i
    i8 13, label %trim_r_ws.i
    i8 12, label %trim_r_ws.i
    i8 11, label %trim_r_ws.i
    i8 10, label %trim_r_ws.i
    i8 9, label %trim_r_ws.i
  ]

trim_r_ws.i:                                      ; preds = %rchk.i, %rchk.i, %rchk.i, %rchk.i, %rchk.i, %rchk.i, %archx_str_strip_chars_cplen.exit9.i
  %rgt.i = icmp ugt i64 %rstart.i, 2
  br i1 %rgt.i, label %rfind.i, label %archx_str_strip_chars.exit

build.i671:                                       ; preds = %rchk.i
  %nlen.i = add i64 %hi21.i, -2
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i989)
  %z.i990 = icmp slt i64 %nlen.i, 1
  br i1 %z.i990, label %archx_str_from_slice.exit1029, label %chk_big.i991

chk_big.i991:                                     ; preds = %build.i671
  %big.i992 = icmp ugt i64 %nlen.i, 2147483647
  br i1 %big.i992, label %oom.i1028, label %chk_sso.i993

oom.i1028:                                        ; preds = %chk_big.i991
  call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i993:                                     ; preds = %chk_big.i991
  %short.i994 = icmp ult i64 %nlen.i, 13
  br i1 %short.i994, label %pack_sso.i1020, label %build_long.i995

pack_sso.i1020:                                   ; preds = %chk_sso.i993
  %len32.i1022 = trunc i64 %nlen.i to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i989, i8 0, i64 16, i1 false)
  store i32 %len32.i1022, ptr %sso.i989, align 8
  %sso.i989.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i989, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i989.4.sroa_idx, ptr nonnull align 2 getelementptr inbounds ([31 x i8], ptr @.str.0, i64 0, i64 2), i64 %nlen.i, i1 false)
  %sso.i989.0.sso.i989.0.sso.i989.0.sso.0.sso.0.sso.0.sw0.i1024 = load i64, ptr %sso.i989, align 8
  %sso.i989.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i989, i64 8
  %sso.i989.8.sso.i989.8.sso.i989.8.sso.8.sso.8.sso.8.sw1.i1025 = load i64, ptr %sso.i989.8.sroa_idx, align 8
  %ss0.i1026 = insertvalue %ArchxStr poison, i64 %sso.i989.0.sso.i989.0.sso.i989.0.sso.0.sso.0.sso.0.sw0.i1024, 0
  %ss1.i1027 = insertvalue %ArchxStr %ss0.i1026, i64 %sso.i989.8.sso.i989.8.sso.i989.8.sso.8.sso.8.sso.8.sw1.i1025, 1
  br label %archx_str_from_slice.exit1029

build_long.i995:                                  ; preds = %chk_sso.i993
  %a1.i.i996 = add nuw nsw i64 %hi21.i, 13
  %aligned.i.i997 = and i64 %a1.i.i996, 4294967280
  %cur.i.i999 = load ptr, ptr %frame.region.82, align 8
  %end.i.i1000 = load ptr, ptr %.fca.1.gep, align 8
  %cur_i.i.i1001 = ptrtoint ptr %cur.i.i999 to i64
  %end_i.i.i1002 = ptrtoint ptr %end.i.i1000 to i64
  %rem.i.i1003 = sub i64 %end_i.i.i1002, %cur_i.i.i1001
  %fits.not.i.i1004 = icmp slt i64 %rem.i.i1003, %aligned.i.i997
  br i1 %fits.not.i.i1004, label %fallback.i.i1018, label %fast.i.i1005

fast.i.i1005:                                     ; preds = %build_long.i995
  %next.i.i1006 = getelementptr inbounds i8, ptr %cur.i.i999, i64 %aligned.i.i997
  store ptr %next.i.i1006, ptr %frame.region.82, align 8
  br label %archx_region_alloc.exit.i1007

fallback.i.i1018:                                 ; preds = %build_long.i995
  %res.i.i1019 = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %frame.region.82, i64 %aligned.i.i997)
  %.pre.i = ptrtoint ptr %res.i.i1019 to i64
  br label %archx_region_alloc.exit.i1007

archx_region_alloc.exit.i1007:                    ; preds = %fallback.i.i1018, %fast.i.i1005
  %rp_i.pre-phi.i = phi i64 [ %cur_i.i.i1001, %fast.i.i1005 ], [ %.pre.i, %fallback.i.i1018 ]
  %common.ret.op.i.i1008 = phi ptr [ %cur.i.i999, %fast.i.i1005 ], [ %res.i.i1019, %fallback.i.i1018 ]
  %rtagged.i1009 = or disjoint i64 %rp_i.pre-phi.i, 2
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %common.ret.op.i.i1008, ptr nonnull align 2 getelementptr inbounds ([31 x i8], ptr @.str.0, i64 0, i64 2), i64 %nlen.i, i1 false)
  %pref32.i1011 = load i32, ptr %common.ret.op.i.i1008, align 16
  %pref64.i1012 = zext i32 %pref32.i1011 to i64
  %pref_sh.i1013 = shl nuw i64 %pref64.i1012, 32
  %w0_out.i1014 = or disjoint i64 %pref_sh.i1013, %nlen.i
  %ls0.i1015 = insertvalue %ArchxStr poison, i64 %w0_out.i1014, 0
  %ls1.i1016 = insertvalue %ArchxStr %ls0.i1015, i64 %rtagged.i1009, 1
  br label %archx_str_from_slice.exit1029

archx_str_from_slice.exit1029:                    ; preds = %build.i671, %pack_sso.i1020, %archx_region_alloc.exit.i1007
  %common.ret.op.i1017 = phi %ArchxStr [ %ss1.i1027, %pack_sso.i1020 ], [ %ls1.i1016, %archx_region_alloc.exit.i1007 ], [ zeroinitializer, %build.i671 ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i989)
  br label %archx_str_strip_chars.exit

archx_str_strip_chars.exit:                       ; preds = %trim_r_ws.i, %archx_str_from_slice.exit1029
  %common.ret.op.i670 = phi %ArchxStr [ %common.ret.op.i1017, %archx_str_from_slice.exit1029 ], [ zeroinitializer, %trim_r_ws.i ]
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %tmp.i673)
  %w0.i674 = extractvalue %ArchxStr %common.ret.op.i670, 0
  %w1.i675 = extractvalue %ArchxStr %common.ret.op.i670, 1
  %slen.i = and i64 %w0.i674, 4294967295
  %short.i676 = icmp ult i64 %slen.i, 13
  br i1 %short.i676, label %scan_pre.i, label %scan_pre.thread.i

scan_pre.thread.i:                                ; preds = %archx_str_strip_chars.exit
  %raw.i677 = and i64 %w1.i675, -4
  %lp.i = inttoptr i64 %raw.i677 to ptr
  br label %chk_ws.lr.ph.lr.ph.i

scan_pre.i:                                       ; preds = %archx_str_strip_chars.exit
  %p4.i680 = lshr i64 %w0.i674, 32
  %p32.i = trunc i64 %p4.i680 to i32
  store i32 %p32.i, ptr %tmp.i673, align 4
  %t4.i681 = getelementptr inbounds i8, ptr %tmp.i673, i64 4
  store i64 %w1.i675, ptr %t4.i681, align 4
  %more1031.not.i = icmp eq i64 %slen.i, 0
  br i1 %more1031.not.i, label %archx_str_drop.exit81.thread, label %chk_ws.lr.ph.lr.ph.i

archx_str_drop.exit81.thread:                     ; preds = %scan_pre.i
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %tmp.i673)
  br label %idx.oob.28

chk_ws.lr.ph.lr.ph.i:                             ; preds = %scan_pre.i, %scan_pre.thread.i
  %data54.i = phi ptr [ %lp.i, %scan_pre.thread.i ], [ %tmp.i673, %scan_pre.i ]
  %sso.i.i.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i, i64 4
  %sso.i.i.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i, i64 8
  br label %chk_ws.lr.ph.i

chk_ws.lr.ph.i:                                   ; preds = %store_elem.i, %chk_ws.lr.ph.lr.ph.i
  %vcap.ph35.i = phi i64 [ 0, %chk_ws.lr.ph.lr.ph.i ], [ %vcap_next.i, %store_elem.i ]
  %vlen.ph34.i = phi i64 [ 0, %chk_ws.lr.ph.lr.ph.i ], [ %vlen_next.i, %store_elem.i ]
  %vptr.ph33.i = phi ptr [ null, %chk_ws.lr.ph.lr.ph.i ], [ %vptr_next.i, %store_elem.i ]
  %i.ph32.i = phi i64 [ 0, %chk_ws.lr.ph.lr.ph.i ], [ %j.lcssa.i, %store_elem.i ]
  br label %chk_ws.i

chk_ws.i:                                         ; preds = %ws_adv.i, %chk_ws.lr.ph.i
  %i11.i = phi i64 [ %i.ph32.i, %chk_ws.lr.ph.i ], [ %i_ws.i, %ws_adv.i ]
  %cp.i = getelementptr inbounds i8, ptr %data54.i, i64 %i11.i
  %c.i = load i8, ptr %cp.i, align 1
  switch i8 %c.i, label %tok_loop.preheader.i [
    i8 32, label %ws_adv.i
    i8 13, label %ws_adv.i
    i8 12, label %ws_adv.i
    i8 11, label %ws_adv.i
    i8 10, label %ws_adv.i
    i8 9, label %ws_adv.i
  ]

tok_loop.preheader.i:                             ; preds = %chk_ws.i
  %cp.i.le = getelementptr inbounds i8, ptr %data54.i, i64 %i11.i
  %jmore17.i = icmp ult i64 %i11.i, %slen.i
  br i1 %jmore17.i, label %tok_chk.i, label %emit_tok.i

ws_adv.i:                                         ; preds = %chk_ws.i, %chk_ws.i, %chk_ws.i, %chk_ws.i, %chk_ws.i, %chk_ws.i
  %i_ws.i = add nuw nsw i64 %i11.i, 1
  %more.i = icmp ult i64 %i_ws.i, %slen.i
  br i1 %more.i, label %chk_ws.i, label %archx_str_split_ws.exit

tok_chk.i:                                        ; preds = %tok_loop.preheader.i, %tok_adv.i
  %j18.i = phi i64 [ %jnext.i, %tok_adv.i ], [ %i11.i, %tok_loop.preheader.i ]
  %jp.i = getelementptr inbounds i8, ptr %data54.i, i64 %j18.i
  %jc.i = load i8, ptr %jp.i, align 1
  switch i8 %jc.i, label %tok_adv.i [
    i8 32, label %emit_tok.i
    i8 13, label %emit_tok.i
    i8 12, label %emit_tok.i
    i8 11, label %emit_tok.i
    i8 10, label %emit_tok.i
    i8 9, label %emit_tok.i
  ]

tok_adv.i:                                        ; preds = %tok_chk.i
  %jnext.i = add nuw nsw i64 %j18.i, 1
  %jmore.i = icmp ult i64 %jnext.i, %slen.i
  br i1 %jmore.i, label %tok_chk.i, label %emit_tok.i

emit_tok.i:                                       ; preds = %tok_adv.i, %tok_chk.i, %tok_chk.i, %tok_chk.i, %tok_chk.i, %tok_chk.i, %tok_chk.i, %tok_loop.preheader.i
  %j.lcssa.i = phi i64 [ %i11.i, %tok_loop.preheader.i ], [ %slen.i, %tok_adv.i ], [ %j18.i, %tok_chk.i ], [ %j18.i, %tok_chk.i ], [ %j18.i, %tok_chk.i ], [ %j18.i, %tok_chk.i ], [ %j18.i, %tok_chk.i ], [ %j18.i, %tok_chk.i ]
  %tlen.i = sub nuw nsw i64 %j.lcssa.i, %i11.i
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i)
  %z.i.i = icmp slt i64 %tlen.i, 1
  br i1 %z.i.i, label %archx_str_from_slice.exit.i, label %chk_big.i.i

chk_big.i.i:                                      ; preds = %emit_tok.i
  %big.i.i = icmp ugt i64 %tlen.i, 2147483647
  br i1 %big.i.i, label %oom.i.i, label %chk_sso.i.i

oom.i.i:                                          ; preds = %build_long.i.i, %chk_big.i.i
  call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i:                                      ; preds = %chk_big.i.i
  %short.i.i = icmp ult i64 %tlen.i, 13
  br i1 %short.i.i, label %pack_sso.i.i, label %build_long.i.i

pack_sso.i.i:                                     ; preds = %chk_sso.i.i
  %len32.i.i = trunc i64 %tlen.i to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i, i8 0, i64 16, i1 false)
  store i32 %len32.i.i, ptr %sso.i.i, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i.4.sroa_idx, ptr nonnull align 1 %cp.i.le, i64 %tlen.i, i1 false)
  %sso.i.i.0.sso.i.i.0.sso.i.i.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i = load i64, ptr %sso.i.i, align 8
  %sso.i.i.8.sso.i.i.8.sso.i.i.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i = load i64, ptr %sso.i.i.8.sroa_idx, align 8
  %ss0.i.i = insertvalue %ArchxStr poison, i64 %sso.i.i.0.sso.i.i.0.sso.i.i.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i, 0
  %ss1.i.i = insertvalue %ArchxStr %ss0.i.i, i64 %sso.i.i.8.sso.i.i.8.sso.i.i.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i, 1
  br label %archx_str_from_slice.exit.i

build_long.i.i:                                   ; preds = %chk_sso.i.i
  %hp.i.i = call noalias align 16 ptr @malloc(i64 %tlen.i)
  %hnull.i.i = icmp eq ptr %hp.i.i, null
  br i1 %hnull.i.i, label %oom.i.i, label %tag_heap.i.i

tag_heap.i.i:                                     ; preds = %build_long.i.i
  %hp_i.i.i = ptrtoint ptr %hp.i.i to i64
  %htagged.i.i = or disjoint i64 %hp_i.i.i, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i, ptr nonnull align 1 %cp.i.le, i64 %tlen.i, i1 false)
  %pref32.i.i = load i32, ptr %hp.i.i, align 16
  %pref64.i.i = zext i32 %pref32.i.i to i64
  %pref_sh.i.i = shl nuw i64 %pref64.i.i, 32
  %w0_out.i.i = or disjoint i64 %pref_sh.i.i, %tlen.i
  %ls0.i.i = insertvalue %ArchxStr poison, i64 %w0_out.i.i, 0
  %ls1.i.i = insertvalue %ArchxStr %ls0.i.i, i64 %htagged.i.i, 1
  br label %archx_str_from_slice.exit.i

archx_str_from_slice.exit.i:                      ; preds = %tag_heap.i.i, %pack_sso.i.i, %emit_tok.i
  %common.ret.op.i.i678 = phi %ArchxStr [ %ss1.i.i, %pack_sso.i.i ], [ %ls1.i.i, %tag_heap.i.i ], [ zeroinitializer, %emit_tok.i ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i)
  %full.not.i = icmp slt i64 %vlen.ph34.i, %vcap.ph35.i
  br i1 %full.not.i, label %store_elem.i, label %grow.i

grow.i:                                           ; preds = %archx_str_from_slice.exit.i
  %zc.i = icmp eq i64 %vcap.ph35.i, 0
  %dc.i = shl i64 %vcap.ph35.i, 1
  %ncap.i = select i1 %zc.i, i64 4, i64 %dc.i
  %bytes.i = shl i64 %ncap.i, 4
  %was_null.i = icmp eq ptr %vptr.ph33.i, null
  br i1 %was_null.i, label %gmalloc.i, label %grealloc.i

gmalloc.i:                                        ; preds = %grow.i
  %mp.i = call noalias align 16 ptr @malloc(i64 %bytes.i)
  %mn.i = icmp eq ptr %mp.i, null
  br i1 %mn.i, label %oom.i679, label %store_elem.i

grealloc.i:                                       ; preds = %grow.i
  %rp.i = call align 16 ptr @realloc(ptr nonnull %vptr.ph33.i, i64 %bytes.i)
  %rn.i = icmp eq ptr %rp.i, null
  br i1 %rn.i, label %oom.i679, label %store_elem.i

oom.i679:                                         ; preds = %grealloc.i, %gmalloc.i
  call fastcc void @archx_oom_fail()
  unreachable

store_elem.i:                                     ; preds = %grealloc.i, %gmalloc.i, %archx_str_from_slice.exit.i
  %vptr_next.i = phi ptr [ %vptr.ph33.i, %archx_str_from_slice.exit.i ], [ %mp.i, %gmalloc.i ], [ %rp.i, %grealloc.i ]
  %vcap_next.i = phi i64 [ %vcap.ph35.i, %archx_str_from_slice.exit.i ], [ %ncap.i, %gmalloc.i ], [ %ncap.i, %grealloc.i ]
  %ep.i = getelementptr inbounds %ArchxStr, ptr %vptr_next.i, i64 %vlen.ph34.i
  %elem.elt.i = extractvalue %ArchxStr %common.ret.op.i.i678, 0
  store i64 %elem.elt.i, ptr %ep.i, align 8
  %ep.repack1.i = getelementptr inbounds %ArchxStr, ptr %vptr_next.i, i64 %vlen.ph34.i, i32 1
  %elem.elt2.i = extractvalue %ArchxStr %common.ret.op.i.i678, 1
  store i64 %elem.elt2.i, ptr %ep.repack1.i, align 8
  %vlen_next.i = add nuw nsw i64 %vlen.ph34.i, 1
  %more10.i = icmp ult i64 %j.lcssa.i, %slen.i
  br i1 %more10.i, label %chk_ws.lr.ph.i, label %archx_str_split_ws.exit

archx_str_split_ws.exit:                          ; preds = %store_elem.i, %ws_adv.i
  %vptr.ph.lcssa9.i = phi ptr [ %vptr.ph33.i, %ws_adv.i ], [ %vptr_next.i, %store_elem.i ]
  %vlen.ph.lcssa7.i = phi i64 [ %vlen.ph34.i, %ws_adv.i ], [ %vlen_next.i, %store_elem.i ]
  %vcap.ph.lcssa5.i = phi i64 [ %vcap.ph35.i, %ws_adv.i ], [ %vcap_next.i, %store_elem.i ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %tmp.i673)
  %tag.i76 = and i64 %w1.i675, 1
  %owned.not.i77 = icmp eq i64 %tag.i76, 0
  %or.cond1194 = select i1 %short.i676, i1 true, i1 %owned.not.i77
  br i1 %or.cond1194, label %archx_str_drop.exit81, label %do_free.i78

do_free.i78:                                      ; preds = %archx_str_split_ws.exit
  %raw.i79 = and i64 %w1.i675, -2
  %ptr.i80 = inttoptr i64 %raw.i79 to ptr
  call void @free(ptr %ptr.i80)
  br label %archx_str_drop.exit81

archx_str_drop.exit81:                            ; preds = %archx_str_split_ws.exit, %do_free.i78
  %t90 = icmp eq i64 %vlen.ph.lcssa7.i, 0
  br i1 %t90, label %idx.oob.28, label %idx.ok.27

idx.oob.28:                                       ; preds = %archx_str_drop.exit81.thread, %archx_str_drop.exit81
  call fastcc void @archx_bounds_fail()
  unreachable

idx.ok.27:                                        ; preds = %archx_str_drop.exit81
  %t93.unpack = load i64, ptr %vptr.ph.lcssa9.i, align 8
  %t93.elt22 = getelementptr inbounds %ArchxStr, ptr %vptr.ph.lcssa9.i, i64 0, i32 1
  %t93.unpack23 = load i64, ptr %t93.elt22, align 8
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %tmp.i683)
  call void @llvm.lifetime.start.p0(i64 64, ptr nonnull %sbuf.i)
  %len.i684 = and i64 %t93.unpack, 4294967295
  %z.i = icmp eq i64 %len.i684, 0
  br i1 %z.i, label %archx_str_case.exit, label %mat.i

mat.i:                                            ; preds = %idx.ok.27
  %short.i685 = icmp ult i64 %len.i684, 13
  br i1 %short.i685, label %alloc_dst.thread.i, label %alloc_dst.i

alloc_dst.thread.i:                               ; preds = %mat.i
  %p4.i714 = lshr i64 %t93.unpack, 32
  %p4_32.i715 = trunc i64 %p4.i714 to i32
  store i32 %p4_32.i715, ptr %tmp.i683, align 4
  %t4.i716 = getelementptr inbounds i8, ptr %tmp.i683, i64 4
  store i64 %t93.unpack23, ptr %t4.i716, align 4
  br label %iter.check

alloc_dst.i:                                      ; preds = %mat.i
  %raw.i686 = and i64 %t93.unpack23, -4
  %lp.i687 = inttoptr i64 %raw.i686 to ptr
  %fits.i = icmp ugt i64 %len.i684, 64
  br i1 %fits.i, label %use_heap.i, label %iter.check

use_heap.i:                                       ; preds = %alloc_dst.i
  %hp.i712 = call noalias ptr @malloc(i64 %len.i684)
  %hn.i = icmp eq ptr %hp.i712, null
  br i1 %hn.i, label %oom.i713, label %iter.check

oom.i713:                                         ; preds = %use_heap.i
  call fastcc void @archx_oom_fail()
  unreachable

iter.check:                                       ; preds = %use_heap.i, %alloc_dst.i, %alloc_dst.thread.i
  %fits4.i = phi i1 [ true, %use_heap.i ], [ false, %alloc_dst.i ], [ false, %alloc_dst.thread.i ]
  %src3.i = phi ptr [ %lp.i687, %use_heap.i ], [ %lp.i687, %alloc_dst.i ], [ %tmp.i683, %alloc_dst.thread.i ]
  %dst.i688 = phi ptr [ %hp.i712, %use_heap.i ], [ %sbuf.i, %alloc_dst.i ], [ %sbuf.i, %alloc_dst.thread.i ]
  %min.iters.check = icmp ult i64 %len.i684, 8
  br i1 %min.iters.check, label %loop.i.preheader, label %vector.main.loop.iter.check

vector.main.loop.iter.check:                      ; preds = %iter.check
  %min.iters.check1363 = icmp ult i64 %len.i684, 32
  br i1 %min.iters.check1363, label %vec.epilog.ph, label %vector.ph

vector.ph:                                        ; preds = %vector.main.loop.iter.check
  %n.mod.vf = and i64 %t93.unpack, 31
  %n.vec = sub nsw i64 %len.i684, %n.mod.vf
  br label %vector.body

vector.body:                                      ; preds = %vector.body, %vector.ph
  %index = phi i64 [ 0, %vector.ph ], [ %index.next, %vector.body ]
  %2 = getelementptr inbounds i8, ptr %src3.i, i64 %index
  %3 = getelementptr inbounds i8, ptr %2, i64 16
  %wide.load = load <16 x i8>, ptr %2, align 1
  %wide.load1364 = load <16 x i8>, ptr %3, align 1
  %4 = add <16 x i8> %wide.load, <i8 -97, i8 -97, i8 -97, i8 -97, i8 -97, i8 -97, i8 -97, i8 -97, i8 -97, i8 -97, i8 -97, i8 -97, i8 -97, i8 -97, i8 -97, i8 -97>
  %5 = add <16 x i8> %wide.load1364, <i8 -97, i8 -97, i8 -97, i8 -97, i8 -97, i8 -97, i8 -97, i8 -97, i8 -97, i8 -97, i8 -97, i8 -97, i8 -97, i8 -97, i8 -97, i8 -97>
  %6 = icmp ult <16 x i8> %4, <i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26>
  %7 = icmp ult <16 x i8> %5, <i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26>
  %8 = add <16 x i8> %wide.load, <i8 -32, i8 -32, i8 -32, i8 -32, i8 -32, i8 -32, i8 -32, i8 -32, i8 -32, i8 -32, i8 -32, i8 -32, i8 -32, i8 -32, i8 -32, i8 -32>
  %9 = add <16 x i8> %wide.load1364, <i8 -32, i8 -32, i8 -32, i8 -32, i8 -32, i8 -32, i8 -32, i8 -32, i8 -32, i8 -32, i8 -32, i8 -32, i8 -32, i8 -32, i8 -32, i8 -32>
  %10 = select <16 x i1> %6, <16 x i8> %8, <16 x i8> %wide.load
  %11 = select <16 x i1> %7, <16 x i8> %9, <16 x i8> %wide.load1364
  %12 = getelementptr inbounds i8, ptr %dst.i688, i64 %index
  %13 = getelementptr inbounds i8, ptr %12, i64 16
  store <16 x i8> %10, ptr %12, align 1
  store <16 x i8> %11, ptr %13, align 1
  %index.next = add nuw i64 %index, 32
  %14 = icmp eq i64 %index.next, %n.vec
  br i1 %14, label %middle.block, label %vector.body, !llvm.loop !41

middle.block:                                     ; preds = %vector.body
  %cmp.n = icmp eq i64 %n.mod.vf, 0
  br i1 %cmp.n, label %finish.i, label %vec.epilog.iter.check

vec.epilog.iter.check:                            ; preds = %middle.block
  %min.epilog.iters.check = icmp ult i64 %n.mod.vf, 8
  br i1 %min.epilog.iters.check, label %loop.i.preheader, label %vec.epilog.ph

vec.epilog.ph:                                    ; preds = %vector.main.loop.iter.check, %vec.epilog.iter.check
  %vec.epilog.resume.val = phi i64 [ %n.vec, %vec.epilog.iter.check ], [ 0, %vector.main.loop.iter.check ]
  %n.mod.vf1365 = and i64 %t93.unpack, 7
  %n.vec1366 = sub nsw i64 %len.i684, %n.mod.vf1365
  br label %vec.epilog.vector.body

vec.epilog.vector.body:                           ; preds = %vec.epilog.vector.body, %vec.epilog.ph
  %index1368 = phi i64 [ %vec.epilog.resume.val, %vec.epilog.ph ], [ %index.next1370, %vec.epilog.vector.body ]
  %15 = getelementptr inbounds i8, ptr %src3.i, i64 %index1368
  %wide.load1369 = load <8 x i8>, ptr %15, align 1
  %16 = add <8 x i8> %wide.load1369, <i8 -97, i8 -97, i8 -97, i8 -97, i8 -97, i8 -97, i8 -97, i8 -97>
  %17 = icmp ult <8 x i8> %16, <i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26, i8 26>
  %18 = add <8 x i8> %wide.load1369, <i8 -32, i8 -32, i8 -32, i8 -32, i8 -32, i8 -32, i8 -32, i8 -32>
  %19 = select <8 x i1> %17, <8 x i8> %18, <8 x i8> %wide.load1369
  %20 = getelementptr inbounds i8, ptr %dst.i688, i64 %index1368
  store <8 x i8> %19, ptr %20, align 1
  %index.next1370 = add nuw i64 %index1368, 8
  %21 = icmp eq i64 %index.next1370, %n.vec1366
  br i1 %21, label %vec.epilog.middle.block, label %vec.epilog.vector.body, !llvm.loop !44

vec.epilog.middle.block:                          ; preds = %vec.epilog.vector.body
  %cmp.n1367 = icmp eq i64 %n.mod.vf1365, 0
  br i1 %cmp.n1367, label %finish.i, label %loop.i.preheader

loop.i.preheader:                                 ; preds = %iter.check, %vec.epilog.iter.check, %vec.epilog.middle.block
  %i.i.ph = phi i64 [ 0, %iter.check ], [ %n.vec, %vec.epilog.iter.check ], [ %n.vec1366, %vec.epilog.middle.block ]
  br label %loop.i

loop.i:                                           ; preds = %loop.i.preheader, %loop.i
  %i.i = phi i64 [ %inext.i, %loop.i ], [ %i.i.ph, %loop.i.preheader ]
  %sp.i = getelementptr inbounds i8, ptr %src3.i, i64 %i.i
  %c.i689 = load i8, ptr %sp.i, align 1
  %lo_s.i = add i8 %c.i689, -97
  %is_lo.i = icmp ult i8 %lo_s.i, 26
  %up_c.i = add i8 %c.i689, -32
  %c1.i = select i1 %is_lo.i, i8 %up_c.i, i8 %c.i689
  %dp.i = getelementptr inbounds i8, ptr %dst.i688, i64 %i.i
  store i8 %c1.i, ptr %dp.i, align 1
  %inext.i = add nuw nsw i64 %i.i, 1
  %exitcond.not.i690 = icmp eq i64 %inext.i, %len.i684
  br i1 %exitcond.not.i690, label %finish.i, label %loop.i, !llvm.loop !45

finish.i:                                         ; preds = %loop.i, %vec.epilog.middle.block, %middle.block
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i682)
  %big.i.i691 = icmp ugt i64 %len.i684, 2147483647
  br i1 %big.i.i691, label %oom.i.i707, label %chk_sso.i.i692

oom.i.i707:                                       ; preds = %build_long.i.i693, %finish.i
  call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i692:                                   ; preds = %finish.i
  br i1 %short.i685, label %pack_sso.i.i708, label %build_long.i.i693

pack_sso.i.i708:                                  ; preds = %chk_sso.i.i692
  %len32.i.i709 = trunc i64 %t93.unpack to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i682, i8 0, i64 16, i1 false)
  store i32 %len32.i.i709, ptr %sso.i.i682, align 8
  %sso.i.i682.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i682, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i682.4.sroa_idx, ptr nonnull align 1 %dst.i688, i64 %len.i684, i1 false)
  %sso.i.i682.0.sso.i.i682.0.sso.i.i682.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i710 = load i64, ptr %sso.i.i682, align 8
  %sso.i.i682.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i682, i64 8
  %sso.i.i682.8.sso.i.i682.8.sso.i.i682.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i711 = load i64, ptr %sso.i.i682.8.sroa_idx, align 8
  br label %archx_str_from_slice.exit.i703

build_long.i.i693:                                ; preds = %chk_sso.i.i692
  %hp.i.i694 = call noalias align 16 ptr @malloc(i64 %len.i684)
  %hnull.i.i695 = icmp eq ptr %hp.i.i694, null
  br i1 %hnull.i.i695, label %oom.i.i707, label %tag_heap.i.i696

tag_heap.i.i696:                                  ; preds = %build_long.i.i693
  %hp_i.i.i697 = ptrtoint ptr %hp.i.i694 to i64
  %htagged.i.i698 = or disjoint i64 %hp_i.i.i697, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i694, ptr nonnull align 1 %dst.i688, i64 %len.i684, i1 false)
  %pref32.i.i699 = load i32, ptr %hp.i.i694, align 16
  %pref64.i.i700 = zext i32 %pref32.i.i699 to i64
  %pref_sh.i.i701 = shl nuw i64 %pref64.i.i700, 32
  %w0_out.i.i702 = or disjoint i64 %pref_sh.i.i701, %len.i684
  br label %archx_str_from_slice.exit.i703

archx_str_from_slice.exit.i703:                   ; preds = %tag_heap.i.i696, %pack_sso.i.i708
  %sso.i.0.sso.0.sso.0.sso.0.sw0.i.pn.i = phi i64 [ %sso.i.i682.0.sso.i.i682.0.sso.i.i682.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i710, %pack_sso.i.i708 ], [ %w0_out.i.i702, %tag_heap.i.i696 ]
  %sso.i.8.sso.8.sso.8.sso.8.sw1.i.pn.i = phi i64 [ %sso.i.i682.8.sso.i.i682.8.sso.i.i682.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i711, %pack_sso.i.i708 ], [ %htagged.i.i698, %tag_heap.i.i696 ]
  %ss0.i.pn.i = insertvalue %ArchxStr undef, i64 %sso.i.0.sso.0.sso.0.sso.0.sw0.i.pn.i, 0
  %common.ret.op.i.i704 = insertvalue %ArchxStr %ss0.i.pn.i, i64 %sso.i.8.sso.8.sso.8.sso.8.sw1.i.pn.i, 1
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i682)
  br i1 %fits4.i, label %do_free.i706, label %archx_str_case.exit

do_free.i706:                                     ; preds = %archx_str_from_slice.exit.i703
  call void @free(ptr nonnull %dst.i688)
  br label %archx_str_case.exit

archx_str_case.exit:                              ; preds = %idx.ok.27, %archx_str_from_slice.exit.i703, %do_free.i706
  %common.ret.op.i705 = phi %ArchxStr [ zeroinitializer, %idx.ok.27 ], [ %common.ret.op.i.i704, %do_free.i706 ], [ %common.ret.op.i.i704, %archx_str_from_slice.exit.i703 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %tmp.i683)
  call void @llvm.lifetime.end.p0(i64 64, ptr nonnull %sbuf.i)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %tmp.i717)
  store i32 1685221239, ptr %tmp.i717, align 4
  %tmp4.i719 = getelementptr inbounds i8, ptr %tmp.i717, i64 4
  store i64 14963, ptr %tmp4.i719, align 4
  %nul.i722 = call ptr @memchr(ptr noundef nonnull dereferenceable(1) %tmp.i717, i32 0, i64 6)
  %has_nul.not.i723 = icmp eq ptr %nul.i722, null
  br i1 %has_nul.not.i723, label %fast_printf.i733, label %byte_loop.i724.preheader

byte_loop.i724.preheader:                         ; preds = %archx_str_case.exit
  %pc.i729 = call i32 @putchar(i32 119)
  %bp.i726.1 = getelementptr inbounds i8, ptr %tmp.i717, i64 1
  %ch8.i727.1 = load i8, ptr %bp.i726.1, align 1
  %ch32.i728.1 = zext i8 %ch8.i727.1 to i32
  %pc.i729.1 = call i32 @putchar(i32 %ch32.i728.1)
  %bp.i726.2 = getelementptr inbounds i8, ptr %tmp.i717, i64 2
  %ch8.i727.2 = load i8, ptr %bp.i726.2, align 2
  %ch32.i728.2 = zext i8 %ch8.i727.2 to i32
  %pc.i729.2 = call i32 @putchar(i32 %ch32.i728.2)
  %bp.i726.3 = getelementptr inbounds i8, ptr %tmp.i717, i64 3
  %ch8.i727.3 = load i8, ptr %bp.i726.3, align 1
  %ch32.i728.3 = zext i8 %ch8.i727.3 to i32
  %pc.i729.3 = call i32 @putchar(i32 %ch32.i728.3)
  %ch8.i727.4 = load i8, ptr %tmp4.i719, align 4
  %ch32.i728.4 = zext i8 %ch8.i727.4 to i32
  %pc.i729.4 = call i32 @putchar(i32 %ch32.i728.4)
  %bp.i726.5 = getelementptr inbounds i8, ptr %tmp.i717, i64 5
  %ch8.i727.5 = load i8, ptr %bp.i726.5, align 1
  %ch32.i728.5 = zext i8 %ch8.i727.5 to i32
  %pc.i729.5 = call i32 @putchar(i32 %ch32.i728.5)
  br label %archx_str_print.exit735

fast_printf.i733:                                 ; preds = %archx_str_case.exit
  %np.i734 = call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.pstr, i32 6, ptr nonnull %tmp.i717)
  br label %archx_str_print.exit735

archx_str_print.exit735:                          ; preds = %byte_loop.i724.preheader, %fast_printf.i733
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %tmp.i717)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %tmp.i736)
  store i32 2128928, ptr %tmp.i736, align 4
  %tmp4.i738 = getelementptr inbounds i8, ptr %tmp.i736, i64 4
  store i64 0, ptr %tmp4.i738, align 4
  %nul.i741 = call ptr @memchr(ptr noundef nonnull dereferenceable(1) %tmp.i736, i32 0, i64 3)
  %has_nul.not.i742 = icmp eq ptr %nul.i741, null
  br i1 %has_nul.not.i742, label %fast_printf.i752, label %byte_loop.i743.preheader

byte_loop.i743.preheader:                         ; preds = %archx_str_print.exit735
  %pc.i748 = call i32 @putchar(i32 32)
  %bp.i745.1 = getelementptr inbounds i8, ptr %tmp.i736, i64 1
  %ch8.i746.1 = load i8, ptr %bp.i745.1, align 1
  %ch32.i747.1 = zext i8 %ch8.i746.1 to i32
  %pc.i748.1 = call i32 @putchar(i32 %ch32.i747.1)
  %bp.i745.2 = getelementptr inbounds i8, ptr %tmp.i736, i64 2
  %ch8.i746.2 = load i8, ptr %bp.i745.2, align 2
  %ch32.i747.2 = zext i8 %ch8.i746.2 to i32
  %pc.i748.2 = call i32 @putchar(i32 %ch32.i747.2)
  br label %archx_str_print.exit754

fast_printf.i752:                                 ; preds = %archx_str_print.exit735
  %np.i753 = call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.pstr, i32 3, ptr nonnull %tmp.i736)
  br label %archx_str_print.exit754

archx_str_print.exit754:                          ; preds = %byte_loop.i743.preheader, %fast_printf.i752
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %tmp.i736)
  %t95 = call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.i64s, i64 %vlen.ph.lcssa7.i)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %tmp.i755)
  store i32 2128928, ptr %tmp.i755, align 4
  %tmp4.i757 = getelementptr inbounds i8, ptr %tmp.i755, i64 4
  store i64 0, ptr %tmp4.i757, align 4
  %nul.i760 = call ptr @memchr(ptr noundef nonnull dereferenceable(1) %tmp.i755, i32 0, i64 3)
  %has_nul.not.i761 = icmp eq ptr %nul.i760, null
  br i1 %has_nul.not.i761, label %fast_printf.i771, label %byte_loop.i762.preheader

byte_loop.i762.preheader:                         ; preds = %archx_str_print.exit754
  %pc.i767 = call i32 @putchar(i32 32)
  %bp.i764.1 = getelementptr inbounds i8, ptr %tmp.i755, i64 1
  %ch8.i765.1 = load i8, ptr %bp.i764.1, align 1
  %ch32.i766.1 = zext i8 %ch8.i765.1 to i32
  %pc.i767.1 = call i32 @putchar(i32 %ch32.i766.1)
  %bp.i764.2 = getelementptr inbounds i8, ptr %tmp.i755, i64 2
  %ch8.i765.2 = load i8, ptr %bp.i764.2, align 2
  %ch32.i766.2 = zext i8 %ch8.i765.2 to i32
  %pc.i767.2 = call i32 @putchar(i32 %ch32.i766.2)
  br label %archx_str_print.exit773

fast_printf.i771:                                 ; preds = %archx_str_print.exit754
  %np.i772 = call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.pstr, i32 3, ptr nonnull %tmp.i755)
  br label %archx_str_print.exit773

archx_str_print.exit773:                          ; preds = %byte_loop.i762.preheader, %fast_printf.i771
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %tmp.i755)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %tmp.i774)
  %w0.i775 = extractvalue %ArchxStr %common.ret.op.i705, 0
  %w1.i776 = extractvalue %ArchxStr %common.ret.op.i705, 1
  %len.i777 = and i64 %w0.i775, 4294967295
  %short.i778 = icmp ult i64 %len.i777, 13
  br i1 %short.i778, label %emit.i798, label %emit.thread.i779

emit.thread.i779:                                 ; preds = %archx_str_print.exit773
  %raw.i780 = and i64 %w1.i776, -4
  %lptr.i781 = inttoptr i64 %raw.i780 to ptr
  br label %chk_nul.i782

emit.i798:                                        ; preds = %archx_str_print.exit773
  %p4.i799 = lshr i64 %w0.i775, 32
  %p4_32.i800 = trunc i64 %p4.i799 to i32
  store i32 %p4_32.i800, ptr %tmp.i774, align 4
  %tmp4.i801 = getelementptr inbounds i8, ptr %tmp.i774, i64 4
  store i64 %w1.i776, ptr %tmp4.i801, align 4
  %pos.not.i802 = icmp eq i64 %len.i777, 0
  br i1 %pos.not.i802, label %archx_str_print.exit803.thread, label %chk_nul.i782

archx_str_print.exit803.thread:                   ; preds = %emit.i798
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %tmp.i774)
  %t961182 = call i32 @putchar(i32 10)
  br label %archx_str_drop.exit92

chk_nul.i782:                                     ; preds = %emit.i798, %emit.thread.i779
  %data3.i783 = phi ptr [ %lptr.i781, %emit.thread.i779 ], [ %tmp.i774, %emit.i798 ]
  %nul.i784 = call ptr @memchr(ptr nonnull %data3.i783, i32 0, i64 %len.i777)
  %has_nul.not.i785 = icmp eq ptr %nul.i784, null
  br i1 %has_nul.not.i785, label %fast_printf.i795, label %byte_loop.i786

fast_printf.i795:                                 ; preds = %chk_nul.i782
  %len32.i796 = trunc i64 %w0.i775 to i32
  %np.i797 = call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.pstr, i32 %len32.i796, ptr nonnull %data3.i783)
  br label %archx_str_print.exit803

byte_loop.i786:                                   ; preds = %chk_nul.i782, %byte_loop.i786
  %bi.i787 = phi i64 [ %bnext.i792, %byte_loop.i786 ], [ 0, %chk_nul.i782 ]
  %bp.i788 = getelementptr inbounds i8, ptr %data3.i783, i64 %bi.i787
  %ch8.i789 = load i8, ptr %bp.i788, align 1
  %ch32.i790 = zext i8 %ch8.i789 to i32
  %pc.i791 = call i32 @putchar(i32 %ch32.i790)
  %bnext.i792 = add nuw nsw i64 %bi.i787, 1
  %exitcond.not.i793 = icmp eq i64 %bnext.i792, %len.i777
  br i1 %exitcond.not.i793, label %archx_str_print.exit803, label %byte_loop.i786

archx_str_print.exit803:                          ; preds = %byte_loop.i786, %fast_printf.i795
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %tmp.i774)
  %t96 = call i32 @putchar(i32 10)
  %tag.i87 = and i64 %w1.i776, 1
  %owned.not.i88 = icmp eq i64 %tag.i87, 0
  %or.cond1195 = select i1 %short.i778, i1 true, i1 %owned.not.i88
  br i1 %or.cond1195, label %archx_str_drop.exit92, label %do_free.i89

do_free.i89:                                      ; preds = %archx_str_print.exit803
  %raw.i90 = and i64 %w1.i776, -2
  %ptr.i91 = inttoptr i64 %raw.i90 to ptr
  call void @free(ptr %ptr.i91)
  br label %archx_str_drop.exit92

archx_str_drop.exit92:                            ; preds = %archx_str_print.exit803.thread, %archx_str_print.exit803, %do_free.i89
  %cur.i = load ptr, ptr %func.region, align 8
  %end.i26 = load ptr, ptr %.fca.1.gep19, align 8
  %cur_i.i = ptrtoint ptr %cur.i to i64
  %end_i.i = ptrtoint ptr %end.i26 to i64
  %rem.i = sub i64 %end_i.i, %cur_i.i
  %fits.not.i = icmp slt i64 %rem.i, 8000
  br i1 %fits.not.i, label %fallback.i, label %fast.i

fast.i:                                           ; preds = %archx_str_drop.exit92
  %next.i = getelementptr inbounds i8, ptr %cur.i, i64 8000
  store ptr %next.i, ptr %func.region, align 8
  br label %archx_region_alloc.exit

fallback.i:                                       ; preds = %archx_str_drop.exit92
  %res.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %func.region, i64 8000)
  br label %archx_region_alloc.exit

archx_region_alloc.exit:                          ; preds = %fast.i, %fallback.i
  %common.ret.op.i = phi ptr [ %cur.i, %fast.i ], [ %res.i, %fallback.i ]
  %t114.1 = getelementptr inbounds i64, ptr %common.ret.op.i, i64 100
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(8000) %common.ret.op.i, i8 0, i64 8000, i1 false)
  store i64 10, ptr %t114.1, align 8
  %t114.2 = getelementptr inbounds i64, ptr %common.ret.op.i, i64 200
  store i64 20, ptr %t114.2, align 8
  %t114.3 = getelementptr inbounds i64, ptr %common.ret.op.i, i64 300
  store i64 30, ptr %t114.3, align 8
  %t114.4 = getelementptr inbounds i64, ptr %common.ret.op.i, i64 400
  store i64 40, ptr %t114.4, align 8
  %t114.5 = getelementptr inbounds i64, ptr %common.ret.op.i, i64 500
  store i64 50, ptr %t114.5, align 8
  %t114.6 = getelementptr inbounds i64, ptr %common.ret.op.i, i64 600
  store i64 60, ptr %t114.6, align 8
  %t114.7 = getelementptr inbounds i64, ptr %common.ret.op.i, i64 700
  store i64 70, ptr %t114.7, align 8
  %t114.8 = getelementptr inbounds i64, ptr %common.ret.op.i, i64 800
  store i64 80, ptr %t114.8, align 8
  %t114.9 = getelementptr inbounds i64, ptr %common.ret.op.i, i64 900
  store i64 90, ptr %t114.9, align 8
  %t5.i806 = fdiv double %t7.i, 5.000000e+00
  call void @llvm.lifetime.start.p0(i64 64, ptr nonnull %buf.i807)
  %len.i808 = call fastcc i64 @archx_fmt_float_buf(double %t5.i806, ptr nonnull %buf.i807)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i1030)
  %z.i1031 = icmp slt i64 %len.i808, 1
  br i1 %z.i1031, label %archx_str_from_slice.exit1072, label %chk_big.i1032

chk_big.i1032:                                    ; preds = %archx_region_alloc.exit
  %big.i1033 = icmp ugt i64 %len.i808, 2147483647
  br i1 %big.i1033, label %oom.i1071, label %chk_sso.i1034

oom.i1071:                                        ; preds = %chk_big.i1032
  call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i1034:                                    ; preds = %chk_big.i1032
  %short.i1035 = icmp ult i64 %len.i808, 13
  br i1 %short.i1035, label %pack_sso.i1063, label %build_long.i1036

pack_sso.i1063:                                   ; preds = %chk_sso.i1034
  %len32.i1065 = trunc i64 %len.i808 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i1030, i8 0, i64 16, i1 false)
  store i32 %len32.i1065, ptr %sso.i1030, align 8
  %sso.i1030.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i1030, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i1030.4.sroa_idx, ptr nonnull align 8 %buf.i807, i64 %len.i808, i1 false)
  %sso.i1030.0.sso.i1030.0.sso.i1030.0.sso.0.sso.0.sso.0.sw0.i1067 = load i64, ptr %sso.i1030, align 8
  %sso.i1030.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i1030, i64 8
  %sso.i1030.8.sso.i1030.8.sso.i1030.8.sso.8.sso.8.sso.8.sw1.i1068 = load i64, ptr %sso.i1030.8.sroa_idx, align 8
  %ss0.i1069 = insertvalue %ArchxStr poison, i64 %sso.i1030.0.sso.i1030.0.sso.i1030.0.sso.0.sso.0.sso.0.sw0.i1067, 0
  %ss1.i1070 = insertvalue %ArchxStr %ss0.i1069, i64 %sso.i1030.8.sso.i1030.8.sso.i1030.8.sso.8.sso.8.sso.8.sw1.i1068, 1
  br label %archx_str_from_slice.exit1072

build_long.i1036:                                 ; preds = %chk_sso.i1034
  %a1.i.i1037 = add nuw nsw i64 %len.i808, 15
  %aligned.i.i1038 = and i64 %a1.i.i1037, 4294967280
  %cur.i.i1040 = load ptr, ptr %func.region, align 8
  %end.i.i1041 = load ptr, ptr %.fca.1.gep19, align 8
  %cur_i.i.i1042 = ptrtoint ptr %cur.i.i1040 to i64
  %end_i.i.i1043 = ptrtoint ptr %end.i.i1041 to i64
  %rem.i.i1044 = sub i64 %end_i.i.i1043, %cur_i.i.i1042
  %fits.not.i.i1045 = icmp slt i64 %rem.i.i1044, %aligned.i.i1038
  br i1 %fits.not.i.i1045, label %fallback.i.i1060, label %fast.i.i1046

fast.i.i1046:                                     ; preds = %build_long.i1036
  %next.i.i1047 = getelementptr inbounds i8, ptr %cur.i.i1040, i64 %aligned.i.i1038
  store ptr %next.i.i1047, ptr %func.region, align 8
  br label %archx_region_alloc.exit.i1048

fallback.i.i1060:                                 ; preds = %build_long.i1036
  %res.i.i1061 = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %func.region, i64 %aligned.i.i1038)
  %.pre.i1062 = ptrtoint ptr %res.i.i1061 to i64
  br label %archx_region_alloc.exit.i1048

archx_region_alloc.exit.i1048:                    ; preds = %fallback.i.i1060, %fast.i.i1046
  %rp_i.pre-phi.i1049 = phi i64 [ %cur_i.i.i1042, %fast.i.i1046 ], [ %.pre.i1062, %fallback.i.i1060 ]
  %common.ret.op.i.i1050 = phi ptr [ %cur.i.i1040, %fast.i.i1046 ], [ %res.i.i1061, %fallback.i.i1060 ]
  %rtagged.i1051 = or disjoint i64 %rp_i.pre-phi.i1049, 2
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %common.ret.op.i.i1050, ptr nonnull align 8 %buf.i807, i64 %len.i808, i1 false)
  %pref32.i1053 = load i32, ptr %common.ret.op.i.i1050, align 16
  %pref64.i1054 = zext i32 %pref32.i1053 to i64
  %pref_sh.i1055 = shl nuw i64 %pref64.i1054, 32
  %w0_out.i1056 = or disjoint i64 %pref_sh.i1055, %len.i808
  %ls0.i1057 = insertvalue %ArchxStr poison, i64 %w0_out.i1056, 0
  %ls1.i1058 = insertvalue %ArchxStr %ls0.i1057, i64 %rtagged.i1051, 1
  br label %archx_str_from_slice.exit1072

archx_str_from_slice.exit1072:                    ; preds = %archx_region_alloc.exit, %pack_sso.i1063, %archx_region_alloc.exit.i1048
  %common.ret.op.i1059 = phi %ArchxStr [ %ss1.i1070, %pack_sso.i1063 ], [ %ls1.i1058, %archx_region_alloc.exit.i1048 ], [ zeroinitializer, %archx_region_alloc.exit ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i1030)
  call void @llvm.lifetime.end.p0(i64 64, ptr nonnull %buf.i807)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i287)
  %bw0.i289 = extractvalue %ArchxStr %common.ret.op.i1059, 0
  %bw1.i290 = extractvalue %ArchxStr %common.ret.op.i1059, 1
  %blen.i291 = and i64 %bw0.i289, 4294967295
  %bz.i293 = icmp eq i64 %blen.i291, 0
  br i1 %bz.i293, label %archx_str_concat.exit334, label %calc_tot.i294

calc_tot.i294:                                    ; preds = %archx_str_from_slice.exit1072
  %tot.i295 = add nuw nsw i64 %blen.i291, 5
  %too_big.i296 = icmp ugt i64 %blen.i291, 2147483642
  br i1 %too_big.i296, label %oom.i331, label %mat_a.i297

oom.i331:                                         ; preds = %calc_tot.i294
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i297:                                       ; preds = %calc_tot.i294
  %bshort.i302 = icmp ult i64 %blen.i291, 13
  br i1 %bshort.i302, label %build.i306, label %build.i306.thread

build.i306.thread:                                ; preds = %mat_a.i297
  %braw.i304 = and i64 %bw1.i290, -4
  %blptr.i305 = inttoptr i64 %braw.i304 to ptr
  br label %build_long.i309

build.i306:                                       ; preds = %mat_a.i297
  %bp4.i328 = lshr i64 %bw0.i289, 32
  %bp4_32.i329 = trunc i64 %bp4.i328 to i32
  store i32 %bp4_32.i329, ptr %btmp.i287, align 4
  %btmp4.i330 = getelementptr inbounds i8, ptr %btmp.i287, i64 4
  store i64 %bw1.i290, ptr %btmp4.i330, align 4
  %fits_sso.i308 = icmp ult i64 %blen.i291, 8
  br i1 %fits_sso.i308, label %build_sso.i318, label %build_long.i309

build_sso.i318:                                   ; preds = %build.i306
  store i56 0, ptr %out_sso.i288.sroa.6.sroa.5.sroa.0, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 8 %out_sso.i288.sroa.6.sroa.5.sroa.0, ptr nonnull align 4 %btmp.i287, i64 %blen.i291, i1 false)
  %out_sso.i288.sroa.0.sroa.0.0.insert.insert = or disjoint i64 %tot.i295, 7953749935738847232
  %out_sso.i288.sroa.6.sroa.5.sroa.0.0.out_sso.i288.sroa.6.sroa.5.sroa.0.0.out_sso.i288.sroa.6.sroa.5.sroa.0.0.out_sso.i288.sroa.6.sroa.5.sroa.0.0.out_sso.i288.sroa.6.sroa.5.0.out_sso.i288.sroa.6.8.rw1.i324 = load i56, ptr %out_sso.i288.sroa.6.sroa.5.sroa.0, align 8
  %out_sso.i288.sroa.6.sroa.5.0.insert.ext = zext i56 %out_sso.i288.sroa.6.sroa.5.sroa.0.0.out_sso.i288.sroa.6.sroa.5.sroa.0.0.out_sso.i288.sroa.6.sroa.5.sroa.0.0.out_sso.i288.sroa.6.sroa.5.sroa.0.0.out_sso.i288.sroa.6.sroa.5.0.out_sso.i288.sroa.6.8.rw1.i324 to i64
  %out_sso.i288.sroa.6.sroa.5.0.insert.shift = shl nuw i64 %out_sso.i288.sroa.6.sroa.5.0.insert.ext, 8
  %out_sso.i288.sroa.6.sroa.0.0.insert.insert = or disjoint i64 %out_sso.i288.sroa.6.sroa.5.0.insert.shift, 61
  %rs0.i325 = insertvalue %ArchxStr poison, i64 %out_sso.i288.sroa.0.sroa.0.0.insert.insert, 0
  %rs1.i326 = insertvalue %ArchxStr %rs0.i325, i64 %out_sso.i288.sroa.6.sroa.0.0.insert.insert, 1
  br label %archx_str_concat.exit334

build_long.i309:                                  ; preds = %build.i306.thread, %build.i306
  %bptr.i3071322 = phi ptr [ %blptr.i305, %build.i306.thread ], [ %btmp.i287, %build.i306 ]
  %a1.i.i = add i64 %bw0.i289, 20
  %aligned.i.i = and i64 %a1.i.i, 4294967280
  %cur.i.i = load ptr, ptr %func.region, align 8
  %end.i.i = load ptr, ptr %.fca.1.gep19, align 8
  %cur_i.i.i = ptrtoint ptr %cur.i.i to i64
  %end_i.i.i = ptrtoint ptr %end.i.i to i64
  %rem.i.i = sub i64 %end_i.i.i, %cur_i.i.i
  %fits.not.i.i = icmp slt i64 %rem.i.i, %aligned.i.i
  br i1 %fits.not.i.i, label %fallback.i.i, label %fast.i.i

fast.i.i:                                         ; preds = %build_long.i309
  %next.i.i = getelementptr inbounds i8, ptr %cur.i.i, i64 %aligned.i.i
  store ptr %next.i.i, ptr %func.region, align 8
  br label %archx_region_alloc.exit.i

fallback.i.i:                                     ; preds = %build_long.i309
  %res.i.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %func.region, i64 %aligned.i.i)
  %.pre1316 = ptrtoint ptr %res.i.i to i64
  br label %archx_region_alloc.exit.i

archx_region_alloc.exit.i:                        ; preds = %fallback.i.i, %fast.i.i
  %rp_i.i.pre-phi = phi i64 [ %.pre1316, %fallback.i.i ], [ %cur_i.i.i, %fast.i.i ]
  %common.ret.op.i.i = phi ptr [ %res.i.i, %fallback.i.i ], [ %cur.i.i, %fast.i.i ]
  %rtagged.i = or disjoint i64 %rp_i.i.pre-phi, 2
  store i32 1851876717, ptr %common.ret.op.i.i, align 16
  %atmp.i286.sroa.5.0.common.ret.op.i.i.sroa_idx = getelementptr inbounds i8, ptr %common.ret.op.i.i, i64 4
  store i8 61, ptr %atmp.i286.sroa.5.0.common.ret.op.i.i.sroa_idx, align 4
  %dst_b.i310 = getelementptr inbounds i8, ptr %common.ret.op.i.i, i64 5
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst_b.i310, ptr nonnull align 1 %bptr.i3071322, i64 %blen.i291, i1 false)
  %w0_out.i314 = or disjoint i64 %tot.i295, 7953749935738847232
  %ls0.i315 = insertvalue %ArchxStr poison, i64 %w0_out.i314, 0
  %ls1.i316 = insertvalue %ArchxStr %ls0.i315, i64 %rtagged.i, 1
  br label %archx_str_concat.exit334

archx_str_concat.exit334:                         ; preds = %archx_str_from_slice.exit1072, %build_sso.i318, %archx_region_alloc.exit.i
  %common.ret.op.i317 = phi %ArchxStr [ %rs1.i326, %build_sso.i318 ], [ %ls1.i316, %archx_region_alloc.exit.i ], [ { i64 7953749935738847237, i64 61 }, %archx_str_from_slice.exit1072 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i287)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i335)
  %aw0.i338 = extractvalue %ArchxStr %common.ret.op.i317, 0
  %aw1.i339 = extractvalue %ArchxStr %common.ret.op.i317, 1
  %alen.i340 = and i64 %aw0.i338, 4294967295
  %az.i341 = icmp eq i64 %alen.i340, 0
  br i1 %az.i341, label %archx_str_concat.exit400, label %chk_bz.i342

chk_bz.i342:                                      ; preds = %archx_str_concat.exit334
  %tot.i344 = add nuw nsw i64 %alen.i340, 12
  %too_big.i345 = icmp ugt i64 %alen.i340, 2147483635
  br i1 %too_big.i345, label %oom.i397, label %mat_a.i346

oom.i397:                                         ; preds = %chk_bz.i342
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i346:                                       ; preds = %chk_bz.i342
  %ashort.i347 = icmp ult i64 %alen.i340, 13
  br i1 %ashort.i347, label %mat_a_short.i393, label %mat_a_long.i348

mat_a_short.i393:                                 ; preds = %mat_a.i346
  %ap4.i394 = lshr i64 %aw0.i338, 32
  %ap4_32.i395 = trunc i64 %ap4.i394 to i32
  store i32 %ap4_32.i395, ptr %atmp.i335, align 4
  %atmp4.i396 = getelementptr inbounds i8, ptr %atmp.i335, i64 4
  store i64 %aw1.i339, ptr %atmp4.i396, align 4
  br label %build_long.i358

mat_a_long.i348:                                  ; preds = %mat_a.i346
  %araw.i349 = and i64 %aw1.i339, -4
  %alptr.i350 = inttoptr i64 %araw.i349 to ptr
  br label %build_long.i358

build_long.i358:                                  ; preds = %mat_a_short.i393, %mat_a_long.i348
  %aptr.i352 = phi ptr [ %atmp.i335, %mat_a_short.i393 ], [ %alptr.i350, %mat_a_long.i348 ]
  %a1.i.i359 = add i64 %aw0.i338, 27
  %aligned.i.i360 = and i64 %a1.i.i359, 4294967280
  %cur.i.i362 = load ptr, ptr %func.region, align 8
  %end.i.i363 = load ptr, ptr %.fca.1.gep19, align 8
  %cur_i.i.i364 = ptrtoint ptr %cur.i.i362 to i64
  %end_i.i.i365 = ptrtoint ptr %end.i.i363 to i64
  %rem.i.i366 = sub i64 %end_i.i.i365, %cur_i.i.i364
  %fits.not.i.i367 = icmp slt i64 %rem.i.i366, %aligned.i.i360
  br i1 %fits.not.i.i367, label %fallback.i.i382, label %fast.i.i368

fast.i.i368:                                      ; preds = %build_long.i358
  %next.i.i369 = getelementptr inbounds i8, ptr %cur.i.i362, i64 %aligned.i.i360
  store ptr %next.i.i369, ptr %func.region, align 8
  br label %archx_region_alloc.exit.i370

fallback.i.i382:                                  ; preds = %build_long.i358
  %res.i.i383 = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %func.region, i64 %aligned.i.i360)
  %.pre1315 = ptrtoint ptr %res.i.i383 to i64
  br label %archx_region_alloc.exit.i370

archx_region_alloc.exit.i370:                     ; preds = %fallback.i.i382, %fast.i.i368
  %rp_i.i372.pre-phi = phi i64 [ %.pre1315, %fallback.i.i382 ], [ %cur_i.i.i364, %fast.i.i368 ]
  %common.ret.op.i.i371 = phi ptr [ %res.i.i383, %fallback.i.i382 ], [ %cur.i.i362, %fast.i.i368 ]
  %rtagged.i373 = or disjoint i64 %rp_i.i372.pre-phi, 2
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %common.ret.op.i.i371, ptr nonnull align 1 %aptr.i352, i64 %alen.i340, i1 false)
  %dst_b.i374 = getelementptr inbounds i8, ptr %common.ret.op.i.i371, i64 %alen.i340
  store i32 1868767276, ptr %dst_b.i374, align 1
  %btmp.i336.sroa.5.0.dst_b.i374.sroa_idx = getelementptr inbounds i8, ptr %dst_b.i374, i64 4
  store i64 4426606804062203509, ptr %btmp.i336.sroa.5.0.dst_b.i374.sroa_idx, align 1
  %pref32.i375 = load i32, ptr %common.ret.op.i.i371, align 16
  %pref64.i376 = zext i32 %pref32.i375 to i64
  %pref_sh.i377 = shl nuw i64 %pref64.i376, 32
  %w0_out.i378 = or disjoint i64 %pref_sh.i377, %tot.i344
  %ls0.i379 = insertvalue %ArchxStr poison, i64 %w0_out.i378, 0
  %ls1.i380 = insertvalue %ArchxStr %ls0.i379, i64 %rtagged.i373, 1
  br label %archx_str_concat.exit400

archx_str_concat.exit400:                         ; preds = %archx_str_concat.exit334, %archx_region_alloc.exit.i370
  %common.ret.op.i381 = phi %ArchxStr [ %ls1.i380, %archx_region_alloc.exit.i370 ], [ { i64 8026294334255005708, i64 4426606804062203509 }, %archx_str_concat.exit334 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i335)
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i812)
  %n32.i813 = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i812, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 30)
  %len.i814 = sext i32 %n32.i813 to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i1073)
  %z.i1074 = icmp slt i32 %n32.i813, 1
  br i1 %z.i1074, label %archx_str_from_slice.exit1114, label %chk_sso.i1077

chk_sso.i1077:                                    ; preds = %archx_str_concat.exit400
  %short.i1078 = icmp ult i32 %n32.i813, 13
  br i1 %short.i1078, label %pack_sso.i1106, label %build_long.i1079

pack_sso.i1106:                                   ; preds = %chk_sso.i1077
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i1073, i8 0, i64 16, i1 false)
  store i32 %n32.i813, ptr %sso.i1073, align 8
  %sso.i1073.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i1073, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i1073.4.sroa_idx, ptr nonnull align 8 %buf.i812, i64 %len.i814, i1 false)
  %sso.i1073.0.sso.i1073.0.sso.i1073.0.sso.0.sso.0.sso.0.sw0.i1109 = load i64, ptr %sso.i1073, align 8
  %sso.i1073.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i1073, i64 8
  %sso.i1073.8.sso.i1073.8.sso.i1073.8.sso.8.sso.8.sso.8.sw1.i1110 = load i64, ptr %sso.i1073.8.sroa_idx, align 8
  %ss0.i1111 = insertvalue %ArchxStr poison, i64 %sso.i1073.0.sso.i1073.0.sso.i1073.0.sso.0.sso.0.sso.0.sw0.i1109, 0
  %ss1.i1112 = insertvalue %ArchxStr %ss0.i1111, i64 %sso.i1073.8.sso.i1073.8.sso.i1073.8.sso.8.sso.8.sso.8.sw1.i1110, 1
  br label %archx_str_from_slice.exit1114

build_long.i1079:                                 ; preds = %chk_sso.i1077
  %a1.i.i1080 = add nuw nsw i64 %len.i814, 15
  %aligned.i.i1081 = and i64 %a1.i.i1080, 4294967280
  %cur.i.i1083 = load ptr, ptr %func.region, align 8
  %end.i.i1084 = load ptr, ptr %.fca.1.gep19, align 8
  %cur_i.i.i1085 = ptrtoint ptr %cur.i.i1083 to i64
  %end_i.i.i1086 = ptrtoint ptr %end.i.i1084 to i64
  %rem.i.i1087 = sub i64 %end_i.i.i1086, %cur_i.i.i1085
  %fits.not.i.i1088 = icmp slt i64 %rem.i.i1087, %aligned.i.i1081
  br i1 %fits.not.i.i1088, label %fallback.i.i1103, label %fast.i.i1089

fast.i.i1089:                                     ; preds = %build_long.i1079
  %next.i.i1090 = getelementptr inbounds i8, ptr %cur.i.i1083, i64 %aligned.i.i1081
  store ptr %next.i.i1090, ptr %func.region, align 8
  br label %archx_region_alloc.exit.i1091

fallback.i.i1103:                                 ; preds = %build_long.i1079
  %res.i.i1104 = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %func.region, i64 %aligned.i.i1081)
  %.pre.i1105 = ptrtoint ptr %res.i.i1104 to i64
  br label %archx_region_alloc.exit.i1091

archx_region_alloc.exit.i1091:                    ; preds = %fallback.i.i1103, %fast.i.i1089
  %rp_i.pre-phi.i1092 = phi i64 [ %cur_i.i.i1085, %fast.i.i1089 ], [ %.pre.i1105, %fallback.i.i1103 ]
  %common.ret.op.i.i1093 = phi ptr [ %cur.i.i1083, %fast.i.i1089 ], [ %res.i.i1104, %fallback.i.i1103 ]
  %rtagged.i1094 = or disjoint i64 %rp_i.pre-phi.i1092, 2
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %common.ret.op.i.i1093, ptr nonnull align 8 %buf.i812, i64 %len.i814, i1 false)
  %pref32.i1096 = load i32, ptr %common.ret.op.i.i1093, align 16
  %pref64.i1097 = zext i32 %pref32.i1096 to i64
  %pref_sh.i1098 = shl nuw i64 %pref64.i1097, 32
  %w0_out.i1099 = or disjoint i64 %pref_sh.i1098, %len.i814
  %ls0.i1100 = insertvalue %ArchxStr poison, i64 %w0_out.i1099, 0
  %ls1.i1101 = insertvalue %ArchxStr %ls0.i1100, i64 %rtagged.i1094, 1
  br label %archx_str_from_slice.exit1114

archx_str_from_slice.exit1114:                    ; preds = %archx_str_concat.exit400, %pack_sso.i1106, %archx_region_alloc.exit.i1091
  %common.ret.op.i1102 = phi %ArchxStr [ %ss1.i1112, %pack_sso.i1106 ], [ %ls1.i1101, %archx_region_alloc.exit.i1091 ], [ zeroinitializer, %archx_str_concat.exit400 ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i1073)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %buf.i812)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i401)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i402)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i403)
  %aw0.i404 = extractvalue %ArchxStr %common.ret.op.i381, 0
  %aw1.i405 = extractvalue %ArchxStr %common.ret.op.i381, 1
  %bw0.i406 = extractvalue %ArchxStr %common.ret.op.i1102, 0
  %bw1.i407 = extractvalue %ArchxStr %common.ret.op.i1102, 1
  %alen.i408 = and i64 %aw0.i404, 4294967295
  %blen.i409 = and i64 %bw0.i406, 4294967295
  %az.i410 = icmp eq i64 %alen.i408, 0
  br i1 %az.i410, label %ret_b.i478, label %chk_bz.i411

ret_b.i478:                                       ; preds = %archx_str_from_slice.exit1114
  %bw1_tag.i479 = and i64 %bw1.i407, 1
  %b_owned.i480 = icmp eq i64 %bw1_tag.i479, 0
  %long.i818 = icmp ult i64 %blen.i409, 13
  %or.cond1196.not1213 = select i1 %b_owned.i480, i1 true, i1 %long.i818
  %tag.i822 = and i64 %bw1.i407, 3
  %owned.not.i823 = icmp eq i64 %tag.i822, 0
  %or.cond1197 = select i1 %or.cond1196.not1213, i1 true, i1 %owned.not.i823
  br i1 %or.cond1197, label %archx_str_concat.exit482, label %dup_heap.i824

dup_heap.i824:                                    ; preds = %ret_b.i478
  %dst.i825 = call noalias align 16 ptr @malloc(i64 %blen.i409)
  %isnull.i826 = icmp eq ptr %dst.i825, null
  br i1 %isnull.i826, label %oom.i833, label %copy.i827

oom.i833:                                         ; preds = %dup_heap.i824
  call fastcc void @archx_oom_fail()
  unreachable

copy.i827:                                        ; preds = %dup_heap.i824
  %src_i.i828 = and i64 %bw1.i407, -4
  %src.i829 = inttoptr i64 %src_i.i828 to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i825, ptr nonnull align 4 %src.i829, i64 %blen.i409, i1 false)
  %dst_i.i830 = ptrtoint ptr %dst.i825 to i64
  %tagged.i831 = or disjoint i64 %dst_i.i830, 1
  %out.i832 = insertvalue %ArchxStr %common.ret.op.i1102, i64 %tagged.i831, 1
  br label %archx_str_concat.exit482

chk_bz.i411:                                      ; preds = %archx_str_from_slice.exit1114
  %bz.i412 = icmp eq i64 %blen.i409, 0
  br i1 %bz.i412, label %ret_a.i474, label %calc_tot.i413

ret_a.i474:                                       ; preds = %chk_bz.i411
  %aw1_tag.i475 = and i64 %aw1.i405, 1
  %a_owned.i476 = icmp eq i64 %aw1_tag.i475, 0
  %long.i837 = icmp ult i64 %alen.i408, 13
  %or.cond1198.not1212 = or i1 %a_owned.i476, %long.i837
  %tag.i841 = and i64 %aw1.i405, 3
  %owned.not.i842 = icmp eq i64 %tag.i841, 0
  %or.cond1199 = select i1 %or.cond1198.not1212, i1 true, i1 %owned.not.i842
  br i1 %or.cond1199, label %archx_str_concat.exit482, label %dup_heap.i843

dup_heap.i843:                                    ; preds = %ret_a.i474
  %dst.i844 = call noalias align 16 ptr @malloc(i64 %alen.i408)
  %isnull.i845 = icmp eq ptr %dst.i844, null
  br i1 %isnull.i845, label %oom.i852, label %copy.i846

oom.i852:                                         ; preds = %dup_heap.i843
  call fastcc void @archx_oom_fail()
  unreachable

copy.i846:                                        ; preds = %dup_heap.i843
  %src_i.i847 = and i64 %aw1.i405, -4
  %src.i848 = inttoptr i64 %src_i.i847 to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i844, ptr nonnull align 4 %src.i848, i64 %alen.i408, i1 false)
  %dst_i.i849 = ptrtoint ptr %dst.i844 to i64
  %tagged.i850 = or disjoint i64 %dst_i.i849, 1
  %out.i851 = insertvalue %ArchxStr %common.ret.op.i381, i64 %tagged.i850, 1
  br label %archx_str_concat.exit482

calc_tot.i413:                                    ; preds = %chk_bz.i411
  %tot.i414 = add nuw nsw i64 %blen.i409, %alen.i408
  %too_big.i415 = icmp ugt i64 %tot.i414, 2147483647
  br i1 %too_big.i415, label %oom.i473, label %mat_a.i416

oom.i473:                                         ; preds = %calc_tot.i413
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i416:                                       ; preds = %calc_tot.i413
  %ashort.i417 = icmp ult i64 %alen.i408, 13
  br i1 %ashort.i417, label %mat_a_short.i469, label %mat_a_long.i418

mat_a_short.i469:                                 ; preds = %mat_a.i416
  %ap4.i470 = lshr i64 %aw0.i404, 32
  %ap4_32.i471 = trunc i64 %ap4.i470 to i32
  store i32 %ap4_32.i471, ptr %atmp.i401, align 4
  %atmp4.i472 = getelementptr inbounds i8, ptr %atmp.i401, i64 4
  store i64 %aw1.i405, ptr %atmp4.i472, align 4
  br label %mat_b.i421

mat_a_long.i418:                                  ; preds = %mat_a.i416
  %araw.i419 = and i64 %aw1.i405, -4
  %alptr.i420 = inttoptr i64 %araw.i419 to ptr
  br label %mat_b.i421

mat_b.i421:                                       ; preds = %mat_a_long.i418, %mat_a_short.i469
  %aptr.i422 = phi ptr [ %atmp.i401, %mat_a_short.i469 ], [ %alptr.i420, %mat_a_long.i418 ]
  %bshort.i423 = icmp ult i64 %blen.i409, 13
  br i1 %bshort.i423, label %mat_b_short.i465, label %mat_b_long.i424

mat_b_short.i465:                                 ; preds = %mat_b.i421
  %bp4.i466 = lshr i64 %bw0.i406, 32
  %bp4_32.i467 = trunc i64 %bp4.i466 to i32
  store i32 %bp4_32.i467, ptr %btmp.i402, align 4
  %btmp4.i468 = getelementptr inbounds i8, ptr %btmp.i402, i64 4
  store i64 %bw1.i407, ptr %btmp4.i468, align 4
  br label %build.i427

mat_b_long.i424:                                  ; preds = %mat_b.i421
  %braw.i425 = and i64 %bw1.i407, -4
  %blptr.i426 = inttoptr i64 %braw.i425 to ptr
  br label %build.i427

build.i427:                                       ; preds = %mat_b_long.i424, %mat_b_short.i465
  %bptr.i428 = phi ptr [ %btmp.i402, %mat_b_short.i465 ], [ %blptr.i426, %mat_b_long.i424 ]
  %fits_sso.i429 = icmp ult i64 %tot.i414, 13
  br i1 %fits_sso.i429, label %build_sso.i456, label %build_long.i430

build_sso.i456:                                   ; preds = %build.i427
  %out_sso8.i457 = getelementptr inbounds i8, ptr %out_sso.i403, i64 8
  %tot32.i458 = trunc i64 %tot.i414 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i403, i8 0, i64 16, i1 false)
  store i32 %tot32.i458, ptr %out_sso.i403, align 8
  %sso_dst_a.i459 = getelementptr inbounds i8, ptr %out_sso.i403, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i459, ptr nonnull align 1 %aptr.i422, i64 %alen.i408, i1 false)
  %sso_dst_b.i460 = getelementptr inbounds i8, ptr %sso_dst_a.i459, i64 %alen.i408
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %sso_dst_b.i460, ptr nonnull align 1 %bptr.i428, i64 %blen.i409, i1 false)
  %rw0.i461 = load i64, ptr %out_sso.i403, align 8
  %rw1.i462 = load i64, ptr %out_sso8.i457, align 8
  %rs0.i463 = insertvalue %ArchxStr poison, i64 %rw0.i461, 0
  %rs1.i464 = insertvalue %ArchxStr %rs0.i463, i64 %rw1.i462, 1
  br label %archx_str_concat.exit482

build_long.i430:                                  ; preds = %build.i427
  %a1.i.i431 = add nuw nsw i64 %tot.i414, 15
  %aligned.i.i432 = and i64 %a1.i.i431, 4294967280
  %cur.i.i434 = load ptr, ptr %func.region, align 8
  %end.i.i435 = load ptr, ptr %.fca.1.gep19, align 8
  %cur_i.i.i436 = ptrtoint ptr %cur.i.i434 to i64
  %end_i.i.i437 = ptrtoint ptr %end.i.i435 to i64
  %rem.i.i438 = sub i64 %end_i.i.i437, %cur_i.i.i436
  %fits.not.i.i439 = icmp slt i64 %rem.i.i438, %aligned.i.i432
  br i1 %fits.not.i.i439, label %fallback.i.i454, label %fast.i.i440

fast.i.i440:                                      ; preds = %build_long.i430
  %next.i.i441 = getelementptr inbounds i8, ptr %cur.i.i434, i64 %aligned.i.i432
  store ptr %next.i.i441, ptr %func.region, align 8
  br label %archx_region_alloc.exit.i442

fallback.i.i454:                                  ; preds = %build_long.i430
  %res.i.i455 = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %func.region, i64 %aligned.i.i432)
  %.pre1314 = ptrtoint ptr %res.i.i455 to i64
  br label %archx_region_alloc.exit.i442

archx_region_alloc.exit.i442:                     ; preds = %fallback.i.i454, %fast.i.i440
  %rp_i.i444.pre-phi = phi i64 [ %.pre1314, %fallback.i.i454 ], [ %cur_i.i.i436, %fast.i.i440 ]
  %common.ret.op.i.i443 = phi ptr [ %res.i.i455, %fallback.i.i454 ], [ %cur.i.i434, %fast.i.i440 ]
  %rtagged.i445 = or disjoint i64 %rp_i.i444.pre-phi, 2
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %common.ret.op.i.i443, ptr nonnull align 1 %aptr.i422, i64 %alen.i408, i1 false)
  %dst_b.i446 = getelementptr inbounds i8, ptr %common.ret.op.i.i443, i64 %alen.i408
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst_b.i446, ptr nonnull align 1 %bptr.i428, i64 %blen.i409, i1 false)
  %pref32.i447 = load i32, ptr %common.ret.op.i.i443, align 16
  %pref64.i448 = zext i32 %pref32.i447 to i64
  %pref_sh.i449 = shl nuw i64 %pref64.i448, 32
  %w0_out.i450 = or disjoint i64 %pref_sh.i449, %tot.i414
  %ls0.i451 = insertvalue %ArchxStr poison, i64 %w0_out.i450, 0
  %ls1.i452 = insertvalue %ArchxStr %ls0.i451, i64 %rtagged.i445, 1
  br label %archx_str_concat.exit482

archx_str_concat.exit482:                         ; preds = %copy.i846, %copy.i827, %ret_b.i478, %ret_a.i474, %build_sso.i456, %archx_region_alloc.exit.i442
  %common.ret.op.i453 = phi %ArchxStr [ %rs1.i464, %build_sso.i456 ], [ %ls1.i452, %archx_region_alloc.exit.i442 ], [ %common.ret.op.i1102, %ret_b.i478 ], [ %common.ret.op.i381, %ret_a.i474 ], [ %out.i832, %copy.i827 ], [ %out.i851, %copy.i846 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i401)
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i402)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i403)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i483)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i485)
  %aw0.i486 = extractvalue %ArchxStr %common.ret.op.i453, 0
  %aw1.i487 = extractvalue %ArchxStr %common.ret.op.i453, 1
  %alen.i488 = and i64 %aw0.i486, 4294967295
  %az.i489 = icmp eq i64 %alen.i488, 0
  br i1 %az.i489, label %archx_str_concat.exit547, label %chk_bz.i490

chk_bz.i490:                                      ; preds = %archx_str_concat.exit482
  %tot.i492 = add nuw nsw i64 %alen.i488, 9
  %too_big.i493 = icmp ugt i64 %alen.i488, 2147483638
  br i1 %too_big.i493, label %oom.i545, label %mat_a.i494

oom.i545:                                         ; preds = %chk_bz.i490
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i494:                                       ; preds = %chk_bz.i490
  %ashort.i495 = icmp ult i64 %alen.i488, 13
  br i1 %ashort.i495, label %mat_b.i499, label %mat_b.i499.thread

mat_b.i499.thread:                                ; preds = %mat_a.i494
  %araw.i497 = and i64 %aw1.i487, -4
  %alptr.i498 = inttoptr i64 %araw.i497 to ptr
  br label %build_long.i506

mat_b.i499:                                       ; preds = %mat_a.i494
  %ap4.i542 = lshr i64 %aw0.i486, 32
  %ap4_32.i543 = trunc i64 %ap4.i542 to i32
  store i32 %ap4_32.i543, ptr %atmp.i483, align 4
  %atmp4.i544 = getelementptr inbounds i8, ptr %atmp.i483, i64 4
  store i64 %aw1.i487, ptr %atmp4.i544, align 4
  %fits_sso.i505 = icmp ult i64 %alen.i488, 4
  br i1 %fits_sso.i505, label %build_sso.i532, label %build_long.i506

build_sso.i532:                                   ; preds = %mat_b.i499
  %out_sso8.i533 = getelementptr inbounds i8, ptr %out_sso.i485, i64 8
  %tot32.i534 = trunc i64 %tot.i492 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i485, i8 0, i64 16, i1 false)
  store i32 %tot32.i534, ptr %out_sso.i485, align 8
  %sso_dst_a.i535 = getelementptr inbounds i8, ptr %out_sso.i485, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i535, ptr nonnull align 4 %atmp.i483, i64 %alen.i488, i1 false)
  %sso_dst_b.i536 = getelementptr inbounds i8, ptr %sso_dst_a.i535, i64 %alen.i488
  store i32 1969365036, ptr %sso_dst_b.i536, align 1
  %btmp.i484.sroa.5.0.sso_dst_b.i536.sroa_idx = getelementptr inbounds i8, ptr %sso_dst_b.i536, i64 4
  store i40 262801471846, ptr %btmp.i484.sroa.5.0.sso_dst_b.i536.sroa_idx, align 1
  %rw0.i537 = load i64, ptr %out_sso.i485, align 8
  %rw1.i538 = load i64, ptr %out_sso8.i533, align 8
  %rs0.i539 = insertvalue %ArchxStr poison, i64 %rw0.i537, 0
  %rs1.i540 = insertvalue %ArchxStr %rs0.i539, i64 %rw1.i538, 1
  br label %archx_str_concat.exit547

build_long.i506:                                  ; preds = %mat_b.i499.thread, %mat_b.i499
  %aptr.i5001186 = phi ptr [ %alptr.i498, %mat_b.i499.thread ], [ %atmp.i483, %mat_b.i499 ]
  %a1.i.i507 = add i64 %aw0.i486, 24
  %aligned.i.i508 = and i64 %a1.i.i507, 4294967280
  %cur.i.i510 = load ptr, ptr %func.region, align 8
  %end.i.i511 = load ptr, ptr %.fca.1.gep19, align 8
  %cur_i.i.i512 = ptrtoint ptr %cur.i.i510 to i64
  %end_i.i.i513 = ptrtoint ptr %end.i.i511 to i64
  %rem.i.i514 = sub i64 %end_i.i.i513, %cur_i.i.i512
  %fits.not.i.i515 = icmp slt i64 %rem.i.i514, %aligned.i.i508
  br i1 %fits.not.i.i515, label %fallback.i.i530, label %fast.i.i516

fast.i.i516:                                      ; preds = %build_long.i506
  %next.i.i517 = getelementptr inbounds i8, ptr %cur.i.i510, i64 %aligned.i.i508
  store ptr %next.i.i517, ptr %func.region, align 8
  br label %archx_region_alloc.exit.i518

fallback.i.i530:                                  ; preds = %build_long.i506
  %res.i.i531 = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %func.region, i64 %aligned.i.i508)
  %.pre1313 = ptrtoint ptr %res.i.i531 to i64
  br label %archx_region_alloc.exit.i518

archx_region_alloc.exit.i518:                     ; preds = %fallback.i.i530, %fast.i.i516
  %rp_i.i520.pre-phi = phi i64 [ %.pre1313, %fallback.i.i530 ], [ %cur_i.i.i512, %fast.i.i516 ]
  %common.ret.op.i.i519 = phi ptr [ %res.i.i531, %fallback.i.i530 ], [ %cur.i.i510, %fast.i.i516 ]
  %rtagged.i521 = or disjoint i64 %rp_i.i520.pre-phi, 2
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %common.ret.op.i.i519, ptr nonnull align 1 %aptr.i5001186, i64 %alen.i488, i1 false)
  %dst_b.i522 = getelementptr inbounds i8, ptr %common.ret.op.i.i519, i64 %alen.i488
  store i32 1969365036, ptr %dst_b.i522, align 1
  %btmp.i484.sroa.5.0.dst_b.i522.sroa_idx = getelementptr inbounds i8, ptr %dst_b.i522, i64 4
  store i40 262801471846, ptr %btmp.i484.sroa.5.0.dst_b.i522.sroa_idx, align 1
  %pref32.i523 = load i32, ptr %common.ret.op.i.i519, align 16
  %pref64.i524 = zext i32 %pref32.i523 to i64
  %pref_sh.i525 = shl nuw i64 %pref64.i524, 32
  %w0_out.i526 = or disjoint i64 %pref_sh.i525, %tot.i492
  %ls0.i527 = insertvalue %ArchxStr poison, i64 %w0_out.i526, 0
  %ls1.i528 = insertvalue %ArchxStr %ls0.i527, i64 %rtagged.i521, 1
  br label %archx_str_concat.exit547

archx_str_concat.exit547:                         ; preds = %archx_str_concat.exit482, %build_sso.i532, %archx_region_alloc.exit.i518
  %common.ret.op.i529 = phi %ArchxStr [ %rs1.i540, %build_sso.i532 ], [ %ls1.i528, %archx_region_alloc.exit.i518 ], [ { i64 8458358423505862665, i64 262801471846 }, %archx_str_concat.exit482 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i483)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i485)
  %t142 = load i64, ptr %t114.9, align 8
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i854)
  %n32.i855 = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i854, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 %t142)
  %len.i856 = sext i32 %n32.i855 to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i1115)
  %z.i1116 = icmp slt i32 %n32.i855, 1
  br i1 %z.i1116, label %archx_str_from_slice.exit1156, label %chk_sso.i1119

chk_sso.i1119:                                    ; preds = %archx_str_concat.exit547
  %short.i1120 = icmp ult i32 %n32.i855, 13
  br i1 %short.i1120, label %pack_sso.i1148, label %build_long.i1121

pack_sso.i1148:                                   ; preds = %chk_sso.i1119
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i1115, i8 0, i64 16, i1 false)
  store i32 %n32.i855, ptr %sso.i1115, align 8
  %sso.i1115.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i1115, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i1115.4.sroa_idx, ptr nonnull align 8 %buf.i854, i64 %len.i856, i1 false)
  %sso.i1115.0.sso.i1115.0.sso.i1115.0.sso.0.sso.0.sso.0.sw0.i1151 = load i64, ptr %sso.i1115, align 8
  %sso.i1115.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i1115, i64 8
  %sso.i1115.8.sso.i1115.8.sso.i1115.8.sso.8.sso.8.sso.8.sw1.i1152 = load i64, ptr %sso.i1115.8.sroa_idx, align 8
  %ss0.i1153 = insertvalue %ArchxStr poison, i64 %sso.i1115.0.sso.i1115.0.sso.i1115.0.sso.0.sso.0.sso.0.sw0.i1151, 0
  %ss1.i1154 = insertvalue %ArchxStr %ss0.i1153, i64 %sso.i1115.8.sso.i1115.8.sso.i1115.8.sso.8.sso.8.sso.8.sw1.i1152, 1
  br label %archx_str_from_slice.exit1156

build_long.i1121:                                 ; preds = %chk_sso.i1119
  %a1.i.i1122 = add nuw nsw i64 %len.i856, 15
  %aligned.i.i1123 = and i64 %a1.i.i1122, 4294967280
  %cur.i.i1125 = load ptr, ptr %func.region, align 8
  %end.i.i1126 = load ptr, ptr %.fca.1.gep19, align 8
  %cur_i.i.i1127 = ptrtoint ptr %cur.i.i1125 to i64
  %end_i.i.i1128 = ptrtoint ptr %end.i.i1126 to i64
  %rem.i.i1129 = sub i64 %end_i.i.i1128, %cur_i.i.i1127
  %fits.not.i.i1130 = icmp slt i64 %rem.i.i1129, %aligned.i.i1123
  br i1 %fits.not.i.i1130, label %fallback.i.i1145, label %fast.i.i1131

fast.i.i1131:                                     ; preds = %build_long.i1121
  %next.i.i1132 = getelementptr inbounds i8, ptr %cur.i.i1125, i64 %aligned.i.i1123
  store ptr %next.i.i1132, ptr %func.region, align 8
  br label %archx_region_alloc.exit.i1133

fallback.i.i1145:                                 ; preds = %build_long.i1121
  %res.i.i1146 = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %func.region, i64 %aligned.i.i1123)
  %.pre.i1147 = ptrtoint ptr %res.i.i1146 to i64
  br label %archx_region_alloc.exit.i1133

archx_region_alloc.exit.i1133:                    ; preds = %fallback.i.i1145, %fast.i.i1131
  %rp_i.pre-phi.i1134 = phi i64 [ %cur_i.i.i1127, %fast.i.i1131 ], [ %.pre.i1147, %fallback.i.i1145 ]
  %common.ret.op.i.i1135 = phi ptr [ %cur.i.i1125, %fast.i.i1131 ], [ %res.i.i1146, %fallback.i.i1145 ]
  %rtagged.i1136 = or disjoint i64 %rp_i.pre-phi.i1134, 2
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %common.ret.op.i.i1135, ptr nonnull align 8 %buf.i854, i64 %len.i856, i1 false)
  %pref32.i1138 = load i32, ptr %common.ret.op.i.i1135, align 16
  %pref64.i1139 = zext i32 %pref32.i1138 to i64
  %pref_sh.i1140 = shl nuw i64 %pref64.i1139, 32
  %w0_out.i1141 = or disjoint i64 %pref_sh.i1140, %len.i856
  %ls0.i1142 = insertvalue %ArchxStr poison, i64 %w0_out.i1141, 0
  %ls1.i1143 = insertvalue %ArchxStr %ls0.i1142, i64 %rtagged.i1136, 1
  br label %archx_str_from_slice.exit1156

archx_str_from_slice.exit1156:                    ; preds = %archx_str_concat.exit547, %pack_sso.i1148, %archx_region_alloc.exit.i1133
  %common.ret.op.i1144 = phi %ArchxStr [ %ss1.i1154, %pack_sso.i1148 ], [ %ls1.i1143, %archx_region_alloc.exit.i1133 ], [ zeroinitializer, %archx_str_concat.exit547 ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i1115)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %buf.i854)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i548)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i549)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i550)
  %aw0.i551 = extractvalue %ArchxStr %common.ret.op.i529, 0
  %aw1.i552 = extractvalue %ArchxStr %common.ret.op.i529, 1
  %bw0.i553 = extractvalue %ArchxStr %common.ret.op.i1144, 0
  %bw1.i554 = extractvalue %ArchxStr %common.ret.op.i1144, 1
  %alen.i555 = and i64 %aw0.i551, 4294967295
  %blen.i556 = and i64 %bw0.i553, 4294967295
  %az.i557 = icmp eq i64 %alen.i555, 0
  br i1 %az.i557, label %ret_b.i626, label %chk_bz.i558

ret_b.i626:                                       ; preds = %archx_str_from_slice.exit1156
  %bw1_tag.i627 = and i64 %bw1.i554, 1
  %b_owned.i628 = icmp eq i64 %bw1_tag.i627, 0
  %long.i860 = icmp ult i64 %blen.i556, 13
  %or.cond1200.not1215 = select i1 %b_owned.i628, i1 true, i1 %long.i860
  %tag.i864 = and i64 %bw1.i554, 3
  %owned.not.i865 = icmp eq i64 %tag.i864, 0
  %or.cond1201 = select i1 %or.cond1200.not1215, i1 true, i1 %owned.not.i865
  br i1 %or.cond1201, label %archx_str_concat.exit631, label %dup_heap.i866

dup_heap.i866:                                    ; preds = %ret_b.i626
  %dst.i867 = call noalias align 16 ptr @malloc(i64 %blen.i556)
  %isnull.i868 = icmp eq ptr %dst.i867, null
  br i1 %isnull.i868, label %oom.i875, label %copy.i869

oom.i875:                                         ; preds = %dup_heap.i866
  call fastcc void @archx_oom_fail()
  unreachable

copy.i869:                                        ; preds = %dup_heap.i866
  %src_i.i870 = and i64 %bw1.i554, -4
  %src.i871 = inttoptr i64 %src_i.i870 to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i867, ptr nonnull align 4 %src.i871, i64 %blen.i556, i1 false)
  %dst_i.i872 = ptrtoint ptr %dst.i867 to i64
  %tagged.i873 = or disjoint i64 %dst_i.i872, 1
  %out.i874 = insertvalue %ArchxStr %common.ret.op.i1144, i64 %tagged.i873, 1
  br label %archx_str_concat.exit631

chk_bz.i558:                                      ; preds = %archx_str_from_slice.exit1156
  %bz.i559 = icmp eq i64 %blen.i556, 0
  br i1 %bz.i559, label %ret_a.i621, label %calc_tot.i560

ret_a.i621:                                       ; preds = %chk_bz.i558
  %aw1_tag.i622 = and i64 %aw1.i552, 1
  %a_owned.i623 = icmp eq i64 %aw1_tag.i622, 0
  %long.i879 = icmp ult i64 %alen.i555, 13
  %or.cond1202.not1214 = or i1 %a_owned.i623, %long.i879
  %tag.i883 = and i64 %aw1.i552, 3
  %owned.not.i884 = icmp eq i64 %tag.i883, 0
  %or.cond1203 = select i1 %or.cond1202.not1214, i1 true, i1 %owned.not.i884
  br i1 %or.cond1203, label %archx_str_concat.exit631, label %dup_heap.i885

dup_heap.i885:                                    ; preds = %ret_a.i621
  %dst.i886 = call noalias align 16 ptr @malloc(i64 %alen.i555)
  %isnull.i887 = icmp eq ptr %dst.i886, null
  br i1 %isnull.i887, label %oom.i894, label %copy.i888

oom.i894:                                         ; preds = %dup_heap.i885
  call fastcc void @archx_oom_fail()
  unreachable

copy.i888:                                        ; preds = %dup_heap.i885
  %src_i.i889 = and i64 %aw1.i552, -4
  %src.i890 = inttoptr i64 %src_i.i889 to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i886, ptr nonnull align 4 %src.i890, i64 %alen.i555, i1 false)
  %dst_i.i891 = ptrtoint ptr %dst.i886 to i64
  %tagged.i892 = or disjoint i64 %dst_i.i891, 1
  %out.i893 = insertvalue %ArchxStr %common.ret.op.i529, i64 %tagged.i892, 1
  br label %archx_str_concat.exit631

calc_tot.i560:                                    ; preds = %chk_bz.i558
  %tot.i561 = add nuw nsw i64 %blen.i556, %alen.i555
  %too_big.i562 = icmp ugt i64 %tot.i561, 2147483647
  br i1 %too_big.i562, label %oom.i620, label %mat_a.i563

oom.i620:                                         ; preds = %calc_tot.i560
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i563:                                       ; preds = %calc_tot.i560
  %ashort.i564 = icmp ult i64 %alen.i555, 13
  br i1 %ashort.i564, label %mat_a_short.i616, label %mat_a_long.i565

mat_a_short.i616:                                 ; preds = %mat_a.i563
  %ap4.i617 = lshr i64 %aw0.i551, 32
  %ap4_32.i618 = trunc i64 %ap4.i617 to i32
  store i32 %ap4_32.i618, ptr %atmp.i548, align 4
  %atmp4.i619 = getelementptr inbounds i8, ptr %atmp.i548, i64 4
  store i64 %aw1.i552, ptr %atmp4.i619, align 4
  br label %mat_b.i568

mat_a_long.i565:                                  ; preds = %mat_a.i563
  %araw.i566 = and i64 %aw1.i552, -4
  %alptr.i567 = inttoptr i64 %araw.i566 to ptr
  br label %mat_b.i568

mat_b.i568:                                       ; preds = %mat_a_long.i565, %mat_a_short.i616
  %aptr.i569 = phi ptr [ %atmp.i548, %mat_a_short.i616 ], [ %alptr.i567, %mat_a_long.i565 ]
  %bshort.i570 = icmp ult i64 %blen.i556, 13
  br i1 %bshort.i570, label %mat_b_short.i612, label %mat_b_long.i571

mat_b_short.i612:                                 ; preds = %mat_b.i568
  %bp4.i613 = lshr i64 %bw0.i553, 32
  %bp4_32.i614 = trunc i64 %bp4.i613 to i32
  store i32 %bp4_32.i614, ptr %btmp.i549, align 4
  %btmp4.i615 = getelementptr inbounds i8, ptr %btmp.i549, i64 4
  store i64 %bw1.i554, ptr %btmp4.i615, align 4
  br label %build.i574

mat_b_long.i571:                                  ; preds = %mat_b.i568
  %braw.i572 = and i64 %bw1.i554, -4
  %blptr.i573 = inttoptr i64 %braw.i572 to ptr
  br label %build.i574

build.i574:                                       ; preds = %mat_b_long.i571, %mat_b_short.i612
  %bptr.i575 = phi ptr [ %btmp.i549, %mat_b_short.i612 ], [ %blptr.i573, %mat_b_long.i571 ]
  %fits_sso.i576 = icmp ult i64 %tot.i561, 13
  br i1 %fits_sso.i576, label %build_sso.i603, label %build_long.i577

build_sso.i603:                                   ; preds = %build.i574
  %out_sso8.i604 = getelementptr inbounds i8, ptr %out_sso.i550, i64 8
  %tot32.i605 = trunc i64 %tot.i561 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i550, i8 0, i64 16, i1 false)
  store i32 %tot32.i605, ptr %out_sso.i550, align 8
  %sso_dst_a.i606 = getelementptr inbounds i8, ptr %out_sso.i550, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i606, ptr nonnull align 1 %aptr.i569, i64 %alen.i555, i1 false)
  %sso_dst_b.i607 = getelementptr inbounds i8, ptr %sso_dst_a.i606, i64 %alen.i555
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %sso_dst_b.i607, ptr nonnull align 1 %bptr.i575, i64 %blen.i556, i1 false)
  %rw0.i608 = load i64, ptr %out_sso.i550, align 8
  %rw1.i609 = load i64, ptr %out_sso8.i604, align 8
  %rs0.i610 = insertvalue %ArchxStr poison, i64 %rw0.i608, 0
  %rs1.i611 = insertvalue %ArchxStr %rs0.i610, i64 %rw1.i609, 1
  br label %archx_str_concat.exit631

build_long.i577:                                  ; preds = %build.i574
  %a1.i.i578 = add nuw nsw i64 %tot.i561, 15
  %aligned.i.i579 = and i64 %a1.i.i578, 4294967280
  %cur.i.i581 = load ptr, ptr %func.region, align 8
  %end.i.i582 = load ptr, ptr %.fca.1.gep19, align 8
  %cur_i.i.i583 = ptrtoint ptr %cur.i.i581 to i64
  %end_i.i.i584 = ptrtoint ptr %end.i.i582 to i64
  %rem.i.i585 = sub i64 %end_i.i.i584, %cur_i.i.i583
  %fits.not.i.i586 = icmp slt i64 %rem.i.i585, %aligned.i.i579
  br i1 %fits.not.i.i586, label %fallback.i.i601, label %fast.i.i587

fast.i.i587:                                      ; preds = %build_long.i577
  %next.i.i588 = getelementptr inbounds i8, ptr %cur.i.i581, i64 %aligned.i.i579
  store ptr %next.i.i588, ptr %func.region, align 8
  br label %archx_region_alloc.exit.i589

fallback.i.i601:                                  ; preds = %build_long.i577
  %res.i.i602 = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %func.region, i64 %aligned.i.i579)
  %.pre = ptrtoint ptr %res.i.i602 to i64
  br label %archx_region_alloc.exit.i589

archx_region_alloc.exit.i589:                     ; preds = %fallback.i.i601, %fast.i.i587
  %rp_i.i591.pre-phi = phi i64 [ %.pre, %fallback.i.i601 ], [ %cur_i.i.i583, %fast.i.i587 ]
  %common.ret.op.i.i590 = phi ptr [ %res.i.i602, %fallback.i.i601 ], [ %cur.i.i581, %fast.i.i587 ]
  %rtagged.i592 = or disjoint i64 %rp_i.i591.pre-phi, 2
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %common.ret.op.i.i590, ptr nonnull align 1 %aptr.i569, i64 %alen.i555, i1 false)
  %dst_b.i593 = getelementptr inbounds i8, ptr %common.ret.op.i.i590, i64 %alen.i555
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst_b.i593, ptr nonnull align 1 %bptr.i575, i64 %blen.i556, i1 false)
  %pref32.i594 = load i32, ptr %common.ret.op.i.i590, align 16
  %pref64.i595 = zext i32 %pref32.i594 to i64
  %pref_sh.i596 = shl nuw i64 %pref64.i595, 32
  %w0_out.i597 = or disjoint i64 %pref_sh.i596, %tot.i561
  %ls0.i598 = insertvalue %ArchxStr poison, i64 %w0_out.i597, 0
  %ls1.i599 = insertvalue %ArchxStr %ls0.i598, i64 %rtagged.i592, 1
  br label %archx_str_concat.exit631

archx_str_concat.exit631:                         ; preds = %copy.i888, %copy.i869, %ret_b.i626, %ret_a.i621, %build_sso.i603, %archx_region_alloc.exit.i589
  %common.ret.op.i600 = phi %ArchxStr [ %rs1.i611, %build_sso.i603 ], [ %ls1.i599, %archx_region_alloc.exit.i589 ], [ %common.ret.op.i1144, %ret_b.i626 ], [ %common.ret.op.i529, %ret_a.i621 ], [ %out.i874, %copy.i869 ], [ %out.i893, %copy.i888 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i548)
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i549)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i550)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %tmp.i896)
  %w0.i897 = extractvalue %ArchxStr %common.ret.op.i600, 0
  %w1.i898 = extractvalue %ArchxStr %common.ret.op.i600, 1
  %len.i899 = and i64 %w0.i897, 4294967295
  %short.i900 = icmp ult i64 %len.i899, 13
  br i1 %short.i900, label %emit.i921, label %emit.thread.i901

emit.thread.i901:                                 ; preds = %archx_str_concat.exit631
  %raw.i902 = and i64 %w1.i898, -4
  %lptr.i903 = inttoptr i64 %raw.i902 to ptr
  br label %chk_nul.i904

emit.i921:                                        ; preds = %archx_str_concat.exit631
  %p4.i922 = lshr i64 %w0.i897, 32
  %p4_32.i923 = trunc i64 %p4.i922 to i32
  store i32 %p4_32.i923, ptr %tmp.i896, align 4
  %tmp4.i924 = getelementptr inbounds i8, ptr %tmp.i896, i64 4
  store i64 %w1.i898, ptr %tmp4.i924, align 4
  %pos.not.i925 = icmp eq i64 %len.i899, 0
  br i1 %pos.not.i925, label %chk_nl.i916, label %chk_nul.i904

chk_nul.i904:                                     ; preds = %emit.i921, %emit.thread.i901
  %data3.i905 = phi ptr [ %lptr.i903, %emit.thread.i901 ], [ %tmp.i896, %emit.i921 ]
  %nul.i906 = call ptr @memchr(ptr nonnull %data3.i905, i32 0, i64 %len.i899)
  %has_nul.not.i907 = icmp eq ptr %nul.i906, null
  br i1 %has_nul.not.i907, label %fast_printf.i918, label %byte_loop.i908

fast_printf.i918:                                 ; preds = %chk_nul.i904
  %len32.i919 = trunc i64 %w0.i897 to i32
  %np.i920 = call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.pstr.nl, i32 %len32.i919, ptr nonnull %data3.i905)
  br label %archx_str_print.exit926

byte_loop.i908:                                   ; preds = %chk_nul.i904, %byte_loop.i908
  %bi.i909 = phi i64 [ %bnext.i914, %byte_loop.i908 ], [ 0, %chk_nul.i904 ]
  %bp.i910 = getelementptr inbounds i8, ptr %data3.i905, i64 %bi.i909
  %ch8.i911 = load i8, ptr %bp.i910, align 1
  %ch32.i912 = zext i8 %ch8.i911 to i32
  %pc.i913 = call i32 @putchar(i32 %ch32.i912)
  %bnext.i914 = add nuw nsw i64 %bi.i909, 1
  %exitcond.not.i915 = icmp eq i64 %bnext.i914, %len.i899
  br i1 %exitcond.not.i915, label %chk_nl.i916, label %byte_loop.i908

chk_nl.i916:                                      ; preds = %byte_loop.i908, %emit.i921
  %nc.i917 = call i32 @putchar(i32 10)
  br label %archx_str_print.exit926

archx_str_print.exit926:                          ; preds = %fast_printf.i918, %chk_nl.i916
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %tmp.i896)
  %tag.i98 = and i64 %w1.i898, 1
  %owned.not.i99 = icmp eq i64 %tag.i98, 0
  %or.cond1204 = select i1 %short.i900, i1 true, i1 %owned.not.i99
  br i1 %or.cond1204, label %archx_str_drop.exit103, label %do_free.i100

do_free.i100:                                     ; preds = %archx_str_print.exit926
  %raw.i101 = and i64 %w1.i898, -2
  %ptr.i102 = inttoptr i64 %raw.i101 to ptr
  call void @free(ptr %ptr.i102)
  br label %archx_str_drop.exit103

archx_str_drop.exit103:                           ; preds = %archx_str_print.exit926, %do_free.i100
  %long.i106 = icmp ult i64 %blen.i556, 13
  %tag.i109 = and i64 %bw1.i554, 1
  %owned.not.i110 = icmp eq i64 %tag.i109, 0
  %or.cond1205 = select i1 %long.i106, i1 true, i1 %owned.not.i110
  br i1 %or.cond1205, label %archx_str_drop.exit114, label %do_free.i111

do_free.i111:                                     ; preds = %archx_str_drop.exit103
  %raw.i112 = and i64 %bw1.i554, -2
  %ptr.i113 = inttoptr i64 %raw.i112 to ptr
  call void @free(ptr %ptr.i113)
  br label %archx_str_drop.exit114

archx_str_drop.exit114:                           ; preds = %archx_str_drop.exit103, %do_free.i111
  %long.i117 = icmp ult i64 %alen.i555, 13
  %tag.i120 = and i64 %aw1.i552, 1
  %owned.not.i121 = icmp eq i64 %tag.i120, 0
  %or.cond1206 = select i1 %long.i117, i1 true, i1 %owned.not.i121
  br i1 %or.cond1206, label %archx_str_drop.exit125, label %do_free.i122

do_free.i122:                                     ; preds = %archx_str_drop.exit114
  %raw.i123 = and i64 %aw1.i552, -2
  %ptr.i124 = inttoptr i64 %raw.i123 to ptr
  call void @free(ptr %ptr.i124)
  br label %archx_str_drop.exit125

archx_str_drop.exit125:                           ; preds = %archx_str_drop.exit114, %do_free.i122
  %long.i128 = icmp ult i64 %alen.i488, 13
  %tag.i131 = and i64 %aw1.i487, 1
  %owned.not.i132 = icmp eq i64 %tag.i131, 0
  %or.cond1207 = select i1 %long.i128, i1 true, i1 %owned.not.i132
  br i1 %or.cond1207, label %archx_str_drop.exit136, label %do_free.i133

do_free.i133:                                     ; preds = %archx_str_drop.exit125
  %raw.i134 = and i64 %aw1.i487, -2
  %ptr.i135 = inttoptr i64 %raw.i134 to ptr
  call void @free(ptr %ptr.i135)
  br label %archx_str_drop.exit136

archx_str_drop.exit136:                           ; preds = %archx_str_drop.exit125, %do_free.i133
  %long.i139 = icmp ult i64 %blen.i409, 13
  %tag.i142 = and i64 %bw1.i407, 1
  %owned.not.i143 = icmp eq i64 %tag.i142, 0
  %or.cond1208 = select i1 %long.i139, i1 true, i1 %owned.not.i143
  br i1 %or.cond1208, label %archx_str_drop.exit147, label %do_free.i144

do_free.i144:                                     ; preds = %archx_str_drop.exit136
  %raw.i145 = and i64 %bw1.i407, -2
  %ptr.i146 = inttoptr i64 %raw.i145 to ptr
  call void @free(ptr %ptr.i146)
  br label %archx_str_drop.exit147

archx_str_drop.exit147:                           ; preds = %archx_str_drop.exit136, %do_free.i144
  %long.i150 = icmp ult i64 %alen.i408, 13
  %tag.i153 = and i64 %aw1.i405, 1
  %owned.not.i154 = icmp eq i64 %tag.i153, 0
  %or.cond1209 = select i1 %long.i150, i1 true, i1 %owned.not.i154
  br i1 %or.cond1209, label %archx_str_drop.exit158, label %do_free.i155

do_free.i155:                                     ; preds = %archx_str_drop.exit147
  %raw.i156 = and i64 %aw1.i405, -2
  %ptr.i157 = inttoptr i64 %raw.i156 to ptr
  call void @free(ptr %ptr.i157)
  br label %archx_str_drop.exit158

archx_str_drop.exit158:                           ; preds = %archx_str_drop.exit147, %do_free.i155
  %long.i161 = icmp ult i64 %alen.i340, 13
  %tag.i164 = and i64 %aw1.i339, 1
  %owned.not.i165 = icmp eq i64 %tag.i164, 0
  %or.cond1210 = select i1 %long.i161, i1 true, i1 %owned.not.i165
  br i1 %or.cond1210, label %archx_str_drop.exit169, label %do_free.i166

do_free.i166:                                     ; preds = %archx_str_drop.exit158
  %raw.i167 = and i64 %aw1.i339, -2
  %ptr.i168 = inttoptr i64 %raw.i167 to ptr
  call void @free(ptr %ptr.i168)
  br label %archx_str_drop.exit169

archx_str_drop.exit169:                           ; preds = %archx_str_drop.exit158, %do_free.i166
  %long.i172 = icmp ult i64 %blen.i291, 13
  %tag.i175 = and i64 %bw1.i290, 1
  %owned.not.i176 = icmp eq i64 %tag.i175, 0
  %or.cond1211 = select i1 %long.i172, i1 true, i1 %owned.not.i176
  br i1 %or.cond1211, label %archx_str_drop.exit180, label %do_free.i177

do_free.i177:                                     ; preds = %archx_str_drop.exit169
  %raw.i178 = and i64 %bw1.i290, -2
  %ptr.i179 = inttoptr i64 %raw.i178 to ptr
  call void @free(ptr %ptr.i179)
  br label %archx_str_drop.exit180

archx_str_drop.exit180:                           ; preds = %archx_str_drop.exit169, %do_free.i177
  %head.i = load ptr, ptr %.fca.2.gep20, align 8
  %empty.i = icmp eq ptr %head.i, null
  br i1 %empty.i, label %archx_region_rewind_root.exit, label %rewind.i

rewind.i:                                         ; preds = %archx_str_drop.exit180
  %cap_ptr.i = getelementptr inbounds i8, ptr %head.i, i64 8
  %cap.i = load i64, ptr %cap_ptr.i, align 8
  %data.i = getelementptr inbounds i8, ptr %head.i, i64 16
  %end.i = getelementptr inbounds i8, ptr %data.i, i64 %cap.i
  store ptr %data.i, ptr %func.region, align 8
  store ptr %end.i, ptr %.fca.1.gep19, align 8
  store ptr %head.i, ptr %.fca.3.gep21, align 8
  br label %archx_region_rewind_root.exit

archx_region_rewind_root.exit:                    ; preds = %archx_str_drop.exit180, %rewind.i
  %t147 = icmp sgt i64 %var.samples.7.sroa.9.1, 0
  br i1 %t147, label %drop.vec.free.39, label %drop.vec.done.40

drop.vec.free.39:                                 ; preds = %archx_region_rewind_root.exit
  call void @free(ptr %var.samples.7.sroa.18.1)
  br label %drop.vec.done.40

drop.vec.done.40:                                 ; preds = %drop.vec.free.39, %archx_region_rewind_root.exit
  %has_elems.i = icmp sgt i64 %vlen.ph.lcssa7.i, 0
  br i1 %has_elems.i, label %loop.i927, label %check.free.i

loop.i927:                                        ; preds = %drop.vec.done.40, %archx_str_drop.exit.i
  %i.i928 = phi i64 [ %inext.i930, %archx_str_drop.exit.i ], [ 0, %drop.vec.done.40 ]
  %ep.i929 = getelementptr inbounds %ArchxStr, ptr %vptr.ph.lcssa9.i, i64 %i.i928
  %t0.unpack.i = load i64, ptr %ep.i929, align 8
  %t0.elt1.i = getelementptr inbounds %ArchxStr, ptr %vptr.ph.lcssa9.i, i64 %i.i928, i32 1
  %t0.unpack2.i = load i64, ptr %t0.elt1.i, align 8
  %len.i.i = and i64 %t0.unpack.i, 4294967295
  %long.i.i = icmp ult i64 %len.i.i, 13
  %tag.i.i = and i64 %t0.unpack2.i, 1
  %owned.not.i.i = icmp eq i64 %tag.i.i, 0
  %or.cond.i = select i1 %long.i.i, i1 true, i1 %owned.not.i.i
  br i1 %or.cond.i, label %archx_str_drop.exit.i, label %do_free.i.i

do_free.i.i:                                      ; preds = %loop.i927
  %raw.i.i = and i64 %t0.unpack2.i, -2
  %ptr.i.i = inttoptr i64 %raw.i.i to ptr
  call void @free(ptr %ptr.i.i)
  br label %archx_str_drop.exit.i

archx_str_drop.exit.i:                            ; preds = %do_free.i.i, %loop.i927
  %inext.i930 = add nuw nsw i64 %i.i928, 1
  %exitcond.not.i931 = icmp eq i64 %inext.i930, %vlen.ph.lcssa7.i
  br i1 %exitcond.not.i931, label %check.free.i, label %loop.i927

check.free.i:                                     ; preds = %archx_str_drop.exit.i, %drop.vec.done.40
  %is_heap.i = icmp sgt i64 %vcap.ph.lcssa5.i, 0
  br i1 %is_heap.i, label %do.free.i, label %archx_vec_drop_s.exit

do.free.i:                                        ; preds = %check.free.i
  call void @free(ptr %vptr.ph.lcssa9.i)
  br label %archx_vec_drop_s.exit

archx_vec_drop_s.exit:                            ; preds = %check.free.i, %do.free.i
  %t151 = load ptr, ptr %.fca.2.gep20, align 8
  %empty.i932 = icmp eq ptr %t151, null
  br i1 %empty.i932, label %archx_region_release_from.exit, label %loop.i933

loop.i933:                                        ; preds = %archx_vec_drop_s.exit, %loop.i933
  %cur.i934 = phi ptr [ %next.i935, %loop.i933 ], [ %t151, %archx_vec_drop_s.exit ]
  %next.i935 = load ptr, ptr %cur.i934, align 8
  call void @free(ptr nonnull %cur.i934)
  %more.not.i = icmp eq ptr %next.i935, null
  br i1 %more.not.i, label %archx_region_release_from.exit, label %loop.i933

archx_region_release_from.exit:                   ; preds = %loop.i933, %archx_vec_drop_s.exit
  %t153 = load ptr, ptr %.fca.2.gep, align 8
  %empty.i936 = icmp eq ptr %t153, null
  br i1 %empty.i936, label %archx_region_release_from.exit941, label %loop.i937

loop.i937:                                        ; preds = %archx_region_release_from.exit, %loop.i937
  %cur.i938 = phi ptr [ %next.i939, %loop.i937 ], [ %t153, %archx_region_release_from.exit ]
  %next.i939 = load ptr, ptr %cur.i938, align 8
  call void @free(ptr nonnull %cur.i938)
  %more.not.i940 = icmp eq ptr %next.i939, null
  br i1 %more.not.i940, label %archx_region_release_from.exit941, label %loop.i937

archx_region_release_from.exit941:                ; preds = %loop.i937, %archx_region_release_from.exit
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
define private fastcc void @archx_bounds_fail() unnamed_addr #2 {
entry:
  %c = tail call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.err.bounds, i64 0, i64 0)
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

; Function Attrs: mustprogress nounwind willreturn allockind("realloc") allocsize(1) memory(argmem: readwrite, inaccessiblemem: readwrite)
declare noalias noundef ptr @realloc(ptr allocptr nocapture, i64 noundef) local_unnamed_addr #5

; Function Attrs: mustprogress nounwind willreturn allockind("free") memory(argmem: readwrite, inaccessiblemem: readwrite)
declare void @free(ptr allocptr nocapture noundef) local_unnamed_addr #6

; Function Attrs: mustprogress nocallback nofree nounwind willreturn memory(argmem: write)
declare void @llvm.memset.p0.i64(ptr nocapture writeonly, i8, i64, i1 immarg) #7

; Function Attrs: mustprogress nocallback nofree nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i64, i1 immarg) #8

; Function Attrs: mustprogress nofree nounwind willreturn memory(argmem: read)
declare ptr @memchr(ptr nocapture, i32, i64) local_unnamed_addr #9

; Function Attrs: nofree nounwind
declare noundef i32 @putchar(i32 noundef) local_unnamed_addr #3

; Function Attrs: cold noreturn nounwind
declare void @exit(i32) local_unnamed_addr #2

; Function Attrs: nofree nounwind
define private fastcc i64 @archx_fmt_float_buf(double %x, ptr nocapture %buf) unnamed_addr #3 {
entry:
  %bits = bitcast double %x to i64
  %0 = tail call double @llvm.fabs.f64(double %x)
  %ab = bitcast double %0 to i64
  %isnan = icmp ugt i64 %ab, 9218868437227405312
  br i1 %isnan, label %isnan_case, label %chk_inf

common.ret:                                       ; preds = %dot_done, %expdone, %append_dot0, %cf_finish, %sci_tail, %em_exp, %neg_inf, %pos_inf, %isnan_case
  %common.ret.op = phi i64 [ 3, %isnan_case ], [ 3, %pos_inf ], [ 4, %neg_inf ], [ %sub_ox3a, %em_exp ], [ %out_len, %sci_tail ], [ %foi, %cf_finish ], [ %adn2, %append_dot0 ], [ %n, %expdone ], [ %n, %dot_done ]
  ret i64 %common.ret.op

isnan_case:                                       ; preds = %entry
  store <4 x i8> <i8 110, i8 97, i8 110, i8 0>, ptr %buf, align 1
  br label %common.ret

chk_inf:                                          ; preds = %entry
  %isinf = icmp eq i64 %ab, 9218868437227405312
  br i1 %isinf, label %inf_case, label %chk_sub

chk_sub:                                          ; preds = %chk_inf
  %sub_mantv = and i64 %ab, 4503599627370495
  %sub_zexp = icmp ult i64 %ab, 4503599627370496
  %sub_zmant = icmp ne i64 %sub_mantv, 0
  %sub_issub = and i1 %sub_zexp, %sub_zmant
  br i1 %sub_issub, label %subnormal, label %gbody.preheader

inf_case:                                         ; preds = %chk_inf
  %neg = icmp slt i64 %bits, 0
  br i1 %neg, label %neg_inf, label %pos_inf

pos_inf:                                          ; preds = %inf_case
  store <4 x i8> <i8 105, i8 110, i8 102, i8 0>, ptr %buf, align 1
  br label %common.ret

neg_inf:                                          ; preds = %inf_case
  store <4 x i8> <i8 45, i8 105, i8 110, i8 102>, ptr %buf, align 1
  %fi4 = getelementptr inbounds i8, ptr %buf, i64 4
  store i8 0, ptr %fi4, align 1
  br label %common.ret

subnormal:                                        ; preds = %chk_sub
  %sub_dig = alloca [770 x i8], align 8
  %sub_delta = alloca [770 x i8], align 8
  %sub_d = alloca [17 x i8], align 8
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(770) %sub_delta, i8 0, i64 770, i1 false)
  br label %mul_loop

mul_loop:                                         ; preds = %mul_loop, %subnormal
  %sub_cd106 = phi i64 [ %sub_cd, %mul_loop ], [ 0, %subnormal ]
  %sub_iv1105 = phi i64 [ %sub_iv1, %mul_loop ], [ 0, %subnormal ]
  %sub_cptr = getelementptr inbounds i8, ptr @archx_sub_c5, i64 %sub_iv1105
  %sub_cv = load i8, ptr %sub_cptr, align 1
  %sub_cvz = zext i8 %sub_cv to i64
  %sub_v = mul nuw nsw i64 %sub_mantv, %sub_cvz
  %sub_vsum = add nuw nsw i64 %sub_v, %sub_cd106
  %sub_nd = urem i64 %sub_vsum, 10
  %sub_nd8 = trunc i64 %sub_nd to i8
  %sub_dp = getelementptr inbounds i8, ptr %sub_dig, i64 %sub_iv1105
  store i8 %sub_nd8, ptr %sub_dp, align 1
  %sub_cd = udiv i64 %sub_vsum, 10
  %sub_iv1 = add nuw nsw i64 %sub_iv1105, 1
  %exitcond175.not = icmp eq i64 %sub_iv1, 770
  br i1 %exitcond175.not, label %dbody, label %mul_loop

dbody:                                            ; preds = %mul_loop, %dnext.4
  %storemerge7108 = phi i64 [ %sub_dv1.4, %dnext.4 ], [ 769, %mul_loop ]
  %sub_dcp = getelementptr inbounds i8, ptr %sub_dig, i64 %storemerge7108
  %sub_ddig = load i8, ptr %sub_dcp, align 1
  %sub_dnz.not = icmp eq i8 %sub_ddig, 0
  br i1 %sub_dnz.not, label %dnext, label %dfound

dfound:                                           ; preds = %dnext.3, %dnext.2, %dnext.1, %dnext, %dbody
  %storemerge7108.lcssa = phi i64 [ %storemerge7108, %dbody ], [ %sub_dv1, %dnext ], [ %sub_dv1.1, %dnext.1 ], [ %sub_dv1.2, %dnext.2 ], [ %sub_dv1.3, %dnext.3 ]
  %sub_dD = add nuw i64 %storemerge7108.lcssa, 1
  br label %ddone

dnext:                                            ; preds = %dbody
  %sub_dv1 = add nsw i64 %storemerge7108, -1
  %sub_dcp.1 = getelementptr inbounds i8, ptr %sub_dig, i64 %sub_dv1
  %sub_ddig.1 = load i8, ptr %sub_dcp.1, align 1
  %sub_dnz.not.1 = icmp eq i8 %sub_ddig.1, 0
  br i1 %sub_dnz.not.1, label %dnext.1, label %dfound

dnext.1:                                          ; preds = %dnext
  %sub_dv1.1 = add nsw i64 %storemerge7108, -2
  %sub_dcp.2 = getelementptr inbounds i8, ptr %sub_dig, i64 %sub_dv1.1
  %sub_ddig.2 = load i8, ptr %sub_dcp.2, align 1
  %sub_dnz.not.2 = icmp eq i8 %sub_ddig.2, 0
  br i1 %sub_dnz.not.2, label %dnext.2, label %dfound

dnext.2:                                          ; preds = %dnext.1
  %sub_dv1.2 = add nsw i64 %storemerge7108, -3
  %sub_dcp.3 = getelementptr inbounds i8, ptr %sub_dig, i64 %sub_dv1.2
  %sub_ddig.3 = load i8, ptr %sub_dcp.3, align 1
  %sub_dnz.not.3 = icmp eq i8 %sub_ddig.3, 0
  br i1 %sub_dnz.not.3, label %dnext.3, label %dfound

dnext.3:                                          ; preds = %dnext.2
  %sub_dv1.3 = add nsw i64 %storemerge7108, -4
  %sub_dcp.4 = getelementptr inbounds i8, ptr %sub_dig, i64 %sub_dv1.3
  %sub_ddig.4 = load i8, ptr %sub_dcp.4, align 1
  %sub_dnz.not.4 = icmp eq i8 %sub_ddig.4, 0
  br i1 %sub_dnz.not.4, label %dnext.4, label %dfound

dnext.4:                                          ; preds = %dnext.3
  %sub_dv1.4 = add nsw i64 %storemerge7108, -5
  %sub_dchk.not.4 = icmp eq i64 %sub_dv1.3, 0
  br i1 %sub_dchk.not.4, label %ddone, label %dbody

ddone:                                            ; preds = %dnext.4, %dfound
  %sub_Dv = phi i64 [ %sub_dD, %dfound ], [ 0, %dnext.4 ]
  %1 = getelementptr i8, ptr %sub_dig, i64 %sub_Dv
  %scevgep178 = getelementptr inbounds i8, ptr %sub_d, i64 1
  %2 = add i64 %sub_Dv, -751
  %invariant.gep437 = getelementptr i8, ptr %1, i64 -7
  %invariant.gep439 = getelementptr i8, ptr %sub_d, i64 -1
  br label %kloop

kloop:                                            ; preds = %kloop.backedge, %ddone
  %sub_kval = phi i64 [ 1, %ddone ], [ %sub_kval.be, %kloop.backedge ]
  %sub_qmore109 = icmp sgt i64 %sub_kval, 0
  br i1 %sub_qmore109, label %iter.check340, label %qdone

iter.check340:                                    ; preds = %kloop
  %min.iters.check338 = icmp ult i64 %sub_kval, 8
  br i1 %min.iters.check338, label %qbody.preheader, label %vector.main.loop.iter.check342

vector.main.loop.iter.check342:                   ; preds = %iter.check340
  %min.iters.check341 = icmp ult i64 %sub_kval, 32
  br i1 %min.iters.check341, label %vec.epilog.ph357, label %vector.ph343

vector.ph343:                                     ; preds = %vector.main.loop.iter.check342
  %n.vec345 = and i64 %sub_kval, 9223372036854775776
  br label %vector.body347

vector.body347:                                   ; preds = %vector.body347, %vector.ph343
  %index348 = phi i64 [ 0, %vector.ph343 ], [ %index.next353, %vector.body347 ]
  %3 = xor i64 %index348, -1
  %4 = getelementptr i8, ptr %1, i64 %3
  %5 = getelementptr i8, ptr %4, i64 -15
  %6 = getelementptr i8, ptr %4, i64 -31
  %wide.load349 = load <16 x i8>, ptr %5, align 1
  %reverse350 = shufflevector <16 x i8> %wide.load349, <16 x i8> poison, <16 x i32> <i32 15, i32 14, i32 13, i32 12, i32 11, i32 10, i32 9, i32 8, i32 7, i32 6, i32 5, i32 4, i32 3, i32 2, i32 1, i32 0>
  %wide.load351 = load <16 x i8>, ptr %6, align 1
  %reverse352 = shufflevector <16 x i8> %wide.load351, <16 x i8> poison, <16 x i32> <i32 15, i32 14, i32 13, i32 12, i32 11, i32 10, i32 9, i32 8, i32 7, i32 6, i32 5, i32 4, i32 3, i32 2, i32 1, i32 0>
  %7 = getelementptr inbounds i8, ptr %sub_d, i64 %index348
  %8 = getelementptr inbounds i8, ptr %7, i64 16
  store <16 x i8> %reverse350, ptr %7, align 8
  store <16 x i8> %reverse352, ptr %8, align 8
  %index.next353 = add nuw i64 %index348, 32
  %9 = icmp eq i64 %index.next353, %n.vec345
  br i1 %9, label %middle.block337, label %vector.body347, !llvm.loop !46

middle.block337:                                  ; preds = %vector.body347
  %cmp.n346 = icmp eq i64 %sub_kval, %n.vec345
  br i1 %cmp.n346, label %qdone, label %vec.epilog.iter.check356

vec.epilog.iter.check356:                         ; preds = %middle.block337
  %n.vec.remaining358 = and i64 %sub_kval, 24
  %min.epilog.iters.check359 = icmp eq i64 %n.vec.remaining358, 0
  br i1 %min.epilog.iters.check359, label %qbody.preheader, label %vec.epilog.ph357

vec.epilog.ph357:                                 ; preds = %vector.main.loop.iter.check342, %vec.epilog.iter.check356
  %vec.epilog.resume.val360 = phi i64 [ %n.vec345, %vec.epilog.iter.check356 ], [ 0, %vector.main.loop.iter.check342 ]
  %n.vec362 = and i64 %sub_kval, 9223372036854775800
  br label %vec.epilog.vector.body365

vec.epilog.vector.body365:                        ; preds = %vec.epilog.vector.body365, %vec.epilog.ph357
  %index366 = phi i64 [ %vec.epilog.resume.val360, %vec.epilog.ph357 ], [ %index.next369, %vec.epilog.vector.body365 ]
  %10 = xor i64 %index366, -1
  %gep438 = getelementptr i8, ptr %invariant.gep437, i64 %10
  %wide.load367 = load <8 x i8>, ptr %gep438, align 1
  %reverse368 = shufflevector <8 x i8> %wide.load367, <8 x i8> poison, <8 x i32> <i32 7, i32 6, i32 5, i32 4, i32 3, i32 2, i32 1, i32 0>
  %11 = getelementptr inbounds i8, ptr %sub_d, i64 %index366
  store <8 x i8> %reverse368, ptr %11, align 8
  %index.next369 = add nuw i64 %index366, 8
  %12 = icmp eq i64 %index.next369, %n.vec362
  br i1 %12, label %vec.epilog.middle.block354, label %vec.epilog.vector.body365, !llvm.loop !47

vec.epilog.middle.block354:                       ; preds = %vec.epilog.vector.body365
  %cmp.n364 = icmp eq i64 %sub_kval, %n.vec362
  br i1 %cmp.n364, label %qdone, label %qbody.preheader

qbody.preheader:                                  ; preds = %iter.check340, %vec.epilog.iter.check356, %vec.epilog.middle.block354
  %storemerge8110.ph = phi i64 [ 0, %iter.check340 ], [ %n.vec345, %vec.epilog.iter.check356 ], [ %n.vec362, %vec.epilog.middle.block354 ]
  br label %qbody

qbody:                                            ; preds = %qbody.preheader, %qbody
  %storemerge8110 = phi i64 [ %sub_jv1, %qbody ], [ %storemerge8110.ph, %qbody.preheader ]
  %13 = xor i64 %storemerge8110, -1
  %sub_qp = getelementptr i8, ptr %1, i64 %13
  %sub_qch = load i8, ptr %sub_qp, align 1
  %sub_qdp = getelementptr inbounds i8, ptr %sub_d, i64 %storemerge8110
  store i8 %sub_qch, ptr %sub_qdp, align 1
  %sub_jv1 = add nuw nsw i64 %storemerge8110, 1
  %exitcond176.not = icmp eq i64 %sub_jv1, %sub_kval
  br i1 %exitcond176.not, label %qdone, label %qbody, !llvm.loop !48

qdone:                                            ; preds = %qbody, %middle.block337, %vec.epilog.middle.block354, %kloop
  %sub_tidx = sub i64 %sub_Dv, %sub_kval
  %sub_tidx1 = add i64 %sub_tidx, -1
  %sub_tp = getelementptr inbounds i8, ptr %sub_dig, i64 %sub_tidx1
  %sub_t = load i8, ptr %sub_tp, align 1
  %sub_tgt5 = icmp sgt i8 %sub_t, 5
  %sub_teq5 = icmp eq i8 %sub_t, 5
  %sub_lmore112 = icmp sgt i64 %sub_tidx1, 0
  br i1 %sub_lmore112, label %iter.check304, label %ldone

iter.check304:                                    ; preds = %qdone
  %min.iters.check302 = icmp ult i64 %sub_tidx1, 8
  br i1 %min.iters.check302, label %lbody.preheader, label %vector.main.loop.iter.check306

vector.main.loop.iter.check306:                   ; preds = %iter.check304
  %min.iters.check305 = icmp ult i64 %sub_tidx1, 32
  br i1 %min.iters.check305, label %vec.epilog.ph323, label %vector.ph307

vector.ph307:                                     ; preds = %vector.main.loop.iter.check306
  %n.vec309 = and i64 %sub_tidx1, 9223372036854775776
  br label %vector.body311

vector.body311:                                   ; preds = %vector.body311, %vector.ph307
  %index312 = phi i64 [ 0, %vector.ph307 ], [ %index.next317, %vector.body311 ]
  %vec.phi313 = phi <16 x i1> [ zeroinitializer, %vector.ph307 ], [ %18, %vector.body311 ]
  %vec.phi314 = phi <16 x i1> [ zeroinitializer, %vector.ph307 ], [ %19, %vector.body311 ]
  %14 = getelementptr inbounds i8, ptr %sub_dig, i64 %index312
  %15 = getelementptr inbounds i8, ptr %14, i64 16
  %wide.load315 = load <16 x i8>, ptr %14, align 8
  %wide.load316 = load <16 x i8>, ptr %15, align 8
  %16 = icmp ne <16 x i8> %wide.load315, zeroinitializer
  %17 = icmp ne <16 x i8> %wide.load316, zeroinitializer
  %18 = or <16 x i1> %vec.phi313, %16
  %19 = or <16 x i1> %vec.phi314, %17
  %index.next317 = add nuw i64 %index312, 32
  %20 = icmp eq i64 %index.next317, %n.vec309
  br i1 %20, label %middle.block301, label %vector.body311, !llvm.loop !49

middle.block301:                                  ; preds = %vector.body311
  %bin.rdx318 = or <16 x i1> %19, %18
  %21 = bitcast <16 x i1> %bin.rdx318 to i16
  %22 = icmp ne i16 %21, 0
  %cmp.n310 = icmp eq i64 %sub_tidx1, %n.vec309
  br i1 %cmp.n310, label %ldone, label %vec.epilog.iter.check322

vec.epilog.iter.check322:                         ; preds = %middle.block301
  %n.vec.remaining324 = and i64 %sub_tidx1, 24
  %min.epilog.iters.check325 = icmp eq i64 %n.vec.remaining324, 0
  br i1 %min.epilog.iters.check325, label %lbody.preheader, label %vec.epilog.ph323

vec.epilog.ph323:                                 ; preds = %vector.main.loop.iter.check306, %vec.epilog.iter.check322
  %bc.merge.rdx319 = phi i1 [ false, %vector.main.loop.iter.check306 ], [ %22, %vec.epilog.iter.check322 ]
  %vec.epilog.resume.val326 = phi i64 [ 0, %vector.main.loop.iter.check306 ], [ %n.vec309, %vec.epilog.iter.check322 ]
  %n.vec328 = and i64 %sub_tidx1, 9223372036854775800
  %23 = insertelement <8 x i1> <i1 poison, i1 false, i1 false, i1 false, i1 false, i1 false, i1 false, i1 false>, i1 %bc.merge.rdx319, i64 0
  br label %vec.epilog.vector.body331

vec.epilog.vector.body331:                        ; preds = %vec.epilog.vector.body331, %vec.epilog.ph323
  %index332 = phi i64 [ %vec.epilog.resume.val326, %vec.epilog.ph323 ], [ %index.next335, %vec.epilog.vector.body331 ]
  %vec.phi333 = phi <8 x i1> [ %23, %vec.epilog.ph323 ], [ %26, %vec.epilog.vector.body331 ]
  %24 = getelementptr inbounds i8, ptr %sub_dig, i64 %index332
  %wide.load334 = load <8 x i8>, ptr %24, align 8
  %25 = icmp ne <8 x i8> %wide.load334, zeroinitializer
  %26 = or <8 x i1> %vec.phi333, %25
  %index.next335 = add nuw i64 %index332, 8
  %27 = icmp eq i64 %index.next335, %n.vec328
  br i1 %27, label %vec.epilog.middle.block320, label %vec.epilog.vector.body331, !llvm.loop !50

vec.epilog.middle.block320:                       ; preds = %vec.epilog.vector.body331
  %28 = bitcast <8 x i1> %26 to i8
  %29 = icmp ne i8 %28, 0
  %cmp.n330 = icmp eq i64 %sub_tidx1, %n.vec328
  br i1 %cmp.n330, label %ldone, label %lbody.preheader

lbody.preheader:                                  ; preds = %iter.check304, %vec.epilog.iter.check322, %vec.epilog.middle.block320
  %storemerge9114.ph = phi i64 [ 0, %iter.check304 ], [ %n.vec309, %vec.epilog.iter.check322 ], [ %n.vec328, %vec.epilog.middle.block320 ]
  %sub_lnew111113.ph = phi i1 [ false, %iter.check304 ], [ %22, %vec.epilog.iter.check322 ], [ %29, %vec.epilog.middle.block320 ]
  br label %lbody

lbody:                                            ; preds = %lbody.preheader, %lbody
  %storemerge9114 = phi i64 [ %sub_lv1, %lbody ], [ %storemerge9114.ph, %lbody.preheader ]
  %sub_lnew111113 = phi i1 [ %sub_lnew, %lbody ], [ %sub_lnew111113.ph, %lbody.preheader ]
  %sub_lp = getelementptr inbounds i8, ptr %sub_dig, i64 %storemerge9114
  %sub_lch = load i8, ptr %sub_lp, align 1
  %sub_lnz = icmp ne i8 %sub_lch, 0
  %sub_lnew = or i1 %sub_lnew111113, %sub_lnz
  %sub_lv1 = add nuw nsw i64 %storemerge9114, 1
  %exitcond177.not = icmp eq i64 %sub_lv1, %sub_tidx1
  br i1 %exitcond177.not, label %ldone, label %lbody, !llvm.loop !51

ldone:                                            ; preds = %lbody, %middle.block301, %vec.epilog.middle.block320, %qdone
  %sub_lnew111.lcssa = phi i1 [ false, %qdone ], [ %22, %middle.block301 ], [ %29, %vec.epilog.middle.block320 ], [ %sub_lnew, %lbody ]
  %sub_klast = add i64 %sub_kval, -1
  %sub_dlastp = getelementptr inbounds i8, ptr %sub_d, i64 %sub_klast
  %sub_dlast = load i8, ptr %sub_dlastp, align 1
  %sub_dodd = and i8 %sub_dlast, 1
  %sub_doddz = icmp ne i8 %sub_dodd, 0
  %sub_lodd = or i1 %sub_lnew111.lcssa, %sub_doddz
  %sub_cond5 = and i1 %sub_teq5, %sub_lodd
  %sub_roundup = or i1 %sub_tgt5, %sub_cond5
  br i1 %sub_roundup, label %rup, label %delta_cmp

rup:                                              ; preds = %ldone
  %sub_amore118 = icmp sgt i64 %sub_klast, -1
  br i1 %sub_amore118, label %abody.preheader, label %cf_set.thread

abody.preheader:                                  ; preds = %rup
  %xtraiter415 = and i64 %sub_kval, 1
  %30 = icmp eq i64 %sub_klast, 0
  br i1 %30, label %adone.unr-lcssa, label %abody.preheader.new

abody.preheader.new:                              ; preds = %abody.preheader
  %unroll_iter418 = and i64 %sub_kval, -2
  br label %abody

cf_set.thread:                                    ; preds = %rup
  store i8 1, ptr %sub_d, align 8
  br label %delta_rup

abody:                                            ; preds = %abody, %abody.preheader.new
  %storemerge10120 = phi i64 [ %sub_klast, %abody.preheader.new ], [ %sub_av1.1, %abody ]
  %sub_acarry117119 = phi i64 [ 1, %abody.preheader.new ], [ %sub_acarry.1, %abody ]
  %niter419 = phi i64 [ 0, %abody.preheader.new ], [ %niter419.next.1, %abody ]
  %sub_adp = getelementptr inbounds i8, ptr %sub_d, i64 %storemerge10120
  %sub_ad = load i8, ptr %sub_adp, align 1
  %sub_az = zext i8 %sub_ad to i64
  %sub_asum = add nuw nsw i64 %sub_acarry117119, %sub_az
  %sub_adig = urem i64 %sub_asum, 10
  %sub_adig8 = trunc i64 %sub_adig to i8
  store i8 %sub_adig8, ptr %sub_adp, align 1
  %sub_acarry = udiv i64 %sub_asum, 10
  %gep440 = getelementptr i8, ptr %invariant.gep439, i64 %storemerge10120
  %sub_ad.1 = load i8, ptr %gep440, align 1
  %sub_az.1 = zext i8 %sub_ad.1 to i64
  %sub_asum.1 = add nuw nsw i64 %sub_acarry, %sub_az.1
  %sub_adig.1 = urem i64 %sub_asum.1, 10
  %sub_adig8.1 = trunc i64 %sub_adig.1 to i8
  store i8 %sub_adig8.1, ptr %gep440, align 1
  %sub_acarry.1 = udiv i64 %sub_asum.1, 10
  %sub_av1.1 = add nsw i64 %storemerge10120, -2
  %niter419.next.1 = add i64 %niter419, 2
  %niter419.ncmp.1 = icmp eq i64 %niter419.next.1, %unroll_iter418
  br i1 %niter419.ncmp.1, label %adone.unr-lcssa, label %abody

adone.unr-lcssa:                                  ; preds = %abody, %abody.preheader
  %sub_asum.lcssa.ph = phi i64 [ undef, %abody.preheader ], [ %sub_asum.1, %abody ]
  %storemerge10120.unr = phi i64 [ %sub_klast, %abody.preheader ], [ %sub_av1.1, %abody ]
  %sub_acarry117119.unr = phi i64 [ 1, %abody.preheader ], [ %sub_acarry.1, %abody ]
  %lcmp.mod416.not = icmp eq i64 %xtraiter415, 0
  br i1 %lcmp.mod416.not, label %adone, label %abody.epil

abody.epil:                                       ; preds = %adone.unr-lcssa
  %sub_adp.epil = getelementptr inbounds i8, ptr %sub_d, i64 %storemerge10120.unr
  %sub_ad.epil = load i8, ptr %sub_adp.epil, align 1
  %sub_az.epil = zext i8 %sub_ad.epil to i64
  %sub_asum.epil = add nuw nsw i64 %sub_acarry117119.unr, %sub_az.epil
  %sub_adig.epil = urem i64 %sub_asum.epil, 10
  %sub_adig8.epil = trunc i64 %sub_adig.epil to i8
  store i8 %sub_adig8.epil, ptr %sub_adp.epil, align 1
  br label %adone

adone:                                            ; preds = %adone.unr-lcssa, %abody.epil
  %sub_asum.lcssa = phi i64 [ %sub_asum.lcssa.ph, %adone.unr-lcssa ], [ %sub_asum.epil, %abody.epil ]
  %sub_cfnz.not = icmp ult i64 %sub_asum.lcssa, 10
  br i1 %sub_cfnz.not, label %delta_rup, label %cf_set

cf_set:                                           ; preds = %adone
  store i8 1, ptr %sub_d, align 8
  %sub_cfzmore122 = icmp sgt i64 %sub_kval, 1
  br i1 %sub_cfzmore122, label %zbody.preheader, label %delta_rup

zbody.preheader:                                  ; preds = %cf_set
  call void @llvm.memset.p0.i64(ptr nonnull align 1 %scevgep178, i8 0, i64 %sub_klast, i1 false)
  br label %delta_rup

delta_rup:                                        ; preds = %cf_set.thread, %zbody.preheader, %cf_set, %adone
  %sub_cfnz190 = phi i1 [ true, %zbody.preheader ], [ true, %cf_set ], [ false, %adone ], [ true, %cf_set.thread ]
  %sub_c9more124 = icmp sgt i64 %sub_tidx, 0
  br i1 %sub_c9more124, label %iter.check274, label %cmp_loop

iter.check274:                                    ; preds = %delta_rup
  %min.iters.check272 = icmp ult i64 %sub_tidx, 8
  br i1 %min.iters.check272, label %c9body.preheader, label %vector.main.loop.iter.check276

vector.main.loop.iter.check276:                   ; preds = %iter.check274
  %min.iters.check275 = icmp ult i64 %sub_tidx, 32
  br i1 %min.iters.check275, label %vec.epilog.ph289, label %vector.ph277

vector.ph277:                                     ; preds = %vector.main.loop.iter.check276
  %n.vec279 = and i64 %sub_tidx, 9223372036854775776
  br label %vector.body281

vector.body281:                                   ; preds = %vector.body281, %vector.ph277
  %index282 = phi i64 [ 0, %vector.ph277 ], [ %index.next285, %vector.body281 ]
  %31 = getelementptr inbounds i8, ptr %sub_dig, i64 %index282
  %32 = getelementptr inbounds i8, ptr %31, i64 16
  %wide.load283 = load <16 x i8>, ptr %31, align 8
  %wide.load284 = load <16 x i8>, ptr %32, align 8
  %33 = sub <16 x i8> <i8 9, i8 9, i8 9, i8 9, i8 9, i8 9, i8 9, i8 9, i8 9, i8 9, i8 9, i8 9, i8 9, i8 9, i8 9, i8 9>, %wide.load283
  %34 = sub <16 x i8> <i8 9, i8 9, i8 9, i8 9, i8 9, i8 9, i8 9, i8 9, i8 9, i8 9, i8 9, i8 9, i8 9, i8 9, i8 9, i8 9>, %wide.load284
  %35 = getelementptr inbounds i8, ptr %sub_delta, i64 %index282
  %36 = getelementptr inbounds i8, ptr %35, i64 16
  store <16 x i8> %33, ptr %35, align 8
  store <16 x i8> %34, ptr %36, align 8
  %index.next285 = add nuw i64 %index282, 32
  %37 = icmp eq i64 %index.next285, %n.vec279
  br i1 %37, label %middle.block271, label %vector.body281, !llvm.loop !52

middle.block271:                                  ; preds = %vector.body281
  %cmp.n280 = icmp eq i64 %sub_tidx, %n.vec279
  br i1 %cmp.n280, label %cadd1, label %vec.epilog.iter.check288

vec.epilog.iter.check288:                         ; preds = %middle.block271
  %n.vec.remaining290 = and i64 %sub_tidx, 24
  %min.epilog.iters.check291 = icmp eq i64 %n.vec.remaining290, 0
  br i1 %min.epilog.iters.check291, label %c9body.preheader, label %vec.epilog.ph289

vec.epilog.ph289:                                 ; preds = %vector.main.loop.iter.check276, %vec.epilog.iter.check288
  %vec.epilog.resume.val292 = phi i64 [ %n.vec279, %vec.epilog.iter.check288 ], [ 0, %vector.main.loop.iter.check276 ]
  %n.vec294 = and i64 %sub_tidx, 9223372036854775800
  br label %vec.epilog.vector.body297

vec.epilog.vector.body297:                        ; preds = %vec.epilog.vector.body297, %vec.epilog.ph289
  %index298 = phi i64 [ %vec.epilog.resume.val292, %vec.epilog.ph289 ], [ %index.next300, %vec.epilog.vector.body297 ]
  %38 = getelementptr inbounds i8, ptr %sub_dig, i64 %index298
  %wide.load299 = load <8 x i8>, ptr %38, align 8
  %39 = sub <8 x i8> <i8 9, i8 9, i8 9, i8 9, i8 9, i8 9, i8 9, i8 9>, %wide.load299
  %40 = getelementptr inbounds i8, ptr %sub_delta, i64 %index298
  store <8 x i8> %39, ptr %40, align 8
  %index.next300 = add nuw i64 %index298, 8
  %41 = icmp eq i64 %index.next300, %n.vec294
  br i1 %41, label %vec.epilog.middle.block286, label %vec.epilog.vector.body297, !llvm.loop !53

vec.epilog.middle.block286:                       ; preds = %vec.epilog.vector.body297
  %cmp.n296 = icmp eq i64 %sub_tidx, %n.vec294
  br i1 %cmp.n296, label %cadd1, label %c9body.preheader

c9body.preheader:                                 ; preds = %iter.check274, %vec.epilog.iter.check288, %vec.epilog.middle.block286
  %storemerge12125.ph = phi i64 [ 0, %iter.check274 ], [ %n.vec279, %vec.epilog.iter.check288 ], [ %n.vec294, %vec.epilog.middle.block286 ]
  br label %c9body

c9body:                                           ; preds = %c9body.preheader, %c9body
  %storemerge12125 = phi i64 [ %sub_cv3, %c9body ], [ %storemerge12125.ph, %c9body.preheader ]
  %sub_cp2 = getelementptr inbounds i8, ptr %sub_dig, i64 %storemerge12125
  %sub_cch2 = load i8, ptr %sub_cp2, align 1
  %sub_c9 = sub i8 9, %sub_cch2
  %sub_cdp2 = getelementptr inbounds i8, ptr %sub_delta, i64 %storemerge12125
  store i8 %sub_c9, ptr %sub_cdp2, align 1
  %sub_cv3 = add nuw nsw i64 %storemerge12125, 1
  %exitcond179.not = icmp eq i64 %sub_cv3, %sub_tidx
  br i1 %exitcond179.not, label %cadd1, label %c9body, !llvm.loop !54

cadd1:                                            ; preds = %c9body, %vec.epilog.middle.block286, %middle.block271
  br i1 %sub_c9more124, label %abody2.preheader, label %cmp_loop

abody2.preheader:                                 ; preds = %cadd1
  %.neg424 = add i64 %sub_kval, 1
  %xtraiter420 = and i64 %sub_tidx, 1
  %42 = icmp eq i64 %sub_Dv, %.neg424
  br i1 %42, label %delta_cmp.loopexit.unr-lcssa, label %abody2.preheader.new

abody2.preheader.new:                             ; preds = %abody2.preheader
  %unroll_iter422 = and i64 %sub_tidx, 9223372036854775806
  br label %abody2

abody2:                                           ; preds = %abody2, %abody2.preheader.new
  %storemerge13130 = phi i64 [ 0, %abody2.preheader.new ], [ %sub_av3.1, %abody2 ]
  %sub_acarry2127129 = phi i64 [ 1, %abody2.preheader.new ], [ %sub_acarry2.1, %abody2 ]
  %niter423 = phi i64 [ 0, %abody2.preheader.new ], [ %niter423.next.1, %abody2 ]
  %sub_adp2 = getelementptr inbounds i8, ptr %sub_delta, i64 %storemerge13130
  %sub_ad2 = load i8, ptr %sub_adp2, align 2
  %sub_az2 = zext i8 %sub_ad2 to i64
  %sub_asum2 = add nuw nsw i64 %sub_acarry2127129, %sub_az2
  %sub_adig2 = urem i64 %sub_asum2, 10
  %sub_adig82 = trunc i64 %sub_adig2 to i8
  store i8 %sub_adig82, ptr %sub_adp2, align 2
  %sub_acarry2 = udiv i64 %sub_asum2, 10
  %sub_av3 = or disjoint i64 %storemerge13130, 1
  %sub_adp2.1 = getelementptr inbounds i8, ptr %sub_delta, i64 %sub_av3
  %sub_ad2.1 = load i8, ptr %sub_adp2.1, align 1
  %sub_az2.1 = zext i8 %sub_ad2.1 to i64
  %sub_asum2.1 = add nuw nsw i64 %sub_acarry2, %sub_az2.1
  %sub_adig2.1 = urem i64 %sub_asum2.1, 10
  %sub_adig82.1 = trunc i64 %sub_adig2.1 to i8
  store i8 %sub_adig82.1, ptr %sub_adp2.1, align 1
  %sub_acarry2.1 = udiv i64 %sub_asum2.1, 10
  %sub_av3.1 = add nuw nsw i64 %storemerge13130, 2
  %niter423.next.1 = add i64 %niter423, 2
  %niter423.ncmp.1 = icmp eq i64 %niter423.next.1, %unroll_iter422
  br i1 %niter423.ncmp.1, label %delta_cmp.loopexit.unr-lcssa, label %abody2

delta_cmp.loopexit.unr-lcssa:                     ; preds = %abody2, %abody2.preheader
  %storemerge13130.unr = phi i64 [ 0, %abody2.preheader ], [ %sub_av3.1, %abody2 ]
  %sub_acarry2127129.unr = phi i64 [ 1, %abody2.preheader ], [ %sub_acarry2.1, %abody2 ]
  %lcmp.mod421.not = icmp eq i64 %xtraiter420, 0
  br i1 %lcmp.mod421.not, label %delta_cmp, label %abody2.epil

abody2.epil:                                      ; preds = %delta_cmp.loopexit.unr-lcssa
  %sub_adp2.epil = getelementptr inbounds i8, ptr %sub_delta, i64 %storemerge13130.unr
  %sub_ad2.epil = load i8, ptr %sub_adp2.epil, align 1
  %sub_az2.epil = zext i8 %sub_ad2.epil to i64
  %sub_asum2.epil = add nuw nsw i64 %sub_acarry2127129.unr, %sub_az2.epil
  %sub_adig2.epil = urem i64 %sub_asum2.epil, 10
  %sub_adig82.epil = trunc i64 %sub_adig2.epil to i8
  store i8 %sub_adig82.epil, ptr %sub_adp2.epil, align 1
  br label %delta_cmp

delta_cmp:                                        ; preds = %abody2.epil, %delta_cmp.loopexit.unr-lcssa, %ldone
  %sub_cfnz138 = phi i1 [ false, %ldone ], [ %sub_cfnz190, %delta_cmp.loopexit.unr-lcssa ], [ %sub_cfnz190, %abody2.epil ]
  %sub_delta_src = phi ptr [ %sub_dig, %ldone ], [ %sub_delta, %delta_cmp.loopexit.unr-lcssa ], [ %sub_delta, %abody2.epil ]
  %sub_big = icmp sgt i64 %sub_tidx, 751
  br i1 %sub_big, label %iter.check234, label %cmp_loop

iter.check234:                                    ; preds = %delta_cmp
  %43 = sub i64 %2, %sub_kval
  %min.iters.check232 = icmp ult i64 %43, 8
  br i1 %min.iters.check232, label %hibody.preheader, label %vector.main.loop.iter.check236

vector.main.loop.iter.check236:                   ; preds = %iter.check234
  %min.iters.check235 = icmp ult i64 %43, 32
  br i1 %min.iters.check235, label %vec.epilog.ph254, label %vector.ph237

vector.ph237:                                     ; preds = %vector.main.loop.iter.check236
  %n.vec239 = and i64 %43, -32
  br label %vector.body241

vector.body241:                                   ; preds = %vector.body241, %vector.ph237
  %index242 = phi i64 [ 0, %vector.ph237 ], [ %index.next248, %vector.body241 ]
  %vec.phi243 = phi <16 x i1> [ zeroinitializer, %vector.ph237 ], [ %49, %vector.body241 ]
  %vec.phi244 = phi <16 x i1> [ zeroinitializer, %vector.ph237 ], [ %50, %vector.body241 ]
  %offset.idx = sub i64 %sub_tidx1, %index242
  %44 = getelementptr inbounds i8, ptr %sub_delta_src, i64 %offset.idx
  %45 = getelementptr inbounds i8, ptr %44, i64 -15
  %46 = getelementptr inbounds i8, ptr %44, i64 -31
  %wide.load245 = load <16 x i8>, ptr %45, align 1
  %reverse = shufflevector <16 x i8> %wide.load245, <16 x i8> poison, <16 x i32> <i32 15, i32 14, i32 13, i32 12, i32 11, i32 10, i32 9, i32 8, i32 7, i32 6, i32 5, i32 4, i32 3, i32 2, i32 1, i32 0>
  %wide.load246 = load <16 x i8>, ptr %46, align 1
  %reverse247 = shufflevector <16 x i8> %wide.load246, <16 x i8> poison, <16 x i32> <i32 15, i32 14, i32 13, i32 12, i32 11, i32 10, i32 9, i32 8, i32 7, i32 6, i32 5, i32 4, i32 3, i32 2, i32 1, i32 0>
  %47 = icmp ne <16 x i8> %reverse, zeroinitializer
  %48 = icmp ne <16 x i8> %reverse247, zeroinitializer
  %49 = or <16 x i1> %vec.phi243, %47
  %50 = or <16 x i1> %vec.phi244, %48
  %index.next248 = add nuw i64 %index242, 32
  %51 = icmp eq i64 %index.next248, %n.vec239
  br i1 %51, label %middle.block231, label %vector.body241, !llvm.loop !55

middle.block231:                                  ; preds = %vector.body241
  %bin.rdx249 = or <16 x i1> %50, %49
  %52 = bitcast <16 x i1> %bin.rdx249 to i16
  %53 = icmp ne i16 %52, 0
  %cmp.n240 = icmp eq i64 %43, %n.vec239
  br i1 %cmp.n240, label %cmp_main, label %vec.epilog.iter.check253

vec.epilog.iter.check253:                         ; preds = %middle.block231
  %ind.end260 = sub i64 %sub_tidx1, %n.vec239
  %n.vec.remaining255 = and i64 %43, 24
  %min.epilog.iters.check256 = icmp eq i64 %n.vec.remaining255, 0
  br i1 %min.epilog.iters.check256, label %hibody.preheader, label %vec.epilog.ph254

vec.epilog.ph254:                                 ; preds = %vector.main.loop.iter.check236, %vec.epilog.iter.check253
  %bc.merge.rdx250 = phi i1 [ false, %vector.main.loop.iter.check236 ], [ %53, %vec.epilog.iter.check253 ]
  %vec.epilog.resume.val257 = phi i64 [ 0, %vector.main.loop.iter.check236 ], [ %n.vec239, %vec.epilog.iter.check253 ]
  %n.vec259 = and i64 %43, -8
  %ind.end = sub i64 %sub_tidx1, %n.vec259
  %54 = insertelement <8 x i1> <i1 poison, i1 false, i1 false, i1 false, i1 false, i1 false, i1 false, i1 false>, i1 %bc.merge.rdx250, i64 0
  %invariant.gep441 = getelementptr i8, ptr %sub_delta_src, i64 -7
  br label %vec.epilog.vector.body263

vec.epilog.vector.body263:                        ; preds = %vec.epilog.vector.body263, %vec.epilog.ph254
  %index264 = phi i64 [ %vec.epilog.resume.val257, %vec.epilog.ph254 ], [ %index.next269, %vec.epilog.vector.body263 ]
  %vec.phi265 = phi <8 x i1> [ %54, %vec.epilog.ph254 ], [ %56, %vec.epilog.vector.body263 ]
  %offset.idx266 = sub i64 %sub_tidx1, %index264
  %gep442 = getelementptr i8, ptr %invariant.gep441, i64 %offset.idx266
  %wide.load267 = load <8 x i8>, ptr %gep442, align 1
  %reverse268 = shufflevector <8 x i8> %wide.load267, <8 x i8> poison, <8 x i32> <i32 7, i32 6, i32 5, i32 4, i32 3, i32 2, i32 1, i32 0>
  %55 = icmp ne <8 x i8> %reverse268, zeroinitializer
  %56 = or <8 x i1> %vec.phi265, %55
  %index.next269 = add nuw i64 %index264, 8
  %57 = icmp eq i64 %index.next269, %n.vec259
  br i1 %57, label %vec.epilog.middle.block251, label %vec.epilog.vector.body263, !llvm.loop !56

vec.epilog.middle.block251:                       ; preds = %vec.epilog.vector.body263
  %58 = bitcast <8 x i1> %56 to i8
  %59 = icmp ne i8 %58, 0
  %cmp.n262 = icmp eq i64 %43, %n.vec259
  br i1 %cmp.n262, label %cmp_main, label %hibody.preheader

hibody.preheader:                                 ; preds = %iter.check234, %vec.epilog.iter.check253, %vec.epilog.middle.block251
  %storemerge14135.ph = phi i64 [ %sub_tidx1, %iter.check234 ], [ %ind.end260, %vec.epilog.iter.check253 ], [ %ind.end, %vec.epilog.middle.block251 ]
  %sub_hnew132134.ph = phi i1 [ false, %iter.check234 ], [ %53, %vec.epilog.iter.check253 ], [ %59, %vec.epilog.middle.block251 ]
  br label %hibody

hibody:                                           ; preds = %hibody.preheader, %hibody
  %storemerge14135 = phi i64 [ %sub_hv1, %hibody ], [ %storemerge14135.ph, %hibody.preheader ]
  %sub_hnew132134 = phi i1 [ %sub_hnew, %hibody ], [ %sub_hnew132134.ph, %hibody.preheader ]
  %sub_hp = getelementptr inbounds i8, ptr %sub_delta_src, i64 %storemerge14135
  %sub_hch = load i8, ptr %sub_hp, align 1
  %sub_hnz = icmp ne i8 %sub_hch, 0
  %sub_hnew = or i1 %sub_hnew132134, %sub_hnz
  %sub_hv1 = add nsw i64 %storemerge14135, -1
  %sub_hmore = icmp ugt i64 %storemerge14135, 751
  br i1 %sub_hmore, label %hibody, label %cmp_main, !llvm.loop !57

cmp_main:                                         ; preds = %hibody, %vec.epilog.middle.block251, %middle.block231
  %sub_hnew.lcssa = phi i1 [ %53, %middle.block231 ], [ %59, %vec.epilog.middle.block251 ], [ %sub_hnew, %hibody ]
  br i1 %sub_hnew.lcssa, label %knext, label %cmp_loop

cmp_loop:                                         ; preds = %delta_rup, %cadd1, %delta_cmp, %cmp_main
  %sub_delta_src199 = phi ptr [ %sub_delta_src, %delta_cmp ], [ %sub_delta_src, %cmp_main ], [ %sub_delta, %cadd1 ], [ %sub_delta, %delta_rup ]
  %sub_cfnz138198 = phi i1 [ %sub_cfnz138, %delta_cmp ], [ %sub_cfnz138, %cmp_main ], [ %sub_cfnz190, %cadd1 ], [ %sub_cfnz190, %delta_rup ]
  br label %cbody

cmploop:                                          ; preds = %cbody
  %sub_cmore.not = icmp eq i64 %sub_cmpc137, 0
  br i1 %sub_cmore.not, label %emit, label %cbody.1

cbody.1:                                          ; preds = %cmploop
  %sub_cmpc1 = add nsw i64 %sub_cmpc137, -1
  %sub_cp.1 = getelementptr inbounds i8, ptr %sub_delta_src199, i64 %sub_cmpc1
  %sub_cch_raw.1 = load i8, ptr %sub_cp.1, align 1
  %sub_inrange.1.not = icmp sgt i64 %sub_cmpc137, %sub_tidx
  %sub_cch.1 = select i1 %sub_inrange.1.not, i8 0, i8 %sub_cch_raw.1
  %sub_bp.1 = getelementptr inbounds i8, ptr @archx_sub_bnd, i64 %sub_cmpc1
  %sub_bch.1 = load i8, ptr %sub_bp.1, align 1
  %sub_cne.not.not.1 = icmp eq i8 %sub_cch.1, %sub_bch.1
  br i1 %sub_cne.not.not.1, label %cmploop.1, label %cmp_done

cmploop.1:                                        ; preds = %cbody.1
  %sub_cmpc1.1 = add nsw i64 %sub_cmpc137, -2
  br label %cbody

cbody:                                            ; preds = %cmploop.1, %cmp_loop
  %sub_cmpc137 = phi i64 [ 750, %cmp_loop ], [ %sub_cmpc1.1, %cmploop.1 ]
  %sub_cp = getelementptr inbounds i8, ptr %sub_delta_src199, i64 %sub_cmpc137
  %sub_cch_raw = load i8, ptr %sub_cp, align 1
  %sub_inrange = icmp slt i64 %sub_cmpc137, %sub_tidx
  %sub_cch = select i1 %sub_inrange, i8 %sub_cch_raw, i8 0
  %sub_bp = getelementptr inbounds i8, ptr @archx_sub_bnd, i64 %sub_cmpc137
  %sub_bch = load i8, ptr %sub_bp, align 2
  %sub_cne.not.not = icmp eq i8 %sub_cch, %sub_bch
  br i1 %sub_cne.not.not, label %cmploop, label %cmp_done

cmp_done:                                         ; preds = %cbody.1, %cbody
  %sub_cch.lcssa = phi i8 [ %sub_cch, %cbody ], [ %sub_cch.1, %cbody.1 ]
  %sub_bch.lcssa = phi i8 [ %sub_bch, %cbody ], [ %sub_bch.1, %cbody.1 ]
  %sub_cgt = icmp sgt i8 %sub_cch.lcssa, %sub_bch.lcssa
  %sub_kv1 = add i64 %sub_kval, 1
  %sub_kmore = icmp slt i64 %sub_kv1, 18
  %60 = and i1 %sub_kmore, %sub_cgt
  br i1 %60, label %kloop.backedge, label %emit

knext:                                            ; preds = %cmp_main
  %sub_kv1.old = add i64 %sub_kval, 1
  %sub_kmore.old = icmp slt i64 %sub_kv1.old, 18
  br i1 %sub_kmore.old, label %kloop.backedge, label %emit

kloop.backedge:                                   ; preds = %knext, %cmp_done
  %sub_kval.be = phi i64 [ %sub_kv1.old, %knext ], [ %sub_kv1, %cmp_done ]
  br label %kloop

emit:                                             ; preds = %knext, %cmp_done, %cmploop
  %sub_cfnz138197 = phi i1 [ %sub_cfnz138198, %cmploop ], [ %sub_cfnz138198, %cmp_done ], [ %sub_cfnz138, %knext ]
  %sub_Ekv1.neg = sext i1 %sub_cfnz138197 to i64
  %reass.sub = sub i64 %sub_Ekv1.neg, %sub_Dv
  %sub_Ek.neg = add i64 %reass.sub, 1075
  %sub_sgn = icmp slt i64 %bits, 0
  br i1 %sub_sgn, label %em_sign, label %em_digits

em_sign:                                          ; preds = %emit
  store i8 45, ptr %buf, align 1
  br label %em_digits

em_digits:                                        ; preds = %em_sign, %emit
  %sub_op0 = phi i64 [ 1, %em_sign ], [ 0, %emit ]
  %sub_d0 = load i8, ptr %sub_d, align 8
  %sub_d0c = add i8 %sub_d0, 48
  %sub_opp0 = getelementptr inbounds i8, ptr %buf, i64 %sub_op0
  store i8 %sub_d0c, ptr %sub_opp0, align 1
  %sub_opi1 = add nuw nsw i64 %sub_op0, 1
  %sub_kgt1 = icmp sgt i64 %sub_kval, 1
  br i1 %sub_kgt1, label %em_dot, label %em_exp

em_dot:                                           ; preds = %em_digits
  %sub_dotp = getelementptr inbounds i8, ptr %buf, i64 %sub_opi1
  store i8 46, ptr %sub_dotp, align 1
  %sub_opi2 = or disjoint i64 %sub_op0, 2
  %61 = add nsw i64 %sub_kval, -1
  %min.iters.check371 = icmp ult i64 %sub_kval, 33
  br i1 %min.iters.check371, label %edbody.preheader, label %vector.ph372

vector.ph372:                                     ; preds = %em_dot
  %n.vec374 = and i64 %61, -32
  %ind.end375 = or disjoint i64 %n.vec374, 1
  %ind.end377 = or disjoint i64 %sub_opi2, %n.vec374
  br label %vector.body380

vector.body380:                                   ; preds = %vector.body380, %vector.ph372
  %index381 = phi i64 [ 0, %vector.ph372 ], [ %index.next386, %vector.body380 ]
  %offset.idx382 = or disjoint i64 %sub_opi2, %index381
  %offset.idx383 = or disjoint i64 %index381, 1
  %62 = getelementptr inbounds i8, ptr %sub_d, i64 %offset.idx383
  %63 = getelementptr inbounds i8, ptr %62, i64 16
  %wide.load384 = load <16 x i8>, ptr %62, align 1
  %wide.load385 = load <16 x i8>, ptr %63, align 1
  %64 = add <16 x i8> %wide.load384, <i8 48, i8 48, i8 48, i8 48, i8 48, i8 48, i8 48, i8 48, i8 48, i8 48, i8 48, i8 48, i8 48, i8 48, i8 48, i8 48>
  %65 = add <16 x i8> %wide.load385, <i8 48, i8 48, i8 48, i8 48, i8 48, i8 48, i8 48, i8 48, i8 48, i8 48, i8 48, i8 48, i8 48, i8 48, i8 48, i8 48>
  %66 = getelementptr inbounds i8, ptr %buf, i64 %offset.idx382
  %67 = getelementptr inbounds i8, ptr %66, i64 16
  store <16 x i8> %64, ptr %66, align 1
  store <16 x i8> %65, ptr %67, align 1
  %index.next386 = add nuw i64 %index381, 32
  %68 = icmp eq i64 %index.next386, %n.vec374
  br i1 %68, label %middle.block370, label %vector.body380, !llvm.loop !58

middle.block370:                                  ; preds = %vector.body380
  %cmp.n379 = icmp eq i64 %61, %n.vec374
  br i1 %cmp.n379, label %em_exp, label %edbody.preheader

edbody.preheader:                                 ; preds = %em_dot, %middle.block370
  %storemerge15156.ph = phi i64 [ 1, %em_dot ], [ %ind.end375, %middle.block370 ]
  %sub_edoi1154155.ph = phi i64 [ %sub_opi2, %em_dot ], [ %ind.end377, %middle.block370 ]
  br label %edbody

edbody:                                           ; preds = %edbody.preheader, %edbody
  %storemerge15156 = phi i64 [ %sub_edv1, %edbody ], [ %storemerge15156.ph, %edbody.preheader ]
  %sub_edoi1154155 = phi i64 [ %sub_edoi1, %edbody ], [ %sub_edoi1154155.ph, %edbody.preheader ]
  %sub_edp = getelementptr inbounds i8, ptr %sub_d, i64 %storemerge15156
  %sub_edch = load i8, ptr %sub_edp, align 1
  %sub_edchc = add i8 %sub_edch, 48
  %sub_edop = getelementptr inbounds i8, ptr %buf, i64 %sub_edoi1154155
  store i8 %sub_edchc, ptr %sub_edop, align 1
  %sub_edoi1 = add i64 %sub_edoi1154155, 1
  %sub_edv1 = add nuw nsw i64 %storemerge15156, 1
  %exitcond181.not = icmp eq i64 %sub_edv1, %sub_kval
  br i1 %exitcond181.not, label %em_exp, label %edbody, !llvm.loop !59

em_exp:                                           ; preds = %edbody, %middle.block370, %em_digits
  %sub_ope = phi i64 [ %sub_opi1, %em_digits ], [ %ind.end377, %middle.block370 ], [ %sub_edoi1, %edbody ]
  %sub_ep1 = getelementptr inbounds i8, ptr %buf, i64 %sub_ope
  store i8 101, ptr %sub_ep1, align 1
  %69 = getelementptr i8, ptr %buf, i64 %sub_ope
  %sub_ep2 = getelementptr i8, ptr %69, i64 1
  store i8 45, ptr %sub_ep2, align 1
  %sub_x1 = udiv i64 %sub_Ek.neg, 100
  %70 = trunc i64 %sub_x1 to i8
  %sub_x1t = add i8 %70, 48
  %sub_x2 = udiv i64 %sub_Ek.neg, 10
  %sub_x2m = urem i64 %sub_x2, 10
  %71 = trunc i64 %sub_x2m to i8
  %sub_x2t = or disjoint i8 %71, 48
  %sub_x3 = urem i64 %sub_Ek.neg, 10
  %72 = trunc i64 %sub_x3 to i8
  %sub_x3t = or disjoint i8 %72, 48
  %73 = getelementptr i8, ptr %buf, i64 %sub_ope
  %sub_oxp = getelementptr i8, ptr %73, i64 2
  store i8 %sub_x1t, ptr %sub_oxp, align 1
  %74 = getelementptr i8, ptr %buf, i64 %sub_ope
  %sub_oxp2 = getelementptr i8, ptr %74, i64 3
  store i8 %sub_x2t, ptr %sub_oxp2, align 1
  %75 = getelementptr i8, ptr %buf, i64 %sub_ope
  %sub_oxp3 = getelementptr i8, ptr %75, i64 4
  store i8 %sub_x3t, ptr %sub_oxp3, align 1
  %sub_ox3a = add i64 %sub_ope, 5
  %sub_np = getelementptr inbounds i8, ptr %buf, i64 %sub_ox3a
  store i8 0, ptr %sub_np, align 1
  br label %common.ret

gbody.preheader:                                  ; preds = %chk_sub
  %tmp = alloca [64 x i8], align 8
  %digs = alloca [32 x i8], align 8
  br label %gbody

gbody:                                            ; preds = %gbody.preheader, %gbody
  %gmid12126 = phi i64 [ %gmid120, %gbody ], [ 1, %gbody.preheader ]
  %gmid2325 = phi i64 [ %gmid22, %gbody ], [ 17, %gbody.preheader ]
  %gsum = add i64 %gmid2325, %gmid12126
  %gmid = lshr i64 %gsum, 1
  %gp32 = trunc i64 %gmid to i32
  %gn = tail call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf, ptr nonnull dereferenceable(1) @.fmt.gprec, i32 %gp32, double %x)
  %gb = tail call double @strtod(ptr nocapture nonnull %buf, ptr null)
  %geq = fcmp oeq double %gb, %x
  %gmid1 = add nuw i64 %gmid, 1
  %gmid22 = select i1 %geq, i64 %gmid, i64 %gmid2325
  %gmid120 = select i1 %geq, i64 %gmid12126, i64 %gmid1
  %gless = icmp slt i64 %gmid120, %gmid22
  br i1 %gless, label %gbody, label %gdone

gdone:                                            ; preds = %gbody
  %gp32f = trunc i64 %gmid120 to i32
  %gnf = tail call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf, ptr nonnull dereferenceable(1) @.fmt.gprec, i32 %gp32f, double %x)
  %n = sext i32 %gnf to i64
  %more33 = icmp sgt i32 %gnf, 0
  br i1 %more33, label %scan_e_body.preheader, label %maybe_sci

scan_e_body.preheader:                            ; preds = %gdone
  %xtraiter = and i64 %n, 1
  %76 = icmp eq i32 %gnf, 1
  br i1 %76, label %chk_dot.unr-lcssa, label %scan_e_body.preheader.new

scan_e_body.preheader.new:                        ; preds = %scan_e_body.preheader
  %unroll_iter = and i64 %n, 2147483646
  br label %scan_e_body

scan_e_body:                                      ; preds = %scan_e_body, %scan_e_body.preheader.new
  %iv13036 = phi i64 [ 0, %scan_e_body.preheader.new ], [ %iv1.1, %scan_e_body ]
  %new3135 = phi i1 [ false, %scan_e_body.preheader.new ], [ %new.1, %scan_e_body ]
  %newidx3234 = phi i64 [ 0, %scan_e_body.preheader.new ], [ %newidx.1, %scan_e_body ]
  %niter = phi i64 [ 0, %scan_e_body.preheader.new ], [ %niter.next.1, %scan_e_body ]
  %cp = getelementptr inbounds i8, ptr %buf, i64 %iv13036
  %ch = load i8, ptr %cp, align 1
  %77 = and i8 %ch, -33
  %is_either = icmp eq i8 %77, 69
  %oldnot = xor i1 %new3135, true
  %first = and i1 %is_either, %oldnot
  %newidx = select i1 %first, i64 %iv13036, i64 %newidx3234
  %new = or i1 %new3135, %is_either
  %iv1 = or disjoint i64 %iv13036, 1
  %cp.1 = getelementptr inbounds i8, ptr %buf, i64 %iv1
  %ch.1 = load i8, ptr %cp.1, align 1
  %78 = and i8 %ch.1, -33
  %is_either.1 = icmp eq i8 %78, 69
  %oldnot.1 = xor i1 %new, true
  %first.1 = and i1 %is_either.1, %oldnot.1
  %newidx.1 = select i1 %first.1, i64 %iv1, i64 %newidx
  %new.1 = or i1 %new, %is_either.1
  %iv1.1 = add nuw nsw i64 %iv13036, 2
  %niter.next.1 = add i64 %niter, 2
  %niter.ncmp.1 = icmp eq i64 %niter.next.1, %unroll_iter
  br i1 %niter.ncmp.1, label %chk_dot.unr-lcssa, label %scan_e_body

chk_dot.unr-lcssa:                                ; preds = %scan_e_body, %scan_e_body.preheader
  %newidx.lcssa.ph = phi i64 [ undef, %scan_e_body.preheader ], [ %newidx.1, %scan_e_body ]
  %new.lcssa.ph = phi i1 [ undef, %scan_e_body.preheader ], [ %new.1, %scan_e_body ]
  %iv13036.unr = phi i64 [ 0, %scan_e_body.preheader ], [ %iv1.1, %scan_e_body ]
  %new3135.unr = phi i1 [ false, %scan_e_body.preheader ], [ %new.1, %scan_e_body ]
  %newidx3234.unr = phi i64 [ 0, %scan_e_body.preheader ], [ %newidx.1, %scan_e_body ]
  %lcmp.mod.not = icmp eq i64 %xtraiter, 0
  br i1 %lcmp.mod.not, label %chk_dot, label %scan_e_body.epil

scan_e_body.epil:                                 ; preds = %chk_dot.unr-lcssa
  %cp.epil = getelementptr inbounds i8, ptr %buf, i64 %iv13036.unr
  %ch.epil = load i8, ptr %cp.epil, align 1
  %79 = and i8 %ch.epil, -33
  %is_either.epil = icmp eq i8 %79, 69
  %oldnot.epil = xor i1 %new3135.unr, true
  %first.epil = and i1 %is_either.epil, %oldnot.epil
  %newidx.epil = select i1 %first.epil, i64 %iv13036.unr, i64 %newidx3234.unr
  %new.epil = or i1 %new3135.unr, %is_either.epil
  br label %chk_dot

chk_dot:                                          ; preds = %chk_dot.unr-lcssa, %scan_e_body.epil
  %newidx.lcssa = phi i64 [ %newidx.lcssa.ph, %chk_dot.unr-lcssa ], [ %newidx.epil, %scan_e_body.epil ]
  %new.lcssa = phi i1 [ %new.lcssa.ph, %chk_dot.unr-lcssa ], [ %new.epil, %scan_e_body.epil ]
  br i1 %new.lcssa, label %sci_parse, label %dot_scan_init

dot_scan_init:                                    ; preds = %chk_dot
  br i1 %more33, label %iter.check, label %maybe_sci

iter.check:                                       ; preds = %dot_scan_init
  %min.iters.check = icmp ult i32 %gnf, 8
  br i1 %min.iters.check, label %scan_dot_body.preheader, label %vector.main.loop.iter.check

vector.main.loop.iter.check:                      ; preds = %iter.check
  %min.iters.check220 = icmp ult i32 %gnf, 32
  br i1 %min.iters.check220, label %vec.epilog.ph, label %vector.ph

vector.ph:                                        ; preds = %vector.main.loop.iter.check
  %n.vec = and i64 %n, 2147483616
  br label %vector.body

vector.body:                                      ; preds = %vector.body, %vector.ph
  %index = phi i64 [ 0, %vector.ph ], [ %index.next, %vector.body ]
  %vec.phi = phi <16 x i1> [ zeroinitializer, %vector.ph ], [ %84, %vector.body ]
  %vec.phi221 = phi <16 x i1> [ zeroinitializer, %vector.ph ], [ %85, %vector.body ]
  %80 = getelementptr inbounds i8, ptr %buf, i64 %index
  %81 = getelementptr inbounds i8, ptr %80, i64 16
  %wide.load = load <16 x i8>, ptr %80, align 1
  %wide.load222 = load <16 x i8>, ptr %81, align 1
  %82 = icmp eq <16 x i8> %wide.load, <i8 46, i8 46, i8 46, i8 46, i8 46, i8 46, i8 46, i8 46, i8 46, i8 46, i8 46, i8 46, i8 46, i8 46, i8 46, i8 46>
  %83 = icmp eq <16 x i8> %wide.load222, <i8 46, i8 46, i8 46, i8 46, i8 46, i8 46, i8 46, i8 46, i8 46, i8 46, i8 46, i8 46, i8 46, i8 46, i8 46, i8 46>
  %84 = or <16 x i1> %vec.phi, %82
  %85 = or <16 x i1> %vec.phi221, %83
  %index.next = add nuw i64 %index, 32
  %86 = icmp eq i64 %index.next, %n.vec
  br i1 %86, label %middle.block, label %vector.body, !llvm.loop !60

middle.block:                                     ; preds = %vector.body
  %bin.rdx = or <16 x i1> %85, %84
  %87 = bitcast <16 x i1> %bin.rdx to i16
  %88 = icmp ne i16 %87, 0
  %cmp.n = icmp eq i64 %n.vec, %n
  br i1 %cmp.n, label %dot_done, label %vec.epilog.iter.check

vec.epilog.iter.check:                            ; preds = %middle.block
  %n.vec.remaining = and i64 %n, 24
  %min.epilog.iters.check = icmp eq i64 %n.vec.remaining, 0
  br i1 %min.epilog.iters.check, label %scan_dot_body.preheader, label %vec.epilog.ph

vec.epilog.ph:                                    ; preds = %vector.main.loop.iter.check, %vec.epilog.iter.check
  %bc.merge.rdx = phi i1 [ false, %vector.main.loop.iter.check ], [ %88, %vec.epilog.iter.check ]
  %vec.epilog.resume.val = phi i64 [ 0, %vector.main.loop.iter.check ], [ %n.vec, %vec.epilog.iter.check ]
  %n.vec224 = and i64 %n, 2147483640
  %89 = insertelement <8 x i1> <i1 poison, i1 false, i1 false, i1 false, i1 false, i1 false, i1 false, i1 false>, i1 %bc.merge.rdx, i64 0
  br label %vec.epilog.vector.body

vec.epilog.vector.body:                           ; preds = %vec.epilog.vector.body, %vec.epilog.ph
  %index226 = phi i64 [ %vec.epilog.resume.val, %vec.epilog.ph ], [ %index.next229, %vec.epilog.vector.body ]
  %vec.phi227 = phi <8 x i1> [ %89, %vec.epilog.ph ], [ %92, %vec.epilog.vector.body ]
  %90 = getelementptr inbounds i8, ptr %buf, i64 %index226
  %wide.load228 = load <8 x i8>, ptr %90, align 1
  %91 = icmp eq <8 x i8> %wide.load228, <i8 46, i8 46, i8 46, i8 46, i8 46, i8 46, i8 46, i8 46>
  %92 = or <8 x i1> %vec.phi227, %91
  %index.next229 = add nuw i64 %index226, 8
  %93 = icmp eq i64 %index.next229, %n.vec224
  br i1 %93, label %vec.epilog.middle.block, label %vec.epilog.vector.body, !llvm.loop !61

vec.epilog.middle.block:                          ; preds = %vec.epilog.vector.body
  %94 = bitcast <8 x i1> %92 to i8
  %95 = icmp ne i8 %94, 0
  %cmp.n225 = icmp eq i64 %n.vec224, %n
  br i1 %cmp.n225, label %dot_done, label %scan_dot_body.preheader

scan_dot_body.preheader:                          ; preds = %iter.check, %vec.epilog.iter.check, %vec.epilog.middle.block
  %dv14146.ph = phi i64 [ 0, %iter.check ], [ %n.vec, %vec.epilog.iter.check ], [ %n.vec224, %vec.epilog.middle.block ]
  %dnew4345.ph = phi i1 [ false, %iter.check ], [ %88, %vec.epilog.iter.check ], [ %95, %vec.epilog.middle.block ]
  br label %scan_dot_body

scan_dot_body:                                    ; preds = %scan_dot_body.preheader, %scan_dot_body
  %dv14146 = phi i64 [ %dv1, %scan_dot_body ], [ %dv14146.ph, %scan_dot_body.preheader ]
  %dnew4345 = phi i1 [ %dnew, %scan_dot_body ], [ %dnew4345.ph, %scan_dot_body.preheader ]
  %dcp = getelementptr inbounds i8, ptr %buf, i64 %dv14146
  %dch = load i8, ptr %dcp, align 1
  %isdot = icmp eq i8 %dch, 46
  %dnew = or i1 %dnew4345, %isdot
  %dv1 = add nuw nsw i64 %dv14146, 1
  %exitcond162.not = icmp eq i64 %dv1, %n
  br i1 %exitcond162.not, label %dot_done, label %scan_dot_body, !llvm.loop !62

dot_done:                                         ; preds = %scan_dot_body, %vec.epilog.middle.block, %middle.block
  %dnew.lcssa = phi i1 [ %88, %middle.block ], [ %95, %vec.epilog.middle.block ], [ %dnew, %scan_dot_body ]
  br i1 %dnew.lcssa, label %common.ret, label %maybe_sci

maybe_sci:                                        ; preds = %gdone, %dot_scan_init, %dot_done
  %ch0 = load i8, ptr %buf, align 1
  %is_neg_char = icmp eq i8 %ch0, 45
  %sign_len = zext i1 %is_neg_char to i64
  %digits = sub nsw i64 %n, %sign_len
  %sci_needed = icmp sgt i64 %digits, 16
  br i1 %sci_needed, label %sci, label %append_dot0

sci:                                              ; preds = %maybe_sci
  br i1 %is_neg_char, label %sci_sign, label %sci_tail

sci_sign:                                         ; preds = %sci
  store i8 45, ptr %tmp, align 8
  br label %sci_tail

sci_tail:                                         ; preds = %sci_sign, %sci
  %96 = phi i64 [ 3, %sci_sign ], [ 2, %sci ]
  %dot_idx = phi i64 [ 2, %sci_sign ], [ 1, %sci ]
  %fsrc = getelementptr inbounds i8, ptr %buf, i64 %sign_len
  %fch = load i8, ptr %fsrc, align 1
  %fdst = getelementptr inbounds i8, ptr %tmp, i64 %sign_len
  store i8 %fch, ptr %fdst, align 1
  %dot_p = getelementptr inbounds i8, ptr %tmp, i64 %dot_idx
  store i8 46, ptr %dot_p, align 1
  %rem_digits = add nsw i64 %digits, -1
  %scevgep = getelementptr i8, ptr %tmp, i64 %96
  %scevgep163 = getelementptr i8, ptr %buf, i64 %dot_idx
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 1 dereferenceable(1) %scevgep, ptr noundef nonnull align 1 dereferenceable(1) %scevgep163, i64 %rem_digits, i1 false)
  %tens = udiv i64 %rem_digits, 10
  %ones = urem i64 %rem_digits, 10
  %97 = trunc i64 %tens to i8
  %tens_t = add i8 %97, 48
  %98 = trunc i64 %ones to i8
  %ones_t = or disjoint i8 %98, 48
  %99 = getelementptr i8, ptr %tmp, i64 %n
  %ep = getelementptr i8, ptr %99, i64 1
  store i8 101, ptr %ep, align 1
  %pp2 = getelementptr i8, ptr %99, i64 2
  store i8 43, ptr %pp2, align 1
  %tp2 = getelementptr i8, ptr %99, i64 3
  store i8 %tens_t, ptr %tp2, align 1
  %op2 = getelementptr i8, ptr %99, i64 4
  store i8 %ones_t, ptr %op2, align 1
  %np2 = getelementptr i8, ptr %99, i64 5
  store i8 0, ptr %np2, align 1
  %out_len = add nsw i64 %n, 5
  %copy_len = add nsw i64 %n, 6
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %buf, ptr nonnull align 8 %tmp, i64 %copy_len, i1 false)
  br label %common.ret

sci_parse:                                        ; preds = %chk_dot
  %ei1 = add i64 %newidx.lcssa, 1
  %pchp = getelementptr inbounds i8, ptr %buf, i64 %ei1
  %epch = load i8, ptr %pchp, align 1
  %expnegch = icmp eq i8 %epch, 45
  switch i8 %epch, label %exploop.preheader [
    i8 45, label %expsign
    i8 43, label %expsign
  ]

expsign:                                          ; preds = %sci_parse, %sci_parse
  %ei2 = add i64 %newidx.lcssa, 2
  br label %exploop.preheader

exploop.preheader:                                ; preds = %expsign, %sci_parse
  %i.promoted55 = phi i64 [ %ei2, %expsign ], [ %ei1, %sci_parse ]
  %jmore58 = icmp slt i64 %i.promoted55, %n
  br i1 %jmore58, label %expbody, label %expdone

expbody:                                          ; preds = %exploop.preheader, %expdig
  %jv15660 = phi i64 [ %jv1, %expdig ], [ %i.promoted55, %exploop.preheader ]
  %evn5759 = phi i64 [ %evn, %expdig ], [ 0, %exploop.preheader ]
  %jchp = getelementptr inbounds i8, ptr %buf, i64 %jv15660
  %jch = load i8, ptr %jchp, align 1
  %100 = add i8 %jch, -48
  %isdig = icmp ult i8 %100, 10
  br i1 %isdig, label %expdig, label %expdone

expdig:                                           ; preds = %expbody
  %dv64 = zext nneg i8 %jch to i64
  %dval = add nsw i64 %dv64, -48
  %ev10 = mul i64 %evn5759, 10
  %evn = add i64 %dval, %ev10
  %jv1 = add i64 %jv15660, 1
  %exitcond165.not = icmp eq i64 %jv1, %n
  br i1 %exitcond165.not, label %expdone, label %expbody

expdone:                                          ; preds = %expdig, %expbody, %exploop.preheader
  %evn57.lcssa = phi i64 [ 0, %exploop.preheader ], [ %evn5759, %expbody ], [ %evn, %expdig ]
  %evnegnum = sub i64 0, %evn57.lcssa
  %evres = select i1 %expnegch, i64 %evnegnum, i64 %evn57.lcssa
  %101 = add i64 %evres, -16
  %or.cond = icmp ult i64 %101, -20
  br i1 %or.cond, label %common.ret, label %sci_to_fixed

sci_to_fixed:                                     ; preds = %expdone
  %sneg = icmp slt i64 %bits, 0
  %bits.lobit = lshr i64 %bits, 63
  %dloopmore69 = icmp slt i64 %bits.lobit, %newidx.lcssa
  br i1 %dloopmore69, label %digbody.preheader, label %digdone

digbody.preheader:                                ; preds = %sci_to_fixed
  %102 = sub i64 %newidx.lcssa, %bits.lobit
  %.neg = add nuw nsw i64 %bits.lobit, 1
  %xtraiter405 = and i64 %102, 1
  %103 = icmp eq i64 %newidx.lcssa, %.neg
  br i1 %103, label %digdone.loopexit.unr-lcssa, label %digbody.preheader.new

digbody.preheader.new:                            ; preds = %digbody.preheader
  %unroll_iter408 = and i64 %102, -2
  %invariant.gep = getelementptr i8, ptr %buf, i64 1
  br label %digbody

digbody:                                          ; preds = %digskip.1, %digbody.preheader.new
  %di16671 = phi i64 [ %bits.lobit, %digbody.preheader.new ], [ %di1.1, %digskip.1 ]
  %dc16870 = phi i64 [ 0, %digbody.preheader.new ], [ %dc167.1, %digskip.1 ]
  %niter409 = phi i64 [ 0, %digbody.preheader.new ], [ %niter409.next.1, %digskip.1 ]
  %dchp = getelementptr inbounds i8, ptr %buf, i64 %di16671
  %ddch = load i8, ptr %dchp, align 1
  %dchdot = icmp eq i8 %ddch, 46
  br i1 %dchdot, label %digskip, label %digstore

digstore:                                         ; preds = %digbody
  %dptr = getelementptr inbounds i8, ptr %digs, i64 %dc16870
  store i8 %ddch, ptr %dptr, align 1
  %dc1 = add i64 %dc16870, 1
  br label %digskip

digskip:                                          ; preds = %digstore, %digbody
  %dc167 = phi i64 [ %dc1, %digstore ], [ %dc16870, %digbody ]
  %gep = getelementptr i8, ptr %invariant.gep, i64 %di16671
  %ddch.1 = load i8, ptr %gep, align 1
  %dchdot.1 = icmp eq i8 %ddch.1, 46
  br i1 %dchdot.1, label %digskip.1, label %digstore.1

digstore.1:                                       ; preds = %digskip
  %dptr.1 = getelementptr inbounds i8, ptr %digs, i64 %dc167
  store i8 %ddch.1, ptr %dptr.1, align 1
  %dc1.1 = add i64 %dc167, 1
  br label %digskip.1

digskip.1:                                        ; preds = %digstore.1, %digskip
  %dc167.1 = phi i64 [ %dc1.1, %digstore.1 ], [ %dc167, %digskip ]
  %di1.1 = add nuw nsw i64 %di16671, 2
  %niter409.next.1 = add i64 %niter409, 2
  %niter409.ncmp.1 = icmp eq i64 %niter409.next.1, %unroll_iter408
  br i1 %niter409.ncmp.1, label %digdone.loopexit.unr-lcssa, label %digbody

digdone.loopexit.unr-lcssa:                       ; preds = %digskip.1, %digbody.preheader
  %dc167.lcssa.ph = phi i64 [ undef, %digbody.preheader ], [ %dc167.1, %digskip.1 ]
  %di16671.unr = phi i64 [ %bits.lobit, %digbody.preheader ], [ %di1.1, %digskip.1 ]
  %dc16870.unr = phi i64 [ 0, %digbody.preheader ], [ %dc167.1, %digskip.1 ]
  %lcmp.mod406.not = icmp eq i64 %xtraiter405, 0
  br i1 %lcmp.mod406.not, label %digdone, label %digbody.epil

digbody.epil:                                     ; preds = %digdone.loopexit.unr-lcssa
  %dchp.epil = getelementptr inbounds i8, ptr %buf, i64 %di16671.unr
  %ddch.epil = load i8, ptr %dchp.epil, align 1
  %dchdot.epil = icmp eq i8 %ddch.epil, 46
  br i1 %dchdot.epil, label %digdone, label %digstore.epil

digstore.epil:                                    ; preds = %digbody.epil
  %dptr.epil = getelementptr inbounds i8, ptr %digs, i64 %dc16870.unr
  store i8 %ddch.epil, ptr %dptr.epil, align 1
  %dc1.epil = add i64 %dc16870.unr, 1
  br label %digdone

digdone:                                          ; preds = %digdone.loopexit.unr-lcssa, %digstore.epil, %digbody.epil, %sci_to_fixed
  %dcneg = phi i64 [ 0, %sci_to_fixed ], [ %dc167.lcssa.ph, %digdone.loopexit.unr-lcssa ], [ %dc1.epil, %digstore.epil ], [ %dc16870.unr, %digbody.epil ]
  br i1 %sneg, label %cf_sign, label %cf_after_sign

cf_sign:                                          ; preds = %digdone
  store i8 45, ptr %tmp, align 8
  br label %cf_after_sign

cf_after_sign:                                    ; preds = %cf_sign, %digdone
  %noi = phi i64 [ 1, %cf_sign ], [ 0, %digdone ]
  %expneg = icmp slt i64 %evres, 0
  br i1 %expneg, label %cf_neg, label %cf_pos

cf_pos:                                           ; preds = %cf_after_sign
  %intdigits = add nuw nsw i64 %evres, 1
  %dcle.not = icmp sgt i64 %dcneg, %intdigits
  br i1 %dcle.not, label %cf_split_body.preheader, label %cf_copy_all_loop.preheader

cf_split_body.preheader:                          ; preds = %cf_pos
  %xtraiter410 = and i64 %dcneg, 1
  %104 = icmp eq i64 %dcneg, 1
  br i1 %104, label %cf_finish.loopexit.unr-lcssa, label %cf_split_body.preheader.new

cf_split_body.preheader.new:                      ; preds = %cf_split_body.preheader
  %unroll_iter413 = and i64 %dcneg, -2
  br label %cf_split_body

cf_copy_all_loop.preheader:                       ; preds = %cf_pos
  %cmore75 = icmp sgt i64 %dcneg, 0
  br i1 %cmore75, label %cf_copy_all_body.preheader, label %cf_append_zeros

cf_copy_all_body.preheader:                       ; preds = %cf_copy_all_loop.preheader
  %scevgep167 = getelementptr i8, ptr %tmp, i64 %noi
  call void @llvm.memcpy.p0.p0.i64(ptr align 1 %scevgep167, ptr nonnull align 8 %digs, i64 %dcneg, i1 false)
  %105 = add nuw i64 %dcneg, %noi
  br label %cf_append_zeros

cf_append_zeros:                                  ; preds = %cf_copy_all_body.preheader, %cf_copy_all_loop.preheader
  %coi174.lcssa = phi i64 [ %noi, %cf_copy_all_loop.preheader ], [ %105, %cf_copy_all_body.preheader ]
  %zeros = sub i64 %intdigits, %dcneg
  %zmore81 = icmp sgt i64 %zeros, 0
  br i1 %zmore81, label %cf_zbody.preheader, label %cf_dot0

cf_zbody.preheader:                               ; preds = %cf_append_zeros
  %scevgep168 = getelementptr i8, ptr %tmp, i64 %coi174.lcssa
  call void @llvm.memset.p0.i64(ptr align 1 %scevgep168, i8 48, i64 %zeros, i1 false)
  %106 = add nuw i64 %evres, %noi
  %smax169 = tail call i64 @llvm.smax.i64(i64 %dcneg, i64 0)
  %107 = add nuw i64 %106, %smax169
  %108 = add i64 %107, 1
  %109 = sub i64 %108, %dcneg
  br label %cf_dot0

cf_dot0:                                          ; preds = %cf_zbody.preheader, %cf_append_zeros
  %zoi180.lcssa = phi i64 [ %coi174.lcssa, %cf_append_zeros ], [ %109, %cf_zbody.preheader ]
  %dop = getelementptr inbounds i8, ptr %tmp, i64 %zoi180.lcssa
  store i8 46, ptr %dop, align 1
  %dop2 = getelementptr i8, ptr %dop, i64 1
  store i8 48, ptr %dop2, align 1
  %doi2 = add i64 %zoi180.lcssa, 2
  br label %cf_finish

cf_split_body:                                    ; preds = %cf_split_copy.1, %cf_split_body.preheader.new
  %storemerge190 = phi i64 [ 0, %cf_split_body.preheader.new ], [ %sj1.1, %cf_split_copy.1 ]
  %soi38689 = phi i64 [ %noi, %cf_split_body.preheader.new ], [ %soi3.1, %cf_split_copy.1 ]
  %niter414 = phi i64 [ 0, %cf_split_body.preheader.new ], [ %niter414.next.1, %cf_split_copy.1 ]
  %is_split = icmp eq i64 %storemerge190, %intdigits
  br i1 %is_split, label %cf_split_dot, label %cf_split_copy

cf_split_dot:                                     ; preds = %cf_split_body
  %sop = getelementptr inbounds i8, ptr %tmp, i64 %soi38689
  store i8 46, ptr %sop, align 1
  %soi1 = add i64 %soi38689, 1
  br label %cf_split_copy

cf_split_copy:                                    ; preds = %cf_split_dot, %cf_split_body
  %soi387 = phi i64 [ %soi1, %cf_split_dot ], [ %soi38689, %cf_split_body ]
  %scp = getelementptr inbounds i8, ptr %digs, i64 %storemerge190
  %sch = load i8, ptr %scp, align 2
  %sop2 = getelementptr inbounds i8, ptr %tmp, i64 %soi387
  store i8 %sch, ptr %sop2, align 1
  %soi3 = add i64 %soi387, 1
  %sj1 = or disjoint i64 %storemerge190, 1
  %is_split.1 = icmp eq i64 %storemerge190, %evres
  br i1 %is_split.1, label %cf_split_dot.1, label %cf_split_copy.1

cf_split_dot.1:                                   ; preds = %cf_split_copy
  %sop.1 = getelementptr inbounds i8, ptr %tmp, i64 %soi3
  store i8 46, ptr %sop.1, align 1
  %soi1.1 = add i64 %soi387, 2
  br label %cf_split_copy.1

cf_split_copy.1:                                  ; preds = %cf_split_dot.1, %cf_split_copy
  %soi387.1 = phi i64 [ %soi1.1, %cf_split_dot.1 ], [ %soi3, %cf_split_copy ]
  %scp.1 = getelementptr inbounds i8, ptr %digs, i64 %sj1
  %sch.1 = load i8, ptr %scp.1, align 1
  %sop2.1 = getelementptr inbounds i8, ptr %tmp, i64 %soi387.1
  store i8 %sch.1, ptr %sop2.1, align 1
  %soi3.1 = add i64 %soi387.1, 1
  %sj1.1 = add nuw nsw i64 %storemerge190, 2
  %niter414.next.1 = add i64 %niter414, 2
  %niter414.ncmp.1 = icmp eq i64 %niter414.next.1, %unroll_iter413
  br i1 %niter414.ncmp.1, label %cf_finish.loopexit.unr-lcssa, label %cf_split_body

cf_neg:                                           ; preds = %cf_after_sign
  %nop = getelementptr inbounds i8, ptr %tmp, i64 %noi
  store i8 48, ptr %nop, align 1
  %nopp = getelementptr i8, ptr %nop, i64 1
  store i8 46, ptr %nopp, align 1
  %noi2 = or disjoint i64 %noi, 2
  %nzmore94.not = icmp eq i64 %evres, -1
  br i1 %nzmore94.not, label %cf_ncopy_loop.preheader, label %cf_nzbody.preheader

cf_nzbody.preheader:                              ; preds = %cf_neg
  %scevgep171 = getelementptr i8, ptr %tmp, i64 %noi2
  %smax172 = xor i64 %evres, -1
  call void @llvm.memset.p0.i64(ptr align 1 %scevgep171, i8 48, i64 %smax172, i1 false)
  %110 = add nuw i64 %noi, %smax172
  %111 = add nuw i64 %110, 2
  br label %cf_ncopy_loop.preheader

cf_ncopy_loop.preheader:                          ; preds = %cf_nzbody.preheader, %cf_neg
  %nzoi193.lcssa = phi i64 [ %noi2, %cf_neg ], [ %111, %cf_nzbody.preheader ]
  %ncmore100 = icmp sgt i64 %dcneg, 0
  br i1 %ncmore100, label %cf_ncopy_body.preheader, label %cf_finish

cf_ncopy_body.preheader:                          ; preds = %cf_ncopy_loop.preheader
  %scevgep174 = getelementptr i8, ptr %tmp, i64 %nzoi193.lcssa
  call void @llvm.memcpy.p0.p0.i64(ptr align 1 %scevgep174, ptr nonnull align 8 %digs, i64 %dcneg, i1 false)
  %112 = add i64 %nzoi193.lcssa, %dcneg
  br label %cf_finish

cf_finish.loopexit.unr-lcssa:                     ; preds = %cf_split_copy.1, %cf_split_body.preheader
  %soi3.lcssa.ph = phi i64 [ undef, %cf_split_body.preheader ], [ %soi3.1, %cf_split_copy.1 ]
  %storemerge190.unr = phi i64 [ 0, %cf_split_body.preheader ], [ %sj1.1, %cf_split_copy.1 ]
  %soi38689.unr = phi i64 [ %noi, %cf_split_body.preheader ], [ %soi3.1, %cf_split_copy.1 ]
  %lcmp.mod411.not = icmp eq i64 %xtraiter410, 0
  br i1 %lcmp.mod411.not, label %cf_finish, label %cf_split_body.epil

cf_split_body.epil:                               ; preds = %cf_finish.loopexit.unr-lcssa
  %is_split.epil = icmp eq i64 %storemerge190.unr, %intdigits
  br i1 %is_split.epil, label %cf_split_dot.epil, label %cf_split_copy.epil

cf_split_dot.epil:                                ; preds = %cf_split_body.epil
  %sop.epil = getelementptr inbounds i8, ptr %tmp, i64 %soi38689.unr
  store i8 46, ptr %sop.epil, align 1
  %soi1.epil = add i64 %soi38689.unr, 1
  br label %cf_split_copy.epil

cf_split_copy.epil:                               ; preds = %cf_split_dot.epil, %cf_split_body.epil
  %soi387.epil = phi i64 [ %soi1.epil, %cf_split_dot.epil ], [ %soi38689.unr, %cf_split_body.epil ]
  %scp.epil = getelementptr inbounds i8, ptr %digs, i64 %storemerge190.unr
  %sch.epil = load i8, ptr %scp.epil, align 1
  %sop2.epil = getelementptr inbounds i8, ptr %tmp, i64 %soi387.epil
  store i8 %sch.epil, ptr %sop2.epil, align 1
  %soi3.epil = add i64 %soi387.epil, 1
  br label %cf_finish

cf_finish:                                        ; preds = %cf_split_copy.epil, %cf_finish.loopexit.unr-lcssa, %cf_ncopy_loop.preheader, %cf_ncopy_body.preheader, %cf_dot0
  %foi = phi i64 [ %doi2, %cf_dot0 ], [ %nzoi193.lcssa, %cf_ncopy_loop.preheader ], [ %112, %cf_ncopy_body.preheader ], [ %soi3.lcssa.ph, %cf_finish.loopexit.unr-lcssa ], [ %soi3.epil, %cf_split_copy.epil ]
  %fnul = getelementptr inbounds i8, ptr %tmp, i64 %foi
  store i8 0, ptr %fnul, align 1
  %fcopy = add i64 %foi, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %buf, ptr nonnull align 8 %tmp, i64 %fcopy, i1 false)
  br label %common.ret

append_dot0:                                      ; preds = %maybe_sci
  %ap0 = getelementptr inbounds i8, ptr %buf, i64 %n
  store i8 46, ptr %ap0, align 1
  %ap1 = getelementptr i8, ptr %ap0, i64 1
  store i8 48, ptr %ap1, align 1
  %adn2 = add nuw nsw i64 %n, 2
  %ap2 = getelementptr inbounds i8, ptr %buf, i64 %adn2
  store i8 0, ptr %ap2, align 1
  br label %common.ret
}

; Function Attrs: nofree nounwind
declare noundef i32 @sprintf(ptr noalias nocapture noundef writeonly, ptr nocapture noundef readonly, ...) local_unnamed_addr #3

; Function Attrs: mustprogress nofree nounwind willreturn
declare double @strtod(ptr nocapture readonly, ptr nocapture writeonly) local_unnamed_addr #10

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.abs.i64(i64, i1 immarg) #11

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.smin.i64(i64, i64) #11

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.umax.i64(i64, i64) #11

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.smax.i64(i64, i64) #11

; Function Attrs: nofree nounwind
declare noundef i32 @puts(ptr nocapture noundef readonly) local_unnamed_addr #3

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare double @llvm.fabs.f64(double) #11

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(i64 immarg, ptr nocapture) #12

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(i64 immarg, ptr nocapture) #12

attributes #0 = { nounwind }
attributes #1 = { noinline nounwind }
attributes #2 = { cold noreturn nounwind }
attributes #3 = { nofree nounwind }
attributes #4 = { mustprogress nofree nounwind willreturn allockind("alloc,uninitialized") allocsize(0) memory(inaccessiblemem: readwrite) "alloc-family"="malloc" }
attributes #5 = { mustprogress nounwind willreturn allockind("realloc") allocsize(1) memory(argmem: readwrite, inaccessiblemem: readwrite) "alloc-family"="malloc" }
attributes #6 = { mustprogress nounwind willreturn allockind("free") memory(argmem: readwrite, inaccessiblemem: readwrite) "alloc-family"="malloc" }
attributes #7 = { mustprogress nocallback nofree nounwind willreturn memory(argmem: write) }
attributes #8 = { mustprogress nocallback nofree nounwind willreturn memory(argmem: readwrite) }
attributes #9 = { mustprogress nofree nounwind willreturn memory(argmem: read) }
attributes #10 = { mustprogress nofree nounwind willreturn }
attributes #11 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #12 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }

!llvm.module.flags = !{!0, !1, !2, !3}
!archx.proofs = !{!4, !5, !6, !7, !8, !9, !10, !11, !12, !13, !14, !15, !16, !17, !18, !19, !20, !21, !22, !23, !24, !25, !26, !27, !28, !29, !30, !31, !32, !33, !34, !35, !36, !37, !38, !39, !40}

!0 = !{i32 1, !"archx.dialect", !"native"}
!1 = !{i32 1, !"archx.directive_version", !"1"}
!2 = !{i32 1, !"archx.wrapping", !"false"}
!3 = !{i32 1, !"archx.safety_optouts", !"none"}
!4 = !{!"function", !"main", !"value", !"%t20", !"kind", !"range", !"site", !"arithmetic", !"line", !"25", !"detail", !"ArchxVec capacity is in [-MAX_ARRAY_LEN, MAX_ARRAY_LEN] (heap capacity or negative region marker); negation fits i64"}
!5 = !{!"function", !"main", !"value", !"%t39", !"kind", !"aligned", !"site", !"allocation", !"line", !"25", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!6 = !{!"function", !"main", !"value", !"%t39", !"kind", !"noalias", !"site", !"allocation", !"line", !"25", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!7 = !{!"function", !"main", !"value", !"%t39", !"kind", !"nonnull", !"site", !"allocation", !"line", !"25", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!8 = !{!"function", !"main", !"value", !"%t45", !"kind", !"aligned", !"site", !"allocation", !"line", !"25", !"detail", !"realloc preserves the 16-byte Archx allocation alignment (declared align 16)"}
!9 = !{!"function", !"main", !"value", !"%t45", !"kind", !"nonnull", !"site", !"allocation", !"line", !"25", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!10 = !{!"function", !"main", !"value", !"%t53", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"25", !"detail", !"live ArchxVec length is bounded by MAX_ARRAY_LEN (2^47); len + 1 fits i64"}
!11 = !{!"function", !"main", !"value", !"%t56", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"24", !"detail", !"for-loop step for `i`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!12 = !{!"function", !"main", !"value", !"%t78", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"27", !"detail", !"foreach index is guarded by `index < len(iterable)` with length <= MAX_ARRAY_LEN (2^47); index + 1 fits i64"}
!13 = !{!"function", !"main", !"value", !"%t84", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"32", !"detail", !"escape analysis proved binding `words` of type `list[str]` never escapes its frame; its initializer performed 1 implicit frame-region allocation(s) instead of heap malloc/free"}
!14 = !{!"function", !"main", !"value", !"repeat_count:1000", !"kind", !"range", !"site", !"repeat-check-elided", !"line", !"36", !"detail", !"constant repeat count 1000 lies in [0, MAX_ARRAY_LEN]"}
!15 = !{!"function", !"main", !"value", !"%t102", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"36", !"detail", !"escape analysis proved non-escaping list[int] repeat with dynamic count does not outlive its frame; the buffer is bump-allocated in the explicit lexical region instead of malloc and has no free"}
!16 = !{!"function", !"main", !"value", !"%t103", !"kind", !"range", !"site", !"arithmetic", !"line", !"36", !"detail", !"emit_repeat_count_check guarantees 0 <= count <= MAX_ARRAY_LEN (2^47), so -count fits i64"}
!17 = !{!"function", !"main", !"value", !"%t104", !"kind", !"no-overflow", !"site", !"allocation", !"line", !"36", !"detail", !"fill count is validated by emit_repeat_count_check in [0, MAX_ARRAY_LEN] (2^47); count << 3 fits i64"}
!18 = !{!"function", !"main", !"value", !"bounds:buf[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"38", !"detail", !"for-loop induction variable `i` is bounded by `len(buf)`; the array length does not change in the loop body"}
!19 = !{!"function", !"main", !"value", !"%t130", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"37", !"detail", !"for-loop step for `i`: positive constant step 100 with i < end and bounded end keeps i + step within i64"}
!20 = !{!"function", !"main", !"value", !"bounds:buf[900]", !"kind", !"range", !"site", !"bounds-elided", !"line", !"1", !"detail", !"constant index 900 lies in [0, 1000) of known-length array `buf`"}
!21 = !{!"function", !"archx_vec_clone_f", !"value", !"%t5", !"kind", !"aligned", !"site", !"allocation", !"line", !"23", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!22 = !{!"function", !"archx_vec_clone_f", !"value", !"%t5", !"kind", !"noalias", !"site", !"allocation", !"line", !"23", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!23 = !{!"function", !"archx_vec_clone_f", !"value", !"%t5", !"kind", !"nonnull", !"site", !"allocation", !"line", !"23", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!24 = !{!"function", !"archx_vec_drop_s", !"value", !"%inext", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"", !"detail", !"ownership helper loop index is guarded by i < len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64"}
!25 = !{!"function", !"archx_region_alloc_slow", !"value", !"%tot", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"region allocator overflow guard (body_sz <= i64::MAX - 16) dominates body_sz + 16"}
!26 = !{!"function", !"archx_region_alloc", !"value", !"%a1", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"region allocator overflow guard (sz <= i64::MAX - 15) dominates sz + 15"}
!27 = !{!"function", !"archx_str_print", !"value", !"%bnext", !"kind", !"loop-bound", !"site", !"runtime", !"line", !"", !"detail", !"string print loop index bi < 32-bit string length len <= 2^32-1; bi + 1 fits i64"}
!28 = !{!"function", !"archx_str_concat", !"value", !"%tot", !"kind", !"no-overflow", !"site", !"runtime", !"line", !"", !"detail", !"32-bit masked string lengths <= 2^32-1; alen + blen <= 2^33-2 fits signed i64"}
!29 = !{!"function", !"archx_str_concat", !"value", !"%pref_sh", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"archx_str_concat: zero-extended small prefix/byte shifted left 32 fits u64/i64"}
!30 = !{!"function", !"archx_str_from_slice", !"value", !"%pref_sh", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"archx_str_from_slice: zero-extended small prefix/byte shifted left 32 fits u64/i64"}
!31 = !{!"function", !"archx_fmt_float_buf", !"value", !"%iv1", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"float-format scratch counters are bounded by the fixed 80-byte buffer and digit counts; increments fit i64"}
!32 = !{!"function", !"archx_fmt_float_buf", !"value", !"%dv1", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"float-format scratch counters are bounded by the fixed 80-byte buffer and digit counts; increments fit i64"}
!33 = !{!"function", !"archx_fmt_float_buf", !"value", !"%kv1", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"float-format scratch counters are bounded by the fixed 80-byte buffer and digit counts; increments fit i64"}
!34 = !{!"function", !"archx_fmt_float_buf", !"value", !"%adn1", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"float-format scratch counters are bounded by the fixed 80-byte buffer and digit counts; increments fit i64"}
!35 = !{!"function", !"archx_fmt_float_buf", !"value", !"%adn2", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"float-format scratch counters are bounded by the fixed 80-byte buffer and digit counts; increments fit i64"}
!36 = !{!"function", !"archx_str_case", !"value", !"%inext", !"kind", !"loop-bound", !"site", !"runtime", !"line", !"", !"detail", !"case-conversion loop index i < string length <= 2^32-1; i + 1 fits i64"}
!37 = !{!"function", !"archx_str_split_ws", !"value", !"%i_ws", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"split bounds keep 0 <= i <= j <= string length <= 2^32-1 and result count <= slen+1; increments fit i64"}
!38 = !{!"function", !"archx_str_split_ws", !"value", !"%jnext", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"split bounds keep 0 <= i <= j <= string length <= 2^32-1 and result count <= slen+1; increments fit i64"}
!39 = !{!"function", !"archx_str_split_ws", !"value", !"%tlen", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"split bounds keep 0 <= i <= j <= string length <= 2^32-1 and result count <= slen+1; increments fit i64"}
!40 = !{!"function", !"archx_str_split_ws", !"value", !"%vlen_next", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"split bounds keep 0 <= i <= j <= string length <= 2^32-1 and result count <= slen+1; increments fit i64"}
!41 = distinct !{!41, !42, !43}
!42 = !{!"llvm.loop.isvectorized", i32 1}
!43 = !{!"llvm.loop.unroll.runtime.disable"}
!44 = distinct !{!44, !42, !43}
!45 = distinct !{!45, !43, !42}
!46 = distinct !{!46, !42, !43}
!47 = distinct !{!47, !42, !43}
!48 = distinct !{!48, !43, !42}
!49 = distinct !{!49, !42, !43}
!50 = distinct !{!50, !42, !43}
!51 = distinct !{!51, !43, !42}
!52 = distinct !{!52, !42, !43}
!53 = distinct !{!53, !42, !43}
!54 = distinct !{!54, !43, !42}
!55 = distinct !{!55, !42, !43}
!56 = distinct !{!56, !42, !43}
!57 = distinct !{!57, !43, !42}
!58 = distinct !{!58, !42, !43}
!59 = distinct !{!59, !43, !42}
!60 = distinct !{!60, !42, !43}
!61 = distinct !{!61, !42, !43}
!62 = distinct !{!62, !43, !42}
